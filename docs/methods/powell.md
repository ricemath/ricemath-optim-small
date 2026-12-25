# Method: powell

## powell_work_len

n n + 3 n numbers: n directions of n numbers and three vectors. Definition.

## powell

Direction set: start with the n unit directions. One cycle runs a line search along each direction (`bracket_min`, then `brent_min`) and records the largest decrease. The new direction x - x_start replaces the direction of the largest decrease when the extrapolation test t < 0 holds. Stop when 2 (fs - fx) <= ftol_rel (|fs| + |fx|) + ftol_abs. `NonFiniteValue` when f(x) is not finite; `IterationLimit` at `max_iter`, `max_evals` or a failed line search (x holds the best point). Source: Powell (1964); not read. Gap list.

## powell_bounded

The same loop; the line intervals of Brent's method are limited to the feasible part of the line inside the box, and the extrapolated point is clipped. Fixed coordinates are allowed.
