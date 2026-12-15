# 03 — Atoms and prefixes

A symbol is the text of one component up to an operator, parenthesis, or
brace, with any `[...]` run read whole so that atoms such as `B[10.nV]`
and `[m/s2/Hz^(1/2)]` keep their inner `.` and `/`.

## Rules

**Rule 1.** After any exponent is split off (rule 6), the remaining text is
looked up as an atom first. Only if no atom has exactly that code is it
read as a prefix plus an atom. An unresolvable symbol is
`ParseError::UnknownUnit`.

**Rule 2.** Prefixes are tried longest code first (`da` before `d`) using
the code for the selected case convention. The first prefix whose
remainder is a metric atom wins.

**Rule 3.** Only metric atoms take a prefix (§11). A prefix on an atom that
exists but is not metric is `ParseError::PrefixOnNonMetricUnit`, e.g.
`k[in_i]`.

**Rule 4.** Whether an atom is metric, special, or arbitrary comes from the
table's `isMetric`, `isSpecial`, and `isArbitrary` flags; base units are
metric.

**Rule 5.** With `Case::Insensitive`, symbols match the table's
case-insensitive codes regardless of ASCII case. Where two atoms share a
case-insensitive code (`l` and `L` are both `L`; `[iU]` and `[IU]` are
both `[IU]`) the first in table order wins. The parsed tree always holds
case-sensitive codes, so printing it translates an expression to the
case-sensitive form.

**Rule 6.** No atom code ends in a digit outside square brackets (checked by
the tests over the whole table), so trailing digits, with an optional sign
in front of them, are always an exponent.
