"""Check .github/workflows/npm.yml: a publish runs only on a tag npm-v<version>.

Rules (each failure prints file:line and the rule name):
  R1 publish-needs-tag: a `npm publish` without --dry-run is guarded by
     github.ref_type == 'tag' and startsWith(github.ref_name, 'npm-v').
  R2 publish-environment: the job of such a publish has `environment: npm`.
  R3 tag-pattern: every `tags:` trigger is `npm-v*`, and there is at least one.
  R4 tag-version-check: the file compares the tag with the package.json version.
  R5 action-pin: every `uses:` ref is pinned by a 40-character commit sha.

Standard library only. Usage:
  python3 -I tools/check_npm_workflow.py FILE
  python3 -I tools/check_npm_workflow.py --self-test
"""

import re
import sys
from pathlib import Path

JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
USES_RE = re.compile(r"^\s*(?:- )?uses:\s*(\S+)")
SHA_RE = re.compile(r"@[0-9a-f]{40}$")
ENV_RE = re.compile(r"^    environment:\s*npm\s*$")
TAG_GUARD = "github.ref_type == 'tag'"
REF_GUARD = "startsWith(github.ref_name, 'npm-v')"

Error = tuple[int, str, str]


def job_spans(lines: list[str]) -> list[tuple[int, int]]:
    """Return (start, end) line indexes of each job under jobs:."""
    jobs = next((i for i, line in enumerate(lines) if line.rstrip() == "jobs:"), len(lines))
    starts = [i for i in range(jobs + 1, len(lines)) if JOB_RE.match(lines[i])]
    return list(zip(starts, starts[1:] + [len(lines)]))


def check(text: str) -> list[Error]:
    """Return (line_number, rule, message) for each failure. Empty means pass."""
    lines = text.splitlines()
    errors: list[Error] = []
    for s, e in job_spans(lines):
        steps = next((i for i in range(s, e) if lines[i] == "    steps:"), e)
        has_env = any(ENV_RE.match(x) for x in lines[s:steps])
        for idx in range(steps, e):
            line = lines[idx]
            if "npm publish" not in line or "--dry-run" in line or line.lstrip().startswith("#"):
                continue
            start = max((j for j in range(steps, idx + 1) if lines[j].lstrip().startswith("- ")),
                        default=steps)
            guard = "\n".join(lines[s:steps] + lines[start:idx + 1])
            if TAG_GUARD not in guard or REF_GUARD not in guard:
                errors.append((idx + 1, "R1 publish-needs-tag",
                               "npm publish without --dry-run can run on workflow_dispatch"))
            if not has_env:
                errors.append((idx + 1, "R2 publish-environment",
                               "the job that publishes has no environment: npm"))
    tag_lines = [i for i, line in enumerate(lines) if line.lstrip().startswith("tags:")]
    if not tag_lines:
        errors.append((1, "R3 tag-pattern", "no tags: trigger; it must be npm-v*"))
    errors += [(i + 1, "R3 tag-pattern", "tag pattern is not npm-v*")
               for i in tag_lines if "npm-v*" not in lines[i]]
    if not (any("package.json" in x for x in lines)
            and any("npm-v" in x and "version" in x for x in lines)):
        errors.append((1, "R4 tag-version-check",
                       "the tag/version check against package.json is missing"))
    errors += [(i + 1, "R5 action-pin", "action is not pinned by a 40-character commit sha")
               for i, line in enumerate(lines)
               if USES_RE.match(line) and not SHA_RE.search(USES_RE.match(line).group(1))]
    return errors


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    needs: build
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check tag
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          if [ "$GITHUB_REF_NAME" != "npm-v$version" ]; then exit 1; fi
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def _expect(label: str, text: str, rule: str | None, failures: list[str]) -> None:
    """Record a failure when check(text) does not give the expected result."""
    rules = [r for _n, r, _m in check(text)]
    if rule is None and rules:
        failures.append(f"{label}: expected pass, got {rules}")
    if rule is not None and not any(r.startswith(rule) for r in rules):
        failures.append(f"{label}: expected {rule}, got {rules}")


def self_test() -> int:
    """Run the built-in cases. Return 0 when all pass, else 1."""
    failures: list[str] = []
    cases = [
        ("good file", GOOD, None),
        ("dispatch can publish", GOOD.replace(
            "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""), "R1"),
        ("publish without environment", GOOD.replace("    environment: npm\n", ""), "R2"),
        ("tag pattern not npm-v*", GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "R3"),
        ("no tag/version check", GOOD.replace("package.json", "other.json").replace("npm-v", "tag-"),
         "R4"),
        ("action not pinned by sha", GOOD.replace(
            "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683", "actions/checkout@v4"),
         "R5"),
    ]
    for label, text, rule in cases:
        _expect(label, text, rule, failures)
    if failures:
        for f in failures:
            print(f"self-test FAILED: {f}", file=sys.stderr)
        return 1
    print("self-test OK: good file passes; R1 to R5 fail as expected")
    return 0


def main(argv: list[str]) -> int:
    """Check the file named in argv, or run the self-test. Return the exit code."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[0]
    errors = check(Path(path).read_text(encoding="utf-8"))
    for line, rule, message in errors:
        print(f"{path}:{line}: {rule}: {message}")
    if errors:
        return 1
    print(f"{path}: npm workflow is as required")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
