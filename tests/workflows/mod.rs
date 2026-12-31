//! Every GitHub Action in every workflow is pinned to a full commit SHA, so a
//! moved tag cannot change what runs with the release's permissions.

use std::fs;
use std::path::Path;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

#[test]
fn every_action_is_pinned_by_commit() {
    let mut checked = 0;
    let mut unpinned = Vec::new();
    for dir in [".github/workflows", "ucum-rust.github.io/.github/workflows"] {
        for entry in fs::read_dir(Path::new(ROOT).join(dir)).unwrap() {
            let path = entry.unwrap().path();
            for line in fs::read_to_string(&path).unwrap().lines() {
                let line = line.trim_start();
                let line = line.strip_prefix("- ").unwrap_or(line);
                let Some(action) = line.strip_prefix("uses: ") else {
                    continue;
                };
                let action = action.split_whitespace().next().unwrap_or("");
                if action.starts_with("./") {
                    continue;
                }
                checked += 1;
                let pinned = action.rsplit_once('@').is_some_and(|(_, commit)| {
                    commit.len() == 40 && commit.chars().all(|c| c.is_ascii_hexdigit())
                });
                if !pinned {
                    unpinned.push(format!("{}: {action}", path.display()));
                }
            }
        }
    }
    assert!(checked > 10, "only {checked} actions found");
    assert!(
        unpinned.is_empty(),
        "actions not pinned by commit:\n{}",
        unpinned.join("\n")
    );
}

/// The arguments of each command in the workflows that starts with `command`.
fn installs(command: &str) -> Vec<String> {
    let mut found = Vec::new();
    for entry in fs::read_dir(Path::new(ROOT).join(".github/workflows")).unwrap() {
        let text = fs::read_to_string(entry.unwrap().path()).unwrap();
        for line in text.lines() {
            if let Some((_, arguments)) = line.split_once(command) {
                found.push(arguments.trim().to_string());
            }
        }
    }
    found
}

#[test]
fn every_tool_installed_in_ci_has_a_version() {
    let tools = |arguments: &str| {
        arguments
            .split_whitespace()
            .filter(|word| !word.starts_with('-'))
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    let cargo: Vec<String> = installs("cargo install ")
        .iter()
        .flat_map(|a| tools(a))
        .collect();
    let pip: Vec<String> = installs("pip install ")
        .iter()
        .flat_map(|a| tools(a))
        .collect();
    assert!(!cargo.is_empty() && !pip.is_empty());
    for tool in &cargo {
        assert!(tool.contains('@'), "cargo install {tool}: give a version");
    }
    for tool in &pip {
        assert!(tool.contains("=="), "pip install {tool}: give a version");
    }
    // Other `irm` calls fetch this project's own installer, to test it.
    let scoop: Vec<String> = installs("irm ")
        .into_iter()
        .filter(|arguments| arguments.to_ascii_lowercase().contains("scoop"))
        .collect();
    assert!(!scoop.is_empty());
    for arguments in scoop {
        assert!(
            arguments.starts_with("https://raw.githubusercontent.com/ScoopInstaller/Install/"),
            "irm {arguments}: fetch the installer at a pinned commit"
        );
    }
}
