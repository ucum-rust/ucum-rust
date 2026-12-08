# Changelog

All notable changes to this crate are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.0.0/); versioning is
[Semantic Versioning](https://semver.org/), with the usual pre-1.0 caveat
that a minor bump may break the API.

## [Unreleased]

### Changed
- License: `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only` (was `MIT OR Apache-2.0`), matching assertables.
  `LICENSE.md` explains the choice; full texts are in `LICENSES/`.
- Website license: the same five-way choice (was `Apache-2.0` only); the
  site carries its own `LICENSE.md`, `LICENSES/`, `LICENSE-MIT`, and
  `LICENSE-APACHE` (formerly `LICENSE`).

## [0.1.0] — 2026-12-08

### Added
- `Ucum` registry over the embedded, unmodified `ucum-essence.xml`
  (UCUM 2.2, revision 2024-06-17), loaded once through `ucum()`;
  `Ucum::from_xml` loads any other revision.
- Parser for the UCUM grammar with typed, positioned `ParseError`s, and
  case-insensitive parsing via `Case::Insensitive`.
- Canonical forms (`Canonical`), commensurability, and conversion,
  including all special-unit functions and arbitrary units.
- Exact decimal magnitudes (`mantissa × 10^exponent`) so decimal unit
  definitions convert without rounding drift.
- `Quantity` parsing, conversion, multiplication, division, and comparison.
- Display names in the format of the UCUM functional tests.
- The `ucum` command-line tool: `validate`, `convert`, `canonical`,
  `commensurable`, `display`, `info`, `search`, `table [--json]`, `license`.
- Conformance with every case of the UCUM functional test suite.
- `spec/` rules with a test that every `spec/NN rule M` citation resolves.
- The `ucum-rust.github.io` website (SvelteKit, Lily Design System), with
  a unit browser generated from `ucum table --json`.
