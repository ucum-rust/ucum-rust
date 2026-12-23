//! `ucum fake`: random fake UCUM data (spec/09 rule 5, spec/10).

use std::io::Write;
use std::process::ExitCode;

use ucum_core::format_number;
use ucum_fake::{Config, Generator, Rng};

use crate::output::{json, json_number, kind};
use crate::{Failure, FakeArgs, FakeKind};

/// A probability option, checked to lie in `[0, 1]`.
fn probability(name: &str, p: f64) -> Result<f64, Failure> {
    if (0.0..=1.0).contains(&p) {
        Ok(p)
    } else {
        Err(Failure::Usage(format!(
            "--{name} must be between 0 and 1, got {p}"
        )))
    }
}

/// The generator configuration the options describe.
fn config(args: &FakeArgs) -> Result<Config, Failure> {
    // The library raises these to 1; on the command line, say so instead.
    if args.max_components < 1 {
        return Err(Failure::Usage("--max-components must be at least 1".into()));
    }
    if args.max_exponent < 1 {
        return Err(Failure::Usage(format!(
            "--max-exponent must be at least 1, got {}",
            args.max_exponent
        )));
    }
    Ok(Config::default()
        .with_max_components(args.max_components)
        .with_max_depth(args.max_depth)
        .with_max_exponent(args.max_exponent)
        .with_prefix_probability(probability("prefix-probability", args.prefix_probability)?)
        .with_annotation_probability(probability(
            "annotation-probability",
            args.annotation_probability,
        )?)
        .with_special_probability(probability("special", args.special)?)
        .with_arbitrary(!args.no_arbitrary)
        .with_common(args.common))
}

/// Prints `args.count` items of `args.kind`, one per line.
pub(crate) fn fake(args: &FakeArgs, out: &mut dyn Write) -> Result<ExitCode, Failure> {
    let config = config(args)?;
    let rng = args.seed.map_or_else(Rng::from_entropy, Rng::new);
    let mut fake = Generator::new(ucum_core::ucum()?, rng)?.with_config(config);
    for _ in 0..args.count {
        let line = item(&mut fake, args.kind, args.json)?;
        writeln!(out, "{line}")?;
    }
    Ok(ExitCode::SUCCESS)
}

/// One generated item as a text or JSON line.
fn item(fake: &mut Generator<'_>, kind_of: FakeKind, as_json: bool) -> Result<String, Failure> {
    Ok(match kind_of {
        FakeKind::Atom => {
            let atom = fake.atom();
            if as_json {
                format!(
                    "{{\"code\": {}, \"name\": {}, \"property\": {}, \"kind\": {}}}",
                    json(&atom.code),
                    json(atom.name()),
                    json(&atom.property),
                    json(kind(atom))
                )
            } else {
                format!(
                    "{}\t{}\t{}\t{}",
                    atom.code,
                    atom.name(),
                    atom.property,
                    kind(atom)
                )
            }
        }
        FakeKind::Prefix => {
            let prefix = fake.prefix().ok_or(ucum_fake::FakeError::EmptyTable)?;
            if as_json {
                format!(
                    "{{\"code\": {}, \"name\": {}, \"value\": {}}}",
                    json(&prefix.code),
                    json(&prefix.name),
                    json(&prefix.value_text)
                )
            } else {
                format!("{}\t{}\t{}", prefix.code, prefix.name, prefix.value_text)
            }
        }
        FakeKind::Unit => expression_line(&fake.unit(), as_json),
        FakeKind::Expression => expression_line(&fake.expression(), as_json),
        FakeKind::Invalid => expression_line(&fake.invalid_expression(), as_json),
        FakeKind::Quantity => {
            let q = fake.quantity();
            if as_json {
                format!(
                    "{{\"value\": {}, \"unit\": {}}}",
                    json_number(q.value),
                    json(&q.unit)
                )
            } else {
                q.to_string()
            }
        }
        FakeKind::Pair => {
            let (a, b) = fake.commensurable_pair();
            if as_json {
                format!("{{\"a\": {}, \"b\": {}}}", json(&a), json(&b))
            } else {
                format!("{a}\t{b}")
            }
        }
        FakeKind::Conversion => {
            let c = fake.conversion();
            if as_json {
                format!(
                    "{{\"value\": {}, \"from\": {}, \"to\": {}, \"result\": {}}}",
                    json_number(c.value),
                    json(&c.from),
                    json(&c.to),
                    json_number(c.result)
                )
            } else {
                format!(
                    "{}\t{}\t{}\t{}",
                    format_number(c.value),
                    c.from,
                    format_number(c.result),
                    c.to
                )
            }
        }
    })
}

fn expression_line(expression: &str, as_json: bool) -> String {
    if as_json {
        format!("{{\"expression\": {}}}", json(expression))
    } else {
        expression.to_string()
    }
}
