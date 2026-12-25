//! Quasi-Newton minimization with a caller gradient: BFGS and L-BFGS.
//!
//! The specification is in `spec/bfgs.yaml` and the tests are in `tests/bfgs.rs`.
//!
//! Method signatures:
//!
//! ```text
//! pub fn bfgs<T: Float, F: FnMut(&[T], &mut [T]) -> T>(f: F, x: &mut [T], options: &Options<T>, work: &mut [T]) -> Result<Minimum<T>, Error<T>>
//! pub fn bfgs_fd<T: Float, F: FnMut(&[T]) -> T>(f: F, x: &mut [T], options: &Options<T>, work: &mut [T]) -> Result<Minimum<T>, Error<T>>
//! pub fn lbfgs<T: Float, F: FnMut(&[T], &mut [T]) -> T>(f: F, x: &mut [T], history: usize, options: &Options<T>, work: &mut [T]) -> Result<Minimum<T>, Error<T>>
//! pub const fn bfgs_work_len(n: usize) -> usize
//! pub const fn bfgs_fd_work_len(n: usize) -> usize
//! pub const fn lbfgs_work_len(n: usize, history: usize) -> usize
//! ```
//!
//! With `s = x_new - x`, `y = g_new - g` and `rho = 1/(y^T s)`:
//! BFGS: `H_new = (I - rho s y^T) H (I - rho y s^T) + rho s s^T`, start `H = I`; before the
//! first update `H` is scaled by `(y^T s)/(y^T y)`; direction `p = -H g`.
//! L-BFGS (the last `m` pairs): `q = g`; for `i` from new to old `alpha_i = rho_i s_i^T q`,
//! `q = q - alpha_i y_i`; `r = q (s^T y)/(y^T y)` of the newest pair; for `i` from old to new
//! `beta = rho_i y_i^T r`, `r = r + s_i (alpha_i - beta)`; `p = -r`.
//! Source: the article "Limited-memory BFGS" of Wikipedia, read on 2026-12-24. No code of
//! another library was read.
//!
//! Line search (strong Wolfe): `f(x + a p) <= f(x) + 1e-4 a g^T p` and
//! `|g(x + a p)^T p| <= 0.9 |g^T p|`. The first trial is `a = 1` (first iteration:
//! `min(1, 1/|g|)`); `a` doubles until a bracket exists; inside the bracket a cubic
//! interpolation (bisection when it fails) is kept 10 percent away from the ends; at most 30
//! calls. A pair with `y^T s <= EPSILON |y| |s|` is not used. A direction that is not a descent
//! direction restarts with `-g` (and `H = I`). A value or gradient that is not finite counts
//! as too large in the line search.

use crate::diff::gradient_fd;
use crate::error::{Error, invalid};
use crate::float::Float;
use crate::options::Options;
use crate::outcome::{Minimum, Stop};

const LINE_CALLS: u32 = 30;

/// Counters of one run.
struct Counts {
    evals: u32,
    grads: u32,
    cost: u32,
    max: u32,
}

impl Counts {
    fn spent(&self) -> bool {
        self.evals >= self.max
    }
    fn tick(&mut self) {
        self.evals = self.evals.saturating_add(self.cost);
        self.grads = self.grads.saturating_add(1);
    }
}

/// The line `x + a p` with the start value and slope.
struct Probe<'a, T> {
    x: &'a [T],
    p: &'a [T],
    f0: T,
    d0: T,
}

type Node<T> = (T, T, T);

/// `a <= b`; false when one is NaN.
fn le<T: Float>(a: T, b: T) -> bool {
    a <= b
}

fn dot<T: Float>(a: &[T], b: &[T]) -> T {
    a.iter().zip(b).fold(T::ZERO, |s, (u, v)| s + *u * *v)
}

fn norm_inf<T: Float>(a: &[T]) -> T {
    a.iter().fold(T::ZERO, |m, v| m.max(v.abs()))
}

