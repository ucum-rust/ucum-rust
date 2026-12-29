//! The registry: the loaded unit table plus every operation on unit
//! expressions.

use std::cmp::{Ordering, Reverse};
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use crate::ast::{Component, Expression, Operator, Term};
use crate::converter::{self, Converter, Route};
use crate::error::{Error, EssenceError, ParseError, SpecialUnitMisuse};
use crate::essence::{self, Atom, Definition, Prefix};
use crate::parser::{self, Case};
use crate::quantity::Quantity;
use crate::semantics::{self, AtomValue, Canonical, Dims, Failure, Magnitude, Value};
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
    prefix_order_ci: Vec<usize>,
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
        let mut prefix_order_ci = prefix_order.clone();
        prefix_order.sort_by_key(|&i| Reverse(prefixes.get(i).map_or(0, |p| p.code.len())));
        prefix_order_ci.sort_by_key(|&i| Reverse(prefixes.get(i).map_or(0, |p| p.code_ci.len())));
        Ok(Tables {
            prefixes,
            atoms,
            atom_cs,
            atom_ci,
            prefix_cs,
            prefix_order,
            prefix_order_ci,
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

    pub(crate) fn prefixes_longest_first(&self, case: Case) -> impl Iterator<Item = &Prefix> {
        let order = match case {
            Case::Sensitive => &self.prefix_order,
            Case::Insensitive => &self.prefix_order_ci,
        };
        order.iter().filter_map(|i| self.prefixes.get(*i))
    }
}

/// An explicit depth-first traversal keeps long definition chains off the
/// call stack. Each definition runs after its dependencies (spec/07 rule 4).
enum Work<'a> {
    Visit(&'a Atom),
    Define(&'a Atom, &'a Definition, Expression),
}

impl Tables {
    // Only the parser-bounded groups recurse here (spec/02 rule 9).
    fn dependencies<'a>(&'a self, term: &Term, out: &mut Vec<&'a Atom>) {
        for component in std::iter::once(&term.first).chain(term.rest.iter().map(|(_, c)| c)) {
            match component {
                Component::Unit { atom, .. } => {
                    if let Some(dependency) = self.find_atom(atom, Case::Sensitive) {
                        out.push(dependency);
                    }
                }
                Component::Group { term, .. } => self.dependencies(term, out),
                Component::Number { .. } | Component::Annotation(_) => {}
            }
        }
    }
}

fn route(source: &Value, target: &Value, from: &str, to: &str) -> Result<Route, Error> {
    Route::new(source, target).map_err(|_| Error::ExponentOverflow {
        expression: format!("{from} -> {to}"),
    })
}

fn own_dimension(atom: &Atom) -> AtomValue {
    AtomValue {
        magnitude: Magnitude::ONE,
        dims: Dims::from([(atom.code.clone(), 1)]),
        special: None,
    }
}

