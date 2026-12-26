# Method: nnls

A is m by n (row-major), n at most 64. Minimizes ||A x - b||_2 subject to the bounds of the function.

## nnls_work_len

m n + 2 m + 4 n numbers of work memory. Definition. The sum-constraint form needs m + 1 rows; the covariance needs 2 n n.

## nnls

Derivation: write F(x)=||Ax-b||^2/2 and w=A^T(b-Ax)=-grad F.
At x_j>0 both signs of a small coordinate step are feasible, so w_j=0
at a minimum. At x_j=0 only positive steps are feasible and their
derivative -w_j must be nonnegative, so w_j<=0. Conversely, for any
feasible z, the exact quadratic identity is
F(z)-F(x)=-w^T(z-x)+||A(z-x)||^2/2.
The first term is zero on positive coordinates and nonnegative on zero
coordinates. The second term is nonnegative. Thus these conditions are
sufficient for a global minimum, including when it is not unique.

The code starts x=0 with empty free set P; computes residual and w; releases
the first largest w_j exceeding tol=10 eps ||A||_1 ||b||_inf outside P.
On P, Householder QR solves min ||A_P s_P-b||, setting other s to zero.
A reflection Q=I-2vv^T/(v^T v) satisfies Q^T Q=I, so applying it to both
the columns and b preserves the squared residual. Triangular back
substitution gives a stationary point on that set when full rank.
If every free s_j>0 accept s. Otherwise choose the first smallest
alpha=x_j/(x_j-s_j) over free s_j<=0, move x+=alpha(s-x), set that
blocking coordinate to zero, and remove all nonpositive free coordinates.
Repeat the free solve before recomputing w. On a nondegenerate exact step,
releasing a positive dual gives a feasible descent direction and minimizing
on the enlarged set decreases F. Finite sets alone do not prove
termination: strict progress and no revisits would also have to be proved
in degenerate arithmetic. No unconditional finite-convergence claim is
made here. The implementation instead caps outer releases at 3n and
returns IterationLimit, or InvalidInput for a rank-deficient free solve.
It stops successfully when no held w_j exceeds tol; that is an approximate
KKT test, not an exact certificate for arbitrary conditioning.

Range: m>=1, 1<=n<=64, finite used A,b entries, sufficient x and workspace.
The incoming x is overwritten. ||A||_1 is the maximum absolute column sum.
The first n work entries return the dual; residual_norm is ||b-Ax||.
A has data units per coordinate, w data squared per coordinate; consistent
numerical scaling is needed for the scalar tolerance. The historical
Lawson-Hanson reference is unread, with no claimed chapter locator.

## nnls_weighted

Derivation: independent standard deviations sigma_k>0 define the
objective sum ((A_k x-b_k)/sigma_k)^2/2. Set D=diag(1/sigma_k).
Then its gradient is A^T D^2(Ax-b), and its optimality conditions are
exactly those derived for nnls applied to DA,Db. Prob::a and Prob::b
perform these divisions on access. No covariance rescaling is implicit:
the returned residual_norm and work dual refer to the scaled problem.
Check m finite positive sigma entries in addition to nnls inputs; all
other algorithm steps, rank checks and release limits are those of nnls.
The scaled residuals are dimensionless if sigma has data units.

## bounded_least_squares

Derivation: let g=A^T(Ax-b)=-w. At a lower bound feasible motion is
positive, requiring g_j>=0; at an upper bound feasible motion is negative,
requiring g_j<=0; in the interior g_j=0. A fixed coordinate admits no
motion and imposes no sign condition. For any feasible z, the same
quadratic identity as nnls gives F(z)-F(x)=g^T(z-x)+||A(z-x)||^2/2>=0
under these signs. Thus the conditions suffice by convexity. Equivalently,
substituting x=lower+z translates finite lower bounds; the code instead
solves directly with held coordinates subtracted from b, which also
supports infinite bounds without that substitution.

Definition of active sets: start x=clip(0,lower,upper), all coordinates
held. Release the first largest |w_j|>tol that points into the interval:
w_j>0 with x_j<upper_j, or w_j<0 with x_j>lower_j. Solve free columns by
QR with the held contribution subtracted. Move toward that solution until
the first bound is hit: alpha=(x_j-lower_j)/(x_j-s_j) for a lower hit,
or (upper_j-x_j)/(s_j-x_j) for an upper hit; take the first smallest ratio
below 1. Set that coordinate exactly to its bound and hold it, then solve
again. Accept the free solution when no bound blocks it. Stop when there
is no release candidate. tol=10 eps ||A||_1 (||b||_inf+||A||_1 xmax),
where xmax is the largest absolute finite bound, or zero if none.
Release limit is 3n+10; rank errors and dimensions follow nnls. Bounds
must have n entries, contain no NaN and satisfy lower<=upper; +/-infinity
are allowed on their respective sides. Fixed coordinates are never
released. This derivation proves optimality conditions, not unconditional
finite termination of the numerical active-set iteration.

## nnls_covariance

Derivation: condition on a fixed free set P={j:x_j>0}, p=|P|. In the
linear model b=A_P x_P+e, assume E(e)=0, cov(e)=sigma^2 I and full column
rank. The normal equations give delta x_P=B e with
B=(A_P^T A_P)^-1 A_P^T. Therefore cov(delta x_P)=sigma^2 B B^T
=sigma^2(A_P^T A_P)^-1. The residual projector I-A_P B is symmetric
and idempotent with trace m-p, so E(||residual||^2)=(m-p)sigma^2.
Estimate sigma^2 by residual_norm^2/(m-p). The code builds the free
Gram matrix, factors it by Cholesky, inverts it and scatters the scaled
inverse into an otherwise zero n by n covariance array.

Needs finite A,x, finite nonnegative residual_norm, m>=1, 1<=n<=64,
full-sized cov and 2n*n workspace. No positive x entries returns all zeros
without a factorization; otherwise m>p is required. A singular free Gram
matrix gives NotPositiveDefinite. x is used only to select P; the routine
does not verify that it is an NNLS solution. For weighted data pass scaled
A and scaled residual_norm. Entries have products of coordinate units.
This is a conditional linear covariance, not a distributional description
at a boundary or after uncertainty in selecting P.

## nnls_with_sum_constraint

Derivation: append a row of W in every column and right side W total.
The augmented half squared residual is
F_W(x)=||Ax-b||^2/2+W^2(1^T x-total)^2/2, x>=0.
On a fixed free set, its normal equations read
A_P^T(Ax-b)+W^2 delta 1_P=0, delta=1^T x-total.
If at least one free coordinate exists and that data-gradient component
remains bounded as W increases, then delta=-g_j/W^2=O(W^-2).
This is a conditional asymptotic statement in exact arithmetic, not a
floating-point accuracy promise or an exact equality constraint.

Definition of weight: W=1e6 ||A||_1 when that norm is positive, otherwise
W=1e6. Prob adds the row on access, and nnls runs on m+1 rows with its
own augmented norm, tolerance, rank checks and 3n release limit.
The caller supplies nnls_work_len(m+1,n) workspace and finite total>=0,
in addition to the ordinary nnls input checks. Residual_norm and the dual
refer to the augmented problem, not the original data. The fallback for
zero A avoids a zero penalty. Large W worsens conditioning and affects
the numerical dual tolerance, so the asymptotic O(W^-2) bound is not a
universal observed error bound. W has data units per coordinate if the
appended residual is to have the same units as the other rows.
