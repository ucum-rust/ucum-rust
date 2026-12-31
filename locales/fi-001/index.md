# UCUM-mittayksiköt Rustille

Jäsennä, validoi, kanonisoi ja muunna mittayksiköitä Rustissa täydellisen virallisen UCUM-taulukon avulla ja ilman riippuvuuksia.

**ucum-rust** toteuttaa [Unified Code for Units of Measure](https://ucum.org/) -standardin (UCUM), eli koodijärjestelmän, jota HL7 FHIR, LOINC ja laboratoriojärjestelmät käyttävät yksiköiden, kuten `mg/dL`, `10*3/uL`, `mm[Hg]` ja `Cel`, välittämiseen. Se jäsentää ja validoi yksikkölausekkeet, sieventää ne kanoniseen muotoon, testaa yhteismitallisuuden ja muuntaa arvot, mukaan lukien epäsuhteellisten asteikkojen erikoisyksiköt ja mielivaltaiset yksiköt.

- **Täydellinen.** Kaikki 320 yksikköatomia ja 24 etuliitettä UCUM 2.3:sta luettuna virallisesta, muuttamattomasta `ucum-essence.xml`-tiedostosta, joka on upotettu crateen.
- **Standardinmukainen.** Läpäisee kaikki UCUM:n toiminnallisen testisarjan tapaukset: 570 validointitapausta sekä näyttönimet, muunnokset, kertolaskun ja jakolaskun. Ainoa poikkeus, muunnostapaus 3-124, odottaa vakion `[mu_0]` vanhentunutta arvoa.
- **Nolla riippuvuutta.** Ei ajonaikaisia riippuvuuksia (ainoa dev-riippuvuus on `criterion` suorituskykytestejä varten), ei `unsafe`-koodia eikä panikointia millään syötteellä (clippyn varmistama). Komentorivityökalu ja tekaistun datan generaattori ovat erillisiä crate-paketteja, joten ne eivät lisää mitään käännökseesi.
- **Tarkka.** Kymmenkertoimet yhdistetään tarkasti, joten `1 [in_i]` on täsmälleen `2.54 cm` ja `1 [ft_i]` täsmälleen `12 [in_i]`.
- **Hyödylliset virheet.** Tyypitetyt virheet sisältävät tavuposition, esimerkiksi `missing '.' or '/' operator at position 3`.

Verkkosivusto: <https://ucum-rust.github.io/fi-001/> · [Käännökset](../../README.md#translations)

Crate `ucum` on kirjasto, jossa on valinnaiset ominaisuudet `fake` ja `cli`; se kokoaa yhteen paketit `ucum-core` (logiikka), `ucum-fake` (tekaistu testidata) ja `ucum-cli` (komento `ucum`).

## Asennus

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

## Pika-aloitus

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

Myös kirjainkoosta riippumattomat koodit ovat tuettuja: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` tuottaa `"mg/dl"`.

## Komentorivi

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

Lisäksi: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (satunnaista, kelvollista tekaistua dataa cratesta `ucum-fake`) ja `ucum license`. Paluukoodi on 0 onnistuessa, 1 virheellisen yksikön tai epäonnistuneen muunnoksen yhteydessä ja 2 käyttövirheessä.

## Mitä UCUM:n säännöt tarkoittavat tässä

- **Erikoisyksiköt** (UCUM §21–§23) muunnetaan funktioidensa kautta: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` ja sen muunnelmat, `bit_s`, `[p'diop]`, `%[slope]`, homeopaattiset potenssit ja `[m/s2/Hz^(1/2)]`. Etuliite tai luku skaalaa mitattua arvoa (`1 kCel` = 1273.15 K; `10 dB` = 1 B). Niiden käyttäminen algebrassa, kuten `Cel/s` tai `Cel2`, palauttaa tyypitetyn virheen `Error::SpecialUnit`.
- **Mielivaltaiset yksiköt** (§24–§26) muodostavat kukin oman dimensionsa: `[iU]/L` muuntuu yksikköön `[iU]/mL`, mutta `[iU]` ei koskaan muunnu yksikköön `[CFU]`.
- **Alussa oleva `/`** kääntää vain välittömästi sen jäljessä olevan komponentin (§7), joten `/s.m` on `m/s`.
- **Huomautukset**, kuten `{RBC}`, tarkistetaan syntaksin osalta ja muuten ohitetaan.

Normatiiviset yksityiskohdat ovat kansiossa [`spec/`](../../spec/README.md).

## Vertailu muihin UCUM-crateihin

| Crate | Tila (joulu 2026) | Huomautukset |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; riippuu `thiserror`-cratesta; lukee XML:n käännösaikana `roxmltree`-kirjastolla |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; FHIRPath-painotteinen; `rust_decimal`, CLI, WASM; noin tusina riippuvuutta |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; nolla riippuvuutta; sisältää muuttamattoman virallisen taulukon; läpäisee koko toiminnallisen testisarjan |

## Kehitys

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Katso projektin säännöt tiedostoista [`CLAUDE.md`](../../CLAUDE.md) ja [`AGENTS.md`](../../AGENTS.md) sekä historia tiedostosta [`CHANGELOG.md`](../../CHANGELOG.md).

## Lisenssi

Tämän arkiston koodi on lisensoitu valintasi mukaan jollakin seuraavista lisensseistä: [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) tai [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Katso lisätiedot tiedostosta [LICENSE.md](../../LICENSE.md).

**UCUM-taulukko ei kuulu näiden lisenssien piiriin.** `ucum-core/data/ucum-essence.xml` on UCUM Work. Sen lisenssi-ilmoitus alkuperäisellä englannin kielellä:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Koko teksti on tiedostossa [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Crate jakelee taulukon muuttamattomana, kuten kyseinen lisenssi edellyttää.

Tiedostossa `ucum-core/tests/data/UcumFunctionalTests.xml` olevan toiminnallisen testisarjan tekijänoikeudet kuuluvat © 2008–2009 Grahame Grievelle ja avustajille, ja se on lisensoitu [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html) -lisenssillä. Se on vain testiaineistoa eikä sisälly julkaistuun crateen.

Tämä projekti on itsenäinen toteutus. Se ei ole sidoksissa Regenstrief Institute, Inc:iin tai The UCUM Organizationiin eikä niiden hyväksymä tai sertifioima.
