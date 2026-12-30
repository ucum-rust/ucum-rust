//! Policy checks for the Windows Scoop (`scoop`) bucket, scripts, and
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
fn scoop_bucket_scripts_and_makefile_are_configured() {
    let make_scoop = read_text("bin/make-scoop");
    assert!(make_scoop.starts_with("#!/bin/sh\n"));
    assert!(make_scoop.contains(r#"--pattern "ucum-$version-*-windows-msvc.zip.sha256""#));
    assert!(make_scoop.contains("\"bin\": \"ucum.exe\""));
    assert!(make_scoop.contains("\"extract_dir\": \"$x64_name\""));
    assert!(make_scoop.contains("\"extract_dir\": \"$arm64_name\""));

    let test_scoop = read_text("bin/test-scoop");
    assert!(test_scoop.starts_with("#!/bin/sh\n"));
    assert!(test_scoop.contains("UCUM-LICENSE.md"));
    assert!(test_scoop.contains("scoop uninstall ucum"));

    let bucket_manifest = read_text("scoop-bucket/bucket/ucum.json");
    assert!(bucket_manifest.contains("\"bin\": \"ucum.exe\""));
    assert!(bucket_manifest.contains("x86_64-pc-windows-msvc.zip"));
    assert!(bucket_manifest.contains("aarch64-pc-windows-msvc.zip"));
    assert!(bucket_manifest.contains("https://github.com/ucum-rust/ucum-rust"));

    let bucket_readme = read_text("scoop-bucket/README.md");
    assert!(
        bucket_readme
            .contains("scoop bucket add ucum-rust https://github.com/ucum-rust/scoop-bucket")
    );
    assert!(bucket_readme.contains("scoop install ucum-rust/ucum"));

    let cargo_toml = read_text("Cargo.toml");
    assert!(
        cargo_toml.contains("\"/scoop-bucket/\""),
        "Cargo.toml exclude list must include /scoop-bucket/"
    );

    let makefile = read_text("Makefile");
    assert!(makefile.contains("sh tests/scoop/scripts.sh"));
    assert!(makefile.contains("SCOOP_REPO := git@github.com:ucum-rust/scoop-bucket.git"));
    assert!(makefile.contains("SCOOP_PREFIX := scoop-bucket"));
    assert!(
        makefile
            .contains("scoop:\n\tbin/make-scoop --release --out $(SCOOP_PREFIX)/bucket/ucum.json")
    );
    assert!(makefile.contains("publish-scoop:"));
}

#[test]
fn scoop_workflows_are_pinned_and_wired() {
    let wf = read_text(".github/workflows/scoop.yml");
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
    assert!(wf.contains(r#"bin/make-scoop --release "$TAG""#));
    assert!(wf.contains(r#"--pattern "ucum-$version-aarch64-pc-windows-msvc.zip""#));
    assert!(wf.contains(r#"bin/test-scoop local "$TAG""#));
    assert!(wf.contains(r#"bin/test-scoop bucket "$TAG""#));
    assert!(wf.contains(r#"bin/test-scoop arm64 "$TAG""#));

    let release = read_text(".github/workflows/release.yml");
    let scoop_manifest_step = release
        .find("bin/make-scoop target/dist --out target/dist/ucum.json")
        .expect("release.yml must write target/dist/ucum.json");
    let attest_step = release
        .find("actions/attest-build-provenance@")
        .expect("release.yml must run actions/attest-build-provenance");
    assert!(scoop_manifest_step < attest_step);
    assert!(release.contains("uses: ./.github/workflows/scoop.yml"));

    let ci = read_text(".github/workflows/ci.yml");
    assert!(ci.contains("sh tests/scoop/scripts.sh"));
    assert!(ci.contains("bin/make-scoop"));
}

#[cfg(unix)]
#[test]
fn scoop_scripts_pass_shell_syntax_and_help() {
    use std::process::Command;

    for script in ["bin/make-scoop", "bin/test-scoop"] {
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

    let help = Command::new("sh")
        .arg("bin/make-scoop")
        .arg("--help")
        .current_dir(ROOT)
        .output()
        .expect("failed to run sh bin/make-scoop --help");
    assert!(
        help.status.success(),
        "sh bin/make-scoop --help failed:\n{}",
        String::from_utf8_lossy(&help.stderr)
    );
}
