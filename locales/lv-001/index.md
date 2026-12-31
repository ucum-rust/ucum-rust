# UCUM mērvienības Rust valodai

Parsējiet, validējiet, kanonizējiet un pārveidojiet mērvienības Rust valodā ar pilnu oficiālo UCUM tabulu un bez atkarībām.

**ucum-rust** īsteno [Unified Code for Units of Measure](https://ucum.org/) (UCUM) — kodu sistēmu, ko HL7 FHIR, LOINC un laboratoriju sistēmas izmanto, lai apmainītos ar tādām mērvienībām kā `mg/dL`, `10*3/uL`, `mm[Hg]` un `Cel`. Tā parsē un validē vienību izteiksmes, reducē tās uz kanonisku formu, pārbauda samērojamību un konvertē vērtības, ieskaitot speciālās vienības neproporcionālās skalās un patvaļīgās vienības.

- **Pilnīga.** Visi 320 UCUM 2.3 vienību atomi un 24 priedēkļi, nolasīti no oficiālā, nemainītā `ucum-essence.xml`, kas ir iebūvēts crate.
- **Atbilstoša standartam.** Iztur katru UCUM funkcionālo testu kopas gadījumu: 570 validācijas gadījumus, kā arī attēlošanas nosaukumus, konversijas, reizināšanu un dalīšanu. Vienīgais izņēmums, konversijas gadījums 3-124, sagaida novecojušu `[mu_0]` vērtību.
- **Nulle atkarību.** Nav izpildlaika atkarību (vienīgā izstrādes atkarība ir `criterion` veiktspējas testiem), nav `unsafe` koda un nav panikas ne pie vienas ievades (nodrošina clippy). Komandrindas rīks un viltus datu ģenerators ir atsevišķi crate, tāpēc tie neko nepievieno jūsu būvējumam.
- **Precīza.** Decimālie reizinātāji tiek apvienoti precīzi, tāpēc `1 [in_i]` ir precīzi `2.54 cm` un `1 [ft_i]` ir precīzi `12 [in_i]`.
- **Noderīgas kļūdas.** Tipizētās kļūdas norāda baitu pozīcijas, piemēram, `missing '.' or '/' operator at position 3`.

Tīmekļa vietne: <https://ucum-rust.github.io/lv-001/> · [Tulkojumi](../../README.md#translations)

Crate `ucum` ir bibliotēka ar izvēles iespējām `fake` un `cli`; tā apvij `ucum-core` (loģiku), `ucum-fake` (viltus datus testiem) un `ucum-cli` (komandu `ucum`).

## Uzstādīšana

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

## Ātrais sākums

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

Tiek atbalstīti arī reģistrnejutīgie kodi: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` atgriež `"mg/dl"`.

## Komandrinda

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

Arī: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (nejauši, derīgi viltus dati no crate `ucum-fake`) un `ucum license`. Izejas kods ir 0 veiksmes gadījumā, 1 nederīgas vienības vai neveiksmīgas konversijas gadījumā un 2 lietošanas kļūdas gadījumā.

## Ko šeit nozīmē UCUM noteikumi

- **Speciālās vienības** (UCUM §21–§23) tiek konvertētas ar to funkcijām: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` un tās varianti, `bit_s`, `[p'diop]`, `%[slope]`, homeopātiskās potenciācijas un `[m/s2/Hz^(1/2)]`. Priedēklis vai skaitlis mērogo izmērīto vērtību (`1 kCel` = 1273.15 K; `10 dB` = 1 B). To izmantošana algebrā, piemēram, `Cel/s` vai `Cel2`, atgriež tipizētu kļūdu `Error::SpecialUnit`.
- **Patvaļīgās vienības** (§24–§26) katra veido savu dimensiju: `[iU]/L` konvertējas uz `[iU]/mL`, bet `[iU]` nekad nekonvertējas uz `[CFU]`.
- **Sākuma `/`** invertē tikai komponentu tieši aiz tā (§7), tāpēc `/s.m` nozīmē `m/s`.
- **Anotācijas**, piemēram, `{RBC}`, tiek pārbaudītas sintaktiski un citādi tiek ignorētas.

Normatīvā informācija ir pieejama [`spec/`](../../spec/README.md).

## Salīdzinājums ar citiem UCUM crate

| Crate | Statuss (2026. g. dec.) | Piezīmes |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; atkarīgs no `thiserror`; kompilācijas laikā nolasa XML ar `roxmltree` |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; orientēts uz FHIRPath; `rust_decimal`, CLI, WASM; apmēram ducis atkarību |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; bez atkarībām; ietver nemainītu oficiālo tabulu; iztur visu funkcionālo testu kopu |

## Izstrāde

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Skatiet [`CLAUDE.md`](../../CLAUDE.md) un [`AGENTS.md`](../../AGENTS.md) projekta noteikumiem un [`CHANGELOG.md`](../../CHANGELOG.md) tā vēsturei.

## Licence

Kods šajā repozitorijā ir licencēts pēc jūsu izvēles saskaņā ar kādu no šīm licencēm: [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) vai [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Sīkāku informāciju skatiet [LICENSE.md](../../LICENSE.md).

**UCUM tabula neietilpst šajās licencēs.** `ucum-core/data/ucum-essence.xml` ir UCUM Work. Tās licences paziņojums oriģinālajā angļu valodā:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Pilns teksts atrodas [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Crate izplata tabulu nemainītu, kā to pieprasa šī licence.

Funkcionālo testu kopai failā `ucum-core/tests/data/UcumFunctionalTests.xml` autortiesības pieder © 2008–2009 Grahame Grieve un līdzautoriem, un tā ir licencēta saskaņā ar [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Tie ir tikai testa dati un nav iekļauti publicētajā crate.

Šis projekts ir neatkarīga implementācija. Tas nav saistīts ar Regenstrief Institute, Inc. vai The UCUM Organization un nav to apstiprināts vai sertificēts.
