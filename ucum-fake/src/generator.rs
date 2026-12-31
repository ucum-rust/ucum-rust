//! The generator: random atoms, units, expressions, quantities, pairs,
//! conversions, and invalid expressions (spec/10).

use std::collections::BTreeMap;
use std::fmt;

use ucum_core::{Atom, MAX_DEPTH, Prefix, Quantity, Ucum};

use crate::{Config, FakeError, Rng};

/// How many candidates a method builds before it falls back to a known-good
/// value. A candidate is rejected only when the library disagrees with it
/// (for example a prefix that happens to spell another atom), so in practice
/// the first or second candidate is kept.
const ATTEMPTS: usize = 64;

/// The most components one expression gets, however large
/// [`Config::max_components`] and [`Config::max_depth`] are. Without a
/// bound, nested groups grow exponentially with depth (spec/10 rule 8).
const COMPONENT_BUDGET: usize = 256;

/// Units people meet every day, for [`Config::common`]: SI, clinical
/// lab, US customary, and time units. These are atoms: `mm[Hg]` is a prefix on
/// `m[Hg]`.
const COMMON_ATOMS: &[&str] = &[
    "m", "g", "s", "K", "mol", "A", "cd", "L", "l", "min", "h", "d", "wk", "mo", "a", "Hz", "N",
    "Pa", "J", "W", "V", "Ohm", "%", "Cel", "[degF]", "m[Hg]", "eq", "U", "kat", "[iU]", "[IU]",
    "[in_i]", "[ft_i]", "[mi_i]", "[lb_av]", "[oz_av]", "[gal_us]", "[foz_us]", "[pH]", "cal",
    "[drp]",
];

/// Prefixes people meet every day, for [`Config::common`].
const COMMON_PREFIXES: &[&str] = &["k", "c", "m", "u", "n", "p", "d", "M", "G"];

/// Plausible annotation texts (spec/02 rule 6: printable ASCII, no braces).
const ANNOTATIONS: &[&str] = &[
    "rbc",
    "wbc",
    "cells",
    "creat",
    "tot",
    "HbA1c",
    "copies",
    "spermatozoa",
    "beats",
    "breaths",
    "dose",
    "tablet",
    "drop",
    "puff",
    "sample",
    "fake",
];

/// A worked unit conversion: `value from` equals `result to`.
///
/// ```
/// let mut fake = ucum_fake::Generator::seeded(3)?;
/// let c = fake.conversion();
/// let expected = ucum_core::ucum()?.convert(c.value, &c.from, &c.to)?;
/// assert!((c.result - expected).abs() <= expected.abs() * 1e-12);
/// println!("{c}"); // e.g. "2 [ft_i] = 24 [in_i]"
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Conversion {
    /// The value in the source unit.
    pub value: f64,
    /// The source unit expression.
    pub from: String,
    /// The target unit expression.
    pub to: String,
    /// `value` converted to `to`, as computed by `ucum_core`.
    pub result: f64,
}

impl fmt::Display for Conversion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} = {} {}",
            ucum_core::format_number(self.value),
            self.from,
            ucum_core::format_number(self.result),
            self.to
        )
    }
}

