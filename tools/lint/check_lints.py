"""Lint standard v1 check (standard library only): python3 -I tools/lint/check_lints.py.

R1 the root Cargo.toml holds the two [workspace.lints.*] tables exactly; every Cargo.toml of
   the workspace has `[lints]` `workspace = true` and no `[lints.*]` table; src/lib.rs has
   `#![forbid(unsafe_code)]`.
R2 tools/lint/clippy.toml, ruff.toml, clang-tidy.yaml and .cargo/config.toml equal the texts
   of the standard (blank and `#` lines ignored); the compilerOptions of tsconfig.lint.json
   equal the standard (json).
R3 no `allow(` lint attribute (also in cfg_attr) in .rs files; each `expect(` attribute has
   `reason = "`; in .py files a noqa comment is allowed only in python/tests/test_replay.py,
   at most three, each with the S603 code only on a `subprocess.run(` line, and
   a `# reason: <text>` comment on the line above.
R4 per file, the lint names in `#[expect(..)]` / `#![expect(..)]` (before `reason`) plus each
   NOLINT, NOLINTNEXTLINE, cppcheck-suppress and `//nolint:` marker, counted, equal
   tools/lint/baseline.txt (`<path> <count>` lines).
R5 tools/lint/ruff-baseline.toml holds only `extend = "ruff.toml"` and
   `[lint.extend-per-file-ignores]`; when ruff is on PATH, the (file, code) pairs of
   `ruff check --config tools/lint/ruff.toml --output-format json` over the .py files of
   tools/ and tests/ equal its pairs.
R6 `--self-test`: a temporary copy (no target/) passes, and fails after each of:
   `#[allow(dead_code)]` in src/lib.rs; pedantic set to "warn"; an unlisted
   `#[expect(clippy::unwrap_used, reason = "x")]` in src.
Prints `check_lints: <path>: <fault>` per fault and exits 1; else
`lint standard v1: ok, <N> baseline exceptions`.
"""

from __future__ import annotations

import asyncio
import json
import os
import pathlib
import re
import shutil
import sys
import tempfile

SKIP = {"target", ".git", "node_modules"}

RUST_TABLE = """[workspace.lints.rust]
rust_2018_idioms = { level = "deny", priority = -1 }
missing_docs = "deny"
missing_debug_implementations = "deny"
unreachable_pub = "deny"
trivial_casts = "deny"
trivial_numeric_casts = "deny"
unused_qualifications = "deny"
unsafe_op_in_unsafe_fn = "deny"
"""

CLIPPY_TABLE = """[workspace.lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "deny", priority = -1 }
many_single_char_names = "allow"
allow_attributes = "deny"
allow_attributes_without_reason = "deny"
cognitive_complexity = "deny"
dbg_macro = "deny"
expect_used = "deny"
float_cmp_const = "deny"
indexing_slicing = "deny"
lossy_float_literal = "deny"
multiple_unsafe_ops_per_block = "deny"
panic = "deny"
print_stderr = "deny"
print_stdout = "deny"
std_instead_of_core = "deny"
todo = "deny"
undocumented_unsafe_blocks = "deny"
unimplemented = "deny"
unreachable = "deny"
unwrap_used = "deny"
"""

TEXTS = {
    ".cargo/config.toml": """[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
""",
    "tools/lint/clippy.toml": """cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
""",
    "tools/lint/ruff.toml": """line-length = 100

[lint]
select = ["ALL"]
ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", """
    """"CPY001", "INP001", "S101", "T201"]
""",
    "tools/lint/clang-tidy.yaml": """Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,"""
    """performance-*,portability-*,readability-*,-bugprone-easily-swappable-parameters,"""
    """-readability-identifier-length,-readability-magic-numbers,"""
    """-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,"""
    """-cert-err33-c,-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'
WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
""",
}

