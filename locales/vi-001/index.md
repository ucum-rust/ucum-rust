# Đơn vị đo lường UCUM cho Rust

Phân tích cú pháp, xác thực, chuẩn hóa và quy đổi đơn vị đo lường trong Rust, với bảng UCUM chính thức đầy đủ và không có phụ thuộc nào.

**ucum-rust** triển khai [Unified Code for Units of Measure](https://ucum.org/) (Bộ mã thống nhất cho đơn vị đo lường, UCUM), hệ thống mã mà HL7 FHIR, LOINC và các hệ thống xét nghiệm dùng để trao đổi các đơn vị như `mg/dL`, `10*3/uL`, `mm[Hg]` và `Cel`. Nó phân tích cú pháp và xác thực biểu thức đơn vị, rút gọn chúng về dạng chuẩn, kiểm tra tính tương thích về thứ nguyên và quy đổi giá trị, kể cả các đơn vị đặc biệt trên thang không theo tỉ lệ và các đơn vị tùy ý.

- **Đầy đủ.** Toàn bộ 320 nguyên tử đơn vị và 24 tiền tố của UCUM 2.3, được đọc từ tệp `ucum-essence.xml` chính thức, chưa sửa đổi, được nhúng sẵn trong crate.
- **Tuân thủ.** Vượt qua mọi ca của bộ kiểm thử chức năng UCUM: 570 ca xác thực, cùng với tên hiển thị, quy đổi, phép nhân và phép chia. Ngoại lệ duy nhất là ca quy đổi 3-124, vốn mong đợi một giá trị đã lỗi thời của `[mu_0]`.
- **Không phụ thuộc.** Không có phụ thuộc khi chạy (phụ thuộc phát triển duy nhất là `criterion`, dùng cho benchmark), không có mã `unsafe` và không bao giờ panic với bất kỳ đầu vào nào (do clippy bắt buộc). Công cụ dòng lệnh và trình sinh dữ liệu giả là các crate riêng biệt, nên chúng không thêm gì vào bản dựng của bạn.
- **Chính xác.** Các hệ số thập phân được kết hợp một cách chính xác tuyệt đối, nên `1 [in_i]` đúng bằng `2.54 cm` và `1 [ft_i]` đúng bằng `12 [in_i]`.
- **Lỗi hữu ích.** Các lỗi có kiểu cụ thể kèm vị trí theo byte, chẳng hạn `missing '.' or '/' operator at position 3`.

Trang web: <https://ucum-rust.github.io/vi-001/> · [Bản dịch](../../README.md#translations)

Crate `ucum` chính là thư viện, với các tính năng tùy chọn `fake` và `cli`; nó gói `ucum-core` (phần logic), `ucum-fake` (dữ liệu giả cho kiểm thử) và `ucum-cli` (lệnh `ucum`).

## Cài đặt

```sh
cargo add ucum            # thư viện
cargo install ucum-cli         # công cụ dòng lệnh ucum
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)
cargo add --dev ucum-fake    # dữ liệu UCUM giả ngẫu nhiên, hợp lệ cho kiểm thử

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

## Bắt đầu nhanh

```rust
use ucum::{ucum, Quantity};

let ucum = ucum()?;

// Xác thực.
assert!(ucum.validate("mg/dL").is_ok());
assert!(ucum.validate("mg/12h").is_err());   // cần một toán tử: mg/(12.h)
assert!(ucum.validate("k[in_i]").is_err());  // tiền tố trên đơn vị không thuộc hệ mét

// Quy đổi, kể cả đơn vị đặc biệt.
assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
assert!((ucum.convert(37.0, "Cel", "[degF]")? - 98.6).abs() < 1e-9);
assert!((ucum.convert(7.0, "[pH]", "mol/L")? - 1e-7).abs() < 1e-20);

// Dạng chuẩn và tính tương thích về thứ nguyên.
let joule = ucum.canonical("J")?;
assert_eq!((joule.magnitude(), joule.unit()), (1000.0, "g.m2.s-2".to_string()));
assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
assert!(!ucum.is_commensurable("[iU]", "[CFU]")?);

// Đại lượng.
let speed = ucum.parse_quantity("36 km/h")?;
assert_eq!(ucum.convert_quantity(&speed, "m/s")?, Quantity::new(10.0, "m/s"));

// Tên dễ đọc.
assert_eq!(ucum.display_name("m3.kg-1.s-2")?, "(meter ^ 3) * (kilogram ^ -1) * (second ^ -2)");
```

Mã không phân biệt hoa thường cũng được hỗ trợ: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` trả về `"mg/dl"`.

## Dòng lệnh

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

Ngoài ra còn có: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (dữ liệu giả ngẫu nhiên, hợp lệ từ crate `ucum-fake`) và `ucum license`. Mã thoát là 0 khi thành công, 1 khi đơn vị không hợp lệ hoặc quy đổi thất bại, và 2 khi dùng lệnh sai cú pháp.

## Các quy tắc UCUM có ý nghĩa gì ở đây

- **Đơn vị đặc biệt** (UCUM §21–§23) được quy đổi thông qua các hàm của chúng: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` cùng các biến thể của nó, `bit_s`, `[p'diop]`, `%[slope]`, các độ pha loãng thuận thế và `[m/s2/Hz^(1/2)]`. Tiền tố hoặc số sẽ nhân tỉ lệ giá trị đo (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Dùng chúng trong phép tính đại số, như `Cel/s` hay `Cel2`, sẽ gây ra lỗi có kiểu `Error::SpecialUnit`.
- **Đơn vị tùy ý** (§24–§26) mỗi đơn vị là một thứ nguyên riêng: `[iU]/L` quy đổi được sang `[iU]/mL`, nhưng `[iU]` không bao giờ quy đổi được sang `[CFU]`.
- **Dấu `/` đứng đầu** chỉ nghịch đảo thành phần ngay sau nó (§7), nên `/s.m` là `m/s`.
- **Chú thích** như `{RBC}` chỉ được kiểm tra cú pháp, ngoài ra bị bỏ qua.

Các chi tiết quy phạm nằm trong [`spec/`](../../spec/README.md).

## So sánh với các crate UCUM khác

| Crate | Trạng thái (12/2026) | Ghi chú |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; phụ thuộc vào `thiserror`; đọc XML bằng `roxmltree` tại thời điểm biên dịch |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; hướng tới FHIRPath; `rust_decimal`, CLI, WASM; khoảng một chục phụ thuộc |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; không có phụ thuộc; nhúng bảng chính thức chưa sửa đổi; vượt qua toàn bộ bộ kiểm thử chức năng |

## Phát triển

```sh
cargo test                            # kiểm thử đơn vị, tích hợp, bộ kiểm thử chức năng, doctest
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # đẩy cây con của trang web lên kho pages
```

Xem [`CLAUDE.md`](../../CLAUDE.md) và [`AGENTS.md`](../../AGENTS.md) để biết các quy tắc của dự án, và [`CHANGELOG.md`](../../CHANGELOG.md) để biết lịch sử thay đổi.

## Giấy phép

Mã nguồn trong kho này được cấp phép theo bất kỳ một trong các giấy phép sau: [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) hoặc [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md), tùy bạn chọn. Xem [LICENSE.md](../../LICENSE.md) để biết chi tiết.

**Bảng UCUM không thuộc các giấy phép đó.** `ucum-core/data/ucum-essence.xml` là UCUM Work. Thông báo giấy phép của nó, bằng tiếng Anh gốc:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Toàn văn nằm trong [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Crate phân phối bảng này nguyên vẹn, đúng như giấy phép đó yêu cầu.

Bộ kiểm thử chức năng trong `ucum-core/tests/data/UcumFunctionalTests.xml` có bản quyền © 2008–2009 Grahame Grieve và những người đóng góp, được cấp phép theo [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Đây chỉ là dữ liệu kiểm thử và không nằm trong crate được phát hành.

Dự án này là một bản triển khai độc lập. Nó không liên kết với, không được bảo trợ hay chứng nhận bởi Regenstrief Institute, Inc. hay The UCUM Organization.
