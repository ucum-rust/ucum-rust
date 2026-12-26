# Specification

These files are the normative rules for this crate: what it accepts, what it
computes, and how it fails. Code and doc comments cite them as
`spec/NN rule M`; `tests/spec_citations` fails if a citation names a rule
that does not exist, so renumbering a rule means fixing its citations in the
same change.

They are written in this project's own words and describe *this
implementation's* behavior. They cite the UCUM specification by section
(§) rather than restating it; the UCUM specification itself is at
<https://ucum.org/ucum> and is the authority on what UCUM means.

| File | Subject |
|---|---|
| [01-overview.md](01-overview.md) | Scope, sources, conformance, error and determinism rules |
| [02-syntax.md](02-syntax.md) | The grammar the parser accepts |
| [03-atoms-and-prefixes.md](03-atoms-and-prefixes.md) | Resolving a symbol to a prefix and an atom |
| [04-semantics.md](04-semantics.md) | Canonical form, commensurability, conversion, quantities |
| [05-special-units.md](05-special-units.md) | Units on non-ratio scales |
| [06-arbitrary-units.md](06-arbitrary-units.md) | Procedure-defined units |
| [07-essence-table.md](07-essence-table.md) | Embedding and reading `ucum-essence.xml` |
| [08-display.md](08-display.md) | Human-readable names |
| [09-cli.md](09-cli.md) | The `ucum` command-line tool (`ucum-cli`) |
| [10-fake.md](10-fake.md) | Random fake data (`ucum-fake`) |
| [tests/optimizations/index.md](tests/optimizations/index.md) | Testing and local CI workflow optimizations |
| [containerization-with-podman/index.md](containerization-with-podman/index.md) | Containerization with rootless Podman and supply-chain independence |
