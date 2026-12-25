//! Conversion functions for special units, those on non-ratio scales
//! (spec/05).
//!
//! UCUM defines each special unit as `f(value Unit)`: a function
//! and the proper unit it maps to. Here every function converts between a
//! value `x` in the special unit and the canonical (ratio-scale) value,
//! given `u`, the canonical magnitude of the function's proper unit
//! (`value × Unit`).

/// A special-unit function named in the UCUM table (spec/05 rule 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SpecialFunction {
    /// `Cel`: degree Celsius, `K = °C + 273.15`.
    Celsius,
    /// `degF`: degree Fahrenheit, in units of 5/9 K offset by 459.67.
    Fahrenheit,
    /// `degRe`: degree Réaumur, in units of 5/4 K offset by 218.52.
    Reaumur,
    /// `tanTimes100` and `100tan`: 100 × tan(angle), as used by
    /// prism diopters and percent slope.
    TanTimes100,
    /// `hpX`: homeopathic decimal potency, ratio `10^-x`.
    HomeopathicX,
    /// `hpC`: homeopathic centesimal potency, ratio `100^-x`.
    HomeopathicC,
    /// `hpM`: homeopathic millesimal potency, ratio `1000^-x`.
    HomeopathicM,
    /// `hpQ`: homeopathic quintamillesimal potency, ratio `50000^-x`.
    HomeopathicQ,
    /// `pH`: `-lg` of the concentration in mol/l.
    PH,
    /// `ln`: natural logarithm (neper).
    Ln,
    /// `lg`: common logarithm (bel, and bel watt).
    Lg,
    /// `lgTimes2`: twice the common logarithm (bel of a field quantity).
    LgTimes2,
    /// `sqrt`: square root.
    Sqrt,
    /// `ld`: binary logarithm (bit on a logarithmic scale).
    Ld,
}

impl SpecialFunction {
    /// The function for a name used in the UCUM table, if this crate
    /// implements it.
    pub fn from_name(name: &str) -> Option<SpecialFunction> {
        Some(match name {
            "Cel" => SpecialFunction::Celsius,
            "degF" => SpecialFunction::Fahrenheit,
            "degRe" => SpecialFunction::Reaumur,
            "tanTimes100" | "100tan" => SpecialFunction::TanTimes100,
            "hpX" => SpecialFunction::HomeopathicX,
            "hpC" => SpecialFunction::HomeopathicC,
            "hpM" => SpecialFunction::HomeopathicM,
            "hpQ" => SpecialFunction::HomeopathicQ,
            "pH" => SpecialFunction::PH,
            "ln" => SpecialFunction::Ln,
            "lg" => SpecialFunction::Lg,
            "lgTimes2" => SpecialFunction::LgTimes2,
            "sqrt" => SpecialFunction::Sqrt,
            "ld" => SpecialFunction::Ld,
            _ => return None,
        })
    }

    /// For logarithmic scales, log10(r) = x times this coefficient.
    pub(crate) fn log_factor(self) -> Option<f64> {
        use std::f64::consts::{LOG10_2, LOG10_E};
        match self {
            Self::HomeopathicX | Self::PH => Some(-1.0),
            Self::HomeopathicC => Some(-2.0),
            Self::HomeopathicM => Some(-3.0),
            Self::HomeopathicQ => Some(-50_000f64.log10()),
            Self::Ln => Some(LOG10_E),
            Self::Lg => Some(1.0),
            Self::LgTimes2 => Some(0.5),
            Self::Ld => Some(LOG10_2),
            _ => None,
        }
    }

    /// Whether a larger value in the special unit is a smaller quantity, as
    /// for pH.
    pub(crate) fn is_decreasing(self) -> bool {
        matches!(
            self,
            SpecialFunction::HomeopathicX
                | SpecialFunction::HomeopathicC
                | SpecialFunction::HomeopathicM
                | SpecialFunction::HomeopathicQ
                | SpecialFunction::PH
        )
    }

    /// Convert `x`, a value in the special unit, to the canonical value.
    /// `u` is the canonical magnitude of the function's proper unit.
    pub fn to_canonical(self, x: f64, u: f64) -> f64 {
        if !x.is_finite() || !u.is_finite() || u <= 0.0 {
            return f64::NAN;
        }
        match self {
            SpecialFunction::Celsius => (x + 273.15) * u,
            SpecialFunction::Fahrenheit => (x + 459.67) * u,
            SpecialFunction::Reaumur => (x + 218.52) * u,
            // The canonical unit of an angle is the radian, so the
            // function's own proper unit (rad or deg) drops out.
            SpecialFunction::TanTimes100 => (x / 100.0).atan(),
            SpecialFunction::HomeopathicX => 10f64.powf(-x) * u,
            SpecialFunction::HomeopathicC => 100f64.powf(-x) * u,
            SpecialFunction::HomeopathicM => 1000f64.powf(-x) * u,
            SpecialFunction::HomeopathicQ => 50_000f64.powf(-x) * u,
            SpecialFunction::PH => 10f64.powf(-x) * u,
            SpecialFunction::Ln => x.exp() * u,
            SpecialFunction::Lg => 10f64.powf(x) * u,
            SpecialFunction::LgTimes2 => 10f64.powf(x / 2.0) * u,
            SpecialFunction::Sqrt => {
                if x < 0.0 {
                    f64::NAN
                } else {
                    x * x * u
                }
            }
            SpecialFunction::Ld => 2f64.powf(x) * u,
        }
    }

