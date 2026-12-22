//! # ucum
//!
//! The [Unified Code for Units of Measure](https://ucum.org/) (UCUM) for
//! Rust. This crate is a thin wrapper: everything it offers comes from the
//! workspace's other crates.
//!
//! | Feature | Adds | From |
//! |---|---|---|
//! | (none) | parsing, validation, conversion: the whole library, at the root | [`ucum_core`] |
//! | `fake` | `ucum::fake`, random fake data | `ucum-fake` |
//! | `cli` | `ucum::cli`, the command line, for embedding; implies `fake` | `ucum-cli` |
//! | `full` | everything above | |
//!
//! The default has no features and no dependencies beyond `ucum-core`. To
//! install the `ucum` command, use `cargo install ucum-cli`.
//!
//! ```
//! assert_eq!(ucum::convert(1.0, "[ft_i]", "[in_i]")?, 12.0);
//! # Ok::<(), ucum::Error>(())
//! ```

#![forbid(unsafe_code)]

pub use ucum_core::*;

/// Random, valid fake UCUM data (the `fake` feature).
#[cfg(feature = "fake")]
pub use ucum_fake as fake;

/// The `ucum` command line, for embedding (the `cli` feature).
#[cfg(feature = "cli")]
pub use ucum_cli as cli;

// Compile and run the README's Rust examples as doctests.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;
