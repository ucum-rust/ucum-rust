//! Evaluation of an expression to a magnitude and a dimension vector
//! (spec/04), including the rules for special units (spec/05) and
//! arbitrary units (spec/06).

use std::collections::BTreeMap;
use std::fmt;

use crate::ast::{Component, Expression, Operator, Term};
use crate::error::{EssenceError, SpecialUnitMisuse};
use crate::registry::Ucum;
use crate::special::SpecialFunction;

/// Exponents keyed by base-unit code, or by arbitrary-unit code for
/// arbitrary units (spec/04 rule 4, spec/06 rule 1). Zero exponents are
/// never stored, so equal maps mean equal dimensions.
pub(crate) type Dims = BTreeMap<String, i32>;

/// A positive scale factor kept as `mantissa × 10^exponent`, so that the
/// decimal factors UCUM is built from (prefixes, `10*`, values such as
/// `254e-2` or `0.3048`) combine without rounding until the final
/// conversion to `f64` (spec/04 rule 8).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Magnitude {
    mantissa: f64,
    exponent: i32,
}

/// The largest power of ten an `f64` holds exactly.
const EXACT_POWER: i32 = 22;

fn is_zero(x: f64) -> bool {
    (x.to_bits() << 1) == 0
}

fn is_one(x: f64) -> bool {
    x.to_bits() == 1.0_f64.to_bits()
}

fn split_scientific(x: f64) -> Option<(f64, i32)> {
    // The shortest spelling of a subnormal can lose significant digits
    // once the exponent changes (e.g. 5e-324 scaled up by 10^324).
    let text = if x.is_subnormal() {
        format!("{x:.16e}")
    } else {
        format!("{x:e}")
    };
    let (mantissa, exponent) = text.split_once('e')?;
    Some((mantissa.parse().ok()?, exponent.parse().ok()?))
}

impl Magnitude {
    pub(crate) const ONE: Magnitude = Magnitude {
        mantissa: 1.0,
        exponent: 0,
    };

    fn normalize(mantissa: f64, exponent: i32) -> Result<Magnitude, Failure> {
        if !mantissa.is_finite() || is_zero(mantissa) || (1e-100..1e100).contains(&mantissa.abs()) {
            return Ok(Magnitude { mantissa, exponent });
        }
        let (m, shift) = split_scientific(mantissa).ok_or(Failure::Overflow)?;
        Ok(Magnitude {
            mantissa: m,
            exponent: exponent.checked_add(shift).ok_or(Failure::Overflow)?,
        })
    }

    pub(crate) fn is_zero(self) -> bool {
        is_zero(self.mantissa)
    }

    pub(crate) fn from_f64(value: f64) -> Magnitude {
        if value.is_finite()
            && !is_zero(value)
            && !(1e-100..1e100).contains(&value.abs())
            && let Some((mantissa, exponent)) = split_scientific(value)
        {
            return Magnitude { mantissa, exponent };
        }
        Magnitude {
            mantissa: value,
            exponent: 0,
        }
    }

    /// Read decimal text such as `1e-3`, `254e-2`, `0.3048`, or `1000`.
    /// Text with more significant digits than an `f64` holds rounds once;
    /// text that is not a number gives NaN.
    pub(crate) fn from_decimal(text: &str) -> Magnitude {
        let text = text.trim();
        let (mantissa_text, exponent) = match text.split_once(['e', 'E']) {
            Some((m, e)) => (m, e.parse::<i32>().ok()),
            None => (text, Some(0)),
        };
        let mantissa_text = mantissa_text.strip_prefix('+').unwrap_or(mantissa_text);
        let (int_part, frac_part) = mantissa_text.split_once('.').unwrap_or((mantissa_text, ""));
        let digits = format!("{int_part}{frac_part}");
        // Store powers of ten in the exponent. Keeping 10 as a mantissa
        // would make 10*400 overflow before it can cancel (spec/04 rule 8).
        let coefficient = digits.trim_end_matches('0');
        let exact = exponent.and_then(|e| {
            if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let sig = coefficient.trim_start_matches('0');
            if sig.is_empty() {
                return Some(Magnitude {
                    mantissa: 0.0,
                    exponent: 0,
                });
            }
            let zeros = i32::try_from(digits.len().saturating_sub(coefficient.len())).ok()?;
            let places = i32::try_from(frac_part.len()).ok()?;
            let base_exp = e.checked_add(zeros)?.checked_sub(places)?;
            if sig.len() <= 15 {
                Some(Magnitude {
                    mantissa: sig.parse().ok()?,
                    exponent: base_exp,
                })
            } else {
                let first = sig.get(..1)?;
                let rest = sig.get(1..)?;
                let mantissa: f64 = format!("{first}.{rest}").parse().ok()?;
                let shift = i32::try_from(rest.len()).ok()?;
                Some(Magnitude {
                    mantissa,
                    exponent: base_exp.checked_add(shift)?,
                })
            }
        });
        exact.unwrap_or_else(|| Magnitude::from_f64(text.parse::<f64>().unwrap_or(f64::NAN)))
    }

