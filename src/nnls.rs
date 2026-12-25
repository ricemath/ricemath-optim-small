//! Linear least squares with non-negative or bounded unknowns (NNLS), and the covariance of the free unknowns.
//!
//! Dense matrix `a` (`m` rows, `n` columns, row-major), vector `b` (`m`). The caller gives the work
//! memory. Limit of this module: `1 <= n <= 64` ([`MAX_N`]) and `m >= 1`.
//!
//! ```text
//! pub fn nnls<T: Float>(a: &[T], m: usize, n: usize, b: &[T], x: &mut [T], work: &mut [T]) -> Result<NnlsOutcome<T>, Error<T>>
//! pub fn nnls_weighted<T: Float>(a: &[T], m: usize, n: usize, b: &[T], sigma: &[T], x: &mut [T], work: &mut [T]) -> Result<NnlsOutcome<T>, Error<T>>
//! pub fn bounded_least_squares<T: Float>(a: &[T], m: usize, n: usize, b: &[T], lower: &[T], upper: &[T], x: &mut [T], work: &mut [T]) -> Result<NnlsOutcome<T>, Error<T>>
//! pub fn nnls_covariance<T: Float>(a: &[T], m: usize, n: usize, x: &[T], residual_norm: T, cov: &mut [T], work: &mut [T]) -> Result<(), Error<T>>
//! pub fn nnls_with_sum_constraint<T: Float>(a: &[T], m: usize, n: usize, b: &[T], total: T, x: &mut [T], work: &mut [T]) -> Result<NnlsOutcome<T>, Error<T>>
//! ```
//!
//! Optimality conditions (Karush-Kuhn-Tucker; derived from the task text, not read): with
//! `w = A'(b - A x)`: `x_j >= 0`; `w_j <= 0` where `x_j = 0`; `w_j = 0` where `x_j > 0`.
//! For bounds, with `g = A'(A x - b)`: `g_j >= 0` at a lower bound, `g_j <= 0` at an upper bound,
//! `g_j = 0` between the bounds. The tests check these conditions, so they do not depend on the method.
//!
//! Method of [`nnls`]: the active-set method of Lawson and Hanson (1974, chapter 23). The book was
//! not read; the steps are written from memory of the task text. Each pass solves an unconstrained
//! least-squares problem on the free columns by Householder QR (written here from the textbook
//! definition of a reflection). A rank-deficient free set gives `InvalidInput`.
//! [`bounded_least_squares`] uses the same idea with three sets (Stark and Parker 1995 was not read).
//!
//! Work memory: see [`nnls_work_len`]. After [`nnls`], [`nnls_weighted`], [`bounded_least_squares`]
//! and [`nnls_with_sum_constraint`] the first `n` elements of `work` hold the dual vector `w`
//! (`A'(b - A x)`; for the sum constraint, of the augmented problem).

use crate::error::{Error, invalid};
use crate::float::Float;

/// Largest number of unknowns `n` that this module accepts.
pub const MAX_N: usize = 64;

/// Result of an NNLS run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NnlsOutcome<T> {
    /// Euclidean norm of `b - A x` (of the scaled problem for [`nnls_weighted`]).
    pub residual_norm: T,
    /// Number of outer passes (each adds one unknown to the free set).
    pub iterations: u32,
    /// Number of unknowns not held at a bound.
    pub free_count: usize,
}

fn g<T: Float>(s: &[T], i: usize) -> T {
    s.get(i).copied().unwrap_or(T::ZERO)
}

fn st<T: Float>(s: &mut [T], i: usize, v: T) {
    if let Some(e) = s.get_mut(i) {
        *e = v;
    }
}

/// Number of work elements that the functions of this module need for `m` rows and `n` columns.
///
/// Returns `m * n + 2 * m + 4 * n` (saturating).
///
/// # Usage
///
/// Size the `work` slice with it. The sum-constraint function needs the value for `m + 1` rows.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::nnls::nnls_work_len;
/// assert_eq!(nnls_work_len(3, 2), 6 + 6 + 8);
/// ```
///
/// # References
///
/// - How it works: `docs/methods/nnls.md#nnls_work_len`.
/// - Kind: definition; the method section states the derivation or definition.
/// - Status: complete.
///
/// # See also
///
/// [`nnls`] and [`bounded_least_squares`] take the work slice.
#[must_use]
pub const fn nnls_work_len(m: usize, n: usize) -> usize {
    m.saturating_mul(n)
        .saturating_add(m.saturating_mul(2))
        .saturating_add(n.saturating_mul(4))
}

