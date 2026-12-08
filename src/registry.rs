//! The registry: the loaded unit table plus every operation on unit
//! expressions.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::OnceLock;

use crate::ast::{Expression, Operator};
use crate::error::{Error, EssenceError, SpecialUnitMisuse};
use crate::essence::{self, Atom, Prefix};
use crate::parser::{self, Case};
use crate::quantity::Quantity;
use crate::semantics::{self, AtomValue, Canonical, Dims, Failure, Magnitude, Source, Value};
use crate::special::SpecialFunction;

/// Lookup tables over the essence, shared by the parser and evaluator.
#[derive(Debug, Clone)]
pub(crate) struct Tables {
    prefixes: Vec<Prefix>,
    atoms: Vec<Atom>,
    atom_cs: HashMap<String, usize>,
    atom_ci: HashMap<String, usize>,
    prefix_cs: HashMap<String, usize>,
    /// Prefix indices, longest code first, so `da` is tried before `d`.
    prefix_order: Vec<usize>,
}

impl Tables {
    fn new(prefixes: Vec<Prefix>, atoms: Vec<Atom>) -> Result<Tables, EssenceError> {
        let mut atom_cs = HashMap::new();
        let mut atom_ci = HashMap::new();
        for (index, atom) in atoms.iter().enumerate() {
            if atom_cs.insert(atom.code.clone(), index).is_some() {
                return Err(EssenceError::DuplicateCode(atom.code.clone()));
            }
            // Case-insensitive codes may collide (`[iU]` and `[IU]` are
            // both `[IU]`); the first in table order wins (spec/03 rule 5).
            atom_ci
                .entry(atom.code_ci.to_ascii_uppercase())
                .or_insert(index);
        }
        let mut prefix_cs = HashMap::new();
        for (index, prefix) in prefixes.iter().enumerate() {
            if prefix_cs.insert(prefix.code.clone(), index).is_some() {
                return Err(EssenceError::DuplicateCode(prefix.code.clone()));
            }
        }
        let mut prefix_order: Vec<usize> = (0..prefixes.len()).collect();
        prefix_order.sort_by(|a, b| {
            let len = |i: &usize| prefixes.get(*i).map_or(0, |p| p.code.len());
            len(b).cmp(&len(a)).then(a.cmp(b))
        });
        Ok(Tables {
            prefixes,
            atoms,
            atom_cs,
            atom_ci,
            prefix_cs,
            prefix_order,
        })
    }

    pub(crate) fn find_atom(&self, code: &str, case: Case) -> Option<&Atom> {
        let index = match case {
            Case::Sensitive => self.atom_cs.get(code),
            Case::Insensitive => self.atom_ci.get(&code.to_ascii_uppercase()),
        };
        index.and_then(|i| self.atoms.get(*i))
    }

    pub(crate) fn prefix(&self, code: &str) -> Option<&Prefix> {
        self.prefix_cs.get(code).and_then(|i| self.prefixes.get(*i))
    }

    pub(crate) fn prefixes_longest_first(&self) -> impl Iterator<Item = &Prefix> {
        self.prefix_order
            .iter()
            .filter_map(|i| self.prefixes.get(*i))
    }
}

/// Resolves every atom's canonical value while the registry is built,
/// following definitions recursively and detecting cycles (spec/07 rule 4).
struct Resolver<'a> {
    tables: &'a Tables,
    values: Vec<Option<AtomValue>>,
    visiting: Vec<bool>,
}

