# Unità di misura UCUM per Rust

Analizza, convalida, canonicalizza e converti unità di misura in Rust, con la tabella UCUM ufficiale completa e zero dipendenze.

**ucum-rust** implementa lo [Unified Code for Units of Measure](https://ucum.org/) (UCUM), il sistema di codifica che HL7 FHIR, LOINC e i sistemi di laboratorio usano per scambiare unità come `mg/dL`, `10*3/uL`, `mm[Hg]` e `Cel`. Analizza e convalida le espressioni di unità, le riduce alla forma canonica, verifica la commensurabilità e converte i valori, comprese le unità speciali su scale non proporzionali e le unità arbitrarie.

- **Completo.** Tutti i 320 atomi di unità e i 24 prefissi di UCUM 2.3, letti dal file ufficiale e non modificato `ucum-essence.xml`, incorporato nel crate.
- **Conforme.** Supera ogni caso della suite di test funzionali di UCUM: 570 casi di convalida, più nomi visualizzati, conversione, moltiplicazione e divisione. L'unica eccezione, il caso di conversione 3-124, si aspetta un valore superato di `[mu_0]`.
- **Zero dipendenze.** Nessuna dipendenza di runtime (l'unica dipendenza di sviluppo è `criterion`, per i benchmark), nessun codice `unsafe` e nessun panic con qualsiasi input (verificato da clippy). Lo strumento da riga di comando e il generatore di dati fittizi sono crate separati, quindi non aggiungono nulla alla tua build.
- **Preciso.** I fattori decimali sono combinati in modo esatto, quindi `1 [in_i]` equivale esattamente a `2.54 cm` e `1 [ft_i]` esattamente a `12 [in_i]`.
- **Errori utili.** Gli errori tipizzati riportano le posizioni in byte, come `missing '.' or '/' operator at position 3`.

Website: <https://ucum-rust.github.io/it-001/> · [Traduzioni](../../README.md#translations)

Il crate `ucum` è la libreria, con le funzionalità opzionali `fake` e `cli`; racchiude `ucum-core` (la logica), `ucum-fake` (dati fittizi per i test) e `ucum-cli` (il comando `ucum`).

## Installazione

```sh
cargo add ucum            # la libreria
cargo install ucum-cli         # lo strumento da riga di comando ucum
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)
cargo add --dev ucum-fake    # dati UCUM fittizi, casuali e validi, per i test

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

## Avvio rapido

```rust
use ucum::{ucum, Quantity};

let ucum = ucum()?;

// Convalida.
assert!(ucum.validate("mg/dL").is_ok());
assert!(ucum.validate("mg/12h").is_err());   // serve un operatore: mg/(12.h)
assert!(ucum.validate("k[in_i]").is_err());  // prefisso su un'unità non metrica

// Conversione, comprese le unità speciali.
assert_eq!(ucum.convert(1.0, "[in_i]", "cm")?, 2.54);
assert!((ucum.convert(37.0, "Cel", "[degF]")? - 98.6).abs() < 1e-9);
assert!((ucum.convert(7.0, "[pH]", "mol/L")? - 1e-7).abs() < 1e-20);

// Forma canonica e commensurabilità.
let joule = ucum.canonical("J")?;
assert_eq!((joule.magnitude(), joule.unit()), (1000.0, "g.m2.s-2".to_string()));
assert!(ucum.is_commensurable("mmol/L", "umol/mL")?);
assert!(!ucum.is_commensurable("[iU]", "[CFU]")?);

// Quantità.
let speed = ucum.parse_quantity("36 km/h")?;
assert_eq!(ucum.convert_quantity(&speed, "m/s")?, Quantity::new(10.0, "m/s"));

// Nomi leggibili.
assert_eq!(ucum.display_name("m3.kg-1.s-2")?, "(meter ^ 3) * (kilogram ^ -1) * (second ^ -2)");
```

Sono supportati anche i codici senza distinzione tra maiuscole e minuscole: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` restituisce `"mg/dl"`.

## Riga di comando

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

Inoltre: `ucum commensurable A B`, `ucum search TESTO`, `ucum table [--json]`, `ucum fake [KIND]` (dati fittizi casuali e validi dal crate `ucum-fake`) e `ucum license`. Il codice di uscita è 0 in caso di successo, 1 per un'unità non valida o una conversione non riuscita e 2 per un errore di utilizzo.

## Cosa significano qui le regole UCUM

- **Unità speciali** (UCUM §21–§23) si convertono tramite le rispettive funzioni: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` e le sue varianti, `bit_s`, `[p'diop]`, `%[slope]`, le potenze omeopatiche e `[m/s2/Hz^(1/2)]`. Un prefisso o un numero scala il valore misurato (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Usare una di queste unità nell'algebra, come in `Cel/s` o `Cel2`, genera un `Error::SpecialUnit` tipizzato.
- **Unità arbitrarie** (§24–§26) costituiscono ciascuna una dimensione a sé: `[iU]/L` si converte in `[iU]/mL`, ma `[iU]` non si converte mai in `[CFU]`.
- **Una `/` iniziale** inverte solo il componente che la segue (§7), quindi `/s.m` equivale a `m/s`.
- **Le annotazioni** come `{RBC}` vengono controllate sul piano sintattico e per il resto ignorate.

I dettagli normativi si trovano in [`spec/`](../../spec/README.md).

## Confronto con altri crate UCUM

| Crate | Stato (dic. 2026) | Note |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; dipende da `thiserror`; legge l'XML con `roxmltree` in fase di compilazione |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; orientato a FHIRPath; `rust_decimal`, CLI, WASM; circa una dozzina di dipendenze |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; zero dipendenze; incorpora la tabella ufficiale non modificata; supera l'intera suite di test funzionali |

## Sviluppo

```sh
cargo test                            # unit test, integrazione, suite funzionale, doctest
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # pubblica il subtree del sito nel repository pages
```

Le regole del progetto sono in [`CLAUDE.md`](../../CLAUDE.md) e [`AGENTS.md`](../../AGENTS.md); la sua storia è in [`CHANGELOG.md`](../../CHANGELOG.md).

## Licenza

Il codice di questo repository è concesso in licenza a scelta con una qualsiasi tra la [MIT License](../../LICENSES/mit/index.md), la [Apache License 2.0](../../LICENSES/apache-2.0/index.md), la [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), la [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) o la [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Per i dettagli vedi [LICENSE.md](../../LICENSE.md).

**La tabella UCUM non è soggetta a queste licenze.** `ucum-core/data/ucum-essence.xml` è l'UCUM Work. Il suo avviso di licenza, nell'inglese originale:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Il testo completo è in [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Il crate include la tabella senza modifiche, come richiede tale licenza.

La suite di test funzionali in `ucum-core/tests/data/UcumFunctionalTests.xml` è protetta da copyright © 2008–2009 Grahame Grieve e collaboratori, concessa in licenza con la [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Contiene solo dati di test e non è inclusa nel crate pubblicato.

Questo progetto è un'implementazione indipendente. Non è affiliato a Regenstrief Institute, Inc. né a The UCUM Organization, né da essi approvato o certificato.
