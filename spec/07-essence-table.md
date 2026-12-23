# 07 — The essence table

## Rules

**Rule 1.** The crate embeds the official `ucum-essence.xml` byte for byte
at `ucum-core/data/ucum-essence.xml` and reads it on first use. It is never edited,
abridged, or transcribed into Rust source: the UCUM License forbids
modifying the Work's content and making derivative works of it. To update,
replace the file with a new official release and run the tests.
`Ucum::from_xml` loads any other revision at run time.

**Rule 2.** The table travels with its license: `ucum-core/data/UCUM-LICENSE.md` (the
license text, version 1.2), the notice in `UCUM_COPYRIGHT_NOTICE` (the
license's own boilerplate: copyright, license reference, disclaimer, URL),
the `ucum license` command, and the README and website. The crate's own
code is `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only` (see `LICENSE.md`); none of those licenses extends to
the table.

**Rule 3.** The XML reader handles exactly what the table uses, with no
dependency: the XML declaration, comments, processing instructions, a
DOCTYPE without an internal subset, elements and quoted attributes, mixed
text, CDATA, the five predefined entities, and numeric character
references. It rejects anything malformed with `XmlError` and limits
element nesting to 64.

**Rule 4.** Loading resolves every atom's definition, recursively.
Required attributes must be non-empty, numeric factors must be finite and
positive, and `isSpecial="yes"` requires a `<function>` definition (and a
`<function>` marks the unit special). A definition that does not parse,
refers to an unknown atom, uses a special unit, or forms a cycle fails
the load with a typed `EssenceError`; so does a duplicated
case-sensitive code.
