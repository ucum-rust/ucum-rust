//! The published `ucum` crate holds only what belongs in it.

use std::process::Command;

#[test]
fn the_crate_contains_only_expected_files() {
    let output = Command::new(env!("CARGO"))
        .args([
            "package",
            "--list",
            "--allow-dirty",
            "--offline",
            "-p",
            "ucum",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // Cargo lists paths with the platform's separator.
    let list = String::from_utf8(output.stdout).unwrap().replace('\\', "/");
    let unexpected: Vec<&str> = list
        .lines()
        .filter(|path| {
            !matches!(
                *path,
                ".cargo_vcs_info.json"
                    | "Cargo.lock"
                    | "Cargo.toml"
                    | "Cargo.toml.orig"
                    | "CHANGELOG.md"
                    | "LICENSE-APACHE"
                    | "LICENSE-MIT"
                    | "LICENSE.md"
                    | "README.md"
                    | "clippy.toml"
            ) && !path.starts_with("LICENSES/")
                && !path.starts_with("src/")
        })
        .collect();
    assert!(
        unexpected.is_empty(),
        "unexpected files in the crate (add them to `exclude` in Cargo.toml):\n{}",
        unexpected.join("\n")
    );
}
