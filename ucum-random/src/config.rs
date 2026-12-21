//! Knobs for the shape of generated expressions.

/// How [`crate::Generator`] shapes its expressions.
///
/// Build one from [`Config::default`] and the `with_*` methods; the struct
/// is `#[non_exhaustive]` so new knobs can be added without breaking you.
/// Probabilities are clamped to `[0, 1]` and counts to at least 1.
///
/// ```
/// use ucum_random::Config;
///
/// let config = Config::default().with_max_components(2).with_max_exponent(2);
/// assert_eq!(config.max_components, 2);
/// assert_eq!(Config::default().with_prefix_probability(7.0).prefix_probability, 1.0);
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Config {
    /// The most components (units, factors, groups) joined by `.` or `/`
    /// in one term. Default 3.
    pub max_components: usize,
    /// How deep parenthesized groups may nest. 0 disables groups. Default 1.
    pub max_depth: usize,
    /// The largest exponent magnitude, e.g. 3 allows `m-3` … `m3`. Default 3.
    pub max_exponent: i32,
    /// Chance that a metric unit gets a prefix (`mg`, `kPa`). Default 0.4.
    pub prefix_probability: f64,
    /// Chance that a unit gets an exponent (`s2`, `m-1`). Default 0.25.
    pub exponent_probability: f64,
    /// Chance that a component carries or is an annotation (`{rbc}`). Default 0.1.
    pub annotation_probability: f64,
    /// Chance that a component is a number (`24`, `10*3`). Default 0.05.
    pub factor_probability: f64,
    /// Chance that a component is a parenthesized group. Default 0.1.
    pub group_probability: f64,
    /// Chance that an expression, pair, or conversion uses a special unit
    /// (`Cel`, `[degF]`, `[pH]`). Special units stand alone, never in
    /// algebra (spec/05 rule 3). Default 0.
    pub special_probability: f64,
    /// Whether arbitrary units (`[iU]`, `[CFU]`) may appear. Default true.
    pub arbitrary: bool,
    /// Draw only everyday units (`m`, `g`, `L`, `mol`, `h`, `[in_i]`,
    /// `mm[Hg]`, …) and prefixes (`k`, `m`, `u`, …) for realistic-looking
    /// data, instead of the whole table. Default false.
    pub common: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            max_components: 3,
            max_depth: 1,
            max_exponent: 3,
            prefix_probability: 0.4,
            exponent_probability: 0.25,
            annotation_probability: 0.1,
            factor_probability: 0.05,
            group_probability: 0.1,
            special_probability: 0.0,
            arbitrary: true,
            common: false,
        }
    }
}

/// A probability clamped to `[0, 1]`; NaN becomes 0.
fn probability(p: f64) -> f64 {
    if p.is_nan() { 0.0 } else { p.clamp(0.0, 1.0) }
}

impl Config {
    /// Sets [`Config::max_components`] (at least 1).
    #[must_use]
    pub fn with_max_components(mut self, n: usize) -> Self {
        self.max_components = n.max(1);
        self
    }

    /// Sets [`Config::max_depth`].
    #[must_use]
    pub fn with_max_depth(mut self, n: usize) -> Self {
        self.max_depth = n;
        self
    }

    /// Sets [`Config::max_exponent`] (at least 1).
    #[must_use]
    pub fn with_max_exponent(mut self, n: i32) -> Self {
        self.max_exponent = n.max(1);
        self
    }

    /// Sets [`Config::prefix_probability`].
    #[must_use]
    pub fn with_prefix_probability(mut self, p: f64) -> Self {
        self.prefix_probability = probability(p);
        self
    }

    /// Sets [`Config::exponent_probability`].
    #[must_use]
    pub fn with_exponent_probability(mut self, p: f64) -> Self {
        self.exponent_probability = probability(p);
        self
    }

    /// Sets [`Config::annotation_probability`].
    #[must_use]
    pub fn with_annotation_probability(mut self, p: f64) -> Self {
        self.annotation_probability = probability(p);
        self
    }

    /// Sets [`Config::factor_probability`].
    #[must_use]
    pub fn with_factor_probability(mut self, p: f64) -> Self {
        self.factor_probability = probability(p);
        self
    }

    /// Sets [`Config::group_probability`].
    #[must_use]
    pub fn with_group_probability(mut self, p: f64) -> Self {
        self.group_probability = probability(p);
        self
    }

    /// Sets [`Config::special_probability`].
    #[must_use]
    pub fn with_special_probability(mut self, p: f64) -> Self {
        self.special_probability = probability(p);
        self
    }

    /// Sets [`Config::common`].
    ///
    /// ```
    /// use ucum_random::{Config, Generator};
    ///
    /// let mut fake = Generator::seeded(3)?.with_config(Config::default().with_common(true));
    /// println!("{}", fake.quantity()); // e.g. "4.2 mmol/L"
    /// # Ok::<(), ucum_random::RandomError>(())
    /// ```
    #[must_use]
    pub fn with_common(mut self, common: bool) -> Self {
        self.common = common;
        self
    }

    /// Sets [`Config::arbitrary`].
    #[must_use]
    pub fn with_arbitrary(mut self, allowed: bool) -> Self {
        self.arbitrary = allowed;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builders_clamp() {
        let c = Config::default()
            .with_max_components(0)
            .with_max_exponent(-4)
            .with_max_depth(0)
            .with_exponent_probability(f64::NAN)
            .with_annotation_probability(-1.0)
            .with_factor_probability(0.5)
            .with_group_probability(2.0)
            .with_special_probability(0.25)
            .with_arbitrary(false)
            .with_common(true);
        assert!(c.common);
        assert_eq!(c.max_components, 1);
        assert_eq!(c.max_exponent, 1);
        assert_eq!(c.max_depth, 0);
        assert!(c.exponent_probability.abs() < f64::EPSILON);
        assert!(c.annotation_probability.abs() < f64::EPSILON);
        assert!((c.factor_probability - 0.5).abs() < f64::EPSILON);
        assert!((c.group_probability - 1.0).abs() < f64::EPSILON);
        assert!((c.special_probability - 0.25).abs() < f64::EPSILON);
        assert!(!c.arbitrary);
    }
}
