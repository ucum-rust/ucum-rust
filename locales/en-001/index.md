# UCUM units of measure for Rust

Parse, validate, canonicalise, and convert units of measure in Rust, with the complete official UCUM table and zero dependencies.

**ucum-rust** implements the [Unified Code for Units of Measure](https://ucum.org/) (UCUM), the code system that HL7 FHIR, LOINC, and laboratory systems use to exchange units such as `mg/dL`, `10*3/uL`, `mm[Hg]`, and `Cel`. It parses and validates unit expressions, reduces them to canonical form, tests commensurability, and converts values, including special units on non-ratio scales and arbitrary units.

- **Complete.** All 312 unit atoms and 24 prefixes of UCUM 2.2, read from the official, unmodified `ucum-essence.xml`, which is embedded in the crate.
- **Conformant.** Passes every case of the UCUM functional test suite: 558 validation cases, plus display names, conversion, multiplication, and division.
- **Zero dependencies.** The library has no runtime dependencies (the only dev-dependency is `criterion`, for benchmarks), no `unsafe` code, and no panics on any input (clippy-enforced). The command-line tool and the fake-data generator are separate crates, so they add nothing to your build.
- **Precise.** Decimal factors are combined exactly, so `1 [in_i]` is exactly `2.54 cm` and `1 [ft_i]` is exactly `12 [in_i]`.
- **Helpful errors.** Typed errors carry byte positions, such as `missing '.' or '/' operator at position 3`.

Website: <https://ucum-rust.github.io/en-001/> · [Translations](../../README.md#translations)

The crate is named `ucum-rust` because the `ucum` name on crates.io is taken; the library imports as `ucum_rust`. The `ucum` binary is the
`ucum-cli` crate, and random fake UCUM data for tests is the `ucum-random`
crate.

## Install

```sh
cargo add ucum-rust            # the library
cargo install ucum-cli         # the ucum command-line tool
cargo add --dev ucum-random    # random, valid fake UCUM data for tests
```

## Quick start

```rust
use ucum_rust::{ucum, Quantity};

let ucum = ucum()?;

// Validate.
assert!(ucum.validate("mg/dL").is_ok());
assert!(ucum.validate("mg/12h").is_err());   // needs an operator: mg/(12.h)
assert!(ucum.validate("k[in_i]").is_err());  // prefix on a non-metric unit

// Convert, including special units.
assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
assert!((ucum.convert(37.0, "Cel", "[degF]")? - 98.6).abs() < 1e-9);
assert!((ucum.convert(7.0, "[pH]", "mol/L")? - 1e-7).abs() < 1e-20);

// Canonical form and commensurability.
let joule = ucum.canonical("J")?;
assert_eq!((joule.magnitude(), joule.unit()), (1000.0, "g.m2.s-2".to_string()));
assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
assert!(!ucum.is_commensurable("[iU]", "[CFU]")?);

// Quantities.
let speed = ucum.parse_quantity("36 km/h")?;
assert_eq!(ucum.convert_quantity(&speed, "m/s")?, Quantity::new(10.0, "m/s"));

// Human-readable names.
assert_eq!(ucum.display_name("m3.kg-1.s-2")?, "(meter ^ 3) * (kilogram ^ -1) * (second ^ -2)");
```

Case-insensitive codes are supported too: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` gives `"mg/dl"`.

## Command line

```console
$ ucum validate mg/dL 'mg/12h'
valid	mg/dL
invalid	mg/12h	invalid unit "mg/12h": unknown unit "12h" at position 3

$ ucum convert 98.6 '[degF]' Cel
37

$ ucum canonical 'mmol/L'
6.02214076e23 m-3

$ ucum display '4.[pi].10*-7.N/A2'
4 * (the number pi) * (the number ten for arbitrary powers ^ -7) * (newton) / (ampère ^ 2)

$ ucum info '[in_i]'
code:          [in_i]
code (c/i):    [IN_I]
name:          inch
print symbol:  in
property:      length
class:         intcust
kind:          derived
metric:        no
definition:    254e-2 cm
canonical:     0.0254 m
```

Also: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum random [KIND]` (random, valid fake data from the `ucum-random` crate), and `ucum license`. The exit status is 0 on success, 1 on an invalid unit or failed conversion, and 2 on a usage error.

## What UCUM rules mean here

- **Special units** (UCUM §21–§23) convert through their functions: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` and its variants, `bit_s`, `[p'diop]`, `%[slope]`, the homeopathic potencies, and `[m/s2/Hz^(1/2)]`. A prefix or number scales the measured value (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Using one in algebra, as in `Cel/s` or `Cel2`, is a typed `Error::SpecialUnit`.
- **Arbitrary units** (§24–§26) are each their own dimension: `[iU]/L` converts to `[iU]/mL`, but `[iU]` never converts to `[CFU]`.
- **A leading `/`** inverts only the component right after it (§7), so `/s.m` is `m/s`.
- **Annotations** such as `{RBC}` are checked for syntax and otherwise ignored.

The normative details are in [`spec/`](../../spec/README.md).

## Comparison with other UCUM crates

| Crate | Status (Dec 2026) | Notes |
|---|---|---|
| [`ucum`](https://crates.io/crates/ucum) | 0.1.0, last released 2020 | Partial: unit tables 6–23 and arbitrary units not implemented; CeCILL-B |
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; depends on `thiserror`; reads the XML with `roxmltree` at build time |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; FHIRPath-oriented; `rust_decimal`, CLI, WASM; about a dozen dependencies |
| **`ucum-rust`** | 0.2.0 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; zero dependencies; embeds the unmodified official table; passes the full functional test suite |

## Development

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

See [`CLAUDE.md`](../../CLAUDE.md) and [`AGENTS.md`](../../AGENTS.md) for the project's rules, and [`CHANGELOG.md`](../../CHANGELOG.md) for its history.

## Licence

The code in this repository is licensed under any one of the [MIT License](../../LICENSES/mit/index.md), the [Apache License 2.0](../../LICENSES/apache-2.0/index.md), the [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), the [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) or the [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md), at your option. See [LICENSE.md](../../LICENSE.md) for the details.

**The UCUM table is not under those licences.** `data/ucum-essence.xml` is the UCUM Work. Its licence notice, in the original English:

> Copyright 1999-2024 Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License, Version 1.1 (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

The full text is in [`data/UCUM-LICENSE.md`](../../data/UCUM-LICENSE.md). The crate ships the table unmodified, as that licence requires.

The functional test suite in `tests/data/UcumFunctionalTests.xml` is copyright © 2008–2009 Grahame Grieve and contributors, licensed under the [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). It is test data only and is not included in the published crate.

This project is an independent implementation. It is not affiliated with, endorsed by, or certified by Regenstrief Institute, Inc. or The UCUM Organization.
