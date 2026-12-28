#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.alire/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
[ ! -d "$HOME/.local/opt/gnatcheck/gate-bin" ] || PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed target
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  while IFS= read -r target; do
    if [ "$target" = "$1" ]; then return; fi
  done <<< "$installed"
  fail "required Rust target $1 is not installed (rustup target add $1)"
}

for tool in c++ cargo cc clang-tidy cobc cppcheck dotnet fpm g++ gcc gfortran gnat gnatcheck gnatformat gnatprove go gofumpt goimports golangci-lint gprbuild java javac javadoc mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prove python3 R Rscript ruff rustup staticcheck tsc; do
  require_tool "$tool"
done
require_target thumbv7em-none-eabihf
require_target wasm32-unknown-unknown
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is missing"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is missing"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "no tracked scratch, build or binary file (self-test first)"
scratch_bad() {
  local f
  while IFS= read -r f; do
    case "$f" in
      *.orig|*.tmp|.grok-write-*|*/.grok-write-*|.scratch*/*|perl/blib/*|perl/pm_to_blib|perl/MYMETA.*|python/build/*|obj/*|*/obj/*|*.o|*.so|*.a|*.dll|*.exe|*.class|*.pyc|fortran/*.mod|fortran/*.smod) printf '%s\n' "$f" ;;
    esac
  done
}
[ -n "$(printf 'perl/blib/arch/.exists\n' | scratch_bad)" ] || fail "scratch check self-test: a perl/blib file must be flagged"
[ -n "$(printf 'fortran/ricemath_optimsmall.mod\n' | scratch_bad)" ] || fail "scratch check self-test: a Fortran module file must be flagged"
[ -n "$(printf 'fortran/sub/thing.smod\n' | scratch_bad)" ] || fail "scratch check self-test: a Fortran submodule file must be flagged"
[ -z "$(printf 'lib/rice.rs\n' | scratch_bad)" ] || fail "scratch check self-test: a source file must pass"
[ -z "$(printf 'go/go.mod\n' | scratch_bad)" ] || fail "scratch check self-test: go/go.mod must pass"
if git rev-parse --git-dir >/dev/null 2>&1; then
  tracked_files=$(git ls-files)
else
  # A copy without git: its own files, bash only, and target/ is left out.
  tracked_files=""
  shopt -s globstar dotglob nullglob
  for f in **; do
    case "$f" in .git|.git/*|target|target/*) continue ;; esac
    if [ -f "$f" ]; then tracked_files="$tracked_files$f"$'\n'; fi
  done
  shopt -u globstar dotglob nullglob
fi
bad_files=$(printf '%s\n' "$tracked_files" | scratch_bad)
[ -z "$bad_files" ] || fail "tracked scratch, build or binary file (git rm it and ignore it): $bad_files"

step "workflow actions are pinned by full commit hash"
uses_line='^[[:space:]]*(-[[:space:]]+)?uses:'
pinned_action='^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_.-]+)*@[[:xdigit:]]{40}[[:space:]]+#[[:space:]]+[^[:space:]].*$'
for workflow in .github/workflows/*.yml; do
  [ -f "$workflow" ] || continue
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ $uses_line ]] && [[ ! "$line" =~ $pinned_action ]]; then
      fail "workflow action must use a full commit hash and tag: $workflow: $line"
    fi
  done < "$workflow"
done

step "wheels.yml: py-v* trigger, publish job with trusted publishing, pinned actions (self-test first)"
python3 -I - <<'PY_WHEELS'
import re
import sys
from pathlib import Path

PIN = re.compile(r"^\s*(?:-\s+)?uses:\s+\S+@[0-9a-f]{40}\s+#\s+\S")
USES = re.compile(r"^\s*(?:-\s+)?uses:")


def top_block(lines, key):
    start = next((i for i, line in enumerate(lines) if line == key + ":"), None)
    if start is None:
        return None
    block = []
    for line in lines[start + 1 :]:
        if line and not line.startswith(" "):
            break
        block.append(line)
    return block


def problems(text):
    found = []
    lines = text.splitlines()
    on = top_block(lines, "on")
    if on is None:
        return ["no on: block"]
    tags = [line.strip()[2:].strip().strip("'\"") for line in on if re.match(r"^\s+- ", line)]
    if tags != ["py-v*"]:
        found.append("tag trigger must be exactly py-v*, found " + repr(tags))
    if not any(re.match(r"^  workflow_dispatch:\s*$", line) for line in on):
        found.append("workflow_dispatch trigger is missing")
    jobs_block = top_block(lines, "jobs")
    jobs = {}
    current = None
    for line in jobs_block or []:
        match = re.match(r"^  ([A-Za-z0-9_-]+):\s*$", line)
        if match:
            current = match.group(1)
            jobs[current] = []
        elif current is not None:
            jobs[current].append(line)
    if "publish" not in jobs:
        found.append("job publish is missing")
    else:
        body = "\n".join(jobs["publish"])
        # A job whose artifacts are all named extra-* is not a build job of the PyPI upload.
        build = [
            name for name in jobs
            if name != "publish" and "name: extra-" not in "\n".join(jobs[name])
        ]
        needs = set()
        for line in jobs["publish"]:
            match = re.match(r"^    needs:\s*(.*)$", line)
            if match:
                needs.update(n.strip() for n in match.group(1).strip("[]").split(",") if n.strip())
        if not build or not set(build) <= needs:
            found.append("publish must need every build job: " + repr(build))
        if "startsWith(github.ref, 'refs/tags/py-v')" not in body:
            found.append("publish must run only for refs/tags/py-v")
        if "name: pypi" not in body or "url: https://pypi.org/p/pyrmathoptimsmall" not in body:
            found.append("publish environment must be pypi with the pyrmathoptimsmall url")
        if "id-token: write" not in body:
            found.append("publish must have id-token: write")
        if "pyproject.toml" not in body or "GITHUB_REF_NAME" not in body:
            found.append("publish must check the version against the tag")
        if "pypa/gh-action-pypi-publish@" not in body:
            found.append("publish must use pypa/gh-action-pypi-publish")
    for name, body in jobs.items():
        if name != "publish" and any("id-token" in line for line in body):
            found.append("id-token outside publish: " + name)
    for line in lines:
        if USES.match(line) and not PIN.match(line):
            found.append("action is not pinned to a 40-hex commit with a version comment: " + line.strip())
    return found


# GitHub retired the macos-13 and macos-14 runners. Use macos-15-intel (x86_64) and macos-15 (arm64).
RETIRED = re.compile(r"\bmacos-1[34]\b")


def retired_runners(name, text):
    return [
        name + ": line " + str(number) + ": retired macOS runner (use macos-15-intel or macos-15)"
        for number, line in enumerate(text.splitlines(), 1)
        if RETIRED.search(line)
    ]


def mutate(text, old, new):
    changed = text.replace(old, new, 1)
    if changed == text:
        raise SystemExit("wheels.yml self-test: mutation did not apply: " + old)
    return changed


real = Path(".github/workflows/wheels.yml").read_text(encoding="utf-8")
self_cases = {
    "v* tag trigger": mutate(real, "- 'py-v*'", "- 'v*'"),
    "publish job removed": mutate(real, "\n  publish:\n", "\n  publishx:\n"),
    "unpinned action": mutate(real, "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1", "actions/checkout@v7"),
    "id-token in a build job": mutate(
        real, "    runs-on: ${{ matrix.os }}\n", "    runs-on: ${{ matrix.os }}\n    permissions:\n      id-token: write\n"
    ),
}
for label, mutated in self_cases.items():
    if not problems(mutated):
        raise SystemExit("wheels.yml self-test: the check did not fail for: " + label)
if not retired_runners("x.yml", "runs-on: macos-13\n") or not retired_runners("x.yml", "os: macos-14\n"):
    raise SystemExit("wheels.yml self-test: the check did not fail for a retired macOS runner")
if retired_runners("x.yml", "runs-on: macos-15\nos: macos-15-intel\nos: macos-latest\n"):
    raise SystemExit("wheels.yml self-test: the check failed for a current macOS runner")
errors = problems(real)
for workflow in sorted(Path(".github/workflows").glob("*.yml")):
    errors += retired_runners(str(workflow), workflow.read_text(encoding="utf-8"))
for error in errors:
    print("wheels.yml: " + error, file=sys.stderr)
if errors:
    raise SystemExit(1)
print("wheels.yml: trigger, publish job and pins are as required")
PY_WHEELS

step "workflow action pins: no nonexistent publish pin, every ref a 40-hex commit (self-test first)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "npm workflow: a publish runs only on tag npm-v<version>, a manual run is a dry run (self-test first)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "NOTICE: the last section has the licence texts of the compiled crates; the copies match the root (standard-library check)"
python3 -I tools/third_party_notices.py
python3 -I -c 'import sys; from pathlib import Path; root = Path("NOTICE").read_bytes(); bad = [c for c in sys.argv[1:] if Path(c).read_bytes() != root]; sys.exit(print(*[c + " differs from NOTICE" for c in bad], sep="\n") or 1 if bad else 0)' go/NOTICE || exit 1
python3 -I - <<'PY_NOTICE'
import sys
from pathlib import Path
# Each file that ships with a wheel, an npm package or a C archive must copy NOTICE.
copies = {
    ".github/workflows/wheels.yml": "cp LICENSE-MIT LICENSE-APACHE NOTICE python/",
    "wasm/build-npm.sh": "cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/",
    ".github/workflows/c-release.yml": 'cp LICENSE-MIT LICENSE-APACHE NOTICE "$package/"',
}
bad = [name for name, line in copies.items() if line not in Path(name).read_text(encoding="utf-8")]
if bad:
    print("these files do not copy NOTICE with the licence files: " + ", ".join(bad))
    sys.exit(1)
PY_NOTICE

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY_RELEASE'
import json
from pathlib import Path
import re


def require(condition, message):
    if not condition:
        raise SystemExit("release files: " + message)


citation = Path("CITATION.cff").read_text(encoding="utf-8")
fields = dict(re.findall(r"^([a-z-]+):[ \t]*(.*)$", citation, re.MULTILINE))
require(fields.get("cff-version") == "1.2.0", "cff-version must be 1.2.0")
require(bool(fields.get("title")), "CITATION.cff title is required")
require(fields.get("license") == '"MIT OR Apache-2.0"', "CITATION.cff license must be MIT OR Apache-2.0")
for field, value in re.findall(
    r"^[ \t]*(?:-[ \t]+)?(orcid|doi|date-released):[ \t]*(.*)$", citation, re.MULTILINE
):
    require(value.strip() == '""', "CITATION.cff " + field + ' must be absent or ""')

title = fields["title"].strip()
if title.startswith('"'):
    title = json.loads(title)
elif title.startswith("'") and title.endswith("'"):
    title = title[1:-1].replace("''", "'")
require(bool(title), "CITATION.cff title must not be empty")
zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(isinstance(zenodo, dict), ".zenodo.json must be an object")
require(zenodo.get("title") == title, ".zenodo.json title must match CITATION.cff")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license must be MIT OR Apache-2.0")
for field in ("doi", "publication_date"):
    require(zenodo.get(field) == "", ".zenodo.json " + field + " must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json creators must be a nonempty list")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", ".zenodo.json creator orcid must be empty")
PY_RELEASE

step "crates.io package: file list and size"
python3 -I - <<'PY_PACKAGE'
import os
import subprocess
import tarfile
import tempfile

# Paths that Cargo.toml `include` adds outside src/, tests/ and examples/ (a "/" end is a folder).
EXTRA = ()
FILES = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md", "LICENSE-MIT",
    "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/") + tuple(path for path in EXTRA if path.endswith("/"))
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def fail(message):
    raise SystemExit("crates.io package: " + message)


run = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"], capture_output=True, text=True, check=False
)
if run.returncode != 0:
    fail("cargo package --list failed (exit " + str(run.returncode) + "): " + run.stderr.strip()[-400:])
listed = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in listed:
    if path not in FILES and path not in EXTRA and not path.startswith(FOLDERS):
        fail("path is not allowed in the package: " + path)
for path in REQUIRED:
    if path not in listed:
        fail("required path is missing from the package: " + path)
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in listed:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail("archive is " + str(size) + " bytes, more than " + str(LIMIT))
print("crates.io package: " + str(len(listed)) + " files, archive " + str(size) + " bytes")
PY_PACKAGE

step "crates.io package: unpack it and run its tests as a user gets them (no python3, node or git)"
python3 -I - <<'PY_PKGTEST'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

CRATE = "ricemath-optim-small"
TOOLS = ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar")
STUBS = ("python3", "node", "git")


def fail(message):
    raise SystemExit("package test: " + message)


for old in glob.glob("target/package/" + CRATE + "-*.crate"):
    os.remove(old)
made = subprocess.run(
    ["cargo", "package", "--no-verify", "--allow-dirty", "--offline"], capture_output=True, text=True, check=False
)
if made.returncode != 0:
    fail("cargo package failed: " + made.stderr.strip()[-400:])
crates = glob.glob("target/package/" + CRATE + "-*.crate")
if len(crates) != 1:
    fail("expected exactly one .crate file, found " + str(len(crates)))
repo = os.getcwd()
# A built test holds the path of its unpacked folder (CARGO_MANIFEST_DIR); an old build would point to a deleted folder.
shutil.rmtree(os.path.join(repo, "target", "package-test"), ignore_errors=True)
work = tempfile.mkdtemp(prefix="package-test-")
try:
    unpacked = os.path.join(work, "unpacked")
    os.mkdir(unpacked)
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(unpacked, filter="data")
    folders = glob.glob(os.path.join(unpacked, CRATE + "-*"))
    if len(folders) != 1:
        fail("the .crate file must hold one folder")
    bindir = os.path.join(work, "bin")
    os.mkdir(bindir)
    for tool in TOOLS:
        found = shutil.which(tool)
        if found is None:
            fail("tool is missing: " + tool)
        os.symlink(found, os.path.join(bindir, tool))
    for stub in STUBS:
        path = os.path.join(bindir, stub)
        with open(path, "w", encoding="utf-8") as handle:
            handle.write("#!/bin/sh\necho 'package test: " + stub + " is not available here' >&2\nexit 127\n")
        os.chmod(path, 0o755)
    env = dict(os.environ)
    env["PATH"] = bindir
    env["CARGO_TARGET_DIR"] = os.path.join(repo, "target", "package-test")
    env["CARGO_NET_OFFLINE"] = "true"
    run = subprocess.run(
        ["cargo", "test", "--offline"], cwd=folders[0], env=env, capture_output=True, text=True, check=False
    )
    if run.returncode != 0:
        sys.stdout.write(run.stdout[-12000:])
        sys.stderr.write(run.stderr[-4000:])
        fail("cargo test failed in the unpacked package (exit " + str(run.returncode) + ")")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", run.stdout))
    print("package test: " + str(total) + " tests passed in the unpacked package")
    if total == 0:
        fail("no test ran")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY_PKGTEST

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public item is in a spec, each spec names a module (standard-library check)"
python3 -I tools/check_specs.py

step "user text has no internal names (plan rows, task names); self-test first"
python3 -I tools/check_user_text.py

step "user pages: function sections, plain words, footer, banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "every public function shows its sources and method; generated files match (standard-library check)"
python3 -I tools/bibliography.py --check

step "public functions have Usage, Examples, See also and Result Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then
  echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
OLD_PREFIX_HITS=$(git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/milestone_*.md' || true)
if [ -n "$OLD_PREFIX_HITS" ]; then
  printf '%s\n' "$OLD_PREFIX_HITS"
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "native WebAssembly: fixture replay oracle bounds"
cargo test --offline --locked $J -p ricemath-optim-small-wasm --example fixture_results

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/$(basename "$f")" || fail "$f differs from tests/fixtures/$(basename "$f")"
done
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
# Other checkouts on the same machine can run the gate at the same time.
# This flag makes golangci-lint wait for the lock and not stop with an error.
(cd go && golangci-lint run --build-tags ricemath_capi --allow-serial-runners ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  os=${pair%/*}; arch=${pair#*/}
  (cd go && CGO_ENABLED=0 GOOS="$os" GOARCH="$arch" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar --output="$tmp/go.tar" HEAD go
tar -xf "$tmp/go.tar" -C "$tmp"
(cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 GOFLAGS=-buildvcs=false && test "$(go list -m)" = ricemath.com/optim-small && go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$tmp"

step "Ada: build with warnings as errors (ada/)"
export RICEMATH_ADA_OBJ="$PWD/target/ada"
# AUnit is installed with the system GNAT; use that toolchain for both builds.
ada_build_path="/usr/bin:/bin:$PATH"
PATH="$ada_build_path" gprbuild -P ada/ricemath_optim_small.gpr -p -q -j2 || fail "Ada build failed"
step "Ada: gnatformat --check"
gnatformat --check -P ada/ricemath_optim_small.gpr
gnatformat --check --no-project ada/tests/*.adb
step "Ada: gnatcheck"
gnatcheck -P ada/ricemath_optim_small.gpr -rules -from=gnatcheck.rules
step "Ada: gnatprove level 2 (silver) on the SPARK units"
gnatprove -P ada/ricemath_optim_small.gpr --level=2 --warnings=error -j2
step "Ada: AUnit tests for Float and Long_Float"
PATH="$ada_build_path" gprbuild -P ada/tests/tests.gpr -p -q -j2 || fail "required AUnit is missing or the Ada tests do not build"
target/ada/tests/run_tests

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-optim-small-capi
mkdir -p target/capi
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_optim_small_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-optim-small-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_optim_small_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_optim_small_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_optim_small_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "COBOL: build and run all tests of cobol/ over the C library (GnuCOBOL 3 or later)"
cobc_major=$(cobc --version | sed -n '1s/.* \([0-9][0-9]*\)\.[0-9].*/\1/p')
test "${cobc_major:-0}" -ge 3 || fail "required cobc is GnuCOBOL 3 or later"
sh cobol/run_tests.sh target/release

step "Java: Maven metadata matches Cargo and has Central fields"
python3 -I - <<'PY_POM'
import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path

root = ET.parse("java/pom.xml").getroot()
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
def text(path):
    return root.findtext(path, namespaces=ns)
assert text("m:groupId") == "com.ricemath"
assert text("m:artifactId") == "ricemath-optim-small"
assert text("m:version") == tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
for field in ["m:name", "m:description", "m:url", "m:developers/m:developer/m:name",
              "m:scm/m:connection", "m:scm/m:developerConnection", "m:scm/m:url"]:
    assert text(field), field
assert text("m:url") == "https://ricemath.com"
assert {x.text for x in root.findall("m:licenses/m:license/m:name", ns)} == {"MIT", "Apache-2.0"}
assert not root.findall(".//m:dependency", ns)
for plugin, goal in [("maven-source-plugin", "jar-no-fork"), ("maven-javadoc-plugin", "jar")]:
    matches = [p for p in root.findall("m:build/m:plugins/m:plugin", ns)
               if p.findtext("m:artifactId", namespaces=ns) == plugin]
    assert len(matches) == 1 and goal in [g.text for g in matches[0].findall(".//m:goal", ns)]
print("Maven metadata ok: version, Central fields, licenses, sources and javadoc")
PY_POM

step "Java: javac with all lint warnings as errors (java/)"
rm -rf target/java
mkdir -p target/java/main target/java/test target/java/doc
javac --release 22 -Xlint:all -Werror -d target/java/main $(find java/src/main/java -name '*.java' | sort)
javac --release 22 -Xlint:all -Werror -cp target/java/main -d target/java/test $(find java/src/test/java -name '*.java' | sort)
step "Java: tests (plain programs with a main)"
for t in CoverageTest ReplayTest ErrorTest ThreadsTest BfgsTest NnlsTest CurveTest OdrTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.optim-small.lib="$PWD/target/release/libricemath_optim_small_capi.so" \
    -cp target/java/main:target/java/test "com.ricemath.optimsmall.$t"
done
step "Java: build a jar containing the host library and replay without a library override"
command -v jar >/dev/null 2>&1 || fail "required tool jar is not installed"
python3 -I - <<'PY_JAR'
import platform
import shutil
import sys
from pathlib import Path

os_name, filename = {
    "linux": ("linux", "libricemath_optim_small_capi.so"),
    "darwin": ("macos", "libricemath_optim_small_capi.dylib"),
    "win32": ("windows", "ricemath_optim_small_capi.dll"),
}[sys.platform]
arch = {"amd64": "x86_64", "arm64": "aarch64"}.get(platform.machine().lower(), platform.machine().lower())
folder = Path("target/java/resources/native") / f"{os_name}-{arch}"
folder.mkdir(parents=True, exist_ok=True)
shutil.copyfile(Path("target/release") / filename, folder / filename)
PY_JAR
jar --create --file target/java/optim-small.jar -C target/java/main . -C target/java/resources .
mkdir -p target/java/tmp
(
  unset RICEMATH_OPTIM_SMALL_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH JAVA_TOOL_OPTIONS JDK_JAVA_OPTIONS _JAVA_OPTIONS
  for t in CoverageTest ReplayTest ErrorTest ThreadsTest NnlsTest CurveTest; do
    java --enable-native-access=ALL-UNNAMED -Djava.library.path= -Djava.io.tmpdir="$PWD/target/java/tmp" \
      -cp target/java/optim-small.jar:target/java/test "com.ricemath.optimsmall.$t"
  done
  for mode in aliases missing packed; do
    args=("$mode")
    java --enable-native-access=ALL-UNNAMED -Djava.library.path= -Djava.io.tmpdir="$PWD/target/java/tmp" \
      -cp target/java/optim-small.jar:target/java/test com.ricemath.optimsmall.ErrorTest "${args[@]}"
  done
)
[ -z "$(find target/java/tmp -mindepth 1 -print -quit)" ] || fail "Java loader left temporary files"
step "Java: javadoc with doclint, no warning"
javadoc -Xdoclint:all -Werror -quiet -d target/java/doc $(find java/src/main/java -name '*.java' | sort)

step "C#: build with a restore that uses no package source (csharp/)"
dotnet build csharp/tests/Tests.csproj --configfile csharp/nuget.config -warnaserror --nologo -v q
step "C#: dotnet format finds no change"
dotnet format csharp/tests/Tests.csproj --verify-no-changes --no-restore
step "C#: tests (console program, non-zero exit on a failure)"
RICEMATH_OPTIM_SMALL_LIB="$PWD/target/release/libricemath_optim_small_capi.so" dotnet target/csharp/Tests/bin/Debug/net10.0/Tests.dll

step "C#: NuGet package for this platform, then the replay against that package alone"
(
  version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
  [ -n "$version" ] || fail "no version in Cargo.toml"
  [ "$(sed -n 's|.*<Version>\(.*\)</Version>.*|\1|p' csharp/src/RiceMath.OptimSmall.csproj)" = "$version" ] || fail "csharp/src/RiceMath.OptimSmall.csproj Version is not $version of Cargo.toml"
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) rid=linux-x64; lib=libricemath_optim_small_capi.so ;;
    Linux-aarch64) rid=linux-arm64; lib=libricemath_optim_small_capi.so ;;
    Darwin-x86_64) rid=osx-x64; lib=libricemath_optim_small_capi.dylib ;;
    Darwin-arm64) rid=osx-arm64; lib=libricemath_optim_small_capi.dylib ;;
    *) fail "no NuGet runtime id for this platform" ;;
  esac
  stage="$PWD/target/nuget-stage"
  rm -rf "$stage" target/nuget target/nuget-packages target/csharp/PackageTests
  mkdir -p "$stage/runtimes/$rid/native" target/nuget
  cp "target/release/$lib" "$stage/runtimes/$rid/native/"
  dotnet pack csharp/src/RiceMath.OptimSmall.csproj -c Release --configfile csharp/nuget.config -p:NativeStage="$stage" -o target/nuget --nologo -v q
  package="target/nuget/RiceMath.OptimSmall.$version.nupkg"
  [ -f "$package" ] || fail "$package was not made"
  python3 -I - "$package" "$version" "$rid" "$lib" <<'PY_NUPKG'
