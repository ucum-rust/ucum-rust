# Unidades de medida UCUM para Rust

Analise, valide, canonicalize e converta unidades de medida em Rust, com a tabela oficial completa da UCUM e zero dependências.

**ucum-rust** implementa o [Código Unificado para Unidades de Medida](https://ucum.org/) (Unified Code for Units of Measure, UCUM), o sistema de códigos que o HL7 FHIR, o LOINC e os sistemas laboratoriais usam para trocar unidades como `mg/dL`, `10*3/uL`, `mm[Hg]` e `Cel`. Analisa e valida expressões de unidades, reduz-as à forma canónica, verifica a comensurabilidade e converte valores, incluindo unidades especiais de escalas não proporcionais e unidades arbitrárias.

- **Completa.** Todos os 320 átomos de unidade e os 24 prefixos da UCUM 2.3, lidos do ficheiro oficial `ucum-essence.xml`, sem modificações, que está incorporado no crate.
- **Conforme.** Passa em todos os casos da suíte funcional de testes da UCUM: 570 casos de validação, além de nomes de exibição, conversão, multiplicação e divisão. A única exceção, o caso de conversão 3-124, espera um valor desatualizado de `[mu_0]`.
- **Zero dependências.** Sem dependências de execução (a única dependência de desenvolvimento é `criterion`, para benchmarks), sem código `unsafe` e sem pânicos (panic) com qualquer entrada (garantido pelo clippy). A ferramenta de linha de comandos e o gerador de dados fictícios são crates separados, pelo que não acrescentam nada à sua compilação.
- **Precisa.** Os fatores decimais são combinados de forma exata, pelo que `1 [in_i]` é exatamente `2.54 cm` e `1 [ft_i]` é exatamente `12 [in_i]`.
- **Erros úteis.** Os erros tipados incluem posições em bytes, como `missing '.' or '/' operator at position 3`.

Website: <https://ucum-rust.github.io/pt-pt/> · [Traduções](../../README.md#translations)

O crate `ucum` é a biblioteca, com as funcionalidades opcionais `fake` e `cli`; ele reúne `ucum-core` (a lógica), `ucum-fake` (dados fictícios para testes) e `ucum-cli` (o comando `ucum`).

## Instalação

```sh
cargo add ucum            # a biblioteca
cargo install ucum-cli         # a ferramenta de linha de comandos ucum
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)
cargo add --dev ucum-fake    # dados UCUM fictícios, aleatórios e válidos, para testes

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

## Início rápido

```rust
use ucum::{ucum, Quantity};

let ucum = ucum()?;

// Validar.
assert!(ucum.validate("mg/dL").is_ok());
assert!(ucum.validate("mg/12h").is_err());   // precisa de um operador: mg/(12.h)
assert!(ucum.validate("k[in_i]").is_err());  // prefixo numa unidade não métrica

// Converter, incluindo unidades especiais.
assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
assert!((ucum.convert(37.0, "Cel", "[degF]")? - 98.6).abs() < 1e-9);
assert!((ucum.convert(7.0, "[pH]", "mol/L")? - 1e-7).abs() < 1e-20);

// Forma canónica e comensurabilidade.
let joule = ucum.canonical("J")?;
assert_eq!((joule.magnitude(), joule.unit()), (1000.0, "g.m2.s-2".to_string()));
assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
assert!(!ucum.is_commensurable("[iU]", "[CFU]")?);

// Quantidades.
let speed = ucum.parse_quantity("36 km/h")?;
assert_eq!(ucum.convert_quantity(&speed, "m/s")?, Quantity::new(10.0, "m/s"));

// Nomes legíveis.
assert_eq!(ucum.display_name("m3.kg-1.s-2")?, "(meter ^ 3) * (kilogram ^ -1) * (second ^ -2)");
```

Também são aceites códigos sem distinção entre maiúsculas e minúsculas: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` resulta em `"mg/dl"`.

## Linha de comandos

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

Também: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (dados fictícios aleatórios e válidos do crate `ucum-fake`) e `ucum license`. O código de saída é 0 em caso de sucesso, 1 para uma unidade inválida ou uma conversão com falha, e 2 para um erro de uso.

## O que as regras da UCUM significam aqui

- **As unidades especiais** (UCUM §21–§23) são convertidas por meio de suas funções: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` e suas variantes, `bit_s`, `[p'diop]`, `%[slope]`, as potências homeopáticas e `[m/s2/Hz^(1/2)]`. Um prefixo ou um número escala o valor medido (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Usar uma delas em álgebra, como em `Cel/s` ou `Cel2`, é um `Error::SpecialUnit` tipado.
- **As unidades arbitrárias** (§24–§26) são, cada uma, a sua própria dimensão: `[iU]/L` converte-se em `[iU]/mL`, mas `[iU]` nunca se converte em `[CFU]`.
- **Uma `/` inicial** inverte apenas o componente que vem logo depois dela (§7), portanto `/s.m` é `m/s`.
- **As anotações** como `{RBC}` têm apenas a sintaxe verificada e, fora isso, são ignoradas.

Os detalhes normativos estão em [`spec/`](../../spec/README.md) (em inglês).

## Comparação com outros crates da UCUM

| Crate | Situação (dez. 2026) | Observações |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; depende de `thiserror`; lê o XML com `roxmltree` em tempo de compilação |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; orientado para o FHIRPath; `rust_decimal`, CLI, WASM; cerca de uma dúzia de dependências |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; zero dependências; incorpora a tabela oficial sem modificações; passa em toda a suíte funcional de testes |

## Desenvolvimento

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Consulte [`CLAUDE.md`](../../CLAUDE.md) e [`AGENTS.md`](../../AGENTS.md) para ver as regras do projeto, e [`CHANGELOG.md`](../../CHANGELOG.md) para ver o respetivo histórico.

## Licença

O código deste repositório é licenciado sob qualquer uma das seguintes licenças, à sua escolha: a [Licença MIT](../../LICENSES/mit/index.md), a [Licença Apache 2.0](../../LICENSES/apache-2.0/index.md), a [Licença BSD de 3 cláusulas](../../LICENSES/bsd-3-clause/index.md), a [Licença Pública Geral GNU v2.0](../../LICENSES/gpl-2.0-only/index.md) ou a [Licença Pública Geral GNU v3.0](../../LICENSES/gpl-3.0-only/index.md). Consulte [LICENSE.md](../../LICENSE.md) para mais detalhes.

**A tabela UCUM não está sob essas licenças.** `ucum-core/data/ucum-essence.xml` é a obra UCUM (UCUM Work). Seu aviso de licença, no inglês original:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

O texto completo está em [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). O crate distribui a tabela sem modificações, como essa licença exige.

A suíte funcional de testes em `ucum-core/tests/data/UcumFunctionalTests.xml` tem copyright © 2008–2009 de Grahame Grieve e colaboradores, e é licenciada sob a [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). São apenas dados de teste e não estão incluídos no crate publicado.

Este projeto é uma implementação independente. Não é afiliado à Regenstrief Institute, Inc. nem à The UCUM Organization, e não é por elas aprovado nem certificado.
