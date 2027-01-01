# Rule: in the files of tools/exact_scope.txt an exact number is a fraction of two integers
# (`1.0 / 3.0`), never rounded decimal text. A decimal literal passes when its value is an
# integer or has a power of two as denominator, or when it has a mark:
#   // cited: <source>             a measured, fitted or chosen number (this line)
#   // cited-begin: <source> ... // cited-end     the same for a block of lines
#   // exact-ok: <reason>          a tolerance or a limit of an algorithm (this line)
#   // exact-ok-begin: <reason> ... // exact-ok-end   a table of constants with their formula
# A mark with no text after the colon stops the check. Only code before `#[cfg(test)]` is read.
"""Check that decimal literals in the scope files are exact or marked."""

import string
import sys
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
IDENT = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_"
LETTERS = IDENT[:52] + "_"
DIGITS = string.digits
POINT_MARKS = ("cited:", "exact-ok:")
BEGIN_MARKS = ("cited-begin:", "exact-ok-begin:")
END_MARKS = ("cited-end", "exact-ok-end")


def skip_string(text: str, i: int, line: int) -> tuple[int, int]:
    """Return the index after a string that starts after the quote at i."""
    n = len(text)
    while i < n and text[i] != '"':
        if text[i] == "\\":
            i += 1
        if i < n and text[i] == "\n":
            line += 1
        i += 1
    return i + 1, line


def skip_raw(text: str, i: int, line: int) -> tuple[int, int]:
    """Return the index after a raw string whose hashes start at i."""
    hashes = 0
    while text[i] == "#":
        hashes += 1
        i += 1
    end = text.find('"' + "#" * hashes, i + 1)
    end = len(text) if end < 0 else end + 1 + hashes
    return end, line + text.count("\n", i, end)


def skip_block(text: str, i: int, line: int) -> tuple[int, int]:
    """Return the index after a nested block comment that starts at i."""
    depth = 0
    n = len(text)
    while i < n:
        if text.startswith("/*", i):
            depth += 1
            i += 2
        elif text.startswith("*/", i):
            depth -= 1
            i += 2
            if depth == 0:
                break
        else:
            line += text[i] == "\n"
            i += 1
    return i, line


def skip_char(text: str, i: int) -> int:
    """Return the index after a char literal or a lifetime that starts at i."""
    if text[i + 1 : i + 2] == "\\":
        end = text.find("'", i + 2)
        return len(text) if end < 0 else end + 1
    if text[i + 2 : i + 3] == "'":
        return i + 3
    return i + 1


def skip_digits(text: str, j: int) -> int:
    """Return the index after the digits and underscores from j."""
    while j < len(text) and (text[j] in DIGITS or text[j] == "_"):
        j += 1
    return j


def skip_exponent(text: str, j: int) -> int:
    """Return the index after an exponent at j, or j when there is none."""
    k = j + 1 if text[j : j + 1] in ("e", "E") else j
    if k > j and text[k : k + 1] in ("+", "-"):
        k += 1
    if k > j and text[k : k + 1] in tuple(DIGITS):
        return skip_digits(text, k)
    return j


def scan_number(text: str, i: int) -> tuple[int, str]:
    """Return the end index and the text of a decimal literal ('' if not decimal)."""
    n = len(text)
    if text[i] == "0" and text[i + 1 : i + 2] in ("x", "o", "b"):
        j = i + 2
        while j < n and text[j] in IDENT:
            j += 1
        return j, ""
    j = skip_digits(text, i)
    nxt = text[j + 1 : j + 2]
    point = text[j : j + 1] == "." and nxt != "." and nxt not in LETTERS
    if point:
        j = skip_digits(text, j + 1)
    k = skip_exponent(text, j)
    decimal = point or k > j
    s = j = k
    while j < n and text[j] in IDENT:
        j += 1
    suffix = text[s:j]
    decimal = decimal or suffix in ("f32", "f64")
    return j, (text[i:s] + suffix) if decimal else ""


def literal_value(token: str) -> Fraction:
    """Return the exact value of a decimal literal."""
    body = token.replace("_", "")
    for suffix in ("f32", "f64"):
        if body.endswith(suffix):
            body = body[:-3]
    return Fraction(body)


def is_exact(value: Fraction) -> bool:
    """Return True when the denominator of value is a power of two."""
    d = value.denominator
    return d & (d - 1) == 0


def cut_tests(text: str) -> str:
    """Return the text before the first `#[cfg(test)]` line."""
    lines = text.split("\n")
    for idx, row in enumerate(lines):
        if row.strip() == "#[cfg(test)]":
            return "\n".join(lines[:idx]) + "\n"
    return text


def skip_word(text: str, i: int, line: int) -> tuple[int, int]:
    """Return the index after a word or raw string that starts at i."""
    j = i
    while j < len(text) and text[j] in IDENT:
        j += 1
    if text[i:j] in ("r", "br") and text[j : j + 1] in ('"', "#"):
        return skip_raw(text, j, line)
    return j, line


def skip_digit_run(text: str, i: int, lits: list[tuple[int, str]], line: int) -> int:
    """Return the index after a number at i; add it to lits when it is decimal."""
    before = text[max(0, i - 2) : i]
    if before.endswith(".") and before != "..":
        j = i
        while j < len(text) and text[j] in DIGITS:
            j += 1
        return j
    end, token = scan_number(text, i)
    if token:
        lits.append((line, token))
    return end


