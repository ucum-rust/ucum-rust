//! Evaluation of an expression to a magnitude and a dimension vector
//! (spec/04), including the rules for special units (spec/05) and
//! arbitrary units (spec/06).

use std::collections::BTreeMap;
use std::fmt;

use crate::ast::{Component, Expression, Operator, Term};
use crate::error::{EssenceError, SpecialUnitMisuse};
use crate::special::SpecialFunction;

/// Exponents keyed by base-unit code, or by arbitrary-unit code for
/// arbitrary units (spec/04 rule 4, spec/06 rule 1). Zero exponents are
/// never stored, so equal maps mean equal dimensions.
pub(crate) type Dims = BTreeMap<String, i32>;

/// A positive scale factor kept as %%mantissa × 10^exponent%%, so that the
/// decimal factors UCUM is built from (prefixes, %%10*%%, values such as
/// %%254e-2%% or %%0.3048%%) combine without rounding until the final
/// conversion to %%f64%% (spec/04 rule 8).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Magnitude {
    mantissa: f64,
    exponent: i32,
}

/// The largest power of ten an %%f64%% holds exactly.
const EXACT_POWER: i32 = 22;

impl Magnitude {
    pub(crate) const ONE: Magnitude = Magnitude {
        mantissa: 1.0,
        exponent: 0,
    };

    pub(crate) fn from_f64(value: f64) -> Magnitude {
        Magnitude {
            mantissa: value,
            exponent: 0,
        }
    }

    /// Read decimal text such as %%1e-3%%, %%254e-2%%, %%0.3048%%, or %%1000%%.
    /// Text with more significant digits than an %%f64%% holds is read as a
    /// plain %%f64%%; text that is not a number gives NaN.
    pub(crate) fn from_decimal(text: &str) -> Magnitude {
        let text = text.trim();
        let (mantissa_text, exponent) = match text.split_once(['e', 'E']) {
            Some((m, e)) => (m, e.parse::<i32>().ok()),
            None => (text, Some(0)),
        };
        let (int_part, frac_part) = mantissa_text.split_once('.').unwrap_or((mantissa_text, ""));
        let digits = format!("{int_part}{frac_part}");
        let significant = digits.trim_start_matches(['0', '+', '-']).len();
        let exact = exponent.and_then(|e| {
            let shift = i32::try_from(frac_part.len()).ok()?;
            let e = e.checked_sub(shift)?;
            let m = digits.parse::<f64>().ok()?;
            (significant <= 15 && digits.bytes().all(|b| b.is_ascii_digit())).then_some(Magnitude {
                mantissa: m,
                exponent: e,
            })
        });
        exact.unwrap_or_else(|| Magnitude::from_f64(text.parse::<f64>().unwrap_or(f64::NAN)))
    }

    pub(crate) fn to_f64(self) -> f64 {
        let Magnitude { mantissa, exponent } = self;
        if exponent == 0 {
            mantissa
        } else if (1..=EXACT_POWER).contains(&exponent) {
            mantissa * 10f64.powi(exponent)
        } else if (-EXACT_POWER..0).contains(&exponent) {
            mantissa / 10f64.powi(exponent.saturating_neg())
        } else {
            // Beyond 10^22 no power of ten is exact; let the decimal reader
            // round m × 10^e once, correctly.
            format!("{mantissa}e{exponent}")
                .parse::<f64>()
                .unwrap_or_else(|_| mantissa * 10f64.powi(exponent))
        }
    }

    pub(crate) fn mul(self, other: Magnitude) -> Result<Magnitude, Failure> {
        Ok(Magnitude {
            mantissa: self.mantissa * other.mantissa,
            exponent: self
                .exponent
                .checked_add(other.exponent)
                .ok_or(Failure::Overflow)?,
        })
    }

    pub(crate) fn div(self, other: Magnitude) -> Result<Magnitude, Failure> {
        Ok(Magnitude {
            mantissa: self.mantissa / other.mantissa,
            exponent: self
                .exponent
                .checked_sub(other.exponent)
                .ok_or(Failure::Overflow)?,
        })
    }

    pub(crate) fn powi(self, n: i32) -> Result<Magnitude, Failure> {
        Ok(Magnitude {
            mantissa: self.mantissa.powi(n),
            exponent: self.exponent.checked_mul(n).ok_or(Failure::Overflow)?,
        })
    }

    /// %%value × self%%, rounding once at the end.
    pub(crate) fn scale(self, value: f64) -> f64 {
        Magnitude {
            mantissa: value * self.mantissa,
            exponent: self.exponent,
        }
        .to_f64()
    }
}

