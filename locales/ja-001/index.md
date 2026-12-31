# Rust 向け UCUM 計量単位

Rust で計量単位の構文解析、検証、正準化、変換を行います。公式の UCUM 表を完全に収録し、依存クレートはゼロです。

**ucum-rust** は、[Unified Code for Units of Measure](https://ucum.org/)(UCUM、計量単位統一コード)を実装したものです。UCUM は、HL7 FHIR、LOINC、検査システムが `mg/dL`、`10*3/uL`、`mm[Hg]`、`Cel` などの単位をやり取りするために使うコード体系です。単位式の構文解析と検証、正準形への簡約、可換性(commensurability)の判定、値の変換を行います。非比例尺度の特殊単位や任意単位にも対応しています。

- **網羅的。** UCUM 2.3 の 320 個の単位アトムと 24 個の接頭辞をすべて収録しています。公式の無修正の `ucum-essence.xml` を読み込んでおり、このファイルはクレートに埋め込まれています。
- **準拠。** UCUM 機能テストスイートの全ケースに合格します。570 件の検証ケースに加え、表示名、変換、乗算、除算のケースも通ります。唯一の例外は変換ケース 3-124 で、`[mu_0]` の古い値を期待しています。
- **依存ゼロ。** 実行時依存はなく(開発時依存はベンチマーク用の `criterion` のみ)、`unsafe` コードも使わず、どんな入力でもパニックしません(clippy で強制)。コマンドラインツールとフェイクデータ生成器は別クレートなので、ビルドには何も追加されません。
- **高精度。** 10 進数の係数を厳密に組み合わせるため、`1 [in_i]` はちょうど `2.54 cm`、`1 [ft_i]` はちょうど `12 [in_i]` になります。
- **わかりやすいエラー。** 型付きのエラーにはバイト位置が含まれます(例: `missing '.' or '/' operator at position 3`)。

Website: <https://ucum-rust.github.io/ja-001/> · [翻訳](../../README.md#translations)

`ucum` クレートがライブラリ本体で、オプションのフィーチャー `fake` と `cli` があります。`ucum-core`(ロジック)、`ucum-fake`(テスト用のフェイクデータ)、`ucum-cli`(`ucum` コマンド)をまとめたラッパーです。

## インストール

```sh
cargo add ucum            # ライブラリ
cargo install ucum-cli         # ucum コマンドラインツール
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)
cargo add --dev ucum-fake    # テスト用の、ランダムで有効な UCUM フェイクデータ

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

## クイックスタート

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

大文字小文字を区別しないコードにも対応しています。`ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` は `"mg/dl"` を返します。

## コマンドライン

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

このほか、`ucum commensurable A B`、`ucum search TEXT`、`ucum table [--json]`、`ucum fake [KIND]`(`ucum-fake` クレートによる、ランダムで有効なフェイクデータ)、`ucum license` があります。終了ステータスは、成功なら 0、無効な単位または変換の失敗なら 1、使い方の誤りなら 2 です。

## UCUM の規則とその扱い

- **特殊単位**(UCUM §21–§23)は、それぞれの関数を通して変換されます。対象は `Cel`、`[degF]`、`[degRe]`、`[pH]`、`Np`、`B` とその派生、`bit_s`、`[p'diop]`、`%[slope]`、ホメオパシーの希釈度(potency)、`[m/s2/Hz^(1/2)]` です。接頭辞や数値は測定値を拡大縮小します(`1 kCel` = 1273.15 K、`10 dB` = 1 B)。`Cel/s` や `Cel2` のように単位の代数演算で使うと、型付きの `Error::SpecialUnit` になります。
- **任意単位**(§24–§26)は、それぞれが独立した次元です。`[iU]/L` は `[iU]/mL` に変換できますが、`[iU]` を `[CFU]` に変換することはできません。
- **先頭の `/`** は、その直後の構成要素だけを逆数にします(§7)。したがって `/s.m` は `m/s` です。
- `{RBC}` などの**注釈**は、構文だけが検査され、それ以外は無視されます。

規範となる詳細は [`spec/`](../../spec/README.md) にあります(英語)。

## 他の UCUM クレートとの比較

| クレート | 状況(2026年12月) | 備考 |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0、2026 年 | MIT。`thiserror` に依存。ビルド時に `roxmltree` で XML を読み込む |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9、2026 年 | Apache-2.0。FHIRPath 指向。`rust_decimal`、CLI、WASM。依存クレートは十数個 |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`。依存ゼロ。公式の表を無修正で埋め込み。機能テストスイートに全件合格 |

## 開発

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

プロジェクトの規則は [`CLAUDE.md`](../../CLAUDE.md) と [`AGENTS.md`](../../AGENTS.md)、変更履歴は [`CHANGELOG.md`](../../CHANGELOG.md) を参照してください。

## ライセンス

このリポジトリのコードは、次のいずれかのライセンスを選んで利用できます。[MIT License](../../LICENSES/mit/index.md)、[Apache License 2.0](../../LICENSES/apache-2.0/index.md)、[BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md)、[GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md)、[GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md)。詳細は [LICENSE.md](../../LICENSE.md) を参照してください。

**UCUM 表は、これらのライセンスの対象ではありません。** `ucum-core/data/ucum-essence.xml` は UCUM Work(UCUM の著作物)です。そのライセンス通知を、英語の原文のまま示します。

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

全文は [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md) にあります。このクレートは、そのライセンスの要件どおり、表を無修正のまま同梱しています。

`ucum-core/tests/data/UcumFunctionalTests.xml` の機能テストスイートは、著作権 © 2008–2009 Grahame Grieve and contributors が保有し、[Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html) でライセンスされています。これはテストデータにすぎず、公開されるクレートには含まれません。

このプロジェクトは独立した実装です。Regenstrief Institute, Inc. および The UCUM Organization とは提携しておらず、承認も認証も受けていません。