/// Scaled access to the matrix: element `(i, j)` is `a[i n + j] * 1/sigma_i` when `sigma` is set.
struct Prob<'a, T> {
    a: &'a [T],
    b: &'a [T],
    sigma: Option<&'a [T]>,
    /// `Some((weight, total))`: row `m - 1` is the sum row `(weight ... weight | weight total)`.
    sum_row: Option<(T, T)>,
    m: usize,
    n: usize,
}

impl<T: Float> Prob<'_, T> {
    fn scale(&self, i: usize) -> T {
        match self.sigma {
            Some(s) => T::ONE / g(s, i),
            None => T::ONE,
        }
    }
    fn a(&self, i: usize, j: usize) -> T {
        if let Some((w, _)) = self.sum_row {
            if i + 1 == self.m {
                return w;
            }
        }
        g(self.a, i * self.n + j) * self.scale(i)
    }
    fn b(&self, i: usize) -> T {
        if let Some((w, t)) = self.sum_row {
            if i + 1 == self.m {
                return w * t;
            }
        }
        g(self.b, i) * self.scale(i)
    }
    /// `||A||_1`: largest column sum of absolute values.
    fn norm1(&self) -> T {
        let mut best = T::ZERO;
        for j in 0..self.n {
            let mut s = T::ZERO;
            for i in 0..self.m {
                s = s + self.a(i, j).abs();
            }
            best = best.max(s);
        }
        best
    }
    fn bmax(&self) -> T {
        (0..self.m).fold(T::ZERO, |acc, i| acc.max(self.b(i).abs()))
    }
}

fn check_common<T: Float>(
    a: &[T],
    m: usize,
    n: usize,
    b: &[T],
    x: &[T],
    work: &[T],
) -> Result<(), Error<T>> {
    if m < 1 {
        return Err(invalid("m", "m must be at least 1"));
    }
    if n < 1 {
        return Err(invalid("n", "n must be at least 1"));
    }
    if n > MAX_N {
        return Err(invalid("n", "n must be at most 64"));
    }
    if a.len() < m.saturating_mul(n) {
        return Err(invalid("a", "a must hold m * n elements"));
    }
    if b.len() < m {
        return Err(invalid("b", "b must hold m elements"));
    }
    if x.len() < n {
        return Err(invalid("x", "x must hold n elements"));
    }
    if work.len() < nnls_work_len(m, n) {
        return Err(invalid("work", "work is shorter than nnls_work_len(m, n)"));
    }
    if a.iter().take(m * n).any(|v| !v.is_finite()) {
        return Err(invalid("a", "a must be finite"));
    }
    if b.iter().take(m).any(|v| !v.is_finite()) {
        return Err(invalid("b", "b must be finite"));
    }
    Ok(())
}

/// Layout of `work`: `w` (n), `s` (n), `flag` (n), `x0` (n), `r` (m), `qb` (m), `qa` (m n).
struct Lay {
    w: usize,
    s: usize,
    flag: usize,
    r: usize,
    qb: usize,
    qa: usize,
}

fn layout(m: usize, n: usize) -> Lay {
    Lay {
        w: 0,
        s: n,
        flag: 2 * n,
        r: 4 * n,
        qb: 4 * n + m,
        qa: 4 * n + 2 * m,
    }
}

/// Residual `r = b - A x` into `work[l.r..]`; returns its norm.
fn residual<T: Float>(p: &Prob<'_, T>, x: &[T], work: &mut [T], l: &Lay) -> T {
    let mut ss = T::ZERO;
    for i in 0..p.m {
        let mut s = p.b(i);
        for j in 0..p.n {
            s = s - p.a(i, j) * g(x, j);
        }
        st(work, l.r + i, s);
        ss = ss + s * s;
    }
    ss.sqrt()
}

/// `w = A' r` into `work[l.w..]`.
fn dual<T: Float>(p: &Prob<'_, T>, work: &mut [T], l: &Lay) {
    for j in 0..p.n {
        let mut s = T::ZERO;
        for i in 0..p.m {
            s = s + p.a(i, j) * g(work, l.r + i);
        }
        st(work, l.w + j, s);
    }
}

