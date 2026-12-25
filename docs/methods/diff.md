# Method: diff

Taylor series of f about x: f(x + h) = f + h f' + h^2 f''/2 + h^3 f'''/6 + ...; each evaluation of f has a relative rounding error of at most eps (machine epsilon of the type).

## gradient_fd

Central difference g_j = (f(x + h e_j) - f(x - h e_j)) / ((x_j + h) - (x_j - h)). Subtracting the two Taylor series: the error is h^2 f'''/6 (truncation) plus about eps |f| / h (rounding). The sum is smallest when h^3 is about eps, so h = cbrt(eps) |x_j|, and cbrt(eps) when x_j = 0. The code divides by the difference of the rounded points, so the divisor is exact. Cost: 2 n evaluations, returned as a count. `x` is restored. A value that is not finite returns `NonFiniteValue`.

## jacobian_fd

Forward difference J_kj = (r_k(x + h e_j) - r_k(x)) / h. The truncation error is h r''/2 and the rounding error is about eps |r| / h; the sum is smallest at h = sqrt(eps) |x_j| (sqrt(eps) at 0). The code sets h = (x_j + h) - x_j after the add, so h is exact. Cost: n evaluations of the residual function; `r0` is the residual at `x`, given by the caller.

## hessian_fd

Diagonal: H_jj = (f(x + h_j e_j) - 2 f(x) + f(x - h_j e_j)) / h_j^2. Off diagonal: H_ij = (f(++) - f(+-) - f(-+) + f(--)) / (4 h_i h_j), the four points x +- h_i e_i +- h_j e_j. Taylor series: the truncation error is O(h^2) and the rounding error is O(eps / h^2), so h^4 is about eps: h0 = eps^(1/4), h_j = (x_j + h0 |x_j|) - x_j (h0 at 0). The matrix is symmetric: the code writes H_ij and H_ji together. Cost 1 + 2 n + 4 n (n - 1) / 2 evaluations.

## gradient_richardson

Central difference D(h) = f' + c h^2 + O(h^4) (odd terms cancel). D(h/2) = f' + c h^2 / 4. Eliminating c: (4 D(h/2) - D(h)) / 3 = D(h/2) + (D(h/2) - D(h)) / 3, which has error O(h^4). The code uses h0 = sqrt(cbrt(eps)) = eps^(1/6) and h = h0 |x_j| (h0 at 0): a choice of the code, not the optimum of the error bound. Cost 4 n evaluations. `x` is restored.

## derivative_richardson

The same steps for a function of one input; returns the derivative and the evaluation count (4).
