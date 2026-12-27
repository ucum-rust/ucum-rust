//! A pair of units, read once, that converts many values.

use crate::error::Error;
use crate::semantics::{Failure, Magnitude, Value};
use crate::special::SpecialFunction;

/// The arithmetic between two commensurable units (spec/04 rule 7, spec/05
/// rule 2).
#[derive(Debug, Clone, Copy)]
pub(crate) enum Route {
    /// Proper units or matching special functions and references.
    Ratio(Magnitude),
    /// A square-root scale still requires a nonnegative input.
    NonNegativeRatio(Magnitude),
    /// Square or take the root of the input, with all unit scales combined.
    Square(Magnitude),
    Root(Magnitude),
    /// Logarithmic levels with different references (spec/05 rule 2).
    Logarithmic {
        source: Magnitude,
        factor: f64,
        offset: f64,
        divisor: f64,
        inverse: Magnitude,
        slope: Magnitude,
    },
    /// At least one special: through the canonical value.
    Special {
        source: Magnitude,
        decode: Option<(SpecialFunction, Magnitude)>,
        encode: Option<(SpecialFunction, Magnitude)>,
        /// One over the target's magnitude.
        inverse: Magnitude,
    },
}

impl Route {
    /// The units must be commensurable; this does not check.
    pub(crate) fn new(source: &Value, target: &Value) -> Result<Route, Failure> {
        if source.special == target.special {
            let ratio = source.magnitude.div(target.magnitude)?;
            return match source.special {
                Some((SpecialFunction::Sqrt, _)) => Ok(Route::NonNegativeRatio(ratio)),
                _ => Ok(Route::Ratio(ratio)),
            };
        }
        // Keep powers of ten separate until after the square or root. The
        // canonical intermediate can be outside f64 even for ordinary results.
        match (source.special, target.special) {
            (Some((SpecialFunction::Sqrt, unit)), None) => {
                let scale = source.magnitude.mul(unit)?.div(target.magnitude)?;
                return Ok(Route::Square(scale.mul(source.magnitude)?));
            }
            (None, Some((SpecialFunction::Sqrt, unit))) => {
                let scale = source.magnitude.div(unit)?.sqrt();
                return Ok(Route::Root(scale.div(target.magnitude)?));
            }
            _ => {}
        }
        if let (Some((a, u)), Some((b, v))) = (source.special, target.special)
            && let (Some(k), Some(j)) = (a.log_factor(), b.log_factor())
        {
            let slope = source
                .magnitude
                .div(target.magnitude)?
                .mul(Magnitude::from_f64(k / j))?;
            let offset = u.log10() - v.log10();
            if offset == 0.0 {
                return Ok(Route::Ratio(slope));
            }
            return Ok(Route::Logarithmic {
                source: source.magnitude,
                factor: k,
                offset,
                divisor: j,
                inverse: Magnitude::ONE.div(target.magnitude)?,
                slope,
            });
        }
        Ok(Route::Special {
            source: source.magnitude,
            decode: source.special,
            encode: target.special,
            inverse: Magnitude::ONE.div(target.magnitude)?,
        })
    }

    /// Infinite or NaN when the value is outside the units' range.
    pub(crate) fn apply(self, value: f64) -> f64 {
        match self {
            Route::NonNegativeRatio(_) | Route::Square(_) | Route::Root(_) if value < 0.0 => {
                f64::NAN
            }
            Route::Square(scale) => scale.combine_values(value, value, false),
            Route::Root(scale) => scale.scale(value.sqrt()),
            Route::Ratio(ratio) | Route::NonNegativeRatio(ratio) => ratio.scale(value),
            Route::Logarithmic {
                source,
                factor,
                offset,
                divisor,
                inverse,
                slope,
            } => {
                // Subtract reference levels before rescaling so exact cancellation
                // survives. If the level overflows, the finite offset is negligible.
                let level = (source.scale(value) * factor + offset) / divisor;
                if level.is_finite() {
                    inverse.scale(level)
                } else {
                    slope.scale(value)
                }
            }
            Route::Special {
                source,
                decode,
                encode,
                inverse,
            } => {
                let scaled = source.scale(value);
                // Keep the reference powers in log space when the canonical
                // intermediate would overflow or underflow (spec/05 rule 2).
                let logarithmic =
                    |(f, unit): (SpecialFunction, Magnitude)| Some((f.log_factor()?, unit));
                let from_log = decode.and_then(logarithmic);
                let to_log = encode.and_then(logarithmic);
                let canonical =
                    decode.map_or(scaled, |(f, unit)| f.to_canonical(scaled, unit.to_f64()));
                if let Some((k, unit)) = from_log
                    && encode.is_none()
                    && scaled.is_finite()
                    && (!canonical.is_normal() || !(canonical / unit.to_f64()).is_normal())
                {
                    return 10f64.powf(scaled * k + (unit.log10() + inverse.log10()));
                }
                if let Some((k, unit)) = to_log
                    && decode.is_none()
                    && value > 0.0
                    && (!scaled.is_normal() || !(scaled / unit.to_f64()).is_normal())
                {
                    return inverse.scale((value.log10() + (source.log10() - unit.log10())) / k);
                }
                inverse.scale(encode.map_or(canonical, |(f, unit)| {
                    f.from_canonical(canonical, unit.to_f64())
                }))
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
