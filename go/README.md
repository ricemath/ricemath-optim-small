# optimsmall, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-optim-small/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-optim-small/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-optim-small/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-optim-small/blob/main/vb/README.md)

The package `optimsmall` finds minima of functions and fits nonlinear least-squares models. It is a pure Go port of the Rust crate `ricemath-optim-small`.

This library finds the best value of something. For example, it finds the lowest point of a curve. It also fits a curve to measured data.
You give it a rule that calculates a number. It tries many inputs and tells you which input gives the lowest number.
Engineers, scientists and programmers use it. They use it when they must tune a design or fit a model to measurements.
Example: you measure how fast a cup of tea cools, at ten times. You want the cooling rate that matches your ten readings best. You give the library a rule that shows how far a guess is from the readings. The library returns the best rate and tells you how sure it is.
The library is small. It does not use extra memory by itself, so it also runs on small devices.

## Install

Install the Go module with `go get ricemath.com/optim-small@v0.1.2`. To build from a checkout instead, use the steps below.

```sh
git clone https://github.com/ricemath/ricemath-optim-small.git
cd ricemath-optim-small/go
go test ./...
```

To use the package in your own program, point your module at the checkout:

```sh
go mod edit -require=ricemath.com/optim-small@v0.0.0
go mod edit -replace=ricemath.com/optim-small=/path/to/ricemath-optim-small/go
```

- Go 1.24 or newer. The package uses the standard library only. It needs no cgo and no other module.
- It works on every platform that Go supports. The tests build for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
- Import line: `import optimsmall "ricemath.com/optim-small"`
- An optional cgo package, `ricemath.com/optim-small/cgo`, calls the Rust library. See Technical notes.

## Quick start

A program that gets a result:

```go
package main

import (
	"fmt"

	optimsmall "ricemath.com/optim-small"
)

func main() {
	f := func(x float64) float64 { return (x - 2) * (x - 2) }
	result, err := optimsmall.Golden(f, 0, 5, nil)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("x = %.4f, stop = %v\n", result.X, result.Stop)
}
```

Printed result:

```text
x = 2.0000, stop = Tolerance
```

A program that shows an error:

```go
package main

import (
	"errors"
	"fmt"
	"math"

	optimsmall "ricemath.com/optim-small"
)

func main() {
	f := func(x float64) float64 { return x * x }
	_, err := optimsmall.Golden(f, math.NaN(), 5, nil)
	var invalid *optimsmall.InvalidInputError
	fmt.Println(errors.Is(err, optimsmall.ErrInvalidInput), errors.As(err, &invalid))
	if invalid != nil {
		fmt.Printf("name = %s, text = %v\n", invalid.Name, err)
	}
}
```

Printed result:

```text
true true
name = a, text = invalid input a: must be finite
```

## Functions

Each name links to its section. The Go names are the Rust names in CamelCase.

