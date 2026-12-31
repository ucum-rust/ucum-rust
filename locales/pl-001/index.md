# Jednostki miar UCUM dla języka Rust

Analizuj, waliduj, sprowadzaj do postaci kanonicznej i przeliczaj jednostki miar w języku Rust, korzystając z pełnej oficjalnej tabeli UCUM i bez żadnych zależności.

**ucum-rust** implementuje standard [Unified Code for Units of Measure](https://ucum.org/) (UCUM) — system kodów używany przez HL7 FHIR, LOINC oraz systemy laboratoryjne do wymiany jednostek takich jak `mg/dL`, `10*3/uL`, `mm[Hg]` i `Cel`. Biblioteka analizuje i sprawdza wyrażenia jednostek, redukuje je do postaci kanonicznej, bada współmierność i przelicza wartości, w tym jednostki specjalne o skalach nieproporcjonalnych oraz jednostki arbitralne.

- **Kompletna.** Wszystkie 320 atomów jednostek i 24 przedrostki z UCUM 2.3, odczytywane z oficjalnego, niezmodyfikowanego pliku `ucum-essence.xml` osadzonego w crate.
- **Zgodna ze standardem.** Zalicza każdy przypadek z funkcjonalnego zestawu testów UCUM: 570 przypadków walidacji, a także nazwy wyświetlane, konwersje, mnożenie i dzielenie. Jedyny wyjątek, przypadek konwersji 3-124, oczekuje nieaktualnej wartości `[mu_0]`.
- **Zero zależności.** Brak zależności uruchomieniowych (jedyną zależnością deweloperską jest `criterion` do benchmarków), brak kodu `unsafe` i brak paniki dla dowolnego wejścia (egzekwowane przez clippy). Narzędzie wiersza poleceń i generator fikcyjnych danych to osobne crate’y, więc niczego nie dodają do Twojego builda.
- **Precyzyjna.** Współczynniki dziesiętne łączone są dokładnie, więc `1 [in_i]` wynosi dokładnie `2.54 cm`, a `1 [ft_i]` dokładnie `12 [in_i]`.
- **Pomocne błędy.** Typowane błędy wskazują pozycję bajtową, na przykład `missing '.' or '/' operator at position 3`.

Strona internetowa: <https://ucum-rust.github.io/pl-001/> · [Tłumaczenia](../../README.md#translations)

Crate `ucum` to biblioteka z opcjonalnymi funkcjami `fake` i `cli`; obejmuje `ucum-core` (logikę), `ucum-fake` (fikcyjne dane do testów) oraz `ucum-cli` (polecenie `ucum`).

## Instalacja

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

## Szybki start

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

Obsługiwane są także kody bez rozróżniania wielkości liter: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` daje `"mg/dl"`.

## Wiersz poleceń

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

Ponadto: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (losowe, poprawne fikcyjne dane z crate’a `ucum-fake`) oraz `ucum license`. Kod wyjścia wynosi 0 w przypadku powodzenia, 1 przy nieprawidłowej jednostce lub nieudanej konwersji oraz 2 przy błędzie użycia.

## Co oznaczają tutaj reguły UCUM

- **Jednostki specjalne** (UCUM §21–§23) są przeliczane za pomocą swoich funkcji: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` i jej warianty, `bit_s`, `[p'diop]`, `%[slope]`, potencje homeopatyczne oraz `[m/s2/Hz^(1/2)]`. Przedrostek lub liczba skaluje zmierzoną wartość (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Użycie ich w algebrze, np. `Cel/s` lub `Cel2`, zwraca typowany błąd `Error::SpecialUnit`.
- **Jednostki arbitralne** (§24–§26) stanowią osobne wymiary: `[iU]/L` przelicza się na `[iU]/mL`, ale `[iU]` nigdy nie przelicza się na `[CFU]`.
- **Początkowy `/`** odwraca jedynie składnik bezpośrednio po nim następujący (§7), więc `/s.m` oznacza `m/s`.
- **Adnotacje** takie jak `{RBC}` są sprawdzane składniowo, a poza tym ignorowane.

Szczegóły normatywne znajdują się w katalogu [`spec/`](../../spec/README.md).

## Porównanie z innymi crate'ami UCUM

| Crate | Stan (gru. 2026) | Uwagi |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; zależy od `thiserror`; podczas kompilacji czyta XML za pomocą `roxmltree` |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; zorientowany na FHIRPath; `rust_decimal`, CLI, WASM; około tuzina zależności |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; zero zależności; osadza niezmienioną oficjalną tabelę; przechodzi cały funkcjonalny zestaw testów |

## Rozwój

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Zasady projektu znajdują się w [`CLAUDE.md`](../../CLAUDE.md) i [`AGENTS.md`](../../AGENTS.md), a historia zmian w [`CHANGELOG.md`](../../CHANGELOG.md).

## Licencja

Kod w tym repozytorium jest objęty licencją — do wyboru — [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) lub [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Szczegóły w [LICENSE.md](../../LICENSE.md).

**Tabela UCUM nie jest objęta tymi licencjami.** `ucum-core/data/ucum-essence.xml` to UCUM Work. Jej nota licencyjna, w oryginalnym języku angielskim:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Pełny tekst znajduje się w [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Crate udostępnia tabelę w niezmienionej postaci, zgodnie z wymogiem tej licencji.

Funkcjonalny zestaw testów w `ucum-core/tests/data/UcumFunctionalTests.xml` jest objęty prawami autorskimi © 2008–2009 Grahame Grieve i współtwórców, na licencji [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Stanowi on wyłącznie dane testowe i nie jest dołączony do publikowanego crate.

Ten projekt jest niezależną implementacją. Nie jest powiązany z Regenstrief Institute, Inc. ani The UCUM Organization, ani przez nie zatwierdzony czy certyfikowany.
