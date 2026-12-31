# Rust కోసం UCUM కొలత ప్రమాణాలు

పూర్తి అధికారిక UCUM పట్టికతో మరియు ఎటువంటి ఆధారపడటాలు (dependencies) లేకుండా Rustలో కొలత ప్రమాణాలను పార్స్, ధృవీకరణ, కెనానికల్ రూపం మరియు మార్పిడి చేయండి.

**ucum-rust** [Unified Code for Units of Measure](https://ucum.org/) (UCUM) ను అమలు చేస్తుంది — `mg/dL`, `10*3/uL`, `mm[Hg]`, మరియు `Cel` వంటి ప్రమాణాలను మార్చుకోవడానికి HL7 FHIR, LOINC మరియు ప్రయోగశాల వ్యవస్థలు ఉపయోగించే కోడ్ వ్యవస్థ ఇది. ఇది ప్రమాణ వ్యక్తీకరణలను పార్స్ చేసి ధృవీకరిస్తుంది, కెనానికల్ రూపంలోకి తగ్గిస్తుంది, సహ-మాపన యోగ్యతను (commensurability) పరీక్షిస్తుంది మరియు నిష్పత్తి-రహిత స్కేళ్లపై ఉన్న ప్రత్యేక ప్రమాణాలు మరియు ఏకపక్ష ప్రమాణాలతో (arbitrary units) సహా విలువలను మారుస్తుంది.

- **పూర్తి.** UCUM 2.3 లోని మొత్తం 320 ప్రమాణ అణువులు మరియు 24 పూర్వపదాలు, క్రేట్‌లో పొందుపరిచిన అధికారిక, మార్పు చేయని `ucum-essence.xml` నుండి చదవబడినవి.
- **ప్రమాణానికి అనుగుణం.** UCUM ఫంక్షనల్ టెస్ట్ సూట్‌లోని ప్రతి కేస్‌ను పాస్ అవుతుంది: 570 ధృవీకరణ కేసులు, అలాగే ప్రదర్శన పేర్లు, మార్పిడులు, గుణకారం మరియు భాగహారం. ఏకైక మినహాయింపు మార్పిడి కేసు 3-124; అది `[mu_0]` యొక్క పాత విలువను ఆశిస్తుంది.
- **సున్నా ఆధారపడటాలు.** రన్‌టైమ్ ఆధారపడటాలు లేవు (బెంచ్‌మార్క్‌ల కోసం `criterion` మాత్రమే dev-dependency), `unsafe` కోడ్ లేదు, మరియు ఏ ఇన్‌పుట్‌పైనైనా panic అవ్వదు (clippy ద్వారా అమలు). కమాండ్-లైన్ సాధనం మరియు నకిలీ డేటా జనరేటర్ వేర్వేరు క్రేట్‌లు, కాబట్టి అవి మీ బిల్డ్‌కు ఏమీ జోడించవు.
- **ఖచ్చితమైనది.** దశాంశ కారకాలు ఖచ్చితంగా కలపబడతాయి, కాబట్టి `1 [in_i]` సరిగ్గా `2.54 cm` మరియు `1 [ft_i]` సరిగ్గా `12 [in_i]` అవుతుంది.
- **సహాయకరమైన లోపాలు.** టైప్ చేసిన లోపాలలో బైట్ స్థానాలు ఉంటాయి, ఉదాహరణకు `missing '.' or '/' operator at position 3`.

వెబ్‌సైట్: <https://ucum-rust.github.io/te-001/> · [అనువాదాలు](../../README.md#translations)

`ucum` క్రేట్ లైబ్రరీ, దీనిలో ఐచ్ఛిక `fake` మరియు `cli` ఫీచర్లు ఉన్నాయి; ఇది `ucum-core` (ప్రధాన లాజిక్), `ucum-fake` (పరీక్షల కోసం నకిలీ డేటా), `ucum-cli` (`ucum` ఆదేశం) లను కలిపి అందిస్తుంది.

## స్థాపన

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

## త్వరిత ప్రారంభం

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

కేస్-ఇన్సెన్సిటివ్ కోడ్‌లు కూడా మద్దతు ఇవ్వబడ్డాయి: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` అనేది `"mg/dl"` ఇస్తుంది.

## కమాండ్ లైన్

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

అలాగే: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (`ucum-fake` క్రేట్ నుండి యాదృచ్ఛిక, చెల్లుబాటు అయ్యే నకిలీ డేటా) మరియు `ucum license`. విజయం సాధించినప్పుడు ఎగ్జిట్ కోడ్ 0, చెల్లని ప్రమాణం లేదా విఫలమైన మార్పిడిపై 1, వినియోగ లోపంపై 2 ఉంటుంది.

## ఇక్కడ UCUM నియమాల అర్థం

- **ప్రత్యేక ప్రమాణాలు** (UCUM §21–§23) తమ ఫంక్షన్ల ద్వారా మార్చబడతాయి: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` మరియు దాని రకాలు, `bit_s`, `[p'diop]`, `%[slope]`, హోమియోపతిక్ పొటెన్సీలు, మరియు `[m/s2/Hz^(1/2)]`. పూర్వపదం లేదా సంఖ్య కొలిచిన విలువను స్కేల్ చేస్తుంది (`1 kCel` = 1273.15 K; `10 dB` = 1 B). `Cel/s` లేదా `Cel2` వంటి బీజగణితంలో వీటిని ఉపయోగించడం టైప్ చేసిన `Error::SpecialUnit` లోపాన్ని ఇస్తుంది.
- **ఏకపక్ష ప్రమాణాలు** (§24–§26) ప్రతిదీ తమదైన ప్రత్యేక పరిమాణం: `[iU]/L` అనేది `[iU]/mL` కు మారుతుంది, కానీ `[iU]` ఎప్పుడూ `[CFU]` కు మారదు.
- **ప్రారంభ `/`** తన వెంటనే వచ్చే భాగాన్ని మాత్రమే విలోమం చేస్తుంది (§7), కాబట్టి `/s.m` అంటే `m/s`.
- **వ్యాఖ్యలు (annotations)** వంటి `{RBC}` వాక్యనిర్మాణం కోసం తనిఖీ చేయబడి, మిగతా వాటిలో విస్మరించబడతాయి.

నియమాత్మక వివరాలు [`spec/`](../../spec/README.md) లో ఉన్నాయి.

## ఇతర UCUM క్రేట్‌లతో పోలిక

| క్రేట్ | స్థితి (డిసెం. 2026) | గమనికలు |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; `thiserror` పై ఆధారపడుతుంది; బిల్డ్ సమయంలో `roxmltree` తో XML చదువుతుంది |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; FHIRPath-ఆధారిత; `rust_decimal`, CLI, WASM; సుమారు డజను ఆధారపడటాలు |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; సున్నా ఆధారపడటాలు; మార్పు చేయని అధికారిక పట్టికను పొందుపరుస్తుంది; పూర్తి ఫంక్షనల్ టెస్ట్ సూట్‌ను పాస్ అవుతుంది |

## అభివృద్ధి

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

ప్రాజెక్ట్ నియమాల కోసం [`CLAUDE.md`](../../CLAUDE.md) మరియు [`AGENTS.md`](../../AGENTS.md), చరిత్ర కోసం [`CHANGELOG.md`](../../CHANGELOG.md) చూడండి.

## లైసెన్స్

ఈ రిపోజిటరీలోని కోడ్ మీ ఎంపిక ప్రకారం [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) లేదా [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md) కింద లైసెన్స్ పొందింది. వివరాల కోసం [LICENSE.md](../../LICENSE.md) చూడండి.

**UCUM పట్టిక ఆ లైసెన్సుల పరిధిలోకి రాదు.** `ucum-core/data/ucum-essence.xml` అనేది UCUM Work. దాని లైసెన్స్ నోటీసు, అసలు ఆంగ్లంలో:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

పూర్తి పాఠ్యం [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md) లో ఉంది. ఈ లైసెన్స్ కోరిన విధంగానే క్రేట్ పట్టికను మార్పు లేకుండా పంపిణీ చేస్తుంది.

`ucum-core/tests/data/UcumFunctionalTests.xml` లోని ఫంక్షనల్ టెస్ట్ సూట్ © 2008–2009 Grahame Grieve మరియు సహకారుల కాపీరైట్ కలిగి ఉంది, మరియు [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html) కింద లైసెన్స్ పొందింది. ఇది పరీక్షా డేటా మాత్రమే మరియు ప్రచురించిన క్రేట్‌లో చేర్చబడలేదు.

ఈ ప్రాజెక్ట్ ఒక స్వతంత్ర అమలు. ఇది Regenstrief Institute, Inc. లేదా The UCUM Organization తో అనుబంధించబడలేదు, ఆమోదించబడలేదు లేదా ధృవీకరించబడలేదు.
