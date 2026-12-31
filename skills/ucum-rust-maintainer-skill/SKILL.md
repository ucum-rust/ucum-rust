---
name: ucum-rust-maintainer-skill
description: Maintain, extend, test, and release the ucum-rust crate and its ucum-rust.github.io website. Use when changing ucum-rust source, spec/ rules, tests, locales, CI, the website, or when cutting a release.
---

# Maintaining ucum-rust

Read `CLAUDE.md` and `AGENTS.md` first; they are authoritative. This is the
short version.

## Non-negotiables

1. **Spec first.** Behavior changes start in `spec/*.md`. Code cites
   `spec/NN rule M`; `tests/spec_citations` fails on a dangling citation.
2. **Never edit `ucum-core/data/ucum-essence.xml`** or copy its content into Rust (UCUM
   License). Replace it only with a newer official release (spec/07 rule 1).
3. **Zero runtime dependencies in the library**; `criterion` (for `ucum-core/benches/`)
   is the only dev-dependency (spec/01 rule 2). `ucum-fake` depends only on
   `ucum-core`; `ucum-cli` only on `ucum-core`, `ucum-fake`, and `clap`.
   Tools run as cargo subcommands (`cargo llvm-cov`, `cargo mutants`) are
   fine; other crates are not.
4. **No panics on input**, no `unsafe`. Clippy denies unwrap/expect/indexing/
   slicing/`as` outside tests.
5. Every UCUM functional test case passes, except the one the official table
   supersedes (spec/01 rule 3); never weaken a test.
6. Magnitudes stay `mantissa × 10^exponent` until the final `f64`
   (spec/04 rule 8).

## Commands

| Task | Command |
|---|---|
| CI's crate checks (not MSRV, coverage, site, Windows) | `make check` |
| Fast local CI gates | `make smoke`, `make test-changed`, `make ci-fast` |
| Install pre-push hook | `make install-hooks` |
| Rust N-2 (MSRV) and N-1 | `make ci-minimum-supported-rust-version` |
| Coverage | `make test-coverage` (cargo-llvm-cov; fails below 99% of source lines) |
| Benchmarks | `make test-benchmarks` (criterion) |
| Check benchmark inputs without timing | `cargo test --bench ucum` |
| One test suite | `cargo test -p ucum-core --test main functional` |
| One crate | `cargo test -p ucum-fake` / `-p ucum-cli` |
| Site dev / check | `cd ucum-rust.github.io && pnpm run dev` / `pnpm run check` |
| Publish the site | `make publish` (subtree split → `pages` remote) |

## Toolchain policy

`rust-toolchain.toml` pins N, the current stable. `rust-version` in
`Cargo.toml` is N-2; the MSRV script enforces that relation. When N moves,
bump both, run the MSRV target, and update the CI `msrv` job's toolchains.

## Release

“Publish” includes both crates.io and the website unless the user
specifies a narrower scope.

1. Check the latest versions on crates.io. Update `[workspace.package]` and
   `[workspace.dependencies]` versions in `Cargo.toml` (all four crates share
   one version), `Cargo.lock`,
   `llms.json`, the README and all localized READMEs. Move the unreleased
   changelog entries under the new version and date.
2. Run `make check` and `make ci-minimum-supported-rust-version`. In
   `ucum-rust.github.io/`, run `pnpm run check` and `pnpm run build` (which
   also refreshes `static/llms.txt` and `static/llms.json` from the crate root).
3. Commit, check `cargo publish --locked --dry-run`, and push `origin`.
   Verify that GitHub has the release commit before deploying the site.
4. Run `cargo publish --locked -p ucum-core`, then `-p ucum-fake`, then
   `-p ucum-cli`, then `-p ucum` (each depends on the one before), and verify each new
   version on crates.io.
   If the login is missing or fails, stop and report the authentication
   problem. Do not work around it.
5. Run `make publish` for website changes. If the subtree is unchanged,
   refresh the generated crate data with
   `gh workflow run deploy.yml --repo ucum-rust/ucum-rust.github.io --ref main`.
   Verify the deployment and the crate version on the live homepage.
6. Push the tag `v<version>`. `.github/workflows/release.yml` builds the
   macOS, Linux, and Windows archives, Debian packages, OCI container bundles,
   Homebrew formula, Scoop manifest (`ucum.json`), and `cargo-dist`
   installers/archives, creates the GitHub release, test-installs the winget
   and Scoop packages, and packs, test-installs, and (when `CHOCOLATEY_API_KEY`
   is configured) publishes the Chocolatey package.
7. Run `make apt-repo` (`bin/cargo-dist-apt`) to build and package the
   Linux binaries, sign the multi-version APT repository with OpenPGP key
   `82BF111F447042D14B08AF68D2724C1A0E3153FD`, and push it to
   `git@github.com:ucum-rust/apt.git` (`https://ucum-rust.github.io/apt`).
   Verify the live repository with `gh workflow run apt.yml`, and verify
   `cargo-dist` installers live with `gh workflow run cargo-dist.yml` (or
   backfill a release with `make cargo-dist && make publish-cargo-dist`;
   it refuses to replace files of a release that has `SHA256SUMS`).
8. Run `make formula` to point `homebrew-tap/Formula/ucum.rb` at them and make
   its bottles, then `make publish-bottles` to upload those. Commit,
   push `origin`, and wait for the Homebrew workflow, which installs the
   formula. Then run `make publish-homebrew`, and test the published tap with
   `gh workflow run homebrew.yml`.
9. Run `make winget`, and open a pull request that adds
   `target/winget/manifests/u/ucum-rust/ucum/<version>/` to
   [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs): one
   version per pull request. Microsoft reviews and merges it.
10. For Chocolatey (`choco`), ensure the `CHOCOLATEY_API_KEY` repository secret
    is configured so `release.yml` pushes `ucum.<version>.nupkg` automatically,
    or publish manually with `gh workflow run choco.yml -f tag=v<version> -f publish=true`
    (or locally on Windows with `make choco` and `CHOCOLATEY_API_KEY=... make publish-choco`).
    Once the Chocolatey Community Repository approves the version, verify the
    live catalog with `gh workflow run choco.yml -f tag=v<version> -f catalog=true`
    or `bin/publish-choco --check v<version>`.
11. For Scoop (`scoop`), run `make scoop` to point `scoop-bucket/bucket/ucum.json`
    at the published Windows ZIP checksums, commit, push `origin`, then run
    `make publish-scoop` to push the `scoop-bucket/` subtree to
    `git@github.com:ucum-rust/scoop-bucket.git`. Verify the live bucket with
    `gh workflow run scoop.yml -f tag=v<version> -f bucket=true`.

## Gotchas

- `l`/`L` and `[iU]`/`[IU]` share a c/i code; table order wins.
- `validate` accepts `Cel/s`; semantics reject it.
- `validate` reports `ParseError::ZeroFactor` for an all-zero factor.
  Conversions to a zero scale retain `Error::NonFinite`.
- Check the positive finite `f64` range at the canonical output boundary.
  Preserve cancellation of decimal powers in conversions and arithmetic.
- CLI arguments must be UTF-8. Invalid encodings are usage errors (exit 2).
- README edits go to `locales/en-us/index.md` and every translation; keep
  the H1 + two-paragraph opening (the site hero).
- `ucum table --json` feeds the site's unit browser (spec/09 rule 3).