impl Resolver<'_> {
    fn resolve(&mut self, index: usize) -> Result<AtomValue, Failure> {
        if let Some(Some(value)) = self.values.get(index) {
            return Ok(value.clone());
        }
        let Some(atom) = self.tables.atoms.get(index) else {
            return Err(Failure::Essence(EssenceError::Cycle(String::new())));
        };
        if self.visiting.get(index).copied().unwrap_or(false) {
            return Err(Failure::Essence(EssenceError::Cycle(atom.code.clone())));
        }
        if let Some(flag) = self.visiting.get_mut(index) {
            *flag = true;
        }
        let value = self.compute(atom)?;
        if let Some(flag) = self.visiting.get_mut(index) {
            *flag = false;
        }
        if let Some(slot) = self.values.get_mut(index) {
            *slot = Some(value.clone());
        }
        Ok(value)
    }

    fn evaluate_definition(&mut self, code: &str, text: &str) -> Result<Value, Failure> {
        let invalid = |reason: String| {
            Failure::Essence(EssenceError::InvalidDefinition {
                code: code.to_string(),
                reason,
            })
        };
        let expression = parser::parse(self.tables, text, Case::Sensitive)
            .map_err(|e| invalid(e.to_string()))?;
        let value = semantics::evaluate(&expression, self)?;
        if value.special.is_some() {
            return Err(invalid(
                "a definition cannot use a special unit".to_string(),
            ));
        }
        Ok(value)
    }

    fn compute(&mut self, atom: &Atom) -> Result<AtomValue, Failure> {
        let own_dimension = || AtomValue {
            magnitude: Magnitude::ONE,
            dims: Dims::from([(atom.code.clone(), 1)]),
            special: None,
        };
        let Some(definition) = atom.definition.as_ref() else {
            // A base unit is its own dimension (spec/04 rule 4).
            return Ok(own_dimension());
        };
        if let Some(function) = &definition.function {
            let Some(special) = SpecialFunction::from_name(&function.name) else {
                return Err(Failure::Essence(EssenceError::UnknownFunction {
                    code: atom.code.clone(),
                    function: function.name.clone(),
                }));
            };
            let unit = self.evaluate_definition(&atom.code, &function.unit)?;
            return Ok(AtomValue {
                magnitude: Magnitude::from_f64(function.value).mul(unit.magnitude)?,
                dims: unit.dims,
                special: Some(special),
            });
        }
        let value = self.evaluate_definition(&atom.code, &definition.unit)?;
        if atom.is_arbitrary && !value.dims.keys().any(|code| self.is_arbitrary(code)) {
            // An arbitrary unit not defined in terms of another arbitrary
            // unit is a dimension of its own (spec/06 rule 1).
            return Ok(own_dimension());
        }
        Ok(AtomValue {
            magnitude: Magnitude::from_decimal(&definition.value_text).mul(value.magnitude)?,
            dims: value.dims,
            special: None,
        })
    }

    fn is_arbitrary(&self, code: &str) -> bool {
        self.tables
            .find_atom(code, Case::Sensitive)
            .is_some_and(|atom| atom.is_arbitrary)
    }
}

impl Source for Resolver<'_> {
    fn atom_value(&mut self, code: &str) -> Result<AtomValue, Failure> {
        match self.tables.atom_cs.get(code).copied() {
            Some(index) => self.resolve(index),
            None => Err(Failure::Essence(EssenceError::InvalidDefinition {
                code: code.to_string(),
                reason: "unknown atom".to_string(),
            })),
        }
    }

    fn prefix_value(&self, code: &str) -> Magnitude {
        self.tables
            .prefix(code)
            .map_or(Magnitude::from_f64(f64::NAN), |p| {
                Magnitude::from_decimal(&p.value_text)
            })
    }
}

/// Read-only evaluation against the finished registry.
struct Lookup<'a> {
    ucum: &'a Ucum,
}

impl Source for Lookup<'_> {
    fn atom_value(&mut self, code: &str) -> Result<AtomValue, Failure> {
        self.ucum
            .tables
            .atom_cs
            .get(code)
            .and_then(|i| self.ucum.values.get(*i))
            .cloned()
            .ok_or_else(|| {
                Failure::Essence(EssenceError::InvalidDefinition {
                    code: code.to_string(),
                    reason: "unknown atom".to_string(),
                })
            })
    }

    fn prefix_value(&self, code: &str) -> Magnitude {
        self.ucum
            .tables
            .prefix(code)
            .map_or(Magnitude::from_f64(f64::NAN), |p| {
                Magnitude::from_decimal(&p.value_text)
            })
    }
}

/// A loaded UCUM unit table and the operations on unit expressions.
///
/// Most programs use the shared instance from [`crate::ucum`], which loads
/// the embedded table once. [`Ucum::from_xml`] loads a different revision
/// of `ucum-essence.xml`.
///
/// ```
/// let ucum = ucum_rust::ucum()?;
/// assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
/// assert!(ucum.is_commensurable("mg/dL", "g/L")?);
/// assert!(ucum.validate("mg/12h").is_err()); // needs a "." : mg/(12.h)
/// # Ok::<(), ucum_rust::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct Ucum {
    tables: Tables,
    values: Vec<AtomValue>,
    version: String,
    revision_date: String,
}

impl Ucum {
    /// Load the embedded official table (spec/07 rule 1).
    ///
    /// # Errors
    ///
    /// Only if the embedded table is corrupt, which the crate's tests rule
    /// out; the error is returned rather than panicking all the same.
    pub fn new() -> Result<Ucum, EssenceError> {
        Ucum::from_xml(essence::ESSENCE_XML)
    }

