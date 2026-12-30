# Optimization and least-squares how-to guide

Find the page for scalar minimization, derivative-free minimization, nonlinear least-squares curve fitting, parameter
covariance, numerical derivatives or a Cholesky solve in Rust. Parameter, objective and residual units are yours.

## What you can compute

- [Minimize a scalar function within bounds](minimize-scalar-function.md): golden-section search, Brent's method and downhill bracketing.
- [Minimize a function without derivatives](minimize-without-derivatives.md): Nelder-Mead simplex and Powell direction-set methods.
- [Fit nonlinear least squares](fit-nonlinear-least-squares.md): Levenberg-Marquardt with your Jacobian or forward differences.
- [Compute fitted parameter covariance](compute-parameter-covariance.md): linearized covariance from the final Jacobian and cost.
- [Compute finite-difference derivatives](compute-finite-difference-derivatives.md): central-difference gradient and forward-difference Jacobian.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): a standard deviation for each reading in `nnls_weighted`.
- [Solve a positive definite linear system](solve-positive-definite-system.md): Cholesky factorization and solve.

## Which function do I need?

| Question or synonym | Function | Page |
|---|---|---|
| Minimum of a one-variable function on an interval; line search; 1-D minimization | `brent_min`, `golden` | [Scalar minimization](minimize-scalar-function.md) |
| Bracket a minimum when bounds are unknown | `bracket_min` | [Scalar minimization](minimize-scalar-function.md) |
| Multivariable minimization; gradient-free or derivative-free optimizer; downhill simplex; amoeba | `nelder_mead` | [Without derivatives](minimize-without-derivatives.md) |
| Powell's method; direction-set minimization | `powell` | [Without derivatives](minimize-without-derivatives.md) |
| Curve fitting; nonlinear regression; damped least squares; parameter estimation | `levenberg_marquardt`, `levenberg_marquardt_fd` | [Least-squares fit](fit-nonlinear-least-squares.md) |
| Uncertainty, variance or standard error of fitted parameters | `covariance` | [Parameter covariance](compute-parameter-covariance.md) |
| Numerical gradient; numerical differentiation | `gradient_fd` | [Finite differences](compute-finite-difference-derivatives.md) |
| Numerical Jacobian matrix; sensitivity of residuals | `jacobian_fd` | [Finite differences](compute-finite-difference-derivatives.md) |
| Solve `A x = b`; SPD matrix; matrix square root factor `L Lᵀ` | `cholesky_factor`, `cholesky_solve` | [Positive definite solve](solve-positive-definite-system.md) |
| Standard deviation of each reading; weighted non-negative fit; sigma | `nnls_weighted` | [Numbers with an uncertainty](numbers-with-an-uncertainty.md) |
