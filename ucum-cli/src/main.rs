//! `ucum`: the command-line front end for the `ucum-core` crate (spec/09).
//!
//! All logic lives in the `ucum_cli` library so it can be tested and
//! embedded; this file only connects it to the process.

#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    // Buffered: `ucum fake -n 100000` would otherwise write line by line.
    // `run_from` flushes it.
    let mut stdout = std::io::BufWriter::new(std::io::stdout().lock());
    let stderr = std::io::stderr();
    ucum_cli::run_from(std::env::args_os(), &mut stdout, &mut stderr.lock())
}
