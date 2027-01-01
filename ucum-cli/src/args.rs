//! The command line, declared with clap's derive API (spec/09 rules 1 and 4).
//!
//! These types are public so other programs can embed the `ucum` command
//! line, parse it themselves, or generate shell completions and man pages
//! from [`Cli::command`](clap::CommandFactory::command).

use clap::{Args, Parser, Subcommand, ValueEnum};

/// Examples and exit statuses shown after the top-level `--help`.
const AFTER_HELP: &str = "\
Examples:
  ucum validate mg/dL 'kg.m/s2'
  ucum convert 98.6 '[degF]' Cel
  ucum canonical 'mmol/L'
  ucum display 'm3.kg-1.s-2'
  ucum fake expression --count 5 --seed 42

Exit status:
  0 success; 1 an expression was invalid, a conversion failed, a search found
  nothing, or two units are not commensurable; 2 usage error.";

/// `ucum` — the Unified Code for Units of Measure (UCUM) on the command line.
///
/// ```
/// use clap::Parser;
/// use ucum_cli::{Cli, Command};
///
/// let cli = Cli::try_parse_from(["ucum", "convert", "-40", "[degF]", "Cel"])?;
/// assert!(matches!(cli.command, Some(Command::Convert { .. })));
/// # Ok::<(), clap::Error>(())
/// ```
#[derive(Debug, Clone, Parser)]
#[command(
    name = "ucum",
    // Not argv[0], which is `ucum.exe` on Windows (spec/09 rule 1).
    bin_name = "ucum",
    about = "Unified Code for Units of Measure (UCUM): validate, convert, and explore unit expressions",
    // Without this, `--help` prints the doc comment, Rust example and all.
    long_about = None,
    after_help = AFTER_HELP,
    disable_version_flag = true,
    args_conflicts_with_subcommands = true,
    max_term_width = 100
)]
#[non_exhaustive]
pub struct Cli {
    /// Print the crate version and the UCUM table version and revision.
    #[arg(short = 'V', long = "version")]
    pub version: bool,

    /// The subcommand; with none, `ucum` prints its help.
    #[command(subcommand)]
    pub command: Option<Command>,
}

// clap's negative-number recognizer misses signed exponents such as
// -1e-3. Keep option-like tokens as usage errors and let dispatch handle
// ordinary invalid numbers (spec/09 rule 4).
fn conversion_value(value: &str) -> Result<String, String> {
    if value.starts_with('-') && value.parse::<f64>().is_err() {
        return Err(format!("unexpected argument '{value}'"));
    }
    Ok(value.to_owned())
}

/// One `ucum` subcommand (spec/09 rule 1).
#[derive(Debug, Clone, Subcommand)]
#[non_exhaustive]
pub enum Command {
    /// Check unit expressions; print "valid" or "invalid" and the reason for each.
    ///
    /// A valid expression whose normalized form differs (e.g. with
    /// --case-insensitive) is printed with that form as a third column.
    #[command(after_help = "Examples:\n  ucum validate mg/dL 'kg.m/s2'\n  ucum validate -i MG/DL")]
    Validate {
        // spec/03 rule 5
        /// Match codes case-insensitively (UCUM's c/i variant).
        #[arg(short = 'i', long)]
        case_insensitive: bool,
        /// The expressions to check; put `--` before one that starts with `--`.
        #[arg(
            required = true,
            allow_negative_numbers = true,
            value_name = "EXPRESSION"
        )]
        expressions: Vec<String>,
    },

    /// Convert a value from one unit to another, including special units.
    #[command(
        after_help = "Examples:\n  ucum convert 1 '[in_i]' cm\n  ucum convert -40 '[degF]' Cel"
    )]
    Convert {
        /// The number to convert, e.g. 98.6 or -40 or 1e3.
        #[arg(allow_hyphen_values = true, value_parser = conversion_value)]
        value: String,
        /// The unit the value is in.
        from: String,
        /// The unit to convert to.
        to: String,
    },

    /// Print an expression's canonical form: magnitude and base units.
    #[command(after_help = "Example:\n  ucum canonical N        # 1000 g.m.s-2")]
    Canonical {
        /// The expression to reduce.
        expression: String,
    },

    /// Say whether two units measure the same kind of quantity (exit 1 if not).
    #[command(after_help = "Example:\n  ucum commensurable m km")]
    Commensurable {
        /// The first unit.
        a: String,
        /// The second unit.
        b: String,
    },

    /// Print an expression's human-readable name.
    #[command(after_help = "Example:\n  ucum display mm        # (millimeter)")]
    Display {
        /// The expression to name.
        expression: String,
    },

    /// Describe a unit atom, a prefix, or a whole expression.
    #[command(after_help = "Example:\n  ucum info mg/dL")]
    Info {
        /// An atom code, a prefix, or an expression.
        #[arg(help = "An atom code like [in_i], a prefix like k, or an expression like mg/dL")]
        code: String,
    },

    /// Find units whose code, name, or property contains TEXT (exit 1 if none).
    #[command(after_help = "Example:\n  ucum search inch")]
    Search {
        /// Text to look for, e.g. inch or pressure.
        text: String,
    },

    /// Print every prefix and unit in the table.
    #[command(after_help = "Example:\n  ucum table --json")]
    Table {
        // spec/09 rule 3
        /// Print JSON, with canonical forms, as the website uses.
        #[arg(long)]
        json: bool,
    },

    // spec/09 rule 5, spec/10
    /// Generate random, valid fake UCUM data.
    Fake(FakeArgs),

    /// Print the UCUM table's copyright and license notice.
    #[command(after_help = "Example:\n  ucum license")]
    License,

    /// Print the crate version and the UCUM table version and revision.
    #[command(after_help = "Example:\n  ucum version")]
    Version,
}

