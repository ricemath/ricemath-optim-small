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


def slug(heading: str) -> str:
    s = re.sub(r"[^\w\s-]", "", heading.strip().lower())
    return re.sub(r"\s", "-", s)


def discover(root: Path) -> dict:
    """Public functions of src/*.rs: name -> (file, line index)."""
    found = {}
    for path in sorted((root / "src").glob("*.rs")):
        if path.name == "lib.rs":
            continue
        lines = path.read_text().splitlines()
        pub_types = set(re.findall(r"^pub (?:struct|enum) (\w+)", "\n".join(lines), re.MULTILINE))
        owner = None
        for i, line in enumerate(lines):
            if line.startswith("#[cfg(test)]"):
                break
            m = re.match(r"impl(?:<[^>]*>)? (\w+)", line)
            if line.startswith("impl"):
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


def read_lines(p: Path) -> list:
    return [x for x in p.read_text().splitlines() if x.strip()] if p.exists() else []


def load(root: Path):
    def toml(p):
        return tomllib.loads((root / p).read_text()) if (root / p).exists() else {}
    works, funcs = toml(BIB + "/works.toml"), toml(BIB + "/functions.toml")
    gaps = {}
    for x in read_lines(root / GAPS):
        name, _, reason = x.partition("\t")
        gaps[name] = reason
    return works, funcs, gaps, {x.strip() for x in read_lines(root / FIRST)}


def headings(root: Path, target: str):
    path, _, anchor = target.partition("#")
    p = root / path
    if not p.is_file():
        return False
    return anchor in {slug(h) for h in re.findall(r"^#+\s+(.*)$", p.read_text(), re.MULTILINE)}


