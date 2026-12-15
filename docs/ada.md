<!-- user-page -->
# ricemath-optim-small for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library finds the lowest point of a function. It has searches for one input, searches for several inputs, curve fitting by least squares, and Cholesky tools for matrices. It is a native Ada 2022 package. It needs no C library. The same text is on [ricemath.com](https://ricemath.com/optimsmall).

Each function returns its result as a value. An error is a value too: no exception is raised. The packages are generic. Instantiate them with `Float` or `Long_Float`.

## Install

With Alire:

```sh
alr with ricemath_optim_small
```

From a clone of the repository:

```sh
git clone https://github.com/ricemath/ricemath-optim-small
cd ricemath-optim-small
gprbuild -P ada/ricemath_optim_small.gpr
```

Then add `with "ricemath_optim_small.gpr";` to your project file.

## Use

Each function is in a generic package. Instantiate `Generic_Types` first, then the package that you need. The packages are `Generic_Golden`, `Generic_Bracket`, `Generic_Brent`, `Generic_Linalg`, `Generic_Lm`, `Generic_Nelder_Mead` and `Generic_Powell`. Vectors start at index 0. A tolerance or a bound has the units of your input.

The result is a record with the field `Ok`. When `Ok` is true, read `Item`. When `Ok` is false, read `Error` and use `Types.Message (Error)` to get the text. The error kinds are `Invalid_Input`, `Non_Finite_Value`, `Iteration_Limit` and `Not_Positive_Definite`.

Not in this language: covariance, gradient_fd, jacobian_fd. The Ada package uses finite differences inside `Levenberg_Marquardt_FD` only.

## Example

The program below is `ada/examples/optim_example.adb`. A test keeps it equal to this page.

```ada
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Golden;
with Ricemath_Optim_Small.Generic_Nelder_Mead;

package body Optim_Example is
   package Types is new Ricemath_Optim_Small.Generic_Types (Long_Float);
   package Golden is new
     Ricemath_Optim_Small.Generic_Golden (Long_Float, Types);
   package Simplex is new
     Ricemath_Optim_Small.Generic_Nelder_Mead (Long_Float, Types);

   function Parabola (X : Long_Float) return Long_Float
   is ((X - 2.0) * (X - 2.0));

   function Bowl (X : Simplex.Vector) return Long_Float
   is ((X (0) - 1.0) ** 2 + (X (1) + 3.0) ** 2);

   function Milli (V : Long_Float) return String;
   function Milli (V : Long_Float) return String is
   begin
      return
        Ada.Strings.Fixed.Trim
          (Integer'Image (Integer (V * 1000.0)), Ada.Strings.Left);
   end Milli;

   procedure Run (Put : not null access procedure (Line : String)) is
      Options : constant Types.Options_Type := Types.Default_Options;
      Worse   : constant Types.Options_Type :=
        (Options with delta Xtol_Abs => -1.0);
      Line    : constant Golden.Scalar_Result :=
        Golden.Golden (Parabola'Access, 0.0, 5.0, Options);
      X       : Simplex.Vector := [0 => 0.0, 1 => 0.0];
      Work    : constant Simplex.Vector
        (0 .. Natural (Simplex.Work_Len (2)) - 1) := [others => 0.0];
      Fit     : constant Simplex.Fit_Result :=
        Simplex.Nelder_Mead (Bowl'Access, X, Options, Work);
      Bad     : constant Golden.Scalar_Result :=
        Golden.Golden (Parabola'Access, 0.0, 5.0, Worse);
   begin
      if Line.Ok then
         Put ("golden: x = " & Milli (Line.Item.X) & " / 1000");
      end if;
      if Fit.Ok then
         Put
           ("nelder_mead: x = " & Milli (X (0)) & " / 1000, y = " &
            Milli (X (1)) & " / 1000");
      end if;
      if not Bad.Ok then
         Put ("error: " & Types.Message (Bad.Error));
      end if;
   end Run;
end Optim_Example;
```

The output is:

```text
golden: x = 2000 / 1000
nelder_mead: x = 1000 / 1000, y = -3000 / 1000
error: invalid input xtol_abs: must be finite and at least 0
```

The last line is the error case. A negative `Xtol_Abs` is not valid, so `Golden` returns an error.

## Functions