/// The canonical meaning of one atom, computed once when the table loads.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AtomValue {
    /// For a proper unit, its canonical magnitude. For a special unit, the
    /// canonical magnitude of its function's proper unit.
    pub(crate) magnitude: Magnitude,
    pub(crate) dims: Dims,
    pub(crate) special: Option<SpecialFunction>,
}

/// The value of an evaluated expression.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Value {
    /// For a proper unit, the canonical magnitude. For a special unit, the
    /// scale α: the product of its prefix, numbers, and dimensionless
    /// units (spec/05 rule 2).
    pub(crate) magnitude: Magnitude,
    pub(crate) dims: Dims,
    /// The special function and its proper unit's canonical magnitude.
    pub(crate) special: Option<(SpecialFunction, Magnitude)>,
}

impl Value {
    fn unity() -> Value {
        Value {
            magnitude: Magnitude::ONE,
            dims: Dims::new(),
            special: None,
        }
    }
}

/// Why evaluation failed.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Failure {
    Special(SpecialUnitMisuse),
    Overflow,
    Essence(EssenceError),
}

/// Where evaluation gets atom and prefix values from: the finished
/// registry, or the resolver that builds it.
pub(crate) trait Source {
    fn atom_value(&mut self, code: &str) -> Result<AtomValue, Failure>;
    fn prefix_value(&self, code: &str) -> Magnitude;
}

pub(crate) fn evaluate(expression: &Expression, source: &mut dyn Source) -> Result<Value, Failure> {
    let mut acc = component(&expression.term.first, source)?;
    // A leading solidus inverts the component directly after it
    // (spec/02 rule 4); the rest of the term then follows left to right.
    if expression.leading_slash {
        acc = combine(Value::unity(), acc, Operator::Divide)?;
    }
    fold(acc, &expression.term.rest, source)
}

fn term(term: &Term, source: &mut dyn Source) -> Result<Value, Failure> {
    let first = component(&term.first, source)?;
    fold(first, &term.rest, source)
}

fn fold(
    mut acc: Value,
    rest: &[(Operator, Component)],
    source: &mut dyn Source,
) -> Result<Value, Failure> {
    for (operator, next) in rest {
        let rhs = component(next, source)?;
        acc = combine(acc, rhs, *operator)?;
    }
    Ok(acc)
}

fn component(component: &Component, source: &mut dyn Source) -> Result<Value, Failure> {
    match component {
        Component::Unit {
            prefix,
            atom,
            exponent,
            ..
        } => {
            let value = source.atom_value(atom)?;
            let prefix = prefix
                .as_deref()
                .map_or(Magnitude::ONE, |code| source.prefix_value(code));
            let exponent = exponent.unwrap_or(1);
            if let Some(function) = value.special {
                if exponent != 1 {
                    return Err(Failure::Special(SpecialUnitMisuse::Exponent));
                }
                return Ok(Value {
                    magnitude: prefix,
                    dims: value.dims,
                    special: Some((function, value.magnitude)),
                });
            }
            // The exponent applies to the prefix too: cm3 is 1e-6 m3
            // (spec/04 rule 3).
            Ok(Value {
                magnitude: prefix.mul(value.magnitude)?.powi(exponent)?,
                dims: power(&value.dims, exponent)?,
                special: None,
            })
        }
        Component::Number { digits, .. } => Ok(Value {
            magnitude: Magnitude::from_decimal(digits),
            dims: Dims::new(),
            special: None,
        }),
        Component::Annotation(_) => Ok(Value::unity()),
        Component::Group { term: inner, .. } => term(inner, source),
    }
}

fn power(dims: &Dims, exponent: i32) -> Result<Dims, Failure> {
    let mut out = Dims::new();
    if exponent == 0 {
        return Ok(out);
    }
    for (key, value) in dims {
        let raised = value.checked_mul(exponent).ok_or(Failure::Overflow)?;
        out.insert(key.clone(), raised);
    }
    Ok(out)
}

fn accumulate(into: &mut Dims, from: &Dims, negate: bool) -> Result<(), Failure> {
    for (key, value) in from {
        let delta = if negate {
            value.checked_neg().ok_or(Failure::Overflow)?
        } else {
            *value
        };
        let current = into.get(key).copied().unwrap_or(0);
        let sum = current.checked_add(delta).ok_or(Failure::Overflow)?;
        if sum == 0 {
            into.remove(key);
        } else {
            into.insert(key.clone(), sum);
        }
    }
    Ok(())
}

