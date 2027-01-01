//! # ucum-cli
//!
//! The `ucum` command-line tool for the [Unified Code for Units of Measure]
//! (UCUM), built on [`ucum_core`] and [`ucum_fake`] (spec/09).
//!
//! [Unified Code for Units of Measure]: https://ucum.org/
//!
//! ```console
//! $ cargo install ucum-cli
//! $ ucum validate mg/dL 'mg/12h'
//! valid   mg/dL
//! invalid mg/12h  invalid unit "mg/12h": unknown unit "12h" at position 3
//! $ ucum convert 98.6 '[degF]' Cel
//! 37
//! $ ucum fake quantity --count 3 --seed 42
//! ...
//! ```
//!
//! (Columns are separated by tabs.) Run `ucum --help` or `ucum <SUBCOMMAND> --help` for every option.
//!
//! ## As a library
//!
//! The binary is a thin wrapper over this crate, so other programs can embed
//! the same command line, for example to offer `mytool ucum …`:
//!
//! ```
//! let mut out = Vec::new();
//! let mut err = Vec::new();
//! let code = ucum_cli::run_from(["ucum", "convert", "1", "[ft_i]", "[in_i]"], &mut out, &mut err);
//! assert_eq!(code, std::process::ExitCode::SUCCESS);
//! assert_eq!(String::from_utf8(out)?, "12\n");
//! # Ok::<(), std::string::FromUtf8Error>(())
//! ```
//!
//! Or parse first and run later:
//!
//! ```
//! use clap::Parser;
//!
//! let cli = ucum_cli::Cli::try_parse_from(["ucum", "fake", "unit", "-n", "3", "--seed", "1"])?;
//! let mut out = Vec::new();
//! ucum_cli::run(&cli, &mut out)?;
//! assert_eq!(String::from_utf8_lossy(&out).lines().count(), 3);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ## Exit status (spec/09 rule 2)
//!
//! | Status | Meaning |
//! |---|---|
//! | 0 | success |
//! | 1 | an expression was invalid, a conversion failed, a search found nothing, or two units are not commensurable |
//! | 2 | usage error, including arguments that are not UTF-8 |

#![forbid(unsafe_code)]

mod args;
mod commands;
mod fake;
mod output;

use std::ffi::OsString;
use std::fmt;
use std::io::Write;
use std::process::ExitCode;

use clap::{CommandFactory, Parser};

pub use args::{Cli, Command, FakeArgs, FakeKind};

// Compile and run the README's Rust examples as doctests.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;

/// Why a command did not complete.
#[derive(Debug)]
#[non_exhaustive]
pub enum Failure {
    /// The command line was well-formed but its values were not, e.g. a
    /// probability outside 0 to 1. Exit status 2.
    Usage(String),
    /// The UCUM library rejected an expression or conversion. Exit status 1.
    Ucum(ucum_core::Error),
    /// The random generator could not be built. Exit status 1.
    Fake(ucum_fake::FakeError),
    /// Writing the output failed, e.g. a closed pipe. Exit status 1.
    Io(std::io::Error),
}

