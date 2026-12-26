# Method: brent

## brent_min

Derivation: let three distinct abscissae be a,b,c. Write their quadratic
interpolant as P(t) = f_b + B(t-b) + C(t-b)^2. With u=a-b, v=c-b,
U=f_a-f_b and V=f_c-f_b, the interpolation equations are
B u + C u^2 = U and B v + C v^2 = V. Elimination gives
C = (U v - V u)/(u v (u-v)) and
B = (U v^2 - V u^2)/(u v (v-u)). Solving P'(t)=B+2C(t-b)=0 gives

t = b - ((b-a)^2(f_b-f_c) - (b-c)^2(f_b-f_a)) /
        (2((b-a)(f_b-f_c) - (b-c)(f_b-f_a))).

The code uses b=x, a=w, c=v and rearranges this quotient as a displacement
p/q. A zero denominator, repeated point, or unsuitable parabola does not
supply a usable vertex. Golden fallback uses the ratio proved in
[golden](golden.md#golden), with rounded g=0.3819660112501051.

Definition of safeguards: sort finite distinct endpoints, validate options,
start at lo+g(hi-lo), and require a finite first value; x=w=v initially.
Let mid=(lo+hi)/2, t1=xtol_abs+xtol_rel |x| and t2=2 t1.
Stop when |x-mid| <= t2-(hi-lo)/2, before checking limits.
Attempt interpolation only when |e| > t1. Normalize q positive; accept
only if |p| < |q e_old/2| and q(lo-x) < p < q(hi-x).
Otherwise choose e toward the farther endpoint (hi if x < mid, lo otherwise)
and d=g e. For an accepted parabolic point within t2 of either endpoint,
use a displacement t1 toward mid. Enforce minimum displacement t1 in the
sign of d (negative for zero). Evaluate the trial, mapping nonfinite to
positive infinity. If fu <= fx, move the opposite endpoint to old x and
shift (v,w,x) to (w,x,u). Otherwise move the endpoint on u's side to u;
replace w if fu <= fw or w=x, else v if fu <= fv or v=x or v=w.
Limits return the best x, fx and counts. There is no general convergence
claim for multimodal functions. Displacements have input units and p/q has
input units; objective scaling cancels in the interpolation quotient.
Brent (1973) remains an unread historical see-also.
