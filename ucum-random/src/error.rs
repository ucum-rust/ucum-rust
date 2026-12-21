//! The crate's error type (spec/01 rule 5).

use std::fmt;

/// Why a [`crate::Generator`] could not be built.
///
/// Generation itself never fails: once a generator exists, every method
/// returns a value (spec/10 rule 8).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum RandomError {
    /// The UCUM table could not be loaded.
    Ucum(ucum_rust::Error),
    /// The table has no ratio-scale unit that canonicalizes, so there is
    /// nothing to build expressions from.
    EmptyTable,
}

impl fmt::Display for RandomError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RandomError::Ucum(error) => write!(f, "cannot load the UCUM table: {error}"),
            RandomError::EmptyTable => {
                write!(f, "the UCUM table has no proper units to generate from")
            }
        }
    }
}

impl std::error::Error for RandomError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            RandomError::Ucum(error) => Some(error),
            RandomError::EmptyTable => None,
        }
    }
}

impl From<ucum_rust::Error> for RandomError {
    fn from(error: ucum_rust::Error) -> Self {
        RandomError::Ucum(error)
    }
}