fn set_probe<T: Float, F: FnMut(&[T], &mut [T]) -> T>(
    f: &mut F,
    pr: &Probe<'_, T>,
    a: T,
    xn: &mut [T],
    gn: &mut [T],
    counts: &mut Counts,
) -> Node<T> {
    for (o, (xi, pi)) in xn.iter_mut().zip(pr.x.iter().zip(pr.p)) {
        *o = *xi + a * *pi;
    }
    counts.tick();
    let v = f(xn, gn);
    let d = dot(gn, pr.p);
    if v.is_finite() && d.is_finite() && gn.iter().all(|g| g.is_finite()) {
        (a, v, d)
    } else {
        (a, T::INFINITY, T::NAN)
    }
}

/// The trial point inside `[lo, hi]`, 10 percent away from the ends.
fn interpolate<T: Float>(lo: Node<T>, hi: Node<T>) -> T {
    let (a1, f1, d1) = lo;
    let (a2, f2, d2) = hi;
    let mid = a1 + T::HALF * (a2 - a1);
    let mut a = mid;
    if f2.is_finite() && d2.is_finite() {
        let e1 = d1 + d2 - T::from_f64(3.0) * (f1 - f2) / (a1 - a2);
        let disc = e1 * e1 - d1 * d2;
        if disc >= T::ZERO {
            let e2 = if a2 > a1 { disc.sqrt() } else { -disc.sqrt() };
            let c = a2 - (a2 - a1) * (d2 + e2 - e1) / (d2 - d1 + T::TWO * e2);
            if c.is_finite() {
                a = c;
            }
        }
    }
    let margin = T::from_f64(0.1) * (a2 - a1).abs();
    let (lo_a, hi_a) = if a1 < a2 { (a1, a2) } else { (a2, a1) };
    a.max(lo_a + margin).min(hi_a - margin)
}

/// Strong Wolfe line search. On success `xn` and `gn` hold the accepted point and its gradient.
fn wolfe<T: Float, F: FnMut(&[T], &mut [T]) -> T>(
    f: &mut F,
    pr: &Probe<'_, T>,
    a0: T,
    xn: &mut [T],
    gn: &mut [T],
    counts: &mut Counts,
) -> Option<(T, T)> {
    let c1 = T::from_f64(1e-4);
    let c2 = T::from_f64(0.9);
    let slope = -c2 * pr.d0;
    // Rounding slack of the value test: a few units in the last place of `f0`.
    let limit = |a: T| pr.f0 + c1 * a * pr.d0 + T::from_f64(4.0) * T::EPSILON * pr.f0.abs();
    let mut calls = 0_u32;
    let mut a = a0;
    let mut lo: Node<T> = (T::ZERO, pr.f0, pr.d0);
    let (mut lo, mut hi) = loop {
        if calls >= LINE_CALLS || counts.spent() {
            return None;
        }
        calls += 1;
        let node = set_probe(f, pr, a, xn, gn, counts);
        let (_, v, d) = node;
        if !le(v, limit(a)) || (v >= lo.1 && lo.0 > T::ZERO) {
            break (lo, node);
        }
        if d.abs() <= slope {
            return Some((a, v));
        }
        if d >= T::ZERO {
            break (node, lo);
        }
        lo = node;
        a = a * T::TWO;
    };
    loop {
        if calls >= LINE_CALLS || counts.spent() {
            return None;
        }
        calls += 1;
        let a = interpolate(lo, hi);
        let node = set_probe(f, pr, a, xn, gn, counts);
        let (_, v, d) = node;
        if !le(v, limit(a)) || v >= lo.1 {
            hi = node;
        } else {
            if d.abs() <= slope {
                return Some((a, v));
            }
            if d * (hi.0 - lo.0) >= T::ZERO {
                hi = lo;
            }
            lo = node;
        }
    }
}

fn check_common<T: Float>(x: &[T], options: &Options<T>) -> Result<(), Error<T>> {
    if x.is_empty() || !x.iter().all(|v| v.is_finite()) {
        return Err(invalid("x", "must not be empty and must be finite"));
    }
    options.validate()
}

/// The two-loop product of L-BFGS: `p = -H g` from the pairs. `p` holds `g` on entry.
struct Pairs<'a, T> {
    s: &'a mut [T],
    y: &'a mut [T],
    rho: &'a mut [T],
    alpha: &'a mut [T],
    n: usize,
    m: usize,
    count: usize,
    newest: usize,
}

