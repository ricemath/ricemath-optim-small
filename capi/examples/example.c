/* The executable example checked against docs/c-api.md by the gate. */
#include "ricemath_optimsmall.h"
#include <assert.h>
#include <stdio.h>

static double parabola(double x, void *ctx) {
    (void)ctx;
    return (x - 2) * (x - 2) + 1;
}
static float parabola_f32(float x, void *ctx) {
    (void)ctx;
    return (x - 2.0f) * (x - 2.0f) + 1.0f;
}
static double rosenbrock(const double *x, size_t n, void *ctx) {
    (void)n; (void)ctx;
    double a = x[1] - x[0] * x[0];
    double b = 1 - x[0];
    return 100 * a * a + b * b;
}
static void residual(const double *p, size_t n, double *out, size_t len, void *ctx) {
    static const double y[4] = {1, 3, 4, 7};
    (void)n; (void)ctx;
    for (size_t i = 0; i < len; ++i) {
        out[i] = p[0] + p[1] * (double)i - y[i];
    }
}
int main(void) {
    rm_optimsmall_options options = {0};
    rm_optimsmall_scalar scalar = {0};
    rm_optimsmall_minimum minimum = {0};
    rm_optimsmall_error_detail detail = {0};
    rm_optimsmall_options_f32 options_f32 = {0};
    rm_optimsmall_scalar_f32 scalar_f32 = {0};
    double x[2] = {-1.2, 1};
    double nm_work[15] = {0};
    double p[2] = {0, 0};
    double lm_work[30] = {0};
    double r0[4] = {0};
    double jac[8] = {0};
    double jac_work[4] = {0};
    double cov[4] = {0};
    double cov_work[6] = {0};
    uint32_t evaluations = 0;
    int32_t status;
    assert(rm_optimsmall_options_default(&options, NULL) == 0);
    assert(rm_optimsmall_brent_min(parabola, NULL, 0, 5, &options, &scalar, NULL) == 0);
    printf("brent_min: %.15g %.15g %u %u %d\n", scalar.x, scalar.value,
           (unsigned)scalar.iterations, (unsigned)scalar.evaluations, (int)scalar.stop);
    options.xtol_abs = 1e-10; options.xtol_rel = 1e-10;
    assert(rm_optimsmall_nelder_mead_work_len(2) == 15);
    assert(rm_optimsmall_nelder_mead(rosenbrock, NULL, x, 2, &options, nm_work,
           rm_optimsmall_nelder_mead_work_len(2), &minimum, NULL) == 0);
    printf("nelder_mead: %.15g %.15g %.15g %u\n", x[0], x[1], minimum.value,
           (unsigned)minimum.evaluations);
    assert(rm_optimsmall_options_default(&options, NULL) == 0);
    assert(rm_optimsmall_lm_work_len(4, 2) == 30);
    assert(rm_optimsmall_levenberg_marquardt_fd(residual, NULL, p, 2, 4, &options,
           lm_work, rm_optimsmall_lm_work_len(4, 2), &minimum, NULL) == 0);
    printf("levenberg_marquardt_fd: %.15g %.15g %.15g\n", p[0], p[1], minimum.value);
    residual(p, 2, r0, 4, NULL);
    assert(rm_optimsmall_jacobian_fd(residual, NULL, p, 2, r0, 4, jac, 8,
           jac_work, 4, &evaluations, NULL) == 0);
    assert(rm_optimsmall_covariance(jac, 8, 4, 2, minimum.value, cov, 4,
           cov_work, 6, NULL) == 0);
    printf("covariance: %.15g %.15g %.15g %.15g\n", cov[0], cov[1], cov[2], cov[3]);
    assert(rm_optimsmall_options_default_f32(&options_f32, NULL) == 0);
    assert(rm_optimsmall_brent_min_f32(parabola_f32, NULL, 0, 5, &options_f32,
           &scalar_f32, NULL) == 0);
    printf("brent_min_f32: %.6g %.6g %u %u %d\n", (double)scalar_f32.x,
           (double)scalar_f32.value, (unsigned)scalar_f32.iterations,
           (unsigned)scalar_f32.evaluations, (int)scalar_f32.stop);
    options.max_evals = 3;
    status = rm_optimsmall_golden(parabola, NULL, 0, 5, &options, &scalar, &detail);
    assert(status == RM_OPTIMSMALL_ITERATION_LIMIT);
    printf("golden: %d %d %s %.15g %u %llu\n", (int)status,
           (int)rm_optimsmall_error_kind(status), rm_optimsmall_error_kind_name(status),
           scalar.x, (unsigned)scalar.evaluations, (unsigned long long)detail.found);
    return 0;
}
