<!-- user-page -->
# ricemath-optim-small for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#java) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library finds the lowest point of a function. It has searches for one input, searches for several inputs, curve fitting by least squares, and Cholesky tools for matrices. It is a native Ada 2022 package. It needs no C library. The same text is on [ricemath.com](https://ricemath.com/optimsmall).

Each result is a value. An error is a value too. The packages are generic: use `Float` or `Long_Float`.

## Install

With Alire:

```sh
alr with ricemath_optim_small
```

From a clone of the repository:

```sh
git clone https://github.com/ricemath/ricemath-optim-small
gprbuild -P ricemath-optim-small/ada/ricemath_optim_small.gpr
```

## Use

Each function is in a generic package. Instantiate `Generic_Types` first, then the package that you need. The packages are `Generic_Golden`, `Generic_Bracket`, `Generic_Brent`, `Generic_Linalg`, `Generic_Lm`, `Generic_Nelder_Mead` and `Generic_Powell`. Vectors start at index 0. A tolerance or a bound has the units of your input.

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

## Release notes

### 0.1.1 (2026-12-15)
- First release of the Ada package `ricemath_optim_small`.

## Licence

MIT or Apache-2.0, at your option.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.
