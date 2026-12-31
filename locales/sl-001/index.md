# Merske enote UCUM za Rust

Razčlenjujte, preverjajte, kanonizirajte in pretvarjajte merske enote v jeziku Rust s popolno uradno tabelo UCUM in brez odvisnosti.

**ucum-rust** uresničuje [Unified Code for Units of Measure](https://ucum.org/) (UCUM), sistem kod, ki ga HL7 FHIR, LOINC in laboratorijski sistemi uporabljajo za izmenjavo enot, kot so `mg/dL`, `10*3/uL`, `mm[Hg]` in `Cel`. Razčlenjuje in preverja izraze enot, jih prevede v kanonično obliko, preverja soizmerljivost in pretvarja vrednosti, vključno s posebnimi enotami na nerazmernostnih lestvicah ter poljubnimi enotami.

- **Popoln.** Vseh 320 atomov enot in 24 predpon UCUM 2.3, prebranih iz uradne, nespremenjene datoteke `ucum-essence.xml`, vdelane v crate.
- **Skladen.** Uspešno opravi vsak primer iz funkcionalne zbirke testov UCUM: 570 primerov preverjanja ter prikazna imena, pretvorbe, množenje in deljenje. Edina izjema, primer pretvorbe 3-124, pričakuje zastarelo vrednost `[mu_0]`.
- **Nič odvisnosti.** Brez odvisnosti v času izvajanja (edina razvojna odvisnost je `criterion` za merila zmogljivosti), brez kode `unsafe` in brez panik pri kakršnem koli vnosu (zagotovljeno s clippyjem). Orodje za ukazno vrstico in generator lažnih podatkov sta ločena cratea, zato vaši gradnji ne dodata ničesar.
- **Natančen.** Desetiški faktorji se kombinirajo natančno, zato je `1 [in_i]` natanko `2.54 cm`, `1 [ft_i]` pa natanko `12 [in_i]`.
- **Koristne napake.** Tipizirane napake vsebujejo bajtne položaje, na primer `missing '.' or '/' operator at position 3`.

Spletno mesto: <https://ucum-rust.github.io/sl-001/> · [Prevodi](../../README.md#translations)

Crate `ucum` je knjižnica z izbirnima funkcionalnostma `fake` in `cli`; združuje `ucum-core` (logiko), `ucum-fake` (lažne podatke za teste) in `ucum-cli` (ukaz `ucum`).

## Namestitev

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

## Hitri začetek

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

Podprte so tudi kode, ki ne ločujejo velikih in malih črk: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` vrne `"mg/dl"`.

## Ukazna vrstica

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

Prav tako: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (naključni, veljavni lažni podatki iz cratea `ucum-fake`) in `ucum license`. Izhodna koda je 0 ob uspehu, 1 ob neveljavni enoti ali neuspešni pretvorbi ter 2 ob napaki uporabe.

## Kaj tukaj pomenijo pravila UCUM

- **Posebne enote** (UCUM §21–§23) se pretvarjajo prek svojih funkcij: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` in njene različice, `bit_s`, `[p'diop]`, `%[slope]`, homeopatske potence ter `[m/s2/Hz^(1/2)]`. Predpona ali število skalira izmerjeno vrednost (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Njihova uporaba v algebri, kot je `Cel/s` ali `Cel2`, vrne tipizirano napako `Error::SpecialUnit`.
- **Poljubne enote** (§24–§26) tvorijo vsaka svojo dimenzijo: `[iU]/L` se pretvori v `[iU]/mL`, vendar se `[iU]` nikoli ne pretvori v `[CFU]`.
- **Začetni `/`** obrne le komponento neposredno za seboj (§7), tako da `/s.m` pomeni `m/s`.
- **Opombe (annotations)** kot `{RBC}` se preverijo skladenjsko in se sicer prezrejo.

Normativne podrobnosti so v [`spec/`](../../spec/README.md).

## Primerjava z drugimi cratei UCUM

| Crate | Stanje (dec. 2026) | Opombe |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; odvisen od `thiserror`; med prevajanjem bere XML z `roxmltree` |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; usmerjen v FHIRPath; `rust_decimal`, CLI, WASM; približno ducat odvisnosti |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; brez odvisnosti; vključuje nespremenjeno uradno tabelo; prestane celoten nabor funkcionalnih testov |

## Razvoj

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Za pravila projekta glejte [`CLAUDE.md`](../../CLAUDE.md) in [`AGENTS.md`](../../AGENTS.md), za zgodovino pa [`CHANGELOG.md`](../../CHANGELOG.md).

## Licenca

Koda v tem skladišču je licencirana po vaši izbiri pod [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) ali [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Podrobnosti so v [LICENSE.md](../../LICENSE.md).

**Tabela UCUM ni pod temi licencami.** `ucum-core/data/ucum-essence.xml` je UCUM Work. Njeno obvestilo o licenci v izvirnem angleškem besedilu:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Celotno besedilo je v [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Crate razširja tabelo nespremenjeno, kot to zahteva licenca.

Funkcionalni nabor testov v `ucum-core/tests/data/UcumFunctionalTests.xml` je avtorsko zaščiten © 2008–2009 Grahame Grieve in sodelavci ter licenciran pod [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). To so samo testni podatki in niso vključeni v objavljeni crate.

Ta projekt je neodvisna izvedba. Ni povezan z Regenstrief Institute, Inc. ali The UCUM Organization, niti ga ti organizaciji ne podpirata ali certificirata.