### `Golden`

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search.

**Ada call:** `Golden.Golden (Objective'Access, A, B, Options)`

**Types:** `Golden` is an instance of `Generic_Golden (Long_Float, Types)`. `Objective` is `not null access function (X : Long_Float) return Long_Float`. `A` and `B` are `Long_Float`. `Options` is `Types.Options_Type`. The result type is `Golden.Scalar_Result`. An error is in the field `Error`, not an exception.

**Inputs:**
- `f`: your rule. It takes one number and gives one number.
- `a`, `b`: the two limits of the interval, in either order, in the units of your input. Each must be finite and they must differ.
- `options`: the search settings. Each tolerance must be finite and at least 0. `max_iter` and `max_evals` must be at least 1.

**Result:** the best input `x`, its value, the last interval, the number of iterations and evaluations, and the reason for the stop.

**It fails when:** `a` or `b` is not finite, `a` equals `b`, or an option is not valid. It also fails when both first values are not finite numbers, or when the search reaches `max_iter` or `max_evals`.

**Method:** It cuts the interval by the golden ratio at each step, and keeps the part that holds the lower point.

**Example:**

```ada
Answer := Golden.Golden (Objective'Access, A, B, Options);
```

### `Bracket_Min`

**In plain words:** Finds an interval that surely holds a valley, when you only know two start points. Use it before `golden` or `brent_min` when you do not know where to search.

**Ada call:** `Bracket.Bracket_Min (Objective'Access, A, B, Options)`

**Types:** `Bracket` is an instance of `Generic_Bracket`. The arguments are the same as for `Golden`. The result type is `Bracket.Bracket_Result`. An error is in the field `Error`, not an exception.

**Inputs:**
- `f`: your rule. It takes one number and gives one number.
- `a`, `b`: two different start points, in the units of your input. Each must be a finite number. They are not an interval.
- `options`: the search settings. Each tolerance must be finite and at least 0. `max_iter` and `max_evals` must be at least 1. Only `max_evals` limits this search.

**Result:** three points `a`, `b`, `c` with their values `fa`, `fb`, `fc`, and the number of evaluations. The middle value `fb` is not above the outer values.

**It fails when:** `a` or `b` is not finite, `a` equals `b`, or an option is not valid. It also fails when `f(a)` is not a finite number, or when the search uses all `max_evals` calls (for example, when the curve only goes down).

**Method:** It walks downhill with steps that grow by the golden ratio, until the curve goes up again.

**Example:**

```ada
Answer := Bracket.Bracket_Min (Objective'Access, A, B, Options);
```

### `Brent_Min`

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth.

**Ada call:** `Brent.Brent_Min (Objective'Access, A, B, Options)`

**Types:** `Brent` is an instance of `Generic_Brent`. The arguments are the same as for `Golden`. The result type is `Brent.Scalar_Result`. An error is in the field `Error`, not an exception.

**Inputs:**
- `f`: your rule. It takes one number and gives one number.
- `a`, `b`: the two limits of the interval, in either order, in the units of your input. Each must be finite and they must differ.
- `options`: the search settings. Each tolerance must be finite and at least 0. `max_iter` and `max_evals` must be at least 1.

**Result:** the best input `x`, its value, the last interval, the number of iterations and evaluations, and the reason for the stop.

**It fails when:** `a` or `b` is not finite, `a` equals `b`, or an option is not valid. It also fails when the first value is not a finite number, or when the search reaches `max_iter` or `max_evals`.

**Method:** It fits a parabola through the best points and jumps to its lowest point. When the jump is not good, it takes a golden-ratio step.

**Example:**

```ada
Answer := Brent.Brent_Min (Objective'Access, A, B, Options);
```

### `Cholesky_Factor`

**In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.

**Ada call:** `Linalg.Cholesky_Factor (A, N, Status)`

**Types:** `A` is a `Linalg.Vector` that starts at index 0, row by row. `N` is a `Natural`. The factor replaces `A`. `Status` is an `out` parameter. The result type is `Linalg.Status`. An error is in the field `Error`, not an exception.

**Inputs:**
- `a`: the matrix, row by row. It needs at least `n` times `n` numbers. Only the lower triangle counts. The triangle is replaced by the result.
- `n`: the size of the matrix. It must be at least 1.

