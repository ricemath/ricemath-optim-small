"""The public functions, made from one table through one factory."""

from __future__ import annotations

import ctypes as c
import dataclasses
import enum
import inspect
import math
from contextlib import AbstractContextManager
from typing import TYPE_CHECKING, Any

from . import _native
from ._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable, MutableSequence, Sequence


# Stop codes of `RM_OPTIMSMALL_STOP_*`, in C order from 0.
Stop = enum.IntEnum(
    "Stop",
    ["TOLERANCE", "GRADIENT", "SMALL_STEP", "NO_PROGRESS", "UNKNOWN"],
    start=0,
    module=__name__,
)


# Reuse the native field definitions so Python records follow the C result layout.
_RESULTS = {
    key: dataclasses.make_dataclass(
        name,
        [
            (field, Stop if field == "stop" else float if kind == c.c_double else int)
            for field, kind, *_ in _native.STRUCTS[False][key]._fields_
        ],
        frozen=True,
        namespace={"__module__": __name__, "__doc__": f"Immutable {key} record."},
    )
    for key, name in (
        ("options", "Options"),
        ("scalar", "Scalar"),
        ("bracket", "Bracket"),
        ("minimum", "Minimum"),
    )
}
Options, Scalar, Bracket, Minimum = (
    _RESULTS[key] for key in ("options", "scalar", "bracket", "minimum")
)


@dataclasses.dataclass(frozen=True)
class Derivative:
    """A derivative and the evaluations it took."""

    value: float
    evaluations: int


# Arrays that the C call writes: they are copied back into a list that the caller passes.
_WRITTEN = {"g", "hess", "jac", "work", "out", "a", "b", "v", "x", "cov", "se", "corr"}

# name: (parameter names in C order, C arguments, result). In the C arguments: cb callback,
# ctx, $p value, @p array, #p its length, res result struct, val float output, evals count.
_TABLE = {
    "options_default": ("", "res", "options"),
    "golden": ("f a b options", "cb ctx $a $b $options res", "scalar"),
    "bracket_min": ("f a b options", "cb ctx $a $b $options res", "bracket"),
    "brent_min": ("f a b options", "cb ctx $a $b $options res", "scalar"),
    "gradient_richardson": ("f x g", "cb ctx @x #x @g #g evals", "count"),
    "derivative_richardson": ("f x", "cb ctx $x val evals", "derivative"),
    "gradient_fd": ("f x g", "cb ctx @x #x @g #g evals", "count"),
    "jacobian_fd": ("f x r0 jac work", "cb ctx @x #x @r0 #r0 @jac #jac @work #work evals", "count"),
    "hessian_fd": ("f x hess", "cb ctx @x #x @hess #hess evals", "count"),
    "cholesky_factor": ("a n", "@a #a $n", "none"),
    "cholesky_solve": ("l n b", "@l #l $n @b #b", "none"),
    "cholesky_logdet": ("l n", "@l #l $n val", "value"),
    "cholesky_inverse": ("l n out", "@l #l $n @out #out", "none"),
    "cholesky_rank1_update": ("l n v", "@l #l $n @v #v", "none"),
    "covariance": ("jac m n cost cov work", "@jac #jac $m $n $cost @cov #cov @work #work", "none"),
    "covariance_unscaled": ("jac m n cov work", "@jac #jac $m $n @cov #cov @work #work", "none"),
    "standard_errors": ("cov n se", "@cov #cov $n @se #se", "none"),
    "correlation": ("cov n corr", "@cov #cov $n @corr #corr", "none"),
    "levenberg_marquardt": (
        "residual jacobian x m options work",
        "cb:residual cb:jacobian ctx @x #x $m $options @work #work res",
        "minimum",
    ),
    "levenberg_marquardt_weighted": (
        "residual jacobian weights x m options work",
        "cb:residual cb:jacobian ctx @weights #weights @x #x $m $options @work #work res",
        "minimum",
    ),
    "levenberg_marquardt_fd": (
        "residual x m options work",
        "cb:residual ctx @x #x $m $options @work #work res",
        "minimum",
    ),
    "levenberg_marquardt_robust": (
        "residual jacobian loss f_scale x m options work",
        "cb:residual cb:jacobian ctx $loss $f_scale @x #x $m $options @work #work res",
        "minimum",
    ),
    "nelder_mead": ("f x options work", "cb ctx @x #x $options @work #work res", "minimum"),
    "nelder_mead_bounded": (
        "f x lower upper options work",
        "cb ctx @x #x @lower #lower @upper #upper $options @work #work res",
        "minimum",
    ),
}
_TABLE["bfgs"] = ("f x options work", "cb ctx @x #x $options @work #work res", "minimum")
_TABLE["bfgs_fd"] = _TABLE["nelder_mead"]
_TABLE["lbfgs"] = (
    "f x history options work",
    "cb ctx @x #x $history $options @work #work res",
    "minimum",
)
_TABLE["powell"] = _TABLE["nelder_mead"]
_TABLE["powell_bounded"] = _TABLE["nelder_mead_bounded"]
# Part 2 C prototypes that the loader table lacks; the loss code is a C uint32, passed as "i".
_native.PROTOTYPES.update(
    {
        "covariance_unscaled": "p n n n p n p n",
        "standard_errors": "p n n p n",
        "correlation": "p n n p n",
        "levenberg_marquardt_weighted": "fv fv ctx p n p n n options p n minimum",
        "levenberg_marquardt_robust": "fv fv ctx i t p n n options p n minimum",
        "nelder_mead_bounded": "fn ctx p n p n p n options p n minimum",
        "bfgs": "fg ctx p n options p n minimum",
        "bfgs_fd": "fn ctx p n options p n minimum",
        "lbfgs": "fg ctx p n n options p n minimum",
        "powell_bounded": "fn ctx p n p n p n options p n minimum",
    }
)


