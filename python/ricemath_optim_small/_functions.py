"""The public functions, made from one table through one factory."""

from __future__ import annotations

import ctypes as C
import dataclasses
import enum
import inspect
import math
from typing import TYPE_CHECKING

from . import _native
from ._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence


class Stop(enum.IntEnum):
    """Stop codes of `RM_OPTIMSMALL_STOP_*`."""

    TOLERANCE = 0
    GRADIENT = 1
    SMALL_STEP = 2
    NO_PROGRESS = 3
    UNKNOWN = 4


@dataclasses.dataclass(frozen=True)
class Options:
    """Tolerances and limits."""

    xtol_abs: float
    xtol_rel: float
    ftol_abs: float
    ftol_rel: float
    gtol: float
    max_iter: int
    max_evals: int


@dataclasses.dataclass(frozen=True)
class Scalar:
    """Result of a one-dimensional minimizer."""

    x: float
    value: float
    lo: float
    hi: float
    iterations: int
    evaluations: int
    stop: Stop


@dataclasses.dataclass(frozen=True)
class Bracket:
    """A downhill bracket."""

    a: float
    b: float
    c: float
    fa: float
    fb: float
    fc: float
    evaluations: int


@dataclasses.dataclass(frozen=True)
class Derivative:
    """A derivative and the evaluations it took."""

    value: float
    evaluations: int


_RESULTS = {"scalar": Scalar, "bracket": Bracket}
# Arrays that the C call writes: they are copied back into a list that the caller passes.
_WRITTEN = {"g", "hess", "jac", "work", "out", "a", "b", "v"}

# name: (parameter names in C order, C arguments, result). In the C arguments: cb callback,
# ctx, $p value, @p array, #p its length, res result struct, val float output, evals count.
_TABLE = {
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
}


def _guarded(state: list[Exception], call: Callable[[], float | None]) -> float:
    """Run a Python callback; keep its exception and answer NaN."""
    if not state:
        try:
            return call() or 0.0
        except Exception as error:
            state.append(error)
    return math.nan


def _callback(kind: str, single: bool, function: Callable[..., float | None], state: list) -> object:
    """Wrap a Python callable in the ctypes function type of the C callback."""

    def one(x: float, _ctx: object) -> float:
        return _guarded(state, lambda: function(x))

    def many(x: object, n: int, _ctx: object) -> float:
        return _guarded(state, lambda: function(tuple(x[:n])))

    def vector(x: object, n: int, out: object, size: int, _ctx: object) -> None:
        values = [math.nan] * size
        _guarded(state, lambda: function(tuple(x[:n]), values))
        out[:size] = values if not state else [math.nan] * size

    return _native.argtype(kind, single)({"f1": one, "fn": many, "fv": vector}[kind])


def _options(options: Options | None, single: bool) -> object:
    """Make the C options struct; None gives the C defaults."""
    struct = _native.STRUCTS[single]["options"]()
    if options is None:
        detail = _native.Detail()
        check(_native.bind("options_default", single)(C.byref(struct), C.byref(detail)), detail)
        return struct
    for field in dataclasses.fields(Options):
        setattr(struct, field.name, getattr(options, field.name))
    return struct


def _invoke(name: str, single: bool, values: dict[str, object]) -> object:  # noqa: C901
    """Call C function `name` with the marshalled values and convert the result."""
    _, layout, result = _TABLE[name]
    t = C.c_float if single else C.c_double
    kinds = _native.PROTOTYPES[name].split()
    state: list[Exception] = []
    keep: dict[str, object] = {}
    outputs: dict[str, object] = {
        "res": _native.STRUCTS[single].get(result, C.c_int32)(),
        "val": t(),
        "evals": C.c_uint32(),
    }
    arguments: list[object] = []
    for token, kind in zip(layout.split(), kinds, strict=True):
        if token == "cb":
            keep["f"] = _callback(kind, single, values["f"], state)
            arguments.append(keep["f"])
        elif token == "ctx":
            arguments.append(None)
        elif token == "$options":
            arguments.append(C.byref(_options(values["options"], single)))
        elif token[0] == "$":
            arguments.append(values[token[1:]])
        elif token[0] == "@":
            keep[token[1:]] = (t * len(values[token[1:]]))(*values[token[1:]])
            arguments.append(keep[token[1:]])
        elif token[0] == "#":
            arguments.append(len(values[token[1:]]))
        else:
            arguments.append(C.byref(outputs[token]))
    detail = _native.Detail()
    code = _native.bind(name, single)(*arguments, C.byref(detail))
    for written in _WRITTEN | {"l"} if name == "cholesky_rank1_update" else _WRITTEN:
        if isinstance(values.get(written), list):
            values[written][:] = list(keep[written])
    if state:
        raise state[0]
    check(code, detail)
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


def _make(name: str, single: bool) -> Callable[..., object]:
    """Make one public function: its name, signature and documentation come from the table."""
    names = _TABLE[name][0].split()
    signature = inspect.Signature(
        [
            inspect.Parameter(
                p,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                default=None if p == "options" else inspect.Parameter.empty,
            )
            for p in names
        ],
    )

    def function(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        return _invoke(name, single, dict(bound.arguments))

    function.__name__ = function.__qualname__ = name + ("_f32" if single else "")
    function.__doc__ = f"Call `rm_optimsmall_{function.__name__}` (arguments: {', '.join(names)})."
    function.__signature__ = signature  # type: ignore[attr-defined]
    return function


def options_default() -> Options:
    """Return the default `Options` of the C library (f64)."""
    return _from_options(_options(None, single=False))


def options_default_f32() -> Options:
    """Return the default `Options` of the C library (f32)."""
    return _from_options(_options(None, single=True))


def _from_options(struct: object) -> Options:
    """Copy a C options struct."""
    return Options(**{f.name: getattr(struct, f.name) for f in dataclasses.fields(Options)})


_PUBLIC = {}
for _name in _TABLE:
    for _single in (False, True):
        _function = _make(_name, single=_single)
        _PUBLIC[_function.__name__] = _function
globals().update(_PUBLIC)
NAMES = [*_PUBLIC, "options_default", "options_default_f32"]
