# 01 — Overview

## Sources

- The UCUM specification, version 2.2, <https://ucum.org/ucum> (cited as §N).
- The UCUM table `ucum-essence.xml`, version 2.2, revision date 2024-06-17,
  from <https://github.com/ucum-org/ucum>.
- The UCUM functional tests, `UcumFunctionalTests.xml`, latest history
  entry 3-Feb 2021, from <https://github.com/FHIR/Ucum-java>
  (Eclipse Public License 1.0).

## Rules

**Rule 1.** The crate implements full conformance in the sense of UCUM §2:
case-sensitive expressions are parsed and given meaning; the
case-insensitive variant is accepted on request (spec/03 rule 5).

**Rule 2.** The library crate, `ucum-rust`, has no runtime dependencies.
Its only dev-dependency is `criterion`, for the benchmarks in `benches/`,
which never reach a user's build. The workspace's other crates are separate
so the library stays that way: `ucum-random` (spec/10) depends only on
`ucum-rust`, and `ucum-cli` (spec/09) depends only on `ucum-rust`,
`ucum-random`, and `clap`. Adding any other dependency, to any crate,
runtime or dev, is a design decision recorded in `CHANGELOG.md` with a
reason, not a convenience.

**Rule 3.** Every case in the functional test suite passes: validation,
display-name generation, conversion, multiplication, and division. The
suite lives in `tests/data/` and runs in `tests/functional`. Its case
counts are asserted, so a suite that silently shrinks fails.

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