TSCONFIG = {"strict": True, "allowJs": True, "checkJs": True, "noEmit": True,
            "noUnusedLocals": True, "noUnusedParameters": True, "noImplicitReturns": True,
            "noFallthroughCasesInSwitch": True, "exactOptionalPropertyTypes": True,
            "noImplicitOverride": True, "target": "es2022", "lib": ["es2022", "dom"],
            "module": "nodenext", "moduleResolution": "nodenext", "types": []}

ATTRIBUTE = re.compile(r"#!?\[(.*?)\]", re.DOTALL)
EXPECT = re.compile(r'\bexpect\s*\(((?:"(?:\\.|[^"\\])*"|[^)"])*?)\)', re.DOTALL)
ALLOW = re.compile(r"#!?\[\s*(?:allow\s*\(|cfg_attr\s*\([^\]]*\ballow\s*\()")
MARKERS = re.compile(r"NOLINTNEXTLINE|NOLINT|cppcheck-suppress|//nolint:")
NOQA = "# " + "noqa"
NOQA_FILE = "python/tests/test_replay.py"
NOQA_CODES = NOQA + ": S603"
NOQA_MAX = 3
REASON = "# reason: "


def significant(text: str) -> list[str]:
    """Return the lines that are neither blank nor `#` comments, stripped."""
    return [ln.strip() for ln in text.splitlines() if ln.strip() and not ln.strip().startswith("#")]


def files(root: pathlib.Path, suffixes: tuple[str, ...]) -> list[pathlib.Path]:
    """Return the files with the suffixes under root, outside target/, .git/, node_modules/."""
    found = []
    for directory, children, names in os.walk(root):
        children[:] = [name for name in children if name not in SKIP]
        found.extend(pathlib.Path(directory) / name for name in names
                     if pathlib.Path(name).suffix in suffixes)
    return sorted(found)


def table(text: str, header: str) -> str:
    """Return a TOML table (header line to the next table header), comment lines dropped."""
    lines = text.splitlines()
    if header not in lines:
        return ""
    start = lines.index(header)
    out = [header]
    for ln in lines[start + 1:]:
        if ln.startswith("["):
            break
        if ln.strip() and not ln.strip().startswith("#"):
            out.append(ln.strip())
    return "\n".join(out)


def check_r1(root: pathlib.Path) -> list[str]:
    """R1: the lint tables, the member `[lints]` tables and the unsafe code ban."""
    faults = []
    text = (root / "Cargo.toml").read_text(encoding="utf-8")
    for want in (RUST_TABLE, CLIPPY_TABLE):
        header = want.splitlines()[0]
        if table(text, header) != "\n".join(significant(want)):
            faults.append(f"Cargo.toml: {header} differs from lint standard v1")
    for path in files(root, (".toml",)):
        if path.name != "Cargo.toml":
            continue
        t = path.read_text(encoding="utf-8")
        rel = path.relative_to(root)
        if table(t, "[lints]") != "[lints]\nworkspace = true":
            faults.append(f"{rel}: needs [lints] with workspace = true and nothing else")
        if re.search(r"^\[lints\.", t, re.MULTILINE):
            faults.append(f"{rel}: has an own [lints.*] table")
    lib = root / "src" / "lib.rs"
    if "#![forbid(unsafe_code)]" not in lib.read_text(encoding="utf-8"):
        faults.append("src/lib.rs: missing #![forbid(unsafe_code)]")
    return faults


def check_r2(root: pathlib.Path) -> list[str]:
    """R2: the fixed texts of tools/lint/ and .cargo/config.toml."""
    faults = []
    for rel, want in TEXTS.items():
        path = root / rel
        if not path.is_file() or significant(path.read_text(encoding="utf-8")) != significant(want):
            faults.append(f"{rel}: differs from lint standard v1")
    ts = root / "tools" / "lint" / "tsconfig.lint.json"
    try:
        options = json.loads(ts.read_text(encoding="utf-8"))["compilerOptions"]
    except (OSError, ValueError, KeyError):
        options = None
    if options != TSCONFIG:
        faults.append("tools/lint/tsconfig.lint.json: compilerOptions differ from lint standard v1")
    return faults


