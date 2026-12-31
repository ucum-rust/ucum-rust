# Containerization with Podman

The `ucum` command-line tool builds into a minimal, `FROM scratch` Open
Container Initiative (OCI) image containing only the statically linked musl
binary, non-root user records (`65532:65532`), license texts, third-party
notices, and a CycloneDX 1.5 SBOM. Every build, verification, scan, and
publishing command uses rootless Podman and runs identically locally and in CI
without Docker or Google accounts, software, registries, or hosted services.

Normative requirements live in
[`spec/containerization-with-podman/index.md`](../spec/containerization-with-podman/index.md).

## Quick start

```sh
make container                      # build host-arch OCI archive, SBOM, and provenance
make test-container                 # static policy checks + build + restricted smoke tests + scan
make test-container-independence    # full 4-step Docker/Google-free & offline independence suite
make publish-container CONTAINER_REGISTRY=registry.example.org/ucum
make update-container-pins          # check upstream SHA-256 digest pins for drift
```

Run the image with strict default privileges:

```sh
podman run --rm \
  --read-only \
  --cap-drop=ALL \
  --security-opt=no-new-privileges \
  --network=none \
  --pids-limit=32 \
  --memory=64m \
  --cpus=1 \
  --user=65532:65532 \
  localhost/ucum:0.4.6-linux-amd64 \
  convert 98.6 '[degF]' Cel
```

The binary has no shell, package manager, compiler, CA certificates, or time
zone data because `ucum` performs no network or timezone operations. Use
`--tmpfs /tmp` only if an embedding wrapper writes scratch files. No extra
Linux capabilities, writable paths, or listening ports are required.

## Supply-chain dependency inventory

All pinned digests and versions live in
[`container/pins.env`](../container/pins.env) and
[`Containerfile`](../Containerfile). Check for updates with
`bin/update-container-pins --check` (or `--apply`). The check returns 0 for
current pins and 3 for validated changes. Other nonzero statuses indicate a
failed check. All responses and digests are checked before either file is
updated.

The C library linked into the image's binary is musl 1.2.5, taken from the
self-contained `libc.a` of the pinned `rust-std` musl components and recorded
as `MUSL_VERSION` in `container/pins.env` and the SBOM. The build stops if
`libc.a` reports another release. Rust applies security patches to musl that
do not change its version number (see `src/ci/docker/scripts/musl*.sh` at the
matching `rust-lang/rust` tag), so compare advisories against those patches.

| Component | Pinned source | Role | How to replace |
| --- | --- | --- | --- |
| Builder base image | `registry.fedoraproject.org/fedora:45`, pinned by the digest `BUILDER_IMAGE_DIGEST` in `container/pins.env` | Multi-arch build stage (`linux/amd64`, `linux/arm64`) | Point `BUILDER_IMAGE*` to a self-hosted mirror or a signed `mmdebstrap` Debian rootfs (see below) |
| Builder RPMs | `gcc`, `binutils` from Fedora signed repos | Host proc-macro linking (`clap_derive`) and `readelf` static-linkage verification | Cached in `target/container-cache/rpms/` via `bin/make-container --prepare-cache`; replaceable with any Fedora mirror |
| Rust toolchain (`1.101.0`) | `https://static.rust-lang.org/dist/*.tar.xz` (8 SHA-256 pins in `container/pins.env`) | Compiling static `*-unknown-linux-musl` binaries | Cached in `target/container-cache/rust/` or replaced by distro `rustc`/`cargo` packages |
| Cargo dependencies | `Cargo.lock` (`crates.io`) | `clap` and transitive crates for `ucum-cli` (`ucum-core` has zero runtime dependencies) | Vendored via `cargo vendor --locked --versioned-dirs` into `target/container-cache/vendor/` |
| Vulnerability scanner | `trivy` (`bin/install-trivy`, SHA-256 pinned in `container/pins.env`) | Image, SBOM, and `Cargo.lock` scanning | Replace with `cargo-audit` / RustSec or Grype |
| Vulnerability DB | `ghcr.io/aquasecurity/trivy-db:2`, fallback `public.ecr.aws/aquasecurity/trivy-db:2` | Advisory database for Trivy | **Flagged upstream default:** Trivy defaults to Google's `mirror.gcr.io`; `bin/scan-container` always passes `--db-repository` to bypass it. Mirror the OCI DB to a self-hosted `zot` registry for full independence |
| Signing & verification | `ssh-keygen -Y` (Ed25519) | Independent digest, provenance, and checksum signing (`ucum-container@ucum-rust.github.io` namespace) | Replace with any independently keyed OpenSSH/minisign/sigstore verifier |
| Local / primary OCI registry | `ghcr.io/project-zot/zot:v2.1.24`, pinned by `ZOT_IMAGE_DIGEST` in `container/pins.env` | Replaceable self-hosted OCI Distribution Spec v1.1 registry | Substitute any OCI-compliant registry (Harbor, Distribution, Forgejo, GitLab) via `--registry` |
| CI orchestration | POSIX `sh` scripts in `bin/` | Build, verify, scan, publish, independence tests | Runs unchanged on GitHub Actions, GitLab CI, Codefloe/Forgejo, Woodpecker, or local runners |

