"""Check that each language folder has each function of the C header.

Usage: check_language_functions.py [--write | --self-test | --exports LIBRARY.so]
docs/language-coverage.md has the exceptions: a table with rows `| language | function | reason |`.
The function may be a pattern (`*_u`). A reason such as "later" is refused.
tools/language_gaps/LANGUAGE.txt lists unwritten functions, one sorted name per line.
Lists only become shorter: --write updates only changed languages and removes empty files.
When the folder does not exist, --write creates it from the absent functions.
--exports compares the header with the names in the compiled C library.
"""

import re
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from fnmatch import fnmatch
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TABLE = "docs/language-coverage.md"
GAPS = "tools/language_gaps"
GAP_HEADER = (
    "# Functions of the C header that this language does not have yet."
    " Write them; add no line.\n"
)
LANGUAGES = {  # folder: the endings of its source files
    "wasm": (".rs", ".js", ".ts", ".mjs"),
    "python": (".py", ".pyi", ".rs"),
    "go": (".go",),
    "ada": (".ads", ".adb"),
    "r": (".R", ".r", ".c"),
    "java": (".java",),
    "csharp": (".cs",),
    "fortran": (".f90", ".F90", ".inc"),
    "cobol": (".cpy", ".cob", ".cbl", ".md"),
    "perl": (".pm", ".pl"),
    "matlab": (".m", ".c"),
    "excel": (".ts", ".js", ".mjs", ".json"),
    "excel-xll": (".c", ".h", ".rs"),
}
SKIP = re.compile(
    r"(^|/)(tests?|t|examples?|package-tests|target|node_modules|build|obj|man)/"
)
TEST = re.compile(r"_test\.go$|Test\.java$|(^|/)test_|\.test\.")
NAME = re.compile(r"\b(rm_\w+)\s*\(")
WORD = re.compile(r"[A-Za-z0-9_]+")
HELPER = re.compile(
    r"((status|detail|note|error)_?(message|text|name|kind|kind_name)|status|abi_version"
    r"|settings_(align|size|apply_env\w*)|(scratch|work)_len\w*|last_error\w*)$"
)
ENDINGS = {
    "_u": ("u", "uncertain", "uncertainty", "withuncertainty", "measured"),
    "_propagate": ("propagate", "propagated", "p"),
    "_f32": ("f32", "float32", "single", "f"),
}
BAD_REASON = re.compile(
    r"not written|to ?do|tbd|later|missing|not done|under construction", re.IGNORECASE
)
Row = tuple[str, str, str]


def plain(name: str) -> str:
    """Return a name in lower case without underscores."""
    return name.lower().replace("_", "")


def c_names(root: Path) -> set[str]:
    """Return the names of the functions in the C headers."""
    found: set[str] = set()
    for path in root.glob("capi/include/*.h"):
        text = path.read_text(encoding="utf-8")
        text = re.sub(
            r"/\*.*?\*/|//[^\n]*|^\s*#.*?$", " ", text, flags=re.DOTALL | re.MULTILINE
        )
        found |= set(NAME.findall(text))
    return found


def functions(root: Path) -> list[str]:
    """Return the functions without the common start of their C names and without helpers."""
    parts = [name.split("_")[1:] for name in c_names(root)]
    own = {
        plain(p.stem.removesuffix("_uncertain")) for p in root.glob("capi/include/*.h")
    }
    own |= {name.removeprefix("ricemath") for name in own}
    for pieces in parts:  # the start `rm_LIBRARY_`, where LIBRARY can have underscores
        size = next(
            (i for i in (3, 2, 1) if "".join(pieces[:i]) in own and len(pieces) > i), 0
        )
        del pieces[:size]
    while parts:  # another start that nine of ten names have
        first, count = Counter(p[0] for p in parts).most_common(1)[0]
        if count < max(0.9 * len(parts), 3):
            break
        parts = [p[1:] if p[0] == first and len(p) > 1 else p for p in parts]
    return sorted({n for p in parts if not HELPER.fullmatch(n := "_".join(p))})


