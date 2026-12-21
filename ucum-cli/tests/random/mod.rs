//! `ucum random` (spec/09 rule 5, spec/10).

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
fn lines(output: &Output) -> Vec<String> {
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout.clone())
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

#[test]
fn default_is_one_valid_expression() {
    let out = lines(&ucum(&["random"]));
    assert_eq!(out.len(), 1);
    assert!(
        ucum_rust::ucum().unwrap().canonical(&out[0]).is_ok(),
        "{out:?}"
    );
}

#[test]
fn a_seed_reproduces_the_output() {
    for kind in [
        "atom",
        "prefix",
        "unit",
        "expression",
        "quantity",
        "pair",
        "conversion",
        "invalid",
    ] {
        let a = lines(&ucum(&["random", kind, "-n", "20", "--seed", "99"]));
        let b = lines(&ucum(&["random", kind, "--count", "20", "-s", "99"]));
        assert_eq!(a.len(), 20, "{kind}");
        assert_eq!(a, b, "{kind}");
    }
}

#[test]
fn every_kind_is_what_it_claims() {
    let ucum_lib = ucum_rust::ucum().unwrap();
    for line in lines(&ucum(&["random", "atom", "-n", "50", "-s", "1"])) {
        let code = line.split('\t').next().unwrap();
        assert!(ucum_lib.atom(code).is_some(), "{line}");
        assert_eq!(line.split('\t').count(), 4, "{line}");
    }
    for line in lines(&ucum(&["random", "prefix", "-n", "50", "-s", "1"])) {
        let code = line.split('\t').next().unwrap();
        assert!(ucum_lib.prefix(code).is_some(), "{line}");
    }
    for line in lines(&ucum(&["random", "unit", "-n", "200", "-s", "2"])) {
        assert!(ucum_lib.canonical(&line).is_ok(), "{line}");
    }
    for line in lines(&ucum(&["random", "expression", "-n", "200", "-s", "3"])) {
        assert!(ucum_lib.canonical(&line).is_ok(), "{line}");
    }
    for line in lines(&ucum(&["random", "quantity", "-n", "200", "-s", "4"])) {
        assert!(ucum_lib.parse_quantity(&line).is_ok(), "{line}");
    }
    for line in lines(&ucum(&[
        "random",
        "pair",
        "-n",
        "200",
        "-s",
        "5",
        "--special",
        "0.3",
    ])) {
        let (a, b) = line.split_once('\t').unwrap();
        assert!(ucum_lib.is_commensurable(a, b).unwrap(), "{line}");
    }
    for line in lines(&ucum(&[
        "random",
        "conversion",
        "-n",
        "200",
        "-s",
        "6",
        "--special",
        "0.3",
    ])) {
        let parts: Vec<&str> = line.split('\t').collect();
        let value: f64 = parts[0].parse().unwrap();
        let result: f64 = parts[2].parse().unwrap();
        let expected = ucum_lib.convert(value, parts[1], parts[3]).unwrap();
        assert!(
            (result - expected).abs() <= expected.abs() * 1e-12 + 1e-12,
            "{line}"
        );
    }
    for line in lines(&ucum(&["random", "invalid", "-n", "200", "-s", "7"])) {
        assert!(ucum_lib.validate(&line).is_err(), "{line}");
    }
}

#[test]
fn json_lines_are_objects() {
    for kind in [
        "atom",
        "prefix",
        "unit",
        "expression",
        "quantity",
        "pair",
        "conversion",
        "invalid",
    ] {
        for line in lines(&ucum(&["random", kind, "-n", "5", "-s", "8", "--json"])) {
            assert!(
                line.starts_with('{') && line.ends_with('}'),
                "{kind}: {line}"
            );
            assert!(line.contains("\": "), "{kind}: {line}");
        }
    }
    let quantity = lines(&ucum(&["random", "quantity", "-s", "8", "--json"]));
    assert!(quantity[0].starts_with("{\"value\": "), "{quantity:?}");
}

#[test]
fn options_shape_the_output() {
    let plain = lines(&ucum(&[
        "random",
        "expression",
        "-n",
        "200",
        "-s",
        "9",
        "--annotation-probability",
        "0",
        "--common",
        "--no-arbitrary",
        "--max-depth",
        "0",
        "--max-components",
        "1",
        "--prefix-probability",
        "0",
    ]));
    for line in &plain {
        assert!(!line.contains('{') && !line.contains('('), "{line}");
        assert!(!line.contains("[iU]") && !line.contains("[CFU]"), "{line}");
    }
    let none = ucum(&["random", "-n", "0"]);
    assert!(none.status.success());
    assert!(none.stdout.is_empty());
}

#[test]
fn bad_options_are_usage_errors() {
    for args in [
        vec!["random", "colour"],
        vec!["random", "--count", "x"],
        vec!["random", "--seed", "-1"],
        vec!["random", "--special", "1.5"],
        vec!["random", "--prefix-probability", "-0.1"],
        vec!["random", "--annotation-probability", "NaN"],
    ] {
        assert_eq!(ucum(&args).status.code(), Some(2), "{args:?}");
    }
}
