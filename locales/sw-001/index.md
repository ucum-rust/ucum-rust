# Vipimo vya UCUM kwa Rust

Changanua, thibitisha, rekebisha kuwa umbo la kanuni, na ubadilishe vipimo katika Rust, ukiwa na jedwali kamili rasmi la UCUM na bila tegemezi zozote.

**ucum-rust** inatekeleza [Unified Code for Units of Measure](https://ucum.org/) (UCUM), mfumo wa misimbo ambao HL7 FHIR, LOINC, na mifumo ya maabara hutumia kubadilishana vipimo kama vile `mg/dL`, `10*3/uL`, `mm[Hg]`, na `Cel`. Inachanganua na kuthibitisha semi za vipimo, kuzipunguza hadi umbo la kanuni, kupima ulinganifu wa vipimo, na kubadilisha thamani, ikijumuisha vipimo maalum vya vipimo visivyo vya uwiano na vipimo holela.

- **Kamili.** Atomu zote 320 za vipimo na viambishi awali 24 vya UCUM 2.3, vinavyosomwa kutoka `ucum-essence.xml` rasmi isiyobadilishwa, iliyopachikwa ndani ya crate.
- **Inazingatia viwango.** Inapita kila kisa cha seti ya majaribio ya kiutendaji ya UCUM: visa 570 vya uthibitishaji, pamoja na majina ya kuonyesha, ubadilishaji, ukuzaji, na ugawanyaji. Kisa pekee kisichopita ni kisa cha ubadilishaji 3-124, ambacho kinatarajia thamani ya zamani ya `[mu_0]`.
- **Bila tegemezi.** Hakuna tegemezi za wakati wa utekelezaji (tegemezi pekee la uundaji ni `criterion`, kwa vipimo vya utendaji), hakuna msimbo wa `unsafe`, na hakuna panic kwa pembejeo yoyote (inalazimishwa na clippy). Zana ya mstari wa amri na kizalishaji cha data bandia ni crate tofauti, kwa hivyo haziongezi chochote kwenye build yako.
- **Sahihi.** Vipengele vya desimali huunganishwa kwa usahihi kamili, kwa hiyo `1 [in_i]` ni hasa `2.54 cm` na `1 [ft_i]` ni hasa `12 [in_i]`.
- **Makosa yenye msaada.** Makosa yenye aina hubeba nafasi za baiti, kama vile `missing '.' or '/' operator at position 3`.

Website: <https://ucum-rust.github.io/sw-001/> · [Tafsiri](../../README.md#translations)

Crate ya `ucum` ndiyo maktaba, yenye vipengele vya hiari `fake` na `cli`; inajumuisha `ucum-core` (mantiki), `ucum-fake` (data bandia kwa majaribio), na `ucum-cli` (amri ya `ucum`).

## Usakinishaji

```sh
cargo add ucum            # maktaba
cargo install ucum-cli         # zana ya mstari wa amri ya ucum
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)
cargo add --dev ucum-fake    # data bandia za UCUM za nasibu na halali kwa majaribio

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

## Kuanza haraka

```rust
use ucum::{ucum, Quantity};

let ucum = ucum()?;

// Thibitisha.
assert!(ucum.validate("mg/dL").is_ok());
assert!(ucum.validate("mg/12h").is_err());   // inahitaji kiendeshi: mg/(12.h)
assert!(ucum.validate("k[in_i]").is_err());  // kiambishi awali kwenye kipimo kisicho cha metriki

// Badilisha, ikijumuisha vipimo maalum.
assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
assert!((ucum.convert(37.0, "Cel", "[degF]")? - 98.6).abs() < 1e-9);
assert!((ucum.convert(7.0, "[pH]", "mol/L")? - 1e-7).abs() < 1e-20);

// Umbo la kanuni na ulinganifu wa vipimo.
let joule = ucum.canonical("J")?;
assert_eq!((joule.magnitude(), joule.unit()), (1000.0, "g.m2.s-2".to_string()));
assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
assert!(!ucum.is_commensurable("[iU]", "[CFU]")?);

// Kiasi.
let speed = ucum.parse_quantity("36 km/h")?;
assert_eq!(ucum.convert_quantity(&speed, "m/s")?, Quantity::new(10.0, "m/s"));

// Majina yanayosomeka na binadamu.
assert_eq!(ucum.display_name("m3.kg-1.s-2")?, "(meter ^ 3) * (kilogram ^ -1) * (second ^ -2)");
```

Misimbo isiyojali herufi kubwa na ndogo pia inaungwa mkono: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` inatoa `"mg/dl"`.

## Mstari wa amri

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

Pia: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (data bandia ya nasibu na halali kutoka crate ya `ucum-fake`), na `ucum license`. Hali ya kutoka ni 0 kwa mafanikio, 1 kwa kipimo batili au ubadilishaji ulioshindwa, na 2 kwa kosa la matumizi.

## Maana ya kanuni za UCUM hapa

- **Vipimo maalum** (UCUM §21–§23) hubadilishwa kupitia kazi zake: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` na tofauti zake, `bit_s`, `[p'diop]`, `%[slope]`, nguvu za homeopathia, na `[m/s2/Hz^(1/2)]`. Kiambishi awali au namba hukuza thamani iliyopimwa (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Kukitumia katika aljebra, kama vile `Cel/s` au `Cel2`, ni `Error::SpecialUnit` yenye aina.
- **Vipimo holela** (§24–§26) kila kimoja ni kipimo chake chenyewe: `[iU]/L` hubadilishwa kuwa `[iU]/mL`, lakini `[iU]` haibadilishwi kamwe kuwa `[CFU]`.
- **`/` ya mwanzoni** hugeuza kijenzi kinachofuata mara moja tu (§7), kwa hiyo `/s.m` ni `m/s`.
- **Maelezo ya ziada** kama vile `{RBC}` hukaguliwa sintaksia tu na vinginevyo hupuuzwa.

Maelezo ya kanuni rasmi yako katika [`spec/`](../../spec/README.md).

## Ulinganisho na crate nyingine za UCUM

| Crate | Hali (Des 2026) | Maelezo |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; inategemea `thiserror`; inasoma XML kwa `roxmltree` wakati wa ujenzi |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; imelenga FHIRPath; `rust_decimal`, CLI, WASM; takriban tegemezi kumi na mbili |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; bila tegemezi; hupachika jedwali rasmi lisilobadilishwa; hupita seti kamili ya majaribio ya kiutendaji |

## Uundaji

```sh
cargo test                            # majaribio ya kitengo, ujumuishaji, seti ya kiutendaji, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # sukuma subtree ya tovuti kwenye hazina ya pages
```

Tazama [`CLAUDE.md`](../../CLAUDE.md) na [`AGENTS.md`](../../AGENTS.md) kwa kanuni za mradi, na [`CHANGELOG.md`](../../CHANGELOG.md) kwa historia yake.

## Leseni

Msimbo katika hazina hii umepewa leseni chini ya mojawapo ya [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) au [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md), kwa hiari yako. Tazama [LICENSE.md](../../LICENSE.md) kwa maelezo.

**Jedwali la UCUM haliko chini ya leseni hizo.** `ucum-core/data/ucum-essence.xml` ni UCUM Work. Notisi yake ya leseni, kwa Kiingereza asilia:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Maandishi kamili yako katika [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Crate husafirisha jedwali bila kulibadilisha, kama leseni hiyo inavyohitaji.

Seti ya majaribio ya kiutendaji katika `ucum-core/tests/data/UcumFunctionalTests.xml` ina hakimiliki © 2008–2009 Grahame Grieve na wachangiaji, na imepewa leseni chini ya [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Ni data ya majaribio tu na haijajumuishwa katika crate iliyochapishwa.

Mradi huu ni utekelezaji huru. Hauhusiani na, haujaidhinishwa wala kuthibitishwa na Regenstrief Institute, Inc. au The UCUM Organization.
