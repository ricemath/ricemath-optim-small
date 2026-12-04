/* MEX gateway over the C library of ricemath-optim-small. The table is generated. */
#include <math.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"

typedef struct rm_err {
    char id[96];
    char msg[256];
} rm_err;

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]);

#include "ricemath_optimsmall.h"

enum { RM_VAL_NUM, RM_VAL_STR, RM_VAL_STRUCT };
#define RM_FIELDS_MAX 16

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
    int nargs;
    int (*call)(const double *a, int single, rm_value *v, rm_optimsmall_error_detail *d);
    int returns_num;
} rm_entry;

static mxArray *rm_make_struct(const rm_value *v)
{
    mxArray *s = mxCreateStructMatrix(1, 1, v->nf, v->names);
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

#include "ricemath_optimsmall_mex_table.h"

static int rm_bad(rm_err *err, const char *what, const char *name)
{
    (void)snprintf(err->id, sizeof err->id, "ricemath:optimsmall:invalid_input");
    (void)snprintf(err->msg, sizeof err->msg, "%s: %s", name, what);
    return 1;
}

static int rm_status(int status, const rm_optimsmall_error_detail *d, rm_err *err)
{
    const char *kind = rm_optimsmall_error_kind_name(status);
    (void)snprintf(err->id, sizeof err->id, "ricemath:optimsmall:%s", kind);
    (void)snprintf(err->msg, sizeof err->msg, "%s: %s (%s)", kind, d->reason, d->field);
    return 1;
}

static int rm_arg_ok(char kind, double x)
{
    double lo = 0.0;
    double hi = 9007199254740992.0;
    if (kind == 'd') {
        return 1;
    }
    if (kind == 'i') {
        lo = -2147483648.0;
        hi = 2147483647.0;
    } else if (kind == 'u') {
        hi = 4294967295.0;
    }
    return x >= lo && x <= hi && floor(x) == x;
}

static const rm_entry *rm_find(const char *name)
{
    for (size_t i = 0; i < RM_TABLE_LEN; i++) {
        if (strcmp(rm_table[i].name, name) == 0) {
            return &rm_table[i];
        }
    }
    return NULL;
}

static int rm_call_one(const rm_entry *e, const double *a, int single, mxArray **out, double *num,
                       rm_err *err)
{
    rm_value v = {0};
    rm_optimsmall_error_detail d;
    (void)memset(&d, 0, sizeof d);
    for (int j = 0; j < e->nargs; j++) {
        if (rm_arg_ok(e->kinds[j], a[j]) == 0) {
            return rm_bad(err, "argument is not an integer in range", e->name);
        }
    }
    int status = e->call(a, single, &v, &d);
    if (status != 0) {
        return rm_status(status, &d, err);
    }
    if (v.kind == RM_VAL_NUM) {
        *num = v.num;
    } else {
        *out = (v.kind == RM_VAL_STR) ? mxCreateString(v.str) : rm_make_struct(&v);
    }
    return 0;
}

static int rm_call(mxArray *plhs[], int nrhs, const mxArray *prhs[], rm_err *err)
{
    char name[64];
    if (nrhs < 3 || mxGetString(prhs[1], name, sizeof name) != 0) {
        return rm_bad(err, "name and class flag expected", "call");
    }
    const rm_entry *e = rm_find(name);
    if (e == NULL || nrhs - 3 != e->nargs) {
        return rm_bad(err, "unknown function or wrong argument count", name);
    }
    const double *in[RM_MAX_ARGS];
    const mxArray *shape = NULL;
    size_t count = 1;
    for (int j = 0; j < e->nargs; j++) {
        const mxArray *p = prhs[3 + j];
        size_t n = mxGetNumberOfElements(p);
        if (mxIsDouble(p) == 0 || mxIsComplex(p) != 0) {
            return rm_bad(err, "real double arrays expected", name);
        }
        if (n != 1 && shape != NULL && n != count) {
            return rm_bad(err, "argument sizes differ", name);
        }
        if (n != 1) {
            shape = p;
            count = n;
        }
        in[j] = mxGetPr(p);
    }
    if (e->returns_num == 0 && count != 1) {
        return rm_bad(err, "scalar arguments expected", name);
    }
    int single = mxGetScalar(prhs[2]) != 0.0;
    mxArray *result = NULL;
    double *dst = NULL;
    if (e->returns_num != 0) {
        mwSize one[2] = {1, 1};
        result = (shape == NULL) ? mxCreateNumericArray(2, one, mxDOUBLE_CLASS, mxREAL)
                                 : mxCreateNumericArray(mxGetNumberOfDimensions(shape),
                                                        mxGetDimensions(shape), mxDOUBLE_CLASS,
                                                        mxREAL);
        dst = mxGetPr(result);
    }
    for (size_t k = 0; k < count; k++) {
        double a[RM_MAX_ARGS];
        for (int j = 0; j < e->nargs; j++) {
            a[j] = in[j][(mxGetNumberOfElements(prhs[3 + j]) == 1) ? 0 : k];
        }
        double num = 0.0;
        if (rm_call_one(e, a, single, &result, &num, err) != 0) {
            return 1;
        }
        if (dst != NULL) {
            dst[k] = num;
        }
    }
    plhs[0] = result;
    return 0;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    rm_err err = {{0}, {0}};
    char command[16];
    (void)nlhs;
    if (nrhs < 1 || mxGetString(prhs[0], command, sizeof command) != 0) {
        (void)rm_bad(&err, "command name expected", "ricemath_optimsmall_mex");
    } else if (strcmp(command, "version") == 0) {
        plhs[0] = mxCreateString(rm_optimsmall_version());
    } else if (strcmp(command, "functions") == 0) {
        plhs[0] = mxCreateCellMatrix(1, RM_TABLE_LEN);
        for (size_t i = 0; i < RM_TABLE_LEN; i++) {
            mxSetCell(plhs[0], i, mxCreateString(rm_table[i].name));
        }
    } else if (strcmp(command, "call") == 0) {
        (void)rm_call(plhs, nrhs, prhs, &err);
    } else {
        (void)rm_bad(&err, "unknown command", command);
    }
    if (err.id[0] != '\0') {
        mexErrMsgIdAndTxt(err.id, "%s", err.msg);
    }
}
