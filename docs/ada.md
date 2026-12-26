<!-- user-page -->
# ricemath-optim-small for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library finds the lowest point of a function. It has searches for one input, searches for several inputs, curve fitting by least squares, and Cholesky tools for matrices. It is a native Ada 2022 package. It needs no C library. The same text is on [ricemath.com](https://ricemath.com/optimsmall).

Each result is a value. An error is a value too. The packages are generic: use `Float` or `Long_Float`.

## Install

The package is not on the Alire index yet, so `alr with ricemath_optim_small` does not work. Use a copy of this repository:

```sh
git clone https://github.com/ricemath/ricemath-optim-small
```

With Alire, add the crate from the copy. The crate name is the `name` in `ada/alire.toml`. Run this in your own crate:

```sh
alr with ricemath_optim_small --use=<path of the copy>/ada
```

Or build with the project file in `ada/` and `gprbuild`:

```sh
gprbuild -P ricemath-optim-small/ada/ricemath_optim_small.gpr
```

When the library is in the Alire index, `alr with` works without `--use`.

## Use

Each function is in a generic package. Instantiate `Generic_Types` first, then the package that you need. The packages are `Generic_Bfgs`, `Generic_Golden`, `Generic_Bracket`, `Generic_Brent`, `Generic_Linalg`, `Generic_Lm`, `Generic_Nelder_Mead` and `Generic_Powell`. Vectors start at index 0. A tolerance or a bound has the units of your input.

The result is a record with the field `Ok`. When `Ok` is true, read `Item`. When `Ok` is false, read `Error` and use `Types.Message (Error)` to get the text. The error kinds are `Invalid_Input`, `Non_Finite_Value`, `Iteration_Limit` and `Not_Positive_Definite`.

Not in this language: covariance, gradient_fd, jacobian_fd.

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

## Calibration curves

The package `Generic_Calibration` has the 11 calibration curve functions. Instantiate it with `Generic_Types`, `Generic_Linalg` and `Generic_Lm`. `Curve_Kind` is `Logistic_4`, `Logistic_5` or `Michaelis_Menten`. The parameters are `P = [a, b, ln c, d]`, `[a, b, ln c, d, g]` and `[vmax, ln km]`; the vector starts at index 0. `Curve_Value` gives the response at a concentration `X` above 0 (0 or more for `Michaelis_Menten`). `Curve_Inverse` gives the concentration for a signal that lies between the two plateaus; a signal on or outside a plateau gives `Invalid_Input` named `y`. A function with two values (`Curve_Value_U`, `Curve_Inverse_U`, `Curve_Half_Response_U`) returns a `Pair_Result` with the value and its standard uncertainty in `Sd`. The program below is `ada/examples/calibration_example.adb`. A test keeps it equal to this page.

```ada
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Calibration;
with Ricemath_Optim_Small.Generic_Linalg;
with Ricemath_Optim_Small.Generic_Lm;

package body Calibration_Example is
   package Types is new Ricemath_Optim_Small.Generic_Types (Long_Float);
   package L is new Ricemath_Optim_Small.Generic_Linalg (Long_Float, Types);
   package M is new Ricemath_Optim_Small.Generic_Lm (Long_Float, Types, L);
   package Cal is new
     Ricemath_Optim_Small.Generic_Calibration (Long_Float, Types, L, M);

   function Micro (V : Long_Float) return String;
   function Micro (V : Long_Float) return String is
      Digits_Text : constant String :=
        Ada.Strings.Fixed.Trim
          (Long_Long_Integer'Image
             (Long_Long_Integer (Long_Float'Rounding (V * 1.0E6))),
           Ada.Strings.Left);
   begin
      return
        Digits_Text (Digits_Text'First .. Digits_Text'Last - 6)
        & "." & Digits_Text (Digits_Text'Last - 5 .. Digits_Text'Last);
   end Micro;

   procedure Run (Put : not null access procedure (Line : String)) is
      P : constant L.Vector := [0.1, 1.3, 0.7, 4.0];
      Y : constant Types.Result := Cal.Curve_Value (Cal.Logistic_4, P, 2.5);
      X : constant Types.Result :=
        Cal.Curve_Inverse (Cal.Logistic_4, P, Y.Value);
      E : constant Types.Result := Cal.Curve_Inverse (Cal.Logistic_4, P, 5.0);
   begin
      if X.Ok and then not E.Ok then
         Put
           ("x = " & Micro (X.Value) & ", error = " & Types.Message (E.Error));
      end if;
   end Run;
end Calibration_Example;
```