impl<T: Float> Pairs<'_, T> {
    /// The slot of the pair `k` steps back from the newest (0 = newest).
    fn slot(&self, k: usize) -> usize {
        (self.newest + self.m - k) % self.m
    }

    fn direction(&mut self, p: &mut [T]) {
        if self.count == 0 {
            return;
        }
        for k in 0..self.count {
            let i = self.slot(k);
            let (Some(si), Some(yi), Some(ri)) = (
                self.s.chunks_exact(self.n).nth(i),
                self.y.chunks_exact(self.n).nth(i),
                self.rho.get(i),
            ) else {
                continue;
            };
            let a = *ri * dot(si, p);
            if let Some(slot) = self.alpha.get_mut(i) {
                *slot = a;
            }
            for (q, yv) in p.iter_mut().zip(yi) {
                *q = *q - a * *yv;
            }
        }
        let i = self.slot(0);
        if let (Some(si), Some(yi)) = (
            self.s.chunks_exact(self.n).nth(i),
            self.y.chunks_exact(self.n).nth(i),
        ) {
            let gamma = dot(si, yi) / dot(yi, yi);
            for q in p.iter_mut() {
                *q = *q * gamma;
            }
        }
        for k in (0..self.count).rev() {
            let i = self.slot(k);
            let (Some(si), Some(yi), Some(ri), Some(ai)) = (
                self.s.chunks_exact(self.n).nth(i),
                self.y.chunks_exact(self.n).nth(i),
                self.rho.get(i),
                self.alpha.get(i),
            ) else {
                continue;
            };
            let beta = *ri * dot(yi, p);
            let c = *ai - beta;
            for (r, sv) in p.iter_mut().zip(si) {
                *r = *r + *sv * c;
            }
        }
    }

    fn push(&mut self, s: &[T], y: &[T], rho: T) {
        self.newest = (self.newest + 1) % self.m;
        let i = self.newest;
        let n = self.n;
        if let Some(d) = self.s.chunks_exact_mut(n).nth(i) {
            d.copy_from_slice(s);
        }
        if let Some(d) = self.y.chunks_exact_mut(n).nth(i) {
            d.copy_from_slice(y);
        }
        if let Some(d) = self.rho.get_mut(i) {
            *d = rho;
        }
        self.count = (self.count + 1).min(self.m);
    }
}

/// How the inverse Hessian is kept.
enum Memory<'a, T> {
    Full {
        h: &'a mut [T],
        hy: &'a mut [T],
        updates: u32,
    },
    Limited(Pairs<'a, T>),
}

impl<T: Float> Memory<'_, T> {
    fn reset(&mut self) {
        match self {
            Memory::Full { h, updates, .. } => {
                let n = isqrt(h.len());
                for (i, row) in h.chunks_exact_mut(n.max(1)).enumerate() {
                    for (j, v) in row.iter_mut().enumerate() {
                        *v = if i == j { T::ONE } else { T::ZERO };
                    }
                }
                *updates = 0;
            }
            Memory::Limited(p) => p.count = 0,
        }
    }

    fn is_identity(&self) -> bool {
        match self {
            Memory::Full { updates, .. } => *updates == 0,
            Memory::Limited(p) => p.count == 0,
        }
    }

    /// `p = -H g`.
    fn direction(&mut self, g: &[T], p: &mut [T]) {
        p.copy_from_slice(g);
        match self {
            Memory::Full { h, .. } => {
                let n = g.len();
                for (pi, row) in p.iter_mut().zip(h.chunks_exact(n)) {
                    *pi = -dot(row, g);
                }
            }
            Memory::Limited(pairs) => {
                pairs.direction(p);
                for v in p.iter_mut() {
                    *v = -*v;
                }
            }
        }
    }

    fn update(&mut self, s: &[T], y: &[T]) {
        let sy = dot(s, y);
        let skip = le(sy, T::EPSILON * dot(y, y).sqrt() * dot(s, s).sqrt()) || sy.is_nan();
        if skip {
            return;
        }
        let rho = T::ONE / sy;
        match self {
            Memory::Limited(pairs) => pairs.push(s, y, rho),
            Memory::Full { h, hy, updates } => {
                let n = s.len();
                if *updates == 0 {
                    let gamma = sy / dot(y, y);
                    for v in h.iter_mut() {
                        *v = *v * gamma;
                    }
                }
                for (o, row) in hy.iter_mut().zip(h.chunks_exact(n)) {
                    *o = dot(row, y);
                }
                let c = rho * rho * dot(y, hy) + rho;
                for ((row, si), hyi) in h.chunks_exact_mut(n).zip(s).zip(hy.iter()) {
                    for ((v, sj), hyj) in row.iter_mut().zip(s).zip(hy.iter()) {
                        *v = *v - rho * (*si * *hyj + *hyi * *sj) + c * *si * *sj;
                    }
                }
                *updates = updates.saturating_add(1);
            }
        }
    }
}

