//! Small output helpers shared by the subcommands.

use ucum_rust::{Atom, format_number};

/// The kind of an atom, as `info` and `table` print it.
pub(crate) fn kind(atom: &Atom) -> &'static str {
    if atom.is_base {
        "base"
    } else if atom.is_special {
        "special"
    } else if atom.is_arbitrary {
        "arbitrary"
    } else {
        "derived"
    }
}

/// An atom's definition as the table gives it: `254e-2 cm`, or
/// `Cel(1 K)` for a special unit; empty for a base unit.
pub(crate) fn definition_text(atom: &Atom) -> String {
    match &atom.definition {
        None => String::new(),
        Some(d) => match &d.function {
            Some(f) => format!("{}({} {})", f.name, format_number(f.value), f.unit),
            None => format!("{} {}", d.value_text, d.unit),
        },
    }
}

/// A JSON string literal with the required escapes.
pub(crate) fn json(text: &str) -> String {
    let mut out = String::with_capacity(text.len().saturating_add(2));
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A JSON string literal, or `null`.
pub(crate) fn json_opt(text: Option<&str>) -> String {
    text.map_or_else(|| "null".to_string(), json)
}

/// A JSON number. `format_number` prints finite values as valid JSON
/// numbers (`37`, `0.0254`, `6.02214076e23`); non-finite values, which
/// JSON cannot hold, become `null`.
pub(crate) fn json_number(value: f64) -> String {
    if value.is_finite() {
        format_number(value)
    } else {
        "null".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_escapes_special_characters() {
        assert_eq!(
            json("a \"b\\c\nd\re\tf\x07\x1f"),
            "\"a \\\"b\\\\c\\nd\\re\\tf\\u0007\\u001f\""
        );
        assert_eq!(json_opt(None), "null");
        assert_eq!(json_number(f64::NAN), "null");
        assert_eq!(json_number(2.5), "2.5");
    }
}
