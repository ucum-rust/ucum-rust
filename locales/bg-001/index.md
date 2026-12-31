# UCUM мерни единици за Rust

Разбирайте, валидирайте, канонизирайте и преобразувайте мерни единици в Rust с пълната официална таблица на UCUM и нула зависимости.

**ucum-rust** реализира [Unified Code for Units of Measure](https://ucum.org/) (UCUM) — системата от кодове, която HL7 FHIR, LOINC и лабораторните системи използват за обмен на единици като `mg/dL`, `10*3/uL`, `mm[Hg]` и `Cel`. Тя парсва и валидира изрази за единици, свежда ги до каноничен вид, проверява съизмеримостта и преобразува стойности, включително специални единици с непропорционални скали и произволни единици.

- **Пълна.** Всички 320 единици атоми и 24 представки на UCUM 2.3, прочетени от официалния, непроменен `ucum-essence.xml`, вграден в крейта.
- **Съвместима.** Преминава всеки случай от функционалния тестов пакет на UCUM: 570 случая за валидиране, плюс имена за показване, преобразуване, умножение и деление. Единственото изключение, случаят за преобразуване 3-124, очаква остаряла стойност на `[mu_0]`.
- **Нула зависимости.** Няма зависимости по време на изпълнение (единствената dev-зависимост е `criterion` за бенчмаркове), няма `unsafe` код и няма паники при какъвто и да е вход (подсигурено от clippy). Инструментът за команден ред и генераторът на фиктивни данни са отделни крейтове, така че не добавят нищо към вашата компилация.
- **Прецизна.** Десетичните множители се комбинират точно, така че `1 [in_i]` е точно `2.54 cm`, а `1 [ft_i]` е точно `12 [in_i]`.
- **Полезни грешки.** Типизираните грешки съдържат байтови позиции, например `missing '.' or '/' operator at position 3`.

Уебсайт: <https://ucum-rust.github.io/bg-001/> · [Преводи](../../README.md#translations)

Крейтът `ucum` е библиотеката, с незадължителни възможности `fake` и `cli`; той обвива `ucum-core` (логиката), `ucum-fake` (фиктивни данни за тестове) и `ucum-cli` (командата `ucum`).

## Инсталиране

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

## Бърз старт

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

Кодовете без разлика между главни и малки букви също се поддържат: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` дава `"mg/dl"`.

## Команден ред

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

Също така: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (случайни, валидни фиктивни данни от крейта `ucum-fake`) и `ucum license`. Изходният код е 0 при успех, 1 при невалидна единица или неуспешно преобразуване и 2 при грешка в употребата.

## Какво означават правилата на UCUM тук

- **Специалните единици** (UCUM §21–§23) се преобразуват чрез своите функции: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` и нейните варианти, `bit_s`, `[p'diop]`, `%[slope]`, хомеопатичните потенции и `[m/s2/Hz^(1/2)]`. Представка или число мащабира измерената стойност (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Използването им в алгебрични изрази, като `Cel/s` или `Cel2`, връща типизираната грешка `Error::SpecialUnit`.
- **Произволните единици** (§24–§26) са всяка със собствена размерност: `[iU]/L` се преобразува в `[iU]/mL`, но `[iU]` никога не се преобразува в `[CFU]`.
- **Началната `/`** обръща само компонента непосредствено след нея (§7), така че `/s.m` е `m/s`.
- **Анотациите** като `{RBC}` се проверяват синтактично и иначе се игнорират.

Нормативните подробности са в [`spec/`](../../spec/README.md).

## Сравнение с други крейтове за UCUM

| Крейт | Състояние (дек. 2026) | Бележки |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; зависи от `thiserror`; чете XML с `roxmltree` по време на компилация |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; насочен към FHIRPath; `rust_decimal`, CLI, WASM; около дузина зависимости |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; нула зависимости; вгражда непроменената официална таблица; преминава пълния функционален тестов пакет |

## Разработка

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Вижте [`CLAUDE.md`](../../CLAUDE.md) и [`AGENTS.md`](../../AGENTS.md) за правилата на проекта и [`CHANGELOG.md`](../../CHANGELOG.md) за неговата история.

## Лиценз

Кодът в това хранилище е лицензиран по ваш избор под [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) или [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Вижте [LICENSE.md](../../LICENSE.md) за подробности.

**Таблицата UCUM не е под тези лицензи.** `ucum-core/data/ucum-essence.xml` е UCUM Work. Лицензното ѝ известие, в оригинал на английски:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Пълният текст е в [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Крейтът разпространява таблицата непроменена, както изисква този лиценз.

Функционалният тестов пакет в `ucum-core/tests/data/UcumFunctionalTests.xml` е с авторски права © 2008–2009 Grahame Grieve и сътрудници, лицензиран под [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Това са само тестови данни и не са включени в публикувания крейт.

Този проект е независима реализация. Той не е свързан с, одобрен от или сертифициран от Regenstrief Institute, Inc. или The UCUM Organization.
