"""Register of sources and methods for every public function.

Run: python3 -I tools/bibliography.py --check   (fails with the name and what to write)
     python3 -I tools/bibliography.py --write   (makes the generated files)
Option: --root DIR uses another repository root (the tests use it on small samples).
Standard library only.
"""

import itertools
import re
import sys
import tomllib
from dataclasses import dataclass
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
BIB = "docs/bibliography"
GAPS = "docs/missing-citations.txt"
FIRST = BIB + "/first-gaps.txt"
PAGE = "docs/pages/bibliography.md"
FUNCS = "docs/pages/functions.md"
CITE_KEYS = ("container", "publisher")
BIB_KEYS = ("year", "container", "volume", "issue", "pages", "publisher", "edition", "doi", "url")


def slug(heading: str) -> str:
    """Return the anchor of a markdown heading (lower case, no marks, hyphens)."""
    s = re.sub(r"[^\w\s-]", "", heading.strip().lower())
    return re.sub(r"\s", "-", s)


def read_lines(p: Path) -> list[str]:
    """Return the lines of a file that are not empty; none when the file is missing."""
    return [x for x in p.read_text().splitlines() if x.strip()] if p.exists() else []


def discover(root: Path) -> dict[str, tuple[str, int]]:
    """Return the public functions of src/*.rs as name -> (file, line index)."""
    found: dict[str, tuple[str, int]] = {}
    for path in sorted((root / "src").glob("*.rs")):
        if path.name != "lib.rs":
            found.update(_scan(path))
    return found


def _scan(path: Path) -> dict[str, tuple[str, int]]:
    """Return the public functions of one source file."""
    lines = path.read_text().splitlines()
    pub_types = set(re.findall(r"^pub (?:struct|enum) (\w+)", "\n".join(lines), re.MULTILINE))
    found: dict[str, tuple[str, int]] = {}
    owner = None
    for i, line in enumerate(lines):
        if line.startswith("#[cfg(test)]"):
            break
        if line.startswith("impl"):
            m = re.match(r"impl(?:<[^>]*>)? (\w+)", line)
            owner = m.group(1) if m and " for " not in line and m.group(1) in pub_types else None
        elif line.startswith("}"):
            owner = None
        m = re.match(r"pub (?:const )?fn (\w+)", line)
        if m:
            found[m.group(1)] = (path.name, i)
        m = re.match(r"    pub (?:const )?fn (\w+)", line)
        if m and owner:
            found[owner + "::" + m.group(1)] = (path.name, i)
    return found


def cite(w: dict) -> str:
    """Return a short citation text of a work."""
    a = w.get("authors", [])
    who = a[0] if len(a) == 1 else (a[0] + " et al." if len(a) > 2 else " and ".join(a))
    year = w.get("year")
    out = f"{who}" + (f" ({year})" if year else "") + f", {w.get('title', '')}"
    for k in CITE_KEYS:
        if w.get(k):
            out += ", " + w[k]
    if w.get("volume"):
        out += " " + str(w["volume"]) + (f"({w['issue']})" if w.get("issue") else "")
    if w.get("pages"):
        out += ", pages " + w["pages"]
    return out