def counts(root: pathlib.Path) -> tuple[list[str], dict[str, int]]:
    """R3 faults, and the exceptions per file of R4."""
    faults: list[str] = []
    found: dict[str, int] = {}
    for path in files(root, (".rs", ".c", ".h", ".go", ".py")):
        rel = str(path.relative_to(root))
        text = path.read_text(encoding="utf-8", errors="replace")
        n = 0
        if path.suffix == ".rs":
            if ALLOW.search(text):
                faults.append(f"{rel}: an allow( lint attribute (use #[expect(lint, reason)])")
            attributes = (attribute.group(1) for attribute in ATTRIBUTE.finditer(text))
            for m in (match for attribute in attributes for match in EXPECT.finditer(attribute)):
                body = m.group(1)
                if 'reason = "' not in body:
                    faults.append(f"{rel}: an expect( attribute without reason")
                lints = body.split("reason")[0]
                n += len([x for x in re.split(r"[,\s]+", lints) if re.match(r"[a-z_:]+$", x)])
        if path.suffix == ".py" and NOQA in text:
            faults.extend(noqa_faults(rel, text))
        if path.suffix != ".py":
            n += len(MARKERS.findall(text))
        if n:
            found[rel] = n
    return faults, found


def noqa_faults(rel: str, text: str) -> list[str]:
    """R3: only the reasoned S603 lines of NOQA_FILE may carry a noqa comment."""
    if rel != NOQA_FILE:
        return [f"{rel}: a noqa comment (only {NOQA_FILE} may carry one)"]
    lines = text.splitlines()
    hits = [i for i, line in enumerate(lines) if NOQA in line]
    faults = []
    if len(hits) > NOQA_MAX:
        faults.append(f"{rel}: more than {NOQA_MAX} noqa comments")
    for i in hits:
        if not lines[i].rstrip().endswith(NOQA_CODES) or "subprocess.run(" not in lines[i]:
            faults.append(f"{rel}:{i + 1}: a noqa comment is not `{NOQA_CODES}` on subprocess.run(")
        above = lines[i - 1].strip() if i else ""
        if not above.startswith(REASON) or not above[len(REASON):].strip():
            faults.append(f"{rel}:{i + 1}: a noqa comment without reason")
    return faults


def baseline(root: pathlib.Path) -> dict[str, int]:
    """Read tools/lint/baseline.txt."""
    folder = root / "tools" / "lint" / "baseline.d"
    texts = [p.read_text(encoding="utf-8") for p in sorted(folder.glob("*.txt"))]
    if not texts:
        texts = [(root / "tools" / "lint" / "baseline.txt").read_text(encoding="utf-8")]
    out = {}
    for ln in "\n".join(texts).splitlines():
        if ln.strip() and not ln.startswith("#"):
            path, n = ln.split()
            if path[0] == "-":
                out.pop(path[1:], None)
            else:
                out[path] = int(n)
    return out


async def run_tool(argv: list[str], cwd: pathlib.Path) -> tuple[str, str]:
    """Run a tool found by shutil.which with fixed arguments; return its stdout and stderr."""
    proc = await asyncio.create_subprocess_exec(
        *argv, cwd=cwd, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE)
    out, err = await proc.communicate()
    return out.decode(errors="replace"), err.decode(errors="replace")


