"""Check the user pages.

Checks: function sections, plain words, Languages line, footer, banned text.

Run: python3 tools/check_pages.py   or   python3 tools/check_pages.py --self-test
"""
import re
import sys
from pathlib import Path

B = "https://github.com/ricemath/ricemath-optim-small/blob/main/"
_L = [
    ("Rust", B + "README.md"), ("Go", B + "go/README.md"),
    ("Python", B + "python/README.md"),
    ("JavaScript and TypeScript", B + "wasm/js/README.md"), ("C", B + "docs/c-api.md"),
    ("R", B + "r/README.md"), ("Perl", B + "docs/perl.md"),
    ("Java", B + "java/README.md"), ("Ada", B + "docs/ada.md"),
    ("Kotlin", B + "kotlin/README.md"), ("Fortran", B + "fortran/README.md"),
    ("COBOL", B + "cobol/README.md"), ("MATLAB and Octave", B + "docs/matlab.md"),
    ("C# and .NET", B + "csharp/README.md"),
    ("Excel", B + "docs/excel.md"), ("PHP", B + "php/README.md"),
    ("Swift", B + "swift/README.md"),
    ("Visual Basic", B + "vb/README.md"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _L)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    "[MIT licence](" + B + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + B + "LICENSE-APACHE), "
    "at your option."
)
MARKER = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
TECH = "## Technical notes"
PAGES = [
    "README.md", "python/README.md", "wasm/js/README.md", "go/README.md",
    "r/README.md", "fortran/README.md", "cobol/README.md", "csharp/README.md",
    "java/README.md", "kotlin/README.md", "php/README.md", "swift/README.md",
    "vb/README.md", "docs/*.md", "docs/pages/*.md",
]
STRICT = (
    "docs/c-api.md", "r/README.md", "java/README.md", "csharp/README.md",
    "cobol/README.md", "swift/README.md", "php/README.md",
)
FUNCS = "docs/pages/functions.md"
NO_RELEASE = (FUNCS, "docs/pages/under-construction.md")
PREP = "<!-- package: in preparation -->"
PREP_PAGES = ("kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md")


def crate_functions(lib: str) -> list[str]:
    """Public functions re-exported at the crate root (lower-case names)."""
    names = []
    for body in re.findall(r"^pub use [a-z_]+::(\{[^}]*\}|\w+);", lib, re.MULTILINE):
        names += [n for n in re.findall(r"\w+", body) if n[0].islower()]
    return names


def norm(name: str, funcs: dict[str, str] | tuple[()]) -> str:
    """Compare names without case and without underscores; drop a Go New prefix."""
    n = re.sub(r"[^a-z0-9]", "", name.lower())
    return n[3:] if n not in funcs and n.startswith("new") and n[3:] in funcs else n


def plain_words(text: str) -> dict[str, str | None]:
    """Map each ### header name to its '**In plain words:**' paragraph."""
    out = {}
    head = r"^### +`?(\w+)[^\n]*\n(.*?)(?=^#{1,3} |\Z)"
    para = r"^\*\*In plain words:\*\*.*?(?=\n\s*\n|\Z)"
    for m in re.finditer(head, text, re.MULTILINE | re.DOTALL):
        p = re.search(para, m.group(2), re.MULTILINE | re.DOTALL)
        out[m.group(1)] = p.group(0).strip() if p else None
    return out