/// Unconstrained least squares on the columns whose `flag` is `ONE`; the result goes to
/// `work[l.s..]` (zero where not free). `target` is `b` minus the part of fixed unknowns.
/// Returns `false` for a rank-deficient free set.
fn solve_free<T: Float>(p: &Prob<'_, T>, work: &mut [T], l: &Lay, fixed: &[T]) -> bool {
    let (m, n) = (p.m, p.n);
    let cols: usize = (0..n).filter(|&j| g(work, l.flag + j) > T::HALF).count();
    for i in 0..m {
        let mut t = p.b(i);
        for (j, &f) in fixed.iter().enumerate().take(n) {
            t = t - p.a(i, j) * f;
        }
        st(work, l.qb + i, t);
        let mut c = 0;
        for j in 0..n {
            if g(work, l.flag + j) > T::HALF {
                st(work, l.qa + i * cols + c, p.a(i, j));
                c += 1;
            }
        }
    }
    for j in 0..n {
        st(work, l.s + j, T::ZERO);
    }
    if cols == 0 {
        return true;
    }
    let eps = T::EPSILON;
    for k in 0..cols {
        let mut full = T::ZERO;
        let mut tail = T::ZERO;
        for i in 0..m {
            let v = g(work, l.qa + i * cols + k);
            full = full + v * v;
            if i >= k {
                tail = tail + v * v;
            }
        }
        let norm = tail.sqrt();
        if norm <= eps * T::from_len(m + n) * full.sqrt() || norm == T::ZERO {
            return false;
        }
        let x0 = g(work, l.qa + k * cols + k);
        let alpha = if x0 > T::ZERO { -norm } else { norm };
        let vk = x0 - alpha;
        st(work, l.qa + k * cols + k, vk);
        let utu = tail - x0 * x0 + vk * vk;
        for jj in (k + 1)..cols {
            let mut d = T::ZERO;
            for i in k..m {
                d = d + g(work, l.qa + i * cols + k) * g(work, l.qa + i * cols + jj);
            }
            let f = T::TWO * d / utu;
            for i in k..m {
                let v = g(work, l.qa + i * cols + jj) - f * g(work, l.qa + i * cols + k);
                st(work, l.qa + i * cols + jj, v);
            }
        }
        let mut d = T::ZERO;
        for i in k..m {
            d = d + g(work, l.qa + i * cols + k) * g(work, l.qb + i);
        }
        let f = T::TWO * d / utu;
        for i in k..m {
            let v = g(work, l.qb + i) - f * g(work, l.qa + i * cols + k);
            st(work, l.qb + i, v);
        }
        st(work, l.qa + k * cols + k, alpha);
    }
    // back substitution; the solution of free column c goes to qb[c]
    for k in (0..cols).rev() {
        let mut s = g(work, l.qb + k);
        for jj in (k + 1)..cols {
            s = s - g(work, l.qa + k * cols + jj) * g(work, l.qb + jj);
        }
        st(work, l.qb + k, s / g(work, l.qa + k * cols + k));
    }
    let mut c = 0;
    for j in 0..n {
        if g(work, l.flag + j) > T::HALF {
            let v = g(work, l.qb + c);
            st(work, l.s + j, v);
            c += 1;
        }
    }
    true
}

fn rank_error<T: Float>() -> Error<T> {
    invalid("a", "free columns are rank deficient")
}

fn no_convergence<T: Float>(iterations: u32) -> Error<T> {
    Error::IterationLimit {
        x: T::NAN,
        value: T::NAN,
        iterations,
        evaluations: 0,
    }
}

