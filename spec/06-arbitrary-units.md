# 06 — Arbitrary units

Arbitrary (procedure-defined) units such as `[iU]`, `[CFU]`, and
`[arb'U]` have no relation to any other unit (§24–§26).

## Rules

**Rule 1.** Each arbitrary atom is a dimension of its own, keyed by its
code, unless the table defines it in terms of another arbitrary unit, in
which case it reduces to that one (`[IU]` is defined as `1 [iU]`, so the
two are commensurable). Two different arbitrary units are never
commensurable, and no arbitrary unit is commensurable with a proper unit.

**Rule 2.** An arbitrary unit combines with proper units like any other
dimension, so `[iU]/L` converts to `[iU]/mL` and `k[IU]` to `[IU]`. This
reads §25 ("not comparable with any other arbitrary unit or term") as
forbidding comparison across *different* arbitrary units, which is how the
reference implementations behave and what clinical use (unit-per-volume
concentrations) needs.
