# ricemath-optim-small

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-optim-small/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-optim-small/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-optim-small/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-optim-small/blob/main/vb/README.md)

The [bibliography](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/bibliography.md) names the source of each function.

This library finds the best value of something. For example, it finds the lowest point of a curve. It also fits a curve to measured data.
You give it a rule that calculates a number. It tries many inputs and tells you which input gives the lowest number.
Engineers, scientists and programmers use it. They use it when they must tune a design or fit a model to measurements.
Example: you measure how fast a cup of tea cools, at ten times. You want the cooling rate that matches your ten readings best. You give the library a rule that shows how far a guess is from the readings. The library returns the best rate and tells you how sure it is.
The library is small. It does not use extra memory by itself, so it also runs on small devices.

- No allocation: you give the work slices. The library allocates nothing.
- No unsafe code.
- Works with `f32` and `f64`.
- `no_std`: turn off the default `std` feature to use the crate without the standard library.

## Install

Run this command in your project:

```sh
cargo add ricemath-optim-small
```

Or add this line to the `[dependencies]` table of your `Cargo.toml`:

```toml
ricemath-optim-small = "0.1"
```

- [Worked examples](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/examples.md): valve settings, meter calibration, and a two-node solve.

- Versions: 0.1.0 and 0.1.1 (both 2026-12-08) and 0.1.2 (2026-12-14) are on crates.io. Use 0.1.2.
- Rust: version 1.85 or newer (edition 2024).
- Platforms: any target that Rust supports. The crate has no system dependency.
- `no_std`: add `default-features = false` to the dependency.
- Import: `use ricemath_optim_small::{Options, brent_min};`. All functions are at the crate root.

The Languages line above lists the other languages. Python (PyPI `pyrmathoptimsmall`) and JavaScript (npm `@ricemath/optim-small`) have packages.
The C, MATLAB, Octave and Excel interfaces are in the repository. Build them from a checkout. For Go, install `go get ricemath.com/optim-small@v0.1.2`; a checkout also works. For Perl, install `cpanm Math::RiceMath::OptimSmall` and see [docs/perl.md](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md). For Go, see [docs/go.md](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/go.md). For Ada, install with `alr with ricemath_optim_small`; if the registry does not have this version, build it from the source with the steps in [docs/ada.md](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md).

## Quick start

This program finds the lowest point of a curve and prints the result.

```rust
use ricemath_optim_small::{Error, Options, brent_min};

fn main() -> Result<(), Error<f64>> {
    // The objective is (x - 2)^2. Its lowest point is at x = 2.
    let options = Options::<f64>::default();
    let minimum =
        brent_min(|x: f64| (x - 2.0) * (x - 2.0), 0.0, 5.0, &options)?;
    println!("x = {:.6}", minimum.x);
    println!("value = {:.3e}", minimum.value);
    println!("evaluations = {}", minimum.evaluations);
    Ok(())
}
```

Result:

```text
x = 2.000000
value = 0.000e0
evaluations = 6
```

This program gives an error on purpose. The error is a value that you can match. It does not panic.

```rust
use ricemath_optim_small::{Error, Options, brent_min};

fn main() {
    // Both endpoints are the same.
    // The call gives an error and does not panic.
    let options = Options::<f64>::default();
    match brent_min(|x: f64| x * x, 1.0, 1.0, &options) {
        Ok(minimum) => println!("x = {}", minimum.x),
        Err(Error::InvalidInput { name, reason }) => {
            println!("bad input {name}: {reason}");
        }
        Err(error) => println!("error: {error}"),
    }
}
```

Result:

```text
bad input b: must differ from a
```

## Functions

Units are yours. `U_i` means the unit of parameter `x_i`. `V` means the unit of the objective. `R` means the unit of the residuals.
The sizes `n` (parameters) and `m` (residuals), the counts and the work lengths have no unit.
Start at the [how-to guide index](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/guide/index.md). It maps common questions to pages:

- [Minimize a scalar function within bounds](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/guide/minimize-scalar-function.md): golden-section search and Brent's method; downhill bracketing from two starts.
- [Minimize a function without derivatives](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/guide/minimize-without-derivatives.md): Nelder-Mead simplex and Powell direction-set methods.
- [Fit nonlinear least squares](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/guide/fit-nonlinear-least-squares.md): Levenberg-Marquardt with a caller or finite-difference Jacobian.
- [Compute fitted parameter covariance](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/guide/compute-parameter-covariance.md): linearized covariance from the final Jacobian and cost.
- [Compute finite-difference derivatives](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/guide/compute-finite-difference-derivatives.md): central-difference gradient and forward-difference Jacobian.
- [Solve a positive definite linear system](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/guide/solve-positive-definite-system.md): Cholesky factorization and solve.
- [Numbers with an uncertainty](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/guide/numbers-with-an-uncertainty.md): a standard deviation for each reading in `nnls_weighted`.

The table lists every function. Each name links to its section.

