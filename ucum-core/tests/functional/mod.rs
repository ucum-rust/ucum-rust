//! The UCUM functional test suite (spec/01 rule 3).
//!
//! `tests/data/UcumFunctionalTests.xml` is the conformance file maintained
//! with the FHIR UCUM Java library (history entry of 3-Feb 2021), licensed
//! under the Eclipse Public License 1.0. It is test data only and is not
//! part of the published crate. Every case in it must pass.

use ucum_core::{Quantity, ucum};

const SUITE: &str = include_str!("../data/UcumFunctionalTests.xml");

/// One `<case .../>`: its attributes, entity-decoded.
struct Case {
    attributes: Vec<(String, String)>,
}

impl Case {
    fn get(&self, name: &str) -> &str {
        self.attributes
            .iter()
            .find(|(k, _)| k == name)
            .map_or("", |(_, v)| v.as_str())
    }

    fn id(&self) -> &str {
        self.get("id")
    }
}

#[expect(
    clippy::string_slice,
    reason = "slices at indices found by str::find on ASCII markup; a bad fixture fails the test"
)]
fn strip_comments(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        let end = rest[start..].find("-->").expect("unterminated comment");
        rest = &rest[start + end + 3..];
    }
    out.push_str(rest);
    out
}

#[expect(
    clippy::string_slice,
    reason = "slices at indices found by str::find on ASCII markup; a bad fixture fails the test"
)]
fn decode(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let semi = rest[amp..].find(';').expect("entity") + amp;
        let entity = &rest[amp + 1..semi];
        out.push(match entity {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            _ => {
                let code = entity.strip_prefix('#').expect("numeric reference");
                char::from_u32(code.parse().expect("decimal")).expect("char")
            }
        });
        rest = &rest[semi + 1..];
    }
    out.push_str(rest);
    out
}

/// The cases in `<section>...</section>`.
#[expect(
    clippy::string_slice,
    reason = "slices at indices found by str::find on ASCII markup; a bad fixture fails the test"
)]
fn cases(section: &str) -> Vec<Case> {
    let text = strip_comments(SUITE);
    let open = format!("<{section}>");
    let close = format!("</{section}>");
    let start = text.find(&open).expect("section") + open.len();
    let end = text.find(&close).expect("section end");
    let body = &text[start..end];
    let mut out = Vec::new();
    let mut rest = body;
    while let Some(at) = rest.find("<case") {
        let tail = &rest[at + 5..];
        let finish = tail.find("/>").expect("case end");
        let mut attributes = Vec::new();
        let mut attrs = &tail[..finish];
        while let Some(eq) = attrs.find("=\"") {
            let key = attrs[..eq].trim().to_string();
            let value_end = attrs[eq + 2..].find('"').expect("quote") + eq + 2;
            attributes.push((key, decode(&attrs[eq + 2..value_end])));
            attrs = &attrs[value_end + 1..];
        }
        out.push(Case { attributes });
        rest = &tail[finish + 2..];
    }
    out
}

/// Whether `actual` matches `expected` to the precision `expected` is
/// written with: half a unit in its last significant digit, but never
/// tighter than 1e-12 relative (an `f64` carries about 16 digits).
fn matches(actual: f64, expected: &str) -> bool {
    let target: f64 = expected.parse().expect("number");
    let mantissa = expected.split(['e', 'E']).next().unwrap_or(expected);
    let exponent: i32 = expected
        .split_once(['e', 'E'])
        .map_or(0, |(_, e)| e.parse().expect("exponent"));
    let decimals = mantissa
        .split_once('.')
        .map_or(0, |(_, f)| i32::try_from(f.len()).unwrap());
    let last_digit = 10f64.powi(exponent - decimals);
    let tolerance = (0.5 * last_digit).max(1e-12 * target.abs());
    (actual - target).abs() <= tolerance
}

#[test]
fn validation() {
    let ucum = ucum().unwrap();
    let cases = cases("validation");
    assert_eq!(cases.len(), 558, "validation case count changed");
    let mut failures = Vec::new();
    for case in &cases {
        let unit = case.get("unit");
        let expected = case.get("valid") == "true";
        let result = ucum.validate(unit);
        if result.is_ok() != expected {
            failures.push(format!(
                "{} {unit:?}: expected valid={expected}, got {result:?}",
                case.id()
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn display_name_generation() {
    let ucum = ucum().unwrap();
    let cases = cases("displayNameGeneration");
    assert_eq!(cases.len(), 9);
    for case in &cases {
        let name = ucum.display_name(case.get("unit")).unwrap();
        assert_eq!(name, case.get("display"), "case {}", case.id());
    }
}

/// Conversion cases that expect a value the table has since changed: the case,
/// the suite's outcome, and the table's (spec/01 rule 3).
///
/// 3-124 expects 4π × 10⁻⁷ for `[mu_0]`, exact until 2019. UCUM 2.3 has the
/// measured value.
const SUPERSEDED: [(&str, &str, &str); 1] =
    [("3-124", "0.00125663706143591729538506", "0.00125663706127")];

#[test]
fn conversion() {
    let ucum = ucum().unwrap();
    let cases = cases("conversion");
    assert_eq!(cases.len(), 30, "conversion case count changed");
    let mut failures = Vec::new();
    for case in &cases {
        let value: f64 = case.get("value").parse().unwrap();
        let (from, to, outcome) = (
            case.get("srcUnit"),
            case.get("dstUnit"),
            case.get("outcome"),
        );
        let superseded = SUPERSEDED.iter().find(|(id, _, _)| *id == case.id());
        let outcome = superseded.map_or(outcome, |(id, suite, table)| {
            // Drop the exception once the suite catches up.
            assert_eq!(outcome, *suite, "case {id} changed in the suite");
            table
        });
        match ucum.convert(value, from, to) {
            Ok(actual) if matches(actual, outcome) => {}
            other => failures.push(format!(
                "{} {value} {from} -> {to}: expected {outcome}, got {other:?}",
                case.id()
            )),
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

fn arithmetic(section: &str, multiply: bool) {
    let ucum = ucum().unwrap();
    let cases = cases(section);
    assert_eq!(
        cases.len(),
        if multiply { 2 } else { 3 },
        "{section} case count changed"
    );
    for case in &cases {
        let a = Quantity::new(case.get("v1").parse().unwrap(), case.get("u1"));
        let b = Quantity::new(case.get("v2").parse().unwrap(), case.get("u2"));
        let result = if multiply {
            ucum.multiply(&a, &b)
        } else {
            ucum.divide(&a, &b)
        }
        .unwrap();
        let expected_unit = match case.get("uRes") {
            "" => "1",
            unit => unit,
        };
        let actual = ucum
            .convert(result.value, &result.unit, expected_unit)
            .unwrap();
        assert!(
            matches(actual, case.get("vRes")),
            "case {}: {result} is {actual} {expected_unit}, expected {}",
            case.id(),
            case.get("vRes")
        );
    }
}

#[test]
fn multiplication() {
    arithmetic("multiplication", true);
}

#[test]
fn division() {
    arithmetic("division", false);
}

#[test]
fn tolerance_follows_written_precision() {
    assert!(matches(1.575, "1.6"));
    assert!(matches(25.2, "25"));
    assert!(!matches(25.6, "25"));
    assert!(matches(0.0063, "0.0063"));
    assert!(!matches(0.0064, "0.0063"));
    assert!(matches(
        1.0570008340246154e-18,
        "1.05700083402461546370946e-18"
    ));
}