import re
import sys
import zipfile

package, version, rid, lib = sys.argv[1:]
with zipfile.ZipFile(package) as z:
    names = z.namelist()
    spec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode()
for want in (f"runtimes/{rid}/native/{lib}", "README.md", "lib/net10.0/RiceMath.OptimSmall.dll", "lib/net10.0/RiceMath.OptimSmall.xml"):
    if want not in names:
        sys.exit(f"nupkg: {want} is missing")
checks = {
    "id": r"<id>RiceMath\.OptimSmall</id>",
    "version": "<version>" + re.escape(version) + "</version>",
    "readme": r"<readme>README\.md</readme>",
    "licence": r"<license type=\"expression\">MIT OR Apache-2\.0</license>",
    "repository": r"<repository [^>]*url=\"https://github\.com/ricemath/ricemath-optim-small\"",
    "project url": r"<projectUrl>https://ricemath\.com/?</projectUrl>",
}
for name, pattern in checks.items():
    if not re.search(pattern, spec):
        sys.exit(f"nupkg: nuspec field {name} is wrong or missing")
if "<dependency " in spec:
    sys.exit("nupkg: the package must have no dependency")
PY_NUPKG
  # A private package folder: a same-version package in the global cache must not stand in for the new one.
  rm -rf target/nuget-cache
  env -u RICEMATH_OPTIM_SMALL_LIB NUGET_PACKAGES="$PWD/target/nuget-cache" dotnet build csharp/package-tests/PackageTests.csproj --configfile csharp/package-tests/nuget.config -p:PackageVersion="$version" -warnaserror --nologo -v q
  env -u RICEMATH_OPTIM_SMALL_LIB dotnet target/csharp/PackageTests/bin/Debug/net10.0/PackageTests.dll
)