@dataclass
class Reg:
    """The register: works, functions, gap list and the functions found in src/."""

    root: Path
    works: dict
    funcs: dict
    gaps: dict
    first: set
    found: dict

    def headings_ok(self, target: str) -> bool:
        """Return True when the method file exists and has the heading of the target."""
        path, _, anchor = target.partition("#")
        p = self.root / path
        if not p.is_file():
            return False
        return anchor in {slug(h) for h in re.findall(r"^#+\s+(.*)$", p.read_text(), re.MULTILINE)}

    def complete(self, name: str, seen: tuple = ()) -> bool:
        """Return True when the function is complete (see docs/bibliography/README.md)."""
        e = self.funcs.get(name)
        if e is None or name in seen:
            return False
        kind = e.get("kind")
        if kind == "same-as":
            return self.complete(e.get("of", ""), (*seen, name))
        if not self.headings_ok(e.get("method", "")):
            return False
        if kind in ("definition", "derived"):
            return True
        return any(
            r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing")
            for r in e.get("refs", [])
        )

    def covered(self, name: str) -> bool:
        """Return True when the name has an entry, or its type has a `Type::*` entry."""
        if name in self.funcs:
            return True
        return "::" in name and name.split("::", maxsplit=1)[0] + "::*" in self.funcs

    def status(self, name: str) -> str:
        """Return the status text of a function."""
        if self.complete(name):
            return "complete"
        return "open: " + self.gaps.get(name, "no source read")

    def spec_errors(self) -> list[str]:
        """Return the faults of the `work:` keys of the spec citations."""
        best: dict = {}
        for e in self.funcs.values():
            for r in e.get("refs", []):
                w = r.get("work")
                best[w] = max(best.get(w, 0), RANK.get(r.get("read"), 0))
        names = {v: k for k, v in RANK.items()}
        errs: list[str] = []
        specs = sorted((self.root / "spec").glob("*.yaml")) if (self.root / "spec").is_dir() else []
        for p in specs:
            errs += self._spec_file(p, best, names)
        return errs

    def _spec_file(self, p: Path, best: dict, names: dict) -> list[str]:
        """Return the faults of one spec file."""
        errs: list[str] = []
        cur: dict = {}
        for line in [*p.read_text().splitlines(), "  - end"]:
            s = line.strip()
            if s.startswith("- "):
                w = cur.get("work")
                if w is not None and w not in self.works:
                    errs.append(f"{p.name}: citation work '{w}' is not in works.toml")
                elif w is not None and RANK.get(cur.get("read"), 0) > best.get(w, 0):
                    errs.append(
                        f"{p.name}: citation of '{w}' says read: {cur.get('read')}; "
                        f"the register allows at most {names[best.get(w, 0)]}",
                    )
                cur = {}
            m = re.match(r"(?:- )?(work|read):\s*(\S+)", s)
            if m:
                cur[m.group(1)] = m.group(2).strip('"')
        return errs

    def ref_errors(self, name: str, e: dict) -> list[str]:
        """Return the faults of the refs and the method of one entry."""
        errs: list[str] = []
        if not self.headings_ok(e.get("method", "")):
            errs.append(
                f"{name}: method heading missing; write the section "
                'and set method = "docs/methods/<module>.md#<heading>"',
            )
        for r in e.get("refs", []):
            w = r.get("work")
            if w not in self.works:
                errs.append(f"{name}: ref names no work: {w}; add it to works.toml")
            if r.get("read") not in READS or r.get("role") not in ROLES:
                errs.append(
                    f"{name}: ref {w}: read is direct, via or none; role is {sorted(ROLES)}"
                )
            if r.get("read") == "via" and r.get("via") not in self.works:
                errs.append(f"{name}: ref {w}: read is via, so `via` must be a key of works.toml")
            if r.get("read") in ("direct", "via") and not r.get("locator"):
                errs.append(
                    f'{name}: ref {w}: a direct or via ref needs a locator (or write "missing")'
                )
        return errs

    def entry_errors(self) -> list[str]:
        """Return the faults of the entries of functions.toml and works.toml."""
        errs: list[str] = []
        for name, e in self.funcs.items():
            base = name.removesuffix("::*")
            if not any(k == name or k.startswith(base + "::") for k in self.found):
                errs.append(f"{name}: does not exist in src/; remove it from functions.toml")
            kind = e.get("kind")
            if kind not in KINDS:
                errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
            elif kind == "same-as":
                if e.get("of") not in self.funcs or e.get("refs"):
                    errs.append(
                        f"{name}: same-as needs `of` = a function with an entry, and no refs"
                    )
            else:
                errs += self.ref_errors(name, e)
        for name, w in self.works.items():
            if w.get("kind") not in WORK_KINDS or not w.get("authors") or not w.get("title"):
                errs.append(f"work {name}: needs kind {sorted(WORK_KINDS)}, authors and title")
        return errs

    def gap_errors(self) -> list[str]:
        """Return the faults of the gap list against the entries."""
        errs: list[str] = []
        for name, (f, _) in sorted(self.found.items()):
            if not self.covered(name) and name not in self.gaps:
                errs.append(
                    f'{name} ({f}): no entry; add ["{name}"] to {BIB}/functions.toml '
                    f"or a line 'name<TAB>reason' to {GAPS}",
                )
        for name in self.funcs:
            done = self.complete(name)
            if done and name in self.gaps:
                errs.append(f"{name}: complete, so remove it from {GAPS}")
            if not done and name not in self.gaps:
                errs.append(f"{name}: not complete; add '{name}<TAB>reason' to {GAPS}")
        for name in self.gaps:
            if name not in self.first:
                errs.append(f"{name}: gap name is not in {FIRST}; the list only gets shorter")
            if name not in self.found:
                errs.append(f"{name}: gap name does not exist in src/")
        return errs

    def data_errors(self) -> list[str]:
        """Return all faults of the data (not of the generated files)."""
        return self.entry_errors() + self.gap_errors() + self.spec_errors()

    def read_words(self, r: dict) -> str:
        """Return the read state of a ref in plain words."""
        if r.get("read") == "direct":
            return "read directly"
        if r.get("read") == "via":
            via = r.get("via", "?")
            return "taken from " + self.works.get(via, {}).get("title", via) + ", which was read"
        return "not read"

    def doc_block(self, name: str) -> list[str]:
        """Return the `# References` lines of the rustdoc of a function."""
        e = self.funcs[name]
        out = ["/// # References", "///"]
        if e.get("kind") == "same-as":
            out.append(f"/// Same method as `{e['of']}`; see its sources.")
        else:
            out.append(f"/// - How it works: `{e.get('method', '')}`.")
            for r in e.get("refs", []):
                w = self.works.get(r.get("work"), {})
                out.append(
                    f"/// - {cite(w)}; locator: {r.get('locator', 'missing')}; "
                    f"{r.get('role')}; {self.read_words(r)}.",
                )
            if not e.get("refs"):
                out.append(
                    f"/// - Kind: {e.get('kind')}; the method section states the derivation."
                )
        out.append(f"/// - Status: {self.status(name)}.")
        return out

    def bibliography(self) -> dict[str, str]:
        """Return works.bib and the bibliography page."""
        used: dict = {}
        for name, e in self.funcs.items():
            for r in e.get("refs", []):
                used.setdefault(r.get("work"), []).append((name, r))
        bib: list[str] = []
        page = [
            "# Sources and methods",
            "",
            "Generated by `tools/bibliography.py --write`. Do not edit.",
            "",
        ]
        for key, w in self.works.items():
            fields = [f"  author = {{{' and '.join(w['authors'])}}}", f"  title = {{{w['title']}}}"]
            fields += [
                f"  {'journal' if k == 'container' else k} = {{{w[k]}}}"
                for k in BIB_KEYS
                if w.get(k)
            ]
            bib.append(f"@misc{{{key},\n" + ",\n".join(fields) + "\n}\n")
            page += [f"## {key}", "", cite(w) + ".", ""]
            page += [f"Kind: {w['kind']}. Data checked: {w.get('checked', 'no')}.", ""]
            for n, r in used.get(key, []):
                page.append(
                    f"- `{n}`: {r.get('role')}, locator {r.get('locator', 'missing')}; "
                    f"{self.read_words(r)}.",
                )
            if not used.get(key):
                page.append("- No function uses this work yet.")
            page.append("")
        page += ["## Functions", ""]
        for n in sorted(self.found):
            known = self.covered(n) or n in self.gaps
            page.append(f"- `{n}`: {self.status(n) if known else 'no entry'}")
        return {BIB + "/works.bib": "\n".join(bib), PAGE: "\n".join(page) + "\n"}

    def rust_files(self) -> dict[str, str]:
        """Return the source files with the generated `# References` parts."""
        by_file: dict = {}
        for name in self.funcs:
            if name in self.found:
                by_file.setdefault(self.found[name][0], []).append(name)
        out = {}
        for f, names in by_file.items():
            lines = (self.root / "src" / f).read_text().splitlines()
            for name in sorted(names, key=lambda n: -self.found[n][1]):
                lines = patch_rust(lines, self.found[name][1], self.doc_block(name))
            out["src/" + f] = "\n".join(lines) + "\n"
        return out

    def functions_page(self) -> dict[str, str]:
        """Return docs/pages/functions.md with a Sources line for each function."""
        fp = self.root / FUNCS
        if not fp.exists():
            return {}
        lines = fp.read_text().split("\n")
        starts = [i for i, x in enumerate(lines) if re.match(r"#{2,3} ", x)] + [len(lines)]
        res = lines[: starts[0]]
        for a, b in itertools.pairwise(starts):
            sec = [x for x in lines[a:b] if not x.startswith("**Sources:**")]
            name = lines[a].lstrip("# ").strip("` ")
            if lines[a].startswith("###") and name in self.funcs:
                while sec and not sec[-1].strip():
                    sec.pop()
                e = self.funcs[name]
                refs = "; ".join(
                    cite(self.works[r["work"]])
                    for r in e.get("refs", [])
                    if r.get("work") in self.works
                )
                text = (
                    f"**Sources:** {refs or e.get('kind')}. Method: `{e.get('method', '')}`. "
                    f"Status: {self.status(name)}."
                )
                sec += ["", text, ""]
            res += sec
        return {FUNCS: "\n".join(res)}

    def readme(self) -> dict[str, str]:
        """Return README.md with one Sources line that has the true counts."""
        rp = self.root / "README.md"
        if not rp.exists():
            return {}
        done = sum(1 for n in self.found if self.complete(n))
        line = (
            f"**Sources:** {done} of {len(self.found)} public functions have a complete source and "
            "method; the others are listed with a reason. "
            "See [the register](docs/pages/bibliography.md)."
        )
        rl = rp.read_text().split("\n")
        k = next((n for n, x in enumerate(rl) if x.startswith("**Sources:**")), None)
        if k is not None:
            rl[k] = line
        else:
            i = next((n for n, x in enumerate(rl) if x.startswith("**Languages:**")), 0)
            rl[i + 1 : i + 1] = ["", line]
        return {"README.md": "\n".join(rl)}

    def generate(self) -> dict[str, str]:
        """Return every generated file: path -> text."""
        return {
            **self.bibliography(),
            **self.rust_files(),
            **self.functions_page(),
            **self.readme(),
        }