impl Failure {
    /// The process exit status for this failure (spec/09 rule 2).
    ///
    /// ```
    /// use std::process::ExitCode;
    /// use ucum_cli::Failure;
    ///
    /// assert_eq!(Failure::Usage("bad".into()).exit_code(), ExitCode::from(2));
    /// ```
    pub fn exit_code(&self) -> ExitCode {
        match self {
            Failure::Usage(_) => ExitCode::from(2),
            Failure::Ucum(_) | Failure::Fake(_) | Failure::Io(_) => ExitCode::from(1),
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::Usage(message) => write!(f, "{message}"),
            Failure::Ucum(error) => write!(f, "{error}"),
            Failure::Fake(error) => write!(f, "{error}"),
            Failure::Io(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for Failure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Failure::Usage(_) => None,
            Failure::Ucum(error) => Some(error),
            Failure::Fake(error) => Some(error),
            Failure::Io(error) => Some(error),
        }
    }
}

impl From<ucum_core::Error> for Failure {
    fn from(error: ucum_core::Error) -> Self {
        Failure::Ucum(error)
    }
}

impl From<ucum_fake::FakeError> for Failure {
    fn from(error: ucum_fake::FakeError) -> Self {
        Failure::Fake(error)
    }
}

impl From<std::io::Error> for Failure {
    fn from(error: std::io::Error) -> Self {
        Failure::Io(error)
    }
}

/// Runs a parsed command line, writing results to `out`.
///
/// Returns the exit status for a command that ran (1 for "invalid",
/// "not commensurable", or "nothing found"), or the [`Failure`] that
/// stopped it; the caller prints the failure and exits with
/// [`Failure::exit_code`].
pub fn run(cli: &Cli, out: &mut dyn Write) -> Result<ExitCode, Failure> {
    if cli.version {
        return commands::version(out);
    }
    match &cli.command {
        None => {
            write!(out, "{}", Cli::command().render_help())?;
            Ok(ExitCode::SUCCESS)
        }
        Some(command) => commands::dispatch(command, out),
    }
}

/// Parses `args` (including the program name first) and runs them: help
/// and results go to `out`, which is flushed, and errors to `err`. This is
/// the whole `ucum` binary; it never panics.
pub fn run_from<I, T>(args: I, out: &mut dyn Write, err: &mut dyn Write) -> ExitCode
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    // spec/09 rule 4: clap can stop at a bad argument before seeing
    // help. Give it only the command path and help flag in that case.
    let mut args: Vec<OsString> = args.into_iter().map(Into::into).collect();
    let options = args.iter().skip(1).take_while(|arg| *arg != "--");
    if let Some(help) = options.clone().find(|arg| *arg == "-h" || *arg == "--help") {
        let root = Cli::command();
        let subcommand = options.take_while(|arg| *arg != help).find(|arg| {
            arg.to_str()
                .is_some_and(|s| root.find_subcommand(s).is_some())
        });
        args = args
            .first()
            .into_iter()
            .chain(subcommand)
            .chain([help])
            .cloned()
            .collect();
    }
    let mut cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(error) => {
            // --help and the like are "errors" that print to stdout and exit 0.
            let target: &mut dyn Write = if error.use_stderr() { err } else { out };
            // A failed write here has nowhere better to be reported.
            let _ = write!(target, "{}", error.render());
            let _ = target.flush();
            return ExitCode::from(u8::try_from(error.exit_code()).unwrap_or(2));
        }
    };
    let seed = if cli.version {
        None
    } else {
        choose_seed(&mut cli)
    };
    // Flush whatever was written, also before reporting a failure.
    let ran = run(&cli, out);
    let flushed = out.flush();
    match ran.and_then(|code| flushed.map(|()| code).map_err(Failure::Io)) {
        Ok(code) => {
            report_seed(seed, err);
            code
        }
        // The reader went away, as in `ucum table | head -1` (spec/09 rule 2).
        Err(Failure::Io(error)) if error.kind() == std::io::ErrorKind::BrokenPipe => {
            report_seed(seed, err);
            ExitCode::SUCCESS
        }
        Err(failure) => {
            let _ = writeln!(err, "error: {failure}");
            if matches!(failure, Failure::Usage(_)) {
                let _ = writeln!(err, "\nFor more information, try '--help'.");
            }
            failure.exit_code()
        }
    }
}

/// Gives `ucum fake` without `--seed` a random one, and returns it.
fn choose_seed(cli: &mut Cli) -> Option<u64> {
    let Some(Command::Fake(args)) = &mut cli.command else {
        return None;
    };
    if args.seed.is_some() {
        return None;
    }
    args.seed = Some(ucum_fake::Rng::from_entropy().next_u64());
    args.seed
}

