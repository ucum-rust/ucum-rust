# 適用於 Rust 的 UCUM 計量單位

在 Rust 中解析、驗證、正規化與換算計量單位，內含完整的官方 UCUM 表，零相依套件。

**ucum-rust** 實作了[統一計量單位代碼](https://ucum.org/)（Unified Code for Units of Measure，UCUM）。HL7 FHIR、LOINC 與檢驗系統都使用這套代碼系統來交換 `mg/dL`、`10*3/uL`、`mm[Hg]`、`Cel` 等單位。它可以解析與驗證單位運算式，將其化簡為正規形式，判斷可通約性，並換算數值，包括非比例刻度上的特殊單位與任意單位。

- **完整。** 包含 UCUM 2.3 的全部 320 個單位原子與 24 個前綴，讀取自嵌入在 crate 中、未經修改的官方 `ucum-essence.xml`。
- **符合標準。** 通過 UCUM 功能測試套件的每一個案例：570 個驗證案例，以及顯示名稱、換算、乘法與除法案例。唯一的例外是換算案例 3-124，它預期的是 `[mu_0]` 的過時數值。
- **零相依套件。** 沒有執行階段相依套件（唯一的開發相依套件是用於基準測試的 `criterion`），沒有 `unsafe` 程式碼，任何輸入都不會導致 panic（由 clippy 強制檢查）。命令列工具與假資料產生器是獨立的 crate，因此不會替你的建置增加任何東西。
- **精確。** 十進位因子精確組合，因此 `1 [in_i]` 正好等於 `2.54 cm`，`1 [ft_i]` 正好等於 `12 [in_i]`。
- **實用的錯誤訊息。** 具型別的錯誤帶有位元組位置，例如 `missing '.' or '/' operator at position 3`。

網站: <https://ucum-rust.github.io/zh-tw/> · [翻譯版本](../../README.md#translations)

`ucum` crate 就是函式庫本身，提供可選功能 `fake` 與 `cli`；它封裝了 `ucum-core`（核心邏輯）、`ucum-fake`（測試用假資料）以及 `ucum-cli`（`ucum` 指令）。

## 安裝

```sh
cargo add ucum            # 函式庫
cargo install ucum-cli         # ucum 命令列工具
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)
cargo add --dev ucum-fake    # 用於測試的隨機、有效的 UCUM 假資料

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

## 快速上手

```rust
use ucum::{ucum, Quantity};

let ucum = ucum()?;

// 驗證。
assert!(ucum.validate("mg/dL").is_ok());
assert!(ucum.validate("mg/12h").is_err());   // 需要運算子：mg/(12.h)
assert!(ucum.validate("k[in_i]").is_err());  // 前綴不能用於非公制單位

// 換算，包括特殊單位。
assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
assert!((ucum.convert(37.0, "Cel", "[degF]")? - 98.6).abs() < 1e-9);
assert!((ucum.convert(7.0, "[pH]", "mol/L")? - 1e-7).abs() < 1e-20);

// 正規形式與可通約性。
let joule = ucum.canonical("J")?;
assert_eq!((joule.magnitude(), joule.unit()), (1000.0, "g.m2.s-2".to_string()));
assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
assert!(!ucum.is_commensurable("[iU]", "[CFU]")?);

// 量。
let speed = ucum.parse_quantity("36 km/h")?;
assert_eq!(ucum.convert_quantity(&speed, "m/s")?, Quantity::new(10.0, "m/s"));

// 人類可讀的名稱。
assert_eq!(ucum.display_name("m3.kg-1.s-2")?, "(meter ^ 3) * (kilogram ^ -1) * (second ^ -2)");
```

也支援不區分大小寫的代碼：`ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` 回傳 `"mg/dl"`。

## 命令列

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

另外還有：`ucum commensurable A B`、`ucum search TEXT`、`ucum table [--json]`、`ucum fake [KIND]`（來自 `ucum-fake` crate 的隨機、有效的假資料）和 `ucum license`。成功時結束狀態為 0，單位無效或換算失敗時為 1，用法錯誤時為 2。

## UCUM 規則在這裡的含義

- **特殊單位**（UCUM §21–§23）透過各自的函式換算：`Cel`、`[degF]`、`[degRe]`、`[pH]`、`Np`、`B` 及其變體、`bit_s`、`[p'diop]`、`%[slope]`、順勢療法效價單位，以及 `[m/s2/Hz^(1/2)]`。前綴或數字會縮放被測量的值（`1 kCel` = 1273.15 K；`10 dB` = 1 B）。在代數運算中使用特殊單位（如 `Cel/s` 或 `Cel2`）會得到具型別的 `Error::SpecialUnit` 錯誤。
- **任意單位**（§24–§26）各自構成獨立的量綱：`[iU]/L` 可以換算為 `[iU]/mL`，但 `[iU]` 永遠不能換算為 `[CFU]`。
- **開頭的 `/`** 只對緊接其後的組成部分取倒數（§7），因此 `/s.m` 等於 `m/s`。
- **註解**（如 `{RBC}`）只檢查語法，其餘情況下忽略。

規範細節見 [`spec/`](../../spec/README.md)（英文）。

## 與其他 UCUM crate 的比較

| Crate | 狀態（2026 年 12 月） | 說明 |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0，2026 年 | MIT；相依 `thiserror`；建置時用 `roxmltree` 讀取 XML |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9，2026 年 | Apache-2.0；面向 FHIRPath；`rust_decimal`、命令列、WASM；約十幾個相依套件 |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`；零相依套件；嵌入未經修改的官方表；通過完整的功能測試套件 |

## 開發

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

專案規則見 [`CLAUDE.md`](../../CLAUDE.md) 與 [`AGENTS.md`](../../AGENTS.md)，變更歷史見 [`CHANGELOG.md`](../../CHANGELOG.md)。

## 授權

本儲存庫中的程式碼可任選以下任一授權條款：[MIT 授權條款](../../LICENSES/mit/index.md)、[Apache 授權條款 2.0 版](../../LICENSES/apache-2.0/index.md)、[BSD 三條款授權條款](../../LICENSES/bsd-3-clause/index.md)、[GNU 通用公共授權條款 2.0 版](../../LICENSES/gpl-2.0-only/index.md)或 [GNU 通用公共授權條款 3.0 版](../../LICENSES/gpl-3.0-only/index.md)。詳見 [LICENSE.md](../../LICENSE.md)。

**UCUM 表不適用上述授權條款。** `ucum-core/data/ucum-essence.xml` 屬於 UCUM 作品（UCUM Work），其授權聲明的英文原文如下：

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

完整內容見 [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md)。依照該授權條款的要求，本 crate 以未經修改的形式附帶該表。

`ucum-core/tests/data/UcumFunctionalTests.xml` 中的功能測試套件著作權歸 Grahame Grieve 及貢獻者所有（© 2008–2009），採用 [Eclipse 公共授權條款 1.0](https://www.eclipse.org/legal/epl-v10.html)。它僅是測試資料，不包含在發布的 crate 中。

本專案為獨立實作，與 Regenstrief Institute, Inc. 或 The UCUM Organization 沒有隸屬關係，也未獲得其認可或認證。