/// `p = -g`; returns `g^T p`.
fn steepest<T: Float>(p: &mut [T], g: &[T]) -> T {
    for (pi, gi) in p.iter_mut().zip(g.iter()) {
        *pi = -*gi;
    }
    -dot(g, g)
}

/// `s = xn - x`, `y = gn - g`.
fn differences<T: Float>(s: &mut [T], y: &mut [T], xs: (&[T], &[T]), gs: (&[T], &[T])) {
    for (si, (a, b)) in s.iter_mut().zip(xs.1.iter().zip(xs.0)) {
        *si = *a - *b;
    }
    for (yi, (a, b)) in y.iter_mut().zip(gs.1.iter().zip(gs.0)) {
        *yi = *a - *b;
    }
}

fn isqrt(len: usize) -> usize {
    let mut r = 0_usize;
    while (r + 1).saturating_mul(r + 1) <= len {
        r += 1;
    }
    r
}

/// Vectors of one run.
struct Vectors<'a, T> {
    g: &'a mut [T],
    gn: &'a mut [T],
    p: &'a mut [T],
    xn: &'a mut [T],
    s: &'a mut [T],
    y: &'a mut [T],
}

fn run<T: Float, F: FnMut(&[T], &mut [T]) -> T>(
    f: &mut F,
    x: &mut [T],
    options: &Options<T>,
    mem: &mut Memory<'_, T>,
    v: Vectors<'_, T>,
    cost: u32,
) -> Result<Minimum<T>, Error<T>> {
    let Vectors { g, gn, p, xn, s, y } = v;
    let mut counts = Counts {
        evals: 0,
        grads: 0,
        cost,
        max: options.max_evals,
    };
    counts.tick();
    let mut fx = f(x, g);
    if !fx.is_finite() || !g.iter().all(|v| v.is_finite()) {
        return Err(Error::NonFiniteValue {
            evaluations: counts.evals,
        });
    }
    let mut iterations = 0_u32;
    let mut fresh = true;
    let limit = |x: &[T], fx: T, it: u32, c: &Counts| Error::IterationLimit {
        x: x.first().copied().unwrap_or(T::NAN),
        value: fx,
        iterations: it,
        evaluations: c.evals,
    };
    let done = |fx: T, it: u32, c: &Counts, stop: Stop| Minimum {
        value: fx,
        iterations: it,
        evaluations: c.evals,
        jacobians: c.grads,
        stop,
    };
    loop {
        if norm_inf(g) <= options.gtol {
            return Ok(done(fx, iterations, &counts, Stop::Gradient));
        }
        if iterations >= options.max_iter || counts.spent() {
            return Err(limit(x, fx, iterations, &counts));
        }
        iterations += 1;
        mem.direction(g, p);
        let mut d0 = dot(g, p);
        if !le(d0, -T::MIN_POSITIVE) {
            mem.reset();
            fresh = true;
            d0 = steepest(p, g);
        }
        let found = loop {
            let a0 = if fresh {
                T::ONE.min(T::ONE / dot(g, g).sqrt())
            } else {
                T::ONE
            };
            let probe = Probe { x, p, f0: fx, d0 };
            let r = wolfe(f, &probe, a0, xn, gn, &mut counts);
            if r.is_some() || mem.is_identity() || counts.spent() {
                break r;
            }
            mem.reset();
            fresh = true;
            d0 = steepest(p, g);
        };
        let Some((_, fnew)) = found else {
            return Err(limit(x, fx, iterations, &counts));
        };
        differences(s, y, (x, xn), (g, gn));
        mem.update(s, y);
        fresh = false;
        let df = (fx - fnew).abs();
        let small_f = df <= options.f_tolerance(fnew);
        let small_x = norm_inf(s) <= options.x_tolerance(norm_inf(xn));
        x.copy_from_slice(xn);
        g.copy_from_slice(gn);
        fx = fnew;
        if norm_inf(g) <= options.gtol {
            return Ok(done(fx, iterations, &counts, Stop::Gradient));
        }
        if small_f && small_x {
            return Ok(done(fx, iterations, &counts, Stop::Tolerance));
        }
    }
}

