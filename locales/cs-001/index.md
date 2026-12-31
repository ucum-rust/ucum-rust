# Měrné jednotky UCUM pro Rust

Parsujte, ověřujte, převádějte do kanonického tvaru a přepočítávejte měrné jednotky v jazyce Rust s úplnou oficiální tabulkou UCUM a bez závislostí.

**ucum-rust** implementuje [Unified Code for Units of Measure](https://ucum.org/) (UCUM), kódový systém, který HL7 FHIR, LOINC a laboratorní systémy používají pro výměnu jednotek jako `mg/dL`, `10*3/uL`, `mm[Hg]` a `Cel`. Parsuje a ověřuje výrazy jednotek, převádí je do kanonického tvaru, testuje souměřitelnost a přepočítává hodnoty, včetně speciálních jednotek na nepoměrových škálách a libovolných jednotek.

- **Úplná.** Všech 320 atomů jednotek a 24 předpon UCUM 2.3 načtených z oficiálního, neupraveného souboru `ucum-essence.xml` vloženého přímo v crate.
- **Konformní.** Prochází každým případem funkční testovací sady UCUM: 570 ověřovacích případů, plus zobrazované názvy, převody, násobení a dělení. Jediná výjimka, případ převodu 3-124, očekává zastaralou hodnotu `[mu_0]`.
- **Nula závislostí.** Žádné běhové závislosti (jedinou dev-závislostí je `criterion` pro benchmarky), žádný `unsafe` kód a žádné paniky na žádném vstupu (vynuceno nástrojem clippy). Nástroj pro příkazový řádek a generátor falešných dat jsou samostatné crates, takže do vašeho sestavení nic nepřidávají.
- **Přesná.** Desítkové koeficienty se kombinují přesně, takže `1 [in_i]` je přesně `2.54 cm` a `1 [ft_i]` je přesně `12 [in_i]`.
- **Nápomocné chyby.** Typované chyby nesou bajtové pozice, například `missing '.' or '/' operator at position 3`.

Web: <https://ucum-rust.github.io/cs-001/> · [Překlady](../../README.md#translations)

Crate `ucum` je knihovna s volitelnými funkcemi `fake` a `cli`; zastřešuje `ucum-core` (logiku), `ucum-fake` (falešná data pro testy) a `ucum-cli` (příkaz `ucum`).

## Instalace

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

## Rychlý start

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

Podporovány jsou i kódy bez rozlišení velikosti písmen: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` vrací `"mg/dl"`.

## Příkazový řádek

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

Také: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (náhodná, platná falešná data z crate `ucum-fake`) a `ucum license`. Návratový kód je 0 při úspěchu, 1 při neplatné jednotce nebo neúspěšném převodu a 2 při chybě použití.

## Co zde znamenají pravidla UCUM

- **Speciální jednotky** (UCUM §21–§23) se převádějí prostřednictvím svých funkcí: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` a její varianty, `bit_s`, `[p'diop]`, `%[slope]`, homeopatické potence a `[m/s2/Hz^(1/2)]`. Předpona nebo číslo škáluje naměřenou hodnotu (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Jejich použití v algebře, například `Cel/s` nebo `Cel2`, vrací typovanou chybu `Error::SpecialUnit`.
- **Libovolné jednotky** (§24–§26) tvoří každá vlastní rozměr: `[iU]/L` lze převést na `[iU]/mL`, ale `[iU]` nikdy nelze převést na `[CFU]`.
- **Úvodní `/`** invertuje pouze složku bezprostředně za ním (§7), takže `/s.m` znamená `m/s`.
- **Anotace** jako `{RBC}` se kontrolují syntakticky a jinak jsou ignorovány.

Normativní podrobnosti jsou v [`spec/`](../../spec/README.md).

## Srovnání s ostatními UCUM crate

| Crate | Stav (pro. 2026) | Poznámky |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; závisí na `thiserror`; při sestavení čte XML pomocí `roxmltree` |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; zaměřený na FHIRPath; `rust_decimal`, CLI, WASM; zhruba tucet závislostí |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; nula závislostí; obsahuje neupravenou oficiální tabulku; prochází celou funkční testovací sadou |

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

Pravidla projektu najdete v [`CLAUDE.md`](../../CLAUDE.md) a [`AGENTS.md`](../../AGENTS.md), historii pak v [`CHANGELOG.md`](../../CHANGELOG.md).

## Licence

Kód v tomto repozitáři je licencován podle vaší volby pod [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) nebo [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Podrobnosti viz [LICENSE.md](../../LICENSE.md).

**Tabulka UCUM nespadá pod tyto licence.** `ucum-core/data/ucum-essence.xml` je UCUM Work. Její licenční oznámení v původní angličtině:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Plný text je v [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Crate distribuuje tabulku v nezměněné podobě, jak tato licence vyžaduje.

Funkční testovací sada v `ucum-core/tests/data/UcumFunctionalTests.xml` podléhá autorským právům © 2008–2009 Grahame Grieve a přispěvatelů a je licencována pod [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Slouží pouze jako testovací data a není součástí publikovaného crate.

Tento projekt je nezávislá implementace. Není přidružen k Regenstrief Institute, Inc. ani The UCUM Organization, ani jimi není schválen či certifikován.