**Result:** nothing. The lower triangle of `a` holds the factor.

**It fails when:** `n` is 0, or `a` is too short. It also fails when the matrix is not positive definite (a pivot is not above zero, or is not a number). Some columns of `a` may then be changed.

**Method:** It writes the matrix A as L times the mirror of L, column by column.

**Example:**

```ada
Answer := Linalg.Cholesky_Factor (A, N, Status);
```

### `Cholesky_Solve`

**In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.

**Ada call:** `Linalg.Cholesky_Solve (L, N, B, Status)`

**Types:** `L` is the factor, `N` is a `Natural`. The answer replaces the `Linalg.Vector` `B`. The result type is `Linalg.Status`. An error is in the field `Error`, not an exception.

**Inputs:**
- `l`: the factor from `cholesky_factor`, row by row. It needs at least `n` times `n` numbers.
- `n`: the size of the matrix. It must be at least 1.
- `b`: the right-hand side. It needs at least `n` numbers. The answer replaces the first `n` of them.

**Result:** nothing. The answer is in `b`. Its units are the units of `b` divided by the units of the matrix.

**It fails when:** `n` is 0, `l` is too short, or `b` is too short. `b` is not changed in these cases. The function does not check that the factor is good.

**Method:** It solves with the triangle forward, and then with its mirror backward.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

**Example:**

```ada
Answer := Linalg.Cholesky_Solve (L, N, B, Status);
```

### `Lm_Work_Len`

**In plain words:** Tells you how many spare numbers the two fitting functions need. Call it before you make the `work` list.

**Ada call:** `Lm.Work_Len (M, N)`

**Types:** `M` and `N` are `Natural`. In Ada the function is `Work_Len` of `Generic_Lm`. The result type is `Long_Long_Integer`. An error is in the field `Error`, not an exception.

**Inputs:**
- `m`: the number of residuals. A whole number.
- `n`: the number of model values. A whole number.

**Result:** the length of `work`, equal to m times n, plus 2 times m, plus 2 times n times n, plus 3 times n.

**It fails when:** it does not fail. For very large numbers the result stops at the largest whole number.

**Method:** It adds the sizes of the table of slopes, the residuals, and the small tables of the step.

**Example:**

```ada
Size : constant Long_Long_Integer := Lm.Work_Len (M, N);
```

### `Levenberg_Marquardt`

**In plain words:** Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best.

**Ada call:** `Lm.Levenberg_Marquardt (Residual'Access, Jacobian'Access, X, M, Options, Work)`

**Types:** `Residual (X, R)` and `Jacobian (X, J)` are procedures that fill `R` and `J`, row by row. `X` and `Work` are `Lm.Vector` that start at index 0. `M` is a `Natural`. The result type is `Lm.Fit_Result`. An error is in the field `Error`, not an exception.

**Inputs:**
- `residual`: your rule. It writes the `m` residuals for the model values it gets.
- `jacobian`: your rule. It writes the `m` by `n` table of slopes, row by row.
- `x`: the start values of the model. It must hold at least one number, and each number must be finite. The best values replace it.
- `m`: the number of residuals. It must be at least the length of `x`.
- `options`: the search settings. Each tolerance must be finite and at least 0. `max_iter` and `max_evals` must be at least 1.
- `work`: spare numbers. It must hold at least `lm_work_len(m, n)` numbers.

**Result:** the final cost (half the sum of the squared residuals), the number of iterations, evaluations and Jacobians, and the reason for the stop. The best values are in `x`.

**It fails when:** `x` is empty or holds a number that is not finite, `m` is less than the length of `x`, an option is not valid, or `work` is too short. It also fails when the first residuals are not finite, or when the search reaches `max_iter` or `max_evals`. The best values are still in `x`.

**Method:** It takes steps that blend the Gauss-Newton step and the steepest descent step, and it solves each step with a Cholesky factorization.

**Example:**

```ada
Answer := Lm.Levenberg_Marquardt (Residual'Access, Jacobian'Access, X, M, Options, Work);
```

### `Levenberg_Marquardt_FD`

**In plain words:** Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write.

**Ada call:** `Lm.Levenberg_Marquardt_FD (Residual'Access, X, M, Options, Work)`