def complete(name, funcs, root, seen=()):
    e = funcs.get(name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return complete(e.get("of", ""), funcs, root, seen + (name,))
    if not headings(root, e.get("method", "")):
        return False
    if kind in ("definition", "derived"):
        return True
    return any(r.get("read") in ("direct", "via") and r.get("locator") not in (None, "", "missing")
               for r in e.get("refs", []))


def covered(name, funcs):
    if name in funcs:
        return True
    return "::" in name and name.split("::")[0] + "::*" in funcs


def spec_errors(root, works, funcs):
    best = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            w = r.get("work")
            best[w] = max(best.get(w, 0), RANK.get(r.get("read"), 0))
    errs = []
    for p in sorted((root / "spec").glob("*.yaml")) if (root / "spec").is_dir() else []:
        cur = {}
        for line in p.read_text().splitlines() + ["  - end"]:
            s = line.strip()
            if s.startswith("- "):
                w = cur.get("work")
                if w is not None:
                    if w not in works:
                        errs.append(f"{p.name}: citation work '{w}' is not in works.toml")
                    elif RANK.get(cur.get("read"), 0) > best.get(w, 0):
                        errs.append(f"{p.name}: citation of '{w}' says read: {cur.get('read')}; "
                                    f"the register allows at most {max(k for k, v in RANK.items() if v == best.get(w, 0))}")
                cur = {}
            m = re.match(r"(?:- )?(work|read):\s*(\S+)", s)
            if m:
                cur[m.group(1)] = m.group(2).strip('"')
    return errs


def check_data(root, works, funcs, gaps, first, found):
    errs = []
    for name, (f, _) in sorted(found.items()):
        if not covered(name, funcs) and name not in gaps:
            errs.append(f"{name} ({f}): no entry; add [\"{name}\"] to {BIB}/functions.toml "
                        f"or a line 'name<TAB>reason' to {GAPS}")
    for name, e in funcs.items():
        base = name.removesuffix("::*")
        if not (any(k == name or k.startswith(base + "::") for k in found)):
            errs.append(f"{name}: does not exist in src/; remove it from functions.toml")
        kind = e.get("kind")
        if kind not in KINDS:
            errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
            continue
        if kind == "same-as":
            if e.get("of") not in funcs or e.get("refs"):
                errs.append(f"{name}: same-as needs `of` = a function with an entry, and no refs")
            continue
        if not headings(root, e.get("method", "")):
            errs.append(f"{name}: method heading missing; write the section "
                        f"and set method = \"docs/methods/<module>.md#<heading>\"")
        for r in e.get("refs", []):
            w = r.get("work")
            if w not in works:
                errs.append(f"{name}: ref names no work: {w}; add it to works.toml")
            if r.get("read") not in READS or r.get("role") not in ROLES:
                errs.append(f"{name}: ref {w}: read is direct, via or none; role is one of {sorted(ROLES)}")
            if r.get("read") == "via" and r.get("via") not in works:
                errs.append(f"{name}: ref {w}: read is via, so `via` must be a key of works.toml")
            if r.get("read") in ("direct", "via") and not r.get("locator"):
                errs.append(f"{name}: ref {w}: a direct or via ref needs a locator (or write \"missing\")")
    for name, w in works.items():
        if w.get("kind") not in WORK_KINDS or not w.get("authors") or not w.get("title"):
            errs.append(f"work {name}: needs kind {sorted(WORK_KINDS)}, authors and title")
    for name in sorted(set(funcs) | set(found)):
        if name in found and name not in gaps and not covered(name, funcs):
            continue
        done = complete(name, funcs, root) if name in funcs else False
        if name in funcs and done and name in gaps:
            errs.append(f"{name}: complete, so remove it from {GAPS}")
        if name in funcs and not done and name not in gaps:
            errs.append(f"{name}: not complete; add '{name}<TAB>reason' to {GAPS}")
    for name in gaps:
        if name not in first:
            errs.append(f"{name}: gap name is not in {FIRST}; the list only gets shorter")
        if name not in found:
            errs.append(f"{name}: gap name does not exist in src/")
    return errs + spec_errors(root, works, funcs)


def cite(w):
    a = w.get("authors", [])
    who = a[0] if len(a) == 1 else (a[0] + " et al." if len(a) > 2 else " and ".join(a))
    year = w.get("year")
    out = f"{who}" + (f" ({year})" if year else "") + f", {w.get('title', '')}"
    for k in ("container", "publisher"):
        if w.get(k):
            out += ", " + w[k]
    if w.get("volume"):
        out += " " + str(w["volume"]) + (f"({w['issue']})" if w.get("issue") else "")
    if w.get("pages"):
        out += ", pages " + w["pages"]
    return out


def read_words(r, works):
    if r.get("read") == "direct":
        return "read directly"
    if r.get("read") == "via":
        return "taken from " + works.get(r.get("via"), {}).get("title", r.get("via", "?")) + ", which was read"
    return "not read"


def status(name, funcs, gaps, root):
    return "complete" if complete(name, funcs, root) else "open: " + gaps.get(name, "no source read")


def doc_block(name, e, works, funcs, gaps, root):
    out = ["/// # References", "///"]
    if e.get("kind") == "same-as":
        out.append(f"/// Same method as `{e['of']}`; see its sources.")
    else:
        out.append(f"/// - How it works: `{e.get('method', '')}`.")
        for r in e.get("refs", []):
            w = works.get(r.get("work"), {})
            out.append(f"/// - {cite(w)}; locator: {r.get('locator', 'missing')}; "
                       f"{r.get('role')}; {read_words(r, works)}.")
        if not e.get("refs"):
            out.append(f"/// - Kind: {e.get('kind')}; the method section states the derivation or definition.")
    out.append(f"/// - Status: {status(name, funcs, gaps, root)}.")
    return out


def patch_rust(lines, idx, block):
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
    if s is not None:
        e = next((i for i in range(s + 1, len(doc)) if doc[i].lstrip().startswith("/// # ")), len(doc))
        new = doc[:s] + block + ([pad + "///"] if e < len(doc) else []) + doc[e:]
    else:
        e = next((i for i, x in enumerate(doc) if x.strip() == "/// # See also"), None)
        if e is None:
            new = doc + [pad + "///"] + block
        else:
            new = doc[:e] + block + [pad + "///"] + doc[e:]
    return lines[:k] + new + lines[j:]


def generate(root, works, funcs, gaps, found):
    out = {}
    used = {}
    for name, e in funcs.items():
        for r in e.get("refs", []):
            used.setdefault(r.get("work"), []).append((name, r))
    bib, page = [], ["# Sources and methods", "",
                     "Generated by `tools/bibliography.py --write`. Do not edit by hand.", ""]
    for key, w in works.items():
        fields = [f"  author = {{{' and '.join(w['authors'])}}}", f"  title = {{{w['title']}}}"]
        for k in ("year", "container", "volume", "issue", "pages", "publisher", "edition", "doi", "url"):
            if w.get(k):
                fields.append(f"  {k if k != 'container' else 'journal'} = {{{w[k]}}}")
        bib.append(f"@misc{{{key},\n" + ",\n".join(fields) + "\n}\n")
        page += [f"## {key}", "", cite(w) + ".", ""]
        page.append(f"Kind: {w['kind']}. Data checked: {w.get('checked', 'no')}.")
        page.append("")
        for n, r in used.get(key, []):
            page.append(f"- `{n}`: {r.get('role')}, locator {r.get('locator', 'missing')}; {read_words(r, works)}.")
        if not used.get(key):
            page.append("- No function uses this work yet.")
        page.append("")
    total = len(found)
    done = sum(1 for n in found if complete(n, funcs, root))
    page += ["## Functions", ""]
    for n in sorted(found):
        page.append(f"- `{n}`: {status(n, funcs, gaps, root) if covered(n, funcs) or n in gaps else 'no entry'}")
    out[BIB + "/works.bib"] = "\n".join(bib)
    out[PAGE] = "\n".join(page) + "\n"
    by_file = {}
    for name, e in funcs.items():
        if name in found:
            by_file.setdefault(found[name][0], []).append(name)
    for f, names in by_file.items():
        p = root / "src" / f
        lines = p.read_text().splitlines()
        for name in sorted(names, key=lambda n: -found[n][1]):
            lines = patch_rust(lines, found[name][1], doc_block(name, funcs[name], works, funcs, gaps, root))
        out["src/" + f] = "\n".join(lines) + "\n"
    fp = root / FUNCS
    if fp.exists():
        lines = fp.read_text().split("\n")
        starts = [i for i, x in enumerate(lines) if re.match(r"#{2,3} ", x)] + [len(lines)]
        res = lines[:starts[0]]
        for a, b in itertools.pairwise(starts):
            sec = [x for x in lines[a:b] if not x.startswith("**Sources:**")]
            name = lines[a].lstrip("# ").strip("` ")
            if lines[a].startswith("###") and name in funcs:
                while sec and not sec[-1].strip():
                    sec.pop()
                e = funcs[name]
                refs = "; ".join(cite(works[r["work"]]) for r in e.get("refs", []) if r.get("work") in works)
                text = (f"**Sources:** {refs or e.get('kind')}. Method: `{e.get('method', '')}`. "
                        f"Status: {status(name, funcs, gaps, root)}.")
                sec += ["", text, ""]
            res += sec
        out[FUNCS] = "\n".join(res)
    rp = root / "README.md"
    if rp.exists():
        line = (f"**Sources:** {done} of {total} public functions have a complete source and method; "
                f"the others are listed with a reason. See [the register](docs/pages/bibliography.md).")
        rl = rp.read_text().split("\n")
        k = next((n for n, x in enumerate(rl) if x.startswith("**Sources:**")), None)
        if k is not None:
            rl[k] = line
        else:
            i = next((n for n, x in enumerate(rl) if x.startswith("**Languages:**")), 0)
            rl[i + 1:i + 1] = ["", line]
        out["README.md"] = "\n".join(rl)
    return out


def main(argv):
    root = Path(".")
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1])
    works, funcs, gaps, first = load(root)
    found = discover(root)
    if "--check" in argv:
        errs = check_data(root, works, funcs, gaps, first, found)
        if not errs:
            for path, text in generate(root, works, funcs, gaps, found).items():
                p = root / path
                if not p.exists() or p.read_text() != text:
                    errs.append(f"{path}: differs from what --write gives; run tools/bibliography.py --write")
        for e in errs:
            print("bibliography: " + e)
        if errs:
            return 1
        print("bibliography: ok")
        return 0
    if "--write" in argv:
        errs = check_data(root, works, funcs, gaps, first, found)
        hard = [e for e in errs if "differs" not in e]
        if hard:
            print("\n".join("bibliography: " + e for e in hard))
            return 1
        for path, text in generate(root, works, funcs, gaps, found).items():
            (root / path).parent.mkdir(parents=True, exist_ok=True)
            (root / path).write_text(text)
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
