# Method: nnls

A is m by n (row-major), n at most 64. Minimizes ||A x - b||_2 subject to the bounds of the function.

## nnls_work_len

m n + 2 m + 4 n numbers of work memory. Definition. The sum-constraint form needs m + 1 rows; the covariance needs 2 n n.

## nnls

Active-set method. The passive set P starts empty and x = 0. Repeat: w = A^T (b - A x); stop when w_j <= 0 for all j outside P (the KKT conditions: x_j >= 0, w_j <= 0 where x_j = 0, w_j = 0 where x_j > 0); else move the index with the largest w_j into P and solve the least-squares problem on the columns of P by Householder QR; while a solved x_j is not positive, step back along the line to the first zero and drop that index. Source: Lawson and Hanson (1974), taken from the task text; not read. Gap list.

## nnls_weighted

Divide row k of A and b_k by sigma_k (above 0), then `nnls`.

## bounded_least_squares

The same active-set idea with lower and upper bounds (substitution x = lower + z, then z at its bounds). Source: Stark and Parker (1995), taken from the task text; not read.

## nnls_covariance

Covariance of the free parameters of an `nnls` solution from the residual norm; not yet derived here. Gap list.

## nnls_with_sum_constraint

Adds the row total to the problem as an extra row of A and b with a heavy weight, then `nnls`.