def patch_rust(lines: list[str], idx: int, block: list[str]) -> list[str]:
    """Put the `# References` block into the rustdoc above line idx."""
    pad = lines[idx][: len(lines[idx]) - len(lines[idx].lstrip())]
    block = [pad + x for x in block]
    j = idx
    while j > 0 and lines[j - 1].lstrip().startswith("#["):
        j -= 1
    k = j
    while k > 0 and lines[k - 1].lstrip().startswith("///"):
        k -= 1
    if k == j:
        return lines
    doc = lines[k:j]
    s = next((i for i, x in enumerate(doc) if x.strip() == "/// # References"), None)
    sep = [pad + "///"]
    if s is not None:
        e = next(
            (i for i in range(s + 1, len(doc)) if doc[i].lstrip().startswith("/// # ")), len(doc)
        )
        new = doc[:s] + block + (sep if e < len(doc) else []) + doc[e:]
    else:
        e = next((i for i, x in enumerate(doc) if x.strip() == "/// # See also"), None)
        new = doc + sep + block if e is None else doc[:e] + block + sep + doc[e:]
    return lines[:k] + new + lines[j:]


def load(root: Path) -> Reg:
    """Read the register files of a repository root."""

    def toml(p: str) -> dict:
        return tomllib.loads((root / p).read_text()) if (root / p).exists() else {}

    gaps = {}
    for x in read_lines(root / GAPS):
        name, _, reason = x.partition("\t")
        gaps[name] = reason
    first = {x.strip() for x in read_lines(root / FIRST)}
    return Reg(
        root, toml(BIB + "/works.toml"), toml(BIB + "/functions.toml"), gaps, first, discover(root)
    )


def run_check(reg: Reg) -> int:
    """Print the faults and return the exit status."""
    errs = reg.data_errors()
    if not errs:
        for path, text in reg.generate().items():
            p = reg.root / path
            if not p.exists() or p.read_text() != text:
                errs.append(
                    f"{path}: differs from what --write gives; run tools/bibliography.py --write"
                )
    for e in errs:
        sys.stdout.write("bibliography: " + e + "\n")
    if not errs:
        sys.stdout.write("bibliography: ok\n")
    return 1 if errs else 0


def run_write(reg: Reg) -> int:
    """Write the generated files; refuse when the data has faults."""
    errs = reg.data_errors()
    if errs:
        sys.stdout.write("".join("bibliography: " + e + "\n" for e in errs))
        return 1
    for path, text in reg.generate().items():
        (reg.root / path).parent.mkdir(parents=True, exist_ok=True)
        (reg.root / path).write_text(text)
    return 0


def main(argv: list[str]) -> int:
    """Run the command line."""
    root = Path(argv[argv.index("--root") + 1]) if "--root" in argv else Path()
    if "--check" in argv:
        return run_check(load(root))
    if "--write" in argv:
        return run_write(load(root))
    sys.stdout.write(__doc__ or "")
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