Output:

```text
x = 2.500000, error = invalid input y: the signal is outside the two plateaus
```

## Non-negative and bounded least squares

The package `Generic_Nnls` has six functions for least squares with unknowns that cannot be negative or must stay between bounds. Instantiate it with `Generic_Types` and `Generic_Linalg`. `A` is `M` rows and `N` columns (1 to 64), row by row, and `B` has `M` numbers. All vectors start at index 0. `Work` has at least `Nnls_Work_Len (M, N)` = `M * N + 2 * M + 4 * N` entries. After the call its first `N` entries are the dual vector `A'(B - A X)`. The result `Outcome` has `Residual_Norm` (the units of `B`), `Iterations` and `Free_Count`, or the `Error`.

| Function | What it does |
| --- | --- |
| `Nnls (A, M, N, B, X, Work)` | Finds `X >= 0` with the least squares error. |
| `Nnls_Weighted (A, M, N, B, Sigma, X, Work)` | The same, with a standard deviation `Sigma` for each row (above 0, the units of `B`). |
| `Bounded_Least_Squares (A, M, N, B, Lower, Upper, X, Work)` | Finds `Lower <= X <= Upper`; a bound may be infinite. |
| `Nnls_Covariance (A, M, N, X, Residual_Norm, Cov, Work, Status)` | Gives the covariance of the free unknowns (`X > 0`) for the fixed free set; `Work` has `2 * N * N` entries. |
| `Nnls_With_Sum_Constraint (A, M, N, B, Total, X, Work)` | Finds `X >= 0` with `sum (X) = Total`; `Work` has `Nnls_Work_Len (M + 1, N)` entries. |
| `Nnls_Work_Len (M, N)` | Gives the size of `Work`. |

Errors: `Invalid_Input` names the input (`m`, `n`, `a`, `b`, `work`, `sigma`, `lower`, `total`); it is also given when the free columns depend on each other. `Iteration_Limit` is given when `3 * N` passes (`3 * N + 10` with bounds) do not converge. For `A = [1 0; 1 1; 1 2]` and `B = [4, 2, 1]` the call `Nnls (A, 3, 2, B, X, Work)` gives `X = [2.3333, 0.0]` and `Residual_Norm = 2.1602`. The test `Check_Nnls` (`ada/tests/check_nnls.adb`) runs this case and the reference file `tests/data/nnls.tsv`.

