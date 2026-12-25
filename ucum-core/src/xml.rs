//! A minimal, panic-free XML reader for the subset of XML that
//! `ucum-essence.xml` uses (spec/07 rule 3): a prolog, comments, elements
//! with quoted attributes, mixed text content, CDATA, and the five named
//! entities plus numeric character references. No DTDs, no namespaces
//! (prefixes are kept as part of the name), no external entities.

use std::fmt;

/// Nesting limit for elements; the essence file nests four deep.
const MAX_DEPTH: usize = 64;

/// An XML element: name, attributes in document order, child nodes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Element {
    pub(crate) name: String,
    pub(crate) attributes: Vec<(String, String)>,
    pub(crate) children: Vec<Node>,
}

/// A child node: an element or a run of (entity-decoded) text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Node {
    Element(Element),
    Text(String),
}

impl Element {
    /// The value of the attribute `name`, if present.
    pub(crate) fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// Child elements, in document order.
    pub(crate) fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|node| match node {
            Node::Element(element) => Some(element),
            Node::Text(_) => None,
        })
    }

    /// Child elements called `name`, in document order.
    pub(crate) fn elements_named<'a>(
        &'a self,
        name: &'a str,
    ) -> impl Iterator<Item = &'a Element> + 'a {
        self.children.iter().filter_map(move |node| match node {
            Node::Element(element) if element.name == name => Some(element),
            _ => None,
        })
    }

    /// The first child element called `name`.
    pub(crate) fn element<'a>(&'a self, name: &'a str) -> Option<&'a Element> {
        self.elements_named(name).next()
    }

    /// All descendant text, concatenated. Line-broken indentation around
    /// child elements is formatting, not content, so a text run's leading
    /// and trailing whitespace is dropped when the run contains a newline;
    /// ASCII whitespace runs then collapse to one space, the ends are
    /// trimmed, and a no-break space (`&#160;`) becomes a plain space.
    /// So `m&#160;H<sub>\n<r>2</r>\n</sub>O` reads `m H2O`.
    pub(crate) fn text(&self) -> String {
        let mut raw = String::new();
        self.collect_text(&mut raw);
        raw.split_ascii_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .replace('\u{a0}', " ")
    }

    fn collect_text(&self, out: &mut String) {
        for node in &self.children {
            match node {
                Node::Text(text) if text.contains(['\n', '\r']) => {
                    out.push_str(text.trim_matches(|c: char| c.is_ascii_whitespace()));
                }
                Node::Text(text) => out.push_str(text),
                Node::Element(element) => element.collect_text(out),
            }
        }
    }
}

/// Why an XML document could not be read. `offset` is a byte offset into
/// the input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlError {
    /// Byte offset of the problem.
    pub offset: usize,
    /// What was wrong.
    pub reason: &'static str,
}

impl fmt::Display for XmlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "XML error at byte {}: {}", self.offset, self.reason)
    }
}

impl std::error::Error for XmlError {}

/// Parse a whole document and return its root element.
pub(crate) fn parse(input: &str) -> Result<Element, XmlError> {
    if let Some(offset) = input.find(|c| !xml_character(c)) {
        return Err(XmlError {
            offset,
            reason: "invalid XML character",
        });
    }
    let pos = if input.starts_with('\u{feff}') {
        '\u{feff}'.len_utf8()
    } else {
        0
    };
    let mut reader = Reader { input, pos };
    reader.skip_prolog()?;
    let root = reader.element(0)?;
    reader.skip_misc()?;
    if reader.pos < input.len() {
        return Err(reader.error("content after the root element"));
    }
    Ok(root)
}

fn xml_character(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | ' '..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..)
}

struct Reader<'a> {
    input: &'a str,
    pos: usize,
}

