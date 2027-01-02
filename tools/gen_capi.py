"""Generate the C99 ABI from the deliberately small Rust export grammar."""

from __future__ import annotations

import re
import sys
from pathlib import Path
from typing import NoReturn

ROOT = Path(__file__).resolve().parent.parent
HEADER = Path("capi/include/ricemath_optimsmall.h")
RULES = """/* Status 0: success; else kind = code & 255, plus 256 * (position + 1).
 * Positions start at 0; option names identify options. Kinds: 0 ok, 1 invalid_input,
 * 2 non_finite_value, 3 iteration_limit, 4 not_positive_definite, 5 null_pointer,
 * 6 panic, 7 unknown_error. Stops: RM_OPTIMSMALL_STOP_* below. Status 0 writes outputs
 * and out_evaluations; status 3 writes best point, value, counts to *out. Other errors
 * leave outputs unchanged; slices retain core mutations. detail may be NULL, written
 * every call when non-NULL, all zero on status 0. set: RM_OPTIMSMALL_DETAIL_* bits;
 * field is the core name (including options); code identifies the C argument.
 * Required NULL: kind 5 with position; ctx/detail may be NULL, slices never (even length 0).
 * Callbacks: calling thread, ctx unchanged, no unwind. No shared state; strings static. */"""


def fail(source: str, offset: int, message: str) -> NoReturn:
    """Report a source location and stop on unsupported syntax."""
    print(f"capi/src/lib.rs:{source.count(chr(10), 0, offset) + 1}: {message}", file=sys.stderr)
    raise SystemExit(2)


def ctype(rust: str, suffix: str) -> str:
    """Translate one supported Rust ABI type; reject everything else."""
    rust = rust.strip().replace("$t", "T")
    rust = rust.replace("<f64>", "<T>")
    if rust == "RmRatio":
        return "rm_ratio"
    primitives = {"T": "float" if suffix else "double", "f64": "double", "f32": "float",
                  "i64": "int64_t", "u8": "uint8_t", "u32": "uint32_t", "u64": "uint64_t",
                  "i32": "int32_t", "usize": "size_t", "c_void": "void", "c_char": "char",
                  "()": "void"}
    if rust.startswith(("*const ", "*mut ")):
        prefix = "const " if rust.startswith("*const ") else ""
        return prefix + ctype(rust.split(" ", 1)[1], suffix) + " *"
    if re.fullmatch(r"RmOptimsmall(?:Options|Scalar|Bracket|Minimum|Odr|Fn1|FnN|FnVec"
                    r"|FnGrad|FnOdrDeriv|FnOdr)<T>"
                    r"|RmOptimsmallErrorDetail", rust):
        name = re.sub(r"(?<!^)(?=[A-Z])", "_", rust.removesuffix("<T>"))
        return name.lower() + (suffix if rust.endswith("<T>") else "")
    return primitives[rust]


def arguments(text: str, suffix: str) -> str:
    """Convert named arguments or record fields, including fixed character arrays."""
    result = []
    for item in filter(None, map(str.strip, text.split(","))):
        name, rust = map(str.strip, item.split(":", 1))
        array = re.fullmatch(r"\[c_char; (32|128)\]", rust)
        result.append(f"char {name}[{array[1]}]" if array else f"{ctype(rust, suffix)} {name}")
    return ", ".join(result) or "void"


def required(pattern: str, text: str) -> re.Match[str]:
    """Match required syntax, raising a diagnostic for the caller's source line."""
    match = re.search(pattern, text, re.MULTILINE | re.DOTALL)
    if match is None:
        message = f"unsupported syntax: {pattern}"
        raise ValueError(message)
    return match


def records(source: str) -> list[str]:
    """Read generic record invocations and the shared repr(C) detail."""
    output = []
    for match in re.finditer(r"^record![^\n]*|pub struct RmOptimsmallErrorDetail \{.*?\n\}",
                             source, re.MULTILINE | re.DOTALL):
        try:
            shared = match[0].startswith("pub struct")
            if shared:
                name, body = required(r"pub struct (\w+) \{(.*)\n\}", match[0]).groups()
                doc = "Shared caller-owned error data."
                body = re.sub(r"\s*///[^\n]*", "", body).replace("pub ", "")
            else:
                name, doc, body = required(r'^record!\((\w+), "([^"]*)", (.*)\);$',
                                           match[0]).groups()
                body = re.sub(r'\s*=>\s*"[^"]*"', "", body)
            for suffix in (("",) if shared else ("", "_f32")):
                cname = ctype(name + ("" if shared else "<T>"), suffix)
                members = arguments(body, suffix).replace(", ", "; ")
                output.append(f"typedef struct {cname} {{ {members}; }} {cname}; /* {doc} */")
        except (ValueError, KeyError) as error:
            fail(source, match.start(), str(error))
    return output


