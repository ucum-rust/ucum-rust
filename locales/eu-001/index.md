# Rust-erako UCUM neurri-unitateak

Analizatu, baliozkotu, forma kanonikora ekarri eta bihurtu neurri-unitateak Rust-en, UCUM taula ofizial osoarekin eta zero mendekotasunekin.

**ucum-rust**-ek [Unified Code for Units of Measure](https://ucum.org/) (UCUM) inplementatzen du, HL7 FHIR, LOINC eta laborategi-sistemek `mg/dL`, `10*3/uL`, `mm[Hg]` eta `Cel` bezalako unitateak trukatzeko erabiltzen duten kode-sistema. Unitate-adierazpenak analizatu eta baliozkotzen ditu, forma kanonikora murrizten ditu, neurgarritasuna egiaztatzen du eta balioak bihurtzen ditu, eskala ez-proportzionaletako unitate bereziak eta unitate arbitrarioak barne.

- **Osoa.** UCUM 2.3ko 320 unitate-atomoak eta 24 aurrizkiak, crate-an txertatutako `ucum-essence.xml` fitxategi ofizial eta aldatu gabeetik irakurriak.
- **Konformea.** UCUM proba funtzionalen multzoko kasu guztiak gainditzen ditu: 570 baliozkotze-kasu, gehi bistaratze-izenak, bihurketak, biderketak eta zatiketak. Salbuespen bakarra 3-124 bihurketa-kasua da, `[mu_0]` konstantearen balio zaharkitua espero baitu.
- **Zero mendekotasun.** Ez du exekuzio-denborako mendekotasunik (garapen-mendekotasun bakarra `criterion` da, errendimendu-probetarako), ez du `unsafe` koderik, eta sarrera batekin ere ez du panic-ik eragiten (clippy-k behartua). Komando-lerroko tresna eta datu faltsuen sortzailea crate bereiziak dira; beraz, ez dute ezer gehitzen zure konpilazioari.
- **Zehatza.** Faktore hamartarrak zehatz konbinatzen dira; beraz, `1 [in_i]` zehazki `2.54 cm` da eta `1 [ft_i]` zehazki `12 [in_i]`.
- **Errore lagungarriak.** Motadun erroreek byte-posizioa dute, adibidez `missing '.' or '/' operator at position 3`.

Webgunea: <https://ucum-rust.github.io/eu-001/> · [Itzulpenak](../../README.md#translations)

`ucum` crate-a liburutegia da, `fake` eta `cli` aukerako ezaugarriekin; hauek biltzen ditu: `ucum-core` (logika), `ucum-fake` (probetarako datu faltsuak) eta `ucum-cli` (`ucum` komandoa).

## Instalazioa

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

## Hasiera azkarra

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

Maiuskulak eta minuskulak bereizten ez dituzten kodeak ere onartzen dira: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` adierazpenak `"mg/dl"` itzultzen du.

## Komando-lerroa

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

Gainera: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (ausazko datu faltsu baliozkoak, `ucum-fake` crate-tik) eta `ucum license`. Irteera-kodea 0 da arrakastan, 1 unitate baliogabean edo bihurketak huts egitean, eta 2 erabilera-errorean.

## Zer esan nahi dute hemen UCUM arauek

- **Unitate bereziak** (UCUM §21–§23) beren funtzioen bidez bihurtzen dira: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` eta bere aldaerak, `bit_s`, `[p'diop]`, `%[slope]`, potentzia homeopatikoak eta `[m/s2/Hz^(1/2)]`. Aurrizki edo zenbaki batek neurtutako balioa eskalatzen du (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Aljebran erabiltzeak, `Cel/s` edo `Cel2` bezala, motadun `Error::SpecialUnit` itzultzen du.
- **Unitate arbitrarioak** (§24–§26) bakoitza bere dimentsioa da: `[iU]/L` `[iU]/mL`-ra bihurtzen da, baina `[iU]` ez da inoiz `[CFU]`-ra bihurtzen.
- **Hasierako `/` batek** bere ondoren datorren osagaia bakarrik alderanzikatzen du (§7), beraz `/s.m` `m/s` da.
- **Oharpenak**, hala nola `{RBC}`, sintaxian egiaztatzen dira eta bestela baztertu egiten dira.

Xehetasun normatiboak [`spec/`](../../spec/README.md) karpetan daude.

## Beste UCUM crate batzuekiko konparazioa

| Crate-a | Egoera (2026ko abe.) | Oharrak |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; `thiserror`-en mende; XML-a konpilazio-denboran irakurtzen du `roxmltree`-rekin |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; FHIRPath-era bideratua; `rust_decimal`, CLI, WASM; dozena bat mendekotasun inguru |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; zero mendekotasun; aldatu gabeko taula ofiziala txertatzen du; proba funtzionalen multzo osoa gainditzen du |

## Garapena

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Ikus [`CLAUDE.md`](../../CLAUDE.md) eta [`AGENTS.md`](../../AGENTS.md) proiektuaren arauetarako, eta [`CHANGELOG.md`](../../CHANGELOG.md) historiarako.

## Lizentzia

Biltegi honetako kodea zure aukeran lizentziatuta dago [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) edo [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md) lizentzien pean. Ikus [LICENSE.md](../../LICENSE.md) xehetasunetarako.

**UCUM taula ez dago lizentzia horien pean.** `ucum-core/data/ucum-essence.xml` UCUM Work da. Bere lizentzia-oharra, jatorrizko ingelesez:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Testu osoa [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md) fitxategian dago. Crate-ak taula aldatu gabe banatzen du, lizentzia horrek eskatzen duen bezala.

`ucum-core/tests/data/UcumFunctionalTests.xml` fitxategiko proba funtzionalen multzoaren egile-eskubideak © 2008–2009 Grahame Grieve eta laguntzaileenak dira, [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html) lizentziapean. Proba-datuak baino ez dira, eta ez daude argitaratutako crate-an sartuta.

Proiektu hau inplementazio independente bat da. Ez dago Regenstrief Institute, Inc.-ekin edo The UCUM Organization-ekin lotuta, eta ez du haien babesik edo ziurtagiririk.
