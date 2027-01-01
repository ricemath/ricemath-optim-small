/* R callbacks and caller-owned arrays for the double precision ODR C API. */
#include <R.h>
#include <Rinternals.h>
#include <math.h>
#include <stdint.h>
#include <string.h>
#include "ricemath_optimsmall.h"

typedef struct {
  SEXP model;
  SEXP deriv;
  SEXP rho;
  int failed;
} odr_ctx;

static size_t odr_count(SEXP v) {
  double d = Rf_asReal(v);
  if (!Rf_isNumeric(v) || XLENGTH(v) != 1 || !R_FINITE(d) ||
      d < 0 || d > (double)UINT32_MAX || floor(d) != d)
    Rf_error("status -1: a size must be an integer count");
  return (size_t)d;
}

static double *odr_copy(SEXP v, size_t *len) {
  if (!Rf_isNumeric(v) && !Rf_isLogical(v)) Rf_error("status -1: expected a numeric vector");
  SEXP r = PROTECT(Rf_coerceVector(v, REALSXP));
  *len = (size_t)XLENGTH(r);
  double *out = (double *)R_alloc(*len ? *len : 1, sizeof(double));
  if (*len) memcpy(out, REAL(r), *len * sizeof(double));
  UNPROTECT(1);
  return out;
}

static SEXP odr_vector(const double *v, size_t n) {
  SEXP out = Rf_allocVector(REALSXP, (R_xlen_t)n);
  if (n) memcpy(REAL(out), v, n * sizeof(double));
  return out;
}

static int odr_into(SEXP value, double *out, size_t n) {
  if (!Rf_isNumeric(value) || (size_t)XLENGTH(value) != n) return 0;
  SEXP r = PROTECT(Rf_coerceVector(value, REALSXP));
  if (n) memcpy(out, REAL(r), n * sizeof(double));
  UNPROTECT(1);
  return 1;
}

static void odr_nan(double *out, size_t n) {
  for (size_t i = 0; i < n; i++) out[i] = NAN;
}

static SEXP odr_eval(odr_ctx *c, SEXP fn, const double *x, size_t m,
                     const double *beta, size_t p, int *err) {
  SEXP rx = PROTECT(odr_vector(x, m));
  SEXP rb = PROTECT(odr_vector(beta, p));
  SEXP call = PROTECT(Rf_lang3(fn, rx, rb));
  SEXP result = R_tryEvalSilent(call, c->rho, err);
  UNPROTECT(3);
  return result;
}

static void odr_model(const double *x, size_t m, const double *beta, size_t p,
                      double *out, size_t q, void *ctx) {
  odr_ctx *c = (odr_ctx *)ctx;
  int err = 0;
  SEXP r = PROTECT(odr_eval(c, c->model, x, m, beta, p, &err));
  if (err || !odr_into(r, out, q)) {
    c->failed = 1;
    odr_nan(out, q);
  }
  UNPROTECT(1);
}

static void odr_deriv(const double *x, size_t m, const double *beta, size_t p,
                      double *g, size_t gn, double *xd, size_t xn, void *ctx) {
  odr_ctx *c = (odr_ctx *)ctx;
  int err = 0;
  SEXP r = PROTECT(odr_eval(c, c->deriv, x, m, beta, p, &err));
  if (err || TYPEOF(r) != VECSXP || XLENGTH(r) != 2 ||
      !odr_into(VECTOR_ELT(r, 0), g, gn) || !odr_into(VECTOR_ELT(r, 1), xd, xn)) {
    c->failed = 1;
    odr_nan(g, gn);
    odr_nan(xd, xn);
  }
  UNPROTECT(1);
}

SEXP C_odr_work_len(SEXP n, SEXP p, SEXP m, SEXP q) {
  return Rf_ScalarReal((double)rm_optimsmall_odr_work_len(
      odr_count(n), odr_count(p), odr_count(m), odr_count(q)));
}

