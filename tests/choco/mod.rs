//! Policy checks for the Windows Chocolatey (`choco`) packaging scripts and
//! workflows.

use std::fs;
use std::path::Path;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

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
fn choco_scripts_and_makefile_are_configured() {
    let make_choco = read_text("bin/make-choco");
    assert!(make_choco.starts_with("#!/bin/sh\n"));
    // Chocolatey packages the versioned Windows ZIP archives with full notices.
    assert!(make_choco.contains(r#"--pattern "ucum-$version-*-windows-msvc.zip.sha256""#));
    assert!(make_choco.contains("Install-ChocolateyZipPackage"));
    assert!(make_choco.contains("checksumType64 = 'sha256'"));
    assert!(make_choco.contains("<file src=\"tools/**\" target=\"tools\" />"));

    let test_choco = read_text("bin/test-choco");
    assert!(test_choco.starts_with("#!/bin/sh\n"));
    assert!(test_choco.contains("UCUM-LICENSE.md"));
    assert!(test_choco.contains("choco uninstall ucum"));

    let publish_choco = read_text("bin/publish-choco");
    assert!(publish_choco.starts_with("#!/bin/sh\n"));
    assert!(publish_choco.contains("https://push.chocolatey.org/"));
    assert!(publish_choco.contains("CHOCOLATEY_API_KEY"));

    let makefile = read_text("Makefile");
    assert!(makefile.contains("sh tests/choco/scripts.sh"));
    assert!(makefile.contains("choco:\n\tbin/make-choco --release"));
    assert!(makefile.contains("publish-choco:\n\tbin/publish-choco"));
}

#[test]
fn choco_workflows_are_pinned_and_wired() {
    let wf = read_text(".github/workflows/choco.yml");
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
    assert!(wf.contains(r#"bin/make-choco --release --pack "$TAG""#));
    assert!(wf.contains(r#"bin/make-choco --release "$TAG""#));
    assert!(wf.contains(r#"--pattern "ucum-$version-aarch64-pc-windows-msvc.zip""#));
    assert!(wf.contains(r#"bin/publish-choco "$TAG""#));

    let release = read_text(".github/workflows/release.yml");
    assert!(release.contains("uses: ./.github/workflows/choco.yml"));
    assert!(release.contains("CHOCOLATEY_API_KEY: ${{ secrets.CHOCOLATEY_API_KEY }}"));

    let ci = read_text(".github/workflows/ci.yml");
    assert!(ci.contains("sh tests/choco/scripts.sh"));
    assert!(ci.contains("bin/make-choco --pack"));
}

#[cfg(unix)]
#[test]
fn choco_scripts_pass_shell_syntax_and_help() {
    use std::process::Command;

    for script in ["bin/make-choco", "bin/test-choco", "bin/publish-choco"] {
        let syntax = Command::new("sh")
            .arg("-n")
            .arg(script)
            .current_dir(ROOT)
            .output()
            .unwrap_or_else(|e| panic!("failed to run sh -n {script}: {e}"));
        assert!(
            syntax.status.success(),
            "sh -n {script} failed:\n{}",
            String::from_utf8_lossy(&syntax.stderr)
        );
    }

    for script in ["bin/make-choco", "bin/publish-choco"] {
        let help = Command::new("sh")
            .arg(script)
            .arg("--help")
            .current_dir(ROOT)
            .output()
            .unwrap_or_else(|e| panic!("failed to run sh {script} --help: {e}"));
        assert!(
            help.status.success(),
            "sh {script} --help failed:\n{}",
            String::from_utf8_lossy(&help.stderr)
        );
    }
}
