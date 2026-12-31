//! Every `spec/NN rule M` citation in the repository names a rule that
//! exists (spec/README.md).

use std::fs;
use std::path::{Path, PathBuf};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if path.is_dir() {
            if !matches!(
                name.as_str(),
                "target" | "node_modules" | ".git" | ".svelte-kit" | "build" | "data"
            ) {
                files(&path, out);
            }
        } else {
            out.push(path);
        }
    }
}

/// The rule numbers defined in `spec/NN-*.md`, from `**Rule M.**` lines.
fn rules(number: &str) -> Vec<u32> {
    let spec = Path::new(ROOT).join("spec");
    let file = fs::read_dir(&spec)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(&format!("{number}-"))
        })
        .unwrap_or_else(|| panic!("no spec/{number}-*.md"));
    fs::read_to_string(file)
        .unwrap()
        .lines()
        .filter_map(|line| line.strip_prefix("**Rule "))
        .map(|rest| rest.split('.').next().unwrap().parse().unwrap())
        .collect()
}

/// `text` on one line, without the comment markers, so that a citation may be
/// wrapped.
fn one_line(text: &str) -> String {
    text.lines()
        .flat_map(|line| {
            let line = line.trim_start();
            ["//!", "///", "//", "#", "*"]
                .iter()
                .find_map(|marker| line.strip_prefix(marker))
                .unwrap_or(line)
                .split_whitespace()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Citations in `text`: `spec/NN rule M`, `spec/NN rules A-B`, and lists such
/// as `spec/NN rules A, B, and C`.
#[expect(
    clippy::string_slice,
    reason = "slices just past an ASCII match found by str::find"
)]
fn citations(text: &str) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    let text = one_line(text);
    let mut rest = text.as_str();
    while let Some(at) = rest.find("spec/") {
        rest = &rest[at + 5..];
        let number: String = rest.chars().take(2).collect();
        if number.len() != 2 || !number.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let after =
            rest[2..].trim_start_matches(|c: char| c != ' ' && c != '\n' && c != ')' && c != ',');
        let words = after.trim_start();
        let (mut numbers, listed) = if let Some(r) = words.strip_prefix("rules ") {
            (r, true)
        } else if let Some(r) = words.strip_prefix("rule ") {
            (r, false)
        } else {
            continue;
        };
        loop {
            let range: String = numbers
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '-' || *c == '\u{2013}')
                .collect();
            for rule in range.split(['-', '\u{2013}']).filter(|s| !s.is_empty()) {
                out.push((number.clone(), rule.parse().unwrap()));
            }
            let after = &numbers[range.len()..];
            let next = [", and ", " and ", ", "]
                .iter()
                .find_map(|separator| after.strip_prefix(separator));
            match next {
                Some(next) if listed && next.starts_with(|c: char| c.is_ascii_digit()) => {
                    numbers = next;
                }
                _ => break,
            }
        }
    }
    out
}

#[test]
fn every_citation_resolves() {
    let mut all = Vec::new();
    files(Path::new(ROOT), &mut all);
    let mut checked = 0;
    let mut broken = Vec::new();
    for path in all {
        // Binary files hold no citations.
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        for (number, rule) in citations(&text) {
            checked += 1;
            if !rules(&number).contains(&rule) {
                broken.push(format!("{}: spec/{number} rule {rule}", path.display()));
            }
        }
    }
    assert!(
        checked > 30,
        "only {checked} citations found; is the scanner broken?"
    );
    assert!(
        broken.is_empty(),
        "broken citations:\n{}",
        broken.join("\n")
    );
}

#[test]
fn the_scanner_reads_wrapped_and_listed_rules() {
    let wrapped = "// see spec/04\n// rule 2, and spec/05 rules\n// 1 and 4.";
    let listed = "# spec/02 rules 1, 2, and 4-5";
    let expected = |number: &str, rules: &[u32]| {
        rules
            .iter()
            .map(|r| (number.to_string(), *r))
            .collect::<Vec<_>>()
    };
    let mut both = expected("04", &[2]);
    both.extend(expected("05", &[1, 4]));
    assert_eq!(citations(wrapped), both);
    assert_eq!(citations(listed), expected("02", &[1, 2, 4, 5]));
}

#[test]
fn the_scanner_reads_both_forms() {
    assert_eq!(
        citations("see spec/02 rule 4 and spec/03 rules 1-3, spec/04-semantics.md rule 2"),
        vec![
            ("02".to_string(), 4),
            ("03".to_string(), 1),
            ("03".to_string(), 3),
            ("04".to_string(), 2)
        ]
    );
}