/// A source of random UCUM data over one table.
///
/// Build it once (it indexes the table: which atoms are metric, special,
/// arbitrary, and which share a dimension) and call its methods as often as
/// you like. Every method returns a value; none can fail or panic.
///
/// ```
/// use ucum_fake::Generator;
///
/// let mut fake = Generator::seeded(2026)?;
/// println!("atom:       {}", fake.atom().code);
/// if let Some(prefix) = fake.prefix() {
///     println!("prefix:     {}", prefix.code);
/// }
/// println!("unit:       {}", fake.unit());
/// println!("expression: {}", fake.expression());
/// println!("quantity:   {}", fake.quantity());
/// let (a, b) = fake.commensurable_pair();
/// println!("pair:       {a} ~ {b}");
/// println!("conversion: {}", fake.conversion());
/// println!("invalid:    {}", fake.invalid_expression());
/// # Ok::<(), ucum_fake::FakeError>(())
/// ```
#[derive(Debug, Clone)]
pub struct Generator<'u> {
    ucum: &'u Ucum,
    rng: Rng,
    config: Config,
    filtered_atoms: Vec<&'u Atom>,
    /// Components still allowed in the expression being built.
    budget: usize,
    /// Ratio-scale, non-arbitrary atoms that canonicalize.
    proper: Vec<&'u Atom>,
    /// Arbitrary atoms (spec/06) that canonicalize.
    arbitrary: Vec<&'u Atom>,
    /// Special atoms (spec/05).
    special: Vec<&'u Atom>,
    /// Non-metric proper atoms: a prefix on one is an error (spec/03 rule 3).
    non_metric: Vec<&'u Atom>,
    /// Groups of two or more proper atoms with the same canonical unit, in
    /// a deterministic order (spec/01 rule 6).
    groups: Vec<Vec<&'u Atom>>,
    /// Groups of mutually convertible atoms, special atoms first,
    /// e.g. `Cel`, `[degF]`, `K`.
    special_groups: Vec<Vec<&'u Atom>>,
    /// The subsets of `proper`, `arbitrary`, and `special` in
    /// `COMMON_ATOMS`, and the table's prefixes in `COMMON_PREFIXES`.
    common_proper: Vec<&'u Atom>,
    common_arbitrary: Vec<&'u Atom>,
    common_special: Vec<&'u Atom>,
    common_prefixes: Vec<&'u Prefix>,
    /// `groups` and `special_groups` cut down to everyday units.
    common_groups: Vec<Vec<&'u Atom>>,
    common_special_groups: Vec<Vec<&'u Atom>>,
    /// Used when every attempt is rejected; always canonicalizes.
    fallback: &'u Atom,
}

impl Generator<'static> {
    /// A generator over the embedded UCUM table with a fixed seed.
    pub fn seeded(seed: u64) -> Result<Self, FakeError> {
        Generator::new(ucum_core::ucum()?, Rng::new(seed))
    }

    /// A generator over the embedded UCUM table that differs on every run.
    pub fn from_entropy() -> Result<Self, FakeError> {
        Generator::new(ucum_core::ucum()?, Rng::from_entropy())
    }
}

