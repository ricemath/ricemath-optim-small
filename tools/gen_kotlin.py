"""Write the Kotlin wrapper files and the function table of kotlin/README.md.

The wrappers are a thin layer over the Java package: each public static method of
OptimSmall.java gets one Kotlin function with named and default arguments. Run it with no
argument to write the files. Run it with --check to fail when a file differs.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA_SRC = ROOT / "java/src/main/java/com/ricemath/optimsmall/OptimSmall.java"
OUT_DIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/optimsmall/kotlin"
README = ROOT / "kotlin/README.md"
FUNCTIONS_PAGE = ROOT / "docs/pages/functions.md"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.\n"
PACKAGE = "com.ricemath.optimsmall.kotlin"
PRIM = {
    "double": "Double",
    "float": "Float",
    "int": "Int",
    "long": "Long",
    "boolean": "Boolean",
    "void": "Unit",
    "String": "String",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "boolean[]": "BooleanArray",
}
RENAME = {"o": "options"}


FIELDS = "`xtolAbs`, `xtolRel`, `ftolAbs`, `ftolRel`, `gtol`, `maxIter` and `maxEvals`"
OPTIONS_ROW = (
    f"| `options` | {FIELDS}: Double, the tolerances; Int, the limits "
    "(each has the default of the library) | `Options`: the options |"
)
OPTIONS_F32_ROW = (
    f"| `optionsF32` | {FIELDS}: the same fields, with the f32 defaults | `Options`: the options |"
)
OPTIONS_SECTIONS = [
    "### options",
    "",
    "Makes the options of a search. Each argument that you leave out has the default.",
    "",
    "```kotlin",
    "fun options(xtolAbs: Double, xtolRel: Double, ftolAbs: Double, ftolRel: Double,",
    "    gtol: Double, maxIter: Int, maxEvals: Int): Options",
    "```",
    "",
    "### optionsF32",
    "",
    "Makes the options of a search with the defaults of the f32 form.",
    "",
    "```kotlin",
    "fun optionsF32(xtolAbs: Double, xtolRel: Double, ftolAbs: Double, ftolRel: Double,",
    "    gtol: Double, maxIter: Int, maxEvals: Int): Options",
    "```",
    "",
]


@dataclass
class Param:
    """One parameter: a Java type and a name."""

    jtype: str
    name: str


@dataclass
class Callback:
    """A functional interface of the Java package."""

    name: str
    params: list[Param]
    ret: str


@dataclass
class Method:
    """One public static method of the Java package."""

    name: str
    ret: str
    params: list[Param]
    summary: str
    docs: dict[str, str] = field(default_factory=dict)
    ret_doc: str = ""


def clean_doc(raw: str) -> str:
    """Remove the comment marks of a Javadoc block and the inline tags."""
    lines = [re.sub(r"^\s*\*? ?", "", ln) for ln in raw.strip().splitlines()]
    text = "\n".join(lines).strip()
    coded = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    return re.sub(r"\{@link #?([^}]*)\}", r"`\1`", coded).replace("`#", "`")


def parse_doc(raw: str) -> tuple[str, dict[str, str], str]:
    """Split a Javadoc block into summary, parameter texts and the return text."""
    text = clean_doc(raw)
    head, *tags = re.split(r"\n@", "\n" + text)
    docs: dict[str, str] = {}
    ret = ""
    for tag in tags:
        parts = tag.split(None, 2)
        if parts and parts[0] == "param" and len(parts) == 3:
            docs[parts[1]] = " ".join(parts[2].split())
        elif parts and parts[0] == "return" and len(parts) >= 2:
            ret = " ".join(tag.split()[1:])
    return " ".join(head.split()), docs, ret


def parse_params(text: str) -> list[Param]:
    """Parse a Java parameter list."""
    out = []
    for item in text.split(","):
        if item.strip():
            jtype, name = item.strip().rsplit(None, 1)
            out.append(Param(jtype, name))
    return out


def parse_methods(src: str) -> list[Method]:
    """Return the public static methods that have a Javadoc block."""
    pattern = re.compile(
        r"/\*\*((?:(?!\*/).)*)\*/\s*(?:@\w+(?:\([^)]*\))?\s*)*"
        r"public static ([\w\[\]]+) (\w+)\(([^)]*)\)\s*\{",
        re.DOTALL,
    )
    methods = []
    for m in pattern.finditer(src):
        summary, docs, ret_doc = parse_doc(m.group(1))
        params = parse_params(m.group(4))
        methods.append(Method(m.group(3), m.group(2), params, summary, docs, ret_doc))
    return methods


def parse_callbacks(src: str) -> dict[str, Callback]:
    """Return the functional interfaces by name."""
    pattern = re.compile(r"public interface (\w+) \{.*?\b([\w\[\]]+) apply\(([^)]*)\);", re.DOTALL)
    return {
        m.group(1): Callback(m.group(1), parse_params(m.group(3)), m.group(2))
        for m in pattern.finditer(src)
    }


def parse_records(src: str) -> dict[str, list[Param]]:
    """Return the record types with their components."""
    pattern = re.compile(r"public record (\w+)\(([^)]*)\)")
    return {m.group(1): parse_params(m.group(2)) for m in pattern.finditer(src)}


def parse_constants(src: str) -> list[tuple[str, str, str]]:
    """Return (name, value, summary) of each public int constant."""
    pattern = re.compile(r"/\*\*([^/]*?)\*/\s*public static final int (\w+) = (\d+);", re.DOTALL)
    return [
        (m.group(2), m.group(3), " ".join(clean_doc(m.group(1)).split()))
        for m in pattern.finditer(src)
    ]


def ktype(jtype: str, cbs: dict[str, Callback]) -> str:
    """Return the Kotlin type of a Java type."""
    if jtype in PRIM:
        return PRIM[jtype]
    if jtype in cbs:
        cb = cbs[jtype]
        args = ", ".join(ktype(p.jtype, cbs) for p in cb.params)
        return f"({args}) -> {ktype(cb.ret, cbs)}"
    return jtype


def is_f32(method: Method) -> bool:
    """Tell whether a method is the f32 form of its function."""
    return any("float" in p.jtype or p.jtype.endswith("F32") for p in method.params)


def pname(name: str) -> str:
    """Return the Kotlin name of a parameter."""
    return RENAME.get(name, name)


def kt_params(method: Method, cbs: dict[str, Callback]) -> list[str]:
    """Return the parameter declarations of the wrapper."""
    call = "optionsDefaultF32" if is_f32(method) else "optionsDefault"
    default = f" = OptimSmall.{call}()"
    return [
        f"{pname(p.name)}: {ktype(p.jtype, cbs)}" + (default if p.jtype == "Options" else "")
        for p in method.params
    ]


def kt_arg(param: Param, cbs: dict[str, Callback]) -> str:
    """Return the argument that passes a parameter to the Java method."""
    name = pname(param.name)
    cb = cbs.get(param.jtype)
    if cb is None:
        return name
    names = ", ".join(f"a{i}" for i, _ in enumerate(cb.params))
    return f"OptimSmall.{cb.name} {{ {names} -> {name}({names}) }}"


def kdoc(summary: str, docs: list[tuple[str, str]], ret: str) -> list[str]:
    """Return the KDoc lines of a public name."""
    lines = ["/**", " * " + (summary or "Call the Java method of the same name.")]
    if docs or ret:
        lines.append(" *")
    lines += [f" * @param {n} {t}" for n, t in docs]
    if ret:
        lines.append(f" * @return {ret}")
    lines.append(" */")
    return lines


def render_method(method: Method, cbs: dict[str, Callback]) -> list[str]:
    """Return the lines of the Kotlin wrapper of one Java method."""
    docs = [(pname(p.name), method.docs.get(p.name, "the " + p.name)) for p in method.params]
    lines = kdoc(method.summary, docs, method.ret_doc)
    if is_f32(method) and not method.name.endswith("F32"):
        lines.append(f'@JvmName("{method.name}F32")')
    decls = kt_params(method, cbs)
    body = "\n    " + ",\n    ".join(decls) + ",\n" if decls else ""
    head = f"fun {method.name}({body})"
    if method.ret != "void":
        head += f": {ktype(method.ret, cbs)}"
    args = ", ".join(kt_arg(p, cbs) for p in method.params)
    lines.append(f"{head} =\n    OptimSmall.{method.name}({args})")
    return lines


def render_functions(methods: list[Method], cbs: dict[str, Callback]) -> str:
    """Return the text of Functions.kt."""
    out = [
        BANNER,
        f"package {PACKAGE}\n",
        "import com.ricemath.optimsmall.OptimSmall\n",
    ]
    out += ["\n".join(render_method(method, cbs)) + "\n" for method in methods]
    return "\n".join(out)


def options_helper(fields: list[Param], suffix: str) -> list[str]:
    """Return the lines of one options builder with named and default arguments."""
    params = [
        f"{p.name}: {PRIM[p.jtype]} = OptimSmall.optionsDefault{suffix}().{p.name}" for p in fields
    ]
    names = ", ".join(p.name for p in fields)
    return [
        "/**",
        f" * Make the options of a search{' (f32 defaults)' if suffix else ''}.",
        " * Each argument that you leave out has the default of the library.",
        " */",
        f"fun options{suffix}(",
        "    " + ",\n    ".join(params) + ",",
        "): Options =",
        f"    OptimSmall.Options({names})",
    ]


def render_types(src: str) -> str:
    """Return the text of Types.kt."""
    records = parse_records(src)
    out = [
        BANNER,
        f"package {PACKAGE}\n",
        "import com.ricemath.optimsmall.OptimSmall\n",
        "/** The exception that a call throws when the library rejects an input. */",
        "typealias OptimSmallException = com.ricemath.optimsmall.OptimSmallException\n",
        "/** The kind of an error of the library. */",
        "typealias ErrorKind = com.ricemath.optimsmall.ErrorKind\n",
        "/** Why a search stopped. */",
        "typealias StopReason = OptimSmall.StopReason\n",
    ]
    for name in records:
        out.extend(
            (
                f"/** The result type `{name}` of the Java package. */",
                f"typealias {name} = OptimSmall.{name}\n",
            )
        )
    for name, value, summary in parse_constants(src):
        out.append(f"/** {summary} */\nconst val {name}: Int = {value}\n")
    out.extend(
        "\n".join(options_helper(records["Options"], suffix)) + "\n" for suffix in ("", "F32")
    )
    return "\n".join(out)


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def plain_words(text: str) -> dict[str, str]:
    """Map each normalized ### header name to its plain-words paragraph."""
    out = {}
    head = r"^### +`?(\w+)[^\n]*\n(.*?)(?=^#{1,3} |\Z)"
    para = r"^\*\*In plain words:\*\*.*?(?=\n\s*\n|\Z)"
    for m in re.finditer(head, text, re.MULTILINE | re.DOTALL):
        p = re.search(para, m.group(2), re.MULTILINE | re.DOTALL)
        if p:
            out[norm(m.group(1))] = p.group(0).strip()
    return out


