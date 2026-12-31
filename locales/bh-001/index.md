# Rust खातिर UCUM मापन इकाई

Rust में पूरा आधिकारिक UCUM तालिका आ शून्य निर्भरता के साथ मापन इकाई के पार्स, सत्यापित, कैनोनिकल रूप आ रूपांतरण करीं।

**ucum-rust** [Unified Code for Units of Measure](https://ucum.org/) (UCUM) लागू करेला, ऊ कोड प्रणाली जेकरा HL7 FHIR, LOINC आ प्रयोगशाला प्रणाली `mg/dL`, `10*3/uL`, `mm[Hg]` आ `Cel` जइसन इकाई के आदान-प्रदान खातिर उपयोग करेलीं। ई इकाई व्यंजक के पार्स आ सत्यापित करेला, कैनोनिकल रूप में बदलेला, सममापनीयता (commensurability) जाँचेला आ मान के रूपांतरित करेला, जवना में गैर-अनुपातिक पैमाना वाला विशेष इकाई आ मनमानी इकाई (arbitrary units) भी शामिल बा।

- **पूरा।** UCUM 2.3 के सगरी 320 इकाई परमाणु आ 24 उपसर्ग, क्रेट में समाहित आधिकारिक, अपरिवर्तित `ucum-essence.xml` से पढ़ल गइल।
- **अनुरूप।** UCUM कार्यात्मक परीक्षण सूट के हर केस पास करेला: 570 सत्यापन केस, आ साथ ही प्रदर्शन नाम, रूपांतरण, गुणा आ भाग। एकमात्र अपवाद रूपांतरण केस 3-124 बा, जवन `[mu_0]` के पुरान मान के उम्मीद करेला।
- **शून्य निर्भरता।** कोनो रनटाइम निर्भरता नइखे (बेंचमार्क खातिर खाली `criterion` dev-dependency बा), कोनो `unsafe` कोड नइखे आ कवनो इनपुट पर panic नइखे (clippy से लागू)। कमांड-लाइन टूल आ नकली डेटा जनरेटर अलग-अलग क्रेट हवें, एहसे ई रउआ बिल्ड में कुछ ना जोड़ेलें।
- **सटीक।** दशमलव गुणक ठीक-ठीक मिलेला, एह से `1 [in_i]` ठीक `2.54 cm` आ `1 [ft_i]` ठीक `12 [in_i]` बा।
- **मददगार त्रुटि।** टाइप कइल त्रुटि में बाइट स्थिति रहेला, जइसे `missing '.' or '/' operator at position 3`।

वेबसाइट: <https://ucum-rust.github.io/bh-001/> · [अनुवाद](../../README.md#translations)

`ucum` क्रेट लाइब्रेरी ह, जवना में वैकल्पिक `fake` आ `cli` फीचर बा; ई `ucum-core` (तर्क), `ucum-fake` (टेस्ट खातिर नकली डेटा) आ `ucum-cli` (`ucum` कमांड) के लपेटेला।

## इंस्टालेशन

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

## त्वरित शुरुआत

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

केस-इनसेंसिटिव कोड भी समर्थित बा: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` से `"mg/dl"` मिलेला।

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

साथ ही: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (`ucum-fake` क्रेट से बेतरतीब आ वैध नकली डेटा), आ `ucum license`। सफलता पर निकास स्थिति 0, अमान्य इकाई भा विफल रूपांतरण पर 1, आ उपयोग त्रुटि पर 2 रहेला।

## एहिजा UCUM नियम के मतलब

- **विशेष इकाई** (UCUM §21–§23) आपन फ़ंक्शन के माध्यम से रूपांतरित होला: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` आ एकर रूप, `bit_s`, `[p'diop]`, `%[slope]`, होम्योपैथिक पोटेंसी, आ `[m/s2/Hz^(1/2)]`। उपसर्ग भा संख्या मापल मान के स्केल करेला (`1 kCel` = 1273.15 K; `10 dB` = 1 B)। बीजगणित में एकर उपयोग, जइसे `Cel/s` भा `Cel2`, टाइप कइल `Error::SpecialUnit` देला।
- **मनमानी इकाई** (§24–§26) में से हर एक आपन अलग आयाम ह: `[iU]/L` के `[iU]/mL` में बदलल जा सकेला, बाकिर `[iU]` कबो `[CFU]` में ना बदले।
- **शुरुआती `/`** खाली तुरंत बाद आवे वाला घटक के उलटेला (§7), एह से `/s.m` के मतलब `m/s` होला।
- **एनोटेशन** जइसे `{RBC}` के सिंटैक्स जाँचल जाला आ बाकी अनदेखा कर दिहल जाला।

मानक विवरण [`spec/`](../../spec/README.md) में बा।

## दोसर UCUM क्रेट से तुलना

| क्रेट | स्थिति (दिसंबर 2026) | टिप्पणी |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; `thiserror` पर निर्भर; बिल्ड के समय `roxmltree` से XML पढ़ेला |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; FHIRPath-आधारित; `rust_decimal`, CLI, WASM; लगभग एक दर्जन निर्भरता |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; शून्य निर्भरता; अपरिवर्तित आधिकारिक तालिका समाहित करेला; पूरा कार्यात्मक परीक्षण सूट पास करेला |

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

परियोजना के नियम खातिर [`CLAUDE.md`](../../CLAUDE.md) आ [`AGENTS.md`](../../AGENTS.md), आ इतिहास खातिर [`CHANGELOG.md`](../../CHANGELOG.md) देखीं।

## लाइसेंस

एह रिपॉजिटरी के कोड रउआ पसंद अनुसार [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) भा [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md) के तहत लाइसेंस प्राप्त बा। विवरण खातिर [LICENSE.md](../../LICENSE.md) देखीं।

**UCUM तालिका एह लाइसेंस के अंतर्गत नइखे।** `ucum-core/data/ucum-essence.xml` UCUM Work ह। एकर लाइसेंस सूचना, मूल अंग्रेजी में:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

पूरा पाठ [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md) में बा। ई क्रेट तालिका के बिना बदलाव के भेजेला, जइसे एह लाइसेंस में माँग बा।

`ucum-core/tests/data/UcumFunctionalTests.xml` में कार्यात्मक परीक्षण सूट पर कॉपीराइट © 2008–2009 Grahame Grieve आ योगदानकर्ता के बा, आ [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html) के तहत लाइसेंस प्राप्त बा। ई खाली परीक्षण डेटा ह आ प्रकाशित क्रेट में शामिल नइखे।

ई परियोजना एगो स्वतंत्र कार्यान्वयन ह। ई Regenstrief Institute, Inc. भा The UCUM Organization से संबद्ध, समर्थित भा प्रमाणित नइखे।
