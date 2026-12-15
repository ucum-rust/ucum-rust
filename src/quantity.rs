//! A measured value with its unit.

use std::fmt;

/// A number with a UCUM unit expression, e.g. `35.5 km/h`.
///
/// A `Quantity` does not check its unit when built with
/// [`Quantity::new`]; [`crate::Ucum::parse_quantity`] does.
#[derive(Debug, Clone, PartialEq)]
pub struct Quantity {
    /// The numeric value.
    pub value: f64,
    /// The unit, as a case-sensitive UCUM expression.
    pub unit: String,
}

impl Quantity {
    /// A quantity of `value` in `unit`.
    pub fn new(value: f64, unit: impl Into<String>) -> Quantity {
        Quantity {
            value,
            unit: unit.into(),
        }
    }
}

impl fmt::Display for Quantity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", crate::format_number(self.value), self.unit)
    }
}

impl std::str::FromStr for Quantity {
    type Err = crate::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        crate::ucum()?.parse_quantity(s)
    }
}
