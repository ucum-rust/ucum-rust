# Aonaid tomhais UCUM do Rust

Parsáil, bailíochtaigh, canónaigh agus tiontaigh aonaid tomhais i Rust, leis an tábla oifigiúil iomlán UCUM agus gan aon spleáchais.

Cuireann **ucum-rust** [Unified Code for Units of Measure](https://ucum.org/) (UCUM) i bhfeidhm — an córas cód a úsáideann HL7 FHIR, LOINC agus córais saotharlainne chun aonaid ar nós `mg/dL`, `10*3/uL`, `mm[Hg]` agus `Cel` a mhalartú. Déanann sé nathanna aonad a pharsáil agus a bhailíochtú, iad a laghdú go foirm chanónach, comhthomhaisíocht a thástáil, agus luachanna a thiontú, lena n-áirítear aonaid speisialta ar scálaí neamh-chóimheasa agus aonaid threallacha.

- **Iomlán.** Gach 320 adamh aonaid agus 24 réimír de UCUM 2.3, léite ón gcomhad oifigiúil neamhathraithe `ucum-essence.xml`, atá leabaithe sa crate.
- **Comhlíontach.** Éiríonn le gach cás i sraith tástálacha feidhmiúla UCUM: 570 cás bailíochtaithe, chomh maith le hainmneacha taispeána, tiontuithe, iolrú agus roinnt. Is é cás tiontaithe 3-124 an t-aon eisceacht: tá sé ag súil le luach `[mu_0]` atá as dáta.
- **Gan spleáchais.** Gan spleáchais am rite (is é `criterion` an t-aon spleáchas forbartha le haghaidh tagarmharcanna), gan cód `unsafe`, agus gan aon panic ar aon ionchur (curtha i bhfeidhm ag clippy). Is crates ar leith iad an uirlis líne na n-orduithe agus gineadóir na sonraí bréige, mar sin ní chuireann siad aon rud le do thógáil.
- **Beacht.** Déantar fachtóirí deachúlacha a chomhcheangal go beacht, ionas gur `2.54 cm` go díreach é `1 [in_i]` agus gur `12 [in_i]` go díreach é `1 [ft_i]`.
- **Earráidí cabhracha.** Tá suíomhanna beart ag earráidí clóscríofa, mar shampla `missing '.' or '/' operator at position 3`.

Suíomh gréasáin: <https://ucum-rust.github.io/ga-001/> · [Aistriúcháin](../../README.md#translations)

Is é an crate `ucum` an leabharlann, leis na gnéithe roghnacha `fake` agus `cli`; cuimsíonn sé `ucum-core` (an loighic), `ucum-fake` (sonraí bréige do thástálacha) agus `ucum-cli` (an t-ordú `ucum`).

## Suiteáil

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

## Tús tapa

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

Tacaítear le cóid neamhíogaire ó thaobh cásanna litreach freisin: tugann `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` `"mg/dl"` ar ais.

## Líne na n-orduithe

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

Chomh maith leis sin: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (sonraí bréige randamacha, bailí ón crate `ucum-fake`) agus `ucum license`. Is é 0 an cód scoir ar rath, 1 ar aonad neamhbhailí nó tiontú teipthe, agus 2 ar earráid úsáide.

## Cad a chiallaíonn rialacha UCUM anseo

- **Aonaid speisialta** (UCUM §21–§23) — déantar iad a thiontú trína bhfeidhmeanna: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` agus a leaganacha, `bit_s`, `[p'diop]`, `%[slope]`, na poitéinsí homeapatacha agus `[m/s2/Hz^(1/2)]`. Scálaíonn réimír nó uimhir an luach tomhaiste (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Tugann úsáid aonaid speisialta in ailgéabar, mar `Cel/s` nó `Cel2`, an earráid chlóscríofa `Error::SpecialUnit`.
- **Aonaid threallacha** (§24–§26) — is toise dá gcuid féin gach ceann acu: tiontaíonn `[iU]/L` go `[iU]/mL`, ach ní thiontaíonn `[iU]` go `[CFU]` riamh.
- **Tosaigh `/`** — ní inbhéartaíonn sé ach an chomhpháirt díreach ina dhiaidh (§7), mar sin is `m/s` é `/s.m`.
- **Anótálacha** ar nós `{RBC}` — seiceáiltear a gcomhréir agus déantar neamhaird díobh ar shlí eile.

Tá na sonraí normatacha i [`spec/`](../../spec/README.md).

## Comparáid le crates UCUM eile

| Crate | Stádas (Noll. 2026) | Nótaí |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; spleách ar `thiserror`; léann XML le `roxmltree` ag am tiomsaithe |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; dírithe ar FHIRPath; `rust_decimal`, CLI, WASM; thart ar dhosaen spleáchas |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; gan spleáchais; leabaíonn sé an tábla oifigiúil neamhathraithe; éiríonn leis an tsraith tástálacha feidhmiúla iomlán |

## Forbairt

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Féach [`CLAUDE.md`](../../CLAUDE.md) agus [`AGENTS.md`](../../AGENTS.md) le haghaidh rialacha an tionscadail, agus [`CHANGELOG.md`](../../CHANGELOG.md) don stair.

## Ceadúnas

Tá an cód sa stór seo ceadúnaithe faoi do rogha de [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) nó [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Féach [LICENSE.md](../../LICENSE.md) le haghaidh na sonraí.

**Níl tábla UCUM faoi na ceadúnais sin.** Is é `ucum-core/data/ucum-essence.xml` an UCUM Work. A fhógra ceadúnais, sa Bhéarla bunaidh:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Tá an téacs iomlán i [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Dáileann an crate an tábla gan athrú, mar a éilíonn an ceadúnas sin.

Tá an tsraith tástálacha feidhmiúla i `ucum-core/tests/data/UcumFunctionalTests.xml` faoi chóipcheart © 2008–2009 Grahame Grieve agus rannpháirtithe, ceadúnaithe faoi [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Is sonraí tástála amháin iad agus níl siad san áireamh sa crate foilsithe.

Is cur i bhfeidhm neamhspleách é an tionscadal seo. Níl baint aige le Regenstrief Institute, Inc. ná le The UCUM Organization, agus ní fhaigheann sé formhuiniú ná deimhniú uathu.
