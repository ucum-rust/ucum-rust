# Changelog

All notable changes to this crate are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.0.0/); versioning is
[Semantic Versioning](https://semver.org/), with the usual pre-1.0 caveat
that a minor bump may break the API.

## [Unreleased]

## [0.4.8] — 2027-01-01

### Changed
- The Scoop instructions no longer say "coming soon": the bucket
  `ucum-rust/scoop-bucket` is published.
- `spec/09` rule 1 states that a bare `ucum` prints its help and exits 0, and a
  test checks it.

### Fixed
- On Windows, `ucum --help` and usage errors name the command `ucum`, not
  `ucum.exe`.

## [0.4.7] — 2026-12-31

### Added
- Releases attach `SHA256SUMS`, which lists every release file.
- The release workflow runs each container image on a machine of its own
  architecture before publishing.
- The 12 annotation cases that upstream added to the UCUM functional tests.
- Windows Scoop (`scoop`) package manager bucket, manifest generation,
  verification, and subtree publishing for the `ucum` command (`x64` and
  `Arm64`):
  - Added `scoop-bucket/` (`bucket/ucum.json` and `README.md`, excluded from
    crate packaging in `Cargo.toml`) for `ucum-rust/scoop-bucket`, plus
    `bin/make-scoop` (generates `ucum.json` with verified SHA-256 checksums,
    `extract_dir`, `checkver`, and `autoupdate`) and `bin/test-scoop` (tests
    local manifest, live `ucum-rust/scoop-bucket`, and Arm64 archive installs,
    license files, and uninstall cleanup).
  - Added `.github/workflows/scoop.yml` (SHA-pinned, invoked by
    `.github/workflows/release.yml`, which also attaches `ucum.json` to each
    GitHub release before build provenance attestation; supports manual
    `bucket=true` live verification), `Makefile` targets `scoop` and
    `publish-scoop`, offline shell checks (`tests/scoop/scripts.sh`), and Rust
    policy tests (`tests/scoop/mod.rs`), wired into `.github/workflows/ci.yml`.
  - Documented Scoop installation in the READMEs, homepage, all 78 localized
    READMEs, `spec/09-cli.md`, `llms.txt`, `llms.json`, and agent skills.
- Windows Chocolatey (`choco`) package manager packaging, verification, and
  publishing for the `ucum` command (`x64` and `Arm64`):
  - Added `bin/make-choco` (generates `target/choco/ucum/ucum.nuspec` and
    `tools/chocolateyInstall.ps1` with verified SHA-256 checksums for both
    Windows ZIP archives, plus optional `--pack`), `bin/test-choco` (tests
    local `.nupkg`, live Chocolatey Community Repository catalog, and Arm64
    archive installs, license files, and uninstall cleanup), and
    `bin/publish-choco` (`choco push` with `CHOCOLATEY_API_KEY` and `--check`
    catalog verification).
  - Added `.github/workflows/choco.yml` (SHA-pinned, invoked by
    `.github/workflows/release.yml` to pack, test-install on `windows-latest`,
    verify Arm64 on `windows-11-arm`, and push when `CHOCOLATEY_API_KEY` is
    configured; also supports manual `publish=true` and `catalog=true` runs),
    `Makefile` targets `choco` and `publish-choco`, offline shell checks
    (`tests/choco/scripts.sh`), and Rust policy tests (`tests/choco/mod.rs`),
    wired into `.github/workflows/ci.yml`.
  - Documented `choco install ucum` in the READMEs, homepage, all 78 localized
    READMEs, `spec/09-cli.md`, `llms.txt`, `llms.json`, and agent skills.

### Changed
- The shell and PowerShell installers refuse an archive whose checksum
  differs from the one they were built for.
- `make publish` no longer forces the website push.
- Install instructions no longer call Chocolatey "coming soon"; the Community
  Repository approved `ucum` 0.4.6.
- Documentation and the site state 570 functional validation cases.
- `bin/verify-container` and `bin/publish-container` require signatures when
  trusted signers are named.
- The container scanner reports the number of findings that do not block, names
  the SBOM components it does not cover, and warns about an old offline
  database. Weekly pin drift raises a workflow warning.
- `make check` also runs the local CI self-tests, and `ci-local --fast` and
  `--full` run the suites that read changed scripts, workflows, documents, and website
  files.
- CI installs fixed versions of its tools.
- Updated the pinned Fedora 45 container builder image digest in
  `container/pins.env` and `Containerfile`.

### Fixed
- `ucum --help` no longer prints a Rust example.
- The `ucum` crate no longer contains the repository's `agents/` notes.
- Fake conversions no longer report a value lost to underflow as 0.
- The minimum-supported-Rust check compiles with the toolchain it names, and
  local checks use the toolchain that `rust-toolchain.toml` pins.
- `make test-changed` includes unpushed commits when the tree is also dirty.
- The Scoop tests pass after the manifest holds real checksums.
- `make choco` discards a package packed from older files.
- The cargo-dist workflow no longer fails on a version that is not yet
  released.
- The container SBOM records the exact musl release, and the container
  documents no longer overstate scan coverage or copy digests.
- Translated READMEs and site introductions cover `ucum fake` and the
  `ucum-fake` crate.
- Website: example conversions clear the case-insensitive option, error
  messages match the `ucum` binary's, and only the deploy job can write to
  Pages.
- `make formula` passes `--repo ucum-rust/ucum-rust` to `gh release download`
  so it works in clones with multiple remotes without a default `gh` repo.

### Removed
- `bin/scan-container --include-builder`, which could never succeed. The
  builder image is not scanned.

## [0.4.6] — 2026-12-29

### Added
- The manual WinGet workflow accepts `catalog=true` to check the exact
  published version and a sample conversion on a fresh Windows runner.
- Signed Debian and Ubuntu `apt` repository served at
  `https://ucum-rust.github.io/apt` (`amd64` and `arm64`, OpenPGP signing key
  `82BF111F447042D14B08AF68D2724C1A0E3153FD`), published to `ucum-rust/apt`
  via `bin/cargo-dist-apt`:
  - Vendored `bin/cargo-dist-apt` from
    `publicprojects-io/cargo-dist-apt` verbatim, configured
    `[package.metadata.deb]` (`Package: ucum`, `Depends: libc6`, full UCUM and
    third-party notices) in `ucum-cli/Cargo.toml`, added
    `ucum-cli/THIRD-PARTY-NOTICES.md`, added `linux-gnu` targets to
    `dist-workspace.toml`, and wired `make apt-repo` to `bin/cargo-dist-apt`.
  - Updated `.github/workflows/apt.yml` (builds and signs into a temporary
    bare repository, installs via DEB822 `.sources` on `amd64` and `arm64`
    Ubuntu, plus live `workflow_dispatch`), `tests/apt/mod.rs`, and
    `tests/cargo_dist/mod.rs`.
  - Documented DEB822 `apt` installation (`ucum-cli.asc` +
    `ucum-cli.sources`) in the READMEs, homepage, all 78 localized READMEs,
    `spec/09-cli.md`, `llms.txt`, `llms.json`, and agent skills.
- `cargo-dist` (`0.33.1`) packaging and prebuilt installers
  (`ucum-cli-installer.sh`, `ucum-cli-installer.ps1`, `dist-manifest.json`,
  `sha256.sum`, and eight `ucum-cli-<triple>` archives built from six release
  targets, with static musl binaries also available under Linux GNU names):
  - Added `dist-workspace.toml` (`allow-dirty = ["ci"]`, preserving the
    existing Podman/Debian release workflow) and `[profile.dist]` in
    `Cargo.toml` (also excluded `/dist-workspace.toml` from crate packaging).
  - Added `bin/install-cargo-dist` (SHA-256-pinned `0.33.1` binary),
    `bin/make-cargo-dist` (repackages Unix `.tar.gz` and flat Windows `.zip`
    archives with `UCUM-LICENSE.md` and full license notices),
    `bin/publish-cargo-dist`, and `Makefile` targets `cargo-dist` and
    `publish-cargo-dist`.
  - Wired `bin/make-cargo-dist` into `.github/workflows/release.yml` before
    build provenance attestation, and added `.github/workflows/cargo-dist.yml`
    and `tests/cargo_dist/mod.rs`.
  - Documented the shell and PowerShell installers in the READMEs, homepage,
    all 78 localized READMEs, `spec/09-cli.md`, `llms.txt`, `llms.json`, and
    agent skills.

### Fixed
- Rust and browser conversions preserve cancelling `i32::MIN` scales for
  logarithmic and tiny-angle units without premature exponent overflow.
- CI now runs the offline `cargo-dist` script suite alongside the Debian,
  WinGet, and Homebrew script checks, `make ci-minimum-supported-rust-version`
  invokes Cargo through `rustup run` so non-rustup `PATH` entries do not break
  toolchain selection, and `ucum-fake` tests again exercise the unconvertible
  special-unit fallback so workspace line coverage stays above 99%.
- Rust and browser conversions now map `273.15 K`, `0 Cel`, `32 [degF]`
  and `0 [degRe]` to one another exactly. They preserve small differences
  near freezing, including the nearest Fahrenheit readings on either side of 32.
- Temperature conversions preserve order where the calculation switches
  between absolute zero and freezing. Celsius and Réaumur also convert
  exactly at absolute zero, even when converting directly between them.
- `Ucum::compare` distinguishes finite logarithmic levels from zero even
  when conversion underflows. It also orders these levels against nonpositive
  quantities when conversion overflows, respecting the first unit's scale.
- Rust and browser conversions preserve significant digits when scaling
  subnormal values. Tiny angles and slopes retain their magnitude after
  rescaling, and large temperature conversions can return finite results
  even when an intermediate value overflows.
- Debian package checks compare the binary, architecture, dependencies,
  version, licenses and notices with the build inputs. Standalone packages
  now include separate copies of the UCUM and project licenses alongside
  Debian's `copyright` file. The release workflow selects only the current
  amd64 and arm64 packages.
- A failed `cargo tree` now stops notice generation even when it prints
  partial results. The container inventory discards partial output and uses
  its lockfile fallback. APT publication checks the committed notices against
  both Linux GNU targets before building.
- Local CI checks both paths of a rename and recognizes Git-quoted filenames.
  The pre-push cache detects changes to staged contents, untracked files,
  permissions and symlink targets. Changes during checks prevent caching.
  Hook self-tests also work when the outer push uses changed mode.
- Website and Homebrew tap publishing stop when Git fails to produce a
  subtree commit. An empty source in a push would request branch deletion.
- Homebrew publishing checks all four bottles against the current formula
  before creating a release. It stops on failed GitHub requests and excludes
  bottles left over from older builds. Formula generation rejects malformed
  checksums and preserves the existing formula if generation fails.
- The APT smoke tests check the installed package against the workspace
  version. The live test also verifies the repository key fingerprint before
  installing the key.
- WinGet downloads only the versioned Windows archives and checksums. Manifest
  generation uses the original release date on reruns and rejects malformed
  checksums. Installation checks verify the exact version and a conversion
  using the installed executable or the Arm binary from the versioned ZIP.
- Repackaging preserves unrelated output files. The cargo-dist manifest lists
  the files shipped in the archives, and cached installs restore a missing
  `cargo-dist` link. A stale or failing Cargo plugin now fails the cache check.
- Repackaging verifies the source archive checksums before extraction.
  Builds and publication checks compare each license byte for byte with the
  checkout and verify archive contents against the manifest. Both installers
  must target the workspace version and its GitHub release URL.
  `make check` now runs the offline cargo-dist suite.
- The cargo-dist publisher stops on failed downloads before replacing release
  assets. It verifies the release tag, individual archive checksums and
  `sha256.sum`, including in read-only checks without a local build.
- The SBOM checksum lookup consumes its full input to avoid intermittent
  broken-pipe diagnostics on macOS. The generated inventories are unchanged.

## [0.4.5] — 2026-12-27

### Added
- Containerization with rootless Podman (`spec/containerization-with-podman/index.md`,
  `docs/container.md`):
  - Multi-stage `FROM scratch` OCI `Containerfile` producing statically linked
    musl `ucum` binaries for `linux/amd64` and `linux/arm64` running as
    non-root user `65532:65532` with exec-form `ENTRYPOINT ["/usr/bin/ucum"]`,
    embedded licenses, third-party notices, and a CycloneDX 1.5 SBOM.
  - Zero Docker / zero Google supply chain pinned by SHA-256 in
    `container/pins.env` (`registry.fedoraproject.org/fedora:45`, Rust 1.101.0
    tarballs, `ghcr.io/project-zot/zot:v2.1.24`), enforced by
    `container/registries.conf` and `.containerignore`.
  - Scripts and `Makefile` targets: `bin/make-container` (online, cache prep,
    `--offline`, `--tag-prefix`, and `SOURCE_DATE_EPOCH` reproducible
    timestamps), `bin/make-container-sbom` (CycloneDX 1.5 with `dependencies`
    graph), `bin/install-trivy` (SHA-256-pinned Trivy release installer),
    `bin/verify-container` (independent `ssh-keygen -Y` Ed25519 signature,
    SLSA v1.0 / in-toto provenance, full OCI manifest/config/layer Merkle
    verification, and restricted runtime smoke tests), `bin/scan-container`
    (coverage-verified non-Google Trivy scanning, `--lock-only`, OS-package
    coverage checks, unconditional blocking of fixable HIGH/CRITICAL and KEV
    findings, and expiring exceptions for unfixed findings in
    `container/vulnerability-exceptions.json`), `bin/publish-container`
    (including `--local-zot-test` with loopback `container/zot-config.json`),
    `bin/update-container-pins` (also checking Trivy tarball digests), and
    `bin/test-container` (`--static` and 4-step `--independence` with
    wrong-key, tampered-provenance, and corrupted-layer rejection).
  - Cross-platform Rust policy tests in `tests/container/mod.rs`.
  - `.github/workflows/container.yml` for native `amd64`/`arm64` independence
    testing, disposable `zot` publishing checks, weekly rescans, and digest
    drift checks, plus portable OCI archive attachments in
    `.github/workflows/release.yml`.
  - Offline and vendored-crate support in `bin/make-third-party-notices`.
  - Static container checks wired into `bin/ci-local` (`docs-links`) and path
    classification in `bin/ci-changes` and `bin/test-ci-local`.
  - Host-Rust-free fallback in `bin/make-container-sbom` (POSIX `awk`
    `Cargo.lock` resolver matching `cargo tree`) and `bin/make-container
    --prepare-cache` (vendoring inside the pinned builder container when host
    `cargo` is unavailable), empty cache build-context fallback, and rootless
    cgroup v2 controller delegation handling in `bin/verify-container`,
    `bin/publish-container`, and container CI workflows.

### Changed
- The minimum supported Rust version is now 1.99, two releases behind
  Rust 1.101. Updated the Cargo lockfile and container toolchain pins.
- Updated the website to pnpm 12, TypeScript 7, Vite 8.4.6 and the latest
  Lily Design System components.

### Fixed
- Rust and the website preserve representable results when extreme scales
  cancel in logarithmic and square-root conversions. Both reject negative
  square-root inputs before scaling can round them to zero (spec/05 rule 2).
- `compare` preserves a zero versus nonzero distinction when the other
  conversion rounds to equality (spec/04 rule 9).
- Tagged releases verify and scan both staged Linux OCI bundles before
  upload and recheck their checksums before publication. Signing remains
  optional and a signing failure stops the release.
- `convert` accepts negative scientific notation. Combining a version flag
  with a subcommand now exits with status 2. Long help includes examples
  (spec/09 rule 4).
- `fake invalid --common` uses everyday codes for nonmetric prefix errors
  (spec/10 rule 7). Refreshed and tested the seeded README examples.
- Website parity checks preserve small nonzero results. Example generation
  rejects unexpected exits, signals and failed display commands.
- Local CI reports skips and propagates failures. The pre-push hook checks
  all pushed ranges and caches only complete successes.
- Container inventories use the UCUM root version. Packaging scripts share
  a validated workspace version and the Make target forwards the registry.
- Container maintenance distinguishes failures from missing assets or pin
  updates. Tests exercise production scanner policy, explicit registry
  denials and all served OCI manifest digests independently of signing.

## [0.4.4] — 2026-12-25

### Fixed
- Generated pairs and conversions honor `--special` across retries.
  `--max-exponent` also bounds powers of ten. Seeded output can change
  from 0.4.3 (spec/10 rule 5 and spec/10 rule 9).
- Rust and the website preserve tiny Celsius values and large logarithmic
  conversions when intermediate scales cancel (spec/05 rule 2). The website
  also combines decimal exponents correctly at extreme scales.
- `compare` checks both source domains and uses the finite conversion
  direction when the other overflows (spec/04 rule 9).
- CLI help before `--` takes precedence over earlier usage errors (spec/09 rule 4).
- Custom tables reject malformed XML declarations and DOCTYPEs (spec/07 rule 3).
- Coverage runs without compiler caches that can count CLI files twice.

### Changed
- The line coverage floor is now 99%.
- The generator reuses filtered atom lists, comparisons parse each unit once,
  and website data generation builds the CLI once per run.
- Updated the locked dependencies of the command and the website.

## [0.4.3] — 2026-12-24

### Added
- `Ucum::converter` reads a pair of units once and gives a `Converter`, which
  converts any number of values with exactly the results of `Ucum::convert`
  (spec/04 rule 11).
- `ucum fake` without `--seed` prints the random seed it used to stderr, as
  `seed: N`, so that you can repeat the run.
- CI installs the Homebrew formula and runs its test.

### Fixed
- The Homebrew formula has bottles, so it also installs on a Mac whose Command
  Line Tools are out of date.
- The Homebrew package includes the notices of the crates built in, and the full
  license texts.

## [0.4.2] — 2026-12-23

The libraries and the command work as in 0.4.1; this release updates their
documentation.

### Added
- Install directions for Homebrew and winget (coming soon).
- `SECURITY.md`, which says how to report a vulnerability privately.
- CI runs the tests on Linux and Windows for Arm, and each release's Windows
  program for Arm is run.

### Fixed
- Website: the language and theme menus no longer open beyond the edge of a
  phone screen. Pages fit narrow screens, also with large text. The unit browser
  shows the canonical column on a desktop screen. The keyboard can scroll wide
  code samples and tables.

## [0.4.1] — 2026-12-23

The libraries are unchanged; this release adds Windows downloads.

### Added
- Windows archives of the `ucum` command, for x64 and Arm, in each release,
  and a winget manifest for them (`make winget`). The programs need no Visual
  C++ redistributable. CI also runs on Windows.

### Fixed
- A checkout on Windows keeps the exact bytes of the UCUM table and the shell
  scripts (`.gitattributes`).

## [0.4.0] — 2026-12-23

### Added
- `ucum info` describes both the atom and the prefix when a code is both, such
  as `m` (meter, milli).
- Release archives and Debian packages carry the full license texts and the
  notices of the crates built in (`bin/make-third-party-notices`). Releases
  have build provenance attestations.
- CI also runs on macOS, runs the local CI self-tests, checks the website, and
  fails when line coverage is below 98%. The website's evaluator is tested
  against the crate on random expressions.

### Changed
- **The embedded table is UCUM 2.3** (revision 2026-12-08; it was 2.2). Some
  conversions give different results:
  - The phot, `ph`, is 10,000 lux. UCUM 2.2 had 0.0001, so results were wrong
    by a factor of 10⁸.
  - `u`, `AU`, `[eps_0]`, and `[mu_0]` have updated values.
  - New units: `D`, `[Torr]`, `[UA]`, `[acr_ft]`, `[acr_i]`,
    `[Shore_A_scale]`, `[Shore_D_scale]`, and `[Shore_OO_scale]`. None is
    removed. There are now 320 atoms.
  - `UCUM_COPYRIGHT_NOTICE` is the notice of the UCUM License, version 1.2.
  - Functional test case 3-124 expects the pre-2019 `[mu_0]`, so it is checked
    against the table's value instead (spec/01 rule 3).
- `Ucum::compare` gives the same answer in either order for quantities that
  differ only by rounding: `98.6 [degF]` and `37 Cel` are equal both ways.
- `ucum-fake`: `Generator::atom` and `Generator::prefix` honor
  `Config::common` and `Config::arbitrary`, so `ucum fake atom` and
  `ucum fake prefix` no longer ignore `--common` and `--no-arbitrary`.
- `ucum fake` rejects `--max-exponent` and `--max-components` below 1 instead
  of raising them to 1.
- `ucum` buffers its output, so `ucum fake -n 100000` makes fewer writes.
- spec/04 rule 8 and spec/10 rule 2 no longer promise more than the code does
  about rounding and about identical digits on every platform.
- GitHub Actions are pinned by commit.
- Pushing a version tag now builds macOS and Linux archives and Debian
  packages and creates a GitHub release. The Homebrew formula installs those
  prebuilt binaries instead of building from source.

### Fixed
- `ucum-fake` and `ucum-cli` include their license files.
- `ucum-fake`: an exponent never exceeds `Config::max_exponent`; with a
  maximum of 1 it could be 2.
- `ucum-fake`: `Config::common` includes `mm[Hg]`, as documented. With
  `common`, a seed gives different data than before.
- `ucum validate` escapes control characters in an invalid expression, so a
  tab or a line break cannot forge a column or a line.
- `make test-coverage` measures all four crates; it reported nothing.
- `bin/test-ci-local` and the pre-push hook work when Git signs commits, and
  the hook warns when the checks do not cover exactly what is pushed.

## [0.3.0] — 2026-12-22

The workspace is now four crates, all at 0.3.0.

- **Breaking:** the logic of `ucum-rust` moved to the new `ucum-core` crate
  (library `ucum_core`), with `data/`, the benchmarks, and the library tests.
- **Breaking:** `ucum-rust` is replaced by `ucum`, a thin wrapper that
  re-exports `ucum-core` and offers `fake`, `cli`, and `full` features, all off
  by default (spec/01 rule 7). Change `use ucum_rust::…` to `use ucum::…`.
  It succeeds the earlier, partial `ucum` 0.2.0, with a different API.

### Added
- A Homebrew formula in `homebrew-tap/` for installing the `ucum` command,
  published with `make publish-homebrew`.
- Debian packages of the `ucum` command (`make deb`) and a signed apt
  repository of them (`make apt-repo`).

### Changed
- **Breaking:** the `ucum-random` crate is renamed to `ucum-fake` (library
  `ucum_fake`), and its `RandomError` to `FakeError`.
- **Breaking:** `ucum random` is now `ucum fake`. In `ucum_cli`,
  `RandomArgs`, `RandomKind`, `Command::Random`, and `Failure::Random` are
  now `FakeArgs`, `FakeKind`, `Command::Fake`, and `Failure::Fake`.

### Fixed
- `ucum-fake`: large `max_components` or `max_depth` values (for example
  `ucum fake --max-components 100 --max-depth 64`) no longer hang;
  expression size is now bounded (spec/10 rule 8). Seeded output changes
  only for configurations that exceed the bound.
- `ucum-cli`: piping into a command that exits early, such as `head`, no
  longer prints "Broken pipe" and exits 1 (spec/09 rule 2).

## [0.2.0] — 2026-12-21

The repository is now a Cargo workspace of three crates, all at 0.2.0.

### Added
- `ucum-random`: random, valid fake UCUM data (spec/10). `Generator` gives
  atoms, prefixes, simple units, whole expressions, quantities,
  commensurable pairs, worked conversions, and invalid expressions, each
  checked against `ucum-rust` before it is returned. `Config` controls
  length, nesting, exponents, prefixes, annotations, factors, special and
  arbitrary units, and an everyday-units mode (`with_common`). Randomness
  is a built-in, seedable SplitMix64 `Rng`, so output is reproducible.
  Examples: `fixtures`, `fuzz_validator`, `quiz`.
- `ucum random [KIND]` with `--count`, `--seed`, `--json`, `--common`,
  `--special`, `--no-arbitrary`, and shape options (spec/09 rule 5).
- `ucum-cli`: the `ucum` binary as its own crate, with a `ucum_cli`
  library (`run`, `run_from`, `Cli`, `Command`, `Failure`) for embedding,
  and an `embed` example. Per-subcommand `--help` with examples.

### Changed
- **The binary moved:** install it with `cargo install ucum-cli`.
  `cargo install ucum-rust` no longer installs anything; the `ucum-rust`
  crate is the library only.
- The command line is declared with `clap` (spec/09 rule 4). Help and
  usage-error text follow clap's format, and `--help` now wins over any
  arguments after it (exit 0). Exit statuses are otherwise unchanged.
- spec/01 rule 2 now scopes "no runtime dependencies" to the library and
  lists each workspace crate's allowed dependencies.

### Dependencies
- `clap` (with `derive` and `wrap_help`) is a dependency of `ucum-cli`
  only. Reason: generated, consistent `--help` for eleven subcommands and
  the many `random` options, which the hand-written parser could not offer
  without becoming a parser library itself. The library, `ucum-rust`, still
  has no runtime dependencies, and `ucum-random` depends only on it.

## [0.1.4] — 2026-12-20

### Added
- Local CI and testing optimizations documented in
  `spec/tests/optimizations/index.md`:
  - `.config/nextest.toml` with `[profile.default]`, `[profile.ci]`, and
    `[profile.smoke]` (`retries = 0`, `fail-fast = true` in `smoke`).
  - `bin/ci-changes` to classify working-tree, `--base REF`, or `--stdin`
    paths into `rust`, `benches`, `docs`, `site`, `scripts`, `ci`, and `data`
    (with `data/` and `tests/data/` setting `rust=true`, and docs-only or
    site-only changes setting `rust=false`).
  - `bin/ci-local` (`--smoke` default, `--changed [BASE]`, `--fast`,
    `--full`, `--list`, `--keep-going`, `CARGO_NEXTEST=0` fallback, and
    clean-room compiler-wrapper sanitization unless `CI_KEEP_CACHE=1`).
  - `bin/test-ci-local` self-test suite verifying change classification,
    `--list`, docs-only zero-Cargo skipping, and 4-mirror `.githooks/pre-push`
    stamp deduplication.
  - `.githooks/pre-push` and `bin/install-hooks` for 4-mirror push
    deduplication via `$(git rev-parse --git-dir)/ci-local-pre-push.stamp`
    with `CI_PRE_PUSH_MODE`, `CI_PRE_PUSH_NO_CACHE`, and `CI_PRE_PUSH_DRY_RUN`.
  - `Makefile` targets `smoke`, `test-changed`, `ci-fast`, `test-ci-local`,
    and `install-hooks`.
- Machine-readable Schema.org JSON-LD structured data (`SoftwareSourceCode`,
  `SoftwareApplication`, `WebSite`, `Organization`, `Dataset`, `FAQPage`) and
  `<link rel="canonical">` tags across all 158 pages of `ucum-rust.github.io`,
  plus automatic syncing of `static/llms.txt` and `static/llms.json` from the
  crate root in `scripts/gen-units.js`.

### Changed
- Upgraded `ucum-rust.github.io` devDependencies (`@lilydesignsystem/svelte-headless`
  0.23.0, `@lilydesignsystem/svelte-locale-picker` 0.4.1,
  `@lilydesignsystem/svelte-text-size-picker` 0.4.1,
  `@lilydesignsystem/svelte-share-picker` 0.3.3,
  `@lilydesignsystem/svelte-theme-picker` 0.6.1, `@sveltejs/kit` 3.5.3,
  `svelte` 5.61.1, `svelte-check` 4.8.1, `vite` 8.4.4)
  and updated `Cargo.lock` transitive dev-dependencies.
- Verified Rust 1.98 (MSRV) and 1.99 (`make ci-minimum-supported-rust-version`),
  Rust 1.100.1, `cargo-llvm-cov` coverage (`make test-coverage`), and Criterion
  benchmarks (`make test-benchmarks`).

### Fixed
- Updated `LICENSE.md` to accurately distinguish zero runtime dependencies from
  the sole benchmark dev-dependency `criterion` (matching `spec/01 rule 2`).
- Updated `ucum-rust.github.io/README.md` (78 locales, interactive converter,
  JSON-LD, synced `llms.txt`/`llms.json`), `THIRD_PARTY_NOTICES.md` (five Lily
  Design System packages and current import paths), `AGENTS.md`, `CLAUDE.md`,
  `spec/locale/index.md`, `llms.json`, and
  `skills/ucum-rust-maintainer-skill/SKILL.md`.

## [0.1.3] — 2026-12-15

### Added
- `FromStr` implementations on `ast::Expression` and `Quantity`, plus free
  shared-registry helpers `ucum_rust::parse`, `ucum_rust::parse_with`, and
  `ucum_rust::parse_quantity`.
- Interactive client-side UCUM converter and conformance-tested TypeScript
  evaluator on `ucum-rust.github.io`, with clickable conversion examples.
- 26 additional translated locales (`bg-001`, `bh-001`, `cs-001`, `el-001`,
  `et-001`, `eu-001`, `fa-001`, `fi-001`, `ga-001`, `gu-001`, `ha-001`,
  `hr-001`, `hu-001`, `jv-001`, `lt-001`, `lv-001`, `mr-001`, `mt-001`,
  `pa-001`, `pl-001`, `ro-001`, `sk-001`, `sl-001`, `ta-001`, `te-001`, and
  `tr-001`), bringing the repository and website to 78 locales (47 `-001`
  worldwide translations).

### Fixed
- `Ucum::compare` now validates both unit expressions and checks
  commensurability before short-circuiting on `NaN`, and rejects infinite
  quantity values symmetrically with `Error::NonFinite`.
- `Ucum::convert` now preserves parse, special-unit, and dimension errors
  when a target contains a zero factor, rejects non-finite inputs, and
  scales special-unit targets via decimal reciprocals.
- `Magnitude` normalizes extreme mantissas and multi-digit decimals during
  multiplication, division, exponentiation, and scaling, and
  `format_number(-0.0)` formats as `"0"`.
- XML and essence table loading now rejects trailing or nested `DOCTYPE`
  subsets, `--` inside comments, nameless processing instructions, empty
  required attributes, non-positive factors, and `isSpecial="yes"` units
  without a `<function>`, while treating empty `<printSymbol/>` elements as
  `None`.
- The CLI rejects non-finite inputs to `ucum convert`, unknown options on
  `ucum validate` (with `--` to end options), and unexpected arguments on
  `license`, `--version`, and `--help`, and omits empty prefix print symbols
  in `ucum info`.
- `Ucum::multiply` and `Ucum::divide` combine extreme quantity values in
  decimal scientific form to avoid premature `f64` overflow and underflow.
- `Ucum::search` now matches substrings in case-insensitive atom codes
  (`code_ci`), and the parser reports `ParseError::InvalidCharacter` for
  misplaced `]` and nested `[` inside bracketed codes.
- `SpecialFunction::TanTimes100` (`|c| < π/2`) and `SpecialFunction::Sqrt`
  (`x ≥ 0`) enforce their invertible domains, returning `Error::NonFinite`
  outside them.
- `SpecialFunction::to_canonical` and `from_canonical` reject non-finite
  inputs and non-positive `u`, preventing scaled special-unit overflow from
  producing bogus finite values in `Ucum::convert`.
- `Magnitude::div` and `powi` now propagate `NaN` cleanly on nested zero
  divisors (`1/(1/0).m`), preserving `ParseError::ZeroFactor` diagnostics,
  and `Magnitude::from_decimal` accepts leading `+` mantissas.
- The XML reader supports a UTF-8 BOM and `\r` formatting lines while
  requiring `<?xml ...?>` at byte 0, rejecting reserved `xml` PI targets and
  nameless `DOCTYPE` declarations.
- The website isolates conversion numbers and print symbols left-to-right on
  RTL pages, updates `<html lang>` and `dir` on client-side locale
  switches, and replaces an empty spacer paragraph with CSS spacing.

## [0.1.2] — 2026-12-15

### Added
- Criterion benchmarks (`benches/ucum.rs`) for table loading, validation,
  canonical forms, conversion, commensurability, and display names; run
  with `make test-benchmarks` (`bin/test-benchmarks`).

### Changed
- spec/01 rule 2: `criterion` is allowed as the sole dev-dependency.
  Reason: statistically sound benchmarks need it, and a dev-dependency never
  reaches a user's build, so the crate keeps zero runtime dependencies.

### Fixed
- Benchmark workloads now propagate setup and input errors. CI and
  `make check` exercise all seven without timing them. The MSRV script
  checks for each requested toolchain by its exact name.
- The functional tests check the exact case count in each section.
- Validation reports `ParseError::ZeroFactor` for all-zero factors while
  allowing zero exponents. Prefix resolution uses the selected case
  convention when comparing code lengths.
- Decimal powers and extreme dimension exponents can cancel before
  conversion. Canonical forms report `Error::NonFinite` for magnitudes
  outside the positive finite `f64` range. Formatting the largest finite
  values preserves their 15 significant digits.
- Quantity parsing accepts Unicode whitespace. Comparing a NaN quantity
  in either position returns `None`.
- Custom tables with long definition chains load without exhausting the
  call stack. The XML reader enforces the 64-element limit and rejects
  malformed attributes, invalid characters, and invalid references.
- The CLI returns usage status 2 for arguments with invalid UTF-8.
- The README indexes all 21 worldwide translations. Each localized README
  links back to it. The unit browser marks English properties and print
  symbols for assistive technology.
- Crate documentation now matches the manifest's license choices and
  distinguishes runtime dependencies from benchmark dependencies.

## [0.1.1] — 2026-12-10

### Added
- `make ci-minimum-supported-rust-version` (`bin/make-ci-minimum-supported-rust-version`):
  check and test on Rust N-2 (the MSRV, 1.98) and N-1 (1.99); CI runs it.
- `make test-coverage` (`bin/test-coverage`), using cargo-llvm-cov.
- `llms.txt` and `llms.json`; agent skills in `skills/ucum-rust-skill`
  and `skills/ucum-rust-maintainer-skill`.
- Cargo profiles: a lighter `[profile.dev]` (line tables only, unpacked
  split debuginfo) and `[profile.mutants]` for cargo-mutants.

### Changed
- Website: `@sveltejs/kit` 3.5.2, `vite` 8.4.2.
- License: `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only` (was `MIT OR Apache-2.0`), matching assertables.
  `LICENSE.md` explains the choice; full texts are in `LICENSES/`.
- Website license: the same five-way choice (was `Apache-2.0` only); the
  site carries its own `LICENSE.md`, `LICENSES/`, `LICENSE-MIT`, and
  `LICENSE-APACHE` (formerly `LICENSE`).

## [0.1.0] — 2026-12-08

### Added
- `Ucum` registry over the embedded, unmodified `ucum-essence.xml`
  (UCUM 2.2, revision 2024-06-17), loaded once through `ucum()`;
  `Ucum::from_xml` loads any other revision.
- Parser for the UCUM grammar with typed, positioned `ParseError`s, and
  case-insensitive parsing via `Case::Insensitive`.
- Canonical forms (`Canonical`), commensurability, and conversion,
  including all special-unit functions and arbitrary units.
- Exact decimal magnitudes (`mantissa × 10^exponent`) so decimal unit
  definitions convert without rounding drift.
- `Quantity` parsing, conversion, multiplication, division, and comparison.
- Display names in the format of the UCUM functional tests.
- The `ucum` command-line tool: `validate`, `convert`, `canonical`,
  `commensurable`, `display`, `info`, `search`, `table [--json]`, `license`.
- Conformance with every case of the UCUM functional test suite.
- `spec/` rules with a test that every `spec/NN rule M` citation resolves.
- The `ucum-rust.github.io` website (SvelteKit, Lily Design System), with
  a unit browser generated from `ucum table --json`.
