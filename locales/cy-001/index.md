# Unedau mesur UCUM ar gyfer Rust

Dosrannu, dilysu, canoneiddio a throsi unedau mesur yn Rust, gyda thabl swyddogol cyflawn UCUM a dim dibyniaethau.

Mae **ucum-rust** yn gweithredu'r [Cod Unedig ar gyfer Unedau Mesur](https://ucum.org/) (Unified Code for Units of Measure, UCUM), y system godau y mae HL7 FHIR, LOINC a systemau labordy yn ei defnyddio i gyfnewid unedau fel `mg/dL`, `10*3/uL`, `mm[Hg]` a `Cel`. Mae'n dosrannu ac yn dilysu mynegiadau unedau, yn eu lleihau i ffurf ganonaidd, yn profi cymesuredd ac yn trosi gwerthoedd, gan gynnwys unedau arbennig ar raddfeydd anghymarebol ac unedau mympwyol.

- **Cyflawn.** Pob un o 320 atom uned a 24 rhagddodiad UCUM 2.3, wedi'u darllen o'r ffeil swyddogol `ucum-essence.xml`, heb ei newid, sydd wedi'i hymgorffori yn y crate.
- **Cydymffurfiol.** Mae'n pasio pob achos yng nghyfres profion swyddogaethol UCUM: 570 o achosion dilysu, ynghyd ag enwau dangos, trosi, lluosi a rhannu. Yr unig eithriad yw achos trosi 3-124, sy'n disgwyl gwerth `[mu_0]` sydd wedi dyddio.
- **Dim dibyniaethau.** Dim dibyniaethau amser rhedeg (yr unig ddibyniaeth ddatblygu yw `criterion`, ar gyfer meincnodau), dim cod `unsafe`, a dim panig ar unrhyw fewnbwn (wedi'i orfodi gan clippy). Mae'r offeryn llinell orchymyn a'r generadur data ffug yn crates ar wahân, felly nid ydynt yn ychwanegu dim at eich adeiladwaith.
- **Manwl gywir.** Caiff ffactorau degol eu cyfuno'n union, felly mae `1 [in_i]` yn union `2.54 cm` ac mae `1 [ft_i]` yn union `12 [in_i]`.
- **Gwallau defnyddiol.** Mae gwallau teipiedig yn nodi safleoedd beit, fel `missing '.' or '/' operator at position 3`.

Gwefan: <https://ucum-rust.github.io/cy-001/> · [Cyfieithiadau](../../README.md#translations)

Y crate `ucum` yw'r llyfrgell, gyda'r nodweddion dewisol `fake` a `cli`; mae'n lapio `ucum-core` (y rhesymeg), `ucum-fake` (data ffug ar gyfer profion), ac `ucum-cli` (y gorchymyn `ucum`).

## Gosod

```sh
cargo add ucum            # y llyfrgell
cargo install ucum-cli         # yr offeryn llinell orchymyn ucum
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)
cargo add --dev ucum-fake    # data UCUM ffug, ar hap a dilys, ar gyfer profion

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

## Dechrau cyflym

```rust
use ucum::{ucum, Quantity};

let ucum = ucum()?;

// Dilysu.
assert!(ucum.validate("mg/dL").is_ok());
assert!(ucum.validate("mg/12h").is_err());   // angen gweithredwr: mg/(12.h)
assert!(ucum.validate("k[in_i]").is_err());  // rhagddodiad ar uned anfetrig

// Trosi, gan gynnwys unedau arbennig.
assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
assert!((ucum.convert(37.0, "Cel", "[degF]")? - 98.6).abs() < 1e-9);
assert!((ucum.convert(7.0, "[pH]", "mol/L")? - 1e-7).abs() < 1e-20);

// Ffurf ganonaidd a chymesuredd.
let joule = ucum.canonical("J")?;
assert_eq!((joule.magnitude(), joule.unit()), (1000.0, "g.m2.s-2".to_string()));
assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
assert!(!ucum.is_commensurable("[iU]", "[CFU]")?);

// Meintiau.
let speed = ucum.parse_quantity("36 km/h")?;
assert_eq!(ucum.convert_quantity(&speed, "m/s")?, Quantity::new(10.0, "m/s"));

// Enwau darllenadwy.
assert_eq!(ucum.display_name("m3.kg-1.s-2")?, "(meter ^ 3) * (kilogram ^ -1) * (second ^ -2)");
```

Mae codau ansensitif i briflythrennau hefyd yn cael eu cefnogi: mae `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` yn rhoi `"mg/dl"`.

## Llinell orchymyn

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

Hefyd: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (data ffug ar hap, dilys, o'r crate `ucum-fake`) a `ucum license`. Y statws gadael yw 0 ar lwyddiant, 1 ar uned annilys neu drosiad a fethodd, a 2 ar wall defnydd.

## Ystyr rheolau UCUM yma

- Mae **unedau arbennig** (UCUM §21–§23) yn trosi drwy eu ffwythiannau: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` a'i amrywiadau, `bit_s`, `[p'diop]`, `%[slope]`, y potensïau homeopathig, a `[m/s2/Hz^(1/2)]`. Mae rhagddodiad neu rif yn graddio'r gwerth a fesurir (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Mae defnyddio un mewn algebra, fel yn `Cel/s` neu `Cel2`, yn wall teipiedig `Error::SpecialUnit`.
- Mae pob un o'r **unedau mympwyol** (§24–§26) yn ddimensiwn ar ei ben ei hun: mae `[iU]/L` yn trosi i `[iU]/mL`, ond nid yw `[iU]` byth yn trosi i `[CFU]`.
- Mae **`/` ar y dechrau** yn gwrthdroi'r gydran yn union ar ei ôl yn unig (§7), felly mae `/s.m` yn golygu `m/s`.
- Caiff **anodiadau** fel `{RBC}` eu gwirio am gystrawen, ac fel arall cânt eu hanwybyddu.

Mae'r manylion normadol yn [`spec/`](../../spec/README.md) (yn Saesneg).

## Cymharu â crates UCUM eraill

| Crate | Statws (Rhag 2026) | Nodiadau |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; yn dibynnu ar `thiserror`; yn darllen yr XML gyda `roxmltree` wrth adeiladu |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; wedi'i anelu at FHIRPath; `rust_decimal`, CLI, WASM; tua dwsin o ddibyniaethau |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; dim dibyniaethau; yn ymgorffori'r tabl swyddogol heb ei newid; yn pasio'r gyfres profion swyddogaethol gyfan |

## Datblygu

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Gweler [`CLAUDE.md`](../../CLAUDE.md) ac [`AGENTS.md`](../../AGENTS.md) am reolau'r prosiect, a [`CHANGELOG.md`](../../CHANGELOG.md) am ei hanes.

## Trwydded

Mae'r cod yn y storfa hon wedi'i drwyddedu o dan unrhyw un o'r canlynol, yn ôl eich dewis: [Trwydded MIT](../../LICENSES/mit/index.md), [Trwydded Apache 2.0](../../LICENSES/apache-2.0/index.md), [Trwydded BSD 3-Cymal](../../LICENSES/bsd-3-clause/index.md), [Trwydded Gyhoeddus Gyffredinol GNU v2.0](../../LICENSES/gpl-2.0-only/index.md) neu [Trwydded Gyhoeddus Gyffredinol GNU v3.0](../../LICENSES/gpl-3.0-only/index.md). Gweler [LICENSE.md](../../LICENSE.md) am y manylion.

**Nid yw tabl UCUM o dan y trwyddedau hynny.** Mae `ucum-core/data/ucum-essence.xml` yn Waith UCUM (UCUM Work). Dyma'i hysbysiad trwydded, yn y Saesneg gwreiddiol:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Mae'r testun llawn yn [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Mae'r crate yn cynnwys y tabl heb ei newid, fel y mae'r drwydded honno'n ei ofyn.

Mae hawlfraint y gyfres profion swyddogaethol yn `ucum-core/tests/data/UcumFunctionalTests.xml` yn eiddo i Grahame Grieve a chyfranwyr, © 2008–2009, ac mae wedi'i thrwyddedu o dan yr [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Data prawf yn unig yw hi, ac nid yw wedi'i chynnwys yn y crate a gyhoeddir.

Gweithrediad annibynnol yw'r prosiect hwn. Nid yw'n gysylltiedig â Regenstrief Institute, Inc. nac â The UCUM Organization, ac nid yw wedi'i gymeradwyo na'i ardystio ganddynt.