/// A loaded UCUM unit table and the operations on unit expressions.
///
/// Most programs use the shared instance from [`crate::ucum`], which loads
/// the embedded table once. [`Ucum::from_xml`] loads a different revision
/// of `ucum-essence.xml`.
///
/// ```
/// let ucum = ucum_core::ucum()?;
/// assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
/// assert!(ucum.is_commensurable("mg/dL", "g/L")?);
/// assert!(ucum.validate("mg/12h").is_err()); // needs a "." : mg/(12.h)
/// # Ok::<(), ucum_core::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct Ucum {
    tables: Tables,
    values: HashMap<String, AtomValue>,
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
        let mut registry = Ucum {
            values: HashMap::with_capacity(tables.atoms.len()),
            tables,
            version: essence.version,
            revision_date: essence.revision_date,
        };
        registry.resolve_definitions()?;
        Ok(registry)
    }

    fn resolve_definitions(&mut self) -> Result<(), EssenceError> {
        let mut visiting = HashSet::new();
        let mut stack = Vec::new();
        let mut dependencies = Vec::new();
        for root in &self.tables.atoms {
            stack.push(Work::Visit(root));
            while let Some(work) = stack.pop() {
                match work {
                    Work::Visit(atom) => {
                        if self.values.contains_key(&atom.code) {
                            continue;
                        }
                        let Some(definition) = &atom.definition else {
                            self.values.insert(atom.code.clone(), own_dimension(atom));
                            continue;
                        };
                        if !visiting.insert(&atom.code) {
                            return Err(EssenceError::Cycle(atom.code.clone()));
                        }
                        let text = definition
                            .function
                            .as_ref()
                            .map_or(&definition.unit, |f| &f.unit);
                        let tree =
                            parser::parse(&self.tables, text, Case::Sensitive).map_err(|e| {
                                EssenceError::InvalidDefinition {
                                    code: atom.code.clone(),
                                    reason: e.to_string(),
                                }
                            })?;
                        self.tables.dependencies(&tree.term, &mut dependencies);
                        stack.push(Work::Define(atom, definition, tree));
                        stack.extend(dependencies.drain(..).rev().map(Work::Visit));
                    }
                    Work::Define(atom, definition, tree) => {
                        let value =
                            self.definition_value(atom, definition, &tree)
                                .map_err(|e| {
                                    let reason = match e {
                                        Failure::Essence(error) => return error,
                                        Failure::Special(misuse) => misuse.to_string(),
                                        Failure::Overflow => "exponent overflow".to_string(),
                                    };
                                    EssenceError::InvalidDefinition {
                                        code: atom.code.clone(),
                                        reason,
                                    }
                                })?;
                        visiting.remove(&atom.code);
                        self.values.insert(atom.code.clone(), value);
                    }
                }
            }
        }
        Ok(())
    }

    fn definition_value(
        &self,
        atom: &Atom,
        definition: &Definition,
        tree: &Expression,
    ) -> Result<AtomValue, Failure> {
        let value = semantics::evaluate(tree, self)?;
        if value.special.is_some() {
            return Err(Failure::Essence(EssenceError::InvalidDefinition {
                code: atom.code.clone(),
                reason: "a definition cannot use a special unit".to_string(),
            }));
        }
        if let Some(function) = &definition.function {
            let Some(special) = SpecialFunction::from_name(&function.name) else {
                return Err(Failure::Essence(EssenceError::UnknownFunction {
                    code: atom.code.clone(),
                    function: function.name.clone(),
                }));
            };
            return Ok(AtomValue {
                magnitude: Magnitude::from_decimal(&function.value_text).mul(value.magnitude)?,
                dims: value.dims,
                special: Some(special),
            });
        }
        if atom.is_arbitrary
            && !value
                .dims
                .keys()
                .any(|code| self.atom(code).is_some_and(|a| a.is_arbitrary))
        {
            // Independent arbitrary units have their own dimensions (spec/06 rule 1).
            return Ok(own_dimension(atom));
        }
        Ok(AtomValue {
            magnitude: Magnitude::from_decimal(&definition.value_text).mul(value.magnitude)?,
            dims: value.dims,
            special: None,
        })
    }

    pub(crate) fn atom_value(&self, code: &str) -> Result<&AtomValue, Failure> {
        self.values.get(code).ok_or_else(|| {
            Failure::Essence(EssenceError::InvalidDefinition {
                code: code.to_string(),
                reason: "unresolved atom".to_string(),
            })
        })
    }

    pub(crate) fn prefix_value(&self, code: &str) -> Magnitude {
        self.prefix(code)
            .map_or(Magnitude::from_f64(f64::NAN), |p| {
                Magnitude::from_decimal(&p.value_text)
            })
    }

    /// The UCUM version of the loaded table, e.g. `2.3`.
    pub fn version(&self) -> &str {
        &self.version
    }

    /// The revision date of the loaded table, e.g. `2026-12-08`.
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

    /// Atoms whose code, case-insensitive code, name, print symbol, or
    /// property contains `query`, ignoring case. Exact code matches come
    /// first, then the rest in table order (spec/01 rule 6).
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
                || contains(&atom.code_ci)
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
    /// case-insensitive codes. For example, `MG/DL` becomes `mg/dl`.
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
        semantics::evaluate(tree, self).map_err(|f| self.fail(text, f))
    }

    /// Reduce an expression to canonical form (spec/04 rule 4).
    ///
    /// ```
    /// let c = ucum_core::ucum()?.canonical("N")?;
    /// assert_eq!(c.unit(), "g.m.s-2");
    /// assert_eq!(c.magnitude(), 1000.0);
    /// # Ok::<(), ucum_core::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`Error::Parse`] for an invalid expression; [`Error::SpecialUnit`]
    /// for a special unit, which has no canonical multiple (spec/05 rule 4).
    /// [`Error::NonFinite`] if the magnitude cannot be represented as a
    /// positive finite `f64` (spec/04 rule 8).
    pub fn canonical(&self, expression: &str) -> Result<Canonical, Error> {
        let value = self.proper(expression)?;
        let magnitude = value.magnitude.to_f64();
        if !magnitude.is_finite() || magnitude <= 0.0 {
            return Err(Error::NonFinite {
                expression: expression.to_string(),
            });
        }
        Ok(Canonical {
            magnitude: value.magnitude,
            dims: value.dims,
        })
    }

    // Quantity arithmetic can cancel scales outside the range of f64.
    fn proper(&self, expression: &str) -> Result<Value, Error> {
        let value = self.evaluate(expression)?;
        if value.special.is_some() {
            return Err(Error::SpecialUnit {
                expression: expression.to_string(),
                misuse: SpecialUnitMisuse::NoRatioScale,
            });
        }
        Ok(value)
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
    /// let ucum = ucum_core::ucum()?;
    /// assert_eq!(ucum.convert(6.3, "mm", "m")?, 0.0063);
    /// let f = ucum.convert(37.0, "Cel", "[degF]")?;
    /// assert!((f - 98.6).abs() < 1e-9);
    /// # Ok::<(), ucum_core::Error>(())
    /// ```
    ///
    /// To convert many values between the same units, use [`Ucum::converter`].
    ///
    /// # Errors
    ///
    /// [`Error::NotCommensurable`] when the units measure different things;
    /// [`Error::NonFinite`] when the result is infinite or NaN; and the
    /// errors of [`Ucum::canonical`] other than `NoRatioScale`.
    pub fn convert(&self, value: f64, from: &str, to: &str) -> Result<f64, Error> {
        let conversion = || format!("{value} {from} -> {to}");
        let (source, target) = self.commensurable(from, to, conversion)?;
        if !value.is_finite() {
            return Err(Error::NonFinite {
                expression: conversion(),
            });
        }
        converter::finite(route(&source, &target, from, to)?, value, from, to)
    }

    /// Read a pair of units once, to convert many values (spec/04 rule 11).
    ///
    /// ```
    /// let to_meters = ucum_core::ucum()?.converter("[ft_i]", "m")?;
    /// assert_eq!(to_meters.convert(1.0)?, 0.3048);
    /// assert_eq!(to_meters.convert(10.0)?, 3.048);
    /// # Ok::<(), ucum_core::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The errors of [`Ucum::convert`] that come from the units, whatever the
    /// value. That includes [`Error::NonFinite`] for a target whose scale is
    /// zero.
    pub fn converter(&self, from: &str, to: &str) -> Result<Converter, Error> {
        let (source, target) = self.commensurable(from, to, || format!("{from} -> {to}"))?;
        Ok(Converter {
            route: route(&source, &target, from, to)?,
            from: from.to_string(),
            to: to.to_string(),
        })
    }

    /// Evaluate both units of a conversion, which must be commensurable.
    /// `conversion` describes it, for a target whose scale is zero.
    fn commensurable(
        &self,
        from: &str,
        to: &str,
        conversion: impl Fn() -> String,
    ) -> Result<(Value, Value), Error> {
        let source = self.evaluate(from)?;
        let check = |target: &Value| {
            if source.dims == target.dims {
                return Ok(());
            }
            Err(Error::NotCommensurable {
                from: from.to_string(),
                to: to.to_string(),
                from_dimension: semantics::dims_to_string(&source.dims),
                to_dimension: semantics::dims_to_string(&target.dims),
            })
        };
        // Preserve the division-by-zero diagnostic only for an otherwise valid,
        // commensurable target whose overall scale evaluates to zero.
        let target = match self.evaluate(to) {
            Ok(target) => target,
            Err(
                zero_err @ Error::Parse {
                    error: ParseError::ZeroFactor { .. },
                    ..
                },
            ) => {
                let tree = parser::parse_allowing_zero_factor(&self.tables, to, Case::Sensitive)
                    .map_err(|error| Error::Parse {
                        expression: to.to_string(),
                        error,
                    })?;
                let candidate = self.evaluate_tree(to, &tree)?;
                check(&candidate)?;
                if candidate.magnitude.is_zero() {
                    return Err(Error::NonFinite {
                        expression: conversion(),
                    });
                }
                return Err(zero_err);
            }
            Err(other) => return Err(other),
        };
        check(&target)?;
        Ok((source, target))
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
        let (number, unit) = match text.split_once(char::is_whitespace) {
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
        let left = self.proper(&a.unit)?;
        let right = self.proper(&b.unit)?;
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
        let combined =
            semantics::combine(left, right, operator).map_err(|f| self.fail(&joined, f))?;
        if !a.value.is_finite() || !b.value.is_finite() {
            return Err(Error::NonFinite { expression: joined });
        }
        let value =
            combined
                .magnitude
                .combine_values(a.value, b.value, operator == Operator::Divide);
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

    /// Compare two quantities (spec/04 rule 9). `None` when either value is
    /// NaN.
    ///
    /// The answer is `a`'s order against `b` converted to `a`'s unit, except
    /// that an exact match in either direction normally counts as equality.
    /// If the other direction distinguishes zero from a nonzero value, that
    /// distinction takes precedence (spec/04 rule 9). On a
    /// decreasing scale such as `[pH]`, a greater value is a smaller quantity;
    /// compared with a unit on an increasing scale, the order is that of
    /// `a`'s unit.
    ///
    /// Both source values must be in their domains. If conversion overflows
    /// in one direction, the finite direction determines the order.
    /// A finite logarithmic level always represents a positive quantity,
    /// even when conversion to the other unit would round it to zero.
    ///
    /// Values are `f64`s: `0.1 [ft_i]` is greater than `1.2 [in_i]`, because
    /// twelve times the `f64` nearest 0.1 is greater than the `f64` nearest
    /// 1.2. To allow a tolerance, use [`Ucum::convert`] and compare the
    /// numbers yourself.
    ///
    /// ```
    /// use std::cmp::Ordering;
    /// use ucum_core::Quantity;
    ///
    /// let ucum = ucum_core::ucum()?;
    /// let body = Quantity::new(37.0, "Cel");
    /// let same = Quantity::new(98.6, "[degF]");
    /// assert_eq!(ucum.compare(&body, &same)?, Some(Ordering::Equal));
    /// assert_eq!(ucum.compare(&same, &body)?, Some(Ordering::Equal));
    /// # Ok::<(), ucum_core::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Ucum::convert`], including when the units are not commensurable.
    pub fn compare(&self, a: &Quantity, b: &Quantity) -> Result<Option<Ordering>, Error> {
        let (right, left) =
            self.commensurable(&b.unit, &a.unit, || format!("{} -> {}", b.unit, a.unit))?;
        if a.value.is_nan() || b.value.is_nan() {
            return Ok(None);
        }
        for (q, unit) in [(a, &left), (b, &right)] {
            if !q.value.is_finite()
                || (q.value < 0.0 && matches!(unit.special, Some((SpecialFunction::Sqrt, _))))
            {
                return Err(Error::NonFinite {
                    expression: q.to_string(),
                });
            }
        }
        // A logarithm has a strictly positive reference quantity (spec/05
        // rule 1). A nonpositive proper value cannot convert back to a level,
        // so a rounded exponential alone could give false equality.
        match (left.special, right.special) {
            (None, Some((f, _))) if a.value <= 0.0 && f.log_factor().is_some() => {
                return Ok(Some(Ordering::Less));
            }
            (Some((f, _)), None) if b.value <= 0.0 && f.log_factor().is_some() => {
                return Ok(Some(if f.is_decreasing() {
                    Ordering::Less
                } else {
                    Ordering::Greater
                }));
            }
            _ => {}
        }
        let decreasing = |v: &Value| v.special.is_some_and(|(f, _)| f.is_decreasing());
        let opposite = decreasing(&left) != decreasing(&right);
        let convert = |q: &Quantity, src: &Value, dst: &Value, to: &str| {
            converter::finite(route(src, dst, &q.unit, to)?, q.value, &q.unit, to)
        };
        let forward = convert(b, &right, &left, &a.unit);
        let backward = convert(a, &left, &right, &b.unit);
        // Underflow or addition of an offset can erase a small difference
        // in one direction. Prefer the scale that still distinguishes zero.
        let order = |x: f64, y: f64| (x.partial_cmp(&y), x == 0.0 || y == 0.0);
        let forward = forward.map(|v| order(a.value, v));
        let backward = backward.map(|v| {
            if opposite {
                order(b.value, v)
            } else {
                order(v, b.value)
            }
        });
        // Both comparisons now use the first scale's direction. A single
        // representable direction suffices, even if the other overflows.
        match (forward, backward) {
            (Ok((x, true)), Ok((Some(Ordering::Equal), _)))
            | (Ok((Some(Ordering::Equal), _)), Ok((x, true))) => Ok(x),
            (Ok((x, _)), Ok((y, _))) if x != y => Ok(Some(Ordering::Equal)),
            (Ok((order, _)), _) | (_, Ok((order, _))) => Ok(order),
            (Err(error), Err(_)) => Err(error),
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unresolved_tree_reports_the_missing_atom() {
        // A definition may have parsed before its dependencies were resolved.
        let u = ucum().unwrap();
        let tree = u.parse("m").unwrap();
        let empty = Ucum::from_xml("<root/>").unwrap();
        let mut dependencies = Vec::new();
        empty.tables.dependencies(&tree.term, &mut dependencies);
        assert!(dependencies.is_empty());
        assert_eq!(crate::display::display_name(&empty.tables, &tree), "(m)");
        assert!(matches!(empty.evaluate_tree("m",&tree),
            Err(Error::Essence(EssenceError::InvalidDefinition { code, reason }))
                if code == "m" && reason == "unresolved atom"));
    }
}
