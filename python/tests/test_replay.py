"""Replay native fixture rows through Python, preserving wire bits and error fields."""

from __future__ import annotations

import ctypes
import dataclasses
import functools
import json
import math
import os
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import TYPE_CHECKING, Self

import pyrmathoptimsmall as optim
import pytest

if TYPE_CHECKING:
    from collections.abc import Callable

FUNCTIONS = {
    0: (optim.golden, (0, 8, 9)),
    1: (optim.brent_min, (0, 8, 9)),
    2: (optim.bracket_min, (0, 8, 9)),
    3: (optim.cholesky_factor, (0,)),
    4: (optim.cholesky_solve, (0, 1)),
    5: (optim.covariance, (0, 1)),
    6: (optim.gradient_fd, (0,)),
    7: (optim.jacobian_fd, (0, 1)),
    8: (optim.nelder_mead, (0, 6, 7)),
    9: (optim.powell, (0, 6, 7)),
    10: (optim.levenberg_marquardt, (0, 1, 2, 8, 9)),
    11: (optim.levenberg_marquardt_fd, (0, 1, 7, 8)),
    18: (optim.cholesky_logdet, (0,)),
    19: (optim.cholesky_inverse, (0,)),
    20: (optim.cholesky_rank1_update, (0, 1)),
    21: (optim.covariance_unscaled, (0, 1)),
    22: (optim.standard_errors, (0,)),
    23: (optim.correlation, (0,)),
}
ENV = "RICEMATH_OPTIM_SMALL_RESULTS"


def decode_bits(words: str) -> list[float]:
    """Decode the reference's f64 wire words, including promoted f32 values."""
    return (
        [] if words == "-" else [struct.unpack(">d", bytes.fromhex(w))[0] for w in words.split(",")]
    )


@dataclasses.dataclass(frozen=True)
class Row:
    """One independently replayable reference call."""

    precision: str
    function: int
    problem: str
    arguments: str
    results: str
    status: int
    field: str


def load_rows() -> tuple[list[Row], int]:
    """Read the required reference and reject missing or malformed trailers."""
    path = os.environ.get(ENV)
    assert path, f"{ENV} must name the Rust fixture results"
    rows, end = [], None
    for line in Path(path).read_text().splitlines():
        fields = line.split()
        assert fields, "empty reference line"
        assert end is None, f"unexpected line after END: {line}"
        if fields[0] == "END":
            assert len(fields) == 2, line
            end = int(fields[1])
        else:
            assert len(fields) == 8, line
            assert fields[0] == "R", line
            _, ty, function, problem, args, results, status, field = fields
            assert ty in {"f32", "f64"}, line
            rows.append(Row(ty, int(function), problem, args, results, int(status), field))
    assert end is not None, "missing END count"
    assert rows, "reference contains no R lines"
    return rows, end


def rounded(operation: Callable[[float, float], float]) -> Callable[[float, float], Single]:
    """Wrap one binary operation with f32 input and result rounding."""

    def apply(left: float, right: float) -> Single:
        return Single(operation(left, right))

    return apply


class Single(float):
    """Round each operation in a callback to the reference's f32 arithmetic."""

    def __new__(cls, value: float) -> Self:
        """Convert a value to single precision, saturating overflow."""
        try:
            return super().__new__(cls, struct.unpack("f", struct.pack("f", value))[0])
        except OverflowError:
            return super().__new__(cls, math.copysign(math.inf, value))

    __add__ = rounded(float.__add__)
    __sub__ = rounded(float.__sub__)
    __mul__ = rounded(float.__mul__)
    __truediv__ = rounded(float.__truediv__)

    def __neg__(self) -> Single:
        """Preserve precision under negation."""
        return Single(-float(self))


_MATH_DIRECTORY = tempfile.TemporaryDirectory(prefix="optim-replay-")


