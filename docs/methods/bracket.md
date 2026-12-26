# Method: bracket

## bracket_min

Derivation: suppose f is continuous on the finite interval with endpoints
a and c, and b is strictly between them with f(b) < min(f(a),f(c)). The
extreme value theorem supplies a minimizer on that closed interval. Its
value is <= f(b), so neither endpoint can minimize; at least one minimizer
is interior and hence a local minimum. With non-strict inequalities a
minimum still exists on the closed interval, but an interior local minimum
is not guaranteed (an endpoint can tie b). No unimodality is inferred.

Definition of the search: validate finite distinct a,b and all options.
The first raw f(a) must be finite. Map later nonfinite values to positive
infinity. If f(b) > f(a), exchange the points and values. Set
c = b + phi (b-a), phi = 1.618033988749895, the rounded positive root of
phi^2 = phi+1. While f(c) < f(b), shift (a,b) to (b,c) and extend again.
The direction can be decreasing in x; only f is downhill. Each extension
multiplies the directed step by phi, preserving b between a and c in exact
arithmetic. Return when f(b) <= f(a),f(c); ties are allowed. The initial
three evaluations precede the loop budget check. Within the loop, exhaustion
of max_evals or a nonfinite newly extended c returns IterationLimit.
There is no max_iter loop check. Floating overflow or rounding of points
is not an existence proof for a continuous objective. Coordinates have
input units, values objective units, and phi is dimensionless.
