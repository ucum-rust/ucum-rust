# Satuan ukur UCUM untuk Rust

Mengurai, memvalidasi, mengkanonikalkan, dan mengonversi satuan ukur di Rust, dengan tabel resmi UCUM yang lengkap dan tanpa dependensi.

**ucum-rust** mengimplementasikan [Unified Code for Units of Measure](https://ucum.org/) (UCUM), sistem kode yang digunakan HL7 FHIR, LOINC, dan sistem laboratorium untuk mempertukarkan satuan seperti `mg/dL`, `10*3/uL`, `mm[Hg]`, dan `Cel`. Pustaka ini mengurai dan memvalidasi ekspresi satuan, menyederhanakannya ke bentuk kanonik, menguji kekomensurabelan, dan mengonversi nilai, termasuk satuan khusus pada skala nonrasio dan satuan sembarang.

- **Lengkap.** Seluruh 320 atom satuan dan 24 prefiks UCUM 2.3, dibaca dari `ucum-essence.xml` resmi yang tidak dimodifikasi, yang disematkan di dalam crate.
- **Sesuai standar.** Lulus setiap kasus dalam rangkaian uji fungsional UCUM: 570 kasus validasi, ditambah nama tampilan, konversi, perkalian, dan pembagian. Satu-satunya pengecualian, kasus konversi 3-124, mengharapkan nilai `[mu_0]` yang sudah usang.
- **Tanpa dependensi.** Tanpa dependensi runtime (satu-satunya dependensi pengembangan adalah `criterion`, untuk benchmark), tanpa kode `unsafe`, dan tanpa panic pada masukan apa pun (ditegakkan oleh clippy). Alat baris perintah dan pembuat data palsu adalah crate terpisah, sehingga keduanya tidak menambahkan apa pun ke build Anda.
- **Presisi.** Faktor desimal digabungkan secara tepat, sehingga `1 [in_i]` tepat `2.54 cm` dan `1 [ft_i]` tepat `12 [in_i]`.
- **Galat yang membantu.** Galat bertipe membawa posisi byte, seperti `missing '.' or '/' operator at position 3`.

Situs web: <https://ucum-rust.github.io/id-001/> · [Terjemahan](../../README.md#translations)

Crate `ucum` adalah pustakanya, dengan fitur opsional `fake` dan `cli`; crate ini membungkus `ucum-core` (logikanya), `ucum-fake` (data palsu untuk pengujian), dan `ucum-cli` (perintah `ucum`).

## Pemasangan

```sh
cargo add ucum            # pustaka
cargo install ucum-cli         # alat baris perintah ucum
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)
cargo add --dev ucum-fake    # data UCUM palsu yang acak dan valid untuk pengujian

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

## Mulai cepat

```rust
use ucum::{ucum, Quantity};

let ucum = ucum()?;

// Validasi.
assert!(ucum.validate("mg/dL").is_ok());
assert!(ucum.validate("mg/12h").is_err());   // butuh operator: mg/(12.h)
assert!(ucum.validate("k[in_i]").is_err());  // prefiks pada satuan nonmetrik

// Konversi, termasuk satuan khusus.
assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
assert!((ucum.convert(37.0, "Cel", "[degF]")? - 98.6).abs() < 1e-9);
assert!((ucum.convert(7.0, "[pH]", "mol/L")? - 1e-7).abs() < 1e-20);

// Bentuk kanonik dan kekomensurabelan.
let joule = ucum.canonical("J")?;
assert_eq!((joule.magnitude(), joule.unit()), (1000.0, "g.m2.s-2".to_string()));
assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
assert!(!ucum.is_commensurable("[iU]", "[CFU]")?);

// Kuantitas.
let speed = ucum.parse_quantity("36 km/h")?;
assert_eq!(ucum.convert_quantity(&speed, "m/s")?, Quantity::new(10.0, "m/s"));

// Nama yang mudah dibaca manusia.
assert_eq!(ucum.display_name("m3.kg-1.s-2")?, "(meter ^ 3) * (kilogram ^ -1) * (second ^ -2)");
```

Kode yang tidak peka huruf besar/kecil juga didukung: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` menghasilkan `"mg/dl"`.

## Baris perintah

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

Tersedia juga: `ucum commensurable A B`, `ucum search TEKS`, `ucum table [--json]`, `ucum fake [KIND]` (data palsu acak yang valid dari crate `ucum-fake`), dan `ucum license`. Status keluar adalah 0 jika berhasil, 1 jika satuan tidak valid atau konversi gagal, dan 2 jika terjadi kesalahan penggunaan.

## Arti aturan UCUM di sini

- **Satuan khusus** (UCUM §21–§23) dikonversi melalui fungsinya: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` beserta variannya, `bit_s`, `[p'diop]`, `%[slope]`, potensi homeopati, dan `[m/s2/Hz^(1/2)]`. Prefiks atau angka menskalakan nilai terukur (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Memakainya dalam aljabar, seperti `Cel/s` atau `Cel2`, menghasilkan `Error::SpecialUnit` bertipe.
- **Satuan sembarang** (§24–§26) masing-masing merupakan dimensi tersendiri: `[iU]/L` dapat dikonversi ke `[iU]/mL`, tetapi `[iU]` tidak pernah dapat dikonversi ke `[CFU]`.
- **Tanda `/` di awal** hanya membalik komponen tepat setelahnya (§7), sehingga `/s.m` adalah `m/s`.
- **Anotasi** seperti `{RBC}` diperiksa sintaksisnya dan selebihnya diabaikan.

Rincian normatifnya ada di [`spec/`](../../spec/README.md).

## Perbandingan dengan crate UCUM lain

| Crate | Status (Des 2026) | Catatan |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; bergantung pada `thiserror`; membaca XML dengan `roxmltree` saat build |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; berorientasi FHIRPath; `rust_decimal`, CLI, WASM; sekitar selusin dependensi |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; tanpa dependensi; menyematkan tabel resmi yang tidak dimodifikasi; lulus seluruh rangkaian uji fungsional |

## Pengembangan

```sh
cargo test                            # unit, integrasi, rangkaian fungsional, doctest
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # dorong subtree situs web ke repositori pages
```

Lihat [`CLAUDE.md`](../../CLAUDE.md) dan [`AGENTS.md`](../../AGENTS.md) untuk aturan proyek, serta [`CHANGELOG.md`](../../CHANGELOG.md) untuk riwayatnya.

## Lisensi

Kode dalam repositori ini dilisensikan di bawah salah satu dari [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) atau [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md), sesuai pilihan Anda. Lihat [LICENSE.md](../../LICENSE.md) untuk rinciannya.

**Tabel UCUM tidak berada di bawah lisensi-lisensi tersebut.** `ucum-core/data/ucum-essence.xml` adalah UCUM Work. Pemberitahuan lisensinya, dalam bahasa Inggris aslinya:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Teks lengkapnya ada di [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Crate ini menyertakan tabel tanpa modifikasi, sebagaimana disyaratkan lisensi tersebut.

Rangkaian uji fungsional di `ucum-core/tests/data/UcumFunctionalTests.xml` berhak cipta © 2008–2009 Grahame Grieve dan para kontributor, dilisensikan di bawah [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Berkas ini hanya berisi data uji dan tidak disertakan dalam crate yang dipublikasikan.

Proyek ini adalah implementasi independen. Proyek ini tidak berafiliasi dengan, tidak didukung oleh, dan tidak disertifikasi oleh Regenstrief Institute, Inc. maupun The UCUM Organization.
