# UCUM-måttenheter för Rust

Tolka, validera, kanonisera och konvertera måttenheter i Rust, med den kompletta officiella UCUM-tabellen och noll beroenden.

**ucum-rust** implementerar [Unified Code for Units of Measure](https://ucum.org/) (UCUM), det kodsystem som HL7 FHIR, LOINC och laboratoriesystem använder för att utbyta enheter som `mg/dL`, `10*3/uL`, `mm[Hg]` och `Cel`. Den tolkar och validerar enhetsuttryck, reducerar dem till kanonisk form, testar kommensurabilitet och konverterar värden, inklusive specialenheter på skalor utan kvotegenskap samt godtyckliga enheter.

- **Komplett.** Alla 320 enhetsatomer och 24 prefix i UCUM 2.3, lästa från den officiella, oförändrade `ucum-essence.xml`, som är inbäddad i cratet.
- **Standardenlig.** Klarar varje fall i UCUM:s funktionella testsvit: 570 valideringsfall, plus visningsnamn, konvertering, multiplikation och division. Det enda undantaget, konverteringsfall 3-124, förväntar sig ett föråldrat värde på `[mu_0]`.
- **Noll beroenden.** Inga körtidsberoenden (det enda utvecklingsberoendet är `criterion`, för benchmarks), ingen `unsafe`-kod och inga paniker vid någon indata (säkerställt av clippy). Kommandoradsverktyget och generatorn för påhittade data är separata crates, så de tillför ingenting till ditt bygge.
- **Exakt.** Decimala faktorer kombineras exakt, så `1 [in_i]` är exakt `2.54 cm` och `1 [ft_i]` är exakt `12 [in_i]`.
- **Hjälpsamma fel.** Typade fel anger bytepositioner, till exempel `missing '.' or '/' operator at position 3`.

Website: <https://ucum-rust.github.io/sv-001/> · [Översättningar](../../README.md#translations)

Craten `ucum` är biblioteket, med de valfria funktionerna `fake` och `cli`; den omsluter `ucum-core` (logiken), `ucum-fake` (påhittade data för tester) och `ucum-cli` (kommandot `ucum`).

## Installation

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

## Snabbstart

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

Koder utan skiftlägeskänslighet stöds också: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` ger `"mg/dl"`.

## Kommandorad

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

Dessutom: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (slumpmässiga, giltiga påhittade data från craten `ucum-fake`) och `ucum license`. Slutstatus är 0 vid lyckat resultat, 1 vid ogiltig enhet eller misslyckad konvertering och 2 vid användningsfel.

## Vad UCUM-reglerna innebär här

- **Specialenheter** (UCUM §21–§23) konverteras genom sina funktioner: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` och dess varianter, `bit_s`, `[p'diop]`, `%[slope]`, de homeopatiska potenserna samt `[m/s2/Hz^(1/2)]`. Ett prefix eller ett tal skalar det uppmätta värdet (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Att använda en i algebra, som i `Cel/s` eller `Cel2`, ger ett typat `Error::SpecialUnit`.
- **Godtyckliga enheter** (§24–§26) utgör var och en sin egen dimension: `[iU]/L` konverteras till `[iU]/mL`, men `[iU]` konverteras aldrig till `[CFU]`.
- **Ett inledande `/`** inverterar endast komponenten närmast efter det (§7), så `/s.m` är `m/s`.
- **Annotationer** som `{RBC}` syntaxkontrolleras och ignoreras i övrigt.

De normativa detaljerna finns i [`spec/`](../../spec/README.md).

## Jämförelse med andra UCUM-crates

| Crate | Status (dec 2026) | Anmärkningar |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; beror på `thiserror`; läser XML med `roxmltree` vid byggtid |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; FHIRPath-orienterad; `rust_decimal`, CLI, WASM; ett dussin beroenden |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; noll beroenden; bäddar in den oförändrade officiella tabellen; klarar hela den funktionella testsviten |

## Utveckling

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Se [`CLAUDE.md`](../../CLAUDE.md) och [`AGENTS.md`](../../AGENTS.md) för projektets regler och [`CHANGELOG.md`](../../CHANGELOG.md) för dess historik.

## Licens

Koden i detta repository är licensierad under någon av [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) eller [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md), efter eget val. Se [LICENSE.md](../../LICENSE.md) för detaljer.

**UCUM-tabellen omfattas inte av dessa licenser.** `ucum-core/data/ucum-essence.xml` är UCUM Work. Dess licensmeddelande, på originalets engelska:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Hela texten finns i [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Cratet levererar tabellen oförändrad, vilket den licensen kräver.

The functional test suite in `ucum-core/tests/data/UcumFunctionalTests.xml` har upphovsrätt © 2008–2009 Grahame Grieve och bidragsgivare och är licensierad under [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Det är enbart testdata och ingår inte i det publicerade cratet.

Detta projekt är en oberoende implementation. Det är inte knutet till, godkänt av eller certifierat av Regenstrief Institute, Inc. eller The UCUM Organization.
