"""Write the Swift wrapper of the C library and the function table of the Swift page.

Reads capi/include/ricemath_optimsmall.h and docs/pages/functions.md.
Writes swift/Sources/RiceMathOptimSmall/Generated*.swift and the table in swift/README.md.

Run: python3 -I tools/gen_swift.py --write   or   python3 -I tools/gen_swift.py --check
"""
import re
import sys
from dataclasses import dataclass, field
from itertools import starmap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_optimsmall.h"
FUNCS_PAGE = ROOT / "docs/pages/functions.md"
PAGE = ROOT / "swift/README.md"
OUT = ROOT / "swift/Sources/RiceMathOptimSmall"
BEGIN = "<!-- swift-functions:begin -->"
END = "<!-- swift-functions:end -->"
PREFIX = "rm_optimsmall_"
BANNER = "// DO NOT EDIT. Written by python3 -I tools/gen_swift.py from the C header.\n"
HAND = {"error_kind": "errorKind", "error_kind_name": "errorKindName", "version": "version"}
SCALARS = {"double": "Double", "float": "Float", "uint32_t": "UInt32", "int32_t": "Int32",
           "uint64_t": "UInt64", "size_t": "Int"}
CALLBACK_ARGS = {"fn1": "(T) -> T", "fn_n": "(UnsafeBufferPointer<T>) -> T",
                 "fn_vec": "(UnsafeBufferPointer<T>, UnsafeMutableBufferPointer<T>) -> Void",
                 "fn_grad": "(UnsafeBufferPointer<T>, UnsafeMutableBufferPointer<T>) -> T",
                 "fn_odr": "(UnsafeBufferPointer<T>, UnsafeBufferPointer<T>, "
                           "UnsafeMutableBufferPointer<T>) -> Void",
                 "fn_odr_deriv": "(UnsafeBufferPointer<T>, UnsafeBufferPointer<T>, "
                                 "UnsafeMutableBufferPointer<T>, "
                                 "UnsafeMutableBufferPointer<T>) -> Void"}
WORK = {"nelder_mead": "nelder_mead_work_len(x.count)", "powell": "powell_work_len(x.count)",
        "bfgs": "bfgs_work_len(x.count)", "bfgs_fd": "bfgs_fd_work_len(x.count)",
        "lbfgs": "lbfgs_work_len(x.count, history)",
        "levenberg_marquardt": "lm_work_len(m, x.count)",
        "levenberg_marquardt_fd": "lm_work_len(m, x.count)",
        "levenberg_marquardt_weighted": "lm_work_len(m, x.count)",
        "levenberg_marquardt_robust": "lm_robust_work_len(m, x.count)",
        "curve_fit": "curve_work_len(curve, x.count)",
        "nnls": "nnls_work_len(m, n)", "nnls_weighted": "nnls_work_len(m, n)",
        "bounded_least_squares": "nnls_work_len(m, n)",
        "nnls_with_sum_constraint": "nnls_work_len(m, n)"}
UNITS = {"f": "returns the unit of the value", "a": "unit of x", "b": "unit of x",
         "x": "unit of x", "x0": "unit of x", "p": "unit of the curve parameters",
         "y": "unit of y", "total": "unit of the sum", "value": "unit of the value",
         "lo": "unit of x", "hi": "unit of x", "sigma": "same unit as the value",
         "weights": "no unit", "lower": "unit of x", "upper": "unit of x",
         "options": "tolerances in the units of x and of the value", "cost": "unit of the cost"}


@dataclass
class Param:
    """One C parameter."""

    ctype: str
    name: str
    const: bool
    ptr: bool


@dataclass
class Func:
    """One C function."""

    name: str
    params: list[Param]


@dataclass
class Plan:
    """The pieces of one Swift wrapper."""

    sig: list[str] = field(default_factory=list)
    pre: list[str] = field(default_factory=list)
    opens: list[str] = field(default_factory=list)
    args: list[str] = field(default_factory=list)
    outs: list[tuple[str, str, str]] = field(default_factory=list)
    callbacks: list[tuple[str, str]] = field(default_factory=list)
    dims: list[str] = field(default_factory=list)
    counts: list[str] = field(default_factory=list)


