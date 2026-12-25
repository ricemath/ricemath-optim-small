# Method: brent

## brent_min

Finds a local minimum of `f` between `a` and `b` with parabolic steps and golden-section steps.

Steps the code does: a parabola through the three best points x, w, v gives a step p / q. The step is used when it falls inside the interval and is less than half of the step before last. Otherwise the code takes a golden-section step into the larger part of the interval. A step is never shorter than t1 = xtol_abs + xtol_rel |x|. Stop when |x - mid| <= 2 t1 - (hi - lo) / 2.

Range and errors: `a`, `b` finite and different (either order); `Options::validate`; `NonFiniteValue` when the first value is not finite; `IterationLimit` at `max_iter` or `max_evals`.

Source: Brent (1973), book; not read (`read: none`). The function stays in the gap list.
