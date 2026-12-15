//! The README translation index and the localized READMEs link both ways.

use std::fs;
use std::path::Path;

#[test]
fn translations_are_reachable() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = fs::read_to_string(root.join("README.md")).unwrap();
    let index = readme
        .split_once("## Translations\n")
        .unwrap()
        .1
        .split("\n## ")
        .next()
        .unwrap();
    for entry in fs::read_dir(root.join("locales")).unwrap() {
        let dir = entry.unwrap().path();
        if !dir.is_dir() {
            continue;
        }
        let code = dir.file_name().unwrap().to_str().unwrap();
        if code.ends_with("-001") {
            assert!(
                index.contains(&format!("](locales/{code}/index.md)")),
                "missing {code}"
            );
        }
        let translated = fs::read_to_string(dir.join("index.md")).unwrap();
        assert!(
            translated.contains("](../../README.md#translations)"),
            "missing return link in {code}"
        );
    }
}
