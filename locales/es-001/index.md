# Unidades de medida UCUM para Rust

Analiza, valida, canonicaliza y convierte unidades de medida en Rust, con la tabla oficial completa de UCUM y cero dependencias.

**ucum-rust** implementa el [Código Unificado para Unidades de Medida](https://ucum.org/) (Unified Code for Units of Measure, UCUM), el sistema de códigos que HL7 FHIR, LOINC y los sistemas de laboratorio usan para intercambiar unidades como `mg/dL`, `10*3/uL`, `mm[Hg]` y `Cel`. Analiza y valida expresiones de unidades, las reduce a su forma canónica, comprueba su conmensurabilidad y convierte valores, incluidas las unidades especiales de escalas no proporcionales y las unidades arbitrarias.

- **Completa.** Los 320 átomos de unidad y los 24 prefijos de UCUM 2.3, leídos del archivo oficial `ucum-essence.xml`, sin modificar, que está incluido en el crate.
- **Conforme.** Pasa todos los casos de la suite funcional de pruebas de UCUM: 570 casos de validación, además de nombres para mostrar, conversión, multiplicación y división. La única excepción, el caso de conversión 3-124, espera un valor obsoleto de `[mu_0]`.
- **Cero dependencias.** Sin dependencias de ejecución (la única dependencia de desarrollo es `criterion`, para benchmarks), sin código `unsafe` y sin pánicos (panic) con ninguna entrada (lo exige clippy). La herramienta de línea de comandos y el generador de datos ficticios son crates independientes, por lo que no añaden nada a tu compilación.
- **Precisa.** Los factores decimales se combinan de forma exacta, así que `1 [in_i]` es exactamente `2.54 cm` y `1 [ft_i]` es exactamente `12 [in_i]`.
- **Errores útiles.** Los errores tipados incluyen posiciones en bytes, como `missing '.' or '/' operator at position 3`.

Sitio web: <https://ucum-rust.github.io/es-001/> · [Traducciones](../../README.md#translations)

El crate `ucum` es la biblioteca, con las funcionalidades opcionales `fake` y `cli`; envuelve a `ucum-core` (la lógica), `ucum-fake` (datos ficticios para pruebas) y `ucum-cli` (el comando `ucum`).

## Instalación

```sh
cargo add ucum            # la biblioteca
cargo install ucum-cli         # la herramienta de línea de comandos ucum
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)
cargo add --dev ucum-fake    # datos UCUM ficticios, aleatorios y válidos, para pruebas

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

## Inicio rápido

```rust
use ucum::{ucum, Quantity};

let ucum = ucum()?;

// Validar.
assert!(ucum.validate("mg/dL").is_ok());
assert!(ucum.validate("mg/12h").is_err());   // necesita un operador: mg/(12.h)
assert!(ucum.validate("k[in_i]").is_err());  // prefijo en una unidad no métrica

// Convertir, incluidas las unidades especiales.
assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
assert!((ucum.convert(37.0, "Cel", "[degF]")? - 98.6).abs() < 1e-9);
assert!((ucum.convert(7.0, "[pH]", "mol/L")? - 1e-7).abs() < 1e-20);

// Forma canónica y conmensurabilidad.
let joule = ucum.canonical("J")?;
assert_eq!((joule.magnitude(), joule.unit()), (1000.0, "g.m2.s-2".to_string()));
assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
assert!(!ucum.is_commensurable("[iU]", "[CFU]")?);

// Cantidades.
let speed = ucum.parse_quantity("36 km/h")?;
assert_eq!(ucum.convert_quantity(&speed, "m/s")?, Quantity::new(10.0, "m/s"));

// Nombres legibles.
assert_eq!(ucum.display_name("m3.kg-1.s-2")?, "(meter ^ 3) * (kilogram ^ -1) * (second ^ -2)");
```

También se admiten códigos sin distinción entre mayúsculas y minúsculas: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` devuelve `"mg/dl"`.

## Línea de comandos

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

También: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (datos ficticios aleatorios y válidos del crate `ucum-fake`) y `ucum license`. El código de salida es 0 si todo va bien, 1 si la unidad no es válida o la conversión falla, y 2 si hay un error de uso.

## Qué significan aquí las reglas de UCUM

- **Las unidades especiales** (UCUM §21–§23) se convierten mediante sus funciones: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` y sus variantes, `bit_s`, `[p'diop]`, `%[slope]`, las potencias homeopáticas y `[m/s2/Hz^(1/2)]`. Un prefijo o un número escala el valor medido (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Usar una de ellas en el álgebra, como en `Cel/s` o `Cel2`, es un `Error::SpecialUnit` tipado.
- **Las unidades arbitrarias** (§24–§26) son cada una su propia dimensión: `[iU]/L` se convierte a `[iU]/mL`, pero `[iU]` nunca se convierte a `[CFU]`.
- **Una `/` inicial** invierte solo el componente que la sigue (§7), así que `/s.m` es `m/s`.
- **Las anotaciones** como `{RBC}` solo se comprueban en su sintaxis y, por lo demás, se ignoran.

Los detalles normativos están en [`spec/`](../../spec/README.md) (en inglés).

## Comparación con otros crates de UCUM

| Crate | Estado (dic. 2026) | Notas |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; depende de `thiserror`; lee el XML con `roxmltree` en tiempo de compilación |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; orientado a FHIRPath; `rust_decimal`, CLI, WASM; una docena de dependencias |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; cero dependencias; incluye la tabla oficial sin modificar; pasa la suite funcional completa |

## Desarrollo

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Consulta [`CLAUDE.md`](../../CLAUDE.md) y [`AGENTS.md`](../../AGENTS.md) para ver las reglas del proyecto, y [`CHANGELOG.md`](../../CHANGELOG.md) para ver su historial.

## Licencia

El código de este repositorio se licencia bajo cualquiera de las siguientes licencias, a tu elección: la [Licencia MIT](../../LICENSES/mit/index.md), la [Licencia Apache 2.0](../../LICENSES/apache-2.0/index.md), la [Licencia BSD de 3 cláusulas](../../LICENSES/bsd-3-clause/index.md), la [Licencia Pública General de GNU v2.0](../../LICENSES/gpl-2.0-only/index.md) o la [Licencia Pública General de GNU v3.0](../../LICENSES/gpl-3.0-only/index.md). Consulta [LICENSE.md](../../LICENSE.md) para más detalles.

**La tabla UCUM no está bajo esas licencias.** `ucum-core/data/ucum-essence.xml` es la obra UCUM (UCUM Work). Su aviso de licencia, en el inglés original:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

El texto completo está en [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). El crate incluye la tabla sin modificar, como exige esa licencia.

La suite funcional de pruebas de `ucum-core/tests/data/UcumFunctionalTests.xml` tiene copyright © 2008–2009 de Grahame Grieve y colaboradores, y se licencia bajo la [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Son solo datos de prueba y no se incluyen en el crate publicado.

Este proyecto es una implementación independiente. No está afiliado a Regenstrief Institute, Inc. ni a The UCUM Organization, ni cuenta con su respaldo o certificación.