## Functions
### `Golden`
**In plain words:** Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search.
**Ada call:** `Golden.Golden (Objective'Access, A, B, Options)` Units: those of your input. **Result:** the best input `x`, its value, the last interval, the number of iterations and evaluations, and the reason for the stop. **Errors:** `a` or `b` is not finite, `a` equals `b`, or an option is not valid. **Example:** `Answer := Golden.Golden (Objective'Access, A, B, Options);`
### `Bracket_Min`
**In plain words:** Finds an interval that surely holds a valley, when you only know two start points. Use it before `golden` or `brent_min` when you do not know where to search.
**Ada call:** `Bracket.Bracket_Min (Objective'Access, A, B, Options)` Units: those of your input. **Result:** three points `a`, `b`, `c` with their values `fa`, `fb`, `fc`, and the number of evaluations. **Errors:** `a` or `b` is not finite, `a` equals `b`, or an option is not valid. **Example:** `Answer := Bracket.Bracket_Min (Objective'Access, A, B, Options);`
### `Brent_Min`
**In plain words:** Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth.
**Ada call:** `Brent.Brent_Min (Objective'Access, A, B, Options)` Units: those of your input. **Result:** the best input `x`, its value, the last interval, the number of iterations and evaluations, and the reason for the stop. **Errors:** `a` or `b` is not finite, `a` equals `b`, or an option is not valid. **Example:** `Answer := Brent.Brent_Min (Objective'Access, A, B, Options);`
### `Cholesky_Factor`
**In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.
**Ada call:** `Linalg.Cholesky_Factor (A, N, Status)` Units: those of your input. **Result:** nothing. **Errors:** `n` is 0, or `a` is too short. **Example:** `Answer := Linalg.Cholesky_Factor (A, N, Status);`
### `Cholesky_Solve`
**In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.
**Ada call:** `Linalg.Cholesky_Solve (L, N, B, Status)` Units: those of your input. **Result:** nothing. **Errors:** `n` is 0, `l` is too short, or `b` is too short. **Example:** `Answer := Linalg.Cholesky_Solve (L, N, B, Status);`
### `Lm_Work_Len`
**In plain words:** Tells you how many spare numbers the two fitting functions need. Call it before you make the `work` list.
**Ada call:** `Lm.Work_Len (M, N)` Units: those of your input. **Result:** the length of `work`, equal to m times n, plus 2 times m, plus 2 times n times n, plus 3 times n. **Errors:** it does not fail. **Example:** `Size : constant Long_Long_Integer := Lm.Work_Len (M, N);`
### `Levenberg_Marquardt`
**In plain words:** Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best.
**Ada call:** `Lm.Levenberg_Marquardt (Residual'Access, Jacobian'Access, X, M, Options, Work)` Units: those of your input. **Result:** the final cost (half the sum of the squared residuals), the number of iterations, evaluations and Jacobians, and the reason for the stop. **Errors:** `x` is empty or holds a number that is not finite, `m` is less than the length of `x`, an option is not valid, or `work` is too short. **Example:** `Answer := Lm.Levenberg_Marquardt (Residual'Access, Jacobian'Access, X, M, Options, Work);`
### `Levenberg_Marquardt_FD`
**In plain words:** Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write.
**Ada call:** `Lm.Levenberg_Marquardt_FD (Residual'Access, X, M, Options, Work)` Units: those of your input. **Result:** the final cost (half the sum of the squared residuals), the number of iterations, evaluations and Jacobians, and the reason for the stop. **Errors:** `x` is empty or holds a number that is not finite, `m` is less than the length of `x`, an option is not valid, or `work` is too short. **Example:** `Answer := Lm.Levenberg_Marquardt_FD (Residual'Access, X, M, Options, Work);`
### `Nelder_Mead_Work_Len`
**In plain words:** Tells you how many spare numbers `nelder_mead` needs. Call it before you make the `work` list.
**Ada call:** `Simplex.Work_Len (N)` Units: those of your input. **Result:** the length of `work`, equal to (n + 1) times n, plus n + 1, plus 3 times n. **Errors:** it does not fail. **Example:** `Size : constant Long_Long_Integer := Simplex.Work_Len (N);`
### `Nelder_Mead`
**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules.
**Ada call:** `Simplex.Nelder_Mead (Bowl'Access, X, Options, Work)` Units: those of your input. **Result:** the best value, the number of iterations and evaluations, and the reason for the stop. **Errors:** `x` is empty or holds a number that is not finite, an option is not valid, or `work` is too short. **Example:** `Answer := Simplex.Nelder_Mead (Bowl'Access, X, Options, Work);`
### `Nelder_Mead_Bounded`
**In plain words:** As `Nelder_Mead`, and every trial point stays inside the bounds `Lower` and `Upper`.
**Ada call:** `Simplex.Nelder_Mead_Bounded (Bowl'Access, X, Lower, Upper, Options, Work)` Units: those of your input. **Result:** as `Nelder_Mead`. **Errors:** as `Nelder_Mead`, or when a bound is not finite, `Lower` is above `Upper`, or `X` is outside the bounds. **Example:** `Answer := Simplex.Nelder_Mead_Bounded (Bowl'Access, X, Lower, Upper, Options, Work);`
### `Powell_Work_Len`
**In plain words:** Tells you how many spare numbers `powell` needs. Call it before you make the `work` list.
**Ada call:** `Direction.Work_Len (N)` Units: those of your input. **Result:** the length of `work`, equal to n times n, plus 3 times n. **Errors:** it does not fail. **Example:** `Size : constant Long_Long_Integer := Direction.Work_Len (N);`
### `Powell`
**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth.
**Ada call:** `Direction.Powell (Bowl'Access, X, Options, Work)` Units: those of your input. **Result:** the best value, the number of iterations and evaluations, and the reason for the stop. **Errors:** `x` is empty or holds a number that is not finite, an option is not valid, or `work` is too short. **Example:** `Answer := Direction.Powell (Bowl'Access, X, Options, Work);`
### `Powell_Bounded`
**In plain words:** As `Powell`, and every trial point stays inside the bounds `Lower` and `Upper`.
**Ada call:** `Direction.Powell_Bounded (Bowl'Access, X, Lower, Upper, Options, Work)` Units: those of your input. **Result:** as `Powell`. **Errors:** as `Powell`, or when a bound is not finite, `Lower` is above `Upper`, or `X` is outside the bounds. **Example:** `Answer := Direction.Powell_Bounded (Bowl'Access, X, Lower, Upper, Options, Work);`
### `Cholesky_Logdet`
**In plain words:** Part of the Ada package, not in the crate root.
**Ada call:** `Linalg.Cholesky_Logdet (L, N)` Units: those of your input. **Result:** `Types.Result`. **Example:** `Answer := Linalg.Cholesky_Logdet (L, N);`
### `Cholesky_Inverse`
**In plain words:** Part of the Ada package, not in the crate root.
**Ada call:** `Linalg.Cholesky_Inverse (L, N, Out_M, Status)` Units: those of your input. **Result:** `Linalg.Status`. **Example:** `Answer := Linalg.Cholesky_Inverse (L, N, Out_M, Status);`
### `Cholesky_Rank1_Update`
**In plain words:** Part of the Ada package, not in the crate root.
**Ada call:** `Linalg.Cholesky_Rank1_Update (L, N, V, Status)` Units: those of your input. **Result:** `Linalg.Status`. **Example:** `Answer := Linalg.Cholesky_Rank1_Update (L, N, V, Status);`
### `Curve_Value`
**In plain words:** Gives the response of the curve at one concentration.
**Ada call:** `Cal.Curve_Value (Cal.Logistic_4, P, X)` Units: those of your readings; `X` is a concentration. **Result:** `Types.Result` with the response. **Errors:** `p` or `x` is not valid (`x` must be above 0; 0 or more for `Michaelis_Menten`). **Example:** `Y := Cal.Curve_Value (Cal.Logistic_4, P, 2.5);`
### `Curve_Gradient`
**In plain words:** Gives the response and its slope with respect to each parameter.
**Ada call:** `Cal.Curve_Gradient (Cal.Logistic_4, P, X, Grad)` Units: as `Curve_Value`. **Result:** the response; `Grad` holds one slope per parameter. **Errors:** `p`, `x` or `grad` is not valid. **Example:** `Y := Cal.Curve_Gradient (Cal.Logistic_4, P, 2.5, Grad);`
### `Curve_Start`
**In plain words:** Finds start values for a fit from the data itself.
**Ada call:** `Cal.Curve_Start (Cal.Logistic_4, X, Y, P, Status)` Units: those of your readings. **Result:** `P` holds the start values. **Errors:** `x`, `y` or `p` is not valid; `y` also when the data has no curve in it. **Example:** `Cal.Curve_Start (Cal.Logistic_4, X, Y, P, Status);`
### `Curve_Work_Len`
**In plain words:** Tells how many spare numbers `Curve_Fit` and `Curve_Covariance` need for `Points` readings.
**Ada call:** `Cal.Curve_Work_Len (Cal.Logistic_4, Points)` Units: entries. **Result:** the length of `Work`. **Errors:** it does not fail. **Example:** `Size : constant Long_Long_Integer := Cal.Curve_Work_Len (Cal.Logistic_4, 8);`
### `Curve_Fit`
**In plain words:** Fits the curve to your readings by weighted least squares.
**Ada call:** `Cal.Curve_Fit (Cal.Logistic_4, X, Y, Weights, P, Options, Work)` Units: weights are `1 / s^2` of each reading. **Result:** the final cost, the number of iterations, evaluations and Jacobians, and the reason for the stop; `P` holds the fitted parameters. **Errors:** an input is not valid, the start is not finite, or the iteration limit is reached. **Example:** `Fit := Cal.Curve_Fit (Cal.Logistic_4, X, Y, W, P, Options, Work);`
### `Curve_Covariance`
**In plain words:** Gives the error bars of the fitted parameters.
**Ada call:** `Cal.Curve_Covariance (Cal.Logistic_4, X, Weights, P, Cost, Cov, Work, Status)` Units: parameter times parameter. **Result:** `Cov` holds the N by N covariance. **Errors:** an input is not valid (more points than parameters are needed), or the matrix is not positive definite. **Example:** `Cal.Curve_Covariance (Cal.Logistic_4, X, W, P, Cost, Cov, Work, Status);`
### `Curve_Value_U`
**In plain words:** Gives the response of the fitted curve and its standard uncertainty.
**Ada call:** `Cal.Curve_Value_U (Cal.Logistic_4, P, Cov, X)` Units: as `Curve_Value`. **Result:** `Pair_Result` with `Value` and `Sd`. **Errors:** as `Curve_Value`, or `cov` is not valid. **Example:** `R := Cal.Curve_Value_U (Cal.Logistic_4, P, Cov, 2.5);`
### `Curve_Inverse`
**In plain words:** Gives the concentration that makes a given reading.
**Ada call:** `Cal.Curve_Inverse (Cal.Logistic_4, P, Y)` Units: those of `X`. **Result:** `Types.Result` with the concentration. **Errors:** `p` is not valid, or `y` is on or outside a plateau (named `y`). **Example:** `X := Cal.Curve_Inverse (Cal.Logistic_4, P, 2.0);`
### `Curve_Inverse_U`
**In plain words:** Gives the concentration for a reading and its standard uncertainty.
**Ada call:** `Cal.Curve_Inverse_U (Cal.Logistic_4, P, Cov, Y, Sigma_Y)` Units: `Sigma_Y` is the standard uncertainty of the reading. **Result:** `Pair_Result` with `Value` and `Sd`. **Errors:** as `Curve_Inverse`, or `cov` or `sigma_y` is not valid. **Example:** `R := Cal.Curve_Inverse_U (Cal.Logistic_4, P, Cov, 2.0, 0.01);`
### `Curve_Half_Response`
**In plain words:** Gives the concentration where the curve is half way between its two plateaus.
**Ada call:** `Cal.Curve_Half_Response (Cal.Logistic_4, P)` Units: those of `X`. **Result:** `Types.Result` with the concentration. **Errors:** `p` is not valid. **Example:** `X := Cal.Curve_Half_Response (Cal.Logistic_4, P);`
### `Curve_Half_Response_U`
**In plain words:** Gives the half-response concentration and its standard uncertainty.
**Ada call:** `Cal.Curve_Half_Response_U (Cal.Logistic_4, P, Cov)` Units: those of `X`. **Result:** `Pair_Result` with `Value` and `Sd`. **Errors:** `p` or `cov` is not valid. **Example:** `R := Cal.Curve_Half_Response_U (Cal.Logistic_4, P, Cov);`
### `Gradient_FD`
**In plain words:** Finds the slopes of a rule with several inputs, at one point. Use it to check a slope or to feed a method that needs slopes.
**Ada call:** `Dif.Gradient_FD (Objective'Access, X, G)` Units: objective units per unit of each input. **Result:** the number of evaluations (2 times the length of `X`); `G` holds one slope per input and `X` is put back. **Errors:** `x` is empty or holds a number that is not finite, `g` is too short, or a sampled value is not finite. **Example:** `Dif.Gradient_FD` on `x**2 + y**3` at `[2.0, 1.0]` gives 4 evaluations and `G = [3.99999999996333, 3.00000000008250]`.
### `Gradient_Richardson`
**In plain words:** As `Gradient_FD`, with one Richardson step for a more exact slope. It costs twice as many evaluations.
**Ada call:** `Dif.Gradient_Richardson (Objective'Access, X, G)` Units: as `Gradient_FD`. **Result:** the number of evaluations (4 times the length of `X`); `G` holds one slope per input. **Errors:** as `Gradient_FD`. **Example:** The same rule and point give 8 evaluations and `G = [4.00000000000000, 2.99999999999993]`.
### `Derivative_Richardson`
**In plain words:** Finds the slope of a rule with one input, by one Richardson step.
**Ada call:** `Dif.Derivative_Richardson (Cube'Access, X)` Units: function units per unit of `X`. **Result:** `Derivative_Result` with `Value` and `Evaluations` (4). **Errors:** `x` is not finite, or a sampled value is not finite. **Example:** For `x**3` at `2.0` the result is 4 evaluations and `Value = 12.0000000000000`.
### `Hessian_FD`
**In plain words:** Finds the table of second slopes (the Hessian) of a rule with several inputs, at one point.
**Ada call:** `Dif.Hessian_FD (Objective'Access, X, Hess)` Units: objective units per unit of input i times unit of input j. **Result:** the number of evaluations, 1 + 2 n + 4 n (n - 1) / 2; `Hess` holds the n by n table row by row and is symmetric; `X` is put back. **Errors:** `x` is empty or holds a number that is not finite, `hess` has less than n times n places, or a sampled value is not finite. **Example:** For `x**2 + y**3` at `[2.0, 1.0]` the result is 9 evaluations, with `Hess (0) = 2.0` and `Hess (3) = 6.0`.
### `Covariance_Unscaled`
**In plain words:** Gives the table of error bars of a fit without the scale of the residuals. It is the inverse of J transposed times J.
**Ada call:** `Cv.Covariance_Unscaled (Jac, M, N, Cov, Work, Status)` Units: parameter times parameter, per unit of residual variance. **Result:** `Cov` holds the N by N table. `Work` needs N times N plus N places. **Errors:** `n` is 0, `m` is not above `n`, `jac`, `cov` or `work` is too short, or the matrix is not positive definite. **Example:** For `Jac = [1, 0, 1, 1, 1, 2]` (3 by 2) `Cov (0) = 0.833333333333334`, `Cov (1) = -0.5` and `Cov (3) = 0.5`.
### `Standard_Errors`
**In plain words:** Gives the standard error of each parameter: the square root of each diagonal entry of the covariance.
**Ada call:** `Cv.Standard_Errors (Cov, N, Se, Status)` Units: the units of the parameter. **Result:** `Se` holds N values. **Errors:** `n` is 0, `cov` or `se` is too short, or a diagonal entry is negative or not finite. Nothing is written then. **Example:** For `Cov = [4, 1, 1, 9]` the result is `Se = [2.0, 3.0]`. With `N = 3` the error is `invalid input cov: must have at least n * n elements`.
### `Correlation`
**In plain words:** Gives the correlation of each pair of parameters, from the covariance. The diagonal is 1.
**Ada call:** `Cv.Correlation (Cov, N, Corr, Status)` Units: no units. **Result:** `Corr` holds the N by N table. **Errors:** `n` is 0, `cov` or `corr` is too short, or a diagonal entry is not above 0 or not finite. Nothing is written then. **Example:** For `Cov = [4, 1, 1, 9]` the entry `Corr (1)` is `0.166666666666667`.
### `Robust_Work_Len`
**In plain words:** Tells you how many spare numbers `Levenberg_Marquardt_Robust` needs. Call it before you make the `work` list.
**Ada call:** `Lm.Robust_Work_Len (M, N)` Units: entries. **Result:** the length of `work`: the length for `Lm.Work_Len`, plus 2 times m, plus n. **Errors:** it does not fail. **Example:** `Size : constant Long_Long_Integer := Lm.Robust_Work_Len (8, 2);` is 64.
### `Levenberg_Marquardt_Robust`
**In plain words:** Fits a model to your measurements when a few measurements are far off. A loss (`Soft_L1`, `Huber`, `Cauchy` or `Arctan`) gives them less weight. `Linear` is the plain fit.
**Ada call:** `Lm.Levenberg_Marquardt_Robust (Residual'Access, Jacobian'Access, Huber, F_Scale, X, M, Options, Work)` Units: `F_Scale` has the units of the residuals. **Result:** as `Levenberg_Marquardt`: the robust cost, the passes, the evaluations and Jacobians, and the reason for the stop. **Errors:** as `Levenberg_Marquardt`, or `work` is shorter than `Robust_Work_Len`, or `f_scale` is not finite or not above 0. **Example:** For the data `[1.0, 1.1, 0.9, 9.0]`, one parameter, `Huber` and `F_Scale = 1.0`, the start `0.0` gives `X (0) = 1.33333332783969`. With `F_Scale = 0.0` the error is `invalid input f_scale: must be finite and positive`.

