"""Generate the PHP FFI declarations, the wrapper class and the function table from the C header.

Use ``python3 -I tools/gen_php.py`` to write the files and ``--check`` to find a stale file.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "include" / "ricemath_optimsmall.h"
DECL = ROOT / "php" / "src" / "declarations.h"
SPEC = ROOT / "php" / "src" / "Spec.php"
CLASS = ROOT / "php" / "src" / "OptimSmall.php"
PAGE = ROOT / "php" / "README.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
PREFIX = "rm_optimsmall_"
INT_TYPES = ("size_t", "uint32_t", "int32_t", "uint64_t", "uint8_t")
PHP_TYPE = {
    "float": "float",
    "int": "int",
    "arr_in": "array",
    "arr_io": "array",
    "cb": "callable",
    "opts": "?array",
}
UNITS = {
    "x": "unit of x",
    "a": "unit of x",
    "b": "unit of x",
    "lower": "unit of x",
    "upper": "unit of x",
    "value": "unit of f",
    "cost": "unit of f",
    "g": "unit of f per x",
    "p": "unit of p",
    "beta": "unit of beta",
}


@dataclass(frozen=True)
class Param:
    """One C parameter and the way PHP passes it."""

    kind: str
    name: str
    ctype: str
    const: bool


@dataclass(frozen=True)
class Func:
    """One C function."""

    name: str
    ret: str
    params: tuple[Param, ...]


def clean(text: str) -> str:
    """Remove comments, preprocessor lines and the extern block from the header text."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    lines = [ln for ln in text.splitlines() if not ln.lstrip().startswith("#")]
    text = "\n".join(lines)
    return re.sub(r'extern "C" \{|^\}\s*$', "", text, flags=re.MULTILINE)


def statements(text: str) -> list[str]:
    """Split the cleaned header text into one-line statements; braces nest."""
    out = []
    depth = 0
    start = 0
    for pos, char in enumerate(text):
        depth += (char == "{") - (char == "}")
        if char == ";" and depth == 0:
            one = " ".join(text[start:pos].split())
            start = pos + 1
            if one:
                out.append(one + ";")
    return out


def split_param(text: str) -> tuple[bool, str, bool, str]:
    """Return const, base type, pointer flag and name of one C parameter."""
    match = re.fullmatch(r"(const )?\s*([\w ]+?)\s*(\*)?\s*(\w+)", text.strip())
    if match is None:
        message = f"cannot parse parameter: {text}"
        raise ValueError(message)
    return bool(match.group(1)), match.group(2).strip(), bool(match.group(3)), match.group(4)


def pointer_kind(ctype: str, name: str, *, const: bool, follows: bool) -> str:
    """Return the PHP kind of a pointer parameter, or an empty text."""
    if follows:
        return "arr_in" if const else "arr_io"
    if ctype.startswith(PREFIX):
        return "struct_out"
    return "scalar_out" if name.startswith("out") else ""


def classify(raw: list[tuple[bool, str, bool, str]], index: int) -> str:
    """Return the PHP kind of the parameter at the index."""
    const, ctype, ptr, name = raw[index]
    follows = index + 1 < len(raw) and raw[index + 1][3] == name + "_len"
    fixed = {"detail": "detail", "work": "work"}
    kind = fixed.get(name, "")
    if not kind and ctype.startswith(PREFIX + "fn"):
        kind = "cb"
    elif not kind and ptr and ctype == "void":
        kind = "ctx"
    elif not kind and ctype.startswith(PREFIX + "options"):
        kind = "opts"
    elif not kind and name.endswith("_len") and index > 0 and raw[index - 1][2]:
        kind = "len"
    elif not kind and ptr:
        kind = pointer_kind(ctype, name, const=const, follows=follows)
    elif not kind:
        kind = "int" if ctype in INT_TYPES else "float"
    if not kind:
        message = f"cannot classify parameter {name}"
        raise ValueError(message)
    return kind


def parse_function(stmt: str) -> Func | None:
    """Parse a prototype statement; return None for a typedef."""
    match = re.fullmatch(rf"(.*?)\s*({PREFIX}\w+)\((.*)\);", stmt)
    if match is None or stmt.startswith("typedef"):
        return None
    if match.group(2) in {
        "rm_optimsmall_curve_value_batch", "rm_optimsmall_curve_value_batch_f32",
        "rm_optimsmall_curve_inverse_batch", "rm_optimsmall_curve_inverse_batch_f32",
    }:  # the other languages get the batch calls with a later task
        return None
    body = match.group(3).strip()
    raw = [] if body == "void" else [split_param(p) for p in body.split(",")]
    params = tuple(Param(classify(raw, i), r[3], r[1], r[0]) for i, r in enumerate(raw))
    return Func(match.group(2), match.group(1).replace(" ", ""), params)


def parse_structs(stmts: list[str]) -> dict[str, list[str]]:
    """Return the numeric field names of each struct."""
    out: dict[str, list[str]] = {}
    for stmt in stmts:
        match = re.match(r"typedef struct (\w+) \{(.*)\} \w+;", stmt)
        if match:
            fields = [f.split()[-1] for f in match.group(2).split(";") if f.strip()]
            out[match.group(1)] = [f for f in fields if "[" not in f]
    return out


def camel(name: str) -> str:
    """Return the camelCase PHP name of a C function name."""
    parts = name.removeprefix(PREFIX).split("_")
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


