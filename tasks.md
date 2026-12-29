# Tasks

The letters match the [26 December audit](docs/audits/2026-12-26.md). The history review also found a comparison regression, two CLI regressions and duplicated release logic.

## Handoff — 29 December 2026

All P0–P2 items and the `v0.4.5` `cargo-dist` manifest replacement are complete.
Local `main` is five commits ahead of `origin/main` at `4c2bdc6`, with
uncommitted review fixes in the working tree. Nothing was pushed to `origin`
or published to crates.io. There is no `plan.md` in this checkout.

- `8591a3e` covers release package verification and pre-push check selection and caching.
- `f4fda67` preserves precision for subnormal inputs, angles and large temperatures.
- `27954b1` fixes comparisons of finite logarithmic levels with nonpositive quantities.
- `7863daa` and `4c2bdc6` fix temperature conversions in Rust and the website. The second commit fixes a rounding reversal in the first at `-213.835 [degF]`. Keep both together.
- Follow-up review fixes in the working tree:
  - Fixed `i32::MIN` target-scale cancellation for tiny angles in `ucum-core` and matched Rust's logarithmic and tiny-angle scale ordering in `ucum-rust.github.io/src/lib/ucum-eval.ts`.
  - Restored unconvertible special-unit fallback coverage in `ucum-fake`, raising `make test-coverage` from 98.98% (failing) to 99.22% (passing the 99% floor).
  - Added `sh tests/cargo_dist/scripts.sh` to `.github/workflows/ci.yml` to match `make check`.
  - Updated `bin/make-ci-minimum-supported-rust-version` to invoke Cargo via `rustup run`. Confirmed upstream stable Rust is `1.101.0`, so MSRV (`rust-version = "1.99"`) is already at N-2; `make ci-minimum-supported-rust-version` passed on Rust `1.99` and `1.100`.

Two WinGet release tasks remain open:

1. For [WinGet](#winget-045), `gh pr create` still fails with GraphQL `CreatePullRequest` permission error on `microsoft/winget-pkgs` (no 0.4.5 PR exists; 0.4.4 PR #517272 is still open). Submit the prepared branch via the browser compare link below.
2. Catalog verification depends on Microsoft's acceptance and catalog update.

## P0

- [x] A. Preserve representable logarithmic and square-root conversions in Rust and the browser. Reject negative inputs before scaling can erase their sign. Test direct and prepared conversions against independent results.
- [x] Preserve subnormal input precision, tiny angles and finite temperature results across intermediate overflows. Check direct, prepared and browser conversions against independent results.
- [x] Preserve the freezing point and nearby differences across kelvins, Celsius, Fahrenheit and Réaumur. Check direct and prepared conversions, comparisons, custom references and browser results.
- [x] Keep temperature conversions ordered at the midpoint between absolute zero and freezing. Verify neighboring inputs in Rust and the browser, including 1,800 scaled Celsius and Réaumur pairs.
- [x] B. Require verification and vulnerability scans of both staged Linux OCI archives and their SBOMs before upload. Confirm the published inputs match the scanned files.
- [x] Comparison follow-up. Prevent false equality when one conversion loses a nonzero value. Test both operand orders and the example where 1 m and 2 m each compared equal to zero. Review spec/04 rule 9 against those examples.
- [x] Compare finite logarithmic levels against nonpositive proper values without losing their positive sign to underflow. Test both orders and decreasing scales including pH.

## P1

- [x] C. Propagate shell, container and site check failures in local CI. Count skipped gates separately and never cache a failed run.
- [x] D. Support releases with or without optional signatures and propagate actual signing failures.
- [x] E. Read the UCUM root version for SBOMs and check all component identifiers and dependency references against it.
- [x] F. Let the container publishing Make target forward a registry destination and document it.
- [x] G. Separate missing assets and pin drift from failed requests. Validate every digest before updating files.
- [x] H. Require explicit registry policy denials in the independence tests.
- [x] I. Run vulnerability policy fixtures through the production scanner evaluator and remove the test copy.
- [x] J. Tighten site parity checks for small nonzero results. The previous tolerance accepted zero in 160 of the 2,000 seeded cases. Keep an absolute tolerance only for genuine offset cancellation.
- [x] K. Honor the everyday prefix and atom pools for the nonmetric mutation in `fake invalid --common`.
- [x] L. Report digest matches separately from signature verification and check all served manifest members.
- [x] Consolidate the repeated workspace version parsing in the Makefile and packaging scripts. Test missing and malformed versions.

## P2

- [x] Restore negative scientific notation such as `ucum convert -1e-3 m m` without requiring a delimiter.
- [x] Reject `ucum --version validate bogus` as conflicting arguments instead of skipping validation and reporting success.
- [x] Refresh the seed 21 conversion examples in both READMEs and test documented console output.
- [x] Add the missing subcommand help examples or narrow the CLI README claim.
- [x] Use the union of changed paths from all pushed refs when selecting local checks.
- [x] Check both sides of renames and classify Git-quoted paths. Verify mirror cache invalidation for staged edits, unusual filenames, symlink targets and changes during checks.
- [x] Fail site example generation on unexpected statuses, signals and failed display commands.

## Homebrew 0.4.5

- [x] Verify the four published bottles against the formula. Rebuild from the original archives and compare all files and modes with the published bottles. Test failed lookups, stale versions, incomplete transfers and invalid checksums offline.
- [x] Preserve the tap formula on partial generation. Test that the website and tap publish targets never call Git push on a failed or empty subtree split.

## WinGet 0.4.5

- [x] Regenerate the three manifests from the published release and verify that they match the prepared branch byte for byte. Exercise the catalog, manifest and Arm checks offline, including stale installations and incorrect versions.
- [ ] Resolve GitHub's `CreatePullRequest` permission error and [submit the prepared branch](https://github.com/microsoft/winget-pkgs/compare/master...joelparkerhenderson:ucum-rust.ucum-0.4.5?expand=1) to Microsoft. No pull request was created for 0.4.5. Commit `6021eb5` contains only the three manifests from the [passing Windows release checks](https://github.com/ucum-rust/ucum-rust/actions/runs/52037194689). Both ZIP checksums matched. The separate [0.4.4 submission](https://github.com/microsoft/winget-pkgs/pull/517272) passed validation and awaits review.
- [ ] After Microsoft accepts the submission and updates the catalog, run `winget install --exact --id ucum-rust.ucum --version 0.4.5 --source winget` on a clean Windows machine and check `ucum --version`. Once the workflow change reaches main, `gh workflow run winget.yml -f tag=v0.4.5 -f catalog=true` runs this check and verifies a conversion.

## cargo-dist and APT 0.4.5

- [x] Verify the standalone and APT packages against the build outputs for amd64 and arm64. Run all four extracted commands offline and check version 0.4.5 and the inch conversion. Cover stale notices, partial Cargo output, incorrect architecture and changed licenses.
- [x] Rebuild the eight cargo-dist archives from the six original archives and verify all source checksums, archive layouts, licenses and manifest entries.
- [x] Check the default download URL and version in both installers, compare license bytes in all eight archives and reject a stale cached Cargo plugin. Include the offline fixtures in `make check`.
- [x] Correct the published `v0.4.5` `dist-manifest.json`. It lists `CHANGELOG.md` in all eight archives, but none includes that file. Replaced `dist-manifest.json` on release `v0.4.5` (33,169 bytes, `sha256:a9ed3708e39bdd4eecc8bfda4129489e36d81f4d86dd6b567fbb3b0baf5d9451`) and verified a fresh `gh release download` of all 20 cargo-dist assets with `python3 bin/check-cargo-dist.py DIRECTORY 0.4.5`.
- [x] Confirm the [third macOS CI attempt](https://github.com/ucum-rust/ucum-rust/actions/runs/52331117894/job/161996448615) passed. [CI for `52d078c`](https://github.com/ucum-rust/ucum-rust/actions/runs/52331117894) is green across all jobs.
- [x] Re-run the [live macOS installer job](https://github.com/ucum-rust/ucum-rust/actions/runs/52330600908/job/161987183008) after the Linux GNU archive upload. All four platforms passed. A separate local installation on Apple Silicon reported 0.4.5 and converted 1 inch to 2.54 cm.
- [x] Check all 20 published cargo-dist files against the local build and confirm that the [staged](https://github.com/ucum-rust/ucum-rust/actions/runs/52331117965) and [live](https://github.com/ucum-rust/ucum-rust/actions/runs/52330580037) APT jobs passed. Verified both APT signatures against the Makefile fingerprint, both package indexes and both .deb checksums.
