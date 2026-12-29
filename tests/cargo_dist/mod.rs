//! Policy checks for the `cargo-dist` configuration, scripts, and workflows.

use std::fs;
use std::path::Path;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const DIST_VERSION: &str = "0.33.1";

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
fn dist_workspace_and_cargo_toml_are_configured() {
    let dist_cfg = read_text("dist-workspace.toml");
    assert!(dist_cfg.contains(&format!("cargo-dist-version = \"{DIST_VERSION}\"")));
    assert!(dist_cfg.contains("allow-dirty = [\"ci\"]"));
    assert!(dist_cfg.contains("installers = [\"shell\", \"powershell\"]"));
    assert!(dist_cfg.contains("UCUM-LICENSE.md"));
    assert!(dist_cfg.contains("THIRD-PARTY-NOTICES.md"));
    assert!(dist_cfg.contains("LICENSES"));
    for triple in [
        "aarch64-apple-darwin",
        "x86_64-apple-darwin",
        "aarch64-unknown-linux-gnu",
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-musl",
        "x86_64-unknown-linux-musl",
        "aarch64-pc-windows-msvc",
        "x86_64-pc-windows-msvc",
    ] {
        assert!(
            dist_cfg.contains(triple),
            "dist-workspace.toml missing target {triple}"
        );
    }

    let cargo_toml = read_text("Cargo.toml");
    assert!(
        cargo_toml.contains("\"/dist-workspace.toml\""),
        "Cargo.toml exclude list must include /dist-workspace.toml"
    );
    assert!(
        cargo_toml.contains("[profile.dist]"),
        "Cargo.toml must define [profile.dist]"
    );
    assert!(
        cargo_toml.contains("inherits = \"release\""),
        "[profile.dist] must inherit release"
    );
}

#[test]
fn cargo_dist_scripts_and_workflows_are_pinned() {
    let installer = read_text("bin/install-cargo-dist");
    assert!(installer.contains(&format!("CARGO_DIST_VERSION={DIST_VERSION}")));
    let pin = installer
        .lines()
        .find_map(|l| l.strip_prefix("CARGO_DIST_LINUX_X86_64_SHA256="))
        .expect("bin/install-cargo-dist missing CARGO_DIST_LINUX_X86_64_SHA256");
    assert!(
        is_lower_hex_len(pin, 64),
        "CARGO_DIST_LINUX_X86_64_SHA256 must be 64 lowercase hex chars: {pin}"
    );

    let release = read_text(".github/workflows/release.yml");
    let build_step = release
        .find("bin/make-cargo-dist target/dist target/dist")
        .expect("release.yml must run bin/make-cargo-dist target/dist target/dist");
    let install_step = release
        .find("bin/install-cargo-dist")
        .expect("release.yml must run bin/install-cargo-dist");
    let attest_step = release
        .find("actions/attest-build-provenance@")
        .expect("release.yml must run actions/attest-build-provenance");
    assert!(install_step < build_step && build_step < attest_step);

    let wf = read_text(".github/workflows/cargo-dist.yml");
    let mut uses_count = 0usize;
    for line in wf.lines() {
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

#[test]
fn winget_uses_the_versioned_windows_archives() {
    // The cargo-dist ZIPs are flat. WinGet requires the original nested paths.
    let workflow = read_text(".github/workflows/winget.yml");
    let generator = read_text("bin/make-winget");
    assert!(generator.contains(r#"--pattern "ucum-$version-*-windows-msvc.zip.sha256""#));
    assert_eq!(
        workflow
            .matches(r#"bin/make-winget --release "$TAG""#)
            .count(),
        2
    );
    assert!(workflow.contains(r#"--pattern "ucum-$version-aarch64-pc-windows-msvc.zip""#));
    assert!(!workflow.contains("target/release/ucum-*.zip"));
}
