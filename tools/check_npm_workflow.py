"""Check .github/workflows/npm.yml: a publish runs only on a tag npm-v<version>.

Rules (each failure prints file:line and the rule name):
  R1 publish-needs-tag: a step that runs `npm publish` without `--dry-run` must be
     guarded by github.ref_type == 'tag' and startsWith(github.ref_name, 'npm-v'),
     so it cannot run on workflow_dispatch.
  R2 publish-environment: the job of such a publish step has `environment: npm`.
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
STEP_RE = re.compile(r"^\s*- ")
USES_RE = re.compile(r"^\s*(- )?uses:\s*(\S+)")
ENV_RE = re.compile(r"^    environment:\s*npm\s*$")
TAG_LINE_RE = re.compile(r"^\s*tags:")
SHA_RE = re.compile(r"@[0-9a-f]{40}$")
TAG_GUARD = "github.ref_type == 'tag'"
REF_GUARD = "startsWith(github.ref_name, 'npm-v')"
PUBLISH_MARK = "npm publish"
DRY_RUN = "--dry-run"

Error = tuple[int, str, str]


def job_spans(lines: list[str]) -> list[tuple[str, int, int]]:
    """Return (name, start, end) for each job under the top-level jobs: key."""
    starts: list[tuple[str, int]] = []
    in_jobs = False
    for i, line in enumerate(lines):
        if line.rstrip() == "jobs:":
            in_jobs = True
            continue
        if in_jobs and line and not line.startswith(" "):
            break
        match = JOB_RE.match(line) if in_jobs else None
        if match:
            starts.append((match.group(1), i))
    spans: list[tuple[str, int, int]] = []
    for k, (name, s) in enumerate(starts):
        e = starts[k + 1][1] if k + 1 < len(starts) else len(lines)
        spans.append((name, s, e))
    return spans


def _header_end(lines: list[str], s: int, e: int) -> int:
    """Return the index of the `steps:` line of a job, or the job end."""
    for i in range(s, e):
        if lines[i] == "    steps:":
            return i
    return e


def _step_start(lines: list[str], s: int, idx: int) -> int:
    """Return the index of the step header line that holds line idx."""
    for j in range(idx, s, -1):
        if STEP_RE.match(lines[j]):
            return j
    return s


def _check_publish_lines(lines: list[str], errors: list[Error]) -> None:
    """Check R1 and R2 for every npm publish step without --dry-run."""
    for _name, s, e in job_spans(lines):
        header_end = _header_end(lines, s, e)
        job_header = lines[s:header_end]
        has_env = any(ENV_RE.match(x) for x in job_header)
        for idx in range(s, e):
            line = lines[idx]
            if PUBLISH_MARK not in line or DRY_RUN in line:
                continue
            if line.lstrip().startswith("#"):
                continue
            start = _step_start(lines, s, idx)
            guard = "\n".join(job_header + lines[start:idx + 1])
            if TAG_GUARD not in guard or REF_GUARD not in guard:
                errors.append((idx + 1, "R1 publish-needs-tag",
                               "npm publish without --dry-run can run on workflow_dispatch"))
            if not has_env:
                errors.append((idx + 1, "R2 publish-environment",
                               "the job that publishes has no environment: npm"))


def _check_tags(lines: list[str], errors: list[Error]) -> None:
    """Check R3: the push trigger uses the tag pattern npm-v*."""
    tag_lines = [i for i, line in enumerate(lines) if TAG_LINE_RE.match(line)]
    if not tag_lines:
        errors.append((1, "R3 tag-pattern", "no tags: trigger; it must be npm-v*"))
    errors.extend(
        (i + 1, "R3 tag-pattern", "tag pattern is not npm-v*")
        for i in tag_lines
        if "npm-v*" not in lines[i]
    )


def _check_tag_version(lines: list[str], errors: list[Error]) -> None:
    """Check R4: the tag is compared with the package.json version."""
    has_pkg = any("package.json" in line for line in lines)
    has_check = any("npm-v" in line and "version" in line for line in lines)
    if not (has_pkg and has_check):
        errors.append((1, "R4 tag-version-check",
                       "the tag/version check against package.json is missing"))


def _check_pins(lines: list[str], errors: list[Error]) -> None:
    """Check R5: every uses: ref is a 40-character commit sha."""
    for idx, line in enumerate(lines):
        match = USES_RE.match(line)
        if match and not SHA_RE.search(match.group(2)):
            errors.append((idx + 1, "R5 action-pin",
                           "action is not pinned by a 40-character commit sha"))


def check(text: str) -> list[Error]:
    """Return (line_number, rule, message) for each failure. Empty means pass."""
    lines = text.splitlines()
    errors: list[Error] = []
    _check_publish_lines(lines, errors)
    _check_tags(lines, errors)
    _check_tag_version(lines, errors)
    _check_pins(lines, errors)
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
    errors = check(text)
    rules = [r for _n, r, _m in errors]
    if rule is None:
        if errors:
            failures.append(f"{label}: expected pass, got {rules}")
        return
    if not any(r.startswith(rule) for r in rules):
        failures.append(f"{label}: expected {rule}, got {rules}")


def self_test() -> int:
    """Run the built-in cases. Return 0 when all pass, else 1."""
    failures: list[str] = []
    unguarded = GOOD.replace(
        "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", "")
    no_env = GOOD.replace("    environment: npm\n", "")
    bad_tag = GOOD.replace("tags: ['npm-v*']", "tags: ['v*']")
    no_check = GOOD.replace("package.json", "other.json").replace("npm-v", "tag-")
    unpinned = GOOD.replace(
        "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683", "actions/checkout@v4")
    _expect("good file", GOOD, None, failures)
    _expect("dispatch can publish", unguarded, "R1", failures)
    _expect("publish without environment", no_env, "R2", failures)
    _expect("tag pattern not npm-v*", bad_tag, "R3", failures)
    _expect("no tag/version check", no_check, "R4", failures)
    _expect("action not pinned by sha", unpinned, "R5", failures)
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