    /// Load a table from the text of a `ucum-essence.xml` file.
    ///
    /// # Errors
    ///
    /// When the XML is malformed, a required field is missing, a number does
    /// not parse, a code is duplicated, a definition is invalid or circular,
    /// or a special unit uses an unknown function.
    pub fn from_xml(xml: &str) -> Result<Ucum, EssenceError> {
        let essence = essence::parse(xml)?;
        let tables = Tables::new(essence.prefixes, essence.atoms)?;
        let count = tables.atoms.len();
        let mut resolver = Resolver {
            tables: &tables,
            values: vec![None; count],
            visiting: vec![false; count],
        };
        let mut values = Vec::with_capacity(count);
        for index in 0..count {
            let value = resolver.resolve(index).map_err(|failure| match failure {
                Failure::Essence(e) => e,
                Failure::Special(misuse) => EssenceError::InvalidDefinition {
                    code: tables
                        .atoms
                        .get(index)
                        .map_or_else(String::new, |a| a.code.clone()),
                    reason: misuse.to_string(),
                },
                Failure::Overflow => EssenceError::InvalidDefinition {
                    code: tables
                        .atoms
                        .get(index)
                        .map_or_else(String::new, |a| a.code.clone()),
                    reason: "exponent overflow".to_string(),
                },
            })?;
            values.push(value);
        }
        Ok(Ucum {
            tables,
            values,
            version: essence.version,
            revision_date: essence.revision_date,
        })
    }

    /// The UCUM version of the loaded table, e.g. `2.2`.
    pub fn version(&self) -> &str {
        &self.version
    }

    /// The revision date of the loaded table, e.g. `2024-06-17`.
    pub fn revision_date(&self) -> &str {
        &self.revision_date
    }

    /// Every prefix, in table order.
    pub fn prefixes(&self) -> &[Prefix] {
        &self.tables.prefixes
    }

    /// Every unit atom (base units first), in table order.
    pub fn atoms(&self) -> &[Atom] {
        &self.tables.atoms
    }

    /// The atom with this case-sensitive code.
    pub fn atom(&self, code: &str) -> Option<&Atom> {
        self.tables.find_atom(code, Case::Sensitive)
    }

    /// The prefix with this case-sensitive code.
    pub fn prefix(&self, code: &str) -> Option<&Prefix> {
        self.tables.prefix(code)
    }

    /// Atoms whose code, name, print symbol, or property contains `query`,
    /// ignoring ASCII case. Exact code matches come first, then the rest in
    /// table order (spec/01 rule 6).
    pub fn search(&self, query: &str) -> Vec<&Atom> {
        let needle = query.to_lowercase();
        if needle.is_empty() {
            return Vec::new();
        }
        let contains = |text: &str| text.to_lowercase().contains(&needle);
        let mut exact = Vec::new();
        let mut partial = Vec::new();
        for atom in &self.tables.atoms {
            if atom.code.to_lowercase() == needle || atom.code_ci.to_lowercase() == needle {
                exact.push(atom);
            } else if contains(&atom.code)
                || atom.names.iter().any(|n| contains(n))
                || atom.print_symbol.as_deref().is_some_and(contains)
                || contains(&atom.property)
            {
                partial.push(atom);
            }
        }
        exact.extend(partial);
        exact
    }

    /// Parse a case-sensitive expression into its syntax tree.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] when the expression is not valid UCUM.
    pub fn parse(&self, expression: &str) -> Result<Expression, Error> {
        self.parse_with(expression, Case::Sensitive)
    }

    /// Parse an expression with the given case convention. The tree's
    /// `Display` is always the case-sensitive form, so this also translates
    /// case-insensitive codes: `MG/DL` becomes `mg/dL`.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] when the expression is not valid UCUM.
    pub fn parse_with(&self, expression: &str, case: Case) -> Result<Expression, Error> {
        parser::parse(&self.tables, expression, case).map_err(|error| Error::Parse {
            expression: expression.to_string(),
            error,
        })
    }