step "nuget.yml: v* tag publish only, environment nuget, pinned actions, no remote workflow"
python3 -I - <<'PY_NUGET'
import re
import sys
from pathlib import Path

text = Path(".github/workflows/nuget.yml").read_text()
problems = []
if "tags: ['v*']" not in text:
    problems.append("trigger must be the v* tag")
if "workflow_dispatch:" not in text:
    problems.append("no manual start")
if not re.search(r"^  publish:\n(?:    .*\n|\n)*?    if: .*startsWith\(github\.ref, 'refs/tags/v'\)", text, re.M):
    problems.append("publish job must run only on a v* tag")
if not re.search(r"^    environment: nuget$", text, re.M):
    problems.append("publish job needs environment nuget")
for line in text.splitlines():
    if re.match(r"^\s*(?:-\s+)?uses:", line):
        if not re.match(r"^\s*(?:-\s+)?uses:\s+[\w.-]+/[\w.-]+(?:/[\w.-]+)*@[0-9a-f]{40}\s+#\s+\S", line):
            problems.append("action not pinned: " + line.strip())
        if "/.github/workflows/" in line or "uses: ricemath/" in line:
            problems.append("remote workflow: " + line.strip())
if problems:
    sys.exit("nuget.yml: " + "; ".join(problems))
