# Method: lm

m residuals r(x), n inputs, m >= n. Cost F = (1/2) sum r_k^2. J is the m by n Jacobian, g = J^T r.

## lm_work_len

m n + 2 m + 2 n n + 3 n numbers: the Jacobian, two residual vectors, the n by n matrix and its factor, and three vectors. Definition.

## lm_robust_work_len

lm_work_len(m, n) + 2 m + n numbers for the weights, the scaled residuals and one more vector.

## levenberg_marquardt

Derivation: start from F(x)=r(x)^T r(x)/2 and the local residual model
r(x+d)=r+Jd+O(||d||^2). The damped quadratic is
Q(d)=||r+Jd||^2/2+mu ||d||^2/2. Differentiating gives
J^T r+(J^T J+mu I)d=0. Write A=J^T J, g=J^T r; the code factors
A+mu I and solves for dx=d. For z != 0 and mu>0,
z^T(A+mu I)z=||Jz||^2+mu ||z||^2>0. As mu grows,
d=-(I+A/mu)^-1 g/mu approaches -g/mu. This is a property of a fixed
local model, not a convergence theorem for arbitrary residuals.

The undamped model decrease is -g^T d-d^T A d/2. Substituting
A d=-g-mu d yields pred=d^T(mu d-g)/2, in squared residual units.
Hence rho=(F-F_trial)/pred compares actual with predicted decrease.
Changing both residual and Jacobian signs leaves A, g and pred unchanged.
Coordinates have parameter units, J has residual per parameter units, and
mu I assumes a numerical coordinate scaling; rescaling parameters changes
this convention. Residuals must have compatible units.

Definition of damping and safeguards: initialize mu=1e-3 max_i A_ii,
nu=2. This may be zero; the positive-definiteness argument above applies
only when mu>0 (or A itself is positive definite). A failed Cholesky
increases mu to mu nu and doubles nu. A step with finite trial cost and
rho>0 is accepted; recompute J,A,g and set
mu=mu max(1/3,1-(2rho-1)^3), nu=2. Otherwise leave x unchanged,
set mu=mu nu and double nu. Stop first if ||g||_inf<=gtol; after solving,
stop SmallStep if ||d||_inf<=xtol_abs+xtol_rel ||x||_inf before evaluating
the trial. There is no ftol stop in this loop. Budgets give IterationLimit
with the last accepted x left in place. Nonempty finite x, m>=n, valid
options and sufficient workspace are required; nonfinite initial residuals
give NonFiniteValue. The cited historical works remain unread see-also refs.

## levenberg_marquardt_fd

Derivation: for each residual k, Taylor expansion gives
r_k(x+h e_j)=r_k(x)+h J_kj+O(h^2), so
J_kj=(r_k(x+h e_j)-r_k(x))/h+O(h). jacobian_fd uses
h=sqrt(eps)|x_j|, falling back to sqrt(eps) when this is zero, and divides
by the represented increment. Balancing truncation O(h) with rounding
O(eps/h) explains that step scale. The original x is restored.
Substitute this Jacobian in the normal equations derived above; each
Jacobian costs n additional residual callbacks, counted in max_evals.
Workspace, input checks, damping, stops and errors are those of the
analytic-Jacobian loop. This is a forward difference, unlike bfgs_fd.

## levenberg_marquardt_weighted

Derivation: define D=diag(sqrt(w_k)). With fixed finite w_k>=0,
||D r||^2/2=sum w_k r_k^2/2 and the Jacobian of D r is D J.
The normal equations therefore use A=J^T D^2 J, g=J^T D^2 r.
The code multiplies each residual and its Jacobian row by sqrt(w_k), then
calls the same LM loop, so its damping and safeguards apply exactly.
Weights must have exactly m entries. Zero weights are allowed, but
callbacks must still provide finite starting residuals before scaling;
zero times an infinity is not a valid zero residual. All-zero finite data
produce zero g and stop immediately. Weights multiply squared residual
units; inverse-variance weights make the objective dimensionless.

## levenberg_marquardt_robust

Derivation: let s=f_scale>0, z_k=(r_k/s)^2 and
F=sum s^2 rho(z_k)/2. The chain rule gives
partial F/partial x_j=sum rho'(z_k) r_k J_kj.
Freezing w_k=rho'(z_k) therefore makes weighted least squares have the
same gradient at the current x. Its normal matrix J^T diag(w) J is an
IRLS approximation, not the full Hessian of this robust objective.

Definition of losses and weights: Linear uses rho=z, w=1; SoftL1 uses
rho=2(sqrt(1+z)-1)=2z/(sqrt(1+z)+1), w=1/sqrt(1+z);
Huber uses rho=z,w=1 for z<=1 and rho=2sqrt(z)-1,w=1/sqrt(z) above;
Cauchy uses rho=ln(1+z),w=1/(1+z); Arctan uses rho=atan(z),
w=1/(1+z^2). The derivatives on both Huber branches agree at 1.
SoftL1's rationalized form avoids cancellation; log1p and atan evaluate
in f64 then round to the caller type before cost accumulation.

The code checks LM inputs, robust workspace and finite positive s.
Linear delegates directly to unweighted LM. Otherwise it evaluates finite
initial residuals, computes cost and weights, then repeatedly runs a whole
weighted LM fit with frozen weights, using the damping definition above
with fresh initialization per inner fit. It recomputes residuals, robust
cost and weights after each fit. Stop only if that fit did not exhaust its
budget and both ||x-x_old||_inf<=xtol_rel(1+||x||_inf) and
|F-F_old|<=ftol_rel(1+|F|). Absolute tolerances do not enter this outer
stop. Outer iterations count fits, not inner steps; residual evaluations
consume the shared evaluation budget. Inner exhaustion ends with
IterationLimit after updating the returned cost. Other inner errors pass
through. There is no extra outer robust-cost decrease acceptance test.
Residual and s units agree; F has squared residual units.