def spellings(name: str) -> set[str]:
    """Return the names that another language can have for a function."""
    out = {""}
    again = True
    while again:
        again = False
        for ending, words in ENDINGS.items():
            if name.endswith(ending):
                name, again = name.removesuffix(ending), True
                out = {word + rest for word in words for rest in out}
    return {plain(name) + rest for rest in out}


def names(root: Path, language: str) -> set[str]:
    """Return the names in the sources of a language, also without the start of the C name."""
    found: set[str] = set()
    folder = root / language
    for path in folder.rglob("*"):
        name = str(path.relative_to(folder))
        if (
            path.suffix not in LANGUAGES[language]
            or SKIP.search(name)
            or TEST.search(name)
        ):
            continue
        for word in {
            path.stem,
            *WORD.findall(path.read_text(encoding="utf-8", errors="replace")),
        }:
            pieces = word.split("_")
            found |= {plain("_".join(pieces[i:])) for i in range(min(len(pieces), 6))}
    return found


def exceptions(root: Path) -> list[Row]:
    """Return the rows of the table of exceptions."""
    path = root / TABLE
    text = path.read_text(encoding="utf-8") if path.is_file() else ""
    rows = [
        [c.strip(" `") for c in x.strip("| ").split("|", 2)] for x in text.splitlines()
    ]
    return [(r[0], r[1], r[2]) for r in rows if len(r) == 3 and r[0] in LANGUAGES]


def absent(all_names: list[str], have: dict[str, set[str]]) -> set[tuple[str, str]]:
    """Return each language with each function that it does not have."""
    return {
        (x, n)
        for x, there in have.items()
        for n in all_names
        if not spellings(n) & there
    }


def check(
    lost: set[tuple[str, str]], rows: list[Row], gaps: set[tuple[str, str]]
) -> list[str]:
    """Return the functions with no reason and no gap line, and the lines that are wrong."""
    out = [
        f"{x}: {f}: this is no reason: {why}"
        for x, f, why in rows
        if BAD_REASON.search(why)
    ]
    excused = {
        (x, n) for x, n in lost if any(x == r[0] and fnmatch(n, r[1]) for r in rows)
    }
    out += [f"{x}: {n} is absent" for x, n in sorted(lost - excused - gaps)]
    out += [
        f"{x}: {n} is there: run --write" for x, n in sorted(gaps - (lost - excused))
    ]
    unused = [
        r for r in rows if not any(x == r[0] and fnmatch(n, r[1]) for x, n in lost)
    ]
    return out + [f"{r[0]}: {r[1]}: the exception is not necessary" for r in unused]


def read_gaps(path: Path) -> set[tuple[str, str]]:
    """Read one sorted function list per known language; reject legacy and malformed files."""
    if path.with_suffix(".txt").exists():
        sys.exit(
            "tools/language_gaps.txt is obsolete: take the base version, then run "
            "`git rm tools/language_gaps.txt` and "
            "`python3 -I tools/check_language_functions.py --write`"
        )
    if not path.exists():
        return set()
    found: set[tuple[str, str]] = set()
    for file in sorted(path.iterdir()):
        if file.suffix != ".txt" or file.stem not in LANGUAGES or not file.is_file():
            sys.exit(f"{file}: unknown language gap file")
        lines = file.read_text(encoding="utf-8").splitlines()
        if not lines or lines[0] != GAP_HEADER.rstrip("\n"):
            sys.exit(f"{file}: invalid gap header")
        entries = lines[1:]
        if entries != sorted(set(entries)) or any(
            not WORD.fullmatch(n) for n in entries
        ):
            sys.exit(f"{file}: expected unique sorted function names, one per line")
        found.update((file.stem, name) for name in entries)
    return found


def write_gaps(path: Path, lost: set[tuple[str, str]], rows: list[Row]) -> None:
    """Write only changed language lists; existing lists only become shorter."""
    previous = read_gaps(path)
    now = {
        (x, n) for x, n in lost if not any(x == r[0] and fnmatch(n, r[1]) for r in rows)
    }
    if path.exists():
        now &= previous
    path.mkdir(parents=True, exist_ok=True)
    for language in LANGUAGES:
        file = path / f"{language}.txt"
        entries = sorted(n for x, n in now if x == language)
        if not entries:
            if file.exists():
                file.unlink()
        elif {(language, n) for n in entries} != {
            pair for pair in previous if pair[0] == language
        }:
            file.write_text(
                GAP_HEADER + "".join(n + "\n" for n in entries), encoding="utf-8"
            )


