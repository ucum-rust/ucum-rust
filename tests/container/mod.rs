//! Cross-platform policy checks for containerization with rootless Podman
//! (spec/containerization-with-podman/index.md).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn read(rel: &str) -> String {
    let path = Path::new(ROOT).join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn parse_pins(text: &str) -> BTreeMap<String, String> {
    let mut pins: BTreeMap<String, String> = BTreeMap::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, raw_val)) = trimmed.split_once('=') else {
            continue;
        };
        let mut val = raw_val.trim().trim_matches('"').to_string();
        for (pk, pv) in &pins {
            val = val.replace(&format!("${{{pk}}}"), pv.as_str());
        }
        pins.insert(key.trim().to_string(), val);
    }
    pins
}

fn is_sha256_digest(s: &str) -> bool {
    let Some(hex) = s.strip_prefix("sha256:") else {
        return false;
    };
    hex.len() == 64
        && hex
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

fn is_commit_sha(s: &str) -> bool {
    s.len() == 40
        && s.chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

#[test]
fn containerfile_and_pins_follow_podman_spec() {
    let pins = parse_pins(&read("container/pins.env"));
    let cf = read("Containerfile");

    assert!(
        !cf.lines().any(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with('#') && trimmed.contains("syntax=")
        }),
        "Containerfile must not declare a # syntax= frontend directive"
    );

    for forbidden in [
        "docker.io",
        "gcr.io",
        "pkg.dev",
        "googleapis.com",
        "googleusercontent.com",
        "mirror.gcr.io",
    ] {
        assert!(
            !cf.contains(forbidden),
            "Containerfile contains forbidden provider reference: {forbidden}"
        );
    }

    let from_lines: Vec<&str> = cf
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("FROM ") || l.starts_with("from "))
        .collect();
    assert!(!from_lines.is_empty(), "Containerfile has no FROM lines");

    let builder_image = pins
        .get("BUILDER_IMAGE")
        .expect("container/pins.env missing BUILDER_IMAGE");
    for line in &from_lines {
        let mut parts = line.split_whitespace().skip(1);
        let first = parts.next().expect("FROM missing image");
        let image = if first.starts_with("--platform=") {
            parts.next().expect("FROM --platform= missing image")
        } else {
            first
        };
        if image == "scratch" || image == "builder" {
            continue;
        }
        let (repo_tag, digest) = image
            .split_once('@')
            .unwrap_or_else(|| panic!("FROM image must be pinned by @sha256: {line}"));
        assert!(
            repo_tag.contains('/') && repo_tag.contains(':'),
            "FROM image must be fully qualified and versioned: {line}"
        );
        assert!(
            is_sha256_digest(digest),
            "FROM image digest must be sha256:<64 lowercase hex>: {line}"
        );
        assert_eq!(
            image, builder_image,
            "FROM image does not match container/pins.env BUILDER_IMAGE"
        );
    }

    assert!(
        from_lines
            .last()
            .is_some_and(|l| l.eq_ignore_ascii_case("FROM scratch")),
        "final Containerfile stage must be FROM scratch"
    );

    let uid = pins.get("RUNTIME_UID").expect("missing RUNTIME_UID");
    let gid = pins.get("RUNTIME_GID").expect("missing RUNTIME_GID");
    assert!(
        cf.contains(&format!("USER {uid}:{gid}")),
        "Containerfile must set explicit numeric non-root USER {uid}:{gid}"
    );
    assert!(
        cf.contains("ENTRYPOINT [\"/usr/bin/ucum\"]"),
        "Containerfile must use exec-form ENTRYPOINT [\"/usr/bin/ucum\"]"
    );
    assert!(
        cf.contains("readelf") && cf.contains("INTERP") && cf.contains("NEEDED"),
        "Containerfile must verify static linkage with readelf (INTERP and NEEDED)"
    );
    for required_file in [
        "UCUM-LICENSE.md",
        "THIRD-PARTY-NOTICES.md",
        "LICENSES",
        "sbom.cdx.json",
    ] {
        assert!(
            cf.contains(required_file),
            "Containerfile must install {required_file} (spec/07 rule 2)"
        );
    }

    let toolchain = read("rust-toolchain.toml");
    let channel = toolchain
        .lines()
        .find_map(|l| l.trim().strip_prefix("channel = "))
        .map(|v| v.trim().trim_matches('"'))
        .expect("rust-toolchain.toml missing channel");
    let rust_pin = pins.get("RUST_VERSION").expect("missing RUST_VERSION");
    assert_eq!(
        rust_pin, channel,
        "RUST_VERSION must match rust-toolchain.toml"
    );
    assert!(
        cf.contains(&format!("RUST_VERSION={channel}")),
        "Containerfile RUST_VERSION must match rust-toolchain.toml"
    );
}

