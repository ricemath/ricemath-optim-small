# Math::RiceMath::OptimSmall

This module gives Perl small, dense numerical optimization functions.
It finds minima with golden section, Brent, Nelder-Mead, Powell and Levenberg-Marquardt.
It also gives finite-difference derivatives, Cholesky factors and covariance helpers.
The module calls a C library through FFI::Platypus.

## Install

    cpanm Math::RiceMath::OptimSmall

The module needs the shared C library.
Get a prebuilt archive from <https://github.com/ricemath/ricemath-optim-small/releases>.
Set `RICEMATH_OPTIMSMALL_LIB` to the full path of the library file.
The file is `libricemath_optim_small_capi.so` on Linux, `libricemath_optim_small_capi.dylib` on macOS and `ricemath_optim_small_capi.dll` on Windows.

## Example

    use Math::RiceMath::OptimSmall qw(golden);
    my $minimum = golden( sub { ( $_[0] - 2 )**2 }, 0, 4 );
    printf "golden x = %.2f\n", $minimum->{x};

## Orthogonal distance regression

Double-precision ODR fits account for errors in both axes. The functions are
`odr_fit`, `odr_fit_cov`, `odr_fit_fd`, `odr_fit_implicit`, `odr_fixed`,
`odr_fit_model` and `odr_work_len`. Allocate beta, delta, covariance and work arrays
before calling a fit. The model callback fills `out` from `(x, beta, out)`; its
derivative fills `(g, xd)` from `(x, beta, g, xd)`, with matrices stored row by row.
The result hash carries `beta`, `delta`, `cov`, `s`, `scale`, `dof`, counts and `stop`.
See the module POD for argument order. The ODR replay tests use `tests/data/odr.tsv`
when run from a repository checkout.

## More

Read [docs/perl.md](https://github.com/ricemath/ricemath-optim-small/blob/HEAD/docs/perl.md) for the full function list.

This module is licensed MIT OR Apache-2.0.