fn nnls_core<T: Float>(
    p: &Prob<'_, T>,
    x: &mut [T],
    work: &mut [T],
) -> Result<NnlsOutcome<T>, Error<T>> {
    let (m, n) = (p.m, p.n);
    let l = layout(m, n);
    let zeros = [T::ZERO; MAX_N];
    for j in 0..n {
        st(x, j, T::ZERO);
        st(work, l.flag + j, T::ZERO);
    }
    let tol = T::from_u32(10) * T::EPSILON * p.norm1() * p.bmax();
    let limit = u32::try_from(3 * n).unwrap_or(u32::MAX);
    let mut passes = 0_u32;
    loop {
        let rn = residual(p, x, work, &l);
        dual(p, work, &l);
        let mut best = n;
        let mut bw = tol;
        for j in 0..n {
            let wj = g(work, l.w + j);
            if g(work, l.flag + j) < T::HALF && wj > bw {
                bw = wj;
                best = j;
            }
        }
        if best == n {
            let free = (0..n).filter(|&j| g(work, l.flag + j) > T::HALF).count();
            return Ok(NnlsOutcome {
                residual_norm: rn,
                iterations: passes,
                free_count: free,
            });
        }
        if passes >= limit {
            return Err(no_convergence(passes));
        }
        passes += 1;
        st(work, l.flag + best, T::ONE);
        loop {
            if !solve_free(p, work, &l, &zeros) {
                return Err(rank_error());
            }
            let mut ok = true;
            let mut alpha = T::INFINITY;
            let mut arg = n;
            for j in 0..n {
                if g(work, l.flag + j) > T::HALF && g(work, l.s + j) <= T::ZERO {
                    ok = false;
                    let xj = g(x, j);
                    let a = xj / (xj - g(work, l.s + j));
                    if a < alpha {
                        alpha = a;
                        arg = j;
                    }
                }
            }
            if ok {
                for j in 0..n {
                    st(x, j, g(work, l.s + j));
                }
                break;
            }
            for j in 0..n {
                let v = g(x, j) + alpha * (g(work, l.s + j) - g(x, j));
                st(x, j, v);
            }
            st(x, arg, T::ZERO);
            for j in 0..n {
                if g(work, l.flag + j) > T::HALF && g(x, j) <= T::ZERO {
                    st(x, j, T::ZERO);
                    st(work, l.flag + j, T::ZERO);
                }
            }
        }
    }
}

/// Solves `min ||A x - b||_2` with `x_j >= 0` (active-set method of Lawson and Hanson).
///
/// `a` is `m` by `n`, row-major, in the units of `b` per unit of `x`. Limits: `m >= 1`,
/// `1 <= n <= 64`, finite values. `work` holds at least [`nnls_work_len`]`(m, n)` elements; on return
/// `work[..n]` is the dual vector `w = A'(b - A x)`. The stop test is `w_j <= tol` for every held
/// unknown with `tol = 10 eps ||A||_1 ||b||_inf`. The run stops with an error after `3 n` outer passes.
/// A free set with dependent columns gives `InvalidInput`. Documented accuracy: the optimality
/// conditions hold within `1e-9` of the scale `||A||_1 ||b||_inf` for `f64` problems of moderate
/// condition number.
///
/// # Usage
///
/// Use it for amounts that cannot be negative: shares of components, activities, mixing fractions.
/// For uncertainties of the free amounts see [`nnls_covariance`].
///
/// # Errors
///
/// `InvalidInput` for `m < 1`, `n < 1`, `n > 64`, short slices, a value that is not finite, or
/// dependent free columns; `IterationLimit` when `3 n` passes do not converge.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::nnls::{nnls, nnls_work_len};
/// let a = [1.0_f64, 0.0, 1.0, 1.0, 1.0, 2.0];
/// let b = [4.0, 2.0, 1.0];
/// let mut x = [0.0; 2];
/// let mut work = [0.0; 20];
/// assert_eq!(work.len(), nnls_work_len(3, 2));
/// let out = nnls(&a, 3, 2, &b, &mut x, &mut work)?;
/// assert!((x[0] - 7.0 / 3.0).abs() < 1e-12 && x[1] == 0.0);
/// assert!((out.residual_norm - (14.0_f64 / 3.0).sqrt()).abs() < 1e-12);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # How it fits
///
/// The base of the other functions of this module. The method is the [active set](https://en.wikipedia.org/wiki/Non-negative_least_squares) method.
///
/// # References
///
/// - How it works: `docs/methods/nnls.md#nnls`.
/// - Lawson, C. L. and Hanson, R. J. (1974), Solving Least Squares Problems; locator: missing; algorithm; taken from The text that asked for the function (it states the equations; it is not a publication), which was read.
/// - Status: open: cited text taken via the task text; the work itself was not read (locator missing).
///
/// # See also
///
/// [`nnls_weighted`], [`bounded_least_squares`], [`nnls_covariance`].
pub fn nnls<T: Float>(
    a: &[T],
    m: usize,
    n: usize,
    b: &[T],
    x: &mut [T],
    work: &mut [T],
) -> Result<NnlsOutcome<T>, Error<T>> {
    check_common(a, m, n, b, x, work)?;
    let p = Prob {
        a,
        b,
        sigma: None,
        sum_row: None,
        m,
        n,
    };
    nnls_core(&p, x, work)
}

