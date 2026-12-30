# ucum-rust

The [Unified Code for Units of Measure](https://ucum.org/) (UCUM) for Rust:
parse and validate unit expressions, reduce them to canonical form, test
commensurability, and convert values. It covers the full table, including
special units on non-ratio scales (`Cel`, `[degF]`, `[pH]`, `B[SPL]`, …)
and arbitrary units (`[iU]`, `[CFU]`, …).

- **Complete.** All 320 unit atoms and 24 prefixes of UCUM 2.3, read from
  the official, unmodified `ucum-essence.xml`, which is embedded in the crate.
- **Conformant.** Passes every case of the UCUM functional test suite: 558
  validation cases, plus display names, conversion, multiplication, and
  division. The one exception, conversion case 3-124, expects an outdated value
  of `[mu_0]`.
- **Zero dependencies.** The library has no runtime dependencies (the only dev-dependency is `criterion`, for benchmarks), no `unsafe`, and no
  panics on any input (clippy-enforced). The command-line tool and the fake-data
  generator are separate crates, so they add nothing to your build.
- **Precise.** Decimal factors are combined exactly, so `1 [in_i]` is
  exactly `2.54 cm` and `1 [ft_i]` is exactly `12 [in_i]`.
- **Helpful errors.** Typed errors carry byte positions, e.g.
  `missing '.' or '/' operator at position 3`.

Website: <https://ucum-rust.github.io>

The `ucum` crate is the library, with optional `fake` and `cli` features; it
wraps `ucum-core` (the logic), `ucum-fake` (fake data for tests), and
`ucum-cli` (the `ucum` command).

## Translations

[العربية](locales/ar-001/index.md), [Български](locales/bg-001/index.md),
[भोजपुरी](locales/bh-001/index.md), [বাংলা](locales/bn-001/index.md),
[Čeština](locales/cs-001/index.md), [Cymraeg](locales/cy-001/index.md),
[Dansk](locales/da-001/index.md), [Deutsch](locales/de-001/index.md),
[Ελληνικά](locales/el-001/index.md), [English](locales/en-001/index.md),
[Español](locales/es-001/index.md), [Eesti](locales/et-001/index.md),
[Euskara](locales/eu-001/index.md), [فارسی](locales/fa-001/index.md),
[Suomi](locales/fi-001/index.md), [Français](locales/fr-001/index.md),
[Gaeilge](locales/ga-001/index.md), [ગુજરાતી](locales/gu-001/index.md),
[Harshen Hausa](locales/ha-001/index.md), [हिन्दी](locales/hi-001/index.md),
[Hrvatski](locales/hr-001/index.md), [Magyar](locales/hu-001/index.md),
[Bahasa Indonesia](locales/id-001/index.md), [Italiano](locales/it-001/index.md),
[日本語](locales/ja-001/index.md), [Basa Jawa](locales/jv-001/index.md),
[한국어](locales/ko-001/index.md), [Lietuvių](locales/lt-001/index.md),
[Latviešu](locales/lv-001/index.md), [मराठी](locales/mr-001/index.md),
[Malti](locales/mt-001/index.md), [Nederlands](locales/nl-001/index.md),
[ਪੰਜਾਬੀ](locales/pa-001/index.md), [Polski](locales/pl-001/index.md),
[Português](locales/pt-001/index.md), [Română](locales/ro-001/index.md),
[Русский](locales/ru-001/index.md), [Slovenčina](locales/sk-001/index.md),
[Slovenščina](locales/sl-001/index.md), [Svenska](locales/sv-001/index.md),
[Kiswahili](locales/sw-001/index.md), [தமிழ்](locales/ta-001/index.md),
[తెలుగు](locales/te-001/index.md), [Türkçe](locales/tr-001/index.md),
[اردو](locales/ur-001/index.md), [Tiếng Việt](locales/vi-001/index.md),
[中文](locales/zh-001/index.md)

## Install

```sh
cargo add ucum            # the library
cargo install ucum-cli         # the ucum command-line tool
cargo add --dev ucum-fake    # random, valid fake UCUM data for tests
```

To install the `ucum` command without Rust, use [Homebrew](https://brew.sh),
`apt` (Debian and Ubuntu), the
[`cargo-dist`](https://opensource.axo.dev/cargo-dist/) prebuilt installers,
[winget](https://learn.microsoft.com/windows/package-manager/winget/),
[Chocolatey](https://chocolatey.org/), or
[Scoop](https://scoop.sh/):

```sh
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows (coming soon)
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)

# Shell installer (macOS, Linux; cargo-dist)
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/ucum-rust/ucum-rust/releases/latest/download/ucum-cli-installer.sh | sh

# PowerShell installer (Windows; cargo-dist)
powershell -ExecutionPolicy Bypass -c "irm https://github.com/ucum-rust/ucum-rust/releases/latest/download/ucum-cli-installer.ps1 | iex"
```

All of them install a prebuilt program, for Arm or Intel. You can also download
it from the [GitHub releases](https://github.com/ucum-rust/ucum-rust/releases).

| Crate | What it holds |
|---|---|
| [`ucum`](https://crates.io/crates/ucum) | A thin wrapper over the crates below. Features: `fake`, `cli`, `full` (all off by default) |
| [`ucum-core`](ucum-core/README.md) | All the logic; no dependencies |
| [`ucum-fake`](ucum-fake/README.md) | Random, valid fake data for tests |
| [`ucum-cli`](ucum-cli/README.md) | The `ucum` command |

```sh
cargo add ucum --features fake  # adds ucum::fake
cargo add ucum --features cli   # adds ucum::cli (and ucum::fake)
```

On Debian or Ubuntu (`amd64` and `arm64`), install from the signed apt
repository at `https://ucum-rust.github.io/apt` (built and published with
`bin/cargo-dist-apt`, OpenPGP signing key
`82BF111F447042D14B08AF68D2724C1A0E3153FD`):

```sh
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://ucum-rust.github.io/apt/ucum-cli.asc | sudo tee /etc/apt/keyrings/ucum-cli.asc >/dev/null
sudo chmod 644 /etc/apt/keyrings/ucum-cli.asc

cat <<SOURCES | sudo tee /etc/apt/sources.list.d/ucum-cli.sources >/dev/null
Types: deb
URIs: https://ucum-rust.github.io/apt
Suites: ./
Signed-By: /etc/apt/keyrings/ucum-cli.asc
SOURCES

sudo apt update && sudo apt install ucum
```

Standalone `.deb` packages for `amd64` and `arm64` are also attached to each
[GitHub release](https://github.com/ucum-rust/ucum-rust/releases), and
`make deb` builds them locally from a checkout (it needs `dpkg-deb` and the
Rust musl targets).

## Quick start

```rust
use ucum::{ucum, Quantity};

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
# Ok::<(), ucum::Error>(())
```

Case-insensitive codes are supported too: `ucum.parse_with("MG/DL",
Case::Insensitive)?.to_string()` gives `"mg/dl"`.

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

Also: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`,
`ucum fake [KIND]`, `ucum license`. Every subcommand has its own `--help`.
Exit status is 0 on success, 1 on an invalid unit or failed conversion, 2 on
a usage error.

## Random fake data

[`ucum-fake`](ucum-fake/README.md) generates UCUM data that `ucum-core`
has already checked: expressions that canonicalize, quantities, commensurable
pairs, worked conversions, and invalid expressions for testing error paths.
A seed makes it reproducible.

```console
$ ucum fake conversion --count 3 --seed 21 --common --special 0.3
0.0084	[degF]	255.376888888889	K
0.575	[foz_us]	0.0044921875	[gal_us]
2	cal	20	dcal
$ ucum fake invalid --count 3 --seed 1
[min_br]{spermatozoa
[hukpln]
f[Btu_60]
```

In Rust, `ucum_fake::Generator::seeded(42)?.expression()` and friends;
see the [`ucum-fake` README](ucum-fake/README.md).

## What UCUM rules mean here

- **Special units** (UCUM §21–§23) convert through their functions:
  `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` and its variants, `bit_s`,
  `[p'diop]`, `%[slope]`, the homeopathic potencies, and
  `[m/s2/Hz^(1/2)]`. A prefix or number scales the measured value
  (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Using one in algebra, as in
  `Cel/s` or `Cel2`, is a typed `Error::SpecialUnit`.
- **Arbitrary units** (§24–§26) are each their own dimension: `[iU]/L`
  converts to `[iU]/mL`, but `[iU]` never converts to `[CFU]`.
- **A leading `/`** inverts the component right after it (§7), so `/s.m`
  is `m/s`.
- **Annotations** such as `{RBC}` are checked for syntax and otherwise
  ignored.

The normative details are in [`spec/`](spec/README.md).

## Comparison with other UCUM crates

| Crate | Status (Dec 2026) | Notes |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; depends on `thiserror`, reads the XML with `roxmltree` at build time |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; FHIRPath-oriented, `rust_decimal`, CLI, WASM; about a dozen dependencies |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; zero dependencies; embeds the unmodified official table; passes the functional test suite |

## Development

```sh
cargo test --all-features                            # all four crates: unit, integration, functional suite, doctests
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

See [`CLAUDE.md`](CLAUDE.md) and [`AGENTS.md`](AGENTS.md) for the
project's rules, and [`CHANGELOG.md`](CHANGELOG.md) for history.

## License

The code in this repository is licensed under any one of the
[MIT License](LICENSES/mit/index.md), the
[Apache License 2.0](LICENSES/apache-2.0/index.md), the
[BSD 3-Clause License](LICENSES/bsd-3-clause/index.md), the
[GNU General Public License v2.0](LICENSES/gpl-2.0-only/index.md), or the
[GNU General Public License v3.0](LICENSES/gpl-3.0-only/index.md), at your
option (`MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`). See [LICENSE.md](LICENSE.md) for the details.

**The UCUM table is not under those licenses.** `ucum-core/data/ucum-essence.xml` is
the UCUM Work:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

The full text is in [`ucum-core/data/UCUM-LICENSE.md`](ucum-core/data/UCUM-LICENSE.md). The
crate ships the table unmodified, as that license requires.

The functional test suite in `ucum-core/tests/data/UcumFunctionalTests.xml` is
copyright © 2008–2009 Grahame Grieve and contributors, licensed under the
[Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). It is
test data only and is not included in the published crate.

This project is an independent implementation. It is not affiliated with,
endorsed by, or certified by Regenstrief Institute, Inc. or The UCUM
Organization.