def camel(name: str) -> str:
    """Return a lower camel case name from a snake case name."""
    head, *rest = name.split("_")
    return head + "".join(w.capitalize() for w in rest)


def upper_camel(name: str) -> str:
    """Return an upper camel case name from a snake case name."""
    return "".join(w.capitalize() for w in name.split("_"))


def parse_param(text: str) -> Param:
    """Parse one C parameter text."""
    text = text.strip()
    const = text.startswith("const ")
    body = text.removeprefix("const ").strip()
    match = re.fullmatch(r"([\w ]+?)\s*(\*?)\s*(\w+)", body)
    if match is None:
        message = f"cannot parse the C parameter {text!r}"
        raise ValueError(message)
    return Param(match.group(1).strip(), match.group(3), const, bool(match.group(2)))


def parse_funcs(text: str) -> list[Func]:
    """Return the functions of the header, in header order."""
    funcs = []
    pattern = re.compile(r"^([\w ]+?\s?\*?)\s?(rm_optimsmall_\w+)\((.*)\);", re.MULTILINE)
    for match in pattern.finditer(text):
        # The number forms and the batch calls of this language come with their own tasks
        # (swift/not-in-this-package.tsv).
        if match.group(2).endswith(("_ratio", "_i64")) or match.group(2).endswith(
            ("_batch", "_batch_f32")
        ):
            continue
        raw = match.group(3).strip()
        params = [] if raw == "void" else [parse_param(p) for p in raw.split(",")]
        funcs.append(Func(match.group(2).removeprefix(PREFIX), params))
    return funcs


def parse_structs(text: str) -> dict[str, list[tuple[str, str]]]:
    """Return typedef name to (ctype, field) list for the result structs."""
    out = {}
    pattern = re.compile(r"^typedef struct (\w+) \{ (.*?) \} \w+;", re.MULTILINE)
    for match in pattern.finditer(text):
        if match.group(1) == "rm_ratio":
            continue
        fields = []
        for item in match.group(2).split(";"):
            if item.strip():
                ctype, _, fname = item.strip().rpartition(" ")
                fields.append((ctype, fname))
        out[match.group(1)] = fields
    return out


def parse_callbacks(text: str) -> dict[str, list[Param]]:
    """Return the callback typedef name to its parameters."""
    out = {}
    pattern = re.compile(r"^typedef \w+ \(\*(\w+)\)\((.*)\);", re.MULTILINE)
    for match in pattern.finditer(text):
        out[match.group(1)] = [parse_param(p) for p in match.group(2).split(",")]
    return out


def parse_stops(text: str) -> list[tuple[str, int]]:
    """Return the stop reason names and codes."""
    found = re.findall(r"#define RM_OPTIMSMALL_STOP_(\w+) (\d+)", text)
    return [(camel(n.lower()), int(v)) for n, v in found]


def is_f32(name: str) -> bool:
    """Tell whether a C name is the float form."""
    return name.endswith("_f32")


def base(name: str) -> str:
    """Remove the float suffix from a C name."""
    return name.removesuffix("_f32")


def struct_name(ctype: str) -> str:
    """Return the Swift name of a C result struct."""
    suffix = "32" if is_f32(ctype) else ""
    return upper_camel(base(ctype).removeprefix(PREFIX)) + suffix


def swift_scalar(ctype: str, real: str) -> str:
    """Return the Swift type of a C scalar type."""
    return real if ctype in ("double", "float") else SCALARS[ctype]


def struct_swift(name: str, fields: list[tuple[str, str]]) -> str:
    """Return the Swift text of one result struct."""
    real = "Float" if is_f32(name) else "Double"
    sname = struct_name(name)
    lines = [f"public struct {sname}: Sendable {{"]
    members = []
    for ctype, fname in fields:
        stype = "Stop" if fname == "stop" else swift_scalar(ctype, real)
        members.append((camel(fname), stype, fname))
        lines.append(f"    public var {camel(fname)}: {stype}")
    params = ", ".join(f"{m}: {t}" for m, t, _ in members)
    lines.append(f"    public init({params}) {{")
    lines += [f"        self.{m} = {m}" for m, _, _ in members]
    lines.extend(("    }", f"    init(_ c: {name}) {{"))
    for m, t, f in members:
        lines.append(f"        self.{m} = {'Stop(code: c.stop)' if t == 'Stop' else 'c.' + f}")
    lines.append("    }")
    if sname.startswith("Options"):
        inner = ", ".join(f"{f}: {m}" for m, _, f in members)
        lines += [f"    var c: {name} {{", f"        {name}({inner})", "    }"]
    lines.append("}")
    return "\n".join(lines)