/// Solves the non-negative problem after scaling row `i` of `A` and `b` by `1/sigma_i`.
///
/// `sigma` holds `m` standard deviations in the units of `b`; each must be finite and positive.
/// The residual norm is the norm of the scaled residual (the square root of chi-square). The dual
/// vector in `work[..n]` is that of the scaled problem.
///
/// # Usage
///
/// Use it when each measurement has its own standard deviation.
///
/// # Errors
///
/// As [`nnls`], and `InvalidInput` (`sigma`) for a short `sigma` or a value not finite or `<= 0`.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::nnls::nnls_weighted;
/// let a = [1.0_f64, 0.0, 0.0, 1.0];
/// let mut x = [0.0; 2];
/// let mut work = [0.0; 16];
/// nnls_weighted(&a, 2, 2, &[2.0, -1.0], &[1.0, 2.0], &mut x, &mut work)?;
/// assert_eq!(x, [2.0, 0.0]);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # How it fits
///
/// Same method as [`nnls`] on the scaled rows.
///
/// # References
///
/// - How it works: `docs/methods/nnls.md#nnls_weighted`.
/// - Lawson, C. L. and Hanson, R. J. (1974), Solving Least Squares Problems; locator: missing; algorithm; taken from The text that asked for the function (it states the equations; it is not a publication), which was read.
/// - Status: open: cited text taken via the task text; the work itself was not read (locator missing).
///
/// # See also
///
/// [`nnls`].
pub fn nnls_weighted<T: Float>(
    a: &[T],
    m: usize,
    n: usize,
    b: &[T],
    sigma: &[T],
    x: &mut [T],
    work: &mut [T],
) -> Result<NnlsOutcome<T>, Error<T>> {
    check_common(a, m, n, b, x, work)?;
    if sigma.len() < m {
        return Err(invalid("sigma", "sigma must hold m elements"));
    }
    if sigma
        .iter()
        .take(m)
        .any(|s| !s.is_finite() || *s <= T::ZERO)
    {
        return Err(invalid("sigma", "sigma must be finite and positive"));
    }
    let p = Prob {
        a,
        b,
        sigma: Some(sigma),
        sum_row: None,
        m,
        n,
    };
    nnls_core(&p, x, work)
}

/// Solves `min ||A x - b||_2` with `lower_j <= x_j <= upper_j` (three-set active-set method).
///
/// Infinite bounds are allowed (`-inf` lower, `+inf` upper); `lower_j <= upper_j` is required. The
/// start is the projection of zero on the bounds. Each pass solves the least-squares problem on the
/// free unknowns with the held ones fixed, moves along the step until a bound is met, and frees the
/// held unknown with the largest wrong-signed gradient `g = A'(A x - b)`. The conditions at the
/// solution: `g_j >= 0` at a lower bound, `g_j <= 0` at an upper bound, `g_j = 0` between. On
/// return `work[..n]` holds `w = -g`. Stops with `IterationLimit` after `3 n + 10` passes.
///
/// # Usage
///
/// Use it for unknowns with a known range, such as fractions in `[0, 1]`.
///
/// # Errors
///
/// As [`nnls`]; `InvalidInput` (`lower`) when `lower_j > upper_j` or a bound is NaN.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::nnls::bounded_least_squares;
/// let a = [1.0_f64, 0.0, 0.0, 1.0];
/// let mut x = [0.0; 2];
/// let mut work = [0.0; 16];
/// bounded_least_squares(&a, 2, 2, &[3.0, -1.0], &[0.0, 0.0], &[2.0, 5.0], &mut x, &mut work)?;
/// assert_eq!(x, [2.0, 0.0]);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # How it fits
///
/// Generalises [`nnls`] (`lower = 0`, `upper = +inf`).
///
/// # References
///
/// - How it works: `docs/methods/nnls.md#bounded_least_squares`.
/// - Lawson, C. L. and Hanson, R. J. (1974), Solving Least Squares Problems; locator: missing; algorithm; taken from The text that asked for the function (it states the equations; it is not a publication), which was read.
/// - Stark, P. B. and Parker, R. L. (1995), Bounded-variable least squares; locator: missing; algorithm; taken from The text that asked for the function (it states the equations; it is not a publication), which was read.
/// - Status: open: cited text taken via the task text; the work itself was not read (locator missing).
///
/// # See also
///
/// [`nnls`].
pub fn bounded_least_squares<T: Float>(
    a: &[T],
    m: usize,
    n: usize,
    b: &[T],
    lower: &[T],
    upper: &[T],
    x: &mut [T],
    work: &mut [T],
) -> Result<NnlsOutcome<T>, Error<T>> {
    check_common(a, m, n, b, x, work)?;
    if lower.len() < n || upper.len() < n {
        return Err(invalid("lower", "lower and upper must hold n elements"));
    }
    for j in 0..n {
        let (lo, hi) = (g(lower, j), g(upper, j));
        if lo.is_nan() || hi.is_nan() || lo > hi {
            return Err(invalid("lower", "need lower <= upper, no NaN"));
        }
    }
    let p = Prob {
        a,
        b,
        sigma: None,
        sum_row: None,
        m,
        n,
    };
    bounded_core(&p, lower, upper, x, work)
}

