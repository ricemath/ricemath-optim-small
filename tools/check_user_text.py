"""Check that the text a user reads has no work-process words.

Scans the pages a user reads: README.md, CHANGELOG.md, */README.md, docs/*.md,
docs/pages/, docs/guide/, docs/validation/, the citation fields of spec/ and the
doc comments of src/. It does not read cobol/, code blocks, PROVENANCE.md, PLAN.md,
docs/planning/, docs/expansion/ or docs/sources/: those names are real COBOL names.

Fails, with file and line, on:
  - "plan row" or "plan rows";
  - a task name: OPTIM- followed by at least three more capitalised words joined by "-";
  - "Row " or "task " before a task name that starts with OPTIM-.

Run: python3 -I tools/check_user_text.py          (checks the repository, then the self-test)
     python3 -I tools/check_user_text.py --self-test
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Work notes in docs/*.md that no page links to. They are not scanned, each with a reason.
UNLINKED_WORK_NOTES: set[str] = set()  # none yet: every docs/*.md file is a page or is scanned

PATTERNS = [
    (re.compile(r"\bplan rows?\b", re.IGNORECASE), "plan row"),
    (re.compile(r"\bOPTIM(?:-[A-Z0-9]+){3,}"), "task name"),
    (re.compile(r"\b(?:Row|[Tt]ask) +`?OPTIM-"), "Row or task before a task name"),
]

CITATION = re.compile(r"^\s*(?:-\s+)?(?:source|via|read|locator|note):")
DOC_COMMENT = re.compile(r"^\s*(?://!|///)\s?(.*)$")
FENCE = re.compile(r"^\s*(```|~~~)")


def page_files() -> list[pathlib.Path]:
    """Return the page files a user reads."""
    files = [ROOT / "README.md", ROOT / "CHANGELOG.md"]
    files += sorted(ROOT.glob("*/README.md"))
    files += sorted((ROOT / "docs").glob("*.md"))
    for sub in ("docs/pages", "docs/guide", "docs/validation"):
        files += sorted((ROOT / sub).rglob("*.md")) if (ROOT / sub).is_dir() else []
    return [f for f in files if f.is_file()]


def markdown_lines(path: pathlib.Path) -> list[tuple[int, str]]:
    """Return (line_no, text) for lines outside fenced code blocks."""
    out: list[tuple[int, str]] = []
    in_code = False
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if FENCE.match(line):
            in_code = not in_code
            continue
        if not in_code:
            out.append((n, line))
    return out


def spec_lines(path: pathlib.Path) -> list[tuple[int, str]]:
    """Return (line_no, text) for citation fields of a spec file."""
    out: list[tuple[int, str]] = []
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if CITATION.match(line):
            out.append((n, line))
    return out


def src_lines(path: pathlib.Path) -> list[tuple[int, str]]:
    """Return (line_no, text) for doc comments outside fenced code blocks."""
    out: list[tuple[int, str]] = []
    in_code = False
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        m = DOC_COMMENT.match(line)
        if not m:
            continue
        text = m.group(1)
        if FENCE.match(text):
            in_code = not in_code
            continue
        if not in_code:
            out.append((n, text))
    return out


def findings_in(lines: list[tuple[int, str]]) -> list[tuple[int, str, str]]:
    """Return (line_no, label, text) for each line that matches a banned pattern."""
    out: list[tuple[int, str, str]] = []
    for n, text in lines:
        for pattern, label in PATTERNS:
            if pattern.search(text):
                out.append((n, label, text.strip()))
    return out


def check_repo() -> list[str]:
    """Return one message per finding in the repository."""
    problems: list[str] = []
    for path in page_files():
        if path.name in UNLINKED_WORK_NOTES:
            continue
        for n, label, text in findings_in(markdown_lines(path)):
            problems.append(f"{path.relative_to(ROOT)}:{n}: {label}: {text}")
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        for n, label, text in findings_in(spec_lines(path)):
            problems.append(f"{path.relative_to(ROOT)}:{n}: {label}: {text}")
    for path in sorted((ROOT / "src").rglob("*.rs")):
        for n, label, text in findings_in(src_lines(path)):
            problems.append(f"{path.relative_to(ROOT)}:{n}: {label}: {text}")
    return problems


def self_test() -> bool:
    """Check that the patterns fail on banned words and pass on COBOL names."""
    failures: list[str] = []

    def expect(text: str, *, should_fail: bool) -> None:
        hit = findings_in([(1, text)])
        if bool(hit) != should_fail:
            verb = "fail" if should_fail else "pass"
            failures.append(f"self-test: {text!r} should {verb}")

    expect("The check reads each plan row.", should_fail=True)
    expect("Each plan rows entry is listed.", should_fail=True)
    expect("Task OPTIM-CALIBRATION-CURVES-RS states this.", should_fail=True)
    expect("Row `OPTIM-HESSIAN-FD` writes this module.", should_fail=True)
    expect("The COBOL name RM-ACCT-OK is a file name.", should_fail=False)
    expect("The module is documented in the README.", should_fail=False)
    expect("The name OPTIM-HESSIAN-FD is short.", should_fail=False)

    if failures:
        for f in failures:
            print(f, file=sys.stderr)
        return False
    return True


def main() -> int:
    """Run the self-test, then the repository check."""
    if "--self-test" in sys.argv[1:]:
        return 0 if self_test() else 1
    if not self_test():
        return 1
    problems = check_repo()
    for p in problems:
        print(p, file=sys.stderr)
    if problems:
        print(f"check_user_text: {len(problems)} internal word(s) in user text", file=sys.stderr)
        return 1
    print("check_user_text: user text has no internal words")
    return 0


if __name__ == "__main__":
    sys.exit(main())
