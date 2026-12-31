# Rust ਲਈ UCUM ਮਾਪ ਇਕਾਈਆਂ

ਪੂਰੀ ਅਧਿਕਾਰਤ UCUM ਸਾਰਣੀ ਅਤੇ ਸਿਫ਼ਰ ਨਿਰਭਰਤਾਵਾਂ ਦੇ ਨਾਲ Rust ਵਿੱਚ ਮਾਪ ਇਕਾਈਆਂ ਨੂੰ ਪਾਰਸ, ਪ੍ਰਮਾਣਿਤ, ਕੈਨੋਨੀਕਲ ਰੂਪ ਵਿੱਚ ਬਦਲੋ ਅਤੇ ਰੂਪਾਂਤਰਿਤ ਕਰੋ।

**ucum-rust** [Unified Code for Units of Measure](https://ucum.org/) (UCUM) ਨੂੰ ਲਾਗੂ ਕਰਦਾ ਹੈ — ਉਹ ਕੋਡ ਪ੍ਰਣਾਲੀ ਜੋ HL7 FHIR, LOINC ਅਤੇ ਪ੍ਰਯੋਗਸ਼ਾਲਾ ਪ੍ਰਣਾਲੀਆਂ `mg/dL`, `10*3/uL`, `mm[Hg]` ਅਤੇ `Cel` ਵਰਗੀਆਂ ਇਕਾਈਆਂ ਦੇ ਅਦਾਨ-ਪ੍ਰਦਾਨ ਲਈ ਵਰਤਦੀਆਂ ਹਨ। ਇਹ ਇਕਾਈ ਸਮੀਕਰਨਾਂ ਨੂੰ ਪਾਰਸ ਅਤੇ ਪ੍ਰਮਾਣਿਤ ਕਰਦਾ ਹੈ, ਉਹਨਾਂ ਨੂੰ ਕੈਨੋਨੀਕਲ ਰੂਪ ਵਿੱਚ ਲਿਆਉਂਦਾ ਹੈ, ਸਮ-ਮਾਪਯੋਗਤਾ (commensurability) ਦੀ ਜਾਂਚ ਕਰਦਾ ਹੈ ਅਤੇ ਮੁੱਲਾਂ ਨੂੰ ਰੂਪਾਂਤਰਿਤ ਕਰਦਾ ਹੈ, ਜਿਸ ਵਿੱਚ ਗੈਰ-ਅਨੁਪਾਤਕ ਪੈਮਾਨਿਆਂ 'ਤੇ ਵਿਸ਼ੇਸ਼ ਇਕਾਈਆਂ ਅਤੇ ਮਨਮਰਜ਼ੀ ਇਕਾਈਆਂ (arbitrary units) ਵੀ ਸ਼ਾਮਲ ਹਨ।

- **ਸੰਪੂਰਨ।** UCUM 2.3 ਦੇ ਸਾਰੇ 320 ਇਕਾਈ ਪਰਮਾਣੂ ਅਤੇ 24 ਅਗੇਤਰ, ਕਰੇਟ ਵਿੱਚ ਸ਼ਾਮਲ ਅਧਿਕਾਰਤ, ਅਣ-ਬਦਲੀ `ucum-essence.xml` ਤੋਂ ਪੜ੍ਹੇ ਗਏ।
- **ਅਨੁਕੂਲ।** UCUM ਫੰਕਸ਼ਨਲ ਟੈਸਟ ਸੂਟ ਦੇ ਹਰ ਕੇਸ ਨੂੰ ਪਾਸ ਕਰਦਾ ਹੈ: 570 ਪ੍ਰਮਾਣੀਕਰਣ ਕੇਸ, ਨਾਲ ਹੀ ਡਿਸਪਲੇ ਨਾਮ, ਰੂਪਾਂਤਰਣ, ਗੁਣਾ ਅਤੇ ਭਾਗ। ਇਕੋ-ਇਕ ਅਪਵਾਦ ਰੂਪਾਂਤਰਣ ਕੇਸ 3-124 ਹੈ, ਜੋ `[mu_0]` ਦੇ ਪੁਰਾਣੇ ਮੁੱਲ ਦੀ ਉਮੀਦ ਕਰਦਾ ਹੈ।
- **ਸਿਫ਼ਰ ਨਿਰਭਰਤਾਵਾਂ।** ਕੋਈ ਰਨਟਾਈਮ ਨਿਰਭਰਤਾ ਨਹੀਂ (ਬੈਂਚਮਾਰਕ ਲਈ ਕੇਵਲ `criterion` dev-dependency ਹੈ), ਕੋਈ `unsafe` ਕੋਡ ਨਹੀਂ, ਅਤੇ ਕਿਸੇ ਵੀ ਇਨਪੁੱਟ 'ਤੇ ਕੋਈ panic ਨਹੀਂ (clippy ਦੁਆਰਾ ਲਾਗੂ)। ਕਮਾਂਡ-ਲਾਈਨ ਟੂਲ ਅਤੇ ਨਕਲੀ ਡੇਟਾ ਜਨਰੇਟਰ ਵੱਖਰੇ ਕਰੇਟ ਹਨ, ਇਸ ਲਈ ਉਹ ਤੁਹਾਡੇ ਬਿਲਡ ਵਿੱਚ ਕੁਝ ਵੀ ਨਹੀਂ ਜੋੜਦੇ।
- **ਸਟੀਕ।** ਦਸ਼ਮਲਵ ਗੁਣਕ ਸਹੀ ਢੰਗ ਨਾਲ ਮਿਲਦੇ ਹਨ, ਇਸ ਲਈ `1 [in_i]` ਬਿਲਕੁਲ `2.54 cm` ਅਤੇ `1 [ft_i]` ਬਿਲਕੁਲ `12 [in_i]` ਹੈ।
- **ਮਦਦਗਾਰ ਗਲਤੀਆਂ।** ਟਾਈਪ ਕੀਤੀਆਂ ਗਲਤੀਆਂ ਵਿੱਚ ਬਾਈਟ ਸਥਿਤੀਆਂ ਹੁੰਦੀਆਂ ਹਨ, ਜਿਵੇਂ ਕਿ `missing '.' or '/' operator at position 3`।

ਵੈੱਬਸਾਈਟ: <https://ucum-rust.github.io/pa-001/> · [ਅਨੁਵਾਦ](../../README.md#translations)

`ucum` ਕਰੇਟ ਲਾਇਬ੍ਰੇਰੀ ਹੈ, ਜਿਸ ਵਿੱਚ ਵਿਕਲਪਿਕ `fake` ਅਤੇ `cli` ਫੀਚਰ ਹਨ; ਇਹ `ucum-core` (ਮੁੱਖ ਤਰਕ), `ucum-fake` (ਟੈਸਟਾਂ ਲਈ ਨਕਲੀ ਡੇਟਾ) ਅਤੇ `ucum-cli` (`ucum` ਕਮਾਂਡ) ਨੂੰ ਸਮੇਟਦਾ ਹੈ।

## ਇੰਸਟਾਲੇਸ਼ਨ

```sh
cargo add ucum            # the library
cargo install ucum-cli         # the ucum command-line tool
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)
cargo add --dev ucum-fake    # random, valid fake UCUM data for tests

# Shell installer (macOS, Linux; cargo-dist)
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/ucum-rust/ucum-rust/releases/latest/download/ucum-cli-installer.sh | sh

# PowerShell installer (Windows; cargo-dist)
powershell -ExecutionPolicy Bypass -c "irm https://github.com/ucum-rust/ucum-rust/releases/latest/download/ucum-cli-installer.ps1 | iex"

# Debian, Ubuntu (amd64, arm64)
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

## ਤੇਜ਼ ਸ਼ੁਰੂਆਤ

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
```

ਕੇਸ-ਅਸੰਵੇਦਨਸ਼ੀਲ ਕੋਡ ਵੀ ਸਮਰਥਿਤ ਹਨ: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` ਨਤੀਜਾ `"mg/dl"` ਦਿੰਦਾ ਹੈ।

## ਕਮਾਂਡ ਲਾਈਨ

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

ਨਾਲ ਹੀ: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (`ucum-fake` ਕਰੇਟ ਤੋਂ ਬੇਤਰਤੀਬ, ਵੈਧ ਨਕਲੀ ਡੇਟਾ), ਅਤੇ `ucum license`। ਸਫ਼ਲਤਾ 'ਤੇ ਐਗਜ਼ਿਟ ਕੋਡ 0, ਅਵੈਧ ਇਕਾਈ ਜਾਂ ਅਸਫਲ ਰੂਪਾਂਤਰਣ 'ਤੇ 1, ਅਤੇ ਵਰਤੋਂ ਗਲਤੀ 'ਤੇ 2 ਹੁੰਦਾ ਹੈ।

## ਇੱਥੇ UCUM ਨਿਯਮਾਂ ਦਾ ਮਤਲਬ

- **ਵਿਸ਼ੇਸ਼ ਇਕਾਈਆਂ** (UCUM §21–§23) ਆਪਣੇ ਫੰਕਸ਼ਨਾਂ ਰਾਹੀਂ ਰੂਪਾਂਤਰਿਤ ਹੁੰਦੀਆਂ ਹਨ: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` ਅਤੇ ਇਸ ਦੀਆਂ ਕਿਸਮਾਂ, `bit_s`, `[p'diop]`, `%[slope]`, ਹੋਮਿਓਪੈਥਿਕ ਪੋਟੈਂਸੀਆਂ, ਅਤੇ `[m/s2/Hz^(1/2)]`। ਇੱਕ ਅਗੇਤਰ ਜਾਂ ਸੰਖਿਆ ਮਾਪੇ ਮੁੱਲ ਨੂੰ ਸਕੇਲ ਕਰਦੀ ਹੈ (`1 kCel` = 1273.15 K; `10 dB` = 1 B)। ਬੀਜਗਣਿਤ ਵਿੱਚ ਇਹਨਾਂ ਦੀ ਵਰਤੋਂ, ਜਿਵੇਂ ਕਿ `Cel/s` ਜਾਂ `Cel2`, ਟਾਈਪ ਕੀਤੀ ਗਲਤੀ `Error::SpecialUnit` ਦਿੰਦੀ ਹੈ।
- **ਮਨਮਰਜ਼ੀ ਇਕਾਈਆਂ** (§24–§26) ਹਰ ਇੱਕ ਆਪਣਾ ਵੱਖਰਾ ਆਯਾਮ ਹੁੰਦੀ ਹੈ: `[iU]/L` ਨੂੰ `[iU]/mL` ਵਿੱਚ ਬਦਲਿਆ ਜਾਂਦਾ ਹੈ, ਪਰ `[iU]` ਨੂੰ ਕਦੇ ਵੀ `[CFU]` ਵਿੱਚ ਨਹੀਂ ਬਦਲਿਆ ਜਾਂਦਾ।
- **ਸ਼ੁਰੂਆਤੀ `/`** ਸਿਰਫ਼ ਆਪਣੇ ਤੁਰੰਤ ਬਾਅਦ ਵਾਲੇ ਹਿੱਸੇ ਨੂੰ ਉਲਟਾਉਂਦਾ ਹੈ (§7), ਇਸ ਲਈ `/s.m` ਦਾ ਅਰਥ `m/s` ਹੈ।
- **ਟਿੱਪਣੀਆਂ (annotations)** ਜਿਵੇਂ `{RBC}` ਦੀ ਸੰਟੈਕਸ ਲਈ ਜਾਂਚ ਕੀਤੀ ਜਾਂਦੀ ਹੈ ਅਤੇ ਬਾਕੀ ਅਣਡਿੱਠ ਕਰ ਦਿੱਤੀਆਂ ਜਾਂਦੀਆਂ ਹਨ।

ਨਿਯਮਤ ਵੇਰਵੇ [`spec/`](../../spec/README.md) ਵਿੱਚ ਹਨ।

## ਹੋਰ UCUM ਕਰੇਟਾਂ ਨਾਲ ਤੁਲਨਾ

| ਕਰੇਟ | ਸਥਿਤੀ (ਦਸੰਬਰ 2026) | ਨੋਟਸ |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; `thiserror` 'ਤੇ ਨਿਰਭਰ; ਬਿਲਡ ਸਮੇਂ `roxmltree` ਨਾਲ XML ਪੜ੍ਹਦਾ ਹੈ |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; FHIRPath-ਕੇਂਦਰਿਤ; `rust_decimal`, CLI, WASM; ਲਗਭਗ ਇੱਕ ਦਰਜਨ ਨਿਰਭਰਤਾਵਾਂ |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; ਸਿਫ਼ਰ ਨਿਰਭਰਤਾਵਾਂ; ਅਣ-ਬਦਲੀ ਅਧਿਕਾਰਤ ਸਾਰਣੀ ਸ਼ਾਮਲ ਕਰਦਾ ਹੈ; ਪੂਰਾ ਫੰਕਸ਼ਨਲ ਟੈਸਟ ਸੂਟ ਪਾਸ ਕਰਦਾ ਹੈ |

## ਵਿਕਾਸ

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

ਪ੍ਰੋਜੈਕਟ ਦੇ ਨਿਯਮਾਂ ਲਈ [`CLAUDE.md`](../../CLAUDE.md) ਅਤੇ [`AGENTS.md`](../../AGENTS.md), ਅਤੇ ਇਤਿਹਾਸ ਲਈ [`CHANGELOG.md`](../../CHANGELOG.md) ਵੇਖੋ।

## ਲਾਇਸੈਂਸ

ਇਸ ਰਿਪੋਜ਼ਟਰੀ ਵਿੱਚਲਾ ਕੋਡ ਤੁਹਾਡੀ ਚੋਣ ਅਨੁਸਾਰ [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) ਜਾਂ [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md) ਦੇ ਅਧੀਨ ਲਾਇਸੈਂਸਸ਼ੁਦਾ ਹੈ। ਵੇਰਵਿਆਂ ਲਈ [LICENSE.md](../../LICENSE.md) ਵੇਖੋ।

**UCUM ਸਾਰਣੀ ਇਹਨਾਂ ਲਾਇਸੈਂਸਾਂ ਦੇ ਅਧੀਨ ਨਹੀਂ ਹੈ।** `ucum-core/data/ucum-essence.xml` UCUM Work ਹੈ। ਇਸ ਦਾ ਲਾਇਸੈਂਸ ਨੋਟਿਸ, ਮੂਲ ਅੰਗਰੇਜ਼ੀ ਵਿੱਚ:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

ਪੂਰਾ ਪਾਠ [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md) ਵਿੱਚ ਹੈ। ਕਰੇਟ ਸਾਰਣੀ ਨੂੰ ਬਿਨਾਂ ਬਦਲਾਅ ਦੇ ਵੰਡਦਾ ਹੈ, ਜਿਵੇਂ ਕਿ ਇਸ ਲਾਇਸੈਂਸ ਦੀ ਲੋੜ ਹੈ।

`ucum-core/tests/data/UcumFunctionalTests.xml` ਵਿੱਚ ਫੰਕਸ਼ਨਲ ਟੈਸਟ ਸੂਟ ਦਾ ਕਾਪੀਰਾਈਟ © 2008–2009 Grahame Grieve ਅਤੇ ਯੋਗਦਾਨੀਆਂ ਕੋਲ ਹੈ, ਅਤੇ ਇਹ [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html) ਦੇ ਅਧੀਨ ਲਾਇਸੈਂਸਸ਼ੁਦਾ ਹੈ। ਇਹ ਸਿਰਫ਼ ਟੈਸਟ ਡੇਟਾ ਹੈ ਅਤੇ ਪ੍ਰਕਾਸ਼ਿਤ ਕਰੇਟ ਵਿੱਚ ਸ਼ਾਮਲ ਨਹੀਂ ਹੈ।

ਇਹ ਪ੍ਰੋਜੈਕਟ ਇੱਕ ਸੁਤੰਤਰ ਲਾਗੂਕਰਨ ਹੈ। ਇਹ Regenstrief Institute, Inc. ਜਾਂ The UCUM Organization ਨਾਲ ਜੁੜਿਆ, ਸਮਰਥਿਤ ਜਾਂ ਪ੍ਰਮਾਣਿਤ ਨਹੀਂ ਹੈ।
