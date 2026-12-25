# Register of sources and methods

Every public function shows where its method comes from and how it works inside. The check
`python3 -I tools/bibliography.py --check` runs in `tools/gate.sh`. `--write` makes the generated
files: `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, the
**Sources** line of each function in `docs/pages/functions.md` and the **Sources** line of `README.md`.
Do not edit those by hand.

## Files

- `works.toml`: one table per work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors`, `title`, `year`, and when they exist `container`,
  `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were checked
  and the date, or "no". Crossref data prove the publication data, not that the work was read.
- `functions.toml`: one table per public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers
  the plain accessors of a type. Keys: `kind` (published, textbook, derived, definition, algorithm,
  constants, same-as), `method` = `docs/methods/<module>.md#<heading>`, `refs` = list of
  `{work, locator, read, via, role}`, `note`. `read` is direct, via (then `via` = the key of the work that
  was read) or none. `role` is formula, algorithm, constants, range or see-also. A same-as entry has
  `of` = the plain function and no refs.
- `docs/methods/<module>.md`: a section per function that is not same-as: what it calculates, the equation
  with symbols and units, the steps of the code, the valid range and errors, the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason` for each function that is not complete.
  `first-gaps.txt`: the names at the start; it only gets shorter.

## Complete

A function is complete when it is: definition or derived, with the definition or a full derivation from
stated starting equations in its section; or another kind with one ref that has a locator (not
"missing") and `read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived.
A work that nobody read has `read: none` and `locator: "missing"`.

## What the check fails on

A public function with no entry that is not in the gap list; a complete function in the gap list; a gap name
not in `first-gaps.txt`; a name that is not in `src/`; a ref that names no work; a `via` or a method heading
that is missing; a direct or via ref with no locator; a spec citation with `work:` whose `read` says more
than the register; a generated file that differs from what `--write` gives. The calibration of the
scipy and numpy route X values is not a source of a method and has no entry.