### Minimal shared-base alternative

`ucum` itself runs `FROM scratch` because its musl binary is completely static.
If a downstream deployment requires a shared minimal base image (for example,
with `ca-certificates`, `tzdata`, or a package-managed runtime), build one from
Debian's signed packages with `mmdebstrap`, commit the package list and rebuild
recipe under version control, and assign a named maintainer to rebuild on
security advisories:

```sh
mmdebstrap --variant=apt \
  --include=ca-certificates,tzdata \
  stable debian-minimal.tar.zst \
  https://deb.debian.org/debian
podman import debian-minimal.tar.zst localhost/base/debian-minimal:latest
```

## Build, cache, and offline mode

`bin/make-container` isolates builds from Docker Hub and Google registries
(`CONTAINERS_REGISTRIES_CONF=container/registries.conf`) and from ambient
registry credentials (empty temporary `REGISTRY_AUTH_FILE`).

- **Build online (no credentials required):**
  `bin/make-container amd64` (or `arm64`, or `--all` for both plus a multi-arch
  manifest list).
- **Prepare an offline cache:**
  `bin/make-container --prepare-cache --cache-only amd64 arm64` populates
  `target/container-cache/` with SHA-256-verified Rust tarballs, vendored Cargo
  crates, downloaded RPMs, and the host-arch pinned builder base image archive
  (`target/container-cache/base/`). Re-runs skip unchanged vendored crates and
  RPMs using `.stamp` files to avoid contention on shared Cargo caches. On
  Podman-only hosts and clean CI runners without a matching host Rust toolchain,
  `cargo vendor` runs automatically inside the pinned builder container using
  the verified Rust tarballs. `bin/make-container-sbom` likewise resolves the
  compiled crate graph directly from `Cargo.lock` when host `cargo` or its
  registry cache is unavailable.
- **Rebuild strictly offline:**
  `bin/make-container --offline amd64 arm64` passes
  `--no-cache --network=none --layers=false --rm --force-rm --build-context cache=target/container-cache`
  and restores the host-arch builder base image from
  `target/container-cache/base/` if another session replaced the shared digest
  in local storage. Using `--layers=false` leaves zero dangling `<none>`
  intermediate layer images on shared Podman hosts.
  Inside `Containerfile`, `COPY --from=cache / /cache/` avoids SELinux bind-mount
  denials on Fedora and Podman Machine hosts.
- **Multi-session isolation:**
  Pass `--tag-prefix PREFIX` (or `CONTAINER_TAG_PREFIX`) to isolate build tags.
  `bin/test-container --independence` and `bin/publish-container --local-zot-test`
  automatically scope temporary tags, manifests, staging directories, and
  loopback ports by PID and clean up only their own resources on exit. In CI
  (`CI=true`), `--independence` uses the canonical `localhost/ucum` prefix.
- **Reproducible timestamps:**
  Set `SOURCE_DATE_EPOCH` (non-negative Unix seconds) to pin both the
  `podman build --timestamp` layer timestamp and the OCI/provenance timestamps
  deterministically.

Secrets, `.env*`, `*.key`, `*.pem`, `*.sig`, `.git`, and `target` are excluded
from the build context by [`.containerignore`](../.containerignore). Pass release
signing keys only at signing time via `--sign-key` or `CONTAINER_SIGNING_KEY`,
never in build args or image layers.

## Vulnerability scanning and exceptions

`bin/scan-container` scans:

1. `Cargo.lock` (all locked Rust dependencies),
2. Each portable `.oci.tar` archive (image config, secrets, OS layer), and
3. Each extracted `.sbom.cdx.json` CycloneDX 1.5 SBOM.

**Not every SBOM component is checked for vulnerabilities.** Trivy reports the
Cargo packages only. It ignores the `pkg:generic` components: `musl`, `rustc`
and `ucum-essence.xml`. The scanner lists them as
`not covered by vulnerability scanning`, and a passing scan says nothing about
them. Check musl and Rust advisories by hand.

**The builder image is not scanned.** Trivy does not support Fedora, so it
finds no packages in the pinned `fedora:45` image. Nothing from that image is
copied into the runtime image except the files the build produces, but its
compiler tools and linker are trusted as pinned.

Because a stripped `FROM scratch` Rust binary exposes zero OS packages to
image scanners, `bin/scan-container` enforces **coverage gates**: it parses
Trivy's JSON output and fails if fewer than 10 Cargo packages or `clap` are
missing from either the `Cargo.lock` or SBOM scan, and verifies `os_pkgs == 0`
on the `FROM scratch` runtime image. Use `--lock-only` when scanning
`Cargo.lock` without an OCI archive.

A passing line reports how many medium, low, unknown-severity and excepted
findings were seen, since none of those block. With `--offline`, the scanner
warns when its database is more than 7 days old or its age cannot be read.