**Types:** As `Levenberg_Marquardt`, without the `Jacobian` procedure. The result type is `Lm.Fit_Result`. An error is in the field `Error`, not an exception.

**Inputs:**
- `residual`: your rule. It writes the `m` residuals for the model values it gets. The library may call it near the edge of the allowed values.
- `x`: the start values of the model. It must hold at least one number, and each number must be finite. The best values replace it.
- `m`: the number of residuals. It must be at least the length of `x`.
- `options`: the search settings. Each tolerance must be finite and at least 0. `max_iter` and `max_evals` must be at least 1.
- `work`: spare numbers. It must hold at least `lm_work_len(m, n)` numbers.

**Result:** the final cost (half the sum of the squared residuals), the number of iterations, evaluations and Jacobians, and the reason for the stop. The best values are in `x`.

**It fails when:** `x` is empty or holds a number that is not finite, `m` is less than the length of `x`, an option is not valid, or `work` is too short. It also fails when a residual is not finite, or when the search reaches `max_iter` or `max_evals`. The best values are still in `x`.

**Method:** It is the same method as `levenberg_marquardt`, with slopes from forward finite differences.

**Example:**

```ada
Answer := Lm.Levenberg_Marquardt_FD (Residual'Access, X, M, Options, Work);
```

### `Nelder_Mead_Work_Len`

**In plain words:** Tells you how many spare numbers `nelder_mead` needs. Call it before you make the `work` list.

**Ada call:** `Simplex.Work_Len (N)`

**Types:** `N` is a `Natural`. In Ada the function is `Work_Len` of `Generic_Nelder_Mead`. The result type is `Long_Long_Integer`. An error is in the field `Error`, not an exception.

**Inputs:**
- `n`: the number of inputs of your rule. A whole number.

**Result:** the length of `work`, equal to (n + 1) times n, plus n + 1, plus 3 times n.

**It fails when:** it does not fail. For a very large `n` the sum can overflow.

**Method:** It adds the sizes of the points of the simplex, their values, the centre and two trial points.

**Example:**

```ada
Size : constant Long_Long_Integer := Simplex.Work_Len (N);
```

### `Nelder_Mead`

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules.

**Ada call:** `Simplex.Nelder_Mead (Bowl'Access, X, Options, Work)`

**Types:** `Bowl` is `not null access function (X : Simplex.Vector) return Long_Float`. `X` and `Work` start at index 0. The result type is `Simplex.Fit_Result`. An error is in the field `Error`, not an exception.

**Inputs:**
- `f`: your rule. It takes a list of numbers and gives one number.
- `x`: the start point. It must hold at least one number, and each number must be finite. The best point replaces it.
- `options`: the search settings. Each tolerance must be finite and at least 0. `max_iter` and `max_evals` must be at least 1.
- `work`: spare numbers. It must hold at least `nelder_mead_work_len(n)` numbers, where `n` is the length of `x`.

**Result:** the best value, the number of iterations and evaluations, and the reason for the stop. The best point is in `x`.

**It fails when:** `x` is empty or holds a number that is not finite, an option is not valid, or `work` is too short. It also fails when the value at the start is not finite, or when the search reaches `max_iter` or `max_evals`. The best point is still in `x`.

**Method:** It moves a small shape of n+1 points (a simplex) downhill by reflection, expansion, contraction and shrink.

**Example:**

```ada
Answer := Simplex.Nelder_Mead (Bowl'Access, X, Options, Work);
```

### `Nelder_Mead_Bounded`

**In plain words:** As `Nelder_Mead`, and every trial point stays inside the bounds `Lower` and `Upper`.

**Ada call:** `Simplex.Nelder_Mead_Bounded (Bowl'Access, X, Lower, Upper, Options, Work)`

**Types:** As `Nelder_Mead`, with the vectors `Lower` and `Upper`, in the units of `X`. The result type is `Simplex.Fit_Result`. An error is in the field `Error`, not an exception.

**Result:** as `Nelder_Mead`.

**It fails when:** as `Nelder_Mead`, or when a bound is not finite, `Lower` is above `Upper`, or `X` is outside the bounds.

**Example:**

```ada
Answer := Simplex.Nelder_Mead_Bounded (Bowl'Access, X, Lower, Upper, Options, Work);
```

### `Powell_Work_Len`

