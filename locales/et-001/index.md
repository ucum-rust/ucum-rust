# UCUM-mõõtühikud Rustile

Parsige, valideerige, kanoniseerige ja teisendage mõõtühikuid Rustis täieliku ametliku UCUM-tabeli abil ja ilma sõltuvusteta.

**ucum-rust** rakendab standardit [Unified Code for Units of Measure](https://ucum.org/) (UCUM) — koodisüsteemi, mida HL7 FHIR, LOINC ja laboratooriumisüsteemid kasutavad ühikute, nagu `mg/dL`, `10*3/uL`, `mm[Hg]` ja `Cel`, vahetamiseks. See parsib ja valideerib ühikuavaldisi, viib need kanoonilisele kujule, kontrollib ühismõõtsust ning teisendab väärtusi, sealhulgas mittesuhtelistel skaaladel eriühikuid ja meelevaldseid ühikuid.

- **Täielik.** Kõik 320 UCUM 2.3 ühikuaatomit ja 24 eesliidet, loetud ametlikust muutmata failist `ucum-essence.xml`, mis on crate'i sisse manustatud.
- **Nõuetele vastav.** Läbib kõik UCUM-i funktsionaalse testikomplekti juhtumid: 570 valideerimisjuhtumit ning kuvatavad nimed, teisendused, korrutamise ja jagamise. Ainus erand, teisendusjuhtum 3-124, eeldab `[mu_0]` vananenud väärtust.
- **Null sõltuvust.** Käitusaegseid sõltuvusi pole (ainus arendussõltuvus on `criterion` jõudlustestide jaoks), pole `unsafe`-koodi ega paanikat ühelgi sisendil (tagatud clippy abil). Käsurea tööriist ja võltsandmete generaator on eraldi crate'id, seega ei lisa need teie ehitusele midagi.
- **Täpne.** Kümnendtegurid ühendatakse täpselt, nii et `1 [in_i]` on täpselt `2.54 cm` ja `1 [ft_i]` täpselt `12 [in_i]`.
- **Abivalmid vead.** Tüübiga vead sisaldavad baidipositsioone, näiteks `missing '.' or '/' operator at position 3`.

Veebisait: <https://ucum-rust.github.io/et-001/> · [Tõlked](../../README.md#translations)

Crate `ucum` on teek, millel on valikulised omadused `fake` ja `cli`; see koondab endas `ucum-core` (loogika), `ucum-fake` (võltsandmed testideks) ja `ucum-cli` (käsu `ucum`).

## Paigaldamine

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

## Kiire algus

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

Toetatud on ka tõstutundetud koodid: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` annab `"mg/dl"`.

## Käsurida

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

Samuti: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (juhuslikud kehtivad võltsandmed crate'ist `ucum-fake`) ja `ucum license`. Väljumiskood on 0 õnnestumisel, 1 vigase ühiku või ebaõnnestunud teisenduse korral ning 2 kasutusvea korral.

## Mida UCUM-i reeglid siin tähendavad

- **Eriühikud** (UCUM §21–§23) teisendatakse oma funktsioonide kaudu: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` ja selle variandid, `bit_s`, `[p'diop]`, `%[slope]`, homöopaatilised potentsid ja `[m/s2/Hz^(1/2)]`. Eesliide või arv skaleerib mõõdetud väärtust (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Nende kasutamine algebras, nagu `Cel/s` või `Cel2`, annab tüübiga vea `Error::SpecialUnit`.
- **Meelevaldsed ühikud** (§24–§26) on igaüks omaette dimensioon: `[iU]/L` teisendub ühikuks `[iU]/mL`, kuid `[iU]` ei teisendu kunagi ühikuks `[CFU]`.
- **Eesolev `/`** pöörab ümber ainult vahetult sellele järgneva komponendi (§7), nii et `/s.m` on `m/s`.
- **Annotatsioonid** nagu `{RBC}` kontrollitakse süntaksi osas ja jäetakse muidu arvestamata.

Normatiivsed üksikasjad on kaustas [`spec/`](../../spec/README.md).

## Võrdlus teiste UCUM-i crate'idega

| Crate | Seis (dets 2026) | Märkused |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; sõltub paketist `thiserror`; loeb XML-i kompileerimisel `roxmltree` abil |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; suunatud FHIRPathile; `rust_decimal`, CLI, WASM; umbes tosin sõltuvust |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; null sõltuvust; sisaldab muutmata ametlikku tabelit; läbib kogu funktsionaalse testikomplekti |

## Arendus

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Projekti reeglid leiate failidest [`CLAUDE.md`](../../CLAUDE.md) ja [`AGENTS.md`](../../AGENTS.md) ning ajaloo failist [`CHANGELOG.md`](../../CHANGELOG.md).

## Litsents

Selle hoidla kood on litsentsitud teie valikul ühe järgneva litsentsi alusel: [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) või [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Üksikasjad leiate failist [LICENSE.md](../../LICENSE.md).

**UCUM-i tabel ei kuulu nende litsentside alla.** `ucum-core/data/ucum-essence.xml` on UCUM Work. Selle litsentsiteade algses inglise keeles:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Täistekst on failis [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Crate levitab tabelit muutmata kujul, nagu see litsents nõuab.

Funktsionaalne testikomplekt failis `ucum-core/tests/data/UcumFunctionalTests.xml` on autoriõigusega kaitstud © 2008–2009 Grahame Grieve ja kaasautorid ning litsentsitud litsentsi [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html) alusel. Need on ainult testiandmed ega kuulu avaldatud crate'i.

See projekt on sõltumatu teostus. See ei ole seotud asutusega Regenstrief Institute, Inc. ega organisatsiooniga The UCUM Organization ega ole nende poolt heaks kiidetud või sertifitseeritud.
