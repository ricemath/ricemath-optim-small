/* MEX gateway over the C library of ricemath-optim-small. The table is generated. */
#include <math.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_optimsmall.h"

enum { RM_VAL_NUM, RM_VAL_STR, RM_VAL_STRUCT };
enum { RM_FIELDS_MAX = 16 };
typedef struct rm_value {
    int kind;
    int single;
    int nf;
    double num;
    const char *str;
    const char *const *names;
    double f[RM_FIELDS_MAX];
} rm_value;
typedef struct rm_entry {
    const char *name;
    const char *kinds;
    int (*call)(const double *a, int single, rm_value *v, rm_optimsmall_error_detail *d);
    int nargs;
    int returns_num;
} rm_entry;

static mxArray *rm_make_struct(const rm_value *v)
{
    const char *names[RM_FIELDS_MAX];
    for (int i = 0; i < v->nf; i++) {
        names[i] = v->names[i];
    }
    mxArray *s = mxCreateStructMatrix(1, 1, v->nf, names);
    for (int i = 0; i < v->nf; i++) {
        mxArray *x = (v->single != 0) ? mxCreateNumericMatrix(1, 1, mxSINGLE_CLASS, mxREAL)
                                      : mxCreateDoubleScalar(v->f[i]);
        if (v->single != 0) {
            ((float *)mxGetData(x))[0] = (float)v->f[i];
        }
        mxSetFieldByNumber(s, 0, i, x);
    }
    return s;
}
typedef struct rm_context {
    const mxArray *handles[2];
    int single;
    mxArray *answer;
} rm_context;
static mxArray *rm_buffer(size_t n, int single)
{
    mxArray *a = mxCreateNumericMatrix((mwSize)(n == 0 ? 1 : n), 1,
                                      single != 0 ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    mxSetM(a, (mwSize)n);
    return a;
}
static mxArray *rm_copy(const mxArray *a, int single)
{
    size_t n = mxGetNumberOfElements(a);
    mxArray *b = rm_buffer(n, single);
    for (size_t i = 0; i < n; i++) {
        double x = mxIsSingle(a) != 0 ? (double)((const float *)mxGetData(a))[i]
                                     : ((const double *)mxGetData(a))[i];
        if (single != 0) {
            ((float *)mxGetData(b))[i] = (float)x;
        } else {
            mxGetPr(b)[i] = x;
        }
    }
    return b;
}
static mxArray *rm_number(double x, int single)
{
    mxArray *a = rm_buffer(1, single);
    if (single != 0) {
        ((float *)mxGetData(a))[0] = (float)x;
    } else {
        mxGetPr(a)[0] = x;
    }
    return a;
}
static const mxArray *rm_callback(void *data, int slot, const void *x, size_t n, size_t count)
{
    rm_context *ctx = (rm_context *)data;
    /* The context owns the latest answer until the next callback or call cleanup. */
    if (ctx->answer != NULL) {
        mxDestroyArray(ctx->answer);
        ctx->answer = NULL;
    }
    mxArray *arg = rm_buffer(n, ctx->single);
    size_t width = ctx->single != 0 ? sizeof(float) : sizeof(double);
    (void)memcpy(mxGetData(arg), x, n * width);
    mxArray *rhs[3] = {mxDuplicateArray(ctx->handles[slot]), arg,
                       mxCreateDoubleScalar((double)count)};
    (void)mexCallMATLAB(1, &ctx->answer, 3, rhs, "feval");
    for (int i = 0; i < 3; i++) {
        mxDestroyArray(rhs[i]);
    }
    return ctx->answer;
}
static double rm_get(const mxArray *a, size_t i)
{
    return mxIsSingle(a) != 0 ? (double)((const float *)mxGetData(a))[i]
                              : ((const double *)mxGetData(a))[i];
}
static const mxArray *rm_callback_vg(void *data, const void *x, size_t n, mxArray **grad)
{
    rm_context *ctx = (rm_context *)data;
    /* The context owns the value until the next callback or call cleanup; the caller frees grad. */
    if (ctx->answer != NULL) {
        mxDestroyArray(ctx->answer);
        ctx->answer = NULL;
    }
    mxArray *arg = rm_buffer(n, ctx->single);
    size_t width = ctx->single != 0 ? sizeof(float) : sizeof(double);
    (void)memcpy(mxGetData(arg), x, n * width);
    mxArray *rhs[3] = {mxDuplicateArray(ctx->handles[0]), arg,
                       mxCreateDoubleScalar((double)n)};
    mxArray *lhs[2] = {NULL, NULL};
    (void)mexCallMATLAB(2, lhs, 3, rhs, "feval");
    for (int i = 0; i < 3; i++) {
        mxDestroyArray(rhs[i]);
    }
    ctx->answer = lhs[0];
    *grad = lhs[1];
    return ctx->answer;
}
#include "ricemath_optimsmall_mex_table.h"
static int rm_bad(const char *name, const char *what)
{
    mexErrMsgIdAndTxt("ricemath:optimsmall:invalid_input", "%s: %s", name, what);
    return 1;
}
static int rm_arg_ok(char kind, double x)
{
    const double hi = (kind == 'i') ? 2147483647.0 : 4294967295.0;
    return kind == 'd' || (x >= ((kind == 'i') ? -hi - 1.0 : 0.0) && x <= hi && floor(x) == x);
}
static int rm_call_one(const rm_entry *e, const double *a, int single, rm_value *v,
                       rm_optimsmall_error_detail *d)
{
    for (int j = 0; j < e->nargs; j++) {
        if (rm_arg_ok(e->kinds[j], a[j]) == 0) {
            return rm_bad(e->name, "argument is not an integer in range");
        }
    }
    return e->call(a, single, v, d);
}

static int rm_shape(const rm_entry *e, const mxArray *prhs[],
                    const mxArray **shape, size_t *count)
{
    for (int j = 0; j < e->nargs; j++) {
        const mxArray *p = prhs[3 + j];
        size_t n = mxGetNumberOfElements(p);
        if (mxIsDouble(p) == 0 || mxIsComplex(p) != 0) {
            return rm_bad(e->name, "real double arrays expected");
        }
        if (n != 1 && *shape != NULL && n != *count) {
            return rm_bad(e->name, "argument sizes differ");
        }
        if (n != 1) {
            *shape = p;
            *count = n;
        }
    }
    if (e->returns_num == 0 && *count != 1) {
        return rm_bad(e->name, "scalar arguments expected");
    }
    return 0;
}
static int rm_apply(const rm_entry *e, const mxArray *prhs[], size_t count, mxArray **result,
                    rm_optimsmall_error_detail *d)
{
    mxArray *output = *result;
    for (size_t k = 0; k < count; k++) {
        double a[RM_MAX_ARGS] = {0};
        rm_value v = {0};
        for (int j = 0; j < e->nargs; j++) {
            a[j] = mxGetPr(prhs[3 + j])[(mxGetNumberOfElements(prhs[3 + j]) == 1) ? 0 : k];
        }
        int status = rm_call_one(e, a, mxGetScalar(prhs[2]) != 0.0, &v, d);
        if (status != 0) {
            return status;
        }
        if (v.kind == RM_VAL_NUM) {
            mxGetPr(output)[k] = v.num;
        } else {
            mxDestroyArray(output);
            output = (v.kind == RM_VAL_STR) ? mxCreateString(v.str) : rm_make_struct(&v);
        }
    }
    *result = output;
    return 0;
}
static int rm_input_ok(char kind, const mxArray *a)
{
    if (kind == 'c') {
        return mxIsClass(a, "function_handle");
    }
    if (kind == 'o') {
        const char *fields[] = {"xtol_abs", "xtol_rel", "ftol_abs", "ftol_rel", "gtol",
                                "max_iter", "max_evals"};
        if (mxIsStruct(a) == 0 || mxGetNumberOfElements(a) != 1) {
            return 0;
        }
        for (int i = 0; i < 7; i++) {
            const mxArray *f = mxGetField(a, 0, fields[i]);
            if (f == NULL || rm_input_ok(i < 5 ? 'd' : 'u', f) == 0) {
                return 0;
            }
        }
        return 1;
    }
    if ((mxIsDouble(a) == 0 && mxIsSingle(a) == 0) || mxIsComplex(a) != 0 ||
        mxIsSparse(a) != 0 || mxGetNumberOfDimensions(a) != 2) {
        return 0;
    }
    size_t n = mxGetNumberOfElements(a);
    if (kind == 'p') {
        return n == 0 || mxGetM(a) == 1 || mxGetN(a) == 1;
    }
    return n == 1 && rm_arg_ok(kind, mxGetScalar(a));
}
static mxArray *rm_detail(int status, const rm_optimsmall_error_detail *d)
{
    const char *names[] = {"status", "field", "reason", "set", "expected", "found",
                           "index", "expected_value", "found_value"};
    mxArray *s = mxCreateStructMatrix(1, 1, 9, names);
    mxSetField(s, 0, "status", mxCreateDoubleScalar((double)status));
    mxSetField(s, 0, "field", mxCreateString(d->field));
    mxSetField(s, 0, "reason", mxCreateString(d->reason));
    mxSetField(s, 0, "set", mxCreateDoubleScalar((double)d->set));
    const uint64_t counts[] = {d->expected, d->found, d->index};
    for (int i = 0; i < 3; i++) {
        mxArray *v = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
        ((uint64_t *)mxGetData(v))[0] = counts[i];
        mxSetFieldByNumber(s, 0, i + 4, v);
    }
    mxSetField(s, 0, "expected_value", mxCreateDoubleScalar(d->expected_value));
    mxSetField(s, 0, "found_value", mxCreateDoubleScalar(d->found_value));
    return s;
}
static int rm_finish(mxArray *plhs[], int nlhs, mxArray *answer, int status,
                     const rm_optimsmall_error_detail *d)
{
    if (nlhs > 1) {
        plhs[1] = rm_detail(status, d);
    } else if (status != 0) {
        char id[96];
        mxDestroyArray(answer);
        (void)snprintf(id, sizeof id, "ricemath:optimsmall:%s",
                       rm_optimsmall_error_kind_name(status));
        mexErrMsgIdAndTxt(id, "%s: %s", d->field, d->reason);
        return status;
    }
    plhs[0] = answer;
    return status;
}
static int rm_call(mxArray *plhs[], int nlhs, int nrhs, const mxArray *prhs[])
{
    char name[64];
    const rm_entry *e = NULL;
    if (nrhs < 3 || mxGetString(prhs[1], name, sizeof name) != 0) {
        return rm_bad("call", "name and class flag expected");
    }
    for (size_t i = 0; i < RM_TABLE_LEN; i++) {
        e = (strcmp(rm_table[i].name, name) == 0) ? &rm_table[i] : e;
    }
    if (e == NULL || nrhs - 3 != e->nargs) {
        return rm_bad(name, "unknown function or wrong argument count");
    }
    if (e->returns_num == -1) {
        for (int i = 0; i < e->nargs; i++) {
            if (rm_input_ok(e->kinds[i], prhs[i + 3]) == 0) {
                return rm_bad(name, "invalid scalar, vector, callback or options");
            }
        }
        int status = 0;
        rm_optimsmall_error_detail detail = {0};
        mxArray *answer = rm_slice_call(name, prhs + 3, mxGetScalar(prhs[2]) != 0.0,
                                       &status, &detail);
        return rm_finish(plhs, nlhs, answer, status, &detail);
    }
    const mxArray *shape = NULL;
    size_t count = 1;
    if (rm_shape(e, prhs, &shape, &count) != 0) {
        return 1;
    }
    const mwSize one[2] = {1, 1};
    mxArray *result = mxCreateNumericArray((shape == NULL) ? 2 : mxGetNumberOfDimensions(shape),
                                           (shape == NULL) ? one : mxGetDimensions(shape),
                                           mxDOUBLE_CLASS, mxREAL);
    rm_optimsmall_error_detail detail = {0};
    int status = rm_apply(e, prhs, count, &result, &detail);
    return rm_finish(plhs, nlhs, result, status, &detail);
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char command[16];
    if (nlhs > 2) {
        (void)rm_bad("call", "at most two outputs expected");
        return;
    }
    if (nrhs < 1 || mxGetString(prhs[0], command, sizeof command) != 0) {
        (void)rm_bad("ricemath_optimsmall_mex", "command name expected");
    } else if (strcmp(command, "version") == 0) {
        plhs[0] = mxCreateString(rm_optimsmall_version());
    } else if (strcmp(command, "functions") == 0) {
        plhs[0] = mxCreateCellMatrix(1, (mwSize)RM_TABLE_LEN);
        for (size_t i = 0; i < RM_TABLE_LEN; i++) {
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rm_table[i].name));
        }
    } else if (strcmp(command, "call") == 0) {
        (void)rm_call(plhs, nlhs, nrhs, prhs);
    } else {
        (void)rm_bad(command, "unknown command");
    }
}