impl<'u> Generator<'u> {
    /// A generator over `ucum`'s table drawing from `rng`, with the default
    /// [`Config`].
    ///
    /// Fails with [`FakeError::EmptyTable`] when the table has no
    /// ratio-scale unit to build from.
    pub fn new(ucum: &'u Ucum, rng: Rng) -> Result<Self, FakeError> {
        let usable = |atom: &&Atom| {
            // `10*` and `10^` are numbers that need an exponent; they are
            // generated as factors instead.
            atom.code != "10*" && atom.code != "10^" && ucum.canonical(&atom.code).is_ok()
        };
        let proper: Vec<&Atom> = ucum
            .atoms()
            .iter()
            .filter(|a| !a.is_special && !a.is_arbitrary)
            .filter(usable)
            .collect();
        let arbitrary: Vec<&Atom> = ucum
            .atoms()
            .iter()
            .filter(|a| a.is_arbitrary && !a.is_special)
            .filter(usable)
            .collect();
        let special: Vec<&Atom> = ucum.atoms().iter().filter(|a| a.is_special).collect();
        let fallback = *proper.first().ok_or(FakeError::EmptyTable)?;
        let non_metric = proper.iter().copied().filter(|a| !a.is_metric).collect();

        let mut by_unit: BTreeMap<String, Vec<&Atom>> = BTreeMap::new();
        for atom in &proper {
            if let Ok(canonical) = ucum.canonical(&atom.code) {
                by_unit.entry(canonical.unit()).or_default().push(atom);
            }
        }

        // A special unit converts to its function's proper unit and to other
        // special units on the same dimension (spec/05).
        let mut special_by_unit: BTreeMap<String, Vec<&Atom>> = BTreeMap::new();
        for atom in &special {
            let Some(function) = atom.definition.as_ref().and_then(|d| d.function.as_ref()) else {
                continue;
            };
            if let Ok(canonical) = ucum.canonical(&function.unit) {
                special_by_unit
                    .entry(canonical.unit())
                    .or_default()
                    .push(atom);
            }
        }
        let special_groups: Vec<Vec<&'u Atom>> = special_by_unit
            .into_iter()
            .map(|(unit, mut atoms)| {
                if let Some(partners) = by_unit.get(&unit) {
                    atoms.extend(partners);
                }
                atoms
            })
            .filter(|atoms| atoms.len() >= 2)
            .collect();
        let is_common = |code: &str| COMMON_ATOMS.contains(&code);
        let dimensioned: Vec<Vec<&Atom>> = by_unit
            .iter()
            .filter(|(unit, _)| !unit.is_empty() && unit.as_str() != "1")
            .map(|(_, atoms)| atoms.clone())
            .collect();
        let groups: Vec<Vec<&Atom>> = by_unit.into_values().filter(|g| g.len() >= 2).collect();
        // Dimensionless groups (%, [ppm], mol, eq, ...) are left out of the
        // everyday pairs: "% to eq" is commensurable but meaningless to a reader.
        let common_groups = dimensioned
            .iter()
            .map(|g| {
                g.iter()
                    .copied()
                    .filter(|a| is_common(&a.code))
                    .collect::<Vec<_>>()
            })
            .filter(|g| g.len() >= 2)
            .collect();
        let common_special_groups = special_groups
            .iter()
            .map(|g| {
                g.iter()
                    .filter(|a| is_common(&a.code))
                    .copied()
                    .collect::<Vec<_>>()
            })
            .filter(|g| g.len() >= 2 && g.iter().any(|a| a.is_special))
            .collect();
        let common = |atoms: &[&'u Atom]| -> Vec<&'u Atom> {
            atoms
                .iter()
                .copied()
                .filter(|a| COMMON_ATOMS.contains(&a.code.as_str()))
                .collect()
        };
        let common_proper = common(&proper);
        let common_arbitrary = common(&arbitrary);
        let common_special = common(&special);
        let common_prefixes = ucum
            .prefixes()
            .iter()
            .filter(|p| COMMON_PREFIXES.contains(&p.code.as_str()))
            .collect();

        Ok(Generator {
            ucum,
            rng,
            config: Config::default(),
            filtered_atoms: Vec::new(),
            budget: COMPONENT_BUDGET,
            proper,
            arbitrary,
            special,
            non_metric,
            groups,
            special_groups,
            common_proper,
            common_arbitrary,
            common_special,
            common_prefixes,
            common_groups,
            common_special_groups,
            fallback,
        })
    }

    /// The same generator with `config`.
    #[must_use]
    pub fn with_config(mut self, config: Config) -> Self {
        if self.config.common != config.common {
            let atoms = if config.common {
                &self.common_proper
            } else {
                &self.proper
            };
            self.non_metric = atoms.iter().copied().filter(|a| !a.is_metric).collect();
        }
        self.filtered_atoms.clear();
        if config.common || !config.arbitrary {
            let allowed = self
                .ucum
                .atoms()
                .iter()
                .filter(|a| config.arbitrary || !a.is_arbitrary);
            if config.common {
                self.filtered_atoms.extend(
                    allowed
                        .clone()
                        .filter(|a| COMMON_ATOMS.contains(&a.code.as_str())),
                );
            }
            if self.filtered_atoms.is_empty() {
                self.filtered_atoms.extend(allowed);
            }
        }
        self.config = config;
        self
    }

    /// The current configuration.
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// The random source, e.g. to draw your own numbers in step with the
    /// generator.
    pub fn rng_mut(&mut self) -> &mut Rng {
        &mut self.rng
    }

    /// The table the generator draws from.
    pub fn ucum(&self) -> &'u Ucum {
        self.ucum
    }