def check_r5(root: pathlib.Path) -> list[str]:
    """R5: the ruff baseline form, and its pairs when ruff is installed."""
    path = root / "tools" / "lint" / "ruff-baseline.toml"
    lines = significant(path.read_text(encoding="utf-8"))
    if lines[:2] != ['extend = "ruff.toml"', "[lint.extend-per-file-ignores]"]:
        return ["tools/lint/ruff-baseline.toml: must hold only extend and the per-file table"]
    listed = set()
    for ln in lines[2:]:
        m = re.match(r'"([^"]+)"\s*=\s*\[(.*)\]$', ln)
        if not m:
            return [f"tools/lint/ruff-baseline.toml: bad line {ln}"]
        listed |= {(m.group(1), c.strip().strip('"')) for c in m.group(2).split(",") if c.strip()}
    ruff = shutil.which("ruff")
    py = [str(p.relative_to(root)) for p in files(root, (".py",))
          if p.relative_to(root).parts[0] in ("tools", "tests")]
    if not ruff or not py:
        return []
    argv = [ruff, "check", "--config", "tools/lint/ruff.toml", "--output-format", "json",
            "--exit-zero", *py]
    stdout, stderr = asyncio.run(run_tool(argv, root))
    try:
        found = {(str(pathlib.Path(d["filename"]).resolve().relative_to(root.resolve())), d["code"])
                 for d in json.loads(stdout or "[]")}
    except ValueError:
        return [f"ruff: no json output: {stderr.strip()[:200]}"]
    if found != listed:
        return [(f"tools/lint/ruff-baseline.toml: pairs differ from ruff: extra "
                 f"{sorted(listed - found)}, missing {sorted(found - listed)}")]
    return []


def check(root: pathlib.Path) -> tuple[list[str], int]:
    """Run R1 to R5; return the faults and the number of baseline exceptions."""
    faults = check_r1(root) + check_r2(root)
    r3, found = counts(root)
    faults += r3
    base = baseline(root)
    for rel in sorted(set(found) | set(base)):
        if found.get(rel, 0) != base.get(rel, 0):
            faults.append(f"{rel}: {found.get(rel, 0)} lint exceptions, "
                          f"tools/lint/baseline.txt says {base.get(rel, 0)}")
    faults += check_r5(root)
    return faults, sum(found.values())


def self_test(root: pathlib.Path) -> list[str]:
    """R6: a clean copy passes, and each of three planted faults fails."""
    faults = []
    plants = [
        ("src/lib.rs", lambda t: t.replace(
            "#![forbid(unsafe_code)]", "#![forbid(unsafe_code)]\n#[allow(dead_code)]\nfn x() {}")),
        ("Cargo.toml", lambda t: t.replace('pedantic = { level = "deny", priority = -1 }',
                                           'pedantic = { level = "warn", priority = -1 }')),
        ("src/lib.rs", lambda t: t + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn y() {}\n'),
        (NOQA_FILE, lambda t: t.replace(REASON, "# note: ")),
        ("python/tests/test_readme.py", lambda t: t + "\n# reason: other\n" + NOQA_CODES + "\n"),
    ]
    with tempfile.TemporaryDirectory() as tmp:
        copy = pathlib.Path(tmp) / "c"
        shutil.copytree(root, copy, ignore=shutil.ignore_patterns(*SKIP))
        if check(copy)[0]:
            faults.append("self-test: the clean copy fails")
        for rel, change in plants:
            path = copy / rel
            old = path.read_text(encoding="utf-8")
            path.write_text(change(old), encoding="utf-8")
            if not check(copy)[0]:
                faults.append(f"self-test: a planted fault in {rel} passes")
            path.write_text(old, encoding="utf-8")
    return faults


def main() -> None:
    """Run the check (or the self-test with --self-test)."""
    root = pathlib.Path(__file__).resolve().parents[2]
    if sys.argv[1:] == ["--self-test"]:
        faults = self_test(root)
        total = None
    else:
        faults, total = check(root)
    for f in faults:
        print(f"check_lints: {f}")
    if faults:
        sys.exit(1)
    if total is None:
        print("lint standard v1: self-test ok (5 planted faults found)")
    else:
        print(f"lint standard v1: ok, {total} baseline exceptions")


if __name__ == "__main__":
    main()
