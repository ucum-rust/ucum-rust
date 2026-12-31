# 面向 Rust 的 UCUM 计量单位

在 Rust 中解析、验证、规范化和换算计量单位，内含完整的官方 UCUM 表，零依赖。

**ucum-rust** 实现了[统一计量单位代码](https://ucum.org/)（Unified Code for Units of Measure，UCUM）。HL7 FHIR、LOINC 和实验室系统都使用这套代码系统来交换 `mg/dL`、`10*3/uL`、`mm[Hg]`、`Cel` 等单位。它可以解析和验证单位表达式，将其化简为规范形式，判断可通约性，并换算数值，包括非比例标度上的特殊单位和任意单位。

- **完整。** 包含 UCUM 2.3 的全部 320 个单位原子和 24 个前缀，读取自嵌入在 crate 中、未经修改的官方 `ucum-essence.xml`。
- **符合标准。** 通过 UCUM 功能测试套件的每一个用例：570 个验证用例，以及显示名称、换算、乘法和除法用例。唯一的例外是换算用例 3-124，它期望的是 `[mu_0]` 的过时数值。
- **零依赖。** 没有运行时依赖（唯一的开发依赖是用于基准测试的 `criterion`），没有 `unsafe` 代码，任何输入都不会导致 panic（由 clippy 强制检查）。命令行工具和假数据生成器是独立的 crate，因此不会给你的构建增加任何东西。
- **精确。** 十进制因子精确组合，因此 `1 [in_i]` 正好等于 `2.54 cm`，`1 [ft_i]` 正好等于 `12 [in_i]`。
- **有用的错误信息。** 类型化的错误带有字节位置，例如 `missing '.' or '/' operator at position 3`。

网站: <https://ucum-rust.github.io/zh-001/> · [译本](../../README.md#translations)

`ucum` crate 就是库本身，带有可选功能 `fake` 和 `cli`；它封装了 `ucum-core`（核心逻辑）、`ucum-fake`（测试用假数据）和 `ucum-cli`（`ucum` 命令）。

## 安装

```sh
cargo add ucum            # 库
cargo install ucum-cli         # ucum 命令行工具
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)
cargo add --dev ucum-fake    # 用于测试的随机、有效的 UCUM 假数据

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

// 验证。
assert!(ucum.validate("mg/dL").is_ok());
assert!(ucum.validate("mg/12h").is_err());   // 需要运算符：mg/(12.h)
assert!(ucum.validate("k[in_i]").is_err());  // 前缀不能用于非公制单位

// 换算，包括特殊单位。
assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
assert!((ucum.convert(37.0, "Cel", "[degF]")? - 98.6).abs() < 1e-9);
assert!((ucum.convert(7.0, "[pH]", "mol/L")? - 1e-7).abs() < 1e-20);

// 规范形式与可通约性。
let joule = ucum.canonical("J")?;
assert_eq!((joule.magnitude(), joule.unit()), (1000.0, "g.m2.s-2".to_string()));
assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
assert!(!ucum.is_commensurable("[iU]", "[CFU]")?);

// 量。
let speed = ucum.parse_quantity("36 km/h")?;
assert_eq!(ucum.convert_quantity(&speed, "m/s")?, Quantity::new(10.0, "m/s"));

// 人类可读的名称。
assert_eq!(ucum.display_name("m3.kg-1.s-2")?, "(meter ^ 3) * (kilogram ^ -1) * (second ^ -2)");
```

也支持不区分大小写的代码：`ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` 返回 `"mg/dl"`。

## 命令行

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

另外还有：`ucum commensurable A B`、`ucum search TEXT`、`ucum table [--json]`、`ucum fake [KIND]`（来自 `ucum-fake` crate 的随机、有效的假数据）和 `ucum license`。成功时退出状态为 0，单位无效或换算失败时为 1，用法错误时为 2。

## UCUM 规则在这里的含义

- **特殊单位**（UCUM §21–§23）通过各自的函数换算：`Cel`、`[degF]`、`[degRe]`、`[pH]`、`Np`、`B` 及其变体、`bit_s`、`[p'diop]`、`%[slope]`、顺势疗法效价单位，以及 `[m/s2/Hz^(1/2)]`。前缀或数字会缩放被测量的值（`1 kCel` = 1273.15 K；`10 dB` = 1 B）。在代数运算中使用特殊单位（如 `Cel/s` 或 `Cel2`）会得到类型化的 `Error::SpecialUnit` 错误。
- **任意单位**（§24–§26）各自构成独立的量纲：`[iU]/L` 可以换算为 `[iU]/mL`，但 `[iU]` 永远不能换算为 `[CFU]`。
- **开头的 `/`** 只对紧随其后的组成部分取倒数（§7），因此 `/s.m` 等于 `m/s`。
- **注释**（如 `{RBC}`）只检查语法，其余情况下忽略。

规范细节见 [`spec/`](../../spec/README.md)（英文）。

## 与其他 UCUM crate 的比较

| Crate | 状态（2026 年 12 月） | 说明 |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0，2026 年 | MIT；依赖 `thiserror`；构建时用 `roxmltree` 读取 XML |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9，2026 年 | Apache-2.0；面向 FHIRPath；`rust_decimal`、命令行、WASM；约十几个依赖 |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`；零依赖；嵌入未经修改的官方表；通过完整的功能测试套件 |

## 开发

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

项目规则见 [`CLAUDE.md`](../../CLAUDE.md) 和 [`AGENTS.md`](../../AGENTS.md)，变更历史见 [`CHANGELOG.md`](../../CHANGELOG.md)。

## 许可证

本仓库中的代码可任选以下任一许可证授权：[MIT 许可证](../../LICENSES/mit/index.md)、[Apache 许可证 2.0 版](../../LICENSES/apache-2.0/index.md)、[BSD 三条款许可证](../../LICENSES/bsd-3-clause/index.md)、[GNU 通用公共许可证 2.0 版](../../LICENSES/gpl-2.0-only/index.md) 或 [GNU 通用公共许可证 3.0 版](../../LICENSES/gpl-3.0-only/index.md)。详见 [LICENSE.md](../../LICENSE.md)。

**UCUM 表不适用上述许可证。** `ucum-core/data/ucum-essence.xml` 属于 UCUM 作品（UCUM Work），其许可声明的英文原文如下：

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

完整文本见 [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md)。按照该许可证的要求，本 crate 以未经修改的形式附带该表。

`ucum-core/tests/data/UcumFunctionalTests.xml` 中的功能测试套件版权归 Grahame Grieve 及贡献者所有（© 2008–2009），采用 [Eclipse 公共许可证 1.0](https://www.eclipse.org/legal/epl-v10.html)。它仅是测试数据，不包含在发布的 crate 中。

本项目是独立实现，与 Regenstrief Institute, Inc. 或 The UCUM Organization 没有隶属关系，也未获得其认可或认证。
