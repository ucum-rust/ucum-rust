//! Recursive-descent parser for UCUM unit expressions (spec/02, spec/03).
//!
//! The grammar is UCUM's (§2.2):
//!
//! ```text
//! main-term   ::= "/" term | term
//! term        ::= term "." component | term "/" component | component
//! component   ::= annotatable annotation? | annotation | factor | "(" term ")"
//! annotatable ::= simple-unit exponent?
//! simple-unit ::= ATOM | PREFIX ATOM[metric]
//! exponent    ::= ("+" | "-")? digits
//! factor      ::= digits
//! annotation  ::= "{" ANNOTATION-STRING "}"
//! ```
//!
//! with one extension, from the functional tests: a factor or a
//! parenthesized term may also carry a trailing annotation, as in
//! `/100{WBC}` and `g/(8.h){shift}` (spec/02 rule 10).

use crate::ast::{Component, Expression, Operator, Term};
use crate::error::ParseError;
use crate::registry::Tables;

/// Whether symbols are matched by their case-sensitive or case-insensitive
/// codes (spec/03 rule 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Case {
    /// Match case-sensitive codes, e.g. `mg/dL`. This is the usual form.
    #[default]
    Sensitive,
    /// Match case-insensitive codes, e.g. `MG/DL`.
    Insensitive,
}

/// Maximum nesting of parentheses (spec/02 rule 9).
pub const MAX_DEPTH: usize = 64;

pub(crate) fn parse(tables: &Tables, input: &str, case: Case) -> Result<Expression, ParseError> {
    parse_inner(tables, input, case, false)
}

pub(crate) fn parse_allowing_zero_factor(
    tables: &Tables,
    input: &str,
    case: Case,
) -> Result<Expression, ParseError> {
    parse_inner(tables, input, case, true)
}

fn parse_inner(
    tables: &Tables,
    input: &str,
    case: Case,
    allow_zero_factor: bool,
) -> Result<Expression, ParseError> {
    if input.is_empty() {
        return Err(ParseError::Empty);
    }
    let mut parser = Parser {
        tables,
        input,
        pos: 0,
        case,
        allow_zero_factor,
    };
    let leading_slash = parser.eat(b'/');
    let term = parser.term(0)?;
    if parser.peek().is_some() {
        return Err(ParseError::UnmatchedParenthesis {
            position: parser.pos,
        });
    }
    Ok(Expression {
        leading_slash,
        term,
    })
}

struct Parser<'a> {
    tables: &'a Tables,
    input: &'a str,
    pos: usize,
    case: Case,
    allow_zero_factor: bool,
}

