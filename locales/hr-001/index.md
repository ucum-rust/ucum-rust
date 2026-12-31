# Mjerne jedinice UCUM za Rust

Parsirajte, provjeravajte, svodite na kanonski oblik i pretvarajte mjerne jedinice u Rustu, uz potpunu službenu tablicu UCUM i bez vanjskih ovisnosti.

**ucum-rust** implementira [Unified Code for Units of Measure](https://ucum.org/) (UCUM), sustav kodova koji HL7 FHIR, LOINC i laboratorijski sustavi koriste za razmjenu jedinica poput `mg/dL`, `10*3/uL`, `mm[Hg]` i `Cel`. Parsira i provjerava izraze jedinica, svodi ih na kanonski oblik, ispituje sumjerljivost i pretvara vrijednosti, uključujući posebne jedinice na neproporcionalnim ljestvicama i proizvoljne jedinice.

- **Potpun.** Svih 320 atoma jedinica i 24 prefiksa sustava UCUM 2.3, učitanih iz službene, neizmijenjene datoteke `ucum-essence.xml` ugrađene u crate.
- **Sukladan.** Prolazi svaki slučaj funkcijskog skupa testova UCUM: 570 slučajeva provjere valjanosti, uz nazive za prikaz, pretvorbe, množenje i dijeljenje. Jedina iznimka, slučaj pretvorbe 3-124, očekuje zastarjelu vrijednost `[mu_0]`.
- **Nula ovisnosti.** Nema ovisnosti u vremenu izvođenja (jedina razvojna ovisnost je `criterion` za mjerenja performansi), nema `unsafe` koda i nema panike ni za kakav ulaz (osigurava clippy). Alat naredbenog retka i generator lažnih podataka zasebni su crateovi, pa ne dodaju ništa vašem buildu.
- **Precizan.** Dekadski faktori kombiniraju se egzaktno, tako da je `1 [in_i]` točno `2.54 cm`, a `1 [ft_i]` točno `12 [in_i]`.
- **Korisne poruke o pogreškama.** Tipizirane pogreške navode položaje bajtova, primjerice `missing '.' or '/' operator at position 3`.

Web-stranica: <https://ucum-rust.github.io/hr-001/> · [Prijevodi](../../README.md#translations)

Crate `ucum` je biblioteka s neobaveznim značajkama `fake` i `cli`; obuhvaća `ucum-core` (logiku), `ucum-fake` (lažne podatke za testove) i `ucum-cli` (naredbu `ucum`).

## Instalacija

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

## Brzi početak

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

Podržani su i kodovi neosjetljivi na veličinu slova: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` daje `"mg/dl"`.

## Naredbeni redak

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

Također: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (nasumični, valjani lažni podaci iz cratea `ucum-fake`) i `ucum license`. Izlazni status je 0 pri uspjehu, 1 pri nevaljanoj jedinici ili neuspjeloj pretvorbi te 2 pri pogrešci u uporabi.

## Što ovdje znače pravila UCUM

- **Posebne jedinice** (UCUM §21–§23) pretvaraju se putem svojih funkcija: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` i njezine varijante, `bit_s`, `[p'diop]`, `%[slope]`, homeopatske potencije i `[m/s2/Hz^(1/2)]`. Prefiks ili broj skalira izmjerenu vrijednost (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Njihova uporaba u algebri, kao `Cel/s` ili `Cel2`, vraća tipiziranu pogrešku `Error::SpecialUnit`.
- **Proizvoljne jedinice** (§24–§26) čine svaka svoju dimenziju: `[iU]/L` pretvara se u `[iU]/mL`, ali se `[iU]` nikada ne pretvara u `[CFU]`.
- **Početni `/`** invertira samo komponentu neposredno nakon sebe (§7), pa je `/s.m` isto što i `m/s`.
- **Anotacije** poput `{RBC}` provjeravaju se sintaktički i inače se zanemaruju.

Normativne pojedinosti nalaze se u [`spec/`](../../spec/README.md).

## Usporedba s drugim UCUM crateovima

| Crate | Stanje (pro. 2026.) | Napomene |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; ovisi o `thiserror`; čita XML pomoću `roxmltree` pri prevođenju |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; usmjeren na FHIRPath; `rust_decimal`, CLI, WASM; oko desetak ovisnosti |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; nula ovisnosti; ugrađuje neizmijenjenu službenu tablicu; prolazi cijeli skup funkcijskih testova |

## Razvoj

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Pogledajte [`CLAUDE.md`](../../CLAUDE.md) i [`AGENTS.md`](../../AGENTS.md) za pravila projekta te [`CHANGELOG.md`](../../CHANGELOG.md) za njegovu povijest.

## Licenca

Kod u ovom repozitoriju licenciran je po vašem izboru pod jednom od sljedećih licenci: [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) ili [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Pojedinosti potražite u [LICENSE.md](../../LICENSE.md).

**Tablica UCUM nije pod tim licencama.** `ucum-core/data/ucum-essence.xml` je UCUM Work. Njezina obavijest o licenci, na izvornom engleskom jeziku:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Cijeli tekst nalazi se u [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Crate isporučuje tablicu neizmijenjenu, kako ta licenca zahtijeva.

Skup funkcijskih testova u `ucum-core/tests/data/UcumFunctionalTests.xml` zaštićen je autorskim pravom © 2008–2009 Grahame Grieve i suradnici te je licenciran pod [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). To su samo testni podaci i nisu uključeni u objavljeni crate.

Ovaj projekt je neovisna implementacija. Nije povezan s Regenstrief Institute, Inc. ni The UCUM Organization, niti ga oni podržavaju ili certificiraju.