def _page_errs(path: str, text: str, fset: dict, ref: dict) -> list[str]:
    errs = []
    if LANGUAGES not in text.splitlines():
        errs.append(path + ": the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(path + ": the footer text is missing or changed")
    if path not in NO_RELEASE and "## Release notes" not in text:
        errs.append(path + ": the ## Release notes section is missing")
    body, _, tail = text.partition("\n" + TECH)
    if "\n## " in tail:
        errs.append(path + ": ## Technical notes is not the last section")
    errs += [f"{path}: banned text {w!r} outside {TECH}" for w in BANNED if w in body]
    if path in NO_RELEASE or (path in PREP_PAGES and PREP in text):
        return errs
    return errs + _doc_errs(path, text, fset, ref)


def _doc_errs(path: str, text: str, fset: dict, ref: dict) -> list[str]:
    errs = []
    heads = {norm(h, fset) for h in re.findall(r"^#+ +`?(\w+)", text, re.MULTILINE)}
    sect = {norm(h, fset) for h in re.findall(r"^### +`?(\w+)", text, re.MULTILINE)}
    if path in STRICT:  # a name in `code` words of the prose or a table also counts
        plain = re.sub(r"```.*?```", "", text, flags=re.DOTALL)
        for span in re.findall(r"`([^`\n]+)`", plain):
            heads |= {
                norm(w.removeprefix("rm_optimsmall_"), fset)
                for w in re.findall(r"\w+", span)
            }
    left = set()
    for line in re.findall(r"^Not in this language:(.*)$", text, re.MULTILINE):
        left |= {norm(t, fset) for t in re.findall(r"\w+", line)}
    for key, name in fset.items():
        if key in heads and key in ref and (key in sect or path not in STRICT):
            if ref[key] not in text:
                errs.append(f"{path}: plain words of {name} differ from {FUNCS}")
        elif key not in heads and key not in left:
            errs.append(f"{path}: function {name} is not documented and not in a "
                        "'Not in this language' line")
    return errs


def _func_errs(files: dict, fset: dict, ref: dict) -> list[str]:
    if FUNCS not in files:
        return [FUNCS + ": page is missing"]
    errs = []
    got = {norm(k, fset): v for k, v in plain_words(files[FUNCS]).items()}
    for key, name in fset.items():
        if key not in got:
            errs.append(f"{FUNCS}: no ### header for function {name}")
        elif not got[key]:
            errs.append(f"{FUNCS}: no In plain words paragraph for {name}")
        else:
            ref[key] = got[key]
    return errs


def check(files: dict, lib: str) -> list[str]:
    """files: path -> text. Returns a list of 'path: fault' strings."""
    fset = {norm(f, ()): f for f in crate_functions(lib)}
    full = fset.copy()
    if FUNCS in files:  # functions used by path (calibration, nnls) are not re-exported
        for name in plain_words(files[FUNCS]):
            full.setdefault(norm(name, ()), name)
    ref = {}
    errs = _func_errs(files, fset, ref)
    for path, text in sorted(files.items()):
        if MARKER in text:
            errs += _page_errs(path, text, full if path in STRICT else fset, ref)
    return errs


def self_test() -> None:
    """Run the built-in cases."""
    lib = "pub use error::Error;\npub use a::{f_one, g_two};\npub use b::h;\n"
    assert crate_functions(lib) == ["f_one", "g_two", "h"]
    tail = f"\n{LANGUAGES}\n\n## Release notes\n\nx\n\n{FOOTER}\n\n{MARKER}\n"
    fn = "# t\n" + "".join(
        f"\n### {n}\n\n**In plain words:** Answer for {n}.\n"
        for n in ("f_one", "g_two", "h"))
    good = {FUNCS: f"{fn}\n{LANGUAGES}\n\n{FOOTER}\n\n{MARKER}\n",
            "go/README.md": "# go\n\n### NewFOne\n\n"
            "**In plain words:** Answer for f_one.\n"
            "\n### GTwo\n\n**In plain words:** Answer for g_two.\n\n"
            "Not in this language: h\n" + tail}
    assert not check(good, lib), check(good, lib)

    def bad(path: str, old: str, new: str, word: str) -> None:
        files = good.copy()
        assert old in files[path], old
        files[path] = files[path].replace(old, new, 1)
        errs = check(files, lib)
        assert any(path in e and word in e for e in errs), (word, errs)

    bad(FUNCS, "### h\n", "### hh\n", "no ### header")
    bad(FUNCS, "**In plain words:** Answer for h.", "No words.",
        "plain words paragraph")
    bad("go/README.md", "Answer for f_one", "Other words", "differ")
    bad("go/README.md", "Not in this language: h", "", "not documented")
    bad("go/README.md", FOOTER, "---", "footer")
    bad("go/README.md", LANGUAGES, "**Languages:** none", "Languages")
    bad("go/README.md", "## Release notes", "## Notes", "Release notes")
    bad("go/README.md", "# go\n", "# go\n\nSee PLAN.md.\n", "banned")
    ok = good.copy()
    ok["go/README.md"] = good["go/README.md"].replace(
        "\n" + MARKER, f"\n{TECH}\n\nPLAN.md and mutants.\n\n{MARKER}")
    assert not check(ok, lib), check(ok, lib)
    # a language page in preparation needs no functions; without the line it does
    prep = good.copy()
    prep["kotlin/README.md"] = "# k\n\n" + PREP + "\n" + tail
    assert not check(prep, lib), check(prep, lib)
    prep["kotlin/README.md"] = "# k\n\n" + tail
    errs = check(prep, lib)
    assert any("kotlin/README.md" in e and "function" in e for e in errs), errs
    # a STRICT page: a name in `code` of the prose counts as documented
    strict = good.copy()
    strict["r/README.md"] = good["go/README.md"].replace(
        "Not in this language: h", "Also `h(x)` and `g_two`.")
    assert not check(strict, lib), check(strict, lib)
    strict["r/README.md"] = strict["r/README.md"].replace("`h(x)`", "h(x)")
    errs = check(strict, lib)
    assert any("r/README.md" in e and "function h" in e for e in errs), errs
    print("check_pages self-test: ok")


def main() -> None:
    """Check the pages, or run the self-test."""
    if "--self-test" in sys.argv:
        self_test()
        return
    root = Path(__file__).resolve().parent.parent
    files = {}
    for pat in PAGES:
        for p in root.glob(pat):
            files[p.relative_to(root).as_posix()] = p.read_text(encoding="utf-8")
    errs = check(files, (root / "src/lib.rs").read_text(encoding="utf-8"))
    for e in errs:
        print("check_pages:", e)
    if errs:
        sys.exit(1)
    print("check_pages: ok")


if __name__ == "__main__":
    main()
