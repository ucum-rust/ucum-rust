# یونٹس آف میژر UCUM برائے Rust

Rust میں پیمائش کی اکائیوں کو پارس، تصدیق، کینونیکل شکل میں تبدیل اور کنورٹ کریں، UCUM کے مکمل سرکاری جدول اور صفر انحصاریوں (dependencies) کے ساتھ۔

**ucum-rust** [یونیفائیڈ کوڈ فار یونٹس آف میژر](https://ucum.org/) (Unified Code for Units of Measure, UCUM) کو نافذ کرتا ہے، یعنی وہ کوڈ نظام جسے HL7 FHIR، LOINC اور لیبارٹری سسٹمز `mg/dL`، `10*3/uL`، `mm[Hg]` اور `Cel` جیسی اکائیوں کے تبادلے کے لیے استعمال کرتے ہیں۔ یہ اکائیوں کے اظہارات کو پارس اور ان کی تصدیق کرتا ہے، انہیں کینونیکل شکل میں لاتا ہے، ہم پیمائش پذیری (commensurability) جانچتا ہے اور قدروں کو کنورٹ کرتا ہے، جس میں غیر تناسبی پیمانوں پر مبنی خصوصی اکائیاں اور من مانی اکائیاں (arbitrary units) بھی شامل ہیں۔

- **مکمل۔** UCUM 2.3 کے تمام 320 یونٹ ایٹم اور 24 سابقے (prefixes)، جو سرکاری اور غیر ترمیم شدہ `ucum-essence.xml` سے پڑھے جاتے ہیں، اور جو crate میں شامل ہے۔
- **مطابق۔** UCUM کے فنکشنل ٹیسٹ سویٹ کے تمام کیسز پاس کرتا ہے: 570 تصدیقی کیسز، نیز ڈسپلے نام، کنورژن، ضرب اور تقسیم۔ واحد استثنا کنورژن کیس 3-124 ہے، جو `[mu_0]` کی پرانی قدر کی توقع رکھتا ہے۔
- **صفر انحصاریاں۔** نہ رن ٹائم انحصاریاں (واحد ڈیولپمنٹ انحصاری بینچ مارک کے لیے `criterion` ہے)، نہ `unsafe` کوڈ، اور کسی بھی ان پٹ پر کوئی پینک (panic) نہیں (clippy اسے لازم کرتا ہے)۔ کمانڈ لائن ٹول اور فرضی ڈیٹا جنریٹر الگ crates ہیں، اس لیے وہ آپ کے build میں کچھ بھی اضافہ نہیں کرتے۔
- **درست۔** اعشاری عوامل ٹھیک ٹھیک ملائے جاتے ہیں، اس لیے `1 [in_i]` عین `2.54 cm` ہے اور `1 [ft_i]` عین `12 [in_i]` ہے۔
- **مددگار غلطیاں۔** ٹائپ شدہ غلطیوں میں بائٹ پوزیشنز شامل ہوتی ہیں، جیسے `missing '.' or '/' operator at position 3`۔

ویب سائٹ: <https://ucum-rust.github.io/ur-001/> · [تراجم](../../README.md#translations)

`ucum` crate ہی لائبریری ہے، جس میں اختیاری فیچرز `fake` اور `cli` ہیں؛ یہ `ucum-core` (بنیادی منطق)، `ucum-fake` (ٹیسٹس کے لیے فرضی ڈیٹا) اور `ucum-cli` (`ucum` کمانڈ) کو یکجا کرتا ہے۔

## انسٹالیشن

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

## فوری آغاز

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

بڑے چھوٹے حروف سے بے نیاز کوڈز بھی تعاون یافتہ ہیں: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` کا نتیجہ `"mg/dl"` ہے۔

## کمانڈ لائن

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

مزید: `ucum commensurable A B`، `ucum search TEXT`، `ucum table [--json]`، `ucum fake [KIND]` (`ucum-fake` crate سے بے ترتیب، درست فرضی ڈیٹا) اور `ucum license`۔ کامیابی پر ایگزٹ اسٹیٹس 0، غلط اکائی یا ناکام کنورژن پر 1، اور استعمال کی غلطی پر 2 ہوتا ہے۔

## یہاں UCUM کے قواعد کا مطلب

- **خصوصی اکائیاں** (UCUM §21–§23) اپنے فنکشنز کے ذریعے کنورٹ ہوتی ہیں: `Cel`، `[degF]`، `[degRe]`، `[pH]`، `Np`، `B` اور اس کی اقسام، `bit_s`، `[p'diop]`، `%[slope]`، ہومیوپیتھک پوٹینسیاں، اور `[m/s2/Hz^(1/2)]`۔ سابقہ یا عدد ناپی گئی قدر کو اسکیل کرتا ہے (`1 kCel` = 1273.15 K؛ `10 dB` = 1 B)۔ انہیں الجبرا میں استعمال کرنا، جیسے `Cel/s` یا `Cel2`، ٹائپ شدہ `Error::SpecialUnit` ہے۔
- **من مانی اکائیاں** (§24–§26) ہر ایک اپنی الگ جہت (dimension) ہیں: `[iU]/L` کنورٹ ہو کر `[iU]/mL` بنتا ہے، لیکن `[iU]` کبھی `[CFU]` میں کنورٹ نہیں ہوتا۔
- **ابتدائی `/`** صرف اپنے فوراً بعد والے جزو کو الٹتا ہے (§7)، اس لیے `/s.m` کا مطلب `m/s` ہے۔
- **حاشیے (annotations)** جیسے `{RBC}` کی صرف نحو (syntax) جانچی جاتی ہے، ورنہ انہیں نظرانداز کیا جاتا ہے۔

معیاری تفصیلات [`spec/`](../../spec/README.md) میں ہیں۔

## دیگر UCUM crates سے موازنہ

| Crate | حیثیت (دسمبر 2026) | نوٹس |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0، 2026 | MIT؛ `thiserror` پر منحصر؛ بلڈ کے وقت `roxmltree` سے XML پڑھتا ہے |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9، 2026 | Apache-2.0؛ FHIRPath پر مرکوز؛ `rust_decimal`، CLI، WASM؛ تقریباً درجن بھر انحصاریاں |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`؛ صفر انحصاریاں؛ غیر ترمیم شدہ سرکاری جدول شامل کرتا ہے؛ مکمل فنکشنل ٹیسٹ سویٹ پاس کرتا ہے |

## ڈیولپمنٹ

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

پروجیکٹ کے قواعد کے لیے [`CLAUDE.md`](../../CLAUDE.md) اور [`AGENTS.md`](../../AGENTS.md)، اور اس کی تاریخ کے لیے [`CHANGELOG.md`](../../CHANGELOG.md) دیکھیں۔

## لائسنس

اس ریپوزٹری کا کوڈ آپ کے اختیار پر [MIT License](../../LICENSES/mit/index.md)، [Apache License 2.0](../../LICENSES/apache-2.0/index.md)، [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md)، [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) یا [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md) میں سے کسی بھی ایک کے تحت لائسنس یافتہ ہے۔ تفصیلات کے لیے [LICENSE.md](../../LICENSE.md) دیکھیں۔

**UCUM جدول ان لائسنسوں کے تحت نہیں ہے۔** `ucum-core/data/ucum-essence.xml` UCUM Work ہے۔ اس کا لائسنس نوٹس، اصل انگریزی میں:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

مکمل متن [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md) میں ہے۔ crate جدول کو بلا ترمیم فراہم کرتا ہے، جیسا کہ اس لائسنس کا تقاضا ہے۔

`ucum-core/tests/data/UcumFunctionalTests.xml` میں فنکشنل ٹیسٹ سویٹ کا کاپی رائٹ © 2008–2009 Grahame Grieve اور معاونین کے پاس ہے، اور یہ [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html) کے تحت لائسنس یافتہ ہے۔ یہ صرف ٹیسٹ ڈیٹا ہے اور شائع شدہ crate میں شامل نہیں۔

یہ پروجیکٹ ایک آزاد نفاذ ہے۔ اس کا Regenstrief Institute, Inc. یا The UCUM Organization سے کوئی الحاق نہیں، نہ ان کی طرف سے تائید یا توثیق ہے۔