def visible(func: Func) -> list[Param]:
    """Return the parameters that the PHP caller gives."""
    return [p for p in func.params if p.kind in PHP_TYPE]


def php_method(func: Func) -> str:
    """Return the PHP source of the wrapper method."""
    args = visible(func)
    sig = ", ".join(f"{PHP_TYPE[p.kind]} ${p.name}" for p in args)
    names = ", ".join("$" + p.name for p in args)
    ret = "Result" if any(p.name == "detail" for p in func.params) else "int|string"
    return (
        f"    /** Call {func.name}. */\n"
        f"    public static function {camel(func.name)}({sig}): {ret}\n    {{\n"
        f"        return Native::call('{func.name}', [{names}]);\n    }}\n"
    )


def php_spec(func: Func) -> str:
    """Return one entry of the function table."""
    params = ", ".join(
        f"['{p.kind}', '{p.name}', '{p.ctype}', {str(p.const).lower()}]" for p in func.params
    )
    return f"        '{func.name}' => ['ret' => '{func.ret}', 'params' => [{params}]],\n"


def banner() -> str:
    """Return the first lines of a generated PHP file."""
    return (
        "<?php\n// DO NOT EDIT: generated by tools/gen_php.py from the C header.\n"
        "declare(strict_types=1);\n\nnamespace RiceMath\\OptimSmall;\n\n"
    )


def render_spec(funcs: list[Func], structs: dict[str, list[str]]) -> str:
    """Return the text of Spec.php."""
    rows = "".join(php_spec(f) for f in funcs)
    fields = "".join(
        f"        '{k}' => [{', '.join(repr(f) for f in v)}],\n" for k, v in structs.items()
    )
    return (
        banner() + "/** The function table made from the C header. */\nfinal class Spec\n{\n"
        "    public const FUNCTIONS = [\n" + rows + "    ];\n\n"
        "    public const STRUCTS = [\n" + fields + "    ];\n}\n"
    )


def render_class(funcs: list[Func]) -> str:
    """Return the text of OptimSmall.php."""
    body = "\n".join(php_method(f) for f in funcs)
    return (
        banner() + "/** One static method for each function of the C library. */\n"
        "final class OptimSmall\n{\n" + body + "}\n"
    )


def base_name(func: Func) -> str:
    """Return the function name without the prefix and the float suffix."""
    return func.name.removeprefix(PREFIX).removesuffix("_f32")


def table_row(func: Func, forms: list[str]) -> str:
    """Return one line of the function table of the page."""
    ins = ", ".join(
        f"`${p.name}` ({UNITS.get(p.name, 'as the input')})"
        if p.kind == "float"
        else f"`${p.name}`"
        for p in visible(func)
    )
    outs = [p.name for p in func.params if p.kind in ("arr_io", "struct_out", "scalar_out")]
    res = ", ".join(f"`{o}`" for o in outs) if outs else "value"
    names = " / ".join(f"`{camel(PREFIX + f)}`" for f in forms)
    cnames = " / ".join(f"`{PREFIX}{f}`" for f in forms)
    return f"| {names} | {cnames} | {ins or '-'} | {res} |"


def render_table(funcs: list[Func]) -> str:
    """Return the Markdown table of all functions."""
    groups: dict[str, list[Func]] = {}
    for func in funcs:
        groups.setdefault(base_name(func), []).append(func)
    head = [
        "| PHP call (`float` form) | C function | Inputs | Result |",
        "| --- | --- | --- | --- |",
    ]
    rows = [
        table_row(g[0], [base_name(x) + ("_f32" if x.name.endswith("_f32") else "") for x in g])
        for g in groups.values()
    ]
    return "\n".join(head + rows)


def render_page(funcs: list[Func]) -> str:
    """Return the page with the generated table between the markers."""
    page = PAGE.read_text(encoding="utf-8")
    start, stop = page.find(BEGIN), page.find(END)
    if start < 0 or stop < start:
        message = "php/README.md has no function table markers"
        raise ValueError(message)
    table = render_table(funcs)
    return page[: start + len(BEGIN)] + "\n" + table + "\n" + page[stop:]


def outputs(funcs: list[Func], stmts: list[str], structs: dict[str, list[str]]) -> dict[Path, str]:
    """Return the text of each generated file."""
    decl = ["/* DO NOT EDIT: generated by tools/gen_php.py from the C header. */"] + [
        s for s in stmts if "typedef" in s or PREFIX in s
    ]
    return {
        DECL: "\n".join(decl) + "\n",
        SPEC: render_spec(funcs, structs),
        CLASS: render_class(funcs),
        PAGE: render_page(funcs),
    }


def main(argv: list[str]) -> int:
    """Write the generated files, or with --check compare them."""
    stmts = statements(clean(HEADER.read_text(encoding="utf-8")))
    # The number forms of this language come with its own task (php/not-in-this-package.tsv).
    funcs = [f for f in (parse_function(s) for s in stmts)
             if f is not None and not f.name.endswith(("_ratio", "_i64"))]
    structs = {k: v for k, v in parse_structs(stmts).items() if k != "rm_ratio"}
    texts = outputs(funcs, stmts, structs)
    stale = [p for p, t in texts.items() if not p.exists() or p.read_text(encoding="utf-8") != t]
    if "--check" in argv:
        for path in stale:
            sys.stderr.write(f"stale: {path.relative_to(ROOT)}; run python3 -I tools/gen_php.py\n")
        return 1 if stale else 0
    for path in stale:
        path.write_text(texts[path], encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
