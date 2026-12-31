# وحدات القياس UCUM للغة Rust

حلّل وحدات القياس وتحقّق من صحتها واختزلها إلى صيغتها القانونية وحوّلها في Rust، مع جدول UCUM الرسمي الكامل ومن دون أي اعتماديات.

تُنفّذ **ucum-rust** [الرمز الموحّد لوحدات القياس](https://ucum.org/) (Unified Code for Units of Measure، UCUM)، وهو نظام الرموز الذي تستخدمه HL7 FHIR وLOINC وأنظمة المختبرات لتبادل وحدات مثل `mg/dL` و`10*3/uL` و`mm[Hg]` و`Cel`. وهي تحلّل تعابير الوحدات وتتحقّق من صحتها، وتختزلها إلى صيغتها القانونية، وتختبر قابلية المقارنة بينها، وتحوّل القيم، بما في ذلك الوحدات الخاصة ذات المقاييس غير النسبية والوحدات الاعتباطية.

- **كاملة.** جميع ذرات الوحدات البالغ عددها 320 والبادئات الـ24 في UCUM 2.3، مقروءة من الملف الرسمي `ucum-essence.xml` غير المعدَّل والمضمَّن في الحزمة.
- **مطابقة للمعيار.** تجتاز كل حالة في مجموعة اختبارات UCUM الوظيفية: 570 حالة تحقّق، إضافة إلى أسماء العرض والتحويل والضرب والقسمة. الاستثناء الوحيد هو حالة التحويل 3-124، التي تتوقع قيمة قديمة للثابت `[mu_0]`.
- **بلا اعتماديات.** لا اعتماديات تشغيل (اعتمادية التطوير الوحيدة هي `criterion` لقياس الأداء)، ولا شيفرة `unsafe`، ولا انهيار (panic) مع أي مُدخَل (يفرض ذلك clippy). أداة سطر الأوامر ومولّد البيانات المزيّفة حزمتان منفصلتان، لذا لا يضيفان شيئًا إلى عملية البناء لديك.
- **دقيقة.** تُجمع العوامل العشرية بدقة تامة، فتساوي `1 [in_i]` تمامًا `2.54 cm`، وتساوي `1 [ft_i]` تمامًا `12 [in_i]`.
- **أخطاء مفيدة.** تحمل الأخطاء محدَّدة النوع مواضع البايت، مثل `missing '.' or '/' operator at position 3`.

الموقع: <https://ucum-rust.github.io/ar-001/> · [الترجمات](../../README.md#translations)

الحزمة `ucum` هي المكتبة، مع ميزتين اختياريتين هما `fake` و`cli`؛ وهي تغلّف `ucum-core` (المنطق) و`ucum-fake` (بيانات مزيّفة للاختبارات) و`ucum-cli` (الأمر `ucum`).

## التثبيت

```sh
cargo add ucum            # المكتبة
cargo install ucum-cli         # أداة سطر الأوامر ucum
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)
cargo add --dev ucum-fake    # بيانات UCUM مزيّفة عشوائية وصالحة للاختبارات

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

## البدء السريع

```rust
use ucum::{ucum, Quantity};

let ucum = ucum()?;

// التحقّق.
assert!(ucum.validate("mg/dL").is_ok());
assert!(ucum.validate("mg/12h").is_err());   // يلزم عامل: mg/(12.h)
assert!(ucum.validate("k[in_i]").is_err());  // بادئة على وحدة غير مترية

// التحويل، بما في ذلك الوحدات الخاصة.
assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
assert!((ucum.convert(37.0, "Cel", "[degF]")? - 98.6).abs() < 1e-9);
assert!((ucum.convert(7.0, "[pH]", "mol/L")? - 1e-7).abs() < 1e-20);

// الصيغة القانونية وقابلية المقارنة.
let joule = ucum.canonical("J")?;
assert_eq!((joule.magnitude(), joule.unit()), (1000.0, "g.m2.s-2".to_string()));
assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
assert!(!ucum.is_commensurable("[iU]", "[CFU]")?);

// الكميات.
let speed = ucum.parse_quantity("36 km/h")?;
assert_eq!(ucum.convert_quantity(&speed, "m/s")?, Quantity::new(10.0, "m/s"));

// أسماء مقروءة.
assert_eq!(ucum.display_name("m3.kg-1.s-2")?, "(meter ^ 3) * (kilogram ^ -1) * (second ^ -2)");
```

الرموز غير الحساسة لحالة الأحرف مدعومة أيضًا: تُعيد `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` القيمة `"mg/dl"`.

## سطر الأوامر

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

وأيضًا: `ucum commensurable A B` و`ucum search TEXT` و`ucum table [--json]` و`ucum fake [KIND]` (بيانات مزيّفة عشوائية وصالحة من الحزمة `ucum-fake`) و`ucum license`. حالة الخروج 0 عند النجاح، و1 عند وحدة غير صالحة أو تحويل فاشل، و2 عند خطأ في الاستخدام.

## معنى قواعد UCUM هنا

- **الوحدات الخاصة** (UCUM §21–§23) تُحوَّل عبر دوالها: `Cel`، `[degF]`، `[degRe]`، `[pH]`، `Np`، و`B` ومتغيّراتها، و`bit_s`، و`[p'diop]`، و`%[slope]`، ووحدات الفاعلية المثلية، و`[m/s2/Hz^(1/2)]`. تُغيّر البادئة أو العدد مقياس القيمة المقيسة (`1 kCel` = 1273.15 K؛ `10 dB` = 1 B). واستخدام إحداها في العمليات الجبرية، كما في `Cel/s` أو `Cel2`، خطأ محدَّد النوع `Error::SpecialUnit`.
- **الوحدات الاعتباطية** (§24–§26) لكلٍّ منها بُعدها الخاص: تتحوّل `[iU]/L` إلى `[iU]/mL`، لكن `[iU]` لا تتحوّل أبدًا إلى `[CFU]`.
- **الشرطة المائلة `/` في البداية** تعكس المكوّن الذي يليها مباشرة فقط (§7)، لذا فإن `/s.m` تعني `m/s`.
- **التعليقات التوضيحية** مثل `{RBC}` يُتحقّق من صياغتها فقط، وتُتجاهَل فيما عدا ذلك.

التفاصيل المعيارية في [`spec/`](../../spec/README.md) (بالإنجليزية).

## مقارنة مع حزم UCUM الأخرى

| الحزمة | الحالة (ديسمبر 2026) | ملاحظات |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0، 2026 | MIT؛ تعتمد على `thiserror`؛ تقرأ XML باستخدام `roxmltree` وقت البناء |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9، 2026 | Apache-2.0؛ موجّهة إلى FHIRPath؛ `rust_decimal` وسطر أوامر وWASM؛ نحو اثنتي عشرة اعتمادية |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`؛ بلا اعتماديات؛ تضمّن الجدول الرسمي دون تعديل؛ تجتاز مجموعة الاختبارات الوظيفية كاملة |

## التطوير

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

راجع [`CLAUDE.md`](../../CLAUDE.md) و[`AGENTS.md`](../../AGENTS.md) لقواعد المشروع، و[`CHANGELOG.md`](../../CHANGELOG.md) لسجلّ التغييرات.

## الترخيص

الشيفرة في هذا المستودع مرخّصة بموجب أيٍّ من الرخص التالية، حسب اختيارك: [رخصة MIT](../../LICENSES/mit/index.md)، أو [رخصة Apache 2.0](../../LICENSES/apache-2.0/index.md)، أو [رخصة BSD ذات البنود الثلاثة](../../LICENSES/bsd-3-clause/index.md)، أو [رخصة GNU العمومية v2.0](../../LICENSES/gpl-2.0-only/index.md)، أو [رخصة GNU العمومية v3.0](../../LICENSES/gpl-3.0-only/index.md). راجع [LICENSE.md](../../LICENSE.md) للتفاصيل.

**جدول UCUM لا يخضع لهاتين الرخصتين.** الملف `ucum-core/data/ucum-essence.xml` هو عمل UCUM ‏(UCUM Work). وهذا إشعار ترخيصه بلغته الإنجليزية الأصلية:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

النص الكامل في [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). وتتضمّن الحزمة الجدول دون تعديل، كما تشترط تلك الرخصة.

مجموعة الاختبارات الوظيفية في `ucum-core/tests/data/UcumFunctionalTests.xml` حقوقها محفوظة © 2008–2009 لـ Grahame Grieve والمساهمين، ومرخّصة بموجب [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). وهي بيانات اختبار فقط، وليست مضمَّنة في الحزمة المنشورة.

هذا المشروع تنفيذ مستقل، وهو غير تابع لـ Regenstrief Institute, Inc. أو The UCUM Organization، وغير معتمد أو مصدَّق منهما.