/// Largest step `alpha <= 1` from `x` toward `s` that keeps the free unknowns in their bounds;
/// returns `alpha`, the blocking index (`n` when none) and whether it meets its upper bound.
fn block_step<T: Float>(
    lower: &[T],
    upper: &[T],
    x: &[T],
    work: &[T],
    l: &Lay,
    n: usize,
) -> (T, usize, bool) {
    let mut alpha = T::ONE;
    let mut arg = n;
    let mut at_upper = false;
    for j in (0..n).filter(|&j| g(work, l.flag + j) > T::HALF) {
        let (xj, sj) = (g(x, j), g(work, l.s + j));
        let (lo, hi) = (g(lower, j), g(upper, j));
        let (ratio, up) = if sj < lo {
            ((xj - lo) / (xj - sj), false)
        } else if sj > hi {
            ((hi - xj) / (sj - xj), true)
        } else {
            continue;
        };
        if ratio < alpha {
            alpha = ratio;
            arg = j;
            at_upper = up;
        }
    }
    (alpha, arg, at_upper)
}

/// Index of the held unknown with the largest gradient that points into its range (`n` when none).
fn release_candidate<T: Float>(
    lower: &[T],
    upper: &[T],
    x: &[T],
    work: &[T],
    l: &Lay,
    n: usize,
    tol: T,
) -> usize {
    let mut best = n;
    let mut bw = tol;
    for j in (0..n).filter(|&j| g(work, l.flag + j) < T::HALF) {
        let wj = g(work, l.w + j);
        let xj = g(x, j);
        let can = (wj > T::ZERO && xj < g(upper, j)) || (wj < T::ZERO && xj > g(lower, j));
        if can && wj.abs() > bw {
            bw = wj.abs();
            best = j;
        }
    }
    best
}

fn bounded_core<T: Float>(
    p: &Prob<'_, T>,
    lower: &[T],
    upper: &[T],
    x: &mut [T],
    work: &mut [T],
) -> Result<NnlsOutcome<T>, Error<T>> {
    let (m, n) = (p.m, p.n);
    let l = layout(m, n);
    let mut xmax = T::ZERO;
    for j in 0..n {
        let (lo, hi) = (g(lower, j), g(upper, j));
        let v = T::ZERO.max(lo).min(hi);
        st(x, j, v);
        st(work, l.flag + j, T::ZERO);
        for bd in [lo, hi] {
            if bd.is_finite() {
                xmax = xmax.max(bd.abs());
            }
        }
    }
    let n1 = p.norm1();
    let tol = T::from_u32(10) * T::EPSILON * n1 * (p.bmax() + n1 * xmax);
    let limit = u32::try_from(3 * n + 10).unwrap_or(u32::MAX);
    let mut passes = 0_u32;
    let mut held = [T::ZERO; MAX_N];
    loop {
        let rn = residual(p, x, work, &l);
        dual(p, work, &l);
        let best = release_candidate(lower, upper, x, work, &l, n, tol);
        if best == n {
            let free = (0..n).filter(|&j| g(work, l.flag + j) > T::HALF).count();
            return Ok(NnlsOutcome {
                residual_norm: rn,
                iterations: passes,
                free_count: free,
            });
        }
        if passes >= limit {
            return Err(no_convergence(passes));
        }
        passes += 1;
        st(work, l.flag + best, T::ONE);
        loop {
            for j in 0..n {
                let v = if g(work, l.flag + j) > T::HALF {
                    T::ZERO
                } else {
                    g(x, j)
                };
                st(&mut held, j, v);
            }
            if !solve_free(p, work, &l, &held) {
                return Err(rank_error());
            }
            let (alpha, arg, at_upper) = block_step(lower, upper, x, work, &l, n);
            if arg == n {
                for j in 0..n {
                    if g(work, l.flag + j) > T::HALF {
                        st(x, j, g(work, l.s + j));
                    }
                }
                break;
            }
            for j in 0..n {
                if g(work, l.flag + j) > T::HALF {
                    let v = g(x, j) + alpha * (g(work, l.s + j) - g(x, j));
                    st(x, j, v);
                }
            }
            st(
                x,
                arg,
                if at_upper {
                    g(upper, arg)
                } else {
                    g(lower, arg)
                },
            );
            st(work, l.flag + arg, T::ZERO);
        }
    }
}

