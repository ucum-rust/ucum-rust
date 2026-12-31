# Testing and Local CI Optimizations

This document specifies the local testing, change-classification, and pre-push deduplication workflow for `ucum-rust`. It complements `.github/workflows/ci.yml` and `Makefile` without weakening any check: `-D warnings`, `[profile.release] overflow-checks = true`, `retries = 0`, `tests/spec_citations`, and the full UCUM functional test suite remain mandatory.

## Design Goals

1. **Cheap-first fail-fast feedback (`--smoke`).** Run shell syntax checks, JSON validation, relative Markdown link checks, locale reachability checks, self-tests, `cargo fmt`, `cargo clippy`, and library unit tests before heavier suites.
2. **Change-aware local execution (`--changed`).** Classify touched paths so documentation-only and website-only edits run zero Cargo invocations during smoke checks, while `data/` and `ucum-core/tests/data/` edits still trigger full Rust checks because `src/essence.rs` and `ucum-core/tests/functional/mod.rs` embed them via `include_str!`.
3. **Clean-room reproducibility.** Strip ambient compiler cache wrappers (`kache`, `RUSTC_WRAPPER`, `CARGO_BUILD_RUSTC_WRAPPER`, `rustdoc` shims, and `kache` test-runners) and put the toolchain that `rust-toolchain.toml` pins first on `PATH` by default, so local passes match clean builds (`CI_KEEP_CACHE=1` opts back in).
4. **Multi-mirror push deduplication.** The `origin` remote pushes to three mirrors (`github.com`, `gitlab.com`, `codefloe.com`). `.githooks/pre-push` fingerprints the push mode, `HEAD`, index, working tree, and untracked files into `$(git rev-parse --git-dir)/ci-local-pre-push.stamp` so the later mirrors reuse the passing result from the first.

## Configuration and Scripts

### `.config/nextest.toml`

Defines three `cargo-nextest` profiles while leaving `Cargo.toml` profiles (`debug = "line-tables-only"`, `split-debuginfo = "unpacked"`, `[profile.dev.package."*"] debug = false`, `[profile.release] overflow-checks = true`, `[profile.mutants]`) unchanged:

- `[profile.default]`: `fail-fast = false`, `retries = 0`, `slow-timeout = { period = "60s" }`.
- `[profile.ci]`: `retries = 0`, `fail-fast = false`, `slow-timeout = { period = "60s" }`.
- `[profile.smoke]`: `fail-fast = true`, `retries = 0`, `status-level = "fail"`, `final-status-level = "slow"`.

When `CARGO_NEXTEST=0` is set or `cargo-nextest` is absent, `bin/ci-local` falls back to `cargo test --all-features --lib` (`--smoke`) or `cargo test --all-features --lib --bins --tests` (`--fast`/`--full`).

### `bin/ci-changes`

POSIX `sh` script (`--stdin`, `--base REF`, or working tree + untracked; `--format=env` or `--format=human`) classifying paths into seven boolean flags:

| Area | Paths | Triggers `rust=true`? |
|---|---|---|
| `rust` | `src/`, `ucum-core/`, `tests/`, `ucum-core/benches/`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `.config/nextest.toml`, `data/`, unknown paths | Yes |
| `benches` | `ucum-core/benches/`, `Cargo.toml`, `Cargo.lock` | Yes |
| `data` | `data/`, `ucum-core/tests/data/` | Yes |
| `docs` | `*.md`, `spec/`, `locales/`, `skills/`, `LICENSES/`, `LICENSE*`, `llms.txt`, `llms.json` | No |
| `site` | `ucum-rust.github.io/` | No |
| `scripts` | `bin/`, `.githooks/`, `Makefile`, `Containerfile`, `.containerignore`, `container/` | No |
| `ci` | `.github/`, `.config/` (except `.config/nextest.toml`), `.gitignore`, `Containerfile`, `.containerignore`, `container/` | No |

Classify both the removed path and the added path of a rename, including
when the hook supplies the pushed ranges. Git's quoting of a filename must
preserve its directory and extension for classification.

### `bin/ci-local`

POSIX `sh` orchestrator supporting:

- `--smoke` (default): `docs-links` -> `bin/test-ci-local` -> `cargo fmt --all -- --check` -> `cargo clippy --all-targets --all-features -- -D warnings` -> `cargo nextest run --profile smoke --all-features --lib` (fallback `cargo test --all-features --lib`). Fail-fast by default.
- `--changed [BASE]`: filters gates via `bin/ci-changes`. Without `BASE`, the changes are everything since the branch left `origin/main`, committed or not. Docs-only and site-only changes perform zero Cargo invocations in smoke mode.
- `--fast`: adds `cargo nextest run --profile ci --all-features` (unit + integration suites), `cargo test --all-features --doc`, `cargo test --bench ucum`, and `RUSTDOCFLAGS="-D warnings" cargo doc --all-features --no-deps`. Also `tests/*/scripts.sh` when `scripts` or `ci` changed. When only `docs`, `site`, `scripts`, or `ci` changed, it runs the suites that read those files: `tests/main.rs`, the documented CLI output test, and doctests.
- `--full`: adds `ucum-rust.github.io` `pnpm run check` and `pnpm run build` when the site or Rust changed (the site's parity check compares it with the crate) and `pnpm` and `node_modules` are installed.
- `--list`, `--keep-going`, `--fail-fast`, `CARGO_NEXTEST=0`, `CI_KEEP_CACHE=1`.

### `bin/test-ci-local`

POSIX `sh` self-test suite verifying:

1. `bin/ci-changes` classification (`--stdin`, `--base`, working tree + untracked, `--format=env|human`), including `data/` -> `rust=true` and docs/site -> `rust=false`.
2. `bin/ci-local --list` across `--smoke`, `--fast`, `--full`, and `CARGO_NEXTEST=0`.
3. Isolated temp-repo docs-only `bin/ci-local --changed` run with a failing `cargo` shim on `PATH`, proving zero Cargo invocations.
4. Isolated temp-repo 4-mirror `git push` through `.githooks/pre-push`, verifying `$(git rev-parse --git-dir)/ci-local-pre-push.stamp` deduplicates mirrors 2–4, while `CI_PRE_PUSH_NO_CACHE=1`, `CI_PRE_PUSH_DRY_RUN=1`, and `CI_PRE_PUSH_MODE=off` behave as specified, and that the hook warns when the checks do not run on what is pushed.

The suite ignores the global and system Git configuration and resets inherited
`CI_PRE_PUSH_*` settings before testing the temporary repositories.

### `.githooks/pre-push` and `bin/install-hooks`

`bin/install-hooks` (`make install-hooks`) sets `git config core.hooksPath .githooks` for the current clone.

`.githooks/pre-push` supports:

- `CI_PRE_PUSH_MODE=smoke|changed|fast|full|off` (default `smoke`).
- `CI_PRE_PUSH_NO_CACHE=1` to bypass the stamp file.
- `CI_PRE_PUSH_DRY_RUN=1` to print the planned command and cache status without running `bin/ci-local` or writing the stamp.

In changed mode the hook passes the union of changed paths from all pushed
refs to `bin/ci-local --changed -` on standard input. The runner counts
skipped gates separately. Only a complete, successful run earns a cache stamp.

`bin/ci-fingerprint.py` records the index entries and reads modified and
untracked paths from Git with NUL separators. The fingerprint includes file
contents, modes and symlink targets. The hook compares fingerprints before
and after the checks. If the inputs changed, it leaves no stamp. If Python 3
is unavailable or the snapshot fails, the hook runs checks without caching.

The checks run on the working tree. The hook warns when a pushed commit is not `HEAD`, or when uncommitted changes are present, because then the checks do not cover exactly what is pushed.

### `Makefile` Targets

Existing targets (`check`, `ci-minimum-supported-rust-version`, `test-coverage`, `test-benchmarks`, `site-table`, `publish`, `github-pages`) are preserved intact. Added `.PHONY` targets: `smoke`, `test-changed`, `ci-fast`, `test-ci-local`, `install-hooks`.

## Measured Timings (Apple Silicon macOS)

Baseline measurements were recorded with `/usr/bin/time -p` before adding `.config/nextest.toml` and `bin/ci-local` (clean-room, wrappers stripped):

| Command | Cold / First Run (`real / user / sys` s) | Warm Incremental (`real / user / sys` s) |
|---|---|---|
| `cargo test` (unit + integration + doctests) | `2.34 / 4.15 / 1.07` | `0.54 / 0.67 / 0.17` |
| `cargo test --bench ucum` | `0.74 / 0.65 / 0.29` | `0.27 / 0.17 / 0.07` |
| `cargo clippy --all-targets --all-features -- -D warnings` | `0.95 / 0.96 / 0.16` | `0.14 / 0.09 / 0.03` |
| `cargo fmt --all -- --check` | — | `0.08 / 0.05 / 0.01` |
| `RUSTDOCFLAGS="-D warnings" cargo doc --all-features --no-deps` | — | `0.39 / 0.36 / 0.12` |
| `bin/ci-local --smoke` (all 5 smoke gates incl. `bin/test-ci-local`) | — | `2.90 / 1.18 / 1.40` |
| `bin/ci-local --changed` (changeset touching `rust`, `docs`, `scripts`, `ci`) | — | `2.70 / 1.18 / 1.30` |
| `bin/ci-local --fast` (all 8 fast gates: 58 nextest + 5 doctests + bench + doc) | — | `3.76 / 2.61 / 1.79` |

## Deferred CI Matrix

| Check | `--smoke` | `--changed` | `--fast` | `--full` | `make check` / GitHub CI |
|---|---|---|---|---|---|
| `docs-links` (sh syntax, JSON, MD links, locales) | Yes | If any file changed | Yes | Yes | `tests/locales` + `tests/spec_citations` |
| `bin/test-ci-local` | Yes | If `scripts` or `ci` | Yes | Yes | Local script suite |
| `cargo fmt --all -- --check` | Yes | If `rust`/`benches`/`data` | Yes | Yes | CI `test` job |
| `cargo clippy --all-targets --all-features -- -D warnings` | Yes | If `rust`/`benches`/`data` | Yes | Yes | CI `test` job |
| Unit tests (`--lib` via nextest `smoke`) | Yes | If `rust`/`benches`/`data` | Via `ci` | Via `ci` | CI `test` job (`cargo test`) |
| Integration suites (`tests/main.rs`) | Deferred | Deferred | Yes | Yes | CI `test` job |
| Doctests (`cargo test --all-features --doc`) | Deferred | Deferred | Yes | Yes | CI `test` job |
| Benchmark workloads (`cargo test --bench ucum`) | Deferred | Deferred | Yes | Yes | CI `test` job |
| Rustdoc (`RUSTDOCFLAGS="-D warnings" cargo doc`) | Deferred | Deferred | Yes | Yes | CI `test` job |
| Website check & build (`ucum-rust.github.io`) | Deferred | Deferred | Deferred | Yes (if installed) | `ucum-rust.github.io` deploy |
| MSRV Rust N-2 & N-1 (`make ci-minimum-supported-rust-version`) | Deferred | Deferred | Deferred | Deferred | CI `msrv` job |
| Coverage (`make test-coverage`) & Criterion (`make test-benchmarks`) | Deferred | Deferred | Deferred | Deferred | On demand |