PY_NUGET

step "C library: every example of the user page docs/c-api.md, output as in the page"
sh capi/tests/check_page.sh docs/c-api.md target/release/libricemath_optim_small_capi.a target/capi/page

step "WebAssembly: build the module"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-optim-small-wasm

step "WebAssembly: npm page wasm/js/README.md, its example and links"
node --test wasm/tests/readme.mjs

step "WebAssembly: fits with errors in x and y against tests/data/odr.tsv"
WASM_FILE=target/wasm32-unknown-unknown/release/ricemath_optim_small_wasm.wasm node --test wasm/tests/odr.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
WASM_FILE=target/wasm32-unknown-unknown/release/ricemath_optim_small_wasm.wasm
if [ -f "$WASM_FILE" ]; then
  mkdir -p target/wasm
  awk '
    $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; marker = 0; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/wasm.md > target/wasm/example.expected
  test -s target/wasm/example.expected
  node wasm/js/example.mjs "$WASM_FILE" > target/wasm/example.actual
  diff -u target/wasm/example.expected target/wasm/example.actual
else
  echo "SKIPPED: WebAssembly module file is not available; WebAssembly example"
fi

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: pyo3 module python/pyo3 (fmt, clippy with the copied lints, test, build)"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
cargo test --offline --locked $J --quiet --manifest-path python/pyo3/Cargo.toml
cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
cp python/pyo3/target/release/libpyrmathoptimsmall_pyo3.so python/pyrmathoptimsmall/_native_pyo3.abi3.so
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-optim-small-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_OPTIM_SMALL_LIB="$PWD/target/release/libricemath_optim_small_capi.so" RICEMATH_OPTIM_SMALL_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

