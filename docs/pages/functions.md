# ricemath-optim-small

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library finds the best value of something. For example, it finds the lowest point of a curve. It also fits a curve to measured data.
You give it a rule that calculates a number. It tries many inputs and tells you which input gives the lowest number.
Engineers, scientists and programmers use it. They use it when they must tune a design or fit a model to measurements.
Example: you measure how fast a cup of tea cools, at ten times. You want the cooling rate that matches your ten readings best. You give the library a rule that shows how far a guess is from the readings. The library returns the best rate and tells you how sure it is.
The library is small. It does not use extra memory by itself, so it also runs on small devices.

## Words to know

- **Objective function:** a rule that takes one or more numbers and gives one number. The library looks for the input that makes this number lowest.
- **Minimum:** the lowest value of the objective function, and the input that gives it.
- **Unimodal:** a curve with one valley only. Searches on one variable work best on such a curve.
- **Bracket:** three points where the middle one is lower than the two outer ones. A valley must lie between the outer points.
- **Tolerance:** how small a change must be before the search stops.
- **Evaluation:** one call of your rule.
- **Iteration:** one round of a search.
- **Gradient:** the list of slopes of the objective function, one for each input.
- **Finite difference:** a way to find a slope. The library changes an input a little and looks at the change of the result.
- **Residual:** the difference between what a model predicts and what you measured.
- **Least squares:** a way to fit a model. It makes the sum of the squared residuals as small as possible.
- **Jacobian:** a table of slopes. Each row is one residual. Each column is one input.
- **Covariance:** a table that shows how uncertain the fitted values are, and how they depend on each other.
- **Cholesky factorization:** a way to split a symmetric matrix into a triangle and its mirror. It is the first step to solve some sets of equations.
- **Positive definite:** a kind of symmetric matrix that can be split this way. All its pivots (the numbers on the diagonal during the split) are above zero.
- **Work space:** a block of spare numbers that you give to a function. The function does its calculations in it. The library never asks for memory by itself.
- **Row-major:** a table stored row after row in one list.

## Finding the lowest point of a curve with one input

### bracket_min

**In plain words:** Finds an interval that surely holds a valley, when you only know two start points. Use it before `golden` or `brent_min` when you do not know where to search.

**Inputs:**
- `f`: your rule. It takes one number and gives one number.
- `a`, `b`: two different start points, in the units of your input. Each must be a finite number. They are not an interval.
- `options`: the search settings. Each tolerance must be finite and at least 0. `max_iter` and `max_evals` must be at least 1. Only `max_evals` limits this search.

**Result:** three points `a`, `b`, `c` with their values `fa`, `fb`, `fc`, and the number of evaluations. The middle value `fb` is not above the outer values.

**It fails when:** `a` or `b` is not finite, `a` equals `b`, or an option is not valid. It also fails when `f(a)` is not a finite number, or when the search uses all `max_evals` calls (for example, when the curve only goes down).

**Method:** It walks downhill with steps that grow by the golden ratio, until the curve goes up again.

### golden

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search.

**Inputs:**
- `f`: your rule. It takes one number and gives one number.
- `a`, `b`: the two limits of the interval, in either order, in the units of your input. Each must be finite and they must differ.
- `options`: the search settings. Each tolerance must be finite and at least 0. `max_iter` and `max_evals` must be at least 1.

**Result:** the best input `x`, its value, the last interval, the number of iterations and evaluations, and the reason for the stop.

**It fails when:** `a` or `b` is not finite, `a` equals `b`, or an option is not valid. It also fails when both first values are not finite numbers, or when the search reaches `max_iter` or `max_evals`.

**Method:** It cuts the interval by the golden ratio at each step, and keeps the part that holds the lower point.

### brent_min

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth.

**Inputs:**
- `f`: your rule. It takes one number and gives one number.
- `a`, `b`: the two limits of the interval, in either order, in the units of your input. Each must be finite and they must differ.
- `options`: the search settings. Each tolerance must be finite and at least 0. `max_iter` and `max_evals` must be at least 1.

