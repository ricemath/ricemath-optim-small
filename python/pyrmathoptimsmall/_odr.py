"""Curve fits with errors in x and in y (orthogonal distance regression), over the C library.

The model is a Python function. A Python error inside a model is held, the C call ends with NaN
values, and the error is raised again after the call returns: it never crosses the C call.
"""

from __future__ import annotations

import ctypes as c
import dataclasses
from typing import TYPE_CHECKING, Any

from . import _functions, _native
from ._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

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


def _callbacks(
    model: Callable | None, deriv: Callable | None, t: Dyn, held: list
) -> tuple:
    """Wrap the Python functions as C callbacks that catch every Python error."""
    vec = c.POINTER(t)
    z = c.c_size_t
    model_t = c.CFUNCTYPE(None, vec, z, vec, z, vec, z, c.c_void_p)
    deriv_t = c.CFUNCTYPE(None, vec, z, vec, z, vec, z, vec, z, c.c_void_p)

    def model_c(x: Dyn, m: int, b: Dyn, p: int, out: Dyn, q: int, _ctx: Dyn) -> None:
        _run_body(held, out, q, lambda: model(x[:m], b[:p]))  # type: ignore[misc]

    def deriv_c(
        x: Dyn, m: int, b: Dyn, p: int, g: Dyn, gl: int, xd: Dyn, xl: int, _ctx: Dyn
    ) -> None:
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


def _run(
    name: str,
    model: Callable | None,
    deriv: Callable | None,
    data: tuple,
    errors: tuple,
    beta0: Sequence[float],
    options: object,
    limits: tuple | None,
    *,
    single: bool,
) -> OdrResult:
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
        c.byref(_functions._options(options, single=single)),
        work,
        z(len(work)),
        c.byref(out),
    ]
    function = getattr(
        _native.LIB, f"rm_optimsmall_{name}" + ("_f32" if single else "")
    )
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


def _make(*, single: bool) -> dict[str, Callable]:
    suffix = "_f32" if single else ""

    def fit(
        model: Callable,
        deriv: Callable,
        x: Dyn,
        y: Dyn,
        sigma_x: Dyn,
        sigma_y: Dyn,
        beta0: Sequence[float],
        options: object = None,
        *,
        m: int = 1,
        q: int = 1,
    ) -> OdrResult:
        """Fit `y = f(x, beta)` with errors in x and in y. `x` and `y` hold one row per point."""
        n = len(_flat(x)) // m
        return _run(
            "odr_fit",
            model,
            deriv,
            (x, y, n, m, q),
            (sigma_x, sigma_y),
            beta0,
            options,
            None,
            single=single,
        )

    def fit_implicit(
        model: Callable,
        deriv: Callable,
        x: Dyn,
        sigma_x: Dyn,
        beta0: Sequence[float],
        options: object = None,
        *,
        m: int = 2,
    ) -> OdrResult:
        """Fit the implicit curve `f(x, beta) = 0` with errors in all of x."""
        n = len(_flat(x)) // m
        return _run(
            "odr_fit_implicit",
            model,
            deriv,
            (x, [0.0], n, m, 1),
            (sigma_x, [0.0]),
            beta0,
            options,
            None,
            single=single,
        )

    def fit_fd(
        model: Callable,
        x: Dyn,
        y: Dyn,
        sigma_x: Dyn,
        sigma_y: Dyn,
        beta0: Sequence[float],
        options: object = None,
        *,
        m: int = 1,
        q: int = 1,
    ) -> OdrResult:
        """Like `odr_fit`, with the slopes by finite differences."""
        n = len(_flat(x)) // m
        return _run(
            "odr_fit_fd",
            model,
            None,
            (x, y, n, m, q),
            (sigma_x, sigma_y),
            beta0,
            options,
            None,
            single=single,
        )

    def fit_cov(
        model: Callable,
        deriv: Callable,
        x: Dyn,
        y: Dyn,
        err_cov: Dyn,
        beta0: Sequence[float],
        options: object = None,
        *,
        m: int = 1,
        q: int = 1,
    ) -> OdrResult:
        """Like `odr_fit`, with one covariance matrix of side `m + q` for each point."""
        n = len(_flat(x)) // m
        return _run(
            "odr_fit_cov",
            model,
            deriv,
            (x, y, n, m, q),
            (err_cov,),
            beta0,
            options,
            None,
            single=single,
        )

    def fixed(
        model: Callable,
        deriv: Callable,
        x: Dyn,
        y: Dyn,
        sigma_x: Dyn,
        sigma_y: Dyn,
        beta0: Sequence[float],
        fixed_mask: Sequence[bool] = (),
        lower: Sequence[float] = (),
        upper: Sequence[float] = (),
        options: object = None,
        *,
        m: int = 1,
        q: int = 1,
    ) -> OdrResult:
        """Like `odr_fit`, with fixed parameters and bounds; an empty part is not used."""
        n = len(_flat(x)) // m
        t = c.c_float if single else c.c_double
        mask = (c.c_uint8 * max(len(fixed_mask), 1))(
            *[1 if v else 0 for v in fixed_mask]
        )
        lo = (t * max(len(lower), 1))(*lower)
        hi = (t * max(len(upper), 1))(*upper)
        sizes = (len(fixed_mask), len(lower), len(upper))
        return _run(
            "odr_fixed",
            model,
            deriv,
            (x, y, n, m, q),
            (sigma_x, sigma_y),
            beta0,
            options,
            ((mask, sizes[0]), (lo, sizes[1]), (hi, sizes[2])),
            single=single,
        )

    names = {
        "odr_fit": fit,
        "odr_fit_implicit": fit_implicit,
        "odr_fit_fd": fit_fd,
        "odr_fit_cov": fit_cov,
        "odr_fixed": fixed,
    }
    return {name + suffix: f for name, f in names.items()}


PUBLIC: dict[str, Callable] = {**_make(single=False), **_make(single=True)}
PUBLIC["odr_work_len"] = work_len