impl Reader<'_> {
    fn error(&self, reason: &'static str) -> XmlError {
        XmlError {
            offset: self.pos,
            reason,
        }
    }

    fn rest(&self) -> &str {
        self.input.get(self.pos..).unwrap_or("")
    }

    fn starts_with(&self, prefix: &str) -> bool {
        self.rest().starts_with(prefix)
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn advance(&mut self, bytes: usize) {
        self.pos = self.pos.saturating_add(bytes).min(self.input.len());
    }

    fn skip_whitespace(&mut self) {
        let rest = self.rest();
        let trimmed = rest.trim_start_matches(|c: char| c.is_ascii_whitespace());
        self.advance(rest.len().saturating_sub(trimmed.len()));
    }

    /// Skip past `terminator`, which must occur.
    fn skip_past(&mut self, terminator: &str, reason: &'static str) -> Result<(), XmlError> {
        match self.rest().find(terminator) {
            Some(index) => {
                self.advance(index.saturating_add(terminator.len()));
                Ok(())
            }
            None => Err(self.error(reason)),
        }
    }

    fn require_space(&mut self) -> Result<(), XmlError> {
        let before = self.pos;
        self.skip_whitespace();
        if self.pos == before {
            return Err(self.error("expected whitespace"));
        }
        Ok(())
    }

    fn quoted(&mut self) -> Result<&str, XmlError> {
        let Some(quote @ ('"' | '\'')) = self.peek() else {
            return Err(self.error("expected a quoted value"));
        };
        self.advance(1);
        let Some(len) = self.rest().find(quote) else {
            return Err(self.error("unterminated quoted value"));
        };
        let start = self.pos;
        self.advance(len.saturating_add(1));
        Ok(self
            .input
            .get(start..start.saturating_add(len))
            .unwrap_or(""))
    }

    fn declaration(&mut self) -> Result<(), XmlError> {
        let mut version = false;
        let mut encoding = false;
        let mut standalone = false;
        loop {
            let before = self.pos;
            self.skip_whitespace();
            if version && self.starts_with("?>") {
                self.advance(2);
                return Ok(());
            }
            if self.pos == before {
                return Err(self.error("expected whitespace in XML declaration"));
            }
            let key = self.name()?;
            self.skip_whitespace();
            self.expect('=', "expected '=' in XML declaration")?;
            self.skip_whitespace();
            let text = self.quoted()?;
            match key.as_str() {
                "version"
                    if !version
                        && text.strip_prefix("1.").is_some_and(|digits| {
                            !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
                        }) =>
                {
                    version = true
                }
                "encoding"
                    if version
                        && !encoding
                        && !standalone
                        && text.starts_with(|c: char| c.is_ascii_alphabetic())
                        && text
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)) =>
                {
                    encoding = true
                }
                "standalone" if version && !standalone && matches!(text, "yes" | "no") => {
                    standalone = true
                }
                _ => return Err(self.error("invalid XML declaration")),
            }
        }
    }

    /// Whitespace, the XML declaration, processing instructions, comments,
    /// and at most one DOCTYPE without an internal subset.
    fn skip_prolog(&mut self) -> Result<(), XmlError> {
        if self.starts_with("<?xml")
            && self
                .input
                .get(self.pos.saturating_add(5)..)
                .and_then(|s| s.chars().next())
                .is_some_and(|c| c.is_ascii_whitespace())
        {
            self.advance(5);
            self.declaration()?;
        }
        let mut seen_doctype = false;
        loop {
            self.skip_whitespace();
            if self.starts_with("<?") {
                self.skip_pi()?;
            } else if self.starts_with("<!--") {
                self.skip_comment()?;
            } else if self.starts_with("<!DOCTYPE") {
                if seen_doctype {
                    return Err(self.error("duplicate DOCTYPE"));
                }
                seen_doctype = true;
                self.advance(9);
                if !self.peek().is_some_and(|c| c.is_ascii_whitespace()) {
                    return Err(self.error("expected whitespace after DOCTYPE"));
                }
                self.skip_whitespace();
                let _ = self.name()?;
                self.skip_whitespace();
                if self.starts_with("SYSTEM") || self.starts_with("PUBLIC") {
                    let public = self.starts_with("PUBLIC");
                    self.advance(6);
                    self.require_space()?;
                    if public {
                        let id = self.quoted()?;
                        if !id.chars().all(|c| {
                            c.is_ascii_alphanumeric() || " \r\n-'()+,./:=?;!*#@$_%".contains(c)
                        }) {
                            return Err(self.error("invalid public identifier"));
                        }
                        self.require_space()?;
                    }
                    // The external identifier is syntax only. Never load it.
                    self.quoted()?;
                    self.skip_whitespace();
                }
                self.expect('>', "expected '>' to end DOCTYPE")?;
            } else {
                return Ok(());
            }
        }
    }

    /// Whitespace, processing instructions, and comments after the root
    /// element.
    fn skip_misc(&mut self) -> Result<(), XmlError> {
        loop {
            self.skip_whitespace();
            if self.starts_with("<?") {
                self.skip_pi()?;
            } else if self.starts_with("<!--") {
                self.skip_comment()?;
            } else {
                return Ok(());
            }
        }
    }

    fn skip_comment(&mut self) -> Result<(), XmlError> {
        self.advance(4);
        let Some(end) = self.rest().find("-->") else {
            return Err(self.error("unterminated comment"));
        };
        let body = self.rest().get(..end).unwrap_or("");
        if body.contains("--") || body.ends_with('-') {
            return Err(self.error("invalid '--' in comment"));
        }
        self.advance(end.saturating_add(3));
        Ok(())
    }

    fn skip_pi(&mut self) -> Result<(), XmlError> {
        let start = self.pos;
        self.advance(2);
        let target = self.name()?;
        if target.eq_ignore_ascii_case("xml") {
            return Err(XmlError {
                offset: start,
                reason: "unexpected XML declaration or reserved PI target",
            });
        }
        if self.starts_with("?>") {
            self.advance(2);
            return Ok(());
        }
        if !self.peek().is_some_and(|c| c.is_ascii_whitespace()) {
            return Err(self.error("expected whitespace after processing instruction target"));
        }
        self.skip_past("?>", "unterminated processing instruction")
    }

    fn name(&mut self) -> Result<String, XmlError> {
        if !self
            .peek()
            .is_some_and(|c| c.is_alphabetic() || matches!(c, '_' | ':'))
        {
            return Err(self.error("expected a name"));
        }
        let rest = self.rest();
        let end = rest
            .find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':')))
            .unwrap_or(rest.len());
        let name = rest.get(..end).unwrap_or("");
        let name = name.to_string();
        self.advance(end);
        Ok(name)
    }

    fn expect(&mut self, c: char, reason: &'static str) -> Result<(), XmlError> {
        if self.peek() == Some(c) {
            self.advance(c.len_utf8());
            Ok(())
        } else {
            Err(self.error(reason))
        }
    }

    fn element(&mut self, depth: usize) -> Result<Element, XmlError> {
        if depth >= MAX_DEPTH {
            return Err(self.error("elements nested too deeply"));
        }
        self.expect('<', "expected '<'")?;
        let name = self.name()?;
        let mut attributes = Vec::new();
        loop {
            let before_space = self.pos;
            self.skip_whitespace();
            if self.starts_with("/>") {
                self.advance(2);
                return Ok(Element {
                    name,
                    attributes,
                    children: Vec::new(),
                });
            }
            if self.peek() == Some('>') {
                self.advance(1);
                break;
            }
            if self.pos == before_space {
                return Err(self.error("expected whitespace before attribute"));
            }
            let key = self.name()?;
            self.skip_whitespace();
            self.expect('=', "expected '=' after attribute name")?;
            self.skip_whitespace();
            let start = self.pos.saturating_add(1);
            let raw = self.quoted()?;
            if let Some(at) = raw.find('<') {
                return Err(XmlError {
                    offset: start.saturating_add(at),
                    reason: "unescaped '<' in attribute",
                });
            }
            let value = decode(raw, start)?;
            if attributes.iter().any(|(k, _)| *k == key) {
                return Err(self.error("duplicate attribute"));
            }
            attributes.push((key, value));
        }
        let mut children = Vec::new();
        loop {
            if self.pos >= self.input.len() {
                return Err(self.error("unclosed element"));
            }
            if self.starts_with("</") {
                self.advance(2);
                let close = self.name()?;
                if close != name {
                    return Err(self.error("mismatched closing tag"));
                }
                self.skip_whitespace();
                self.expect('>', "expected '>' to end the closing tag")?;
                return Ok(Element {
                    name,
                    attributes,
                    children,
                });
            } else if self.starts_with("<!--") {
                self.skip_comment()?;
            } else if self.starts_with("<![CDATA[") {
                self.advance(9);
                let Some(len) = self.rest().find("]]>") else {
                    return Err(self.error("unterminated CDATA section"));
                };
                children.push(Node::Text(self.rest().get(..len).unwrap_or("").to_string()));
                self.advance(len.saturating_add(3));
            } else if self.starts_with("<?") {
                self.skip_pi()?;
            } else if self.peek() == Some('<') {
                children.push(Node::Element(self.element(depth.saturating_add(1))?));
            } else {
                let start = self.pos;
                let len = self.rest().find('<').unwrap_or(self.rest().len());
                let raw = self.rest().get(..len).unwrap_or("");
                if let Some(at) = raw.find("]]>") {
                    return Err(XmlError {
                        offset: start.saturating_add(at),
                        reason: "unexpected CDATA terminator",
                    });
                }
                children.push(Node::Text(decode(raw, start)?));
                self.advance(len);
            }
        }
    }
}