**In plain words:** Tells you how many spare numbers `powell` needs. Call it before you make the `work` list.

**Ada call:** `Direction.Work_Len (N)`

**Types:** `N` is a `Natural`. In Ada the function is `Work_Len` of `Generic_Powell`. The result type is `Long_Long_Integer`. An error is in the field `Error`, not an exception.

**Inputs:**
- `n`: the number of inputs of your rule. A whole number.

**Result:** the length of `work`, equal to n times n, plus 3 times n.

**It fails when:** it does not fail. For a very large `n` the sum can overflow.

**Method:** It adds the sizes of the direction table, the start point, the new direction and a trial point.

**Example:**

```ada
Size : constant Long_Long_Integer := Direction.Work_Len (N);
```

### `Powell`

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth.

**Ada call:** `Direction.Powell (Bowl'Access, X, Options, Work)`

**Types:** As `Nelder_Mead`. The result type is `Direction.Fit_Result`. An error is in the field `Error`, not an exception.

**Inputs:**
- `f`: your rule. It takes a list of numbers and gives one number.
- `x`: the start point. It must hold at least one number, and each number must be finite. The best point replaces it.
- `options`: the search settings. Each tolerance must be finite and at least 0. `max_iter` and `max_evals` must be at least 1.
- `work`: spare numbers. It must hold at least `powell_work_len(n)` numbers, where `n` is the length of `x`.

**Result:** the best value, the number of iterations and evaluations, and the reason for the stop. The best point is in `x`.

**It fails when:** `x` is empty or holds a number that is not finite, an option is not valid, or `work` is too short. It also fails when the value at the start is not finite, or when the search reaches `max_iter` or `max_evals`, or when a line search fails. The best point is still in `x`.

**Method:** It searches for the lowest point along one direction at a time, and then replaces a direction by the net move.

**Example:**

```ada
Answer := Direction.Powell (Bowl'Access, X, Options, Work);
```

### `Powell_Bounded`

**In plain words:** As `Powell`, and every trial point stays inside the bounds `Lower` and `Upper`.

**Ada call:** `Direction.Powell_Bounded (Bowl'Access, X, Lower, Upper, Options, Work)`

**Types:** As `Nelder_Mead_Bounded`. The result type is `Direction.Fit_Result`. An error is in the field `Error`, not an exception.

**Result:** as `Powell`.

**It fails when:** as `Powell`, or when a bound is not finite, `Lower` is above `Upper`, or `X` is outside the bounds.

**Example:**

```ada
Answer := Direction.Powell_Bounded (Bowl'Access, X, Lower, Upper, Options, Work);
```

### Other Ada functions

These functions are in the Ada package and not in the crate root.

### `Cholesky_Logdet`

**Ada call:** `Linalg.Cholesky_Logdet (L, N)`

**Result:** `Types.Result`. Gives 2 times the sum of the natural logs of the pivots of the factor `L`. It has no unit. It returns an `Invalid_Input` error when `N`, `L` or a pivot is not valid.

**Example:**

```ada
Answer := Linalg.Cholesky_Logdet (L, N);
```

### `Cholesky_Inverse`

**Ada call:** `Linalg.Cholesky_Inverse (L, N, Out_M, Status)`

**Result:** `Linalg.Status`. Writes the inverse of `L L^T` into `Out_M`. Its unit is the reciprocal of the unit of the matrix. It writes nothing when an input is not valid.

**Example:**

```ada
Answer := Linalg.Cholesky_Inverse (L, N, Out_M, Status);
```

### `Cholesky_Rank1_Update`

**Ada call:** `Linalg.Cholesky_Rank1_Update (L, N, V, Status)`

**Result:** `Linalg.Status`. Replaces `L` by the factor of `L L^T + V V^T`. `V` is overwritten. It fails with `Invalid_Input` when `N`, `L` or `V` is not valid.

**Example:**

```ada
Answer := Linalg.Cholesky_Rank1_Update (L, N, V, Status);
```

## Release notes

Newest first. Only changes that an Ada user can see.

### 0.1.1 (2026-12-15)

- First release of the Ada package `ricemath_optim_small`.
- It works with `Float` and `Long_Float`.

## Licence

Licensed under the MIT licence or the Apache Licence 2.0, at your option.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-optim-small/issues).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.
