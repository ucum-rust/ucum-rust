# Единицы измерения UCUM для Rust

Разбирайте, проверяйте, приводите к канонической форме и преобразуйте единицы измерения в Rust: с полной официальной таблицей UCUM и без единой зависимости.

**ucum-rust** реализует [Унифицированный код единиц измерения](https://ucum.org/) (Unified Code for Units of Measure, UCUM) — систему кодов, которую HL7 FHIR, LOINC и лабораторные системы используют для обмена такими единицами, как `mg/dL`, `10*3/uL`, `mm[Hg]` и `Cel`. Она разбирает и проверяет выражения единиц, приводит их к канонической форме, проверяет соизмеримость и преобразует значения, в том числе специальные единицы на неотносительных шкалах и условные (произвольные) единицы.

- **Полнота.** Все 320 атомов единиц и 24 приставки UCUM 2.3, прочитанные из официального неизменённого файла `ucum-essence.xml`, встроенного в крейт.
- **Соответствие стандарту.** Проходит все случаи функционального тестового набора UCUM: 570 случаев проверки, а также отображаемые названия, преобразование, умножение и деление. Единственное исключение — случай преобразования 3-124, который ожидает устаревшее значение `[mu_0]`.
- **Ноль зависимостей.** Ни зависимостей времени выполнения (единственная зависимость для разработки — `criterion`, для бенчмарков), ни кода `unsafe`, ни паники (panic) на любых входных данных (это обеспечивает clippy). Инструмент командной строки и генератор фиктивных данных — отдельные крейты, поэтому они ничего не добавляют к вашей сборке.
- **Точность.** Десятичные множители объединяются точно, поэтому `1 [in_i]` — это ровно `2.54 cm`, а `1 [ft_i]` — ровно `12 [in_i]`.
- **Полезные ошибки.** Типизированные ошибки содержат байтовые позиции, например `missing '.' or '/' operator at position 3`.

Сайт: <https://ucum-rust.github.io/ru-001/> · [Переводы](../../README.md#translations)

Крейт `ucum` — это библиотека с необязательными возможностями `fake` и `cli`; он объединяет `ucum-core` (логику), `ucum-fake` (фиктивные данные для тестов) и `ucum-cli` (команду `ucum`).

## Установка

```sh
cargo add ucum            # библиотека
cargo install ucum-cli         # утилита командной строки ucum
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)
cargo add --dev ucum-fake    # случайные корректные фиктивные данные UCUM для тестов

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

## Быстрый старт

```rust
use ucum::{ucum, Quantity};

let ucum = ucum()?;

// Проверка.
assert!(ucum.validate("mg/dL").is_ok());
assert!(ucum.validate("mg/12h").is_err());   // нужен оператор: mg/(12.h)
assert!(ucum.validate("k[in_i]").is_err());  // приставка у неметрической единицы

// Преобразование, включая специальные единицы.
assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
assert!((ucum.convert(37.0, "Cel", "[degF]")? - 98.6).abs() < 1e-9);
assert!((ucum.convert(7.0, "[pH]", "mol/L")? - 1e-7).abs() < 1e-20);

// Каноническая форма и соизмеримость.
let joule = ucum.canonical("J")?;
assert_eq!((joule.magnitude(), joule.unit()), (1000.0, "g.m2.s-2".to_string()));
assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
assert!(!ucum.is_commensurable("[iU]", "[CFU]")?);

// Величины.
let speed = ucum.parse_quantity("36 km/h")?;
assert_eq!(ucum.convert_quantity(&speed, "m/s")?, Quantity::new(10.0, "m/s"));

// Читаемые названия.
assert_eq!(ucum.display_name("m3.kg-1.s-2")?, "(meter ^ 3) * (kilogram ^ -1) * (second ^ -2)");
```

Коды без учёта регистра тоже поддерживаются: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` возвращает `"mg/dl"`.

## Командная строка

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

Также доступны: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (случайные корректные фиктивные данные из крейта `ucum-fake`) и `ucum license`. Код завершения: 0 при успехе, 1 при недопустимой единице или неудачном преобразовании и 2 при ошибке использования.

## Что означают правила UCUM здесь

- **Специальные единицы** (UCUM §21–§23) преобразуются через свои функции: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` и её варианты, `bit_s`, `[p'diop]`, `%[slope]`, гомеопатические потенции и `[m/s2/Hz^(1/2)]`. Приставка или число масштабирует измеряемое значение (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Использование такой единицы в алгебре, как в `Cel/s` или `Cel2`, — типизированная ошибка `Error::SpecialUnit`.
- **Условные (произвольные) единицы** (§24–§26) — каждая своя размерность: `[iU]/L` преобразуется в `[iU]/mL`, но `[iU]` никогда не преобразуется в `[CFU]`.
- **Ведущая `/`** инвертирует только компонент, следующий сразу за ней (§7), поэтому `/s.m` — это `m/s`.
- **Аннотации** вроде `{RBC}` проверяются только на синтаксис, а в остальном игнорируются.

Нормативные подробности — в [`spec/`](../../spec/README.md) (на английском).

## Сравнение с другими крейтами UCUM

| Крейт | Состояние (дек. 2026) | Примечания |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; зависит от `thiserror`; читает XML через `roxmltree` во время сборки |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; ориентирована на FHIRPath; `rust_decimal`, CLI, WASM; около дюжины зависимостей |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; ноль зависимостей; встраивает неизменённую официальную таблицу; проходит полный функциональный тестовый набор |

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

Правила проекта — в [`CLAUDE.md`](../../CLAUDE.md) и [`AGENTS.md`](../../AGENTS.md), историю изменений — в [`CHANGELOG.md`](../../CHANGELOG.md).

## Лицензия

Код в этом репозитории распространяется на условиях любой одной из лицензий на ваш выбор: [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) или [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Подробности — в [LICENSE.md](../../LICENSE.md).

**Таблица UCUM не распространяется на условиях этих лицензий.** Файл `ucum-core/data/ucum-essence.xml` — это UCUM Work. Его лицензионное уведомление в оригинале на английском:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Полный текст — в [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Крейт поставляет таблицу без изменений, как того требует эта лицензия.

Функциональный тестовый набор в `ucum-core/tests/data/UcumFunctionalTests.xml` — © 2008–2009 Grahame Grieve и участники, распространяется на условиях [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Это только тестовые данные, и в опубликованный крейт они не входят.

Этот проект — независимая реализация. Он не связан с Regenstrief Institute, Inc. или The UCUM Organization, не одобрен и не сертифицирован ими.
