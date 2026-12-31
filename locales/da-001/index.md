# UCUM-måleenheder til Rust

Fortolk, valider, kanonisér og omregn måleenheder i Rust, med den komplette officielle UCUM-tabel og nul afhængigheder.

**ucum-rust** implementerer [Unified Code for Units of Measure](https://ucum.org/) (UCUM), det kodesystem, som HL7 FHIR, LOINC og laboratoriesystemer bruger til at udveksle enheder som `mg/dL`, `10*3/uL`, `mm[Hg]` og `Cel`. Det fortolker og validerer enhedsudtryk, reducerer dem til kanonisk form, tester kommensurabilitet og omregner værdier, også særlige enheder på ikke-forholdsskalaer og vilkårlige enheder.

- **Komplet.** Alle 320 enhedsatomer og 24 præfikser i UCUM 2.3, læst fra den officielle, uændrede `ucum-essence.xml`, som er indlejret i crate'n.
- **Konform.** Består alle tilfælde i UCUM's funktionelle testsuite: 570 valideringstilfælde samt visningsnavne, omregning, multiplikation og division. Den eneste undtagelse, omregningstilfælde 3-124, forventer en forældet værdi af `[mu_0]`.
- **Nul afhængigheder.** Ingen afhængigheder til kørsel (den eneste udviklingsafhængighed er `criterion` til benchmarks), ingen `unsafe`-kode og ingen panics ved nogen form for input (håndhævet af clippy). Kommandolinjeværktøjet og generatoren til falske data er separate crates, så de tilføjer intet til dit build.
- **Præcis.** Decimale faktorer kombineres nøjagtigt, så `1 [in_i]` er præcis `2.54 cm`, og `1 [ft_i]` er præcis `12 [in_i]`.
- **Hjælpsomme fejl.** Typede fejl angiver byteposition, for eksempel `missing '.' or '/' operator at position 3`.

Website: <https://ucum-rust.github.io/da-001/> · [Oversættelser](../../README.md#translations)

Crate'n `ucum` er biblioteket med de valgfrie features `fake` og `cli`; den samler `ucum-core` (logikken), `ucum-fake` (falske data til test) og `ucum-cli` (kommandoen `ucum`).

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

## Kom i gang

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

Koder uden forskel på store og små bogstaver understøttes også: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` giver `"mg/dl"`.

## Kommandolinje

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

Desuden: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (tilfældige, gyldige falske data fra crate'n `ucum-fake`) og `ucum license`. Afslutningsstatus er 0 ved succes, 1 ved en ugyldig enhed eller mislykket omregning og 2 ved en brugsfejl.

## Hvad UCUM's regler betyder her

- **Særlige enheder** (UCUM §21–§23) omregnes via deres funktioner: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` og dens varianter, `bit_s`, `[p'diop]`, `%[slope]`, de homøopatiske potenser og `[m/s2/Hz^(1/2)]`. Et præfiks eller et tal skalerer den målte værdi (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Brug af en sådan enhed i algebra, som i `Cel/s` eller `Cel2`, giver en typet `Error::SpecialUnit`.
- **Vilkårlige enheder** (§24–§26) er hver deres egen dimension: `[iU]/L` omregnes til `[iU]/mL`, men `[iU]` omregnes aldrig til `[CFU]`.
- **En indledende `/`** inverterer kun den komponent, der står lige efter den (§7), så `/s.m` er `m/s`.
- **Annotationer** som `{RBC}` syntakstjekkes og ignoreres i øvrigt.

De normative detaljer findes i [`spec/`](../../spec/README.md).

## Sammenligning med andre UCUM-crates

| Crate | Status (dec. 2026) | Noter |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; afhænger af `thiserror`; læser XML med `roxmltree` ved bygning |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; rettet mod FHIRPath; `rust_decimal`, CLI, WASM; omkring et dusin afhængigheder |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; nul afhængigheder; indlejrer den uændrede officielle tabel; består hele den funktionelle testsuite |

## Udvikling

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Se [`CLAUDE.md`](../../CLAUDE.md) og [`AGENTS.md`](../../AGENTS.md) for projektets regler og [`CHANGELOG.md`](../../CHANGELOG.md) for dets historik.

## Licens

Koden i dette repositorium er licenseret under en vilkårlig af [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) eller [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md), efter eget valg. Se [LICENSE.md](../../LICENSE.md) for detaljerne.

**UCUM-tabellen er ikke omfattet af disse licenser.** `ucum-core/data/ucum-essence.xml` er UCUM Work. Dens licensmeddelelse, på originalsproget engelsk:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Den fulde tekst findes i [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Crate'n leveres med den uændrede tabel, som licensen kræver.

Den funktionelle testsuite i `ucum-core/tests/data/UcumFunctionalTests.xml` er ophavsretligt beskyttet © 2008–2009 Grahame Grieve og bidragydere og licenseret under [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Den er kun testdata og indgår ikke i den udgivne crate.

Dette projekt er en uafhængig implementering. Det er ikke tilknyttet, godkendt eller certificeret af Regenstrief Institute, Inc. eller The UCUM Organization.
