//! A pair of units, read once, that converts many values.

use crate::error::Error;
use crate::semantics::{Failure, Magnitude, Value};
use crate::special::SpecialFunction;

/// The arithmetic between two commensurable units (spec/04 rule 7, spec/05
/// rule 2).
#[derive(Debug, Clone, Copy)]
pub(crate) enum Route {
    /// Both proper: one ratio, one rounding (spec/04 rule 8).
    Ratio(Magnitude),
    /// At least one special: through the canonical value.
    Special {
        source: Magnitude,
        decode: Option<(SpecialFunction, f64)>,
        encode: Option<(SpecialFunction, f64)>,
        /// One over the target's magnitude.
        inverse: Magnitude,
    },
}

impl Route {
    /// The units must be commensurable; this does not check.
    pub(crate) fn new(source: &Value, target: &Value) -> Result<Route, Failure> {
        if source.special.is_none() && target.special.is_none() {
            return Ok(Route::Ratio(source.magnitude.div(target.magnitude)?));
        }
        let function = |value: &Value| value.special.map(|(f, unit)| (f, unit.to_f64()));
        Ok(Route::Special {
            source: source.magnitude,
            decode: function(source),
            encode: function(target),
            inverse: Magnitude::ONE.div(target.magnitude)?,
        })
    }

    /// Infinite or NaN when the value is outside the units' range.
    pub(crate) fn apply(self, value: f64) -> f64 {
        match self {
            Route::Ratio(ratio) => ratio.scale(value),
            Route::Special {
                source,
                decode,
                encode,
                inverse,
            } => {
                let scaled = source.scale(value);
                let canonical = decode.map_or(scaled, |(f, unit)| f.to_canonical(scaled, unit));
                inverse
                    .scale(encode.map_or(canonical, |(f, unit)| f.from_canonical(canonical, unit)))
            }
        }
    }
}

/// Converts values from one unit to another, reading the units only once.
///
/// Make one with [`Ucum::converter`](crate::Ucum::converter) when there are
/// many values to convert. The results are exactly those of
/// [`Ucum::convert`](crate::Ucum::convert) (spec/04 rule 11).
///
/// ```
/// let to_celsius = ucum_core::ucum()?.converter("[degF]", "Cel")?;
/// let readings = [97.7, 98.6, 102.2];
/// let celsius = readings
///     .iter()
///     .map(|&f| to_celsius.convert(f))
///     .collect::<Result<Vec<f64>, _>>()?;
/// assert!((celsius[1] - 37.0).abs() < 1e-9);
/// # Ok::<(), ucum_core::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct Converter {
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) route: Route,
}

impl Converter {
    /// Convert one value.
    ///
    /// # Errors
    ///
    /// [`Error::NonFinite`] when the value or the result is infinite or NaN,
    /// for example the logarithm of a negative number.
    pub fn convert(&self, value: f64) -> Result<f64, Error> {
        finite(self.route, value, &self.from, &self.to)
    }

    /// The unit it converts from, as given.
    pub fn from_unit(&self) -> &str {
        &self.from
    }

    /// The unit it converts to, as given.
    pub fn to_unit(&self) -> &str {
        &self.to
    }
}

/// Convert a value, when it and the result are finite (spec/04 rule 7).
pub(crate) fn finite(route: Route, value: f64, from: &str, to: &str) -> Result<f64, Error> {
    if value.is_finite() {
        let result = route.apply(value);
        if result.is_finite() {
            return Ok(result);
        }
    }
    Err(Error::NonFinite {
        expression: format!("{value} {from} -> {to}"),
    })
}