def stop_swift(stops: list[tuple[str, int]]) -> str:
    """Return the Swift text of the stop reason enum."""
    lines = ["public enum Stop: Int32, Sendable {"]
    lines += [f"    case {n} = {v}" for n, v in stops]
    lines.extend(("    init(code: Int32) {", "        self = Stop(rawValue: code) ?? .unknown"))
    lines += ["    }", "}"]
    return "\n".join(lines)


def real_of(func: Func) -> str:
    """Return Double or Float for a function."""
    return "Float" if is_f32(func.name) else "Double"


def callback_type(ctype: str, real: str) -> str:
    """Return the Swift closure type for a C callback typedef."""
    key = base(ctype).removeprefix(PREFIX)
    return CALLBACK_ARGS[key].replace("T", real)


def c_arg_type(param: Param, real: str) -> str:
    """Return the Swift spelling of a C trampoline parameter type."""
    if param.ptr and param.ctype == "void":
        return "UnsafeMutableRawPointer?"
    if param.ptr:
        kind = "UnsafePointer" if param.const else "UnsafeMutablePointer"
        return f"{kind}<{real}>?"
    return swift_scalar(param.ctype, real)


def trampoline(func: Func, param: Param, defs: dict[str, list[Param]]) -> str:
    """Return the Swift text of the C callback for one closure parameter."""
    real = real_of(func)
    cps = defs[param.ctype]
    rtype = {"double": "Double", "float": "Float", "void": "Void"}[_callback_ret(param.ctype)]
    rtype = real if rtype != "Void" else rtype
    types = ", ".join(c_arg_type(p, real) for p in cps)
    names = [f"a{i}" for i in range(len(cps))]
    call, i, last = [], 0, ""
    while i < len(cps):
        if cps[i].name == "ctx":
            i += 1
        elif cps[i].ptr:
            paired = i + 1 < len(cps) and cps[i + 1].ctype == "size_t" and not cps[i + 1].ptr
            last = names[i + 1] if paired else last
            call.append(f"{_buf(cps[i])}(start: {names[i]}, count: {last})")
            i += 2 if paired else 1
        else:
            call.append(names[i])
            i += 1
    cls = f"Box_{func.name}"
    ctx = names[[p.name for p in cps].index("ctx")]
    body = (f"let cb = Unmanaged<{cls}>.fromOpaque({ctx}!).takeUnretainedValue()\n"
            f"    return cb.{camel(param.name)}({', '.join(call)})")
    return (f"    let t_{param.name}: @convention(c) ({types}) -> {rtype} = "
            f"{{ {', '.join(names)} in\n    {body} }}")


def _callback_ret(ctype: str) -> str:
    """Return the C return type of a callback typedef from its name."""
    key = base(ctype).removeprefix(PREFIX)
    return "void" if key in ("fn_vec", "fn_odr", "fn_odr_deriv") else "double"


def _buf(param: Param) -> str:
    """Return the buffer type that a callback pointer becomes."""
    return "UnsafeBufferPointer" if param.const else "UnsafeMutableBufferPointer"


def box_swift(func: Func) -> str:
    """Return the Swift text of the closure box of a function with closures."""
    real = real_of(func)
    cbs = [p for p in func.params if p.ctype.startswith(PREFIX + "fn")]
    lines = [f"private final class Box_{func.name} {{"]
    lines += [f"    let {camel(p.name)}: {callback_type(p.ctype, real)}" for p in cbs]
    inits = ", ".join(f"{camel(p.name)}: @escaping {callback_type(p.ctype, real)}" for p in cbs)
    lines.append(f"    init({inits}) {{")
    lines += [f"        self.{camel(p.name)} = {camel(p.name)}" for p in cbs]
    lines += ["    }", "}"]
    return "\n".join(lines)


