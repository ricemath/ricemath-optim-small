"""Gate check: workflow action pins.

Fails when a workflow file pins pypa/gh-action-pypi-publish to the commit
aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b (that commit does not exist upstream),
and when a `uses: owner/repo@<ref>` line has a ref that is not 40 lowercase hex
characters. Offline: no network. Run with --self-test to test the checker.
"""

import re
import sys
from pathlib import Path

BAD_PYPI_PIN = (
    "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
)
USES = re.compile(r"^\s*(?:-\s+)?uses:\s+(\S+)")
REF = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*@(\S+)")
SHA = re.compile(r"^[0-9a-f]{40}$")


def check_text(name: str, text: str) -> list[str]:
    """Return problem strings, each naming the file and the line."""
    problems = []
    for number, line in enumerate(text.splitlines(), 1):
        where = f"{name}:{number}"
        if BAD_PYPI_PIN in line:
            problems.append(f"{where}: pins a commit that does not exist: {line.strip()}")
        match = USES.match(line)
        if not match:
            continue
        ref = REF.match(match.group(1))
        if ref is None:
            continue
        if not SHA.match(ref.group(1)):
            problems.append(
                f"{where}: action ref is not a 40-character lowercase hex commit: "
                f"{line.strip()}"
            )
    return problems


def self_test() -> int:
    """Check the three cases: bad pin, short sha, correct file."""
    bad = "    steps:\n      - uses: " + BAD_PYPI_PIN + " # v1.14.3\n"
    short = "      - uses: actions/checkout@1234abc\n"
    good = (
        "      - uses: pypa/gh-action-pypi-publish"
        "@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    )
    cases = [
        (bad, 2, "bad pin"),
        (short, 1, "short sha"),
        (good, 0, "correct file"),
    ]
    for text, want_line, label in cases:
        found = check_text("case.yml", text)
        if want_line == 0:
            if found:
                print(f"self-test failed: {label}: {found}", file=sys.stderr)
                return 1
        elif len(found) != 1 or f"case.yml:{want_line}:" not in found[0]:
            print(f"self-test failed: {label}: {found}", file=sys.stderr)
            return 1
    print("check_action_pins self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check every workflow file."""
    if argv == ["--self-test"]:
        return self_test()
    if argv:
        print("usage: check_action_pins.py [--self-test]", file=sys.stderr)
        return 2
    problems = []
    for path in sorted(Path(".github/workflows").glob("*.yml")):
        problems.extend(check_text(str(path), path.read_text(encoding="utf-8")))
    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 1
    print("workflow action pins: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