def self_test(all_names: list[str], have: dict[str, set[str]]) -> list[str]:
    """Take one function away from each language; the check must name it."""
    test_gap_files()
    test_gap_errors()
    test_gap_merge()
    print("self-test: gap files, strict validation, independent language merge: good")
    out = []
    for language, there in have.items():
        name = next((n for n in all_names if spellings(n) & there), None)
        if name is None:
            out.append(f"self-test: {language}: no function was found")
            continue
        lost = absent(all_names, {language: there - spellings(name)})
        if f"{language}: {name} is absent" not in check(lost, [], set()):
            out.append(
                f"self-test: {language}: the absent function {name} was not found"
            )
    return out


def test_gap_files() -> None:
    """Given two languages missing one function, write two sorted files without adding gaps."""
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        path = root / "language_gaps"
        for language in ("go", "java"):
            (root / language).mkdir()
        (root / "java/Api.java").write_text("brent_min", encoding="utf-8")
        original = absent(
            ["golden", "brent_min"], {x: names(root, x) for x in ("go", "java")}
        )
        assert original == {("go", "golden"), ("java", "golden"), ("go", "brent_min")}
        write_gaps(path, original, [])
        assert read_gaps(path) == original
        assert sorted(p.name for p in path.iterdir()) == ["go.txt", "java.txt"]
        assert (path / "go.txt").read_text().splitlines()[1:] == ["brent_min", "golden"]
        write_gaps(path, original | {("go", "powell"), ("ada", "golden")}, [])
        assert read_gaps(path) == original
        java = path / "java.txt"
        java.write_bytes(java.read_bytes().replace(b"\n", b"\r\n"))
        before = java.read_bytes(), java.stat().st_mtime_ns
        (root / "go/api.go").write_text("func golden() {}", encoding="utf-8")
        lost = absent(
            ["golden", "brent_min"], {x: names(root, x) for x in ("go", "java")}
        )
        assert lost == original - {("go", "golden")}
        assert "go: golden is there: run --write" in check(lost, [], original)
        write_gaps(path, lost, [])
        assert read_gaps(path) == lost
        assert (java.read_bytes(), java.stat().st_mtime_ns) == before
        write_gaps(path, lost, [("go", "brent_min", "another API")])
        assert not (path / "go.txt").exists()
        write_gaps(path, set(), [])
        assert not list(path.iterdir())
        write_gaps(path, original, [])
        assert not list(path.iterdir())


def test_gap_errors() -> None:
    """Given invalid gap files, both reading and writing reject them before mutation."""
    with tempfile.TemporaryDirectory() as temp:
        path = Path(temp) / "language_gaps"
        path.mkdir()
        for filename, text in (
            ("unknown.txt", "golden\n"),
            ("go.md", "golden\n"),
            ("go.txt", "wrong header\n"),
            ("go.txt", GAP_HEADER + "golden: java\n"),
            ("go.txt", GAP_HEADER + "golden\ngolden\n"),
            ("go.txt", GAP_HEADER + "golden\nbrent_min\n"),
        ):
            bad = path / filename
            bad.write_text(text, encoding="utf-8")
            for operation in (
                lambda: read_gaps(path),
                lambda: write_gaps(path, set(), []),
            ):
                message = ""
                try:
                    operation()
                except SystemExit as error:
                    message = str(error)
                assert filename in message
            assert bad.read_text(encoding="utf-8") == text
            bad.unlink()
        old = path.with_suffix(".txt")
        old.write_text("golden: go java\n", encoding="utf-8")
        for operation in (lambda: read_gaps(path), lambda: write_gaps(path, set(), [])):
            message = ""
            try:
                operation()
            except SystemExit as error:
                message = str(error)
            assert "git rm tools/language_gaps.txt" in message
            assert "python3 -I tools/check_language_functions.py --write" in message


