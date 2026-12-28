//! Policy checks for the `bin/cargo-dist-apt` Debian/Ubuntu APT repository
//! publisher (`https://ucum-rust.github.io/apt`, hosted in `ucum-rust/apt`).

use std::fs;
use std::path::Path;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const EXPECTED_FPR: &str = "82BF111F447042D14B08AF68D2724C1A0E3153FD";

fn read_text(rel: &str) -> String {
    let path = Path::new(ROOT).join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn is_lower_hex_len(s: &str, len: usize) -> bool {
    s.len() == len
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[test]
fn cargo_dist_apt_script_and_metadata_are_configured() {
    let script = read_text("bin/cargo-dist-apt");
    assert!(script.starts_with("#!/bin/sh\n"));
    for marker in [
        "dpkg-scanpackages --multiversion",
        "Types: deb",
        "Suites: ./",
        "Signed-By: /etc/apt/keyrings/",
    ] {
        assert!(
            script.contains(marker),
            "bin/cargo-dist-apt missing expected marker: {marker}"
        );
    }

    let makefile = read_text("Makefile");
    assert!(
        makefile.contains(&format!("APT_SIGNING_KEY ?= {EXPECTED_FPR}")),
        "Makefile must default APT_SIGNING_KEY to {EXPECTED_FPR}"
    );
    assert!(
        makefile.contains("bin/cargo-dist-apt --gpg-key-id"),
        "Makefile apt-repo target must invoke bin/cargo-dist-apt --gpg-key-id"
    );

    let cli_toml = read_text("ucum-cli/Cargo.toml");
    for required in [
        "[package.metadata.deb]",
        "name = \"ucum\"",
        "depends = \"libc6\"",
        "UCUM-LICENSE.md",
        "THIRD-PARTY-NOTICES.md",
        "LICENSES/",
    ] {
        assert!(
            cli_toml.contains(required),
            "ucum-cli/Cargo.toml missing {required}"
        );
    }

    let notices = read_text("ucum-cli/THIRD-PARTY-NOTICES.md");
    assert!(!notices.is_empty());
    assert!(
        notices.contains("## clap "),
        "ucum-cli/THIRD-PARTY-NOTICES.md must document clap"
    );

    assert!(
        !Path::new(ROOT)
            .join("ucum-rust.github.io/static/apt")
            .exists(),
        "APT repository must be hosted in ucum-rust/apt, not ucum-rust.github.io/static/apt"
    );
}

#[test]
fn apt_workflow_pins_all_actions() {
    let apt_wf = read_text(".github/workflows/apt.yml");
    let mut uses_count = 0usize;
    for line in apt_wf.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed
            .strip_prefix("uses:")
            .or_else(|| trimmed.strip_prefix("- uses:"))
        else {
            continue;
        };
        let target = rest.split('#').next().expect("uses target").trim();
        if target.starts_with("./") {
            continue;
        }
        let (_, sha) = target
            .split_once('@')
            .unwrap_or_else(|| panic!("action must be pinned by SHA: {target}"));
        assert!(
            is_lower_hex_len(sha, 40),
            "action must be pinned by 40-char commit SHA: {target}"
        );
        uses_count += 1;
    }
    assert!(uses_count > 0);
}

#[cfg(unix)]
#[test]
fn cargo_dist_apt_shell_syntax_and_help_succeed() {
    use std::process::Command;

    let syntax = Command::new("sh")
        .arg("-n")
        .arg("bin/cargo-dist-apt")
        .current_dir(ROOT)
        .output()
        .expect("failed to run sh -n bin/cargo-dist-apt");
    assert!(
        syntax.status.success(),
        "sh -n bin/cargo-dist-apt failed:\n{}",
        String::from_utf8_lossy(&syntax.stderr)
    );

    let help = Command::new("sh")
        .arg("bin/cargo-dist-apt")
        .arg("--help")
        .current_dir(ROOT)
        .output()
        .expect("failed to run sh bin/cargo-dist-apt --help");
    assert!(
        help.status.success(),
        "sh bin/cargo-dist-apt --help failed:\n{}",
        String::from_utf8_lossy(&help.stderr)
    );
    let stdout = String::from_utf8_lossy(&help.stdout);
    assert!(stdout.contains("--gpg-key-id"));
}
