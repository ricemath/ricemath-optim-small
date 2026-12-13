#!/usr/bin/env python3
"""Check the user pages: function sections, plain words, Languages line, footer, banned text.

Run: python3 tools/check_pages.py   or   python3 tools/check_pages.py --self-test
"""
import glob
import os
import re
import sys

B = "https://github.com/ricemath/ricemath-optim-small/blob/main/"
U = B + "docs/pages/under-construction.md#"
_L = [
    ("Rust", B + "README.md"), ("Go", B + "go/README.md"), ("Python", B + "python/README.md"),
    ("JavaScript and TypeScript", B + "wasm/js/README.md"), ("C", B + "docs/c-api.md"),
    ("R (under construction)", U + "r"), ("Perl", B + "docs/perl.md"),
    ("Java (under construction)", U + "java"), ("Ada (under construction)", U + "ada"),
    ("Kotlin (under construction)", U + "kotlin"), ("Fortran (under construction)", U + "fortran"),
    ("MATLAB and Octave", B + "docs/matlab.md"), ("C# and .NET (under construction)", U + "csharp"),
    ("Excel", B + "docs/excel.md"), ("PHP (under construction)", U + "php"),
    ("Swift (under construction)", U + "swift"), ("Visual Basic (under construction)", U + "vb"),
]
LANGUAGES = "**Languages:** " + " | ".join("[%s](%s)" % (n, u) for n, u in _L)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    "[MIT licence](" + B + "LICENSE-MIT) or the [Apache Licence 2.0](" + B + "LICENSE-APACHE), "
    "at your option."
)
MARKER = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
TECH = "## Technical notes"
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md",
         "docs/*.md", "docs/pages/*.md"]
FUNCS = "docs/pages/functions.md"
NO_RELEASE = (FUNCS, "docs/pages/under-construction.md")


def crate_functions(lib):
    """Public functions re-exported at the crate root (lower-case names)."""
    names = []
    for body in re.findall(r"^pub use [a-z_]+::(\{[^}]*\}|\w+);", lib, re.M):
        names += [n for n in re.findall(r"\w+", body) if n[0].islower()]
    return names


def norm(name, funcs):
    n = re.sub(r"[^a-z0-9]", "", name.lower())
    return n[3:] if n not in funcs and n.startswith("new") and n[3:] in funcs else n


def plain_words(text):
    """Map each ### header name to its '**In plain words:**' paragraph."""
    out = {}
    for m in re.finditer(r"^### +`?(\w+)[^\n]*\n(.*?)(?=^#{1,3} |\Z)", text, re.M | re.S):
        p = re.search(r"^\*\*In plain words:\*\*.*?(?=\n\s*\n|\Z)", m.group(2), re.M | re.S)
        out[m.group(1)] = p.group(0).strip() if p else None
    return out


def check(files, lib):
    """files: path -> text. Returns a list of 'path: fault' strings."""
    errs = []
    fset = {norm(f, ()): f for f in crate_functions(lib)}
    ref = {}
    if FUNCS not in files:
        errs.append(FUNCS + ": page is missing")
    else:
        got = {norm(k, fset): v for k, v in plain_words(files[FUNCS]).items()}
        for key, name in fset.items():
            if key not in got:
                errs.append("%s: no ### header for function %s" % (FUNCS, name))
            elif not got[key]:
                errs.append("%s: no In plain words paragraph for %s" % (FUNCS, name))
            else:
                ref[key] = got[key]
    for path, text in sorted(files.items()):
        if MARKER not in text:
            continue
        if LANGUAGES not in text.splitlines():
            errs.append(path + ": the Languages line is missing or changed")
        if FOOTER not in text:
            errs.append(path + ": the footer text is missing or changed")
        if path not in NO_RELEASE and "## Release notes" not in text:
            errs.append(path + ": the ## Release notes section is missing")
        body, _, tail = text.partition("\n" + TECH)
        if "\n## " in tail:
            errs.append(path + ": ## Technical notes is not the last section")
        for word in BANNED:
            if word in body:
                errs.append("%s: banned text %r outside %s" % (path, word, TECH))
        if path in NO_RELEASE:
            continue
        heads = {norm(h, fset) for h in re.findall(r"^#+ +`?(\w+)", text, re.M)}
        left = set()
        for line in re.findall(r"^Not in this language:(.*)$", text, re.M):
            left |= {norm(t, fset) for t in re.findall(r"\w+", line)}
        for key, name in fset.items():
            if key in heads and key in ref:
                if ref[key] not in text:
                    errs.append("%s: plain words of %s differ from %s" % (path, name, FUNCS))
            elif key not in heads and key not in left:
                errs.append("%s: function %s is not documented and not in a "
                            "'Not in this language' line" % (path, name))
    return errs


def self_test():
    lib = "pub use error::Error;\npub use a::{f_one, g_two};\npub use b::h;\n"
    assert crate_functions(lib) == ["f_one", "g_two", "h"]
    tail = "\n%s\n\n## Release notes\n\nx\n\n%s\n\n%s\n" % (LANGUAGES, FOOTER, MARKER)
    fn = "# t\n" + "".join(
        "\n### %s\n\n**In plain words:** Answer for %s.\n" % (n, n) for n in ("f_one", "g_two", "h"))
    good = {FUNCS: fn + "\n%s\n\n%s\n\n%s\n" % (LANGUAGES, FOOTER, MARKER),
            "go/README.md": "# go\n\n### NewFOne\n\n**In plain words:** Answer for f_one.\n"
            "\n### GTwo\n\n**In plain words:** Answer for g_two.\n\n"
            "Not in this language: h\n" + tail}
    assert check(good, lib) == [], check(good, lib)

    def bad(path, old, new, word):
        files = dict(good)
        assert old in files[path], old
        files[path] = files[path].replace(old, new, 1)
        errs = check(files, lib)
        assert any(path in e and word in e for e in errs), (word, errs)

    bad(FUNCS, "### h\n", "### hh\n", "no ### header")
    bad(FUNCS, "**In plain words:** Answer for h.", "No words.", "plain words paragraph")
    bad("go/README.md", "Answer for f_one", "Other words", "differ")
    bad("go/README.md", "Not in this language: h", "", "not documented")
    bad("go/README.md", FOOTER, "---", "footer")
    bad("go/README.md", LANGUAGES, "**Languages:** none", "Languages")
    bad("go/README.md", "## Release notes", "## Notes", "Release notes")
    bad("go/README.md", "# go\n", "# go\n\nSee PLAN.md.\n", "banned")
    ok = dict(good)
    ok["go/README.md"] = good["go/README.md"].replace(
        "\n" + MARKER, "\n%s\n\nPLAN.md and mutants.\n\n%s" % (TECH, MARKER))
    assert check(ok, lib) == [], check(ok, lib)
    print("check_pages self-test: ok")


def main():
    if "--self-test" in sys.argv:
        return self_test()
    root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    files = {}
    for pat in PAGES:
        for p in glob.glob(os.path.join(root, pat)):
            with open(p, encoding="utf-8") as fh:
                files[os.path.relpath(p, root).replace(os.sep, "/")] = fh.read()
    with open(os.path.join(root, "src/lib.rs"), encoding="utf-8") as fh:
        errs = check(files, fh.read())
    for e in errs:
        print("check_pages:", e)
    if errs:
        sys.exit(1)
    print("check_pages: ok")


if __name__ == "__main__":
    main()
