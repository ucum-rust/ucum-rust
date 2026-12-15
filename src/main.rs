//! `ucum`: a command-line front end for the `ucum-rust` crate (spec/09).

#![forbid(unsafe_code)]

use std::io::Write;
use std::process::ExitCode;

use ucum_rust::{Atom, Case, Error, Ucum, format_number};

const USAGE: &str = "\
ucum — Unified Code for Units of Measure (UCUM)

USAGE:
    ucum validate [--case-insensitive] <EXPRESSION>...
    ucum convert <VALUE> <FROM> <TO>
    ucum canonical <EXPRESSION>
    ucum commensurable <A> <B>
    ucum display <EXPRESSION>
    ucum info <CODE>
    ucum search <TEXT>
    ucum table [--json]
    ucum license
    ucum --version | --help

EXAMPLES:
    ucum validate mg/dL 'kg.m/s2'
    ucum convert 98.6 '[degF]' Cel
    ucum canonical 'mmol/L'
    ucum display 'm3.kg-1.s-2'

EXIT STATUS:
    0 success; 1 an expression was invalid or a conversion failed; 2 usage error.
";

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|_| Failure::Usage("arguments must be valid UTF-8".into()))
        })
        .collect::<Result<Vec<_>, _>>();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    match args.and_then(|args| run(&args, &mut out)) {
        Ok(code) => code,
        Err(Failure::Usage(message)) => {
            eprintln!("error: {message}\n\n{USAGE}");
            ExitCode::from(2)
        }
        Err(Failure::Ucum(error)) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
        Err(Failure::Io(error)) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

#[derive(Debug)]
enum Failure {
    Usage(String),
    Ucum(Error),
    Io(std::io::Error),
}

impl From<Error> for Failure {
    fn from(e: Error) -> Self {
        Failure::Ucum(e)
    }
}

impl From<std::io::Error> for Failure {
    fn from(e: std::io::Error) -> Self {
        Failure::Io(e)
    }
}

fn arity(args: &[String], n: usize, command: &str) -> Failure {
    Failure::Usage(format!(
        "'{command}' takes {n} argument(s), got {}",
        args.len()
    ))
}

fn run(args: &[String], out: &mut dyn Write) -> Result<ExitCode, Failure> {
    let Some((command, rest)) = args.split_first() else {
        write!(out, "{USAGE}")?;
        return Ok(ExitCode::SUCCESS);
    };
    match command.as_str() {
        "-h" | "--help" | "help" => {
            if !rest.is_empty() {
                return Err(arity(rest, 0, command));
            }
            write!(out, "{USAGE}")?;
            Ok(ExitCode::SUCCESS)
        }
        "-V" | "--version" | "version" => {
            if !rest.is_empty() {
                return Err(arity(rest, 0, command));
            }
            let ucum = ucum_rust::ucum()?;
            writeln!(
                out,
                "ucum {} (UCUM {} table, revision {})",
                env!("CARGO_PKG_VERSION"),
                ucum.version(),
                ucum.revision_date()
            )?;
            Ok(ExitCode::SUCCESS)
        }
        "validate" => validate(rest, out),
        "convert" => {
            let [value, from, to] = rest else {
                return Err(arity(rest, 3, "convert"));
            };
            let ucum = ucum_rust::ucum()?;
            let value: f64 = value
                .parse()
                .ok()
                .filter(|v: &f64| v.is_finite())
                .ok_or_else(|| Failure::Ucum(Error::InvalidNumber(value.clone())))?;
            writeln!(out, "{}", format_number(ucum.convert(value, from, to)?))?;
            Ok(ExitCode::SUCCESS)
        }
        "canonical" => {
            let [expression] = rest else {
                return Err(arity(rest, 1, "canonical"));
            };
            writeln!(out, "{}", ucum_rust::ucum()?.canonical(expression)?)?;
            Ok(ExitCode::SUCCESS)
        }
        "commensurable" => {
            let [a, b] = rest else {
                return Err(arity(rest, 2, "commensurable"));
            };
            let yes = ucum_rust::ucum()?.is_commensurable(a, b)?;
            writeln!(out, "{}", if yes { "yes" } else { "no" })?;
            Ok(if yes {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            })
        }
        "display" => {
            let [expression] = rest else {
                return Err(arity(rest, 1, "display"));
            };
            writeln!(out, "{}", ucum_rust::ucum()?.display_name(expression)?)?;
            Ok(ExitCode::SUCCESS)
        }
        "info" => {
            let [code] = rest else {
                return Err(arity(rest, 1, "info"));
            };
            info(ucum_rust::ucum()?, code, out)
        }
        "search" => {
            let [text] = rest else {
                return Err(arity(rest, 1, "search"));
            };
            let ucum = ucum_rust::ucum()?;
            let found = ucum.search(text);
            for atom in &found {
                writeln!(out, "{}\t{}\t{}", atom.code, atom.name(), atom.property)?;
            }
            Ok(if found.is_empty() {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            })
        }
        "table" => {
            let ucum = ucum_rust::ucum()?;
            match rest {
                [] => table_text(ucum, out)?,
                [flag] if flag == "--json" => table_json(ucum, out)?,
                _ => return Err(Failure::Usage("'table' takes only --json".to_string())),
            }
            Ok(ExitCode::SUCCESS)
        }
        "license" => {
            if !rest.is_empty() {
                return Err(arity(rest, 0, command));
            }
            writeln!(out, "{}", ucum_rust::UCUM_COPYRIGHT_NOTICE)?;
            Ok(ExitCode::SUCCESS)
        }
        other => Err(Failure::Usage(format!("unknown command '{other}'"))),
    }
}

fn validate(args: &[String], out: &mut dyn Write) -> Result<ExitCode, Failure> {
    let mut case = Case::Sensitive;
    let mut expressions = args;
    while let Some((first, tail)) = expressions.split_first() {
        if first == "--" {
            expressions = tail;
            break;
        } else if first == "--case-insensitive" || first == "-i" {
            case = Case::Insensitive;
            expressions = tail;
        } else if first.starts_with("--")
            || (first.len() > 1
                && first.starts_with('-')
                && !first
                    .get(1..2)
                    .is_some_and(|s| s.bytes().all(|b| b.is_ascii_digit())))
        {
            return Err(Failure::Usage(format!("unknown option '{first}'")));
        } else {
            break;
        }
    }
    if expressions.is_empty() {
        return Err(Failure::Usage(
            "'validate' needs at least one expression".to_string(),
        ));
    }
    let ucum = ucum_rust::ucum()?;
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
                writeln!(out, "invalid\t{expression}\t{error}")?;
            }
        }
    }
    Ok(if all_valid {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn kind(atom: &Atom) -> &'static str {
    if atom.is_base {
        "base"
    } else if atom.is_special {
        "special"
    } else if atom.is_arbitrary {
        "arbitrary"
    } else {
        "derived"
    }
}

fn definition_text(atom: &Atom) -> String {
    match &atom.definition {
        None => String::new(),
        Some(d) => match &d.function {
            Some(f) => format!("{}({} {})", f.name, format_number(f.value), f.unit),
            None => format!("{} {}", d.value_text, d.unit),
        },
    }
}

fn info(ucum: &Ucum, code: &str, out: &mut dyn Write) -> Result<ExitCode, Failure> {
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
        return Ok(ExitCode::SUCCESS);
    }
    if let Some(prefix) = ucum.prefix(code) {
        writeln!(out, "prefix:        {}", prefix.code)?;
        writeln!(out, "code (c/i):    {}", prefix.code_ci)?;
        writeln!(out, "name:          {}", prefix.name)?;
        if !prefix.print_symbol.is_empty() {
            writeln!(out, "print symbol:  {}", prefix.print_symbol)?;
        }
        writeln!(out, "value:         {}", prefix.value_text)?;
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

/// A JSON string literal.
fn json(text: &str) -> String {
    let mut out = String::with_capacity(text.len().saturating_add(2));
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json_opt(text: Option<&str>) -> String {
    text.map_or_else(|| "null".to_string(), json)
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
        json(ucum_rust::UCUM_COPYRIGHT_NOTICE)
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
                    .map(ucum_rust::Canonical::unit)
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

    struct BrokenWriter;

    impl Write for BrokenWriter {
        fn write(&mut self, _buf: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("broken pipe"))
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn run_args(args: &[&str]) -> Result<ExitCode, Failure> {
        let strings: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
        let mut buf = Vec::new();
        run(&strings, &mut buf)
    }

    #[test]
    fn json_escapes_special_characters() {
        assert_eq!(
            json("a \"b\\c\nd\re\tf\u{0007}\u{001f}"),
            "\"a \\\"b\\\\c\\nd\\re\\tf\\u0007\\u001f\""
        );
    }

    #[test]
    fn subcommand_arity_and_io_errors() {
        for args in [
            vec!["canonical"],
            vec!["commensurable", "m"],
            vec!["display"],
            vec!["info"],
            vec!["search"],
            vec!["help", "x"],
            vec!["-h", "x"],
            vec!["version", "x"],
            vec!["-V", "x"],
        ] {
            assert!(matches!(run_args(&args), Err(Failure::Usage(_))));
        }
        for args in [vec!["-h"], vec!["help"], vec!["-V"], vec!["version"]] {
            assert_eq!(run_args(&args).unwrap(), ExitCode::SUCCESS);
        }

        let mut buf = Vec::new();
        let strings = vec!["info".to_string(), "2.Cel".to_string()];
        assert_eq!(run(&strings, &mut buf).unwrap(), ExitCode::SUCCESS);
        let text = String::from_utf8(buf).unwrap();
        assert!(text.contains("canonical:     ("));

        let mut da_buf = Vec::new();
        assert_eq!(
            run(&["info".to_string(), "da".to_string()], &mut da_buf).unwrap(),
            ExitCode::SUCCESS
        );
        assert!(
            String::from_utf8(da_buf)
                .unwrap()
                .contains("print symbol:  da")
        );

        let custom = Ucum::from_xml(
            r#"<root><prefix Code="p" CODE="P"><name>p</name><value value="2"/></prefix><base-unit Code="m" CODE="M" dim="L"/></root>"#,
        )
        .unwrap();
        let mut p_buf = Vec::new();
        assert_eq!(info(&custom, "p", &mut p_buf).unwrap(), ExitCode::SUCCESS);
        assert!(!String::from_utf8(p_buf).unwrap().contains("print symbol:"));

        let mut broken = BrokenWriter;
        assert!(matches!(
            run(&["license".to_string()], &mut broken),
            Err(Failure::Io(_))
        ));
    }
}