rm -f python/pyrmathoptimsmall/_native_pyo3.abi3.so
step "Python: maturin wheel (pyo3 module and ctypes layer), fresh venv, import and replay"
if command -v maturin >/dev/null 2>&1; then
  J="$J" bash tools/python/wheel_step.sh || fail "Python wheel step failed"
else
  echo "SKIPPED: maturin is not installed"
fi

step "Python: keep.rs lists every exported C function (self-test first)"
python3 -I tools/gen_keep.py --check
keep_copy=$(mktemp)
sed '0,/AtomicPtr::new(/{//d}' python/pyo3/src/keep.rs > "$keep_copy"
if python3 -I tools/gen_keep.py --check "$keep_copy" >/dev/null 2>&1; then
  fail "gen_keep self-test: a missing C function was not found"
fi
rm -f "$keep_copy"
step "Python: free-threaded feature of python/pyo3 checks with the normal Python"
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --no-default-features --features free-threaded
if command -v maturin >/dev/null 2>&1; then
  step "Python: source package holds the Rust sources and no built library, installs with no C library"
  rm -rf target/sdist-out
  mkdir -p target/sdist-out
  (cd python && maturin sdist --out ../target/sdist-out)
  python3 -I - target/sdist-out <<'PY_SDIST'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("pyrmathoptimsmall-*.tar.gz"))
