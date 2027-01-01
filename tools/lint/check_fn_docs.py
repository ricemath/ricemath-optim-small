"""Require Usage, Examples, See also, and Result Errors sections on public functions.

Run with python3 -I tools/lint/check_fn_docs.py to scan src/**/*.rs.
--stdin checks one Rust source from standard input (used by the Rust CLI tests).
This checks explicit pub function declarations, including const/async/unsafe/extern
qualifiers and methods, not restricted visibility or implicit trait methods.
It is a lexical check, not a Rust macro expander or a return-type alias resolver.
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
TOKEN = re.compile(
    r'//[^\n]*|/\*|(?:br|cr|r)(?P<hashes>\#*)"(.*?)"(?P=hashes)'
    r'|(?:b|c)?"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\'',
    re.DOTALL,
)
PUBLIC_FN = re.compile(
    r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+\w+\s*",
)
RETURN_RESULT = re.compile(r"\s*->\s*(?:::)?(?:\w+\s*::\s*)*Result\b")


def mask_noncode(source: str) -> str:
    """Blank comments and literals without changing offsets or line numbers."""
    masked = list(source)
    position = 0
    while match := TOKEN.search(source, position):
        end = match.end()
        if match.group() == "/*":
            depth = 1
            for delimiter in re.finditer(r"/\*|\*/", source[end:]):
                depth += 1 if delimiter.group() == "/*" else -1
                if depth == 0:
                    end += delimiter.end()
                    break
            else:
                end = len(source)
        for index in range(match.start(), end):
            if masked[index] != "\n":
                masked[index] = " "
        position = end
    return "".join(masked)


def after_group(code: str, start: int, opening: str, closing: str) -> int:
    """Skip a balanced parameter or generic group, treating arrow > as punctuation."""
    depth = 0
    for index in range(start, len(code)):
        char = code[index]
        if char == opening:
            depth += 1
        elif char == closing and not (closing == ">" and code[index - 1] == "-"):
            depth -= 1
            if depth == 0:
                return index + 1
    return len(code)


def attached_docs(source: str, code: str, position: int) -> list[str]:
    """Collect the preceding /// block across whitespace and item attributes."""
    lines = source[:position].splitlines()
    code_lines = code[:position].splitlines()
    docs = []
    brackets = 0
    for line, code_line in reversed(list(zip(lines, code_lines, strict=True))):
        stripped = line.strip()
        if brackets or code_line.strip().endswith("]"):
            brackets += code_line.count("]") - code_line.count("[")
            continue
        if stripped.startswith("///") and not stripped.startswith("////"):
            docs.append(stripped[3:].strip())
        elif stripped or docs:
            break
    return list(reversed(docs))


def sections(docs: list[str]) -> set[str]:
    """Find exact Markdown section headings outside fenced code examples."""
    found = set()
    fence = ""
    for line in docs:
        marker = re.match(r"(`{3,}|~{3,})", line)
        if marker:
            run = marker.group()
            if not fence:
                fence = run
            elif run[0] == fence[0] and len(run) >= len(fence):
                fence = ""
        elif not fence:
            found.add(line)
    return found


def check(source: str, name: str) -> list[str]:
    """Return file:line diagnostics for public functions missing required sections."""
    code = mask_noncode(source)
    errors = []
    for match in PUBLIC_FN.finditer(code):
        required = ["# Usage", "# Examples", "# See also"]
        # Read the outer return type after generics and the parameter list.
        position = match.end()
        if code[position:position + 1] == "<":
            position = after_group(code, position, "<", ">")
        position += len(code[position:]) - len(code[position:].lstrip())
        position = after_group(code, position, "(", ")")
        if RETURN_RESULT.match(code, position):
            required.append("# Errors")
        headings = sections(attached_docs(source, code, match.start()))
        missing = [heading for heading in required if heading not in headings]
        if missing:
            line = source.count("\n", 0, match.start()) + 1
            errors.append(f"{name}:{line}: missing {', '.join(missing)}")
    return errors


def main() -> int:
    """Check crate source files or stdin, printing every failure and returning status."""
    if sys.argv[1:] == ["--stdin"]:
        errors = check(sys.stdin.read(), "<stdin>")
    else:
        errors = []
        for path in sorted((ROOT / "src").rglob("*.rs")):
            # Generated forms inherit their documentation from the plain functions.
            if "generated" in path.relative_to(ROOT / "src").parts:
                continue
            errors.extend(check(path.read_text(encoding="utf-8"), str(path.relative_to(ROOT))))
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("check_fn_docs: public function sections ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