/// Tells you how many spare numbers `bfgs` needs. Call it before you make the `work` slice.
///
/// Work length of [`bfgs`] for `n` variables: `n n + 7 n` values. The first `n n` values hold
/// the inverse-Hessian estimate `H` (row by row) when `bfgs` returns.
///
/// # Usage
///
/// Allocate this many values for the workspace passed to [`bfgs`].
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::bfgs::bfgs_work_len;
/// assert_eq!(bfgs_work_len(2), 18);
/// ```
///
/// # How it fits
///
/// Call it before [`bfgs`](fn@crate::bfgs), with `n` equal to the length of `x`.
///
/// # References
///
/// - How it works: `docs/methods/bfgs.md#bfgs_work_len`.
/// - Kind: definition; the method section states the derivation or definition.
/// - Status: complete.
///
/// # See also
///
/// [`bfgs`] uses this workspace; [`bfgs_fd_work_len`] adds the room of the difference gradient.
#[must_use]
pub const fn bfgs_work_len(n: usize) -> usize {
    n * n + 7 * n
}

/// Tells you how many spare numbers `bfgs_fd` needs. Call it before you make the `work` slice.
///
/// Work length of [`bfgs_fd`]: `bfgs_work_len(n) + n` values.
///
/// # Usage
///
/// Allocate this many values for the workspace passed to [`bfgs_fd`].
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::bfgs::bfgs_fd_work_len;
/// assert_eq!(bfgs_fd_work_len(2), 20);
/// ```
///
/// # How it fits
///
/// Call it before [`bfgs_fd`](fn@crate::bfgs_fd).
///
/// # References
///
/// - How it works: `docs/methods/bfgs.md#bfgs_fd_work_len`.
/// - Kind: definition; the method section states the derivation or definition.
/// - Status: complete.
///
/// # See also
///
/// [`bfgs_work_len`] is the size for a caller gradient.
#[must_use]
pub const fn bfgs_fd_work_len(n: usize) -> usize {
    bfgs_work_len(n) + n
}

/// Tells you how many spare numbers `lbfgs` needs. Call it before you make the `work` slice.
///
/// Work length of [`lbfgs`] for `n` variables and `history` pairs: `2 history n + 2 history + 6 n`.
///
/// # Usage
///
/// Allocate this many values for the workspace passed to [`lbfgs`].
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::bfgs::lbfgs_work_len;
/// assert_eq!(lbfgs_work_len(3, 5), 58);
/// ```
///
/// # How it fits
///
/// Call it before [`lbfgs`](fn@crate::lbfgs); it grows with `n`, not with `n n`.
///
/// # References
///
/// - How it works: `docs/methods/bfgs.md#lbfgs_work_len`.
/// - Kind: definition; the method section states the derivation or definition.
/// - Status: complete.
///
/// # See also
///
/// [`bfgs_work_len`] is the size for the full-matrix method.
#[must_use]
pub const fn lbfgs_work_len(n: usize, history: usize) -> usize {
    2 * history * n + 2 * history + 6 * n
}