def build_commands(platform: str = sys.platform) -> tuple[list[str], list[str], list[str], str]:
    """Return the cargo, sysroot and rustc command lists and the library output name.

    Windows cannot start /usr/bin/env or nice, and it loads a DLL rather than a bare file name.
    """
    if platform == "win32":
        prefix: list[str] = []
        library_name = "callbacks.dll"
    else:
        prefix = ["/usr/bin/env", "nice", "-n10"]
        library_name = "callbacks"
    cargo = [
        *prefix,
        "cargo",
        "build",
        "--offline",
        "--locked",
        "-j2",
        "--release",
        "--package=libm",
        "--message-format=json",
    ]
    if platform == "win32":
        sysroot = ["rustc", "--print", "sysroot"]
    else:
        sysroot = ["/usr/bin/env", "rustc", "--print", "sysroot"]
    rustc = [
        *prefix,
        "rustc",
        "--crate-type=cdylib",
        "--extern=libm=libm.rlib",
        f"-o{library_name}",
        "-",
    ]
    return cargo, sysroot, rustc, library_name


def test_build_commands_per_platform() -> None:
    """Given a platform name, when the command lists are built, then Windows has no env or nice."""
    cargo, sysroot, rustc, name = build_commands("win32")
    for command in (cargo, sysroot, rustc):
        assert not any(element.startswith("/") for element in command), command
        assert "nice" not in command, command
    assert name == "callbacks.dll"
    assert rustc[0] == "rustc"
    assert cargo[0] == "cargo"
    assert sysroot[0] == "rustc"

    base = build_commands("linux")
    assert base[0] == [
        "/usr/bin/env",
        "nice",
        "-n10",
        "cargo",
        "build",
        "--offline",
        "--locked",
        "-j2",
        "--release",
        "--package=libm",
        "--message-format=json",
    ]
    assert base[1] == ["/usr/bin/env", "rustc", "--print", "sysroot"]
    assert base[2] == [
        "/usr/bin/env",
        "nice",
        "-n10",
        "rustc",
        "--crate-type=cdylib",
        "--extern=libm=libm.rlib",
        "-ocallbacks",
        "-",
    ]
    assert base[3] == "callbacks"


@functools.cache
def native_math() -> ctypes.CDLL:
    """Build callback math against the same existing libm dependency as the reference."""
    root = Path(__file__).resolve().parents[2]
    library_name = build_commands()[3]
    if sys.platform == "win32":
        built = subprocess.run(
            [
                shutil.which("cargo") or "cargo",
                "build",
                "--offline",
                "--locked",
                "-j2",
                "--release",
                "--package=libm",
                "--message-format=json",
            ],
            capture_output=True,
            text=True,
            check=True,
            cwd=root,
        )
    else:
        built = subprocess.run(
            [
                "/usr/bin/env",
                "nice",
                "-n10",
                "cargo",
                "build",
                "--offline",
                "--locked",
                "-j2",
                "--release",
                "--package=libm",
                "--message-format=json",
            ],
            capture_output=True,
            text=True,
            check=True,
            cwd=root,
        )
    libraries = [
        path
        for line in built.stdout.splitlines()
        for path in json.loads(line).get("filenames", [])
        if path.endswith(".rlib")
    ]
    assert len(libraries) == 1, built.stdout
    source = "extern crate libm;\n" + "\n".join(
        f'#[no_mangle] pub extern "C" fn {name}{suffix}(x: {kind}) -> {kind} '
        f"{{ libm::{name}{suffix}(x) }}"
        for name in ("exp",)
        for suffix, kind in (("", "f64"), ("f", "f32"))
    )
    directory = Path(_MATH_DIRECTORY.name)
    shutil.copyfile(libraries[0], directory / "libm.rlib")
    library = directory / library_name
    # The temporary directory must use the repository's selected Rust toolchain.
    if sys.platform == "win32":
        sysroot = subprocess.run(
            [shutil.which("rustc") or "rustc", "--print", "sysroot"],
            capture_output=True,
            text=True,
            check=True,
            cwd=root,
        ).stdout.strip()
        subprocess.run(
            [
                shutil.which("rustc") or "rustc",
                "--crate-type=cdylib",
                "--extern=libm=libm.rlib",
                "-ocallbacks.dll",
                "-",
            ],
            input=source,
            text=True,
            capture_output=True,
            check=True,
            cwd=directory,
            env=os.environ | {"RUSTUP_TOOLCHAIN": Path(sysroot).name},
        )
    else:
        sysroot = subprocess.run(
            ["/usr/bin/env", "rustc", "--print", "sysroot"],
            capture_output=True,
            text=True,
            check=True,
            cwd=root,
        ).stdout.strip()
        subprocess.run(
            [
                "/usr/bin/env",
                "nice",
                "-n10",
                "rustc",
                "--crate-type=cdylib",
                "--extern=libm=libm.rlib",
                "-ocallbacks",
                "-",
            ],
            input=source,
            text=True,
            capture_output=True,
            check=True,
            cwd=directory,
            env=os.environ | {"RUSTUP_TOOLCHAIN": Path(sysroot).name},
        )
    result = ctypes.CDLL(str(library))
    for name in ("exp",):
        for suffix, kind in (("", ctypes.c_double), ("f", ctypes.c_float)):
            function = getattr(result, name + suffix)
            function.argtypes, function.restype = [kind], kind
    return result