def group(methods: list[Method]) -> dict[str, list[Method]]:
    """Group the overloads of each function, in source order."""
    out: dict[str, list[Method]] = {}
    for method in methods:
        out.setdefault(method.name, []).append(method)
    return out


def either(left: str, right: str) -> str:
    """Join the f64 and the f32 form of one type."""
    return left if left == right else f"{left} or {right}"


def table_row(name: str, forms: list[Method], cbs: dict[str, Callback]) -> str:
    """Return the table line of one function with its f64 and f32 forms."""
    first = forms[0]
    second = forms[1] if len(forms) > 1 and len(forms[1].params) == len(first.params) else first
    items = []
    for a, b in zip(first.params, second.params, strict=True):
        text = either(ktype(a.jtype, cbs), ktype(b.jtype, cbs)).replace("|", "/")
        what = first.docs.get(a.name, "")
        items.append(f"`{pname(a.name)}`: {text}, {what}")
    inputs = "; ".join(items) or "none"
    result = either(ktype(first.ret, cbs), ktype(second.ret, cbs))
    result = f"`{result}`: {first.ret_doc}" if first.ret != "void" else "none (changes the array)"
    return f"| `{name}` | {inputs} | {result} |"


def signature(method: Method, cbs: dict[str, Callback]) -> str:
    """Return the Kotlin signature of a wrapper."""
    head = f"fun {method.name}(" + ", ".join(kt_params(method, cbs)) + ")"
    return head if method.ret == "void" else f"{head}: {ktype(method.ret, cbs)}"


