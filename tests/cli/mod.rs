//! The `ucum` binary (spec/09).

use std::process::{Command, Output};

fn ucum(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ucum"))
        .args(args)
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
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
}

#[test]
fn convert_canonical_display_commensurable() {
    assert_eq!(stdout(&ucum(&["convert", "1", "[in_i]", "cm"])), "2.54\n");
    assert_eq!(stdout(&ucum(&["convert", "37", "Cel", "[degF]"])), "98.6\n");
    assert_eq!(stdout(&ucum(&["canonical", "N"])), "1000 g.m.s-2\n");
    assert_eq!(stdout(&ucum(&["display", "mm"])), "(millimeter)\n");
    assert!(ucum(&["commensurable", "km", "[mi_i]"]).status.success());
    assert_eq!(ucum(&["commensurable", "km", "s"]).status.code(), Some(1));
    let failed = ucum(&["convert", "1", "m", "s"]);
    assert_eq!(failed.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&failed.stderr).contains("dimensions differ"));
    assert_eq!(ucum(&["convert", "x", "m", "m"]).status.code(), Some(1));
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
    assert!(stdout(&ucum(&["license"])).contains("UCUM License"));
    assert!(stdout(&ucum(&["--version"])).contains("UCUM 2.2"));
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
    assert!(stdout(&ucum(&["--help"])).contains("USAGE"));
    assert_eq!(ucum(&["frobnicate"]).status.code(), Some(2));
    assert_eq!(ucum(&["convert", "1", "m"]).status.code(), Some(2));
    assert_eq!(ucum(&["validate"]).status.code(), Some(2));
    assert_eq!(ucum(&["table", "--xml"]).status.code(), Some(2));
}