Known exploited vulnerabilities (KEV) and **fixable** `HIGH` or `CRITICAL`
findings always block unconditionally — they cannot be waived. Only *unfixed*
`HIGH` or `CRITICAL` findings may be temporarily excepted in
[`container/vulnerability-exceptions.json`](../container/vulnerability-exceptions.json)
with required non-empty fields: `id`, `package`, `reason`, `owner`,
`mitigation`, and ISO `expires` (`YYYY-MM-DD`). Expired or incomplete entries
fail the scan automatically.

## Signing, verification, and air-gapped transfer

### Checking released files

The supported check for a file downloaded from a GitHub release is its build
attestation:

```sh
gh attestation verify FILE --repo ucum-rust/ucum-rust
```

It needs the GitHub CLI and network access, and depends on GitHub. Releases are
not currently signed with an independent key: they carry no `.sig` files and no
public key is published. Passing `--require-signature` or `--trusted-signers`
to `bin/verify-container` for a released bundle therefore fails. Without them
it checks digests and provenance for consistency, which does not establish who
built the files.

### Builds with a signing key

Each build writes portable release artifacts under `target/container/`:

- `ucum-<version>-linux-<arch>.oci.tar` (OCI archive)
- `ucum-<version>-linux-<arch>.sbom.cdx.json` (CycloneDX 1.5 SBOM)
- `ucum-<version>-linux-<arch>.provenance.intoto.json` (in-toto Statement v1 /
  SLSA v1.0 provenance binding the OCI manifest digest, archive SHA-256, SBOM
  SHA-256, builder image digest, Rust component digests, `Cargo.lock`, and
  `ucum-essence.xml`)
- `ucum-<version>-linux-<arch>.sha256`
- Optional `.sig` detached Ed25519 signatures on provenance and checksums

To sign with an independently controlled Ed25519 key:

```sh
bin/make-container --sign-key /path/to/release_ed25519 --signer-id release@ucum-rust.github.io
```

For a build signed this way, on another host (no registry required), keep the
trusted public key file separate from the artifact directory and verify before
loading:

```sh
bin/verify-container \
  --trusted-signers /etc/ucum/allowed_signers \
  --signer-id release@ucum-rust.github.io \
  --require-signature \
  --load-and-test \
  /path/to/release/ucum-0.4.6-linux-amd64.oci.tar
```

`bin/verify-container` refuses a `--trusted-signers` file placed inside the
artifact directory, rejects any Docker/Google URI in `resolvedDependencies`,
requires signatures whenever a signers file is named (by option or
`CONTAINER_ALLOWED_SIGNERS`), verifies the OCI archive's **full Merkle tree** (manifest, config blob, and
every layer blob SHA-256) against the signed provenance subject **before**
calling `podman load`, and runs restricted runtime smoke tests.

Cross-platform static policy checks also run as part of `cargo test` in
`tests/container/mod.rs`.

## Self-hosted OCI registry (`zot`)

`container/zot-config.json` configures a minimal `project-zot` registry bound
strictly to loopback `127.0.0.1:5000`. Test end-to-end publishing and digest
round-tripping locally:

```sh
bin/publish-container --local-zot-test
```

The local test compares the served manifest with the verified archive.
For a multi-architecture index it checks the complete set of member
digests and fetches every member by digest. Signature verification is
reported separately for each input. To require it, pass a trusted signers
file and `--require-signature` to the script.

Publish signed, verified artifacts to any OCI registry:

```sh
bin/publish-container \
  --registry registry.example.org/ucum \
  --trusted-signers /etc/ucum/allowed_signers \
  --require-signature
```

## Independence test and CI

`bin/test-container --independence [amd64|arm64]...` executes all four checks
from the spec:

1. Builds and tests with Docker/Google blocked and empty registry credentials.
2. Caches pinned inputs and rebuilds with `--no-cache --network=none`.
3. Signs with an ephemeral Ed25519 key, rejects a wrong public key and tampered
   provenance, deletes local image tags, verifies and loads strictly from the
   portable OCI archive, runs restricted smoke tests, and scans offline.
4. Writes `target/container/independence-report.json` and
   `target/container/independence-report.md` summarizing passed checks, skipped
   checks, and remaining provider dependencies.

`.github/workflows/container.yml` runs this suite natively on both `amd64` and
`arm64` Linux runners with Docker/Google hosts blocked in `/etc/hosts` and the
Docker daemon masked, tests publishing to disposable `zot`, and runs a weekly
rescan and digest-drift check. Drift leaves the run green and raises a
warning annotation. Only a successful asset listing with no OCI
archives selects a lockfile-only rescan. Listing and download failures fail
the job. The live registry probe requires an explicit block for each host.
A remote Podman VM reports a skip because it controls its own policy.

For tagged releases, `.github/workflows/release.yml` verifies the staged
amd64 and arm64 OCI bundles and scans the lockfile, both archives and their
SBOMs with a freshly downloaded Trivy database. A failed check blocks
artifact upload. If configured, the signing key signs the provenance and
checksum files after the scans. The release job checks the downloaded files
against both checksum manifests before attestation and publication.
