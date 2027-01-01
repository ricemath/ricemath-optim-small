/* .Call wrappers of the R package. They call the C library of capi/ (double precision only).
 * A failed call becomes an R error that starts with "status N", so the R process goes on. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <math.h>
#include <string.h>
#include "ricemath_optimsmall.h"

typedef rm_optimsmall_error_detail detail_t;

/* The R functions of one call and a flag that says an R function failed. */
typedef struct {
  SEXP f;
  SEXP jac;
  SEXP rho;
  int failed;
} ctx_t;

static double *copy_real(SEXP v, size_t *len) {
  if (!Rf_isNumeric(v)) Rf_error("status -1: an argument is not a numeric vector");
  SEXP r = PROTECT(Rf_coerceVector(v, REALSXP));
  size_t n = (size_t)XLENGTH(r);
  double *p = (double *)R_alloc(n ? n : 1, sizeof(double));
  if (n) memcpy(p, REAL(r), n * sizeof(double));
  UNPROTECT(1);
  if (len) *len = n;
  return p;
}

static double *zeros(size_t n) {
  double *p = (double *)R_alloc(n ? n : 1, sizeof(double));
  for (size_t i = 0; i < n; i++) p[i] = 0.0;
  return p;
}

static size_t as_size(SEXP v) {
  double d = Rf_asReal(v);
  if (!R_FINITE(d) || d < 0 || d > 4294967295.0) Rf_error("status -1: a size is not a count");
  return (size_t)d;
}

static SEXP real_vec(const double *p, size_t n) {
  SEXP r = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
  if (n) memcpy(REAL(r), p, n * sizeof(double));
  UNPROTECT(1);
  return r;
}

static rm_optimsmall_options get_options(SEXP o) {
  size_t n = 0;
  double *v = copy_real(o, &n);
  if (n != 7) Rf_error("status -1: options must hold 7 numbers");
  rm_optimsmall_options r;
  r.xtol_abs = v[0];
  r.xtol_rel = v[1];
  r.ftol_abs = v[2];
  r.ftol_rel = v[3];
  r.gtol = v[4];
  r.max_iter = (uint32_t)v[5];
  r.max_evals = (uint32_t)v[6];
  return r;
}

static void check(int32_t status, const detail_t *d) {
  if (status == 0) return;
  Rf_error("status %d (%s): %s %s", (int)status, rm_optimsmall_error_kind_name(status), d->field, d->reason);
}

static void check_ctx(const ctx_t *c, int32_t status, const detail_t *d) {
  if (c->failed) Rf_error("status -2: an R function failed or returned a wrong value");
  check(status, d);
}

static SEXP named_list(int n, const char **names, SEXP *vals) {
  SEXP r = PROTECT(Rf_allocVector(VECSXP, n));
  SEXP nm = PROTECT(Rf_allocVector(STRSXP, n));
  for (int i = 0; i < n; i++) {
    SET_VECTOR_ELT(r, i, vals[i]);
    SET_STRING_ELT(nm, i, Rf_mkChar(names[i]));
  }
  Rf_setAttrib(r, R_NamesSymbol, nm);
  UNPROTECT(2);
  return r;
}

/* Evaluate f(arg) in R. Returns the numeric result copied into out (len values), or fails. */
static int eval_into(ctx_t *c, SEXP fn, SEXP arg, double *out, size_t len) {
  int err = 0;
  SEXP call = PROTECT(Rf_lang2(fn, arg));
  SEXP res = PROTECT(R_tryEvalSilent(call, c->rho, &err));
  int ok = !err && Rf_isNumeric(res) && (size_t)XLENGTH(res) == len;
  if (ok) {
    SEXP rr = PROTECT(Rf_coerceVector(res, REALSXP));
    if (len) memcpy(out, REAL(rr), len * sizeof(double));
    UNPROTECT(1);
  } else {
    c->failed = 1;
    for (size_t i = 0; i < len; i++) out[i] = NAN;
  }
  UNPROTECT(2);
  return ok;
}

