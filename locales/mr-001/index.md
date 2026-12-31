# Rust साठी UCUM मापन एकके

संपूर्ण अधिकृत UCUM तक्त्यासह आणि शून्य अवलंबित्वांसह Rust मध्ये मापन एककांचे पार्सिंग, वैधता तपासणी, प्रमाणित रूप आणि रूपांतरण करा.

**ucum-rust** [Unified Code for Units of Measure](https://ucum.org/) (UCUM) लागू करते — ही अशी कोड प्रणाली आहे जी HL7 FHIR, LOINC आणि प्रयोगशाळा प्रणाली `mg/dL`, `10*3/uL`, `mm[Hg]` आणि `Cel` सारख्या एककांच्या देवाणघेवाणीसाठी वापरतात. हे एकक अभिव्यक्तींचे पार्सिंग आणि वैधता तपासणी करते, त्यांना प्रमाणित रूपात आणते, सममापता (commensurability) तपासते आणि मूल्यांचे रूपांतरण करते, ज्यात प्रमाणबाह्य मापनांवरील विशेष एकके आणि स्वैर एककांचा (arbitrary units) समावेश आहे.

- **संपूर्ण.** UCUM 2.3 चे सर्व 320 एकक अणू आणि 24 उपसर्ग, क्रेटमध्ये समाविष्ट केलेल्या अधिकृत, अपरिवर्तित `ucum-essence.xml` मधून वाचलेले.
- **नियमानुकूल.** UCUM कार्यात्मक चाचणी संचातील प्रत्येक केस उत्तीर्ण होते: 570 वैधता चाचण्या, तसेच प्रदर्शन नावे, रूपांतरणे, गुणाकार आणि भागाकार. एकमेव अपवाद म्हणजे रूपांतरण केस 3-124, जी `[mu_0]` च्या जुन्या मूल्याची अपेक्षा करते.
- **शून्य अवलंबित्व.** कोणतेही रनटाइम अवलंबित्व नाही (बेंचमार्कसाठी फक्त `criterion` हे dev-dependency आहे), कोणताही `unsafe` कोड नाही, आणि कोणत्याही इनपुटवर panic होत नाही (clippy द्वारे लागू). कमांड-लाइन साधन आणि बनावट डेटा जनरेटर हे वेगळे क्रेट आहेत, त्यामुळे ते तुमच्या बिल्डमध्ये काहीही भर घालत नाहीत.
- **अचूक.** दशांश घटक अचूकपणे एकत्रित केले जातात, त्यामुळे `1 [in_i]` बरोबर `2.54 cm` आणि `1 [ft_i]` बरोबर `12 [in_i]` असते.
- **मदतगार त्रुटी.** टाइप केलेल्या त्रुटींमध्ये बाइट स्थान असते, जसे की `missing '.' or '/' operator at position 3`.

वेबसाइट: <https://ucum-rust.github.io/mr-001/> · [भाषांतरे](../../README.md#translations)

`ucum` क्रेट ही लायब्ररी आहे, ज्यात पर्यायी `fake` आणि `cli` फीचर्स आहेत; ती `ucum-core` (मुख्य तर्क), `ucum-fake` (चाचण्यांसाठी बनावट डेटा) आणि `ucum-cli` (`ucum` आदेश) यांना गुंडाळते.

## स्थापना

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

## झटपट सुरुवात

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

केस-असंवेदनशील कोड देखील समर्थित आहेत: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` मधून `"mg/dl"` मिळते.

## कमांड लाइन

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

तसेच: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (`ucum-fake` क्रेटमधील यादृच्छिक, वैध बनावट डेटा) आणि `ucum license`. यशस्वी झाल्यावर एक्झिट कोड 0, अवैध एकक किंवा अयशस्वी रूपांतरणावर 1 आणि वापर त्रुटीवर 2 असतो.

## येथे UCUM नियमांचा अर्थ

- **विशेष एकके** (UCUM §21–§23) त्यांच्या फंक्शन्सद्वारे रूपांतरित होतात: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` आणि तिचे प्रकार, `bit_s`, `[p'diop]`, `%[slope]`, होमिओपॅथिक पोटेंसी आणि `[m/s2/Hz^(1/2)]`. उपसर्ग किंवा संख्या मोजलेल्या मूल्याला स्केल करते (`1 kCel` = 1273.15 K; `10 dB` = 1 B). बीजगणितात त्यांचा वापर, जसे की `Cel/s` किंवा `Cel2`, टाइप केलेली `Error::SpecialUnit` त्रुटी देते.
- **स्वैर एकके** (§24–§26) प्रत्येक स्वतःचे स्वतंत्र परिमाण असतात: `[iU]/L` चे `[iU]/mL` मध्ये रूपांतरण होते, परंतु `[iU]` चे कधीही `[CFU]` मध्ये रूपांतरण होत नाही.
- **सुरुवातीचा `/`** फक्त त्याच्या लगेच नंतर येणाऱ्या घटकाला उलटवतो (§7), त्यामुळे `/s.m` म्हणजे `m/s`.
- **टीपा (annotations)** जसे की `{RBC}` वाक्यरचनेसाठी तपासल्या जातात आणि अन्यथा दुर्लक्षित केल्या जातात.

प्रमाणित तपशील [`spec/`](../../spec/README.md) मध्ये आहेत.

## इतर UCUM क्रेट्सशी तुलना

| क्रेट | स्थिती (डिसेंबर 2026) | टिप्पण्या |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; `thiserror` वर अवलंबून; बिल्ड वेळी `roxmltree` ने XML वाचते |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; FHIRPath-केंद्रित; `rust_decimal`, CLI, WASM; सुमारे डझनभर अवलंबित्व |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; शून्य अवलंबित्व; अपरिवर्तित अधिकृत तक्ता समाविष्ट करते; संपूर्ण कार्यात्मक चाचणी संच उत्तीर्ण होते |

## विकास

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

प्रकल्पाच्या नियमांसाठी [`CLAUDE.md`](../../CLAUDE.md) आणि [`AGENTS.md`](../../AGENTS.md), तसेच इतिहासासाठी [`CHANGELOG.md`](../../CHANGELOG.md) पहा.

## परवाना

या रिपॉझिटरीमधील कोड तुमच्या निवडीनुसार [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) किंवा [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md) अंतर्गत परवानाकृत आहे. तपशिलांसाठी [LICENSE.md](../../LICENSE.md) पहा.

**UCUM तक्ता या परवान्यांच्या अंतर्गत येत नाही.** `ucum-core/data/ucum-essence.xml` हे UCUM Work आहे. त्याची परवाना सूचना, मूळ इंग्रजीत:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

संपूर्ण मजकूर [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md) मध्ये आहे. या परवान्यानुसार क्रेट हा तक्ता कोणत्याही बदलाशिवाय वितरीत करते.

`ucum-core/tests/data/UcumFunctionalTests.xml` मधील कार्यात्मक चाचणी संच © 2008–2009 Grahame Grieve आणि योगदानकर्त्यांच्या कॉपीराइट अंतर्गत आहे आणि [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html) अंतर्गत परवानाकृत आहे. हा केवळ चाचणी डेटा आहे आणि प्रकाशित क्रेटमध्ये समाविष्ट नाही.

हा प्रकल्प एक स्वतंत्र अंमलबजावणी आहे. याचा Regenstrief Institute, Inc. किंवा The UCUM Organization शी कोणताही संबंध नाही, तसेच त्यांच्याकडून समर्थित किंवा प्रमाणित केलेला नाही.
