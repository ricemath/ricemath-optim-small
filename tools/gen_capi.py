"""Generate the C99 ABI from the deliberately small Rust export grammar."""

from __future__ import annotations

import re
import sys
from pathlib import Path
from typing import NoReturn

ROOT = Path(__file__).resolve().parent.parent
HEADER = Path("capi/include/ricemath_optimsmall.h")
RULES = """/* Status 0 is success; otherwise kind = code & 255 and position is encoded as
 * 256 * (position + 1), counting arguments from zero. Option fields identify options.
 * Kinds: 0 ok, 1 invalid_input, 2 non_finite_value, 3 iteration_limit,
 * 4 not_positive_definite, 5 null_pointer, 6 panic, 7 unknown_error.
 * Stop codes are the RM_OPTIMSMALL_STOP_* constants below.
 * Status 0 writes outputs and out_evaluations. Status 3 writes the best point,
 * value and counts to *out; other errors leave outputs unchanged. Slices retain
 * whatever the core left in them. Unknown bounds are NaN and stop is UNKNOWN;
 * minimum jacobians is UINT32_MAX on status 3.
 * detail may be NULL; otherwise it is written on every call, all zero on status 0.
 * set contains RM_OPTIMSMALL_DETAIL_* presence bits for the numeric fields.
 * field is the core name (including option names); code identifies the C argument.
 * Required NULL pointers give kind 5 with their position. ctx and detail may be
 * NULL; slice pointers must be non-NULL even at length zero. Storage must be
 * aligned, valid for the stated lengths, and disjoint when writable.
 * Callbacks run on the calling thread, receive ctx unchanged and must not unwind.
 * No shared state: calls are independent. Returned strings are static, never freed.
 */"""


def fail(source: str, offset: int, message: str) -> NoReturn:
    """Report a source location and stop on unsupported syntax."""
    line = source.count("\n", 0, offset) + 1
    print(f"capi/src/lib.rs:{line}: {message}", file=sys.stderr)
    raise SystemExit(2)


def ctype(rust: str, suffix: str) -> str:
    """Translate one supported Rust ABI type; reject everything else."""
    rust = rust.strip().replace("$t", "T")
    primitives = {"T": "float" if suffix else "double", "f64": "double", "f32": "float",
                  "u32": "uint32_t", "u64": "uint64_t", "i32": "int32_t",
                  "usize": "size_t", "c_void": "void", "c_char": "char", "()": "void"}
    if rust.startswith(("*const ", "*mut ")):
        prefix = "const " if rust.startswith("*const ") else ""
        return prefix + ctype(rust.split(" ", 1)[1], suffix) + " *"
    if rust in primitives:
        return primitives[rust]
    if re.fullmatch(r"RmOptimsmall(?:Options|Scalar|Bracket|Minimum|Fn1|FnN|FnVec)<T>"
                    r"|RmOptimsmallErrorDetail", rust):
        name = re.sub(r"(?<!^)(?=[A-Z])", "_", rust.removesuffix("<T>"))
        return name.lower() + (suffix if rust.endswith("<T>") else "")
    message = f"unsupported ABI type: {rust}"
    raise ValueError(message)


def arguments(text: str, suffix: str) -> str:
    """Convert named arguments or record fields, including fixed character arrays."""
    result = []
    for item in filter(None, map(str.strip, text.split(","))):
        name, rust = map(str.strip, item.split(":", 1))
        array = re.fullmatch(r"\[c_char; (32|128)\]", rust)
        result.append(f"char {name}[{array[1]}]" if array else f"{ctype(rust, suffix)} {name}")
    return ", ".join(result) or "void"


def checked_arguments(source: str, offset: int, text: str, suffix: str) -> str:
    """Attach the originating source line to a type-conversion error."""
    try:
        return arguments(text, suffix)
    except ValueError as error:
        fail(source, offset, str(error))