static double cb_fn1(double x, void *ctx) {
  ctx_t *c = (ctx_t *)ctx;
  double r = NAN;
  SEXP a = PROTECT(Rf_ScalarReal(x));
  eval_into(c, c->f, a, &r, 1);
  UNPROTECT(1);
  return r;
}

static double cb_fn_n(const double *x, size_t n, void *ctx) {
  ctx_t *c = (ctx_t *)ctx;
  double r = NAN;
  SEXP a = PROTECT(real_vec(x, n));
  eval_into(c, c->f, a, &r, 1);
  UNPROTECT(1);
  return r;
}

/* The R function gives the value and, in its attribute "gradient", the n slopes. */
static double cb_grad(const double *x, size_t n, double *g, void *ctx) {
  ctx_t *c = (ctx_t *)ctx;
  int err = 0;
  double value = NAN;
  for (size_t i = 0; i < n; i++) g[i] = NAN;
  SEXP a = PROTECT(real_vec(x, n));
  SEXP call = PROTECT(Rf_lang2(c->f, a));
  SEXP res = PROTECT(R_tryEvalSilent(call, c->rho, &err));
  SEXP gr = err ? R_NilValue : Rf_getAttrib(res, Rf_install("gradient"));
  if (!err && Rf_isNumeric(res) && XLENGTH(res) == 1 && Rf_isNumeric(gr) && (size_t)XLENGTH(gr) == n) {
    SEXP rv = PROTECT(Rf_coerceVector(res, REALSXP));
    SEXP rg = PROTECT(Rf_coerceVector(gr, REALSXP));
    value = REAL(rv)[0];
    if (n) memcpy(g, REAL(rg), n * sizeof(double));
    UNPROTECT(2);
  } else {
    c->failed = 1;
  }
  UNPROTECT(3);
  return value;
}

static void cb_residual(const double *x, size_t n, double *out, size_t out_len, void *ctx) {
  ctx_t *c = (ctx_t *)ctx;
  SEXP a = PROTECT(real_vec(x, n));
  eval_into(c, c->f, a, out, out_len);
  UNPROTECT(1);
}

/* The R Jacobian is an m by n matrix (column-major); the C library wants row-major. */
static void cb_jacobian(const double *x, size_t n, double *out, size_t out_len, void *ctx) {
  ctx_t *c = (ctx_t *)ctx;
  SEXP a = PROTECT(real_vec(x, n));
  double *tmp = (double *)R_alloc(out_len ? out_len : 1, sizeof(double));
  if (eval_into(c, c->jac, a, tmp, out_len) && n) {
    size_t m = out_len / n;
    for (size_t i = 0; i < m; i++)
      for (size_t j = 0; j < n; j++) out[i * n + j] = tmp[i + j * m];
  } else {
    for (size_t i = 0; i < out_len; i++) out[i] = NAN;
  }
  UNPROTECT(1);
}

static ctx_t make_ctx(SEXP f, SEXP jac, SEXP rho) {
  if (!Rf_isFunction(f)) Rf_error("status -1: f must be a function");
  if (jac != R_NilValue && !Rf_isFunction(jac)) Rf_error("status -1: the Jacobian must be a function");
  ctx_t c = {f, jac, rho, 0};
  return c;
}

SEXP C_version(void) { return Rf_mkString(rm_optimsmall_version()); }

SEXP C_options_default(void) {
  rm_optimsmall_options o;
  detail_t d;
  check(rm_optimsmall_options_default(&o, &d), &d);
  double v[7] = {o.xtol_abs, o.xtol_rel, o.ftol_abs, o.ftol_rel, o.gtol, (double)o.max_iter, (double)o.max_evals};
  return real_vec(v, 7);
}