def scan(text: str) -> tuple[list[tuple[int, str]], dict[int, str]]:
    """Return the decimal literals (line, token) and the `//` comments by line."""
    text = cut_tests(text)
    lits: list[tuple[int, str]] = []
    comments: dict[int, str] = {}
    i, line, n = 0, 1, len(text)
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            end = text.find("\n", i)
            end = n if end < 0 else end
            comments[line] = text[i + 2 : end]
            i = end
        elif text.startswith("/*", i):
            i, line = skip_block(text, i, line)
        elif c == '"':
            i, line = skip_string(text, i + 1, line)
        elif c == "'":
            i = skip_char(text, i)
        elif c in LETTERS:
            i, line = skip_word(text, i, line)
        elif c in DIGITS:
            i = skip_digit_run(text, i, lits, line)
        else:
            line += c == "\n"
            i += 1
    return lits, comments


def marked_lines(comments: dict[int, str], errors: list[str], name: str) -> set[int]:
    """Return the lines that a mark covers; add an error for an empty mark."""
    covered: set[int] = set()
    open_block = False
    for line in sorted(comments):
        text = comments[line].strip()
        for mark in POINT_MARKS + BEGIN_MARKS:
            if text.startswith(mark):
                if not text[len(mark) :].strip():
                    errors.append(f"{name}:{line}: mark {mark} has no text")
                elif mark in POINT_MARKS:
                    covered.add(line)
                else:
                    open_block = True
        if text.startswith(END_MARKS):
            open_block = False
        if open_block:
            covered.add(line)
    return covered


def block_lines(text: str, comments: dict[int, str]) -> set[int]:
    """Return every line between a begin mark and an end mark."""
    covered: set[int] = set()
    state = False
    for line in range(1, text.count("\n") + 2):
        c = comments.get(line, "").strip()
        if c.startswith(BEGIN_MARKS):
            state = True
        if state:
            covered.add(line)
        if c.startswith(END_MARKS):
            state = False
    return covered


def check_text(text: str, name: str) -> list[str]:
    """Return the error messages for the text of one file."""
    lits, comments = scan(text)
    errors: list[str] = []
    marks = marked_lines(comments, errors, name)
    marks |= block_lines(text, comments)
    for line, token in lits:
        if is_exact(literal_value(token)) or line in marks:
            continue
        errors.append(f"{name}:{line}: literal {token} is not exact; use a fraction or mark")
    return errors


PASS_CASES = [
    "let a = 1.0 / 3.0;",
    "let a = 0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1;",
    "let a = 0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\nlet a = 0.1;\nlet b = 0.2;\n// cited-end",
    "let a = 1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\nlet a = 0.3;\n// exact-ok-end",
    "let a = 7 + 0xFF + 0b1 + 0o7 + 1_000;",
    "let a = pair.0 + pair.1.0 + 1..2 + 1.max(2) + 3u8;",
    'let a = "0.1";',
    "let a = 1; // 0.1",
    "/* a /* 0.1 */ 0.2 */ let a = 1;",
    'let a = r#"0.3"#;',
    "let a = 3f64 + 2_f32 + 1_000.5;",
    "let a = 1;\n#[cfg(test)]\nlet b = 0.3;",
    "fn f<'a>(x: &'a f64) {}",
]
FAIL_CASES = [
    "let a = 0.3333333333333333;",
    "let a = 0.1_f64;",
    "let a = 0.1f32;",
    "let a = 1e-7;",
    "let a = 2.5e-3;",
    "let a = 3.1_41;",
    "let a = 1_000.1;",
    "let a = 1.1e0;",
    "let a = 0.1; // cited:",
    "let a = 0.1; // exact-ok:",
    "// cited-begin:\nlet a = 1;",
    "// cited-end\nlet a = 0.1;",
    "let a = 0.1; // note: cited: x",
]


def self_test() -> int:
    """Run the cases in memory; return the exit code."""
    bad = 0
    for case in PASS_CASES:
        if check_text(case, "case"):
            print(f"self-test: should pass: {case!r}")
            bad += 1
    for case in FAIL_CASES:
        if not check_text(case, "case"):
            print(f"self-test: should fail: {case!r}")
            bad += 1
    msg = check_text("\n\nlet a = 0.3333333333333333;", "f.rs")
    if msg != ["f.rs:3: literal 0.3333333333333333 is not exact; use a fraction or mark"]:
        print(f"self-test: wrong message {msg!r}")
        bad += 1
    if bad:
        return 1
    print("check_exact_numbers self-test: ok")
    return 0


def run_scope() -> int:
    """Check each file of the scope; return the exit code."""
    try:
        with Path(SCOPE).open(encoding="utf-8") as handle:
            paths = [p.strip() for p in handle.read().split("\n") if p.strip()]
    except OSError as err:
        print(f"check_exact_numbers: cannot read {SCOPE}: {err}")
        return 1
    errors: list[str] = []
    for path in paths:
        try:
            with Path(path).open(encoding="utf-8") as handle:
                text = handle.read()
        except OSError:
            print(f"check_exact_numbers: {path} is not a file")
            return 1
        errors += check_text(text, path)
    for err in errors:
        print(err)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


def main() -> int:
    """Entry point."""
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    return run_scope()


if __name__ == "__main__":
    sys.exit(main())
