/* Native cell adapters over the C library; Excel owns all coerced arguments. */
/* Keep stddef.h before Windows headers so include-cleaner sees the size_t provider. */
#include <stddef.h>
#include <minwindef.h>
#include <winnt.h>
#include <heapapi.h>
#include <libloaderapi.h>
#include <stdint.h>
#include <math.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_optimsmall.h"
typedef int (WINAPI *Callback)(int, int, XLOPER12 **, XLOPER12 *);
static Callback callback;
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 *output;
static int Excel12v(int fn, XLOPER12 *out, int count, XLOPER12 **args) { return callback == NULL ? 1 : callback(fn, count, args, out); }
static XLOPER12 *error(int code) { result.xltype = xltypeErr; result.val.err = code; return &result; }
static void release(void *memory) { if (memory != NULL) { (void)HeapFree(GetProcessHeap(), 0, memory); } }
static double *range(XLOPER12 *input, size_t needed) {
    XLOPER12 multi = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || Excel12v(xlCoerce, &multi, 2, args) != xlretSuccess) { return NULL; }
    double *values = NULL;
    if (multi.xltype == xltypeMulti && multi.val.array.rows > 0 && multi.val.array.columns > 0 && multi.val.array.lparray != NULL) {
        size_t count = (size_t)multi.val.array.rows * (size_t)multi.val.array.columns;
        if (count >= needed && needed <= SIZE_MAX / sizeof(double)) { values = HeapAlloc(GetProcessHeap(), 0, needed * sizeof(double)); }
        for (size_t i = 0; values != NULL && i < needed; ++i) {
            if (i >= count || multi.val.array.lparray[i].xltype != xltypeNum) { release(values); values = NULL; break; }
            values[i] = multi.val.array.lparray[i].val.num;
        }
    }
    XLOPER12 *free_args[] = {&multi}; (void)Excel12v(xlFree, NULL, 1, free_args); return values;
}
static XLOPER12 *finish(int32_t status, const double *values, size_t count, int scalar) {
    if (status != 0) {
        int32_t kind = rm_optimsmall_error_kind(status);
        return error(kind == RM_OPTIMSMALL_INVALID_INPUT || kind == RM_OPTIMSMALL_NON_FINITE_VALUE ? xlerrNum : xlerrValue);
    }
    if (scalar != 0) { result.xltype = xltypeNum; result.val.num = values[0]; return &result; }
    release(output); output = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, count * sizeof(*output));
    if (output == NULL) { return error(xlerrValue); }
    for (size_t i = 0; i < count; ++i) { output[i].xltype = xltypeNum; output[i].val.num = values[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = output;
    result.val.array.rows = 1; result.val.array.columns = (int32_t)count; return &result;
}
static XLOPER12 text(const char *source, XCHAR *storage) {
    size_t length = strlen(source); if (length > 255) { length = 255; }
    storage[0] = (XCHAR)length;
    for (size_t i = 0; i < length; ++i) { storage[i + 1] = (unsigned char)source[i]; }
    XLOPER12 value = {.val.str = storage, .xltype = xltypeStr}; return value;
}
static int whole(double value, double limit) { return value >= 1 && value <= limit && floor(value) == value; }
static double *buffer(size_t count) { return HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, (count == 0 ? 1 : count) * sizeof(double)); }
enum Nnls { nnls_plain, nnls_weighted, nnls_summed, nnls_bounded };
/* Least squares with bounds on the unknowns: one row of n unknowns, then the residual norm. */
static XLOPER12 *nnls_result(enum Nnls kind, XLOPER12 *a, double rows, double columns, XLOPER12 *b, XLOPER12 *extra, XLOPER12 *upper, double total) {
    if (!whole(rows, 32767) || !whole(columns, 64)) { return error(xlerrNum); }
    size_t m = (size_t)rows; size_t n = (size_t)columns;
    size_t length = rm_optimsmall_nnls_work_len(kind == nnls_summed ? m + 1 : m, n);
    double *matrix = range(a, m * n); double *rhs = range(b, m); double *second = NULL; double *third = NULL;
    if (kind == nnls_weighted) { second = range(extra, m); }
    if (kind == nnls_bounded) { second = range(extra, n); third = range(upper, n); }
    double *values = buffer(n + 1); double *work = buffer(length);
    int ready = matrix != NULL && rhs != NULL && values != NULL && work != NULL;
    if (kind == nnls_weighted || kind == nnls_bounded) { ready = ready && second != NULL; }
    if (kind == nnls_bounded) { ready = ready && third != NULL; }
    XLOPER12 *answer = NULL;
    if (ready) {
        double norm = 0; uint32_t passes = 0; size_t free_count = 0; int32_t status = 0;
        switch (kind) {
            case nnls_plain: status = rm_optimsmall_nnls(matrix, m * n, m, n, rhs, m, values, n, work, length, &norm, &passes, &free_count, NULL); break;
            case nnls_weighted: status = rm_optimsmall_nnls_weighted(matrix, m * n, m, n, rhs, m, second, m, values, n, work, length, &norm, &passes, &free_count, NULL); break;
            case nnls_summed: status = rm_optimsmall_nnls_with_sum_constraint(matrix, m * n, m, n, rhs, m, total, values, n, work, length, &norm, &passes, &free_count, NULL); break;
            case nnls_bounded: status = rm_optimsmall_bounded_least_squares(matrix, m * n, m, n, rhs, m, second, n, third, n, values, n, work, length, &norm, &passes, &free_count, NULL); break;
        }
        values[n] = norm; answer = finish(status, values, n + 1, 0);
    } else { answer = error(xlerrNum); }
    release(work); release(values); release(third); release(second); release(rhs); release(matrix); return answer;
}
static int curve_code(double value) { return value >= 0 && value <= UINT32_MAX && floor(value) == value; }
static XLOPER12 *finish_uncertain(int32_t status, double value, double deviation) {
    static _Thread_local XCHAR note[256];
    if (status != 0) { return finish(status, NULL, 0, 0); }
    release(output); output = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, 3 * sizeof(*output));
    if (output == NULL) { return error(xlerrValue); }
    output[0].xltype = xltypeNum; output[0].val.num = value; output[1].xltype = xltypeNum; output[1].val.num = deviation;
    output[2] = text("first-order propagation of the parameter covariance", note);
    result.xltype = xltypeMulti; result.val.array.lparray = output; result.val.array.rows = 1; result.val.array.columns = 3; return &result;
}
enum Curve { curve_inverse, curve_inverse_u, curve_half, curve_half_u };
static XLOPER12 *curve_scalar(enum Curve kind, double curve, XLOPER12 *p, double count, XLOPER12 *cov, double y, double sigma_y) {
    if (!curve_code(curve) || !whole(count, 32)) { return error(xlerrNum); }
    size_t n = (size_t)count; uint32_t code = (uint32_t)curve;
    double *params = range(p, n); double *matrix = kind == curve_inverse_u || kind == curve_half_u ? range(cov, n * n) : NULL;
    if (params == NULL || ((kind == curve_inverse_u || kind == curve_half_u) && matrix == NULL)) { release(params); release(matrix); return error(xlerrNum); }
    double value = 0; double deviation = 0; int32_t status = 0;
    switch (kind) {
        case curve_inverse: status = rm_optimsmall_curve_inverse(code, params, n, y, &value, NULL); break;
        case curve_inverse_u: status = rm_optimsmall_curve_inverse_u(code, params, n, matrix, n * n, y, sigma_y, &value, &deviation, NULL); break;
        case curve_half: status = rm_optimsmall_curve_half_response(code, params, n, &value, NULL); break;
        case curve_half_u: status = rm_optimsmall_curve_half_response_u(code, params, n, matrix, n * n, &value, &deviation, NULL); break;
    }
    XLOPER12 *answer = kind == curve_inverse || kind == curve_half ? finish(status, &value, 1, 1) : finish_uncertain(status, value, deviation);
    release(matrix); release(params); return answer;
}
/* Covariance of fitted parameters (n*n entries in one row), from the points x, the weights and the cost. */
static XLOPER12 *curve_covariance_result(double curve, XLOPER12 *x, double points, XLOPER12 *weights, XLOPER12 *p, double count, double cost) {
    if (!curve_code(curve) || !whole(points, 32767) || !whole(count, 32)) { return error(xlerrNum); }
    size_t m = (size_t)points; size_t n = (size_t)count; uint32_t code = (uint32_t)curve;
    size_t length = rm_optimsmall_curve_work_len(code, m);
    double *xs = range(x, m); double *ws = range(weights, m); double *params = range(p, n);
    double *matrix = buffer(n * n); double *work = buffer(length);
    XLOPER12 *answer = NULL;
    if (xs != NULL && ws != NULL && params != NULL && matrix != NULL && work != NULL) {
        int32_t status = rm_optimsmall_curve_covariance(code, xs, m, ws, m, params, n, cost, matrix, n * n, work, length, NULL);
        answer = finish(status, matrix, n * n, 0);
    } else { answer = error(xlerrNum); }
    release(work); release(matrix); release(params); release(ws); release(xs); return answer;
}
/* Curve fit from start values: one row of n fitted parameters, then the cost. */
static XLOPER12 *curve_fit_result(double curve, XLOPER12 *x, XLOPER12 *y, XLOPER12 *weights, double points, XLOPER12 *start, double count) {
    if (!curve_code(curve) || !whole(points, 32767) || !whole(count, 32)) { return error(xlerrNum); }
    size_t m = (size_t)points; size_t n = (size_t)count; uint32_t code = (uint32_t)curve;
    size_t length = rm_optimsmall_curve_work_len(code, m);
    double *xs = range(x, m); double *ys = range(y, m); double *ws = range(weights, m); double *params = range(start, n);
    double *values = buffer(n + 1); double *work = buffer(length);
    XLOPER12 *answer = NULL;
    rm_optimsmall_options options; rm_optimsmall_minimum minimum = {0};
    if (xs != NULL && ys != NULL && ws != NULL && params != NULL && values != NULL && work != NULL && rm_optimsmall_options_default(&options, NULL) == 0) {
        int32_t status = rm_optimsmall_curve_fit(code, xs, m, ys, m, ws, m, params, n, &options, work, length, &minimum, NULL);
        memcpy(values, params, n * sizeof(double)); values[n] = minimum.value;
        answer = finish(status, values, n + 1, 0);
    } else { answer = error(xlerrNum); }
    release(work); release(values); release(params); release(ws); release(ys); release(xs); return answer;
}
/* Fit with errors in x and y for a fixed model: one row of the fitted parameters, then the sum of squares. */
static XLOPER12 *odr_fit_result(double model, XLOPER12 *x, XLOPER12 *y, XLOPER12 *sigma_x, XLOPER12 *sigma_y, double points, XLOPER12 *start, double count) {
    if (!(model >= 0 && model <= 4 && floor(model) == model) || !whole(points, 32767) || !whole(count, 6)) { return error(xlerrNum); }
    size_t n = (size_t)points; size_t p = (size_t)count; uint32_t code = (uint32_t)model;
    size_t length = rm_optimsmall_odr_work_len(n, p, 1, 1);
    double *xs = range(x, n); double *ys = range(y, n); double *sx = range(sigma_x, n); double *sy = range(sigma_y, n);
    double *params = range(start, p); double *values = buffer(p + 1); double *delta = buffer(n); double *cov = buffer(p * p); double *work = buffer(length);
    XLOPER12 *answer = NULL;
    rm_optimsmall_options options; rm_optimsmall_odr fit = {0};
    if (xs != NULL && ys != NULL && sx != NULL && sy != NULL && params != NULL && values != NULL && delta != NULL && cov != NULL && work != NULL && rm_optimsmall_options_default(&options, NULL) == 0) {
        int32_t status = rm_optimsmall_odr_fit_model(code, n, xs, n, ys, n, sx, n, sy, n, params, p, delta, n, cov, p * p, &options, work, length, &fit, NULL);
        memcpy(values, params, p * sizeof(double)); values[p] = fit.s;
        answer = finish(status, values, p + 1, 0);
    } else { answer = error(xlerrNum); }
    release(work); release(cov); release(delta); release(values); release(params); release(sy); release(sx); release(ys); release(xs); return answer;
}
/* Forward curve operations return a signal, a signal plus gradient, or an uncertain signal. */
enum CurveForward { forward_value, forward_gradient, forward_uncertain };
static XLOPER12 *curve_forward(enum CurveForward kind, double curve, XLOPER12 *p, double count, XLOPER12 *cov, double x) {
    if (!curve_code(curve) || !whole(count, 32)) { return error(xlerrNum); }
    size_t n = (size_t)count; uint32_t code = (uint32_t)curve;
    double *params = range(p, n); double *matrix = kind == forward_uncertain ? range(cov, n * n) : NULL;
    if (params == NULL || (kind == forward_uncertain && matrix == NULL)) { release(matrix); release(params); return error(xlerrNum); }
    double values[33] = {0}; double deviation = 0; int32_t status = 0;
    switch (kind) {
        case forward_value: status = rm_optimsmall_curve_value(code, params, n, x, values, NULL); break;
        case forward_gradient: status = rm_optimsmall_curve_gradient(code, params, n, x, values + 1, n, values, NULL); break;
        case forward_uncertain: status = rm_optimsmall_curve_value_u(code, params, n, matrix, n * n, x, values, &deviation, NULL); break;
    }
    XLOPER12 *answer = kind == forward_uncertain ? finish_uncertain(status, values[0], deviation) : finish(status, values, kind == forward_gradient ? n + 1 : 1, kind == forward_value);
    release(matrix); release(params); return answer;
}
static XLOPER12 *curve_start_result(double curve, XLOPER12 *x, XLOPER12 *y, double points, double count) {
    if (!curve_code(curve) || !whole(points, 32767) || !whole(count, 32)) { return error(xlerrNum); }
    size_t m = (size_t)points; size_t n = (size_t)count;
    double *xs = range(x, m); double *ys = range(y, m); double params[32] = {0};
    XLOPER12 *answer = NULL;
    if (xs != NULL && ys != NULL) {
        int32_t status = rm_optimsmall_curve_start((uint32_t)curve, xs, m, ys, m, params, n, NULL);
        answer = finish(status, params, n, 0);
    } else { answer = error(xlerrNum); }
    release(ys); release(xs); return answer;
}
static XLOPER12 *nnls_covariance_result(XLOPER12 *a, double rows, double columns, XLOPER12 *x, double norm) {
    if (!whole(rows, 32767) || !whole(columns, 64)) { return error(xlerrNum); }
    size_t m = (size_t)rows; size_t n = (size_t)columns; size_t length = rm_optimsmall_nnls_work_len(m, n);
    double *matrix = range(a, m * n); double *params = range(x, n); double *cov = buffer(n * n); double *work = buffer(length);
    XLOPER12 *answer = NULL;
    if (matrix != NULL && params != NULL && cov != NULL && work != NULL) {
        int32_t status = rm_optimsmall_nnls_covariance(matrix, m * n, m, n, params, n, norm, cov, n * n, work, length, NULL);
        answer = finish(status, cov, n * n, 0);
    } else { answer = error(xlerrNum); }
    release(work); release(cov); release(params); release(matrix); return answer;
}
static XLOPER12 *version_result(void) {
    static _Thread_local XCHAR storage[256];
    result = text(rm_optimsmall_version(), storage); return &result;
}
enum Shape { factor, solve, logdet, inverse, errors, correlation };
static XLOPER12 *calculate(enum Shape shape, XLOPER12 *a, double dimension, XLOPER12 *b) {
    if (!(dimension >= 1 && dimension <= UINT32_MAX) || floor(dimension) != dimension) { return error(xlerrNum); }
    size_t n = (size_t)dimension;
    if (n > (size_t)INT32_MAX / n || n * n > SIZE_MAX / sizeof(XLOPER12)) { return error(xlerrNum); }
    size_t count = n * n; size_t length = shape == solve || shape == errors ? n : count;
    double *matrix = range(a, count); double *other = NULL; double value = 0;
    if (matrix == NULL) { return error(xlerrNum); }
    if (shape == solve || shape == inverse || shape == errors || shape == correlation) { other = range(b, length); }
    if ((shape == solve || shape == inverse || shape == errors || shape == correlation) && other == NULL) { release(matrix); return error(xlerrNum); }
    int32_t status = 0;
    switch (shape) {
        case factor: status = rm_optimsmall_cholesky_factor(matrix, count, n, NULL); break;
        case solve: status = rm_optimsmall_cholesky_solve(matrix, count, n, other, length, NULL); break;
        case logdet: status = rm_optimsmall_cholesky_logdet(matrix, count, n, &value, NULL); break;
        case errors: status = rm_optimsmall_standard_errors(matrix, count, n, other, length, NULL); break;
        case correlation: status = rm_optimsmall_correlation(matrix, count, n, other, length, NULL); break;
        case inverse: status = rm_optimsmall_cholesky_inverse(matrix, count, n, other, length, NULL); break;
    }
    const double *numbers = other == NULL ? matrix : other;
    if (shape == logdet) { numbers = &value; }
    XLOPER12 *answer = finish(status, numbers, length, shape == logdet);
    release(other); release(matrix); return answer;
}
static int dimension(double value) { return value >= 0 && value <= UINT32_MAX && floor(value) == value; }
static XLOPER12 *update_factor(XLOPER12 *a, double dimension_value, XLOPER12 *b) {
    if (!dimension(dimension_value) || dimension_value < 1 || dimension_value > 32767) { return error(xlerrNum); }
    size_t n = (size_t)dimension_value; size_t count = n * n;
    double *matrix = range(a, count); double *vector = range(b, n);
    double *joined = HeapAlloc(GetProcessHeap(), 0, (count + n) * sizeof(double));
    if (matrix == NULL || vector == NULL || joined == NULL) { release(matrix); release(vector); release(joined); return error(xlerrNum); }
    int32_t status = rm_optimsmall_cholesky_rank1_update(matrix, count, n, vector, n, NULL);
    memcpy(joined, matrix, count * sizeof(double)); memcpy(joined + count, vector, n * sizeof(double));
    XLOPER12 *answer = finish(status, joined, count + n, 0);
    release(joined); release(vector); release(matrix); return answer;
}
static XLOPER12 *covariance_result(XLOPER12 *jac, double rows, double columns, double cost, XLOPER12 *cov, XLOPER12 *work, int scaled) {
    if (!dimension(rows) || !dimension(columns) || columns < 1 || columns > 32767 || rows > INT32_MAX / columns) { return error(xlerrNum); }
    size_t m = (size_t)rows; size_t n = (size_t)columns; size_t count = n * n;
    double *matrix = range(jac, m * n); double *values = range(cov, count); double *scratch = range(work, count + n);
    if (matrix == NULL || values == NULL || scratch == NULL) { release(matrix); release(values); release(scratch); return error(xlerrNum); }
    int32_t status = scaled != 0 ? rm_optimsmall_covariance(matrix, m * n, m, n, cost, values, count, scratch, count + n, NULL)
        : rm_optimsmall_covariance_unscaled(matrix, m * n, m, n, values, count, scratch, count + n, NULL);
    XLOPER12 *answer = finish(status, values, count, 0);
    release(scratch); release(values); release(matrix); return answer;
}
enum WorkShape { lm_length, robust_length, simplex_length, powell_length };
static XLOPER12 *work_length(enum WorkShape shape, double rows, double columns) {
    if (!dimension(rows) || !dimension(columns)) { return error(xlerrNum); }
    double bound = rows * columns + 4 * rows + 2 * columns * columns + 5 * columns + 1;
    if (bound > 9007199254740991.0) { return error(xlerrNum); }
    size_t m = (size_t)rows; size_t n = (size_t)columns; size_t count = 0;
    switch (shape) {
        case lm_length: count = rm_optimsmall_lm_work_len(m, n); break;
        case robust_length: count = rm_optimsmall_lm_robust_work_len(m, n); break;
        case simplex_length: count = rm_optimsmall_nelder_mead_work_len(n); break;
        case powell_length: count = rm_optimsmall_powell_work_len(n); break;
    }
    double value = (double)count; return finish(0, &value, 1, 1);
}
#define ARGS_value_shape double curve, XLOPER12 *p, double np, double x
#define CALL_value_shape curve_forward(forward_value, curve, p, np, NULL, x)
#define TYPE_value_shape "QBQBB$"
#define NAMES_value_shape "curve,p,np,x"
#define ARGS_gradient_shape double curve, XLOPER12 *p, double np, double x
#define CALL_gradient_shape curve_forward(forward_gradient, curve, p, np, NULL, x)
#define TYPE_gradient_shape "QBQBB$"
#define NAMES_gradient_shape "curve,p,np,x"
#define ARGS_value_u_shape double curve, XLOPER12 *p, double np, XLOPER12 *cov, double x
#define CALL_value_u_shape curve_forward(forward_uncertain, curve, p, np, cov, x)
#define TYPE_value_u_shape "QBQBQB$"
#define NAMES_value_u_shape "curve,p,np,cov,x"
#define ARGS_start_shape double curve, XLOPER12 *x, XLOPER12 *y, double m, double np
#define CALL_start_shape curve_start_result(curve, x, y, m, np)
#define TYPE_start_shape "QBQQBB$"
#define NAMES_start_shape "curve,x,y,m,np"
#define ARGS_nnls_cov_shape XLOPER12 *a, double m, double n, XLOPER12 *x, double norm
#define CALL_nnls_cov_shape nnls_covariance_result(a, m, n, x, norm)
#define TYPE_nnls_cov_shape "QQBBQB$"
#define NAMES_nnls_cov_shape "a,m,n,x,residual_norm"
#define ARGS_version_shape void
#define CALL_version_shape version_result()
#define TYPE_version_shape "Q$"
#define NAMES_version_shape ""
#define ARGS_factor XLOPER12 *a, double n
#define ARGS_logdet ARGS_factor
#define ARGS_solve XLOPER12 *a, double n, XLOPER12 *b
#define ARGS_inverse ARGS_solve
#define ARGS_update ARGS_solve
#define ARGS_errors ARGS_solve
#define ARGS_correlation ARGS_solve
#define ARGS_covariance_scaled XLOPER12 *a, double m, double n, double cost, XLOPER12 *b, XLOPER12 *w
#define ARGS_covariance_unit XLOPER12 *a, double m, double n, XLOPER12 *b, XLOPER12 *w
#define ARGS_lm_length double m, double n
#define ARGS_robust_length ARGS_lm_length
#define ARGS_simplex_length double n
#define ARGS_powell_length ARGS_simplex_length
#define CALL_factor calculate(factor, a, n, NULL)
#define CALL_logdet calculate(logdet, a, n, NULL)
#define CALL_solve calculate(solve, a, n, b)
#define CALL_inverse calculate(inverse, a, n, b)
#define CALL_errors calculate(errors, a, n, b)
#define CALL_correlation calculate(correlation, a, n, b)
#define CALL_update update_factor(a, n, b)
#define CALL_covariance_scaled covariance_result(a, m, n, cost, b, w, 1)
#define CALL_covariance_unit covariance_result(a, m, n, 0, b, w, 0)
#define CALL_lm_length work_length(lm_length, m, n)
#define CALL_robust_length work_length(robust_length, m, n)
#define CALL_simplex_length work_length(simplex_length, 0, n)
#define CALL_powell_length work_length(powell_length, 0, n)
#define ARGS_nnls_plain XLOPER12 *a, double m, double n, XLOPER12 *b
#define ARGS_nnls_weighted_shape XLOPER12 *a, double m, double n, XLOPER12 *b, XLOPER12 *sigma
#define ARGS_nnls_sum_shape XLOPER12 *a, double m, double n, XLOPER12 *b, double total
#define ARGS_nnls_bounded_shape XLOPER12 *a, double m, double n, XLOPER12 *b, XLOPER12 *lower, XLOPER12 *upper
#define ARGS_inverse_shape double curve, XLOPER12 *p, double np, double y
#define ARGS_inverse_u_shape double curve, XLOPER12 *p, double np, XLOPER12 *cov, double y, double sigma_y
#define ARGS_half_shape double curve, XLOPER12 *p, double np
#define ARGS_half_u_shape double curve, XLOPER12 *p, double np, XLOPER12 *cov
#define ARGS_curve_cov_shape double curve, XLOPER12 *x, double m, XLOPER12 *w, XLOPER12 *p, double np, double cost
#define ARGS_curve_fit_shape double curve, XLOPER12 *x, XLOPER12 *y, XLOPER12 *w, double m, XLOPER12 *p, double np
#define ARGS_odr_model_shape double model, XLOPER12 *x, XLOPER12 *y, XLOPER12 *sx, XLOPER12 *sy, double m, XLOPER12 *p, double np
#define CALL_nnls_plain nnls_result(nnls_plain, a, m, n, b, NULL, NULL, 0)
#define CALL_nnls_weighted_shape nnls_result(nnls_weighted, a, m, n, b, sigma, NULL, 0)
#define CALL_nnls_sum_shape nnls_result(nnls_summed, a, m, n, b, NULL, NULL, total)
#define CALL_nnls_bounded_shape nnls_result(nnls_bounded, a, m, n, b, lower, upper, 0)
#define CALL_inverse_shape curve_scalar(curve_inverse, curve, p, np, NULL, y, 0)
#define CALL_inverse_u_shape curve_scalar(curve_inverse_u, curve, p, np, cov, y, sigma_y)
#define CALL_half_shape curve_scalar(curve_half, curve, p, np, NULL, 0, 0)
#define CALL_half_u_shape curve_scalar(curve_half_u, curve, p, np, cov, 0, 0)
#define CALL_curve_cov_shape curve_covariance_result(curve, x, m, w, p, np, cost)
#define CALL_curve_fit_shape curve_fit_result(curve, x, y, w, m, p, np)
#define CALL_odr_model_shape odr_fit_result(model, x, y, sx, sy, m, p, np)
#define UDF(fn, id, shape, help) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(ARGS_##shape); \
    XLOPER12 *WINAPI xll_##fn(ARGS_##shape) { return CALL_##shape; }
