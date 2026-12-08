# 08 — Display names

## Rules

**Rule 1.** A unit component displays as `(`prefix name + atom name`)`,
with ` ^ n` inside the parentheses when its exponent is not 1:
`mm` → `(millimeter)`, `rad2` → `(radian ^ 2)`. Names are the table's
first `<name>` for each atom and prefix.

**Rule 2.** `.` displays as ` * ` and `/` as ` / `; a number displays as
its digits; a parenthesized term as its displayed contents in parentheses; a
leading `/` as `1 / `. An annotation displays as `{text}`, after a space
when it follows something.

**Rule 3.** The empty string displays as `(unity)` (functional test 2-101),
though it is not a valid expression (spec/02 rule 2).