/// Covariance of the free unknowns of a non-negative fit: `s^2 (A_P' A_P)^-1`, `s^2 = residual^2 / (m - |P|)`.
///
/// `P` is the set with `x_j > 0`. `cov` is `n` by `n`, row-major; rows and columns of the unknowns
/// at zero are 0. `cov` has the squared units of `x` when `a` and `b` carry the units of the data.
/// `work` holds at least `2 n n` elements. Needs `m > |P|`. For a weighted fit use the scaled
/// `a` and the scaled residual norm.
///
/// This is the covariance for a fixed free set. An unknown held at the bound has no symmetric
/// uncertainty, and near a bound the true distribution is cut off. For that case use a Monte Carlo
/// run: repeat the fit on data with simulated noise and take the spread of the results.
///
/// # Usage
///
/// Call it with the `x` and `residual_norm` that [`nnls`] returned.
///
/// # Errors
///
/// `InvalidInput` for `m < 1`, `n` outside `1..=64`, short slices, values not finite, a negative
/// `residual_norm`, or `m <= |P|`; `NotPositiveDefinite` when `A_P' A_P` is singular.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::nnls::nnls_covariance;
/// let a = [1.0_f64, 0.0, 0.0, 1.0, 1.0, 1.0];
/// let x = [1.0, 0.0];
/// let mut cov = [0.0; 4];
/// let mut work = [0.0; 8];
/// nnls_covariance(&a, 3, 2, &x, 2.0, &mut cov, &mut work)?;
/// assert!((cov[0] - 1.0).abs() < 1e-12 && cov[3].abs() < 1e-300);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # How it fits
///
/// Like [`covariance`](fn@crate::covariance) for the free columns only.
///
/// # References
///
/// - How it works: `docs/methods/nnls.md#nnls_covariance`.
/// - Kind: algorithm; the method section states the derivation or definition.
/// - Status: open: derivation not yet written.
///
/// # See also
///
/// [`nnls`].
pub fn nnls_covariance<T: Float>(
    a: &[T],
    m: usize,
    n: usize,
    x: &[T],
    residual_norm: T,
    cov: &mut [T],
    work: &mut [T],
) -> Result<(), Error<T>> {
    if m < 1 {
        return Err(invalid("m", "m must be at least 1"));
    }
    if !(1..=MAX_N).contains(&n) {
        return Err(invalid("n", "n must be in 1..=64"));
    }
    if a.len() < m.saturating_mul(n) {
        return Err(invalid("a", "a must hold m * n elements"));
    }
    if x.len() < n {
        return Err(invalid("x", "x must hold n elements"));
    }
    if cov.len() < n * n {
        return Err(invalid("cov", "cov must hold n * n elements"));
    }
    if work.len() < 2 * n * n {
        return Err(invalid("work", "work must hold 2 n n elements"));
    }
    if a.iter().take(m * n).any(|v| !v.is_finite()) || x.iter().take(n).any(|v| !v.is_finite()) {
        return Err(invalid("a", "a and x must be finite"));
    }
    if !residual_norm.is_finite() || residual_norm < T::ZERO {
        return Err(invalid("residual_norm", "must be finite and not negative"));
    }
    let mut idx = [0_usize; MAX_N];
    let mut p = 0;
    for j in 0..n {
        if g(x, j) > T::ZERO {
            if let Some(e) = idx.get_mut(p) {
                *e = j;
            }
            p += 1;
        }
    }
    cov.iter_mut().take(n * n).for_each(|v| *v = T::ZERO);
    if p == 0 {
        return Ok(());
    }
    if m <= p {
        return Err(invalid(
            "m",
            "m must be larger than the number of free unknowns",
        ));
    }
    for r in 0..p {
        for c in 0..=r {
            let (jr, jc) = (
                idx.get(r).copied().unwrap_or(0),
                idx.get(c).copied().unwrap_or(0),
            );
            let mut s = T::ZERO;
            for i in 0..m {
                s = s + g(a, i * n + jr) * g(a, i * n + jc);
            }
            st(work, r * p + c, s);
        }
    }
    let (fac, inv) = work.split_at_mut(p * p);
    crate::linalg::cholesky_factor(fac, p)?;
    crate::linalg::cholesky_inverse(fac, p, inv)?;
    let s2 = residual_norm * residual_norm / T::from_len(m - p);
    for r in 0..p {
        for c in 0..p {
            let (jr, jc) = (
                idx.get(r).copied().unwrap_or(0),
                idx.get(c).copied().unwrap_or(0),
            );
            st(cov, jr * n + jc, s2 * g(inv, r * p + c));
        }
    }
    Ok(())
}