def flat(signature: str) -> str:
    """Join a possibly multi-line signature: one line, no trailing comma, compact arrow."""
    text = re.sub(r"\s+", " ", signature).strip()
    text = re.sub(r",\s*\)", ")", text)
    return re.sub(r"\)\s*->\s*", ")->", text)


def declarations(source: str) -> list[str]:
    """Expand export macros, rejecting unknown shapes and missing detail arguments."""
    macros = dict(re.findall(r"macro_rules! (\w+) \{\n(.*?)^\}", source, re.MULTILINE | re.DOTALL))
    output = []
    exempt = {"error_kind", "error_kind_name", "version", "nelder_mead_work_len",
              "powell_work_len", "bfgs_work_len", "bfgs_fd_work_len", "lbfgs_work_len",
              "lm_work_len", "odr_work_len", "lm_robust_work_len", "nnls_work_len",
              "curve_work_len"}
    for match in re.finditer(r'#\[unsafe\(no_mangle\)\]\s*pub (?:unsafe )?extern "C" fn ([^{]+)',
                             source):
        signature = flat(match[1])
        if signature.split("(")[0].removeprefix("rm_optimsmall_") not in exempt and not re.search(
                r"(?:detail|\$detail):\s*\*mut RmOptimsmallErrorDetail\)->i32", signature):
            fail(source, match.start(), "export requires last argument detail")
    pattern = (r'pub (?:unsafe )?extern "C" fn rm_optimsmall_[^{]+'
               r'|^\w+![^\n]*rm_optimsmall_[^\n]*')
    for match in re.finditer(pattern, source, re.MULTILINE):
        try:
            if match[0].startswith("pub"):
                name, args, ret = required(r"fn (\w+)\(([^)]*)\)->(.+)", flat(match[0])).groups()
                output.append(f"{ctype(ret, '')} {name}({arguments(args, '')});")
                continue
            shape, doc, first, _second = required(
                r'^(\w+)! \{ (?:(?:"([^"]*)",)|(?:(\w+),))?\s*(rm_optimsmall_\w+),',
                match[0]).groups()
            names = re.findall(r"rm_optimsmall_\w+", match[0])[:2]
            if shape in ("pair", "nnls_pair", "curve_pair"):
                signature = required(r"slice_export!\(\$name,\((.*?)\),(\w+),", macros[first])
                args = signature[1] + f",{signature[2]}:*mut RmOptimsmallErrorDetail"
                doc = required(r"/// (Calls the corresponding core method[^\n]*)",
                               macros["slice_export"])[1]
            elif shape in ("options_default", "method_1d", "bracket"):
                template = "options_default" if shape == "options_default" else "export_method"
                args = required(r"fn \$name\((.*?)\)->i32", macros[template])[1].replace(
                    "$result", "RmOptimsmallBracket" if shape == "bracket" else "RmOptimsmallScalar"
                )
            else:
                fail(source, match.start(), "unsupported export invocation")
            output.append(f"/* {doc} */")
            for export, suffix in zip(names, ("", "_f32"), strict=True):
                output.append(f"int32_t {export}({arguments(args, suffix)});")
        except (ValueError, KeyError) as error:
            fail(source, match.start(), str(error))
    return output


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
            output.append(f"#define {match[1]} {match[2]} /* {doc} */")
        elif re.match(r"\s*(?:pub const )?RM_OPTIMSMALL_\w+\s*(?::|=)", line):
            fail(source, sum(len(s) + 1 for s in source.splitlines()[:line_number]),
                 "unsupported constant")
    output.extend(records(source))
    output.append("typedef struct rm_ratio { int64_t num; int64_t den; } rm_ratio; "
                  "/* Exact ratio num / den for the number forms; den 0 is an error. */")
    callback = r'pub type (\w+)<T> =\s*Option<\s*unsafe extern "C" fn\((.*?)\)(?: -> (T))?,?\s*>;'
    for match in re.finditer(r"pub type RmOptimsmall[^;]*;", source):
        try:
            declaration = required(callback, match[0])
            for suffix in ("", "_f32"):
                name = ctype(declaration[1] + "<T>", suffix)
                args = arguments(declaration[2], suffix)
                output.append(f"typedef {ctype(declaration[3] or '()', suffix)} (*{name})({args});")
        except (ValueError, KeyError) as error:
            fail(source, match.start(), str(error))
    output.extend(declarations(source))
    output.extend(["#ifdef __cplusplus", "}", "#endif", "#endif", ""])
    return "\n".join(output)


def main() -> int:
    """Write the header or check it without modifying any file."""
    source = (ROOT / "capi/src/lib.rs").read_text(encoding="utf-8")
    source += "\n" + (ROOT / "capi/src/forms.rs").read_text(encoding="utf-8")
    text = generate(source)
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