    /// Any atom from the table, uniformly: base, derived, special, or
    /// arbitrary. [`Config::common`] limits it to everyday atoms, and
    /// [`Config::arbitrary`] set to false leaves out the arbitrary ones
    /// (spec/10 rule 9).
    ///
    /// ```
    /// let mut fake = ucum_fake::Generator::seeded(1)?;
    /// let atom = fake.atom();
    /// assert!(ucum_core::ucum()?.atom(&atom.code).is_some());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn atom(&mut self) -> &'u Atom {
        if self.filtered_atoms.is_empty() {
            self.rng.choose(self.ucum.atoms()).unwrap_or(self.fallback)
        } else {
            self.rng
                .choose(&self.filtered_atoms)
                .copied()
                .unwrap_or(self.fallback)
        }
    }

    /// Any prefix from the table (`k`, `m`, `Ki`, …), or an everyday one
    /// with [`Config::common`]; `None` only for a custom table without
    /// prefixes.
    ///
    /// ```
    /// let mut fake = ucum_fake::Generator::seeded(1)?;
    /// let prefix = fake.prefix().expect("the embedded table has 24 prefixes");
    /// assert!(ucum_core::ucum()?.prefix(&prefix.code).is_some());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn prefix(&mut self) -> Option<&'u Prefix> {
        self.any_prefix()
    }

    /// A simple unit: a ratio-scale atom, with a prefix when it is metric
    /// and [`Config::prefix_probability`] says so (spec/03 rule 3). It
    /// always canonicalizes, e.g. `mg`, `kPa`, `[in_i]`, `[iU]`.
    pub fn unit(&mut self) -> String {
        for _ in 0..ATTEMPTS {
            let candidate = self.simple_unit_candidate();
            if self.ucum.canonical(&candidate).is_ok() {
                return candidate;
            }
        }
        self.fallback.code.clone()
    }

    /// A whole unit expression: products and quotients of simple units with
    /// exponents, numeric factors, annotations, and parenthesized groups,
    /// shaped by the [`Config`] (spec/10 rule 3).
    ///
    /// With [`Config::special_probability`] above 0 the result is
    /// sometimes a lone special unit such as `Cel` or `[pH]`; those
    /// validate but have no canonical form (spec/05 rule 4). Every other
    /// result canonicalizes.
    ///
    /// ```
    /// let ucum = ucum_core::ucum()?;
    /// let mut fake = ucum_fake::Generator::seeded(8)?;
    /// for expression in fake.expressions().take(100) {
    ///     assert!(ucum.canonical(&expression).is_ok(), "{expression}");
    /// }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn expression(&mut self) -> String {
        if !self.special.is_empty() && self.rng.chance(self.config.special_probability) {
            for _ in 0..ATTEMPTS {
                let candidate = self.special_candidate();
                if self.ucum.validate(&candidate).is_ok() {
                    return candidate;
                }
            }
        }
        for _ in 0..ATTEMPTS {
            let mut candidate = String::new();
            if self.rng.chance(0.05) {
                // A leading "/" inverts the first component (spec/02 rule 4).
                candidate.push('/');
            }
            self.budget = COMPONENT_BUDGET;
            candidate.push_str(&self.term(0));
            if self.ucum.canonical(&candidate).is_ok() {
                return candidate;
            }
        }
        self.unit()
    }

    /// An endless iterator of [`Generator::expression`] results.
    ///
    /// ```
    /// let mut fake = ucum_fake::Generator::seeded(4)?;
    /// let ten: Vec<String> = fake.expressions().take(10).collect();
    /// assert_eq!(ten.len(), 10);
    /// # Ok::<(), ucum_fake::FakeError>(())
    /// ```
    pub fn expressions(&mut self) -> impl Iterator<Item = String> + '_ {
        std::iter::from_fn(move || Some(self.expression()))
    }

    /// A plausible positive measurement value: one to four significant
    /// digits, between 0.000001 and 9999, e.g. `12.5` or `0.04`.
    pub fn value(&mut self) -> f64 {
        let digits = self.rng.range_i32(1, 4);
        let max = 10_i32.pow(u32::try_from(digits).unwrap_or(1)) - 1;
        let mantissa = self.rng.range_i32(1, max);
        let scale = self.rng.range_i32(-3, 3) - digits + 1;
        let value = f64::from(mantissa) * 10_f64.powi(scale);
        // Round away binary noise (0.1 + 0.2 style) at 12 significant digits.
        ucum_core::format_number(value).parse().unwrap_or(value)
    }

    /// A value with a unit expression, e.g. `12.5 mg/dL`. The unit comes
    /// from [`Generator::expression`], so it validates.
    ///
    /// ```
    /// let mut fake = ucum_fake::Generator::seeded(5)?;
    /// let q = fake.quantity();
    /// let parsed = ucum_core::ucum()?.parse_quantity(&q.to_string())?;
    /// assert_eq!(parsed.unit, q.unit);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn quantity(&mut self) -> Quantity {
        let value = self.value();
        let unit = self.expression();
        Quantity::new(value, unit)
    }

    /// Two different unit expressions that measure the same kind of
    /// quantity, e.g. `([ft_i], cm)` or `(Cel, [degF])` (spec/10 rule 6).
    /// The two are the same only for a custom table too small to offer two.
    pub fn commensurable_pair(&mut self) -> (String, String) {
        let special = self.rng.chance(self.config.special_probability);
        self.pair(special)
    }

    fn pair(&mut self, special: bool) -> (String, String) {
        for _ in 0..ATTEMPTS {
            let (a, b) = self.pair_candidate(special);
            if a != b && self.ucum.is_commensurable(&a, &b).unwrap_or(false) {
                return (a, b);
            }
        }
        let unit = self.fallback.code.clone();
        (unit.clone(), unit)
    }

    /// A random value converted between a [`Generator::commensurable_pair`],
    /// with the result computed by `ucum_core` (spec/10 rule 6).
    pub fn conversion(&mut self) -> Conversion {
        let special = self.rng.chance(self.config.special_probability);
        for _ in 0..ATTEMPTS {
            let (from, to) = self.pair(special);
            let value = self.value();
            if let Ok(result) = self.ucum.convert(value, &from, &to)
                && result.is_finite()
                && (result.is_normal() || self.round_trips(value, result, &from, &to))
            {
                return Conversion {
                    value,
                    from,
                    to,
                    result,
                };
            }
        }
        // A custom table can have partners but no finite result in the
        // sampled range. Grouping the fallback gives a distinct expression.
        let unit = self.fallback.code.clone();
        Conversion {
            value: 1.0,
            to: format!("({unit})"),
            from: unit,
            result: 1.0,
        }
    }

    /// Whether `result` still holds `value`, so that a zero is a real one and
    /// not an underflow (spec/10 rule 6).
    fn round_trips(&self, value: f64, result: f64, from: &str, to: &str) -> bool {
        self.ucum
            .convert(result, to, from)
            .is_ok_and(|back| (back - value).abs() <= 1e-9 * value)
    }

    /// An expression that `ucum_core` rejects, for testing error handling:
    /// a dangling or doubled operator, an unbalanced parenthesis, an unknown
    /// atom, a prefix on a non-metric unit, a digit glued to a unit, a
    /// space, or an unclosed annotation (spec/10 rule 7).
    ///
    /// ```
    /// let ucum = ucum_core::ucum()?;
    /// let mut fake = ucum_fake::Generator::seeded(6)?;
    /// for _ in 0..100 {
    ///     assert!(ucum.validate(&fake.invalid_expression()).is_err());
    /// }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn invalid_expression(&mut self) -> String {
        for _ in 0..ATTEMPTS {
            let candidate = self.invalid_candidate();
            if self.ucum.validate(&candidate).is_err() {
                return candidate;
            }
        }
        // Two operators in a row are always an error (spec/02 rule 4).
        "m..s".to_string()
    }

    // ---- candidates -------------------------------------------------------

    /// A proper (or, when allowed, arbitrary) atom.
    fn ratio_atom(&mut self) -> &'u Atom {
        let use_common = self.config.common && !self.common_proper.is_empty();
        let (proper, arbitrary) = if use_common {
            (&self.common_proper, &self.common_arbitrary)
        } else {
            (&self.proper, &self.arbitrary)
        };
        let arbitrary_len = if self.config.arbitrary {
            arbitrary.len()
        } else {
            0
        };
        let i = self.rng.index(proper.len().saturating_add(arbitrary_len));
        proper
            .get(i)
            .or_else(|| arbitrary.get(i.saturating_sub(proper.len())))
            .copied()
            .unwrap_or(self.fallback)
    }

    fn any_prefix(&mut self) -> Option<&'u Prefix> {
        if self.config.common && !self.common_prefixes.is_empty() {
            self.rng.choose(&self.common_prefixes).copied()
        } else {
            self.rng.choose(self.ucum.prefixes())
        }
    }

    fn maybe_prefix(&mut self, atom: &Atom) -> String {
        if atom.is_metric
            && self.rng.chance(self.config.prefix_probability)
            && let Some(prefix) = self.any_prefix()
        {
            return format!("{}{}", prefix.code, atom.code);
        }
        atom.code.clone()
    }

    fn simple_unit_candidate(&mut self) -> String {
        let atom = self.ratio_atom();
        self.maybe_prefix(atom)
    }

    fn special_candidate(&mut self) -> String {
        let pool = if self.config.common && !self.common_special.is_empty() {
            &self.common_special
        } else {
            &self.special
        };
        let Some(atom) = self.rng.choose(pool).copied() else {
            return self.fallback.code.clone();
        };
        self.maybe_prefix(atom)
    }

    fn exponent(&mut self) -> String {
        if !self.rng.chance(self.config.exponent_probability) {
            return String::new();
        }
        let max = self.config.max_exponent.max(1);
        let mut e = self.rng.range_i32(-max, max);
        if e == 0 || e == 1 {
            // An exponent of 1 is legal but reads oddly; 0 is not useful.
            // A maximum of 1 leaves only -1.
            e = if max > 1 { 2 } else { -1 };
        }
        e.to_string()
    }

    fn annotation(&mut self) -> String {
        let text = self.rng.choose(ANNOTATIONS).copied().unwrap_or("fake");
        format!("{{{text}}}")
    }

    fn factor(&mut self) -> String {
        if self.rng.chance(0.5) {
            // A power of ten, written with the `10*` atom (§8).
            let max = self.config.max_exponent.clamp(1, 6);
            format!("10*{}", self.rng.range_i32(-max, max))
        } else {
            let choices = [2, 4, 8, 10, 12, 24, 60, 100, 1000];
            self.rng.choose(&choices).copied().unwrap_or(10).to_string()
        }
    }

    fn component(&mut self, depth: usize) -> String {
        self.budget = self.budget.saturating_sub(1);
        let c = self.config.clone();
        // Deeper nesting than the parser accepts would only be rejected.
        if depth < c.max_depth.min(MAX_DEPTH) && self.rng.chance(c.group_probability) {
            return format!("({})", self.term(depth.saturating_add(1)));
        }
        if self.rng.chance(c.factor_probability) {
            return self.factor();
        }
        if self.rng.chance(c.annotation_probability / 3.0) {
            // An annotation on its own stands for the unity (spec/02 rule 6).
            return self.annotation();
        }
        let mut unit = self.simple_unit_candidate();
        unit.push_str(&self.exponent());
        if self.rng.chance(c.annotation_probability) {
            unit.push_str(&self.annotation());
        }
        unit
    }

    fn term(&mut self, depth: usize) -> String {
        let max = u64::try_from(self.config.max_components.max(1)).unwrap_or(1);
        let count = self.rng.below(max).saturating_add(1);
        let mut out = self.component(depth);
        for _ in 1..count {
            if self.budget == 0 {
                break;
            }
            out.push(if self.rng.chance(0.6) { '.' } else { '/' });
            out.push_str(&self.component(depth));
        }
        out
    }

    fn pair_candidate(&mut self, special: bool) -> (String, String) {
        let common = self.config.common && !self.common_groups.is_empty();
        let special_groups = if self.config.common && !self.common_special_groups.is_empty() {
            &self.common_special_groups
        } else {
            &self.special_groups
        };
        if special && let Some(group) = self.rng.choose(special_groups) {
            // Special atoms precede ordinary partners in both indexes.
            let count = group.partition_point(|a| a.is_special);
            let first = self.rng.index(count);
            let other = self.rng.index(group.len() - 1);
            let second = if other >= first { other + 1 } else { other };
            if let (Some(a), Some(b)) = (group.get(first), group.get(second)) {
                let (a, b) = if self.rng.chance(0.5) { (a, b) } else { (b, a) };
                return (a.code.clone(), b.code.clone());
            }
        }
        let groups = if common {
            &self.common_groups
        } else {
            &self.groups
        };
        let i = self.rng.index(groups.len());
        let Some(group) = groups.get(i) else {
            // No two atoms share a dimension: pair a unit with its canonical form.
            let unit = self.unit();
            let canonical = self.ucum.canonical(&unit).map(|c| c.unit());
            return (unit, canonical.unwrap_or_default());
        };
        let a = self.rng.choose(group).copied().unwrap_or(self.fallback);
        let b = self.rng.choose(group).copied().unwrap_or(self.fallback);
        (self.maybe_prefix(a), self.maybe_prefix(b))
    }

    fn invalid_candidate(&mut self) -> String {
        let u = self.unit();
        let v = self.unit();
        match self.rng.below(9) {
            0 => format!("{u}."),
            1 => format!("{u}../{v}"),
            2 => format!("({u}.{v}"),
            3 => format!("{u})"),
            4 => {
                let letters = b"abcdefghijklmnopqrstuvwxyz";
                let name: String = (0..6)
                    .filter_map(|_| self.rng.choose(letters).copied().map(char::from))
                    .collect();
                format!("[{name}]")
            }
            5 => {
                let atom = self.rng.choose(&self.non_metric).copied();
                let prefix = self.any_prefix();
                match (prefix, atom) {
                    (Some(p), Some(a)) => format!("{}{}", p.code, a.code),
                    _ => format!("{u}.."),
                }
            }
            6 => format!("{}{u}", self.rng.range_i32(2, 99)),
            7 => format!("{u} {v}"),
            _ => format!("{u}{{{}", self.annotation().trim_matches(['{', '}'])),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_non_metric_mutations_use_everyday_codes() {
        // spec/10 rule 9
        let mut generator = Generator::seeded(1)
            .unwrap()
            .with_config(Config::default().with_common(true));
        assert!(!generator.non_metric.is_empty());
        assert!(
            generator
                .non_metric
                .iter()
                .all(|a| COMMON_ATOMS.contains(&a.code.as_str()))
        );
        let mut seen = 0;
        for _ in 0..500 {
            let candidate = generator.invalid_expression();
            for atom in &generator.non_metric {
                if let Some(prefix) = candidate.strip_suffix(&atom.code)
                    && generator.ucum.prefix(prefix).is_some()
                {
                    assert!(COMMON_PREFIXES.contains(&prefix), "{candidate}");
                    seen += 1;
                }
            }
        }
        assert!(seen > 0);
    }

    #[test]
    fn everyday_codes_are_in_the_table() {
        let ucum = ucum_core::ucum().unwrap();
        for code in COMMON_ATOMS {
            assert!(ucum.atom(code).is_some(), "{code}");
        }
        for code in COMMON_PREFIXES {
            assert!(ucum.prefix(code).is_some(), "{code}");
        }
    }
}