/// What `ucum fake` generates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
#[non_exhaustive]
pub enum FakeKind {
    /// A table atom: code, name, property, kind.
    Atom,
    /// A table prefix: code, name, value.
    Prefix,
    /// A simple unit, maybe prefixed: mg, kPa, `[in_i]`.
    #[value(help = "A simple unit, maybe prefixed: mg, kPa, [in_i]")]
    Unit,
    /// A whole expression: kg.m/s2, mmol/L, 10*3/uL.
    Expression,
    /// A value with a unit: 12.5 mg/dL.
    Quantity,
    /// Two commensurable units: `[ft_i]` and cm.
    #[value(help = "Two commensurable units: [ft_i] and cm")]
    Pair,
    /// A worked conversion: value, from, result, to.
    Conversion,
    /// An expression the parser rejects, for testing error paths.
    Invalid,
}

/// Options for `ucum fake`.
#[derive(Debug, Clone, Args)]
#[command(after_help = "\
Output (one item per line; --json prints one JSON object per line):
  atom        CODE<TAB>NAME<TAB>PROPERTY<TAB>KIND
  prefix      CODE<TAB>NAME<TAB>VALUE
  unit        UNIT
  expression  EXPRESSION
  quantity    VALUE UNIT
  pair        A<TAB>B
  conversion  VALUE<TAB>FROM<TAB>RESULT<TAB>TO
  invalid     EXPRESSION

Examples:
  ucum fake                              # one expression
  ucum fake quantity -n 10 --seed 7      # ten reproducible quantities
  ucum fake quantity -n 10 --common      # everyday units: 4.2 mmol/L, 120 mm[Hg]
  ucum fake conversion --special 0.5     # half use Cel, [degF], [pH], ...
  ucum fake invalid -n 100 --json        # bad input for a validator's tests")]
#[non_exhaustive]
pub struct FakeArgs {
    /// What to generate.
    #[arg(value_enum, default_value_t = FakeKind::Expression)]
    pub kind: FakeKind,

    /// How many items to print.
    #[arg(short = 'n', long, default_value_t = 1, value_name = "N")]
    pub count: usize,

    /// Seed for a reproducible sequence; omit for a random one, which is printed
    /// on stderr so that you can repeat the run.
    #[arg(short, long, value_name = "SEED")]
    pub seed: Option<u64>,

    /// Print one JSON object per line instead of tab-separated text.
    #[arg(long)]
    pub json: bool,

    /// Chance (0 to 1) that an expression, pair, or conversion uses a special
    /// unit such as Cel or `[pH]`.
    #[arg(
        help = "Chance (0 to 1) that an expression, pair, or conversion uses a special unit such as Cel or [pH]"
    )]
    #[arg(long, value_name = "P", default_value_t = 0.0)]
    pub special: f64,

    /// Use only everyday units and prefixes, for every kind (spec/10 rule 9).
    #[arg(
        help = "Use only everyday units and prefixes (m, g, L, mol, h, [in_i], mm[Hg], k, m, u, ...)"
    )]
    #[arg(long)]
    pub common: bool,

    /// Leave out arbitrary units such as `[iU]` and `[CFU]`.
    #[arg(help = "Leave out arbitrary units such as [iU] and [CFU]")]
    #[arg(long)]
    pub no_arbitrary: bool,

    /// Most components joined by "." or "/" in one term.
    #[arg(long, value_name = "N", default_value_t = 3)]
    pub max_components: usize,

    /// How deep parenthesized groups may nest; 0 for none.
    #[arg(long, value_name = "N", default_value_t = 1)]
    pub max_depth: usize,

    /// Largest exponent magnitude, e.g. 3 allows m-3 to m3.
    #[arg(long, value_name = "N", default_value_t = 3)]
    pub max_exponent: i32,

    /// Chance (0 to 1) that a metric unit gets a prefix.
    #[arg(long, value_name = "P", default_value_t = 0.4)]
    pub prefix_probability: f64,

    /// Chance (0 to 1) that a component carries an annotation like {rbc}.
    #[arg(long, value_name = "P", default_value_t = 0.1)]
    pub annotation_probability: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn the_command_line_is_well_formed() {
        Cli::command().debug_assert();
    }
}
