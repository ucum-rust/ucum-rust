//! Integrity and policy checks for the signed Debian/Ubuntu APT repository
//! served at `https://ucum-rust.github.io/apt`.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const EXPECTED_FPR: &str = "82BF111F447042D14B08AF68D2724C1A0E3153FD";
const APT_DIR: &str = "ucum-rust.github.io/static/apt";

const SHA256_K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];

    let bit_len = u64::try_from(data.len())
        .expect("input length fits in u64")
        .checked_mul(8)
        .expect("bit length fits in u64");

    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for block in padded.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (slot, chunk) in w.iter_mut().take(16).zip(block.as_chunks::<4>().0) {
            *slot = u32::from_be_bytes(*chunk);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];

        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = String::with_capacity(64);
    for word in h {
        for byte in word.to_be_bytes() {
            write!(&mut out, "{byte:02x}").expect("write to String cannot fail");
        }
    }
    out
}

fn read_text(rel: &str) -> String {
    let path = Path::new(ROOT).join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn read_bytes(rel: &str) -> Vec<u8> {
    let path = Path::new(ROOT).join(rel);
    fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn is_lower_hex_len(s: &str, len: usize) -> bool {
    s.len() == len
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[test]
fn sha256_matches_known_vectors() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn apt_metadata_is_complete_consistent_and_free_of_debs() {
    let apt_path = Path::new(ROOT).join(APT_DIR);
    let required = [
        "InRelease",
        "Release",
        "Release.gpg",
        "Packages",
        "Packages.gz",
        "ucum-rust.gpg",
    ];

    for name in required {
        let meta =
            fs::metadata(apt_path.join(name)).unwrap_or_else(|e| panic!("{APT_DIR}/{name}: {e}"));
        assert!(meta.len() > 0, "{APT_DIR}/{name} must not be empty");
    }

    for entry in fs::read_dir(&apt_path).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        assert!(
            !name.ends_with(".deb"),
            "binary package {name} must not be committed in {APT_DIR}"
        );
    }

    let release = read_text(&format!("{APT_DIR}/Release"));
    assert!(release.lines().any(|l| l == "Origin: ucum-rust"));
    assert!(release.lines().any(|l| l == "Label: ucum-rust"));
    assert!(release.lines().any(|l| l == "Architectures: amd64 arm64"));
    assert!(
        !release
            .lines()
            .any(|l| l.starts_with("Suite:") || l.starts_with("Codename:")),
        "flat apt repository Release must not set Suite: or Codename:"
    );

    // Check SHA256 table in Release against the actual Packages and Packages.gz files.
    let mut in_sha = false;
    let mut seen_entries = BTreeSet::new();
    for line in release.lines() {
        if line == "SHA256:" {
            in_sha = true;
            continue;
        }
        if !line.starts_with(' ') {
            in_sha = false;
            continue;
        }
        if in_sha {
            let parts: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(parts.len(), 3, "malformed SHA256 line: {line}");
            let (expected_sha, expected_size, file) = (parts[0], parts[1], parts[2]);
            let bytes = read_bytes(&format!("{APT_DIR}/{file}"));
            assert_eq!(
                sha256_hex(&bytes),
                expected_sha,
                "SHA256 mismatch for {file}"
            );
            assert_eq!(
                bytes.len().to_string(),
                expected_size,
                "byte size mismatch for {file}"
            );
            seen_entries.insert(file.to_string());
        }
    }
    assert!(seen_entries.contains("Packages"));
    assert!(seen_entries.contains("Packages.gz"));

    // Verify InRelease uses SHA512 and wraps Release verbatim.
    let in_release = read_text(&format!("{APT_DIR}/InRelease"));
    let mut lines = in_release.lines();
    assert_eq!(lines.next(), Some("-----BEGIN PGP SIGNED MESSAGE-----"));
    let mut saw_sha512 = false;
    for line in lines.by_ref() {
        if line.is_empty() {
            break;
        }
        if line == "Hash: SHA512" {
            saw_sha512 = true;
        }
    }
    assert!(saw_sha512, "InRelease must declare Hash: SHA512");
    let mut body = String::new();
    for line in lines {
        if line == "-----BEGIN PGP SIGNATURE-----" {
            break;
        }
        let unescaped = line.strip_prefix("- ").unwrap_or(line);
        body.push_str(unescaped);
        body.push('\n');
    }
    assert_eq!(body, release, "InRelease body must match Release verbatim");

    let release_gpg = read_text(&format!("{APT_DIR}/Release.gpg"));
    assert!(release_gpg.contains("-----BEGIN PGP SIGNATURE-----"));
    assert!(release_gpg.contains("-----END PGP SIGNATURE-----"));

    // Parse Packages stanzas and verify amd64 + arm64 entries share one version.
    let packages = read_text(&format!("{APT_DIR}/Packages"));
    let mut arches = BTreeSet::new();
    let mut common_version: Option<String> = None;
    for stanza in packages.split("\n\n") {
        if stanza.trim().is_empty() {
            continue;
        }
        let mut pkg = None;
        let mut version = None;
        let mut arch = None;
        let mut filename = None;
        let mut size = None;
        let mut sha = None;
        for line in stanza.lines() {
            if let Some(v) = line.strip_prefix("Package: ") {
                pkg = Some(v);
            } else if let Some(v) = line.strip_prefix("Version: ") {
                version = Some(v);
            } else if let Some(v) = line.strip_prefix("Architecture: ") {
                arch = Some(v);
            } else if let Some(v) = line.strip_prefix("Filename: ") {
                filename = Some(v);
            } else if let Some(v) = line.strip_prefix("Size: ") {
                size = Some(v);
            } else if let Some(v) = line.strip_prefix("SHA256: ") {
                sha = Some(v);
            }
        }
        assert_eq!(pkg, Some("ucum"));
        let arch = arch.expect("Packages stanza missing Architecture");
        assert!(arch == "amd64" || arch == "arm64");
        assert!(arches.insert(arch.to_string()), "duplicate arch {arch}");

        let ver = version.expect("Packages stanza missing Version");
        assert!(
            ver.contains('-'),
            "Debian version must include revision: {ver}"
        );
        match &common_version {
            None => common_version = Some(ver.to_string()),
            Some(existing) => assert_eq!(existing, ver, "mismatched versions"),
        }

        let file = filename.expect("Packages stanza missing Filename");
        assert!(
            !file.contains('/') && !file.contains(".."),
            "unsafe Filename: {file}"
        );
        assert_eq!(file, format!("ucum_{ver}_{arch}.deb"));

        let parsed_size: u64 = size
            .expect("Packages stanza missing Size")
            .parse()
            .expect("Size must be an integer");
        assert!(parsed_size > 0);

        let digest = sha.expect("Packages stanza missing SHA256");
        assert!(is_lower_hex_len(digest, 64), "invalid SHA256: {digest}");
    }
    assert!(arches.contains("amd64"));
    assert!(arches.contains("arm64"));
}

#[test]
fn apt_scripts_workflows_and_key_policy() {
    for rel in [
        "Makefile",
        "bin/make-apt-repo",
        "ucum-rust.github.io/scripts/stage-apt.sh",
    ] {
        let text = read_text(rel);
        assert!(
            text.contains(EXPECTED_FPR),
            "{rel} must reference signing key {EXPECTED_FPR}"
        );
    }

    let gitignore = read_text("ucum-rust.github.io/.gitignore");
    assert!(
        gitignore.lines().any(|l| l.trim() == "/static/apt/*.deb"),
        "ucum-rust.github.io/.gitignore must ignore /static/apt/*.deb"
    );

    let deploy = read_text("ucum-rust.github.io/.github/workflows/deploy.yml");
    assert!(
        deploy.contains("sh scripts/stage-apt.sh build/apt"),
        "deploy.yml must stage and verify build/apt"
    );

    let apt_wf = read_text(".github/workflows/apt.yml");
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
    }
}

#[cfg(unix)]
#[test]
fn stage_apt_verifies_signatures_locally() {
    use std::process::Command;

    let output = Command::new("sh")
        .arg("ucum-rust.github.io/scripts/stage-apt.sh")
        .arg("--verify-only")
        .arg(APT_DIR)
        .current_dir(ROOT)
        .output()
        .expect("failed to run scripts/stage-apt.sh");
    assert!(
        output.status.success(),
        "stage-apt.sh --verify-only failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