**Result:** the best input `x`, its value, the last interval, the number of iterations and evaluations, and the reason for the stop.

**It fails when:** `a` or `b` is not finite, `a` equals `b`, or an option is not valid. It also fails when the first value is not a finite number, or when the search reaches `max_iter` or `max_evals`.

**Method:** It fits a parabola through the best points and jumps to its lowest point. When the jump is not good, it takes a golden-ratio step.

## Finding the lowest point with several inputs, without slopes

### nelder_mead

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules.

**Inputs:**
- `f`: your rule. It takes a list of numbers and gives one number.
- `x`: the start point. It must hold at least one number, and each number must be finite. The best point replaces it.
- `options`: the search settings. Each tolerance must be finite and at least 0. `max_iter` and `max_evals` must be at least 1.
- `work`: spare numbers. It must hold at least `nelder_mead_work_len(n)` numbers, where `n` is the length of `x`.

**Result:** the best value, the number of iterations and evaluations, and the reason for the stop. The best point is in `x`.

**It fails when:** `x` is empty or holds a number that is not finite, an option is not valid, or `work` is too short. It also fails when the value at the start is not finite, or when the search reaches `max_iter` or `max_evals`. The best point is still in `x`.

**Method:** It moves a small shape of n+1 points (a simplex) downhill by reflection, expansion, contraction and shrink.

### nelder_mead_work_len

**In plain words:** Tells you how many spare numbers `nelder_mead` needs. Call it before you make the `work` list.

**Inputs:**
- `n`: the number of inputs of your rule. A whole number.

**Result:** the length of `work`, equal to (n + 1) times n, plus n + 1, plus 3 times n.

**It fails when:** it does not fail. For a very large `n` the sum can overflow.

**Method:** It adds the sizes of the points of the simplex, their values, the centre and two trial points.

### powell

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth.

**Inputs:**
- `f`: your rule. It takes a list of numbers and gives one number.
- `x`: the start point. It must hold at least one number, and each number must be finite. The best point replaces it.
- `options`: the search settings. Each tolerance must be finite and at least 0. `max_iter` and `max_evals` must be at least 1.
- `work`: spare numbers. It must hold at least `powell_work_len(n)` numbers, where `n` is the length of `x`.

**Result:** the best value, the number of iterations and evaluations, and the reason for the stop. The best point is in `x`.

**It fails when:** `x` is empty or holds a number that is not finite, an option is not valid, or `work` is too short. It also fails when the value at the start is not finite, or when the search reaches `max_iter` or `max_evals`, or when a line search fails. The best point is still in `x`.

**Method:** It searches for the lowest point along one direction at a time, and then replaces a direction by the net move.

### powell_work_len

**In plain words:** Tells you how many spare numbers `powell` needs. Call it before you make the `work` list.

**Inputs:**
- `n`: the number of inputs of your rule. A whole number.

**Result:** the length of `work`, equal to n times n, plus 3 times n.

**It fails when:** it does not fail. For a very large `n` the sum can overflow.

**Method:** It adds the sizes of the direction table, the start point, the new direction and a trial point.

## Fitting a model to measurements

### levenberg_marquardt

**In plain words:** Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best.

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

### levenberg_marquardt_fd

**In plain words:** Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write.

**Inputs:**
- `residual`: your rule. It writes the `m` residuals for the model values it gets. The library may call it near the edge of the allowed values.
- `x`: the start values of the model. It must hold at least one number, and each number must be finite. The best values replace it.
- `m`: the number of residuals. It must be at least the length of `x`.
- `options`: the search settings. Each tolerance must be finite and at least 0. `max_iter` and `max_evals` must be at least 1.
- `work`: spare numbers. It must hold at least `lm_work_len(m, n)` numbers.

**Result:** the final cost (half the sum of the squared residuals), the number of iterations, evaluations and Jacobians, and the reason for the stop. The best values are in `x`.