### `Bfgs`
**In plain words:** Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. It needs far fewer calls than a method without slopes.
**Ada call:** `Bfgs.Bfgs (Objective'Access, X, Options, Work)` Units: those of your input. **Result:** a record `Fit_Result`: when `Ok` is true, `Item` holds the final value, the iterations, evaluations and Jacobians, and the reason for the stop; `X` holds the best point. **Errors:** `Invalid_Input` for `x`, an option, `history` or `work`; `Non_Finite_Value` for the start; `Iteration_Limit`. **Example:** `Answer := Bfgs.Bfgs (Objective'Access, X, Options, Work);`
### `Bfgs_Work_Len`
**In plain words:** Tells you how many spare numbers `bfgs` needs. Call it before you make the `work` list.
**Ada call:** `Bfgs.Bfgs_Work_Len (N)` Units: entries. **Result:** the length of `work`, as `Long_Long_Integer`. **Errors:** it does not fail. **Example:** `Size : constant Long_Long_Integer := Bfgs.Bfgs_Work_Len (N);`
### `Bfgs_Fd`
**In plain words:** Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. The library finds the slopes by central differences.
**Ada call:** `Bfgs.Bfgs_Fd (Objective'Access, X, Options, Work)` Units: those of your input. **Result:** a record `Fit_Result`: when `Ok` is true, `Item` holds the final value, the iterations, evaluations and Jacobians, and the reason for the stop; `X` holds the best point. **Errors:** `Invalid_Input` for `x`, an option, `history` or `work`; `Non_Finite_Value` for the start; `Iteration_Limit`. **Example:** `Answer := Bfgs.Bfgs_Fd (Objective'Access, X, Options, Work);`
### `Bfgs_Fd_Work_Len`
**In plain words:** Tells you how many spare numbers `bfgs_fd` needs. Call it before you make the `work` list.
**Ada call:** `Bfgs.Bfgs_Fd_Work_Len (N)` Units: entries. **Result:** the length of `work`, as `Long_Long_Integer`. **Errors:** it does not fail. **Example:** `Size : constant Long_Long_Integer := Bfgs.Bfgs_Fd_Work_Len (N);`
### `Lbfgs`
**In plain words:** Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. It keeps only the last few steps, so it needs little memory.
**Ada call:** `Bfgs.Lbfgs (Objective'Access, X, History, Options, Work)` Units: those of your input. **Result:** a record `Fit_Result`: when `Ok` is true, `Item` holds the final value, the iterations, evaluations and Jacobians, and the reason for the stop; `X` holds the best point. **Errors:** `Invalid_Input` for `x`, an option, `history` or `work`; `Non_Finite_Value` for the start; `Iteration_Limit`. **Example:** `Answer := Bfgs.Lbfgs (Objective'Access, X, History, Options, Work);`
### `Lbfgs_Work_Len`
**In plain words:** Tells you how many spare numbers `lbfgs` needs. Call it before you make the `work` list.
**Ada call:** `Bfgs.Lbfgs_Work_Len (N, History)` Units: entries. **Result:** the length of `work`, as `Long_Long_Integer`. **Errors:** it does not fail. **Example:** `Size : constant Long_Long_Integer := Bfgs.Lbfgs_Work_Len (N, History);`