def records(source: str) -> list[str]:
    """Read generic record invocations and the shared repr(C) detail."""
    output = []
    parsed = set()
    pattern = r"^record!\((\w+), \"([^\"]*)\", ([^\n]*)\);|pub struct (\w+) \{(.*?)\n\}"
    for match in re.finditer(pattern, source, re.MULTILINE | re.DOTALL):
        parsed.add(match.start())
        name, doc, body, shared, fields = match.groups()
        if shared and shared != "RmOptimsmallErrorDetail":
            continue
        entries = re.findall(r"(\w+)\s*:\s*([^,]+?)\s*=>\s*\"[^\"]*\"", body or "")
        if body and not re.fullmatch(r'(\w+:\s*\w+\s*=>\s*"[^"]*",?\s*)+', body):
            fail(source, match.start(), "unsupported record fields")
        if shared:
            entries = re.findall(r"pub (\w+): ([^,]+),", fields)
            residue = re.sub(r"\s*///[^\n]*", "", fields)
            if re.sub(r"\s*pub \w+: [^,]+,", "", residue).strip():
                fail(source, match.start(), "unsupported shared record fields")
        for suffix in ([""] if shared else ["", "_f32"]):
            cname = ctype(shared or name + "<T>", suffix)
            members = checked_arguments(source, match.start(),
                                        ",".join(f"{key}:{ty}" for key, ty in entries), suffix)
            output.append(f"/* {doc or 'Shared caller-owned error data.'} */")
            output.append(f"typedef struct {cname} {{ {members.replace(', ', '; ')}; }} {cname};")
    for match in re.finditer(r"^record!", source, re.MULTILINE):
        if match.start() not in parsed:
            fail(source, match.start(), "unsupported record invocation")
    return output


def declarations(source: str) -> list[str]:
    """Expand the supported export macros using their Rust signatures."""
    macros = dict(re.findall(r"macro_rules! (\w+) \{\n(.*?)^\}", source, re.MULTILINE | re.DOTALL))
    output = []
    parsed = set()
    pattern = (r'pub (?:unsafe )?extern "C" fn (rm_optimsmall_\w+)\(([^)]*)\)\s*->\s*([^{}\n]+)'
               r'|^(options_default|method_1d|bracket)! \{ "([^"]*)",([^}]+)\}'
               r'|^pair! \{ (\w+),([^}]+)\}')
    for match in re.finditer(pattern, source, re.MULTILINE):
        parsed.add(match.start())
        name, args, ret, shape, doc, pair, slice_shape, slice_pair = match.groups()
        try:
            if name:
                output.append(f"{ctype(ret, '')} {name}({arguments(args, '')});")
                continue
            shape = slice_shape or shape
            names = (slice_pair or pair).split(",")[:2]
            if slice_shape:
                signature = re.search(r"slice_export!\(\$name,\((.*?)\),(\w+),", macros[shape])
                if signature is None:
                    fail(source, match.start(), "unsupported slice export")
                args = signature[1] + f",{signature[2]}:*mut RmOptimsmallErrorDetail"
            else:
                template_name = "options_default" if shape == "options_default" else "export_method"
                template = macros[template_name]
                signature = re.search(r"fn \$name\((.*?)\)->i32", template)
                if signature is None:
                    fail(source, match.start(), "unsupported scalar export")
                args = signature[1].replace("$result", "RmOptimsmallBracket" if shape == "bracket"
                                            else "RmOptimsmallScalar")
            if not args.endswith("detail:*mut RmOptimsmallErrorDetail"):
                fail(source, match.start(), "export requires last argument detail")
            doc = doc or re.search(r"/// (Calls the corresponding core method[^\n]*)",
                                   macros["slice_export"])[1]
            output.append(f"/* {doc} */")
            for export, suffix in zip(names, ["", "_f32"], strict=True):
                output.append(f"int32_t {export.strip()}({arguments(args, suffix)});")
        except (ValueError, KeyError) as error:
            fail(source, match.start(), str(error))
    validate_exports(source, parsed)
    return output