def add_pair(plan: Plan, param: Param, real: str) -> None:
    """Add an array parameter with its length parameter."""
    name = camel(param.name)
    plan.counts.append(f"{name}.count")
    if param.const:
        plan.sig.append(f"_ {name}: [{real}]")
        plan.opens.append(f"{name}.withUnsafeBufferPointer {{ p_{name} in")
        plan.args += [f"inPtr(p_{name})", f"p_{name}.count"]
    else:
        plan.sig.append(f"_ {name}: inout [{real}]")
        plan.opens.append(f"{name}.withUnsafeMutableBufferPointer {{ p_{name} in")
        plan.args += [f"outPtr(p_{name})", f"p_{name}.count"]


def add_work(plan: Plan, func: Func) -> None:
    """Add the internal work array of a function."""
    real = real_of(func)
    helper = WORK.get(base(func.name))
    if helper:
        expr = PREFIX + helper
    else:
        dims = plan.dims or plan.counts
        biggest = "max(" + ", ".join(dims) + ")" if len(dims) > 1 else dims[0]
        expr = f"4 * ({biggest} + 4) * ({biggest} + 4)"
    plan.pre.append(f"var work = [{real}](repeating: 0, count: {expr})")
    plan.opens.append("work.withUnsafeMutableBufferPointer { p_work in")
    plan.args += ["outPtr(p_work)", "p_work.count"]


def add_out(plan: Plan, param: Param, real: str) -> None:
    """Add a single output parameter."""
    label = "value" if param.name == "out" else camel(param.name.removeprefix("out_"))
    if param.ctype.startswith(PREFIX):
        plan.pre.append(f"var c_{param.name} = {param.ctype}()")
        sname = struct_name(param.ctype)
        plan.outs.append(("result", sname, f"{sname}(c_{param.name})"))
    else:
        stype = swift_scalar(param.ctype, real)
        zero = "0" if stype in ("Int", "UInt32") else f"{stype}(0)"
        plan.pre.append(f"var c_{param.name}: {stype} = {zero}")
        plan.outs.append((label, stype, f"c_{param.name}"))
    plan.args.append(f"&c_{param.name}")


def add_param(plan: Plan, func: Func, index: int) -> int:
    """Add the parameter at an index; return how many C parameters it used."""
    param, real = func.params[index], real_of(func)
    nxt = func.params[index + 1] if index + 1 < len(func.params) else None
    name = camel(param.name)
    paired = param.ptr and nxt is not None and nxt.name == param.name + "_len"
    if param.ctype.startswith(PREFIX + "fn"):
        plan.sig.append(f"_ {name}: @escaping {callback_type(param.ctype, real)}")
        plan.callbacks.append((param.name, param.ctype))
        plan.args.append(f"t_{param.name}")
    elif param.name == "ctx":
        plan.args.append("ctx")
    elif param.name == "detail":
        plan.args.append("&detail")
    elif paired and param.name == "work":
        add_work(plan, func)
    elif paired:
        add_pair(plan, param, real)
    elif param.ptr and param.const:
        plan.sig.append(f"_ {name}: {struct_name(param.ctype)}")
        plan.pre.append(f"let c_{param.name} = {name}.c")
        plan.opens.append(f"withUnsafePointer(to: c_{param.name}) {{ p_{param.name} in")
        plan.args.append(f"p_{param.name}")
    elif param.ptr:
        add_out(plan, param, real)
    else:
        stype = swift_scalar(param.ctype, real)
        plan.sig.append(f"_ {name}: {stype}")
        plan.args.append(name)
        if param.ctype == "size_t":
            plan.dims.append(name)
    return 2 if paired else 1


def build_plan(func: Func) -> Plan:
    """Make the plan of one wrapper."""
    plan = Plan()
    index = 0
    while index < len(func.params):
        index += add_param(plan, func, index)
    return plan


def result_type(plan: Plan, func: Func) -> tuple[str, str]:
    """Return the Swift result type and the text that builds it."""
    if not plan.outs:
        return "", ""
    if len(plan.outs) == 1:
        return plan.outs[0][1], plan.outs[0][2]
    suffix = "32" if is_f32(func.name) else ""
    rname = upper_camel(base(func.name)) + "Result" + suffix
    inner = ", ".join(f"{label}: {expr}" for label, _, expr in plan.outs)
    return rname, f"{rname}({inner})"