if len(archives) != 1:
    raise SystemExit("expected one source package, found " + str(len(archives)))
with tarfile.open(archives[0]) as tar:
    names = [n.split("/", 1)[1] for n in tar.getnames() if "/" in n]
need = ["Cargo.toml", "Cargo.lock", "src/lib.rs", "capi/Cargo.toml", "capi/src/lib.rs",
        "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
        "python/pyo3/src/keep.rs", "LICENSE-MIT", "LICENSE-APACHE"]
missing = [n for n in need if n not in names]
binary = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if missing or binary:
    raise SystemExit(f"source package: missing {missing}, built files {binary}")
print("source package:", archives[0].name, "has the sources, the lock files, both licences, no built file")
PY_SDIST
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-optim-small-wasm --example fixture_results > target/python/fixture_results.tsv
  bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv || fail "source package install check failed"
else
  echo "SKIPPED: maturin is not installed; source package check"
fi

PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if out=$(podchecker -warnings -warnings "$f" 2>&1); then
      if printf '%s\n' "$out" | grep -E '\*\*\* (ERROR|WARNING)' ; then
        exit 1
      fi
    else
      printf '%s\n' "$out"
      exit 1
    fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# Check critic exception syntax before running perlcritic.
for f in $PERL_FILES; do
  perl -ne 'if (/##\s*no\s+critic\b/ && !/## no critic \([A-Za-z]\w*(?:::\w+)+\) -- \S/) { die "$ARGV:$.: critic exception needs a policy and reason\n" }' "$f"
