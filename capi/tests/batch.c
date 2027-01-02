/* C99 batch calls: the bits of the plain functions, the first bad row, the length errors. */
#include "ricemath_optimsmall.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

#define MAX_ROWS 200
#define LOGISTIC4 0u

typedef int32_t (*plain_fn)(uint32_t, const double *, size_t, double, double *,
                            rm_optimsmall_error_detail *);
typedef int32_t (*batch_fn)(uint32_t, const double *, size_t, const double *, size_t, double *,
                            size_t, rm_optimsmall_error_detail *);

static const double PARAMS[4] = {2.0, 1.5, 0.25, 0.5};
static const size_t LENGTHS[6] = {0, 1, 63, 64, 65, 200};
static int failed = 0;

static void check(int passed, const char *what, size_t rows) {
    if (!passed) {
        printf("FAIL: %s (rows %zu)\n", what, rows);
        failed = 1;
    }
}

static int same_bits(double a, double b) {
    uint64_t x = 0;
    uint64_t y = 0;
    memcpy(&x, &a, sizeof x);
    memcpy(&y, &b, sizeof y);
    return x == y;
}

static double origin = 0.1;

static void fill(double *table, size_t rows) {
    for (size_t i = 0; i < rows; ++i) {
        table[i] = origin + 0.003 * (double)(i + 1);
    }
}

/* The status and the bits of the plain function for one row; NaN for a bad row. */
static int32_t plain_row(plain_fn plain, double v, double *result) {
    rm_optimsmall_error_detail detail;
    int32_t status = plain(LOGISTIC4, PARAMS, 4, v, result, &detail);
    if (status != 0) {
        *result = NAN;
    }
    return status;
}

/* Good rows: each element has the bits of the plain function and the status is 0. */
static void good_rows(plain_fn plain, batch_fn batch, const char *name, size_t rows) {
    double table[MAX_ROWS + 1];
    double out[MAX_ROWS + 1];
    double want;
    rm_optimsmall_error_detail detail;
    fill(table, rows);
    check(batch(LOGISTIC4, PARAMS, 4, table, rows, out, rows, &detail) == 0, name, rows);
    for (size_t i = 0; i < rows; ++i) {
        (void)plain_row(plain, table[i], &want);
        check(same_bits(out[i], want), name, rows);
    }
}

/* One bad row: only that element is NaN, the status and detail index name the row. */
static void bad_row(plain_fn plain, batch_fn batch, const char *name, double bad) {
    double table[MAX_ROWS + 1];
    double out[MAX_ROWS + 1];
    double want;
    rm_optimsmall_error_detail detail;
    size_t rows = 65;
    size_t at = 33;
    fill(table, rows);
    table[at] = bad;
    int32_t status = batch(LOGISTIC4, PARAMS, 4, table, rows, out, rows, &detail);
    int32_t plain_status = plain_row(plain, bad, &want);
    check(plain_status != 0 && status != 0, name, rows);
    check(detail.code == status && (detail.set & RM_OPTIMSMALL_DETAIL_INDEX) != 0, name, rows);
    check(detail.index == at, name, rows);
    for (size_t i = 0; i < rows; ++i) {
        (void)plain_row(plain, table[i], &want);
        check(same_bits(out[i], want), name, rows);
    }
}

/* A length error: no element is written, and there is no index. */
static void length_error(batch_fn batch, const char *name, size_t n_in, size_t n_out) {
    double table[MAX_ROWS + 1];
    double out[MAX_ROWS + 1];
    rm_optimsmall_error_detail detail;
    fill(table, n_in);
    for (size_t i = 0; i < n_out; ++i) {
        out[i] = 7.0;
    }
    int32_t status = batch(LOGISTIC4, PARAMS, 4, table, n_in, out, n_out, &detail);
    check(status != 0 && (status & 255) == RM_OPTIMSMALL_INVALID_INPUT, name, n_in);
    check((detail.set & RM_OPTIMSMALL_DETAIL_INDEX) == 0, name, n_in);
    check(strcmp(detail.field, "out") == 0, name, n_in);
    for (size_t i = 0; i < n_out; ++i) {
        check(out[i] == 7.0, name, n_out);
    }
}

static void null_pointer(batch_fn batch, const char *name) {
    double table[2] = {1.0, 2.0};
    double out[2];
    rm_optimsmall_error_detail detail;
    check((batch(LOGISTIC4, PARAMS, 4, table, 2, NULL, 2, &detail) & 255) == RM_OPTIMSMALL_NULL_POINTER, name, 2);
    check((batch(LOGISTIC4, NULL, 0, table, 2, out, 2, NULL) & 255) == RM_OPTIMSMALL_NULL_POINTER, name, 2);
}

static void one_function(plain_fn plain, batch_fn batch, const char *name, double first) {
    origin = first;
    for (size_t k = 0; k < sizeof LENGTHS / sizeof LENGTHS[0]; ++k) {
        good_rows(plain, batch, name, LENGTHS[k]);
    }
    bad_row(plain, batch, name, NAN);
    bad_row(plain, batch, name, INFINITY);
    bad_row(plain, batch, name, -1.0e300);
    length_error(batch, name, 3, 2);
    length_error(batch, name, 2, 3);
    length_error(batch, name, 1, 0);
    null_pointer(batch, name);
}

int main(void) {
    one_function(rm_optimsmall_curve_value, rm_optimsmall_curve_value_batch, "curve_value_batch", 0.1);
    one_function(rm_optimsmall_curve_inverse, rm_optimsmall_curve_inverse_batch, "curve_inverse_batch", 0.6);
    if (failed == 0) {
        printf("batch: ok\n");
    }
    return failed;
}