def result_struct(plan: Plan, func: Func) -> str:
    """Return the Swift text of the result struct of a function with several outputs."""
    rname, _ = result_type(plan, func)
    lines = [f"public struct {rname}: Sendable {{"]
    lines += [f"    public var {label}: {stype}" for label, stype, _ in plan.outs]
    params = ", ".join(f"{label}: {stype}" for label, stype, _ in plan.outs)
    lines.append(f"    public init({params}) {{")
    lines += [f"        self.{label} = {label}" for label, _, _ in plan.outs]
    lines += ["    }", "}"]
    return "\n".join(lines)


def wrapper_swift(func: Func, defs: dict[str, list[Param]]) -> str:
    """Return the Swift text of one throwing wrapper."""
    plan = build_plan(func)
    rtype, rexpr = result_type(plan, func)
    sname = camel(base(func.name)) + _overload_suffix(func, plan)
    arrow = f" -> {rtype}" if rtype else ""
    lines = [f"/// Calls `{PREFIX}{func.name}`; throws `OptimSmallError` when the status is not 0.",
             f"public func {sname}({', '.join(plan.sig)}) throws{arrow} {{"]
    if plan.callbacks:
        box_args = ", ".join(f"{camel(n)}: {camel(n)}" for n, _ in plan.callbacks)
        lines += [f"    let box = Box_{func.name}({box_args})",
                  "    let ctx = Unmanaged.passUnretained(box).toOpaque()"]
        lines += [trampoline(func, p, defs) for p in func.params if p.name in dict(plan.callbacks)]
    lines += ["    var detail = rm_optimsmall_error_detail()", "    var status: Int32 = 0"]
    lines += ["    " + text for text in plan.pre]
    call = f"status = {PREFIX}{func.name}({', '.join(plan.args)})"
    lines += _nest(plan.opens, call)
    if plan.callbacks:
        lines.append("    withExtendedLifetime(box) {}")
    lines += ["    if status != 0 {",
              "        throw OptimSmallError(status: status, detail: detail)", "    }"]
    if rexpr:
        lines.append(f"    return {rexpr}")
    lines.append("}")
    return "\n".join(lines)


def _overload_suffix(func: Func, plan: Plan) -> str:
    """Return F32 when the float form could not be told from the double form by its inputs."""
    float_input = any("Float" in s or "32" in s for s in plan.sig)
    return "F32" if is_f32(func.name) and not float_input else ""


def _nest(opens: list[str], call: str) -> list[str]:
    """Return the nested closure lines around a call."""
    lines = ["    " * (depth + 1) + text for depth, text in enumerate(opens)]
    lines.append("    " * (len(opens) + 1) + call)
    lines += ["    " * depth + "}" for depth in range(len(opens), 0, -1)]
    return lines


def plain_wrapper(func: Func) -> str:
    """Return the Swift text of a wrapper of a work length function."""
    sig = ", ".join(f"_ {camel(p.name)}: {SCALARS[p.ctype]}" for p in func.params)
    args = ", ".join(camel(p.name) for p in func.params)
    return (f"/// Calls `{PREFIX}{func.name}`.\n"
            f"public func {camel(func.name)}({sig}) -> Int {{\n"
            f"    {PREFIX}{func.name}({args})\n}}")


def kind_of(func: Func) -> str:
    """Return hand, plain or throwing for a function."""
    if func.name in HAND:
        return "hand"
    return "throwing" if any(p.name == "detail" for p in func.params) else "plain"


def generated_files(text: str) -> dict[str, str]:
    """Return file name to text for the generated Swift files."""
    funcs = parse_funcs(text)
    defs = parse_callbacks(text)
    structs = parse_structs(text)
    types = [stop_swift(parse_stops(text))]
    types += starmap(
        struct_swift, ((n, f) for n, f in structs.items() if "error_detail" not in n)
    )
    files = {"GeneratedDouble.swift": [], "GeneratedFloat.swift": []}
    for func in funcs:
        kind = kind_of(func)
        if kind == "hand":
            continue
        target = "GeneratedFloat.swift" if is_f32(func.name) else "GeneratedDouble.swift"
        if kind == "plain":
            files[target].append(plain_wrapper(func))
            continue
        plan = build_plan(func)
        if plan.callbacks:
            files[target].append(box_swift(func))
        if len(plan.outs) > 1:
            types.append(result_struct(plan, func))
        files[target].append(wrapper_swift(func, defs))
    head = BANNER + "\nimport CRiceMathOptimSmall\n\n"
    out = {name: head + "\n\n".join(parts) + "\n" for name, parts in files.items()}
    out["GeneratedTypes.swift"] = head + "\n\n".join(types) + "\n"
    return out