/* which: 0 golden section, 1 Brent. */
SEXP C_scalar(SEXP which, SEXP f, SEXP a, SEXP b, SEXP opts, SEXP rho) {
  ctx_t c = make_ctx(f, R_NilValue, rho);
  rm_optimsmall_options o = get_options(opts);
  rm_optimsmall_scalar out;
  detail_t d;
  int32_t st = Rf_asInteger(which) == 0
                   ? rm_optimsmall_golden(cb_fn1, &c, Rf_asReal(a), Rf_asReal(b), &o, &out, &d)
                   : rm_optimsmall_brent_min(cb_fn1, &c, Rf_asReal(a), Rf_asReal(b), &o, &out, &d);
  check_ctx(&c, st, &d);
  const char *names[7] = {"x", "value", "lo", "hi", "iterations", "evaluations", "stop"};
  SEXP v[7];
  double nums[7] = {out.x, out.value, out.lo, out.hi, out.iterations, out.evaluations, out.stop};
  for (int i = 0; i < 7; i++) v[i] = PROTECT(Rf_ScalarReal(nums[i]));
  SEXP r = named_list(7, names, v);
  UNPROTECT(7);
  return r;
}

SEXP C_bracket(SEXP f, SEXP a, SEXP b, SEXP opts, SEXP rho) {
  ctx_t c = make_ctx(f, R_NilValue, rho);
  rm_optimsmall_options o = get_options(opts);
  rm_optimsmall_bracket out;
  detail_t d;
  int32_t st = rm_optimsmall_bracket_min(cb_fn1, &c, Rf_asReal(a), Rf_asReal(b), &o, &out, &d);
  check_ctx(&c, st, &d);
  const char *names[7] = {"a", "b", "c", "fa", "fb", "fc", "evaluations"};
  SEXP v[7];
  double nums[7] = {out.a, out.b, out.c, out.fa, out.fb, out.fc, out.evaluations};
  for (int i = 0; i < 7; i++) v[i] = PROTECT(Rf_ScalarReal(nums[i]));
  SEXP r = named_list(7, names, v);
  UNPROTECT(7);
  return r;
}

static SEXP minimum_result(const rm_optimsmall_minimum *m, const double *x, size_t n) {
  const char *names[6] = {"x", "value", "iterations", "evaluations", "jacobians", "stop"};
  SEXP v[6];
  v[0] = PROTECT(real_vec(x, n));
  double nums[5] = {m->value, m->iterations, m->evaluations, m->jacobians, m->stop};
  for (int i = 0; i < 5; i++) v[i + 1] = PROTECT(Rf_ScalarReal(nums[i]));
  SEXP r = named_list(6, names, v);
  UNPROTECT(6);
  return r;
}

/* which: 0 Nelder-Mead, 1 Powell. lower and upper may be NULL. */
SEXP C_simplex(SEXP which, SEXP f, SEXP x0, SEXP lower, SEXP upper, SEXP opts, SEXP rho) {
  ctx_t c = make_ctx(f, R_NilValue, rho);
  rm_optimsmall_options o = get_options(opts);
  size_t n = 0;
  double *x = copy_real(x0, &n);
  int powell = Rf_asInteger(which) == 1;
  double *work = zeros(powell ? rm_optimsmall_powell_work_len(n) : rm_optimsmall_nelder_mead_work_len(n));
  size_t wl = powell ? rm_optimsmall_powell_work_len(n) : rm_optimsmall_nelder_mead_work_len(n);
  rm_optimsmall_minimum out;
  detail_t d;
  int32_t st;
  if (lower == R_NilValue) {
    st = powell ? rm_optimsmall_powell(cb_fn_n, &c, x, n, &o, work, wl, &out, &d)
                : rm_optimsmall_nelder_mead(cb_fn_n, &c, x, n, &o, work, wl, &out, &d);
  } else {
    size_t nl = 0, nu = 0;
    double *lo = copy_real(lower, &nl);
    double *hi = copy_real(upper, &nu);
    st = powell ? rm_optimsmall_powell_bounded(cb_fn_n, &c, x, n, lo, nl, hi, nu, &o, work, wl, &out, &d)
                : rm_optimsmall_nelder_mead_bounded(cb_fn_n, &c, x, n, lo, nl, hi, nu, &o, work, wl, &out, &d);
  }
  check_ctx(&c, st, &d);
  return minimum_result(&out, x, n);
}

