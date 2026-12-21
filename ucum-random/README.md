# ucum-random

Random, **valid** fake data for the
[Unified Code for Units of Measure](https://ucum.org/) (UCUM), built on
[`ucum-rust`](https://crates.io/crates/ucum-rust).

- **Always valid.** Every generated expression is checked by `ucum-rust`
  before it is returned: expressions canonicalize, pairs are
  commensurable, conversions carry the library's own result, and invalid
  expressions are always rejected.
- **Reproducible.** A seed fixes the whole sequence, on every platform.
- **Shaped to taste.** A `Config` controls length, nesting, exponents,
  prefixes, annotations, numeric factors, special units (`Cel`, `[pH]`),
  arbitrary units (`[iU]`), and an everyday-units mode (`mg/dL`, `mmol/L`).
- **No dependencies** besides `ucum-rust`, which itself has none. The
  built-in generator is SplitMix64; it is not for cryptography.

Use it for test fixtures, property and fuzz tests of anything that handles
UCUM units (FHIR `Quantity` validators, lab-result pipelines, unit
converters), demo data, and documentation.

## Install

```sh
cargo add ucum-random            # usually as a dev-dependency: cargo add --dev ucum-random
cargo install ucum-cli           # `ucum random` on the command line
```

## Quick start

```rust
use ucum_random::{Config, Generator};

let ucum = ucum_rust::ucum()?;
let mut fake = Generator::seeded(42)?;

// A whole unit expression, e.g. "kg.m/s2" or "10*3/uL".
let expression = fake.expression();
assert!(ucum.canonical(&expression).is_ok());

// A value with a unit, e.g. "12.5 mg/dL".
let quantity = fake.quantity();
assert!(ucum.parse_quantity(&quantity.to_string()).is_ok());

// Two units for the same kind of quantity, e.g. ("[ft_i]", "cm").
let (a, b) = fake.commensurable_pair();
assert!(ucum.is_commensurable(&a, &b)?);

// A worked conversion: value, from, to, and the library's result.
let c = fake.conversion();
assert_eq!(c.result, ucum.convert(c.value, &c.from, &c.to)?);

// Something a validator must reject, e.g. "m..s" or "k[in_i]".
assert!(ucum.validate(&fake.invalid_expression()).is_err());

// Everyday units only, with special units such as Cel and [degF] now and then.
let mut lab = Generator::seeded(7)?
    .with_config(Config::default().with_common(true).with_special_probability(0.1));
for q in std::iter::repeat_with(|| lab.quantity()).take(3) {
    println!("{q}");
}
# Ok::<(), Box<dyn std::error::Error>>(())
```

## What it generates

| Method | Example | Guarantee |
|---|---|---|
| `atom()` | `[in_i]` (an `&Atom`) | from the table |
| `prefix()` | `k` (an `Option<&Prefix>`) | from the table |
| `unit()` | `mg`, `kPa`, `[iU]` | canonicalizes; prefixes only on metric atoms |
| `expression()` / `expressions()` | `kg.m/s2`, `mmol/L`, `/s{beats}` | canonicalizes (a lone special unit validates) |
| `value()` | `12.5` | positive, 1–4 significant digits |
| `quantity()` | `12.5 mg/dL` | parses with `parse_quantity` |
| `commensurable_pair()` | `([ft_i], cm)` | `is_commensurable` is true |
| `conversion()` | `2 [ft_i] = 24 [in_i]` | result equals `convert` |
| `invalid_expression()` | `m..s`, `(m.s`, `k[in_i]` | `validate` rejects it |

The rules are in [`spec/10-random.md`](https://github.com/ucum-rust/ucum-rust/blob/main/spec/10-random.md).

## Examples

```sh
cargo run -p ucum-random --example fixtures        # CSV of fake lab results
cargo run -p ucum-random --example fuzz_validator  # property-test a validator
cargo run -p ucum-random --example quiz            # a unit-conversion quiz
```

## On the command line

```console
$ ucum random quantity --count 3 --seed 3 --common
70 eq.mK
19.1 [gal_us]3
50 W{beats}
$ ucum random conversion --count 2 --seed 3 --common --special 0.3
0.006	[degF]	-17.7744444444444	Cel
0.48	[mi_i]	2534.4	[ft_i]
```

See `ucum random --help` for every option.

## License

`MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`. The
UCUM table it draws from is embedded in `ucum-rust` under the UCUM License;
see that crate.