done
perlcritic --profile perl/.perlcriticrc $PERL_FILES

step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-optim-small-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-optim-small-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_OPTIM_SMALL_LIB="$PWD/target/release/libricemath_optim_small_capi.so" RICEMATH_OPTIM_SMALL_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball builds and tests outside the repository"
perl_root=$PWD
perl_build=$(mktemp -d)
perl_unpack=$(mktemp -d)
trap 'rm -rf "$perl_build" "$perl_unpack"' EXIT
cp -R perl/. "$perl_build/"
(cd "$perl_build" && perl Makefile.PL && make distcheck && make distmeta && make dist)
tar -xzf "$perl_build/Math-RiceMath-OptimSmall-v0.1.2.tar.gz" -C "$perl_unpack"
(cd "$perl_unpack/Math-RiceMath-OptimSmall-v0.1.2" && perl Makefile.PL \
  && RICEMATH_OPTIMSMALL_LIB="$perl_root/target/release/libricemath_optim_small_capi.so" make test)

step "R: install the package r/ and run its testthat tests"
mkdir -p target/rlib
R CMD INSTALL --no-test-load -l target/rlib r
RICEMATH_OPTIMSMALL_LIBDIR="$PWD/target/release" R_LIBS="$PWD/target/rlib" Rscript -e 'library(testthat); library(ricemathoptimsmall); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
bad_ignore=$(grep -rn 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style -- [^ ]' || true)
bad_pragma=$(grep -rn 'pragma Justify' matlab --include='*.m' | grep -vE 'Justify\([^,]+, *"[^"]+", *"[^"]+"\)' || true)
if [ -n "$bad_ignore$bad_pragma" ]; then
  printf '%s\n' "$bad_ignore" "$bad_pragma" "a lint exception needs a reason (mh:ignore_style -- <reason>)"
  exit 1
fi
mh_style matlab
mh_lint matlab
mh_metric --ci matlab
step "MATLAB: MEX gateway C lint"
OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -isystem "$OCT_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$OCT_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet --suppress="*:$OCT_INC/*" $M_INC -I "$OCT_INC" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-optim-small-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_optim_small_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_optimsmall_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-optim-small-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_OPTIM_SMALL_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ] && command -v node >/dev/null 2>&1; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: node or excel/tools/addin.mjs is missing"
fi
step "Excel: tsc --strict --noEmit"
if command -v tsc >/dev/null 2>&1; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  else
    echo "SKIPPED: @types/node is missing; Excel test types"
  fi
else
  echo "SKIPPED: tsc is missing"
fi
step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'PY_EXCEL'
from pathlib import Path
import re

for path in sorted(Path("excel").rglob("*")):
    if path.suffix not in {".ts", ".mjs", ".js"}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if re.search(r"eslint-disable", line) and not re.fullmatch(
            r"\s*// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*", line
        ):
            raise SystemExit(f"{path}:{number}: lint exception needs a rule and -- <reason>")