/// Decode entity and character references in `raw`, which starts at byte
/// `offset` of the document (for error positions).
fn decode(raw: &str, offset: usize) -> Result<String, XmlError> {
    if !raw.contains('&') {
        return Ok(raw.to_string());
    }
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(amp) = rest.find('&') {
        out.push_str(rest.get(..amp).unwrap_or(""));
        let after = rest.get(amp.saturating_add(1)..).unwrap_or("");
        let here = offset
            .saturating_add(raw.len().saturating_sub(rest.len()))
            .saturating_add(amp);
        let Some(semi) = after.find(';') else {
            return Err(XmlError {
                offset: here,
                reason: "unterminated entity reference",
            });
        };
        let entity = after.get(..semi).unwrap_or("");
        let c = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => entity.strip_prefix('#').and_then(|number| {
                let (digits, radix) = number
                    .strip_prefix('x')
                    .map_or((number, 10), |hex| (hex, 16));
                if digits.starts_with('+') {
                    return None;
                }
                char::from_u32(u32::from_str_radix(digits, radix).ok()?)
                    .filter(|&c| xml_character(c))
            }),
        };
        let Some(c) = c else {
            return Err(XmlError {
                offset: here,
                reason: "unknown entity or invalid character reference",
            });
        };
        out.push(c);
        rest = after.get(semi.saturating_add(1)..).unwrap_or("");
    }
    out.push_str(rest);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_elements_attributes_text_and_entities() {
        let doc = r#"<?xml version="1.0"?>
<?pi?>
<!DOCTYPE root>
<!-- comment -->
<root a="1" b='x &amp; &lt; &gt; &quot; &apos; y'>
  <?inside arg?>
  <child>1 &#215; 10<sup>3</sup></child>
  <empty k="v"/>
  <![CDATA[<raw>]]>
</root>
<?trailing?>
<!-- trailing comment -->"#;
        let root = parse(doc).unwrap();
        assert_eq!(root.name, "root");
        assert_eq!(root.attribute("a"), Some("1"));
        assert_eq!(root.attribute("b"), Some("x & < > \" ' y"));
        assert_eq!(root.element("child").unwrap().text(), "1 \u{d7} 103");
        assert_eq!(root.element("empty").unwrap().attribute("k"), Some("v"));
        assert!(root.text().contains("<raw>"));
    }

    #[test]
    fn formatting_whitespace_is_not_text() {
        let root = parse("<p>m&#160;H<sub>\n   <r>2</r>\n  </sub>O</p>").unwrap();
        assert_eq!(root.text(), "m H2O");
        let wrapped = parse("<p>a<sub>t</sub>\n   </p>").unwrap();
        assert_eq!(wrapped.text(), "at");
        let cr = parse("<p>a<sub>t</sub>\r   </p>").unwrap();
        assert_eq!(cr.text(), "at");
        let bom = parse("\u{feff}<?xml version=\"1.0\"?><a/>").unwrap();
        assert_eq!(bom.name, "a");
        let spaced = parse("<p>  degree   Celsius </p>").unwrap();
        assert_eq!(spaced.text(), "degree Celsius");
        assert_eq!(parse("<p>1 <b>2</b> 3</p>").unwrap().text(), "1 2 3");
    }

    #[test]
    fn rejects_malformed_documents() {
        for bad in [
            "",
            "<a>",
            "<a></b>",
            "<a x=1/>",
            "<1/>",
            "<a x='1'y='2'/>",
            "<a x='<'/>",
            "<a>]]></a>",
            "<a>\0</a>",
            "<a>&#0;</a>",
            "<a>&#xFFFF;</a>",
            "<a>&#+65;</a>",
            "<a>&#X41;</a>",
            "<a x=\"1\" x=\"2\"/>",
            "<a>&bogus;</a>",
            "<a>&#xZZ;</a>",
            "<a>&amp</a>",
            "<a/><b/>",
            "<!-- open",
            "<!-- a -- b --><a/>",
            "<!---><a/>",
            "<a><!-- open</a>",
            "<a><![CDATA[ open</a>",
            "<a x=\"open/>",
            "<??><a/>",
            "<?pi=1?><a/>",
            "<?pi open<a/>",
            "<a/><!DOCTYPE x>",
            "<!DOCTYPE x><!DOCTYPE y><a/>",
            "<!DOCTYPE root garbage><root/>",
            "<!DOCTYPE x SYSTEM><x/>",
            "<!DOCTYPE x PUBLIC 'a^' 'b'><x/>",
            "<!DOCTYPE x SYSTEM 'abc' extra><x/>",
            "<?xml garbage?><root/>",
            "<?xml version='2.0'?><x/>",
            "<?xml version='1.0'encoding='ascii'?><x/>",
            "<?xml version='1.0' encoding='2'?><x/>",
            "<?xml version='1.0' standalone='true'?><x/>",
            "<?xml version='1.0' standalone='yes' encoding='ascii'?><x/>",
            "<?xml encoding='ascii'?><x/>",
            "<?xml version='1.0' version='1.0'?><x/>",
            "<!DOCTYPE x []><a/>",
            "<!DOCTYPE x [<!ENTITY a 'b'>]><a/>",
            "<!DOCTYPE x <a/>",
            "<!DOCTYPE x",
            "<!DOCTYPEx><a/>",
            "<!DOCTYPE ><a/>",
            "<!DOCTYPE 1><a/>",
            " <?xml version=\"1.0\"?><a/>",
            "<?XML version=\"1.0\"?><a/>",
            "<?xml?><a/>",
            "<?xml version=\"1.0\"",
            "<a><?xml version=\"1.0\"?></a>",
            "<a/><?xml version=\"1.0\"?>",
            "<>",
        ] {
            let err = parse(bad).unwrap_err();
            assert!(err.to_string().contains("XML error"), "{bad:?}: {err}");
        }
    }

    #[test]
    fn valid_prologs() {
        for doc in [
            "<?xml version='1.0' encoding='UTF-8' standalone='yes'?><x/>",
            "<?xml version = '1.0' standalone='no' ?><x/>",
            "<!DOCTYPE x SYSTEM 'file.dtd'><x/>",
            "<!DOCTYPE x PUBLIC '-//Example//EN' 'a>b'><x/>",
        ] {
            assert!(parse(doc).is_ok(), "{doc}");
        }
    }

    #[test]
    fn depth_is_bounded() {
        let nested = |n| "<a>".repeat(n) + &"</a>".repeat(n);
        assert!(parse(&nested(64)).is_ok());
        assert!(parse(&nested(65)).is_err());
    }
}
