/* Replays tests/data/nnls.tsv and tests/data/calibration_curves.tsv through the exported cell adapters. */
#include <stddef.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include "xll_abi.h"
#include "ricemath_optimsmall.h"
#include "docs.h"
enum { capacity = 2048, slots = 8, fields = 10, line_size = 65536 };
typedef XLOPER12 *(WINAPI *Nnls)(XLOPER12 *, double, double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Weighted)(XLOPER12 *, double, double, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Summed)(XLOPER12 *, double, double, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Bounded)(XLOPER12 *, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Inverse)(double, XLOPER12 *, double, double);
typedef XLOPER12 *(WINAPI *InverseU)(double, XLOPER12 *, double, XLOPER12 *, double, double);
typedef XLOPER12 *(WINAPI *ValueU)(double, XLOPER12 *, double, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Start)(double, XLOPER12 *, XLOPER12 *, double, double);
typedef XLOPER12 *(WINAPI *NnlsCov)(XLOPER12 *, double, double, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Version)(void);
typedef XLOPER12 *(WINAPI *Half)(double, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *HalfU)(double, XLOPER12 *, double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Covariance)(double, XLOPER12 *, double, XLOPER12 *, XLOPER12 *, double, double);
typedef XLOPER12 *(WINAPI *Fit)(double, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, XLOPER12 *, double);
static XLOPER12 pool[slots][capacity];
static XLOPER12 handles[slots];
static struct Procs { Nnls nnls; Weighted weighted; Summed summed; Bounded bounded; Inverse inverse; InverseU inverse_u; Half half;
    HalfU half_u; Covariance covariance; Fit fit; Inverse value; Inverse gradient; ValueU value_u; Start start; NnlsCov nnls_cov; Version version; } procs;
static unsigned nnls_rows; static unsigned bounded_rows; static unsigned curve_rows;

static XLOPER12 *fill(size_t slot, const double *values, size_t count) {
    if (count > capacity) { check(0); count = capacity; }
    for (size_t i = 0; i < count; ++i) { pool[slot][i].xltype = xltypeNum; pool[slot][i].val.num = values[i]; }
    handles[slot].xltype = xltypeMulti; handles[slot].val.array.lparray = pool[slot];
    handles[slot].val.array.rows = 1; handles[slot].val.array.columns = (int32_t)count; return &handles[slot];
}
static int is_error(const XLOPER12 *value) { return value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum; }
static size_t columns(const XLOPER12 *value) {
    if (value == NULL) { return 0; }
    if (value->xltype == xltypeNum) { return 1; }
    return value->xltype == xltypeMulti && value->val.array.rows == 1 ? (size_t)value->val.array.columns : 0;
}
static double cell(const XLOPER12 *value, size_t index) {
    if (index >= columns(value)) { return (double)NAN; }
    const XLOPER12 *item = value->xltype == xltypeMulti ? &value->val.array.lparray[index] : value;
    return item->xltype == xltypeNum ? item->val.num : (double)NAN;
}
static int near_to(double got, double want, double relative, double floor_value) { return fabs(got - want) <= relative * fabs(want) + floor_value; }
static int identical(double got, double want) { return (got <= want && got >= want) || (isnan(got) && isnan(want)); }
static int same(const XLOPER12 *value, const double *expected, size_t count) {
    if (columns(value) != count) { return 0; }
    for (size_t i = 0; i < count; ++i) { if (!identical(cell(value, i), expected[i])) { return 0; } }
    return 1;
}
static size_t numbers(const char *text, double *out) {
    size_t count = 0; const char *at = text;
    if (text[0] == '\0' || strcmp(text, "-") == 0) { return 0; }
    while (count < capacity) {
        char *end = NULL; out[count++] = strtod(at, &end);
        if (end == at) { check(0); break; }
        if (*end != ',') { break; }
        at = end + 1;
    }
    return count;
}
static size_t split(char *line, char **parts) {
    size_t count = 0; char *at = line; char *eol = strpbrk(line, "\r\n"); if (eol != NULL) { *eol = '\0'; }
    while (count < fields) {
        parts[count++] = at; char *tab = strchr(at, '\t');
        if (tab == NULL) { break; }
        *tab = '\0'; at = tab + 1;
    }
    return count;
}
static double a[capacity]; static double b[capacity]; static double want[capacity]; static double lower[capacity];
static double upper[capacity]; static double sigma[capacity]; static double values[capacity]; static double work[capacity * 4];
static char line[line_size];

