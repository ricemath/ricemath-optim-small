"""
Check npm.yml: publish only on tag npm-v<version> (R1 to R5). Usage: FILE | --self-test
"""

import re
import sys
from pathlib import Path

JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
USES_RE = re.compile(r"^\s*(?:- )?uses:\s*(\S+)")
SHA_RE = re.compile(r"@[0-9a-f]{40}$")
ENV_RE = re.compile(r"^    environment:\s*npm\s*$")
GUARD = "github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')"
PIN = "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683"


def check(text: str) -> list[tuple[int, str, str]]:
    """Return (line, rule, message) for each failure. Empty means pass."""
    lines = text.splitlines()
    errors = []
    jobs = next((i for i, x in enumerate(lines) if x.rstrip() == "jobs:"), len(lines))
    starts = [i for i in range(jobs + 1, len(lines)) if JOB_RE.match(lines[i])]
    for s, e in zip(starts, [*starts[1:], len(lines)], strict=True):
        steps = next((i for i in range(s, e) if lines[i] == "    steps:"), e)
        has_env = any(ENV_RE.match(x) for x in lines[s:steps])
        for idx in range(steps, e):
            text = lines[idx].lstrip()
            if "npm publish" not in text or "--dry-run" in text or text.startswith("#"):
                continue
            top = [j for j in range(steps, idx + 1) if lines[j].lstrip().startswith("- ")]
            guard = "\n".join(lines[s:steps] + lines[max(top, default=steps) : idx + 1])
            if GUARD not in guard:
                errors.append(
                    (
                        idx + 1,
                        "R1 publish-needs-tag",
                        "npm publish without --dry-run can run on workflow_dispatch",
                    )
                )
            if not has_env:
                errors.append(
                    (
                        idx + 1,
                        "R2 publish-environment",
                        "the job that publishes has no environment: npm",
                    )
                )
    errors += _pattern_rules(lines)
    return errors


def _pattern_rules(lines: list[str]) -> list[tuple[int, str, str]]:
    """Return the R3 to R5 failures: tag pattern, version check and action pins."""
    errors = []
    tags = [i for i, x in enumerate(lines) if x.lstrip().startswith("tags:")]
    if not tags:
        errors.append((1, "R3 tag-pattern", "no tags: trigger; it must be npm-v*"))
    errors += [
        (i + 1, "R3 tag-pattern", "tag pattern is not npm-v*")
        for i in tags
        if "npm-v*" not in lines[i]
    ]
    if not any("package.json" in x for x in lines) or not any(
        "npm-v" in x and "version" in x for x in lines
    ):
        errors.append((1, "R4 tag-version-check", "the tag/version check is missing"))
    for i, x in enumerate(lines):
        m = USES_RE.match(x)
        if m and not SHA_RE.search(m.group(1)):
            errors.append((i + 1, "R5 action-pin", "action is not pinned by a 40-character sha"))
    return errors


GOOD = f"""name: npm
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
      - uses: {PIN} # v4.2.2
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    if: {GUARD}
    needs: build
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: {PIN} # v4.2.2
      - name: Check tag
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          if [ "$GITHUB_REF_NAME" != "npm-v$version" ]; then exit 1; fi
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def self_test() -> int:
    """Run the built-in cases. Return 0 when all pass, else 1."""
    cases = [
        (GOOD, None),
        (GOOD.replace(f"    if: {GUARD}\n", ""), "R1"),
        (GOOD.replace("    environment: npm\n", ""), "R2"),
        (GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "R3"),
        (GOOD.replace("package.json", "other.json").replace("npm-v", "tag-"), "R4"),
        (GOOD.replace(PIN, "actions/checkout@v4"), "R5"),
    ]
    failures = []
    for n, (text, rule) in enumerate(cases):
        rules = [r for _l, r, _m in check(text)]
        ok = not rules if rule is None else any(r.startswith(rule) for r in rules)
        if not ok:
            failures.append(f"case {n}: expected {rule}, got {rules}")
    for f in failures:
        print(f"self-test FAILED: {f}", file=sys.stderr)
    if not failures:
        print("self-test OK: good file passes; R1 to R5 fail as expected")
    return 1 if failures else 0


def main(argv: list[str]) -> int:
    """Check the file named in argv, or run the self-test. Return the exit code."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    errors = check(Path(argv[0]).read_text(encoding="utf-8"))
    for line, rule, message in errors:
        print(f"{argv[0]}:{line}: {rule}: {message}")
    if not errors:
        print(f"{argv[0]}: npm workflow is as required")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
