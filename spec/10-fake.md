# 10 — Random fake data

The `ucum-fake` crate generates random UCUM data for tests, fixtures,
fuzzing seeds, demos, and documentation: atoms, prefixes, simple units,
whole expressions, quantities, commensurable pairs, worked conversions, and
invalid expressions. `ucum fake` exposes it on the command line
(spec/09 rule 5).

## Rules

**Rule 1.** `ucum-fake` depends only on `ucum-core` (spec/01 rule 2).
Its randomness is a built-in SplitMix64 generator, `Rng`. It is not
cryptographically secure and is documented as such.

**Rule 2.** Output is a pure function of the table, the `Config`, and the
seed: the same three give the same sequence on every platform and in every
process. The exception is the `result` of a conversion that involves a
special unit: it uses `f64` functions such as `ln` and `powf`, whose last
digits Rust does not guarantee across platforms. Anything chosen from a map is chosen in sorted order (spec/01
rule 6). An unseeded generator (`from_entropy`) differs from run to run.

**Rule 3.** Every expression and simple unit the generator returns
canonicalizes with the same table, except the lone special units that
rule 5 allows, which validate. A candidate the library rejects is never
returned; the generator draws again, and after a bounded number of draws
returns a plain atom from the table.

**Rule 4.** A prefix is put only on a metric atom (spec/03 rule 3). The
`10*` and `10^` atoms appear only with an exponent, as numeric factors.

**Rule 5.** A special unit (spec/05) appears only alone, optionally with a
prefix, never multiplied, divided, or raised to a power (spec/05 rule 3).
Special units appear only when `Config::special_probability` is above 0;
it is 0 by default. For expressions, pairs and conversions the probability
selects whether the result includes a special unit. Choose once per result
and keep that choice across retries. A custom table without a suitable
partner or finite result may fall back to proper units (rule 8).

**Rule 6.** A commensurable pair is two different expressions for which
`is_commensurable` is true. A conversion is such a pair with a positive
value and the finite result that `convert` gives for it. A zero or
subnormal result is kept only when converting it back gives the value, so a
value lost to underflow is never offered as equal to 0. The one exception is
a custom table too small to offer two commensurable expressions, such as one
unit and no prefixes: there the pair is the same unit twice, so that no
method fails (rule 8).

**Rule 7.** An invalid expression is one that `validate` rejects. It is
built by a known way of breaking an expression (a dangling or doubled
operator, an unbalanced parenthesis, an unknown atom, a prefix on a
non-metric atom, digits glued to a unit, a space, or an unclosed
annotation) and checked before it is returned. When constructing a
non-metric prefix error, apply the same everyday prefix and atom filters
as for valid units (rule 9).

**Rule 8.** Building a generator fails, with `FakeError::EmptyTable`,
only when the table has no ratio-scale atom that canonicalizes; after
that, no generator method fails or panics. Every method also finishes in
bounded time whatever the `Config`: groups nest no deeper than
`MAX_DEPTH` (spec/02 rule 9), and one expression has at most about 256
components.

**Rule 9.** `Config::common` and `Config::arbitrary` apply to `atom` and
`prefix` as well as to units and expressions: `common` limits both to everyday
codes, and `arbitrary` set to false leaves arbitrary atoms out. Exponents
never exceed `Config::max_exponent` in magnitude, including exponents on powers of ten. For ordinary units
a maximum of 1 allows only -1, since an exponent of 1 is not written.
