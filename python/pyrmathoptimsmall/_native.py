"""Load the C library and describe its ABI with ctypes."""

from __future__ import annotations

import ctypes as c
import importlib.util
import os
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

ENV = "RICEMATH_OPTIM_SMALL_LIB"
ROOT = Path(__file__).resolve().parents[2]


class LibraryNotFoundError(OSError):
    """The C library is in none of the places that `load` looks."""


def _library_name() -> str:
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    prefix = "" if sys.platform == "win32" else "lib"
    return f"{prefix}ricemath_optim_small_capi{suffix}"


def _wheel_path() -> Path:
    return Path(__file__).resolve().parent / "_lib" / _library_name()


def _default_path() -> Path:
    return ROOT / "target" / "release" / _library_name()


def _module_path() -> Path | None:
    """Return the file of the pyo3 module, found without importing it."""
    spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    return Path(spec.origin) if spec is not None and spec.origin else None


def _record(name: str, fields: list[tuple[str, type]]) -> type[c.Structure]:
    return type(name, (c.Structure,), {"_fields_": fields})


class Detail(c.Structure):
    """Mirror of `RmOptimsmallErrorDetail`."""

    _fields_ = (
        ("code", c.c_int32),
        ("set", c.c_uint32),
        ("expected", c.c_uint64),
        ("found", c.c_uint64),
        ("index", c.c_uint64),
        ("expected_value", c.c_double),
        ("found_value", c.c_double),
        ("field", c.c_char * 32),
        ("reason", c.c_char * 128),
    )


def _structs(t: type) -> dict[str, type[c.Structure]]:
    u, i = c.c_uint32, c.c_int32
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


STRUCTS = {False: _structs(c.c_double), True: _structs(c.c_float)}

# C argument kinds: callbacks f1 fn fg fv, ctx, t (a float), p (float array), n (size_t),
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
    "rm_optimsmall_error_kind": ("i", c.c_int32),
    "rm_optimsmall_error_kind_name": ("i", c.c_char_p),
    "rm_optimsmall_version": ("", c.c_char_p),
    "rm_optimsmall_nelder_mead_work_len": ("n", c.c_size_t),
    "rm_optimsmall_powell_work_len": ("n", c.c_size_t),
    "rm_optimsmall_bfgs_work_len": ("n", c.c_size_t),
    "rm_optimsmall_bfgs_fd_work_len": ("n", c.c_size_t),
    "rm_optimsmall_lbfgs_work_len": ("nn", c.c_size_t),
    "rm_optimsmall_lm_work_len": ("nn", c.c_size_t),
}


class Ratio(c.Structure):
    """Mirror of `rm_ratio`: the exact number num / den; den 0 is an error in C."""

    _fields_ = (("num", c.c_int64), ("den", c.c_int64))


def argtype(kind: str, *, single: bool) -> object:
    t = c.c_float if single else c.c_double
    fixed = {
        "ctx": c.c_void_p,
        "t": t,
        "p": c.POINTER(t),
        "n": c.c_size_t,
        "u32": c.POINTER(c.c_uint32),
        "i": c.c_int32,
        "r": Ratio,
        "i64": c.c_int64,
        "f1": c.CFUNCTYPE(t, t, c.c_void_p),
        "fn": c.CFUNCTYPE(t, c.POINTER(t), c.c_size_t, c.c_void_p),
        "fg": c.CFUNCTYPE(t, c.POINTER(t), c.c_size_t, c.POINTER(t), c.c_void_p),
        "fv": c.CFUNCTYPE(None, c.POINTER(t), c.c_size_t, c.POINTER(t), c.c_size_t, c.c_void_p),
    }
    return fixed.get(kind) or c.POINTER(STRUCTS[single][kind])


def load() -> c.CDLL:
    """Return the C library: env path, wheel, release build, else the pyo3 module file."""
    given = os.environ.get(ENV)
    module = _module_path()
    if given:
        path = Path(given)
    else:
        places = (_wheel_path(), _default_path(), module)
        path = next((p for p in places if p is not None and p.is_file()), _default_path())
    if not path.is_file():
        message = (
            f"library not found: {ENV}={given!r}; wheel {_wheel_path()}; "
            f"default {_default_path()}; pyo3 module {module}"
        )
        raise LibraryNotFoundError(message)
    lib = c.CDLL(str(path))
    for name, (kinds, restype) in FIXED.items():
        function = getattr(lib, name)
        function.argtypes = [argtype(k, single=False) for k in kinds]
        function.restype = restype
    return lib


LIB = load()


def bind(name: str, *, single: bool) -> Callable[..., int]:
    """Return the C function `name` (with `_f32` when single) with its argument types."""
    function = getattr(LIB, "rm_optimsmall_" + name + ("_f32" if single else ""))
    kinds = [*PROTOTYPES[name].split(), "detail"]
    function.argtypes = [
        c.POINTER(Detail) if k == "detail" else argtype(k, single=single) for k in kinds
    ]
    function.restype = c.c_int32
    return function
