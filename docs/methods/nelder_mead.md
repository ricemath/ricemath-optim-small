# Method: nelder_mead

## nelder_mead_work_len

(n + 1) n + (n + 1) + 3 n numbers: n + 1 vertices of n numbers, n + 1 values and three vectors. Definition.

## nelder_mead

Definition: for n>0 finite starting coordinates and validated options,
initialize n+1 vertices: v0=x and v_i=x+0.05 max(|x_(i-1)|,1)e_(i-1).
Evaluate in vertex order; the first value must be finite. Map later
nonfinite objective values to positive infinity. At each iteration select
the first best b, last worst w, and first largest value excluding w (s).
No physical sorting of vertices is performed. Let c be the componentwise
mean of all vertices except w. Use the following ordered branches:

1. Reflect xr=c+(c-vw), coefficient 1, and evaluate fr.
2. If fr<fb, expand xe=c+2(c-vw), coefficient 2; replace w by xe only
   if fe<fr, otherwise by xr, including a tie.
3. Otherwise if fr<fs, replace w by xr.
4. Otherwise if fr<fw, contract outside xc=c+(xr-c)/2; accept if fc<=fr.
5. Otherwise contract inside xc=c+(vw-c)/2; accept if fc<fw.
6. If the chosen contraction fails, shrink every vertex except b:
   v_i=vb+(v_i-vb)/2, coefficient 1/2, reevaluating in index order.

Before a step, stop Tolerance if both max_i,j |v_ij-v_bj| <=
xtol_abs+xtol_rel max_j |v_bj| and fw-fb <= ftol_abs+ftol_rel |fb|.
This stop precedes the limit check. Otherwise max_iter or max_evals
returns IterationLimit; both exits copy the best vertex to x. A whole
step may finish beyond the evaluation budget. Workspace must hold
(n+1)n+(n+1)+3n elements. Coordinates and absolute x tolerance have input
units; function values and absolute f tolerance have objective units.
No convergence proof is claimed. Historical papers are unread see-also refs.

## nelder_mead_bounded

Definition: use the complete nelder_mead rule above, with one lower and
upper bound per coordinate, neither NaN and lower<=upper; infinite bounds
and fixed coordinates are allowed. The starting x must be feasible.
Reverse the initial coordinate step when x_j+step>upper_j, then clip each
start vertex to [lower,upper]. Clip reflection, expansion, contraction and
shrink points before evaluating. The centroid is not separately clipped.
All comparisons, tie rules, stops, limits and errors of the unbounded loop
remain in effect. Clipping can collapse vertices or fix a face; no
convergence proof is claimed for this rule.