@dataclasses.dataclass
class _Capture(AbstractContextManager):
    """Keep a callback failure within the C boundary until the call returns."""

    state: list[BaseException]

    def __exit__(self, _kind: object, error: BaseException | None, _trace: object) -> bool:
        if error is not None:
            self.state.append(error)
        return True


def _guarded(state: list[BaseException], call: Callable[[], float | None]) -> float:
    """Run a Python callback; keep its exception and answer NaN."""
    if not state:
        with _Capture(state):
            value = call()
            return 0.0 if value is None else value
    return math.nan


def _callback(
    kind: str, function: Callable[..., float | None], state: list, *, single: bool
) -> object:
    """Wrap a Python callable in the ctypes function type of the C callback."""

    def one(x: float, _ctx: object) -> float:
        return _guarded(state, lambda: function(x))

    def many(x: Sequence[float], n: int, _ctx: object) -> float:
        return _guarded(state, lambda: function(tuple(x[:n])))

    def vector(
        x: Sequence[float], n: int, out: MutableSequence[float], size: int, _ctx: object
    ) -> None:
        values = [math.nan] * size
        _guarded(state, lambda: function(tuple(x[:n]), values))
        for i, value in enumerate(values if not state else [math.nan] * size):
            out[i] = value

    def gradient(x: Sequence[float], n: int, g: MutableSequence[float], _ctx: object) -> float:
        values = [math.nan] * n
        result = [math.nan]

        def call() -> float | None:
            value = function(tuple(x[:n]), values)
            result[0] = 0.0 if value is None else value
            return value

        value = _guarded(state, call)
        for i, v in enumerate(values if not state else [math.nan] * n):
            g[i] = v
        return value

    factory: Any = _native.argtype(kind, single=single)
    return factory({"f1": one, "fn": many, "fg": gradient, "fv": vector}[kind])


def build_options(options: object, *, single: bool) -> c.Structure:
    """Make the C options struct; None gives the C defaults."""
    struct = _native.STRUCTS[single]["options"]()
    if options is None:
        detail = _native.Detail()
        check(
            _native.bind("options_default", single=single)(c.byref(struct), c.byref(detail)), detail
        )
        return struct
    for field in dataclasses.fields(Options):
        setattr(struct, field.name, getattr(options, field.name))
    return struct


