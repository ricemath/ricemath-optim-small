# Math::RiceMath::OptimSmall, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-optim-small/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-optim-small/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-optim-small/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-optim-small/blob/main/vb/README.md)

The module `Math::RiceMath::OptimSmall` finds minima of functions and fits nonlinear least-squares models. It calls the C library of `ricemath-optim-small`, which calls the Rust core.

This library finds the best value of something. For example, it finds the lowest point of a curve. It also fits a curve to measured data.
You give it a rule that calculates a number. It tries many inputs and tells you which input gives the lowest number.
Engineers, scientists and programmers use it. They use it when they must tune a design or fit a model to measurements.
Example: you measure how fast a cup of tea cools, at ten times. You want the cooling rate that matches your ten readings best. You give the library a rule that shows how far a guess is from the readings. The library returns the best rate and tells you how sure it is.
The library is small. It does not use extra memory by itself, so it also runs on small devices.

## Install

Install the shared C library from the [project releases](https://github.com/ricemath/ricemath-optim-small/releases). Set `RICEMATH_OPTIMSMALL_LIB` to its full path, or install it in a system library directory.

Install the Perl module from [MetaCPAN](https://metacpan.org/pod/Math::RiceMath::OptimSmall):

```sh
cpanm Math::RiceMath::OptimSmall
```

You can also build the module from a checkout. Build the shared C library, then run the example from the checkout root:

```sh
git clone https://github.com/ricemath/ricemath-optim-small.git
cd ricemath-optim-small
cargo build --release -p ricemath-optim-small-capi
perl -I perl/lib perl/examples/example.pl
```

- Perl 5.20 or newer, and FFI::Platypus 2.00 or newer. The tests need Test2::V0.
- The module runs on each platform that has a Rust build of the C library, and FFI::Platypus.
- The loader looks in `target/release`. To use another build, set `RICEMATH_OPTIM_SMALL_LIB` to the full path of the shared library. A missing library throws `Math::RiceMath::OptimSmall::Error::LibraryNotFound`.
- Import line: `use Math::RiceMath::OptimSmall qw(golden brent_min);`. The module exports nothing by default. Functions outside the ODR group also have a `_f32` form for single precision.

## Quick start

One program that gets a result and shows an error. It is the file `perl/examples/example.pl`.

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

Printed result:

<!-- expected output of perl/examples/example.pl -->
```text
golden x = 2.00
brent_min x = 1.00
cholesky_logdet = 2.0794
nelder_mead x = 1.00 -2.00
error: invalid_input in b
```

## Functions

Each name links to its section. Every function has a `_f32` form for single precision.

| Function | What it does |
| --- | --- |
| [`golden`](#golden) | Finds the lowest point of a curve with one valley, between two known limits. |
| [`bracket_min`](#bracket_min) | Finds an interval that surely holds a valley, when you only know two start points. |
| [`brent_min`](#brent_min) | Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. |
| [`nelder_mead`](#nelder_mead) | Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. |
| [`nelder_mead_bounded`](#nelder_mead_bounded) | Finds the inputs that give the lowest value, when each input must stay between a lower and an upper bound. |
| [`nelder_mead_work_len`](#nelder_mead_work_len) | Tells you how many spare numbers `nelder_mead` needs. |
| [`powell`](#powell) | Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. |
| [`powell_bounded`](#powell_bounded) | Finds the inputs that give the lowest value, when each input must stay between a lower and an upper bound. |
| [`powell_work_len`](#powell_work_len) | Tells you how many spare numbers `powell` needs. |
| [`bfgs`](#bfgs) | Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. It needs far fewer calls than a method without slopes. |
| [`bfgs_fd`](#bfgs_fd) | Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. The library finds the slopes by central differences. |
| [`lbfgs`](#lbfgs) | Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. It keeps only the last few steps, so it needs little memory. |
| [`bfgs_work_len`](#bfgs_work_len) | Tells you how many spare numbers `bfgs` needs. |
| [`bfgs_fd_work_len`](#bfgs_fd_work_len) | Tells you how many spare numbers `bfgs_fd` needs. |
| [`lbfgs_work_len`](#lbfgs_work_len) | Tells you how many spare numbers `lbfgs` needs. |
| [`levenberg_marquardt`](#levenberg_marquardt) | Fits a model to your measurements, when you can give the slopes of the model. |
| [`levenberg_marquardt_fd`](#levenberg_marquardt_fd) | Fits a model to your measurements, when you cannot give the slopes of the model. |
| [`levenberg_marquardt_weighted`](#levenberg_marquardt_weighted) | Fits a model to your measurements, when some measurements are more sure than others. |
| [`levenberg_marquardt_robust`](#levenberg_marquardt_robust) | Fits a model to your measurements, when a few measurements may be far wrong. |
| [`lm_work_len`](#lm_work_len) | Tells you how many spare numbers the two fitting functions need. |
| [`lm_robust_work_len`](#lm_robust_work_len) | Tells you how many spare numbers `levenberg_marquardt_robust` needs. |
| [`covariance`](#covariance) | Tells you how uncertain your fitted values are. |
| [`covariance_unscaled`](#covariance_unscaled) | Gives the covariance table without the scale of the residuals. |
| [`standard_errors`](#standard_errors) | Gives the error bar of each fitted value from the covariance table. |
| [`correlation`](#correlation) | Tells how strongly two fitted values move together, on a scale from -1 to 1. |
| [`gradient_fd`](#gradient_fd) | Finds the slopes of a rule with several inputs, at one point. |
| [`gradient_richardson`](#gradient_richardson) | Finds the slopes of a rule with several inputs, at one point, with a smaller error than `gradient_fd`. |
| [`derivative_richardson`](#derivative_richardson) | Finds the slope of a rule with one input, at one point, with a small error. |
| [`jacobian_fd`](#jacobian_fd) | Finds the table of slopes of a rule that gives several results, at one point. |
| [`hessian_fd`](#hessian_fd) | Finds the table of second slopes of a rule with several inputs, at one point. |
| [`cholesky_factor`](#cholesky_factor) | Splits a symmetric matrix into a triangle that you can reuse. |
| [`cholesky_solve`](#cholesky_solve) | Solves a set of equations that has a symmetric matrix, after you have split the matrix. |
| [`cholesky_logdet`](#cholesky_logdet) | Gives the logarithm of the determinant of a matrix that you split. |
| [`cholesky_inverse`](#cholesky_inverse) | Gives the inverse of a matrix that you split. |
| [`cholesky_rank1_update`](#cholesky_rank1_update) | Updates a factor when you add one outer product to the matrix. |
| [`nnls`](#nnls) | Finds the best fit of a linear model when every unknown must be at least 0. |
| [`nnls_weighted`](#nnls_weighted) | Finds the same fit when each row has its own error. |
| [`bounded_least_squares`](#bounded_least_squares) | Finds the best fit of a linear model when each unknown stays between a lower and an upper bound. |
| [`nnls_covariance`](#nnls_covariance) | Gives the covariance of the free unknowns of a non-negative fit. |
| [`nnls_with_sum_constraint`](#nnls_with_sum_constraint) | Finds the non-negative fit when the unknowns must add up to a given total. |
| [`nnls_work_len`](#nnls_work_len) | Tells you how many spare numbers the non-negative fits need. |

### `golden`

- **In plain words:** Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search.

- **Call:** `golden(f, a, b, options)`. The single precision call is `golden_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `code ref: number to number` | input units to output units | Your rule. It takes one number and gives one number. | Gives a number for each input. |
  | `a` | `number` | input units | First start point or limit. | Finite. Must differ from `b`. |
  | `b` | `number` | input units | Second start point or limit. | Finite. Must differ from `a`. |
  | `options` | `hash ref or `undef`` | see Number types | Search settings. `undef` selects the defaults. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |

- **Result:** Hash ref: `x` (best input), `value` (its value), `lo`, `hi` (the last interval), `iterations`, `evaluations` (counts) and `stop` (the reason, a number: 0 tolerance, 1 gradient, 2 small step, 3 no progress).

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `a` or `b` is not finite, `a` equals `b`, or an option is not valid. Give two different finite limits and valid options.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: Both first values are not finite numbers. Start where the rule is defined.
  - `Math::RiceMath::OptimSmall::Error::IterationLimit`: The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(golden);
  my $f = sub { ( $_[0] - 2 )**2 };
  my $r = golden( $f, 0, 5 );
  printf "x = %.4f, stop = %d\n", $r->{x}, $r->{stop};
  ```

  Printed result:

  ```text
  x = 2.0000, stop = 0
  ```

- **Method:** It cuts the interval by the golden ratio at each step, and keeps the part that holds the lower point.

### `bracket_min`

- **In plain words:** Finds an interval that surely holds a valley, when you only know two start points. Use it before `golden` or `brent_min` when you do not know where to search.

- **Call:** `bracket_min(f, a, b, options)`. The single precision call is `bracket_min_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `code ref: number to number` | input units to output units | Your rule. It takes one number and gives one number. | Gives a number for each input. |
  | `a` | `number` | input units | First start point or limit. | Finite. Must differ from `b`. |
  | `b` | `number` | input units | Second start point or limit. | Finite. Must differ from `a`. |
  | `options` | `hash ref or `undef`` | see Number types | Search settings. `undef` selects the defaults. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |

- **Result:** Hash ref: `a`, `b`, `c` (three points), `fa`, `fb`, `fc` (their values) and `evaluations` (a count). `fb` is not above `fa` and `fc`.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `a` or `b` is not finite, `a` equals `b`, or an option is not valid. Give two different finite start points.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: `f(a)` is not a finite number. Start where the rule is defined.
  - `Math::RiceMath::OptimSmall::Error::IterationLimit`: The search used all `max_evals` calls, for example when the curve only goes down. Start elsewhere, or raise `max_evals`.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(bracket_min);
  my $f = sub { ( $_[0] - 2 )**2 };
  my $r = bracket_min( $f, 0, 0.1 );
  printf "a = %.4f, b = %.4f, c = %.4f\n", $r->{a}, $r->{b}, $r->{c};
  ```

  Printed result:

  ```text
  a = 0.9472, b = 1.6326, c = 2.7416
  ```

- **Method:** It walks downhill with steps that grow by the golden ratio, until the curve goes up again.

### `brent_min`

- **In plain words:** Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth.

- **Call:** `brent_min(f, a, b, options)`. The single precision call is `brent_min_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `code ref: number to number` | input units to output units | Your rule. It takes one number and gives one number. | Gives a number for each input. |
  | `a` | `number` | input units | First start point or limit. | Finite. Must differ from `b`. |
  | `b` | `number` | input units | Second start point or limit. | Finite. Must differ from `a`. |
  | `options` | `hash ref or `undef`` | see Number types | Search settings. `undef` selects the defaults. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |

- **Result:** Hash ref: `x` (best input), `value` (its value), `lo`, `hi` (the last interval), `iterations`, `evaluations` (counts) and `stop` (the reason, a number: 0 tolerance, 1 gradient, 2 small step, 3 no progress).

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `a` or `b` is not finite, `a` equals `b`, or an option is not valid. Give two different finite limits and valid options.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: The first value is not a finite number. Start where the rule is defined.
  - `Math::RiceMath::OptimSmall::Error::IterationLimit`: The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(brent_min);
  my $f = sub { ( $_[0] - 1 )**2 };
  my $r = brent_min( $f, -3, 3 );
  printf "x = %.4f, stop = %d\n", $r->{x}, $r->{stop};
  ```

  Printed result:

  ```text
  x = 1.0000, stop = 0
  ```

- **Method:** It fits a parabola through the best points and jumps to its lowest point. When the jump is not good, it takes a golden-ratio step.

### `nelder_mead`

- **In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules.

- **Call:** `nelder_mead(f, x, options, work)`. The single precision call is `nelder_mead_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `code ref: array ref to number` | input list to output units | Your rule. It takes the list of inputs and gives one number. | Gives a number for each input. |
  | `x` | `array ref` | input units | The start point. The best point replaces it. | At least 1 number. Each finite. |
  | `options` | `hash ref or `undef`` | see Number types | Search settings. `undef` selects the defaults. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |
  | `work` | `array ref` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** Hash ref: `value` (the best value), `iterations`, `evaluations`, `jacobians` (counts), `stop` (the reason, a number) and `x` (the best point, also written into the array that you gave).

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `x` is empty or holds a number that is not finite, an option is not valid, or `work` is too short. Correct the input that the message names.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: The value at the start is not finite. Start where the rule is defined.
  - `Math::RiceMath::OptimSmall::Error::IterationLimit`: The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(nelder_mead nelder_mead_work_len);
  my $f = sub { ( $_[0][0] - 1 )**2 + ( $_[0][1] + 2 )**2 };
  my @x    = ( 0, 0 );
  my @work = (0) x nelder_mead_work_len(2);
  my $m = nelder_mead( $f, \@x, undef, \@work );
  printf "x = %.3f %.3f, stop = %d\n", @x, $m->{stop};
  ```

  Printed result:

  ```text
  x = 1.000 -2.000, stop = 0
  ```

- **Method:** It moves a small shape of n+1 points (a simplex) downhill by reflection, expansion, contraction and shrink.

### `nelder_mead_bounded`

- **In plain words:** Finds the inputs that give the lowest value, when each input must stay between a lower and an upper bound. Use it when your rule is rough or noisy and the inputs have limits.

- **Call:** `nelder_mead_bounded(f, x, lower, upper, options, work)`. The single precision call is `nelder_mead_bounded_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `code ref: array ref to number` | input list to output units | Your rule. It takes the list of inputs and gives one number. | Gives a number for each input. |
  | `x` | `array ref` | input units | The start point. The best point replaces it. | At least 1 number. Each finite. |
  | `lower` | `array ref` | input units | Lower bound of each input. | Same length as `x`. |
  | `upper` | `array ref` | input units | Upper bound of each input. | Same length as `x`. |
  | `options` | `hash ref or `undef`` | see Number types | Search settings. `undef` selects the defaults. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |
  | `work` | `array ref` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** Hash ref: `value` (the best value), `iterations`, `evaluations`, `jacobians` (counts), `stop` (the reason, a number) and `x` (the best point, also written into the array that you gave).

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: As for the unbounded function. Also a bound is not finite, `lower` is above `upper`, or `x` is outside the box.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: The value at the start is not finite.
  - `Math::RiceMath::OptimSmall::Error::IterationLimit`: The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(nelder_mead_bounded nelder_mead_work_len);
  my $f = sub { ( $_[0][0] - 1 )**2 + ( $_[0][1] + 2 )**2 };
  my @x     = ( 2, -0.5 );
  my @lower = ( 1.5, -1 );
  my @upper = ( 3, 0 );
  my @work  = (0) x nelder_mead_work_len(2);
  my $m = nelder_mead_bounded( $f, \@x, \@lower, \@upper, undef, \@work );
  printf "x = %.2f %.2f, stop = %d\n", @x, $m->{stop};
  ```

  Printed result:

  ```text
  x = 1.50 -1.00, stop = 0
  ```

- **Method:** It is the Nelder-Mead method, and each trial point is kept inside the box.

### `nelder_mead_work_len`

- **In plain words:** Tells you how many spare numbers `nelder_mead` needs. Call it before you make the `work` list.

- **Call:** `nelder_mead_work_len(n)`. The single precision call is `nelder_mead_work_len_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `whole number` | count | The number of inputs. | At least 1. |

- **Result:** A whole number: the length of `work`, a count of numbers.

- **Errors:**
  - This function gives no error.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(nelder_mead_work_len);
  print "work length = ", nelder_mead_work_len(2), "\n";
  ```

  Printed result:

  ```text
  work length = 15
  ```

- **Method:** It adds the sizes of the points of the simplex, their values, the centre and two trial points.

### `powell`

- **In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth.

- **Call:** `powell(f, x, options, work)`. The single precision call is `powell_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `code ref: array ref to number` | input list to output units | Your rule. It takes the list of inputs and gives one number. | Gives a number for each input. |
  | `x` | `array ref` | input units | The start point. The best point replaces it. | At least 1 number. Each finite. |
  | `options` | `hash ref or `undef`` | see Number types | Search settings. `undef` selects the defaults. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |
  | `work` | `array ref` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** Hash ref: `value` (the best value), `iterations`, `evaluations`, `jacobians` (counts), `stop` (the reason, a number) and `x` (the best point, also written into the array that you gave).

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `x` is empty or holds a number that is not finite, an option is not valid, or `work` is too short. Correct the input that the message names.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: The value at the start is not finite. Start where the rule is defined.
  - `Math::RiceMath::OptimSmall::Error::IterationLimit`: The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(powell powell_work_len);
  my $f = sub { ( $_[0][0] - 1 )**2 + ( $_[0][1] + 2 )**2 };
  my @x    = ( 0, 0 );
  my @work = (0) x powell_work_len(2);
  my $m = powell( $f, \@x, undef, \@work );
  printf "x = %.3f %.3f, stop = %d\n", @x, $m->{stop};
  ```

  Printed result:

  ```text
  x = 1.000 -2.000, stop = 0
  ```

- **Method:** It searches for the lowest point along one direction at a time, and then replaces a direction by the net move.

### `powell_bounded`

- **In plain words:** Finds the inputs that give the lowest value, when each input must stay between a lower and an upper bound. Use it when your rule is smooth and the inputs have limits.

- **Call:** `powell_bounded(f, x, lower, upper, options, work)`. The single precision call is `powell_bounded_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `code ref: array ref to number` | input list to output units | Your rule. It takes the list of inputs and gives one number. | Gives a number for each input. |
  | `x` | `array ref` | input units | The start point. The best point replaces it. | At least 1 number. Each finite. |
  | `lower` | `array ref` | input units | Lower bound of each input. | Same length as `x`. |
  | `upper` | `array ref` | input units | Upper bound of each input. | Same length as `x`. |
  | `options` | `hash ref or `undef`` | see Number types | Search settings. `undef` selects the defaults. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |
  | `work` | `array ref` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** Hash ref: `value` (the best value), `iterations`, `evaluations`, `jacobians` (counts), `stop` (the reason, a number) and `x` (the best point, also written into the array that you gave).

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: As for the unbounded function. Also a bound is not finite, `lower` is above `upper`, or `x` is outside the box.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: The value at the start is not finite.
  - `Math::RiceMath::OptimSmall::Error::IterationLimit`: The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(powell_bounded powell_work_len);
  my $f = sub { ( $_[0][0] - 1 )**2 + ( $_[0][1] + 2 )**2 };
  my @x     = ( 0.25, 0 );
  my @lower = ( 0, -3 );
  my @upper = ( 0.5, 3 );
  my @work  = (0) x powell_work_len(2);
  my $m = powell_bounded( $f, \@x, \@lower, \@upper, undef, \@work );
  printf "x = %.2f %.2f, stop = %d\n", @x, $m->{stop};
  ```

  Printed result:

  ```text
  x = 0.50 -2.00, stop = 0
  ```

- **Method:** It is the Powell method, and each line search is kept inside the box.

### `powell_work_len`

- **In plain words:** Tells you how many spare numbers `powell` needs. Call it before you make the `work` list.

- **Call:** `powell_work_len(n)`. The single precision call is `powell_work_len_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `whole number` | count | The number of inputs. | At least 1. |

- **Result:** A whole number: the length of `work`, a count of numbers.

- **Errors:**
  - This function gives no error.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(powell_work_len);
  print "work length = ", powell_work_len(2), "\n";
  ```

  Printed result:

  ```text
  work length = 10
  ```

- **Method:** It adds the sizes of the direction table, the start point, the new direction and a trial point.

### `bfgs`

- **In plain words:** Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. It needs far fewer calls than a method without slopes.

- **Call:** `bfgs(f, x, options, work)`. The single precision call is `bfgs_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `code ref: array ref, array ref to number` | input list to output units | Your rule. It takes the inputs and an array to fill with the slopes. It gives one number. | Gives a finite number. |
  | `x` | `array ref` | input units | The start point. The best point replaces it. | At least 1 number. Each finite. |
  | `options` | `hash ref or undef` | see Number types | Search settings. Set `gtol`: its default is 0. | Each tolerance finite and at least 0. |
  | `work` | `array ref` | none | Spare numbers. | At least the work length of the function. |

- **Result:** Hash ref: `value` (the best value), `iterations`, `evaluations`, `jacobians` (counts), `stop` (the reason, a number: 1 for a small slope, 0 for a small change) and `x` (the best point, also written into the array that you gave).

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `x` is empty or holds a number that is not finite, an option is not valid, or `work` is too short. Correct the input that the message names.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: The value at the start is not finite. Start where the rule is defined.
  - `Math::RiceMath::OptimSmall::Error::IterationLimit`: The search reached its limit, or the rule has no lowest point. Raise the limit, or check the rule.
  - An error or exception in your rule stops the search and is raised again after the C call ends. It never crosses the C call.

- **Example:**

  ```perl
  #!/usr/bin/perl
  use Math::RiceMath::OptimSmall qw(bfgs bfgs_work_len);
  my $g = sub { my ( $x, $gr ) = @_; $gr->[0] = 2 * ( $x->[0] - 1 ); $gr->[1] = 2 * ( $x->[1] + 2 ); return ( $x->[0] - 1 )**2 + ( $x->[1] + 2 )**2 };
  my @x    = ( 0, 0 );
  my @work = (0) x bfgs_work_len(2);
  my $m = bfgs( $g, \@x, { gtol => 1e-8 }, \@work );
  printf "x = %.3f %.3f, stop = %d\n", @x, $m->{stop};
  ```

  Printed result:

  ```text
  x = 1.000 -2.000, stop = 1
  ```

- **Method:** It builds an estimate of the inverse of the second slopes from the steps and the slope changes. It then steps along a line search that keeps the Wolfe conditions.

### `bfgs_fd`

- **In plain words:** Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. The library finds the slopes by central differences.

- **Call:** `bfgs_fd(f, x, options, work)`. The single precision call is `bfgs_fd_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `code ref: array ref to number` | input list to output units | Your rule. It takes the inputs and gives one number. | Gives a finite number. |
  | `x` | `array ref` | input units | The start point. The best point replaces it. | At least 1 number. Each finite. |
  | `options` | `hash ref or undef` | see Number types | Search settings. Set `gtol`: its default is 0. | Each tolerance finite and at least 0. |
  | `work` | `array ref` | none | Spare numbers. | At least the work length of the function. |

- **Result:** Hash ref: `value` (the best value), `iterations`, `evaluations`, `jacobians` (counts), `stop` (the reason, a number: 1 for a small slope, 0 for a small change) and `x` (the best point, also written into the array that you gave).

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `x` is empty or holds a number that is not finite, an option is not valid, or `work` is too short. Correct the input that the message names.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: The value at the start is not finite. Start where the rule is defined.
  - `Math::RiceMath::OptimSmall::Error::IterationLimit`: The search reached its limit, or the rule has no lowest point. Raise the limit, or check the rule.
  - An error or exception in your rule stops the search and is raised again after the C call ends. It never crosses the C call.

- **Example:**

  ```perl
  #!/usr/bin/perl
  use Math::RiceMath::OptimSmall qw(bfgs_fd bfgs_fd_work_len);
  my $f = sub { ( $_[0][0] - 1 )**2 + ( $_[0][1] + 2 )**2 };
  my @x    = ( 0, 0 );
  my @work = (0) x bfgs_fd_work_len(2);
  my $m = bfgs_fd( $f, \@x, { gtol => 1e-5 }, \@work );
  printf "x = %.3f %.3f, stop = %d\n", @x, $m->{stop};
  ```

  Printed result:

  ```text
  x = 1.000 -2.000, stop = 1
  ```

- **Method:** It is `bfgs` with slopes from central differences. `evaluations` is `jacobians` times 2 n + 1.

### `lbfgs`

- **In plain words:** Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. It keeps only the last few steps, so it needs little memory.

- **Call:** `lbfgs(f, x, history, options, work)`. The single precision call is `lbfgs_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `code ref: array ref, array ref to number` | input list to output units | Your rule. It takes the inputs and an array to fill with the slopes. It gives one number. | Gives a finite number. |
  | `x` | `array ref` | input units | The start point. The best point replaces it. | At least 1 number. Each finite. |
  | `history` | `whole number` | count | How many past steps to keep. | At least 1. |
  | `options` | `hash ref or undef` | see Number types | Search settings. Set `gtol`: its default is 0. | Each tolerance finite and at least 0. |
  | `work` | `array ref` | none | Spare numbers. | At least the work length of the function. |

- **Result:** Hash ref: `value` (the best value), `iterations`, `evaluations`, `jacobians` (counts), `stop` (the reason, a number: 1 for a small slope, 0 for a small change) and `x` (the best point, also written into the array that you gave).

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `x` is empty or holds a number that is not finite, an option is not valid, or `work` is too short. Correct the input that the message names.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: The value at the start is not finite. Start where the rule is defined.
  - `Math::RiceMath::OptimSmall::Error::IterationLimit`: The search reached its limit, or the rule has no lowest point. Raise the limit, or check the rule.
  - An error or exception in your rule stops the search and is raised again after the C call ends. It never crosses the C call.

- **Example:**

  ```perl
  #!/usr/bin/perl
  use Math::RiceMath::OptimSmall qw(lbfgs lbfgs_work_len);
  my $g = sub { my ( $x, $gr ) = @_; $gr->[0] = 2 * ( $x->[0] - 1 ); $gr->[1] = 2 * ( $x->[1] + 2 ); return ( $x->[0] - 1 )**2 + ( $x->[1] + 2 )**2 };
  my @x    = ( 0, 0 );
  my @work = (0) x lbfgs_work_len( 2, 5 );
  my $m = lbfgs( $g, \@x, 5, { gtol => 1e-8 }, \@work );
  printf "x = %.3f %.3f, stop = %d\n", @x, $m->{stop};
  ```

  Printed result:

  ```text
  x = 1.000 -2.000, stop = 1
  ```

- **Method:** It keeps the last `history` pairs of steps and slope changes, and builds the search direction from them with the two-loop recursion.

### `bfgs_work_len`

- **In plain words:** Tells you how many spare numbers `bfgs` needs. Call it before you make the `work` list.

- **Call:** `bfgs_work_len(n)`. The single precision call is `bfgs_work_len_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `whole number` | count | The number of inputs. | At least 1. |

- **Result:** A whole number: the length of `work`, a count of numbers.

- **Errors:**
  - This function gives no error.

- **Example:**

  ```perl
  #!/usr/bin/perl
  use Math::RiceMath::OptimSmall qw(bfgs_work_len);
  print "work length = ", bfgs_work_len(2), "\n";
  ```

  Printed result:

  ```text
  work length = 18
  ```

- **Method:** It is n n + 7 n.

### `bfgs_fd_work_len`

- **In plain words:** Tells you how many spare numbers `bfgs_fd` needs. Call it before you make the `work` list.

- **Call:** `bfgs_fd_work_len(n)`. The single precision call is `bfgs_fd_work_len_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `whole number` | count | The number of inputs. | At least 1. |

- **Result:** A whole number: the length of `work`, a count of numbers.

- **Errors:**
  - This function gives no error.

- **Example:**

  ```perl
  #!/usr/bin/perl
  use Math::RiceMath::OptimSmall qw(bfgs_fd_work_len);
  print "work length = ", bfgs_fd_work_len(2), "\n";
  ```

  Printed result:

  ```text
  work length = 20
  ```

- **Method:** It is n n + 8 n.

### `lbfgs_work_len`

- **In plain words:** Tells you how many spare numbers `lbfgs` needs. Call it before you make the `work` list.

- **Call:** `lbfgs_work_len(n, history)`. The single precision call is `lbfgs_work_len_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `whole number` | count | The number of inputs. | At least 1. |
  | `history` | `whole number` | count | How many past steps to keep. | At least 1. |

- **Result:** A whole number: the length of `work`, a count of numbers.

- **Errors:**
  - This function gives no error.

- **Example:**

  ```perl
  #!/usr/bin/perl
  use Math::RiceMath::OptimSmall qw(lbfgs_work_len);
  print "work length = ", lbfgs_work_len( 2, 5 ), "\n";
  ```

  Printed result:

  ```text
  work length = 42
  ```

- **Method:** It is 2 m n + 2 m + 6 n, with m the history.

### `levenberg_marquardt`

- **In plain words:** Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best.

- **Call:** `levenberg_marquardt(residual, jacobian, x, m, options, work)`. The single precision call is `levenberg_marquardt_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `residual` | `code ref: `($x, $r)`` | residual units | Your rule. It writes the `m` residuals for the model values in `$x` into `$r`. | Writes `m` finite numbers. |
  | `jacobian` | `code ref: `($x, $j)`` | residual units per input unit | Your rule. It writes the `m` by `n` table of slopes into `$j`, row by row. | Writes `m` times `n` numbers. |
  | `x` | `array ref` | input units | The start values of the model. The best values replace them. | At least 1 number. Each finite. |
  | `m` | `whole number` | count | The number of residuals. | At least the length of `x`. |
  | `options` | `hash ref or `undef`` | see Number types | Search settings. `undef` selects the defaults. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |
  | `work` | `array ref` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** Hash ref: `value` (the best value), `iterations`, `evaluations`, `jacobians` (counts), `stop` (the reason, a number) and `x` (the best point, also written into the array that you gave).

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `x` is empty or holds a number that is not finite, `m` is less than the length of `x`, an option is not valid, or `work` is too short. Correct the input that the message names.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: The first residuals are not finite. Start where the model is defined.
  - `Math::RiceMath::OptimSmall::Error::IterationLimit`: The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(levenberg_marquardt lm_work_len);
  my @t = ( 0, 1, 2, 3 );
  my @y = ( 1, 3, 5, 7 );
  my $residual = sub {
      my ( $p, $r ) = @_;
      $r->[$_] = $p->[0] * $t[$_] + $p->[1] - $y[$_] for 0 .. 3;
      return;
  };
  my $jacobian = sub {
      my ( $p, $j ) = @_;
      @{$j}[ 2 * $_, 2 * $_ + 1 ] = ( $t[$_], 1 ) for 0 .. 3;
      return;
  };
  my @p    = ( 0, 0 );
  my @work = (0) x lm_work_len( 4, 2 );
  my $m    = levenberg_marquardt( $residual, $jacobian, \@p, 4, undef, \@work );
  printf "slope = %.4f, offset = %.4f, cost < 1e-12: %s\n", @p, $m->{value} < 1e-12 ? 'true' : 'false';
  ```

  Printed result:

  ```text
  slope = 2.0000, offset = 1.0000, cost < 1e-12: true
  ```

- **Method:** It takes steps that blend the Gauss-Newton step and the steepest descent step, and it solves each step with a Cholesky factorization.

### `levenberg_marquardt_fd`

- **In plain words:** Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write.

- **Call:** `levenberg_marquardt_fd(residual, x, m, options, work)`. The single precision call is `levenberg_marquardt_fd_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `residual` | `code ref: `($x, $r)`` | residual units | Your rule. It writes the `m` residuals into `$r`. The library may call it near the edge of the allowed values. | Writes `m` finite numbers. |
  | `x` | `array ref` | input units | The start values of the model. The best values replace them. | At least 1 number. Each finite. |
  | `m` | `whole number` | count | The number of residuals. | At least the length of `x`. |
  | `options` | `hash ref or `undef`` | see Number types | Search settings. `undef` selects the defaults. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |
  | `work` | `array ref` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** Hash ref: `value` (the best value), `iterations`, `evaluations`, `jacobians` (counts), `stop` (the reason, a number) and `x` (the best point, also written into the array that you gave).

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `x` is empty or holds a number that is not finite, `m` is less than the length of `x`, an option is not valid, or `work` is too short. Correct the input that the message names.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: A residual is not finite. Start where the model is defined.
  - `Math::RiceMath::OptimSmall::Error::IterationLimit`: The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(levenberg_marquardt_fd lm_work_len);
  my @t = ( 0, 1, 2, 3 );
  my @y = ( 1, 3, 5, 7 );
  my $residual = sub {
      my ( $p, $r ) = @_;
      $r->[$_] = $p->[0] * $t[$_] + $p->[1] - $y[$_] for 0 .. 3;
      return;
  };
  my @p    = ( 0, 0 );
  my @work = (0) x lm_work_len( 4, 2 );
  my $m    = levenberg_marquardt_fd( $residual, \@p, 4, undef, \@work );
  printf "slope = %.4f, offset = %.4f, cost < 1e-12: %s\n", @p, $m->{value} < 1e-12 ? 'true' : 'false';
  ```

  Printed result:

  ```text
  slope = 2.0000, offset = 1.0000, cost < 1e-12: true
  ```

- **Method:** It is the same method as `levenberg_marquardt`, with slopes from forward finite differences.

### `levenberg_marquardt_weighted`

- **In plain words:** Fits a model to your measurements, when some measurements are more sure than others. Give a weight to each measurement. A larger weight gives it more effect.

- **Call:** `levenberg_marquardt_weighted(residual, jacobian, weights, x, m, options, work)`. The single precision call is `levenberg_marquardt_weighted_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `residual` | `code ref: `($x, $r)`` | residual units | Your rule. It writes the `m` residuals for the model values in `$x` into `$r`. | Writes `m` finite numbers. |
  | `jacobian` | `code ref: `($x, $j)`` | residual units per input unit | Your rule. It writes the `m` by `n` table of slopes into `$j`, row by row. | Writes `m` times `n` numbers. |
  | `weights` | `array ref` | none | One weight for each residual. | `m` numbers. Finite, above 0. |
  | `x` | `array ref` | input units | The start values of the model. The best values replace them. | At least 1 number. Each finite. |
  | `m` | `whole number` | count | The number of residuals. | At least the length of `x`. |
  | `options` | `hash ref or `undef`` | see Number types | Search settings. `undef` selects the defaults. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |
  | `work` | `array ref` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** Hash ref: `value` (the best value), `iterations`, `evaluations`, `jacobians` (counts), `stop` (the reason, a number) and `x` (the best point, also written into the array that you gave).

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `x` is empty or holds a number that is not finite, `m` is less than the length of `x`, an option is not valid, or `work` is too short. Correct the input that the message names.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: The first residuals are not finite.
  - `Math::RiceMath::OptimSmall::Error::IterationLimit`: The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(levenberg_marquardt_weighted lm_work_len);
  my @t = ( 0, 1, 2, 3 );
  my @y = ( 1, 3, 5, 7 );
  my $residual = sub {
      my ( $p, $r ) = @_;
      $r->[$_] = $p->[0] * $t[$_] + $p->[1] - $y[$_] for 0 .. 3;
      return;
  };
  my $jacobian = sub {
      my ( $p, $j ) = @_;
      @{$j}[ 2 * $_, 2 * $_ + 1 ] = ( $t[$_], 1 ) for 0 .. 3;
      return;
  };
  my @weights = ( 1, 1, 1, 0.5 );
  my @p    = ( 0, 0 );
  my @work = (0) x lm_work_len( 4, 2 );
  my $m    = levenberg_marquardt_weighted( $residual, $jacobian, \@weights, \@p, 4, undef, \@work );
  printf "slope = %.4f, offset = %.4f, cost < 1e-12: %s\n", @p, $m->{value} < 1e-12 ? 'true' : 'false';
  ```

  Printed result:

  ```text
  slope = 2.0000, offset = 1.0000, cost < 1e-12: true
  ```

- **Method:** It is the same method as `levenberg_marquardt`, and each residual is scaled by the square root of its weight.

### `levenberg_marquardt_robust`

- **In plain words:** Fits a model to your measurements, when a few measurements may be far wrong. A loss rule reduces the effect of those measurements.

- **Call:** `levenberg_marquardt_robust(residual, jacobian, loss, f_scale, x, m, options, work)`. The single precision call is `levenberg_marquardt_robust_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `residual` | `code ref: `($x, $r)`` | residual units | Your rule. It writes the `m` residuals for the model values in `$x` into `$r`. | Writes `m` finite numbers. |
  | `jacobian` | `code ref: `($x, $j)`` | residual units per input unit | Your rule. It writes the `m` by `n` table of slopes into `$j`, row by row. | Writes `m` times `n` numbers. |
  | `loss` | `whole number` | none | The loss rule: 0 linear, 1 soft L1, 2 Huber, 3 Cauchy, 4 arctan. | A rule from the list. |
  | `f_scale` | `number` | residual units | The size of a residual that you accept as normal. | Finite, above 0. |
  | `x` | `array ref` | input units | The start values of the model. The best values replace them. | At least 1 number. Each finite. |
  | `m` | `whole number` | count | The number of residuals. | At least the length of `x`. |
  | `options` | `hash ref or `undef`` | see Number types | Search settings. `undef` selects the defaults. | Each tolerance finite and at least 0. `max_iter` and `max_evals` at least 1. |
  | `work` | `array ref` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** Hash ref: `value` (the best value), `iterations`, `evaluations`, `jacobians` (counts), `stop` (the reason, a number) and `x` (the best point, also written into the array that you gave).

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `x` is empty or holds a number that is not finite, `m` is less than the length of `x`, an option is not valid, or `work` is too short. Correct the input that the message names.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: The first residuals are not finite.
  - `Math::RiceMath::OptimSmall::Error::IterationLimit`: The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(levenberg_marquardt_robust lm_robust_work_len);
  my @t = ( 0, 1, 2, 3 );
  my @y = ( 1, 3, 5, 7 );
  my $residual = sub {
      my ( $p, $r ) = @_;
      $r->[$_] = $p->[0] * $t[$_] + $p->[1] - $y[$_] for 0 .. 3;
      return;
  };
  my $jacobian = sub {
      my ( $p, $j ) = @_;
      @{$j}[ 2 * $_, 2 * $_ + 1 ] = ( $t[$_], 1 ) for 0 .. 3;
      return;
  };
  my @p    = ( 0, 0 );
  my @work = (0) x lm_robust_work_len( 4, 2 );
  my $m    = levenberg_marquardt_robust( $residual, $jacobian, 2, 1, \@p, 4, undef, \@work );
  printf "slope = %.4f, offset = %.4f, cost < 1e-12: %s\n", @p, $m->{value} < 1e-12 ? 'true' : 'false';
  ```

  Printed result:

  ```text
  slope = 2.0000, offset = 1.0000, cost < 1e-12: true
  ```

- **Method:** It is the same method as `levenberg_marquardt`, with a loss rule that reduces the pull of residuals that are far too large.

### `lm_work_len`

- **In plain words:** Tells you how many spare numbers the two fitting functions need. Call it before you make the `work` list.

- **Call:** `lm_work_len(m, n)`. The single precision call is `lm_work_len_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `whole number` | count | The number of residuals. | At least the length of `x`. |
  | `n` | `whole number` | count | The number of inputs. | At least 1. |

- **Result:** A whole number: the length of `work`, a count of numbers.

- **Errors:**
  - This function gives no error.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(lm_work_len);
  print "work length = ", lm_work_len( 4, 2 ), "\n";
  ```

  Printed result:

  ```text
  work length = 30
  ```

- **Method:** It adds the sizes of the table of slopes, the residuals, and the small tables of the step.

### `lm_robust_work_len`

- **In plain words:** Tells you how many spare numbers `levenberg_marquardt_robust` needs. Call it before you make the `work` list.

- **Call:** `lm_robust_work_len(m, n)`. The single precision call is `lm_robust_work_len_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `whole number` | count | The number of residuals. | At least the length of `x`. |
  | `n` | `whole number` | count | The number of inputs. | At least 1. |

- **Result:** A whole number: the length of `work` for the robust function, a count of numbers.

- **Errors:**
  - This function gives no error.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(lm_robust_work_len);
  print "work length = ", lm_robust_work_len( 4, 2 ), "\n";
  ```

  Printed result:

  ```text
  work length = 40
  ```

- **Method:** It adds the work length of the plain fit and the extra residual copies that the loss rule needs.

### `covariance`

- **In plain words:** Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values.

- **Call:** `covariance(jac, m, n, cost, cov, work)`. The single precision call is `covariance_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `jac` | `array ref` | residual units per input unit | The table of slopes at the fitted values, `m` rows and `n` columns, row by row. | At least `m` times `n` numbers. |
  | `m` | `whole number` | count | The number of residuals. | More than `n`. |
  | `n` | `whole number` | count | The number of model values. | At least 1. |
  | `cost` | `number` | squared residual units | Half the sum of the squared residuals. | Finite, at least 0. |
  | `cov` | `array ref` | squared units of the model values | The output covariance table. | At least `n` times `n` places. |
  | `work` | `array ref` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** `undef`. The output array holds the answer.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `n` is 0, `m` is not more than `n`, a list is too short, or `cost` is not finite or is below 0. Correct the input that the message names.
  - `Math::RiceMath::OptimSmall::Error::NotPositiveDefinite`: The slope table is singular, for example a column is all zeros. Change the model so that each value has an effect.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(covariance);
  my @jac  = ( 0, 1, 1, 1, 2, 1, 3, 1 );
  my @cov  = (0) x 4;
  my @work = (0) x 6;
  covariance( \@jac, 4, 2, 0.1, \@cov, \@work );
  printf "cov = %.4f %.4f %.4f\n", @cov[ 0, 1, 3 ];
  ```

  Printed result:

  ```text
  cov = 0.0200 -0.0300 0.0700
  ```

- **Method:** It inverts the product of the slope table with itself, by Cholesky factorization, and scales it by the residual variance.

### `covariance_unscaled`

- **In plain words:** Gives the covariance table without the scale of the residuals. Use it when you know the size of the measurement error.

- **Call:** `covariance_unscaled(jac, m, n, cov, work)`. The single precision call is `covariance_unscaled_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `jac` | `array ref` | residual units per input unit | The table of slopes at the fitted values, `m` rows and `n` columns, row by row. | At least `m` times `n` numbers. |
  | `m` | `whole number` | count | The number of residuals. | More than `n`. |
  | `n` | `whole number` | count | The number of model values. | At least 1. |
  | `cov` | `array ref` | squared units of the model values | The output covariance table. | At least `n` times `n` places. |
  | `work` | `array ref` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** `undef`. The output array holds the answer.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `n` is 0, `m` is not more than `n`, or a list is too short.
  - `Math::RiceMath::OptimSmall::Error::NotPositiveDefinite`: The slope table is singular. Change the model so that each value has an effect.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(covariance_unscaled);
  my @jac  = ( 0, 1, 1, 1, 2, 1, 3, 1 );
  my @cov  = (0) x 4;
  my @work = (0) x 6;
  covariance_unscaled( \@jac, 4, 2, \@cov, \@work );
  printf "cov = %.4f %.4f %.4f\n", @cov[ 0, 1, 3 ];
  ```

  Printed result:

  ```text
  cov = 0.2000 -0.3000 0.7000
  ```

- **Method:** It inverts the product of the slope table with itself, by Cholesky factorization, and does not scale it.

### `standard_errors`

- **In plain words:** Gives the error bar of each fitted value from the covariance table.

- **Call:** `standard_errors(cov, n, se)`. The single precision call is `standard_errors_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `cov` | `array ref` | squared units of the model values | The covariance table, row by row. | At least `n` times `n` numbers. |
  | `n` | `whole number` | count | The number of model values. | At least 1. |
  | `se` | `array ref` | units of the model values | The output list of error bars. | At least `n` places. |

- **Result:** `undef`. The output array holds the answer.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `n` is 0, or a list is too short.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(standard_errors);
  my @cov = ( 0.02, -0.03, -0.03, 0.07 );
  my @se  = (0) x 2;
  standard_errors( \@cov, 2, \@se );
  printf "se = %.4f %.4f\n", @se;
  ```

  Printed result:

  ```text
  se = 0.1414 0.2646
  ```

- **Method:** It takes the square root of each diagonal number of the covariance table.

### `correlation`

- **In plain words:** Tells how strongly two fitted values move together, on a scale from -1 to 1.

- **Call:** `correlation(cov, n, corr)`. The single precision call is `correlation_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `cov` | `array ref` | squared units of the model values | The covariance table, row by row. | At least `n` times `n` numbers. |
  | `n` | `whole number` | count | The number of model values. | At least 1. |
  | `corr` | `array ref` | none | The output correlation table, row by row. | At least `n` times `n` places. |

- **Result:** `undef`. The output array holds the answer.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `n` is 0, a list is too short, or a diagonal number of `cov` is not above 0.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(correlation);
  my @cov  = ( 0.02, -0.03, -0.03, 0.07 );
  my @corr = (0) x 4;
  correlation( \@cov, 2, \@corr );
  printf "corr = %.4f %.4f\n", @corr[ 0, 1 ];
  ```

  Printed result:

  ```text
  corr = 1.0000 -0.8018
  ```

- **Method:** It divides each covariance number by the product of the two error bars.

### `gradient_fd`

- **In plain words:** Finds the slopes of a rule with several inputs, at one point. Use it to check a slope or to feed a method that needs slopes.

- **Call:** `gradient_fd(f, x, g)`. The single precision call is `gradient_fd_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `code ref: array ref to number` | input list to output units | Your rule. It takes the list of inputs and gives one number. | Gives a number for each input. |
  | `x` | `array ref` | input units | The point. The function restores it at the end. | At least 1 number. Each finite. |
  | `g` | `array ref` | output units per input unit | The output list of slopes. | At least as many places as `x`. |

- **Result:** A whole number: the number of evaluations, a count. The slopes are in `@g`.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `x` is empty or holds a number that is not finite, or an output list is too short. Correct the input that the message names.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: A value of `f` is not finite. Use points where the rule is defined.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(gradient_fd);
  my $f = sub { $_[0][0]**2 + 3 * $_[0][1] };
  my @x = ( 1, 2 );
  my @g = (0) x 2;
  my $n = gradient_fd( $f, \@x, \@g );
  printf "g = %.3f %.3f, evaluations = %d\n", @g, $n;
  ```

  Printed result:

  ```text
  g = 2.000 3.000, evaluations = 4
  ```

- **Method:** It uses central finite differences with a step of about the cube root of the machine precision times the input.

### `gradient_richardson`

- **In plain words:** Finds the slopes of a rule with several inputs, at one point, with a smaller error than `gradient_fd`. It uses more calls of your rule.

- **Call:** `gradient_richardson(f, x, g)`. The single precision call is `gradient_richardson_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `code ref: array ref to number` | input list to output units | Your rule. It takes the list of inputs and gives one number. | Gives a number for each input. |
  | `x` | `array ref` | input units | The point. The function restores it at the end. | At least 1 number. Each finite. |
  | `g` | `array ref` | output units per input unit | The output list of slopes. | At least as many places as `x`. |

- **Result:** A whole number: the number of evaluations, a count. The slopes are in `@g`.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `x` is empty or holds a number that is not finite, or an output list is too short. Correct the input that the message names.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: A value of `f` is not finite. Use points where the rule is defined.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(gradient_richardson);
  my $f = sub { $_[0][0]**2 + 3 * $_[0][1] };
  my @x = ( 1, 2 );
  my @g = (0) x 2;
  my $n = gradient_richardson( $f, \@x, \@g );
  printf "g = %.3f %.3f, evaluations = %d\n", @g, $n;
  ```

  Printed result:

  ```text
  g = 2.000 3.000, evaluations = 8
  ```

- **Method:** It uses central finite differences at two step sizes and combines them by Richardson extrapolation.

### `derivative_richardson`

- **In plain words:** Finds the slope of a rule with one input, at one point, with a small error.

- **Call:** `derivative_richardson(f, x)`. The single precision call is `derivative_richardson_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `code ref: number to number` | input units to output units | Your rule. It takes one number and gives one number. | Gives a number for each input. |
  | `x` | `number` | input units | The point. | Finite. |

- **Result:** Hash ref: `value` (the slope) and `evaluations` (a count).

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `x` is not finite.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: A value of `f` is not finite. Use a point where the rule is defined.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(derivative_richardson);
  my $r = derivative_richardson( sub { $_[0]**3 }, 2 );
  printf "derivative = %.4f, evaluations = %d\n", $r->{value}, $r->{evaluations};
  ```

  Printed result:

  ```text
  derivative = 12.0000, evaluations = 4
  ```

- **Method:** It uses central finite differences at several step sizes and combines them by Richardson extrapolation.

### `jacobian_fd`

- **In plain words:** Finds the table of slopes of a rule that gives several results, at one point. Use it to find slopes for a fit when you cannot write them.

- **Call:** `jacobian_fd(f, x, r0, jac, work)`. The single precision call is `jacobian_fd_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `code ref: `($x, $r)`` | input list to result list | Your rule. It writes a list of results into `r`. | Works a little to each side of `x`. |
  | `x` | `array ref` | input units | The point. The function restores it at the end. | At least 1 number. Each finite. |
  | `r0` | `array ref` | result units | The results of `f` at `x`. | Not empty. Up to date. |
  | `jac` | `array ref` | result units per input unit | The output table of slopes, row by row. | At least `m` times `n` places. |
  | `work` | `array ref` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** A whole number: the number of evaluations (one for each input). The table is in `@jac`.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `x` is empty or holds a number that is not finite, `r0` is empty, or `jac` or `work` is too short.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: A result of `f` is not finite.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(jacobian_fd);
  my $f = sub { @{ $_[1] }[ 0, 1 ] = ( $_[0][0]**2 + $_[0][1], $_[0][0] * $_[0][1] ); return; };
  my @x    = ( 1, 2 );
  my @r0   = ( 3, 2 );
  my @jac  = (0) x 4;
  my @work = (0) x 2;
  my $n = jacobian_fd( $f, \@x, \@r0, \@jac, \@work );
  printf "jac = %.3f %.3f %.3f %.3f, evaluations = %d\n", @jac, $n;
  ```

  Printed result:

  ```text
  jac = 2.000 1.000 2.000 1.000, evaluations = 2
  ```

- **Method:** It uses forward finite differences with a step of about the square root of the machine precision times the input.

### `hessian_fd`

- **In plain words:** Finds the table of second slopes of a rule with several inputs, at one point. Use it to see how curved the rule is.

- **Call:** `hessian_fd(f, x, hess)`. The single precision call is `hessian_fd_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `code ref: array ref to number` | input list to output units | Your rule. It takes the list of inputs and gives one number. | Gives a number for each input. |
  | `x` | `array ref` | input units | The point. The function restores it at the end. | At least 1 number. Each finite. |
  | `hess` | `array ref` | output units per squared input unit | The output table of second slopes. | At least `n` times `n` places. |

- **Result:** A whole number: the number of evaluations, a count. The table is in `@hess`.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `x` is empty or holds a number that is not finite, or an output list is too short. Correct the input that the message names.
  - `Math::RiceMath::OptimSmall::Error::NonFiniteValue`: A value of `f` is not finite.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(hessian_fd);
  my $f = sub { $_[0][0]**2 + $_[0][0] * $_[0][1] + $_[0][1]**2 };
  my @x = ( 1, 2 );
  my @h = (0) x 4;
  my $n = hessian_fd( $f, \@x, \@h );
  printf "h = %.2f %.2f %.2f %.2f, evaluations = %d\n", @h, $n;
  ```

  Printed result:

  ```text
  h = 2.00 1.00 1.00 2.00, evaluations = 9
  ```

- **Method:** It uses central finite differences of the values of `f`, for each pair of inputs.

### `cholesky_factor`

- **In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.

- **Call:** `cholesky_factor(a, n)`. The single precision call is `cholesky_factor_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `array ref` | matrix units | The matrix, row by row. The lower triangle is replaced by the factor. | At least `n` times `n` numbers. Only the lower triangle counts. |
  | `n` | `whole number` | count | The size of the matrix. | At least 1. |

- **Result:** `undef`. The output array holds the answer.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `n` is 0, or `a` is too short.
  - `Math::RiceMath::OptimSmall::Error::NotPositiveDefinite`: The matrix is not positive definite: a pivot is not above zero, or is not a number. Some columns of `a` may then be changed.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(cholesky_factor);
  my @a = ( 4, 2, 2, 3 );
  cholesky_factor( \@a, 2 );
  printf "l = %.4f %.4f %.4f\n", @a[ 0, 2, 3 ];
  ```

  Printed result:

  ```text
  l = 2.0000 1.0000 1.4142
  ```

- **Method:** It writes the matrix A as L times the mirror of L, column by column.

### `cholesky_solve`

- **In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.

- **Call:** `cholesky_solve(l, n, b)`. The single precision call is `cholesky_solve_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `l` | `array ref` | matrix units | The factor from `cholesky_factor`, row by row. | At least `n` times `n` numbers. |
  | `n` | `whole number` | count | The size of the matrix. | At least 1. |
  | `b` | `array ref` | units of the right side | The right-hand side. The answer replaces it. | At least `n` numbers. |

- **Result:** `undef`. The answer is in `@b`. Its units are the units of `b` divided by the units of the matrix.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `n` is 0, or `l` or `b` is too short. `b` is not changed. The function does not check that the factor is good.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(cholesky_factor cholesky_solve);
  my @a = ( 4, 2, 2, 3 );
  cholesky_factor( \@a, 2 );
  my @b = ( 2, 1 );
  cholesky_solve( \@a, 2, \@b );
  printf "b = %.4f %.4f\n", @b;
  ```

  Printed result:

  ```text
  b = 0.5000 0.0000
  ```

- **Method:** It solves with the triangle forward, and then with its mirror backward.

### `cholesky_logdet`

- **In plain words:** Gives the logarithm of the determinant of a matrix that you split. Use it for likelihood values.

- **Call:** `cholesky_logdet(l, n)`. The single precision call is `cholesky_logdet_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `l` | `array ref` | matrix units | The factor from `cholesky_factor`, row by row. | At least `n` times `n` numbers. |
  | `n` | `whole number` | count | The size of the matrix. | At least 1. |

- **Result:** A number: the natural logarithm of the determinant of the matrix, with no units.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `n` is 0, or `l` is too short.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(cholesky_factor cholesky_logdet);
  my @a = ( 4, 2, 2, 3 );
  cholesky_factor( \@a, 2 );
  printf "logdet = %.4f\n", cholesky_logdet( \@a, 2 );
  ```

  Printed result:

  ```text
  logdet = 2.0794
  ```

- **Method:** It adds twice the logarithm of each diagonal number of the factor.

### `cholesky_inverse`

- **In plain words:** Gives the inverse of a matrix that you split. Prefer `cholesky_solve` when you only need the answer to equations.

- **Call:** `cholesky_inverse(l, n, out)`. The single precision call is `cholesky_inverse_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `l` | `array ref` | matrix units | The factor from `cholesky_factor`, row by row. | At least `n` times `n` numbers. |
  | `n` | `whole number` | count | The size of the matrix. | At least 1. |
  | `out` | `array ref` | 1 / matrix units | The output matrix, row by row. | At least `n` times `n` places. |

- **Result:** `undef`. The output array holds the answer.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `n` is 0, or `l` or `out` is too short.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(cholesky_factor cholesky_inverse);
  my @a = ( 4, 2, 2, 3 );
  cholesky_factor( \@a, 2 );
  my @out = (0) x 4;
  cholesky_inverse( \@a, 2, \@out );
  printf "inverse = %.4f %.4f %.4f\n", @out[ 0, 1, 3 ];
  ```

  Printed result:

  ```text
  inverse = 0.3750 -0.2500 0.5000
  ```

- **Method:** It solves for each column of the identity matrix with the factor.

### `cholesky_rank1_update`

- **In plain words:** Updates a factor when you add one outer product to the matrix. It costs less than a new factorization.

- **Call:** `cholesky_rank1_update(l, n, v)`. The single precision call is `cholesky_rank1_update_f32`, with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `l` | `array ref` | matrix units | The factor from `cholesky_factor`, row by row. | At least `n` times `n` numbers. |
  | `n` | `whole number` | count | The size of the matrix. | At least 1. |
  | `v` | `array ref` | matrix units | The update vector. | At least `n` numbers. |

- **Result:** `undef`. The factor in `@l` changes to the factor of the matrix plus `v` times its mirror.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::InvalidInput`: `n` is 0, or `l` or `v` is too short.
  - `Math::RiceMath::OptimSmall::Error::NotPositiveDefinite`: The updated matrix is not positive definite.

- **Example:**

  ```perl
  use Math::RiceMath::OptimSmall qw(cholesky_factor cholesky_rank1_update);
  my @a = ( 4, 2, 2, 3 );
  cholesky_factor( \@a, 2 );
  my @v = ( 1, 0 );
  cholesky_rank1_update( \@a, 2, \@v );
  printf "l = %.4f %.4f %.4f\n", @a[ 0, 2, 3 ];
  ```

  Printed result:

  ```text
  l = 2.2361 0.8944 1.4832
  ```

- **Method:** It rotates the factor column by column, so it does not factor the whole matrix again.

### `nnls`

- **In plain words:** Finds the best fit of a linear model when every unknown must be at least 0.

- **Call:** `nnls(a, m, n, b, x, work)`. The single precision call is `nnls_f32`, with the same arguments.

- **Inputs:** `a`: flat row-major array ref of `m` rows and `n` columns; `b`: `m` numbers; `x`: `n` numbers for the result; `work`: spare numbers (`nnls_work_len(m, n)`; for the sum constraint `nnls_work_len(m + 1, n)`); other arguments as named in the call. `n` is 1 to 64.

- **Result:** Hash ref: `residual_norm`, `iterations` and `free_count`. The unknowns are written into `x`.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::`InvalidInput`: a size or value is wrong.

### `nnls_weighted`

- **In plain words:** Finds the same fit when each row has its own error.

- **Call:** `nnls_weighted(a, m, n, b, sigma, x, work)`. The single precision call is `nnls_weighted_f32`, with the same arguments.

- **Inputs:** `a`: flat row-major array ref of `m` rows and `n` columns; `b`: `m` numbers; `x`: `n` numbers for the result; `work`: spare numbers (`nnls_work_len(m, n)`; for the sum constraint `nnls_work_len(m + 1, n)`); other arguments as named in the call. `n` is 1 to 64.

- **Result:** Hash ref: `residual_norm`, `iterations` and `free_count`. The unknowns are written into `x`.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::`InvalidInput`: a size or value is wrong.

### `bounded_least_squares`

- **In plain words:** Finds the best fit of a linear model when each unknown stays between a lower and an upper bound.

- **Call:** `bounded_least_squares(a, m, n, b, lower, upper, x, work)`. The single precision call is `bounded_least_squares_f32`, with the same arguments.

- **Inputs:** `a`: flat row-major array ref of `m` rows and `n` columns; `b`: `m` numbers; `x`: `n` numbers for the result; `work`: spare numbers (`nnls_work_len(m, n)`; for the sum constraint `nnls_work_len(m + 1, n)`); other arguments as named in the call. `n` is 1 to 64.

- **Result:** Hash ref: `residual_norm`, `iterations` and `free_count`. The unknowns are written into `x`.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::`InvalidInput`: a size or value is wrong.

### `nnls_covariance`

- **In plain words:** Gives the covariance of the free unknowns of a non-negative fit.

- **Call:** `nnls_covariance(a, m, n, x, residual_norm, cov, work)`. The single precision call is `nnls_covariance_f32`, with the same arguments.

- **Inputs:** `a`: flat row-major array ref of `m` rows and `n` columns; `x`: the fitted unknowns; `residual_norm`: the residual norm of the fit; `cov` and `work`: spare arrays (`n*n` and `2*n*n` numbers).

- **Result:** Nothing. The covariance is written into `cov` (`n*n` numbers). An unknown at 0 gets zeros.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::`InvalidInput`: a size is wrong or the free columns depend on each other.

### `nnls_with_sum_constraint`

- **In plain words:** Finds the non-negative fit when the unknowns must add up to a given total.

- **Call:** `nnls_with_sum_constraint(a, m, n, b, total, x, work)`. The single precision call is `nnls_with_sum_constraint_f32`, with the same arguments.

- **Inputs:** `a`: flat row-major array ref of `m` rows and `n` columns; `b`: `m` numbers; `x`: `n` numbers for the result; `work`: spare numbers (`nnls_work_len(m, n)`; for the sum constraint `nnls_work_len(m + 1, n)`); other arguments as named in the call. `n` is 1 to 64.

- **Result:** Hash ref: `residual_norm`, `iterations` and `free_count`. The unknowns are written into `x`.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::`InvalidInput`: a size or value is wrong.

### `nnls_work_len`

- **In plain words:** Tells you how many spare numbers the non-negative fits need.

- **Call:** `nnls_work_len(m, n)`. The single precision call is `nnls_work_len_f32`, with the same arguments.

- **Inputs:** `m`: rows; `n`: unknowns (1 to 64).

- **Result:** A whole number: the length of `work`, `m*n + 2*m + 4*n`.

- **Errors:**
  - `Math::RiceMath::OptimSmall::Error::This function gives no error.

## Errors

A nonzero C status throws an exception object. The object is a blessed hash. Its class is a subclass of `Math::RiceMath::OptimSmall::Error`:

| Class | Cause |
| --- | --- |
| `InvalidInput` | An argument is wrong. `field` names it. |
| `NonFiniteValue` | A value is not a finite number. |
| `IterationLimit` | The search reached `max_iter` or `max_evals`. |
| `NotPositiveDefinite` | A matrix is not positive definite. `position` gives the column. |
| `NullPointer`, `Panic`, `UnknownError` | A fault in the call. Report it as an issue. |
| `LibraryNotFound` | The shared C library is not found. |

Fields, read with a method of the same name: `status` (the C status code), `kind` (the number of the class), `kind_name` (for example `invalid_input`), `field`, `reason`, `position` and, when the C library gives them, `expected`, `found`, `index`, `expected_value` and `found_value`. A field that is not set is `undef`. The object turns into the text `<kind_name>: <field> <reason>` in a string.

A callback exception is not changed: you get the same object that your callback threw.

Catch an error with `eval` and test it with `->isa`:

```perl
my $done = eval { golden( sub { $_[0] }, 1, 1 ); 1 };
if ( !$done && ref $@ && $@->isa('Math::RiceMath::OptimSmall::Error::InvalidInput') ) {
    print $@->field, ': ', $@->reason, "\n";
}
```

## Number types

All numbers are Perl numbers. The module passes them to the C library as `double`. The `_f32` functions pass them as `float` (single precision): they round each value to single precision, and they return values with single precision. Arrays are array references. Matrices are row-major: row after row in one array. The caller owns each output and work array.

Pass `undef` for `options` to select the defaults, or give a hash reference. The keys are:

| Key | Meaning | Default |
| --- | --- | --- |
| `xtol_abs` | Absolute tolerance on the input, in input units | square root of the machine epsilon |
| `xtol_rel` | Relative tolerance on the input, no unit | square root of the machine epsilon |
| `ftol_abs` | Absolute tolerance on the value, in value units | the machine epsilon |
| `ftol_rel` | Relative tolerance on the value, no unit | the machine epsilon |
| `gtol` | Tolerance on the slope, used by the fit functions | 0 |
| `max_iter` | Most iterations | 10000 |
| `max_evals` | Most calls of your rule | 100000 |

The machine epsilon is 2^-52 for double precision and 2^-23 for single precision. The `stop` field of a result is a number: 0 tolerance, 1 gradient, 2 small step, 3 no progress.

Scalar callbacks take a number. Array callbacks take an input array reference. Callbacks of the fit and the Jacobian functions get a second argument, an output array reference that they fill. A callback that dies stops the call, and the exception reaches you unchanged.

## Accuracy

The Perl module calls the same compiled library as the C interface. The numbers are the numbers of the Rust code. The module has no second implementation.

The test `perl/t/10-replay.t` replays stored Rust result rows through the module, for double and for single precision. It compares the status, the field and, for successful calls, every result bit. All rows agree. For 14 rows that end at an iteration limit, the test compares the status and the field only. So the largest difference for a successful result is 0 bits.

## Calibration curves

These functions fit and read back assay curves. The first argument is the curve number: 0 for the four parameter logistic curve, 1 for the five parameter logistic curve and 2 for the Michaelis-Menten curve. The parameters `p` are `[a, b, ln c, d]`, `[a, b, ln c, d, g]` and `[vmax, ln km]`. Every function has an `_f32` form for single precision. The plain call comes first: `curve_value(curve, p, x)` gives the response at the concentration `x`, and `curve_inverse(curve, p, y)` gives the concentration for the response `y`. A wrong curve number, a wrong list length or a response outside the curve raises an `InvalidInput` error object. These functions take no callback.

| Function | What it does |
| --- | --- |
| `curve_value`, `curve_value_f32` | Gives the response at a concentration `x`. |
| `curve_value_u`, `curve_value_u_f32` | Gives the response and its standard uncertainty, from the fit covariance. |
| `curve_gradient`, `curve_gradient_f32` | Gives the response and writes its slopes for each parameter into `grad`. |
| `curve_start`, `curve_start_f32` | Writes a start guess for the parameters from the readings. |
| `curve_fit`, `curve_fit_f32` | Fits the curve to the readings and writes the fit into `p`. |
| `curve_covariance`, `curve_covariance_f32` | Writes the covariance of the fitted parameters, row by row. |
| `curve_inverse`, `curve_inverse_f32` | Gives the concentration for a response. |
| `curve_inverse_u`, `curve_inverse_u_f32` | Gives the concentration and its standard uncertainty. |
| `curve_half_response`, `curve_half_response_f32` | Gives the concentration at half the response. |
| `curve_half_response_u`, `curve_half_response_u_f32` | Gives the half response concentration and its standard uncertainty. |
| `curve_work_len`, `curve_work_len_f32` | Gives the length of the `work` list that `curve_fit` and `curve_covariance` need. |

Example (the test `perl/t/11-curves.t` checks the printed lines):

```code
use Math::RiceMath::OptimSmall qw(curve_value curve_inverse curve_half_response);
my @p = ( 0.05, 1.3, 0.9, 3.2 );
my $y = curve_value( 0, \@p, 1.5 );
printf "curve_value: %.6f\n", $y;
printf "curve_inverse: %.6f\n", curve_inverse( 0, \@p, $y );
printf "curve_half_response: %.6f\n", curve_half_response( 0, \@p );
```

Printed result:

```output
curve_value: 1.135466
curve_inverse: 1.500000
curve_half_response: 2.459603
```

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-optim-small/blob/main/CHANGELOG.md).

- **Released:** the Perl module `Math::RiceMath::OptimSmall` version 0.1.2 is on CPAN. Install it with `cpanm Math::RiceMath::OptimSmall`. You can also use it from a checkout.
- The version number is the same in the whole repository. The functions are the same as in Rust 0.1.0 and 0.1.1.

## Help

To report a fault or ask a question, open an issue: https://github.com/ricemath/ricemath-optim-small/issues

## Technical notes

This section is for maintainers.

### Why this route

FFI::Platypus calls the existing C ABI without a compiled Perl extension and without a second numerical implementation. The C library calls the Rust core. See [the C API](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) for the numerical contracts.

### Lint and tests

The gate runs these Perl steps: `perl -c` and `podchecker`, perlcritic at severity 3 with `perl/.perlcriticrc`, perltidy with no change, and `prove -I perl/lib -r perl/t`. A lint exception is written `## no critic (Policy::Name) -- reason`.

The tests `perl/t/20-docs.t` and `perl/t/21-dist.t` check this document and the dist. `20-docs.t` runs the example of each function section and compares its output with the text block after it. A Go test (`go/docs_test.go`) checks that the output of each function section is the same as in the Go page, because the Go port runs where the shared library may be missing.

Not in this language: odr_fit, odr_fit_cov, odr_fit_fd, odr_fit_implicit, odr_fixed, odr_work_len (the C library and this page get them in a later task).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Orthogonal distance regression

The double-precision Perl entry points are `odr_fit`, `odr_fit_cov`, `odr_fit_fd`, `odr_fit_implicit`, `odr_fixed`, `odr_fit_model`, `odr_work_len`.

The model callback fills `(x, beta, out)`; the derivative fills `(x, beta, g, xd)`.
Allocate the output arrays and work before fitting. Fits return `beta`, `delta`,
`cov`, `s`, `scale`, `dof`, iteration and evaluation counts, and `stop`. The module
POD documents argument order and built-in model numbers.
