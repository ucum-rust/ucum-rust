//! `ucum fake` (spec/09 rule 5, spec/10).

use std::process::{Command, Output};

use ucum_core::ast::Component;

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
    let out = lines(&ucum(&["fake"]));
    assert_eq!(out.len(), 1);
    assert!(
        ucum_core::ucum().unwrap().canonical(&out[0]).is_ok(),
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
        let a = lines(&ucum(&["fake", kind, "-n", "20", "--seed", "99"]));
        let b = lines(&ucum(&["fake", kind, "--count", "20", "-s", "99"]));
        assert_eq!(a.len(), 20, "{kind}");
        assert_eq!(a, b, "{kind}");
    }
}

#[test]
fn runs_without_a_seed_differ() {
    // spec/10 rule 2
    let run = || lines(&ucum(&["fake", "expression", "-n", "20"]));
    assert_ne!(run(), run());
}

#[test]
fn a_run_without_a_seed_says_how_to_repeat_it() {
    // spec/09 rule 5
    let options = ["fake", "quantity", "-n", "20", "--special", "0.3"];
    let first = ucum(&options);
    let err = String::from_utf8(first.stderr.clone()).unwrap();
    let seed = err
        .strip_prefix("seed: ")
        .and_then(|s| s.strip_suffix('\n'))
        .unwrap();
    let again = ucum(&[&options[..], &["--seed", seed]].concat());
    assert_eq!(lines(&first), lines(&again));
    assert!(again.stderr.is_empty(), "{again:?}");
    // Nor is there a seed line when there is no data.
    for args in [
        &["fake", "--special", "2"][..],
        &["fake", "--help"],
        &["version"],
    ] {
        let err = String::from_utf8(ucum(args).stderr).unwrap();
        assert!(!err.contains("seed:"), "{args:?}: {err}");
    }
}

#[test]
fn every_kind_is_what_it_claims() {
    let ucum_lib = ucum_core::ucum().unwrap();
    for line in lines(&ucum(&["fake", "atom", "-n", "50", "-s", "1"])) {
        let code = line.split('\t').next().unwrap();
        assert!(ucum_lib.atom(code).is_some(), "{line}");
        assert_eq!(line.split('\t').count(), 4, "{line}");
    }
    for line in lines(&ucum(&["fake", "prefix", "-n", "50", "-s", "1"])) {
        let code = line.split('\t').next().unwrap();
        assert!(ucum_lib.prefix(code).is_some(), "{line}");
    }
    for line in lines(&ucum(&["fake", "unit", "-n", "200", "-s", "2"])) {
        assert!(ucum_lib.canonical(&line).is_ok(), "{line}");
    }
    for line in lines(&ucum(&["fake", "expression", "-n", "200", "-s", "3"])) {
        assert!(ucum_lib.canonical(&line).is_ok(), "{line}");
    }
    for line in lines(&ucum(&["fake", "quantity", "-n", "200", "-s", "4"])) {
        assert!(ucum_lib.parse_quantity(&line).is_ok(), "{line}");
    }
    for line in lines(&ucum(&[
        "fake",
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
        "fake",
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
    for line in lines(&ucum(&["fake", "invalid", "-n", "200", "-s", "7"])) {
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
        for line in lines(&ucum(&["fake", kind, "-n", "5", "-s", "8", "--json"])) {
            assert!(
                line.starts_with('{') && line.ends_with('}'),
                "{kind}: {line}"
            );
            assert!(line.contains("\": "), "{kind}: {line}");
        }
    }
    let quantity = lines(&ucum(&["fake", "quantity", "-s", "8", "--json"]));
    assert!(quantity[0].starts_with("{\"value\": "), "{quantity:?}");
}

#[test]
fn options_shape_the_output() {
    let plain = lines(&ucum(&[
        "fake",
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
    let none = ucum(&["fake", "-n", "0"]);
    assert!(none.status.success());
    assert!(none.stdout.is_empty());
}

#[test]
fn bad_options_are_usage_errors() {
    for args in [
        vec!["fake", "colour"],
        vec!["fake", "--count", "x"],
        vec!["fake", "--seed", "-1"],
        vec!["fake", "--special", "1.5"],
        vec!["fake", "--prefix-probability", "-0.1"],
        vec!["fake", "--annotation-probability", "NaN"],
        vec!["fake", "--max-exponent", "0"],
        vec!["fake", "--max-components", "0"],
    ] {
        assert_eq!(ucum(&args).status.code(), Some(2), "{args:?}");
    }
}

#[test]
fn a_maximum_exponent_of_one_is_allowed() {
    // spec/09 rule 5: only a maximum below 1 is a usage error.
    let ucum_lib = ucum_core::ucum().unwrap();
    let units = lines(&ucum(&[
        "fake",
        "unit",
        "-n",
        "200",
        "-s",
        "8",
        "--max-exponent",
        "1",
    ]));
    assert_eq!(units.len(), 200);
    for line in units {
        let Component::Unit { exponent, .. } = ucum_lib.parse(&line).unwrap().term.first else {
            panic!("not a unit: {line}");
        };
        assert!(exponent.unwrap_or(1).abs() <= 1, "{line}");
    }
}

#[test]
fn atom_and_prefix_honor_the_options() {
    // spec/10 rule 9
    let ucum_lib = ucum_core::ucum().unwrap();
    for line in lines(&ucum(&[
        "fake",
        "atom",
        "--no-arbitrary",
        "-n",
        "500",
        "-s",
        "1",
    ])) {
        assert!(!line.ends_with("\tarbitrary"), "{line}");
    }
    for line in lines(&ucum(&[
        "fake", "prefix", "--common", "-n", "200", "-s", "1",
    ])) {
        let code = line.split('\t').next().unwrap();
        assert!(
            ["k", "c", "m", "u", "n", "p", "d", "M", "G"].contains(&code),
            "{line}"
        );
        assert!(ucum_lib.prefix(code).is_some());
    }
}

#[test]
fn documented_seeded_output_matches_the_cli() {
    // The two workspace READMEs are outside the standalone ucum-cli package.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    if !root.join("ucum-fake").is_dir() {
        return;
    }
    for path in ["README.md", "ucum-fake/README.md"] {
        let readme = std::fs::read_to_string(root.join(path)).unwrap();
        let mut examples = 0;
        for block in readme.split("$ ucum fake ").skip(1) {
            let (args, output) = block.split_once('\n').unwrap();
            if !args.contains("--seed ") {
                continue;
            }
            let expected: Vec<_> = output
                .lines()
                .take_while(|line| !line.starts_with('$') && !line.starts_with("```"))
                .collect();
            let argv: Vec<_> = std::iter::once("fake")
                .chain(args.split_whitespace())
                .collect();
            assert_eq!(lines(&ucum(&argv)), expected, "{args}");
            examples += 1;
        }
        assert!(examples > 0);
    }
}
