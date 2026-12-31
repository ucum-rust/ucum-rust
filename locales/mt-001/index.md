# Unitajiet ta' kejl UCUM għal Rust

Analizza, ivvalida, kanonizza u ikkonverti l-unitajiet ta' kejl f'Rust, bit-tabella uffiċjali sħiħa tal-UCUM u mingħajr ebda dipendenza.

**ucum-rust** jimplimenta l-[Unified Code for Units of Measure](https://ucum.org/) (UCUM), is-sistema ta' kodiċijiet li jużaw HL7 FHIR, LOINC u sistemi tal-laboratorji biex jiskambjaw unitajiet bħal `mg/dL`, `10*3/uL`, `mm[Hg]` u `Cel`. Jipparseja u jivvalida l-espressjonijiet tal-unitajiet, inaqqashom għall-forma kanonika, jittestja l-kommensurabbiltà u jikkonverti l-valuri, inklużi unitajiet speċjali fuq skali mhux proporzjonali u unitajiet arbitrarji.

- **Komplut.** L-320 atomu ta' unitajiet u l-24 prefiss kollha tal-UCUM 2.3, moqrija mill-fajl uffiċjali u mhux mibdul `ucum-essence.xml`, li huwa inkorporat fil-crate.
- **Konformi.** Jgħaddi minn kull każ fis-suite ta' testijiet funzjonali tal-UCUM: 570 każ ta' validazzjoni, flimkien ma' ismijiet tal-wiri, konverżjonijiet, multiplikazzjoni u diviżjoni. L-unika eċċezzjoni, il-każ ta' konverżjoni 3-124, jistenna valur antikwat ta' `[mu_0]`.
- **Żero dipendenzi.** L-ebda dipendenza runtime (l-unika dipendenza tal-iżvilupp hija `criterion` għall-benchmarks), l-ebda kodiċi `unsafe` u l-ebda panic fuq ebda input (infurzat minn clippy). L-għodda tal-linja tal-kmand u l-ġeneratur ta' data falza huma crates separati, għalhekk ma jżidu xejn mal-build tiegħek.
- **Preċiż.** Il-fatturi deċimali jingħaqdu b'eżattezza, hekk li `1 [in_i]` huwa eżattament `2.54 cm` u `1 [ft_i]` huwa eżattament `12 [in_i]`.
- **Żbalji utli.** L-iżbalji b'tip jinkludu l-pożizzjoni tal-bytes, bħal `missing '.' or '/' operator at position 3`.

Sit elettroniku: <https://ucum-rust.github.io/mt-001/> · [Traduzzjonijiet](../../README.md#translations)

Il-crate `ucum` huwa l-librerija, bil-features mhux obbligatorji `fake` u `cli`; jiġbor fih `ucum-core` (il-loġika), `ucum-fake` (data falza għat-testijiet) u `ucum-cli` (il-kmand `ucum`).

## Installazzjoni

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

## Bidu malajr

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

Kodiċijiet li ma jiddistingwux ittri kbar minn żgħar huma appoġġjati wkoll: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` jagħti `"mg/dl"`.

## Linja tal-kmand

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

Ukoll: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (data falza każwali u valida mill-crate `ucum-fake`) u `ucum license`. L-istatus tal-ħruġ huwa 0 fuq suċċess, 1 fuq unità invalida jew konverżjoni li falliet, u 2 fuq żball tal-użu.

## X'jfissru hawn ir-regoli tal-UCUM

- **Unitajiet speċjali** (UCUM §21–§23) jiġu kkonvertiti permezz tal-funzjonijiet tagħhom: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` u l-varjanti tagħha, `bit_s`, `[p'diop]`, `%[slope]`, il-potenzi omeopatiċi u `[m/s2/Hz^(1/2)]`. Prefiss jew numru jiskala l-valur imkejjel (`1 kCel` = 1273.15 K; `10 dB` = 1 B). L-użu tagħhom fl-alġebra, bħal `Cel/s` jew `Cel2`, jirritorna l-iżball b'tip `Error::SpecialUnit`.
- **Unitajiet arbitrarji** (§24–§26) huma kull waħda d-dimensjoni tagħha stess: `[iU]/L` jikkonverti għal `[iU]/mL`, iżda `[iU]` qatt ma jikkonverti għal `[CFU]`.
- **`/` fil-bidu** jaqleb biss il-komponent eżatt warajh (§7), għalhekk `/s.m` huwa `m/s`.
- **Annotazzjonijiet** bħal `{RBC}` jiġu vverifikati għas-sintassi u altrimenti jiġu injorati.

Id-dettalji normattivi jinsabu fi [`spec/`](../../spec/README.md).

## Tqabbil ma' crates oħra tal-UCUM

| Crate | Status (Diċ. 2026) | Noti |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; jiddependi fuq `thiserror`; jaqra l-XML b'`roxmltree` waqt il-kumpilazzjoni |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; orjentat lejn FHIRPath; `rust_decimal`, CLI, WASM; madwar tużżana dipendenzi |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; żero dipendenzi; jinkorpora t-tabella uffiċjali mhux mibdula; jgħaddi mis-suite sħiħa ta' testijiet funzjonali |

## Żvilupp

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Ara [`CLAUDE.md`](../../CLAUDE.md) u [`AGENTS.md`](../../AGENTS.md) għar-regoli tal-proġett, u [`CHANGELOG.md`](../../CHANGELOG.md) għall-istorja tiegħu.

## Liċenzja

Il-kodiċi f'dan ir-repożitorju huwa liċenzjat skont l-għażla tiegħek taħt kwalunkwe waħda minn [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) jew [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Ara [LICENSE.md](../../LICENSE.md) għad-dettalji.

**It-tabella UCUM mhijiex taħt dawk il-liċenzji.** `ucum-core/data/ucum-essence.xml` hija l-UCUM Work. L-avviż tal-liċenzja tagħha, bl-Ingliż oriġinali:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

It-test sħiħ jinsab fi [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Il-crate jqassam it-tabella mingħajr tibdil, kif titlob dik il-liċenzja.

Is-suite ta' testijiet funzjonali fi `ucum-core/tests/data/UcumFunctionalTests.xml` għandha drittijiet tal-awtur © 2008–2009 Grahame Grieve u kontributuri, liċenzjata taħt l-[Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Hija biss dejta għat-testijiet u mhijiex inkluża fil-crate ippubblikat.

Dan il-proġett huwa implimentazzjoni indipendenti. Mhuwiex affiljat ma', approvat minn, jew iċċertifikat minn Regenstrief Institute, Inc. jew The UCUM Organization.
