# Ékan ukuran UCUM kanggo Rust

Urai, validasi, kanonisasi, lan konversi ékan ukuran ing Rust, nganggo tabel resmi UCUM sing pepak lan tanpa dependensi.

**ucum-rust** ngetrapaké [Unified Code for Units of Measure](https://ucum.org/) (UCUM), yaiku sistem kodhe sing digunakaké déning HL7 FHIR, LOINC, lan sistem laboratorium kanggo ijol-ijolan ékan kaya `mg/dL`, `10*3/uL`, `mm[Hg]`, lan `Cel`. Pustaka iki ngurai lan mvalidasi èksprèsi ékan, nyuda menyang wujud kanonis, mriksa kasapadanan ukuran (commensurability), lan ngonversi biji, kalebu ékan mirunggan ing skala dudu rasio lan ékan arbiter.

- **Pepak.** Kabèh 320 atom ékan lan 24 ater-ater saka UCUM 2.3, diwaca saka berkas resmi sing ora diowahi `ucum-essence.xml` sing ditanem ing crate.
- **Miturut standar.** Lulus kabèh kasus ing suite uji fungsional UCUM: 570 kasus validasi, ditambah jeneng tampilan, konversi, ping-pingan, lan paran-paran. Siji-sijiné pangecualian, kasus konversi 3-124, ngarepaké nilai `[mu_0]` sing wis lawas.
- **Tanpa dependensi.** Ora ana dependensi runtime (siji-sijiné dependensi pangembangan mung `criterion` kanggo benchmark), ora ana kodhe `unsafe`, lan ora ana panic kanggo input apa waé (dijaga déning clippy). Piranti baris préntah lan generator data palsu iku crate sing kapisah, mula ora nambahi apa-apa ing build sampéyan.
- **Tliti.** Faktor desimal digabungaké kanthi persis, mulané `1 [in_i]` persis `2.54 cm` lan `1 [ft_i]` persis `12 [in_i]`.
- **Kasalahan sing mbiyantu.** Kasalahan mawa jinis ngemot posisi bita, contoné `missing '.' or '/' operator at position 3`.

Situs web: <https://ucum-rust.github.io/jv-001/> · [Terjemahan](../../README.md#translations)

Crate `ucum` yaiku pustakané, kanthi fitur opsional `fake` lan `cli`; crate iki mbungkus `ucum-core` (logikané), `ucum-fake` (data palsu kanggo tès), lan `ucum-cli` (préntah `ucum`).

## Instalasi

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

## Miwiti cepet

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

Kodhe sing ora mbédakaké aksara gedhé-cilik uga didhukung: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` ngasilaké `"mg/dl"`.

## Baris préntah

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

Uga: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (data palsu acak sing sah saka crate `ucum-fake`), lan `ucum license`. Kodhe metu yaiku 0 yèn sukses, 1 yèn ékan ora sah utawa konversi gagal, lan 2 yèn ana kasalahan panganggo.

## Tegesé aturan UCUM ing kéné

- **Ékan mirunggan** (UCUM §21–§23) dikonversi lumantar fungsiné: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` lan variané, `bit_s`, `[p'diop]`, `%[slope]`, potènsi homeopatik, lan `[m/s2/Hz^(1/2)]`. Ater-ater utawa angka mènèhi skala marang biji sing diukur (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Panganggoné ing aljabar, kaya `Cel/s` utawa `Cel2`, ngasilaké kasalahan mawa jinis `Error::SpecialUnit`.
- **Ékan arbiter** (§24–§26) saben-saben nduwéni dhimènsi dhéwé: `[iU]/L` dikonversi menyang `[iU]/mL`, nanging `[iU]` ora tau dikonversi menyang `[CFU]`.
- **Garis miring `/` ing ngarep** mung mbalik komponèn persis sawisé (§7), mulané `/s.m` iku `m/s`.
- **Cathetan (annotations)** kaya ta `{RBC}` dipriksa sintaksisé lan sabanjuré dilirwakaké.

Rincian normatif ana ing [`spec/`](../../spec/README.md).

## Perbandingan karo crate UCUM liyané

| Crate | Status (Des. 2026) | Cathetan |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; gumantung marang `thiserror`; maca XML nganggo `roxmltree` nalika kompilasi |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; fokus FHIRPath; `rust_decimal`, CLI, WASM; udakara selusin dependensi |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; tanpa dependensi; nyakup tabel resmi tanpa owah-owahan; lulus kabèh suite uji fungsional |

## Pangembangan

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Delengen [`CLAUDE.md`](../../CLAUDE.md) lan [`AGENTS.md`](../../AGENTS.md) kanggo aturan proyèk, lan [`CHANGELOG.md`](../../CHANGELOG.md) kanggo riwayaté.

## Lisènsi

Kodhe ing répositori iki dilisènsikaké miturut pilihan sampeyan ing ngisor [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md), utawa [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Delengen [LICENSE.md](../../LICENSE.md) kanggo rinciané.

**Tabel UCUM ora kalebu ing lisènsi kasebut.** `ucum-core/data/ucum-essence.xml` iku UCUM Work. Wara-wara lisènsiné, ing basa Inggris asliné:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Tèks pepak ana ing [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Crate iki nyebaraké tabel tanpa owah-owahan, kaya sing diwajibaké déning lisènsi kasebut.

Suite uji fungsional ing `ucum-core/tests/data/UcumFunctionalTests.xml` nduwèni hak cipta © 2008–2009 Grahame Grieve lan para kontributor, dilisènsikaké miturut [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Iki mung data uji lan ora kalebu ing crate sing diterbitaké.

Proyèk iki minangka implementasi mandhiri. Ora ana afiliasi, panyengkuyung, utawa sèrtifikasi saka Regenstrief Institute, Inc. utawa The UCUM Organization.
