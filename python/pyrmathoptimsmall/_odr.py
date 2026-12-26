"""Curve fits with errors in x and in y (orthogonal distance regression), over the C library.

The model is a Python function. A Python error inside a model is held, the C call ends with NaN
values, and the error is raised again after the call returns: it never crosses the C call.
"""

from __future__ import annotations

import ctypes as c
import dataclasses
import inspect
from typing import TYPE_CHECKING, Any

from . import _functions, _native
from ._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable

Dyn = Any
_MODELS = {"line": 0, "polynomial": 1, "exponential": 2, "power": 3, "circle": 4}


@dataclasses.dataclass(frozen=True)
class OdrResult:
    """The result of a fit: `beta`, the corrections `delta` of x, the covariance `cov`, and S."""

    beta: list[float]
    delta: list[float]
    cov: list[float]
    s: float
    dof: int
    scale: float
    iterations: int
    evaluations: int
    stop: _functions.Stop


def _result_type(t: Dyn) -> type[c.Structure]:
    fields = [
        ("s", t),
        ("scale", t),
        ("dof", c.c_uint64),
        ("iterations", c.c_uint32),
        ("evaluations", c.c_uint32),
        ("stop", c.c_int32),
    ]
    return type("Odr", (c.Structure,), {"_fields_": fields})


def _flat(v: Dyn) -> list[float]:
    """Read a flat list or a list of rows (or a NumPy array) as one flat list of floats."""
    items: Dyn = v.tolist() if hasattr(v, "tolist") else v
    out: list[float] = []
    for item in items:
        if isinstance(item, (list, tuple)) or hasattr(item, "tolist"):
            out.extend(_flat(item))
        else:
            out.append(float(item))
    return out


def work_len(n: int, p: int, m: int, q: int) -> int:
    """Return the length of the work array that a fit with `n` points needs."""
    return int(
        _native.LIB.rm_optimsmall_odr_work_len(
            c.c_size_t(n), c.c_size_t(p), c.c_size_t(m), c.c_size_t(q)
        )
    )


def _fill(out: Dyn, values: Dyn, n: int) -> None:
    flat = _flat(values)
    if len(flat) != n:
        message = f"the function gave {len(flat)} values, expected {n}"
        raise ValueError(message)
    for i, v in enumerate(flat):
        out[i] = v


def _run_body(held: list, out: Dyn, n: int, body: Callable[[], Dyn]) -> None:
    """Fill `out` from `body`; on a Python error hold it and write NaN."""
    try:
        _fill(out, body(), n)
    except (
        ArithmeticError,
        AttributeError,
        LookupError,
        OSError,
        RuntimeError,
        TypeError,
        ValueError,
    ) as error:
        held.append(error)
        for i in range(n):
            out[i] = float("nan")


def _callbacks(model: Callable | None, deriv: Callable | None, t: Dyn, held: list) -> tuple:
    """Wrap the Python functions as C callbacks that catch every Python error."""
    vec = c.POINTER(t)
    z = c.c_size_t
    model_t = c.CFUNCTYPE(None, vec, z, vec, z, vec, z, c.c_void_p)
    deriv_t = c.CFUNCTYPE(None, vec, z, vec, z, vec, z, vec, z, c.c_void_p)

    def model_c(*a: Dyn) -> None:
        x, m, b, p, out, q = a[:6]
        _run_body(held, out, q, lambda: model(x[:m], b[:p]))  # type: ignore[misc]

    def deriv_c(*a: Dyn) -> None:
        x, m, b, p, g, gl, xd, xl = a[:8]
        both = (t * (gl + xl))()

        def body() -> list[float]:
            gv, xv = deriv(x[:m], b[:p])  # type: ignore[misc]
            return [*_flat(gv), *_flat(xv)]

        _run_body(held, both, gl + xl, body)
        for i in range(gl):
            g[i] = both[i]
        for i in range(xl):
            xd[i] = both[gl + i]

    keep = (model_t(model_c) if model else None, deriv_t(deriv_c) if deriv else None)
    held.append(keep)
    return keep


def _run(name: str, model: Callable | None, deriv: Callable | None, spec: dict) -> OdrResult:
    single = spec["single"]
    data, errors, beta0 = spec["data"], spec["errors"], spec["beta0"]
    limits = spec.get("limits")
    t = c.c_float if single else c.c_double
    z = c.c_size_t
    x, y = _flat(data[0]), _flat(data[1])
    n, m = int(data[2]), int(data[3])
    q = int(data[4])
    beta = _flat(beta0)
    p = len(beta)
    arrays = [(t * len(v))(*v) for v in (x, y, *(_flat(e) for e in errors))]
    lens = [len(x), len(y), *(len(_flat(e)) for e in errors)]
    held: list = []
    cbs = _callbacks(model, deriv, t, held)
    keep_beta = (t * p)(*beta)
    delta, cov = (t * (n * m))(), (t * (p * p))()
    work = (t * work_len(n, p, m, q))()
    out, detail = _result_type(t)(), _native.Detail()
    lead = [cb for cb in cbs if cb is not None] if name != "odr_fit_fd" else [cbs[0]]
    args: list[Dyn] = [*lead, None, z(n), z(m), z(q)]
    for arr, ln in zip(arrays, lens, strict=True):
        args += [arr, z(ln)]
    for arr, ln in limits or ():
        args += [arr, z(ln)]
    args += [keep_beta, z(p), delta, z(len(delta)), cov, z(len(cov))]
    args += [
        c.byref(_functions.build_options(spec["options"], single=single)),
        work,
        z(len(work)),
        c.byref(out),
    ]
    function = getattr(_native.LIB, f"rm_optimsmall_{name}" + ("_f32" if single else ""))
    code = function(*args, c.byref(detail))
    errors_held = [e for e in held if isinstance(e, BaseException)]
    if errors_held:
        raise errors_held[0]
    check(code, detail)
    return OdrResult(
        list(keep_beta),
        list(delta),
        list(cov),
        out.s,
        out.dof,
        out.scale,
        out.iterations,
        out.evaluations,
        _functions.Stop(out.stop),
    )


