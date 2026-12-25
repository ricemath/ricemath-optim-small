# Method: golden

## golden

Finds a local minimum of a one-input function `f` between two limits `a` and `b` (either order).

Equations (g = (3 - sqrt 5) / 2, about 0.382; lo < hi are the limits; x has the units of the input):
x1 = lo + g (hi - lo), x2 = hi - g (hi - lo).

Steps the code does:
1. Check `a`, `b` finite and different; check the options.
2. Evaluate `f` at x1 and x2. If both values are not finite, return `NonFiniteValue`.
3. Keep the part of the interval around the smaller value: if f(x1) < f(x2) the new `hi` is x2, else the new `lo` is x1. The kept inner point becomes the other inner point, so one new evaluation is needed per step.
4. Stop when hi - lo <= 2 (xtol_abs + xtol_rel |x|). Stop with `IterationLimit` at `max_iter` or `max_evals`; `x` then holds the best point.

Range and errors: `a`, `b` finite and different; `Options::validate`; `NonFiniteValue`; `IterationLimit`.

Source: the method is published by Kiefer (1953); that paper was not read (`read: none`), so the function stays in the gap list.