| Function | What it does |
| --- | --- |
| [`Golden`](#golden) | Finds the lowest point of a curve with one valley, between two known limits. |
| [`BracketMin`](#bracketmin) | Finds an interval that surely holds a valley, when you only know two start points. |
| [`BrentMin`](#brentmin) | Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. |
| [`NelderMead`](#neldermead) | Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. |
| [`NelderMeadBounded`](#neldermeadbounded) | Finds the inputs that give the lowest value, when each input must stay between a lower and an upper bound. |
| [`NelderMeadWorkLen`](#neldermeadworklen) | Tells you how many spare numbers `nelder_mead` needs. |
| [`Powell`](#powell) | Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. |
| [`PowellBounded`](#powellbounded) | Finds the inputs that give the lowest value, when each input must stay between a lower and an upper bound. |
| [`PowellWorkLen`](#powellworklen) | Tells you how many spare numbers `powell` needs. |
| [`BfgsWorkLen`](#bfgsworklen) | Tells you how many spare numbers `bfgs` needs. |
| [`BfgsFdWorkLen`](#bfgsfdworklen) | Tells you how many spare numbers `bfgs_fd` needs. |
| [`LbfgsWorkLen`](#lbfgsworklen) | Tells you how many spare numbers `lbfgs` needs. |
| [`Bfgs`](#bfgs) | Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. |
| [`BfgsFd`](#bfgsfd) | The same, when you cannot give the slopes. |
| [`Lbfgs`](#lbfgs) | The same, for many inputs, with a short memory. |
| [`LevenbergMarquardt`](#levenbergmarquardt) | Fits a model to your measurements, when you can give the slopes of the model. |
| [`LevenbergMarquardtFd`](#levenbergmarquardtfd) | Fits a model to your measurements, when you cannot give the slopes of the model. |
| [`LevenbergMarquardtWeighted`](#levenbergmarquardtweighted) | Fits a model to your measurements, when some measurements are more sure than others. |
| [`LevenbergMarquardtRobust`](#levenbergmarquardtrobust) | Fits a model to your measurements, when a few measurements may be far wrong. |
| [`LmWorkLen`](#lmworklen) | Tells you how many spare numbers the two fitting functions need. |
| [`LmRobustWorkLen`](#lmrobustworklen) | Tells you how many spare numbers `levenberg_marquardt_robust` needs. |
| [`Covariance`](#covariance) | Tells you how uncertain your fitted values are. |
| [`CovarianceUnscaled`](#covarianceunscaled) | Gives the covariance table without the scale of the residuals. |
| [`StandardErrors`](#standarderrors) | Gives the error bar of each fitted value from the covariance table. |
| [`Correlation`](#correlation) | Tells how strongly two fitted values move together, on a scale from -1 to 1. |
| [`GradientFd`](#gradientfd) | Finds the slopes of a rule with several inputs, at one point. |
| [`GradientRichardson`](#gradientrichardson) | Finds the slopes of a rule with several inputs, at one point, with a smaller error than `gradient_fd`. |
| [`DerivativeRichardson`](#derivativerichardson) | Finds the slope of a rule with one input, at one point, with a small error. |
| [`JacobianFd`](#jacobianfd) | Finds the table of slopes of a rule that gives several results, at one point. |
| [`HessianFd`](#hessianfd) | Finds the table of second slopes of a rule with several inputs, at one point. |
| [`CholeskyFactor`](#choleskyfactor) | Splits a symmetric matrix into a triangle that you can reuse. |
| [`CholeskySolve`](#choleskysolve) | Solves a set of equations that has a symmetric matrix, after you have split the matrix. |
| [`CholeskyLogdet`](#choleskylogdet) | Gives the logarithm of the determinant of a matrix that you split. |
| [`CholeskyInverse`](#choleskyinverse) | Gives the inverse of a matrix that you split. |
| [`CholeskyRank1Update`](#choleskyrank1update) | Updates a factor when you add one outer product to the matrix. |
| [`OdrFit`](#odrfit) | Fits a model when both x and y have errors, and you can give the slopes of the model. |
| [`OdrFitCov`](#odrfitcov) | Fits a model when both x and y have errors that are linked, with one covariance matrix for each point. |
| [`OdrFitFd`](#odrfitfd) | Fits a model when both x and y have errors, and you cannot give the slopes of the model. |
| [`OdrFitImplicit`](#odrfitimplicit) | Fits a curve given by an equation, such as a circle or an ellipse, to measured points with errors. |
| [`OdrFixed`](#odrfixed) | Fits as `odr_fit`, with some parameters held fixed and with lower and upper bounds. |
| [`OdrWorkLen`](#odrworklen) | Tells you how many spare numbers the fits with errors in x and y need. |

### `Golden`

- **In plain words:** Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search.

- **Call:**

  ```go
  func Golden[T Float](f func(T) T, a, b T, options *Options[T]) (Scalar[T], error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `func(T) T` | input units to output units | Your rule. It takes one number and gives one number. | Gives a number for each input. |
  | `a` | `T` | input units | First start point or limit. | Finite. Must differ from `b`. |
  | `b` | `T` | input units | Second start point or limit. | Finite. Must differ from `a`. |
  | `options` | `*Options[T]` | see Number types | Search settings. `nil` selects the defaults. | Each tolerance finite and at least 0. `MaxIter` and `MaxEvals` at least 1. |

- **Result:** `Scalar[T]`: `X` (best input), `Value` (its value), `Bracket` (the last interval, two numbers), `Iterations`, `Evaluations` (counts) and `Stop` (the reason).

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `a` or `b` is not finite, `a` equals `b`, or an option is not valid. Give two different finite limits and valid options.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): Both first values are not finite numbers. Start where the rule is defined.
  - `*IterationLimitError` (`errors.Is(err, ErrIterationLimit)`): The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```go
  f := func(x float64) float64 { return (x - 2) * (x - 2) }
  r, err := optimsmall.Golden(f, 0, 5, nil)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("x = %.4f, stop = %d\n", r.X, int(r.Stop))
  ```

  Printed result:

  ```text
  x = 2.0000, stop = 0
  ```

- **Method:** It cuts the interval by the golden ratio at each step, and keeps the part that holds the lower point.

### `BracketMin`

- **In plain words:** Finds an interval that surely holds a valley, when you only know two start points. Use it before `golden` or `brent_min` when you do not know where to search.

- **Call:**

  ```go
  func BracketMin[T Float](f func(T) T, a, b T, options *Options[T]) (Bracket[T], error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `func(T) T` | input units to output units | Your rule. It takes one number and gives one number. | Gives a number for each input. |
  | `a` | `T` | input units | First start point or limit. | Finite. Must differ from `b`. |
  | `b` | `T` | input units | Second start point or limit. | Finite. Must differ from `a`. |
  | `options` | `*Options[T]` | see Number types | Search settings. `nil` selects the defaults. | Each tolerance finite and at least 0. `MaxIter` and `MaxEvals` at least 1. |

- **Result:** `Bracket[T]`: `A`, `B`, `C` (three points), `Fa`, `Fb`, `Fc` (their values) and `Evaluations` (a count). `Fb` is not above `Fa` and `Fc`.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `a` or `b` is not finite, `a` equals `b`, or an option is not valid. Give two different finite start points.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): `f(a)` is not a finite number. Start where the rule is defined.
  - `*IterationLimitError` (`errors.Is(err, ErrIterationLimit)`): The search used all `max_evals` calls, for example when the curve only goes down. Start elsewhere, or raise `max_evals`.

- **Example:**

  ```go
  f := func(x float64) float64 { return (x - 2) * (x - 2) }
  b, err := optimsmall.BracketMin(f, 0, 0.1, nil)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("a = %.4f, b = %.4f, c = %.4f\n", b.A, b.B, b.C)
  ```

  Printed result:

  ```text
  a = 0.9472, b = 1.6326, c = 2.7416
  ```

- **Method:** It walks downhill with steps that grow by the golden ratio, until the curve goes up again.

### `BrentMin`

- **In plain words:** Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth.

- **Call:**

  ```go
  func BrentMin[T Float](f func(T) T, a, b T, options *Options[T]) (Scalar[T], error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `func(T) T` | input units to output units | Your rule. It takes one number and gives one number. | Gives a number for each input. |
  | `a` | `T` | input units | First start point or limit. | Finite. Must differ from `b`. |
  | `b` | `T` | input units | Second start point or limit. | Finite. Must differ from `a`. |
  | `options` | `*Options[T]` | see Number types | Search settings. `nil` selects the defaults. | Each tolerance finite and at least 0. `MaxIter` and `MaxEvals` at least 1. |

- **Result:** `Scalar[T]`: `X` (best input), `Value` (its value), `Bracket` (the last interval, two numbers), `Iterations`, `Evaluations` (counts) and `Stop` (the reason).

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `a` or `b` is not finite, `a` equals `b`, or an option is not valid. Give two different finite limits and valid options.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): The first value is not a finite number. Start where the rule is defined.
  - `*IterationLimitError` (`errors.Is(err, ErrIterationLimit)`): The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```go
  f := func(x float64) float64 { return (x - 1) * (x - 1) }
  r, err := optimsmall.BrentMin(f, -3, 3, nil)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("x = %.4f, stop = %d\n", r.X, int(r.Stop))
  ```

  Printed result:

  ```text
  x = 1.0000, stop = 0
  ```

- **Method:** It fits a parabola through the best points and jumps to its lowest point. When the jump is not good, it takes a golden-ratio step.

### `NelderMead`

- **In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules.

- **Call:**

  ```go
  func NelderMead[T Float](f func([]T) T, x []T, options *Options[T], work []T) (Minimum[T], error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `func([]T) T` | input list to output units | Your rule. It takes the list of inputs and gives one number. | Gives a number for each input. |
  | `x` | `[]T` | input units | The start point. The best point replaces it. | At least 1 number. Each finite. |
  | `options` | `*Options[T]` | see Number types | Search settings. `nil` selects the defaults. | Each tolerance finite and at least 0. `MaxIter` and `MaxEvals` at least 1. |
  | `work` | `[]T` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** `Minimum[T]`: `Value` (the best value), `Iterations`, `Evaluations`, `Jacobians` (counts) and `Stop` (the reason). The best point is in `x`.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `x` is empty or holds a number that is not finite, an option is not valid, or `work` is too short. Correct the input that the message names.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): The value at the start is not finite. Start where the rule is defined.
  - `*IterationLimitError` (`errors.Is(err, ErrIterationLimit)`): The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```go
  f := func(x []float64) float64 { return (x[0]-1)*(x[0]-1) + (x[1]+2)*(x[1]+2) }
  x := []float64{0, 0}
  work := make([]float64, optimsmall.NelderMeadWorkLen(len(x)))
  m, err := optimsmall.NelderMead(f, x, nil, work)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("x = %.3f %.3f, stop = %d\n", x[0], x[1], int(m.Stop))
  ```

  Printed result:

  ```text
  x = 1.000 -2.000, stop = 0
  ```

- **Method:** It moves a small shape of n+1 points (a simplex) downhill by reflection, expansion, contraction and shrink.

### `NelderMeadBounded`

- **In plain words:** Finds the inputs that give the lowest value, when each input must stay between a lower and an upper bound. Use it when your rule is rough or noisy and the inputs have limits.

- **Call:**

  ```go
  func NelderMeadBounded[T Float](f func([]T) T, x, lower, upper []T, options *Options[T], work []T) (Minimum[T], error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `func([]T) T` | input list to output units | Your rule. It takes the list of inputs and gives one number. | Gives a number for each input. |
  | `x` | `[]T` | input units | The start point. The best point replaces it. | At least 1 number. Each finite. |
  | `lower` | `[]T` | input units | Lower bound of each input. | Same length as `x`. |
  | `upper` | `[]T` | input units | Upper bound of each input. | Same length as `x`. |
  | `options` | `*Options[T]` | see Number types | Search settings. `nil` selects the defaults. | Each tolerance finite and at least 0. `MaxIter` and `MaxEvals` at least 1. |
  | `work` | `[]T` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** `Minimum[T]`: `Value` (the best value), `Iterations`, `Evaluations`, `Jacobians` (counts) and `Stop` (the reason). The best point is in `x`.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): As for the unbounded function. Also a bound is not finite, `lower` is above `upper`, or `x` is outside the box.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): The value at the start is not finite.
  - `*IterationLimitError` (`errors.Is(err, ErrIterationLimit)`): The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```go
  f := func(x []float64) float64 { return (x[0]-1)*(x[0]-1) + (x[1]+2)*(x[1]+2) }
  x := []float64{2, -0.5}
  lower := []float64{1.5, -1}
  upper := []float64{3, 0}
  work := make([]float64, optimsmall.NelderMeadWorkLen(len(x)))
  m, err := optimsmall.NelderMeadBounded(f, x, lower, upper, nil, work)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("x = %.2f %.2f, stop = %d\n", x[0], x[1], int(m.Stop))
  ```

  Printed result:

  ```text
  x = 1.50 -1.00, stop = 0
  ```

- **Method:** It is the Nelder-Mead method, and each trial point is kept inside the box.

### `NelderMeadWorkLen`

- **In plain words:** Tells you how many spare numbers `nelder_mead` needs. Call it before you make the `work` list.

- **Call:**

  ```go
  func NelderMeadWorkLen(n int) int
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | count | The number of inputs. | At least 1. |

- **Result:** `int`: the length of `work`, a count of numbers.

- **Errors:**
  - This function gives no error.

- **Example:**

  ```go
  fmt.Println("work length =", optimsmall.NelderMeadWorkLen(2))
  ```

  Printed result:

  ```text
  work length = 15
  ```

- **Method:** It adds the sizes of the points of the simplex, their values, the centre and two trial points.

### `Powell`

- **In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth.

- **Call:**

  ```go
  func Powell[T Float](f func([]T) T, x []T, options *Options[T], work []T) (Minimum[T], error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `func([]T) T` | input list to output units | Your rule. It takes the list of inputs and gives one number. | Gives a number for each input. |
  | `x` | `[]T` | input units | The start point. The best point replaces it. | At least 1 number. Each finite. |
  | `options` | `*Options[T]` | see Number types | Search settings. `nil` selects the defaults. | Each tolerance finite and at least 0. `MaxIter` and `MaxEvals` at least 1. |
  | `work` | `[]T` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** `Minimum[T]`: `Value` (the best value), `Iterations`, `Evaluations`, `Jacobians` (counts) and `Stop` (the reason). The best point is in `x`.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `x` is empty or holds a number that is not finite, an option is not valid, or `work` is too short. Correct the input that the message names.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): The value at the start is not finite. Start where the rule is defined.
  - `*IterationLimitError` (`errors.Is(err, ErrIterationLimit)`): The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```go
  f := func(x []float64) float64 { return (x[0]-1)*(x[0]-1) + (x[1]+2)*(x[1]+2) }
  x := []float64{0, 0}
  work := make([]float64, optimsmall.PowellWorkLen(len(x)))
  m, err := optimsmall.Powell(f, x, nil, work)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("x = %.3f %.3f, stop = %d\n", x[0], x[1], int(m.Stop))
  ```

  Printed result:

  ```text
  x = 1.000 -2.000, stop = 0
  ```

- **Method:** It searches for the lowest point along one direction at a time, and then replaces a direction by the net move.

### `PowellBounded`

- **In plain words:** Finds the inputs that give the lowest value, when each input must stay between a lower and an upper bound. Use it when your rule is smooth and the inputs have limits.

- **Call:**

  ```go
  func PowellBounded[T Float](f func([]T) T, x, lower, upper []T, options *Options[T], work []T) (Minimum[T], error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `func([]T) T` | input list to output units | Your rule. It takes the list of inputs and gives one number. | Gives a number for each input. |
  | `x` | `[]T` | input units | The start point. The best point replaces it. | At least 1 number. Each finite. |
  | `lower` | `[]T` | input units | Lower bound of each input. | Same length as `x`. |
  | `upper` | `[]T` | input units | Upper bound of each input. | Same length as `x`. |
  | `options` | `*Options[T]` | see Number types | Search settings. `nil` selects the defaults. | Each tolerance finite and at least 0. `MaxIter` and `MaxEvals` at least 1. |
  | `work` | `[]T` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** `Minimum[T]`: `Value` (the best value), `Iterations`, `Evaluations`, `Jacobians` (counts) and `Stop` (the reason). The best point is in `x`.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): As for the unbounded function. Also a bound is not finite, `lower` is above `upper`, or `x` is outside the box.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): The value at the start is not finite.
  - `*IterationLimitError` (`errors.Is(err, ErrIterationLimit)`): The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```go
  f := func(x []float64) float64 { return (x[0]-1)*(x[0]-1) + (x[1]+2)*(x[1]+2) }
  x := []float64{0.25, 0}
  lower := []float64{0, -3}
  upper := []float64{0.5, 3}
  work := make([]float64, optimsmall.PowellWorkLen(len(x)))
  m, err := optimsmall.PowellBounded(f, x, lower, upper, nil, work)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("x = %.2f %.2f, stop = %d\n", x[0], x[1], int(m.Stop))
  ```

  Printed result:

  ```text
  x = 0.50 -2.00, stop = 0
  ```

- **Method:** It is the Powell method, and each line search is kept inside the box.

### `PowellWorkLen`

- **In plain words:** Tells you how many spare numbers `powell` needs. Call it before you make the `work` list.

- **Call:**

  ```go
  func PowellWorkLen(n int) int
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | count | The number of inputs. | At least 1. |

- **Result:** `int`: the length of `work`, a count of numbers.

- **Errors:**
  - This function gives no error.

- **Example:**

  ```go
  fmt.Println("work length =", optimsmall.PowellWorkLen(2))
  ```

  Printed result:

  ```text
  work length = 10
  ```

- **Method:** It adds the sizes of the direction table, the start point, the new direction and a trial point.

### `LevenbergMarquardt`

- **In plain words:** Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best.

- **Call:**

  ```go
  func LevenbergMarquardt[T Float](residual, jacobian func([]T, []T), x []T, m int, options *Options[T], work []T) (Minimum[T], error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `residual` | `func(x, r []T)` | residual units | Your rule. It writes the `m` residuals for the model values in `x` into `r`. | Writes `m` finite numbers. |
  | `jacobian` | `func(x, j []T)` | residual units per input unit | Your rule. It writes the `m` by `n` table of slopes into `j`, row by row. | Writes `m` times `n` numbers. |
  | `x` | `[]T` | input units | The start values of the model. The best values replace them. | At least 1 number. Each finite. |
  | `m` | `int` | count | The number of residuals. | At least the length of `x`. |
  | `options` | `*Options[T]` | see Number types | Search settings. `nil` selects the defaults. | Each tolerance finite and at least 0. `MaxIter` and `MaxEvals` at least 1. |
  | `work` | `[]T` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** `Minimum[T]`: `Value` (the best value), `Iterations`, `Evaluations`, `Jacobians` (counts) and `Stop` (the reason). The best point is in `x`.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `x` is empty or holds a number that is not finite, `m` is less than the length of `x`, an option is not valid, or `work` is too short. Correct the input that the message names.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): The first residuals are not finite. Start where the model is defined.
  - `*IterationLimitError` (`errors.Is(err, ErrIterationLimit)`): The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```go
  t := []float64{0, 1, 2, 3}
  y := []float64{1, 3, 5, 7}
  residual := func(p, r []float64) {
  	for i := range t {
  		r[i] = p[0]*t[i] + p[1] - y[i]
  	}
  }
  jacobian := func(p, j []float64) {
  	for i := range t {
  		j[2*i], j[2*i+1] = t[i], 1
  	}
  }
  p := []float64{0, 0}
  work := make([]float64, optimsmall.LmWorkLen(4, 2))
  m, err := optimsmall.LevenbergMarquardt(residual, jacobian, p, 4, nil, work)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("slope = %.4f, offset = %.4f, cost < 1e-12: %v\n", p[0], p[1], m.Value < 1e-12)
  ```

  Printed result:

  ```text
  slope = 2.0000, offset = 1.0000, cost < 1e-12: true
  ```

- **Method:** It takes steps that blend the Gauss-Newton step and the steepest descent step, and it solves each step with a Cholesky factorization.

### `LevenbergMarquardtFd`

- **In plain words:** Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write.

- **Call:**

  ```go
  func LevenbergMarquardtFd[T Float](residual func([]T, []T), x []T, m int, options *Options[T], work []T) (Minimum[T], error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `residual` | `func(x, r []T)` | residual units | Your rule. It writes the `m` residuals into `r`. The library may call it near the edge of the allowed values. | Writes `m` finite numbers. |
  | `x` | `[]T` | input units | The start values of the model. The best values replace them. | At least 1 number. Each finite. |
  | `m` | `int` | count | The number of residuals. | At least the length of `x`. |
  | `options` | `*Options[T]` | see Number types | Search settings. `nil` selects the defaults. | Each tolerance finite and at least 0. `MaxIter` and `MaxEvals` at least 1. |
  | `work` | `[]T` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** `Minimum[T]`: `Value` (the best value), `Iterations`, `Evaluations`, `Jacobians` (counts) and `Stop` (the reason). The best point is in `x`.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `x` is empty or holds a number that is not finite, `m` is less than the length of `x`, an option is not valid, or `work` is too short. Correct the input that the message names.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): A residual is not finite. Start where the model is defined.
  - `*IterationLimitError` (`errors.Is(err, ErrIterationLimit)`): The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```go
  t := []float64{0, 1, 2, 3}
  y := []float64{1, 3, 5, 7}
  residual := func(p, r []float64) {
  	for i := range t {
  		r[i] = p[0]*t[i] + p[1] - y[i]
  	}
  }
  p := []float64{0, 0}
  work := make([]float64, optimsmall.LmWorkLen(4, 2))
  m, err := optimsmall.LevenbergMarquardtFd(residual, p, 4, nil, work)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("slope = %.4f, offset = %.4f, cost < 1e-12: %v\n", p[0], p[1], m.Value < 1e-12)
  ```

  Printed result:

  ```text
  slope = 2.0000, offset = 1.0000, cost < 1e-12: true
  ```

- **Method:** It is the same method as `levenberg_marquardt`, with slopes from forward finite differences.

### `LevenbergMarquardtWeighted`

- **In plain words:** Fits a model to your measurements, when some measurements are more sure than others. Give a weight to each measurement. A larger weight gives it more effect.

- **Call:**

  ```go
  func LevenbergMarquardtWeighted[T Float](residual, jacobian func([]T, []T), weights, x []T, m int, options *Options[T], work []T) (Minimum[T], error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `residual` | `func(x, r []T)` | residual units | Your rule. It writes the `m` residuals for the model values in `x` into `r`. | Writes `m` finite numbers. |
  | `jacobian` | `func(x, j []T)` | residual units per input unit | Your rule. It writes the `m` by `n` table of slopes into `j`, row by row. | Writes `m` times `n` numbers. |
  | `weights` | `[]T` | none | One weight for each residual. | `m` numbers. Finite, above 0. |
  | `x` | `[]T` | input units | The start values of the model. The best values replace them. | At least 1 number. Each finite. |
  | `m` | `int` | count | The number of residuals. | At least the length of `x`. |
  | `options` | `*Options[T]` | see Number types | Search settings. `nil` selects the defaults. | Each tolerance finite and at least 0. `MaxIter` and `MaxEvals` at least 1. |
  | `work` | `[]T` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** `Minimum[T]`: `Value` (the best value), `Iterations`, `Evaluations`, `Jacobians` (counts) and `Stop` (the reason). The best point is in `x`.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `x` is empty or holds a number that is not finite, `m` is less than the length of `x`, an option is not valid, or `work` is too short. Correct the input that the message names.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): The first residuals are not finite.
  - `*IterationLimitError` (`errors.Is(err, ErrIterationLimit)`): The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```go
  t := []float64{0, 1, 2, 3}
  y := []float64{1, 3, 5, 7}
  residual := func(p, r []float64) {
  	for i := range t {
  		r[i] = p[0]*t[i] + p[1] - y[i]
  	}
  }
  jacobian := func(p, j []float64) {
  	for i := range t {
  		j[2*i], j[2*i+1] = t[i], 1
  	}
  }
  weights := []float64{1, 1, 1, 0.5}
  p := []float64{0, 0}
  work := make([]float64, optimsmall.LmWorkLen(4, 2))
  m, err := optimsmall.LevenbergMarquardtWeighted(residual, jacobian, weights, p, 4, nil, work)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("slope = %.4f, offset = %.4f, cost < 1e-12: %v\n", p[0], p[1], m.Value < 1e-12)
  ```

  Printed result:

  ```text
  slope = 2.0000, offset = 1.0000, cost < 1e-12: true
  ```

- **Method:** It is the same method as `levenberg_marquardt`, and each residual is scaled by the square root of its weight.

### `LevenbergMarquardtRobust`

- **In plain words:** Fits a model to your measurements, when a few measurements may be far wrong. A loss rule reduces the effect of those measurements.

- **Call:**

  ```go
  func LevenbergMarquardtRobust[T Float](residual, jacobian func([]T, []T), loss Loss, fScale T, x []T, m int, options *Options[T], work []T) (Minimum[T], error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `residual` | `func(x, r []T)` | residual units | Your rule. It writes the `m` residuals for the model values in `x` into `r`. | Writes `m` finite numbers. |
  | `jacobian` | `func(x, j []T)` | residual units per input unit | Your rule. It writes the `m` by `n` table of slopes into `j`, row by row. | Writes `m` times `n` numbers. |
  | `loss` | `Loss` | none | The loss rule: `LossLinear`, `LossSoftL1`, `LossHuber`, `LossCauchy` or `LossArctan`. | A rule from the list. |
  | `fScale` | `T` | residual units | The size of a residual that you accept as normal. | Finite, above 0. |
  | `x` | `[]T` | input units | The start values of the model. The best values replace them. | At least 1 number. Each finite. |
  | `m` | `int` | count | The number of residuals. | At least the length of `x`. |
  | `options` | `*Options[T]` | see Number types | Search settings. `nil` selects the defaults. | Each tolerance finite and at least 0. `MaxIter` and `MaxEvals` at least 1. |
  | `work` | `[]T` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** `Minimum[T]`: `Value` (the best value), `Iterations`, `Evaluations`, `Jacobians` (counts) and `Stop` (the reason). The best point is in `x`.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `x` is empty or holds a number that is not finite, `m` is less than the length of `x`, an option is not valid, or `work` is too short. Correct the input that the message names.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): The first residuals are not finite.
  - `*IterationLimitError` (`errors.Is(err, ErrIterationLimit)`): The search reached `max_iter` or `max_evals`. Raise the limit, or loosen a tolerance.

- **Example:**

  ```go
  t := []float64{0, 1, 2, 3}
  y := []float64{1, 3, 5, 7}
  residual := func(p, r []float64) {
  	for i := range t {
  		r[i] = p[0]*t[i] + p[1] - y[i]
  	}
  }
  jacobian := func(p, j []float64) {
  	for i := range t {
  		j[2*i], j[2*i+1] = t[i], 1
  	}
  }
  p := []float64{0, 0}
  work := make([]float64, optimsmall.LmRobustWorkLen(4, 2))
  m, err := optimsmall.LevenbergMarquardtRobust(residual, jacobian, optimsmall.LossHuber, 1, p, 4, nil, work)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("slope = %.4f, offset = %.4f, cost < 1e-12: %v\n", p[0], p[1], m.Value < 1e-12)
  ```

  Printed result:

  ```text
  slope = 2.0000, offset = 1.0000, cost < 1e-12: true
  ```

- **Method:** It is the same method as `levenberg_marquardt`, with a loss rule that reduces the pull of residuals that are far too large.

### `LmWorkLen`

- **In plain words:** Tells you how many spare numbers the two fitting functions need. Call it before you make the `work` list.

- **Call:**

  ```go
  func LmWorkLen(m, n int) int
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `int` | count | The number of residuals. | At least the length of `x`. |
  | `n` | `int` | count | The number of inputs. | At least 1. |

- **Result:** `int`: the length of `work`, a count of numbers.

- **Errors:**
  - This function gives no error.

- **Example:**

  ```go
  fmt.Println("work length =", optimsmall.LmWorkLen(4, 2))
  ```

  Printed result:

  ```text
  work length = 30
  ```

- **Method:** It adds the sizes of the table of slopes, the residuals, and the small tables of the step.

### `LmRobustWorkLen`

- **In plain words:** Tells you how many spare numbers `levenberg_marquardt_robust` needs. Call it before you make the `work` list.

- **Call:**

  ```go
  func LmRobustWorkLen(m, n int) int
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `int` | count | The number of residuals. | At least the length of `x`. |
  | `n` | `int` | count | The number of inputs. | At least 1. |

- **Result:** `int`: the length of `work` for the robust function, a count of numbers.

- **Errors:**
  - This function gives no error.

- **Example:**

  ```go
  fmt.Println("work length =", optimsmall.LmRobustWorkLen(4, 2))
  ```

  Printed result:

  ```text
  work length = 40
  ```

- **Method:** It adds the work length of the plain fit and the extra residual copies that the loss rule needs.

### `Covariance`

- **In plain words:** Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values.

- **Call:**

  ```go
  func Covariance[T Float](jac []T, m, n int, cost T, cov, work []T) error
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `jac` | `[]T` | residual units per input unit | The table of slopes at the fitted values, `m` rows and `n` columns, row by row. | At least `m` times `n` numbers. |
  | `m` | `int` | count | The number of residuals. | More than `n`. |
  | `n` | `int` | count | The number of model values. | At least 1. |
  | `cost` | `T` | squared residual units | Half the sum of the squared residuals. | Finite, at least 0. |
  | `cov` | `[]T` | squared units of the model values | The output covariance table. | At least `n` times `n` places. |
  | `work` | `[]T` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** No result value, only the error. The output slice holds the answer.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `n` is 0, `m` is not more than `n`, a list is too short, or `cost` is not finite or is below 0. Correct the input that the message names.
  - `*NotPositiveDefiniteError` (`errors.Is(err, ErrNotPositiveDefinite)`): The slope table is singular, for example a column is all zeros. Change the model so that each value has an effect.

- **Example:**

  ```go
  jac := []float64{0, 1, 1, 1, 2, 1, 3, 1}
  cov := make([]float64, 4)
  work := make([]float64, 6)
  err := optimsmall.Covariance(jac, 4, 2, 0.1, cov, work)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("cov = %.4f %.4f %.4f\n", cov[0], cov[1], cov[3])
  ```

  Printed result:

  ```text
  cov = 0.0200 -0.0300 0.0700
  ```

- **Method:** It inverts the product of the slope table with itself, by Cholesky factorization, and scales it by the residual variance.

### `CovarianceUnscaled`

- **In plain words:** Gives the covariance table without the scale of the residuals. Use it when you know the size of the measurement error.

- **Call:**

  ```go
  func CovarianceUnscaled[T Float](jac []T, m, n int, cov, work []T) error
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `jac` | `[]T` | residual units per input unit | The table of slopes at the fitted values, `m` rows and `n` columns, row by row. | At least `m` times `n` numbers. |
  | `m` | `int` | count | The number of residuals. | More than `n`. |
  | `n` | `int` | count | The number of model values. | At least 1. |
  | `cov` | `[]T` | squared units of the model values | The output covariance table. | At least `n` times `n` places. |
  | `work` | `[]T` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** No result value, only the error. The output slice holds the answer.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `n` is 0, `m` is not more than `n`, or a list is too short.
  - `*NotPositiveDefiniteError` (`errors.Is(err, ErrNotPositiveDefinite)`): The slope table is singular. Change the model so that each value has an effect.

- **Example:**

  ```go
  jac := []float64{0, 1, 1, 1, 2, 1, 3, 1}
  cov := make([]float64, 4)
  work := make([]float64, 6)
  err := optimsmall.CovarianceUnscaled(jac, 4, 2, cov, work)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("cov = %.4f %.4f %.4f\n", cov[0], cov[1], cov[3])
  ```

  Printed result:

  ```text
  cov = 0.2000 -0.3000 0.7000
  ```

- **Method:** It inverts the product of the slope table with itself, by Cholesky factorization, and does not scale it.

### `StandardErrors`

- **In plain words:** Gives the error bar of each fitted value from the covariance table.

- **Call:**

  ```go
  func StandardErrors[T Float](cov []T, n int, se []T) error
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `cov` | `[]T` | squared units of the model values | The covariance table, row by row. | At least `n` times `n` numbers. |
  | `n` | `int` | count | The number of model values. | At least 1. |
  | `se` | `[]T` | units of the model values | The output list of error bars. | At least `n` places. |

- **Result:** No result value, only the error. The output slice holds the answer.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `n` is 0, or a list is too short.

- **Example:**

  ```go
  cov := []float64{0.02, -0.03, -0.03, 0.07}
  se := make([]float64, 2)
  err := optimsmall.StandardErrors(cov, 2, se)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("se = %.4f %.4f\n", se[0], se[1])
  ```

  Printed result:

  ```text
  se = 0.1414 0.2646
  ```

- **Method:** It takes the square root of each diagonal number of the covariance table.

### `Correlation`

- **In plain words:** Tells how strongly two fitted values move together, on a scale from -1 to 1.

- **Call:**

  ```go
  func Correlation[T Float](cov []T, n int, corr []T) error
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `cov` | `[]T` | squared units of the model values | The covariance table, row by row. | At least `n` times `n` numbers. |
  | `n` | `int` | count | The number of model values. | At least 1. |
  | `corr` | `[]T` | none | The output correlation table, row by row. | At least `n` times `n` places. |

- **Result:** No result value, only the error. The output slice holds the answer.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `n` is 0, a list is too short, or a diagonal number of `cov` is not above 0.

- **Example:**

  ```go
  cov := []float64{0.02, -0.03, -0.03, 0.07}
  corr := make([]float64, 4)
  err := optimsmall.Correlation(cov, 2, corr)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("corr = %.4f %.4f\n", corr[0], corr[1])
  ```

  Printed result:

  ```text
  corr = 1.0000 -0.8018
  ```

- **Method:** It divides each covariance number by the product of the two error bars.

### `GradientFd`

- **In plain words:** Finds the slopes of a rule with several inputs, at one point. Use it to check a slope or to feed a method that needs slopes.

- **Call:**

  ```go
  func GradientFd[T Float](f func([]T) T, x, g []T) (uint32, error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `func([]T) T` | input list to output units | Your rule. It takes the list of inputs and gives one number. | Gives a number for each input. |
  | `x` | `[]T` | input units | The point. The function restores it at the end. | At least 1 number. Each finite. |
  | `g` | `[]T` | output units per input unit | The output list of slopes. | At least as many places as `x`. |

- **Result:** `uint32`: the number of evaluations, a count. The slopes are in `g`.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `x` is empty or holds a number that is not finite, or an output list is too short. Correct the input that the message names.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): A value of `f` is not finite. Use points where the rule is defined.

- **Example:**

  ```go
  f := func(x []float64) float64 { return x[0]*x[0] + 3*x[1] }
  x := []float64{1, 2}
  g := make([]float64, 2)
  n, err := optimsmall.GradientFd(f, x, g)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("g = %.3f %.3f, evaluations = %d\n", g[0], g[1], n)
  ```

  Printed result:

  ```text
  g = 2.000 3.000, evaluations = 4
  ```

- **Method:** It uses central finite differences with a step of about the cube root of the machine precision times the input.

### `GradientRichardson`

- **In plain words:** Finds the slopes of a rule with several inputs, at one point, with a smaller error than `gradient_fd`. It uses more calls of your rule.

- **Call:**

  ```go
  func GradientRichardson[T Float](f func([]T) T, x, g []T) (uint32, error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `func([]T) T` | input list to output units | Your rule. It takes the list of inputs and gives one number. | Gives a number for each input. |
  | `x` | `[]T` | input units | The point. The function restores it at the end. | At least 1 number. Each finite. |
  | `g` | `[]T` | output units per input unit | The output list of slopes. | At least as many places as `x`. |

- **Result:** `uint32`: the number of evaluations, a count. The slopes are in `g`.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `x` is empty or holds a number that is not finite, or an output list is too short. Correct the input that the message names.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): A value of `f` is not finite. Use points where the rule is defined.

- **Example:**

  ```go
  f := func(x []float64) float64 { return x[0]*x[0] + 3*x[1] }
  x := []float64{1, 2}
  g := make([]float64, 2)
  n, err := optimsmall.GradientRichardson(f, x, g)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("g = %.3f %.3f, evaluations = %d\n", g[0], g[1], n)
  ```

  Printed result:

  ```text
  g = 2.000 3.000, evaluations = 8
  ```

- **Method:** It uses central finite differences at two step sizes and combines them by Richardson extrapolation.

### `DerivativeRichardson`

- **In plain words:** Finds the slope of a rule with one input, at one point, with a small error.

- **Call:**

  ```go
  func DerivativeRichardson[T Float](f func(T) T, x T) (derivative T, evaluations uint32, err error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `func(T) T` | input units to output units | Your rule. It takes one number and gives one number. | Gives a number for each input. |
  | `x` | `T` | input units | The point. | Finite. |

- **Result:** `derivative` (`T`, output units per input unit), `evaluations` (`uint32`, a count) and an error.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `x` is not finite.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): A value of `f` is not finite. Use a point where the rule is defined.

- **Example:**

  ```go
  f := func(x float64) float64 { return x * x * x }
  d, n, err := optimsmall.DerivativeRichardson(f, 2)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("derivative = %.4f, evaluations = %d\n", d, n)
  ```

  Printed result:

  ```text
  derivative = 12.0000, evaluations = 4
  ```

- **Method:** It uses central finite differences at several step sizes and combines them by Richardson extrapolation.

### `JacobianFd`

- **In plain words:** Finds the table of slopes of a rule that gives several results, at one point. Use it to find slopes for a fit when you cannot write them.

- **Call:**

  ```go
  func JacobianFd[T Float](f func([]T, []T), x, r0, jac, work []T) (uint32, error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `func(x, r []T)` | input list to result list | Your rule. It writes a list of results into `r`. | Works a little to each side of `x`. |
  | `x` | `[]T` | input units | The point. The function restores it at the end. | At least 1 number. Each finite. |
  | `r0` | `[]T` | result units | The results of `f` at `x`. | Not empty. Up to date. |
  | `jac` | `[]T` | result units per input unit | The output table of slopes, row by row. | At least `m` times `n` places. |
  | `work` | `[]T` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** `uint32`: the number of evaluations (one for each input). The table is in `jac`.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `x` is empty or holds a number that is not finite, `r0` is empty, or `jac` or `work` is too short.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): A result of `f` is not finite.

- **Example:**

  ```go
  f := func(x, r []float64) { r[0], r[1] = x[0]*x[0]+x[1], x[0]*x[1] }
  x := []float64{1, 2}
  r0 := []float64{3, 2}
  jac := make([]float64, 4)
  work := make([]float64, 2)
  n, err := optimsmall.JacobianFd(f, x, r0, jac, work)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("jac = %.3f %.3f %.3f %.3f, evaluations = %d\n", jac[0], jac[1], jac[2], jac[3], n)
  ```

  Printed result:

  ```text
  jac = 2.000 1.000 2.000 1.000, evaluations = 2
  ```

- **Method:** It uses forward finite differences with a step of about the square root of the machine precision times the input.

### `HessianFd`

- **In plain words:** Finds the table of second slopes of a rule with several inputs, at one point. Use it to see how curved the rule is.

- **Call:**

  ```go
  func HessianFd[T Float](f func([]T) T, x, hess []T) (uint32, error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `func([]T) T` | input list to output units | Your rule. It takes the list of inputs and gives one number. | Gives a number for each input. |
  | `x` | `[]T` | input units | The point. The function restores it at the end. | At least 1 number. Each finite. |
  | `hess` | `[]T` | output units per squared input unit | The output table of second slopes. | At least `n` times `n` places. |

- **Result:** `uint32`: the number of evaluations, a count. The table is in `hess`.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `x` is empty or holds a number that is not finite, or an output list is too short. Correct the input that the message names.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): A value of `f` is not finite.

- **Example:**

  ```go
  f := func(x []float64) float64 { return x[0]*x[0] + x[0]*x[1] + x[1]*x[1] }
  x := []float64{1, 2}
  h := make([]float64, 4)
  n, err := optimsmall.HessianFd(f, x, h)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("h = %.2f %.2f %.2f %.2f, evaluations = %d\n", h[0], h[1], h[2], h[3], n)
  ```

  Printed result:

  ```text
  h = 2.00 1.00 1.00 2.00, evaluations = 9
  ```

- **Method:** It uses central finite differences of the values of `f`, for each pair of inputs.

### `CholeskyFactor`

- **In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.

- **Call:**

  ```go
  func CholeskyFactor[T Float](a []T, n int) error
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `[]T` | matrix units | The matrix, row by row. The lower triangle is replaced by the factor. | At least `n` times `n` numbers. Only the lower triangle counts. |
  | `n` | `int` | count | The size of the matrix. | At least 1. |

- **Result:** No result value, only the error. The output slice holds the answer.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `n` is 0, or `a` is too short.
  - `*NotPositiveDefiniteError` (`errors.Is(err, ErrNotPositiveDefinite)`): The matrix is not positive definite: a pivot is not above zero, or is not a number. Some columns of `a` may then be changed.

- **Example:**

  ```go
  a := []float64{4, 2, 2, 3}
  if err := optimsmall.CholeskyFactor(a, 2); err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("l = %.4f %.4f %.4f\n", a[0], a[2], a[3])
  ```

  Printed result:

  ```text
  l = 2.0000 1.0000 1.4142
  ```

- **Method:** It writes the matrix A as L times the mirror of L, column by column.

### `CholeskySolve`

- **In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.

- **Call:**

  ```go
  func CholeskySolve[T Float](l []T, n int, b []T) error
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `l` | `[]T` | matrix units | The factor from `cholesky_factor`, row by row. | At least `n` times `n` numbers. |
  | `n` | `int` | count | The size of the matrix. | At least 1. |
  | `b` | `[]T` | units of the right side | The right-hand side. The answer replaces it. | At least `n` numbers. |

- **Result:** No result value, only the error. The answer is in `b`. Its units are the units of `b` divided by the units of the matrix.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `n` is 0, or `l` or `b` is too short. `b` is not changed. The function does not check that the factor is good.

- **Example:**

  ```go
  a := []float64{4, 2, 2, 3}
  if err := optimsmall.CholeskyFactor(a, 2); err != nil {
  	fmt.Println("error:", err)
  	return
  }
  b := []float64{2, 1}
  if err := optimsmall.CholeskySolve(a, 2, b); err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("b = %.4f %.4f\n", b[0], b[1])
  ```

  Printed result:

  ```text
  b = 0.5000 0.0000
  ```

- **Method:** It solves with the triangle forward, and then with its mirror backward.

### `CholeskyLogdet`

- **In plain words:** Gives the logarithm of the determinant of a matrix that you split. Use it for likelihood values.

- **Call:**

  ```go
  func CholeskyLogdet[T Float](l []T, n int) (T, error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `l` | `[]T` | matrix units | The factor from `cholesky_factor`, row by row. | At least `n` times `n` numbers. |
  | `n` | `int` | count | The size of the matrix. | At least 1. |

- **Result:** `T` and an error: the natural logarithm of the determinant of the matrix, with no units.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `n` is 0, or `l` is too short.

- **Example:**

  ```go
  a := []float64{4, 2, 2, 3}
  if err := optimsmall.CholeskyFactor(a, 2); err != nil {
  	fmt.Println("error:", err)
  	return
  }
  v, err := optimsmall.CholeskyLogdet(a, 2)
  if err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("logdet = %.4f\n", v)
  ```

  Printed result:

  ```text
  logdet = 2.0794
  ```

- **Method:** It adds twice the logarithm of each diagonal number of the factor.

### `CholeskyInverse`

- **In plain words:** Gives the inverse of a matrix that you split. Prefer `cholesky_solve` when you only need the answer to equations.

- **Call:**

  ```go
  func CholeskyInverse[T Float](l []T, n int, out []T) error
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `l` | `[]T` | matrix units | The factor from `cholesky_factor`, row by row. | At least `n` times `n` numbers. |
  | `n` | `int` | count | The size of the matrix. | At least 1. |
  | `out` | `[]T` | 1 / matrix units | The output matrix, row by row. | At least `n` times `n` places. |

- **Result:** No result value, only the error. The output slice holds the answer.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `n` is 0, or `l` or `out` is too short.

- **Example:**

  ```go
  a := []float64{4, 2, 2, 3}
  if err := optimsmall.CholeskyFactor(a, 2); err != nil {
  	fmt.Println("error:", err)
  	return
  }
  out := make([]float64, 4)
  if err := optimsmall.CholeskyInverse(a, 2, out); err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("inverse = %.4f %.4f %.4f\n", out[0], out[1], out[3])
  ```

  Printed result:

  ```text
  inverse = 0.3750 -0.2500 0.5000
  ```

- **Method:** It solves for each column of the identity matrix with the factor.

### `CholeskyRank1Update`

- **In plain words:** Updates a factor when you add one outer product to the matrix. It costs less than a new factorization.

- **Call:**

  ```go
  func CholeskyRank1Update[T Float](l []T, n int, v []T) error
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `l` | `[]T` | matrix units | The factor from `cholesky_factor`, row by row. | At least `n` times `n` numbers. |
  | `n` | `int` | count | The size of the matrix. | At least 1. |
  | `v` | `[]T` | matrix units | The update vector. | At least `n` numbers. |

- **Result:** No result value, only the error. The factor in `l` changes to the factor of the matrix plus `v` times its mirror.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `n` is 0, or `l` or `v` is too short.
  - `*NotPositiveDefiniteError` (`errors.Is(err, ErrNotPositiveDefinite)`): The updated matrix is not positive definite.

- **Example:**

  ```go
  a := []float64{4, 2, 2, 3}
  if err := optimsmall.CholeskyFactor(a, 2); err != nil {
  	fmt.Println("error:", err)
  	return
  }
  v := []float64{1, 0}
  if err := optimsmall.CholeskyRank1Update(a, 2, v); err != nil {
  	fmt.Println("error:", err)
  	return
  }
  fmt.Printf("l = %.4f %.4f %.4f\n", a[0], a[2], a[3])
  ```

  Printed result:

  ```text
  l = 2.2361 0.8944 1.4832
  ```

- **Method:** It rotates the factor column by column, so it does not factor the whole matrix again.

### `BfgsWorkLen`

- **In plain words:** Tells you how many spare numbers `bfgs` needs. Call it before you make the `work` list.

- **Call:**

  ```go
  func BfgsWorkLen(n int) int
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | count | Number of inputs. | At least 0. |

- **Result:** One `int`: the work length, in numbers.

- **Errors:** None.

- **Example:**

  ```go
  package main

  import (
  	"fmt"

  	optimsmall "ricemath.com/optim-small"
  )

  func main() {
  	fmt.Println(optimsmall.BfgsWorkLen(2))
  }
  ```

  Printed result:

  ```text
  18
  ```

- **Method:** It gives n times n plus 7 n.

### `BfgsFdWorkLen`

- **In plain words:** Tells you how many spare numbers `bfgs_fd` needs. Call it before you make the `work` list.

- **Call:**

  ```go
  func BfgsFdWorkLen(n int) int
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | count | Number of inputs. | At least 0. |

- **Result:** One `int`: the work length, in numbers.

- **Errors:** None.

- **Example:**

  ```go
  package main

  import (
  	"fmt"

  	optimsmall "ricemath.com/optim-small"
  )

  func main() {
  	fmt.Println(optimsmall.BfgsFdWorkLen(2))
  }
  ```

  Printed result:

  ```text
  20
  ```

- **Method:** It gives the length for `bfgs` plus n.

### `LbfgsWorkLen`

- **In plain words:** Tells you how many spare numbers `lbfgs` needs. Call it before you make the `work` list.

- **Call:**

  ```go
  func LbfgsWorkLen(n, history int) int
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `int` | count | Number of inputs. | At least 0. |
  | `history` | `int` | count | Number of kept step pairs. | At least 0. |

- **Result:** One `int`: the work length, in numbers.

- **Errors:** None.

- **Example:**

  ```go
  package main

  import (
  	"fmt"

  	optimsmall "ricemath.com/optim-small"
  )

  func main() {
  	fmt.Println(optimsmall.LbfgsWorkLen(3, 5))
  }
  ```

  Printed result:

  ```text
  58
  ```

- **Method:** It gives 2 m n plus 2 m plus 6 n for m kept pairs.

### `Bfgs`

- **In plain words:** Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. It needs far fewer calls than a method without slopes.

- **Call:**

  ```go
  func Bfgs[T Float](f func(x, g []T) T, x []T, options *Options[T], work []T) (Minimum[T], error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `func(x, g []T) T` | input list to output units | Your rule. It writes the slopes into `g` and gives the value. | Gives a number for each input. |
  | `x` | `[]T` | input units | The start point. The best point replaces it. | At least 1 number. Each finite. |
  | `options` | `*Options[T]` | see Number types | Search settings. `nil` selects the defaults. Set `Gtol`: its default is 0. | Each tolerance finite and at least 0. `MaxIter` and `MaxEvals` at least 1. |
  | `work` | `[]T` | none | Spare numbers. After `Bfgs` the first n times n hold `H`, an estimate of the inverse second-derivative table. | At least the work length of the function. |

- **Result:** `Minimum[T]`: `Value` (the best value), `Iterations`, `Evaluations`, `Jacobians` (the count of slope calls) and `Stop` (`StopGradient` or `StopTolerance`). The best point is in `x`.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `x` is empty or holds a number that is not finite, an option is not valid, `history` is below 1, or `work` is too short. Correct the input that the message names.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): The value or a slope at the start is not finite. Start where the rule is defined.
  - `*IterationLimitError` (`errors.Is(err, ErrIterationLimit)`): The search reached `MaxIter` or `MaxEvals`, or the line search failed, for example for a rule without a lowest value. The best point is in `x`.

- **Example:**

  ```go
  package main

  import (
  	"fmt"

  	optimsmall "ricemath.com/optim-small"
  )

  func main() {
  	f := func(x, g []float64) float64 {
  		g[0], g[1] = 2*(x[0]-1), 2*(x[1]+2)
  		return (x[0]-1)*(x[0]-1) + (x[1]+2)*(x[1]+2)
  	}
  	x := []float64{0, 0}
  	o := optimsmall.Options[float64]{XtolAbs: 1e-12, XtolRel: 1e-12, FtolAbs: 1e-14, FtolRel: 1e-14, Gtol: 1e-8, MaxIter: 1000, MaxEvals: 10000}
  	work := make([]float64, optimsmall.BfgsWorkLen(len(x)))
  	m, err := optimsmall.Bfgs(f, x, &o, work)
  	if err != nil {
  		fmt.Println("error:", err)
  		return
  	}
  	fmt.Printf("x = %.3f %.3f, stop = %d\n", x[0], x[1], int(m.Stop))
  }
  ```

  Printed result:

  ```text
  x = 1.000 -2.000, stop = 1
  ```

- **Method:** It steps along minus `H` times the slope, and picks the step by a line search with the strong Wolfe conditions. After each step it updates `H` from the change of the point and of the slope.

### `BfgsFd`

- **In plain words:** Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. The library finds the slopes by central differences.

- **Call:**

  ```go
  func BfgsFd[T Float](f func([]T) T, x []T, options *Options[T], work []T) (Minimum[T], error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `func([]T) T` | input list to output units | Your rule. It takes the list of inputs and gives one number, the value the value. | Gives a number for each input. |
  | `x` | `[]T` | input units | The start point. The best point replaces it. | At least 1 number. Each finite. |
  | `options` | `*Options[T]` | see Number types | Search settings. `nil` selects the defaults. Set `Gtol`: its default is 0. | Each tolerance finite and at least 0. `MaxIter` and `MaxEvals` at least 1. |
  | `work` | `[]T` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** `Minimum[T]`: `Value` (the best value), `Iterations`, `Evaluations`, `Jacobians` (the count of slope calls; each costs 2 n + 1 calls of `f`) and `Stop` (`StopGradient` or `StopTolerance`). The best point is in `x`.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `x` is empty or holds a number that is not finite, an option is not valid, `history` is below 1, or `work` is too short. Correct the input that the message names.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): The value or a slope at the start is not finite. Start where the rule is defined.
  - `*IterationLimitError` (`errors.Is(err, ErrIterationLimit)`): The search reached `MaxIter` or `MaxEvals`, or the line search failed, for example for a rule without a lowest value. The best point is in `x`.

- **Example:**

  ```go
  package main

  import (
  	"fmt"

  	optimsmall "ricemath.com/optim-small"
  )

  func main() {
  	f := func(x []float64) float64 { return (x[0]-1)*(x[0]-1) + (x[1]+2)*(x[1]+2) }
  	x := []float64{0, 0}
  	o := optimsmall.Options[float64]{XtolAbs: 1e-12, XtolRel: 1e-12, FtolAbs: 1e-14, FtolRel: 1e-14, Gtol: 1e-6, MaxIter: 1000, MaxEvals: 10000}
  	work := make([]float64, optimsmall.BfgsFdWorkLen(len(x)))
  	m, err := optimsmall.BfgsFd(f, x, &o, work)
  	if err != nil {
  		fmt.Println("error:", err)
  		return
  	}
  	fmt.Printf("x = %.3f %.3f, stop = %d\n", x[0], x[1], int(m.Stop))
  }
  ```

  Printed result:

  ```text
  x = 1.000 -2.000, stop = 1
  ```

- **Method:** As `Bfgs`, with the central-difference slopes of `GradientFd`. Set `Gtol` to about 1e-6, not lower.

### `Lbfgs`

- **In plain words:** Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. It keeps only the last few steps, so it needs little memory.

- **Call:**

  ```go
  func Lbfgs[T Float](f func(x, g []T) T, x []T, history int, options *Options[T], work []T) (Minimum[T], error)
  ```

  `T` is `float64` or `float32`. The `float32` call has the same name: give `float32` values.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f` | `func(x, g []T) T` | input list to output units | Your rule. It writes the slopes into `g` and gives the value. | Gives a number for each input. |
  | `x` | `[]T` | input units | The start point. The best point replaces it. | At least 1 number. Each finite. |
  | `history` | `int` | count | How many past steps to keep (5 to 20 is usual). | At least 1. |
  | `options` | `*Options[T]` | see Number types | Search settings. `nil` selects the defaults. Set `Gtol`: its default is 0. | Each tolerance finite and at least 0. `MaxIter` and `MaxEvals` at least 1. |
  | `work` | `[]T` | none | Spare numbers. The function uses them for its calculations. | At least the work length of the function. |

- **Result:** `Minimum[T]`: `Value` (the best value), `Iterations`, `Evaluations`, `Jacobians` (the count of slope calls) and `Stop` (`StopGradient` or `StopTolerance`). The best point is in `x`.

- **Errors:**
  - `*InvalidInputError` (`errors.Is(err, ErrInvalidInput)`): `x` is empty or holds a number that is not finite, an option is not valid, `history` is below 1, or `work` is too short. Correct the input that the message names.
  - `*NonFiniteValueError` (`errors.Is(err, ErrNonFiniteValue)`): The value or a slope at the start is not finite. Start where the rule is defined.
  - `*IterationLimitError` (`errors.Is(err, ErrIterationLimit)`): The search reached `MaxIter` or `MaxEvals`, or the line search failed, for example for a rule without a lowest value. The best point is in `x`.

- **Example:**

  ```go
  package main

  import (
  	"fmt"

  	optimsmall "ricemath.com/optim-small"
  )

  func main() {
  	f := func(x, g []float64) float64 {
  		g[0], g[1] = 2*(x[0]-1), 2*(x[1]+2)
  		return (x[0]-1)*(x[0]-1) + (x[1]+2)*(x[1]+2)
  	}
  	x := []float64{0, 0}
  	o := optimsmall.Options[float64]{XtolAbs: 1e-12, XtolRel: 1e-12, FtolAbs: 1e-14, FtolRel: 1e-14, Gtol: 1e-8, MaxIter: 1000, MaxEvals: 10000}
  	work := make([]float64, optimsmall.LbfgsWorkLen(len(x), 5))
  	m, err := optimsmall.Lbfgs(f, x, 5, &o, work)
  	if err != nil {
  		fmt.Println("error:", err)
  		return
  	}
  	fmt.Printf("x = %.3f %.3f, stop = %d\n", x[0], x[1], int(m.Stop))
  }
  ```

  Printed result:

  ```text
  x = 1.000 -2.000, stop = 1
  ```

- **Method:** It keeps the last `history` pairs of step and slope change, and forms the step with the two-loop product.

### `OdrFit`

- **In plain words:** Fits a model when both x and y have errors, and you can give the slopes of the model.

- **Call:**

  ```go
  func OdrFit[T Float](model func(x, beta, out []T), deriv func(x, beta, g, xd []T), data *OdrData[T], beta []T, out OdrOut[T], options *Options[T], work []T) (OdrOutcome[T], error)
  ```

  `T` is `float64` or `float32`.

- **Inputs:** `model(x, beta, out)` writes the `q` model values at the `m` x values. `deriv(x, beta, g, xd)` writes `df/dbeta` (`q` by `p`) into `g` and `df/dx` (`q` by `m`) into `xd`, row by row. `data` is an `*OdrData[T]` with `N` points, `M` x values and `Q` y values per point, and the lists `X`, `Y`, `SigmaX`, `SigmaY` (row by row; the deviations are at least 0). `beta` holds the start values (1 to 32; `M` and `Q` at most 8; `N*Q` at least `p`) and gets the result. `out` is an `OdrOut[T]` with `Delta` (`N*M` numbers) and `Cov` (`p*p` numbers). `options` is `nil` for the defaults. `work` holds at least `OdrWorkLen(N, p, M, Q)` numbers.

- **Result:** the best `beta` (in place), the corrections of x in `out.Delta`, the first-order covariance of `beta` in `out.Cov`, and `OdrOutcome[T]`: `S` (the sum of squares), `Dof` (`N*Q-p`, without fixed parameters), `Scale` (`S/Dof`; multiply `Cov` by it to scale it), `Iterations`, `Evaluations` and `Stop`.

- **Errors:** `*InvalidInputError` (an input is not valid; the message names it), `*NotPositiveDefiniteError` (the matrix of a point is singular; `Column` is the number of the point), `*NonFiniteValueError` (the model is not finite) and `*IterationLimitError` (the search reached `MaxIter` or `MaxEvals`). A panic of a callback is not caught.

- **Example** (the test `ExampleOdrFit` in `odr_example_test.go` runs it):

  ```golang
  x := []float64{0, 1, 2, 3, 4}
  y := []float64{1, 3, 5, 7, 9}
  sx := []float64{0.1, 0.1, 0.1, 0.1, 0.1}
  sy := []float64{0.2, 0.2, 0.2, 0.2, 0.2}
  data := &optimsmall.OdrData[float64]{N: 5, M: 1, Q: 1, X: x, Y: y, SigmaX: sx, SigmaY: sy}
  model := func(x, b, out []float64) { out[0] = b[0] + b[1]*x[0] }
  deriv := func(x, b, g, xd []float64) { g[0], g[1], xd[0] = 1, x[0], b[1] }
  beta := []float64{0, 1}
  out := optimsmall.OdrOut[float64]{Delta: make([]float64, 5), Cov: make([]float64, 4)}
  work := make([]float64, optimsmall.OdrWorkLen(5, 2, 1, 1))
  r, err := optimsmall.OdrFit(model, deriv, data, beta, out, nil, work)
  fmt.Printf("err = %v, b0 = %.4f, b1 = %.4f, S < 1e-9: %v, dof = %d\n", err, beta[0], beta[1], r.S < 1e-9, r.Dof)
  ```

  Printed result:

  ```text
  err = <nil>, b0 = 1.0000, b1 = 2.0000, S < 1e-9: true, dof = 3
  ```

### `OdrFitCov`

- **In plain words:** Fits a model when both x and y have errors that are linked, with one covariance matrix for each point.

- **Call:**

  ```go
  func OdrFitCov[T Float](model func(x, beta, out []T), deriv func(x, beta, g, xd []T), data *OdrDataCov[T], beta []T, out OdrOut[T], options *Options[T], work []T) (OdrOutcome[T], error)
  ```

  `T` is `float64` or `float32`.

- **Inputs:** `model(x, beta, out)` writes the `q` model values at the `m` x values. `deriv(x, beta, g, xd)` writes `df/dbeta` (`q` by `p`) into `g` and `df/dx` (`q` by `m`) into `xd`, row by row. `data` is an `*OdrData[T]` with `N` points, `M` x values and `Q` y values per point, and the lists `X`, `Y`, `SigmaX`, `SigmaY` (row by row; the deviations are at least 0). `beta` holds the start values (1 to 32; `M` and `Q` at most 8; `N*Q` at least `p`) and gets the result. `out` is an `OdrOut[T]` with `Delta` (`N*M` numbers) and `Cov` (`p*p` numbers). `options` is `nil` for the defaults. `work` holds at least `OdrWorkLen(N, p, M, Q)` numbers. Here `data` is an `*OdrDataCov[T]`: `Cov` holds for each point a symmetric matrix of side `M+Q` (x first, then y) in squared units, and there are no `SigmaX` and `SigmaY`.

- **Result:** the best `beta` (in place), the corrections of x in `out.Delta`, the first-order covariance of `beta` in `out.Cov`, and `OdrOutcome[T]`: `S` (the sum of squares), `Dof` (`N*Q-p`, without fixed parameters), `Scale` (`S/Dof`; multiply `Cov` by it to scale it), `Iterations`, `Evaluations` and `Stop`.

- **Errors:** `*InvalidInputError` (an input is not valid; the message names it), `*NotPositiveDefiniteError` (the matrix of a point is singular; `Column` is the number of the point), `*NonFiniteValueError` (the model is not finite) and `*IterationLimitError` (the search reached `MaxIter` or `MaxEvals`). A panic of a callback is not caught.

- **Example:** call it as `OdrFit` is called in its example, with the change in **Inputs**.

### `OdrFitFd`

- **In plain words:** Fits a model when both x and y have errors, and you cannot give the slopes of the model.

- **Call:**

  ```go
  func OdrFitFd[T Float](model func(x, beta, out []T), data *OdrData[T], beta []T, out OdrOut[T], options *Options[T], work []T) (OdrOutcome[T], error)
  ```

  `T` is `float64` or `float32`.

- **Inputs:** `model(x, beta, out)` writes the `q` model values at the `m` x values. `deriv(x, beta, g, xd)` writes `df/dbeta` (`q` by `p`) into `g` and `df/dx` (`q` by `m`) into `xd`, row by row. `data` is an `*OdrData[T]` with `N` points, `M` x values and `Q` y values per point, and the lists `X`, `Y`, `SigmaX`, `SigmaY` (row by row; the deviations are at least 0). `beta` holds the start values (1 to 32; `M` and `Q` at most 8; `N*Q` at least `p`) and gets the result. `out` is an `OdrOut[T]` with `Delta` (`N*M` numbers) and `Cov` (`p*p` numbers). `options` is `nil` for the defaults. `work` holds at least `OdrWorkLen(N, p, M, Q)` numbers. There is no `deriv`; the model must be smooth.

- **Result:** the best `beta` (in place), the corrections of x in `out.Delta`, the first-order covariance of `beta` in `out.Cov`, and `OdrOutcome[T]`: `S` (the sum of squares), `Dof` (`N*Q-p`, without fixed parameters), `Scale` (`S/Dof`; multiply `Cov` by it to scale it), `Iterations`, `Evaluations` and `Stop`.

- **Errors:** `*InvalidInputError` (an input is not valid; the message names it), `*NotPositiveDefiniteError` (the matrix of a point is singular; `Column` is the number of the point), `*NonFiniteValueError` (the model is not finite) and `*IterationLimitError` (the search reached `MaxIter` or `MaxEvals`). A panic of a callback is not caught.

- **Example:** call it as `OdrFit` is called in its example, with the change in **Inputs**.

### `OdrFitImplicit`

- **In plain words:** Fits a curve given by an equation, such as a circle or an ellipse, to measured points with errors.

- **Call:**

  ```go
  func OdrFitImplicit[T Float](model func(x, beta, out []T), deriv func(x, beta, g, xd []T), data *OdrData[T], beta []T, out OdrOut[T], options *Options[T], work []T) (OdrOutcome[T], error)
  ```

  `T` is `float64` or `float32`.

- **Inputs:** `model(x, beta, out)` writes the `q` model values at the `m` x values. `deriv(x, beta, g, xd)` writes `df/dbeta` (`q` by `p`) into `g` and `df/dx` (`q` by `m`) into `xd`, row by row. `data` is an `*OdrData[T]` with `N` points, `M` x values and `Q` y values per point, and the lists `X`, `Y`, `SigmaX`, `SigmaY` (row by row; the deviations are at least 0). `beta` holds the start values (1 to 32; `M` and `Q` at most 8; `N*Q` at least `p`) and gets the result. `out` is an `OdrOut[T]` with `Delta` (`N*M` numbers) and `Cov` (`p*p` numbers). `options` is `nil` for the defaults. `work` holds at least `OdrWorkLen(N, p, M, Q)` numbers. The model writes one value that is 0 on the curve. `Y` and `SigmaY` are ignored. Give `SigmaX` for every x value.

- **Result:** the best `beta` (in place), the corrections of x in `out.Delta`, the first-order covariance of `beta` in `out.Cov`, and `OdrOutcome[T]`: `S` (the sum of squares), `Dof` (`N*Q-p`, without fixed parameters), `Scale` (`S/Dof`; multiply `Cov` by it to scale it), `Iterations`, `Evaluations` and `Stop`.

- **Errors:** `*InvalidInputError` (an input is not valid; the message names it), `*NotPositiveDefiniteError` (the matrix of a point is singular; `Column` is the number of the point), `*NonFiniteValueError` (the model is not finite) and `*IterationLimitError` (the search reached `MaxIter` or `MaxEvals`). A panic of a callback is not caught.

- **Example:** call it as `OdrFit` is called in its example, with the change in **Inputs**.

### `OdrFixed`

- **In plain words:** Fits as `odr_fit`, with some parameters held fixed and with lower and upper bounds.

- **Call:**

  ```go
  func OdrFixed[T Float](model func(x, beta, out []T), deriv func(x, beta, g, xd []T), data *OdrData[T], limits *OdrLimits[T], beta []T, out OdrOut[T], options *Options[T], work []T) (OdrOutcome[T], error)
  ```

  `T` is `float64` or `float32`.

- **Inputs:** `model(x, beta, out)` writes the `q` model values at the `m` x values. `deriv(x, beta, g, xd)` writes `df/dbeta` (`q` by `p`) into `g` and `df/dx` (`q` by `m`) into `xd`, row by row. `data` is an `*OdrData[T]` with `N` points, `M` x values and `Q` y values per point, and the lists `X`, `Y`, `SigmaX`, `SigmaY` (row by row; the deviations are at least 0). `beta` holds the start values (1 to 32; `M` and `Q` at most 8; `N*Q` at least `p`) and gets the result. `out` is an `OdrOut[T]` with `Delta` (`N*M` numbers) and `Cov` (`p*p` numbers). `options` is `nil` for the defaults. `work` holds at least `OdrWorkLen(N, p, M, Q)` numbers. `limits` is an `*OdrLimits[T]` with the optional lists `Fixed` (`p` flags), `Lower` and `Upper` (`p` numbers each, none NaN); `nil` means no limits.

- **Result:** the best `beta` (in place), the corrections of x in `out.Delta`, the first-order covariance of `beta` in `out.Cov`, and `OdrOutcome[T]`: `S` (the sum of squares), `Dof` (`N*Q-p`, without fixed parameters), `Scale` (`S/Dof`; multiply `Cov` by it to scale it), `Iterations`, `Evaluations` and `Stop`.

- **Errors:** `*InvalidInputError` (an input is not valid; the message names it), `*NotPositiveDefiniteError` (the matrix of a point is singular; `Column` is the number of the point), `*NonFiniteValueError` (the model is not finite) and `*IterationLimitError` (the search reached `MaxIter` or `MaxEvals`). A panic of a callback is not caught.

- **Example:** call it as `OdrFit` is called in its example, with the change in **Inputs**.

### `OdrWorkLen`

- **In plain words:** Tells you how many spare numbers the fits with errors in x and y need.

- **Call:**

  ```go
  func OdrWorkLen(n, p, m, q int) int
  ```

- **Inputs:** `n` points, `p` parameters, `m` x values and `q` y values of a point, all whole numbers.

- **Result:** the length of `work`: `n*m + 2*p*p + 4*p + m*m + 2*q*q + 3*m*q + 2*q*p + 3*q + 2*m`. It stops at the largest `int` for a huge input.

- **Errors:** none.

- **Example:**

  ```golang
  fmt.Println(optimsmall.OdrWorkLen(10, 2, 1, 1))
  ```

  Printed result:

  ```text
  41
  ```


## Errors

A function returns an `error` value. It does not panic on bad input. Each error is a pointer to one of 4 types. Each type matches its sentinel with `errors.Is`. Read the fields with `errors.As`.

| Type | Sentinel | Fields | Text |
| --- | --- | --- | --- |
| `*InvalidInputError` | `ErrInvalidInput` | `Name`, `Reason` | `invalid input <name>: <reason>` |
| `*NonFiniteValueError` | `ErrNonFiniteValue` | `Evaluations` | `non-finite function value at the start (<n> evaluations)` |
| `*IterationLimitError[T]` | `ErrIterationLimit` | `X`, `Value`, `Iterations`, `Evaluations` | `limit reached after <i> iterations and <e> evaluations, best value <v>` |
| `*NotPositiveDefiniteError` | `ErrNotPositiveDefinite` | `Column` | `matrix not positive definite at column <c>` |

Test an error like this:

```go
var invalid *optimsmall.InvalidInputError
if errors.Is(err, optimsmall.ErrInvalidInput) && errors.As(err, &invalid) {
	fmt.Println(invalid.Name, invalid.Reason)
}
```

`IterationLimitError` holds the best point that the search found. Use it when you accept an answer that is not fully converged.

## Number types

Each function is generic over the type set `Float`: `float32` and `float64`. The `T` in a signature is one of them. All values of one call have the same type. The unit of each value is the unit that you give. The library does not convert units.

`Options[T]` holds the search settings. Pass `nil` to select the defaults.

| Field | Type | Meaning | Default |
| --- | --- | --- | --- |
| `XtolAbs` | `T` | Absolute tolerance on the input, in input units | square root of the machine epsilon |
| `XtolRel` | `T` | Relative tolerance on the input, no unit | square root of the machine epsilon |
| `FtolAbs` | `T` | Absolute tolerance on the value, in value units | the machine epsilon |
| `FtolRel` | `T` | Relative tolerance on the value, no unit | the machine epsilon |
| `Gtol` | `T` | Tolerance on the slope, used by the fit functions | 0 |
| `MaxIter` | `uint32` | Most iterations | 10000 |
| `MaxEvals` | `uint32` | Most calls of your rule | 100000 |

The machine epsilon is 2^-52 for `float64` and 2^-23 for `float32`. `Options.Validate()` gives an `*InvalidInputError` that names the first wrong field.

`Stop` tells why a search ended. `StopTolerance`, `StopGradient`, `StopSmallStep` and `StopNoProgress` have the values 0 to 3. `Stop.String()` gives the name.

Go does not have an exact `float32` version of its math functions. Go computes them in `float64` and then rounds.

## Accuracy

The Go functions take the same steps as the Rust code. The test suite of this package ran each Go function on all 493 test rows that apply to it. The rows come from a high-precision reference calculation and from the Rust results. Each Go result is inside the bound of its row. The bounds are the same as the bounds of the Rust tests.

In the cgo comparison, 375 of 383 successful value rows have the same bits as the Rust result. The other 8 differ in the last bits. The largest difference that the tests accept for a row is the bound of that row. No row is above its bound.

The reason for the small differences is that the functions of Go `math` are not the same algorithms as the libm functions of Rust, and Go computes the `float32` ones in `float64`. A Go result can therefore differ from the Rust result in the last bits. It is not bit-identical.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-optim-small/blob/main/CHANGELOG.md).

- **Released:** the Go module `ricemath.com/optim-small` v0.1.2 is on the Go module proxy. Install it with `go get ricemath.com/optim-small@v0.1.2`. You can also build the package from a checkout.
- The version number is the same in the whole repository. The functions are the same as in Rust 0.1.0 and 0.1.1.

## Help

To report a fault or ask a question, open an issue: https://github.com/ricemath/ricemath-optim-small/issues

## Technical notes

This section is for maintainers.

### Go and Rust results

The Go functions take the steps of the Rust code. A product that feeds a sum is written `T(x*y) + z`, so no architecture fuses it into an FMA. The Go tests replay the test rows of the repository.

### cgo package

Import `ricemath.com/optim-small/cgo` as `optimsmallcgo`. Build the static library from the repository root before you build the Go package:

```sh
cargo build --release -p ricemath-optim-small-capi
```

With cgo enabled and a C compiler installed, this package returns the Rust float64 results through the C library. It accepts the `Options[float64]` of the pure Go package and returns its result and error types, so `errors.As` works. It covers the C header's scalar solvers, Cholesky factor and solve, covariance, finite differences, Nelder-Mead, Powell, Levenberg-Marquardt and the work length helpers. Newer methods that have no C export stay pure Go; the package comment lists them. With `CGO_ENABLED=0`, only the package documentation builds. Callbacks run synchronously. They must not keep their borrowed slices, and they must not panic across the C boundary.

One run of `cd go && go test -run ^ -bench . -benchtime 1x ./cgo/` on an Intel Xeon 2.80 GHz (linux/amd64):

| Benchmark | ns/op |
| --- | ---: |
| PowellWorkLenGo | 994.0 |
| PowellWorkLenCgo | 2729 |
| GoldenGo | 3429 |
| GoldenCgo | 39402 |

These single-iteration measurements include cold-call cost. They are not stable. `Golden` crosses the C boundary for each Go callback. Choose pure Go by default for portability and lower call cost. Choose cgo when you need the Rust implementation and its results. The agreement tests replay all 493 applicable rows: 375 of 383 successful value rows matched bits in this run, and all met their bounds and the cross-package agreement bound.

### Checks in the gate

The Go steps of `tools/gate.sh` are: gofumpt, goimports, go vet, staticcheck, golangci-lint with `go/.golangci.yml`, `go test -race`, and cross builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x. The test `go/docs_test.go` runs each example of this page and compares its output with the text block after it. It also checks that the Perl page prints the same text for each function.

Each release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.2`. The version is the version of the Rust crate. Version 0 makes no stability promise.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->


### OdrFitModel

```go
func OdrFitModel[T Float](model uint32, data *OdrData[T], beta []T, out OdrOut[T], options *Options[T], work []T) (OdrOutcome[T], error)
```

Fits a built-in model without callbacks. Codes: 0 line, 1 polynomial (1 to 6
coefficients in ascending order), 2 `a*exp(b*x)`, 3 `a*x^b`, 4 implicit circle
with parameters `[cx, cy, radius]`. Line, exponential and power law take two
parameters. `data.M` and `data.Q` are inferred: 2 and 1 for the circle, 1 and 1
otherwise. All other inputs, units, outputs and errors are those of `OdrFit`;
size `work` with `OdrWorkLen`. Circle fits ignore `Y` and `SigmaY`.
Unknown codes and wrong parameter counts return `InvalidInputError` with field
`model` or `beta` before changing output. The replay test reads `tests/data/odr.tsv`.

Batch calls pending: `rm_optimsmall_curve_inverse_batch`, `rm_optimsmall_curve_inverse_batch_f32`, `rm_optimsmall_curve_value_batch`, `rm_optimsmall_curve_value_batch_f32`: the other languages get the batch calls with a later task.