_FIT_ARGS = ("x", "y", "sigma_x", "sigma_y", "beta0")
_SHAPES = {
    "odr_fit": ("model deriv " + " ".join(_FIT_ARGS) + " options", 1, 1),
    "odr_fit_implicit": ("model deriv x sigma_x beta0 options", 2, 1),
    "odr_fit_fd": ("model " + " ".join(_FIT_ARGS) + " options", 1, 1),
    "odr_fit_cov": ("model deriv x y err_cov beta0 options", 1, 1),
    "odr_fixed": (
        "model deriv " + " ".join(_FIT_ARGS) + " fixed_mask lower upper options",
        1,
        1,
    ),
}
_DOCS = {
    "odr_fit": "Fit `y = f(x, beta)` with errors in x and in y; one row per point.",
    "odr_fit_implicit": "Fit the implicit curve `f(x, beta) = 0` with errors in all of x.",
    "odr_fit_fd": "Like `odr_fit`, with the slopes by finite differences.",
    "odr_fit_cov": "Like `odr_fit`, with one covariance matrix of side `m + q` for each point.",
    "odr_fixed": "Like `odr_fit`, with fixed parameters and bounds; an empty part is not used.",
}
_EMPTY = ("fixed_mask", "lower", "upper")


def _spec(name: str, a: dict, m: int, q: int, *, single: bool) -> dict:
    """Build the run description from the bound arguments of a public function."""
    x = a["x"]
    n = len(_flat(x)) // m
    spec: dict = {"single": single, "beta0": a["beta0"], "options": a["options"]}
    if name == "odr_fit_implicit":
        spec["data"] = (x, [0.0], n, m, 1)
        spec["errors"] = (a["sigma_x"], [0.0])
    elif name == "odr_fit_cov":
        spec["data"] = (x, a["y"], n, m, q)
        spec["errors"] = (a["err_cov"],)
    else:
        spec["data"] = (x, a["y"], n, m, q)
        spec["errors"] = (a["sigma_x"], a["sigma_y"])
    if name == "odr_fixed":
        t = c.c_float if single else c.c_double
        fixed_mask, lower, upper = (a[k] for k in _EMPTY)
        mask = (c.c_uint8 * max(len(fixed_mask), 1))(*[1 if v else 0 for v in fixed_mask])
        lo = (t * max(len(lower), 1))(*lower)
        hi = (t * max(len(upper), 1))(*upper)
        spec["limits"] = ((mask, len(fixed_mask)), (lo, len(lower)), (hi, len(upper)))
    return spec


def _make_one(name: str, *, single: bool) -> Callable:
    names, m0, q0 = _SHAPES[name][0].split(), _SHAPES[name][1], _SHAPES[name][2]
    defaults = {"options": None, "fixed_mask": (), "lower": (), "upper": ()}
    params = [
        inspect.Parameter(
            p,
            inspect.Parameter.POSITIONAL_OR_KEYWORD,
            default=defaults.get(p, inspect.Parameter.empty),
        )
        for p in names
    ]
    params.append(inspect.Parameter("m", inspect.Parameter.KEYWORD_ONLY, default=m0))
    if name != "odr_fit_implicit":
        params.append(inspect.Parameter("q", inspect.Parameter.KEYWORD_ONLY, default=q0))
    signature = inspect.Signature(params)
    uses_deriv = "deriv" in names

    def function(*args: object, **kwargs: object) -> OdrResult:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        a = bound.arguments
        spec = _spec(name, a, int(a["m"]), int(a.get("q", q0)), single=single)
        return _run(name, a["model"], a["deriv"] if uses_deriv else None, spec)

    new_name = name + ("_f32" if single else "")
    attrs = {"__name__": new_name, "__qualname__": new_name, "__doc__": _DOCS[name]}
    for key, value in attrs.items():
        setattr(function, key, value)
    function.__dict__["__signature__"] = signature
    return function


def _make(*, single: bool) -> dict[str, Callable]:
    suffix = "_f32" if single else ""
    return {name + suffix: _make_one(name, single=single) for name in _SHAPES}


PUBLIC: dict[str, Callable] = _make(single=False) | _make(single=True)
PUBLIC["odr_work_len"] = work_len
