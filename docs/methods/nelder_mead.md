# Method: nelder_mead

## nelder_mead_work_len

(n + 1) n + (n + 1) + 3 n numbers: n + 1 vertices of n numbers, n + 1 values and three vectors. Definition.

## nelder_mead

Start simplex: x and x + 0.05 max(|x_i|, 1) e_i for each i. Each step sorts the vertices by value, computes the centroid c of all but the worst vertex w, and tries: reflection c + (c - w); if it is better than the best, expansion c + 2 (c - w); if it is not better than the second worst, an outside contraction c + (r - c) / 2 (reflection better than the worst) or an inside contraction c - (c - w) / 2; when a contraction fails, shrink every vertex halfway to the best. Stop when the simplex size is at most the x tolerance and the value spread is at most the f tolerance. `NonFiniteValue` when f(x) is not finite; `IterationLimit` at `max_iter` or `max_evals` (x holds the best vertex). Sources: Nelder and Mead (1965) and Lagarias et al. (1998); not read. Gap list.

## nelder_mead_bounded

The same loop; the start vertices and all trial points are clipped to the box lower <= x <= upper; the initial step is reversed when it goes beyond `upper`. Clipping may collapse the simplex onto a face. Fixed coordinates (lower = upper) are allowed.