def gap_git(root: Path, script: str) -> str:
    """Run a fixed self-test script only in the temporary repository."""
    return subprocess.run(
        ["/bin/sh", "-eu"],
        input=script,
        cwd=root,
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    ).stdout


def test_gap_merge() -> None:
    """Given independent language completions, git merges their deletions without conflict."""
    if shutil.which("git") is None:
        print("self-test: skip gap merge: git is absent")
        return
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        path = root / "tools/language_gaps"
        original = {("go", "golden"), ("java", "golden")}
        write_gaps(path, original, [])
        gap_git(
            root,
            """
git init --initial-branch=initial
git config user.name 'Gap test'
git config user.email gap@example.invalid
git config commit.gpgsign false
git config core.hooksPath /dev/null
git add tools
git commit -m 'Initial gaps'
git checkout -b first
""",
        )
        write_gaps(path, original - {("go", "golden")}, [])
        gap_git(
            root,
            """
git add -u
git commit -m 'Complete Go function'
git checkout -b second initial
""",
        )
        write_gaps(path, original - {("java", "golden")}, [])
        gap_git(
            root,
            """
git add -u
git commit -m 'Complete Java function'
git merge --no-edit first
""",
        )
        assert not read_gaps(path)
        assert not gap_git(root, "git status --porcelain")


def dynamic_symbols(data: bytes) -> set[str]:
    """Return the defined dynamic symbol names of a 64-bit little-endian ELF file."""
    if data[:4] != b"\x7fELF" or data[4] != 2 or data[5] != 1:
        sys.exit("the library is not a 64-bit little-endian ELF file")
    shoff, shentsize, shnum = (
        int.from_bytes(data[o : o + n], "little")
        for o, n in ((0x28, 8), (0x3A, 2), (0x3C, 2))
    )
    sections = []
    for i in range(shnum):
        head = data[shoff + i * shentsize : shoff + (i + 1) * shentsize]
        sections.append(
            [
                int.from_bytes(head[o : o + n], "little")
                for o, n in ((4, 4), (24, 8), (32, 8), (40, 4), (56, 8))
            ]
        )
    out: set[str] = set()
    for kind, offset, size, link, entry in sections:
        if kind != 11:  # SHT_DYNSYM
            continue
        strings = sections[link][1]
        for pos in range(offset, offset + size, entry):
            name = int.from_bytes(data[pos : pos + 4], "little")
            index = int.from_bytes(data[pos + 6 : pos + 8], "little")
            if index:  # defined symbol
                end = data.index(b"\0", strings + name)
                out.add(data[strings + name : end].decode("ascii", "replace"))
    return out


def exports(root: Path, library: str) -> list[str]:
    """Compare the names in the header with the names in the compiled library."""
    there = {
        n for n in dynamic_symbols(Path(library).read_bytes()) if n.startswith("rm_")
    }
    want = c_names(root)
    out = [f"{n} is in the header and not in the library" for n in sorted(want - there)]
    return out + [
        f"{n} is in the library and not in the header" for n in sorted(there - want)
    ]


def main() -> None:
    """Run the check that the arguments name."""
    all_names, rows, gap_file = functions(ROOT), exceptions(ROOT), ROOT / GAPS
    if not all_names:
        sys.exit("no function in capi/include/")
    have = {x: names(ROOT, x) for x in LANGUAGES if (ROOT / x).is_dir()}
    mode = sys.argv[1] if sys.argv[1:] else ""
    if mode == "--exports":
        errors = exports(ROOT, sys.argv[2])
    elif mode == "--self-test":
        errors = self_test(all_names, have)
    else:
        lost = absent(all_names, have)
        if mode == "--write":
            write_gaps(gap_file, lost, rows)
        errors = check(lost, rows, read_gaps(gap_file))
    if errors:
        sys.exit("\n".join(errors))
    print(f"languages: good, {len(all_names)} functions, {len(have)} languages")


if __name__ == "__main__":
    main()
