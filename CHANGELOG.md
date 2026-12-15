# Changelog

All notable changes to this crate are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.0.0/); versioning is
[Semantic Versioning](https://semver.org/), with the usual pre-1.0 caveat
that a minor bump may break the API.

## [Unreleased]

## [0.1.2] — 2026-12-15

### Added
- Criterion benchmarks (`benches/ucum.rs`) for table loading, validation,
  canonical forms, conversion, commensurability, and display names; run
  with `make test-benchmarks` (`bin/test-benchmarks`).

### Changed
- spec/01 rule 2: `criterion` is allowed as the sole dev-dependency.
  Reason: statistically sound benchmarks need it, and a dev-dependency never
  reaches a user's build, so the crate keeps zero runtime dependencies.

### Fixed
- Benchmark workloads now propagate setup and input errors. CI and
  `make check` exercise all seven without timing them. The MSRV script
  checks for each requested toolchain by its exact name.
- The functional tests check the exact case count in each section.
- Validation reports `ParseError::ZeroFactor` for all-zero factors while
  allowing zero exponents. Prefix resolution uses the selected case
  convention when comparing code lengths.
- Decimal powers and extreme dimension exponents can cancel before
  conversion. Canonical forms report `Error::NonFinite` for magnitudes
  outside the positive finite `f64` range. Formatting the largest finite
  values preserves their 15 significant digits.
- Quantity parsing accepts Unicode whitespace. Comparing a NaN quantity
  in either position returns `None`.
- Custom tables with long definition chains load without exhausting the
  call stack. The XML reader enforces the 64-element limit and rejects
  malformed attributes, invalid characters, and invalid references.
- The CLI returns usage status 2 for arguments with invalid UTF-8.
- The README indexes all 21 worldwide translations. Each localized README
  links back to it. The unit browser marks English properties and print
  symbols for assistive technology.
- Crate documentation now matches the manifest's license choices and
  distinguishes runtime dependencies from benchmark dependencies.

## [0.1.1] — 2026-12-10

### Added
- `make ci-minimum-supported-rust-version` (`bin/make-ci-minimum-supported-rust-version`):
  check and test on Rust N-2 (the MSRV, 1.98) and N-1 (1.99); CI runs it.
- `make test-coverage` (`bin/test-coverage`), using cargo-llvm-cov.
- `llms.txt` and `llms.json`; agent skills in `skills/ucum-rust-skill`
  and `skills/ucum-rust-maintainer-skill`.
- Cargo profiles: a lighter `[profile.dev]` (line tables only, unpacked
  split debuginfo) and `[profile.mutants]` for cargo-mutants.

### Changed
- Website: `@sveltejs/kit` 3.5.2, `vite` 8.4.2.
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