def not_here(tsv: str) -> str:
    """Return the 'Not in this language' line from the text of the TSV file."""
    names = []
    for line in tsv.splitlines():
        name = line.split("\t")[0].removeprefix("rm_optimsmall_")
        name = name.removesuffix("_f32")
        if name and name not in names:
            names.append(name)
    return "Not in this language: " + ", ".join(names) + "." if names else ""


def render_block(methods: list[Method], cbs: dict[str, Callback]) -> str:
    """Return the text between the markers of kotlin/README.md."""
    words = plain_words(FUNCTIONS_PAGE.read_text(encoding="utf-8"))
    grouped = group(methods)
    out = ["| Function | Inputs | Result |", "| --- | --- | --- |"]
    out += [table_row(n, forms, cbs) for n, forms in grouped.items()]
    out += [OPTIONS_ROW, OPTIONS_F32_ROW, ""]
    for name, forms in grouped.items():
        out += [f"### {name}", ""]
        if norm(name) in words:
            out += [words[norm(name)], ""]
        out += ["```kotlin"] + [signature(f, cbs) for f in forms] + ["```", ""]
    out += OPTIONS_SECTIONS
    tsv = TSV.read_text(encoding="utf-8") if TSV.exists() else ""
    out.append(not_here(tsv))
    return "\n".join(out).rstrip() + "\n"


def replace_block(page: str, block: str) -> str:
    """Put the block between the two marker comments of the page."""
    head, _, rest = page.partition(BEGIN)
    _, _, tail = rest.partition(END)
    return f"{head}{BEGIN}\n\n{block}\n{END}{tail}"


def outputs() -> dict[Path, str]:
    """Return every file that the generator owns with its text."""
    src = JAVA_SRC.read_text(encoding="utf-8")
    cbs = parse_callbacks(src)
    methods = parse_methods(src)
    files = {
        OUT_DIR / "Functions.kt": render_functions(methods, cbs),
        OUT_DIR / "Types.kt": render_types(src),
    }
    page = README.read_text(encoding="utf-8")
    if BEGIN in page and END in page:
        files[README] = replace_block(page, render_block(methods, cbs))
    return files


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them."""
    check = "--check" in argv
    status = 0
    for path, text in outputs().items():
        old = path.read_text(encoding="utf-8") if path.exists() else ""
        if old == text:
            continue
        if check:
            sys.stderr.write(f"gen_kotlin: {path.relative_to(ROOT)} differs\n")
            status = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
