# ucum-cli

The `ucum` command-line tool for the
[Unified Code for Units of Measure](https://ucum.org/) (UCUM): validate,
convert, canonicalize, compare, describe, and search unit expressions, print
the unit table, and generate random fake UCUM data. Built on
[`ucum-core`](https://crates.io/crates/ucum-core) and
[`ucum-fake`](https://crates.io/crates/ucum-fake), with
[`clap`](https://crates.io/crates/clap) for the command line.

## Install

```sh
cargo install ucum-cli               # with Rust
brew install ucum-rust/tap/ucum   # macOS, Linux
winget install ucum               # Windows (coming soon)
choco install ucum                # Windows (coming soon)
scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket && scoop install ucum-rust/ucum  # Windows (coming soon)

# Shell installer (macOS, Linux; cargo-dist)
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/ucum-rust/ucum-rust/releases/latest/download/ucum-cli-installer.sh | sh

# PowerShell installer (Windows; cargo-dist)
powershell -ExecutionPolicy Bypass -c "irm https://github.com/ucum-rust/ucum-rust/releases/latest/download/ucum-cli-installer.ps1 | iex"
```

On Debian or Ubuntu (`amd64` and `arm64`), install from the signed apt
repository (built with `bin/cargo-dist-apt`, OpenPGP key
`82BF111F447042D14B08AF68D2724C1A0E3153FD`):

```sh
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://ucum-rust.github.io/apt/ucum-cli.asc | sudo tee /etc/apt/keyrings/ucum-cli.asc >/dev/null
sudo chmod 644 /etc/apt/keyrings/ucum-cli.asc

cat <<SOURCES | sudo tee /etc/apt/sources.list.d/ucum-cli.sources >/dev/null
Types: deb
URIs: https://ucum-rust.github.io/apt
Suites: ./
Signed-By: /etc/apt/keyrings/ucum-cli.asc
SOURCES

sudo apt update && sudo apt install ucum
```

Homebrew, `apt`, `cargo-dist`, winget, Chocolatey, and Scoop install a prebuilt program, for Arm
or Intel, from the [GitHub releases](https://github.com/ucum-rust/ucum-rust/releases).

## Usage

```console
$ ucum validate mg/dL 'mg/12h'
valid	mg/dL
invalid	mg/12h	invalid unit "mg/12h": unknown unit "12h" at position 3

$ ucum convert 98.6 '[degF]' Cel
37

$ ucum canonical 'mmol/L'
6.02214076e23 m-3

$ ucum commensurable km '[mi_i]'
yes

$ ucum display '4.[pi].10*-7.N/A2'
4 * (the number pi) * (the number ten for arbitrary powers ^ -7) * (newton) / (ampère ^ 2)

$ ucum info '[in_i]'
code:          [in_i]
code (c/i):    [IN_I]
name:          inch
print symbol:  in
property:      length
class:         intcust
kind:          derived
metric:        no
definition:    254e-2 cm
canonical:     0.0254 m

$ ucum search inch
[in_i]	inch	length
...
```

| Subcommand | What it does |
|---|---|
| `validate [-i] <EXPRESSION>...` | one `valid`/`invalid` line per expression; `-i` reads codes case-insensitively |
| `convert <VALUE> <FROM> <TO>` | converts, including special units (`Cel`, `[degF]`, `[pH]`) |
| `canonical <EXPRESSION>` | magnitude and base units |
| `commensurable <A> <B>` | `yes` or `no` (exit 1) |
| `display <EXPRESSION>` | a readable name |
| `info <CODE>` | describes an atom, a prefix (or both, as for `m`), or an expression |
| `search <TEXT>` | units whose code, name, or property contains TEXT |
| `table [--json]` | every prefix and unit |
| `fake [KIND]` | random fake data (below) |
| `license`, `version`, `help` | the UCUM notice, versions, help |

Use `ucum help convert` or `ucum convert --help` for examples. The
conversion value can use negative scientific notation, as in
`ucum convert -1e-3 m m`. Use `--version` or `-V` on its own.
Combining either flag with a subcommand exits with status 2.

## Random fake data

```console
$ ucum fake                                   # one random expression
$ ucum fake expression --count 5 --seed 42    # five, reproducibly
$ ucum fake quantity -n 10 --common           # everyday units: mmol/L, mm[Hg], ...
$ ucum fake pair -n 3                         # two commensurable units per line
$ ucum fake conversion --special 0.5          # VALUE FROM RESULT TO, half with Cel/[degF]/[pH]...
$ ucum fake invalid -n 100 --json             # bad input for testing a validator
```

Without `--seed`, each run is different, and prints the seed it used to stderr,
as `seed: 1234567890`. Run it again with that `--seed` and the same options to get
the same data.

Kinds: `atom`, `prefix`, `unit`, `expression` (default), `quantity`,
`pair`, `conversion`, `invalid`. Options: `--count`, `--seed`, `--json`
(one object per line), `--common`, `--special P`, `--no-arbitrary`,
`--max-components`, `--max-depth`, `--max-exponent`,
`--prefix-probability`, `--annotation-probability`.

## Exit status

0 on success; 1 when an expression is invalid, a conversion fails, a search
finds nothing, or two units are not commensurable; 2 on a usage error,
including arguments that are not UTF-8.

## Embedding

The binary is a thin wrapper over the `ucum_cli` library:

```rust
let mut out = Vec::new();
let mut err = Vec::new();
let code = ucum_cli::run_from(["ucum", "canonical", "N"], &mut out, &mut err);
assert_eq!(code, std::process::ExitCode::SUCCESS);
assert_eq!(String::from_utf8(out).unwrap(), "1000 g.m.s-2\n");
```

## License

`MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`. The
UCUM table is embedded in `ucum-core` under the UCUM License; `ucum license`
prints its notice.
