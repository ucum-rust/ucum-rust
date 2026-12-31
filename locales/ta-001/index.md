# Rust-க்கான UCUM அளவீட்டு அலகுகள்

முழு அதிகாரப்பூர்வ UCUM அட்டவணையுடன், எந்த சார்புகளும் இன்றி Rust-இல் அளவீட்டு அலகுகளைப் பாகுபடுத்தி, சரிபார்த்து, நியம வடிவத்திற்கு மாற்றி, அலகு மாற்றம் செய்யுங்கள்.

**ucum-rust** [Unified Code for Units of Measure](https://ucum.org/) (UCUM)-ஐ செயல்படுத்துகிறது — இது `mg/dL`, `10*3/uL`, `mm[Hg]` மற்றும் `Cel` போன்ற அலகுகளைப் பரிமாற HL7 FHIR, LOINC மற்றும் ஆய்வக அமைப்புகள் பயன்படுத்தும் குறியீட்டு முறையாகும். இது அலகு வெளிப்பாடுகளைப் பாகுபடுத்தி சரிபார்க்கிறது, நியம வடிவிற்குச் சுருக்குகிறது, அளவு ஒப்பீட்டுத் தகுதியை (commensurability) சோதிக்கிறது, மேலும் விகிதமற்ற அளவுகோல்களில் உள்ள சிறப்பு அலகுகள் மற்றும் தன்னிச்சையான அலகுகள் உட்பட மதிப்புகளை மாற்றுகிறது.

- **முழுமையானது.** UCUM 2.3-இன் 320 அலகு அணுக்கள் மற்றும் 24 முன்னொட்டுகள் அனைத்தும், crate-இல் பதிக்கப்பட்ட அதிகாரப்பூர்வ, மாற்றப்படாத `ucum-essence.xml` கோப்பிலிருந்து படிக்கப்படுகின்றன.
- **தரநிலைக்கு இணக்கமானது.** UCUM செயல்பாட்டுச் சோதனைத் தொகுப்பின் அனைத்து நிகழ்வுகளிலும் தேர்ச்சி பெறுகிறது: 570 சரிபார்ப்பு நிகழ்வுகள், மேலும் காட்சிப் பெயர்கள், மாற்றங்கள், பெருக்கல் மற்றும் வகுத்தல். ஒரே விதிவிலக்கு மாற்ற நிகழ்வு 3-124; அது `[mu_0]`-இன் பழைய மதிப்பை எதிர்பார்க்கிறது.
- **பூஜ்ஜிய சார்புகள்.** இயக்கநேரச் சார்புகள் எதுவும் இல்லை (செயல்திறன் சோதனைகளுக்கான `criterion` மட்டுமே dev-dependency), `unsafe` குறியீடு இல்லை, எந்த உள்ளீட்டிலும் panic ஏற்படாது (clippy மூலம் உறுதிப்படுத்தப்பட்டது). கட்டளை வரிக் கருவியும் போலித் தரவு உருவாக்கியும் தனித்தனி crate-கள், எனவே அவை உங்கள் build-இல் எதையும் சேர்ப்பதில்லை.
- **துல்லியமானது.** தசமக் காரணிகள் துல்லியமாக இணைக்கப்படுகின்றன, எனவே `1 [in_i]` என்பது துல்லியமாக `2.54 cm` மற்றும் `1 [ft_i]` என்பது துல்லியமாக `12 [in_i]` ஆகும்.
- **உதவிகரமான பிழைகள்.** வகைப்படுத்தப்பட்ட பிழைகள் பைட் நிலைகளைக் குறிப்பிடுகின்றன, எடுத்துக்காட்டாக `missing '.' or '/' operator at position 3`.

வலைத்தளம்: <https://ucum-rust.github.io/ta-001/> · [மொழிபெயர்ப்புகள்](../../README.md#translations)

`ucum` crate தான் நூலகம்; அதில் `fake`, `cli` என்ற விருப்ப அம்சங்கள் உள்ளன. அது `ucum-core` (அடிப்படைத் தர்க்கம்), `ucum-fake` (சோதனைகளுக்கான போலித் தரவு), `ucum-cli` (`ucum` கட்டளை) ஆகியவற்றை உள்ளடக்குகிறது.

## நிறுவல்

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

## விரைவுத் தொடக்கம்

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

எழுத்து வடிவ உணர்திறனற்ற குறியீடுகளும் ஆதரிக்கப்படுகின்றன: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` என்பது `"mg/dl"`-ஐத் தரும்.

## கட்டளை வரி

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

மேலும்: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (`ucum-fake` crate-இலிருந்து சீரற்ற, செல்லுபடியாகும் போலித் தரவு) மற்றும் `ucum license`. வெற்றியில் வெளியேறு நிலை 0, தவறான அலகு அல்லது தோல்வியுற்ற மாற்றத்தில் 1, பயன்பாட்டுப் பிழையில் 2 ஆகும்.

## இங்கே UCUM விதிகளின் பொருள்

- **சிறப்பு அலகுகள்** (UCUM §21–§23) தங்களின் சார்புகள் வழியாக மாற்றப்படுகின்றன: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` மற்றும் அதன் வகைகள், `bit_s`, `[p'diop]`, `%[slope]`, ஹோமியோபதி பொட்டன்சிகள், மற்றும் `[m/s2/Hz^(1/2)]`. ஒரு முன்னொட்டு அல்லது எண் அளவிடப்பட்ட மதிப்பை அளவிடுகிறது (`1 kCel` = 1273.15 K; `10 dB` = 1 B). `Cel/s` அல்லது `Cel2` போன்று இயற்கணிதத்தில் பயன்படுத்தினால் வகைப்படுத்தப்பட்ட `Error::SpecialUnit` பிழை வரும்.
- **தன்னிச்சையான அலகுகள்** (§24–§26) ஒவ்வொன்றும் தனித்தனி பரிமாணமாகும்: `[iU]/L` என்பது `[iU]/mL`-ஆக மாறும், ஆனால் `[iU]` ஒருபோதும் `[CFU]`-ஆக மாறாது.
- **தொடக்க `/`** அதன் உடனடி அடுத்த உறுப்பை மட்டுமே தலைகீழாக்குகிறது (§7), எனவே `/s.m` என்பது `m/s` ஆகும்.
- **`{RBC}` போன்ற குறிப்புகள் (annotations)** தொடரியல் சரிபார்க்கப்பட்டு பின்னர் புறக்கணிக்கப்படுகின்றன.

நியம விவரங்கள் [`spec/`](../../spec/README.md)-இல் உள்ளன.

## பிற UCUM crates-உடன் ஒப்பீடு

| Crate | நிலை (டிச. 2026) | குறிப்புகள் |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; `thiserror`-ஐச் சார்ந்தது; தொகுப்பு நேரத்தில் `roxmltree` கொண்டு XML-ஐப் படிக்கிறது |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; FHIRPath நோக்குடையது; `rust_decimal`, CLI, WASM; சுமார் ஒரு டஜன் சார்புகள் |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; பூஜ்ஜிய சார்புகள்; மாற்றப்படாத அதிகாரப்பூர்வ அட்டவணையைக் கொண்டுள்ளது; முழு செயல்பாட்டுச் சோதனைத் தொகுப்பிலும் தேர்ச்சி பெறுகிறது |

## மேம்பாடு

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

திட்ட விதிகளுக்கு [`CLAUDE.md`](../../CLAUDE.md) மற்றும் [`AGENTS.md`](../../AGENTS.md)-ஐயும், வரலாற்றிற்கு [`CHANGELOG.md`](../../CHANGELOG.md)-ஐயும் பார்க்கவும்.

## உரிமம்

இந்தக் களஞ்சியத்தில் உள்ள குறியீடு உங்கள் விருப்பப்படி [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) அல்லது [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md) ஆகியவற்றில் ஒன்றின் கீழ் உரிமம் பெற்றுள்ளது. விவரங்களுக்கு [LICENSE.md](../../LICENSE.md) பார்க்கவும்.

**UCUM அட்டவணை அந்த உரிமங்களின் கீழ் வராது.** `ucum-core/data/ucum-essence.xml` என்பது UCUM Work ஆகும். அதன் உரிம அறிவிப்பு, மூல ஆங்கிலத்தில்:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

முழு உரை [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md)-இல் உள்ளது. அந்த உரிமம் கோருவது போல், crate அட்டவணையை மாற்றமின்றி வழங்குகிறது.

`ucum-core/tests/data/UcumFunctionalTests.xml`-இல் உள்ள செயல்பாட்டுச் சோதனைத் தொகுப்பு © 2008–2009 Grahame Grieve மற்றும் பங்களிப்பாளர்களின் பதிப்புரிமைக்கு உட்பட்டது, [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html) கீழ் உரிமம் பெற்றுள்ளது. இது சோதனைத் தரவு மட்டுமே, வெளியிடப்பட்ட crate-இல் சேர்க்கப்படவில்லை.

இந்தத் திட்டம் ஒரு சுயாதீன செயல்படுத்தலாகும். இது Regenstrief Institute, Inc. அல்லது The UCUM Organization உடன் தொடர்புடையதோ, அங்கீகரிக்கப்பட்டதோ அல்லது சான்றளிக்கப்பட்டதோ அல்ல.