### `Odr_Fit`
**In plain words:** Fits a model when both x and y have errors, and you can give the slopes of the model.
**Ada call:** `Odr.Odr_Fit (Line'Access, Line_D'Access, N, 1, 1, X, Y, Sigma_X, Sigma_Y, Beta, Shift, Cov, Options, Work)` Units: those of x and y; `Sigma_X` and `Sigma_Y` have the units of x and y. **Result:** a record `Fit_Result`: when `Ok` is true, `Item` holds `S` (the sum of squares), `Dof` (`n q - p`), `Scale` (`S / Dof`), `Iterations`, `Evaluations` and `Stop`; `Beta` holds the best values, `Shift` the corrections of x and `Cov` the covariance of `Beta`. **Errors:** `Invalid_Input` (the name tells which input), `Not_Positive_Definite` (`Column` is the point), `Non_Finite_Value`, `Iteration_Limit`. The callbacks must not raise an exception that you do not handle. **Example:** `Answer := Odr.Odr_Fit (...);` as in `ada/tests/check_odr.adb`.
### `Odr_Fit_Cov`
**In plain words:** Fits a model when both x and y have errors that are linked, with one covariance matrix for each point.
**Ada call:** `Odr.Odr_Fit_Cov (Line'Access, Line_D'Access, N, 1, 1, X, Y, Blocks, Beta, Shift, Cov, Options, Work)` `Blocks` holds `n` matrices of side `m + q`. Units: those of x and y; `Sigma_X` and `Sigma_Y` have the units of x and y. **Result:** a record `Fit_Result`: when `Ok` is true, `Item` holds `S` (the sum of squares), `Dof` (`n q - p`), `Scale` (`S / Dof`), `Iterations`, `Evaluations` and `Stop`; `Beta` holds the best values, `Shift` the corrections of x and `Cov` the covariance of `Beta`. **Errors:** `Invalid_Input` (the name tells which input), `Not_Positive_Definite` (`Column` is the point), `Non_Finite_Value`, `Iteration_Limit`. The callbacks must not raise an exception that you do not handle. **Example:** `Answer := Odr.Odr_Fit_Cov (...);` as in `ada/tests/check_odr.adb`.
### `Odr_Fit_FD`
**In plain words:** Fits a model when both x and y have errors, and you cannot give the slopes of the model.
**Ada call:** `Odr.Odr_Fit_FD (Line'Access, N, 1, 1, X, Y, Sigma_X, Sigma_Y, Beta, Shift, Cov, Options, Work)` Units: those of x and y; `Sigma_X` and `Sigma_Y` have the units of x and y. **Result:** a record `Fit_Result`: when `Ok` is true, `Item` holds `S` (the sum of squares), `Dof` (`n q - p`), `Scale` (`S / Dof`), `Iterations`, `Evaluations` and `Stop`; `Beta` holds the best values, `Shift` the corrections of x and `Cov` the covariance of `Beta`. **Errors:** `Invalid_Input` (the name tells which input), `Not_Positive_Definite` (`Column` is the point), `Non_Finite_Value`, `Iteration_Limit`. The callbacks must not raise an exception that you do not handle. **Example:** `Answer := Odr.Odr_Fit_FD (...);` as in `ada/tests/check_odr.adb`.
### `Odr_Fit_Implicit`
**In plain words:** Fits a curve given by an equation, such as a circle or an ellipse, to measured points with errors.
**Ada call:** `Odr.Odr_Fit_Implicit (Circle'Access, Circle_D'Access, N, 2, 1, X, Y, Sigma_X, Sigma_Y, Beta, Shift, Cov, Options, Work)` `Y` and `Sigma_Y` are ignored (pass empty lists). Units: those of x and y; `Sigma_X` and `Sigma_Y` have the units of x and y. **Result:** a record `Fit_Result`: when `Ok` is true, `Item` holds `S` (the sum of squares), `Dof` (`n q - p`), `Scale` (`S / Dof`), `Iterations`, `Evaluations` and `Stop`; `Beta` holds the best values, `Shift` the corrections of x and `Cov` the covariance of `Beta`. **Errors:** `Invalid_Input` (the name tells which input), `Not_Positive_Definite` (`Column` is the point), `Non_Finite_Value`, `Iteration_Limit`. The callbacks must not raise an exception that you do not handle. **Example:** `Answer := Odr.Odr_Fit_Implicit (...);` as in `ada/tests/check_odr.adb`.
### `Odr_Fixed`
**In plain words:** Fits as `odr_fit`, with some parameters held fixed and with lower and upper bounds.
**Ada call:** `Odr.Odr_Fixed (Line'Access, Line_D'Access, N, 1, 1, X, Y, Sigma_X, Sigma_Y, Fixed, Lower, Upper, Beta, Shift, Cov, Options, Work)` `Fixed`, `Lower` and `Upper` have `p` values each, or no value for none. Units: those of x and y; `Sigma_X` and `Sigma_Y` have the units of x and y. **Result:** a record `Fit_Result`: when `Ok` is true, `Item` holds `S` (the sum of squares), `Dof` (`n q - p`), `Scale` (`S / Dof`), `Iterations`, `Evaluations` and `Stop`; `Beta` holds the best values, `Shift` the corrections of x and `Cov` the covariance of `Beta`. **Errors:** `Invalid_Input` (the name tells which input), `Not_Positive_Definite` (`Column` is the point), `Non_Finite_Value`, `Iteration_Limit`. The callbacks must not raise an exception that you do not handle. **Example:** `Answer := Odr.Odr_Fixed (...);` as in `ada/tests/check_odr.adb`.
### `Odr_Work_Len`
**In plain words:** Tells you how many spare numbers the fits with errors in x and y need.
**Ada call:** `Odr.Odr_Work_Len (N, P, M, Q)` Units: entries. **Result:** the length of `Work`, as `Long_Long_Integer`: `n m + 2 p p + 4 p + m m + 2 q q + 3 m q + 2 q p + 3 q + 2 m`. **Errors:** it does not fail. **Example:** `Odr.Odr_Work_Len (10, 2, 1, 1)` is 41.

## Release notes

### Unreleased
- Eight functions: `Gradient_FD`, `Gradient_Richardson`, `Derivative_Richardson`, `Hessian_FD` (package `Generic_Diff`), `Covariance_Unscaled`, `Standard_Errors`, `Correlation` and `Levenberg_Marquardt_Robust`.

### 0.1.1 (2026-12-15)
- First release of the Ada package `ricemath_optim_small`.

## Licence

MIT or Apache-2.0, at your option.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

