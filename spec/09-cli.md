# 09 — Command-line tool

The `ucum` binary is the `ucum-cli` crate (`cargo install ucum-cli`,
`brew install ucum-rust/tap/ucum`, `apt install ucum` from the signed apt
repository, the `cargo-dist` shell and PowerShell installers,
`choco install ucum`, or `scoop install ucum-rust/ucum`; `winget install ucum`
is coming soon). It is a thin layer over `ucum-core` and `ucum-fake`; its logic is in the
`ucum_cli` library so it can be tested and embedded.

## Rules

**Rule 1.** The `ucum` binary exposes the library: `validate`,
`convert`, `canonical`, `commensurable`, `display`, `info`, `search`,
`table`, `fake`, `license`, `version` (also `-V`/`--version`), and
`help` (also `-h`/`--help`). With no arguments, `ucum` prints the same help
as `--help` to stdout and exits 0.

**Rule 2.** Exit status is 0 on success, 1 when an expression is invalid, a
conversion fails, a search finds nothing, or two units are not
commensurable, and 2 on a usage error. Numbers print with
`format_number` (15 significant digits). Arguments that cannot be
decoded as UTF-8 are a usage error. When the reader of the output goes
away (a broken pipe, as in `ucum table | head -1`), `ucum` stops quietly
with status 0.

**Rule 3.** `ucum table --json` prints every prefix and atom, with each
proper atom's canonical magnitude and unit, as JSON. The website generates
its unit browser from this output, so the site shows what the crate
computes.

**Rule 4.** The command line is declared with `clap`'s derive API, so
`--help` on the tool and on each subcommand is generated from the same
declarations that parse it, and follows `clap`'s conventions: usage
errors print a short usage line and exit 2. Before the `--` delimiter,
`-h` or `--help` wins over any other argument and exits 0. `clap` is a dependency of `ucum-cli`
only, never of the library (spec/01 rule 2). A value that is well-formed
but not a number (`ucum convert x m m`) is an invalid input, exit 1, not a
usage error. `convert` accepts negative scientific notation such as
`-1e-3` without a delimiter. Combining the top-level `-V` or `--version`
with a subcommand is a usage error. Each command's long help includes an
example.

**Rule 5.** `ucum fake [KIND]` prints `--count` items (default 1) from
`ucum-fake` (spec/10), one per line: `atom`, `prefix`, `unit`,
`expression` (the default), `quantity`, `pair`, `conversion`, or
`invalid`. Fields are tab-separated; `--json` prints one JSON object per
line instead. `--seed` makes the output reproducible (spec/10 rule 2).
Without it, each run uses a random seed, and after a successful run prints
`seed: N` to stderr, so that `--seed N` with the same options repeats the run.
Probability options outside 0 to 1, and a `--max-components` or
`--max-exponent` below 1, are usage errors.

**Rule 6.** `ucum validate` prints one line per expression, in tab-separated
columns. Control characters in an invalid expression, such as a tab or a line
break, are escaped (`\t`, `\n`), so input cannot forge a column or a line.

**Rule 7.** `ucum info` describes an atom or a prefix. For a code that is
both, such as `m` (meter, milli), it describes the atom, then the prefix.
Any other code is described as an expression.