| Function | What it does |
|---|---|
| [`golden`](#golden) | Finds the lowest point of a curve with one valley, between two known limits. |
| [`brent_min`](#brent_min) | Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. |
| [`bracket_min`](#bracket_min) | Finds an interval that surely holds a valley, when you only know two start points. |
| [`nelder_mead`](#nelder_mead) | Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. |
| [`nelder_mead_work_len`](#nelder_mead_work_len) | Tells you how many spare numbers `nelder_mead` needs. |
| [`powell`](#powell) | Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. |
| [`powell_work_len`](#powell_work_len) | Tells you how many spare numbers `powell` needs. |
| [`bfgs`](#bfgs) | Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. |
| [`bfgs_work_len`](#bfgs_work_len) | Tells you how many spare numbers `bfgs` needs. |
| [`bfgs_fd`](#bfgs_fd) | Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. |
| [`bfgs_fd_work_len`](#bfgs_fd_work_len) | Tells you how many spare numbers `bfgs_fd` needs. |
| [`lbfgs`](#lbfgs) | Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. |
| [`lbfgs_work_len`](#lbfgs_work_len) | Tells you how many spare numbers `lbfgs` needs. |
| [`odr_fit`](#odr_fit) | Fits a model when both x and y have errors, and you can give the slopes of the model. |
| [`odr_fit_cov`](#odr_fit_cov) | Fits a model when both x and y have errors that are linked, with one covariance matrix for each point. |
| [`odr_fit_fd`](#odr_fit_fd) | Fits a model when both x and y have errors, and you cannot give the slopes of the model. |
| [`odr_fit_implicit`](#odr_fit_implicit) | Fits a curve given by an equation, such as a circle or an ellipse, to measured points with errors. |
| [`odr_fixed`](#odr_fixed) | Fits as `odr_fit`, with some parameters held fixed and with lower and upper bounds. |
| [`odr_work_len`](#odr_work_len) | Tells you how many spare numbers the fits with errors in x and y need. |
| [`levenberg_marquardt`](#levenberg_marquardt) | Fits a model to your measurements, when you can give the slopes of the model. |
| [`levenberg_marquardt_fd`](#levenberg_marquardt_fd) | Fits a model to your measurements, when you cannot give the slopes of the model. |
| [`lm_work_len`](#lm_work_len) | Tells you how many spare numbers the two fitting functions need. |
| [`covariance`](#covariance) | Tells you how uncertain your fitted values are. |
| [`gradient_fd`](#gradient_fd) | Finds the slopes of a rule with several inputs, at one point. |
| [`jacobian_fd`](#jacobian_fd) | Finds the table of slopes of a rule that gives several results, at one point. |
| [`cholesky_factor`](#cholesky_factor) | Splits a symmetric matrix into a triangle that you can reuse. |
| [`cholesky_solve`](#cholesky_solve) | Solves a set of equations that has a symmetric matrix, after you have split the matrix. |

### `golden`

- **In plain words:** Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search.
- **Call:**

```rust
pub fn golden<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Scalar<T>, Error<T>>
```

- **Inputs:**

- `f`: type `FnMut(T) -> T`; unit `x` unit to objective unit; meaning The objective function; limits Must give finite values at the first points.
- `a`: type `T`; unit unit of `x`; meaning First end of the interval; limits Finite. Not equal to `b`.
- `b`: type `T`; unit unit of `x`; meaning Second end of the interval; limits Finite. Not equal to `a`.
- `options`: type `&Options<T>`; unit none; meaning Tolerances and limits of the search; limits Finite, nonnegative tolerances. Positive `max_iter` and `max_evals`.

- **Result:** `Scalar<T>`: the best point, its value and the counts.

Struct `Scalar<T>` (fields are public):

- `x`: the best point, in `x` units.
- `value`: the objective at `x`, in objective units.
- `bracket`: the final interval `(low, high)`, in `x` units.
- `iterations`: number of rounds (count).
- `evaluations`: number of calls of your function (count).
- `stop`: why the search stopped, a `Stop` value.

Enum `Stop` (non-exhaustive):

- `Tolerance`: the change became smaller than a tolerance.
- `Gradient`: the gradient test of `gtol` was met (least squares).
- `SmallStep`: the step became too small to continue.
- `NoProgress`: the value did not improve.

Struct `Options<T>` (fields are public). Start from `Options::<f64>::default()` and change a field:

- `xtol_abs`, `xtol_rel`: absolute (`x` unit) and relative (no unit) tolerance on the position. Default: square root of the epsilon of the type.
- `ftol_abs`, `ftol_rel`: absolute (objective unit) and relative (no unit) tolerance on the value. Default: epsilon of the type.
- `gtol`: tolerance on the gradient `Jᵀr` for least squares. Default: 0.
- `max_iter`: largest number of iterations. Default: 10000.
- `max_evals`: largest number of calls of your function. Default: 100000.

The methods `x_tolerance(scale)` and `f_tolerance(value)` give the tolerance at a point. The method `validate()` checks the fields.

- **Errors:**

- `InvalidInput`: an endpoint is not finite, the endpoints are equal, or the options are not valid. Correct the argument that the `name` field gives.
- `NonFiniteValue`: the objective gave NaN or infinity at the start. Change the start point or fix the objective.
- `IterationLimit`: the search reached `max_iter` or `max_evals` before it met a tolerance. Raise the limit, relax the tolerance or change the start. The error holds the best value found.

- **Example:**

```rust
use ricemath_optim_small::{Error, Options, golden};

let options = Options::<f64>::default();
let found = golden(|x: f64| (x - 2.0) * (x - 2.0), 0.0, 5.0, &options)?;
println!(
    "x = {:.5}, evaluations = {}, stop = {:?}",
    found.x, found.evaluations, found.stop
);
Ok::<(), Error<f64>>(())
```

Result:

```text
x = 2.00000, evaluations = 40, stop = Tolerance
```

- **Method:** Golden-section search (Kiefer, 1953). It assumes one valley (a unimodal objective) in the interval.

### `brent_min`

- **In plain words:** Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth.
- **Call:**

```rust
pub fn brent_min<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Scalar<T>, Error<T>>
```

- **Inputs:**

- `f`: type `FnMut(T) -> T`; unit `x` unit to objective unit; meaning The objective function; limits Must give finite values at the first points.
- `a`: type `T`; unit unit of `x`; meaning First end of the interval; limits Finite. Not equal to `b`.
- `b`: type `T`; unit unit of `x`; meaning Second end of the interval; limits Finite. Not equal to `a`.
- `options`: type `&Options<T>`; unit none; meaning Tolerances and limits of the search; limits Finite, nonnegative tolerances. Positive `max_iter` and `max_evals`.

- **Result:** `Scalar<T>`: the same fields as for `golden`.

- **Errors:**

- `InvalidInput`: an endpoint is not finite, the endpoints are equal, or the options are not valid. Correct the argument that the `name` field gives.
- `NonFiniteValue`: the objective gave NaN or infinity at the start. Change the start point or fix the objective.
- `IterationLimit`: the search reached `max_iter` or `max_evals` before it met a tolerance. Raise the limit, relax the tolerance or change the start. The error holds the best value found.

- **Example:**

```rust
use ricemath_optim_small::{Error, Options, brent_min};

let options = Options::<f64>::default();
let found =
    brent_min(|x: f64| (x - 1.5).powi(2) + 1.0, -4.0, 6.0, &options)?;
println!(
    "x = {:.5}, value = {:.5}, evaluations = {}",
    found.x, found.value, found.evaluations
);
Ok::<(), Error<f64>>(())
```

Result:

```text
x = 1.50000, value = 1.00000, evaluations = 6
```

- **Method:** Brent's method (Brent, 1973): golden-section steps and parabolic steps. It assumes one valley in the interval.

### `bracket_min`

- **In plain words:** Finds an interval that surely holds a valley, when you only know two start points. Use it before `golden` or `brent_min` when you do not know where to search.
- **Call:**

```rust
pub fn bracket_min<T: Float, F: FnMut(T) -> T>(
    f: F,
    a: T,
    b: T,
    options: &Options<T>,
) -> Result<Bracket<T>, Error<T>>
```

- **Inputs:**

- `f`: type `FnMut(T) -> T`; unit `x` unit to objective unit; meaning The objective function; limits Must give finite values at the first points.
- `a`: type `T`; unit unit of `x`; meaning First start point (not a bound); limits Finite. Not equal to `b`.
- `b`: type `T`; unit unit of `x`; meaning Second start point (not a bound); limits Finite. Not equal to `a`.
- `options`: type `&Options<T>`; unit none; meaning Tolerances and limits of the search; limits Finite, nonnegative tolerances. Positive `max_iter` and `max_evals`.

- **Result:** `Bracket<T>`: three points and their values.

Struct `Bracket<T>` (fields are public):

- `a`, `b`, `c`: three points in `x` units, with `b` between `a` and `c`.
- `fa`, `fb`, `fc`: the objective at those points, in objective units. `fb <= fa` and `fb <= fc`.
- `evaluations`: number of calls of your function (count).

- **Errors:**

- `InvalidInput`: a start point is not finite, the start points are equal, or the options are not valid. Correct the argument that the `name` field gives.
- `NonFiniteValue`: the objective gave NaN or infinity at the start. Change the start point or fix the objective.
- `IterationLimit`: the bracket kept growing and reached a limit or an overflow. Choose other start points.

- **Example:**

```rust
use ricemath_optim_small::{Error, Options, bracket_min};

let options = Options::<f64>::default();
let bracket =
    bracket_min(|x: f64| (x - 2.0) * (x - 2.0), 0.0, 1.0, &options)?;
println!(
    "a = {:.3}, b = {:.3}, c = {:.3}",
    bracket.a, bracket.b, bracket.c
);
println!(
    "fa = {:.3}, fb = {:.3}, fc = {:.3}",
    bracket.fa, bracket.fb, bracket.fc
);
Ok::<(), Error<f64>>(())
```

Result:

```text
a = 1.000, b = 2.618, c = 5.236
fa = 1.000, fb = 0.382, fc = 10.472
```

- **Method:** Downhill search with golden-ratio growth of the step.

### `nelder_mead`

- **In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules.
- **Call:**

```rust
pub fn nelder_mead<T: Float, F: FnMut(&[T]) -> T>(
    f: F,
    x: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>>
```

- **Inputs:**

- `f`: type `FnMut(&[T]) -> T`; unit `x` unit to objective unit; meaning The objective function; limits Must give a finite value at the start point.
- `x`: type `&mut [T]`; unit one unit for each parameter; meaning On input: the start point. On output: the best point; limits Not empty. All values finite.
- `options`: type `&Options<T>`; unit none; meaning Tolerances and limits of the search; limits Finite, nonnegative tolerances. Positive `max_iter` and `max_evals`.
- `work`: type `&mut [T]`; unit none; meaning Spare numbers that you own; limits At least `nelder_mead_work_len(x.len())` elements.

- **Result:** `Minimum<T>`: the value, the counts and the stop reason. The best point is in `x`.

Struct `Minimum<T>` (fields are public):

- `value`: for a minimizer, the objective at the best point (objective unit). For least squares, the cost `sum(r²)/2` (residual unit squared).
- `iterations`: number of rounds (count).
- `evaluations`: number of calls of your function (count).
- `jacobians`: number of Jacobian calculations (count).
- `stop`: why the search stopped, a `Stop` value.

The best parameters are in your `x` slice.

- **Errors:**

- `InvalidInput`: `x` is empty or not finite, `work` is too short, or the options are not valid. Correct the argument that the `name` field gives.
- `NonFiniteValue`: the objective gave NaN or infinity at the start. Change the start point or fix the objective.
- `IterationLimit`: the search reached `max_iter` or `max_evals` before it met a tolerance. Raise the limit, relax the tolerance or change the start. The error holds the best value found. The best point stays in `x`.

- **Example:**

```rust
use ricemath_optim_small::{
    Error, Options, nelder_mead, nelder_mead_work_len,
};

let options = Options::<f64>::default();
let mut x = [1.0, 2.0, 3.0];
let mut work = vec![0.0; nelder_mead_work_len(x.len())];
let objective = |p: &[f64]| {
    (p[0] - 1.0).powi(2) + (p[1] + 2.0).powi(2) + (p[2] - 0.5).powi(2)
};
let minimum = nelder_mead(objective, &mut x, &options, &mut work)?;
println!("x = [{:.3}, {:.3}, {:.3}]", x[0], x[1], x[2]);
println!("value = {:.1e}, stop = {:?}", minimum.value, minimum.stop);
Ok::<(), Error<f64>>(())
```

Result:

```text
x = [1.000, -2.000, 0.500]
value = 7.1e-17, stop = Tolerance
```

- **Method:** Nelder-Mead simplex method (Nelder and Mead, 1965). It has no box limits in this function.

### `nelder_mead_work_len`

- **In plain words:** Tells you how many spare numbers `nelder_mead` needs. Call it before you make the `work` list.
- **Call:**

```rust
pub fn nelder_mead_work_len(n: usize) -> usize
```

- **Inputs:**

- `n`: type `usize`; unit count; meaning Number of parameters; limits None. The function does not check it.

- **Result:** `usize`: the number of elements of `work` that `nelder_mead` needs (count).

- **Errors:**

- None. The function cannot fail.

- **Example:**

```rust
use ricemath_optim_small::nelder_mead_work_len;

println!("work length for 3 parameters = {}", nelder_mead_work_len(3));
```

Result:

```text
work length for 3 parameters = 25
```

- **Method:** The formula `(n + 1)n + (n + 1) + 3n`.

### `powell`

- **In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth.
- **Call:**

```rust
pub fn powell<T: Float, F: FnMut(&[T]) -> T>(
    f: F,
    x: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>>
```

- **Inputs:**

- `f`: type `FnMut(&[T]) -> T`; unit `x` unit to objective unit; meaning The objective function; limits Must give a finite value at the start point.
- `x`: type `&mut [T]`; unit one unit for each parameter; meaning On input: the start point. On output: the best point; limits Not empty. All values finite.
- `options`: type `&Options<T>`; unit none; meaning Tolerances and limits of the search; limits Finite, nonnegative tolerances. Positive `max_iter` and `max_evals`.
- `work`: type `&mut [T]`; unit none; meaning Spare numbers that you own; limits At least `powell_work_len(x.len())` elements.

- **Result:** `Minimum<T>`: the same fields as for `nelder_mead`. The best point is in `x`.

- **Errors:**

- `InvalidInput`: `x` is empty or not finite, `work` is too short, or the options are not valid. Correct the argument that the `name` field gives.
- `NonFiniteValue`: the objective gave NaN or infinity at the start. Change the start point or fix the objective.
- `IterationLimit`: the search reached `max_iter` or `max_evals` before it met a tolerance. Raise the limit, relax the tolerance or change the start. The error holds the best value found. A failed line search also gives this error. The best point stays in `x`.

- **Example:**

```rust
use ricemath_optim_small::{Error, Options, powell, powell_work_len};

let options = Options::<f64>::default();
let mut x = [1.0, 2.0, 3.0];
let mut work = vec![0.0; powell_work_len(x.len())];
let objective = |p: &[f64]| {
    (p[0] - 1.0).powi(2) + (p[1] + 2.0).powi(2) + (p[2] - 0.5).powi(2)
};
let minimum = powell(objective, &mut x, &options, &mut work)?;
println!("x = [{:.3}, {:.3}, {:.3}]", x[0], x[1], x[2]);
println!("value = {:.1e}, stop = {:?}", minimum.value, minimum.stop);
Ok::<(), Error<f64>>(())
```

Result:

```text
x = [1.000, -2.000, 0.500]
value = 4.9e-32, stop = Tolerance
```

- **Method:** Powell's direction-set method (Powell, 1964) with a bracket search and Brent line searches.

### `powell_work_len`

- **In plain words:** Tells you how many spare numbers `powell` needs. Call it before you make the `work` list.
- **Call:**

```rust
pub fn powell_work_len(n: usize) -> usize
```

- **Inputs:**

- `n`: type `usize`; unit count; meaning Number of parameters; limits None. The function does not check it.

- **Result:** `usize`: the number of elements of `work` that `powell` needs (count).

- **Errors:**

- None. The function cannot fail.

- **Example:**

```rust
use ricemath_optim_small::powell_work_len;

println!("work length for 3 parameters = {}", powell_work_len(3));
```

Result:

```text
work length for 3 parameters = 18
```

- **Method:** The formula `n² + 3n`.

### `bfgs`

- **In plain words:** Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. It needs far fewer calls than a method without slopes.
- **Call:**

```rust
pub fn bfgs<T: Float, F: FnMut(&[T], &mut [T]) -> T>(
    f: F,
    x: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>>
```

- **Inputs:** `f(x, g)` writes the slopes into `g` and gives the value; `x` is the start point (not empty, finite) and takes the best point; `options` (set `gtol`); `work` of at least `bfgs_work_len(x.len())` numbers. After the call the first n times n numbers of `work` hold `H`, an estimate of the inverse second-derivative table. It is only an estimate.
- **Result:** `Minimum<T>`; `evaluations` and `jacobians` both count the calls of `f`.
- **Errors:** `InvalidInput` (named argument), `NonFiniteValue` at the start, `IterationLimit` at a limit or when the line search fails, for example for a rule with no lowest value.
- **Example:** for `(x1 - 1)^2 + (x2 - 3)^2` from `(0, 0)` with `gtol = 1e-10` the answer is `x = (1, 3)`.
- **Method:** BFGS update of the inverse Hessian and a strong Wolfe line search.

### `bfgs_work_len`

- **In plain words:** Tells you how many spare numbers `bfgs` needs. Call it before you make the `work` list.
- **Call:**

```rust
pub const fn bfgs_work_len(n: usize) -> usize
```

- **Result:** n times n plus 7 times n. For n = 2 it is 18.
- **Inputs:** `n`, the number of inputs (and for `lbfgs_work_len` `history`, the number of kept steps), both counts of type `usize`.
- **Errors:** None. The function cannot fail; a huge value can overflow.
- **Example:** n = 2 gives 18.
- **Method:** It adds the sizes of the lists: n times n plus 7 times n.

### `bfgs_fd`

- **In plain words:** Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. The library finds the slopes by central differences.
- **Call:**

```rust
pub fn bfgs_fd<T: Float, F: FnMut(&[T]) -> T>(
    f: F,
    x: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>>
```

- **Inputs:** as `bfgs`, but `f` takes only the point; `work` of at least `bfgs_fd_work_len(x.len())` numbers.
- **Result:** as `bfgs`; one slope costs 2 n + 1 calls of `f`.
- **Errors:** as `bfgs`.
- **Example:** for `(x1 - 1)^2 + (x2 - 3)^2` from `(0, 0)` with `gtol = 1e-6` the answer is `x = (1, 3)` to 5 places.
- **Method:** as `bfgs`, with the central-difference slopes of `gradient_fd`.

### `bfgs_fd_work_len`

- **In plain words:** Tells you how many spare numbers `bfgs_fd` needs. Call it before you make the `work` list.
- **Call:**

```rust
pub const fn bfgs_fd_work_len(n: usize) -> usize
```

- **Result:** n times n plus 8 times n. For n = 2 it is 20.
- **Inputs:** `n`, the number of inputs (and for `lbfgs_work_len` `history`, the number of kept steps), both counts of type `usize`.
- **Errors:** None. The function cannot fail; a huge value can overflow.
- **Example:** n = 2 gives 20.
- **Method:** It adds the sizes of the lists: n times n plus 8 times n.

### `lbfgs`

- **In plain words:** Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. It keeps only the last few steps, so it needs little memory.
- **Call:**

```rust
pub fn lbfgs<T: Float, F: FnMut(&[T], &mut [T]) -> T>(
    f: F,
    x: &mut [T],
    history: usize,
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>>
```

- **Inputs:** as `bfgs`, plus `history` (at least 1); `work` of at least `lbfgs_work_len(x.len(), history)` numbers.
- **Result:** as `bfgs`, without `H`.
- **Errors:** as `bfgs`, and `InvalidInput` with name `history` for 0.
- **Example:** for `(x1 - 1)^2 + (x2 - 3)^2` from `(0, 0)`, `history` 5 and `gtol = 1e-10` the answer is `x = (1, 3)`.
- **Method:** L-BFGS two-loop recursion over the last `history` pairs and the line search of `bfgs`.

### `lbfgs_work_len`

- **In plain words:** Tells you how many spare numbers `lbfgs` needs. Call it before you make the `work` list.
- **Call:**

```rust
pub const fn lbfgs_work_len(n: usize, history: usize) -> usize
```

- **Result:** 2 times history times n, plus 2 times history, plus 6 times n. For n = 3 and history 5 it is 58.
- **Inputs:** `n`, the number of inputs (and for `lbfgs_work_len` `history`, the number of kept steps), both counts of type `usize`.
- **Errors:** None. The function cannot fail; a huge value can overflow.
- **Example:** n = 3 and history 5 give 58.
- **Method:** It adds the sizes of the lists: 2 times history times n, plus 2 times history, plus 6 times n.

### `levenberg_marquardt`

- **In plain words:** Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best.
- **Call:**

```rust
pub fn levenberg_marquardt<T, R, J>(
    residual: R,
    jacobian: J,
    x: &mut [T],
    m: usize,
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>>
where
    T: Float,
    R: FnMut(&[T], &mut [T]),
    J: FnMut(&[T], &mut [T]),
```

- **Inputs:**

- `residual`: type `FnMut(&[T], &mut [T])`; unit residual unit; meaning Writes the `m` residuals for the given parameters; limits Must give finite values at the start.
- `jacobian`: type `FnMut(&[T], &mut [T])`; unit residual unit per parameter unit; meaning Writes the row-major `m × n` Jacobian; limits Finite values.
- `x`: type `&mut [T]`; unit one unit for each parameter; meaning On input: the start point. On output: the best point; limits Not empty. All values finite.
- `m`: type `usize`; unit count; meaning Number of residuals; limits At least the number of parameters.
- `options`: type `&Options<T>`; unit none; meaning Tolerances and limits of the search; limits Finite, nonnegative tolerances. Positive `max_iter` and `max_evals`.
- `work`: type `&mut [T]`; unit none; meaning Spare numbers that you own; limits At least `lm_work_len(m, n)` elements.

- **Result:** `Minimum<T>`: the cost `sum(r²)/2` and the counts. The best parameters are in `x`. The fields are the same as for `nelder_mead`.

- **Errors:**

- `InvalidInput`: `x` is empty or not finite, `m` is smaller than the number of parameters, `work` is too short, or the options are not valid. Correct the argument that the `name` field gives.
- `NonFiniteValue`: a residual gave NaN or infinity at the start. Change the start point or fix a residual.
- `IterationLimit`: the search reached `max_iter` or `max_evals` before it met a tolerance. Raise the limit, relax the tolerance or change the start. The error holds the best value found. The best point stays in `x`.

- **Example:**

```rust
use ricemath_optim_small::{
    Error, Options, levenberg_marquardt, lm_work_len,
};

let t = [0.0, 1.0, 2.0, 3.0];
let y = [1.0, 3.1, 4.9, 7.0];
// Model: y = a * t + b.
// The residual is the model minus the measurement.
let residual = |p: &[f64], r: &mut [f64]| {
    for ((ri, ti), yi) in r.iter_mut().zip(t).zip(y) {
        *ri = p[0] * ti + p[1] - yi;
    }
};
let jacobian = |_: &[f64], j: &mut [f64]| {
    for (row, ti) in j.chunks_exact_mut(2).zip(t) {
        row[0] = ti;
        row[1] = 1.0;
    }
};
let options = Options::<f64>::default();
let mut p = [0.0, 0.0];
let mut work = vec![0.0; lm_work_len(4, 2)];
let fit = levenberg_marquardt(
    residual, jacobian, &mut p, 4, &options, &mut work,
)?;
println!("a = {:.4}, b = {:.4}, cost = {:.4}", p[0], p[1], fit.value);
Ok::<(), Error<f64>>(())
```

Result:

```text
a = 1.9800, b = 1.0300, cost = 0.0090
```

- **Method:** Levenberg-Marquardt damping (Levenberg, 1944; Marquardt, 1963) with the gain-ratio rule (Madsen, Nielsen and Tingleff, 2004).

### `levenberg_marquardt_fd`

- **In plain words:** Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write.
- **Call:**

```rust
pub fn levenberg_marquardt_fd<T: Float, R: FnMut(&[T], &mut [T])>(
    residual: R,
    x: &mut [T],
    m: usize,
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>>
```

- **Inputs:**

- `residual`: type `FnMut(&[T], &mut [T])`; unit residual unit; meaning Writes the `m` residuals for the given parameters; limits Must give finite values at the start.
- `x`: type `&mut [T]`; unit one unit for each parameter; meaning On input: the start point. On output: the best point; limits Not empty. All values finite.
- `m`: type `usize`; unit count; meaning Number of residuals; limits At least the number of parameters.
- `options`: type `&Options<T>`; unit none; meaning Tolerances and limits of the search; limits Finite, nonnegative tolerances. Positive `max_iter` and `max_evals`.
- `work`: type `&mut [T]`; unit none; meaning Spare numbers that you own; limits At least `lm_work_len(m, n)` elements.

- **Result:** `Minimum<T>`: the cost `sum(r²)/2` and the counts. The best parameters are in `x`. The fields are the same as for `nelder_mead`. The calls of `residual` made for the Jacobian count as evaluations.

- **Errors:**

- `InvalidInput`: `x` is empty or not finite, `m` is smaller than the number of parameters, `work` is too short, or the options are not valid. Correct the argument that the `name` field gives.
- `NonFiniteValue`: a residual gave NaN or infinity at the start. Change the start point or fix a residual.
- `IterationLimit`: the search reached `max_iter` or `max_evals` before it met a tolerance. Raise the limit, relax the tolerance or change the start. The error holds the best value found. The best point stays in `x`.

- **Example:**

```rust
use ricemath_optim_small::{
    Error, Options, levenberg_marquardt_fd, lm_work_len,
};

let t = [0.0, 1.0, 2.0, 3.0];
let y = [1.0, 3.1, 4.9, 7.0];
// Model: y = a * t + b.
// The residual is the model minus the measurement.
let residual = |p: &[f64], r: &mut [f64]| {
    for ((ri, ti), yi) in r.iter_mut().zip(t).zip(y) {
        *ri = p[0] * ti + p[1] - yi;
    }
};
let options = Options::<f64>::default();
let mut p = [0.0, 0.0];
let mut work = vec![0.0; lm_work_len(4, 2)];
let fit =
    levenberg_marquardt_fd(residual, &mut p, 4, &options, &mut work)?;
println!("a = {:.4}, b = {:.4}, cost = {:.4}", p[0], p[1], fit.value);
Ok::<(), Error<f64>>(())
```

Result:

```text
a = 1.9800, b = 1.0300, cost = 0.0090
```

- **Method:** The same damping method as `levenberg_marquardt`, with a forward-difference Jacobian.

### `lm_work_len`

- **In plain words:** Tells you how many spare numbers the two fitting functions need. Call it before you make the `work` list.
- **Call:**

```rust
pub fn lm_work_len(m: usize, n: usize) -> usize
```

- **Inputs:**

- `m`: type `usize`; unit count; meaning Number of residuals; limits None. The function does not check it.
- `n`: type `usize`; unit count; meaning Number of parameters; limits None. The function does not check it.

- **Result:** `usize`: the number of elements of `work` that both fitting functions need (count).

- **Errors:**

- None. The function cannot fail.

- **Example:**

```rust
use ricemath_optim_small::lm_work_len;

println!(
    "work length for 4 residuals and 2 parameters = {}",
    lm_work_len(4, 2)
);
```

Result:

```text
work length for 4 residuals and 2 parameters = 30
```

- **Method:** The formula `mn + 2m + 2n² + 3n`.

### `covariance`

- **In plain words:** Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values.
- **Call:**

```rust
pub fn covariance<T: Float>(
    jac: &[T],
    m: usize,
    n: usize,
    cost: T,
    cov: &mut [T],
    work: &mut [T],
) -> Result<(), Error<T>>
```

- **Inputs:**

- `jac`: type `&[T]`; unit residual unit per parameter unit; meaning Final Jacobian, row-major, `m × n`; limits At least `m * n` finite elements.
- `m`: type `usize`; unit count; meaning Number of residuals; limits Greater than `n`.
- `n`: type `usize`; unit count; meaning Number of parameters; limits At least 1.
- `cost`: type `T`; unit residual unit squared; meaning Final cost `sum(r²)/2`; limits Finite and not negative.
- `cov`: type `&mut [T]`; unit parameter unit times parameter unit; meaning Output, row-major `n × n`; limits At least `n * n` elements.
- `work`: type `&mut [T]`; unit none; meaning Spare numbers that you own; limits At least `n * n + n` elements.

- **Result:** `()`. The function writes the covariance matrix in `cov`. Entry `(i, j)` has the unit of parameter `i` times the unit of parameter `j`.

- **Errors:**

- `InvalidInput`: a length is too short, `m` is not greater than `n`, or `cost` is negative or not finite. Correct the argument that the `name` field gives.
- `NotPositiveDefinite`: `JᵀJ` has no Cholesky factor, so the fit is not well defined. Check that the parameters are independent.

- **Example:**

```rust
use ricemath_optim_small::{Error, covariance};

// Jacobian of the line fit above:
// one row (t, 1) for each of the four measurements.
let jacobian = [0.0, 1.0, 1.0, 1.0, 2.0, 1.0, 3.0, 1.0];
let cost = 0.009;
let mut cov = [0.0; 4];
let mut work = [0.0; 6];
covariance(&jacobian, 4, 2, cost, &mut cov, &mut work)?;
println!(
    "var(a) = {:.5}, var(b) = {:.5}, cov(a, b) = {:.5}",
    cov[0], cov[3], cov[1]
);
Ok::<(), Error<f64>>(())
```

Result:

```text
var(a) = 0.00180, var(b) = 0.00630, cov(a, b) = -0.00270
```

- **Method:** Linearized covariance `s²(JᵀJ)⁻¹` with `s² = 2 cost / (m - n)`, found with a Cholesky factor.

### `gradient_fd`

- **In plain words:** Finds the slopes of a rule with several inputs, at one point. Use it to check a slope or to feed a method that needs slopes.
- **Call:**

```rust
pub fn gradient_fd<T: Float, F: FnMut(&[T]) -> T>(
    f: F,
    x: &mut [T],
    g: &mut [T],
) -> Result<u32, Error<T>>
```

- **Inputs:**

- `f`: type `FnMut(&[T]) -> T`; unit `x` unit to objective unit; meaning The objective function; limits Must give finite values near `x`.
- `x`: type `&mut [T]`; unit one unit for each parameter; meaning The point. The function restores it; limits Not empty. All values finite.
- `g`: type `&mut [T]`; unit objective unit per parameter unit; meaning Output: the gradient; limits At least `x.len()` elements.

- **Result:** `u32`: the number of calls of `f` (count), `2n`. The gradient is in `g`.

- **Errors:**

- `InvalidInput`: `x` is empty or not finite, or `g` is too short. Correct the argument that the `name` field gives.
- `NonFiniteValue`: `f` gave NaN or infinity at a sample point. Move `x` or fix `f`.

- **Example:**

```rust
use ricemath_optim_small::{Error, gradient_fd};

let mut x = [2.0, 1.0];
let mut g = [0.0; 2];
let evaluations =
    gradient_fd(|v: &[f64]| v[0] * v[0] + 3.0 * v[1], &mut x, &mut g)?;
println!(
    "g = [{:.5}, {:.5}], evaluations = {}",
    g[0], g[1], evaluations
);
Ok::<(), Error<f64>>(())
```

Result:

```text
g = [4.00000, 3.00000], evaluations = 4
```

- **Method:** Central differences. The function restores `x` also when it gives an error.

### `jacobian_fd`

- **In plain words:** Finds the table of slopes of a rule that gives several results, at one point. Use it to find slopes for a fit when you cannot write them.
- **Call:**

```rust
pub fn jacobian_fd<T: Float, F: FnMut(&[T], &mut [T])>(
    f: F,
    x: &mut [T],
    r0: &[T],
    jac: &mut [T],
    work: &mut [T],
) -> Result<u32, Error<T>>
```

- **Inputs:**

- `f`: type `FnMut(&[T], &mut [T])`; unit residual unit; meaning Writes the residuals for the given point; limits Must give finite values near `x`.
- `x`: type `&mut [T]`; unit one unit for each parameter; meaning The point. The function restores it; limits Not empty. All values finite.
- `r0`: type `&[T]`; unit residual unit; meaning The residuals at `x`; `m = r0.len()`; limits Finite.
- `jac`: type `&mut [T]`; unit residual unit per parameter unit; meaning Output: row-major `m × n` Jacobian; limits At least `m * n` elements.
- `work`: type `&mut [T]`; unit residual unit; meaning Spare numbers that you own; limits At least `m` elements.

- **Result:** `u32`: the number of calls of `f` (count), `n`. The Jacobian is in `jac`.

- **Errors:**

- `InvalidInput`: `x` is empty or not finite, or `jac` or `work` is too short. Correct the argument that the `name` field gives.
- `NonFiniteValue`: `f` gave NaN or infinity at a sample point. Move `x` or fix `f`.

- **Example:**

```rust
use ricemath_optim_small::{Error, jacobian_fd};

let residual = |v: &[f64], r: &mut [f64]| {
    r.copy_from_slice(&[v[0] * v[1], v[0] - v[1]]);
};
let mut x = [2.0, 1.0];
let mut r0 = [0.0; 2];
residual(&x, &mut r0);
let mut jac = [0.0; 4];
let mut work = [0.0; 2];
let evaluations =
    jacobian_fd(residual, &mut x, &r0, &mut jac, &mut work)?;
println!(
    "J = [{:.4}, {:.4}, {:.4}, {:.4}], evaluations = {}",
    jac[0], jac[1], jac[2], jac[3], evaluations
);
Ok::<(), Error<f64>>(())
```

Result:

```text
J = [1.0000, 2.0000, 1.0000, -1.0000], evaluations = 2
```

- **Method:** Forward differences. The function restores `x`.

### `cholesky_factor`

- **In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.
- **Call:**

```rust
pub fn cholesky_factor<T: Float>(
    a: &mut [T],
    n: usize,
) -> Result<(), Error<T>>
```

- **Inputs:**

- `a`: type `&mut [T]`; unit caller unit; meaning Symmetric matrix, row-major. On output: the lower factor `L`; limits At least `n * n` elements. Positive definite.
- `n`: type `usize`; unit count; meaning Order of the matrix; limits At least 1.

- **Result:** `()`. The function overwrites the lower triangle of `a` with `L`, where `A = LLᵀ`. The unit of `L` is the square root of the unit of `A`.

- **Errors:**

- `InvalidInput`: `a` is shorter than `n * n`. Correct the argument that the `name` field gives.
- `NotPositiveDefinite`: a pivot is not positive. The `column` field gives the column. Earlier columns of `a` may already be overwritten.

- **Example:**

```rust
use ricemath_optim_small::{Error, cholesky_factor};

let mut a = [4.0_f64, 2.0, 2.0, 3.0];
cholesky_factor(&mut a, 2)?;
println!("L = [{:.5}, -, {:.5}, {:.5}]", a[0], a[2], a[3]);
Ok::<(), Error<f64>>(())
```

Result:

```text
L = [2.00000, -, 1.00000, 1.41421]
```

- **Method:** Cholesky factorization. It reads and writes only the lower triangle.

### `cholesky_solve`

- **In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.
- **Call:**

```rust
pub fn cholesky_solve<T: Float>(
    l: &[T],
    n: usize,
    b: &mut [T],
) -> Result<(), Error<T>>
```

- **Inputs:**

- `l`: type `&[T]`; unit square root of the unit of `A`; meaning Lower factor from `cholesky_factor`; limits At least `n * n` elements. Valid pivots.
- `n`: type `usize`; unit count; meaning Order of the matrix; limits At least 1.
- `b`: type `&mut [T]`; unit unit of the right-hand side; meaning On input: the right-hand side. On output: the solution `x`; limits At least `n` elements.

- **Result:** `()`. The function replaces `b` with the solution of `LLᵀx = b`.

- **Errors:**

- `InvalidInput`: `l` or `b` is too short. Correct the argument that the `name` field gives.
- The function does not check the pivots. Give it a factor from `cholesky_factor`.

- **Example:**

```rust
use ricemath_optim_small::{Error, cholesky_factor, cholesky_solve};

let mut a = [4.0_f64, 2.0, 2.0, 3.0];
let mut b = [6.0, 5.0];
cholesky_factor(&mut a, 2)?;
cholesky_solve(&a, 2, &mut b)?;
println!("x = [{:.5}, {:.5}]", b[0], b[1]);
Ok::<(), Error<f64>>(())
```

Result:

```text
x = [1.00000, 1.00000]
```

- **Method:** Forward and backward substitution with the factor `L`.

### `odr_fit`

- **In plain words:** Fits a model when both x and y have errors, and you can give the slopes of the model.
- **Call:**

```rust
pub fn odr_fit<T, F, D>(model: F, deriv: D, data: &OdrData<'_, T>, beta: &mut [T], out: &mut OdrOut<'_, T>, options: &Options<T>, work: &mut [T]) -> Result<OdrOutcome<T>, Error<T>>
```

- **Inputs:** `model(x, beta, out)` writes the q model values at the m x values; `deriv(x, beta, g, xd)` writes `df/dbeta` (q by p) and `df/dx` (q by m), row by row; `data` holds n points with x, y and the standard deviations of both (0 is allowed when the errors do not make a singular matrix); `beta` is the start value (1 to 32 values; m and q at most 8; n q at least p); `out` holds the lists for the corrections (n m) and the covariance (p p); `work` of at least `odr_work_len(n, p, m, q)` numbers. Give a good start value.
- **Result:** the best `beta`, the corrections of x in `out.delta`, the first-order covariance of `beta` in `out.cov`, and `OdrOutcome`: the sum of squares `s`, the degrees of freedom `n q - p`, `scale = s / dof` (multiply the covariance by it to scale it), the iterations and the reason for the stop.
- **Errors:** an input is not valid, the model is not finite at the start, a matrix of a point is singular (the number of the point is given), or the search reaches `max_iter` or `max_evals`.
- **Example:** for the line `b0 + b1 x` through the York data the answer is `b0 = 5.47991022` and `b1 = -0.48053341`, with `S = 11.866353194`.
- **Method:** For each point it finds the true x that is nearest to the measured x in the metric of the errors, and then takes a damped Gauss-Newton step on `beta` with the sum of squares `S` of the points.

### `odr_fit_cov`

- **In plain words:** Fits a model when both x and y have errors that are linked, with one covariance matrix for each point.
- **Call:**

```rust
pub fn odr_fit_cov<T, F, D>(model: F, deriv: D, data: &OdrDataCov<'_, T>, beta: &mut [T], out: &mut OdrOut<'_, T>, options: &Options<T>, work: &mut [T]) -> Result<OdrOutcome<T>, Error<T>>
```

- **Inputs:** as `odr_fit`, but `data.cov` holds for each point a symmetric matrix of side m + q (x first, then y) in squared units.
- **Result:** as `odr_fit`.
- **Errors:** as `odr_fit`; a bad matrix list gives an error named `cov`.
- **Example:** for a line and a diagonal matrix with variances 0.01 for each point, the answer is the same as for `odr_fit` with the standard deviations 0.1.
- **Method:** as `odr_fit`, with the blocks of the matrix instead of the standard deviations.

### `odr_fit_fd`

- **In plain words:** Fits a model when both x and y have errors, and you cannot give the slopes of the model.
- **Call:**

```rust
pub fn odr_fit_fd<T, F>(model: F, data: &OdrData<'_, T>, beta: &mut [T], out: &mut OdrOut<'_, T>, options: &Options<T>, work: &mut [T]) -> Result<OdrOutcome<T>, Error<T>>
```

- **Inputs:** as `odr_fit` without `deriv`; the model must be smooth.
- **Result:** as `odr_fit`.
- **Errors:** as `odr_fit`.
- **Example:** for the York data the answer agrees with `odr_fit` to about 6 places.
- **Method:** as `odr_fit`, with the slopes from `jacobian_fd` on the joined vector of x and beta.

### `odr_fit_implicit`

- **In plain words:** Fits a curve given by an equation, such as a circle or an ellipse, to measured points with errors.
- **Call:**

```rust
pub fn odr_fit_implicit<T, F, D>(model: F, deriv: D, data: &OdrData<'_, T>, beta: &mut [T], out: &mut OdrOut<'_, T>, options: &Options<T>, work: &mut [T]) -> Result<OdrOutcome<T>, Error<T>>
```

- **Inputs:** as `odr_fit`, but the model writes one value that is 0 on the curve, and there is no y (`data.y`, `data.sigma_y` and `data.q` are ignored). Give `sigma_x` for every x value and a start value near the answer.
- **Result:** as `odr_fit`; the degrees of freedom are `n - p`.
- **Errors:** as `odr_fit`; a point where the slope of the equation is 0 gives a singular matrix.
- **Example:** for 5 points near the unit circle `(x - a)^2 + (y - b)^2 - r^2 = 0` from the start `(0.1, -0.1, 0.9)` the fit finds the circle.
- **Method:** as `odr_fit` with y = 0, `Syy = 0` and `Sxy = 0`.

### `odr_fixed`

- **In plain words:** Fits as `odr_fit`, with some parameters held fixed and with lower and upper bounds.
- **Call:**

```rust
pub fn odr_fixed<T, F, D>(model: F, deriv: D, data: &OdrData<'_, T>, limits: &OdrLimits<'_, T>, beta: &mut [T], out: &mut OdrOut<'_, T>, options: &Options<T>, work: &mut [T]) -> Result<OdrOutcome<T>, Error<T>>
```

- **Inputs:** as `odr_fit`, and `limits` with three optional parts: `fixed` (p flags), `lower` and `upper` (p values, no NaN, lower not above upper).
- **Result:** as `odr_fit`; the degrees of freedom use the free parameters only and the covariance is 0 for the fixed ones.
- **Errors:** as `odr_fit`; a bad part of `limits` gives an error named `fixed`, `lower` or `upper`.
- **Example:** with the intercept fixed at 1 the fit of a line keeps `beta[0] = 1` and the degrees of freedom are n q - 1.
- **Method:** as `odr_fit`; a parameter on its bound with a step that points outward is held, and a step is cut to the bounds.

### `odr_work_len`

- **In plain words:** Tells you how many spare numbers the fits with errors in x and y need.
- **Call:**

```rust
pub const fn odr_work_len(n: usize, p: usize, m: usize, q: usize) -> usize
```

- **Inputs:** `n` points, `p` parameters, `m` x values and `q` y values of a point; whole numbers.
- **Result:** the length of `work`: n m + 2 p p + 4 p + m m + 2 q q + 3 m q + 2 q p + 3 q + 2 m.
- **Errors:** it does not fail; a huge value stops at the largest number.
- **Example:** for n = 10, p = 2, m = 1 and q = 1 the answer is 41.
- **Method:** It adds the sizes of the lists.

## Errors

Each function that can fail returns `Result<_, Error<T>>`. `Error<T>` is non-exhaustive. Add a fallback arm when you match it.
The length helpers return `usize` and check nothing.

- `InvalidInput { name, reason }`: cause An argument is not valid. The `name` field says which one; to correct: Change that argument.
- `NonFiniteValue { evaluations }`: cause Your function gave NaN or infinity where a finite value is needed; to correct: Change the start point or fix your function.
- `IterationLimit { x, value, iterations, evaluations }`: cause The search hit a limit before it met a tolerance. The error holds the best value. Scalar methods also give the best point. Slice methods leave the best point in `x`, and the `x` field is NaN; to correct: Raise the limit, relax the tolerance or change the start.
- `NotPositiveDefinite { column }`: cause A pivot of the Cholesky factorization is not positive; to correct: Check that the matrix is symmetric and positive definite.

Minimizers treat a non-finite trial value as positive infinity. The finite-difference functions reject it.
The functions check the inputs before they calculate.
Options need finite, nonnegative tolerances and positive limits.
For least squares, `gtol` applies to the largest entry of `Jᵀr`. Scale parameters and residuals in a consistent way.
`Error<T>` implements `Display` and `core::error::Error`.

## Number types

Each function `name` takes `f64`. Its `name_f32` form takes `f32`, calculates in `f64` and rounds the result one time. Its `name_u` form takes measured numbers with uncertainty. Its `name_ratio` form takes integers and exact ratios. A ratio result is exact when the list gives a formula; otherwise it is the plain function's `f64` result. A 64-bit integer that `f64` cannot hold is an error, not a rounded input. The full list is in `docs/number-forms.tsv`.

For example, `brent_min` takes `f64`; `brent_min_f32` takes `f32`; `curve_value_u` takes measured values; and `curve_value_ratio` takes exact numbers and returns the same rounded result as `curve_value` when it has no exact formula.

## Accuracy

The authors compared the library with a high-precision reference on 1,014 test cases: 545 for `f64` and 469 for `f32`. 120 of them test error results.
The reference is mpmath with 70 digits. For `f64`, 264 cases also compare with scipy and numpy. 616 cases check the number of function calls.
The error ratio is `|result - reference| / (u × scale)`. Here `u` is the rounding step of the type. The largest ratio in the report is 1.98 (`brent_min`, `f64`). Each case stayed inside its own limit.
This ratio is not a bound for all inputs. See the [validation report](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/validation-report.json).

## Sources

The code was written from the mathematics of each method. The authors did not copy code from other libraries.
The methods are:

- Golden-section search (Kiefer, 1953) and Brent's method (Brent, 1973) for one variable.
- Nelder-Mead simplex (Nelder and Mead, 1965; Lagarias and others, 1998) and Powell's direction sets (Powell, 1964) for several variables.
- Levenberg-Marquardt least squares (Levenberg, 1944; Marquardt, 1963; Madsen, Nielsen and Tingleff, 2004).
- Cholesky factorization (Golub and Van Loan, Matrix Computations).
- Finite differences, bracketing and linearized covariance: textbook mathematics.

The reference values come from mpmath, numpy and scipy. The authors called them and did not copy their source.
[PROVENANCE.md](https://github.com/ricemath/ricemath-optim-small/blob/main/PROVENANCE.md) lists each source, its licence and what was read. It has the citation table.

## Release notes

### Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### Rust 0.1.1 (2026-12-08)

- The version number is the same in the whole repository. The functions are the same as in 0.1.0.

### Rust 0.1.0 (2026-12-08)

- First release of the crate `ricemath-optim-small` on crates.io.
- One-variable search: `golden` and `brent_min` find a minimum between two limits. `bracket_min` finds an interval that holds a minimum.
- Search without slopes: `nelder_mead` and `powell`, with `nelder_mead_work_len` and `powell_work_len` for the work space.
- Nonlinear least squares: `levenberg_marquardt`, `levenberg_marquardt_fd` and `lm_work_len`. `covariance` gives the uncertainty of the fitted values.
- Helpers: `cholesky_factor` and `cholesky_solve` for symmetric positive definite matrices, and `gradient_fd` and `jacobian_fd` for slopes.
- Shared types: `Float` (`f32` and `f64`), `Error`, `Options`, `Stop`, `Scalar`, `Bracket`, `Minimum` and `VERSION`.
- The library does not allocate memory. It has an optional `std` mode and no `unsafe` code.
- All functions are available at the crate root.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-optim-small/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-optim-small/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