    /// Convert `c`, a canonical value, to a value in the special unit.
    /// The inverse of [`SpecialFunction::to_canonical`].
    pub fn from_canonical(self, c: f64, u: f64) -> f64 {
        if !c.is_finite() || !u.is_finite() || u <= 0.0 {
            return f64::NAN;
        }
        let r = c / u;
        match self {
            SpecialFunction::Celsius => r - 273.15,
            SpecialFunction::Fahrenheit => r - 459.67,
            SpecialFunction::Reaumur => r - 218.52,
            SpecialFunction::TanTimes100 => {
                if c.abs() >= std::f64::consts::FRAC_PI_2 {
                    f64::NAN
                } else {
                    c.tan() * 100.0
                }
            }
            SpecialFunction::HomeopathicX => -r.log10(),
            SpecialFunction::HomeopathicC => -r.log10() / 2.0,
            SpecialFunction::HomeopathicM => -r.log10() / 3.0,
            SpecialFunction::HomeopathicQ => -r.ln() / 50_000f64.ln(),
            SpecialFunction::PH => -r.log10(),
            SpecialFunction::Ln => r.ln(),
            SpecialFunction::Lg => r.log10(),
            SpecialFunction::LgTimes2 => 2.0 * r.log10(),
            SpecialFunction::Sqrt => r.sqrt(),
            SpecialFunction::Ld => r.log2(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [SpecialFunction; 14] = [
        SpecialFunction::Celsius,
        SpecialFunction::Fahrenheit,
        SpecialFunction::Reaumur,
        SpecialFunction::TanTimes100,
        SpecialFunction::HomeopathicX,
        SpecialFunction::HomeopathicC,
        SpecialFunction::HomeopathicM,
        SpecialFunction::HomeopathicQ,
        SpecialFunction::PH,
        SpecialFunction::Ln,
        SpecialFunction::Lg,
        SpecialFunction::LgTimes2,
        SpecialFunction::Sqrt,
        SpecialFunction::Ld,
    ];

    #[test]
    fn every_function_round_trips() {
        for f in ALL {
            for x in [0.5, 1.0, 3.0, 7.25] {
                let back = f.from_canonical(f.to_canonical(x, 0.75), 0.75);
                assert!((back - x).abs() < 1e-9, "{f:?}({x}) came back as {back}");
            }
        }
    }

    #[test]
    fn names_resolve() {
        for name in [
            "Cel",
            "degF",
            "degRe",
            "tanTimes100",
            "100tan",
            "hpX",
            "hpC",
            "hpM",
            "hpQ",
            "pH",
            "ln",
            "lg",
            "lgTimes2",
            "sqrt",
            "ld",
        ] {
            assert!(SpecialFunction::from_name(name).is_some(), "{name}");
        }
        assert_eq!(SpecialFunction::from_name("cel"), None);
    }

    #[test]
    fn rejects_out_of_domain_and_non_finite_inputs() {
        for f in ALL {
            for bad in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
                assert!(f.to_canonical(bad, 1.0).is_nan(), "{f:?}({bad})");
                assert!(f.from_canonical(bad, 1.0).is_nan(), "{f:?}^-1({bad})");
            }
            for bad_u in [0.0, -1.0, f64::INFINITY, f64::NAN] {
                assert!(f.to_canonical(1.0, bad_u).is_nan(), "{f:?} u={bad_u}");
                assert!(f.from_canonical(1.0, bad_u).is_nan(), "{f:?}^-1 u={bad_u}");
            }
        }
        assert_eq!(SpecialFunction::Sqrt.to_canonical(0.0, 1.0), 0.0);
        assert_eq!(SpecialFunction::Sqrt.from_canonical(0.0, 1.0), 0.0);
        assert!(SpecialFunction::Sqrt.to_canonical(-1.0, 1.0).is_nan());
        assert!(SpecialFunction::Sqrt.from_canonical(-1.0, 1.0).is_nan());
        assert!(
            SpecialFunction::TanTimes100
                .from_canonical(std::f64::consts::FRAC_PI_2, 1.0)
                .is_nan()
        );
    }
}
