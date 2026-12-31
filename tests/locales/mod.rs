//! The README translation index and the localized READMEs link both ways, and
//! the translations and site strings cover what the English text covers.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn read_text(rel: &str) -> String {
    let path = Path::new(ROOT).join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Every `locales/<code>` directory with its `index.md`, sorted by code.
fn translations() -> Vec<(String, String)> {
    let mut all: Vec<_> = fs::read_dir(Path::new(ROOT).join("locales"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|dir| dir.is_dir())
        .map(|dir| {
            let code = dir.file_name().unwrap().to_str().unwrap().to_string();
            let text = read_text(&format!("locales/{code}/index.md"));
            (code, text)
        })
        .collect();
    all.sort();
    all
}

#[test]
fn translations_are_reachable() {
    let readme = read_text("README.md");
    let index = readme
        .split_once("## Translations\n")
        .unwrap()
        .1
        .split("\n## ")
        .next()
        .unwrap();
    for (code, translated) in translations() {
        if code.ends_with("-001") {
            assert!(
                index.contains(&format!("](locales/{code}/index.md)")),
                "missing {code}"
            );
        }
        assert!(
            translated.contains("](../../README.md#translations)"),
            "missing return link in {code}"
        );
    }
}

/// The leading run of lowercase ASCII letters.
fn word(text: &str) -> String {
    text.chars().take_while(char::is_ascii_lowercase).collect()
}

/// The subcommands a README shows, as `` `ucum NAME `` or `$ ucum NAME`.
fn readme_subcommands(text: &str) -> BTreeSet<String> {
    ["`ucum ", "$ ucum "]
        .iter()
        .flat_map(|marker| text.split(marker).skip(1))
        .map(word)
        .filter(|name| !name.is_empty())
        .collect()
}

#[test]
fn translations_cover_the_english_cli_and_crates() {
    let english = read_text("locales/en-us/index.md");
    let subcommands = readme_subcommands(&english);
    assert!(subcommands.contains("fake") && subcommands.contains("license"));
    let mut problems = Vec::new();
    for (code, translated) in translations() {
        let shown = readme_subcommands(&translated);
        for name in subcommands.difference(&shown) {
            problems.push(format!("{code}: `ucum {name}`"));
        }
        for required in [
            "`ucum-core`",
            "`ucum-fake`",
            "`ucum-cli`",
            "cargo add --dev ucum-fake",
        ] {
            if !translated.contains(required) {
                problems.push(format!("{code}: {required}"));
            }
        }
    }
    assert!(problems.is_empty(), "missing:\n{}", problems.join("\n"));
}

const I18N: &str = "ucum-rust.github.io/src/lib/i18n.ts";

/// Each entry of `key` in the site's dictionaries, as its source text up to the
/// next key, with the 1-based line it starts on.
fn site_entries(source: &str, key: &str) -> Vec<(usize, String)> {
    let start = format!("\t{key}:");
    let lines: Vec<&str> = source.lines().collect();
    let mut entries = Vec::new();
    for (number, line) in lines.iter().enumerate() {
        let Some(rest) = line.strip_prefix(&start) else {
            continue;
        };
        let mut value = rest.to_string();
        for next in lines.iter().skip(number + 1) {
            let is_key = next
                .strip_prefix('\t')
                .and_then(|tail| tail.split_once(':'))
                .is_some_and(|(name, _)| name.chars().all(|c| c.is_ascii_alphanumeric()));
            if is_key || next.starts_with('}') {
                break;
            }
            value.push_str(next);
        }
        entries.push((number + 1, value));
    }
    entries
}

#[test]
fn site_cli_intro_covers_the_english_subcommands() {
    let source = read_text(I18N);
    // The `commands(..)` helper that most dictionaries call.
    let helper = source
        .split_once("const commands = ")
        .unwrap()
        .1
        .split_once(";\n")
        .unwrap()
        .0;
    let entries = site_entries(&source, "cliIntroHtml");
    assert!(entries.len() > 40, "found only {} entries", entries.len());
    let english = &entries.first().unwrap().1;
    let subcommands: Vec<String> = english
        .split("<code>")
        .skip(1)
        .filter_map(|rest| rest.split_once("</code>"))
        .map(|(code, _)| code.to_string())
        .filter(|code| code != "ucum" && *code == word(code))
        .collect();
    assert!(subcommands.iter().any(|name| name == "fake"));
    let mut problems = Vec::new();
    for (line, entry) in &entries {
        let calls_helper = entry.contains("commands(");
        for name in &subcommands {
            let listed = entry.contains(&format!("<code>{name}</code>"))
                || entry.contains(&format!("tt('{name}')"))
                || (calls_helper && helper.contains(&format!("'{name}'")));
            if !listed {
                problems.push(format!("{I18N}:{line}: {name}"));
            }
        }
        if !entry.contains("ucum-fake") {
            problems.push(format!("{I18N}:{line}: ucum-fake"));
        }
    }
    assert!(problems.is_empty(), "missing:\n{}", problems.join("\n"));
}

/// The number of validation cases in the UCUM functional test file.
fn validation_cases() -> usize {
    let mut rest = read_text("ucum-core/tests/data/UcumFunctionalTests.xml");
    let mut xml = String::new();
    while let Some((before, comment)) = rest.split_once("<!--") {
        xml.push_str(before);
        rest = comment.split_once("-->").unwrap().1.to_string();
    }
    xml.push_str(&rest);
    xml.split_once("<validation>")
        .unwrap()
        .1
        .split_once("</validation>")
        .unwrap()
        .0
        .matches("<case ")
        .count()
}

/// The Bengali and Persian digits some texts use for the count, as ASCII.
fn ascii_digits(text: &str) -> String {
    text.chars()
        .map(|c| {
            ['০', '۰']
                .iter()
                .find_map(|zero| u32::from(c).checked_sub(u32::from(*zero)))
                .and_then(|digit| char::from_digit(digit, 10))
                .unwrap_or(c)
        })
        .collect()
}

#[test]
fn stated_validation_counts_match_the_test_file() {
    let count = validation_cases().to_string();
    let mut problems = Vec::new();
    let mut texts = translations();
    texts.push(("README.md".to_string(), read_text("README.md")));
    for (line, entry) in site_entries(&read_text(I18N), "cardConformanceHtml") {
        texts.push((format!("{I18N}:{line}"), entry));
    }
    for (name, text) in texts {
        if !ascii_digits(&text).contains(&count) {
            problems.push(name);
        }
    }
    assert!(
        problems.is_empty(),
        "do not state {count} validation cases:\n{}",
        problems.join("\n")
    );
}
