# Rust için UCUM ölçü birimleri

Tam resmî UCUM tablosuyla ve sıfır bağımlılıkla Rust'ta ölçü birimlerini ayrıştırın, doğrulayın, kanonik biçime indirgeyin ve dönüştürün.

**ucum-rust**, HL7 FHIR, LOINC ve laboratuvar sistemlerinin `mg/dL`, `10*3/uL`, `mm[Hg]` ve `Cel` gibi birimleri paylaşmak için kullandığı [Unified Code for Units of Measure](https://ucum.org/) (UCUM) kod sistemini uygular. Birim ifadelerini ayrıştırıp doğrular, kanonik biçime indirger, eşölçülebilirliği (commensurability) sınar ve oransal olmayan ölçeklerdeki özel birimler ile keyfî birimler dâhil değerleri dönüştürür.

- **Eksiksiz.** Crate içine gömülü resmî, değiştirilmemiş `ucum-essence.xml` dosyasından okunan UCUM 2.3'nin tüm 320 birim atomu ve 24 ön eki.
- **Standartlara uyumlu.** UCUM işlevsel test paketindeki her durumu geçer: 570 doğrulama durumu, ayrıca görüntüleme adları, dönüşümler, çarpma ve bölme. Tek istisna olan 3-124 numaralı dönüşüm durumu, `[mu_0]` sabitinin eski değerini bekler.
- **Sıfır bağımlılık.** Çalışma zamanı bağımlılığı yoktur (tek geliştirme bağımlılığı performans testleri için `criterion`'dur), `unsafe` kod içermez ve hiçbir girdide panik vermez (clippy ile zorlanır). Komut satırı aracı ile sahte veri üreticisi ayrı crate’lerdir, dolayısıyla derlemenize hiçbir şey eklemezler.
- **Kesin.** Ondalık çarpanlar tam olarak birleştirilir; bu sayede `1 [in_i]` tam olarak `2.54 cm` ve `1 [ft_i]` tam olarak `12 [in_i]` olur.
- **Yol gösterici hatalar.** Türlendirilmiş hatalar bayt konumunu bildirir; örneğin `missing '.' or '/' operator at position 3`.

Web sitesi: <https://ucum-rust.github.io/tr-001/> · [Çeviriler](../../README.md#translations)

`ucum` crate’i kütüphanenin kendisidir ve isteğe bağlı `fake` ile `cli` özelliklerine sahiptir; `ucum-core` (mantık), `ucum-fake` (testler için sahte veri) ve `ucum-cli` (`ucum` komutu) paketlerini bir araya getirir.

## Kurulum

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

## Hızlı başlangıç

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

Büyük/küçük harf duyarsız kodlar da desteklenir: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` ifadesi `"mg/dl"` sonucunu verir.

## Komut satırı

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

Ayrıca: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (`ucum-fake` crate’inden rastgele, geçerli sahte veriler) ve `ucum license`. Çıkış durumu başarıda 0, geçersiz birimde veya başarısız dönüşümde 1, kullanım hatasında 2'dir.

## UCUM kurallarının buradaki anlamı

- **Özel birimler** (UCUM §21–§23) kendi fonksiyonları üzerinden dönüştürülür: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` ve türevleri, `bit_s`, `[p'diop]`, `%[slope]`, homeopatik potensler ve `[m/s2/Hz^(1/2)]`. Bir ön ek veya sayı ölçülen değeri ölçekler (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Bunların cebirde kullanılması, örneğin `Cel/s` veya `Cel2`, türlendirilmiş `Error::SpecialUnit` hatası döndürür.
- **Keyfî birimler** (§24–§26) her biri kendi boyutuna sahiptir: `[iU]/L` birimi `[iU]/mL` birimine dönüşür, ancak `[iU]` asla `[CFU]` birimine dönüşmez.
- **Başlangıçtaki `/`** yalnızca hemen ardından gelen bileşeni tersine çevirir (§7); bu nedenle `/s.m` ifadesi `m/s` demektir.
- **Açıklamalar** (`{RBC}` gibi) sözdizimi açısından denetlenir ve bunun dışında yok sayılır.

Normatif ayrıntılar [`spec/`](../../spec/README.md) içindedir.

## Diğer UCUM crate'leriyle karşılaştırma

| Crate | Durum (Ara 2026) | Notlar |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; `thiserror` bağımlı; derleme zamanında XML'i `roxmltree` ile okur |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; FHIRPath odaklı; `rust_decimal`, CLI, WASM; yaklaşık bir düzine bağımlılık |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; sıfır bağımlılık; değiştirilmemiş resmî tabloyu gömer; tüm işlevsel test paketini geçer |

## Geliştirme

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Proje kuralları için [`CLAUDE.md`](../../CLAUDE.md) ve [`AGENTS.md`](../../AGENTS.md), geçmişi için [`CHANGELOG.md`](../../CHANGELOG.md) dosyalarına bakın.

## Lisans

Bu depodaki kod, seçiminize göre [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) veya [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md) lisanslarından biri altında lisanslanmıştır. Ayrıntılar için [LICENSE.md](../../LICENSE.md) dosyasına bakın.

**UCUM tablosu bu lisanslar kapsamında değildir.** `ucum-core/data/ucum-essence.xml`, UCUM Work'tür. Özgün İngilizce lisans bildirimi:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Tam metin [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md) dosyasındadır. Crate, söz konusu lisansın gerektirdiği şekilde tabloyu değiştirmeden dağıtır.

`ucum-core/tests/data/UcumFunctionalTests.xml` dosyasındaki işlevsel test paketinin telif hakkı © 2008–2009 Grahame Grieve ve katkıda bulunanlara aittir ve [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html) altında lisanslanmıştır. Yalnızca test verisidir ve yayımlanan crate'e dâhil değildir.

Bu proje bağımsız bir uygulamadır. Regenstrief Institute, Inc. veya The UCUM Organization ile bağlantılı değildir ve bunlar tarafından onaylanmamış ya da sertifikalandırılmamıştır.
