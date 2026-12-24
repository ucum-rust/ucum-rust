//! # ucum-core
//!
//! The logic of the `ucum` crate, which re-exports it.
//!
//! The [Unified Code for Units of Measure](https://ucum.org/) (UCUM) for
//! Rust: parse and validate unit expressions, reduce them to canonical
//! form, test commensurability, and convert values — including special
//! units on non-ratio scales (`Cel`, `[degF]`, `[pH]`, `B[SPL]`, …)
//! and arbitrary units (`[iU]`, `[CFU]`, …).
//!
//! The crate has no runtime dependencies. It embeds the official, unmodified
//! `ucum-essence.xml` table (UCUM 2.3, revision 2026-12-08) and reads it
//! on first use; [`Ucum::from_xml`] loads any other revision. It passes
//! the UCUM functional test suite (validation, display names, conversion,
//! multiplication, and division), except conversion case 3-124, which expects
//! an outdated value of `[mu_0]`.
//!
//! ## Quick start
//!
//! ```
//! use ucum_core::{ucum, Quantity};
//!
//! let ucum = ucum()?;
//!
//! // Validate.
//! assert!(ucum.validate("mg/dL").is_ok());
//! assert!(ucum.validate("mg/dl").is_ok()); // "l" and "L" are both liter
//! assert!(ucum.validate("kg[in_i]").is_err()); // prefix on a non-metric unit
//!
//! // Convert, including special units.
//! assert_eq!(ucum.convert(1.0, "[ft_i]", "[in_i]")?, 12.0);
//! assert!((ucum.convert(100.0, "Cel", "K")? - 373.15).abs() < 1e-9);
//!
//! // Convert many values, reading the units once.
//! let to_kelvin = ucum.converter("Cel", "K")?;
//! for celsius in [0.0, 25.0, 100.0] {
//!     assert_eq!(to_kelvin.convert(celsius)?, celsius + 273.15);
//! }
//!
//! // Canonical form and commensurability.
//! assert_eq!(ucum.canonical("J")?.unit(), "g.m2.s-2");
//! assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
//! assert!(!ucum.is_commensurable("[iU]", "[CFU]")?); // arbitrary units never mix
//!
//! // Quantities.
//! let speed = ucum.parse_quantity("36 km/h")?;
//! assert_eq!(ucum.convert_quantity(&speed, "m/s")?, Quantity::new(10.0, "m/s"));
//!
//! // Readable names.
//! assert_eq!(ucum.display_name("mm2")?, "(millimeter ^ 2)");
//! # Ok::<(), ucum_core::Error>(())
//! ```
//!
//! ## Licensing of the unit table
//!
//! The code is licensed under
//! `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`.
//! The embedded table is the UCUM Work,
//! copyright Regenstrief Institute, Inc., used unmodified under the UCUM
//! License, Version 1.2 — see [`UCUM_COPYRIGHT_NOTICE`],
//! `ucum-core/data/UCUM-LICENSE.md`, and <https://unitsofmeasure.org/license>.
//! This crate is an independent implementation, not affiliated with or
//! endorsed by Regenstrief Institute or the UCUM Organization.

#![forbid(unsafe_code)]

pub mod ast;
mod converter;
mod display;
mod error;
mod essence;
mod parser;
mod quantity;
mod registry;
mod semantics;
mod special;
mod xml;

pub use converter::Converter;
pub use error::{Error, EssenceError, ParseError, SpecialUnitMisuse, XmlError};
pub use essence::{
    Atom, Definition, ESSENCE_XML, FunctionDefinition, Prefix, UCUM_COPYRIGHT_NOTICE,
};
pub use parser::{Case, MAX_DEPTH};
pub use quantity::Quantity;
pub use registry::{Ucum, ucum};
pub use semantics::Canonical;
pub use special::SpecialFunction;

// Compile and run the README's Rust examples as doctests.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;

/// Format a number for people: rounded to 15 significant digits, which
/// hides binary floating-point noise (`98.59999999999997` prints as
/// `98.6`), in plain decimal notation between 1e-6 and 1e21 and scientific
/// notation outside that range. The API's own `f64` results are not
/// rounded; this is for display only.
pub fn format_number(x: f64) -> String {
    if !x.is_finite() {
        return format!("{x}");
    }
    if (x.to_bits() << 1) == 0 {
        return "0".to_string();
    }
    let rounded = format!("{x:.14e}");
    // The rounded decimal can exceed f64::MAX. Keep scientific notation
    // in decimal throughout, including at the subnormal end of the range.
    if let Some((digits, power)) = rounded.split_once('e')
        && let Ok(exponent) = power.parse::<i32>()
        && !(-6..21).contains(&exponent)
    {
        let digits = digits.trim_end_matches('0').trim_end_matches('.');
        return format!("{digits}e{power}");
    }
    rounded.parse::<f64>().unwrap_or(x).to_string()
}

/// Parse a case-sensitive expression with the shared registry. See
/// [`Ucum::parse`].
///
/// # Errors
///
/// As [`Ucum::parse`].
pub fn parse(expression: &str) -> Result<ast::Expression, Error> {
    ucum()?.parse(expression)
}

/// Parse an expression with the given case convention using the shared
/// registry. See [`Ucum::parse_with`].
///
/// # Errors
///
/// As [`Ucum::parse_with`].
pub fn parse_with(expression: &str, case: Case) -> Result<ast::Expression, Error> {
    ucum()?.parse_with(expression, case)
}

/// Parse a quantity string with the shared registry. See
/// [`Ucum::parse_quantity`].
///
/// # Errors
///
/// As [`Ucum::parse_quantity`].
pub fn parse_quantity(text: &str) -> Result<Quantity, Error> {
    ucum()?.parse_quantity(text)
}

/// Validate an expression with the shared registry. See [`Ucum::validate`].
///
/// # Errors
///
/// As [`Ucum::validate`].
pub fn validate(expression: &str) -> Result<(), Error> {
    ucum()?.validate(expression)
}

/// Convert a value with the shared registry. See [`Ucum::convert`].
///
/// # Errors
///
/// As [`Ucum::convert`].
pub fn convert(value: f64, from: &str, to: &str) -> Result<f64, Error> {
    ucum()?.convert(value, from, to)
}

/// Canonicalize with the shared registry. See [`Ucum::canonical`].
///
/// # Errors
///
/// As [`Ucum::canonical`].
pub fn canonical(expression: &str) -> Result<Canonical, Error> {
    ucum()?.canonical(expression)
}

/// Test commensurability with the shared registry. See
/// [`Ucum::is_commensurable`].
///
/// # Errors
///
/// As [`Ucum::is_commensurable`].
pub fn is_commensurable(a: &str, b: &str) -> Result<bool, Error> {
    ucum()?.is_commensurable(a, b)
}

/// A readable name from the shared registry. See [`Ucum::display_name`].
///
/// # Errors
///
/// As [`Ucum::display_name`].
pub fn display_name(expression: &str) -> Result<String, Error> {
    ucum()?.display_name(expression)
}
