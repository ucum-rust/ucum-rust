# Rust માટે UCUM માપન એકમો

સંપૂર્ણ સત્તાવાર UCUM કોષ્ટક અને શૂન્ય નિર્ભરતાઓ સાથે Rust માં માપન એકમોનું પદચ્છેદન, માન્યતા ચકાસણી, કેનોનિકલ સ્વરૂપ અને રૂપાંતરણ કરો.

**ucum-rust** એ [Unified Code for Units of Measure](https://ucum.org/) (UCUM) નો અમલ કરે છે — તે કોડ સિસ્ટમ જેનો ઉપયોગ HL7 FHIR, LOINC અને પ્રયોગશાળા પ્રણાલીઓ `mg/dL`, `10*3/uL`, `mm[Hg]` અને `Cel` જેવા એકમોના વિનિમય માટે કરે છે. તે એકમ અભિવ્યક્તિઓનું પદચ્છેદન અને માન્યતા ચકાસે છે, તેમને કેનોનિકલ સ્વરૂપમાં લાવે છે, સમમાપતા (commensurability) ચકાસે છે અને મૂલ્યોનું રૂપાંતરણ કરે છે, જેમાં બિન-પ્રમાણસર માપદંડો પરના વિશિષ્ટ એકમો અને મનસ્વી એકમોનો સમાવેશ થાય છે.

- **સંપૂર્ણ.** UCUM 2.2 ના તમામ 312 એકમ અણુઓ અને 24 ઉપસર્ગો, crate માં સમાવિષ્ટ સત્તાવાર, અપરિવર્તિત `ucum-essence.xml` માંથી વાંચેલા.
- **અનુરૂપ.** UCUM ફંક્શનલ ટેસ્ટ સ્યુટના દરેક કેસને પાસ કરે છે: 558 માન્યતા કેસ, ઉપરાંત ડિસ્પ્લે નામો, રૂપાંતરણ, ગુણાકાર અને ભાગાકાર.
- **શૂન્ય નિર્ભરતાઓ.** કોઈ રનટાઈમ નિર્ભરતા નથી (બેન્ચમાર્ક માટે માત્ર `criterion` dev-dependency છે), કોઈ `unsafe` કોડ નથી, અને કોઈપણ ઇનપુટ પર panic થતું નથી (clippy દ્વારા અમલી).
- **ચોક્કસ.** દશાંશ પરિબળો ચોકસાઈપૂર્વક જોડાય છે, તેથી `1 [in_i]` બરાબર `2.54 cm` અને `1 [ft_i]` બરાબર `12 [in_i]` થાય છે.
- **મદદરૂપ ભૂલો.** ટાઈપ કરેલી ભૂલોમાં બાઈટ સ્થાન હોય છે, જેમ કે `missing '.' or '/' operator at position 3`.

વેબસાઈટ: <https://ucum-rust.github.io/gu-001/> · [અનુવાદો](../../README.md#translations)

આ crate નું નામ `ucum-rust` છે કારણ કે crates.io પર `ucum` નામ પહેલેથી લેવાયેલું છે; લાઈબ્રેરી `ucum_rust` તરીકે આયાત થાય છે અને બાઈનરી `ucum` છે.

## સ્થાપન

```sh
cargo add ucum-rust            # the library
cargo install ucum-rust        # the ucum command-line tool
```

## ઝડપી શરૂઆત

```rust
use ucum_rust::{ucum, Quantity};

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

કેસ-અસંવેદનશીલ કોડ પણ સમર્થિત છે: `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` પરિણામ `"mg/dl"` આપે છે.

## કમાન્ડ લાઈન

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

ઉપરાંત: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]` અને `ucum license`. સફળતા પર એક્ઝિટ કોડ 0, અમાન્ય એકમ અથવા નિષ્ફળ રૂપાંતરણ પર 1, અને વપરાશ ભૂલ પર 2 હોય છે.

## અહીં UCUM નિયમોનો અર્થ

- **વિશિષ્ટ એકમો** (UCUM §21–§23) તેમના કાર્યો દ્વારા રૂપાંતરિત થાય છે: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` અને તેના પ્રકારો, `bit_s`, `[p'diop]`, `%[slope]`, હોમિયોપેથિક પોટેન્સીઓ અને `[m/s2/Hz^(1/2)]`. ઉપસર્ગ અથવા સંખ્યા માપેલ મૂલ્યને સ્કેલ કરે છે (`1 kCel` = 1273.15 K; `10 dB` = 1 B). બીજગણિતમાં તેનો ઉપયોગ, જેમ કે `Cel/s` અથવા `Cel2`, ટાઈપ કરેલી `Error::SpecialUnit` ભૂલ આપે છે.
- **મનસ્વી એકમો** (§24–§26) દરેક પોતાનું અલગ પરિમાણ છે: `[iU]/L` નું `[iU]/mL` માં રૂપાંતરણ થાય છે, પરંતુ `[iU]` ક્યારેય `[CFU]` માં રૂપાંતરિત થતું નથી.
- **શરૂઆતનો `/`** ફક્ત તેની તરત પછીના ઘટકને જ ઊંધો કરે છે (§7), તેથી `/s.m` એટલે `m/s`.
- **ટિપ્પણીઓ (annotations)** જેમ કે `{RBC}` વાક્યરચના માટે ચકાસાય છે અને અન્યથા અવગણવામાં આવે છે.

માનક વિગતો [`spec/`](../../spec/README.md) માં છે.

## અન્ય UCUM crates સાથે સરખામણી

| Crate | સ્થિતિ (ડિસે. 2026) | નોંધો |
|---|---|---|
| [`ucum`](https://crates.io/crates/ucum) | 0.1.0, છેલ્લું પ્રકાશન 2020 | આંશિક: એકમ કોષ્ટકો 6–23 અને મનસ્વી એકમો અમલી નથી; CeCILL-B |
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT; `thiserror` પર નિર્ભર; બિલ્ડ સમયે `roxmltree` વડે XML વાંચે છે |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0; FHIRPath-કેન્દ્રિત; `rust_decimal`, CLI, WASM; આશરે એક ડઝન નિર્ભરતાઓ |
| **`ucum-rust`** | 0.1.3 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`; શૂન્ય નિર્ભરતાઓ; અપરિવર્તિત સત્તાવાર કોષ્ટક સમાવે છે; સંપૂર્ણ ફંક્શનલ ટેસ્ટ સ્યુટ પાસ કરે છે |

## વિકાસ

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

પ્રોજેક્ટના નિયમો માટે [`CLAUDE.md`](../../CLAUDE.md) અને [`AGENTS.md`](../../AGENTS.md) તથા ઇતિહાસ માટે [`CHANGELOG.md`](../../CHANGELOG.md) જુઓ.

## લાઈસન્સ

આ રિપોઝિટરીમાંનો કોડ તમારી પસંદગી મુજબ [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) અથવા [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md) હેઠળ લાઈસન્સ પ્રાપ્ત છે. વિગતો માટે [LICENSE.md](../../LICENSE.md) જુઓ.

**UCUM કોષ્ટક આ લાઈસન્સ હેઠળ નથી.** `data/ucum-essence.xml` એ UCUM Work છે. તેની લાઈસન્સ સૂચના, મૂળ અંગ્રેજીમાં:

> Copyright 1999-2024 Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License, Version 1.1 (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

સંપૂર્ણ લખાણ [`data/UCUM-LICENSE.md`](../../data/UCUM-LICENSE.md) માં છે. આ લાઈસન્સની જરૂરિયાત મુજબ crate કોષ્ટકને કોઈ ફેરફાર વિના વિતરિત કરે છે.

`tests/data/UcumFunctionalTests.xml` માંનો ફંક્શનલ ટેસ્ટ સ્યુટ © 2008–2009 Grahame Grieve અને યોગદાનકર્તાઓના કૉપિરાઇટ હેઠળ છે, અને [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html) હેઠળ લાઈસન્સ પ્રાપ્ત છે. તે માત્ર પરીક્ષણ ડેટા છે અને પ્રકાશિત crate માં સામેલ નથી.

આ પ્રોજેક્ટ એક સ્વતંત્ર અમલીકરણ છે. તે Regenstrief Institute, Inc. અથવા The UCUM Organization સાથે સંકળાયેલ, સમર્થિત કે પ્રમાણિત નથી.
