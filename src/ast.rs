//! The syntax tree of a UCUM unit expression (spec/02).
//!
//! The tree records what was written, resolved against the unit table: each
//! unit names its prefix and atom by their case-sensitive codes, even when
//! the expression was parsed with the case-insensitive variant. Its
//! `Display` writes the expression back out in case-sensitive form.

use std::fmt;

/// A whole unit expression: an optional leading `/` and a term
/// (spec/02 rule 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expression {
    /// Whether the expression starts with a `/`, which inverts the
    /// component directly after it (spec/02 rule 4).
    pub leading_slash: bool,
    /// The term.
    pub term: Term,
}

/// A sequence of components joined by `.` and `/`, evaluated strictly
/// left to right (spec/04 rule 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Term {
    /// The first component.
    pub first: Component,
    /// Each further component with the operator in front of it.
    pub rest: Vec<(Operator, Component)>,
}

/// A binary operator between components.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Operator {
    /// `.`
    Multiply,
    /// `/`
    Divide,
}

/// One operand of a term.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Component {
    /// An optional prefix, a unit atom, an optional exponent, and an
    /// optional trailing annotation, e.g. `mm2{x}`.
    Unit {
        /// The prefix's case-sensitive code.
        prefix: Option<String>,
        /// The atom's case-sensitive code.
        atom: String,
        /// The exponent as written; `None` means 1.
        exponent: Option<i32>,
        /// A trailing annotation, without braces.
        annotation: Option<String>,
    },
    /// A positive integer, with an optional trailing annotation, e.g.
    /// `100{WBC}` (spec/02 rule 7).
    Number {
        /// The decimal digits as written.
        digits: String,
        /// A trailing annotation, without braces.
        annotation: Option<String>,
    },
    /// An annotation on its own, which means the unity 1 (spec/02 rule 6).
    Annotation(String),
    /// A parenthesized term, with an optional trailing annotation.
    Group {
        /// The term inside the parentheses.
        term: Box<Term>,
        /// A trailing annotation, without braces.
        annotation: Option<String>,
    },
}

impl fmt::Display for Expression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.leading_slash {
            f.write_str("/")?;
        }
        self.term.fmt(f)
    }
}

impl fmt::Display for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.first.fmt(f)?;
        for (operator, component) in &self.rest {
            operator.fmt(f)?;
            component.fmt(f)?;
        }
        Ok(())
    }
}

impl fmt::Display for Operator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Operator::Multiply => ".",
            Operator::Divide => "/",
        })
    }
}

fn write_annotation(f: &mut fmt::Formatter<'_>, annotation: Option<&String>) -> fmt::Result {
    match annotation {
        Some(text) => write!(f, "{{{text}}}"),
        None => Ok(()),
    }
}

impl fmt::Display for Component {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Component::Unit {
                prefix,
                atom,
                exponent,
                annotation,
            } => {
                if let Some(prefix) = prefix {
                    f.write_str(prefix)?;
                }
                f.write_str(atom)?;
                if let Some(exponent) = exponent {
                    write!(f, "{exponent}")?;
                }
                write_annotation(f, annotation.as_ref())
            }
            Component::Number { digits, annotation } => {
                f.write_str(digits)?;
                write_annotation(f, annotation.as_ref())
            }
            Component::Annotation(text) => write!(f, "{{{text}}}"),
            Component::Group { term, annotation } => {
                write!(f, "({term})")?;
                write_annotation(f, annotation.as_ref())
            }
        }
    }
}

impl std::str::FromStr for Expression {
    type Err = crate::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        crate::ucum()?.parse(s)
    }
}
