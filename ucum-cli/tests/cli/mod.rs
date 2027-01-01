//! The `ucum` binary's subcommands other than `fake` (spec/09).

use std::process::{Command, Output};

#[expect(
    clippy::unwrap_used,
    reason = "a test helper: a binary that cannot run, or prints non-UTF-8, fails the test"
)]
fn ucum(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ucum"))
        .args(args)
        .output()
        .unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "a test helper: a binary that cannot run, or prints non-UTF-8, fails the test"
)]
fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

// spec/09 rule 1
#[test]
fn a_bare_command_prints_help_and_succeeds() {
    let bare = ucum(&[]);
    assert!(bare.status.success());
    assert!(bare.stderr.is_empty());
    assert_eq!(stdout(&bare), stdout(&ucum(&["--help"])));
}

#[test]
fn validate_reports_each_expression_and_sets_the_exit_code() {
    let ok = ucum(&["validate", "mg/dL", "kg.m/s2"]);
    assert!(ok.status.success());
    assert_eq!(stdout(&ok), "valid\tmg/dL\nvalid\tkg.m/s2\n");

    let bad = ucum(&["validate", "mg/dL", "mg/12h"]);
    assert_eq!(bad.status.code(), Some(1));
    assert!(stdout(&bad).contains("invalid\tmg/12h\t"));

    let ci = ucum(&["validate", "--case-insensitive", "MG/DL"]);
    assert!(ci.status.success());
    assert_eq!(stdout(&ci), "valid\tMG/DL\tmg/dl\n");

    let short_ci = ucum(&["validate", "-i", "MG/DL"]);
    assert!(short_ci.status.success());
    assert_eq!(stdout(&short_ci), "valid\tMG/DL\tmg/dl\n");

    assert_eq!(ucum(&["validate", "-"]).status.code(), Some(1));
}

#[test]
fn convert_canonical_display_commensurable() {
    assert_eq!(stdout(&ucum(&["convert", "1", "[in_i]", "cm"])), "2.54\n");
    assert_eq!(stdout(&ucum(&["convert", "37", "Cel", "[degF]"])), "98.6\n");
    assert_eq!(stdout(&ucum(&["convert", "-40", "[degF]", "Cel"])), "-40\n");
    assert_eq!(stdout(&ucum(&["canonical", "N"])), "1000 g.m.s-2\n");
    assert_eq!(stdout(&ucum(&["display", "mm"])), "(millimeter)\n");
    assert!(ucum(&["commensurable", "km", "[mi_i]"]).status.success());
    assert_eq!(ucum(&["commensurable", "km", "s"]).status.code(), Some(1));
    let failed = ucum(&["convert", "1", "m", "s"]);
    assert_eq!(failed.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&failed.stderr).contains("dimensions differ"));
    assert_eq!(ucum(&["convert", "x", "m", "m"]).status.code(), Some(1));
    assert_eq!(
        ucum(&["convert", "inf", "[pH]", "mol/L"]).status.code(),
        Some(1)
    );
    assert_eq!(ucum(&["convert", "NaN", "m", "cm"]).status.code(), Some(1));
}

#[test]
fn extreme_numbers_have_the_correct_output_and_exit_status() {
    let finite = ucum(&["convert", &f64::MAX.to_string(), "m", "m"]);
    assert!(finite.status.success());
    assert_eq!(stdout(&finite), "1.79769313486232e308\n");

    let overflow = ucum(&["canonical", "10*400"]);
    assert_eq!(overflow.status.code(), Some(1));
    assert!(overflow.stdout.is_empty());
    assert!(String::from_utf8_lossy(&overflow.stderr).contains("not a finite number"));
}

#[test]
fn info_search_table_license_version() {
    let info = stdout(&ucum(&["info", "[in_i]"]));
    assert!(info.contains("name:          inch"));
    assert!(info.contains("canonical:     0.0254 m"));
    assert!(!stdout(&ucum(&["info", "[FEU]"])).contains("print symbol:"));
    assert!(stdout(&ucum(&["info", "k"])).contains("kilo"));
    assert!(stdout(&ucum(&["info", "mg/dL"])).contains("(milligram) / (deciliter)"));
    assert_eq!(ucum(&["info", "nope"]).status.code(), Some(1));
    assert!(stdout(&ucum(&["search", "inch"])).contains("[in_i]\tinch"));
    assert_eq!(ucum(&["search", "zzzz"]).status.code(), Some(1));
    let table = stdout(&ucum(&["table"]));
    assert!(table.contains("[in_i]\tinch\tlength\tderived\t254e-2 cm"));
    let json = stdout(&ucum(&["table", "--json"]));
    assert!(json.starts_with("{\n  \"crateVersion\": "));
    assert!(json.contains("\"code\": \"[in_i]\""));
    assert!(json.contains("\"canonicalUnit\": \"m\""));
    assert!(json.trim_end().ends_with('}'));
    let lines: Vec<&str> = json.lines().collect();
    let p_start = lines
        .iter()
        .position(|l| *l == "  \"prefixes\": [")
        .unwrap()
        + 1;
    let p_end = p_start + lines[p_start..].iter().position(|l| *l == "  ],").unwrap();
    let prefix_lines = &lines[p_start..p_end];
    assert_eq!(prefix_lines.len(), 24);
    assert!(prefix_lines[..23].iter().all(|l| l.ends_with("},")));
    assert!(prefix_lines[23].ends_with('}'));
    let u_start = lines.iter().position(|l| *l == "  \"units\": [").unwrap() + 1;
    let u_end = u_start + lines[u_start..].iter().position(|l| *l == "  ]").unwrap();
    let unit_lines = &lines[u_start..u_end];
    assert_eq!(unit_lines.len(), 320);
    assert!(unit_lines[..319].iter().all(|l| l.ends_with("},")));
    assert!(unit_lines[319].ends_with('}'));
    assert!(stdout(&ucum(&["license"])).contains("UCUM License"));
    assert!(stdout(&ucum(&["--version"])).contains("UCUM 2.3"));
}

