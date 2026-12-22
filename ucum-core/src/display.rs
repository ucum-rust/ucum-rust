//! Human-readable names for unit expressions (spec/08).
//!
//! The format follows the UCUM functional tests: each unit becomes
//! `(prefix-name atom-name)`, with ` ^ n` for an exponent other than 1,
//! and the operators become ` * ` and ` / `. For example
//! `m3.kg-1.s-2` reads `(meter ^ 3) * (kilogram ^ -1) * (second ^ -2)`.

use crate::ast::{Component, Expression, Operator, Term};
use crate::registry::Tables;

pub(crate) fn display_name(tables: &Tables, expression: &Expression) -> String {
    let mut out = String::new();
    if expression.leading_slash {
        out.push_str("1 / ");
    }
    term(tables, &expression.term, &mut out);
    out
}

fn term(tables: &Tables, term_: &Term, out: &mut String) {
    component(tables, &term_.first, out);
    for (operator, next) in &term_.rest {
        out.push_str(match operator {
            Operator::Multiply => " * ",
            Operator::Divide => " / ",
        });
        component(tables, next, out);
    }
}

fn annotation(text: Option<&String>, out: &mut String) {
    if let Some(text) = text {
        out.push_str(" {");
        out.push_str(text);
        out.push('}');
    }
}

fn component(tables: &Tables, component_: &Component, out: &mut String) {
    match component_ {
        Component::Unit {
            prefix,
            atom,
            exponent,
            annotation: note,
        } => {
            out.push('(');
            if let Some(prefix) = prefix.as_deref().and_then(|code| tables.prefix(code)) {
                out.push_str(&prefix.name);
            }
            match tables.find_atom(atom, crate::Case::Sensitive) {
                Some(found) => out.push_str(found.name()),
                None => out.push_str(atom),
            }
            if let Some(exponent) = exponent.filter(|e| *e != 1) {
                out.push_str(&format!(" ^ {exponent}"));
            }
            out.push(')');
            annotation(note.as_ref(), out);
        }
        Component::Number {
            digits,
            annotation: note,
        } => {
            out.push_str(digits);
            annotation(note.as_ref(), out);
        }
        Component::Annotation(text) => {
            out.push('{');
            out.push_str(text);
            out.push('}');
        }
        Component::Group {
            term: inner,
            annotation: note,
        } => {
            out.push('(');
            term(tables, inner, out);
            out.push(')');
            annotation(note.as_ref(), out);
        }
    }
}