static void nnls_row(char **f) {
    size_t m = strtoul(f[2], NULL, 10); size_t n = strtoul(f[3], NULL, 10);
    size_t na = numbers(f[4], a); size_t nb = numbers(f[5], b); size_t nx = numbers(f[7], want);
    double want_norm = strtod(f[9], NULL);
    if (m * n > capacity || n > 64 || nx != n || na != m * n || nb != m) { check(0); return; }
    const XLOPER12 *answer = procs.nnls(fill(0, a, na), (double)m, (double)n, fill(1, b, nb));
    double scale = 0; double largest = 1; double rhs = 1;
    for (size_t j = 0; j < n; ++j) {
        double sum = 0; for (size_t i = 0; i < m; ++i) { sum += fabs(a[i * n + j]); }
        scale = fmax(scale, sum); largest = fmax(largest, fabs(want[j]));
    }
    for (size_t i = 0; i < m; ++i) { rhs = fmax(rhs, fabs(b[i])); }
    scale *= rhs;
    check(columns(answer) == n + 1);
    for (size_t j = 0; j < n; ++j) { check(fabs(cell(answer, j) - want[j]) <= 1e-10 * (fabs(want[j]) + 1e-10 * largest)); }
    check(fabs(cell(answer, n) - want_norm) <= 1e-10 * want_norm + 1e-13 * scale);
    size_t length = rm_optimsmall_nnls_work_len(m, n); double norm = 0; uint32_t passes = 0; size_t free_count = 0;
    for (size_t i = 0; i < m; ++i) { sigma[i] = 1.0 + (double)(i % 3); }
    check(rm_optimsmall_nnls_weighted(a, na, m, n, b, nb, sigma, m, values, n, work, length, &norm, &passes, &free_count, NULL) == 0);
    values[n] = norm;
    check(same(procs.weighted(fill(0, a, na), (double)m, (double)n, fill(1, b, nb), fill(2, sigma, m)), values, n + 1));
    length = rm_optimsmall_nnls_work_len(m + 1, n);
    check(rm_optimsmall_nnls_with_sum_constraint(a, na, m, n, b, nb, 2.0, values, n, work, length, &norm, &passes, &free_count, NULL) == 0);
    values[n] = norm; double total = 0; for (size_t j = 0; j < n; ++j) { total += values[j]; }
    check(fabs(total - 2.0) < 1e-6);
    check(same(procs.summed(fill(0, a, na), (double)m, (double)n, fill(1, b, nb), 2.0), values, n + 1));
    length = rm_optimsmall_nnls_work_len(m, n);
    int32_t cov_status = rm_optimsmall_nnls_covariance(a, na, m, n, want, n, want_norm, values, n * n, work, length, NULL);
    const XLOPER12 *cov = procs.nnls_cov(fill(0, a, na), (double)m, (double)n, fill(1, want, n), want_norm);
    check(cov_status == 0 ? same(cov, values, n * n) : cov->xltype == xltypeErr);
    ++nnls_rows;
}
static void bounded_row(char **f) {
    size_t m = strtoul(f[2], NULL, 10); size_t n = strtoul(f[3], NULL, 10);
    size_t na = numbers(f[4], a); size_t nb = numbers(f[5], b); size_t nx = numbers(f[7], want);
    char *semicolon = strchr(f[6], ';'); double want_norm = strtod(f[9], NULL);
    if (semicolon == NULL || m * n > capacity || n > 64 || nx != n || na != m * n || nb != m) { check(0); return; }
    *semicolon = '\0'; size_t nl = numbers(f[6], lower); size_t nu = numbers(semicolon + 1, upper);
    check(nl == n && nu == n);
    const XLOPER12 *answer = procs.bounded(fill(0, a, na), (double)m, (double)n, fill(1, b, nb), fill(2, lower, nl), fill(3, upper, nu));
    check(columns(answer) == n + 1);
    for (size_t j = 0; j < n; ++j) { check(fabs(cell(answer, j) - want[j]) <= 1e-9 * (1.0 + fabs(want[j]))); }
    check(near_to(cell(answer, n), want_norm, 1e-9, 1e-12));
    size_t length = rm_optimsmall_nnls_work_len(m, n); double norm = 0; uint32_t passes = 0; size_t free_count = 0;
    check(rm_optimsmall_bounded_least_squares(a, na, m, n, b, nb, lower, n, upper, n, values, n, work, length, &norm, &passes, &free_count, NULL) == 0);
    values[n] = norm; check(same(answer, values, n + 1));
    ++bounded_rows;
}
static double cp[capacity]; static double cxs[capacity]; static double cys[capacity]; static double cws[capacity]; static double ccov[capacity]; static double cextra[capacity];
static size_t cnp; static size_t cnx; static size_t cny; static size_t cnw; static size_t cnc; static size_t cne; static size_t cnr;
static int curve_inverse_case(double c) {
    const XLOPER12 *answer = procs.inverse(c, fill(0, cp, cnp), (double)cnp, cys[0]); check(near_to(cell(answer, 0), want[0], 1e-9, 0)); return 1;
}
static int curve_inverse_u_case(double c) {
    const XLOPER12 *answer = procs.inverse_u(c, fill(0, cp, cnp), (double)cnp, fill(1, ccov, cnc), cys[0], cextra[0]);
    check(columns(answer) == 3 && near_to(cell(answer, 0), want[0], 1e-9, 0) && near_to(cell(answer, 1), want[1], 1e-7, 0));
    check(answer->xltype == xltypeMulti && answer->val.array.lparray[2].xltype == xltypeStr); return 1;
}
static int curve_half_case(double c, int uncertain) {
    if (uncertain == 0) { const XLOPER12 *answer = procs.half(c, fill(0, cp, cnp), (double)cnp); check(near_to(cell(answer, 0), want[0], 1e-10, 0)); return 1; }
    const XLOPER12 *answer = procs.half_u(c, fill(0, cp, cnp), (double)cnp, fill(1, ccov, cnc));
    check(columns(answer) == 3 && near_to(cell(answer, 0), want[0], 1e-10, 0) && near_to(cell(answer, 1), want[1], 1e-7, 0)); return 1;
}
static int curve_fit_case(uint32_t code) {
    static double start[64]; double c = (double)code;
    memset(start, 0, sizeof(start));
    check(rm_optimsmall_curve_start(code, cxs, cnx, cys, cny, start, cnp, NULL) == 0);
    check(same(procs.start(c, fill(0, cxs, cnx), fill(1, cys, cny), (double)cnx, (double)cnp), start, cnp));
    const XLOPER12 *answer = procs.fit(c, fill(0, cxs, cnx), fill(1, cys, cny), fill(2, cws, cnw), (double)cnx, fill(3, start, cnp), (double)cnp);
    check(columns(answer) == cnp + 1);
    for (size_t j = 0; j < cnp && j < cnr; ++j) { check(near_to(cell(answer, j), want[j], 1e-6, 1e-6)); }
    for (size_t j = 0; j < cnp; ++j) { start[j] = cell(answer, j); }
    double cost = cell(answer, cnp); size_t length = rm_optimsmall_curve_work_len(code, cnx);
    if (length > (size_t)capacity * 4u) { check(0); return 0; }
    int32_t status = rm_optimsmall_curve_covariance(code, cxs, cnx, cws, cnw, start, cnp, cost, values, cnp * cnp, work, length, NULL);
    const XLOPER12 *covariance = procs.covariance(c, fill(0, cxs, cnx), (double)cnx, fill(1, cws, cnw), fill(2, start, cnp), (double)cnp, cost);
    check(status == 0 ? same(covariance, values, cnp * cnp) : is_error(covariance)); return 1;
}
static uint32_t curve_code(const char *name) {
    if (strcmp(name, "logistic4") == 0) { return 0u; }
    return strcmp(name, "logistic5") == 0 ? 1u : 2u;
}
static int curve_value_case(double c, int uncertain) {
    if (uncertain != 0) {
        const XLOPER12 *answer = procs.value_u(c, fill(0, cp, cnp), (double)cnp, fill(1, ccov, cnc), cxs[0]);
        check(columns(answer) == 3 && near_to(cell(answer, 0), want[0], 1e-9, 1e-12) && near_to(cell(answer, 1), want[1], 1e-7, 1e-12));
        check(answer->xltype == xltypeMulti && answer->val.array.lparray[2].xltype == xltypeStr); return 1;
    }
    check(near_to(cell(procs.value(c, fill(0, cp, cnp), (double)cnp, cxs[0]), 0), want[0], 1e-9, 1e-12));
    const XLOPER12 *answer = procs.gradient(c, fill(0, cp, cnp), (double)cnp, cxs[0]);
    check(columns(answer) == cnr);
    check(same(&handles[0], cp, cnp));
    for (size_t j = 0; j < cnr; ++j) { check(near_to(cell(answer, j), want[j], 1e-9, 1e-12)); }
    return 1;
}
static int curve_dispatch(const char *kind, uint32_t code) {
    double c = (double)code;
    if (strcmp(kind, "value") == 0 && cnx > 0) { return curve_value_case(c, 0); }
    if (strcmp(kind, "value_u") == 0 && cnx > 0) { return curve_value_case(c, 1); }
    if (strcmp(kind, "inverse") == 0 && cny > 0) { return curve_inverse_case(c); }
    if (strcmp(kind, "inverse_u") == 0 && cny > 0 && cne > 0) { return curve_inverse_u_case(c); }
    if (strcmp(kind, "half") == 0) { return curve_half_case(c, 0); }
    if (strcmp(kind, "half_u") == 0) { return curve_half_case(c, 1); }
    if (strcmp(kind, "fit_exact") == 0) { return curve_fit_case(code); }
    return 0;
}
static void curve_row(char **f) {
    if (strcmp(f[0], "no_curve") == 0) { return; }
    uint32_t code = curve_code(f[1]);
    cnp = numbers(f[2], cp); cnx = numbers(f[3], cxs); cny = numbers(f[4], cys); cnw = numbers(f[5], cws);
    cnc = numbers(f[6], ccov); cne = numbers(f[7], cextra); cnr = numbers(f[8], want);
    if (cnp > 32 || cnr == 0) { check(0); return; }
    if (curve_dispatch(f[0], code) != 0) { ++curve_rows; }
}
static void replay_file(const char *path, int curves) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { printf("Missing reference data %s\n", path); check(0); return; }
    while (fgets(line, line_size, file) != NULL) {
        char *f[fields];
        if (line[0] == '#' || line[0] == '\n' || line[0] == '\r') { continue; }
        size_t count = split(line, f);
        if (count < 9 || strcmp(f[0], "kind") == 0) { continue; }
        if (curves != 0) { curve_row(f); }
        else if (count == 10 && strcmp(f[0], "nnls") == 0) { nnls_row(f); }
        else if (count == 10 && strcmp(f[0], "bounded") == 0) { bounded_row(f); }
    }
    check(ferror(file) == 0); check(fclose(file) == 0);
}
static void invalid_inputs(void) {
    static const double one[] = {1, 0, 0, 1}; static const double rhs[] = {1, 1}; static const double bad[] = {-1, 1};
    static const double low[] = {2, 0}; static const double high[] = {1, 1}; static const double curve_p[] = {0.05, 1.3, 0.9, 3.2};
    XLOPER12 *a_range = fill(0, one, 4); XLOPER12 *b_range = fill(1, rhs, 2);
    check(is_error(procs.nnls_cov(a_range, 0, 2, b_range, 1)));
    check(is_error(procs.nnls_cov(a_range, 2, 65, b_range, 1)));
    check(is_error(procs.value(9, fill(4, curve_p, 4), 4, 1)));
    check(is_error(procs.gradient(0, fill(4, curve_p, 4), 3.5, 1)));
    check(is_error(procs.value_u(0, fill(4, curve_p, 4), 4, fill(5, one, 4), 1)));
    check(is_error(procs.start(0, a_range, b_range, 0, 4)));
    check(is_error(procs.start(9, a_range, b_range, 2, 4)));
    check(is_error(procs.start(0, a_range, b_range, 3, 4)));
    check(is_error(procs.value(0, NULL, 4, 1)));
    check(is_error(procs.value(0, fill(4, curve_p, 4), 4, (double)NAN)));
    check(is_error(procs.gradient(0, fill(4, curve_p, 4), 33, 1)));
    check(is_error(procs.nnls_cov(a_range, 2, 2, b_range, -1)));
    check(is_error(procs.nnls_cov(a_range, 2, 2.5, b_range, 1)));
    check(is_error(procs.nnls_cov(NULL, 2, 2, b_range, 1)));
    check(is_error(procs.nnls(a_range, 0, 2, b_range)));
    check(is_error(procs.weighted(a_range, 2, 2, b_range, fill(2, bad, 2))));
    check(is_error(procs.summed(a_range, 2, 2, b_range, -1)));
    check(is_error(procs.bounded(a_range, 2, 2, b_range, fill(2, low, 2), fill(3, high, 2))));
    check(is_error(procs.inverse(9, fill(4, curve_p, 4), 4, 1.0)));
    check(is_error(procs.half(9, fill(4, curve_p, 4), 4)));
    check(is_error(procs.inverse_u(9, fill(4, curve_p, 4), 4, fill(5, one, 4), 1.0, 0.1)));
    check(is_error(procs.half_u(9, fill(4, curve_p, 4), 4, fill(5, one, 4))));
    check(is_error(procs.covariance(9, fill(0, one, 2), 2, fill(1, rhs, 2), fill(2, curve_p, 4), 4, 1.0)));
    check(is_error(procs.fit(9, fill(0, one, 2), fill(1, rhs, 2), fill(2, rhs, 2), 2, fill(3, curve_p, 4), 4)));
}
static void bind(HMODULE module) {
    static const char *const exports[] = {"xll_nnls", "xll_nnls_weighted", "xll_nnls_with_sum_constraint", "xll_bounded_least_squares",
        "xll_curve_inverse", "xll_curve_inverse_u", "xll_curve_half_response", "xll_curve_half_response_u", "xll_curve_covariance", "xll_curve_fit", "xll_curve_value", "xll_curve_gradient", "xll_curve_value_u", "xll_curve_start", "xll_nnls_covariance", "xll_version"};
    FARPROC found[16];
    for (size_t i = 0; i < 16; ++i) { found[i] = GetProcAddress(module, exports[i]); if (found[i] == NULL) { printf("Missing UDF %s\n", exports[i]); check(0); } }
    memcpy((void *)&procs.nnls, (const void *)&found[0], sizeof(FARPROC)); memcpy((void *)&procs.weighted, (const void *)&found[1], sizeof(FARPROC));
    memcpy((void *)&procs.summed, (const void *)&found[2], sizeof(FARPROC)); memcpy((void *)&procs.bounded, (const void *)&found[3], sizeof(FARPROC));
    memcpy((void *)&procs.inverse, (const void *)&found[4], sizeof(FARPROC)); memcpy((void *)&procs.inverse_u, (const void *)&found[5], sizeof(FARPROC));
    memcpy((void *)&procs.half, (const void *)&found[6], sizeof(FARPROC)); memcpy((void *)&procs.half_u, (const void *)&found[7], sizeof(FARPROC));
    memcpy((void *)&procs.covariance, (const void *)&found[8], sizeof(FARPROC)); memcpy((void *)&procs.fit, (const void *)&found[9], sizeof(FARPROC));
    memcpy((void *)&procs.value, (const void *)&found[10], sizeof(FARPROC));
    memcpy((void *)&procs.gradient, (const void *)&found[11], sizeof(FARPROC));
    memcpy((void *)&procs.value_u, (const void *)&found[12], sizeof(FARPROC));
    memcpy((void *)&procs.start, (const void *)&found[13], sizeof(FARPROC));
    memcpy((void *)&procs.nnls_cov, (const void *)&found[14], sizeof(FARPROC));
    memcpy((void *)&procs.version, (const void *)&found[15], sizeof(FARPROC));
}
typedef XLOPER12 *(WINAPI *OdrModel)(double, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, XLOPER12 *, double);
/* The york case of tests/data/odr.tsv through the fixed line model, with the tolerance 1e-6 of the Rust test. */
static void odr_check(HMODULE module, const char *path) {
    static double yx[capacity]; static double yy[capacity]; static double ysx[capacity]; static double ysy[capacity];
    static double ystart[capacity]; static double ybeta[capacity]; static double ys[capacity];
    size_t nx = 0; size_t nb = 0; OdrModel odr = NULL; FARPROC proc = GetProcAddress(module, "xll_odr_fit_model");
    if (proc == NULL) { printf("Missing UDF xll_odr_fit_model\n"); check(0); return; }
    memcpy((void *)&odr, (const void *)&proc, sizeof(proc));
    FILE *file = fopen(path, "r");
    if (file == NULL) { printf("Missing reference data %s\n", path); check(0); return; }
    while (fgets(line, line_size, file) != NULL) {
        char *f[fields];
        if (line[0] == '#' || split(line, f) < 3 || strcmp(f[0], "york") != 0) { continue; }
        if (strcmp(f[1], "x") == 0) { nx = numbers(f[2], yx); }
        else if (strcmp(f[1], "y") == 0) { numbers(f[2], yy); }
        else if (strcmp(f[1], "sx") == 0) { numbers(f[2], ysx); }
        else if (strcmp(f[1], "sy") == 0) { numbers(f[2], ysy); }
        else if (strcmp(f[1], "start") == 0) { numbers(f[2], ystart); }
        else if (strcmp(f[1], "beta") == 0) { nb = numbers(f[2], ybeta); }
        else if (strcmp(f[1], "s") == 0) { numbers(f[2], ys); }
    }
    check(ferror(file) == 0); check(fclose(file) == 0);
    check(nx == 10 && nb == 2);
    if (nx != 10 || nb != 2) { return; }
    const XLOPER12 *answer = odr(0, fill(0, yx, nx), fill(1, yy, nx), fill(2, ysx, nx), fill(3, ysy, nx), (double)nx, fill(4, ystart, 2), 2);
    check(columns(answer) == 3);
    check(near_to(cell(answer, 0), ybeta[0], 1e-6, 0) && near_to(cell(answer, 1), ybeta[1], 1e-6, 0) && near_to(cell(answer, 2), ys[0], 1e-6, 0));
    check(is_error(odr(9, fill(0, yx, nx), fill(1, yy, nx), fill(2, ysx, nx), fill(3, ysy, nx), (double)nx, fill(4, ystart, 2), 2)));
    check(is_error(odr(0, fill(0, yx, nx), fill(1, yy, nx), fill(2, ysx, nx), fill(3, ysy, nx), 0, fill(4, ystart, 2), 2)));
}
void reference_check(HMODULE module, const char *nnls_path, const char *curves_path) {
    bind(module);
    if (procs.nnls == NULL || procs.weighted == NULL || procs.summed == NULL || procs.bounded == NULL || procs.inverse == NULL ||
        procs.inverse_u == NULL || procs.half == NULL || procs.half_u == NULL || procs.covariance == NULL || procs.fit == NULL) { return; }
    if (procs.value == NULL || procs.gradient == NULL || procs.value_u == NULL || procs.start == NULL || procs.nnls_cov == NULL || procs.version == NULL) { return; }
    const XLOPER12 *version = procs.version(); const char *expected_version = rm_optimsmall_version();
    check(version != NULL && version->xltype == xltypeStr && version->val.str[0] == strlen(expected_version));
    if (version != NULL && version->xltype == xltypeStr) {
        for (size_t i = 0; i < strlen(expected_version); ++i) { check(version->val.str[i + 1] == (unsigned char)expected_version[i]); }
    }
    invalid_inputs(); replay_file(nnls_path, 0); replay_file(curves_path, 1);
    check(nnls_rows == 80 && bounded_rows == 363 && curve_rows == 102);
    char odr_path[512]; size_t path_length = strlen(nnls_path);
    if (path_length >= 8 && path_length < sizeof(odr_path) - 8) {
        memcpy(odr_path, nnls_path, path_length - 8); memcpy(odr_path + path_length - 8, "odr.tsv", 8); odr_check(module, odr_path);
    } else { check(0); }
    printf("XLL reference replay: %u nnls rows, %u bounded rows, %u curve rows\n", nnls_rows, bounded_rows, curve_rows);
}
