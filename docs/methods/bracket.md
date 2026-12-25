# Method: bracket

## bracket_min

Finds three points a, b, c with f(b) below f(a) and f(c), so that a minimum lies between a and c.

Steps the code does: order the two start points so that f falls from a to b; set c = b + phi (b - a) with phi = 1.618033988749895; while f(c) < f(b), shift (a, b) = (b, c) and compute a new c. Stop when f(c) >= f(b).

Range and errors: `a`, `b` finite and different; only `max_evals` of the options is validated; `NonFiniteValue` when f(a) is not finite; `IterationLimit` when the search makes `max_evals` evaluations or c overflows.

Source: no source is named; the textbook downhill bracket search was written from the task text. The function stays in the gap list.
