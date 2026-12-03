"""Print the same calculations and formats as the C example."""

import sys

import ricemath_optim_small as optim


def parabola(x: float) -> float:
    """Evaluate the scalar objective."""
    return (x - 2) * (x - 2) + 1


def rosenbrock(x: tuple[float, ...]) -> float:
    """Evaluate Rosenbrock's objective in C operation order."""
    a = x[1] - x[0] * x[0]
    b = 1 - x[0]
    return 100 * a * a + b * b


def residual(p: tuple[float, ...], out: list[float]) -> None:
    """Fill the four residuals of a straight-line fit."""
    for i, y in enumerate((1, 3, 4, 7)):
        out[i] = p[0] + p[1] * i - y


def main() -> None:
    """Run scalar minimization, a vector minimum, a fit and an error example."""
    scalar = optim.brent_min(parabola, 0, 5)
    sys.stdout.write(
        f"brent_min: {scalar.x:.15g} {scalar.value:.15g} "
        f"{scalar.iterations} {scalar.evaluations} {int(scalar.stop)}\n"
    )
    defaults = optim.options_default()
    options = optim.Options(
        1e-10,
        1e-10,
        defaults.ftol_abs,
        defaults.ftol_rel,
        defaults.gtol,
        defaults.max_iter,
        defaults.max_evals,
    )
    x = [-1.2, 1.0]
    minimum = optim.nelder_mead(rosenbrock, x, options, [0.0] * optim.nelder_mead_work_len(2))
    sys.stdout.write(
        f"nelder_mead: {x[0]:.15g} {x[1]:.15g} {minimum.value:.15g} {minimum.evaluations}\n"
    )
    p = [0.0, 0.0]
    minimum = optim.levenberg_marquardt_fd(
        residual, p, 4, defaults, [0.0] * optim.lm_work_len(4, 2)
    )
    sys.stdout.write(f"levenberg_marquardt_fd: {p[0]:.15g} {p[1]:.15g} {minimum.value:.15g}\n")
    r0 = [0.0] * 4
    residual(tuple(p), r0)
    jac = [0.0] * 8
    optim.jacobian_fd(residual, p, r0, jac, [0.0] * 4)
    cov = [0.0] * 4
    optim.covariance(jac, 4, 2, minimum.value, cov, [0.0] * 6)
    sys.stdout.write("covariance: " + " ".join(f"{v:.15g}" for v in cov) + "\n")
    scalar = optim.brent_min_f32(parabola, 0, 5)
    sys.stdout.write(
        f"brent_min_f32: {scalar.x:.6g} {scalar.value:.6g} "
        f"{scalar.iterations} {scalar.evaluations} {int(scalar.stop)}\n"
    )
    limited = optim.Options(
        defaults.xtol_abs,
        defaults.xtol_rel,
        defaults.ftol_abs,
        defaults.ftol_rel,
        defaults.gtol,
        defaults.max_iter,
        3,
    )
    samples = []

    def observed(x: float) -> float:
        """Keep scalar samples because the exception has no best-result record."""
        value = parabola(x)
        samples.append((value, x))
        return value

    try:
        optim.golden(observed, 0, 5, limited)
    except optim.IterationLimitError as error:
        _, best = min(samples)
        sys.stdout.write(
            f"golden: {error.status} {error.kind} {error.kind_name} "
            f"{best:.15g} {len(samples)} {error.found}\n"
        )


if __name__ == "__main__":
    main()
