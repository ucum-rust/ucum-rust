# License

**SPDX-License-Identifier: `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only`**

The code in this repository is yours to use under **any one** of five
licenses, at your option: the MIT License, the Apache License 2.0, the BSD
3-Clause License, the GNU General Public License v2.0 only, or the GNU
General Public License v3.0 only. The choice is the recipient's, so that the
crate fits the widest range of downstream projects, from GPL-licensed tools
to proprietary clinical systems. Custom license terms are available by
arrangement.

| License | SPDX identifier | Full text |
|---|---|---|
| [MIT](https://opensource.org/license/mit) | [`MIT`](https://spdx.org/licenses/MIT.html) | [LICENSE-MIT](LICENSE-MIT), [LICENSES/mit/index.md](LICENSES/mit/index.md) |
| [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0) | [`Apache-2.0`](https://spdx.org/licenses/Apache-2.0.html) | [LICENSE-APACHE](LICENSE-APACHE), [LICENSES/apache-2.0/index.md](LICENSES/apache-2.0/index.md) |
| [BSD 3-Clause License](https://opensource.org/license/bsd-3-clause) | [`BSD-3-Clause`](https://spdx.org/licenses/BSD-3-Clause.html) | [LICENSES/bsd-3-clause/index.md](LICENSES/bsd-3-clause/index.md) |
| [GNU General Public License v2.0](https://www.gnu.org/licenses/old-licenses/gpl-2.0-standalone.html) | [`GPL-2.0-only`](https://spdx.org/licenses/GPL-2.0-only.html) | [LICENSES/gpl-2.0-only/index.md](LICENSES/gpl-2.0-only/index.md) |
| [GNU General Public License v3.0](https://www.gnu.org/licenses/gpl-3.0-standalone.html) | [`GPL-3.0-only`](https://spdx.org/licenses/GPL-3.0-only.html) | [LICENSES/gpl-3.0-only/index.md](LICENSES/gpl-3.0-only/index.md) |

| | |
|---|---|
| SPDX expression | `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only` |
| Declared in | `[package] license` in [`Cargo.toml`](Cargo.toml) |
| Copyright holder | Joel Parker Henderson |

The license set matches the [assertables](https://crates.io/crates/assertables)
crate.

## What "OR" means

You choose. The expression is disjunctive: a recipient may comply with
**any one** of the five licenses, not several, and need not say which. Take
Apache-2.0 for its express patent grant; MIT or BSD-3-Clause for the
shortest notice obligation; GPL-2.0-only or GPL-3.0-only for copyleft
compatibility. The GPL licenses are copyleft: their conditions apply only if
you choose them.

If your tooling needs a single identifier and cannot express a choice, any
one of the five identifiers alone is a correct and sufficient statement of
the terms you have accepted.

The `LICENSES/` directory holds one directory per license, named by the
lowercase SPDX identifier, each with the full text in `index.md`. The texts
are the SPDX license-list texts, with the MIT and BSD-3-Clause copyright
lines filled in; the root `LICENSE-APACHE` and `LICENSE-MIT` carry the same
Apache-2.0 and MIT texts.

## Scope: what this license covers

Everything in this repository that this project wrote: the Rust source, the
specifications in `spec/`, the translations in `locales/`, the
documentation, the build configuration, and the website in
`ucum-rust.github.io/`, which carries its own copy of these license texts
(its `LICENSE.md`) because it is also published as a standalone repository.

## Scope: what it does not cover

**The UCUM table.** `ucum-core/data/ucum-essence.xml` is the UCUM Work, copyright
Regenstrief Institute, Inc., licensed under the UCUM License, Version 1.2
(full text in [`ucum-core/data/UCUM-LICENSE.md`](https://github.com/ucum-rust/ucum-rust/blob/main/ucum-core/data/UCUM-LICENSE.md)). None of the
five licenses above extends to it, and that license forbids modified or
derivative versions of the table, so the crate ships it unmodified.

**The functional test suite.** `ucum-core/tests/data/UcumFunctionalTests.xml` is
copyright © 2008–2009 Grahame Grieve and contributors, licensed under the
[Eclipse Public License 1.0](https://www.eclipse.org/legal/epl-v10.html). It
is test data only and is not included in the published crate.

This project is an independent implementation. It is not affiliated with,
endorsed by, or certified by Regenstrief Institute, Inc. or The UCUM
Organization.

## Third-party code and dependencies

The `ucum-core` library has zero runtime dependencies, and `ucum-fake`
depends only on `ucum-core`. The `ucum` command (`ucum-cli`) also uses
`clap` and the crates it depends on, all available under the MIT License;
the release archives and Debian packages carry their notices in
`THIRD-PARTY-NOTICES.md`, which `bin/make-third-party-notices` generates.
The repository's sole dev-dependency is `criterion`, used only for the
benchmarks in `ucum-core/benches/`, which never ships in a downstream build
(spec/01 rule 2).

## Contributions

Unless you state otherwise, any contribution you intentionally submit for
inclusion in this work, as defined in the Apache-2.0 license, is licensed
as above (the recipient may choose any one of the five), with no additional
terms or conditions.
