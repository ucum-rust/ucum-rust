# Unități de măsură UCUM pentru Rust

Analizați, validați, aduceți la forma canonică și convertiți unități de măsură în Rust, cu tabelul oficial complet UCUM și fără dependențe.

**ucum-rust** implementează [Unified Code for Units of Measure](https://ucum.org/) (UCUM), sistemul de coduri pe care HL7 FHIR, LOINC și sistemele de laborator îl folosesc pentru schimbul de unități precum `mg/dL`, `10*3/uL`, `mm[Hg]` și `Cel`. Analizează și validează expresii de unități, le reduce la forma canonică, testează comensurabilitatea și convertește valori, inclusiv unități speciale pe scări neproporționale și unități arbitrare.

- **Complet.** Toți cei 320 atomi de unități și cele 24 de prefixe din UCUM 2.3, citite din fișierul oficial nemodificat `ucum-essence.xml`, inclus în crate.
- **Conform.** Trece fiecare caz din suita de teste funcționale UCUM: 570 de cazuri de validare, plus nume de afișare, conversii, înmulțire și împărțire. Singura excepție, cazul de conversie 3-124, așteaptă o valoare depășită a lui `[mu_0]`.
- **Zero dependențe.** Fără dependențe la rulare (singura dependență de dezvoltare este `criterion` pentru benchmarkuri), fără cod `unsafe` și fără panică la nicio intrare (impus prin clippy). Instrumentul din linia de comandă și generatorul de date fictive sunt crate-uri separate, așa că nu adaugă nimic la build-ul dumneavoastră.
- **Precis.** Factorii zecimali sunt combinați exact, astfel încât `1 [in_i]` este exact `2.54 cm`, iar `1 [ft_i]` este exact `12 [in_i]`.
- **Erori utile.** Erorile tipizate indică poziția în octeți, de exemplu `missing '.' or '/' operator at position 3`.

Site web: <https://ucum-rust.github.io/ro-001/> · [Traduceri](../../README.md#translations)

Crate-ul `ucum` este biblioteca, cu funcționalitățile opționale `fake` și `cli`; acesta reunește `ucum-core` (logica), `ucum-fake` (date fictive pentru teste) și `ucum-cli` (comanda `ucum`).

## Instalare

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

## Pornire rapidă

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

Sunt acceptate și codurile insensibile la majuscule/minuscule: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` returnează `"mg/dl"`.

## Linie de comandă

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

De asemenea: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (date fictive aleatorii și valide din crate-ul `ucum-fake`) și `ucum license`. Codul de ieșire este 0 la succes, 1 pentru o unitate invalidă sau o conversie eșuată și 2 pentru o eroare de utilizare.

## Ce înseamnă aici regulile UCUM

- **Unitățile speciale** (UCUM §21–§23) se convertesc prin funcțiile lor: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` și variantele sale, `bit_s`, `[p'diop]`, `%[slope]`, potențele homeopatice și `[m/s2/Hz^(1/2)]`. Un prefix sau un număr scalează valoarea măsurată (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Folosirea uneia în algebră, cum ar fi `Cel/s` sau `Cel2`, întoarce eroarea tipizată `Error::SpecialUnit`.
- **Unitățile arbitrare** (§24–§26) formează fiecare propria dimensiune: `[iU]/L` se convertește la `[iU]/mL`, dar `[iU]` nu se convertește niciodată la `[CFU]`.
- **Un `/` inițial** inversează doar componenta imediat următoare (§7), deci `/s.m` înseamnă `m/s`.
- **Adnotările** precum `{RBC}` sunt verificate sintactic și în rest ignorate.

Detaliile normative se află în [`spec/`](../../spec/README.md).

## Comparație cu alte crate-uri UCUM

| Crate | Stare (dec. 2026) | Note |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; depinde de `thiserror`; citește XML cu `roxmltree` la compilare |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; orientat spre FHIRPath; `rust_decimal`, CLI, WASM; aproximativ o duzină de dependențe |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; zero dependențe; include tabelul oficial nemodificat; trece întreaga suită de teste funcționale |

## Dezvoltare

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Consultați [`CLAUDE.md`](../../CLAUDE.md) și [`AGENTS.md`](../../AGENTS.md) pentru regulile proiectului și [`CHANGELOG.md`](../../CHANGELOG.md) pentru istoricul acestuia.

## Licență

Codul din acest depozit este licențiat la alegerea dvs. sub [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) sau [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Consultați [LICENSE.md](../../LICENSE.md) pentru detalii.

**Tabelul UCUM nu intră sub aceste licențe.** `ucum-core/data/ucum-essence.xml` este UCUM Work. Notificarea sa de licență, în limba engleză originală:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Textul complet se află în [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Crate-ul distribuie tabelul nemodificat, așa cum cere această licență.

Suita de teste funcționale din `ucum-core/tests/data/UcumFunctionalTests.xml` este protejată prin drepturi de autor © 2008–2009 Grahame Grieve și colaboratorii, sub licența [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Reprezintă doar date de test și nu este inclusă în crate-ul publicat.

Acest proiect este o implementare independentă. Nu este afiliat, aprobat sau certificat de Regenstrief Institute, Inc. sau The UCUM Organization.