def plain_words() -> dict[str, str]:
    """Return the first sentence of the plain words of each function of the functions page."""
    text = FUNCS_PAGE.read_text(encoding="utf-8")
    out = {}
    head = r"^### +`?(\w+)[^\n]*\n(.*?)(?=^#{1,3} |\Z)"
    for match in re.finditer(head, text, re.MULTILINE | re.DOTALL):
        pattern = r"\*\*In plain words:\*\*\s*(.*?)(?=\n\s*\n|\Z)"
        para = re.search(pattern, match.group(2), re.DOTALL)
        if para:
            sentence = para.group(1).replace("\n", " ").split(". ")[0].rstrip(".")
            out[re.sub(r"[^a-z0-9]", "", match.group(1).lower())] = sentence.replace("|", "/")
    return out


def table_row(func: Func, words: dict[str, str]) -> str:
    """Return one table line of the page for a base function."""
    plan = build_plan(func)
    sname = HAND.get(func.name, camel(func.name))
    if sname == "optionsDefault":
        sname = "optionsDefault`, `optionsDefaultF32"
    inputs = []
    for sig in plan.sig:
        pname = sig.split(":")[0].removeprefix("_ ")
        unit = UNITS.get(pname, "count or index" if "Int" in sig else "")
        inputs.append(f"`{pname}`" + (f" ({unit})" if unit else ""))
    rtype, _ = result_type(plan, func)
    result = f"`{rtype.removesuffix('32')}`" if rtype else "nothing"
    if kind_of(func) == "plain":
        inputs = [f"`{camel(p.name)}` (count)" for p in func.params]
        result = "`Int` (count of values)"
    if func.name in HAND:
        result = "`String`" if func.name != "error_kind" else "`ErrorKind`"
        inputs = ["`code`"] if func.name != "version" else []
    key = re.sub(r"[^a-z0-9]", "", sname.lower())
    text = words.get(key) or _fallback(func)
    return f"| `{sname}` | {', '.join(inputs) or 'none'} | {result} | {text} |"


def _fallback(func: Func) -> str:
    """Return the page text of a function that the functions page does not explain."""
    if func.name.endswith("work_len"):
        return "Gives the number of work values that the call needs"
    if func.name == "options_default":
        return "Gives the default options"
    return {"error_kind": "Gives the kind of an error status",
            "error_kind_name": "Gives the name of an error kind",
            "version": "Gives the version text of the C library"
            }.get(func.name, f"Calls the C function `{PREFIX}{func.name}`")


def table_text(text: str) -> str:
    """Return the function table of the page."""
    words = plain_words()
    rows = ["| Function | Inputs | Result | What it does |", "|---|---|---|---|"]
    rows += [table_row(f, words) for f in parse_funcs(text) if not is_f32(f.name)]
    return "\n".join(rows)


def page_text(current: str, table: str) -> str:
    """Return the page with the table between the markers replaced."""
    start = current.index(BEGIN) + len(BEGIN)
    return current[:start] + "\n" + table + "\n" + current[current.index(END):]


def main() -> int:
    """Write or check the generated files."""
    text = HEADER.read_text(encoding="utf-8")
    wanted = {OUT / n: t for n, t in generated_files(text).items()}
    wanted[PAGE] = page_text(PAGE.read_text(encoding="utf-8"), table_text(text))
    if "--check" in sys.argv:
        bad = [p for p, t in wanted.items() if not p.exists() or p.read_text(encoding="utf-8") != t]
        for path in bad:
            print(f"gen_swift: {path.relative_to(ROOT)} differs; run tools/gen_swift.py --write")
        return 1 if bad else 0
    OUT.mkdir(parents=True, exist_ok=True)
    for path, body in wanted.items():
        path.write_text(body, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
