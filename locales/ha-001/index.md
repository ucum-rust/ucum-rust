# Rakaunonin awo na UCUM don Rust

Yi fassara, tantance, daidaita zuwa sigar asali, da juyar da raka'o'in awo a cikin Rust, tare da cikakken teburin hukuma na UCUM kuma ba tare da wata dogara ta waje ba.

**ucum-rust** yana aiwatar da [Unified Code for Units of Measure](https://ucum.org/) (UCUM), tsarin lambobin da HL7 FHIR, LOINC, da tsarin dakunan gwaje-gwaje ke amfani da su don musayar raka'o'i kamar `mg/dL`, `10*3/uL`, `mm[Hg]`, da `Cel`. Yana fassara tare da tantance furucin raka'o'i, yana mayar da su zuwa sigar asali, yana gwada daidaiton ma'auni, kuma yana juyar da ƙima, gami da raka'o'i na musamman kan ma'aunai marasa rabo da raka'o'i na bazuwa.

- **Cikakke.** Dukkan rukunin raka'o'i 320 da ƙarin gabobi 24 na UCUM 2.3, waɗanda aka karanta daga cikakken `ucum-essence.xml` na hukuma wanda ba a sauya ba, kuma aka saka a cikin crate ɗin.
- **Mai bin ƙa'ida.** Yana cin nasarar dukkan gwaje-gwajen aiki na UCUM: gwaje-gwajen tantancewa 570, tare da sunayen nuni, juyarwa, ninkawa, da rabawa. Gwajin juyarwa 3-124 ne kaɗai bai yi nasara ba, domin yana tsammanin tsohuwar ƙimar `[mu_0]`.
- **Babu dogara ta waje.** Babu dogara ta lokacin aiki (abokiyar dogara ta gina kawai ita ce `criterion` don gwaje-gwajen gudu), babu lambar `unsafe`, kuma babu fargabar panic a kan kowace shigarwa (wanda clippy ke tilastawa). Kayan aikin layin umarni da janareton bayanan ƙarya crates ne daban, don haka ba sa ƙara komai a ginin ku.
- **Daidai.** Ana haɗa ƙididdigar goma daidai, don haka `1 [in_i]` daidai yake da `2.54 cm` kuma `1 [ft_i]` daidai yake da `12 [in_i]`.
- **Kurakurai masu taimako.** Kurakurai masu nau'i suna ɗauke da matsayin byte, misali `missing '.' or '/' operator at position 3`.

Shafin yanar gizo: <https://ucum-rust.github.io/ha-001/> · [Fassarori](../../README.md#translations)

Crate ɗin `ucum` shi ne ɗakin karatun, tare da siffofin zaɓi `fake` da `cli`; yana ƙunshe da `ucum-core` (dabarun aiki), `ucum-fake` (bayanan ƙarya don gwaje-gwaje), da `ucum-cli` (umarnin `ucum`).

## Sanyawa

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

## Farawa cikin sauri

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

Ana kuma goyan bayan lambobi marasa bambancin manyan baƙaƙe da ƙanana: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` yana ba da `"mg/dl"`.

## Layin umarni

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

Har ila yau: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (bayanan ƙarya na bazuwa kuma masu inganci daga crate ɗin `ucum-fake`), da `ucum license`. Lambar fita ita ce 0 idan an yi nasara, 1 idan raka'a ba ta da inganci ko juyarwa ta gaza, da 2 idan akwai kuskuren amfani.

## Abin da ƙa'idodin UCUM suke nufi a nan

- **Raka'o'i na musamman** (UCUM §21–§23) suna juyawa ta hanyar ayyukansu: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` da nau'o'inta, `bit_s`, `[p'diop]`, `%[slope]`, ƙarfin homeopathic, da `[m/s2/Hz^(1/2)]`. Gaban kalma ko lamba yana ƙara ko rage ma'aunin ƙimar da aka auna (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Amfani da ɗaya a cikin lissafin aljebra, kamar `Cel/s` ko `Cel2`, yana dawo da kuskuren `Error::SpecialUnit`.
- **Raka'o'i na bazuwa** (§24–§26) kowanne yana da nasa ma'auni na daban: `[iU]/L` yana juyawa zuwa `[iU]/mL`, amma `[iU]` ba ya taɓa juyawa zuwa `[CFU]`.
- **Alamar `/` ta farko** tana juyar da abin da ke bayanta kai tsaye ne kawai (§7), don haka `/s.m` yana nufin `m/s`.
- **Bayanai (annotations)** kamar `{RBC}` ana duba ƙa'idar rubutunsu amma ana watsi da su a lissafi.

Cikakkun bayanai na ƙa'ida suna cikin [`spec/`](../../spec/README.md).

## Kwatanta da sauran crates na UCUM

| Crate | Matsayi (Disamba 2026) | Bayanai |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; ya dogara da `thiserror`; yana karanta XML da `roxmltree` a lokacin gini |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; na FHIRPath; `rust_decimal`, CLI, WASM; kusan dogara goma sha biyu |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; babu dogara ta waje; ya ƙunshi cikakken teburin hukuma ba tare da sauyi ba; yana cin nasarar dukkan gwaje-gwajen aiki |

## Haɓakawa

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Duba [`CLAUDE.md`](../../CLAUDE.md) da [`AGENTS.md`](../../AGENTS.md) don ƙa'idodin aikin, da [`CHANGELOG.md`](../../CHANGELOG.md) don tarihinsa.

## Lasisi

Lambar da ke cikin wannan ma'ajiyar tana da lasisi bisa zaɓinka ƙarƙashin ɗaya daga cikin [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) ko [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Duba [LICENSE.md](../../LICENSE.md) don cikakkun bayanai.

**Teburin UCUM ba ya ƙarƙashin waɗannan lasisocin.** `ucum-core/data/ucum-essence.xml` shi ne UCUM Work. Sanarwar lasisinsa, a asalin Turanci:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Cikakken rubutun yana cikin [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Crate ɗin yana rarraba teburin ba tare da sauyi ba, kamar yadda wannan lasisin yake buƙata.

Gwaje-gwajen aiki a cikin `ucum-core/tests/data/UcumFunctionalTests.xml` suna da haƙƙin mallaka © 2008–2009 na Grahame Grieve da masu ba da gudummawa, ƙarƙashin lasisin [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Bayanan gwaji ne kawai kuma ba sa cikin crate ɗin da aka buga.

Wannan aikin aiwatarwa ne mai zaman kansa. Ba shi da alaƙa, goyon baya, ko takardar shaida daga Regenstrief Institute, Inc. ko The UCUM Organization.
