# واحدهای اندازه‌گیری UCUM برای Rust

عبارات واحدهای اندازه‌گیری را در Rust تجزیه، اعتبارسنجی، به شکل استاندارد (کانونیکال) تبدیل و به یکدیگر تبدیل کنید، با جدول رسمی کامل UCUM و بدون هیچ وابستگی.

**ucum-rust** استاندارد [Unified Code for Units of Measure](https://ucum.org/) (UCUM) را پیاده‌سازی می‌کند؛ نظام کدگذاری‌ای که HL7 FHIR، LOINC و سامانه‌های آزمایشگاهی برای تبادل واحدهایی مانند `mg/dL`، `10*3/uL`، `mm[Hg]` و `Cel` به کار می‌برند. این کتابخانه عبارات واحدها را تجزیه و اعتبارسنجی می‌کند، به شکل استاندارد درمی‌آورد، هم‌اندازه‌بودن (commensurability) را بررسی می‌کند و مقادیر را تبدیل می‌کند، از جمله واحدهای ویژه روی مقیاس‌های غیرنسبی و واحدهای اختیاری.

- **کامل.** هر 320 اتم واحد و 24 پیشوند در UCUM 2.3، خوانده‌شده از فایل رسمی و دست‌نخوردهٔ `ucum-essence.xml` که در crate گنجانده شده است.
- **مطابق استاندارد.** تمام موارد مجموعه آزمون عملکردی UCUM را با موفقیت می‌گذراند: 570 مورد اعتبارسنجی، به همراه نام‌های نمایشی، تبدیل‌ها، ضرب و تقسیم. تنها استثنا مورد تبدیل 3-124 است که مقدار قدیمی `[mu_0]` را انتظار دارد.
- **صفر وابستگی.** بدون وابستگی زمان اجرا (تنها dev-dependency برای بنچمارک‌ها `criterion` است)، بدون کد `unsafe` و بدون panic روی هیچ ورودی (تضمین‌شده با clippy). ابزار خط فرمان و مولد داده‌های ساختگی در crateهای جداگانه‌اند، بنابراین چیزی به build شما اضافه نمی‌کنند.
- **دقیق.** ضرایب اعشاری به‌طور دقیق ترکیب می‌شوند، بنابراین `1 [in_i]` دقیقاً برابر `2.54 cm` و `1 [ft_i]` دقیقاً برابر `12 [in_i]` است.
- **خطاهای راهنما.** خطاهای تایپ‌شده دارای موقعیت بایت هستند، مانند `missing '.' or '/' operator at position 3`.

وب‌سایت: <https://ucum-rust.github.io/fa-001/> · [ترجمه‌ها](../../README.md#translations)

crate `ucum` همان کتابخانه است، با قابلیت‌های اختیاری `fake` و `cli`؛ این crate سه بخش `ucum-core` (منطق)، `ucum-fake` (داده‌های ساختگی برای آزمون) و `ucum-cli` (فرمان `ucum`) را در بر می‌گیرد.

## نصب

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

## شروع سریع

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

کدهای غیرحساس به حروف بزرگ و کوچک نیز پشتیبانی می‌شوند: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` مقدار `"mg/dl"` را می‌دهد.

## خط فرمان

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

همچنین: `ucum commensurable A B`، `ucum search TEXT`، `ucum table [--json]`، `ucum fake [KIND]` (داده‌های ساختگیِ تصادفی و معتبر از crate `ucum-fake`) و `ucum license`. کد خروج در موفقیت 0، در واحد نامعتبر یا تبدیل ناموفق 1، و در خطای کاربرد 2 است.

## معنای قوانین UCUM در اینجا

- **واحدهای ویژه** (UCUM §21–§23) از طریق توابع خود تبدیل می‌شوند: `Cel`، `[degF]`، `[degRe]`، `[pH]`، `Np`، `B` و گونه‌های آن، `bit_s`، `[p'diop]`، `%[slope]`، توان‌های همئوپاتی و `[m/s2/Hz^(1/2)]`. یک پیشوند یا عدد مقدار اندازه‌گیری‌شده را مقیاس‌بندی می‌کند (`1 kCel` = 1273.15 K؛ `10 dB` = 1 B). استفاده از آن‌ها در جبر، مانند `Cel/s` یا `Cel2`، خطای تایپ‌شدهٔ `Error::SpecialUnit` را برمی‌گرداند.
- **واحدهای اختیاری** (§24–§26) هر یک بُعد مستقل خود را دارند: `[iU]/L` به `[iU]/mL` تبدیل می‌شود، اما `[iU]` هرگز به `[CFU]` تبدیل نمی‌شود.
- **اسلش ابتدایی `/`** تنها جزء بلافاصله پس از خود را معکوس می‌کند (§7)، پس `/s.m` برابر با `m/s` است.
- **توضیحات (annotations)** مانند `{RBC}` از نظر نحو بررسی شده و در غیر این صورت نادیده گرفته می‌شوند.

جزئیات استاندارد در [`spec/`](../../spec/README.md) قرار دارد.

## مقایسه با سایر crateهای UCUM

| Crate | وضعیت (دسامبر 2026) | نکات |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0، 2026 | MIT؛ وابسته به `thiserror`؛ هنگام ساخت با `roxmltree` فایل XML را می‌خواند |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9، 2026 | Apache-2.0؛ متمرکز بر FHIRPath؛ `rust_decimal`، CLI، WASM؛ حدود دوازده وابستگی |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`؛ صفر وابستگی؛ جدول رسمی دست‌نخورده را شامل می‌شود؛ تمام مجموعه آزمون عملکردی را می‌گذراند |

## توسعه

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

برای قوانین پروژه [`CLAUDE.md`](../../CLAUDE.md) و [`AGENTS.md`](../../AGENTS.md) و برای تاریخچه [`CHANGELOG.md`](../../CHANGELOG.md) را ببینید.

## مجوز

کد این مخزن به انتخاب شما تحت یکی از مجوزهای [MIT License](../../LICENSES/mit/index.md)، [Apache License 2.0](../../LICENSES/apache-2.0/index.md)، [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md)، [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) یا [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md) ارائه می‌شود. برای جزئیات [LICENSE.md](../../LICENSE.md) را ببینید.

**جدول UCUM مشمول این مجوزها نیست.** فایل `ucum-core/data/ucum-essence.xml` همان UCUM Work است. متن مجوز آن به زبان اصلی انگلیسی:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

متن کامل در [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md) آمده است. این crate جدول را بدون تغییر توزیع می‌کند، همان‌طور که این مجوز لازم می‌داند.

مجموعه آزمون عملکردی در `ucum-core/tests/data/UcumFunctionalTests.xml` دارای حق نشر © 2008–2009 متعلق به Grahame Grieve و مشارکت‌کنندگان است و تحت [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html) منتشر شده است. این فایل فقط دادهٔ آزمون است و در crate منتشرشده وجود ندارد.

این پروژه یک پیاده‌سازی مستقل است و هیچ‌گونه وابستگی، تأیید یا گواهی از سوی Regenstrief Institute, Inc. یا The UCUM Organization ندارد.
