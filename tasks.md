# Tasks

The letters match the [26 December audit](docs/audits/2026-12-26.md). The history review also found a comparison regression, two CLI regressions and duplicated release logic.

## P0

- [x] A. Preserve representable logarithmic and square-root conversions in Rust and the browser. Reject negative inputs before scaling can erase their sign. Test direct and prepared conversions against independent results.
- [x] B. Require verification and vulnerability scans of both staged Linux OCI archives and their SBOMs before upload. Confirm the published inputs match the scanned files.
- [x] Comparison follow-up. Prevent false equality when one conversion loses a nonzero value. Test both operand orders and the example where 1 m and 2 m each compared equal to zero. Review spec/04 rule 9 against those examples.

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
- [x] Fail site example generation on unexpected statuses, signals and failed display commands.

## WinGet 0.4.5

- [ ] Resolve GitHub's `CreatePullRequest` permission error and [submit the prepared branch](https://github.com/microsoft/winget-pkgs/compare/master...joelparkerhenderson:ucum-rust.ucum-0.4.5?expand=1) to Microsoft. No pull request was created for 0.4.5. Commit `6021eb5` contains only the three manifests from the [passing Windows release checks](https://github.com/ucum-rust/ucum-rust/actions/runs/52037194689). Both ZIP checksums matched.
- [ ] After Microsoft accepts the submission and updates the catalog, run `winget install --exact --id ucum-rust.ucum --version 0.4.5 --source winget` on a clean Windows machine and check `ucum --version`.