def validate_exports(source: str, parsed: set[int]) -> None:
    """Reject unknown export shapes, including missing shared detail arguments."""
    for match in re.finditer(r"^\w+![^\n]*rm_optimsmall_", source, re.MULTILINE):
        if match.start() not in parsed:
            fail(source, match.start(), "unsupported export invocation")
    pattern = r'#\[unsafe\(no_mangle\)\]\s*pub (?:unsafe )?extern "C" fn ([^\n{]+)'
    exempt = {"rm_optimsmall_error_kind", "rm_optimsmall_error_kind_name",
              "rm_optimsmall_version", "rm_optimsmall_nelder_mead_work_len",
              "rm_optimsmall_powell_work_len", "rm_optimsmall_lm_work_len"}
    for match in re.finditer(pattern, source):
        signature = match[1]
        if signature.startswith("rm_optimsmall_"):
            if not re.fullmatch(r"\w+\([^)]*\)\s*->\s*[^{}]+", signature):
                fail(source, match.start(), "unsupported export signature")
            if signature.split("(")[0] not in exempt and not re.search(
                    r"detail\s*:\s*\*mut RmOptimsmallErrorDetail\s*\)", signature):
                fail(source, match.start(), "export requires last argument detail")
        elif not (signature.startswith("$name(") and re.search(
                r"(?:detail|\$detail):\*mut RmOptimsmallErrorDetail\)->i32", signature)):
            fail(source, match.start(), "export requires last argument detail")


def generate(source: str) -> str:
    """Render constants, records, callbacks and exports in source order."""
    output = ["/* Generated by python3 -I tools/gen_capi.py. Do not edit by hand. */",
              "#ifndef RICEMATH_OPTIMSMALL_H", "#define RICEMATH_OPTIMSMALL_H",
              "#include <stddef.h>", "#include <stdint.h>", "#ifdef __cplusplus",
              'extern "C" {', "#endif", RULES]
    for line_number, line in enumerate(source.splitlines()):
        if "RM_OPTIMSMALL_" not in line or "=" not in line:
            continue
        match = re.search(r'(RM_OPTIMSMALL_\w+)(?:: (?:i32|u32))? = (\d+)(?:, "([^"]*)")?;', line)
        if match:
            doc = match[3] or ("Numeric field presence bit." if "DETAIL_" in match[1]
                               else source.splitlines()[line_number - 1].removeprefix("/// "))
            output.extend([f"/* {doc} */", f"#define {match[1]} {match[2]}"])
        elif re.match(r"\s*(?:pub const )?RM_OPTIMSMALL_\w+\s*(?::|=)", line):
            fail(source, sum(len(s) + 1 for s in source.splitlines()[:line_number]),
                 "unsupported constant")
    output.extend(records(source))
    callback = r'pub type (\w+)<T> =\s*Option<\s*unsafe extern "C" fn\((.*?)\)(?: -> (T))?,?\s*>;'
    parsed_callbacks = set()
    for match in re.finditer(callback, source, re.DOTALL):
        parsed_callbacks.add(match.start())
        for suffix in ["", "_f32"]:
            name = ctype(match[1] + "<T>", suffix)
            args = checked_arguments(source, match.start(), match[2], suffix)
            output.append(f"typedef {ctype(match[3] or '()', suffix)} (*{name})({args});")
    for match in re.finditer(r"pub type RmOptimsmall", source):
        if match.start() not in parsed_callbacks:
            fail(source, match.start(), "unsupported callback declaration")
    output.extend(declarations(source))
    output.extend(["#ifdef __cplusplus", "}", "#endif", "#endif", ""])
    return "\n".join(output)


def main() -> int:
    """Write the header or check it without modifying any file."""
    source = (ROOT / "capi/src/lib.rs").read_text(encoding="utf-8")
    try:
        text = generate(source)
    except ValueError as error:
        fail(source, 0, str(error))
    target = ROOT / HEADER
    if sys.argv[1:] == ["--check"]:
        if not target.exists() or target.read_text(encoding="utf-8") != text:
            print(f"stale: {HEADER}")
            return 1
    elif sys.argv[1:]:
        print("usage: python3 -I tools/gen_capi.py [--check]", file=sys.stderr)
        return 2
    else:
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