**It fails when:** `x` is empty or holds a number that is not finite, `m` is less than the length of `x`, an option is not valid, or `work` is too short. It also fails when a residual is not finite, or when the search reaches `max_iter` or `max_evals`. The best values are still in `x`.

**Method:** It is the same method as `levenberg_marquardt`, with slopes from forward finite differences.

### lm_work_len

**In plain words:** Tells you how many spare numbers the two fitting functions need. Call it before you make the `work` list.

**Inputs:**
- `m`: the number of residuals. A whole number.
- `n`: the number of model values. A whole number.

**Result:** the length of `work`, equal to m times n, plus 2 times m, plus 2 times n times n, plus 3 times n.

**It fails when:** it does not fail. For very large numbers the result stops at the largest whole number.

**Method:** It adds the sizes of the table of slopes, the residuals, and the small tables of the step.

### covariance

**In plain words:** Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values.

**Inputs:**
- `jac`: the table of slopes at the fitted values, `m` rows and `n` columns, stored row by row. It needs at least `m` times `n` numbers.
- `m`: the number of residuals. It must be more than `n`.
- `n`: the number of model values. It must be at least 1.
- `cost`: half the sum of the squared residuals. It must be finite and at least 0.
- `cov`: the output table. It needs at least `n` times `n` numbers.
- `work`: spare numbers. It needs at least `n` times `n`, plus `n`.

**Result:** the table `cov` of `n` by `n` numbers. The square roots of its diagonal are the error bars, in the units of the model values.

**It fails when:** `n` is 0, `m` is not more than `n`, a list is too short, or `cost` is not finite or is below 0. It also fails when the slope table is singular (for example, when a column is all zeros).

**Method:** It inverts the product of the slope table with itself, by Cholesky factorization, and scales it by the residual variance.

## Finding slopes

### gradient_fd

**In plain words:** Finds the slopes of a rule with several inputs, at one point. Use it to check a slope or to feed a method that needs slopes.

**Inputs:**
- `f`: your rule. It takes a list of numbers and gives one number. It must work for points a little to each side of `x`.
- `x`: the point. It must hold at least one number, and each number must be finite. It is restored at the end.
- `g`: the output list. It needs at least as many places as `x`. Each place has the units of the result per unit of that input.

**Result:** the number of evaluations (2 for each input). The slopes are in `g`.

**It fails when:** `x` is empty or holds a number that is not finite, or `g` is too short. It also fails when a value of `f` is not finite.

**Method:** It uses central finite differences with a step of about the cube root of the machine precision times the input.

### jacobian_fd

**In plain words:** Finds the table of slopes of a rule that gives several results, at one point. Use it to find slopes for a fit when you cannot write them.

**Inputs:**
- `f`: your rule. It takes a list of numbers and writes a list of results. It must work for points a little to each side of `x`.
- `x`: the point. It must hold at least one number, and each number must be finite. It is restored at the end.
- `r0`: the results of `f` at `x`. It must not be empty. It must be up to date.
- `jac`: the output table, row by row. It needs at least `m` times `n` places, where `m` is the length of `r0` and `n` the length of `x`.
- `work`: spare numbers. It needs at least `m` places.

**Result:** the number of evaluations (one for each input). The table is in `jac`.

**It fails when:** `x` is empty or holds a number that is not finite, `r0` is empty, `jac` or `work` is too short. It also fails when a result of `f` is not finite.

**Method:** It uses forward finite differences with a step of about the square root of the machine precision times the input.

## Solving sets of equations with a symmetric matrix

### cholesky_factor

**In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.

**Inputs:**
- `a`: the matrix, row by row. It needs at least `n` times `n` numbers. Only the lower triangle counts. The triangle is replaced by the result.
- `n`: the size of the matrix. It must be at least 1.

**Result:** nothing. The lower triangle of `a` holds the factor.

**It fails when:** `n` is 0, or `a` is too short. It also fails when the matrix is not positive definite (a pivot is not above zero, or is not a number). Some columns of `a` may then be changed.

**Method:** It writes the matrix A as L times the mirror of L, column by column.

### cholesky_solve

**In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.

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