#[test]
#[cfg(unix)]
fn non_utf8_arguments_are_usage_errors() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let result = Command::new(env!("CARGO_BIN_EXE_ucum"))
        .arg("validate")
        .arg(OsStr::from_bytes(b"m\xff"))
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&result.stderr).contains("UTF-8"));
}

#[test]
fn usage_errors_exit_2() {
    assert!(ucum(&[]).status.success());
    assert!(stdout(&ucum(&["--help"])).contains("Usage:"));
    assert_eq!(ucum(&["frobnicate"]).status.code(), Some(2));
    assert_eq!(ucum(&["convert", "1", "m"]).status.code(), Some(2));
    assert_eq!(ucum(&["validate"]).status.code(), Some(2));
    assert_eq!(ucum(&["validate", "--bogus", "m"]).status.code(), Some(2));
    assert_eq!(ucum(&["validate", "-x", "m"]).status.code(), Some(2));
    assert_eq!(ucum(&["validate", "--"]).status.code(), Some(2));
    assert_eq!(ucum(&["validate", "-2"]).status.code(), Some(1));
    assert_eq!(ucum(&["validate", "--", "--bogus"]).status.code(), Some(1));
    assert_eq!(ucum(&["table", "--xml"]).status.code(), Some(2));
    assert_eq!(ucum(&["license", "extra"]).status.code(), Some(2));
    assert_eq!(ucum(&["--version", "extra"]).status.code(), Some(2));
    // --help wins over anything after it, as in every clap tool (spec/09 rule 4).
    let help = ucum(&["--help", "extra"]);
    assert!(help.status.success());
    assert!(stdout(&help).contains("Usage:"));
}

#[test]
fn help_is_for_users_not_rust_documentation() {
    // The doc comment on `Cli` has a Rust example, which is for docs.rs only.
    for args in [&["--help"][..], &["-h"], &[]] {
        let help = stdout(&ucum(args));
        assert!(
            !help.contains("```"),
            "{args:?} prints a code fence:\n{help}"
        );
        assert!(
            !help.contains("use clap"),
            "{args:?} prints Rust code:\n{help}"
        );
    }
}

#[test]
fn validate_escapes_control_characters() {
    // spec/09 rule 6: input cannot forge a column or a line.
    let forged = ucum(&["validate", "m\nvalid\tkg"]);
    assert_eq!(forged.status.code(), Some(1));
    let out = stdout(&forged);
    assert_eq!(out.lines().count(), 1, "{out}");
    assert!(out.starts_with("invalid\tm\\nvalid\\tkg\t"), "{out}");
    assert_eq!(out.split('\t').count(), 3, "{out}");
}

#[test]
fn info_describes_a_code_that_is_an_atom_and_a_prefix() {
    // spec/09 rule 7
    let both = ucum(&["info", "m"]);
    assert!(both.status.success());
    let out = stdout(&both);
    assert!(out.contains("name:          meter"), "{out}");
    assert!(out.contains("prefix:        m"), "{out}");
    assert!(out.contains("name:          milli"), "{out}");
    assert!(!stdout(&ucum(&["info", "k"])).starts_with('\n'));
    assert!(!stdout(&ucum(&["info", "[in_i]"])).contains("prefix:"));
}

#[test]
fn the_phot_is_ten_thousand_lux() {
    // UCUM 2.2 had 1e-4 here; 2.3 corrected it.
    assert_eq!(stdout(&ucum(&["convert", "1", "ph", "lx"])), "10000\n");
}

#[test]
fn numeric_arguments_version_conflicts_and_examples() {
    // spec/09 rule 4
    for value in ["-1e-3", "-1E-3", "-0.001"] {
        assert_eq!(stdout(&ucum(&["convert", value, "m", "m"])), "-0.001\n");
    }
    assert_eq!(
        stdout(&ucum(&["convert", "--", "-1e-3", "m", "m"])),
        "-0.001\n"
    );
    assert_eq!(
        ucum(&["convert", "--bogus", "m", "m"]).status.code(),
        Some(2)
    );
    for flag in ["--version", "-V"] {
        let result = ucum(&[flag, "validate", "bogus"]);
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        assert!(ucum(&[flag, "validate", "--help"]).status.success());
    }
    for name in [
        "validate",
        "convert",
        "canonical",
        "commensurable",
        "display",
        "info",
        "search",
        "table",
        "fake",
        "license",
        "version",
    ] {
        let help = ucum(&[name, "--help"]);
        assert!(help.status.success());
        assert!(
            stdout(&help)
                .lines()
                .any(|line| line.trim().starts_with(&format!("ucum {name}"))),
            "{name}"
        );
    }
}
