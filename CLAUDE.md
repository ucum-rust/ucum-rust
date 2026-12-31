# CLAUDE.md

Cargo workspace for the Unified Code for Units of Measure: `ucum` (the root
package, a thin wrapper with features `fake`, `cli`, `full`), `ucum-core`
(library `ucum_core`: parsing, validation, canonical forms, commensurability,
conversion including special and arbitrary units, quantities, display names),
`ucum-cli` (binary `ucum`, clap), and `ucum-fake` (random, valid fake UCUM
data). Plus the website in
`ucum-rust.github.io/`.

## Commands

When the user asks to publish, release the crate and deploy the website
as described in `AGENTS.md` and `skills/ucum-rust-maintainer-skill/SKILL.md`.

- Build: `cargo build`
- Test everything: `cargo test` (all four crates via `default-members`: unit,
  `tests/main.rs` suites, doctests incl. READMEs)
- One suite: `cargo test -p ucum-core --test main functional` (or `api`);
  `cargo test --test main spec_citations` (or `locales`, `facade`);
  the CLI suites are `cargo test -p ucum-cli --test main cli` (or `fake`)
- Lint (must stay clean): `cargo clippy --all-targets --all-features -- -D warnings`
- Format: `cargo fmt`
- CI's crate checks: `make check` (not MSRV, coverage, the website, or Windows)
- Fast iterative local CI: `make smoke`, `make test-changed`, `make ci-fast`,
  `make test-ci-local`, `make install-hooks` (`bin/ci-local`, `bin/ci-changes`,
  `.config/nextest.toml` — see `spec/tests/optimizations/index.md`)
- Rust N-2 (MSRV, `rust-version`) and N-1: `make ci-minimum-supported-rust-version`
  (`rust-toolchain.toml` pins N, the current stable)
- Coverage: `make test-coverage` (cargo-llvm-cov)
- Benchmarks: `make test-benchmarks` (criterion; `ucum-core/benches/ucum.rs`)
- Run the CLI: `cargo run --bin ucum -- <subcommand> [args...]`
- Debian packages and signed apt repository (`ucum-rust/apt`): `make deb`, `make apt-repo` (`bin/cargo-dist-apt`)
- `cargo-dist` installers and archives: `dist plan`, `make cargo-dist`, `make publish-cargo-dist`
- Windows Chocolatey package: `make choco`, `make publish-choco` (`bin/make-choco`, `bin/test-choco`, `bin/publish-choco`, `.github/workflows/choco.yml`)
- Windows Scoop bucket (`ucum-rust/scoop-bucket`): `make scoop`, `make publish-scoop` (`bin/make-scoop`, `bin/test-scoop`, `scoop-bucket/`, `.github/workflows/scoop.yml`)
- Container (Podman, `FROM scratch`): `make container`, `make test-container`, `make test-container-independence`, `make scan-container`, `make publish-container`, `make update-container-pins` (see `docs/container.md`)
- Website: `cd ucum-rust.github.io && pnpm install && pnpm run dev`
- Publish the website (spec/monorepo-github-pages/index.md): `make publish` (splits `ucum-rust.github.io/` and
  pushes it to the `pages` remote, which deploys on receipt)

## Layout

- `src/lib.rs` — the `ucum` wrapper: re-exports only (spec/01 rule 7).
- `ucum-core/src/xml.rs` — minimal XML reader for the essence file (spec/07 rule 3).
- `ucum-core/src/essence.rs` — table model (`Prefix`, `Atom`, `Definition`), the
  embedded `ESSENCE_XML`, and `UCUM_COPYRIGHT_NOTICE`.
