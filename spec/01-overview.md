# 01 — Overview

## Sources

- The UCUM specification, version 2.3, <https://ucum.org/ucum> (cited as §N).
- The UCUM table `ucum-essence.xml`, version 2.3, revision date 2026-12-08,
  from <https://github.com/ucum-org/ucum>.
- The UCUM functional tests, `UcumFunctionalTests.xml`, latest history
  entry 3-Feb 2021, from <https://github.com/FHIR/Ucum-java>
  (Eclipse Public License 1.0).

## Rules

**Rule 1.** The crate implements full conformance in the sense of UCUM §2:
case-sensitive expressions are parsed and given meaning; the
case-insensitive variant is accepted on request (spec/03 rule 5).

**Rule 2.** The library's logic crate, `ucum-core`, has no runtime
dependencies. Its only dev-dependency is `criterion`, for the benchmarks in
`ucum-core/benches/`, which never reach a user's build. `ucum-fake` (spec/10)
depends only on `ucum-core`, and `ucum-cli` (spec/09) depends only on
`ucum-core`, `ucum-fake`, and `clap`. The `ucum` wrapper (rule 7) depends only
on workspace crates. Adding any other dependency, to any crate, runtime or dev,
is a design decision recorded in `CHANGELOG.md` with a reason, not a
convenience.

**Rule 3.** Every case in the functional test suite passes: validation,
display-name generation, conversion, multiplication, and division. The
suite lives in `ucum-core/tests/data/` and runs in `ucum-core/tests/functional`. Its case
counts are asserted, so a suite that silently shrinks fails. The one exception
is a case that expects a value the official table has since changed: the test
names the case, checks the table's value instead, and fails if the suite's
outcome changes, so the exception cannot outlive its reason. Today that is
conversion case 3-124, which expects the pre-2019 `[mu_0]`. An exception needs
the maintainer's approval.

**Rule 4.** No public function panics on any input its types allow. Parsers
and evaluators return typed errors; indexing uses checked access; the crate
forbids `unsafe` code. Clippy's `unwrap_used`, `expect_used`, `panic`,
`indexing_slicing`, and `string_slice` lints are denied outside tests.

**Rule 5.** Every public error enum is `#[non_exhaustive]` and implements
`Display` and `std::error::Error` by hand. Error messages name the
offending text and, for parse errors, its byte position.

**Rule 6.** Results are deterministic across processes: anything derived
from a hash map is sorted before it is exposed (canonical units are kept in
a `BTreeMap`; search results follow table order).

**Rule 7.** The `ucum` crate is a thin wrapper with no logic of its own. It
re-exports `ucum-core` at its root. Its features are all off by default:
`fake` adds `ucum-fake` as `ucum::fake`; `cli` adds `ucum-cli` as `ucum::cli`
and implies `fake`; `full` enables both.
