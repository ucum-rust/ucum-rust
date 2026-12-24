# ucum-core

The logic of the [`ucum`](https://crates.io/crates/ucum) crate: parsing,
validation, canonical forms, commensurability, and conversion for the
[Unified Code for Units of Measure](https://ucum.org/) (UCUM). It has no
dependencies and embeds the unmodified official UCUM table.

Most programs should depend on `ucum`, which re-exports this crate and adds
optional features. Depend on `ucum-core` directly when you are building
another library on top of it.

```rust
assert_eq!(ucum_core::convert(1.0, "[ft_i]", "[in_i]")?, 12.0);
# Ok::<(), ucum_core::Error>(())
```

To convert many values between the same units, make a converter. It reads the
units once and gives the same results:

```rust
let to_meters = ucum_core::ucum()?.converter("[ft_i]", "m")?;
assert_eq!(to_meters.convert(10.0)?, 3.048);
# Ok::<(), ucum_core::Error>(())
```

## License

The code is `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`.
The embedded table is the UCUM Work, copyright Regenstrief Institute, Inc.,
used unmodified under the UCUM License, in `data/UCUM-LICENSE.md`.
