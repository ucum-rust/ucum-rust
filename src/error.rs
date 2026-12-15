//! Error types. Every public error enum is `#[non_exhaustive]` and
//! implements `Display` and `std::error::Error` by hand (spec/01 rule 5).

use std::fmt;

pub use crate::xml::XmlError;

/// Why a unit expression is not valid UCUM syntax, or names a unit or
/// prefix that does not exist (spec/02, spec/03).
///
/// Every `position` is a byte offset into the expression.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
    /// The expression is empty (spec/02 rule 2).
    Empty,
    /// A character outside the printable ASCII range 33–126, or one that
    /// cannot appear where it does (spec/02 rule 1).
    InvalidCharacter {
        /// Byte offset.
        position: usize,
        /// The offending character.
        character: char,
    },
    /// An operator, an opening parenthesis, or the end of input where a
    /// unit, number, annotation, or parenthesized term was required.
    MissingComponent {
        /// Byte offset.
        position: usize,
    },
    /// An operator directly after another operator, after `(`, or a
    /// `/` that is not the very first character (spec/02 rule 4).
    UnexpectedOperator {
        /// Byte offset.
        position: usize,
        /// The operator found: `.` or `/`.
        operator: char,
    },
    /// Two components with no `.` or `/` between them, for example
    /// `ug(8.h)`, `{a}{b}`, or `{a}rad` (spec/02 rule 5).
    MissingOperator {
        /// Byte offset.
        position: usize,
    },
    /// A `)` that closes nothing.
    UnmatchedParenthesis {
        /// Byte offset.
        position: usize,
    },
    /// A `(` that is never closed.
    UnclosedParenthesis {
        /// Byte offset of the `(`.
        position: usize,
    },
    /// A `[` that is never closed.
    UnclosedBracket {
        /// Byte offset of the `[`.
        position: usize,
    },
    /// A `{` that is never closed.
    UnclosedAnnotation {
        /// Byte offset of the `{`.
        position: usize,
    },
    /// A `{` inside an annotation (spec/02 rule 6).
    NestedAnnotation {
        /// Byte offset.
        position: usize,
    },
    /// The symbol is neither a unit atom nor a prefix followed by a metric
    /// unit atom (spec/03 rule 1).
    UnknownUnit {
        /// Byte offset of the symbol.
        position: usize,
        /// The symbol as written, without any exponent.
        symbol: String,
    },
    /// A prefix in front of a unit atom that is not metric (spec/03 rule 3).
    PrefixOnNonMetricUnit {
        /// Byte offset of the symbol.
        position: usize,
        /// The prefix code.
        prefix: String,
        /// The unit atom code.
        atom: String,
    },
    /// A factor must be positive (spec/02 rule 7).
    ZeroFactor {
        /// Byte offset of the first zero.
        position: usize,
    },
    /// A number written with a sign; numbers in UCUM are unsigned
    /// (spec/02 rule 7).
    SignedNumber {
        /// Byte offset.
        position: usize,
        /// The symbol as written.
        symbol: String,
    },
    /// An exponent that does not fit in an `i32` (spec/02 rule 8).
    InvalidExponent {
        /// Byte offset of the symbol.
        position: usize,
        /// The symbol as written.
        symbol: String,
    },
    /// Parentheses nested more deeply than the parser allows (spec/02 rule 9).
    TooDeep {
        /// Byte offset.
        position: usize,
    },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "the unit expression is empty"),
            ParseError::InvalidCharacter {
                position,
                character,
            } => write!(
                f,
                "invalid character {character:?} at position {position}: UCUM uses printable ASCII only, with no spaces"
            ),
            ParseError::MissingComponent { position } => write!(
                f,
                "expected a unit, number, annotation, or parenthesized term at position {position}"
            ),
            ParseError::UnexpectedOperator { position, operator } => write!(
                f,
                "unexpected operator {operator:?} at position {position}: an operator must sit between two terms (only a leading '/' may start the whole expression)"
            ),
            ParseError::MissingOperator { position } => {
                write!(f, "missing '.' or '/' operator at position {position}")
            }
            ParseError::UnmatchedParenthesis { position } => {
                write!(f, "')' at position {position} closes nothing")
            }
            ParseError::UnclosedParenthesis { position } => {
                write!(f, "'(' at position {position} is never closed")
            }
            ParseError::UnclosedBracket { position } => {
                write!(f, "'[' at position {position} is never closed")
            }
            ParseError::UnclosedAnnotation { position } => {
                write!(f, "'{{' at position {position} is never closed")
            }
            ParseError::NestedAnnotation { position } => write!(
                f,
                "'{{' at position {position} is inside an annotation; annotations cannot nest"
            ),
            ParseError::UnknownUnit { position, symbol } => {
                write!(f, "unknown unit {symbol:?} at position {position}")
            }
            ParseError::PrefixOnNonMetricUnit {
                position,
                prefix,
                atom,
            } => write!(
                f,
                "prefix {prefix:?} at position {position} cannot apply to {atom:?}, which is not a metric unit"
            ),
            ParseError::ZeroFactor { position } => {
                write!(
                    f,
                    "zero at position {position}: a unit factor must be positive"
                )
            }
            ParseError::SignedNumber { position, symbol } => write!(
                f,
                "{symbol:?} at position {position}: a number in a unit expression has no sign"
            ),
            ParseError::InvalidExponent { position, symbol } => write!(
                f,
                "{symbol:?} at position {position}: the exponent is out of range"
            ),
            ParseError::TooDeep { position } => {
                write!(f, "parentheses nested too deeply at position {position}")
            }
        }
    }
}

impl std::error::Error for ParseError {}