/* which: 0 BFGS, 1 BFGS with differences, 2 L-BFGS (history). */
SEXP C_bfgs(SEXP which, SEXP f, SEXP x0, SEXP history, SEXP opts, SEXP rho) {
  ctx_t c = make_ctx(f, R_NilValue, rho);
  rm_optimsmall_options o = get_options(opts);
  size_t n = 0;
  double *x = copy_real(x0, &n);
  int w = Rf_asInteger(which);
  size_t h = w == 2 ? as_size(history) : 0;
  size_t wl = w == 0 ? rm_optimsmall_bfgs_work_len(n)
              : w == 1 ? rm_optimsmall_bfgs_fd_work_len(n) : rm_optimsmall_lbfgs_work_len(n, h);
  double *work = zeros(wl);
  rm_optimsmall_minimum out;
  detail_t d;
  int32_t st = w == 0   ? rm_optimsmall_bfgs(cb_grad, &c, x, n, &o, work, wl, &out, &d)
               : w == 1 ? rm_optimsmall_bfgs_fd(cb_fn_n, &c, x, n, &o, work, wl, &out, &d)
                        : rm_optimsmall_lbfgs(cb_grad, &c, x, n, h, &o, work, wl, &out, &d);
  check_ctx(&c, st, &d);
  return minimum_result(&out, x, n);
}

/* kind: 0 analytic Jacobian, 1 finite-difference Jacobian, 2 weights, 3 robust loss. */
SEXP C_lm(SEXP kind, SEXP residual, SEXP jacobian, SEXP weights, SEXP loss, SEXP fscale, SEXP x0, SEXP mm,
          SEXP opts, SEXP rho) {
  int k = Rf_asInteger(kind);
  ctx_t c = make_ctx(residual, k == 1 ? R_NilValue : jacobian, rho);
  rm_optimsmall_options o = get_options(opts);
  size_t n = 0, m = as_size(mm);
  double *x = copy_real(x0, &n);
  size_t wl = k == 0 || k == 1 ? rm_optimsmall_lm_work_len(m, n) : rm_optimsmall_lm_robust_work_len(m, n);
  double *work = zeros(wl);
  rm_optimsmall_minimum out;
  detail_t d;
  int32_t st;
  if (k == 0) {
    st = rm_optimsmall_levenberg_marquardt(cb_residual, cb_jacobian, &c, x, n, m, &o, work, wl, &out, &d);
  } else if (k == 1) {
    st = rm_optimsmall_levenberg_marquardt_fd(cb_residual, &c, x, n, m, &o, work, wl, &out, &d);
  } else if (k == 2) {
    size_t nw = 0;
    double *w = copy_real(weights, &nw);
    st = rm_optimsmall_levenberg_marquardt_weighted(cb_residual, cb_jacobian, &c, w, nw, x, n, m, &o, work, wl,
                                                    &out, &d);
  } else {
    double l = Rf_asReal(loss);
    if (!R_FINITE(l) || l < 0 || l > 4294967295.0) Rf_error("status -1: loss is not a code");
    st = rm_optimsmall_levenberg_marquardt_robust(cb_residual, cb_jacobian, &c, (uint32_t)l, Rf_asReal(fscale), x,
                                                  n, m, &o, work, wl, &out, &d);
  }
  check_ctx(&c, st, &d);
  return minimum_result(&out, x, n);
}