    pub(crate) fn log10(self) -> f64 {
        self.mantissa.log10() + f64::from(self.exponent)
    }

    /// Make the exponent even before halving it, including for negative powers.
    pub(crate) fn sqrt(self) -> Magnitude {
        let factor = if self.exponent % 2 == 0 { 1.0 } else { 10.0 };
        Magnitude {
            mantissa: (self.mantissa * factor).sqrt(),
            exponent: self.exponent.div_euclid(2),
        }
    }

    pub(crate) fn to_f64(self) -> f64 {
        let Magnitude { mantissa, exponent } = self;
        if exponent == 0 || !mantissa.is_finite() || is_zero(mantissa) {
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
        let exponent = self
            .exponent
            .checked_add(other.exponent)
            .ok_or(Failure::Overflow)?;
        let prod = self.mantissa * other.mantissa;
        if is_zero(self.mantissa)
            || is_zero(other.mantissa)
            || !self.mantissa.is_finite()
            || !other.mantissa.is_finite()
            || (prod.is_finite() && (1e-100..1e100).contains(&prod.abs()))
        {
            return Ok(Magnitude {
                mantissa: prod,
                exponent,
            });
        }
        let a = Self::normalize(self.mantissa, 0)?;
        let b = Self::normalize(other.mantissa, 0)?;
        let exponent = exponent
            .checked_add(a.exponent)
            .and_then(|e| e.checked_add(b.exponent))
            .ok_or(Failure::Overflow)?;
        Self::normalize(a.mantissa * b.mantissa, exponent)
    }

    pub(crate) fn div(self, other: Magnitude) -> Result<Magnitude, Failure> {
        let exponent = self
            .exponent
            .checked_sub(other.exponent)
            .ok_or(Failure::Overflow)?;
        if is_zero(other.mantissa) {
            return Ok(Magnitude {
                mantissa: f64::NAN,
                exponent,
            });
        }
        let quot = self.mantissa / other.mantissa;
        if is_zero(self.mantissa)
            || !self.mantissa.is_finite()
            || !other.mantissa.is_finite()
            || (quot.is_finite() && (1e-100..1e100).contains(&quot.abs()))
        {
            return Ok(Magnitude {
                mantissa: quot,
                exponent,
            });
        }
        let a = Self::normalize(self.mantissa, 0)?;
        let b = Self::normalize(other.mantissa, 0)?;
        let exponent = exponent
            .checked_add(a.exponent)
            .and_then(|e| e.checked_sub(b.exponent))
            .ok_or(Failure::Overflow)?;
        Self::normalize(a.mantissa / b.mantissa, exponent)
    }

    pub(crate) fn powi(self, n: i32) -> Result<Magnitude, Failure> {
        if n == 0 {
            return Ok(Magnitude::ONE);
        }
        if is_zero(self.mantissa) {
            return Ok(Magnitude {
                mantissa: if n < 0 { f64::NAN } else { 0.0 },
                exponent: 0,
            });
        }
        if is_one(self.mantissa) {
            return Ok(Magnitude {
                mantissa: 1.0,
                exponent: self.exponent.checked_mul(n).ok_or(Failure::Overflow)?,
            });
        }
        if (-16..=16).contains(&n) {
            let pow = self.mantissa.powi(n);
            if pow.is_finite() && (1e-100..1e100).contains(&pow.abs()) {
                return Ok(Magnitude {
                    mantissa: pow,
                    exponent: self.exponent.checked_mul(n).ok_or(Failure::Overflow)?,
                });
            }
        }
        let mut base = if n < 0 {
            Magnitude::ONE.div(self)?
        } else {
            self
        };
        let mut exp = n.unsigned_abs();
        let mut acc = Magnitude::ONE;
        while exp > 0 {
            if exp & 1 == 1 {
                acc = acc.mul(base)?;
            }
            exp >>= 1;
            if exp > 0 {
                base = base.mul(base)?;
            }
        }
        Ok(acc)
    }

    fn scale_parts(mantissa: f64, exp: i64) -> f64 {
        if exp > 400 {
            return mantissa.signum() * f64::INFINITY;
        }
        if exp < -400 {
            return mantissa.signum() * 0.0;
        }
        i32::try_from(exp).map_or(f64::NAN, |exponent| {
            Magnitude { mantissa, exponent }.to_f64()
        })
    }

    /// `value × self`, applying the power of ten last (spec/04 rule 8).
    pub(crate) fn scale(self, value: f64) -> f64 {
        if !value.is_finite()
            || is_zero(value)
            || !self.mantissa.is_finite()
            || is_zero(self.mantissa)
            || self.exponent == 0
        {
            return value * self.mantissa;
        }
        let prod = value * self.mantissa;
        if prod.is_finite() && (1e-100..1e100).contains(&prod.abs()) {
            return Magnitude {
                mantissa: prod,
                exponent: self.exponent,
            }
            .to_f64();
        }
        let (Some((vm, ve)), Some((sm, se))) =
            (split_scientific(value), split_scientific(self.mantissa))
        else {
            return prod;
        };
        let exp = i64::from(self.exponent)
            .saturating_add(i64::from(ve))
            .saturating_add(i64::from(se));
        Self::scale_parts(vm * sm, exp)
    }

    /// `(a × b) × self` or `(a / b) × self`, applying the power of ten last,
    /// without premature `f64` overflow or underflow between `a` and `b`.
    pub(crate) fn combine_values(self, a: f64, b: f64, divide: bool) -> f64 {
        if !a.is_finite() || !b.is_finite() || !self.mantissa.is_finite() || (divide && is_zero(b))
        {
            return f64::NAN;
        }
        if is_zero(a) || (!divide && is_zero(b)) || is_zero(self.mantissa) {
            return if divide {
                (a / b) * self.mantissa
            } else {
                (a * b) * self.mantissa
            };
        }
        let raw = if divide { a / b } else { a * b };
        if raw.is_finite() && (1e-100..1e100).contains(&raw.abs()) {
            return self.scale(raw);
        }
        let (Some((am, ae)), Some((bm, be)), Some((sm, se))) = (
            split_scientific(a),
            split_scientific(b),
            split_scientific(self.mantissa),
        ) else {
            return f64::NAN;
        };
        let mantissa = if divide { am / bm } else { am * bm } * sm;
        let b_exp = if divide {
            i64::from(be).saturating_neg()
        } else {
            i64::from(be)
        };
        let exp = i64::from(self.exponent)
            .saturating_add(i64::from(se))
            .saturating_add(i64::from(ae))
            .saturating_add(b_exp);
        Self::scale_parts(mantissa, exp)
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

pub(crate) fn evaluate(expression: &Expression, source: &Ucum) -> Result<Value, Failure> {
    let mut acc = component(&expression.term.first, source)?;
    // A leading solidus inverts the component directly after it
    // (spec/02 rule 4); the rest of the term then follows left to right.
    if expression.leading_slash {
        acc = combine(Value::unity(), acc, Operator::Divide)?;
    }
    fold(acc, &expression.term.rest, source)
}

fn term(term: &Term, source: &Ucum) -> Result<Value, Failure> {
    let first = component(&term.first, source)?;
    fold(first, &term.rest, source)
}

fn fold(mut acc: Value, rest: &[(Operator, Component)], source: &Ucum) -> Result<Value, Failure> {
    for (operator, next) in rest {
        let rhs = component(next, source)?;
        acc = combine(acc, rhs, *operator)?;
    }
    Ok(acc)
}

fn component(component: &Component, source: &Ucum) -> Result<Value, Failure> {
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
                    dims: value.dims.clone(),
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

fn accumulate(into: &mut Dims, from: &Dims, divide: bool) -> Result<(), Failure> {
    for (key, value) in from {
        let current = into.get(key).copied().unwrap_or(0);
        let sum = if divide {
            current.checked_sub(*value)
        } else {
            current.checked_add(*value)
        }
        .ok_or(Failure::Overflow)?;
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
        // The power of ten overflows whether or not the mantissa is 1.
        for text in ["1e2000000000", "2e2000000000"] {
            let huge = Magnitude::from_decimal(text);
            assert!(matches!(huge.powi(2), Err(Failure::Overflow)), "{text}");
        }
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

    #[test]
    fn extreme_magnitudes_normalize_and_combine() {
        let huge = Magnitude::from_f64(1e200);
        let tiny = Magnitude::from_f64(1e-200);
        assert_eq!(tiny.div(huge).unwrap().scale(1.0), 0.0);
        assert_eq!(
            Magnitude {
                mantissa: 1.0,
                exponent: -400
            }
            .div(Magnitude::from_f64(1.0))
            .unwrap()
            .scale(1.0),
            0.0
        );
        assert_eq!(
            Magnitude {
                mantissa: 2.0,
                exponent: 200
            }
            .scale(1e250),
            f64::INFINITY
        );
        assert_eq!(
            Magnitude {
                mantissa: 2.0,
                exponent: -200
            }
            .scale(1e-250),
            0.0
        );
        assert_eq!(
            Magnitude {
                mantissa: 0.0,
                exponent: 10
            }
            .powi(3)
            .unwrap()
            .to_f64(),
            0.0
        );
        assert!(
            (Magnitude {
                mantissa: 2.0,
                exponent: 0
            }
            .powi(-20)
            .unwrap()
            .to_f64()
                - 2f64.powi(-20))
            .abs()
                < 1e-18
        );
        assert_eq!(
            Magnitude {
                mantissa: 1.0,
                exponent: 200
            }
            .combine_values(1e150, 1e150, false),
            f64::INFINITY
        );
        assert_eq!(
            Magnitude {
                mantissa: 1.0,
                exponent: -200
            }
            .combine_values(1e-150, 1e-150, false),
            0.0
        );
        assert!(
            Magnitude::ONE
                .combine_values(f64::INFINITY, 1.0, false)
                .is_nan()
        );
        assert_eq!(Magnitude::from_decimal("+2.54").to_f64(), 2.54);
        assert_eq!(Magnitude::from_decimal("+1e-3").to_f64(), 1e-3);
        let zero = Magnitude {
            mantissa: 0.0,
            exponent: 0,
        };
        assert!(zero.is_zero());
        assert!(Magnitude::ONE.div(zero).unwrap().to_f64().is_nan());
        assert!(zero.powi(-2).unwrap().to_f64().is_nan());
        // A small exponent can still require normalized multiplication.
        assert_eq!(
            Magnitude::from_f64(1e80).powi(4).unwrap().scale(1e-300),
            1e20
        );
        let mid_hi = Magnitude::from_f64(1e80);
        let mid_lo = Magnitude::from_f64(1e-80);
        assert_eq!(mid_hi.mul(mid_hi).unwrap().to_f64(), 1e160);
        assert_eq!(mid_lo.div(mid_hi).unwrap().to_f64(), 1e-160);
        assert_eq!(
            Magnitude {
                mantissa: 1e80,
                exponent: 1
            }
            .scale(1e80),
            1e161
        );
        assert!(
            Magnitude {
                mantissa: -0.0,
                exponent: 5
            }
            .is_zero()
        );
        assert_eq!(
            Magnitude {
                mantissa: -2.0,
                exponent: 200
            }
            .scale(1e250),
            f64::NEG_INFINITY
        );
        let three = Magnitude::from_f64(3.0);
        assert_eq!(three.combine_values(0.0, 2.0, false), 0.0);
        assert_eq!(three.combine_values(0.0, 2.0, true), 0.0);
        assert_eq!(three.combine_values(2.0, 0.0, false), 0.0);
        assert!(
            (Magnitude {
                mantissa: 3.0,
                exponent: 200
            }
            .combine_values(2e-150, 4e-150, false)
                - 2.4e-99)
                .abs()
                < 1e-111
        );
        assert!(
            (Magnitude {
                mantissa: 3.0,
                exponent: -200
            }
            .combine_values(6e150, 2e-150, true)
                - 9e100)
                .abs()
                < 1e88
        );
    }
}
