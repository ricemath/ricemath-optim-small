# Exact numbers in the Rust source

An exact number has no measurement in it: an integer, a fraction of two integers in a formula, a number that a standard defines, a mathematical constant. It is rounded to the float type one time only.

- a. A fraction is two integers and one division (`1.0 / 3.0`), never `0.3333333333333333`.
- b. Combine exact factors before the rounding: (2/3) * (9/4) is the one fraction 3/2.
- c. Fewest roundings: for 1/q divide by the integer (`x / 3.0`); else multiply by one constant.
- d. An integer exponent is a product or `powi`; 1/2 is `sqrt`, 1/3 is `cbrt`; another fixed p/q is `pow` with one constant.
- e. A mathematical constant comes from `core::f64::consts`, or is one constant with 17 significant digits and its formula in a comment. A number that a standard defines has all its digits.
- f. A power of ten is `1eN` with N of 0 or more; never a negative power of ten: divide (`x / 1e7`).
- g. A measured, fitted or chosen number is not exact: write it as the source prints it, with the mark `cited`.

## Marks

- `// cited: <source>` on the line, or `// cited-begin: <source>` to `// cited-end`: rule g.
- `// exact-ok: <reason>`: a tolerance or a limit of an algorithm only.
- `// exact-ok-begin: <reason>` to `// exact-ok-end`: a table of constants of rule e; the reason gives the formula or generator.

A mark with no text stops the check.

## Scope

`tools/exact_scope.txt` names 11 files. These files are not in the scope (refused literals), for a later task:

- src/bfgs.rs (3)
- src/odr.rs (2)
- src/bracket.rs (1)
- src/brent.rs (1)
- src/golden.rs (1)
- src/lm.rs (1)
- src/nelder_mead.rs (1)
