//! The subcommands other than `fake` (spec/09 rule 1).
//!
//! Each writes to `out` and returns the exit status for an outcome it
//! reports itself ("invalid", "no"), or a [`Failure`] for one the caller
//! reports.

use std::io::Write;
use std::process::ExitCode;

use ucum_core::{Case, Error, Ucum, format_number};

use crate::output::{column, definition_text, json, json_opt, kind};
use crate::{Command, Failure};

/// Runs one subcommand.
pub(crate) fn dispatch(command: &Command, out: &mut dyn Write) -> Result<ExitCode, Failure> {
    match command {
        Command::Validate {
            case_insensitive,
            expressions,
        } => {
            let case = if *case_insensitive {
                Case::Insensitive
            } else {
                Case::Sensitive
            };
            validate(ucum_core::ucum()?, case, expressions, out)
        }
        Command::Convert { value, from, to } => {
            let ucum = ucum_core::ucum()?;
            // Parsed here rather than by clap so a bad number is an invalid
            // input (exit 1), like a bad unit, not a usage error.
            let number: f64 = value
                .parse()
                .ok()
                .filter(|v: &f64| v.is_finite())
                .ok_or_else(|| Failure::Ucum(Error::InvalidNumber(value.clone())))?;
            writeln!(out, "{}", format_number(ucum.convert(number, from, to)?))?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Canonical { expression } => {
            writeln!(out, "{}", ucum_core::ucum()?.canonical(expression)?)?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Commensurable { a, b } => {
            let yes = ucum_core::ucum()?.is_commensurable(a, b)?;
            writeln!(out, "{}", if yes { "yes" } else { "no" })?;
            Ok(if yes {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        Command::Display { expression } => {
            writeln!(out, "{}", ucum_core::ucum()?.display_name(expression)?)?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Info { code } => info(ucum_core::ucum()?, code, out),
        Command::Search { text } => {
            let found = ucum_core::ucum()?.search(text);
            for atom in &found {
                writeln!(out, "{}\t{}\t{}", atom.code, atom.name(), atom.property)?;
            }
            Ok(if found.is_empty() {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            })
        }
        Command::Table { json } => {
            let ucum = ucum_core::ucum()?;
            if *json {
                table_json(ucum, out)?;
            } else {
                table_text(ucum, out)?;
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Fake(args) => crate::fake::fake(args, out),
        Command::License => {
            writeln!(out, "{}", ucum_core::UCUM_COPYRIGHT_NOTICE)?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Version => version(out),
    }
}

/// `ucum --version`: the crate and table versions.
pub(crate) fn version(out: &mut dyn Write) -> Result<ExitCode, Failure> {
    let ucum = ucum_core::ucum()?;
    writeln!(
        out,
        "ucum {} (UCUM {} table, revision {})",
        env!("CARGO_PKG_VERSION"),
        ucum.version(),
        ucum.revision_date()
    )?;
    Ok(ExitCode::SUCCESS)
}

/// `ucum validate`: one line per expression; exit 1 if any is invalid.
///
/// A valid expression whose normalized form differs from the input (for
/// example `MG/DL` read case-insensitively) gets that form as a third column.
fn validate(
    ucum: &Ucum,
    case: Case,
    expressions: &[String],
    out: &mut dyn Write,
) -> Result<ExitCode, Failure> {
    let mut all_valid = true;
    for expression in expressions {
        match ucum.parse_with(expression, case) {
            Ok(tree) => {
                let normalized = tree.to_string();
                if normalized == *expression {
                    writeln!(out, "valid\t{expression}")?;
                } else {
                    writeln!(out, "valid\t{expression}\t{normalized}")?;
                }
            }
            Err(error) => {
                all_valid = false;
                writeln!(out, "invalid\t{}\t{error}", column(expression))?;
            }
        }
    }
    Ok(if all_valid {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

/// `ucum info`: an atom, a prefix, or both when the code is both (`m` is
/// meter and milli), else an expression.
pub(crate) fn info(ucum: &Ucum, code: &str, out: &mut dyn Write) -> Result<ExitCode, Failure> {
    if let Some(atom) = ucum.atom(code) {
        writeln!(out, "code:          {}", atom.code)?;
        writeln!(out, "code (c/i):    {}", atom.code_ci)?;
        writeln!(out, "name:          {}", atom.names.join("; "))?;
        if let Some(symbol) = &atom.print_symbol {
            writeln!(out, "print symbol:  {symbol}")?;
        }
        writeln!(out, "property:      {}", atom.property)?;
        if let Some(class) = &atom.class {
            writeln!(out, "class:         {class}")?;
        }
        writeln!(out, "kind:          {}", kind(atom))?;
        writeln!(
            out,
            "metric:        {}",
            if atom.is_metric { "yes" } else { "no" }
        )?;
        if atom.definition.is_some() {
            writeln!(out, "definition:    {}", definition_text(atom))?;
        }
        if let Ok(canonical) = ucum.canonical(&atom.code) {
            writeln!(out, "canonical:     {canonical}")?;
        }
    }
    if let Some(prefix) = ucum.prefix(code) {
        if ucum.atom(code).is_some() {
            writeln!(out)?;
        }
        writeln!(out, "prefix:        {}", prefix.code)?;
        writeln!(out, "code (c/i):    {}", prefix.code_ci)?;
        writeln!(out, "name:          {}", prefix.name)?;
        if !prefix.print_symbol.is_empty() {
            writeln!(out, "print symbol:  {}", prefix.print_symbol)?;
        }
        writeln!(out, "value:         {}", prefix.value_text)?;
    }
    if ucum.atom(code).is_some() || ucum.prefix(code).is_some() {
        return Ok(ExitCode::SUCCESS);
    }
    // Not a single atom or prefix: describe it as an expression.
    let tree = ucum.parse(code)?;
    writeln!(out, "expression:    {tree}")?;
    writeln!(out, "display name:  {}", ucum.display_name(code)?)?;
    match ucum.canonical(code) {
        Ok(canonical) => writeln!(out, "canonical:     {canonical}")?,
        Err(error) => writeln!(out, "canonical:     ({error})")?,
    }
    Ok(ExitCode::SUCCESS)
}

/// `ucum table`: tab-separated prefixes, then units.
fn table_text(ucum: &Ucum, out: &mut dyn Write) -> Result<(), Failure> {
    writeln!(
        out,
        "# UCUM {} ({}) — prefixes",
        ucum.version(),
        ucum.revision_date()
    )?;
    for prefix in ucum.prefixes() {
        writeln!(
            out,
            "{}\t{}\t{}",
            prefix.code, prefix.name, prefix.value_text
        )?;
    }
    writeln!(out, "# units")?;
    for atom in ucum.atoms() {
        writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}",
            atom.code,
            atom.name(),
            atom.property,
            kind(atom),
            definition_text(atom)
        )?;
    }
    Ok(())
}

/// The whole table as JSON, for the website (spec/09 rule 3).
fn table_json(ucum: &Ucum, out: &mut dyn Write) -> Result<(), Failure> {
    writeln!(out, "{{")?;
    writeln!(
        out,
        "  \"crateVersion\": {},",
        json(env!("CARGO_PKG_VERSION"))
    )?;
    writeln!(out, "  \"ucumVersion\": {},", json(ucum.version()))?;
    writeln!(out, "  \"revisionDate\": {},", json(ucum.revision_date()))?;
    writeln!(
        out,
        "  \"notice\": {},",
        json(ucum_core::UCUM_COPYRIGHT_NOTICE)
    )?;
    writeln!(out, "  \"prefixes\": [")?;
    let prefixes = ucum.prefixes();
    for (i, p) in prefixes.iter().enumerate() {
        let comma = if i.saturating_add(1) < prefixes.len() {
            ","
        } else {
            ""
        };
        writeln!(
            out,
            "    {{\"code\": {}, \"codeCi\": {}, \"name\": {}, \"printSymbol\": {}, \"value\": {}}}{comma}",
            json(&p.code),
            json(&p.code_ci),
            json(&p.name),
            json(&p.print_symbol),
            json(&p.value_text)
        )?;
    }
    writeln!(out, "  ],")?;
    writeln!(out, "  \"units\": [")?;
    let atoms = ucum.atoms();
    for (i, a) in atoms.iter().enumerate() {
        let comma = if i.saturating_add(1) < atoms.len() {
            ","
        } else {
            ""
        };
        let canonical = ucum.canonical(&a.code).ok();
        let names: Vec<String> = a.names.iter().map(|n| json(n)).collect();
        writeln!(
            out,
            "    {{\"code\": {}, \"codeCi\": {}, \"names\": [{}], \"printSymbol\": {}, \"property\": {}, \"class\": {}, \"kind\": {}, \"isMetric\": {}, \"definition\": {}, \"canonicalMagnitude\": {}, \"canonicalUnit\": {}}}{comma}",
            json(&a.code),
            json(&a.code_ci),
            names.join(", "),
            json_opt(a.print_symbol.as_deref()),
            json(&a.property),
            json_opt(a.class.as_deref()),
            json(kind(a)),
            a.is_metric,
            json_opt(a.definition.as_ref().map(|_| definition_text(a)).as_deref()),
            json_opt(
                canonical
                    .as_ref()
                    .map(|c| format_number(c.magnitude()))
                    .as_deref()
            ),
            json_opt(
                canonical
                    .as_ref()
                    .map(ucum_core::Canonical::unit)
                    .as_deref()
            ),
        )?;
    }
    writeln!(out, "  ]")?;
    writeln!(out, "}}")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_write_error_anywhere_is_reported() {
        let ucum = Ucum::from_xml(
            r#"<root><prefix Code="k" CODE="K"><name>kilo</name><printSymbol>k</printSymbol><value value="1e3"/></prefix><base-unit Code="m" CODE="M" dim="L"><name>meter</name><printSymbol>m</printSymbol><property>length</property></base-unit><unit Code="k" CODE="KU" isMetric="no" class="c"><name>unit</name><property>length</property><value Unit="m" value="2"/></unit></root>"#,
        )
        .unwrap();
        type Run<'a> = &'a dyn Fn(&mut dyn Write) -> Result<(), Failure>;
        let commands: [(&str, Run); 6] = [
            ("version", &|out| version(out).map(drop)),
            ("info k", &|out| info(&ucum, "k", out).map(drop)),
            ("info k.m", &|out| info(&ucum, "k.m", out).map(drop)),
            ("validate", &|out| {
                let expressions = ["m".to_string(), "m.".to_string()];
                validate(&ucum, Case::Sensitive, &expressions, out).map(drop)
            }),
            ("table", &|out| table_text(&ucum, out)),
            ("table --json", &|out| table_json(&ucum, out)),
        ];
        for (name, run) in commands {
            // A byte slice takes only as much as it holds: fail at the first
            // byte, then the second, and so on.
            let mut room = vec![0; 1 << 14];
            let mut size = 0;
            while let Err(failure) = run(&mut &mut room[..size]) {
                assert!(matches!(failure, Failure::Io(_)), "{name}: {failure}");
                size += 1;
            }
            assert!(size > 10, "{name} wrote only {size} bytes");
        }
    }
}
