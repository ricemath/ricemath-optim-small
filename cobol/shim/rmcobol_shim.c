/* Adapter for COBOL: the C library wants callbacks that return a double, and a COBOL
   program cannot return one. A COBOL program writes its answer into an output cell; this
   adapter calls it and returns the cell. A callback that writes nothing gives NaN, and
   the library then answers with a status: no error crosses the C call. */
#include <math.h>
#include <stddef.h>
#include <string.h>

typedef void (*rmcob_vec)(const double *x, size_t n, double *out, size_t out_len, void *user);

typedef struct rmcob_ctx {
    rmcob_vec cb;
    void *user;
} rmcob_ctx;

static double rmcob_fn_n(const double *x, size_t n, void *ctx)
{
    double out = NAN;
    const rmcob_ctx *c = (const rmcob_ctx *)ctx;
    if (c != NULL && c->cb != NULL) {
        c->cb(x, n, &out, 1, c->user);
    }
    return out;
}

/* A rule with a slope (bfgs, lbfgs): the COBOL program gets n + 1 output places. It writes the
   n slopes to places 1 to n and the value to place n + 1. A rule with more than 1024 inputs, or
   one that writes no value, gives NaN. */
#define RMCOB_GRAD_MAX 1024

static double rmcob_fn_grad(const double *x, size_t n, double *g, void *ctx)
{
    double out[RMCOB_GRAD_MAX + 1];
    const rmcob_ctx *c = (const rmcob_ctx *)ctx;
    size_t i;
    if (c == NULL || c->cb == NULL || n > RMCOB_GRAD_MAX) {
        return NAN;
    }
    for (i = 0; i <= n; i++) {
        out[i] = NAN;
    }
    c->cb(x, n, out, n + 1, c->user);
    for (i = 0; i < n; i++) {
        g[i] = out[i];
    }
    return out[n];
}

static double rmcob_fn_1(double x, void *ctx)
{
    return rmcob_fn_n(&x, 1, ctx);
}

void *rmcob_fn_n_ptr(void);
void *rmcob_fn_1_ptr(void);
void *rmcob_fn_grad_ptr(void);

/* Function pointers for the C library: CALL "rmcob_fn_n_ptr" RETURNING a POINTER. */
void *rmcob_fn_n_ptr(void)
{
    double (*fn)(const double *, size_t, void *) = rmcob_fn_n;
    void *out = NULL;
    (void)memcpy(&out, &fn, sizeof out);
    return out;
}

void *rmcob_fn_1_ptr(void)
{
    double (*fn)(double, void *) = rmcob_fn_1;
    void *out = NULL;
    (void)memcpy(&out, &fn, sizeof out);
    return out;
}

void *rmcob_fn_grad_ptr(void)
{
    double (*fn)(const double *, size_t, double *, void *) = rmcob_fn_grad;
    void *out = NULL;
    (void)memcpy(&out, &fn, sizeof out);
    return out;
}
