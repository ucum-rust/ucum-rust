# UCUM-Maßeinheiten für Rust

Maßeinheiten in Rust parsen, validieren, kanonisieren und umrechnen – mit der vollständigen offiziellen UCUM-Tabelle und ohne Abhängigkeiten.

**ucum-rust** implementiert den [Unified Code for Units of Measure](https://ucum.org/) (UCUM), das Codesystem, mit dem HL7 FHIR, LOINC und Laborsysteme Einheiten wie `mg/dL`, `10*3/uL`, `mm[Hg]` und `Cel` austauschen. Es parst und validiert Einheitenausdrücke, führt sie auf die kanonische Form zurück, prüft ihre Kommensurabilität und rechnet Werte um, einschließlich spezieller Einheiten auf Nicht-Verhältnisskalen und arbiträrer Einheiten.

- **Vollständig.** Alle 320 Einheitenatome und 24 Präfixe von UCUM 2.3, gelesen aus der offiziellen, unveränderten `ucum-essence.xml`, die im Crate eingebettet ist.
- **Konform.** Besteht jeden Fall der funktionalen UCUM-Testsuite: 570 Validierungsfälle sowie Anzeigenamen, Umrechnung, Multiplikation und Division. Die einzige Ausnahme, der Umrechnungsfall 3-124, erwartet einen veralteten Wert von `[mu_0]`.
- **Keine Abhängigkeiten.** Keine Laufzeitabhängigkeiten (die einzige Dev-Abhängigkeit ist `criterion` für Benchmarks), kein `unsafe`-Code und bei keiner Eingabe Panics (von clippy erzwungen). Das Kommandozeilenwerkzeug und der Fake-Daten-Generator sind eigene Crates und fügen Ihrem Build daher nichts hinzu.
- **Präzise.** Dezimalfaktoren werden exakt verrechnet, sodass `1 [in_i]` genau `2.54 cm` und `1 [ft_i]` genau `12 [in_i]` ist.
- **Hilfreiche Fehler.** Typisierte Fehler enthalten Byte-Positionen, etwa `missing '.' or '/' operator at position 3`.

Website: <https://ucum-rust.github.io/de-001/> · [Übersetzungen](../../README.md#translations)

Das Crate `ucum` ist die Bibliothek, mit den optionalen Features `fake` und `cli`; es bündelt `ucum-core` (die Logik), `ucum-fake` (Fake-Daten für Tests) und `ucum-cli` (den Befehl `ucum`).

## Installation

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

## Schnellstart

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

Codes ohne Beachtung der Groß- und Kleinschreibung werden ebenfalls unterstützt: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` ergibt `"mg/dl"`.

## Kommandozeile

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

Außerdem: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (zufällige, gültige Fake-Daten aus dem Crate `ucum-fake`) und `ucum license`. Der Exit-Status ist 0 bei Erfolg, 1 bei einer ungültigen Einheit oder fehlgeschlagenen Umrechnung und 2 bei einem Aufruffehler.

## Was die UCUM-Regeln hier bedeuten

- **Spezielle Einheiten** (UCUM §21–§23) werden über ihre Funktionen umgerechnet: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` und seine Varianten, `bit_s`, `[p'diop]`, `%[slope]`, die homöopathischen Potenzen und `[m/s2/Hz^(1/2)]`. Ein Präfix oder eine Zahl skaliert den gemessenen Wert (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Die Verwendung in der Algebra, etwa in `Cel/s` oder `Cel2`, ergibt einen typisierten `Error::SpecialUnit`.
- **Arbiträre Einheiten** (§24–§26) bilden jeweils eine eigene Dimension: `[iU]/L` lässt sich in `[iU]/mL` umrechnen, `[iU]` aber nie in `[CFU]`.
- **Ein führendes `/`** invertiert nur die unmittelbar folgende Komponente (§7), daher ist `/s.m` gleich `m/s`.
- **Annotationen** wie `{RBC}` werden auf Syntax geprüft und ansonsten ignoriert.

Die normativen Details stehen in [`spec/`](../../spec/README.md).

## Vergleich mit anderen UCUM-Crates

| Crate | Status (Dez. 2026) | Hinweise |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; hängt von `thiserror` ab; liest das XML zur Build-Zeit mit `roxmltree` |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; auf FHIRPath ausgerichtet; `rust_decimal`, CLI, WASM; rund ein Dutzend Abhängigkeiten |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; keine Abhängigkeiten; bettet die unveränderte offizielle Tabelle ein; besteht die vollständige funktionale Testsuite |

## Entwicklung

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Die Regeln des Projekts stehen in [`CLAUDE.md`](../../CLAUDE.md) und [`AGENTS.md`](../../AGENTS.md), seine Geschichte in [`CHANGELOG.md`](../../CHANGELOG.md).

## Lizenz

Der Code in diesem Repository steht wahlweise unter einer der folgenden Lizenzen: [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) oder [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Einzelheiten stehen in [LICENSE.md](../../LICENSE.md).

**Die UCUM-Tabelle fällt nicht unter diese Lizenzen.** `ucum-core/data/ucum-essence.xml` ist das UCUM Work. Sein Lizenzhinweis im englischen Original:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Der vollständige Text steht in [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Das Crate liefert die Tabelle unverändert aus, wie es diese Lizenz verlangt.

Die funktionale Testsuite in `ucum-core/tests/data/UcumFunctionalTests.xml` unterliegt dem Copyright © 2008–2009 Grahame Grieve und Mitwirkende und steht unter der [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Sie besteht nur aus Testdaten und ist nicht im veröffentlichten Crate enthalten.

Dieses Projekt ist eine unabhängige Implementierung. Es steht in keiner Verbindung zu Regenstrief Institute, Inc. oder The UCUM Organization und wird weder von ihnen unterstützt noch zertifiziert.