- `ucum-core/src/parser.rs` + `ucum-core/src/ast.rs` — grammar and syntax tree (spec/02, spec/03).
- `ucum-core/src/semantics.rs` — `Magnitude`, evaluation, `Canonical` (spec/04).
- `ucum-core/src/special.rs` — special-unit functions (spec/05).
- `ucum-core/src/converter.rs` — `Converter`: one pair of units, many values (spec/04 rule 11).
- `ucum-core/src/registry.rs` — `Ucum`: table loading, atom resolution, the public API.
- `ucum-core/src/display.rs` — display names (spec/08). `ucum-core/src/quantity.rs` — `Quantity`.
- `ucum-cli/` — the `ucum` binary (spec/09): `src/args.rs` (clap
  declarations), `src/commands.rs`, `src/fake.rs`, `src/lib.rs` (`run`,
  `run_from`, `Failure`), `src/main.rs` (thin), `tests/{cli,fake}`.
- `ucum-fake/` — fake data (spec/10): `Rng` (SplitMix64), `Config`,
  `Generator`, `Conversion`, `FakeError`; `examples/`.
- `ucum-core/data/` — `ucum-essence.xml` and `UCUM-LICENSE.md`. **Never edit.**
- `tests/` — wrapper and repository-wide suites. `ucum-core/tests/` — the
  library suites; `ucum-core/tests/data/`
  holds the EPL-licensed functional test file.
- `skills/` — agent skills (user and maintainer); `llms.txt`/`llms.json`
  — machine-readable project summary. Keep both current with the API.
- `spec/` — the normative rules. `ucum-rust.github.io/` — the website (a git
  subtree published to the `ucum-rust/ucum-rust.github.io` repo).
- `locales/<code>/` — the translated README per locale (`index.md`, a
  `README.md` symlink, `.locale-peer-id`, `sitemap.xml`); status and rules in
  `spec/locale/index.md`.

## Rules that matter here

1. **Spec-driven:** behavior changes start in `spec/*.md`; code cites rules as
   `spec/NN rule M`, and `tests/spec_citations` fails on a citation to a rule
   that does not exist. Renumbering a rule means updating its citations.
2. **Never modify `ucum-core/data/ucum-essence.xml`** or transcribe it into Rust: the UCUM
   License forbids modified or derivative versions of the table. Update it
   only by replacing it with a newer official release (spec/07 rule 1).
3. **Zero runtime dependencies in `ucum-core`** (`ucum` depends only on
   workspace crates); the only dev-dependency is
   `criterion` for `ucum-core/benches/` (spec/01 rule 2). `ucum-fake` depends only on
   `ucum-core`; `ucum-cli` only on `ucum-core`, `ucum-fake`, and `clap`.
   Add no others.
4. **No panics on input:** no `unwrap`/`expect`/indexing/string slicing outside
   tests (clippy denies them); `#![forbid(unsafe_code)]` (spec/01 rule 4).
5. Public error enums are `#[non_exhaustive]` with hand-written `Display`
   (spec/01 rule 5).
6. Every functional test case must pass, except the superseded 3-124
   (spec/01 rule 3).
7. Exponent arithmetic is checked; magnitudes stay `mantissa × 10^exponent`
   until the final `f64` (spec/04 rule 8). Don't collapse them early.

## Gotchas

- `l` and `L` (and `[iU]`/`[IU]`) share a case-insensitive code; the first in
  table order wins (spec/03 rule 5).
- A leading `/` inverts only the next component: `/s.m` is `m/s`
  (spec/02 rule 4).
- `validate` accepts `Cel/s`; it is the semantics (`canonical`/`convert`) that
  reject special units in algebra (spec/05 rule 3).
- Locales: editing the README means editing `locales/en-us/index.md` and the
  translations too (`README.md` indexes the 47 `-001` worldwide translations
  across all 78 locales). Each `locales/<code>/index.md` starts with an H1 and
  two paragraphs (the site's hero); keep that shape. Site UI strings are in
  `ucum-rust.github.io/src/lib/i18n.ts`. UCUM table data and crate output
  stay in English (spec/locale/index.md).
- The site's unit browser JSON comes from `cargo run --bin ucum -- table --json`;
  change that output and you change the site (spec/09 rule 3).
- Each workspace crate has its own `clippy.toml` copy: clippy reads the one
  in the crate's directory, not the workspace root's.
