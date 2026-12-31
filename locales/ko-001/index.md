# Rust용 UCUM 측정 단위

Rust에서 측정 단위를 파싱, 검증, 정규화, 변환합니다. 공식 UCUM 표 전체를 담았고 의존성은 없습니다.

**ucum-rust**는 [Unified Code for Units of Measure](https://ucum.org/)(UCUM, 측정 단위 통합 코드)를 구현합니다. UCUM은 HL7 FHIR, LOINC, 검사실 시스템이 `mg/dL`, `10*3/uL`, `mm[Hg]`, `Cel` 같은 단위를 주고받을 때 쓰는 코드 체계입니다. 단위 표현식을 파싱하고 검증하며, 정규 형식으로 줄이고, 동일 차원 여부(commensurability)를 검사하고, 비비례 척도의 특수 단위와 임의 단위를 포함해 값을 변환합니다.

- **완전함.** UCUM 2.3의 단위 원자 320개와 접두사 24개를 모두 담았으며, 크레이트에 내장된 공식 원본 `ucum-essence.xml`에서 수정 없이 읽습니다.
- **적합성.** UCUM 기능 테스트 스위트의 모든 케이스를 통과합니다. 검증 케이스 570개와 표시 이름, 변환, 곱셈, 나눗셈 케이스입니다. 유일한 예외인 변환 케이스 3-124는 `[mu_0]`의 오래된 값을 기대합니다.
- **의존성 없음.** 런타임 의존성이 없고(개발 의존성은 벤치마크용 `criterion` 하나뿐), `unsafe` 코드도 없으며, 어떤 입력에도 패닉이 발생하지 않습니다(clippy로 강제). 명령줄 도구와 가짜 데이터 생성기는 별도의 크레이트이므로 빌드에 아무것도 추가하지 않습니다.
- **정밀함.** 십진 계수를 정확하게 결합하므로 `1 [in_i]`는 정확히 `2.54 cm`이고 `1 [ft_i]`는 정확히 `12 [in_i]`입니다.
- **친절한 오류.** 타입이 있는 오류에 `missing '.' or '/' operator at position 3`처럼 바이트 위치가 포함됩니다.

웹사이트: <https://ucum-rust.github.io/ko-001/> · [번역](../../README.md#translations)

`ucum` 크레이트가 라이브러리이며 선택적 기능 `fake`와 `cli`를 제공합니다. `ucum-core`(핵심 로직), `ucum-fake`(테스트용 가짜 데이터), `ucum-cli`(`ucum` 명령)를 감싼 것입니다.

## 설치

```sh
cargo add ucum            # 라이브러리
cargo install ucum-cli         # ucum 명령줄 도구
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)
cargo add --dev ucum-fake    # 테스트용 무작위의 유효한 가짜 UCUM 데이터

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

## 빠른 시작

```rust
use ucum::{ucum, Quantity};

let ucum = ucum()?;

// 검증.
assert!(ucum.validate("mg/dL").is_ok());
assert!(ucum.validate("mg/12h").is_err());   // 연산자 필요: mg/(12.h)
assert!(ucum.validate("k[in_i]").is_err());  // 비미터법 단위에 접두사

// 특수 단위를 포함한 변환.
assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
assert!((ucum.convert(37.0, "Cel", "[degF]")? - 98.6).abs() < 1e-9);
assert!((ucum.convert(7.0, "[pH]", "mol/L")? - 1e-7).abs() < 1e-20);

// 정규 형식과 동일 차원 여부.
let joule = ucum.canonical("J")?;
assert_eq!((joule.magnitude(), joule.unit()), (1000.0, "g.m2.s-2".to_string()));
assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
assert!(!ucum.is_commensurable("[iU]", "[CFU]")?);

// 수량.
let speed = ucum.parse_quantity("36 km/h")?;
assert_eq!(ucum.convert_quantity(&speed, "m/s")?, Quantity::new(10.0, "m/s"));

// 사람이 읽을 수 있는 이름.
assert_eq!(ucum.display_name("m3.kg-1.s-2")?, "(meter ^ 3) * (kilogram ^ -1) * (second ^ -2)");
```

대소문자를 구분하지 않는 코드도 지원합니다. `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()`은 `"mg/dl"`을 반환합니다.

## 명령줄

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

그 밖에 `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (`ucum-fake` 크레이트가 만드는 무작위의 유효한 가짜 데이터), `ucum license`가 있습니다. 종료 상태는 성공이면 0, 잘못된 단위나 변환 실패면 1, 사용법 오류면 2입니다.

## 여기서 UCUM 규칙이 뜻하는 바

- **특수 단위**(UCUM §21–§23)는 각자의 함수를 거쳐 변환됩니다. `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B`와 그 변형, `bit_s`, `[p'diop]`, `%[slope]`, 동종요법 역가, `[m/s2/Hz^(1/2)]`가 해당합니다. 접두사나 숫자는 측정값의 크기를 조정합니다(`1 kCel` = 1273.15 K, `10 dB` = 1 B). `Cel/s`나 `Cel2`처럼 대수 연산에 쓰면 타입이 있는 `Error::SpecialUnit` 오류가 됩니다.
- **임의 단위**(§24–§26)는 각각 독립된 차원입니다. `[iU]/L`은 `[iU]/mL`로 변환되지만 `[iU]`는 `[CFU]`로 절대 변환되지 않습니다.
- **맨 앞의 `/`**는 바로 뒤의 구성 요소만 역수로 만듭니다(§7). 따라서 `/s.m`은 `m/s`입니다.
- **주석**(annotation)은 `{RBC}`처럼 구문만 검사하고 그 외에는 무시합니다.

규범적인 세부 내용은 [`spec/`](../../spec/README.md)에 있습니다.

## 다른 UCUM 크레이트와의 비교

| 크레이트 | 상태 (2026년 12월) | 비고 |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026년 | MIT; `thiserror`에 의존; 빌드 시 `roxmltree`로 XML을 읽음 |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026년 | Apache-2.0; FHIRPath 지향; `rust_decimal`, CLI, WASM; 의존성 약 12개 |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; 의존성 없음; 수정되지 않은 공식 표를 내장; 기능 테스트 스위트 전체 통과 |

## 개발

```sh
cargo test                            # 단위, 통합, 기능 스위트, 문서 테스트
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # 웹사이트 서브트리를 pages 저장소로 푸시
```

프로젝트의 규칙은 [`CLAUDE.md`](../../CLAUDE.md)와 [`AGENTS.md`](../../AGENTS.md)를, 변경 이력은 [`CHANGELOG.md`](../../CHANGELOG.md)를 참고하세요.

## 라이선스

이 저장소의 코드는 [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md), [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md) 중 원하는 하나를 선택하여 사용할 수 있습니다. 자세한 내용은 [LICENSE.md](../../LICENSE.md)를 참고하세요.

**UCUM 표는 위 라이선스의 적용 대상이 아닙니다.** `ucum-core/data/ucum-essence.xml`은 UCUM Work입니다. 해당 라이선스 고지는 영어 원문 그대로 다음과 같습니다.

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

전문은 [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md)에 있습니다. 해당 라이선스가 요구하는 대로 이 크레이트는 표를 수정 없이 배포합니다.

`ucum-core/tests/data/UcumFunctionalTests.xml`의 기능 테스트 스위트는 저작권 © 2008–2009 Grahame Grieve 및 기여자에게 있으며 [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html)에 따라 라이선스됩니다. 테스트 데이터일 뿐이며 배포되는 크레이트에는 포함되지 않습니다.

이 프로젝트는 독립적인 구현입니다. Regenstrief Institute, Inc. 또는 The UCUM Organization과 제휴 관계가 아니며, 이들의 보증이나 인증을 받지 않았습니다.
