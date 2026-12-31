# Rust-এর জন্য UCUM পরিমাপ একক

Rust-এ পরিমাপ একক পার্স, যাচাই, ক্যানোনিক্যাল রূপে রূপান্তর ও কনভার্ট করুন, সম্পূর্ণ অফিসিয়াল UCUM টেবিল সহ এবং কোনো নির্ভরতা (dependency) ছাড়াই।

**ucum-rust** [Unified Code for Units of Measure](https://ucum.org/) (UCUM) বাস্তবায়ন করে। এটি এমন একটি কোড সিস্টেম, যা HL7 FHIR, LOINC ও ল্যাবরেটরি সিস্টেম `mg/dL`, `10*3/uL`, `mm[Hg]` ও `Cel`-এর মতো একক আদান-প্রদানে ব্যবহার করে। এটি এককের এক্সপ্রেশন পার্স ও যাচাই করে, সেগুলোকে ক্যানোনিক্যাল রূপে নামিয়ে আনে, পরিমাপ-সামঞ্জস্য (commensurability) পরীক্ষা করে এবং মান কনভার্ট করে, যার মধ্যে অ-অনুপাত স্কেলের বিশেষ একক ও নির্বিচার (arbitrary) একক অন্তর্ভুক্ত।

- **সম্পূর্ণ।** UCUM 2.3-এর সবকটি ৩২০টি একক অ্যাটম ও ২৪টি প্রিফিক্স, অফিসিয়াল ও অপরিবর্তিত `ucum-essence.xml` থেকে পড়া, যা ক্রেটের ভেতরেই এমবেড করা আছে।
- **নিয়মসম্মত।** UCUM ফাংশনাল টেস্ট স্যুটের প্রতিটি কেস পাস করে: ৫৭০টি যাচাই কেস, সঙ্গে ডিসপ্লে নাম, কনভার্শন, গুণ ও ভাগ। একমাত্র ব্যতিক্রম কনভার্শন কেস 3-124, যা `[mu_0]`-এর পুরোনো মান আশা করে।
- **শূন্য নির্ভরতা।** কোনো রানটাইম নির্ভরতা নেই (একমাত্র dev-নির্ভরতা বেঞ্চমার্কের জন্য `criterion`), কোনো `unsafe` কোড নেই, এবং কোনো ইনপুটেই প্যানিক (panic) হয় না (clippy দিয়ে নিশ্চিত করা)। কমান্ড-লাইন টুল এবং নকল ডেটা জেনারেটর আলাদা ক্রেট, তাই সেগুলো আপনার বিল্ডে কিছুই যোগ করে না।
- **নিখুঁত।** দশমিক গুণকগুলো সুনির্দিষ্টভাবে যুক্ত হয়, তাই `1 [in_i]` ঠিক `2.54 cm` এবং `1 [ft_i]` ঠিক `12 [in_i]`।
- **সহায়ক ত্রুটিবার্তা।** টাইপযুক্ত ত্রুটিতে বাইট অবস্থান থাকে, যেমন `missing '.' or '/' operator at position 3`।

ওয়েবসাইট: <https://ucum-rust.github.io/bn-001/> · [অনুবাদ](../../README.md#translations)

`ucum` ক্রেটটিই লাইব্রেরি, যাতে ঐচ্ছিক `fake` ও `cli` ফিচার আছে; এটি `ucum-core` (মূল লজিক), `ucum-fake` (পরীক্ষার জন্য নকল ডেটা) এবং `ucum-cli` (`ucum` কমান্ড)-কে মুড়ে রাখে।

## ইনস্টল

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

## দ্রুত শুরু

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

কেস-ইনসেনসিটিভ কোডও সমর্থিত: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` থেকে `"mg/dl"` পাওয়া যায়।

## কমান্ড লাইন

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

এছাড়াও আছে: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (`ucum-fake` ক্রেট থেকে এলোমেলো, বৈধ নকল ডেটা) এবং `ucum license`। সফল হলে এক্সিট স্ট্যাটাস 0, অবৈধ একক বা ব্যর্থ কনভার্শনে 1, এবং ব্যবহারে ভুল হলে 2।

## এখানে UCUM-এর নিয়মের অর্থ

- **বিশেষ একক** (UCUM §21–§23) নিজ নিজ ফাংশনের মাধ্যমে কনভার্ট হয়: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` ও তার রূপভেদ, `bit_s`, `[p'diop]`, `%[slope]`, হোমিওপ্যাথিক পোটেন্সি এবং `[m/s2/Hz^(1/2)]`। প্রিফিক্স বা সংখ্যা পরিমাপ করা মানকে স্কেল করে (`1 kCel` = 1273.15 K; `10 dB` = 1 B)। বীজগণিতে এগুলো ব্যবহার করলে, যেমন `Cel/s` বা `Cel2`, তা টাইপযুক্ত `Error::SpecialUnit`।
- **নির্বিচার একক** (§24–§26) প্রতিটি নিজেই একটি স্বতন্ত্র মাত্রা: `[iU]/L` কনভার্ট হয়ে `[iU]/mL` হয়, কিন্তু `[iU]` কখনোই `[CFU]`-তে কনভার্ট হয় না।
- **শুরুর `/`** কেবল তার ঠিক পরের উপাদানটিকে উল্টে দেয় (§7), তাই `/s.m` হলো `m/s`।
- **অ্যানোটেশন**, যেমন `{RBC}`, শুধু সিনট্যাক্স যাচাই করা হয়, এছাড়া উপেক্ষা করা হয়।

আদর্শ নিয়মের বিস্তারিত রয়েছে [`spec/`](../../spec/README.md)-এ (ইংরেজিতে)।

## অন্যান্য UCUM ক্রেটের সঙ্গে তুলনা

| ক্রেট | অবস্থা (ডিসেম্বর ২০২৬) | মন্তব্য |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, ২০২৬ | MIT; `thiserror`-এর ওপর নির্ভরশীল; বিল্ড টাইমে `roxmltree` দিয়ে XML পড়ে |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, ২০২৬ | Apache-2.0; FHIRPath-কেন্দ্রিক; `rust_decimal`, CLI, WASM; প্রায় এক ডজন নির্ভরতা |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; শূন্য নির্ভরতা; অফিসিয়াল টেবিল অপরিবর্তিত অবস্থায় এমবেড করে; সম্পূর্ণ ফাংশনাল টেস্ট স্যুট পাস করে |

## ডেভেলপমেন্ট

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

প্রকল্পের নিয়মের জন্য [`CLAUDE.md`](../../CLAUDE.md) ও [`AGENTS.md`](../../AGENTS.md) এবং ইতিহাসের জন্য [`CHANGELOG.md`](../../CHANGELOG.md) দেখুন।

## লাইসেন্স

এই রিপজিটরির কোড [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) অথবা [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md)-এর যেকোনো একটির অধীনে লাইসেন্সকৃত, আপনার পছন্দ অনুযায়ী। বিস্তারিত জানতে [LICENSE.md](../../LICENSE.md) দেখুন।

**UCUM টেবিল ওই লাইসেন্সগুলোর অধীনে নয়।** `ucum-core/data/ucum-essence.xml` হলো UCUM Work। এর লাইসেন্স বিজ্ঞপ্তি মূল ইংরেজিতে:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

পূর্ণ পাঠ রয়েছে [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md)-এ। ওই লাইসেন্সের শর্ত অনুযায়ী ক্রেটটি টেবিলটি অপরিবর্তিত অবস্থায় বিতরণ করে।

`ucum-core/tests/data/UcumFunctionalTests.xml`-এর ফাংশনাল টেস্ট স্যুটের কপিরাইট © ২০০৮–২০০৯ Grahame Grieve ও অবদানকারীদের, এবং এটি [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html)-এর অধীনে লাইসেন্সকৃত। এটি শুধুই টেস্ট ডেটা এবং প্রকাশিত ক্রেটে অন্তর্ভুক্ত নয়।

এই প্রকল্পটি একটি স্বাধীন বাস্তবায়ন। Regenstrief Institute, Inc. বা The UCUM Organization-এর সঙ্গে এর কোনো সংশ্লিষ্টতা নেই, এবং তারা একে অনুমোদন বা সনদ প্রদান করেনি।