/// Printable ASCII, the only characters UCUM allows (spec/02 rule 1).
fn is_printable(byte: u8) -> bool {
    (33..=126).contains(&byte)
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.input.as_bytes().get(self.pos).copied()
    }

    fn eat(&mut self, byte: u8) -> bool {
        if self.peek() == Some(byte) {
            self.pos = self.pos.saturating_add(1);
            true
        } else {
            false
        }
    }

    fn char_at(&self, position: usize) -> char {
        self.input
            .get(position..)
            .and_then(|rest| rest.chars().next())
            .unwrap_or('\u{fffd}')
    }

    /// The error for whatever stopped a term at the current position.
    fn unexpected(&self) -> ParseError {
        match self.peek() {
            Some(b) if !is_printable(b) => ParseError::InvalidCharacter {
                position: self.pos,
                character: self.char_at(self.pos),
            },
            Some(b'}' | b']') => ParseError::InvalidCharacter {
                position: self.pos,
                character: self.char_at(self.pos),
            },
            _ => ParseError::MissingOperator { position: self.pos },
        }
    }

    fn term(&mut self, depth: usize) -> Result<Term, ParseError> {
        let first = self.component(depth)?;
        let mut rest = Vec::new();
        loop {
            let operator = match self.peek() {
                Some(b'.') => Operator::Multiply,
                Some(b'/') => Operator::Divide,
                None | Some(b')') => break,
                Some(_) => return Err(self.unexpected()),
            };
            self.pos = self.pos.saturating_add(1);
            rest.push((operator, self.component(depth)?));
        }
        Ok(Term { first, rest })
    }

    fn component(&mut self, depth: usize) -> Result<Component, ParseError> {
        let start = self.pos;
        match self.peek() {
            None | Some(b')') => Err(ParseError::MissingComponent { position: start }),
            Some(operator @ (b'.' | b'/')) => Err(ParseError::UnexpectedOperator {
                position: start,
                operator: char::from(operator),
            }),
            Some(b'(') => {
                if depth >= MAX_DEPTH {
                    return Err(ParseError::TooDeep { position: start });
                }
                self.pos = self.pos.saturating_add(1);
                let term = self.term(depth.saturating_add(1))?;
                if !self.eat(b')') {
                    return Err(ParseError::UnclosedParenthesis { position: start });
                }
                let annotation = self.optional_annotation()?;
                Ok(Component::Group {
                    term: Box::new(term),
                    annotation,
                })
            }
            Some(b'{') => Ok(Component::Annotation(self.annotation()?)),
            Some(_) => {
                let symbol = self.symbol()?;
                let annotation = self.optional_annotation()?;
                self.classify(symbol, start, annotation)
            }
        }
    }

    /// Read a symbol: everything up to an operator, a parenthesis, or a
    /// brace, treating a `[...]` run as opaque so that atoms such as
    /// `B[10.nV]` and `[m/s2/Hz^(1/2)]` stay whole.
    fn symbol(&mut self) -> Result<&'a str, ParseError> {
        let start = self.pos;
        let input: &'a str = self.input;
        let bytes = input.as_bytes();
        while let Some(&byte) = bytes.get(self.pos) {
            match byte {
                b'.' | b'/' | b'(' | b')' | b'{' | b'}' | b']' => break,
                b'[' => {
                    let open = self.pos;
                    let close = bytes
                        .get(open..)
                        .and_then(|rest| rest.iter().position(|&b| b == b']'));
                    let Some(close) = close else {
                        return Err(ParseError::UnclosedBracket { position: open });
                    };
                    let end = open.saturating_add(close);
                    for at in open..end {
                        if at > open && bytes.get(at) == Some(&b'[') {
                            return Err(ParseError::InvalidCharacter {
                                position: at,
                                character: '[',
                            });
                        }
                        if !bytes.get(at).copied().is_some_and(is_printable) {
                            return Err(ParseError::InvalidCharacter {
                                position: at,
                                character: self.char_at(at),
                            });
                        }
                    }
                    self.pos = end.saturating_add(1);
                }
                b if is_printable(b) => self.pos = self.pos.saturating_add(1),
                _ => {
                    return Err(ParseError::InvalidCharacter {
                        position: self.pos,
                        character: self.char_at(self.pos),
                    });
                }
            }
        }
        if self.pos == start {
            return Err(self.unexpected());
        }
        Ok(input.get(start..self.pos).unwrap_or(""))
    }

    fn optional_annotation(&mut self) -> Result<Option<String>, ParseError> {
        if self.peek() == Some(b'{') {
            self.annotation().map(Some)
        } else {
            Ok(None)
        }
    }

    /// Read `{...}`; the current byte is `{` (spec/02 rule 6).
    fn annotation(&mut self) -> Result<String, ParseError> {
        let open = self.pos;
        self.pos = self.pos.saturating_add(1);
        let content_start = self.pos;
        loop {
            match self.peek() {
                None => return Err(ParseError::UnclosedAnnotation { position: open }),
                Some(b'}') => break,
                Some(b'{') => return Err(ParseError::NestedAnnotation { position: self.pos }),
                Some(b) if is_printable(b) => self.pos = self.pos.saturating_add(1),
                Some(_) => {
                    return Err(ParseError::InvalidCharacter {
                        position: self.pos,
                        character: self.char_at(self.pos),
                    });
                }
            }
        }
        let text = self
            .input
            .get(content_start..self.pos)
            .unwrap_or("")
            .to_string();
        self.pos = self.pos.saturating_add(1);
        Ok(text)
    }

    /// Turn a symbol into a number or a prefixed, exponentiated unit atom
    /// (spec/02 rules 7-8, spec/03).
    fn classify(
        &self,
        symbol: &str,
        position: usize,
        annotation: Option<String>,
    ) -> Result<Component, ParseError> {
        let bytes = symbol.as_bytes();
        if bytes.iter().all(u8::is_ascii_digit) {
            if !self.allow_zero_factor && bytes.iter().all(|&b| b == b'0') {
                return Err(ParseError::ZeroFactor { position });
            }
            return Ok(Component::Number {
                digits: symbol.to_string(),
                annotation,
            });
        }
        // Split a trailing exponent: digits, optionally signed. No atom
        // code ends in a digit outside brackets (spec/03 rule 6), so the
        // split is unambiguous.
        let digits_start = bytes
            .iter()
            .rposition(|b| !b.is_ascii_digit())
            .map_or(0, |i| i.saturating_add(1));
        let (atom_text, exponent) = if digits_start == bytes.len() {
            (symbol, None)
        } else {
            let sign_start = match digits_start.checked_sub(1).and_then(|i| bytes.get(i)) {
                Some(b'+' | b'-') => digits_start.saturating_sub(1),
                _ => digits_start,
            };
            let atom_text = symbol.get(..sign_start).unwrap_or("");
            if atom_text.is_empty() {
                return Err(ParseError::SignedNumber {
                    position,
                    symbol: symbol.to_string(),
                });
            }
            let exponent_text = symbol.get(sign_start..).unwrap_or("");
            let exponent =
                exponent_text
                    .parse::<i32>()
                    .map_err(|_| ParseError::InvalidExponent {
                        position,
                        symbol: symbol.to_string(),
                    })?;
            (atom_text, Some(exponent))
        };
        let (prefix, atom) = self.resolve(atom_text, position)?;
        Ok(Component::Unit {
            prefix,
            atom,
            exponent,
            annotation,
        })
    }

    /// Exact atom first, then the longest prefix followed by a metric atom
    /// (spec/03 rules 1-3).
    fn resolve(&self, text: &str, position: usize) -> Result<(Option<String>, String), ParseError> {
        let tables = self.tables;
        if let Some(atom) = tables.find_atom(text, self.case) {
            return Ok((None, atom.code.clone()));
        }
        let mut non_metric = None;
        for prefix in tables.prefixes_longest_first(self.case) {
            let code = match self.case {
                Case::Sensitive => &prefix.code,
                Case::Insensitive => &prefix.code_ci,
            };
            let head = text.get(..code.len());
            let matches = match self.case {
                Case::Sensitive => head == Some(code.as_str()),
                Case::Insensitive => head.is_some_and(|h| h.eq_ignore_ascii_case(code)),
            };
            if !matches {
                continue;
            }
            let rest = text.get(code.len()..).unwrap_or("");
            if rest.is_empty() {
                continue;
            }
            if let Some(atom) = tables.find_atom(rest, self.case) {
                if atom.is_metric {
                    return Ok((Some(prefix.code.clone()), atom.code.clone()));
                }
                non_metric.get_or_insert((prefix.code.clone(), atom.code.clone()));
            }
        }
        match non_metric {
            Some((prefix, atom)) => Err(ParseError::PrefixOnNonMetricUnit {
                position,
                prefix,
                atom,
            }),
            None => Err(ParseError::UnknownUnit {
                position,
                symbol: text.to_string(),
            }),
        }
    }
}
