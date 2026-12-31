# UCUM mértékegységek Rusthoz

Elemezzen, ellenőrizzen, kanonizáljon és váltson át mértékegységeket Rustban a teljes hivatalos UCUM-táblázattal, nulla függőséggel.

A **ucum-rust** a [Unified Code for Units of Measure](https://ucum.org/) (UCUM) szabványt valósítja meg — azt a kódrendszert, amelyet a HL7 FHIR, a LOINC és a laboratóriumi rendszerek használnak olyan mértékegységek cseréjére, mint a `mg/dL`, `10*3/uL`, `mm[Hg]` és `Cel`. Elemzi és ellenőrzi a mértékegység-kifejezéseket, kanonikus alakra hozza őket, vizsgálja az összemérhetőséget, és átváltja az értékeket, beleértve a nem arányossági skálán lévő speciális egységeket és a tetszőleges egységeket is.

- **Teljes.** A UCUM 2.3 mind a 320 egységatomja és 24 prefixuma, a crate-be ágyazott, hivatalos és változatlan `ucum-essence.xml` fájlból beolvasva.
- **Szabványkövető.** A UCUM funkcionális tesztkészletének minden esetét teljesíti: 570 ellenőrzési esetet, továbbá a megjelenítési neveket, az átváltásokat, a szorzást és az osztást. Az egyetlen kivétel a 3-124 átváltási eset, amely a `[mu_0]` elavult értékét várja.
- **Nulla függőség.** Nincsenek futásidejű függőségek (az egyetlen fejlesztői függőség a `criterion` a teljesítménymérésekhez), nincs `unsafe` kód, és semmilyen bemenetre nem pánikol (clippy által kikényszerítve). A parancssori eszköz és a hamisadat-generátor külön crate-ek, így semmit sem adnak hozzá a buildhez.
- **Pontos.** A tizes alapú szorzók pontosan egyesülnek, így `1 [in_i]` pontosan `2.54 cm`, `1 [ft_i]` pedig pontosan `12 [in_i]`.
- **Segítőkész hibák.** A típusos hibák tartalmazzák a bájtpozíciókat, például: `missing '.' or '/' operator at position 3`.

Weboldal: <https://ucum-rust.github.io/hu-001/> · [Fordítások](../../README.md#translations)

A `ucum` crate maga a könyvtár, a választható `fake` és `cli` funkciókkal; ez fogja össze a következőket: `ucum-core` (a logika), `ucum-fake` (hamis adatok tesztekhez) és `ucum-cli` (a `ucum` parancs).

## Telepítés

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

## Gyors kezdés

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

A kis- és nagybetű-érzéketlen kódok is támogatottak: a `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` eredménye `"mg/dl"`.

## Parancssor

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

Továbbá: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (véletlenszerű, érvényes hamis adatok a `ucum-fake` crate-ből) és `ucum license`. A kilépési kód 0 siker esetén, 1 érvénytelen egység vagy sikertelen átváltás esetén, és 2 használati hiba esetén.

## Mit jelentenek itt a UCUM szabályai

- **Speciális egységek** (UCUM §21–§23) saját függvényeiken keresztül váltódnak át: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` és változatai, `bit_s`, `[p'diop]`, `%[slope]`, a homeopátiás potenciák és `[m/s2/Hz^(1/2)]`. Egy prefixum vagy szám a mért értéket skálázza (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Algebrában való használatuk, például `Cel/s` vagy `Cel2`, típusos `Error::SpecialUnit` hibát eredményez.
- **Tetszőleges egységek** (§24–§26) mindegyike önálló dimenziót alkot: az `[iU]/L` átváltható `[iU]/mL`-re, de az `[iU]` soha nem váltható át `[CFU]`-ra.
- **A kezdő `/`** csak a közvetlenül utána álló összetevőt invertálja (§7), így `/s.m` jelentése `m/s`.
- **A megjegyzések** (például `{RBC}`) szintaktikailag ellenőrzésre kerülnek, egyébként figyelmen kívül maradnak.

A normatív részletek a [`spec/`](../../spec/README.md) könyvtárban találhatók.

## Összehasonlítás más UCUM crate-ekkel

| Crate | Állapot (2026. dec.) | Megjegyzések |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; a `thiserror`-tól függ; fordításkor `roxmltree`-vel olvassa az XML-t |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; FHIRPath-központú; `rust_decimal`, CLI, WASM; körülbelül egy tucat függőség |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; nulla függőség; a változatlan hivatalos táblázatot tartalmazza; a teljes funkcionális tesztkészleten átmegy |

## Fejlesztés

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

A projekt szabályait a [`CLAUDE.md`](../../CLAUDE.md) és az [`AGENTS.md`](../../AGENTS.md), történetét pedig a [`CHANGELOG.md`](../../CHANGELOG.md) tartalmazza.

## Licenc

A tárolóban található kód az Ön választása szerint az alábbiak valamelyike alatt használható fel: [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) vagy [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Részletek: [LICENSE.md](../../LICENSE.md).

**A UCUM-táblázat nem tartozik ezek hatálya alá.** A `ucum-core/data/ucum-essence.xml` a UCUM Work. Licencnyilatkozata az eredeti angol szöveggel:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

A teljes szöveg a [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md) fájlban olvasható. A crate a táblázatot változatlan formában terjeszti, ahogyan azt a licenc előírja.

A `ucum-core/tests/data/UcumFunctionalTests.xml` fájlban található funkcionális tesztkészlet szerzői joga © 2008–2009 Grahame Grieve és közreműködői, licence pedig az [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Ezek kizárólag tesztadatok, és nem részei a közzétett crate-nek.

Ez a projekt független megvalósítás. Nem áll kapcsolatban a Regenstrief Institute, Inc.-szel vagy a The UCUM Organizationnel, és azok nem hagyják jóvá vagy tanúsítják.