def _invoke(name: str, values: dict[str, Any], *, single: bool) -> object:
    """Call C function `name` with the marshalled values and convert the result."""
    _, layout, result = _TABLE[name]
    t = c.c_float if single else c.c_double
    kinds = _native.PROTOTYPES[name].split()
    state: list[BaseException] = []
    keep: dict[str, Any] = {}
    outputs: dict[str, Any] = {
        "res": _native.STRUCTS[single].get(result, c.c_int32)(),
        "val": t(),
        "evals": c.c_uint32(),
    }
    arguments: list[object] = []
    for part, kind in zip(layout.split(), kinds, strict=True):
        if part.startswith("cb"):
            key = part[3:] or "f"
            keep[key] = _callback(kind, values[key], state, single=single)
            arguments.append(keep[key])
        elif part == "ctx":
            arguments.append(None)
        elif part == "$options":
            arguments.append(c.byref(build_options(values["options"], single=single)))
        elif part[0] == "$":
            arguments.append(values[part[1:]])
        elif part[0] in {"@", "#"}:
            key = part[1:]
            if part[0] == "@":
                keep[key] = (t * len(values[key]))(*values[key])
            arguments.append(keep[key] if part[0] == "@" else len(values[key]))
        else:
            arguments.append(c.byref(outputs[part]))
    detail = _native.Detail()
    code = _native.bind(name, single=single)(*arguments, c.byref(detail))
    _copy_back(name, values, keep)
    if state:
        raise state[0]
    check(code, detail)
    return _result(result, outputs)


def invoke(name: str, values: dict[str, Any]) -> object:
    """Call the f64 C function `name` (a number form such as `golden_ratio`) with `values`."""
    return _invoke(name, values, single=False)


def add_form(name: str, key: str, prototype: str) -> None:
    """Give the number form `key` of function `name` the same table row and its own C kinds."""
    _TABLE[key] = _TABLE[name]
    _native.PROTOTYPES[key] = prototype


def _copy_back(name: str, values: dict, keep: dict) -> None:
    """Preserve native mutations, including partial results on errors."""
    for written in _WRITTEN | {"l"} if name == "cholesky_rank1_update" else _WRITTEN:
        if isinstance(values.get(written), list):
            values[written][:] = list(keep[written])


def _result(result: str, outputs: dict[str, Any]) -> object:
    """Convert C outputs to immutable Python records or scalars."""
    if result in _RESULTS:
        struct = outputs["res"]
        fields = {f.name: getattr(struct, f.name) for f in dataclasses.fields(_RESULTS[result])}
        if "stop" in fields:
            fields["stop"] = Stop(fields["stop"])
        return _RESULTS[result](**fields)
    return {
        "count": lambda: outputs["evals"].value,
        "derivative": lambda: Derivative(outputs["val"].value, outputs["evals"].value),
        "value": lambda: outputs["val"].value,
        "none": lambda: None,
    }[result]()


_WORK_LEN = {
    "nelder_mead_work_len": "n",
    "powell_work_len": "n",
    "bfgs_work_len": "n",
    "bfgs_fd_work_len": "n",
    "lbfgs_work_len": "n history",
    "lm_work_len": "m n",
    "lm_robust_work_len": "m n",
}


def _make(name: str, *, single: bool) -> Callable[..., object]:
    """Make one public function: its name, signature and documentation come from the table."""
    names = (_WORK_LEN[name] if name in _WORK_LEN else _TABLE[name][0]).split()
    native = (
        c.CFUNCTYPE(c.c_size_t, *([c.c_size_t] * len(names)))(
            ("rm_optimsmall_" + name, _native.LIB)
        )
        if name in _WORK_LEN
        else None
    )
    signature = inspect.Signature(
        [
            inspect.Parameter(
                p,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                default=None if p == "options" == names[-1] else inspect.Parameter.empty,
            )
            for p in names
        ],
    )

    def function(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        if native is not None:
            return native(*bound.arguments.values())
        return _invoke(name, bound.arguments.copy(), single=single)

    function.__name__ = function.__qualname__ = name + ("_f32" if single else "")
    function.__doc__ = f"Call `rm_optimsmall_{function.__name__}` (arguments: {', '.join(names)})."
    # inspect.signature() reads __signature__ from the instance dict.
    function.__dict__["__signature__"] = signature
    return function


PUBLIC = {}
for _name in _TABLE.keys() | _WORK_LEN.keys():
    for _single in (False, True):
        _function = _make(_name, single=_single)
        PUBLIC[_function.__name__] = _function