/* which: 0 forward-difference gradient, 1 Richardson gradient. */
SEXP C_gradient(SEXP which, SEXP f, SEXP x0, SEXP rho) {
  ctx_t c = make_ctx(f, R_NilValue, rho);
  size_t n = 0;
  double *x = copy_real(x0, &n);
  double *g = zeros(n);
  uint32_t ev = 0;
  detail_t d;
  int32_t st = Rf_asInteger(which) == 0 ? rm_optimsmall_gradient_fd(cb_fn_n, &c, x, n, g, n, &ev, &d)
                                        : rm_optimsmall_gradient_richardson(cb_fn_n, &c, x, n, g, n, &ev, &d);
  check_ctx(&c, st, &d);
  const char *names[2] = {"gradient", "evaluations"};
  SEXP v[2];
  v[0] = PROTECT(real_vec(g, n));
  v[1] = PROTECT(Rf_ScalarReal(ev));
  SEXP r = named_list(2, names, v);
  UNPROTECT(2);
  return r;
}

SEXP C_derivative(SEXP f, SEXP x, SEXP rho) {
  ctx_t c = make_ctx(f, R_NilValue, rho);
  double out = NAN;
  uint32_t ev = 0;
  detail_t d;
  int32_t st = rm_optimsmall_derivative_richardson(cb_fn1, &c, Rf_asReal(x), &out, &ev, &d);
  check_ctx(&c, st, &d);
  const char *names[2] = {"value", "evaluations"};
  SEXP v[2];
  v[0] = PROTECT(Rf_ScalarReal(out));
  v[1] = PROTECT(Rf_ScalarReal(ev));
  SEXP r = named_list(2, names, v);
  UNPROTECT(2);
  return r;
}

SEXP C_hessian(SEXP f, SEXP x0, SEXP rho) {
  ctx_t c = make_ctx(f, R_NilValue, rho);
  size_t n = 0;
  double *x = copy_real(x0, &n);
  double *h = zeros(n * n);
  uint32_t ev = 0;
  detail_t d;
  int32_t st = rm_optimsmall_hessian_fd(cb_fn_n, &c, x, n, h, n * n, &ev, &d);
  check_ctx(&c, st, &d);
  const char *names[2] = {"hessian", "evaluations"};
  SEXP v[2];
  v[0] = PROTECT(real_vec(h, n * n));
  v[1] = PROTECT(Rf_ScalarReal(ev));
  SEXP r = named_list(2, names, v);
  UNPROTECT(2);
  return r;
}

/* The Jacobian comes back as a row-major vector of m rows and n columns. */
SEXP C_jacobian(SEXP f, SEXP x0, SEXP r0v, SEXP rho) {
  ctx_t c = make_ctx(f, R_NilValue, rho);
  size_t n = 0, m = 0;
  double *x = copy_real(x0, &n);
  double *r0 = copy_real(r0v, &m);
  double *jac = zeros(m * n);
  double *work = zeros(m);
  uint32_t ev = 0;
  detail_t d;
  int32_t st = rm_optimsmall_jacobian_fd(cb_residual, &c, x, n, r0, m, jac, m * n, work, m, &ev, &d);
  check_ctx(&c, st, &d);
  const char *names[2] = {"jacobian", "evaluations"};
  SEXP v[2];
  v[0] = PROTECT(real_vec(jac, m * n));
  v[1] = PROTECT(Rf_ScalarReal(ev));
  SEXP r = named_list(2, names, v);
  UNPROTECT(2);
  return r;
}

/* Matrix routines. op: 0 factor, 1 inverse, 2 logdet, 3 standard errors, 4 correlation,
 * 5 rank-1 update (second vector v), 6 solve (second vector b). Matrices are row-major vectors. */
