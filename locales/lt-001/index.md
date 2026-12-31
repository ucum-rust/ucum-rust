# UCUM matavimo vienetai Rust kalbai

Analizuokite, tikrinkite, kanonizuokite ir konvertuokite matavimo vienetus Rust kalboje, naudodami visą oficialią UCUM lentelę ir be jokių priklausomybių.

**ucum-rust** įgyvendina [Unified Code for Units of Measure](https://ucum.org/) (UCUM) — kodų sistemą, kurią HL7 FHIR, LOINC ir laboratorinės sistemos naudoja keičiantis tokiais vienetais kaip `mg/dL`, `10*3/uL`, `mm[Hg]` ir `Cel`. Biblioteka analizuoja ir tikrina vienetų išraiškas, redukuoja jas į kanoninę formą, tikrina bendramatiškumą ir konvertuoja reikšmes, įskaitant specialiuosius vienetus nesantykinėse skalėse bei laisvuosius vienetus.

- **Visapusiška.** Visi 320 UCUM 2.3 vienetų atomų ir 24 priešdėliai, nuskaityti iš oficialaus nepakeisto `ucum-essence.xml`, įterpto į crate.
- **Atitinkanti standartą.** Išlaiko kiekvieną UCUM funkcinių testų rinkinio atvejį: 570 tikrinimo atvejų, taip pat rodomuosius pavadinimus, konvertavimą, daugybą ir dalybą. Vienintelė išimtis – konvertavimo atvejis 3-124, kuriame tikimasi pasenusios `[mu_0]` vertės.
- **Be priklausomybių.** Jokių vykdymo laiko priklausomybių (vienintelė kūrimo priklausomybė yra `criterion` našumo testams), jokio `unsafe` kodo ir jokių panikų dėl bet kokios įvesties (užtikrinama clippy). Komandinės eilutės įrankis ir netikrų duomenų generatorius yra atskiri crate paketai, todėl jie nieko neprideda prie jūsų kompiliavimo.
- **Tiksli.** Dešimtainiai daugikliai derinami tiksliai, todėl `1 [in_i]` yra lygiai `2.54 cm`, o `1 [ft_i]` — lygiai `12 [in_i]`.
- **Aiškios klaidos.** Tipizuotos klaidos nurodo baitų pozicijas, pavyzdžiui, `missing '.' or '/' operator at position 3`.

Svetainė: <https://ucum-rust.github.io/lt-001/> · [Vertimai](../../README.md#translations)

Crate `ucum` yra biblioteka su pasirenkamomis funkcijomis `fake` ir `cli`; ji apgaubia `ucum-core` (logiką), `ucum-fake` (netikrus duomenis testams) ir `ucum-cli` (komandą `ucum`).

## Diegimas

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

## Greita pradžia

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

Taip pat palaikomi raidžių dydžiui nejautrūs kodai: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` grąžina `"mg/dl"`.

## Komandinė eilutė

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

Taip pat: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (atsitiktiniai galiojantys netikri duomenys iš crate `ucum-fake`) ir `ucum license`. Išėjimo kodas yra 0 sėkmės atveju, 1 esant neteisingam vienetui ar nepavykusiam konvertavimui ir 2 esant naudojimo klaidai.

## Ką čia reiškia UCUM taisyklės

- **Specialieji vienetai** (UCUM §21–§23) konvertuojami per jų funkcijas: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` ir jos variantai, `bit_s`, `[p'diop]`, `%[slope]`, homeopatinės potencijos ir `[m/s2/Hz^(1/2)]`. Priešdėlis arba skaičius keičia išmatuotos reikšmės mastelį (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Jų naudojimas algebroje, pavyzdžiui `Cel/s` ar `Cel2`, grąžina tipizuotą klaidą `Error::SpecialUnit`.
- **Laisvieji vienetai** (§24–§26) kiekvienas sudaro atskirą dimensiją: `[iU]/L` konvertuojamas į `[iU]/mL`, tačiau `[iU]` niekada nekonvertuojamas į `[CFU]`.
- **Pradinis `/`** invertuoja tik iškart po jo einantį komponentą (§7), todėl `/s.m` yra `m/s`.
- **Anotacijos**, tokios kaip `{RBC}`, patikrinamos sintaksiškai ir kitaip ignoruojamos.

Normatyvinė informacija pateikiama [`spec/`](../../spec/README.md).

## Palyginimas su kitais UCUM crates

| Crate | Būsena (2026 m. gruodis) | Pastabos |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; priklauso nuo `thiserror`; kompiliavimo metu skaito XML su `roxmltree` |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; skirtas FHIRPath; `rust_decimal`, CLI, WASM; apie tuziną priklausomybių |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; be priklausomybių; įterpia nepakeistą oficialią lentelę; išlaiko visą funkcinių testų rinkinį |

## Kūrimas

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Projekto taisykles rasite [`CLAUDE.md`](../../CLAUDE.md) ir [`AGENTS.md`](../../AGENTS.md), o istoriją — [`CHANGELOG.md`](../../CHANGELOG.md).

## Licencija

Kodas šioje saugykloje licencijuojamas jūsų pasirinkimu pagal vieną iš šių licencijų: [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) arba [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Išsamiau žr. [LICENSE.md](../../LICENSE.md).

**Šios licencijos netaikomos UCUM lentelei.** `ucum-core/data/ucum-essence.xml` yra UCUM Work. Jos licencijos pranešimas originalo anglų kalba:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Visas tekstas yra [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Crate platina lentelę nepakeistą, kaip reikalauja ši licencija.

Funkcinių testų rinkinio faile `ucum-core/tests/data/UcumFunctionalTests.xml` autorių teisės priklauso © 2008–2009 Grahame Grieve ir bendraautoriams, licencijuota pagal [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Tai tik testų duomenys ir jie neįtraukiami į publikuotą crate.

Šis projektas yra nepriklausomas įgyvendinimas. Jis nėra susijęs su Regenstrief Institute, Inc. ar The UCUM Organization, ir nėra jų patvirtintas ar sertifikuotas.
