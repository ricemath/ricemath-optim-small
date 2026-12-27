# Method: linalg

Matrices are row-major `n` by `n`. `L` is lower triangular with a positive diagonal; A = L L^T.

## cholesky_factor

Starting equation: A = L L^T. Equating entry (i, j) for i >= j gives a_ij = sum over k < j of l_ik l_jk + l_ij l_jj for i > j, and a_jj = sum over k < j of l_jk^2 + l_jj^2. Solving for the new entry:
l_jj = sqrt(a_jj - sum l_jk^2), l_ij = (a_ij - sum l_ik l_jk) / l_jj.
The code does this column by column, in place in the lower triangle. A pivot value that is not greater than 0 (or is NaN) returns `NotPositiveDefinite` with the column. The upper triangle is not read. `n` must be at least 1 and the slice at least n n long.

## cholesky_solve

Solves A x = b with A = L L^T. Put y = L^T x, so L y = b: forward substitution y_i = (b_i - sum over k < i of l_ik y_k) / l_ii. Then L^T x = y: back substitution x_i = (y_i - sum over k > i of l_ki x_k) / l_ii. `b` is overwritten by x.

## cholesky_logdet

det A = det L det L^T = (product of l_ii)^2, so ln det A = 2 sum ln l_ii. The code sums ln l_ii (through `libm`) and doubles it. The diagonal must be positive.

## cholesky_inverse

Column j of A^-1 is x with A x = e_j. The code writes e_j into row j of `out`, calls the `cholesky_solve` steps on it, then swaps the entries across the diagonal so that row j and column j agree as the matrix A^-1.

## cholesky_rank1_update

Derivation: start with A_new=LL^T+vv^T=[L v][L v]^T. At column k
write a=L_kk>0, b=v_k, r=hypot(a,b). Right-multiply column k and the
extra column by the orthogonal block [[C,-S],[S,C]], C=a/r, S=b/r.
The pivot row [a,b] becomes [r,0]; for i>k the pair becomes
l_new=C l_old+S v_old, v_new=-S l_old+C v_old. Orthogonality leaves
the Gram matrix unchanged. Earlier columns have already eliminated the
corresponding extra-column entries, so induction leaves a lower triangular
factor with positive diagonal whose Gram matrix is A_new.

The code names different coefficients: c=r/a=1/C and s=b/a=S/C.
It computes l_new=(l_old+s v_old)/c=C l_old+S v_old, then
v_new=c v_old-s l_new. Substituting the new l gives
v_new=(c-s S)v_old-s C l_old=C v_old-S l_old,
because c-s S=(r^2-b^2)/(ar)=a/r=C and s C=S.
Thus the implemented recurrence is the same rotation, even though its c,s
are not cosine and sine. Zero b skips that column; v_k is not explicitly
zeroed in the workspace because it is never used again. hypot evaluates
in f64 and is rounded to T; the subsequent recurrence uses T.

Range and errors: n>=1, at least n*n factor elements, positive diagonal,
at least n finite update elements. check_factor checks positive pivots,
not every off-diagonal element for finiteness. The upper triangle is
unchanged and not part of the factor. v is destroyed as scratch; it need
not contain the fully rotated zero vector. No downdate is performed.
L and v have square-root matrix units; r,c,s preserve those dimensions.
Overflow and rounding are outside the exact-arithmetic proof.
