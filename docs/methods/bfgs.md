# Method: bfgs

n is the number of inputs, x the point, g the gradient, work memory is given by the caller.

## bfgs_work_len

n n + 7 n numbers of the float type (the n by n inverse-Hessian estimate and seven vectors).

## bfgs_fd_work_len

n n + 8 n: the same as `bfgs_work_len` plus one vector for the difference gradient.

## lbfgs_work_len

2 m n + 2 m + 6 n for history m: m pairs (s, y) of n numbers, m scalars rho, m scalars for the two-loop recursion, and six vectors.

## bfgs

Derivation: take s=x_new-x, y=g_new-g and impose the inverse secant
condition H_new y=s. Put rho=1/(y^T s), V=I-rho s y^T and define
H_new=V H V^T+rho s s^T. Since V^T y=0, H_new y=s. Symmetry follows
by transposition. For nonzero z, z^T H_new z=(V^T z)^T H(V^T z)
+rho(s^T z)^2. If both terms vanish for positive definite H and rho>0,
then s^T z=0 and V^T z=z=0, a contradiction. Thus H_new is positive
definite, and g^T(-H_new g)<0 for g != 0. This proves descent of the
model direction, not global convergence of the implemented optimizer.

Expanding V H V^T gives H-rho(s(Hy)^T+(Hy)s^T)
+(rho+rho^2 y^T H y)ss^T, exactly the entry update in Memory::update.
Initially H=I; the first retained update first scales H by
 gamma=(s^T y)/(y^T y)>0. Strong Wolfe curvature along a descent p gives
s^T y=alpha(p^T g_new-p^T g) >= alpha(1-c2)(-p^T g)>0.
The code additionally skips a pair when s^T y <= eps ||s|| ||y|| or is NaN.
It resets H to I if the direction fails the descent threshold
 g^T p <= -MIN_POSITIVE, or retries a failed line search after a reset.
The strong Wolfe search uses c1=1e-4, c2=0.9 and at most 30 trials;
initial alpha=min(1,1/||g||) after a reset, otherwise 1. It doubles steps
until bracketing, then uses cubic interpolation kept 10 percent away from
both bracket ends, falling back to bisection for an unusable cubic.
Its sufficient-decrease test is f_trial<=f0+c1 alpha g^T p
+4 eps |f0|; the final term is a rounding slack. Curvature still requires
|p^T g_new|<=-c2 p^T g.

Inputs: nonempty finite x, validated options, sufficient workspace; a
nonfinite starting value or gradient gives NonFiniteValue. Trial values
must pass the line search's finite checks. Stop at ||g||_inf <= gtol,
or when both |df| <= ftol_abs+ftol_rel |f_new| and
||s||_inf <= xtol_abs+xtol_rel ||x_new||_inf. Budget exhaustion or failed
line search gives IterationLimit with the last accepted point in x.
Coordinates and f retain caller units; inverse-Hessian entries have
coordinate_i coordinate_j per objective units. Identity scaling is a
numerical convention, so parameter rescaling changes the search trajectory.
No external work was read for this derivation.

## bfgs_fd

Derivation: Taylor expansion at x in coordinate j gives
f(x+h e_j)=f+h f_j+h^2 f_jj/2+h^3 f_jjj/6
+h^4 f_jjjj/24+O(h^5), and the
corresponding expansion at -h. Subtract and divide by 2h to obtain
(f(x+h e_j)-f(x-h e_j))/(2h)=f_j+h^2 f_jjj/6+O(h^4)
(with sufficient smoothness). Roundoff scales as eps/h, so balancing it
against h^2 suggests h proportional to cbrt(eps). gradient_fd uses
h=cbrt(eps)|x_j| for nonzero x_j, otherwise cbrt(eps), with represented
endpoints and their actual separation. It restores x after perturbation.
The value callback copies x to scratch and returns NaN on a gradient error;
these approximate gradients then enter the BFGS derivation above.
Each value/gradient request counts 2n+1 objective calls. Workspace adds n
numbers. Input, stop and reset rules are those of bfgs. The exact-gradient
Wolfe proof does not establish curvature for the underlying exact function
when finite-difference errors dominate; the explicit pair check still applies.

## lbfgs

Derivation: expand one inverse update applied to g as
H_new g = (I-rho s y^T) H q + rho s(s^T g),
q=g-alpha y, alpha=rho s^T g. If r=H q, this is
r+s(alpha-rho y^T r). Repeating this identity recursively yields a first
loop from newest pair to oldest computing alpha_i=rho_i s_i^T q and
q=q-alpha_i y_i; apply H0=gamma I; then reverse the order and compute
beta_i=rho_i y_i^T r, r=r+s_i(alpha_i-beta_i). This is the two-loop
recursion in Pairs::direction; the caller negates r. gamma is the newest
(s^T y)/(y^T y), or 1 with no pairs. Only the last history pairs survive
in the ring. This equals the product of those retained inverse updates
starting from that H0, not the entire full BFGS history. Positive curvature
and the positivity proof for bfgs give descent in exact arithmetic.
History must be at least 1; input, skip, line search, reset, stop and error
rules are those of bfgs. A reset empties the pair history.
