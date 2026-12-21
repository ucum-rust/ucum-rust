//! Embed the `ucum` command line in another program, e.g. as `mytool ucum …`.
//!
//! ```sh
//! cargo run -p ucum-cli --example embed -- convert 1 '[ft_i]' cm
//! cargo run -p ucum-cli --example embed -- random quantity -n 3 --seed 1
//! ```

use std::process::ExitCode;

fn main() -> ExitCode {
    // Pretend we are "mytool ucum": pass our remaining arguments through,
    // capture the output, and post-process it.
    let args = std::iter::once("ucum".to_string()).chain(std::env::args().skip(1));
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = ucum_cli::run_from(args, &mut out, &mut err);
    for line in String::from_utf8_lossy(&out).lines() {
        println!("mytool> {line}");
    }
    eprint!("{}", String::from_utf8_lossy(&err));
    code
}
