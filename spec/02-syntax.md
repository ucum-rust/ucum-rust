# 02 — Syntax

The parser accepts the grammar of UCUM §2.2 (the "main-term" grammar),
with the one extension in rule 10.

## Rules

**Rule 1.** An expression consists only of printable ASCII, bytes 33–126
(§3). Spaces, control characters, and non-ASCII characters—as well as
misplaced `]` outside `[...]`, nested `[` inside `[...]`, and `}` outside
`{...}`—are rejected with `ParseError::InvalidCharacter`, inside
annotations and square brackets too (functional test 1-115a).

**Rule 2.** The empty string is not a valid expression
(`ParseError::Empty`). The display-name function alone treats it as the
unity, as the functional tests require (spec/08 rule 3).

**Rule 3.** An expression is an optional leading `/` followed by a term;
a term is components joined by `.` (multiply) and `/` (divide). `ast::Expression` implements `FromStr` using case-sensitive parsing with the shared registry.

**Rule 4.** An operator stands only between two components, except that
the very first character may be `/`. A leading `/` inverts the component
directly after it, and evaluation continues left to right (§7: "a leading
solidus will invert the unit that directly follows it"); so `/s.m` means
`m/s`. A leading `/` inside parentheses is an error (functional test
g-04).

**Rule 5.** Two components with no operator between them are an error
(`ParseError::MissingOperator`): `ug(8.h)`, `{a}{b}`, `{a}rad`,
`(m)2`.

**Rule 6.** An annotation is `{` … `}` containing printable ASCII other
than braces; it cannot nest (`ParseError::NestedAnnotation`). It may stand
alone, meaning the unity (§6), or directly follow a unit. It carries no
meaning: evaluation ignores it.

**Rule 7.** A run of digits on its own is a positive integer factor (§8).
Leading zeros are allowed. An all-zero factor is `ParseError::ZeroFactor`.
This restriction does not apply to exponents such as the zero in `m0`.
Numbers have no sign (`-2` and `m/+3` are errors) and no decimal point
(`2.5` is 2 × 5).

**Rule 8.** A unit may be followed by an exponent: optional `+` or `-`
then digits (§9). The exponent must fit in an `i32`
(`ParseError::InvalidExponent`). A factor takes no exponent: `10+3` is the
unknown symbol `10` with an exponent, and an error (functional test 1-108).

**Rule 9.** Parentheses nest at most `MAX_DEPTH` (64) levels
(`ParseError::TooDeep`), which bounds recursion.

**Rule 10.** Extension: a number or a parenthesized term may carry a
trailing annotation, as in `/100{WBC}` and `g/(8.h){shift}`. The UCUM
grammar does not allow these, but the functional tests and UCUM's own
table of common units use them.