fn bfgs_core<T: Float, F: FnMut(&[T], &mut [T]) -> T>(
    f: &mut F,
    x: &mut [T],
    options: &Options<T>,
    work: &mut [T],
    cost: u32,
) -> Result<Minimum<T>, Error<T>> {
    check_common(x, options)?;
    let n = x.len();
    if work.len() < n.saturating_mul(n).saturating_add(n.saturating_mul(7)) {
        return Err(invalid(
            "work",
            "must hold at least bfgs_work_len(n) values",
        ));
    }
    let (h, w) = work.split_at_mut(n * n);
    let (hy, w) = w.split_at_mut(n);
    let (g, w) = w.split_at_mut(n);
    let (gn, w) = w.split_at_mut(n);
    let (p, w) = w.split_at_mut(n);
    let (xn, w) = w.split_at_mut(n);
    let (s, w) = w.split_at_mut(n);
    let (y, _) = w.split_at_mut(n);
    let mut mem = Memory::Full { h, hy, updates: 1 };
    mem.reset();
    let v = Vectors { g, gn, p, xn, s, y };
    run(f, x, options, &mut mem, v, cost)
}

/// Finds the inputs that give the lowest value of a smooth function, with slopes that you give. Use it for up to about a hundred inputs.
///
/// Minimizes `f` from the point in `x` by the BFGS method with a strong Wolfe line search.
/// `f(x, g)` writes the gradient into `g` and returns the value. The result is
/// [`Minimum`]: `evaluations` and `jacobians` both count the calls of `f` (gradient calls).
/// On return `x` holds the best point and the first `n n` values of `work` hold `H`, an
/// estimate of the inverse Hessian (row by row).
///
/// Warning: `H` is only an estimate. It is built from the steps taken, it can be far from
/// the true inverse Hessian, and it is not a covariance matrix.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
///
/// # Usage
///
/// `x` must be nonempty and finite, options must pass [`Options::validate`] and `work` must
/// hold [`bfgs_work_len`]`(x.len())` values. Coordinates and values use caller units;
/// `gtol` has value units per coordinate unit. The method stops with `Stop::Gradient` when
/// `max |g_i| <= gtol`, or with `Stop::Tolerance` when both the change of the value
/// (`ftol_abs`, `ftol_rel`) and the step (`xtol_abs`, `xtol_rel`) are small. The default
/// `gtol` is 0: set it to use the gradient test.
///
/// # Errors
///
/// [`Error::InvalidInput`] for empty or non-finite `x`, invalid options or short `work`;
/// [`Error::NonFiniteValue`] when the value or gradient at the start is not finite;
/// [`Error::IterationLimit`] at `max_iter`, at `max_evals`, or when the line search fails
/// (for example a function without a lower limit); `x` then holds the best point.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::{Options, bfgs, bfgs_work_len};
///
/// let mut x = [0.0_f64, 0.0];
/// let mut work = [0.0_f64; 18];
/// assert_eq!(work.len(), bfgs_work_len(2));
/// let f = |v: &[f64], g: &mut [f64]| {
///     g[0] = 2.0 * (v[0] - 1.0);
///     g[1] = 2.0 * (v[1] - 3.0);
///     (v[0] - 1.0).powi(2) + (v[1] - 3.0).powi(2)
/// };
/// let mut opts = Options::default();
/// opts.gtol = 1e-10;
/// bfgs(f, &mut x, &opts, &mut work).unwrap();
/// assert!((x[0] - 1.0).abs() < 1e-8 && (x[1] - 3.0).abs() < 1e-8);
/// ```
///
/// # How it fits
///
/// Size `work` with [`bfgs_work_len`](fn@crate::bfgs_work_len). Use [`bfgs_fd`](fn@crate::bfgs_fd) when you have no gradient and [`lbfgs`](fn@crate::lbfgs) for many inputs. [`powell`](fn@crate::powell) needs no gradient but more calls. The method is [BFGS](https://en.wikipedia.org/wiki/Broyden%E2%80%93Fletcher%E2%80%93Goldfarb%E2%80%93Shanno_algorithm).
///
/// # References
///
/// - How it works: `docs/methods/bfgs.md#bfgs`.
/// - Wikipedia contributors, Limited-memory BFGS (article); locator: missing; formula; taken from The text that asked for the function (it states the equations; it is not a publication), which was read.
/// - Repository task text, The text that asked for the function (it states the equations; it is not a publication); locator: missing; constants; not read.
/// - Status: open: cited text taken via the task text; the work itself was not read (locator missing).
///
/// # See also
///
/// [`bfgs_fd`] differences the gradient; [`lbfgs`] keeps few pairs; [`bfgs_work_len`] gives the workspace size.
pub fn bfgs<T: Float, F: FnMut(&[T], &mut [T]) -> T>(
    mut f: F,
    x: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>> {
    bfgs_core(&mut f, x, options, work, 1)
}

/// Finds the inputs that give the lowest value of a smooth function, with no slopes from you. The slopes come from central differences.
///
/// Like [`bfgs`], with the gradient of [`gradient_fd`] at each point. One gradient costs
/// `2 n + 1` calls of `f`; `evaluations` counts those calls, `jacobians` counts the gradients.
/// `max_evals` limits the calls of `f`. The result is limited by the difference error: use
/// `gtol` of about `EPSILON^(1/3)` times the scale of the gradient, not smaller.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
///
/// # Usage
///
/// `work` must hold [`bfgs_fd_work_len`]`(x.len())` values; the first `n n` hold `H` on
/// return (an estimate only). Units are those of [`bfgs`]. `f` must be defined near `x`.
///
/// # Errors
///
/// As [`bfgs`]; a difference sample that is not finite counts as a value that is too large.
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::{Options, bfgs_fd, bfgs_fd_work_len};
///
/// let mut x = [0.0_f64, 0.0];
/// let mut work = [0.0_f64; 20];
/// assert_eq!(work.len(), bfgs_fd_work_len(2));
/// let f = |v: &[f64]| (v[0] - 1.0).powi(2) + (v[1] - 3.0).powi(2);
/// let mut opts = Options::default();
/// opts.gtol = 1e-6;
/// bfgs_fd(f, &mut x, &opts, &mut work).unwrap();
/// assert!((x[0] - 1.0).abs() < 1e-5 && (x[1] - 3.0).abs() < 1e-5);
/// ```
///
/// # How it fits
///
/// Size `work` with [`bfgs_fd_work_len`](fn@crate::bfgs_fd_work_len). Give the gradient to [`bfgs`](fn@crate::bfgs) when you can.
///
/// # References
///
/// - How it works: `docs/methods/bfgs.md#bfgs_fd`.
/// - Wikipedia contributors, Limited-memory BFGS (article); locator: missing; formula; taken from The text that asked for the function (it states the equations; it is not a publication), which was read.
/// - Repository task text, The text that asked for the function (it states the equations; it is not a publication); locator: missing; constants; not read.
/// - Status: open: cited text taken via the task text; the work itself was not read (locator missing).
///
/// # See also
///
/// [`bfgs`] takes a gradient; [`gradient_fd`] makes the differences.
pub fn bfgs_fd<T: Float, F: FnMut(&[T]) -> T>(
    mut f: F,
    x: &mut [T],
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>> {
    check_common(x, options)?;
    let n = x.len();
    if work.len() < bfgs_fd_work_len(n) {
        return Err(invalid(
            "work",
            "must hold at least bfgs_fd_work_len(n) values",
        ));
    }
    let (main, rest) = work.split_at_mut(bfgs_work_len(n));
    let (scratch, _) = rest.split_at_mut(n);
    let cost = u32::try_from(n.saturating_mul(2).saturating_add(1)).unwrap_or(u32::MAX);
    let mut fg = |v: &[T], g: &mut [T]| -> T {
        let value = f(v);
        scratch.copy_from_slice(v);
        match gradient_fd(&mut f, scratch, g) {
            Ok(_) => value,
            Err(_) => T::NAN,
        }
    };
    bfgs_core(&mut fg, x, options, main, cost)
}

/// Finds the inputs that give the lowest value of a smooth function with many inputs, with slopes that you give. It keeps only a few past steps.
///
/// Minimizes `f` by L-BFGS with the last `history` pairs and the strong Wolfe line search of
/// [`bfgs`]. `f(x, g)` writes the gradient into `g` and returns the value. `evaluations` and
/// `jacobians` count the calls of `f`. On return `x` holds the best point.
///
/// Arithmetic uses the caller type T: `f32` operations and accumulations stay in `f32`;
/// constants are rounded to T; machine precision is `T::EPSILON`.
///
/// # Usage
///
/// `x` must be nonempty and finite, `history` at least 1, options valid and `work` must hold
/// [`lbfgs_work_len`]`(x.len(), history)` values. Units and stop rules are those of [`bfgs`].
/// With `history` at least the number of iterations, and the same line search, L-BFGS and BFGS
/// give the same steps on a quadratic function up to rounding.
///
/// # Errors
///
/// As [`bfgs`]; also [`Error::InvalidInput`] for `history` 0 (name `"history"`).
///
/// # Examples
///
/// ```
/// use ricemath_optim_small::{Options, lbfgs, lbfgs_work_len};
///
/// let mut x = [0.0_f64, 0.0];
/// let mut work = vec![0.0_f64; lbfgs_work_len(2, 5)];
/// let f = |v: &[f64], g: &mut [f64]| {
///     g[0] = 2.0 * (v[0] - 1.0);
///     g[1] = 2.0 * (v[1] - 3.0);
///     (v[0] - 1.0).powi(2) + (v[1] - 3.0).powi(2)
/// };
/// let mut opts = Options::default();
/// opts.gtol = 1e-10;
/// lbfgs(f, &mut x, 5, &opts, &mut work).unwrap();
/// assert!((x[0] - 1.0).abs() < 1e-8 && (x[1] - 3.0).abs() < 1e-8);
/// ```
///
/// # How it fits
///
/// Size `work` with [`lbfgs_work_len`](fn@crate::lbfgs_work_len). [`bfgs`](fn@crate::bfgs) keeps the full matrix. The method is [L-BFGS](https://en.wikipedia.org/wiki/Limited-memory_BFGS).
///
/// # References
///
/// - How it works: `docs/methods/bfgs.md#lbfgs`.
/// - Wikipedia contributors, Limited-memory BFGS (article); locator: missing; formula; taken from The text that asked for the function (it states the equations; it is not a publication), which was read.
/// - Repository task text, The text that asked for the function (it states the equations; it is not a publication); locator: missing; constants; not read.
/// - Status: open: cited text taken via the task text; the work itself was not read (locator missing).
///
/// # See also
///
/// [`bfgs`] keeps the full matrix; [`lbfgs_work_len`] gives the workspace size.
pub fn lbfgs<T: Float, F: FnMut(&[T], &mut [T]) -> T>(
    mut f: F,
    x: &mut [T],
    history: usize,
    options: &Options<T>,
    work: &mut [T],
) -> Result<Minimum<T>, Error<T>> {
    check_common(x, options)?;
    if history == 0 {
        return Err(invalid("history", "must be at least 1"));
    }
    let n = x.len();
    let need = history
        .checked_mul(n)
        .and_then(|v| v.checked_mul(2))
        .and_then(|v| v.checked_add(history.checked_mul(2)?))
        .and_then(|v| v.checked_add(n.checked_mul(6)?));
    if need.is_none_or(|len| work.len() < len) {
        return Err(invalid(
            "work",
            "must hold at least lbfgs_work_len(n, history) values",
        ));
    }
    let (ps, w) = work.split_at_mut(history * n);
    let (py, w) = w.split_at_mut(history * n);
    let (rho, w) = w.split_at_mut(history);
    let (alpha, w) = w.split_at_mut(history);
    let pairs = Pairs {
        s: ps,
        y: py,
        rho,
        alpha,
        n,
        m: history,
        count: 0,
        newest: history - 1,
    };
    let (g, w) = w.split_at_mut(n);
    let (gn, w) = w.split_at_mut(n);
    let (p, w) = w.split_at_mut(n);
    let (xn, w) = w.split_at_mut(n);
    let (s, w) = w.split_at_mut(n);
    let (y, _) = w.split_at_mut(n);
    let v = Vectors { g, gn, p, xn, s, y };
    let mut mem = Memory::Limited(pairs);
    run(&mut f, x, options, &mut mem, v, 1)
}
