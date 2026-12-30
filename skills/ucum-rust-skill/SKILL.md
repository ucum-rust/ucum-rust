---
name: ucum-rust-skill
description: Use the ucum crate or the ucum CLI to validate, canonicalize, compare, and convert UCUM unit expressions (mg/dL, mmol/L, Cel, [degF], [iU]/L) in Rust code or on the command line, and ucum-fake to generate valid fake UCUM data for tests. Use when a task involves UCUM codes, FHIR Quantity units, lab-unit conversion, or UCUM test fixtures in Rust.
---

# Using ucum-rust

The `ucum` crate implements UCUM 2.3 with zero third-party dependencies by default.
Features: `fake` (`ucum::fake`), `cli` (`ucum::cli`), `full`. Logic: `ucum-core`.
CLI binary: `ucum`, from the `ucum-cli` crate. Fake data: the `ucum-fake` crate.

## Install

```sh
cargo add ucum        # library
cargo install ucum-cli     # CLI
brew install ucum-rust/tap/ucum  # CLI without Rust, on macOS or Linux
winget install ucum              # CLI without Rust, on Windows (coming soon)
choco install ucum               # CLI without Rust, on Windows (coming soon)
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # CLI without Rust, on Windows (coming soon)
cargo add --dev ucum-fake  # fake data for tests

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

## Library

```rust
use ucum::{ucum, Case, Quantity};

let u = ucum()?;                                   // shared, loaded once
u.validate("mg/dL")?;                              // Err for "mg/12h"
let k = u.convert(98.6, "[degF]", "Cel")?;         // 37.0
let many = u.converter("[degF]", "Cel")?;          // for many values: many.convert(98.6)?
let c = u.canonical("J")?;                         // 1000 g.m2.s-2
assert!(u.is_commensurable("mmol/L", "umol/mL")?);
let q = u.convert_quantity(&u.parse_quantity("36 km/h")?, "m/s")?;
let e = u.parse_with("MG/DL", Case::Insensitive)?; // "mg/dl"
let name = u.display_name("m/s2")?;
# Ok::<(), ucum::Error>(())
```

Free functions `ucum::{validate, parse, parse_with, parse_quantity,
convert, canonical, is_commensurable, display_name}` wrap the shared registry,
and `ast::Expression` and `Quantity` implement `FromStr`. `Ucum::from_xml` loads
another `ucum-essence.xml` revision.

## CLI

```sh
ucum validate mg/dL 'kg.m/s2'     # tab-separated valid/invalid lines
ucum convert 98.6 '[degF]' Cel    # 37
ucum canonical 'mmol/L'           # 6.02214076e23 m-3
ucum commensurable mmol/L umol/mL
ucum display 'm3.kg-1.s-2'
ucum info '[in_i]'
ucum search inch
ucum table --json
ucum fake quantity -n 10 --seed 7 --common   # fake data; kinds: atom prefix unit
                                               # expression quantity pair conversion invalid
```

The CLI exits with 0 on success, 1 on an invalid expression, failed
conversion, unsuccessful search or incompatible dimensions, and 2 on
usage errors including arguments that cannot be decoded as UTF-8.

Help flags before `--` take precedence over usage errors. Use `-V` or `--version` alone. `ucum convert -1e-3 m m` accepts a signed exponent. `fake invalid --common` uses everyday codes for nonmetric prefix errors.

## Fake data (ucum-fake)

Use `ucum fake conversion --special 1` for a special unit in every conversion.
`--max-exponent` also bounds powers of ten.

```rust,ignore
use ucum_fake::{Config, Generator};

let mut fake = Generator::seeded(42)?;               // same seed, same data
let e = fake.expression();                           // canonicalizes
let q = fake.quantity();                             // "12.5 mg/dL"-style
let (a, b) = fake.commensurable_pair();              // is_commensurable(a, b)
let c = fake.conversion();                           // c.result == convert(c.value, c.from, c.to)
let bad = fake.invalid_expression();                 // validate(bad) is Err
let mut lab = Generator::seeded(1)?.with_config(Config::default().with_common(true));
```

The `Rng` is SplitMix64: reproducible, not cryptographic.

`Ucum::compare` checks both source domains and uses the first unit's
ordering even when only the reverse conversion is finite. If one conversion
rounds to equality and the other distinguishes zero from a nonzero value,
the latter determines the order. A finite logarithmic level represents a
positive quantity even if conversion rounds to zero or overflows. The order
still follows the first unit, including decreasing scales such as `[pH]`.
It applies no tolerance, and a conversion can be off by a few units
in the last place. To compare measurements, `convert` one and allow a tolerance.

## Pitfalls

- Expressions are case-sensitive by default: `mL` not `ML`; use
  `Case::Insensitive` or `--case-insensitive` for the c/i codes.
- Numbers need an operator: `mg/(12.h)`, not `mg/12h`.
- Integer factors must be positive. `0.m` fails validation with
  `ParseError::ZeroFactor`. The exponent in `m0` and the value in `0 m`
  are valid.
- Use `convert` directly for very large or small scales. They may cancel
  even when `canonical` would return `Error::NonFinite` for each unit.
- Special units (`Cel`, `[degF]`, `[pH]`, `B[SPL]`, …) convert only
  as whole units; `Cel/s` validates but `convert`/`canonical` return
  `Error::SpecialUnit`.
- Arbitrary units (`[iU]`, `[CFU]`) each form their own dimension.
- The standard temperature scales convert exactly at absolute zero and freezing.
  `273.15 K`, `32 [degF]`, `0 Cel` and `0 [degRe]` compare equal.
- A leading `/` inverts only the next component: `/s.m` is `m/s`.
- `{annotations}` are syntax-checked and otherwise ignored.
- Results are `f64`; compare with a tolerance except for exact decimal
  factors like `[in_i]` → `cm`.