#[test]
fn container_configs_and_workflow_are_independent() {
    let containerignore = read(".containerignore");
    for req in [".git", "target", "**/.env*", "**/*.key", "**/*.pem"] {
        assert!(
            containerignore.lines().any(|l| l.trim() == req),
            ".containerignore missing exclusion: {req}"
        );
    }

    let registries = read("container/registries.conf");
    assert!(
        registries.contains("unqualified-search-registries = []"),
        "registries.conf must disable unqualified search registries"
    );
    for prefix in ["docker.io", "gcr.io", "pkg.dev"] {
        assert!(
            registries.contains(&format!("prefix = \"{prefix}\"")),
            "registries.conf must block {prefix}"
        );
    }
    assert!(
        registries.contains("blocked = true"),
        "registries.conf must set blocked = true"
    );

    let zot_cfg = read("container/zot-config.json");
    assert!(
        zot_cfg.contains("\"127.0.0.1\""),
        "container/zot-config.json must bind to loopback 127.0.0.1"
    );

    let workflow = read(".github/workflows/container.yml");
    let mut uses_count = 0usize;
    for line in workflow.lines() {
        let trimmed = line.trim();
        let Some(after) = trimmed
            .strip_prefix("- uses:")
            .or_else(|| trimmed.strip_prefix("uses:"))
        else {
            continue;
        };
        let target = after.split('#').next().unwrap_or("").trim();
        assert!(
            !target.starts_with("docker/") && !target.starts_with("google-github-actions/"),
            "workflow must not use Docker or Google actions: {target}"
        );
        let (_, sha) = target
            .split_once('@')
            .unwrap_or_else(|| panic!("workflow action must be pinned by commit SHA: {target}"));
        assert!(
            is_commit_sha(sha),
            "workflow action must use a 40-hex commit SHA: {target}"
        );
        uses_count += 1;
    }
    assert!(uses_count > 0, "expected pinned actions in container.yml");
}

#[test]
fn container_docs_state_only_what_is_true() {
    let docs = read("docs/container.md");
    assert!(
        !docs.split("sha256:").skip(1).any(|rest| {
            rest.len() >= 64 && rest.bytes().take(64).all(|b| b.is_ascii_hexdigit())
        }),
        "docs/container.md must refer to container/pins.env, not copy a digest that goes stale"
    );
    assert!(
        !docs.contains("--include-builder") && docs.contains("builder image is not scanned"),
        "docs/container.md must say the builder image is not scanned"
    );
    assert!(
        docs.contains("gh attestation verify FILE --repo ucum-rust/ucum-rust"),
        "docs/container.md must document the supported check for released files"
    );

    let pins = parse_pins(&read("container/pins.env"));
    let musl = pins.get("MUSL_VERSION").expect("missing MUSL_VERSION");
    assert_eq!(
        musl.split('.')
            .filter(|part| part.parse::<u32>().is_ok())
            .count(),
        3,
        "MUSL_VERSION must be an exact release"
    );
    let cf = read("Containerfile");
    assert!(
        cf.contains(&format!("MUSL_VERSION={musl}")) && cf.contains("version.lo"),
        "Containerfile must check MUSL_VERSION against the linked libc.a"
    );
    assert!(
        docs.contains(&format!("musl {musl}")),
        "docs/container.md must name the musl release"
    );
}
