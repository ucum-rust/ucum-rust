# 05 — Special units

Special units measure on non-ratio scales (§21): temperatures with an
offset zero, logarithmic levels, and a few others. The table marks them
`isSpecial="yes"` and defines each as a function of a proper unit,
`f(value Unit)`.

## Rules

**Rule 1.** The functions are implemented as follows, where `x` is the
value in the special unit, `r` the value in the function's proper unit
(`value × Unit`), and `c` the canonical value:

| Function | Units | `r` from `x` |
|---|---|---|
| `Cel` | `Cel` | `x + 273.15` (in K) |
| `degF` | `[degF]` | `x + 459.67` (in 5/9 K) |
| `degRe` | `[degRe]` | `x + 218.52` (in 5/4 K) |
| `tanTimes100`, `100tan` | `[p'diop]`, `%[slope]` | `c = atan(x / 100)` radians |
| `hpX`, `hpC`, `hpM`, `hpQ` | `[hp'_X]` … | `10^-x`, `100^-x`, `1000^-x`, `50000^-x` |
| `pH` | `[pH]` | `10^-x` (in mol/l) |
| `ln` | `Np` | `e^x` |
| `lg` | `B`, `B[W]`, `B[kW]` | `10^x` |
| `lgTimes2` | `B[SPL]`, `B[V]`, `B[mV]`, `B[uV]`, `B[10.nV]` | `10^(x/2)` |
| `sqrt` | `[m/s2/Hz^(1/2)]` | `x²` |
| `ld` | `bit_s` | `2^x` |

For the two tangent functions the canonical unit of angle is the radian,
so the angle is computed in radians directly whichever proper unit (`rad`
or `deg`) the table names. Each function is restricted to its invertible
domain (`|c| < π/2` for `tanTimes100` / `100tan`, `x ≥ 0` and `r ≥ 0` for
`sqrt`, and `r > 0` for logarithmic, potency, and `pH` functions); values
outside those domains yield non-finite results (`Error::NonFinite` in
conversions). A table naming any other function fails to load
(`EssenceError::UnknownFunction`).

**Rule 2.** A special unit may be scaled by a prefix, by numbers, and by
dimensionless proper units; together these form the scale α (§22). A value
`x` converts to canonical as `f⁻¹(α·x)` and back as `f(c) / α`. So
`1 kCel` is 1273.15 K and `10 dB` is `1 B`. For matching functions and
references, check the input domain and apply the ratio of the two scales
directly. Combine logarithmic powers and scale ratios before rounding if
an intermediate would overflow or underflow. For square-root units, check
the input sign before scaling and combine the scale factors so only the
final square or root needs to fit in an `f64`.
For tiny angles, combine the scales and the factor of 100 when the
intermediate angle would lose precision or round to zero. For temperatures
with a finite scaled input, preserve representable results when an
intermediate in kelvins or in the target's reference unit overflows.
For conversions among kelvins and the temperature scales in spec/05 rule 1,
keep their common freezing point exact (`273.15 K`, `0 Cel`, `32 [degF]`,
`0 [degRe]`). Keep absolute zero exact across all four scales as well.
Measure from the nearer point so small differences retain their sign.
At the switch, map the midpoint directly (`136.575 K`, `-136.575 Cel`,
`-213.835 [degF]`, `-109.26 [degRe]`). Increasing the input across this
boundary must never decrease the result, including with scaled units.
Celsius and Réaumur share a zero at freezing, so combine their scale
factors before rounding near freezing or if scaling would overflow.
If a custom table changes the reference magnitudes, use the functions
with those references.

**Rule 3.** Anything else is `Error::SpecialUnit` with a
`SpecialUnitMisuse`: an exponent other than 1 (`Exponent`); a special unit
divided into something or after a leading `/` (`Inverted`); two special
units (`Multiple`); a special unit times or over a dimensioned unit, such as
`Cel/s` (`WithDimensionedUnit`). These expressions are still
syntactically valid; `validate` accepts them.

**Rule 4.** A special unit has no canonical multiple, so `canonical`
returns `SpecialUnitMisuse::NoRatioScale`; commensurability and conversion
work.