/// How a special unit (one on a non-ratio scale, such as `Cel` or `B[SPL]`)
/// was used in a way UCUM does not define (spec/05 rule 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SpecialUnitMisuse {
    /// Raised to a power other than 1.
    Exponent,
    /// Divided into something, or inverted by a leading `/`.
    Inverted,
    /// More than one special unit in the same expression.
    Multiple,
    /// Multiplied or divided by a unit that has a dimension.
    WithDimensionedUnit,
    /// Asked for a canonical ratio-scale form, which special units lack.
    NoRatioScale,
}

impl fmt::Display for SpecialUnitMisuse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            SpecialUnitMisuse::Exponent => "a special unit cannot be raised to a power",
            SpecialUnitMisuse::Inverted => "a special unit cannot be inverted or divided into",
            SpecialUnitMisuse::Multiple => "an expression can contain at most one special unit",
            SpecialUnitMisuse::WithDimensionedUnit => {
                "a special unit can only be scaled by a prefix, a number, or a dimensionless unit"
            }
            SpecialUnitMisuse::NoRatioScale => {
                "a special unit is not on a ratio scale, so it has no canonical multiple; convert values instead"
            }
        })
    }
}

/// Why the essence table could not be loaded (spec/07).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EssenceError {
    /// The document is not well-formed XML.
    Xml(XmlError),
    /// The root element is not `<root>`.
    UnexpectedRoot(String),
    /// A required attribute or child element is absent.
    Missing {
        /// The element that lacks it, with its code when known.
        element: String,
        /// The attribute or child that is missing.
        field: &'static str,
    },
    /// A numeric value does not parse as a finite number.
    InvalidNumber {
        /// The element's code.
        code: String,
        /// The text that failed to parse.
        text: String,
    },
    /// Two prefixes or two atoms share a case-sensitive code.
    DuplicateCode(String),
    /// A unit's definition is not a valid unit expression.
    InvalidDefinition {
        /// The unit's code.
        code: String,
        /// Why its definition failed.
        reason: String,
    },
    /// Unit definitions refer to each other in a cycle.
    Cycle(String),
    /// A special unit names a function this crate does not implement.
    UnknownFunction {
        /// The unit's code.
        code: String,
        /// The function name.
        function: String,
    },
}

impl fmt::Display for EssenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EssenceError::Xml(e) => write!(f, "essence table: {e}"),
            EssenceError::UnexpectedRoot(name) => {
                write!(f, "essence table: expected <root>, found <{name}>")
            }
            EssenceError::Missing { element, field } => {
                write!(f, "essence table: {element} has no {field}")
            }
            EssenceError::InvalidNumber { code, text } => {
                write!(f, "essence table: {code} has an invalid number {text:?}")
            }
            EssenceError::DuplicateCode(code) => {
                write!(f, "essence table: code {code:?} is defined twice")
            }
            EssenceError::InvalidDefinition { code, reason } => {
                write!(
                    f,
                    "essence table: the definition of {code} is invalid: {reason}"
                )
            }
            EssenceError::Cycle(code) => {
                write!(f, "essence table: the definition of {code} is circular")
            }
            EssenceError::UnknownFunction { code, function } => write!(
                f,
                "essence table: {code} uses the unsupported special function {function:?}"
            ),
        }
    }
}

impl std::error::Error for EssenceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            EssenceError::Xml(e) => Some(e),
            _ => None,
        }
    }
}

impl From<XmlError> for EssenceError {
    fn from(e: XmlError) -> Self {
        EssenceError::Xml(e)
    }
}

/// Any failure of this crate's public API.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The unit expression is not valid (spec/02, spec/03).
    Parse {
        /// The expression as given.
        expression: String,
        /// What was wrong with it.
        error: ParseError,
    },
    /// The embedded or supplied essence table failed to load (spec/07).
    Essence(EssenceError),
    /// The two units measure different kinds of quantity (spec/04 rule 6).
    NotCommensurable {
        /// The source expression.
        from: String,
        /// The target expression.
        to: String,
        /// The source's canonical dimension, e.g. `m.s-1`.
        from_dimension: String,
        /// The target's canonical dimension.
        to_dimension: String,
    },
    /// A special unit was used in a way UCUM does not define (spec/05).
    SpecialUnit {
        /// The expression as given.
        expression: String,
        /// The misuse.
        misuse: SpecialUnitMisuse,
    },
    /// An exponent overflowed while combining unit terms (spec/04 rule 3).
    ExponentOverflow {
        /// The expression as given.
        expression: String,
    },
    /// A calculation produced infinity or NaN, e.g. converting to a unit
    /// with a zero factor such as `0.m` (spec/04 rule 8).
    NonFinite {
        /// The expression involved.
        expression: String,
    },
    /// A quantity's numeric part did not parse (spec/04 rule 10).
    InvalidNumber(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Parse { expression, error } => {
                write!(f, "invalid unit {expression:?}: {error}")
            }
            Error::Essence(e) => e.fmt(f),
            Error::NotCommensurable {
                from,
                to,
                from_dimension,
                to_dimension,
            } => write!(
                f,
                "cannot convert {from:?} to {to:?}: dimensions differ ({from_dimension} vs {to_dimension})"
            ),
            Error::SpecialUnit { expression, misuse } => {
                write!(f, "{expression:?}: {misuse}")
            }
            Error::ExponentOverflow { expression } => {
                write!(f, "{expression:?}: an exponent is out of range")
            }
            Error::NonFinite { expression } => {
                write!(f, "{expression:?}: the result is not a finite number")
            }
            Error::InvalidNumber(text) => write!(f, "invalid number {text:?}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Parse { error, .. } => Some(error),
            Error::Essence(e) => Some(e),
            _ => None,
        }
    }
}

impl From<EssenceError> for Error {
    fn from(e: EssenceError) -> Self {
        Error::Essence(e)
    }
}
