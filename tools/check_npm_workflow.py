#!/usr/bin/env python3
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

JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
STEP_RE = re.compile(r"^\s*- ")
USES_RE = re.compile(r"^\s*(- )?uses:\s*(\S+)")
ENV_RE = re.compile(r"^    environment:\s*npm\s*$")
TAG_LINE_RE = re.compile(r"^\s*tags:")
TAG_GUARD = "github.ref_type == 'tag'"
REF_GUARD = "startsWith(github.ref_name, 'npm-v')"
SHA_RE = re.compile(r"@[0-9a-f]{40}$")


def job_spans(lines):
    """Return (name, start, end) for each job under the top-level jobs: key."""
    starts = []
    in_jobs = False
    for i, line in enumerate(lines):
        if line.rstrip() == "jobs:":
            in_jobs = True
            continue
        if in_jobs and line and not line.startswith(" "):
            break
        if in_jobs:
            m = JOB_RE.match(line)
            if m:
                starts.append((m.group(1), i))
    spans = []
    for k, (name, s) in enumerate(starts):
        e = starts[k + 1][1] if k + 1 < len(starts) else len(lines)
        spans.append((name, s, e))
    return spans


def check(path, text):
    """Return a list of (line_number, rule, message). Empty means the file passes."""
    lines = text.splitlines()
    errors = []

    for _name, s, e in job_spans(lines):
        header_end = e
        for i in range(s, e):
            if lines[i] == "    steps:":
                header_end = i
                break
        job_header = lines[s:header_end]
        for idx in range(s, e):
            line = lines[idx]
            if "npm publish" not in line or "--dry-run" in line or line.lstrip().startswith("#"):
                continue
            step_start = s
            for j in range(idx, s - 1, -1):
                if j > s and STEP_RE.match(lines[j]):
                    step_start = j
                    break
            guard = "\n".join(job_header + lines[step_start:idx + 1])
            if TAG_GUARD not in guard or REF_GUARD not in guard:
                errors.append((idx + 1, "R1 publish-needs-tag",
                               "npm publish without --dry-run can run on workflow_dispatch; "
                               "guard it with github.ref_type == 'tag' and startsWith(github.ref_name, 'npm-v')"))
            if not any(ENV_RE.match(x) for x in job_header):
                errors.append((idx + 1, "R2 publish-environment",
                               "the job that publishes has no `environment: npm`"))

    tag_lines = [i for i, line in enumerate(lines) if TAG_LINE_RE.match(line)]
    if not tag_lines:
        errors.append((1, "R3 tag-pattern", "no tags: trigger; it must be npm-v*"))
    for i in tag_lines:
        if "npm-v*" not in lines[i]:
            errors.append((i + 1, "R3 tag-pattern", "tag pattern is not npm-v*"))

    has_pkg = any("package.json" in line for line in lines)
    has_tag_check = any("npm-v" in line and "version" in line for line in lines)
    if not (has_pkg and has_tag_check):
        errors.append((1, "R4 tag-version-check",
                       "the tag/version check against wasm/js/package.json is missing"))

    for idx, line in enumerate(lines):
        m = USES_RE.match(line)
        if m and not SHA_RE.search(m.group(2)):
            errors.append((idx + 1, "R5 action-pin",
                           "action is not pinned by a 40-character commit sha"))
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


def self_test():
    failures = []

    def expect(label, text, rule=None):
        errors = check("<self-test>", text)
        if rule is None:
            if errors:
                failures.append("%s: expected pass, got %r" % (label, errors))
            return
        rules = [r for _n, r, _m in errors]
        if not any(r.startswith(rule) for r in rules):
            failures.append("%s: expected %s, got %r" % (label, rule, rules))
            return
        if label.startswith("dispatch"):
            publish_line = [i + 1 for i, line in enumerate(text.splitlines())
                            if "npm publish --provenance" in line][0]
            lines_hit = [n for n, r, _m in errors if r.startswith(rule)]
            if publish_line not in lines_hit:
                failures.append("%s: expected line %d, got %r" % (label, publish_line, lines_hit))

    expect("good file", GOOD)
    unguarded = GOOD.replace(
        "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", "")
    expect("dispatch can publish", unguarded, "R1")
    expect("publish without environment", GOOD.replace("    environment: npm\n", ""), "R2")
    expect("tag pattern not npm-v*", GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "R3")
    expect("no tag/version check", GOOD.replace("package.json", "other.json").replace("npm-v", "tag-"), "R4")
    expect("action not pinned by sha",
           GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683", "actions/checkout@v4"),
           "R5")
    if failures:
        for f in failures:
            print("self-test FAILED: " + f, file=sys.stderr)
        return 1
    print("self-test OK: good file passes; R1 to R5 fail as expected")
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[0]
    with open(path, encoding="utf-8") as f:
        text = f.read()
    errors = check(path, text)
    for line, rule, message in errors:
        print("%s:%d: %s: %s" % (path, line, rule, message))
    if errors:
        return 1
    print("%s: npm workflow is as required" % path)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