#include "udf_list.h"
#undef UDF
#define TYPE_factor "QQB$"
#define TYPE_logdet TYPE_factor
#define TYPE_solve "QQBQ$"
#define TYPE_inverse TYPE_solve
#define TYPE_update TYPE_solve
#define TYPE_errors TYPE_solve
#define TYPE_correlation TYPE_solve
#define TYPE_covariance_scaled "QQBBBQQ$"
#define TYPE_covariance_unit "QQBBQQ$"
#define TYPE_lm_length "QBB$"
#define TYPE_robust_length TYPE_lm_length
#define TYPE_simplex_length "QB$"
#define TYPE_powell_length TYPE_simplex_length
#define NAMES_factor "matrix,n"
#define NAMES_logdet NAMES_factor
#define NAMES_solve "matrix,n,range"
#define NAMES_inverse NAMES_solve
#define NAMES_update NAMES_solve
#define NAMES_errors NAMES_solve
#define NAMES_correlation NAMES_solve
#define NAMES_covariance_scaled "jac,m,n,cost,cov,work"
#define NAMES_covariance_unit "jac,m,n,cov,work"
#define NAMES_lm_length "m,n"
#define NAMES_robust_length NAMES_lm_length
#define NAMES_simplex_length "n"
#define NAMES_powell_length NAMES_simplex_length
#define TYPE_nnls_plain "QQBBQ$"
#define TYPE_nnls_weighted_shape "QQBBQQ$"
#define TYPE_nnls_sum_shape "QQBBQB$"
#define TYPE_nnls_bounded_shape "QQBBQQQ$"
#define TYPE_inverse_shape "QBQBB$"
#define TYPE_inverse_u_shape "QBQBQBB$"
#define TYPE_half_shape "QBQB$"
#define TYPE_half_u_shape "QBQBQ$"
#define TYPE_curve_cov_shape "QBQBQQBB$"
#define TYPE_curve_fit_shape "QBQQQBQB$"
#define TYPE_odr_model_shape "QBQQQQBQB$"
#define NAMES_nnls_plain "a,m,n,b"
#define NAMES_nnls_weighted_shape "a,m,n,b,sigma"
#define NAMES_nnls_sum_shape "a,m,n,b,total"
#define NAMES_nnls_bounded_shape "a,m,n,b,lower,upper"
#define NAMES_inverse_shape "curve,p,np,y"
#define NAMES_inverse_u_shape "curve,p,np,cov,y,sigma_y"
#define NAMES_half_shape "curve,p,np"
#define NAMES_half_u_shape "curve,p,np,cov"
#define NAMES_curve_cov_shape "curve,x,m,w,p,np,cost"
#define NAMES_curve_fit_shape "curve,x,y,w,m,p,np"
#define NAMES_odr_model_shape "model,x,y,sigma_x,sigma_y,m,p,np"
static int registration(XLOPER12 *module, const char *fn, const char *id, const char *type, const char *arguments, const char *help) {
    const char *texts[] = {fn, type, id, arguments, "", "ricemath optimsmall", "", "", help, ""};
    XCHAR storage[10][256]; XLOPER12 values[10]; XLOPER12 registered = {0}; XLOPER12 *args[11]; args[0] = module;
    for (size_t i = 0; i < 10; ++i) { values[i] = text(texts[i], storage[i]);
        if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1; }
        args[i + 1] = &values[i]; }
    return Excel12v(xlfRegister, &registered, 11, args) == xlretSuccess && registered.xltype == xltypeNum;
}
static const struct { const char *fn; const char *id; const char *type; const char *arguments; const char *help; } registry[] = {
#define UDF(fn, id, shape, help) {"xll_" #fn, "OPTIMSMALL." #id, TYPE_##shape, NAMES_##shape, help},
#include "udf_list.h"
#undef UDF
};
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12"); memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0}; if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof(registry) / sizeof(registry[0]); ++i) {
        ok = registration(&module, registry[i].fn, registry[i].id, registry[i].type, registry[i].arguments, registry[i].help) && ok;
    }
    XLOPER12 *args[] = {&module}; (void)Excel12v(xlFree, NULL, 1, args); return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { release(output); output = NULL; return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR storage[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return error(xlerrValue); }
    result = text("ricemath optimsmall", storage); return &result;
}
