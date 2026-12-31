# UCUM-meeteenheden voor Rust

Parseer, valideer, canonicaliseer en converteer meeteenheden in Rust, met de volledige officiële UCUM-tabel en zonder afhankelijkheden.

**ucum-rust** implementeert de [Unified Code for Units of Measure](https://ucum.org/) (UCUM), het codesysteem dat HL7 FHIR, LOINC en laboratoriumsystemen gebruiken om eenheden uit te wisselen, zoals `mg/dL`, `10*3/uL`, `mm[Hg]` en `Cel`. Het parseert en valideert eenheidsuitdrukkingen, herleidt ze tot de canonieke vorm, toetst commensurabiliteit en converteert waarden, ook voor speciale eenheden op niet-ratioschalen en voor arbitraire eenheden.

- **Compleet.** Alle 320 eenheidsatomen en 24 voorvoegsels van UCUM 2.3, ingelezen uit het officiële, ongewijzigde `ucum-essence.xml`, dat in de crate is ingebed.
- **Conform.** Slaagt voor elk geval van de functionele testsuite van UCUM: 570 validatiegevallen, plus weergavenamen, conversie, vermenigvuldiging en deling. De enige uitzondering, conversiegeval 3-124, verwacht een verouderde waarde van `[mu_0]`.
- **Geen afhankelijkheden.** Geen runtime-afhankelijkheden (de enige dev-afhankelijkheid is `criterion`, voor benchmarks), geen `unsafe`-code en geen paniek (panic) bij welke invoer dan ook (afgedwongen door clippy). De opdrachtregeltool en de generator voor nepgegevens zijn aparte crates, dus ze voegen niets toe aan je build.
- **Nauwkeurig.** Decimale factoren worden exact gecombineerd, dus `1 [in_i]` is exact `2.54 cm` en `1 [ft_i]` is exact `12 [in_i]`.
- **Behulpzame foutmeldingen.** Getypeerde fouten bevatten byteposities, zoals `missing '.' or '/' operator at position 3`.

Website: <https://ucum-rust.github.io/nl-001/> · [Vertalingen](../../README.md#translations)

De crate `ucum` is de bibliotheek, met de optionele features `fake` en `cli`; ze bundelt `ucum-core` (de logica), `ucum-fake` (nepgegevens voor tests) en `ucum-cli` (de opdracht `ucum`).

## Installeren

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

## Snel aan de slag

```rust
use ucum::{ucum, Quantity};

let ucum = ucum()?;

// Valideren.
assert!(ucum.validate("mg/dL").is_ok());
assert!(ucum.validate("mg/12h").is_err());   // vereist een operator: mg/(12.h)
assert!(ucum.validate("k[in_i]").is_err());  // voorvoegsel op een niet-metrische eenheid

// Converteren, ook speciale eenheden.
assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
assert!((ucum.convert(37.0, "Cel", "[degF]")? - 98.6).abs() < 1e-9);
assert!((ucum.convert(7.0, "[pH]", "mol/L")? - 1e-7).abs() < 1e-20);

// Canonieke vorm en commensurabiliteit.
let joule = ucum.canonical("J")?;
assert_eq!((joule.magnitude(), joule.unit()), (1000.0, "g.m2.s-2".to_string()));
assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
assert!(!ucum.is_commensurable("[iU]", "[CFU]")?);

// Hoeveelheden.
let speed = ucum.parse_quantity("36 km/h")?;
assert_eq!(ucum.convert_quantity(&speed, "m/s")?, Quantity::new(10.0, "m/s"));

// Leesbare namen.
assert_eq!(ucum.display_name("m3.kg-1.s-2")?, "(meter ^ 3) * (kilogram ^ -1) * (second ^ -2)");
```

Hoofdletterongevoelige codes worden ook ondersteund: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` geeft `"mg/dl"`.

## Opdrachtregel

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

Ook beschikbaar: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (willekeurige, geldige nepgegevens uit de crate `ucum-fake`) en `ucum license`. De afsluitcode is 0 bij succes, 1 bij een ongeldige eenheid of mislukte conversie en 2 bij een gebruiksfout.

## Wat de UCUM-regels hier betekenen

- **Speciale eenheden** (UCUM §21–§23) worden geconverteerd via hun functies: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` en zijn varianten, `bit_s`, `[p'diop]`, `%[slope]`, de homeopathische potenties en `[m/s2/Hz^(1/2)]`. Een voorvoegsel of getal schaalt de gemeten waarde (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Gebruik in algebra, zoals in `Cel/s` of `Cel2`, levert een getypeerde `Error::SpecialUnit` op.
- **Arbitraire eenheden** (§24–§26) vormen elk een eigen dimensie: `[iU]/L` wordt geconverteerd naar `[iU]/mL`, maar `[iU]` wordt nooit geconverteerd naar `[CFU]`.
- **Een voorafgaande `/`** inverteert alleen de component die er direct op volgt (§7), dus `/s.m` is `m/s`.
- **Annotaties** zoals `{RBC}` worden alleen op syntaxis gecontroleerd en worden verder genegeerd.

De normatieve details staan in [`spec/`](../../spec/README.md) (in het Engels).

## Vergelijking met andere UCUM-crates

| Crate | Status (dec. 2026) | Opmerkingen |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; hangt af van `thiserror`; leest de XML met `roxmltree` tijdens het bouwen |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; gericht op FHIRPath; `rust_decimal`, CLI, WASM; ongeveer een dozijn afhankelijkheden |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; geen afhankelijkheden; bevat de ongewijzigde officiële tabel; slaagt voor de volledige functionele testsuite |

## Ontwikkeling

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Zie [`CLAUDE.md`](../../CLAUDE.md) en [`AGENTS.md`](../../AGENTS.md) voor de regels van het project en [`CHANGELOG.md`](../../CHANGELOG.md) voor de geschiedenis.

## Licentie

De code in deze repository is gelicentieerd onder een van de volgende licenties, naar keuze: de [MIT License](../../LICENSES/mit/index.md), de [Apache License 2.0](../../LICENSES/apache-2.0/index.md), de [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), de [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) of de [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Zie [LICENSE.md](../../LICENSE.md) voor de details.

**De UCUM-tabel valt niet onder die licenties.** `ucum-core/data/ucum-essence.xml` is het UCUM Work. De licentiemelding ervan, in het oorspronkelijke Engels:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

De volledige tekst staat in [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). De crate levert de tabel ongewijzigd mee, zoals die licentie vereist.

De functionele testsuite in `ucum-core/tests/data/UcumFunctionalTests.xml` is auteursrechtelijk beschermd © 2008–2009 door Grahame Grieve en medewerkers en gelicentieerd onder de [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Het zijn uitsluitend testgegevens en ze zitten niet in de gepubliceerde crate.

Dit project is een onafhankelijke implementatie. Het is niet verbonden aan, goedgekeurd door of gecertificeerd door Regenstrief Institute, Inc. of The UCUM Organization.
