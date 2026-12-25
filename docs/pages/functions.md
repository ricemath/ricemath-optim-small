# ricemath-optim-small

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library finds the input that makes a result as small as possible, for example the lowest point of a curve. It also fits a curve to measured data.

**What you can do with it:**
- Find the lowest point of a curve with one input, between two limits you know: [golden](#golden) is the safe choice and [brent_min](#brent_min) needs fewer calls on a smooth curve.
- Find those limits when you only have two guesses: [bracket_min](#bracket_min) walks downhill until it finds a valley.
- Tune several inputs at once when you cannot write the slopes of your rule: [nelder_mead](#nelder_mead) and [powell](#powell).
- Fit a model to measurements, with your own slopes ([levenberg_marquardt](#levenberg_marquardt)) or with slopes that the library finds for you ([levenberg_marquardt_fd](#levenberg_marquardt_fd)).
- Put error bars on the fitted values with [covariance](#covariance).
- Fit a four- or five-parameter logistic or a Michaelis-Menten curve to assay readings, and read concentrations back with error bars: [curve_fit](#curve_fit) and [curve_inverse_u](#curve_inverse_u).
- Find the slopes of a rule by numbers alone, to check your own formulas: [gradient_fd](#gradient_fd) and [jacobian_fd](#jacobian_fd).
- Solve a set of equations with a symmetric matrix, many times for one matrix: [cholesky_factor](#cholesky_factor), then [cholesky_solve](#cholesky_solve).
- Find out how much spare memory a method needs: [nelder_mead_work_len](#nelder_mead_work_len), [powell_work_len](#powell_work_len) and [lm_work_len](#lm_work_len).

**Who uses it:**
- Chemists and physicists fit a rate or a decay curve to lab readings, for example how fast a cup of tea cools.
- Engineers tune a design number, such as a gain or a dimension, until a cost is lowest.
- Firmware developers calibrate a sensor on a small device. The library asks for no memory by itself, so it works without a heap.
- Data analysts fit a curve to data and report the fitted values with their error bars.

**Main topics:**
- [Mathematical optimization](https://en.wikipedia.org/wiki/Mathematical_optimization): find the input that gives the lowest (or highest) value of a rule. This library looks for the lowest.
- [Golden-section search](https://en.wikipedia.org/wiki/Golden-section_search): shrink an interval that holds the lowest point of a curve with one valley, step by step.
- [Successive parabolic interpolation](https://en.wikipedia.org/wiki/Successive_parabolic_interpolation): jump to the lowest point of a parabola through three known points. [brent_min](#brent_min) mixes it with golden-section steps.
- [Derivative-free optimization](https://en.wikipedia.org/wiki/Derivative-free_optimization): find a minimum without slopes. The [Nelder-Mead method](https://en.wikipedia.org/wiki/Nelder%E2%80%93Mead_method) and [Powell's method](https://en.wikipedia.org/wiki/Powell%27s_method) do this.
- [Non-linear least squares](https://en.wikipedia.org/wiki/Non-linear_least_squares): fit a model to data by making the squared gaps small. The [Levenberg-Marquardt algorithm](https://en.wikipedia.org/wiki/Levenberg%E2%80%93Marquardt_algorithm) does this.
- [Numerical differentiation](https://en.wikipedia.org/wiki/Numerical_differentiation): find a slope from the values of a rule, with [finite differences](https://en.wikipedia.org/wiki/Finite_difference).
- [Cholesky decomposition](https://en.wikipedia.org/wiki/Cholesky_decomposition): split a symmetric matrix in two triangles, to solve [equations](https://en.wikipedia.org/wiki/System_of_linear_equations) fast.
- [Covariance matrix](https://en.wikipedia.org/wiki/Covariance_matrix): a table of the uncertainty of fitted values.

**Example.** Where is the [lowest point](https://en.wikipedia.org/wiki/Maximum_and_minimum) of cos(x) between x = 2 and x = 5? The answer is x = pi.

```rust
use ricemath_optim_small::{Options, golden};
let m = golden(|x: f64| x.cos(), 2.0, 5.0, &Options::default()).unwrap();
// m.x is within 1e-7 of pi (3.14159...), and m.value is within 1e-14 of -1.
```

This is the example of the crate documentation, and its test checks both bounds.

A fit works the same way. You measure how fast a cup of tea cools, at ten times. You give [levenberg_marquardt_fd](#levenberg_marquardt_fd) a rule that gives the gap between a guess and the ten readings. It returns the cooling rate that fits the readings best. [covariance](#covariance) then gives the error bar of that rate.

The library is small. It uses no extra memory by itself, so it also runs on small devices.

## Words to know

- **<abbr title="A rule that takes numbers and gives one number. The library looks for the input that makes this number lowest.">Objective function</abbr>:** a rule that takes one or more numbers and gives one number. The library looks for the input that makes this number lowest. See [mathematical optimization](https://en.wikipedia.org/wiki/Mathematical_optimization).
- **[Minimum](https://en.wikipedia.org/wiki/Maximum_and_minimum):** the lowest value of the objective function, and the input that gives it.
- **[Unimodal](https://en.wikipedia.org/wiki/Unimodality):** a curve with one valley only. Searches on one variable work best on such a curve.
- **<abbr title="Three points where the middle one is lower than the two outer ones.">Bracket</abbr>:** three points where the middle one is lower than the two outer ones. A valley must lie between the outer points.
- **<abbr title="How small a change must be before the search stops.">Tolerance</abbr>:** how small a change must be before the search stops.
- **<abbr title="One call of your rule.">Evaluation</abbr>:** one call of your rule.
- **[Iteration](https://en.wikipedia.org/wiki/Iterative_method):** one round of a search.
- **[Gradient](https://en.wikipedia.org/wiki/Gradient):** the list of slopes of the objective function, one for each input.
- **[Finite difference](https://en.wikipedia.org/wiki/Finite_difference):** a way to find a slope. The library changes an input a little and looks at the change of the result.
- **[Residual](https://en.wikipedia.org/wiki/Errors_and_residuals):** the difference between what a model predicts and what you measured.
- **[Least squares](https://en.wikipedia.org/wiki/Least_squares):** a way to fit a model. It makes the sum of the squared residuals as small as possible.
- **[Jacobian](https://en.wikipedia.org/wiki/Jacobian_matrix_and_determinant):** a table of slopes. Each row is one residual. Each column is one input.
- **[Covariance](https://en.wikipedia.org/wiki/Covariance_matrix):** a table that shows how uncertain the fitted values are, and how they depend on each other.
- **[Cholesky factorization](https://en.wikipedia.org/wiki/Cholesky_decomposition):** a way to split a symmetric matrix into a triangle and its mirror. It is the first step to solve some sets of equations.
- **[Positive definite](https://en.wikipedia.org/wiki/Positive-definite_matrix):** a kind of symmetric matrix that can be split this way. All its [pivots](https://en.wikipedia.org/wiki/Pivot_element) (the numbers on the diagonal during the split) are above zero.
- **<abbr title="A block of spare numbers that you give to a function. The function does its calculations in it.">Work space</abbr>:** a block of spare numbers that you give to a function. The function does its calculations in it. The library never asks for memory by itself.
- **[Row-major](https://en.wikipedia.org/wiki/Row-_and_column-major_order):** a table stored row after row in one list.
- **[Simplex](https://en.wikipedia.org/wiki/Simplex):** the simplest shape with n + 1 corners in n dimensions (a line piece for 1, a triangle for 2). [nelder_mead](#nelder_mead) moves one.
- **[Golden ratio](https://en.wikipedia.org/wiki/Golden_ratio):** the number (1 + sqrt 5) / 2, about 1.618. The bracket and golden-section searches use it to size their steps.
- **[Machine precision](https://en.wikipedia.org/wiki/Machine_epsilon):** the smallest relative gap between two numbers of the type (`f32` or `f64`). The library writes it EPSILON.
- **[Line search](https://en.wikipedia.org/wiki/Line_search):** a search for the lowest point along one straight line. [powell](#powell) makes many of them.

## How the parts fit together

![Boxes and arrows: bracket_min feeds golden or brent_min; nelder_mead and powell search with several inputs; the two levenberg_marquardt functions fit a model and covariance follows; jacobian_fd, the work-length functions and the Cholesky functions support them.](../images/function-map.svg)

- **One input:** call [bracket_min](#bracket_min) when you only have two guesses. Then call [golden](#golden) or [brent_min](#brent_min) with the first and last point of the bracket. When you already know the limits, call one of them at once.
- **Several inputs, no slopes:** call [nelder_mead](#nelder_mead) or [powell](#powell). Make the `work` list first, with [nelder_mead_work_len](#nelder_mead_work_len) or [powell_work_len](#powell_work_len). [powell](#powell) uses [bracket_min](#bracket_min) and [brent_min](#brent_min) inside.
- **Fit a model:** make the `work` list with [lm_work_len](#lm_work_len). Call [levenberg_marquardt](#levenberg_marquardt) when you can write the slopes, or [levenberg_marquardt_fd](#levenberg_marquardt_fd) when you cannot. Then call [covariance](#covariance) with the slopes at the fitted values to get error bars.
- **Slopes:** [gradient_fd](#gradient_fd) is for a rule that gives one number. [jacobian_fd](#jacobian_fd) is for a rule that gives a list of residuals. [levenberg_marquardt_fd](#levenberg_marquardt_fd) calls [jacobian_fd](#jacobian_fd) by itself.
- **Equations with a symmetric matrix:** call [cholesky_factor](#cholesky_factor) once. Then call [cholesky_solve](#cholesky_solve) for each right-hand side. The two fitting functions and [covariance](#covariance) use them inside.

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

**More detail:** A valley is bracketed when the middle point has a value that is not above the two outer points. For a curve with one valley, the lowest point then lies between the outer points. The function first orders your two points so that the step from `a` to `b` goes downhill. Then it takes a new point `c = b + phi * (b - a)`, where phi = 1.618033988749895 is the [golden ratio](https://en.wikipedia.org/wiki/Golden_ratio). It repeats this, with each step phi times longer, while the new value is lower than the middle value. An equal value stops the search. Only `max_evals` limits it, so a curve that only goes down uses all calls and gives an error.

**How it fits:** Call it before [golden](#golden) or [brent_min](#brent_min), and give them the outer points `a` and `c` as their limits. Skip it when you already know limits. [powell](#powell) calls it inside, for each line search.

![A curve with one valley. Three points a, b and c lie on it. The middle point b is the lowest of the three, so the valley floor lies between a and c.](../images/bracket-valley.svg)

**Sources:** algorithm. Method: `docs/methods/bracket.md#bracket_min`. Status: open: textbook bracket search with golden-ratio growth; no source named or read.

### golden

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search.

**Inputs:**
- `f`: your rule. It takes one number and gives one number.
- `a`, `b`: the two limits of the interval, in either order, in the units of your input. Each must be finite and they must differ.
- `options`: the search settings. Each tolerance must be finite and at least 0. `max_iter` and `max_evals` must be at least 1.

**Result:** the best input `x`, its value, the last interval, the number of iterations and evaluations, and the reason for the stop.

**It fails when:** `a` or `b` is not finite, `a` equals `b`, or an option is not valid. It also fails when both first values are not finite numbers, or when the search reaches `max_iter` or `max_evals`.

**Method:** It cuts the interval by the golden ratio at each step, and keeps the part that holds the lower point.

**More detail:** [Golden-section search](https://en.wikipedia.org/wiki/Golden-section_search) keeps an interval that holds the lowest point of a curve with one valley. At each iteration it calls your rule once at a new inner point. It then drops the outer part that cannot hold the lowest point. The interval shrinks by the factor 0.618... each time. The search stops when the interval is at most `2 * (xtol_abs + xtol_rel * |xb|)` long, where `xb` is the better inner point. The library never calls your rule at the two limits, so a minimum at a limit is approached from inside. The answer is within the x tolerance of the true minimum, but it is also limited by how well the values of your rule show the small change near the minimum.

**How it fits:** Use it after [bracket_min](#bracket_min) when you only have two guesses. Use [brent_min](#brent_min) instead when the curve is smooth and you want fewer calls. Both give the same kind of result.

**Sources:** Kiefer, J. (1953), Sequential minimax search for a maximum, Proceedings of the American Mathematical Society 4(3), pages 502-506. Method: `docs/methods/golden.md#golden`. Status: open: cited work not read (read: none, locator missing).

### brent_min

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth.

**Inputs:**
- `f`: your rule. It takes one number and gives one number.
- `a`, `b`: the two limits of the interval, in either order, in the units of your input. Each must be finite and they must differ.
- `options`: the search settings. Each tolerance must be finite and at least 0. `max_iter` and `max_evals` must be at least 1.

**Result:** the best input `x`, its value, the last interval, the number of iterations and evaluations, and the reason for the stop.

**It fails when:** `a` or `b` is not finite, `a` equals `b`, or an option is not valid. It also fails when the first value is not a finite number, or when the search reaches `max_iter` or `max_evals`.

**Method:** It fits a parabola through the best points and jumps to its lowest point. When the jump is not good, it takes a golden-ratio step.

**More detail:** Brent's method for a minimum mixes two kinds of step. When the best points look like a parabola, it jumps to the lowest point of the parabola through three of them ([successive parabolic interpolation](https://en.wikipedia.org/wiki/Successive_parabolic_interpolation)). When that jump is not good, it takes a safe [golden-section](https://en.wikipedia.org/wiki/Golden-section_search) step. A step is never shorter than `t1 = xtol_abs + xtol_rel * |x|`. The search stops when `|x - mid| <= 2 * t1 - (hi - lo) / 2`, where `mid` is the middle of the interval. For a curve with one valley, the lowest point stays inside the interval. A curve with several valleys may give a valley that is not the lowest.

**How it fits:** Use it instead of [golden](#golden) when the curve is smooth. Call [bracket_min](#bracket_min) first when you do not know the limits. [powell](#powell) uses it inside, for each line search.

**Sources:** Brent, R. P. (1973), Algorithms for Minimization without Derivatives, Prentice-Hall. Method: `docs/methods/brent.md#brent_min`. Status: open: cited work not read (read: none, locator missing).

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

**More detail:** The method keeps a [simplex](https://en.wikipedia.org/wiki/Simplex): n + 1 points for n inputs (a triangle for 2 inputs). The first point is your `x`. Each other point adds `0.05 * max(|x[i]|, 1)` to one input, so scale your inputs to suit this. At each iteration it finds the worst point and tries the mirror image of it through the centre of the other points (reflection). If that point is better than the best point, it tries a point twice as far (expansion) and keeps the better of the two. If it is better than the second worst point, it keeps it. Otherwise it tries a point half way back towards the centre (contraction). If that fails too, it moves all points half way to the best point (shrink). The [Nelder-Mead method](https://en.wikipedia.org/wiki/Nelder%E2%80%93Mead_method) uses no slopes, so it also works on rough rules. It stops when the simplex is small and its values are close. It does not keep trial points inside bounds.

**How it fits:** Use it instead of [powell](#powell), or when you have no slopes. Call [nelder_mead_work_len](#nelder_mead_work_len) to size `work`. When your rule is a list of residuals, [levenberg_marquardt_fd](#levenberg_marquardt_fd) is a better choice.

![A triangle with a worst corner W, a best corner B and a second worst corner S. The point c is the centre of B and S. A dashed line from W through c holds the reflection point, the expansion point twice as far, the outside contraction point and the inside contraction point.](../images/simplex-moves.svg)

**Sources:** Nelder, J. A. and Mead, R. (1965), A Simplex Method for Function Minimization, The Computer Journal 7(4), pages 308-313; Lagarias, J. C. et al. (1998), Convergence Properties of the Nelder--Mead Simplex Method in Low Dimensions, SIAM Journal on Optimization 9(1), pages 112-147. Method: `docs/methods/nelder_mead.md#nelder_mead`. Status: open: cited work not read (read: none, locator missing).

### nelder_mead_work_len

**In plain words:** Tells you how many spare numbers `nelder_mead` needs. Call it before you make the `work` list.

**Inputs:**
- `n`: the number of inputs of your rule. A whole number.

**Result:** the length of `work`, equal to (n + 1) times n, plus n + 1, plus 3 times n.

**It fails when:** it does not fail. For a very large `n` the sum can overflow.

**Method:** It adds the sizes of the points of the simplex, their values, the centre and two trial points.

**More detail:** The length is `(n + 1) * n + (n + 1) + 3 * n`. The three parts are the n + 1 corners of the simplex with n numbers each, the n + 1 values, and the centre and two trial points. For n = 2 it gives 6 + 3 + 6 = 15, which is the length that the doc test of [nelder_mead](#nelder_mead) uses. It is a `const fn`, so you can use it to size a fixed array.

**How it fits:** Call it before [nelder_mead](#nelder_mead), with `n` equal to the length of `x`. [powell_work_len](#powell_work_len) and [lm_work_len](#lm_work_len) do the same for the other methods.

**Sources:** definition. Method: `docs/methods/nelder_mead.md#nelder_mead_work_len`. Status: complete.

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

**More detail:** [Powell's method](https://en.wikipedia.org/wiki/Powell%27s_method) starts with n directions, one for each input. At each iteration it does a [line search](https://en.wikipedia.org/wiki/Line_search) along each direction in turn. A line search minimizes `g(alpha) = f(x + alpha * u)`. The library calls [bracket_min](#bracket_min) and then [brent_min](#brent_min) for it, with `max_iter = 100` and `max_evals = 200`. Then it tries the point `x + d`, where `d` is the net move of the iteration. When a test says this is worth it, the direction that gave the biggest drop is replaced by `d`. The search stops when `2 * (fs - fx) <= ftol_rel * (|fs| + |fx|) + ftol_abs`, where `fs` and `fx` are the values at the start and at the end of the iteration. The line searches have no bounds.

**How it fits:** Use it instead of [nelder_mead](#nelder_mead) when the rule is smooth. Call [powell_work_len](#powell_work_len) to size `work`. It builds on [bracket_min](#bracket_min) and [brent_min](#brent_min).

**Sources:** Powell, M. J. D. (1964), An efficient method for finding the minimum of a function of several variables without calculating derivatives, The Computer Journal 7(2), pages 155-162. Method: `docs/methods/powell.md#powell`. Status: open: cited work not read (read: none, locator missing).

### powell_work_len

**In plain words:** Tells you how many spare numbers `powell` needs. Call it before you make the `work` list.

**Inputs:**
- `n`: the number of inputs of your rule. A whole number.

**Result:** the length of `work`, equal to n times n, plus 3 times n.

**It fails when:** it does not fail. For a very large `n` the sum can overflow.

**Method:** It adds the sizes of the direction table, the start point, the new direction and a trial point.

**More detail:** The length is `n * n + 3 * n`. The `n * n` part holds the n directions with n numbers each. The `3 * n` part holds the start point of the iteration, the new direction and a trial point. For n = 2 it gives 4 + 6 = 10. It is a `const fn`.

**How it fits:** Call it before [powell](#powell), with `n` equal to the length of `x`. [nelder_mead_work_len](#nelder_mead_work_len) does the same for [nelder_mead](#nelder_mead).

**Sources:** definition. Method: `docs/methods/powell.md#powell_work_len`. Status: complete.

### bfgs

**In plain words:** Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. It needs far fewer calls than a method without slopes.

**Inputs:**
- `f`: your rule. It takes the point and a list `g`, writes the slopes into `g`, and gives the value.
- `x`: the start point. It must hold at least one number, and each number must be finite. The best point replaces it.
- `options`: the search settings. Set `gtol` (the largest slope that you accept) to use the slope test. Each tolerance must be finite and at least 0.
- `work`: spare numbers. It must hold at least `bfgs_work_len(n)` numbers. After the call the first n times n numbers hold `H`, an estimate of the inverse of the second-derivative table. It is only an estimate: do not use it as an error bar.

**Result:** the best value, the number of iterations, the number of calls of `f` (also the number of slope calls) and the reason for the stop. The best point is in `x`.

**It fails when:** `x` is empty or not finite, an option is not valid, or `work` is too short. It also fails when the value or a slope at the start is not finite, when the search reaches `max_iter` or `max_evals`, or when the line search fails, for example for a rule that has no lowest value. The best point is still in `x`.

**Method:** It steps along `-H g` and picks the step length by a line search with the strong Wolfe conditions. After each step it updates `H` from the change of the point and of the slope.

**More detail:** [BFGS](https://en.wikipedia.org/wiki/Broyden%E2%80%93Fletcher%E2%80%93Goldfarb%E2%80%93Shanno_algorithm) starts with `H` equal to the identity. With `s` the step and `y` the change of the slope, it sets `H = (I - rho s y^T) H (I - rho y s^T) + rho s s^T` with `rho = 1 / (y^T s)`. A pair with `y^T s` too small is left out.

**Example:** for `f(x) = (x1 - 1)^2 + (x2 - 3)^2` from `(0, 0)` with `gtol = 1e-10` the answer is `x = (1, 3)`.

**How it fits:** Call [bfgs_work_len](#bfgs_work_len) to size `work`. Use [bfgs_fd](#bfgs_fd) when you have no slopes and [lbfgs](#lbfgs) for many inputs. [powell](#powell) needs no slopes but more calls.

**Sources:** Wikipedia contributors, Limited-memory BFGS (article); Repository task text, The text that asked for the function (it states the equations; it is not a publication). Method: `docs/methods/bfgs.md#bfgs`. Status: open: cited text taken via the task text; the work itself was not read (locator missing).

### bfgs_work_len

**In plain words:** Tells you how many spare numbers `bfgs` needs. Call it before you make the `work` list.

**Inputs:**
- `n`: the number of inputs of your rule. A whole number.

**Result:** the length of `work`, equal to n times n plus 7 times n.

**It fails when:** it does not fail. For a very large `n` the sum can overflow.

**Method:** It adds the table `H` and seven lists of n numbers.

**Example:** for n = 2 the answer is 18.

**How it fits:** Call it before [bfgs](#bfgs). [bfgs_fd_work_len](#bfgs_fd_work_len) adds room for the difference slopes.

**Sources:** definition. Method: `docs/methods/bfgs.md#bfgs_work_len`. Status: complete.

### bfgs_fd

**In plain words:** Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. The library finds the slopes by central differences.

**Inputs:** as `bfgs`, but `f` takes only the point and gives the value. `work` must hold at least `bfgs_fd_work_len(n)` numbers.

**Result:** as `bfgs`. The number of evaluations counts every call of `f`: one slope costs 2 n + 1 calls.

**It fails when:** as `bfgs`. A difference sample that is not finite counts as a value that is too large.

**Method:** As `bfgs`, with the slopes of [gradient_fd](#gradient_fd). The result cannot be better than the difference error: set `gtol` to about 1e-6 for f64, not lower.

**Example:** for `f(x) = (x1 - 1)^2 + (x2 - 3)^2` from `(0, 0)` with `gtol = 1e-6` the answer is `x = (1, 3)` to 5 places.

**How it fits:** Call [bfgs_fd_work_len](#bfgs_fd_work_len) to size `work`. Give the slopes to [bfgs](#bfgs) when you can.

**Sources:** Wikipedia contributors, Limited-memory BFGS (article); Repository task text, The text that asked for the function (it states the equations; it is not a publication). Method: `docs/methods/bfgs.md#bfgs_fd`. Status: open: cited text taken via the task text; the work itself was not read (locator missing).

### bfgs_fd_work_len

**In plain words:** Tells you how many spare numbers `bfgs_fd` needs. Call it before you make the `work` list.

**Inputs:**
- `n`: the number of inputs of your rule. A whole number.

**Result:** the length of `work`, equal to n times n plus 8 times n.

**It fails when:** it does not fail. For a very large `n` the sum can overflow.

**Method:** It is the length for `bfgs` plus one list of n numbers for the difference step.

**Example:** for n = 2 the answer is 20.

**How it fits:** Call it before [bfgs_fd](#bfgs_fd).

**Sources:** definition. Method: `docs/methods/bfgs.md#bfgs_fd_work_len`. Status: complete.

### lbfgs

**In plain words:** Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. It keeps only the last few steps, so it needs little memory.

**Inputs:** as `bfgs`, plus `history`: how many past steps to keep, at least 1 (5 to 20 is usual). `work` must hold at least `lbfgs_work_len(n, history)` numbers.

**Result:** as `bfgs`, without `H`.

**It fails when:** as `bfgs`, and when `history` is 0.

**Method:** It builds the direction from the last `history` pairs of step and slope change by the two-loop recursion, and uses the same line search as `bfgs`.

**More detail:** [L-BFGS](https://en.wikipedia.org/wiki/Limited-memory_BFGS) with `history` at least the number of iterations gives the same steps as `bfgs` on a quadratic rule, up to rounding.

**Example:** for `f(x) = (x1 - 1)^2 + (x2 - 3)^2` from `(0, 0)`, `history` 5 and `gtol = 1e-10` the answer is `x = (1, 3)`.

**How it fits:** Call [lbfgs_work_len](#lbfgs_work_len) to size `work`. Use [bfgs](#bfgs) for a few inputs.

**Sources:** Wikipedia contributors, Limited-memory BFGS (article); Repository task text, The text that asked for the function (it states the equations; it is not a publication). Method: `docs/methods/bfgs.md#lbfgs`. Status: open: cited text taken via the task text; the work itself was not read (locator missing).

### lbfgs_work_len

**In plain words:** Tells you how many spare numbers `lbfgs` needs. Call it before you make the `work` list.

**Inputs:**
- `n`: the number of inputs of your rule. A whole number.
- `history`: the number of past steps to keep.

**Result:** the length of `work`, equal to 2 times history times n, plus 2 times history, plus 6 times n.

**It fails when:** it does not fail. For very large numbers the sum can overflow.

**Method:** It adds the lists of steps and slope changes, their weights and six lists of n numbers.

**Example:** for n = 3 and history 5 the answer is 58.

**How it fits:** Call it before [lbfgs](#lbfgs).

**Sources:** definition. Method: `docs/methods/bfgs.md#lbfgs_work_len`. Status: complete.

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

**More detail:** The function makes the cost `F = 0.5 * sum of r_k^2` small, where `r_k` are your residuals. In each iteration it solves `(J^T J + mu * I) dx = -J^T r` with [Cholesky factorization](https://en.wikipedia.org/wiki/Cholesky_decomposition), where `J` is your Jacobian. A small `mu` gives the [Gauss-Newton](https://en.wikipedia.org/wiki/Gauss%E2%80%93Newton_algorithm) step, which is fast near the answer. A large `mu` gives a short step that goes downhill, as in [gradient descent](https://en.wikipedia.org/wiki/Gradient_descent), which is safe far from the answer. After each trial step it compares the real drop of the cost with the drop that the model predicts. A good step is accepted and `mu` is set again from the size of that drop. A bad step is rejected and `mu` is made larger. This is the [Levenberg-Marquardt algorithm](https://en.wikipedia.org/wiki/Levenberg%E2%80%93Marquardt_algorithm) for [non-linear least squares](https://en.wikipedia.org/wiki/Non-linear_least_squares). The search stops when the largest `|J^T r|` is at most `gtol` (the default is 0), or when the step is at most the x tolerance.

**How it fits:** Use [levenberg_marquardt_fd](#levenberg_marquardt_fd) when you cannot write the Jacobian. Size `work` with [lm_work_len](#lm_work_len). After the fit, call [covariance](#covariance) with the Jacobian at the fitted values to get error bars. The function uses [cholesky_factor](#cholesky_factor) and [cholesky_solve](#cholesky_solve) inside.

![Six measured points scatter around a model line. A short vertical segment joins each point to the line. These segments are the residuals. Least squares makes the sum of their squares as small as possible.](../images/least-squares-residuals.svg)

**Sources:** Levenberg, K. (1944), A method for the solution of certain non-linear problems in least squares, Quarterly of Applied Mathematics 2(2), pages 164-168; Marquardt, D. W. (1963), An Algorithm for Least-Squares Estimation of Nonlinear Parameters, Journal of the Society for Industrial and Applied Mathematics 11(2), pages 431-441; Madsen, K. et al. (2004), Methods for Non-Linear Least Squares Problems, Technical University of Denmark (lecture notes). Method: `docs/methods/lm.md#levenberg_marquardt`. Status: open: cited work not read (read: none, locator missing).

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

**More detail:** The method is the one of [levenberg_marquardt](#levenberg_marquardt). The only change is the Jacobian. The library finds it with [jacobian_fd](#jacobian_fd), by forward [finite differences](https://en.wikipedia.org/wiki/Finite_difference). Each Jacobian costs `n` more calls of your residual rule, and the library counts them in `evaluations`. Slopes found this way are less exact than slopes that you write yourself. Your rule may be called a little to the side of the current values, so it must work there. A result that is not finite in such a call gives an error.

**How it fits:** Use it instead of [levenberg_marquardt](#levenberg_marquardt) when slopes are hard to write. Size `work` with [lm_work_len](#lm_work_len). For [covariance](#covariance), find the Jacobian at the fitted values with [jacobian_fd](#jacobian_fd).

**Sources:** Levenberg, K. (1944), A method for the solution of certain non-linear problems in least squares, Quarterly of Applied Mathematics 2(2), pages 164-168; Marquardt, D. W. (1963), An Algorithm for Least-Squares Estimation of Nonlinear Parameters, Journal of the Society for Industrial and Applied Mathematics 11(2), pages 431-441; Madsen, K. et al. (2004), Methods for Non-Linear Least Squares Problems, Technical University of Denmark (lecture notes). Method: `docs/methods/lm.md#levenberg_marquardt_fd`. Status: open: cited work not read (read: none, locator missing).

### lm_work_len

**In plain words:** Tells you how many spare numbers the two fitting functions need. Call it before you make the `work` list.

**Inputs:**
- `m`: the number of residuals. A whole number.
- `n`: the number of model values. A whole number.

**Result:** the length of `work`, equal to m times n, plus 2 times m, plus 2 times n times n, plus 3 times n.

**It fails when:** it does not fail. For very large numbers the result stops at the largest whole number.

**Method:** It adds the sizes of the table of slopes, the residuals, and the small tables of the step.

**More detail:** The length is `m * n + 2 * m + 2 * n * n + 3 * n`. It holds the Jacobian (`m * n`), two lists of residuals (`2 * m`), two small tables of the step (`2 * n * n`) and three lists of model values (`3 * n`). For m = 3 and n = 1 it gives 3 + 6 + 2 + 3 = 14. It is a `const fn`. For very large numbers the result stops at the largest whole number, so a `work` list of that size cannot exist and the fit reports an error.

**How it fits:** Call it before [levenberg_marquardt](#levenberg_marquardt) or [levenberg_marquardt_fd](#levenberg_marquardt_fd), with `m` residuals and `n` model values.

**Sources:** definition. Method: `docs/methods/lm.md#lm_work_len`. Status: complete.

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

**More detail:** The result is `s^2 * (J^T J)^-1`, where `J` is the Jacobian at the fitted values and `s^2 = 2 * cost / (m - n)`. The value `2 * cost` is the sum of the squared residuals. Dividing by `m - n` (the number of measurements that remain after the fit) gives the [variance](https://en.wikipedia.org/wiki/Variance) of the scatter of the data. This is why `m` must be more than `n`. The diagonal of the table holds the variances of the fitted values, and their square roots are the [standard errors](https://en.wikipedia.org/wiki/Standard_error). The other entries show how two fitted values move together. The function builds `J^T J`, splits it with [Cholesky factorization](https://en.wikipedia.org/wiki/Cholesky_decomposition), and solves once for each column of the [identity matrix](https://en.wikipedia.org/wiki/Identity_matrix). The result is the usual [linear approximation](https://en.wikipedia.org/wiki/Linear_approximation) around the fit.

**How it fits:** Call it after [levenberg_marquardt](#levenberg_marquardt) or [levenberg_marquardt_fd](#levenberg_marquardt_fd). Get the Jacobian from your own formulas or from [jacobian_fd](#jacobian_fd). It uses [cholesky_factor](#cholesky_factor) and [cholesky_solve](#cholesky_solve).

**Sources:** derived. Method: `docs/methods/covariance.md#covariance`. Status: complete.

## More ways to find slopes, fit and search within limits

These seven functions are in the C library and in the COBOL binding (see the [COBOL page](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md)). Each example gives its real output.

### derivative_richardson

**In plain words:** Finds the slope of a rule with one input, at one point, with a method that is more exact than a plain difference. Use it to check a slope or to feed a method that needs a slope.

**Inputs:** `f` (one number in, one out) and `x` (finite, in the units of the input). **Result:** the slope, in the units of the result per unit of the input, and the number of calls (4). **It fails when:** `x` or a value of `f` is not finite (kind 1 or 2).

**Example:** for `f(x) = (x - 2)^2` at `x = 3.5` the answer is `3.000000` with 4 calls.

**Sources:** derived. Method: `docs/methods/diff.md#derivative_richardson`. Status: complete.

### gradient_richardson

**In plain words:** Finds the slopes of a rule with several inputs, at one point, with a method that is more exact than `gradient_fd`. Use it when `gradient_fd` is not exact enough.

**Inputs:** as `gradient_fd`. **Result:** the slopes, in the units of the result per unit of each input. **It fails when:** `x` is empty or not finite, `g` is too short, or a value of `f` is not finite.

**Example:** for `f(x) = x1^2 + x2^2 + x3^2` at `(0.1, -2.3, 4.7)` the answer is `0.200000 -4.600000 9.400000`.

**Sources:** derived. Method: `docs/methods/diff.md#gradient_richardson`. Status: complete.

### hessian_fd

**In plain words:** Finds how fast the slopes of a rule change, at one point. The answer is a square table with one row and one column for each input. Use it to see how sharp a valley is.

**Inputs:** `f` and `x` as `gradient_fd`; the output table needs `n` times `n` places. **Result:** the table, row by row, and the number of calls. **It fails when:** `x` is empty or not finite, the table is too short, or a value of `f` is not finite.

**Example:** for the same `f` at `(1, 1, 1)` the answer is the table `2 0 0 / 0 2 0 / 0 0 2`.

**Sources:** derived. Method: `docs/methods/diff.md#hessian_fd`. Status: complete.

### levenberg_marquardt_weighted

**In plain words:** Fits a model to measurements when some measurements are more sure than others. Each measurement gets a weight. A high weight makes the fit follow that measurement more.

**Inputs:** as `levenberg_marquardt`, plus one weight for each measurement (zero or more, finite). **Result:** the fitted values and the cost. **It fails when:** the weights list does not have `m` places (kind 1).

**Example:** fit the line `a + b t` to 6 measurements with the weights `1 2 1 4 2 1`, from the start `(0, 0)`. The answer is `a = 0.9617` and `b = 2.0161`.

**Sources:** Levenberg, K. (1944), A method for the solution of certain non-linear problems in least squares, Quarterly of Applied Mathematics 2(2), pages 164-168; Marquardt, D. W. (1963), An Algorithm for Least-Squares Estimation of Nonlinear Parameters, Journal of the Society for Industrial and Applied Mathematics 11(2), pages 431-441; Madsen, K. et al. (2004), Methods for Non-Linear Least Squares Problems, Technical University of Denmark (lecture notes). Method: `docs/methods/lm.md#levenberg_marquardt_weighted`. Status: open: cited work not read (read: none, locator missing).

### levenberg_marquardt_robust

**In plain words:** Fits a model to measurements when a few measurements are wrong. A loss rule makes the large misses count less, so a wrong measurement pulls the fit less.

**Inputs:** as `levenberg_marquardt`, plus `loss` (0 linear, 1 soft L1, 2 Huber, 3 Cauchy, 4 arctan) and `f_scale` (above 0, in the units of the residual). **Result:** the fitted values and the value of the loss. **It fails when:** `loss` is not 0 to 4 or `f_scale` is not above 0 (kind 1).

**Example:** fit `a exp(b k)` to 8 measurements, two of them wrong by 2, with the Huber loss and `f_scale` 0.1, from `(1, -0.1)`. The answer is `a = 2.0940` and `b = -0.5046`.

**Sources:** Levenberg, K. (1944), A method for the solution of certain non-linear problems in least squares, Quarterly of Applied Mathematics 2(2), pages 164-168; Marquardt, D. W. (1963), An Algorithm for Least-Squares Estimation of Nonlinear Parameters, Journal of the Society for Industrial and Applied Mathematics 11(2), pages 431-441. Method: `docs/methods/lm.md#levenberg_marquardt_robust`. Status: open: cited work not read (read: none, locator missing).

### nelder_mead_bounded

**In plain words:** Finds the lowest point of a rule with several inputs when each input must stay between a lower and an upper limit. It needs no slopes.

**Inputs:** as `nelder_mead`, plus `lower` and `upper`, one limit for each input, in the units of that input. **Result:** the lowest point inside the limits and its value. **It fails when:** the start is outside the limits, a lower limit is not below its upper limit, or a limit is not finite or is missing (kind 1).

**Example:** for `f = (x1 - 1)^2 + (x2 + 2)^2 + (x3 - 0.5)^2` with the limits `-4 -1 -4` and `0.8 4 4`, from `(0, 0, 0)`, the answer is `0.8000 -1.0000 0.5000` with value `1.0400`.

**Sources:** Nelder, J. A. and Mead, R. (1965), A Simplex Method for Function Minimization, The Computer Journal 7(4), pages 308-313. Method: `docs/methods/nelder_mead.md#nelder_mead_bounded`. Status: open: cited work not read (read: none, locator missing).

### powell_bounded

**In plain words:** Finds the lowest point of a rule with several inputs when each input must stay between a lower and an upper limit. It needs no slopes. It often needs fewer calls than `nelder_mead_bounded` on smooth rules.

**Inputs, result and errors:** as `nelder_mead_bounded`.

**Example:** the same rule, limits and start give `0.8000 -1.0000 0.5000` with value `1.0400`.

**Sources:** Powell, M. J. D. (1964), An efficient method for finding the minimum of a function of several variables without calculating derivatives, The Computer Journal 7(2), pages 155-162. Method: `docs/methods/powell.md#powell_bounded`. Status: open: cited work not read (read: none, locator missing).

## Calibration curves for assays

These functions turn a table of instrument readings into a calibration curve and read concentrations back from it. They are in `ricemath_optim_small::calibration`. The `Curve` value chooses one of three kinds:

- `Curve::Logistic4`: `f(x) = d + (a - d) / (1 + exp(b (ln x - ln c)))`, with `p = [a, b, ln c, d]`. It is the same as `d + (a - d) / (1 + (x / c)^b)`. For `b > 0` the response goes from `a` (at a very small `x`) to `d` (at a very large `x`). A program with base-10 logarithms has a slope `b10`; here `b = b10 * ln 10`.
- `Curve::Logistic5`: `f(x) = d + (a - d) / (1 + exp(b (ln x - ln c)))^g`, with `p = [a, b, ln c, d, g]` and `g > 0`. With `g = 1` it is the four-parameter curve.
- `Curve::MichaelisMenten`: `f(x) = vmax * x / (km + x)`, with `p = [vmax, ln km]`.

The concentration `x` is in the units of your data. The parameter `ln c` is the natural logarithm of the half-response concentration, so the concentration stays above 0 during a fit. Make the plain call first (start values, then the fit). The weights, the covariance and the uncertainties are options after it. The 11 functions work with `f32` and `f64`; the logarithms and exponentials are computed in `f64` and rounded to the type.

### curve_value

**In plain words:** Gives the response of the curve at one concentration.

**Inputs:** `curve`; `p`, the parameters in the order above (finite; `b` not 0; `g` above 0); `x`, the concentration (above 0; for Michaelis-Menten 0 or more).

**Result:** the response, in the units of your readings.

**It fails when:** `p` has the wrong length or a value that is not valid, or `x` is out of range.

**Method:** It evaluates the formula above, in a stable form for a very large or very small `x`.

**More detail:** `curve_value(Curve::Logistic4, &[2.0, 1.5, 0.0, 0.0], 1.0)` gives `1.0`, half way between the plateaus, because `ln c = 0`.

**How it fits:** [curve_gradient](#curve_gradient) gives the slopes; [curve_inverse](#curve_inverse) goes the other way.

**Sources:** definition. Method: `docs/methods/calibration.md#curve_value`. Status: complete.

### curve_gradient

**In plain words:** Gives the response and its slope with respect to each parameter.

**Inputs:** the inputs of [curve_value](#curve_value), and `grad`, a list of at least as many numbers as the curve has parameters.

**Result:** the response; `grad` holds one slope per parameter, in the order of `p`.

**It fails when:** the inputs of [curve_value](#curve_value) are not valid, or `grad` is too short.

**Method:** The chain rule on the formula. The slopes agree with numerical differentiation at 40 digits to 1e-11 (relative) in the tests.

**More detail:** For `p = [10, 2, 0, 1]` at `x = 1`, the response is `5.5` and the slope with respect to `a` is `0.5`.

**How it fits:** [curve_fit](#curve_fit) uses these slopes as its Jacobian.

**Sources:** derived. Method: `docs/methods/calibration.md#curve_gradient`. Status: complete.

### curve_start

**In plain words:** Finds start values for a fit from the data itself.

**Inputs:** `curve`; `x` and `y`, the concentrations and the readings (the same length, at least as many points as parameters, finite); `p`, the output list.

**Result:** `p` holds the start values. For the logistic curves the plateaus come from the readings at the smallest and the largest concentration, and the slope and `ln c` from a line through the scaled readings. For Michaelis-Menten they come from a line through `1 / y` against `1 / x`. `g` starts at 1.

**It fails when:** the data is not valid, `p` is too short, or the data has no curve in it (the two end readings are equal, or all Michaelis-Menten readings are 0). The error names `y`.

**Method:** Linear regression on a transformed table, derived from the definition of each curve.

**More detail:** For `x = [0.1, 0.3, 1, 3, 10, 30]` and `y = [9.9, 9.5, 7, 3, 0.6, 0.15]` the start value of `a` is above that of `d`.

**How it fits:** Call it before [curve_fit](#curve_fit).

**Sources:** algorithm. Method: `docs/methods/calibration.md#curve_start`. Status: open: start values come from line fits with no source named; the method is not yet traced to a work.

### curve_work_len

**In plain words:** Tells how many spare numbers [curve_fit](#curve_fit) and [curve_covariance](#curve_covariance) need for `m` points.

**Inputs:** `curve`; `m`, the number of points.

**Result:** the length of the `work` list.

**It fails when:** it does not fail.

**Method:** The larger of `lm_work_len(m, n)` and `m * n + n * n + n`.

**More detail:** `curve_work_len(Curve::Logistic4, 8)` is at least 32.

**How it fits:** Call it before [curve_fit](#curve_fit).

**Sources:** definition. Method: `docs/methods/calibration.md#curve_work_len`. Status: complete.

### curve_fit

**In plain words:** Fits the curve to your readings by weighted least squares.

**Inputs:** `curve`; `x` and `y` (see [curve_start](#curve_start)); `weights`, one per point, finite and at least 0 (use `1 / s^2` for a reading with standard deviation `s`, or all 1); `p`, the start values, replaced by the best values; `options`; `work`, at least `curve_work_len(curve, m)` numbers.

**Result:** the final cost (half the weighted sum of squared residuals) and the usual counts. The parameters are in `p`.

**It fails when:** the data, the weights, `p`, the options or `work` are not valid; the start values give a response that is not finite; or the search reaches its limit (the best values are in `p`).

**Method:** [levenberg_marquardt](#levenberg_marquardt) with weights, and the slopes of [curve_gradient](#curve_gradient). A fit to exact data returns the parameters. A fit to fixed noisy data agrees with a high-precision least-squares solution to 1e-5 (relative) in the tests.

**More detail:** Start with [curve_start](#curve_start), then call `curve_fit(Curve::Logistic4, &x, &y, &[1.0; 9], &mut p, &Options::default(), &mut work)`.

**How it fits:** [curve_covariance](#curve_covariance) gives the error bars.

**Sources:** Levenberg, K. (1944), A method for the solution of certain non-linear problems in least squares, Quarterly of Applied Mathematics 2(2), pages 164-168; Marquardt, D. W. (1963), An Algorithm for Least-Squares Estimation of Nonlinear Parameters, Journal of the Society for Industrial and Applied Mathematics 11(2), pages 431-441. Method: `docs/methods/calibration.md#curve_fit`. Status: open: weighted Levenberg-Marquardt fit; the cited papers were not read (locator missing).

### curve_covariance

**In plain words:** Gives the error bars of the fitted parameters.

**Inputs:** `curve`; `x`; `weights`; `p`, the fitted values; `cost`, the cost that [curve_fit](#curve_fit) returned; `cov`, at least `n * n` numbers; `work`.

**Result:** `cov` holds the `n` by `n` covariance matrix, row by row. The square roots of its diagonal are the standard errors.

**It fails when:** an input is not valid, there are not more points than parameters, or the data cannot tell two parameters apart.

**Method:** [covariance](#covariance) on the weighted slope table at `p`.

**More detail:** After a fit, call `curve_covariance(Curve::Logistic4, &x, &w, &p, fit.value, &mut cov, &mut work)`.

**How it fits:** The matrix feeds [curve_value_u](#curve_value_u), [curve_inverse_u](#curve_inverse_u) and [curve_half_response_u](#curve_half_response_u).

**Sources:** derived. Method: `docs/methods/calibration.md#curve_covariance`. Status: complete.

### curve_value_u

**In plain words:** Gives the response of the fitted curve and its standard uncertainty.

**Inputs:** the inputs of [curve_value](#curve_value), and `cov` with at least `n * n` finite numbers.

**Result:** the response and `sqrt(g^T cov g)`, where `g` is the list of slopes. It is the uncertainty of the curve, not of a new reading.

**It fails when:** the inputs of [curve_value](#curve_value) are not valid or `cov` is too short.

**Method:** First-order propagation.

**More detail:** With a variance of `0.04` for `a` only, and `x = c` (four-parameter curve with `b = 1`), the uncertainty is `0.1`.

**How it fits:** [curve_value](#curve_value) gives the response alone.

**Sources:** derived. Method: `docs/methods/calibration.md#curve_value_u`. Status: complete.

### curve_inverse

**In plain words:** Gives the concentration that makes a given reading.

**Inputs:** `curve`; `p`; `y`, the reading. It must lie strictly between the two plateaus.

**Result:** the concentration, in the units of `x`.

**It fails when:** `p` is not valid, `y` is not finite, or `y` is on or outside a plateau. The error names `y`. There is no number for such a reading.

**Method:** The closed-form inverse of the curve. For the four-parameter curve, `ln x = ln c + ln((1 - t) / t) / b` with `t = (y - d) / (a - d)`. For the five-parameter curve, `ln x = ln c + ln(t^(-1/g) - 1) / b`.

**More detail:** A reading from [curve_value](#curve_value) at `x = 2.5` gives `2.5` back to 1e-12.

**How it fits:** [curve_inverse_u](#curve_inverse_u) adds the uncertainty.

**Sources:** derived. Method: `docs/methods/calibration.md#curve_inverse`. Status: complete.

### curve_inverse_u

**In plain words:** Gives the concentration for a reading and its standard uncertainty.

**Inputs:** the inputs of [curve_inverse](#curve_inverse), `cov` from [curve_covariance](#curve_covariance), and `sigma_y`, the standard uncertainty of the reading (finite, 0 or more).

**Result:** the concentration and its standard uncertainty. The rule is first order: `var(x) = (dx/dp)^T cov (dx/dp) + (sigma_y / f'(x))^2`. It is poor near a plateau.

**It fails when:** the inputs of [curve_inverse](#curve_inverse) are not valid, `cov` is too short or `sigma_y` is not valid.

**Method:** Implicit derivatives of `f(x; p) = y`.

**More detail:** For `p = [0, 1, 0, 10]`, `y = 5` and `sigma_y = 0.5`, the result is `(1, 0.2)` when `cov` is 0.

**How it fits:** [curve_half_response_u](#curve_half_response_u) is the case of the middle reading.

**Sources:** derived. Method: `docs/methods/calibration.md#curve_inverse_u`. Status: complete.

### curve_half_response

**In plain words:** Gives the concentration where the curve is half way between its two plateaus.

**Inputs:** `curve`; `p`.

**Result:** the concentration, always above 0. It is `c` for the four-parameter curve, `km` for Michaelis-Menten and `exp(ln c + ln(2^(1/g) - 1) / b)` for the five-parameter curve.

**It fails when:** `p` is not valid or the two plateaus are equal.

**Method:** The inverse at the middle of the plateaus.

**More detail:** `p = [0, 2, ln 2, 1]` gives `2`.

**How it fits:** [curve_half_response_u](#curve_half_response_u) adds the uncertainty.

**Sources:** derived. Method: `docs/methods/calibration.md#curve_half_response`. Status: complete.

### curve_half_response_u

**In plain words:** Gives the half-response concentration and its standard uncertainty.

**Inputs:** the inputs of [curve_half_response](#curve_half_response), and `cov`.

**Result:** the concentration and `x * sqrt(h^T cov h)`, where `h` holds the slopes of `ln x` with respect to the parameters.

**It fails when:** the inputs of [curve_half_response](#curve_half_response) are not valid or `cov` is too short.

**Method:** First-order propagation on the logarithm.

**More detail:** For Michaelis-Menten with a variance of `0.01` for `ln km`, the uncertainty is `0.1 * km`.

**How it fits:** Use it with [curve_covariance](#curve_covariance).

**Sources:** derived. Method: `docs/methods/calibration.md#curve_half_response_u`. Status: complete.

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

**More detail:** The [gradient](https://en.wikipedia.org/wiki/Gradient) holds the slope of `f` along each input. The function finds slope `j` with a central difference: `(f(x + h*e_j) - f(x - h*e_j)) / (2*h)`, where `e_j` moves only input `j`. The step is `h = cbrt(EPSILON) * |x[j]|`, or `cbrt(EPSILON)` when `x[j]` is 0. The cube root of the [machine precision](https://en.wikipedia.org/wiki/Machine_epsilon) balances two errors: the rounding error of the subtraction and the error of the formula. Each input costs 2 calls of `f`. The function puts `x` back to its bits before it returns.

**How it fits:** Use it to check slopes that you wrote by hand, or when you need the slope of a rule that gives one number. For a rule that gives a list of residuals, use [jacobian_fd](#jacobian_fd). To fit residuals, call [levenberg_marquardt_fd](#levenberg_marquardt_fd), which finds slopes by itself.

**In Ada:** the package has the functions `Gradient_FD`, `Gradient_Richardson`, `Derivative_Richardson` and `Hessian_FD` (units: result units per input unit; `Hessian_FD`: per unit of input i times unit of input j). For `x**2 + y**3` at `[2.0, 1.0]`, `Gradient_FD` gives 4 evaluations and slopes `3.99999999996333` and `3.00000000008250`, `Gradient_Richardson` gives 8 evaluations and `4.00000000000000` and `2.99999999999993`, and `Hessian_FD` gives 9 evaluations with `2.0` and `6.0` on the diagonal. An empty or not finite `x`, a short output list or a value that is not finite is an error. The Ada page also has `Covariance_Unscaled`, `Standard_Errors`, `Correlation` and `Levenberg_Marquardt_Robust`, with units, errors and one example each.

**Sources:** derived. Method: `docs/methods/diff.md#gradient_fd`. Status: complete.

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

**More detail:** The [Jacobian](https://en.wikipedia.org/wiki/Jacobian_matrix_and_determinant) holds the slope of each residual along each input. Entry `(k, j)` is the slope of residual `k` with input `j`. The function finds column `j` with a forward difference: `(r(x + h*e_j) - r0) / h`, where `r0` holds the residuals at `x`. The step is `h = sqrt(EPSILON) * |x[j]|`, or `sqrt(EPSILON)` when `x[j]` is 0, adjusted to the real floating-point step. Because `r0` is given, each input costs only one call of `f`. If `r0` is old, the slopes are wrong. The function puts `x` back to its bits before it returns.

**How it fits:** [levenberg_marquardt_fd](#levenberg_marquardt_fd) calls it in each iteration. Call it yourself to get the Jacobian at the fitted values for [covariance](#covariance). For a rule that gives one number, use [gradient_fd](#gradient_fd).

**Sources:** derived. Method: `docs/methods/diff.md#jacobian_fd`. Status: complete.

## Solving sets of equations with a symmetric matrix

### cholesky_factor

**In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.

**Inputs:**
- `a`: the matrix, row by row. It needs at least `n` times `n` numbers. Only the lower triangle counts. The triangle is replaced by the result.
- `n`: the size of the matrix. It must be at least 1.

**Result:** nothing. The lower triangle of `a` holds the factor.

**It fails when:** `n` is 0, or `a` is too short. It also fails when the matrix is not positive definite (a pivot is not above zero, or is not a number). Some columns of `a` may then be changed.

**Method:** It writes the matrix A as L times the mirror of L, column by column.

**More detail:** The [Cholesky decomposition](https://en.wikipedia.org/wiki/Cholesky_decomposition) writes a symmetric, [positive definite](https://en.wikipedia.org/wiki/Positive-definite_matrix) matrix A as `L * L^T`, where `L` is a [triangle](https://en.wikipedia.org/wiki/Triangular_matrix) with zeros above the diagonal. The function works column by column. It reads only the lower triangle of `a` and writes `L` over it. It needs the square root of each pivot, so each pivot must be above zero. If it is not, the matrix is not positive definite and the function gives `NotPositiveDefinite` with the number of the column. The upper triangle stays as it was.

**How it fits:** Call it once for a matrix, then call [cholesky_solve](#cholesky_solve) for each right-hand side. [levenberg_marquardt](#levenberg_marquardt) uses it for each step, and [covariance](#covariance) uses it for `J^T J`.

**Sources:** Golub, G. H. and Van Loan, C. F., Matrix Computations. Method: `docs/methods/linalg.md#cholesky_factor`. Status: complete.

### cholesky_solve

**In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.

**Inputs:**
- `l`: the factor from `cholesky_factor`, row by row. It needs at least `n` times `n` numbers.
- `n`: the size of the matrix. It must be at least 1.
- `b`: the right-hand side. It needs at least `n` numbers. The answer replaces the first `n` of them.

**Result:** nothing. The answer is in `b`. Its units are the units of `b` divided by the units of the matrix.

**It fails when:** `n` is 0, `l` is too short, or `b` is too short. `b` is not changed in these cases. The function does not check that the factor is good.

**Method:** It solves with the triangle forward, and then with its mirror backward.

**More detail:** The function solves `A x = b` when `A = L * L^T`. It does this in two easy steps. [Forward substitution](https://en.wikipedia.org/wiki/Triangular_matrix#Forward_and_back_substitution) solves `L y = b`. Back substitution then solves `L^T x = y`. The answer replaces the first `n` numbers of `b`. The function does not check the pivots of `l`, so give it a factor from [cholesky_factor](#cholesky_factor) and not the original matrix. If `A` has units A and `b` has units B, then `x` has units B / A.

**How it fits:** Call it after [cholesky_factor](#cholesky_factor), as many times as you have right-hand sides. [levenberg_marquardt](#levenberg_marquardt) uses it for each step, and [covariance](#covariance) uses it for each column.

**Sources:** Golub, G. H. and Van Loan, C. F., Matrix Computations. Method: `docs/methods/linalg.md#cholesky_solve`. Status: complete.

## Least squares with amounts that cannot be negative

Module `ricemath_optim_small::nnls`. The functions need no allocation. `nnls_work_len(m, n)` gives the size of `work`.

These functions are in Rust, the C library, Python, C#, Java, Perl, R, Go, Ada, JavaScript and WebAssembly. The Excel add-in has them as `NNLS` and the related names. Fortran, COBOL and the Excel XLL have `nnls`, `nnls_weighted`, `bounded_least_squares` and `nnls_with_sum_constraint` (the XLL names are `NNLS`, `NNLS_WEIGHTED`, `BOUNDED_LEAST_SQUARES` and `NNLS_WITH_SUM_CONSTRAINT`). Fortran and COBOL also have `nnls_covariance` and `nnls_work_len`; the Excel XLL does not offer `nnls_covariance` or `nnls_work_len`. MATLAB and Octave do not have them yet. See each language page.

### nnls

**In plain words:** Finds the best non-negative amounts `x` so that `A x` is close to `b`. Use it for shares of components, activities or mixing fractions.

**Inputs:**
- `a`: the table of the model, `m` rows and `n` columns, stored row by row. It needs `m` times `n` numbers, all finite.
- `m`: the number of measurements. It must be at least 1.
- `n`: the number of unknowns. It must be from 1 to 64.
- `b`: the `m` measurements, all finite.
- `x`: the output, `n` numbers.
- `work`: spare numbers. It needs `nnls_work_len(m, n)` = `m * n + 2 * m + 4 * n`. After the call its first `n` numbers are the dual vector `w = A'(b - A x)`.

**Result:** `x`, and the outcome with `residual_norm`, `iterations` and `free_count`. The conditions hold: `x >= 0`, `w <= 0` where `x` is 0, `w = 0` where `x > 0`.

**It fails when:** `m` is 0, `n` is 0 or more than 64, a list is too short, a value is not finite, the free columns are dependent (`InvalidInput`), or `3 n` passes do not converge (`IterationLimit`).

**Method:** The active-set method of Lawson and Hanson with a Householder QR solve on the free columns (the book was not read).

**How it fits:** Start here. See also [nnls_weighted](#nnls_weighted), [bounded_least_squares](#bounded_least_squares) and [nnls_covariance](#nnls_covariance).

**Example:**
```rust
use ricemath_optim_small::nnls::nnls;
let a = [1.0_f64, 0.0, 1.0, 1.0, 1.0, 2.0];
let mut x = [0.0; 2];
let mut work = [0.0; 20];
let out = nnls(&a, 3, 2, &[4.0, 2.0, 1.0], &mut x, &mut work)?;
// x = (7/3, 0), residual_norm = sqrt(14/3)
```

**Sources:** Lawson, C. L. and Hanson, R. J. (1974), Solving Least Squares Problems. Method: `docs/methods/nnls.md#nnls`. Status: open: cited text taken via the task text; the work itself was not read (locator missing).

### nnls_weighted

**In plain words:** Like [nnls](#nnls), when each measurement has its own standard deviation.

**Inputs:**
- `a`: the table of the model, `m` rows and `n` columns, stored row by row. It needs `m` times `n` numbers, all finite.
- `m`: the number of measurements. It must be at least 1.
- `n`: the number of unknowns. It must be from 1 to 64.
- `b`: the `m` measurements, all finite.
- `sigma`: `m` standard deviations, each finite and above 0.
- `x`, `work`: as for [nnls](#nnls).

**Result:** As [nnls](#nnls), for the rows scaled by `1 / sigma`. `residual_norm` is the square root of chi-square.

**It fails when:** As [nnls](#nnls), or `sigma` is short, not finite or not above 0.

**Method:** It scales each row by `1 / sigma_i` and runs the same method.

**How it fits:** Use it before [nnls_covariance](#nnls_covariance) when the data have unequal errors.

**Example:**
```rust
use ricemath_optim_small::nnls::nnls_weighted;
let a = [1.0_f64, 0.0, 0.0, 1.0];
let mut x = [0.0; 2];
let mut work = [0.0; 16];
nnls_weighted(&a, 2, 2, &[2.0, -1.0], &[1.0, 2.0], &mut x, &mut work)?;
// x = (2, 0)
```

**Sources:** Lawson, C. L. and Hanson, R. J. (1974), Solving Least Squares Problems. Method: `docs/methods/nnls.md#nnls_weighted`. Status: open: cited text taken via the task text; the work itself was not read (locator missing).

### bounded_least_squares

**In plain words:** Finds the best amounts `x` with `lower <= x <= upper` for each unknown. A bound may be infinite.

**Inputs:**
- `a`: the table of the model, `m` rows and `n` columns, stored row by row. It needs `m` times `n` numbers, all finite.
- `m`: the number of measurements. It must be at least 1.
- `n`: the number of unknowns. It must be from 1 to 64.
- `b`: the `m` measurements, all finite.
- `lower`, `upper`: `n` bounds each; `lower <= upper`, no NaN.
- `x`, `work`: as for [nnls](#nnls). After the call `work[..n]` is `w = A'(b - A x)`.

**Result:** `x` and the outcome. With `g = -w`: `g >= 0` at a lower bound, `g <= 0` at an upper bound, `g = 0` between.

**It fails when:** As [nnls](#nnls), or a bound is NaN or `lower > upper`, or `3 n + 10` passes do not converge.

**Method:** The active-set idea with three sets (at lower, free, at upper), started at zero projected on the bounds. Stark and Parker (1995) was not read.

**How it fits:** The general form of [nnls](#nnls).

**Example:**
```rust
use ricemath_optim_small::nnls::bounded_least_squares;
let a = [1.0_f64, 0.0, 0.0, 1.0];
let mut x = [0.0; 2];
let mut work = [0.0; 16];
bounded_least_squares(&a, 2, 2, &[3.0, -1.0], &[0.0, 0.0], &[2.0, 5.0], &mut x, &mut work)?;
// x = (2, 0)
```

**Sources:** Lawson, C. L. and Hanson, R. J. (1974), Solving Least Squares Problems; Stark, P. B. and Parker, R. L. (1995), Bounded-variable least squares. Method: `docs/methods/nnls.md#bounded_least_squares`. Status: open: cited text taken via the task text; the work itself was not read (locator missing).

### nnls_covariance

**In plain words:** Gives the uncertainty of the amounts that [nnls](#nnls) left above zero. This is the covariance for a fixed free set: an unknown held at zero has no symmetric uncertainty, and near a bound the true spread is cut off. For that case repeat the fit on noisy copies of the data (Monte Carlo).

**Inputs:**
- `a`, `m`, `n`: as for [nnls](#nnls).
- `x`: the result of [nnls](#nnls).
- `residual_norm`: from the outcome; finite, not negative.
- `cov`: output, `n` times `n` numbers; rows and columns of unknowns at zero are 0.
- `work`: `2 * n * n` numbers.

**Result:** `cov = s^2 (A_P' A_P)^-1` for the free set `P` (`x > 0`), `s^2 = residual_norm^2 / (m - |P|)`.

**It fails when:** `m` is not more than the number of free unknowns, a list is too short, a value is not finite, or `A_P' A_P` is singular.

**Method:** Cholesky inverse of the normal matrix of the free columns.

**How it fits:** Call it after [nnls](#nnls).

**Example:**
```rust
use ricemath_optim_small::nnls::nnls_covariance;
let a = [1.0_f64, 0.0, 0.0, 1.0, 1.0, 1.0];
let mut cov = [0.0; 4];
let mut work = [0.0; 8];
nnls_covariance(&a, 3, 2, &[1.0, 0.0], 2.0, &mut cov, &mut work)?;
// cov[0] = 1, other entries 0
```

**Sources:** algorithm. Method: `docs/methods/nnls.md#nnls_covariance`. Status: open: derivation not yet written.

### nnls_with_sum_constraint

**In plain words:** Finds non-negative shares that add up to `total`.

**Inputs:**
- `a`: the table of the model, `m` rows and `n` columns, stored row by row. It needs `m` times `n` numbers, all finite.
- `m`: the number of measurements. It must be at least 1.
- `n`: the number of unknowns. It must be from 1 to 64.
- `b`: the `m` measurements, all finite.
- `total`: the sum, finite, not negative.
- `x`: output. `work`: `nnls_work_len(m + 1, n)` numbers.

**Result:** `x` and the outcome of the problem with one more row. The sum holds to about 1e-6 relative, not exactly.

**It fails when:** As [nnls](#nnls), or `total` is not finite or is negative.

**Method:** It adds the row `(w ... w | w total)` with `w = 1e6 * ||A||_1` and calls the NNLS method.

**How it fits:** A penalty form of [nnls](#nnls).

**Example:**
```rust
use ricemath_optim_small::nnls::nnls_with_sum_constraint;
let a = [1.0_f64, 0.0, 0.0, 1.0];
let mut x = [0.0; 2];
let mut work = [0.0; 24];
nnls_with_sum_constraint(&a, 2, 2, &[0.6, 0.6], 1.0, &mut x, &mut work)?;
// x[0] + x[1] is 1 to about 1e-6
```

**Sources:** Lawson, C. L. and Hanson, R. J. (1974), Solving Least Squares Problems. Method: `docs/methods/nnls.md#nnls_with_sum_constraint`. Status: open: cited text taken via the task text; the work itself was not read (locator missing).

### nnls_work_len

**In plain words:** Tells how many spare numbers [nnls](#nnls) needs for `m` rows and `n` columns.

**Inputs:**
- `m`, `n`: the sizes.

**Result:** `m * n + 2 * m + 4 * n`.

**It fails when:** it does not fail.

**Method:** It adds the sizes of the lists.

**How it fits:** Call it before [nnls](#nnls).

**Example:**
```rust
use ricemath_optim_small::nnls::nnls_work_len;
assert_eq!(nnls_work_len(3, 2), 20);
```

**Sources:** definition. Method: `docs/methods/nnls.md#nnls_work_len`. Status: complete.

## Fitting with errors in x and in y

### odr_fit

**In plain words:** Fits a model when both x and y have errors, and you can give the slopes of the model.

**Inputs:** `model(x, beta, out)` writes the q model values at the m x values; `deriv(x, beta, g, xd)` writes `df/dbeta` (q by p) and `df/dx` (q by m), row by row; `data` holds n points with x, y and the standard deviations of both (0 is allowed when the errors do not make a singular matrix); `beta` is the start value (1 to 32 values; m and q at most 8; n q at least p); `out` holds the lists for the corrections (n m) and the covariance (p p); `work` of at least `odr_work_len(n, p, m, q)` numbers. Give a good start value.

**Result:** the best `beta`, the corrections of x in `out.delta`, the first-order covariance of `beta` in `out.cov`, and `OdrOutcome`: the sum of squares `s`, the degrees of freedom `n q - p`, `scale = s / dof` (multiply the covariance by it to scale it), the iterations and the reason for the stop.

**It fails when:** an input is not valid, the model is not finite at the start, a matrix of a point is singular (the number of the point is given), or the search reaches `max_iter` or `max_evals`.

**Method:** For each point it finds the true x that is nearest to the measured x in the metric of the errors, and then takes a damped Gauss-Newton step on `beta` with the sum of squares `S` of the points.

**Example:** for the line `b0 + b1 x` through the York data the answer is `b0 = 5.47991022` and `b1 = -0.48053341`, with `S = 11.866353194`.

**How it fits:** [odr_work_len](#odr_work_len) sizes `work`; `levenberg_marquardt_weighted` fits when x is exact. S can have several minima when the errors of x are large against the curvature of the model.

### odr_fit_cov

**In plain words:** Fits a model when both x and y have errors that are linked, with one covariance matrix for each point.

**Inputs:** as `odr_fit`, but `data.cov` holds for each point a symmetric matrix of side m + q (x first, then y) in squared units.

**Result:** as `odr_fit`.

**It fails when:** as `odr_fit`; a bad matrix list gives an error named `cov`.

**Method:** as `odr_fit`, with the blocks of the matrix instead of the standard deviations.

**Example:** for a line and a diagonal matrix with variances 0.01 for each point, the answer is the same as for `odr_fit` with the standard deviations 0.1.

**How it fits:** [odr_work_len](#odr_work_len) sizes `work`; `levenberg_marquardt_weighted` fits when x is exact. S can have several minima when the errors of x are large against the curvature of the model.

### odr_fit_fd

**In plain words:** Fits a model when both x and y have errors, and you cannot give the slopes of the model.

**Inputs:** as `odr_fit` without `deriv`; the model must be smooth.

**Result:** as `odr_fit`.

**It fails when:** as `odr_fit`.

**Method:** as `odr_fit`, with the slopes from `jacobian_fd` on the joined vector of x and beta.

**Example:** for the York data the answer agrees with `odr_fit` to about 6 places.

**How it fits:** [odr_work_len](#odr_work_len) sizes `work`; `levenberg_marquardt_weighted` fits when x is exact. S can have several minima when the errors of x are large against the curvature of the model.

### odr_fit_implicit

**In plain words:** Fits a curve given by an equation, such as a circle or an ellipse, to measured points with errors.

**Inputs:** as `odr_fit`, but the model writes one value that is 0 on the curve, and there is no y (`data.y`, `data.sigma_y` and `data.q` are ignored). Give `sigma_x` for every x value and a start value near the answer.

**Result:** as `odr_fit`; the degrees of freedom are `n - p`.

**It fails when:** as `odr_fit`; a point where the slope of the equation is 0 gives a singular matrix.

**Method:** as `odr_fit` with y = 0, `Syy = 0` and `Sxy = 0`.

**Example:** for 5 points near the unit circle `(x - a)^2 + (y - b)^2 - r^2 = 0` from the start `(0.1, -0.1, 0.9)` the fit finds the circle.

**How it fits:** [odr_work_len](#odr_work_len) sizes `work`; `levenberg_marquardt_weighted` fits when x is exact. S can have several minima when the errors of x are large against the curvature of the model.

### odr_fixed

**In plain words:** Fits as `odr_fit`, with some parameters held fixed and with lower and upper bounds.

**Inputs:** as `odr_fit`, and `limits` with three optional parts: `fixed` (p flags), `lower` and `upper` (p values, no NaN, lower not above upper).

**Result:** as `odr_fit`; the degrees of freedom use the free parameters only and the covariance is 0 for the fixed ones.

**It fails when:** as `odr_fit`; a bad part of `limits` gives an error named `fixed`, `lower` or `upper`.

**Method:** as `odr_fit`; a parameter on its bound with a step that points outward is held, and a step is cut to the bounds.

**Example:** with the intercept fixed at 1 the fit of a line keeps `beta[0] = 1` and the degrees of freedom are n q - 1.

**How it fits:** [odr_work_len](#odr_work_len) sizes `work`; `levenberg_marquardt_weighted` fits when x is exact. S can have several minima when the errors of x are large against the curvature of the model.

### odr_work_len

**In plain words:** Tells you how many spare numbers the fits with errors in x and y need.

**Inputs:** `n` points, `p` parameters, `m` x values and `q` y values of a point; whole numbers.

**Result:** the length of `work`: n m + 2 p p + 4 p + m m + 2 q q + 3 m q + 2 q p + 3 q + 2 m.

**It fails when:** it does not fail; a huge value stops at the largest number.

**Method:** It adds the sizes of the lists.

**Example:** for n = 10, p = 2, m = 1 and q = 1 the answer is 41.

**How it fits:** [odr_work_len](#odr_work_len) sizes `work`; `levenberg_marquardt_weighted` fits when x is exact. S can have several minima when the errors of x are large against the curvature of the model.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
