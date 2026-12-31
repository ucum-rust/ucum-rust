# Rust के लिए UCUM माप इकाइयाँ

Rust में माप की इकाइयों को पार्स करें, सत्यापित करें, मानक रूप में बदलें और रूपांतरित करें — पूरी आधिकारिक UCUM तालिका के साथ और बिना किसी निर्भरता के।

**ucum-rust** [माप की इकाइयों के लिए एकीकृत कोड](https://ucum.org/) (Unified Code for Units of Measure, UCUM) को लागू करता है। यह वह कोड प्रणाली है जिसका उपयोग HL7 FHIR, LOINC और प्रयोगशाला प्रणालियाँ `mg/dL`, `10*3/uL`, `mm[Hg]` और `Cel` जैसी इकाइयों के आदान-प्रदान के लिए करती हैं। यह इकाई व्यंजकों को पार्स और सत्यापित करता है, उन्हें मानक रूप में बदलता है, सममेयता जाँचता है और मानों को रूपांतरित करता है, जिनमें गैर-अनुपाती पैमानों वाली विशेष इकाइयाँ और स्वेच्छ इकाइयाँ भी शामिल हैं।

- **पूर्ण।** UCUM 2.3 के सभी 320 इकाई परमाणु और 24 उपसर्ग, जो crate में शामिल आधिकारिक और अपरिवर्तित `ucum-essence.xml` से पढ़े जाते हैं।
- **मानक के अनुरूप।** UCUM कार्यात्मक परीक्षण सूट का हर मामला पास करता है: 570 सत्यापन मामले, साथ ही प्रदर्शन नाम, रूपांतरण, गुणा और भाग। एकमात्र अपवाद रूपांतरण मामला 3-124 है, जो `[mu_0]` के पुराने मान की अपेक्षा करता है।
- **शून्य निर्भरताएँ।** कोई रनटाइम निर्भरता नहीं (एकमात्र विकास निर्भरता बेंचमार्क के लिए `criterion` है), कोई `unsafe` कोड नहीं, और किसी भी इनपुट पर panic नहीं (clippy द्वारा लागू)। कमांड-लाइन टूल और नकली डेटा जनरेटर अलग crate हैं, इसलिए वे आपके बिल्ड में कुछ भी नहीं जोड़ते।
- **सटीक।** दशमलव गुणक बिल्कुल सटीक रूप से जोड़े जाते हैं, इसलिए `1 [in_i]` ठीक `2.54 cm` है और `1 [ft_i]` ठीक `12 [in_i]` है।
- **उपयोगी त्रुटियाँ।** टाइप की गई त्रुटियों में बाइट स्थिति होती है, जैसे `missing '.' or '/' operator at position 3`।

वेबसाइट: <https://ucum-rust.github.io/hi-001/> · [अनुवाद](../../README.md#translations)

`ucum` crate ही लाइब्रेरी है, जिसमें वैकल्पिक `fake` और `cli` फ़ीचर हैं; यह `ucum-core` (मुख्य तर्क), `ucum-fake` (परीक्षणों के लिए नकली डेटा) और `ucum-cli` (`ucum` कमांड) को समेटता है।

## इंस्टॉल करें

```sh
cargo add ucum            # लाइब्रेरी
cargo install ucum-cli         # ucum कमांड-लाइन टूल
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)
cargo add --dev ucum-fake    # परीक्षणों के लिए यादृच्छिक, वैध नकली UCUM डेटा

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

// सत्यापन।
assert!(ucum.validate("mg/dL").is_ok());
assert!(ucum.validate("mg/12h").is_err());   // ऑपरेटर आवश्यक है: mg/(12.h)
assert!(ucum.validate("k[in_i]").is_err());  // गैर-मीट्रिक इकाई पर उपसर्ग

// रूपांतरण, विशेष इकाइयों सहित।
assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
assert!((ucum.convert(37.0, "Cel", "[degF]")? - 98.6).abs() < 1e-9);
assert!((ucum.convert(7.0, "[pH]", "mol/L")? - 1e-7).abs() < 1e-20);

// मानक रूप और सममेयता।
let joule = ucum.canonical("J")?;
assert_eq!((joule.magnitude(), joule.unit()), (1000.0, "g.m2.s-2".to_string()));
assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
assert!(!ucum.is_commensurable("[iU]", "[CFU]")?);

// राशियाँ।
let speed = ucum.parse_quantity("36 km/h")?;
assert_eq!(ucum.convert_quantity(&speed, "m/s")?, Quantity::new(10.0, "m/s"));

// पढ़ने योग्य नाम।
assert_eq!(ucum.display_name("m3.kg-1.s-2")?, "(meter ^ 3) * (kilogram ^ -1) * (second ^ -2)");
```

केस-असंवेदनशील कोड भी समर्थित हैं: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` का परिणाम `"mg/dl"` है।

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

इसके अलावा: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (`ucum-fake` crate से यादृच्छिक, वैध नकली डेटा) और `ucum license`। सफलता पर निकास स्थिति 0 होती है, अमान्य इकाई या विफल रूपांतरण पर 1, और उपयोग की त्रुटि पर 2।

## यहाँ UCUM नियमों का अर्थ

- **विशेष इकाइयाँ** (UCUM §21–§23) अपने फलनों के माध्यम से रूपांतरित होती हैं: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` और उसके रूप, `bit_s`, `[p'diop]`, `%[slope]`, होम्योपैथिक पोटेंसी इकाइयाँ, और `[m/s2/Hz^(1/2)]`। उपसर्ग या संख्या मापे गए मान को स्केल करती है (`1 kCel` = 1273.15 K; `10 dB` = 1 B)। इन्हें बीजगणित में उपयोग करना, जैसे `Cel/s` या `Cel2` में, एक टाइप की गई `Error::SpecialUnit` त्रुटि है।
- **स्वेच्छ इकाइयाँ** (§24–§26) प्रत्येक अपना अलग आयाम होती हैं: `[iU]/L` को `[iU]/mL` में रूपांतरित किया जा सकता है, लेकिन `[iU]` को कभी `[CFU]` में नहीं।
- **शुरुआती `/`** केवल अपने ठीक बाद वाले घटक को उलटता है (§7), इसलिए `/s.m` का अर्थ `m/s` है।
- **टिप्पणियाँ (annotations)** जैसे `{RBC}` की केवल वाक्य-रचना जाँची जाती है, अन्यथा उन्हें अनदेखा किया जाता है।

मानक विवरण [`spec/`](../../spec/README.md) में हैं (अंग्रेज़ी में)।

## अन्य UCUM crates से तुलना

| Crate | स्थिति (दिसंबर 2026) | टिप्पणियाँ |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; `thiserror` पर निर्भर; बिल्ड के समय `roxmltree` से XML पढ़ता है |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; FHIRPath-केंद्रित; `rust_decimal`, CLI, WASM; लगभग एक दर्जन निर्भरताएँ |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; शून्य निर्भरताएँ; अपरिवर्तित आधिकारिक तालिका शामिल; पूरा कार्यात्मक परीक्षण सूट पास करता है |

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

परियोजना के नियमों के लिए [`CLAUDE.md`](../../CLAUDE.md) और [`AGENTS.md`](../../AGENTS.md) देखें, और इतिहास के लिए [`CHANGELOG.md`](../../CHANGELOG.md)।

## लाइसेंस

इस रिपॉज़िटरी का कोड आपकी पसंद के अनुसार इनमें से किसी एक लाइसेंस के अंतर्गत लाइसेंस प्राप्त है: [MIT लाइसेंस](../../LICENSES/mit/index.md), [Apache लाइसेंस 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-क्लॉज़ लाइसेंस](../../LICENSES/bsd-3-clause/index.md), [GNU जनरल पब्लिक लाइसेंस v2.0](../../LICENSES/gpl-2.0-only/index.md) या [GNU जनरल पब्लिक लाइसेंस v3.0](../../LICENSES/gpl-3.0-only/index.md)। विवरण के लिए [LICENSE.md](../../LICENSE.md) देखें।

**UCUM तालिका इन लाइसेंसों के अंतर्गत नहीं है।** `ucum-core/data/ucum-essence.xml` UCUM कृति (UCUM Work) है। इसकी लाइसेंस सूचना, मूल अंग्रेज़ी में:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

पूरा पाठ [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md) में है। उस लाइसेंस की आवश्यकता के अनुसार crate इस तालिका को बिना बदलाव के शामिल करता है।

`ucum-core/tests/data/UcumFunctionalTests.xml` में कार्यात्मक परीक्षण सूट का कॉपीराइट © 2008–2009 Grahame Grieve और योगदानकर्ताओं के पास है, और यह [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html) के अंतर्गत लाइसेंस प्राप्त है। यह केवल परीक्षण डेटा है और प्रकाशित crate में शामिल नहीं है।

यह परियोजना एक स्वतंत्र कार्यान्वयन है। यह Regenstrief Institute, Inc. या The UCUM Organization से संबद्ध नहीं है, और न ही उनके द्वारा समर्थित या प्रमाणित है।
