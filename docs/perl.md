# Perl module

## Status

`Math::RiceMath::OptimSmall` in `perl/` is a Perl binding to the C library.
It is not on CPAN and is not published. The `_f32` functions use float arithmetic.

## Why this route

FFI::Platypus calls the existing C ABI without a compiled Perl extension and
without a second numerical implementation. The C library calls the Rust core.
See [the C API](c-api.md) for the numerical contracts.

## Setup

Build the shared C library, then run the example from the checkout root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-optim-small-capi
perl -I perl/lib perl/examples/example.pl
```

The loader looks in `target/release`. To use another build, set
`RICEMATH_OPTIM_SMALL_LIB` to the full path of the shared library. A missing
library throws `Math::RiceMath::OptimSmall::Error::LibraryNotFound`.
The module needs Perl 5.20 and FFI::Platypus 2.00. Tests need Test2::V0.

## API

Arrays are references. Matrices are row-major. Options are an optional hash
reference; pass `undef` for the C defaults. Scalar callbacks take a number;
array callbacks take an input array reference. Jacobian callbacks also get an
output array reference to fill. The caller owns every work array.

| Function | Arguments | Result |
| --- | --- | --- |
| `golden`, `golden_f32` | f, a, b, options | hash: x, value, lo, hi, iterations, evaluations, stop |
| `bracket_min`, `bracket_min_f32` | f, a, b, options | hash: a, b, c, fa, fb, fc, evaluations |
| `brent_min`, `brent_min_f32` | f, a, b, options | hash: x, value, lo, hi, iterations, evaluations, stop |
| `gradient_richardson`, `gradient_richardson_f32` | f, x, g | evaluation count; writes g |
| `derivative_richardson`, `derivative_richardson_f32` | f, x | hash: value, evaluations |
| `gradient_fd`, `gradient_fd_f32` | f, x, g | evaluation count; writes g |
| `jacobian_fd`, `jacobian_fd_f32` | f, x, r0, jac, work | evaluation count; writes jac |
| `hessian_fd`, `hessian_fd_f32` | f, x, hess | evaluation count; writes hess |
| `cholesky_factor`, `cholesky_factor_f32` | a, n | undef; a holds the factor |
| `cholesky_solve`, `cholesky_solve_f32` | l, n, b | undef; b holds the solution |
| `cholesky_logdet`, `cholesky_logdet_f32` | l, n | number |
| `cholesky_inverse`, `cholesky_inverse_f32` | l, n, out | undef; writes out |
| `cholesky_rank1_update`, `cholesky_rank1_update_f32` | l, n, v | undef; updates l |
| `covariance`, `covariance_f32` | jac, m, n, cost, cov, work | undef; writes cov |
| `covariance_unscaled`, `covariance_unscaled_f32` | jac, m, n, cov, work | undef; writes cov |
| `standard_errors`, `standard_errors_f32` | cov, n, se | undef; writes se |
| `correlation`, `correlation_f32` | cov, n, corr | undef; writes corr |
| `lm_work_len`, `lm_work_len_f32` | m, n | work length |
| `lm_robust_work_len`, `lm_robust_work_len_f32` | m, n | work length |
| `nelder_mead_work_len`, `nelder_mead_work_len_f32` | n | work length |
| `powell_work_len`, `powell_work_len_f32` | n | work length |
| `levenberg_marquardt`, `levenberg_marquardt_f32` | residual, jacobian, x, m, options, work | minimum hash |
| `levenberg_marquardt_weighted`, `levenberg_marquardt_weighted_f32` | residual, jacobian, weights, x, m, options, work | minimum hash |
| `levenberg_marquardt_fd`, `levenberg_marquardt_fd_f32` | residual, x, m, options, work | minimum hash |
| `levenberg_marquardt_robust`, `levenberg_marquardt_robust_f32` | residual, jacobian, loss, f_scale, x, m, options, work | minimum hash |
| `nelder_mead`, `nelder_mead_f32` | f, x, options, work | minimum hash |
| `nelder_mead_bounded`, `nelder_mead_bounded_f32` | f, x, lower, upper, options, work | minimum hash |
| `powell`, `powell_f32` | f, x, options, work | minimum hash |
| `powell_bounded`, `powell_bounded_f32` | f, x, lower, upper, options, work | minimum hash |

## Errors

A nonzero C status throws a `Math::RiceMath::OptimSmall::Error` subclass:
`InvalidInput`, `NonFiniteValue`, `IterationLimit`, `NotPositiveDefinite`,
`NullPointer`, `Panic` or `UnknownError`. Accessors: `status`, `kind`,
`kind_name`, `field`, `reason`, `position` and the numeric detail fields when
present. Callback exceptions are rethrown unchanged. Catch with `eval` and `->isa`.

## Lint and tests

The gate runs these Perl steps: `perl -c` and `podchecker`, perlcritic at
severity 3 with `perl/.perlcriticrc`, perltidy with no change, and `prove -I perl/lib -r perl/t`.
A lint exception is written `## no critic (Policy::Name) -- reason`.
The tests `perl/t/20-docs.t` and `perl/t/21-dist.t` check this document and the dist.

## Example

```perl
#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use Math::RiceMath::OptimSmall
    qw(golden brent_min cholesky_factor cholesky_logdet nelder_mead nelder_mead_work_len);

my $golden = golden( sub { ( $_[0] - 2 )**2 }, 0, 4 );
printf "golden x = %.2f\n", $golden->{x};

my $brent = brent_min( sub { ( $_[0] - 1 )**2 }, -3, 3 );
printf "brent_min x = %.2f\n", $brent->{x};

my @matrix = ( 4, 2, 2, 3 );
cholesky_factor( \@matrix, 2 );
printf "cholesky_logdet = %.4f\n", cholesky_logdet( \@matrix, 2 );

my @point = ( 0, 0 );
my @work  = (0) x nelder_mead_work_len(2);
nelder_mead( sub { ( $_[0][0] - 1 )**2 + ( $_[0][1] + 2 )**2 }, \@point, undef, \@work );
printf "nelder_mead x = %.2f %.2f\n", @point;

my $done = eval {
    golden( sub { $_[0] }, 1, 1 );
    1;
};
if ( !$done && ref $@ && $@->isa('Math::RiceMath::OptimSmall::Error::InvalidInput') ) {
    printf "error: %s in %s\n", $@->kind_name, $@->field;
}
elsif ( !$done ) {
    croak $@;
}
```

<!-- expected output of perl/examples/example.pl -->
```text
golden x = 2.00
brent_min x = 1.00
cholesky_logdet = 2.0794
nelder_mead x = 1.00 -2.00
error: invalid_input in b
```