def scalar(value: float, *, problem: str, single: bool) -> float:
    """Evaluate a scalar reference problem in the requested precision."""
    c = Single if single else float
    x = c(value)
    shift = {"parabola": 2, "offset": 0.3, "far": 1000.25}.get(problem, 0)
    if problem in {"parabola", "offset", "far"}:
        d = x - c(shift)
        return c(1000 if problem == "offset" else 0) + d * d
    if problem == "cosine":
        return c(math.cos(x))
    if problem == "exp_lin":
        return c(getattr(native_math(), "expf" if single else "exp")(x)) - c(2) * x
    if problem == "recip":
        return x + c(1) / x
    return x if problem == "edge" else math.nan


def objective(values: tuple[float, ...], *, problem: str, single: bool) -> float:
    """Evaluate a vector objective with reference operation order."""
    c = Single if single else float
    x = [c(v) for v in values] + [c(math.nan)] * 3
    a, b, d = x[:3]
    if problem == "sphere3":
        answer = (a - c(1)) * (a - c(1)) + (b + c(2)) * (b + c(2)) + (d - c(0.5)) * (d - c(0.5))
    elif problem == "rosenbrock":
        u, v = b - a * a, c(1) - a
        answer = c(100) * (u * u) + v * v
    elif problem == "beale":
        u = c(1.5) - a + a * b
        v = c(2.25) - a + a * (b * b)
        w = c(2.625) - a + a * (b * b * b)
        answer = u * u + v * v + w * w
    elif problem == "booth":
        u, v = a + c(2) * b - c(7), c(2) * a + b - c(5)
        answer = u * u + v * v
    elif problem == "ellipse4":
        total = c(0)
        for xi, weight, center in zip(values, (1, 10, 100, 1000), (1, -1, 2, 0.5), strict=True):
            delta = c(xi) - c(center)
            total = total + c(weight) * (delta * delta)
        answer = total
    elif problem == "far2":
        answer = (a - c(100.5)) * (a - c(100.5)) + c(2) * ((b + c(50.25)) * (b + c(50.25)))
    elif problem == "offset2":
        answer = c(100) + ((a - c(0.5)) * (a - c(0.5)) + (b - c(0.25)) * (b - c(0.25)))
    else:
        answer = math.nan
    return answer


