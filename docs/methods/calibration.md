# Method: calibration

Curves (x is the signal source value, p the parameters in the order given):
4PL: f = d + (a - d) / (1 + exp(b (ln x - ln c))), p = [a, b, ln c, d].
5PL: f = d + (a - d) / (1 + exp(b (ln x - ln c)))^g, p = [a, b, ln c, d, g], g above 0.
Michaelis-Menten: f = vmax x / (km + x), p = [vmax, ln km].
Rules: x above 0 (Michaelis-Menten: 0 or more); for the logistic curves b is not 0. The code evaluates (1 + e^u)^-g as exp(-g softplus(u)) with u = b (ln x - ln c), so that large u does not overflow.

## Curve param_count

4 for the 4PL, 5 for the 5PL, 2 for Michaelis-Menten (the length of p). Definition.

## curve_value

f(x) of the curve above, by definition. Checks p (length, finite, b not 0, g above 0) and x.

## curve_gradient

Differentiate f with respect to p. Let u = b (ln x - ln c), s = (1 + e^u)^-g, sigma = e^u / (1 + e^u) (the derivative of the softplus), span = a - d. Then df/da = s, df/dd = 1 - s, df/db = -span g s sigma (ln x - ln c), df/d(ln c) = span g s sigma b, df/dg = -span s ln(1 + e^u). For g = 1 this is the 4PL. Michaelis-Menten: df/dvmax = x / (km + x), df/d(ln km) = -vmax x km / (km + x)^2 with km = exp(p[1]). The code returns f(x) and writes the gradient to `grad`.

## curve_start

Start values for a fit from the points (x, y). The steps use line fits of sums (n, sx, sy, sxx, sxy). Not yet traced to a source; gap list.

## curve_work_len

max(lm_work_len(m, n), m n + n n + n) with n = param_count: the larger of the fit work memory and the covariance work memory. Definition.

## curve_fit

Derivation: for the selected curve f(x_k;p), the code defines
r_k=f(x_k;p)-y_k and J_kj=partial f(x_k;p)/partial p_j.
Then F=sum w_k(f(x_k;p)-y_k)^2/2, with gradient
J^T diag(w) r. Multiplication by sqrt(w) and minimization of the damped
linear model give (J^T diag(w) J+mu I)d=-J^T diag(w) r,
as derived in [weighted LM](lm.md#levenberg_marquardt_weighted).
The opposite convention y-f would negate both r and J and produce the
same equations; negating only one would be incorrect. No result changes
are needed to reconcile the earlier method description with the code.

The routine validates data, weights and parameter count, builds these two
callbacks, and delegates damping, stops, workspace and errors to weighted
LM. Invalid model evaluations become NaN in the callbacks. Parameters
remain in the curve's stored coordinates, including logarithmic positive
parameters; data and residuals have response units. The related covariance
routine linearizes at the solution: with fixed weights and a full-rank
weighted J, delta p=(J_w^T J_w)^-1 J_w^T delta y_w. Assuming covariance
s_y^2 I for delta y_w gives cov(p)=s_y^2(J_w^T J_w)^-1;
it estimates s_y^2=2F/(m-n), requiring m>n. This is a local covariance
model, not a guarantee of a Gaussian parameter distribution.

## curve_covariance

The Jacobian rows are sqrt(w_k) times the gradient of f at x_k; then the steps of `covariance` apply (cov = s^2 (J^T J)^-1, s^2 = 2 cost / (m - n)); more than n points are needed.

## curve_value_u

First-order propagation: from f(p + d) = f + g^T d with g = df/dp and cov(d) = C: var f = g^T C g. The code returns f and sqrt(max(g^T C g, 0)). `cov` is n by n and finite.

## curve_inverse

Solve f(x) = y for x. Let t = (y - low) / (high - low) with low = d, high = a (Michaelis-Menten: 0 and vmax); t must lie strictly between 0 and 1. 4PL: t = 1 / (1 + e^u) gives u = ln((1 - t) / t), ln x = ln c + u / b. 5PL: t = (1 + e^u)^-g gives e^u = t^(-1/g) - 1, so ln x = ln c + ln(expm1(-ln t / g)) / b. Michaelis-Menten: t = x / (km + x) gives x = km t / (1 - t), ln x = ln km + ln(t / (1 - t)). The code returns exp(ln x).

## curve_inverse_u

x = f^-1(y) depends on p and y. From f(x(p, y), p) = y: dx/dp = -(df/dp) / (df/dx) at x, dx/dy = 1 / (df/dx). So var x = (dx/dp)^T C (dx/dp) + (sigma_y / (df/dx))^2. The code uses these with df/dx from the same evaluation; a zero or non-finite df/dx returns `InvalidInput` (flat curve).

## curve_half_response

The x where t = 1/2 (halfway between the plateaus): curve_inverse with t = 1/2. 4PL: x = c; 5PL: ln x = ln c + ln(2^(1/g) - 1) / b; Michaelis-Menten: x = km. The plateaus must differ.

## curve_half_response_u

x = exp(ln x_half). Then sigma_x = x sigma_(ln x). With h = d(ln x)/dp: Michaelis-Menten h = [0, 1]; 4PL h = [0, 0, 1, 0]; 5PL with r = 2^(1/g): h_b = -ln(r - 1) / b^2, h_(ln c) = 1, h_g = -r ln 2 / (g^2 (r - 1) b). sigma_(ln x) = sqrt(h^T C h), by first-order propagation as in `curve_value_u`.
