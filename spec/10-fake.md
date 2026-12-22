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
process. Anything chosen from a map is chosen in sorted order (spec/01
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
it is 0 by default.

**Rule 6.** A commensurable pair is two different expressions for which
`is_commensurable` is true. A conversion is such a pair with a positive
value and the finite result that `convert` gives for it.

**Rule 7.** An invalid expression is one that `validate` rejects. It is
built by a known way of breaking an expression (a dangling or doubled
operator, an unbalanced parenthesis, an unknown atom, a prefix on a
non-metric atom, digits glued to a unit, a space, or an unclosed
annotation) and checked before it is returned.

**Rule 8.** Building a generator fails, with `FakeError::EmptyTable`,
only when the table has no ratio-scale atom that canonicalizes; after
that, no generator method fails or panics. Every method also finishes in
bounded time whatever the `Config`: groups nest no deeper than
`MAX_DEPTH` (spec/02 rule 9), and one expression has at most about 256
components.