SEXP C_matrix(SEXP op, SEXP a, SEXP nn, SEXP second) {
  size_t la = 0, n = as_size(nn), ls = 0;
  double *m = copy_real(a, &la);
  detail_t d;
  int32_t st = 0;
  int o = Rf_asInteger(op);
  const char *names[2] = {"value", "second"};
  SEXP v[2];
  if (o == 0) {
    st = rm_optimsmall_cholesky_factor(m, la, n, &d);
    check(st, &d);
    return real_vec(m, la);
  }
  if (o == 1 || o == 4) {
    double *out = zeros(n * n);
    st = o == 1 ? rm_optimsmall_cholesky_inverse(m, la, n, out, n * n, &d)
                : rm_optimsmall_correlation(m, la, n, out, n * n, &d);
    check(st, &d);
    return real_vec(out, n * n);
  }
  if (o == 2) {
    double out = NAN;
    st = rm_optimsmall_cholesky_logdet(m, la, n, &out, &d);
    check(st, &d);
    return Rf_ScalarReal(out);
  }
  if (o == 3) {
    double *out = zeros(n);
    st = rm_optimsmall_standard_errors(m, la, n, out, n, &d);
    check(st, &d);
    return real_vec(out, n);
  }
  double *s = copy_real(second, &ls);
  if (o == 5) st = rm_optimsmall_cholesky_rank1_update(m, la, n, s, ls, &d);
  else st = rm_optimsmall_cholesky_solve(m, la, n, s, ls, &d);
  check(st, &d);
  v[0] = PROTECT(real_vec(o == 5 ? m : s, o == 5 ? la : ls));
  v[1] = PROTECT(real_vec(s, ls));
  SEXP r = named_list(2, names, v);
  UNPROTECT(2);
  return o == 5 ? r : VECTOR_ELT(r, 0);
}

/* scaled: 1 uses cost. Returns the n by n covariance as a row-major vector. */
SEXP C_covariance(SEXP jac, SEXP mm, SEXP nn, SEXP cost, SEXP scaled) {
  size_t lj = 0, m = as_size(mm), n = as_size(nn);
  double *j = copy_real(jac, &lj);
  double *cov = zeros(n * n);
  double *work = zeros(n * n + n);
  detail_t d;
  int32_t st = Rf_asInteger(scaled)
                   ? rm_optimsmall_covariance(j, lj, m, n, Rf_asReal(cost), cov, n * n, work, n * n + n, &d)
                   : rm_optimsmall_covariance_unscaled(j, lj, m, n, cov, n * n, work, n * n + n, &d);
  check(st, &d);
  return real_vec(cov, n * n);
}

/* NNLS family. kind: 0 nnls, 1 weighted (v1 = sigma), 2 bounded (v1 = lower, v2 = upper), 3 sum (v1 = total).
 * The matrix comes as a flat row-major vector with m and n. Returns list(x, residual_norm, iterations, free_count). */
SEXP C_nnls(SEXP kind, SEXP a, SEXP m, SEXP n, SEXP b, SEXP v1, SEXP v2) {
  size_t la, lb, l1 = 0, l2 = 0;
  size_t mm = as_size(m), nn = as_size(n);
  int k = Rf_asInteger(kind);
  double *pa = copy_real(a, &la);
  double *pb = copy_real(b, &lb);
  double *p1 = (k == 1 || k == 2) ? copy_real(v1, &l1) : NULL;
  double *p2 = (k == 2) ? copy_real(v2, &l2) : NULL;
  size_t wl = rm_optimsmall_nnls_work_len(k == 3 ? mm + 1 : mm, nn);
  double *x = zeros(nn);
  double *work = zeros(wl);
  double rn = 0.0;
  uint32_t it = 0;
  size_t fc = 0;
  detail_t d;
  int32_t st;
  if (k == 0) st = rm_optimsmall_nnls(pa, la, mm, nn, pb, lb, x, nn, work, wl, &rn, &it, &fc, &d);
  else if (k == 1) st = rm_optimsmall_nnls_weighted(pa, la, mm, nn, pb, lb, p1, l1, x, nn, work, wl, &rn, &it, &fc, &d);
  else if (k == 2) st = rm_optimsmall_bounded_least_squares(pa, la, mm, nn, pb, lb, p1, l1, p2, l2, x, nn, work, wl, &rn, &it, &fc, &d);
  else st = rm_optimsmall_nnls_with_sum_constraint(pa, la, mm, nn, pb, lb, Rf_asReal(v1), x, nn, work, wl, &rn, &it, &fc, &d);
  check(st, &d);
  const char *names[4] = {"x", "residual_norm", "iterations", "free_count"};
  SEXP vals[4];
  vals[0] = PROTECT(real_vec(x, nn));
  vals[1] = PROTECT(Rf_ScalarReal(rn));
  vals[2] = PROTECT(Rf_ScalarInteger((int)it));
  vals[3] = PROTECT(Rf_ScalarInteger((int)fc));
  SEXP r = named_list(4, names, vals);
  UNPROTECT(4);
  return r;
}

