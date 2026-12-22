//! The crate's error type (spec/01 rule 5).

use std::fmt;

/// Why a [`crate::Generator`] could not be built.
///
/// Generation itself never fails: once a generator exists, every method
/// returns a value (spec/10 rule 8).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum FakeError {
    /// The UCUM table could not be loaded.
    Ucum(ucum_core::Error),
    /// The table has no ratio-scale unit that canonicalizes, so there is
    /// nothing to build expressions from.
    EmptyTable,
}

impl fmt::Display for FakeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FakeError::Ucum(error) => write!(f, "cannot load the UCUM table: {error}"),
            FakeError::EmptyTable => {
                write!(f, "the UCUM table has no proper units to generate from")
            }
        }
    }
}

impl std::error::Error for FakeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            FakeError::Ucum(error) => Some(error),
            FakeError::EmptyTable => None,
        }
    }
}

impl From<ucum_core::Error> for FakeError {
    fn from(error: ucum_core::Error) -> Self {
        FakeError::Ucum(error)
    }
}