/// Says which seed was chosen, so that the run can be repeated (spec/09 rule 5).
fn report_seed(seed: Option<u64>, err: &mut dyn Write) {
    if let Some(seed) = seed {
        // The results are already written; a failure here must not hide them.
        let _ = writeln!(err, "seed: {seed}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_args(args: &[&str]) -> (ExitCode, String, String) {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let all = std::iter::once("ucum").chain(args.iter().copied());
        let code = run_from(all, &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    struct BrokenWriter;

    impl Write for BrokenWriter {
        fn write(&mut self, _buf: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("broken pipe"))
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn usage_errors_and_help() {
        for args in [
            vec!["canonical"],
            vec!["commensurable", "m"],
            vec!["display"],
            vec!["info"],
            vec!["search"],
            vec!["help", "x"],
            vec!["version", "x"],
            vec!["-V", "x"],
            vec!["fake", "nonsense"],
            vec!["fake", "--count", "-1"],
        ] {
            let (code, _, err) = run_args(&args);
            assert_eq!(code, ExitCode::from(2), "{args:?}");
            assert!(!err.is_empty(), "{args:?}");
        }
        for args in [
            vec!["-h"],
            vec!["help"],
            vec!["-V"],
            vec!["version"],
            vec![],
        ] {
            assert_eq!(run_args(&args).0, ExitCode::SUCCESS, "{args:?}");
        }
        let (code, _, err) = run_args(&["fake", "--special", "2"]);
        assert_eq!(code, ExitCode::from(2));
        assert!(err.contains("between 0 and 1"));
    }

    // spec/09 rule 1: Windows names the program `ucum.exe`.
    #[test]
    fn help_names_the_command_the_same_whatever_the_program_is_called() {
        for flag in ["-h", "--help", "help"] {
            let mut out = Vec::new();
            let mut err = Vec::new();
            let code = run_from(["ucum.exe", flag], &mut out, &mut err);
            assert_eq!(code, ExitCode::SUCCESS, "{flag}");
            assert_eq!(
                String::from_utf8(out).unwrap(),
                run_args(&[flag]).1,
                "{flag}"
            );
        }
    }

    #[test]
    fn help_wins_until_the_option_delimiter() {
        for flag in ["-h", "--help"] {
            let normal = run_args(&["fake", flag]);
            assert_eq!(run_args(&["fake", "--bad", flag]), normal);
            assert_eq!(run_args(&["fake", flag, "--bad"]), normal);
            assert_eq!(run_args(&["--bad", flag]), run_args(&[flag]));
            assert_eq!(run_args(&["validate", "--", flag]).0, ExitCode::from(1));
        }
    }

    #[test]
    fn info_on_expressions_prefixes_and_custom_tables() {
        let (code, out, _) = run_args(&["info", "2.Cel"]);
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(out.contains("canonical:     ("));
        assert!(run_args(&["info", "da"]).1.contains("print symbol:  da"));

        let custom = ucum_core::Ucum::from_xml(
            r#"<root><prefix Code="p" CODE="P"><name>p</name><value value="2"/></prefix><base-unit Code="m" CODE="M" dim="L"/></root>"#,
        )
        .unwrap();
        let mut buf = Vec::new();
        assert_eq!(
            commands::info(&custom, "p", &mut buf).unwrap(),
            ExitCode::SUCCESS
        );
        assert!(!String::from_utf8(buf).unwrap().contains("print symbol:"));
    }

    #[test]
    fn write_errors_are_io_failures() {
        let cli = Cli::try_parse_from(["ucum", "license"]).unwrap();
        let failure = run(&cli, &mut BrokenWriter).unwrap_err();
        assert!(matches!(failure, Failure::Io(_)));
        assert_eq!(failure.exit_code(), ExitCode::from(1));
        assert_eq!(failure.to_string(), "broken pipe");
        assert!(std::error::Error::source(&failure).is_some());
    }

    #[test]
    fn other_write_errors_are_reported() {
        let mut err = Vec::new();
        let code = run_from(["ucum", "license"], &mut BrokenWriter, &mut err);
        assert_eq!(code, ExitCode::from(1));
        assert_eq!(String::from_utf8(err).unwrap(), "error: broken pipe\n");
    }

    #[test]
    fn a_buffered_write_error_is_reported() {
        // The write goes to the buffer; only the flush reaches the writer.
        let mut out = std::io::BufWriter::new(BrokenWriter);
        let mut err = Vec::new();
        let code = run_from(["ucum", "canonical", "m"], &mut out, &mut err);
        assert_eq!(code, ExitCode::from(1));
        assert_eq!(String::from_utf8(err).unwrap(), "error: broken pipe\n");
    }

    #[test]
    fn a_broken_pipe_is_quiet() {
        struct Closed;
        impl Write for Closed {
            fn write(&mut self, _buf: &[u8]) -> std::io::Result<usize> {
                Err(std::io::ErrorKind::BrokenPipe.into())
            }

            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        // spec/09 rule 2
        let mut err = Vec::new();
        let code = run_from(["ucum", "license"], &mut Closed, &mut err);
        assert_eq!(code, ExitCode::SUCCESS);
        assert!(err.is_empty());
    }

    #[test]
    fn failures_display_and_chain() {
        let ucum = Failure::from(ucum_core::Error::InvalidNumber("x".into()));
        assert_eq!(ucum.exit_code(), ExitCode::from(1));
        assert!(std::error::Error::source(&ucum).is_some());
        let random = Failure::from(ucum_fake::FakeError::EmptyTable);
        assert!(random.to_string().contains("no proper units"));
        assert!(std::error::Error::source(&random).is_some());
        let usage = Failure::Usage("nope".into());
        assert!(std::error::Error::source(&usage).is_none());
        assert_eq!(usage.to_string(), "nope");
    }
}
