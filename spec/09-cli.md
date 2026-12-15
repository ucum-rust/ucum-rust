# 09 — Command-line tool

## Rules

**Rule 1.** The `ucum` binary exposes the library: `validate`,
`convert`, `canonical`, `commensurable`, `display`, `info`, `search`,
`table`, `license`, `--version`, `--help`.

**Rule 2.** Exit status is 0 on success, 1 when an expression is invalid, a
conversion fails, a search finds nothing, or two units are not
commensurable, and 2 on a usage error. Numbers print with
`format_number` (15 significant digits). Arguments that cannot be
decoded as UTF-8 are a usage error.

**Rule 3.** `ucum table --json` prints every prefix and atom, with each
proper atom's canonical magnitude and unit, as JSON. The website generates
its unit browser from this output, so the site shows what the crate
computes.