def residual(values: tuple[float, ...], out: list[float], *, problem: str, single: bool) -> None:
    """Fill reference residuals in the requested precision."""
    c = Single if single else float
    x = [c(v) for v in values] + [c(math.nan)] * 3
    a, b, d = x[:3]
    for k in range(len(out)):
        t = c(k)
        if problem == "rosen_ls":
            out[k] = c(10) * (b - a * a) if k == 0 else c(1) - a
        elif problem == "exp_fit":
            out[k] = a * c(getattr(native_math(), "expf" if single else "exp")(b * t)) - c(
                (2.05, 1.18, 0.75, 0.43, 0.29, 0.15, 0.10, 0.06)[k]
            )
        elif problem == "quad_fit":
            out[k] = a + t * (b + t * d) - c((1.1, 1.9, 3.2, 4.8, 7.1, 9.9)[k])
        elif problem == "circle":
            px, py = ((4, 2.1), (3.1, 4.2), (1, 5), (-1.9, 2.9), (-2.1, 0.8), (1.2, -1))[k]
            dx, dy = c(px) - a, c(py) - b
            out[k] = c(math.sqrt(dx * dx + dy * dy)) - d
        else:
            out[k] = math.nan


def jacobian(values: tuple[float, ...], out: list[float], *, problem: str, single: bool) -> None:
    """Fill the reference Jacobian in the requested precision."""
    c = Single if single else float
    a, b = [c(v) for v in values[:2]]
    n = len(values)
    for k in range(len(out) // n):
        t = c(k)
        if problem == "rosen_ls":
            row = [-c(20) * a, c(10)] if k == 0 else [-c(1), c(0)]
        elif problem == "exp_fit":
            e = c(getattr(native_math(), "expf" if single else "exp")(b * t))
            row = [e, a * t * e]
        elif problem == "quad_fit":
            row = [c(1), t, t * t]
        else:
            px, py = ((4, 2.1), (3.1, 4.2), (1, 5), (-1.9, 2.9), (-2.1, 0.8), (1.2, -1))[k]
            dx, dy = c(px) - a, c(py) - b
            norm = c(math.sqrt(dx * dx + dy * dy))
            row = [-dx / norm, -dy / norm, -c(1)]
        out[k * n : (k + 1) * n] = row


def compare_call(row: Row) -> None:
    """Replay one wire row; raise assertions suitable for reuse in thread tests."""
    function, integers = FUNCTIONS[row.function]
    a: list = [int(v) if i in integers else v for i, v in enumerate(decode_bits(row.arguments))]
    function = getattr(optim, function.__name__ + ("_f32" if row.precision == "f32" else ""))
    single = row.precision == "f32"
    out = []
    if row.function in {0, 1, 2}:
        args = [
            functools.partial(scalar, problem=row.problem, single=single),
            a[1],
            a[2],
            optim.Options(*a[3:]),
        ]
    elif row.function == 6:
        x = a[1:]
        out = [0.0] * len(x)
        args = [functools.partial(objective, problem=row.problem, single=single), x, out]
    elif row.function == 7:
        n = a[1]
        x, r0 = a[2 : 2 + n], a[2 + n :]
        out = [0.0] * (n * len(r0))
        args = [
            functools.partial(residual, problem=row.problem, single=single),
            x,
            r0,
            out,
            [0.0] * len(r0),
        ]
    elif row.function in {8, 9, 10, 11}:
        offset = {8: 1, 9: 1, 10: 3, 11: 2}[row.function]
        options = optim.Options(*a[offset : offset + 7])
        out = a[offset + 7 :]
        if row.function in {8, 9}:
            work_len = optim.nelder_mead_work_len if row.function == 8 else optim.powell_work_len
            args = [
                functools.partial(objective, problem=row.problem, single=single),
                out,
                options,
                [0.0] * work_len(len(out)),
            ]
        else:
            m = a[offset - 1]
            args = [
                functools.partial(residual, problem=row.problem, single=single),
                out,
                m,
                options,
                [0.0] * optim.lm_work_len(m, len(out)),
            ]
            if row.function == 10:
                args.insert(1, functools.partial(jacobian, problem=row.problem, single=single))
    else:
        n = a[0]
        out = [0.0] * (n if row.function == 22 else n * n)
        layouts = {
            3: lambda: [a[1:], n],
            4: lambda: [a[2 : 2 + a[1]], n, a[2 + a[1] :]],
            5: lambda: [a[3:], n, a[1], a[2], [0.0] * a[1] ** 2, [0.0] * (a[1] ** 2 + a[1])],
            18: lambda: [a[1:], n],
            19: lambda: [a[1:], n, out],
            20: lambda: [a[2 : 2 + a[1]], n, a[2 + a[1] :]],
            21: lambda: [a[2:], n, a[1], [0.0] * a[1] ** 2, [0.0] * (a[1] ** 2 + a[1])],
            22: lambda: [a[1:], n, out],
            23: lambda: [a[1:], n, out],
        }
        args = layouts[row.function]()
        out = {3: args[0], 4: args[-1], 5: args[-2], 18: [], 20: args[0], 21: args[-2]}.get(
            row.function, out
        )
    if row.status:
        with pytest.raises(optim.OptimSmallError) as caught:
            function(*args)
        assert (caught.value.status, caught.value.name or "-") == (row.status, row.field)
    else:
        result = function(*args)
        assert (row.status, row.field) == (0, "-")
        if isinstance(result, (optim.Scalar, optim.Bracket, optim.Minimum)):
            values = list(dataclasses.astuple(result)) + (
                out if row.function in {8, 9, 10, 11} else []
            )
        else:
            values = out if result is None else [result, *out]
            values += args[-1] if row.function == 20 else []
        assert (",".join(struct.pack(">d", v).hex() for v in values) or "-") == row.results


def test_fixture_rows_replay() -> None:
    """Given Rust rows, when replayed, then status, field and every result bit agree."""
    rows, _ = load_rows()
    differences = []
    for index, row in enumerate(rows):
        try:
            compare_call(row)
        except (AssertionError, optim.OptimSmallError, pytest.fail.Exception) as error:
            differences.append(
                f"row {index + 1} {row.precision} {row.function} {row.problem}: {error}"
            )
    assert not differences, "\n".join(differences[:10]) + f"\n{len(differences)} differences"


def test_replay_runs_through_pyo3_when_required() -> None:
    """Given REQUIRE_PYO3=1, when the functions are mapped, then each f64 and f32 one is pyo3."""
    if os.environ.get("RICEMATH_OPTIM_SMALL_REQUIRE_PYO3") != "1":
        pytest.skip("the pyo3 module is not required in this run")
    native = vars(optim)["_native_pyo3"]
    assert native is not None, "pyrmathoptimsmall._native_pyo3 did not import"
    used = [
        name
        for function, _ in FUNCTIONS.values()
        for name in (function.__name__, function.__name__ + "_f32")
        if hasattr(native, name)
    ]
    assert used, "no replayed function comes from the pyo3 module"
    for name in used:
        assert getattr(optim, name) is getattr(native, name), name


def test_every_function_covered(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given a reference, when counted, then every wire function is mapped and END agrees."""
    rows, end = load_rows()
    assert len(rows) == end
    assert {row.function for row in rows} <= FUNCTIONS.keys()

    monkeypatch.delenv(ENV, raising=False)
    with pytest.raises(AssertionError, match=ENV):
        load_rows()


DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
LOSSES = {"linear": 0, "soft_l1": 1, "huber": 2, "cauchy": 3, "arctan": 4}
ROBUST_START = {"exp_fit": [1.0, -0.1], "quad_fit": [1.0, 0.5, 0.25]}
ROBUST_ROWS = {"exp_fit": 8, "quad_fit": 6}


def data_rows(name: str, *, single: bool) -> list[dict[str, str]]:
    """Read the generated oracle rows of one extension (comment lines dropped)."""
    path = DATA / f"{name}{'_f32' if single else ''}.tsv"
    lines = [v for v in path.read_text().splitlines() if not v.startswith("#")]
    head = lines[0].split("\t")
    return [dict(zip(head, v.split("\t"), strict=True)) for v in lines[1:]]


def numbers(text: str) -> list[float]:
    """Parse a comma list, with '-' as the empty list."""
    return [] if text in {"", "-"} else [float(v) for v in text.split(",")]


def replay_options(row: dict[str, str], *, single: bool) -> optim.Options:
    """Options of a row: the type defaults, then the row's tolerances."""
    base = optim.options_default_f32() if single else optim.options_default()
    if row.get("xtol", "-") == "-":
        return base
    tol = float(row["xtol"])
    changes = {"xtol_abs": tol, "xtol_rel": tol}
    if row.get("ftol", "-") not in {"-", "0"}:
        changes |= {"ftol_abs": float(row["ftol"]), "ftol_rel": float(row["ftol"])}
    return dataclasses.replace(base, **changes)


def check_value(label: str, actual: float, row: dict[str, str]) -> None:
    """Oracle bound |y - o| <= k * scale and the independent route-X bound."""
    bound = float(row["scale"]) * float(row["k"])
    oracle = float(row["o"])
    assert abs(actual - oracle) <= bound, f"{label}: {actual} vs {oracle} bound {bound}"
    cross = float(row["x"])
    assert abs(actual - cross) <= bound + abs(cross - oracle), f"{label}: route X"


def line_model(name: str, x: list[float], t: float) -> tuple[float, list[float]]:
    """Value and gradient of the weighted-fit models."""
    if name == "line":
        return x[0] + x[1] * t, [1.0, t]
    if name == "decay":
        e = math.exp(x[1] * t)
        return x[0] * e, [e, x[0] * t * e]
    d = t - x[1]
    e = math.exp(-d * d)
    return x[0] * e, [e, 2.0 * x[0] * d * e]


def weighted_residual(name: str, values: tuple[float, ...], out: list[float]) -> None:
    """Residuals of a model against the generated data with fixed noise."""
    truth = {"line": [1.0, 2.0], "decay": [2.0, -0.5]}.get(name, [2.0, 1.0])
    for i in range(len(out)):
        t = i * 0.5
        noise = ((i % 3) - 1) / 16.0
        out[i] = line_model(name, list(values), t)[0] - (line_model(name, truth, t)[0] + noise)


def weighted_jacobian(name: str, values: tuple[float, ...], out: list[float]) -> None:
    """Jacobian of the weighted-fit residuals, row by row."""
    for i in range(len(out) // 2):
        out[2 * i : 2 * i + 2] = line_model(name, list(values), i * 0.5)[1]


@pytest.mark.parametrize("single", [False, True], ids=["f64", "f32"])
@pytest.mark.parametrize("name", ["nelder_mead_bounded", "powell_bounded"])
def test_bounded_extensions_replay_oracle(name: str, *, single: bool) -> None:
    """Given bounded rows, when replayed, then fits meet bounds and errors name fields."""
    suffix = "_f32" if single else ""
    function = getattr(optim, name + suffix)
    fits = errors = 0
    for row in data_rows(
        name.replace("nelder_mead", "nm").replace("_bounded", "") + "_bounded", single=single
    ):
        x = numbers(row["x0"])
        lower, upper = numbers(row["lower"]), numbers(row["upper"])
        work_len = (
            optim.nelder_mead_work_len if name.startswith("nelder") else optim.powell_work_len
        )(len(x))
        call = [
            functools.partial(objective, problem=row["problem"], single=single),
            x,
            lower,
            upper,
            replay_options(row, single=single),
            [0.0] * work_len,
        ]
        if row["error"] != "-":
            with pytest.raises(optim.OptimSmallError) as caught:
                function(*call)
            assert f"InvalidInput:{caught.value.name}" == row["error"], row
            errors += 1
            continue
        fit = function(*call)
        evals = int(row["evals"])
        assert fit.evaluations <= max(2 * evals, evals + 30), row
        assert all(lo <= v <= hi for v, lo, hi in zip(x, lower, upper, strict=True))
        if row["variant"] == "evaluations":
            continue
        actual = x[int(row["index"])] if row["variant"] == "x" else fit.value
        check_value(f"{name} {row['problem']} {row['variant']}", actual, row)
        fits += 1
    assert fits > 0
    assert errors > 0


@pytest.mark.parametrize("single", [False, True], ids=["f64", "f32"])
def test_weighted_extension_replays_oracle(*, single: bool) -> None:
    """Given weighted rows, when replayed, then fits meet bounds and bad weights fail."""
    function = (
        optim.levenberg_marquardt_weighted_f32 if single else optim.levenberg_marquardt_weighted
    )
    fits = errors = 0
    for row in data_rows("lm_weighted", single=single):
        x = numbers(row["x0"])
        weights = numbers(row["weights"])
        work = [0.0] * optim.lm_work_len(6, len(x))
        name = row["problem"]
        call = [
            functools.partial(weighted_residual, name),
            functools.partial(weighted_jacobian, name),
            weights,
            x,
            6,
            replay_options(row, single=single),
            work,
        ]
        if row["error"] != "-":
            with pytest.raises(optim.OptimSmallError) as caught:
                function(*call)
            assert caught.value.name == "weights"
            errors += 1
            continue
        fit = function(*call)
        evals = int(row["evals"])
        assert fit.evaluations <= max(2 * evals, evals + 30), row
        if row["variant"] == "evaluations":
            continue
        index = int(row["index"])
        check_value(f"weighted {name} {index}", x[index] if index < 2 else fit.value, row)
        fits += 1
    assert fits > 0
    assert errors > 0


@pytest.mark.parametrize("single", [False, True], ids=["f64", "f32"])
def test_robust_extension_replays_oracle(*, single: bool) -> None:
    """Given robust rows, when replayed, then losses meet bounds and errors name f_scale."""
    function = optim.levenberg_marquardt_robust_f32 if single else optim.levenberg_marquardt_robust
    fits = errors = 0
    for row in data_rows("lm_robust", single=single):
        problem = row["problem"]
        if problem not in ROBUST_START:
            continue
        x = ROBUST_START[problem].copy()
        m = ROBUST_ROWS[problem]
        tol = 1e-4 if single else 1e-9
        base = optim.options_default_f32() if single else optim.options_default()
        options = dataclasses.replace(base, xtol_abs=tol, xtol_rel=tol, ftol_rel=tol)
        outliers = row["outliers"] == "2"

        def res(
            values: tuple[float, ...],
            out: list[float],
            *,
            problem: str = problem,
            outliers: bool = outliers,
        ) -> None:
            residual(values, out, problem=problem, single=single)
            if outliers:
                out[1] -= 2.0
                out[-2] += 2.0

        call = [
            res,
            functools.partial(jacobian, problem=problem, single=single),
            LOSSES[row["loss"]],
            float(row["f_scale"]),
            x,
            m,
            options,
            [0.0] * optim.lm_robust_work_len(m, len(x)),
        ]
        if row["error"] != "-":
            with pytest.raises(optim.OptimSmallError) as caught:
                function(*call)
            assert caught.value.name == "f_scale"
            errors += 1
            continue
        fit = function(*call)
        index = int(row["i"])
        actual = fit.value if index == len(x) else x[index]
        bound = float(row["scale"]) * float(row["k"])
        assert abs(actual - float(row["o"])) <= bound, row
        evals = int(row["evals"])
        assert fit.evaluations <= max(2 * evals, evals + 30), row
        fits += 1
    assert fits > 0
    assert errors > 0
