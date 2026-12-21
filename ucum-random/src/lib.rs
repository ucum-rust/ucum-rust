//! # ucum-random
//!
//! Random, *valid* fake data for the [Unified Code for Units of Measure]
//! (UCUM), built on [`ucum_rust`]: unit atoms, prefixed units, whole unit
//! expressions, quantities, commensurable unit pairs, worked conversions,
//! and deliberately *invalid* expressions for testing error paths.
//!
//! Everything is drawn from the UCUM table that `ucum_rust` embeds, and every
//! result is checked against that same library before it is returned, so a
//! generated `mg/dL`-style expression always parses and canonicalizes, a
//! generated pair is always commensurable, and a generated invalid expression
//! is always rejected (spec/10 rules 3-7).
//!
//! The crate has no dependencies besides `ucum-rust`: randomness comes from
//! a small built-in [SplitMix64] generator, [`Rng`]. A seed makes the whole
//! sequence reproducible on every platform (spec/10 rule 2). It is **not** a
//! cryptographic generator; use it for test fixtures, fuzzing seeds, demos,
//! and documentation, never for secrets.
//!
//! [Unified Code for Units of Measure]: https://ucum.org/
//! [SplitMix64]: https://prng.di.unimi.it/splitmix64.c
//!
//! ## Quick start
//!
//! ```
//! use ucum_random::Generator;
//!
//! // A seeded generator over the embedded UCUM table: same seed, same data.
//! let mut fake = Generator::seeded(42)?;
//!
//! let expression = fake.expression(); // e.g. "kg.m/s2" or "mmol/L"
//! let ucum = ucum_rust::ucum()?;
//! assert!(ucum.canonical(&expression).is_ok());
//!
//! let quantity = fake.quantity(); // e.g. 12.5 mg/dL
//! assert!(ucum.validate(&quantity.unit).is_ok());
//!
//! let conversion = fake.conversion(); // e.g. 2 [ft_i] = 24 [in_i]
//! assert!(ucum.is_commensurable(&conversion.from, &conversion.to)?);
//!
//! let invalid = fake.invalid_expression(); // e.g. "m..s" or "k[in_i]"
//! assert!(ucum.validate(&invalid).is_err());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ## Reproducibility
//!
//! ```
//! use ucum_random::Generator;
//!
//! let first: Vec<String> = Generator::seeded(7)?.expressions().take(5).collect();
//! let again: Vec<String> = Generator::seeded(7)?.expressions().take(5).collect();
//! assert_eq!(first, again);
//! # Ok::<(), ucum_random::RandomError>(())
//! ```
//!
//! ## Tuning the shape of expressions
//!
//! ```
//! use ucum_random::{Config, Generator};
//!
//! // Long products of prefixed units, no annotations, no arbitrary units.
//! let config = Config::default()
//!     .with_max_components(6)
//!     .with_prefix_probability(0.9)
//!     .with_annotation_probability(0.0)
//!     .with_arbitrary(false);
//! let mut fake = Generator::seeded(1)?.with_config(config);
//! for expression in fake.expressions().take(10) {
//!     assert!(!expression.contains('{'));
//! }
//! # Ok::<(), ucum_random::RandomError>(())
//! ```
//!
//! ## Using your own table
//!
//! [`Generator::new`] takes any [`ucum_rust::Ucum`], for example one loaded
//! with [`ucum_rust::Ucum::from_xml`], and any [`Rng`]:
//!
//! ```
//! use ucum_random::{Generator, Rng};
//!
//! let ucum = ucum_rust::Ucum::new()?;
//! let mut fake = Generator::new(&ucum, Rng::new(2024))?;
//! println!("{}", fake.unit());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

#![forbid(unsafe_code)]

mod config;
mod error;
mod generator;
mod rng;

pub use config::Config;
pub use error::RandomError;
pub use generator::{Conversion, Generator};
pub use rng::Rng;

// Compile and run the README's Rust examples as doctests.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;
