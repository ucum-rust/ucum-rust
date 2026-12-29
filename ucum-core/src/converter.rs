//! A pair of units, read once, that converts many values.

use crate::error::Error;
use crate::semantics::{Failure, Magnitude, Value};
use crate::special::SpecialFunction;

#[derive(Debug, Clone, Copy)]
pub(crate) struct TemperatureScale {
    degrees_per_five_kelvins: f64,
    freezing: f64,
    absolute_zero: f64,
}

impl TemperatureScale {
    // Proper units already include their conversion to kelvins in the scale.
    // Custom references still use the general special-function route.
    fn standard(special: Option<(SpecialFunction, Magnitude)>) -> Option<Self> {
        let Some((f, unit)) = special else {
            return Some(Self {
                degrees_per_five_kelvins: 5.0,
                freezing: 273.15,
                absolute_zero: 0.0,
            });
        };
        let (degrees, freezing) = match f {
            SpecialFunction::Celsius => (5.0, 0.0),
            SpecialFunction::Fahrenheit => (9.0, 32.0),
            SpecialFunction::Reaumur => (4.0, 0.0),
            _ => return None,
        };
        (unit.to_f64().to_bits() == (5.0_f64 / degrees).to_bits()).then(|| Self {
            degrees_per_five_kelvins: degrees,
            freezing,
            absolute_zero: f.from_canonical(0.0, 1.0),
        })
    }

    fn midpoint(self) -> f64 {
        self.absolute_zero.midpoint(self.freezing)
    }

    fn convert(self, value: f64, target: Self, inverse: Magnitude) -> f64 {
        // Measure from the nearer fixed point so cancellation cannot erase
        // small differences. At the switch either formula can round past
        // its neighbor, so map the midpoint directly (spec/05 rule 2).
        let (delta, offset) = match value.total_cmp(&self.midpoint()) {
            std::cmp::Ordering::Less => (value - self.absolute_zero, target.absolute_zero),
            std::cmp::Ordering::Greater => (value - self.freezing, target.freezing),
            std::cmp::Ordering::Equal => return inverse.scale(target.midpoint()),
        };
        let from = self.degrees_per_five_kelvins;
        let to = target.degrees_per_five_kelvins;
        let relative = if from >= to {
            delta * (to / from)
        } else {
            delta / (from / to)
        };
        if relative.is_finite() {
            inverse.scale(relative + offset)
        } else {
            // The offset is negligible here, but the target scale can still
            // bring the result back into range.
            inverse.combine_values(delta, from / to, true)
        }
    }
}

// A proper unit already includes its reference magnitude in its scale.
fn temperature_reference(special: Option<(SpecialFunction, Magnitude)>) -> Option<Magnitude> {
    use SpecialFunction::{Celsius, Fahrenheit, Reaumur};
    match special {
        None => Some(Magnitude::ONE),
        Some((Celsius | Fahrenheit | Reaumur, unit)) => Some(unit),
        _ => None,
    }
}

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
    /// Temperature differences from a common fixed point.
    Temperature {
        source: Magnitude,
        inverse: Magnitude,
        from: TemperatureScale,
        to: TemperatureScale,
        shared_zero_ratio: Option<Magnitude>,
    },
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
        if let (Some(from), Some(to)) = (
            TemperatureScale::standard(source.special),
            TemperatureScale::standard(target.special),
        ) {
            // Celsius and Réaumur share a zero. Cancel large or tiny unit
            // scales before applying the ratio to the input.
            let shared_zero_ratio = if from.freezing == 0.0 && to.freezing == 0.0 {
                let ratio = to.degrees_per_five_kelvins / from.degrees_per_five_kelvins;
                let scale = source.magnitude.div(target.magnitude)?;
                let combined = scale.mul(Magnitude::from_f64(ratio))?;
                // A target this small cannot represent temperatures near
                // the midpoint. Avoid negating a possible i32::MIN exponent.
                if target.magnitude.to_f64() == 0.0 {
                    return Ok(Route::Ratio(combined));
                }
                Some(combined)
            } else {
                None
            };
            return Ok(Route::Temperature {
                source: source.magnitude,
                inverse: Magnitude::ONE.div(target.magnitude)?,
                from,
                to,
                shared_zero_ratio,
            });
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
            // A target this small can only represent tiny angles where tan(x)
            // and atan(x) equal x. Combine scales directly and avoid negating
            // a possible i32::MIN exponent.
            (Some((SpecialFunction::TanTimes100, _)), None) if target.magnitude.to_f64() == 0.0 => {
                let ratio = source
                    .magnitude
                    .div(target.magnitude)?
                    .div(Magnitude::from_decimal("100"))?;
                return Ok(Route::Ratio(ratio));
            }
            (None, Some((SpecialFunction::TanTimes100, _))) if target.magnitude.to_f64() == 0.0 => {
                let ratio = source
                    .magnitude
                    .div(target.magnitude)?
                    .mul(Magnitude::from_decimal("100"))?;
                return Ok(Route::Ratio(ratio));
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
            Route::Temperature {
                source,
                inverse,
                from,
                to,
                shared_zero_ratio,
            } => {
                let scaled = source.scale(value);
                // Use the combined ratio near the shared zero and whenever
                // the intermediate scale overflows. Below the midpoint,
                // measuring from absolute zero keeps that point exact too.
                if let Some(ratio) = shared_zero_ratio
                    && (scaled > from.midpoint() || !scaled.is_finite())
                {
                    let result = ratio.scale(value);
                    // Combining scales changes the rounding order. Keep the
                    // upper branch on its side of the scaled midpoint.
                    return if scaled.is_finite() && scaled < 0.0 {
                        result.max(inverse.scale(to.midpoint()))
                    } else {
                        result
                    };
                }
                from.convert(scaled, to, inverse)
            }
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
                // At subnormal arguments tan(x) and atan(x) round to x.
                // Apply the scales together before rounding the tiny angle.
                if scaled.abs() < 100.0 * f64::MIN_POSITIVE
                    && let Ok(ratio) = source.mul(inverse)
                {
                    match (decode, encode) {
                        (Some((SpecialFunction::TanTimes100, _)), None) => {
                            return ratio.combine_values(value, 100.0, true);
                        }
                        (None, Some((SpecialFunction::TanTimes100, _))) => {
                            return ratio.combine_values(value, 100.0, false);
                        }
                        _ => {}
                    }
                }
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
                let result = encode.map_or(canonical, |(f, unit)| {
                    f.from_canonical(canonical, unit.to_f64())
                });
                if !result.is_finite()
                    && scaled.is_finite()
                    && let Some(u) = temperature_reference(decode)
                    && let Some(v) = temperature_reference(encode)
                    && let Ok(ratio) = u.div(v)
                {
                    // Converting through kelvins or dividing by the target
                    // reference can overflow before the final scale is applied.
                    let shifted = decode.map_or(scaled, |(f, _)| f.to_canonical(scaled, 1.0));
                    let relative = ratio.scale(shifted);
                    if relative.is_finite() {
                        return inverse.scale(
                            encode.map_or(relative, |(f, _)| f.from_canonical(relative, 1.0)),
                        );
                    }
                    // The target offset is below one ulp at this magnitude.
                    if let Ok(scale) = ratio.mul(inverse) {
                        return scale.scale(shifted);
                    }
                }
                inverse.scale(result)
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