/* Covariance of the free unknowns: a (flat row-major), m, n, x, residual_norm. Returns n*n row-major. */
SEXP C_nnls_cov(SEXP a, SEXP m, SEXP n, SEXP x, SEXP rn) {
  size_t la, lx;
  size_t mm = as_size(m), nn = as_size(n);
  double *pa = copy_real(a, &la);
  double *px = copy_real(x, &lx);
  double *cov = zeros(nn * nn);
  double *work = zeros(2 * nn * nn);
  detail_t d;
  int32_t st = rm_optimsmall_nnls_covariance(pa, la, mm, nn, px, lx, Rf_asReal(rn), cov, nn * nn, work, 2 * nn * nn, &d);
  check(st, &d);
  return real_vec(cov, nn * nn);
}

SEXP C_nnls_work_len(SEXP m, SEXP n) { return Rf_ScalarReal((double)rm_optimsmall_nnls_work_len(as_size(m), as_size(n))); }

/* Parameters of a curve code; an unknown code gets 4 and the library rejects it. */
static size_t curve_params(uint32_t curve) { return curve == 1 ? 5 : curve == 2 ? 2 : 4; }

/* Calibration curves. op: 0 value, 1 gradient, 2 start, 3 fit, 4 covariance, 5 value_u, 6 inverse,
 * 7 inverse_u, 8 half response, 9 half response u, 10 work length. a, b, c, d carry the inputs of
 * the operation in the order of the C functions; the R wrappers name them. */
