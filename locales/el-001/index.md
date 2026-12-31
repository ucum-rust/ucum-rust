# Μονάδες μέτρησης UCUM για τη Rust

Αναλύστε, επικυρώστε, κανονικοποιήστε και μετατρέψτε μονάδες μέτρησης στη Rust, με τον πλήρη επίσημο πίνακα UCUM και μηδέν εξαρτήσεις.

Το **ucum-rust** υλοποιεί το [Unified Code for Units of Measure](https://ucum.org/) (UCUM), το σύστημα κωδικών που χρησιμοποιούν το HL7 FHIR, το LOINC και εργαστηριακά συστήματα για την ανταλλαγή μονάδων όπως `mg/dL`, `10*3/uL`, `mm[Hg]` και `Cel`. Αναλύει και επικυρώνει εκφράσεις μονάδων, τις ανάγει σε κανονική μορφή, ελέγχει τη συμμετρησιμότητα και μετατρέπει τιμές, συμπεριλαμβανομένων ειδικών μονάδων σε μη αναλογικές κλίμακες και αυθαίρετων μονάδων.

- **Πλήρες.** Και τα 320 άτομα μονάδων και 24 προθέματα του UCUM 2.3, από το επίσημο, αμετάβλητο `ucum-essence.xml`, ενσωματωμένο στο crate.
- **Συμβατό.** Περνά κάθε περίπτωση της λειτουργικής σουίτας δοκιμών UCUM: 570 περιπτώσεις επικύρωσης, καθώς και ονόματα εμφάνισης, μετατροπές, πολλαπλασιασμό και διαίρεση. Η μόνη εξαίρεση, η περίπτωση μετατροπής 3-124, αναμένει μια παρωχημένη τιμή του `[mu_0]`.
- **Μηδέν εξαρτήσεις.** Καμία εξάρτηση χρόνου εκτέλεσης (η μόνη dev-εξάρτηση είναι το `criterion` για τα benchmarks), κανένας `unsafe` κώδικας και κανένα panic σε οποιαδήποτε είσοδο (επιβάλλεται από το clippy). Το εργαλείο γραμμής εντολών και η γεννήτρια ψεύτικων δεδομένων είναι ξεχωριστά crates, επομένως δεν προσθέτουν τίποτα στο build σας.
- **Ακριβές.** Οι δεκαδικοί συντελεστές συνδυάζονται με ακρίβεια, ώστε `1 [in_i]` να ισούται ακριβώς με `2.54 cm` και `1 [ft_i]` ακριβώς με `12 [in_i]`.
- **Χρήσιμα σφάλματα.** Τα τυποποιημένα σφάλματα αναφέρουν θέσεις byte, όπως `missing '.' or '/' operator at position 3`.

Ιστότοπος: <https://ucum-rust.github.io/el-001/> · [Μεταφράσεις](../../README.md#translations)

Το crate `ucum` είναι η βιβλιοθήκη, με τα προαιρετικά features `fake` και `cli`· περιτυλίγει τα `ucum-core` (τη λογική), `ucum-fake` (ψεύτικα δεδομένα για δοκιμές) και `ucum-cli` (την εντολή `ucum`).

## Εγκατάσταση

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

## Γρήγορη εκκίνηση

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

Υποστηρίζονται επίσης κωδικοί χωρίς διάκριση πεζών-κεφαλαίων: το `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` δίνει `"mg/dl"`.

## Γραμμή εντολών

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

Επίσης: `ucum commensurable A B`, `ucum search TEXT`, `ucum table [--json]`, `ucum fake [KIND]` (τυχαία, έγκυρα ψεύτικα δεδομένα από το crate `ucum-fake`) και `ucum license`. Ο κωδικός εξόδου είναι 0 σε επιτυχία, 1 σε μη έγκυρη μονάδα ή αποτυχημένη μετατροπή και 2 σε σφάλμα χρήσης.

## Τι σημαίνουν εδώ οι κανόνες UCUM

- **Ειδικές μονάδες** (UCUM §21–§23) μετατρέπονται μέσω των συναρτήσεών τους: `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` και οι παραλλαγές της, `bit_s`, `[p'diop]`, `%[slope]`, οι ομοιοπαθητικές δυναμοποιήσεις και `[m/s2/Hz^(1/2)]`. Ένα πρόθεμα ή ένας αριθμός κλιμακώνει τη μετρούμενη τιμή (`1 kCel` = 1273.15 K· `10 dB` = 1 B). Η χρήση τους στην άλγεβρα, όπως `Cel/s` ή `Cel2`, επιστρέφει τυποποιημένο σφάλμα `Error::SpecialUnit`.
- **Αυθαίρετες μονάδες** (§24–§26) αποτελούν καθεμία τη δική της διάσταση: η `[iU]/L` μετατρέπεται σε `[iU]/mL`, αλλά η `[iU]` δεν μετατρέπεται ποτέ σε `[CFU]`.
- **Μία αρχική `/`** αντιστρέφει μόνο το στοιχείο αμέσως μετά από αυτή (§7), έτσι το `/s.m` είναι `m/s`.
- **Σχόλια (annotations)** όπως `{RBC}` ελέγχονται συντακτικά και κατά τα άλλα αγνοούνται.

Οι κανονιστικές λεπτομέρειες βρίσκονται στο [`spec/`](../../spec/README.md).

## Σύγκριση με άλλα crates UCUM

| Crate | Κατάσταση (Δεκ. 2026) | Σημειώσεις |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT· εξαρτάται από το `thiserror`· διαβάζει την XML με `roxmltree` κατά τη μεταγλώττιση |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0· προσανατολισμένο στο FHIRPath· `rust_decimal`, CLI, WASM· περίπου δώδεκα εξαρτήσεις |
| **`ucum`** | 0.4.6 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`· μηδέν εξαρτήσεις· ενσωματώνει τον αμετάβλητο επίσημο πίνακα· περνά όλη τη λειτουργική σουίτα δοκιμών |

## Ανάπτυξη

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Δείτε τα [`CLAUDE.md`](../../CLAUDE.md) και [`AGENTS.md`](../../AGENTS.md) για τους κανόνες του έργου, και το [`CHANGELOG.md`](../../CHANGELOG.md) για το ιστορικό του.

## Άδεια χρήσης

Ο κώδικας σε αυτό το αποθετήριο αδειοδοτείται κατά την επιλογή σας υπό [MIT License](../../LICENSES/mit/index.md), [Apache License 2.0](../../LICENSES/apache-2.0/index.md), [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) ή [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Δείτε το [LICENSE.md](../../LICENSE.md) για λεπτομέρειες.

**Ο πίνακας UCUM δεν καλύπτεται από αυτές τις άδειες.** Το `ucum-core/data/ucum-essence.xml` είναι το UCUM Work. Η σημείωση άδειας χρήσης του, στο πρωτότυπο αγγλικό κείμενο:

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Το πλήρες κείμενο βρίσκεται στο [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). Το crate διανέμει τον πίνακα αμετάβλητο, όπως απαιτεί αυτή η άδεια.

Η λειτουργική σουίτα δοκιμών στο `ucum-core/tests/data/UcumFunctionalTests.xml` φέρει πνευματικά δικαιώματα © 2008–2009 Grahame Grieve και συνεργάτες, υπό την [Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Αποτελεί μόνο δεδομένα δοκιμών και δεν περιλαμβάνεται στο δημοσιευμένο crate.

Αυτό το έργο είναι μια ανεξάρτητη υλοποίηση. Δεν συνδέεται, δεν εγκρίνεται και δεν πιστοποιείται από το Regenstrief Institute, Inc. ή το The UCUM Organization.
