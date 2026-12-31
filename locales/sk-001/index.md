# Merné jednotky UCUM pre Rust

Parsujte, overujte, uvádzajte do kanonického tvaru a prevádzajte merné jednotky v jazyku Rust s úplnou oficiálnou tabuľkou UCUM a bez akýchkoľvek závislostí.

**ucum-rust** implementuje [Unified Code for Units of Measure](https://ucum.org/) (UCUM), kódový systém, ktorý HL7 FHIR, LOINC a laboratórne systémy používajú na výmenu jednotiek ako `mg/dL`, `10*3/uL`, `mm[Hg]` a `Cel`. Parsuje a overuje výrazy jednotiek, redukuje ich do kanonického tvaru, testuje súmerateľnosť a prevádza hodnoty, vrátane špeciálnych jednotiek na nepomerových škálach a ľubovoľných jednotiek.

- **Úplná.** Všetkých 320 atómov jednotiek a 24 predpôn z UCUM 2.3, načítaných z oficiálneho, neupraveného súboru `ucum-essence.xml` vloženého do crate.
- **V súlade so štandardom.** Prechádza každým prípadom funkčnej testovacej sady UCUM: 570 overovacích prípadov, plus zobrazované názvy, prevody, násobenie a delenie. Jediná výnimka, prípad prevodu 3-124, očakáva zastaranú hodnotu `[mu_0]`.
- **Nula závislostí.** Žiadne behové závislosti (jedinou vývojovou závislosťou je `criterion` pre benchmarky), žiadny `unsafe` kód a žiadne paniky na žiadnom vstupe (vynútené cez clippy). Nástroj pre príkazový riadok a generátor falošných údajov sú samostatné crates, takže do vášho zostavenia nič nepridávajú.
- **Presná.** Desiatkové faktory sa kombinujú presne, takže `1 [in_i]` je presne `2.54 cm` a `1 [ft_i]` je presne `12 [in_i]`.
- **Nápomocné chyby.** Typované chyby nesú bajtové pozície, napríklad `missing '.' or '/' operator at position 3`.

Webová stránka: <https://ucum-rust.github.io/sk-001/> · [Preklady](../../README.md#translations)

Crate `ucum` je knižnica s voliteľnými funkciami `fake` a `cli`; zastrešuje `ucum-core` (logiku), `ucum-fake` (falošné údaje pre testy) a `ucum-cli` (príkaz `ucum`).

## Inštalácia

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

## Rýchly štart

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

Podporované sú aj kódy bez rozlišovania veľkosti písmen: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` vráti `"mg/dl"`.

## Príkazový riadok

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

Tiež: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (náhodné, platné falošné údaje z crate `ucum-fake`) a `ucum license`. Návratový kód je 0 pri úspechu, 1 pri neplatnej jednotke alebo neúspešnom prevode a 2 pri chybe použitia.

## Čo tu znamenajú pravidlá UCUM

- **Špeciálne jednotky** (UCUM §21–§23) sa prevádzajú prostredníctvom svojich funkcií: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` a jej varianty, `bit_s`, `[p'diop]`, `%[slope]`, homeopatické potencie a `[m/s2/Hz^(1/2)]`. Predpona alebo číslo škáluje nameranú hodnotu (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Ich použitie v algebre, ako `Cel/s` alebo `Cel2`, vráti typovanú chybu `Error::SpecialUnit`.
- **Ľubovoľné jednotky** (§24–§26) tvoria každá vlastný rozmer: `[iU]/L` sa prevedie na `[iU]/mL`, ale `[iU]` sa nikdy neprevedie na `[CFU]`.
- **Úvodné `/`** invertuje iba zložku bezprostredne za ním (§7), takže `/s.m` je `m/s`.
- **Anotácie** ako `{RBC}` sa skontrolujú syntakticky a inak sa ignorujú.

Normatívne podrobnosti sú v [`spec/`](../../spec/README.md).

## Porovnanie s inými crate UCUM

| Crate | Stav (dec. 2026) | Poznámky |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; závisí od `thiserror`; pri zostavení číta XML cez `roxmltree` |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; zameraný na FHIRPath; `rust_decimal`, CLI, WASM; približne tucet závislostí |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; nula závislostí; vkladá neupravenú oficiálnu tabuľku; prechádza celou funkčnou testovacou sadou |

## Vývoj

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Pravidlá projektu nájdete v [`CLAUDE.md`](../../CLAUDE.md) a [`AGENTS.md`](../../AGENTS.md), históriu v [`CHANGELOG.md`](../../CHANGELOG.md).

## Licencia

Kód v tomto repozitári je licencovaný podľa vašej voľby pod [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) alebo [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Podrobnosti nájdete v [LICENSE.md](../../LICENSE.md).

**Tabuľka UCUM pod tieto licencie nepatrí.** `ucum-core/data/ucum-essence.xml` je UCUM Work. Jej licenčné oznámenie v pôvodnej angličtine:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Úplný text je v [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Crate šíri tabuľku nezmenenú, ako táto licencia vyžaduje.

Funkčná testovacia sada v `ucum-core/tests/data/UcumFunctionalTests.xml` má autorské práva © 2008–2009 Grahame Grieve a prispievatelia, licencovaná je pod [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Ide len o testovacie dáta a nie sú súčasťou publikovaného crate.

Tento projekt je nezávislá implementácia. Nie je prepojený s Regenstrief Institute, Inc. ani The UCUM Organization, ani nimi schválený či certifikovaný.