SEXP C_curve(SEXP op, SEXP cv, SEXP a, SEXP b, SEXP c, SEXP d, SEXP opts) {
  int o = Rf_asInteger(op);
  uint32_t curve = (uint32_t)Rf_asInteger(cv);
  size_t la = 0, lb = 0, lc = 0, ld = 0;
  detail_t det;
  int32_t st = 0;
  double out = NAN, sd = NAN;
  if (o == 10) return Rf_ScalarReal((double)rm_optimsmall_curve_work_len(curve, as_size(a)));
  double *va = copy_real(a, &la);
  double *vb = b == R_NilValue ? NULL : copy_real(b, &lb);
  double *vc = c == R_NilValue ? NULL : copy_real(c, &lc);
  double *vd = d == R_NilValue ? NULL : copy_real(d, &ld);
  size_t k = curve_params(curve);
  if (o == 0) {
    st = rm_optimsmall_curve_value(curve, va, la, Rf_asReal(b), &out, &det);
    check(st, &det);
    return Rf_ScalarReal(out);
  }
  if (o == 1) {
    double *g = zeros(la);
    st = rm_optimsmall_curve_gradient(curve, va, la, Rf_asReal(b), g, la, &out, &det);
    check(st, &det);
    const char *names[2] = {"value", "gradient"};
    SEXP v[2];
    v[0] = PROTECT(Rf_ScalarReal(out));
    v[1] = PROTECT(real_vec(g, la));
    SEXP r = named_list(2, names, v);
    UNPROTECT(2);
    return r;
  }
  if (o == 2) {
    double *p = zeros(k);
    st = rm_optimsmall_curve_start(curve, va, la, vb, lb, p, k, &det);
    check(st, &det);
    return real_vec(p, k);
  }
  if (o == 3 || o == 4) {
    size_t wl = rm_optimsmall_curve_work_len(curve, la);
    double *work = zeros(wl);
    if (o == 3) {
      rm_optimsmall_options op3 = get_options(opts);
      rm_optimsmall_minimum m;
      memset(&m, 0, sizeof m);
      st = rm_optimsmall_curve_fit(curve, va, la, vb, lb, vc, lc, vd, ld, &op3, work, wl, &m, &det);
      check(st, &det);
      return minimum_result(&m, vd, ld);
    }
    double *cov = zeros(lc * lc);
    st = rm_optimsmall_curve_covariance(curve, va, la, vb, lb, vc, lc, Rf_asReal(d), cov, lc * lc, work, wl, &det);
    check(st, &det);
    return real_vec(cov, lc * lc);
  }
  if (o == 6 || o == 8) {
    st = o == 6 ? rm_optimsmall_curve_inverse(curve, va, la, Rf_asReal(b), &out, &det)
                : rm_optimsmall_curve_half_response(curve, va, la, &out, &det);
    check(st, &det);
    return Rf_ScalarReal(out);
  }
  if (o == 5) st = rm_optimsmall_curve_value_u(curve, va, la, vb, lb, Rf_asReal(c), &out, &sd, &det);
  else if (o == 7) st = rm_optimsmall_curve_inverse_u(curve, va, la, vb, lb, Rf_asReal(c), Rf_asReal(d), &out, &sd, &det);
  else st = rm_optimsmall_curve_half_response_u(curve, va, la, vb, lb, &out, &sd, &det);
  check(st, &det);
  const char *names[2] = {"value", "sd"};
  SEXP v[2];
  v[0] = PROTECT(Rf_ScalarReal(out));
  v[1] = PROTECT(Rf_ScalarReal(sd));
  SEXP r = named_list(2, names, v);
  UNPROTECT(2);
  return r;
}

SEXP C_odr(SEXP kind, SEXP args, SEXP rho);
SEXP C_odr_work_len(SEXP n, SEXP p, SEXP m, SEXP q);

static const R_CallMethodDef calls[] = {
    {"C_odr", (DL_FUNC)&C_odr, 3},
    {"C_odr_work_len", (DL_FUNC)&C_odr_work_len, 4},
    {"C_curve", (DL_FUNC)&C_curve, 7},
    {"C_version", (DL_FUNC)&C_version, 0},
    {"C_options_default", (DL_FUNC)&C_options_default, 0},
    {"C_scalar", (DL_FUNC)&C_scalar, 6},
    {"C_bracket", (DL_FUNC)&C_bracket, 5},
    {"C_simplex", (DL_FUNC)&C_simplex, 7},
    {"C_bfgs", (DL_FUNC)&C_bfgs, 6},
    {"C_lm", (DL_FUNC)&C_lm, 10},
    {"C_gradient", (DL_FUNC)&C_gradient, 4},
    {"C_derivative", (DL_FUNC)&C_derivative, 3},
    {"C_hessian", (DL_FUNC)&C_hessian, 3},
    {"C_jacobian", (DL_FUNC)&C_jacobian, 4},
    {"C_matrix", (DL_FUNC)&C_matrix, 4},
    {"C_covariance", (DL_FUNC)&C_covariance, 5},
    {"C_nnls", (DL_FUNC)&C_nnls, 7},
    {"C_nnls_cov", (DL_FUNC)&C_nnls_cov, 5},
    {"C_nnls_work_len", (DL_FUNC)&C_nnls_work_len, 2},
    {NULL, NULL, 0}};

void R_init_ricemathoptimsmall(DllInfo *dll) {
  R_registerRoutines(dll, NULL, calls, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
