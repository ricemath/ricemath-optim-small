/* Batch calls preserve scalar bits and caller-owned error details. */
#include "ricemath_optimsmall.h"
#include <assert.h>
#include <math.h>
#include <string.h>

typedef int32_t (*batch_fn)(uint32_t, const double *, size_t, const double *, size_t,
                           double *, size_t, rm_optimsmall_error_detail *);
typedef int32_t (*scalar_fn)(uint32_t, const double *, size_t, double, double *,
                            rm_optimsmall_error_detail *);

static void good_rows(batch_fn batch, scalar_fn scalar, size_t count) {
    const double p[] = {2.0, 0.0};
    double input[200] = {0};
    double out[200] = {0};
    rm_optimsmall_error_detail detail;
    for (size_t i = 0; i < count; ++i) { input[i] = 0.5 + (double)i / 400.0; }
    assert(batch(2, p, 2, input, count, out, count, &detail) == 0);
    assert(detail.code == 0 && detail.set == 0);
    for (size_t i = 0; i < count; ++i) {
        double expected = 0.0;
        assert(scalar(2, p, 2, input[i], &expected, NULL) == 0);
        uint64_t expected_bits = 0;
        uint64_t actual_bits = 0;
        memcpy(&expected_bits, &expected, sizeof(expected_bits));
        memcpy(&actual_bits, &out[i], sizeof(actual_bits));
        assert(expected_bits == actual_bits);
    }
}

static void bad_row(batch_fn batch, scalar_fn scalar, double bad) {
    const double p[] = {2.0, 0.0};
    const double input[] = {0.5, bad, 0.75};
    double out[3] = {0};
    double untouched = 17.0;
    rm_optimsmall_error_detail detail;
    rm_optimsmall_error_detail scalar_detail;
    int32_t expected = scalar(2, p, 2, bad, &untouched, &scalar_detail);
    int32_t code = batch(2, p, 2, input, 3, out, 3, &detail);
    assert(code == expected);
    assert(detail.index == 1 && (detail.set & RM_OPTIMSMALL_DETAIL_INDEX) != 0);
    assert(strcmp(detail.field, scalar_detail.field) == 0);
    assert(strcmp(detail.reason, scalar_detail.reason) == 0);
    assert(isfinite(out[0]) && isnan(out[1]) && isfinite(out[2]));
}

static void length_error(batch_fn batch) {
    const double p[] = {2.0, 0.0};
    const double input[] = {0.5, 0.75};
    double out[] = {17.0, 17.0, 17.0};
    const size_t lengths[] = {0, 1, 3};
    for (size_t i = 0; i < 3; ++i) {
        rm_optimsmall_error_detail detail;
        assert((batch(2, p, 2, input, 2, out, lengths[i], &detail) & 255) == 1);
        assert((detail.set & RM_OPTIMSMALL_DETAIL_INDEX) == 0);
        assert(out[0] == 17.0 && out[1] == 17.0 && out[2] == 17.0);
    }
    assert((batch(2, NULL, 0, input, 2, out, 2, NULL) & 255) == 5);
    assert((batch(2, p, 2, NULL, 0, out, 0, NULL) & 255) == 5);
    assert((batch(2, p, 2, input, 0, NULL, 0, NULL) & 255) == 5);
}

int main(void) {
    const batch_fn batches[] = {rm_optimsmall_curve_value_batch, rm_optimsmall_curve_inverse_batch};
    const scalar_fn scalars[] = {rm_optimsmall_curve_value, rm_optimsmall_curve_inverse};
    const size_t lengths[] = {0, 1, 63, 64, 65, 200};
    for (size_t i = 0; i < 2; ++i) {
        for (size_t n = 0; n < 6; ++n) { good_rows(batches[i], scalars[i], lengths[n]); }
        bad_row(batches[i], scalars[i], NAN);
        bad_row(batches[i], scalars[i], INFINITY);
        bad_row(batches[i], scalars[i], -1.0);
        length_error(batches[i]);
    }
    return 0;
}
