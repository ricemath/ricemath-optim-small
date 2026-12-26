# Method: powell

## powell_work_len

n n + 3 n numbers: n directions of n numbers and three vectors. Definition.

## powell

Definition: for nonempty finite x, valid options and n*n+3*n workspace,
start with unit directions u_i and finite f(x). Each cycle copies xs=x,
fs=fx and searches along every u_i in order. Track the first largest strict
decrease big=fp-fx and its direction ib, initially big=0,ib=0.
A line search minimizes f(x+alpha u), first bracketing from alpha=0,1,
then using brent_min on bracket endpoints. Line options copy caller
tolerances but set max_iter=100,max_evals=200. Accept a line result only
if its value is strictly below fx; otherwise x stays unchanged.

After all directions stop Tolerance if
2(fs-fx)<=ftol_rel(|fs|+|fx|)+ftol_abs. Otherwise form d=x-xs,
evaluate ft=f(x+d), mapping nonfinite values to infinity. If ft<fs, form
 t=2(fs-2fx+ft)(fs-fx-big)^2-big(fs-ft)^2.
If t<0, search along d, copy the last direction to slot ib, then put d
in the last slot (even when that line did not improve fx). Otherwise
retain the direction set. Check outer iteration/evaluation limits at the
start of each cycle. A failed line search becomes IterationLimit with
the current accepted value; x keeps the accepted point. Initial nonfinite
value gives NonFiniteValue. Line failures need not report all callback
counts consumed inside the failed search. Input and objective units are
caller units. No convergence proof is claimed; Powell (1964) is an unread
historical see-also.

## powell_bounded

Definition: use powell's full cycle and replacement rule above. Bounds
must have n entries, neither endpoint NaN, lower<=upper, and contain the
starting x; infinite bounds and fixed coordinates are allowed. For a line,
intersect the alpha intervals between (lower_j-x_j)/u_j and
(upper_j-x_j)/u_j for all nonzero u_j, initially [-MAX,MAX]. If the
intersection has zero width or the direction is zero, spend no evaluations.
Otherwise call brent_min directly on that interval, without bracketing.
Clip line trials, accepted x and the extrapolated x+d to the box. Keep
the same strict improvement rule, cycle stop, budgets and error handling.
No convergence proof is claimed.