PY_EXCEL
if command -v eslint >/dev/null 2>&1 && [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
else
  echo "SKIPPED: eslint or typescript-eslint is missing"
fi
if command -v prettier >/dev/null 2>&1; then
  prettier --config excel/package.json --check excel
else
  echo "SKIPPED: prettier is missing"
fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ] && command -v node >/dev/null 2>&1; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: node or excel/manifest.xml is missing"
fi
step "Excel: custom functions under Node over the wasm module"
if command -v node >/dev/null 2>&1 && [ -f "$WASM_FILE" ]; then
  cp "$WASM_FILE" target/wasm/ricemath_optim_small_wasm.wasm
  cargo run --offline --locked $J --quiet -p ricemath-optim-small-wasm --example fixture_results > target/wasm/fixture_results.tsv
  RICEMATH_OPTIM_SMALL_WASM="$PWD/target/wasm/ricemath_optim_small_wasm.wasm" RICEMATH_OPTIM_SMALL_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
else
  echo "SKIPPED: node or WebAssembly module file is missing; Excel tests"
fi
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ] && command -v node >/dev/null 2>&1 && command -v tsc >/dev/null 2>&1; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: node, tsc or excel/tools/addin.mjs is missing"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_ready() {
  if ! command -v "$XLL_CC" >/dev/null 2>&1; then echo "SKIPPED: XLL compiler $XLL_CC is missing"; return 1; fi
  if ! rustup target list --installed | grep -qx "$XLL_TARGET"; then echo "SKIPPED: XLL Rust target $XLL_TARGET is missing"; return 1; fi
}
XLL_FLAGS="-std=c11 -O2 -static-libgcc -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
if xll_ready; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-optim-small-capi
fi
step "XLL: cross build with -Werror"
if xll_ready; then
  mkdir -p target/xll
  XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-optim-small-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
  XLL_NATIVE=${XLL_NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_optim_small_capi.a"
  $XLL_CC $XLL_FLAGS -shared excel-xll/src/xll.c "$XLL_LIB" $XLL_NATIVE -o target/xll/ricemath_optimsmall.xll
  $XLL_CC $XLL_FLAGS excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/reference.c "$XLL_LIB" $XLL_NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if xll_ready; then
  XLL_SYSROOT=$($XLL_CC -print-sysroot)
  XLL_WINDOWS_INCLUDE="${XLL_SYSROOT}/usr/$($XLL_CC -dumpmachine)/include"
  if [ ! -d "$XLL_WINDOWS_INCLUDE" ]; then XLL_WINDOWS_INCLUDE="/usr/$($XLL_CC -dumpmachine)/include"; fi
  if command -v clang-tidy >/dev/null 2>&1; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/reference.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_WINDOWS_INCLUDE"
  else echo "SKIPPED: clang-tidy is missing; XLL"; fi
  if command -v cppcheck >/dev/null 2>&1; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/reference.c
  else echo "SKIPPED: cppcheck is missing; XLL"; fi
fi
step "XLL: UDF harness under wine"
if xll_ready; then
  if command -v wine >/dev/null 2>&1; then
    cargo run --offline --locked $J --quiet -p ricemath-optim-small-wasm --example fixture_results > target/xll/fixture_results.tsv
    WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_optimsmall.xll target/xll/fixture_results.tsv tests/fixtures
  else echo "SKIPPED: wine is missing; XLL harness"; fi
fi

step "Fortran: fpm build and test over the C library (fortran/)"
cargo build --offline --locked $J --release -p ricemath-optim-small-capi
# A folder with only the static library, so the linker cannot pick the shared one.
mkdir -p target/fortran/lib
cp target/release/libricemath_optim_small_capi.a target/fortran/lib/
(cd fortran && fpm test --flag "-std=f2018 -Wall -Wextra -Werror -Wno-unused-dummy-argument -fcheck=all" --link-flag "-L$PWD/../target/fortran/lib")

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

printf '\nGATE GREEN\n'