/// Non-negative least squares for shares that sum to `total`.
///
/// Adds the row `(w ... w | w total)` to the problem, with `w = 1e6 ||A||_1`. The sum holds to about
/// `1e-6` relative, not exactly. `work` needs [`nnls_work_len`]`(m + 1, n)` elements. The residual
/// norm and the dual vector are those of the augmented problem.
///
/// # Usage
///
/// Use it for mixing fractions that must add to 1 (`total = 1`) or to a known total amount.
///
/// # Errors
///
/// As [`nnls`], and `InvalidInput` (`total`) when `total` is not finite or is negative.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::nnls::nnls_with_sum_constraint;
/// let a = [1.0_f64, 0.0, 0.0, 1.0];
/// let mut x = [0.0; 2];
/// let mut work = [0.0; 24];
/// nnls_with_sum_constraint(&a, 2, 2, &[0.6, 0.6], 1.0, &mut x, &mut work)?;
/// assert!((x[0] + x[1] - 1.0).abs() < 1e-5);
/// # Ok::<(), ricemath_optim_small::Error<f64>>(())
/// ```
///
/// # How it fits
///
/// A penalty row on top of [`nnls`].
///
/// # References
///
/// - How it works: `docs/methods/nnls.md#nnls_with_sum_constraint`.
/// - Lawson, C. L. and Hanson, R. J. (1974), Solving Least Squares Problems; locator: missing; algorithm; taken from The text that asked for the function (it states the equations; it is not a publication), which was read.
/// - Status: open: cited text taken via the task text; the work itself was not read (locator missing).
///
/// # See also
///
/// [`nnls`].
pub fn nnls_with_sum_constraint<T: Float>(
    a: &[T],
    m: usize,
    n: usize,
    b: &[T],
    total: T,
    x: &mut [T],
    work: &mut [T],
) -> Result<NnlsOutcome<T>, Error<T>> {
    check_common(a, m, n, b, x, work.get(..).unwrap_or(&[]))?;
    if work.len() < nnls_work_len(m + 1, n) {
        return Err(invalid(
            "work",
            "work is shorter than nnls_work_len(m + 1, n)",
        ));
    }
    if !total.is_finite() || total < T::ZERO {
        return Err(invalid("total", "total must be finite and not negative"));
    }
    let plain = Prob {
        a,
        b,
        sigma: None,
        sum_row: None,
        m,
        n,
    };
    let n1 = plain.norm1();
    let scale = if n1 > T::ZERO { n1 } else { T::ONE };
    let w = T::from_f64(1.0e6) * scale;
    let p = Prob {
        a,
        b,
        sigma: None,
        sum_row: Some((w, total)),
        m: m + 1,
        n,
    };
    nnls_core(&p, x, work)
}