SEXP C_odr(SEXP kind, SEXP args, SEXP rho) {
  int k = Rf_asInteger(kind);
  odr_ctx c = {VECTOR_ELT(args, 0), VECTOR_ELT(args, 1), rho, 0};
  if (k != 5 && !Rf_isFunction(c.model)) Rf_error("status -1: model must be a function");
  if (k != 2 && k != 5 && !Rf_isFunction(c.deriv)) Rf_error("status -1: deriv must be a function");
  size_t m = odr_count(VECTOR_ELT(args, 8)), q = odr_count(VECTOR_ELT(args, 9));
  if (k == 5 && odr_count(c.model) == 4) m = 2;
  if (m == 0 || m > 8 || q == 0 || q > 8) Rf_error("status -1: m and q must be in 1 to 8");
  size_t lens[6];
  double *v[6];
  for (int i = 0; i < 5; i++) v[i] = odr_copy(VECTOR_ELT(args, i + 2), &lens[i]);
  v[5] = odr_copy(VECTOR_ELT(args, 10), &lens[5]);
  size_t nx = lens[0], ny = lens[1], nsx = lens[2], nsy = lens[3], p = lens[4];
  if (nx % m != 0 || p == 0 || p > 32) Rf_error("status -1: invalid x or beta length");
  size_t n = nx / m;
  if (n > UINT32_MAX) Rf_error("status -1: too many points");
  size_t no;
  double *o = odr_copy(VECTOR_ELT(args, 7), &no);
  if (no != 7) Rf_error("status -1: options must hold 7 numbers");
  for (size_t i = 5; i < 7; i++)
    if (!R_FINITE(o[i]) || o[i] < 0 || o[i] > (double)UINT32_MAX || floor(o[i]) != o[i])
      Rf_error("status -1: option limits must be integer counts");
  rm_optimsmall_options options = {o[0], o[1], o[2], o[3], o[4], (uint32_t)o[5], (uint32_t)o[6]};
  double *delta = (double *)R_alloc(nx ? nx : 1, sizeof(double));
  double *cov = (double *)R_alloc(p * p, sizeof(double));
  size_t nw = rm_optimsmall_odr_work_len(n, p, m, q);
  double *work = (double *)R_alloc(nw ? nw : 1, sizeof(double));
  rm_optimsmall_odr out;
  rm_optimsmall_error_detail detail;
  int32_t st;
  if (k == 1) {
    st = rm_optimsmall_odr_fit_cov(odr_model, odr_deriv, &c, n, m, q,
        v[0], nx, v[1], ny, v[5], lens[5], v[4], p, delta, nx, cov, p * p,
        &options, work, nw, &out, &detail);
  } else if (k == 2) {
    st = rm_optimsmall_odr_fit_fd(odr_model, &c, n, m, q, v[0], nx, v[1], ny,
        v[2], nsx, v[3], nsy, v[4], p, delta, nx, cov, p * p,
        &options, work, nw, &out, &detail);
  } else if (k == 4) {
    size_t nf, nl, nu;
    double *flags = odr_copy(VECTOR_ELT(args, 11), &nf);
    uint8_t *fixed = (uint8_t *)R_alloc(nf ? nf : 1, sizeof(uint8_t));
    for (size_t i = 0; i < nf; i++) {
      if (flags[i] != 0 && flags[i] != 1) Rf_error("status -1: fixed flags must be 0 or 1");
      fixed[i] = (uint8_t)flags[i];
    }
    double *lower = odr_copy(VECTOR_ELT(args, 12), &nl);
    double *upper = odr_copy(VECTOR_ELT(args, 13), &nu);
    st = rm_optimsmall_odr_fixed(odr_model, odr_deriv, &c, n, m, q,
        v[0], nx, v[1], ny, v[2], nsx, v[3], nsy, fixed, nf, lower, nl, upper, nu,
        v[4], p, delta, nx, cov, p * p, &options, work, nw, &out, &detail);
  } else if (k == 5) {
    size_t model = odr_count(c.model);
    st = rm_optimsmall_odr_fit_model((uint32_t)model, n, v[0], nx, v[1], ny,
        v[2], nsx, v[3], nsy, v[4], p, delta, nx, cov, p * p,
        &options, work, nw, &out, &detail);
  } else {
    st = k == 3
      ? rm_optimsmall_odr_fit_implicit(odr_model, odr_deriv, &c, n, m, q,
          v[0], nx, v[1], ny, v[2], nsx, v[3], nsy, v[4], p, delta, nx, cov, p * p,
          &options, work, nw, &out, &detail)
      : rm_optimsmall_odr_fit(odr_model, odr_deriv, &c, n, m, q,
          v[0], nx, v[1], ny, v[2], nsx, v[3], nsy, v[4], p, delta, nx, cov, p * p,
          &options, work, nw, &out, &detail);
  }
  if (c.failed) Rf_error("status -2: an R function failed or returned a wrong value");
  if (st) Rf_error("status %d (%s): %s %s", (int)st,
                  rm_optimsmall_error_kind_name(st), detail.field, detail.reason);
  SEXP result = PROTECT(Rf_allocVector(VECSXP, 9));
  SEXP names = PROTECT(Rf_allocVector(STRSXP, 9));
  const char *keys[] = {"beta", "delta", "cov", "s", "scale", "dof", "iterations", "evaluations", "stop"};
  for (int i = 0; i < 9; i++) SET_STRING_ELT(names, i, Rf_mkChar(keys[i]));
  SET_VECTOR_ELT(result, 0, odr_vector(v[4], p));
  SET_VECTOR_ELT(result, 1, odr_vector(delta, nx));
  SET_VECTOR_ELT(result, 2, odr_vector(cov, p * p));
  double numbers[] = {out.s, out.scale, (double)out.dof, out.iterations, out.evaluations, out.stop};
  for (int i = 0; i < 6; i++) SET_VECTOR_ELT(result, i + 3, Rf_ScalarReal(numbers[i]));
  Rf_setAttrib(result, R_NamesSymbol, names);
  UNPROTECT(2);
  return result;
}
