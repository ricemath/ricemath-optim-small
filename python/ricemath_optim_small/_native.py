"""Load the C library and describe its ABI with ctypes."""

from __future__ import annotations

import ctypes as C
import os
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

ENV = "RICEMATH_OPTIM_SMALL_LIB"
ROOT = Path(__file__).resolve().parents[2]


class LibraryNotFoundError(OSError):
    """The C library is in neither place that `load` looks."""


def _default_path() -> Path:
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    return ROOT / "target" / "release" / f"libricemath_optim_small_capi{suffix}"


def _record(name: str, fields: list[tuple[str, type]]) -> type[C.Structure]:
    return type(name, (C.Structure,), {"_fields_": fields})


class Detail(C.Structure):
    """Mirror of `RmOptimsmallErrorDetail`."""

    _fields_ = (
        ("code", C.c_int32),
        ("set", C.c_uint32),
        ("expected", C.c_uint64),
        ("found", C.c_uint64),
        ("index", C.c_uint64),
        ("expected_value", C.c_double),
        ("found_value", C.c_double),
        ("field", C.c_char * 32),
        ("reason", C.c_char * 128),
    )


def _structs(t: type) -> dict[str, type[C.Structure]]:
    u, i = C.c_uint32, C.c_int32
    names = {
        "options": ["xtol_abs", "xtol_rel", "ftol_abs", "ftol_rel", "gtol"],
        "scalar": ["x", "value", "lo", "hi"],
        "bracket": ["a", "b", "c", "fa", "fb", "fc"],
        "minimum": ["value"],
    }
    tails = {
        "options": ["max_iter", "max_evals"],
        "scalar": ["iterations", "evaluations", "stop"],
        "bracket": ["evaluations"],
        "minimum": ["iterations", "evaluations", "jacobians", "stop"],
    }
    result = {}
    for key, floats in names.items():
        fields = [(n, t) for n in floats] + [(n, i if n == "stop" else u) for n in tails[key]]
        result[key] = _record(f"Rm_{key}_{t.__name__}", fields)
    return result


STRUCTS = {False: _structs(C.c_double), True: _structs(C.c_float)}

# C argument kinds: callbacks f1 fn fv, ctx, t (a float), p (float array), n (size_t),
# u32 (output count), options, scalar, bracket, minimum (pointers to the result structs).
PROTOTYPES = {
    "options_default": "options",
    "golden": "f1 ctx t t options scalar",
    "brent_min": "f1 ctx t t options scalar",
    "bracket_min": "f1 ctx t t options bracket",
    "cholesky_factor": "p n n",
    "cholesky_solve": "p n n p n",
    "covariance": "p n n n t p n p n",
    "gradient_fd": "fn ctx p n p n u32",
    "jacobian_fd": "fv ctx p n p n p n p n u32",
    "nelder_mead": "fn ctx p n options p n minimum",
    "powell": "fn ctx p n options p n minimum",
    "levenberg_marquardt": "fv fv ctx p n n options p n minimum",
    "levenberg_marquardt_fd": "fv ctx p n n options p n minimum",
    "gradient_richardson": "fn ctx p n p n u32",
    "derivative_richardson": "f1 ctx t p u32",
    "hessian_fd": "fn ctx p n p n u32",
    "cholesky_logdet": "p n n p",
    "cholesky_inverse": "p n n p n",
    "cholesky_rank1_update": "p n n p n",
}
# Functions without a detail argument: name, argument kinds, result type.
FIXED = {
    "rm_optimsmall_error_kind": ("i", C.c_int32),
    "rm_optimsmall_error_kind_name": ("i", C.c_char_p),
    "rm_optimsmall_version": ("", C.c_char_p),
    "rm_optimsmall_nelder_mead_work_len": ("n", C.c_size_t),
    "rm_optimsmall_powell_work_len": ("n", C.c_size_t),
    "rm_optimsmall_lm_work_len": ("nn", C.c_size_t),
}


def _argtype(kind: str, single: bool) -> object:
    t = C.c_float if single else C.c_double
    fixed = {
        "ctx": C.c_void_p,
        "t": t,
        "p": C.POINTER(t),
        "n": C.c_size_t,
        "u32": C.POINTER(C.c_uint32),
        "i": C.c_int32,
        "f1": C.CFUNCTYPE(t, t, C.c_void_p),
        "fn": C.CFUNCTYPE(t, C.POINTER(t), C.c_size_t, C.c_void_p),
        "fv": C.CFUNCTYPE(None, C.POINTER(t), C.c_size_t, C.POINTER(t), C.c_size_t, C.c_void_p),
    }
    return fixed.get(kind) or C.POINTER(STRUCTS[single][kind])


def load() -> C.CDLL:
    """Return the C library from `RICEMATH_OPTIM_SMALL_LIB`, else the release build."""
    given = os.environ.get(ENV)
    path = Path(given) if given else _default_path()
    if not path.is_file():
        message = f"library not found: set {ENV} to a file, or build {_default_path()}"
        raise LibraryNotFoundError(message)
    lib = C.CDLL(str(path))
    for name, (kinds, restype) in FIXED.items():
        function = getattr(lib, name)
        function.argtypes = [_argtype(k, False) for k in kinds]
        function.restype = restype
    return lib


LIB = load()


def bind(name: str, single: bool) -> Callable[..., int]:
    """Return the C function `name` (with `_f32` when single) with its argument types."""
    function = getattr(LIB, "rm_optimsmall_" + name + ("_f32" if single else ""))
    kinds = [*PROTOTYPES[name].split(), "detail"]
    function.argtypes = [
        C.POINTER(Detail) if k == "detail" else _argtype(k, single) for k in kinds
    ]
    function.restype = C.c_int32
    return function