/// Multiply or divide two values (spec/04 rule 2, spec/05 rule 3).
pub(crate) fn combine(a: Value, b: Value, operator: Operator) -> Result<Value, Failure> {
    let divide = operator == Operator::Divide;
    let magnitude = if divide {
        a.magnitude.div(b.magnitude)?
    } else {
        a.magnitude.mul(b.magnitude)?
    };
    match (a.special, b.special) {
        (Some(_), Some(_)) => Err(Failure::Special(SpecialUnitMisuse::Multiple)),
        (None, Some(_)) if divide => Err(Failure::Special(SpecialUnitMisuse::Inverted)),
        (Some(special), None) => {
            if b.dims.is_empty() {
                Ok(Value {
                    magnitude,
                    dims: a.dims,
                    special: Some(special),
                })
            } else {
                Err(Failure::Special(SpecialUnitMisuse::WithDimensionedUnit))
            }
        }
        (None, Some(special)) => {
            if a.dims.is_empty() {
                Ok(Value {
                    magnitude,
                    dims: b.dims,
                    special: Some(special),
                })
            } else {
                Err(Failure::Special(SpecialUnitMisuse::WithDimensionedUnit))
            }
        }
        (None, None) => {
            let mut dims = a.dims;
            accumulate(&mut dims, &b.dims, divide)?;
            Ok(Value {
                magnitude,
                dims,
                special: None,
            })
        }
    }
}

/// Write a dimension map as a UCUM expression: codes in sorted order,
/// joined by `.`, each followed by its exponent unless that is 1;
/// `1` for no dimension (spec/04 rule 5).
pub(crate) fn dims_to_string(dims: &Dims) -> String {
    if dims.is_empty() {
        return "1".to_string();
    }
    let parts: Vec<String> = dims
        .iter()
        .map(|(code, exponent)| {
            if *exponent == 1 {
                code.clone()
            } else {
                format!("{code}{exponent}")
            }
        })
        .collect();
    parts.join(".")
}

/// A unit reduced to canonical form: a magnitude times a product of base
/// units (and arbitrary units) raised to integer powers (spec/04 rule 4).
///
/// `Display` writes the magnitude and the unit, e.g. `0.0254 m`.
#[derive(Debug, Clone, PartialEq)]
pub struct Canonical {
    pub(crate) magnitude: Magnitude,
    pub(crate) dims: Dims,
}

impl Canonical {
    /// The canonical magnitude: how many canonical units one of the
    /// original unit is.
    pub fn magnitude(&self) -> f64 {
        self.magnitude.to_f64()
    }

    /// The canonical unit as a UCUM expression, e.g. `g.m-1.s-2`;
    /// `1` when dimensionless.
    pub fn unit(&self) -> String {
        dims_to_string(&self.dims)
    }

    /// Each base or arbitrary unit code with its exponent, in sorted code
    /// order. Codes with a zero exponent are absent.
    pub fn exponents(&self) -> impl Iterator<Item = (&str, i32)> {
        self.dims
            .iter()
            .map(|(code, exponent)| (code.as_str(), *exponent))
    }

    /// Whether the unit has no dimension at all (a pure number).
    pub fn is_dimensionless(&self) -> bool {
        self.dims.is_empty()
    }
}

impl fmt::Display for Canonical {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {}",
            crate::format_number(self.magnitude()),
            self.unit()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_magnitudes_stay_exact() {
        let inch = Magnitude::from_decimal("254e-2")
            .mul(Magnitude::from_decimal("1e-2"))
            .unwrap();
        assert_eq!(inch.to_f64(), 0.0254);
        let foot = Magnitude::from_decimal("12").mul(inch).unwrap();
        assert_eq!(foot.div(inch).unwrap().to_f64(), 12.0);
        assert_eq!(Magnitude::from_decimal("0.3048").to_f64(), 0.3048);
        assert_eq!(Magnitude::from_decimal("1e-3").scale(6.3), 0.0063);
        assert_eq!(Magnitude::from_decimal("1e24").to_f64(), 1e24);
        assert_eq!(Magnitude::from_decimal("1e-30").to_f64(), 1e-30);
        assert!(Magnitude::from_decimal("x").to_f64().is_nan());
        let pi = Magnitude::from_decimal(
            "3.1415926535897932384626433832795028841971693993751058209749445923",
        );
        assert_eq!(pi.to_f64(), std::f64::consts::PI);
    }

    #[test]
    fn exponent_overflow_is_an_error() {
        let big = Magnitude {
            mantissa: 1.0,
            exponent: i32::MAX,
        };
        assert_eq!(big.mul(big), Err(Failure::Overflow));
        assert_eq!(big.powi(2), Err(Failure::Overflow));
        assert_eq!(
            Magnitude {
                mantissa: 1.0,
                exponent: i32::MIN
            }
            .div(big),
            Err(Failure::Overflow)
        );
    }

    #[test]
    fn dimension_strings() {
        assert_eq!(dims_to_string(&Dims::new()), "1");
        let dims = Dims::from([("m".to_string(), 1), ("s".to_string(), -2)]);
        assert_eq!(dims_to_string(&dims), "m.s-2");
    }
}
