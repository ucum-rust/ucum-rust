---
name: ucum-rust-skill
description: Use the ucum-rust crate or the ucum CLI to validate, canonicalize, compare, and convert UCUM unit expressions (mg/dL, mmol/L, Cel, [degF], [iU]/L) in Rust code or on the command line, and ucum-random to generate valid fake UCUM data for tests. Use when a task involves UCUM codes, FHIR Quantity units, lab-unit conversion, or UCUM test fixtures in Rust.
---

# Using ucum-rust

`ucum-rust` implements UCUM 2.2 with zero runtime dependencies. Library: `ucum_rust`.
CLI binary: `ucum`, from the `ucum-cli` crate. Fake data: the `ucum-random` crate.

## Install

```sh
cargo add ucum-rust        # library
cargo install ucum-cli     # CLI
cargo add --dev ucum-random  # fake data for tests
```

## Library

```rust
use ucum_rust::{ucum, Case, Quantity};

let u = ucum()?;                                   // shared, loaded once
u.validate("mg/dL")?;                              // Err for "mg/12h"
let k = u.convert(98.6, "[degF]", "Cel")?;         // 37.0
let c = u.canonical("J")?;                         // 1000 g.m2.s-2
assert!(u.is_commensurable("mmol/L", "umol/mL")?);
let q = u.convert_quantity(&u.parse_quantity("36 km/h")?, "m/s")?;
let e = u.parse_with("MG/DL", Case::Insensitive)?; // "mg/dl"
let name = u.display_name("m/s2")?;
# Ok::<(), ucum_rust::Error>(())
```

Free functions `ucum_rust::{validate, parse, parse_with, parse_quantity,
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
ucum random quantity -n 10 --seed 7 --common   # fake data; kinds: atom prefix unit
                                               # expression quantity pair conversion invalid
```

The CLI exits with 0 on success, 1 on an invalid expression, failed
conversion, unsuccessful search or incompatible dimensions, and 2 on
usage errors including arguments that cannot be decoded as UTF-8.

## Fake data (ucum-random)

```rust,ignore
use ucum_random::{Config, Generator};

let mut fake = Generator::seeded(42)?;               // same seed, same data
let e = fake.expression();                           // canonicalizes
let q = fake.quantity();                             // "12.5 mg/dL"-style
let (a, b) = fake.commensurable_pair();              // is_commensurable(a, b)
let c = fake.conversion();                           // c.result == convert(c.value, c.from, c.to)
let bad = fake.invalid_expression();                 // validate(bad) is Err
let mut lab = Generator::seeded(1)?.with_config(Config::default().with_common(true));
```

The `Rng` is SplitMix64: reproducible, not cryptographic.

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
- A leading `/` inverts only the next component: `/s.m` is `m/s`.
- `{annotations}` are syntax-checked and otherwise ignored.
- Results are `f64`; compare with a tolerance except for exact decimal
  factors like `[in_i]` → `cm`.
