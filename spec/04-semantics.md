# 04 — Semantics

## Rules

**Rule 1.** Each atom's meaning is computed once, when the table loads, by
evaluating its definition recursively (spec/07 rule 4).

**Rule 2.** Terms evaluate strictly left to right; `.` and `/` have equal
precedence (§7). `m/s/kg` is `(m/s)/kg`.

**Rule 3.** An exponent applies to the prefix as well as the atom: `cm3` is
1e-6 m³ (§9). Exponent arithmetic is checked; overflow is
`Error::ExponentOverflow`, never a wrap or a panic.

**Rule 4.** The canonical form of a proper unit is a positive magnitude
times a product of the seven base units (`m`, `s`, `g`, `rad`, `K`,
`C`, `cd`) and arbitrary units (spec/06) raised to non-zero integer
powers. Note that the base unit of mass is the gram, as in UCUM.

**Rule 5.** A canonical unit prints as its codes in byte order joined by
`.`, each followed by its exponent unless that is 1, e.g. `C2.g-1.m-2.s`;
a dimensionless unit prints as `1`.

**Rule 6.** Two units are commensurable when their canonical exponents are
identical. Special units compare by their function's proper unit
(spec/05 rule 1). Converting between units that are not commensurable is
`Error::NotCommensurable`, which names both canonical dimensions.

**Rule 7.** Converting `v` from unit `a` to unit `b` computes
`v × magnitude(a) / magnitude(b)` for proper units, and goes through the
special functions otherwise (spec/05 rule 2). The input value `v` and
the converted result must be finite (`Error::NonFinite` when either is
infinite or NaN).

**Rule 8.** Magnitudes are kept as `mantissa × 10^exponent` with an
integer exponent, so the decimal factors UCUM is built from (prefixes,
`10*`, values such as `254e-2`) combine without rounding; a conversion
between proper units rounds once, at the end. `1 [in_i]` is exactly
`2.54 cm` and `1 [ft_i]` exactly `12 [in_i]`. A result that is infinite
or NaN is `Error::NonFinite`. A canonical magnitude must also be positive
when expressed as an `f64`. Check this when returning a canonical form,
after combining any scales that cancel.
Converting to an otherwise valid, commensurable unit expression whose
overall scale is zero retains the `Error::NonFinite` division-by-zero
diagnostic, whereas malformed targets, non-commensurable targets, and
zero divisors still report their parse, special-unit, or dimension
errors.

**Rule 9.** Multiplying or dividing two quantities gives the result in
canonical units: `1.5 g × 2 m = 3 g.m`, and dividing commensurable
quantities gives a pure number with unit `1` (functional test 4-103).
Special units cannot take part, and both quantity values must be finite
(`Error::NonFinite`). `compare` validates both units and commensurability
first, returns `None` if either value is NaN, and returns
`Error::NonFinite` if either value is infinite.

**Rule 10.** A quantity's text form is a decimal number, whitespace, and a
unit expression; a bare number has the unit `1`. The number must be finite. `Quantity` implements `FromStr` using the shared registry.
