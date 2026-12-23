# AGENTS.md

Guidance for AI coding agents working in this repository.

## Specification-driven development

**The `spec/` directory is the source of truth** for this crate's
behavior. Read it before changing parsing, evaluation, or the CLI. Where code
and spec disagree, fix one of them on purpose, in the same change, so they
never drift.

## What this is

A zero-dependency Rust implementation of UCUM, the Unified Code for Units of
Measure (<https://ucum.org/>), plus its website. The Cargo workspace also
holds `ucum-cli` (the `ucum` binary, spec/09) and `ucum-fake` (fake data,
spec/10). See `CLAUDE.md` for the
layout and commands.

## Ground rules

1. Run `cargo test --all-features` and `cargo clippy --all-targets --all-features -- -D warnings` before
   declaring work done; both must be clean. Run `cargo fmt`.
   For fast iterative local checks, use `make smoke` (`bin/ci-local --smoke`),
   `make test-changed` (`bin/ci-local --changed`), or `make ci-fast`
   (`bin/ci-local --fast`); configure the pre-push hook once with
   `make install-hooks` (`bin/install-hooks`). See
   `spec/tests/optimizations/index.md` and `.config/nextest.toml`.
2. Never edit `ucum-core/data/ucum-essence.xml` or `ucum-core/data/UCUM-LICENSE.md`, and never copy
   the table's content into source code: the UCUM License forbids modified
   and derivative versions. The spec files cite UCUM by section number
   rather than restating it.
3. No runtime dependencies in the library; `criterion` (benchmarks) is the
   only dev-dependency. `ucum-fake` depends only on `ucum-core`, and
   `ucum-cli` only on `ucum-core`, `ucum-fake`, and `clap`. Add no others
   (spec/01 rule 2).
4. No `unsafe`, and no panics on input: return a typed error instead.
5. Every UCUM functional test case passes, except the one the official table
   supersedes (spec/01 rule 3); never weaken a test to make a change pass.
6. Cite rules as `spec/NN rule M`; when you add a rule, add the test that
   enforces it.
7. Keep `CHANGELOG.md` current in the same change as the work.
8. Rust N-2 is the MSRV: run `make ci-minimum-supported-rust-version` after
   touching `rust-version` or `rust-toolchain.toml`.
9. Agent-facing summaries live in `llms.txt`, `llms.json`, and
   `skills/*/SKILL.md`; update them when the public API or CLI changes.

## Publishing

When the user says “publish”, release the crate to crates.io and deploy
the website unless they specify a narrower scope. Releasing the crate means
all four workspace crates, in the order `ucum-core`, `ucum-fake`,
`ucum-cli`, `ucum`. Follow the release
steps in `skills/ucum-rust-maintainer-skill/SKILL.md` and verify both
destinations. The `make publish` target handles only the website subtree.

## Website

`ucum-rust.github.io/` is a SvelteKit 3 + Svelte 5 static site using the Lily
Design System packages (`@lilydesignsystem/svelte-headless` and the locale,
theme, text-size, and share pickers). Use runes. Check with `pnpm run check` and
build with `pnpm run build`. It is published as a git subtree with
`make publish`.

## Locales

`locales/<code>/index.md` holds the translated README for each of en-us,
en-001, en-gb, zh-cn, zh-001, zh-tw, hi-in, hi-001, hi-np, cy-gb, cy-001,
cy-ar, ar-eg, ar-001, ar-dz, es-mx, es-001, es-es, fr-fr, fr-001, fr-ca,
ru-ru, ru-001, ru-by, bn-bd, bn-001, bn-in, id-id, id-001, id-my, ja-jp, ja-001, ko-kr, ko-001, sw-tz, sw-001, sv-se, sv-001, nl-nl, nl-001, vi-vn, vi-001, de-de, de-001, de-at, pt-br, pt-001, pt-pt, ur-001, da-001, it-it, it-001, bg-001, bh-001, cs-001, el-001, et-001, eu-001, fa-001, fi-001, ga-001, gu-001, ha-001, hr-001, hu-001, jv-001, lt-001, lv-001, mr-001, mt-001, pa-001, pl-001, ro-001, sk-001, sl-001, ta-001, te-001, and tr-001.
Follow `spec/locales-for-global-sharing-with-svelte/index.md`; the current
status is in `spec/locale/index.md`. Translate serially, keep proper nouns
and UCUM data unconverted, and keep each file's H1-plus-two-paragraphs
opening, which the website uses as its hero.
