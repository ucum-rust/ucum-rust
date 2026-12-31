# Unités de mesure UCUM pour Rust

Analysez, validez, canonisez et convertissez des unités de mesure en Rust, avec la table UCUM officielle complète et zéro dépendance.

**ucum-rust** implémente l'[Unified Code for Units of Measure](https://ucum.org/) (UCUM, « code unifié pour les unités de mesure »), le système de codes qu'utilisent HL7 FHIR, LOINC et les systèmes de laboratoire pour échanger des unités telles que `mg/dL`, `10*3/uL`, `mm[Hg]` et `Cel`. Il analyse et valide les expressions d'unités, les réduit à leur forme canonique, teste leur commensurabilité et convertit les valeurs, y compris les unités spéciales sur des échelles non proportionnelles et les unités arbitraires.

- **Complet.** Les 320 atomes d'unités et les 24 préfixes d'UCUM 2.3, lus dans le fichier officiel et non modifié `ucum-essence.xml`, intégré à la crate.
- **Conforme.** Réussit tous les cas de la suite de tests fonctionnels d'UCUM : 570 cas de validation, ainsi que les noms d'affichage, la conversion, la multiplication et la division. La seule exception, le cas de conversion 3-124, attend une valeur périmée de `[mu_0]`.
- **Zéro dépendance.** Aucune dépendance d'exécution (la seule dépendance de développement est `criterion`, pour les benchmarks), aucun code `unsafe`, et aucune panique (panic) quelle que soit l'entrée (garanti par clippy). L'outil en ligne de commande et le générateur de données factices sont des crates distinctes ; ils n'ajoutent donc rien à votre compilation.
- **Précis.** Les facteurs décimaux sont combinés exactement : `1 [in_i]` vaut exactement `2.54 cm` et `1 [ft_i]` vaut exactement `12 [in_i]`.
- **Erreurs utiles.** Les erreurs typées indiquent des positions en octets, par exemple `missing '.' or '/' operator at position 3`.

Site web : <https://ucum-rust.github.io/fr-001/> · [Traductions](../../README.md#translations)

La crate `ucum` est la bibliothèque, avec les fonctionnalités optionnelles `fake` et `cli` ; elle enveloppe `ucum-core` (la logique), `ucum-fake` (des données factices pour les tests) et `ucum-cli` (la commande `ucum`).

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

## Démarrage rapide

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

Les codes insensibles à la casse sont aussi pris en charge : `ucum.parse_with("MG/DL", Case::Insensitive)?.to_string()` donne `"mg/dl"`.

## Ligne de commande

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

On dispose aussi de : `ucum commensurable A B`, `ucum search TEXTE`, `ucum table [--json]`, `ucum fake [KIND]` (des données factices aléatoires et valides, issues de la crate `ucum-fake`) et `ucum license`. Le code de sortie est 0 en cas de succès, 1 pour une unité invalide ou une conversion échouée, et 2 pour une erreur d'utilisation.

## Ce que signifient les règles d'UCUM ici

- **Unités spéciales** (UCUM §21–§23) : elles se convertissent par leurs fonctions : `Cel`, `[degF]`, `[degRe]`, `[pH]`, `Np`, `B` et ses variantes, `bit_s`, `[p'diop]`, `%[slope]`, les puissances homéopathiques et `[m/s2/Hz^(1/2)]`. Un préfixe ou un nombre met à l'échelle la valeur mesurée (`1 kCel` = 1273,15 K ; `10 dB` = 1 B). Les employer dans une algèbre d'unités, comme dans `Cel/s` ou `Cel2`, produit une erreur typée `Error::SpecialUnit`.
- **Unités arbitraires** (§24–§26) : chacune constitue sa propre dimension : `[iU]/L` se convertit en `[iU]/mL`, mais `[iU]` ne se convertit jamais en `[CFU]`.
- **Une barre oblique `/` en tête** n'inverse que le composant qui la suit immédiatement (§7), de sorte que `/s.m` équivaut à `m/s`.
- **Les annotations** telles que `{RBC}` sont vérifiées sur le plan syntaxique, puis ignorées.

Les détails normatifs figurent dans [`spec/`](../../spec/README.md).

## Comparaison avec d'autres crates UCUM

| Crate | État (déc. 2026) | Remarques |
|---|---|---|
| [`ucum-units`](https://crates.io/crates/ucum-units) | 0.1.0, 2026 | MIT ; dépend de `thiserror` ; lit le XML avec `roxmltree` à la compilation |
| [`octofhir-ucum`](https://crates.io/crates/octofhir-ucum) | 0.9, 2026 | Apache-2.0 ; orientée FHIRPath ; `rust_decimal`, CLI, WASM ; une douzaine de dépendances environ |
| **`ucum`** | 0.4.7 | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only` ; zéro dépendance ; intègre la table officielle non modifiée ; réussit toute la suite de tests fonctionnels |

## Développement

```sh
cargo test                            # unit, integration, functional suite, doctests
cargo clippy --all-targets -- -D warnings
cargo fmt
make ci-minimum-supported-rust-version  # check and test on Rust N-2 (MSRV) and N-1
make test-coverage                    # cargo-llvm-cov report
make test-benchmarks                  # criterion benchmarks
make publish                          # push the website subtree to the pages repo
```

Consultez [`CLAUDE.md`](../../CLAUDE.md) et [`AGENTS.md`](../../AGENTS.md) pour les règles du projet, et [`CHANGELOG.md`](../../CHANGELOG.md) pour son historique.

## Licence

Le code de ce dépôt est placé sous l'une quelconque des licences suivantes, à votre choix : la [MIT License](../../LICENSES/mit/index.md), l'[Apache License 2.0](../../LICENSES/apache-2.0/index.md), la [BSD 3-Clause License](../../LICENSES/bsd-3-clause/index.md), la [GNU General Public License v2.0](../../LICENSES/gpl-2.0-only/index.md) ou la [GNU General Public License v3.0](../../LICENSES/gpl-3.0-only/index.md). Voir [LICENSE.md](../../LICENSE.md) pour les détails.

**La table UCUM n'est pas soumise à ces licences.** `ucum-core/data/ucum-essence.xml` est l'œuvre UCUM (UCUM Work). Voici son avis de licence, dans l'original anglais :

> Copyright © Regenstrief Institute, Inc. All rights reserved.
> Licensed under the UCUM License (the "License"); you may not
> use this file except in compliance with the License. You may obtain a copy
> of the License at <https://unitsofmeasure.org/license>. Unless required by
> applicable law or agreed to in writing, software distributed under the
> License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
> CONDITIONS OF ANY KIND, either express or implied. See the License for the
> specific language governing permissions and limitations under the License.

Le texte intégral se trouve dans [`ucum-core/data/UCUM-LICENSE.md`](../../ucum-core/data/UCUM-LICENSE.md). La crate livre la table sans modification, comme l'exige cette licence.

La suite de tests fonctionnels `ucum-core/tests/data/UcumFunctionalTests.xml` est protégée par le droit d'auteur © 2008–2009 Grahame Grieve et ses contributeurs, et placée sous l'[Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). Il s'agit uniquement de données de test, non incluses dans la crate publiée.

Ce projet est une implémentation indépendante. Il n'est ni affilié à Regenstrief Institute, Inc. ou à The UCUM Organization, ni approuvé ni certifié par ceux-ci.