    /// Check that an expression is valid UCUM: well-formed, with every
    /// symbol a known atom or a prefix on a metric atom (spec/02, spec/03).
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] describing the first problem found.
    pub fn validate(&self, expression: &str) -> Result<(), Error> {
        self.parse(expression).map(|_| ())
    }

    fn fail(&self, expression: &str, failure: Failure) -> Error {
        match failure {
            Failure::Special(misuse) => Error::SpecialUnit {
                expression: expression.to_string(),
                misuse,
            },
            Failure::Overflow => Error::ExponentOverflow {
                expression: expression.to_string(),
            },
            Failure::Essence(e) => Error::Essence(e),
        }
    }

    fn evaluate(&self, expression: &str) -> Result<Value, Error> {
        let tree = self.parse(expression)?;
        self.evaluate_tree(expression, &tree)
    }

    fn evaluate_tree(&self, text: &str, tree: &Expression) -> Result<Value, Error> {
        semantics::evaluate(tree, &mut Lookup { ucum: self }).map_err(|f| self.fail(text, f))
    }

    /// Reduce an expression to canonical form (spec/04 rule 4).
    ///
    /// ```
    /// let c = ucum_rust::ucum()?.canonical("N")?;
    /// assert_eq!(c.unit(), "g.m.s-2");
    /// assert_eq!(c.magnitude(), 1000.0);
    /// # Ok::<(), ucum_rust::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for an invalid expression; [`Error::SpecialUnit`]
    /// for a special unit, which has no canonical multiple (spec/05 rule 4).
    pub fn canonical(&self, expression: &str) -> Result<Canonical, Error> {
        let value = self.evaluate(expression)?;
        if value.special.is_some() {
            return Err(Error::SpecialUnit {
                expression: expression.to_string(),
                misuse: SpecialUnitMisuse::NoRatioScale,
            });
        }
        Ok(Canonical {
            magnitude: value.magnitude,
            dims: value.dims,
        })
    }

    /// Whether two expressions measure the same kind of quantity, so that
    /// one converts to the other (spec/04 rule 6). Special units compare by
    /// their proper unit: `Cel` is commensurable with `K`.
    ///
    /// # Errors
    ///
    /// When either expression is invalid or misuses a special unit.
    pub fn is_commensurable(&self, a: &str, b: &str) -> Result<bool, Error> {
        Ok(self.evaluate(a)?.dims == self.evaluate(b)?.dims)
    }

    /// Convert `value` from one unit to another (spec/04 rule 7, spec/05
    /// rule 2).
    ///
    /// ```
    /// let ucum = ucum_rust::ucum()?;
    /// assert_eq!(ucum.convert(6.3, "mm", "m")?, 0.0063);
    /// let f = ucum.convert(37.0, "Cel", "[degF]")?;
    /// assert!((f - 98.6).abs() < 1e-9);
    /// # Ok::<(), ucum_rust::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::NotCommensurable`] when the units measure different things;
    /// [`Error::NonFinite`] when the result is infinite or NaN; and the
    /// errors of [`Ucum::canonical`] other than `NoRatioScale`.
    pub fn convert(&self, value: f64, from: &str, to: &str) -> Result<f64, Error> {
        let source = self.evaluate(from)?;
        let target = self.evaluate(to)?;
        if source.dims != target.dims {
            return Err(Error::NotCommensurable {
                from: from.to_string(),
                to: to.to_string(),
                from_dimension: semantics::dims_to_string(&source.dims),
                to_dimension: semantics::dims_to_string(&target.dims),
            });
        }
        let overflow = |_| Error::ExponentOverflow {
            expression: format!("{from} -> {to}"),
        };
        let result = match (source.special, target.special) {
            // Both proper: one ratio, one rounding (spec/04 rule 8).
            (None, None) => source
                .magnitude
                .div(target.magnitude)
                .map_err(overflow)?
                .scale(value),
            (Some((function, u)), None) => {
                let canonical = function.to_canonical(source.magnitude.scale(value), u.to_f64());
                canonical / target.magnitude.to_f64()
            }
            (None, Some((function, u))) => {
                let canonical = source.magnitude.scale(value);
                function.from_canonical(canonical, u.to_f64()) / target.magnitude.to_f64()
            }
            (Some((f, fu)), Some((g, gu))) => {
                let canonical = f.to_canonical(source.magnitude.scale(value), fu.to_f64());
                g.from_canonical(canonical, gu.to_f64()) / target.magnitude.to_f64()
            }
        };
        if result.is_finite() {
            Ok(result)
        } else {
            Err(Error::NonFinite {
                expression: format!("{value} {from} -> {to}"),
            })
        }
    }

    /// A human-readable name for an expression, in the format of the UCUM
    /// functional tests (spec/08): `mm` is `(millimeter)`, and
    /// `m3.kg-1` is `(meter ^ 3) * (kilogram ^ -1)`. The empty string,
    /// which UCUM does not allow as an expression, names the unity:
    /// `(unity)`.
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] when the expression is not valid.
    pub fn display_name(&self, expression: &str) -> Result<String, Error> {
        if expression.is_empty() {
            return Ok("(unity)".to_string());
        }
        let tree = self.parse(expression)?;
        Ok(crate::display::display_name(&self.tables, &tree))
    }

    /// Parse `"<number> <unit>"`, e.g. `"35.5 km/h"`. A bare number has
    /// the unity `1` as its unit (spec/04 rule 10).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidNumber`] when the number does not parse or is not
    /// finite; [`Error::Parse`] when the unit is not valid.
    pub fn parse_quantity(&self, text: &str) -> Result<Quantity, Error> {
        let text = text.trim();
        let (number, unit) = match text.split_once(|c: char| c.is_ascii_whitespace()) {
            Some((number, unit)) => (number, unit.trim()),
            None => (text, "1"),
        };
        let value = number
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .ok_or_else(|| Error::InvalidNumber(number.to_string()))?;
        self.validate(unit)?;
        Ok(Quantity::new(value, unit))
    }

    /// Express a quantity in another unit.
    ///
    /// # Errors
    ///
    /// As [`Ucum::convert`].
    pub fn convert_quantity(&self, quantity: &Quantity, to: &str) -> Result<Quantity, Error> {
        Ok(Quantity::new(
            self.convert(quantity.value, &quantity.unit, to)?,
            to,
        ))
    }

    fn arithmetic(
        &self,
        a: &Quantity,
        b: &Quantity,
        operator: Operator,
    ) -> Result<Quantity, Error> {
        let left = self.canonical(&a.unit)?;
        let right = self.canonical(&b.unit)?;
        let wrap = |canonical: Canonical| Value {
            magnitude: canonical.magnitude,
            dims: canonical.dims,
            special: None,
        };
        let joined = format!(
            "({}){}({})",
            a.unit,
            if operator == Operator::Divide {
                "/"
            } else {
                "."
            },
            b.unit
        );
        let combined = semantics::combine(wrap(left), wrap(right), operator)
            .map_err(|f| self.fail(&joined, f))?;
        let value = match operator {
            Operator::Multiply => combined.magnitude.scale(a.value * b.value),
            Operator::Divide => combined.magnitude.scale(a.value / b.value),
        };
        if !value.is_finite() {
            return Err(Error::NonFinite { expression: joined });
        }
        Ok(Quantity::new(
            value,
            semantics::dims_to_string(&combined.dims),
        ))
    }

    /// Multiply two quantities. The result is in canonical units
    /// (spec/04 rule 9): `1.5 g` times `2 m` is `3 g.m`.
    ///
    /// # Errors
    ///
    /// When either unit is invalid or special, or the result overflows.
    pub fn multiply(&self, a: &Quantity, b: &Quantity) -> Result<Quantity, Error> {
        self.arithmetic(a, b, Operator::Multiply)
    }

    /// Divide one quantity by another. The result is in canonical units
    /// (spec/04 rule 9), so dividing commensurable quantities gives a pure
    /// number with unit `1`.
    ///
    /// # Errors
    ///
    /// When either unit is invalid or special, or the result is not finite.
    pub fn divide(&self, a: &Quantity, b: &Quantity) -> Result<Quantity, Error> {
        self.arithmetic(a, b, Operator::Divide)
    }

    /// Compare two quantities by converting `b` into `a`'s unit.
    /// `None` when either value is NaN.
    ///
    /// # Errors
    ///
    /// As [`Ucum::convert`], including when the units are not commensurable.
    pub fn compare(&self, a: &Quantity, b: &Quantity) -> Result<Option<Ordering>, Error> {
        let b_in_a = self.convert(b.value, &b.unit, &a.unit)?;
        Ok(a.value.partial_cmp(&b_in_a))
    }
}

static SHARED: OnceLock<Result<Ucum, EssenceError>> = OnceLock::new();

/// The shared registry over the embedded table, loaded on first use.
///
/// # Errors
///
/// [`Error::Essence`] if the embedded table failed to load, which the
/// crate's own tests rule out.
pub fn ucum() -> Result<&'static Ucum, Error> {
    SHARED
        .get_or_init(Ucum::new)
        .as_ref()
        .map_err(|e| Error::Essence(e.clone()))
}
