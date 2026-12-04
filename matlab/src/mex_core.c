/* MEX gateway over the C library of ricemath-optim-small. The table is generated. */
#include <math.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_optimsmall.h"

enum { RM_VAL_NUM, RM_VAL_STR, RM_VAL_STRUCT, RM_FIELDS_MAX = 16 };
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

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]);

static mxArray *rm_make_struct(const rm_value *v)
{
    mxArray *s = mxCreateStructMatrix(1, 1, v->nf, v->names);
    for (int i = 0; i < v->nf; i++) {
        mxArray *x = mxCreateNumericMatrix(1, 1, (v->single != 0) ? mxSINGLE_CLASS : mxDOUBLE_CLASS,
                                           mxREAL);
        if (v->single != 0) {
            ((float *)mxGetData(x))[0] = (float)v->f[i];
        } else {
            mxGetPr(x)[0] = v->f[i];
        }
        mxSetFieldByNumber(s, 0, i, x);
    }
    return s;
}

#include "ricemath_optimsmall_mex_table.h"

static int rm_bad(const char *name, const char *what)
{
    mexErrMsgIdAndTxt("ricemath:optimsmall:invalid_input", "%s: %s", name, what);
    return 1;
}

static int rm_arg_ok(char kind, double x)
{
    const double hi = (kind == 'u') ? 4294967295.0 : 9007199254740992.0;
    const double lo = (kind == 'i') ? -2147483648.0 : 0.0;
    return kind == 'd' || (x >= lo && x <= ((kind == 'i') ? 2147483647.0 : hi) && floor(x) == x);
}

static int rm_call_one(const rm_entry *e, const double *a, int single, mxArray **out, double *num)
{
    rm_value v = {0};
    rm_optimsmall_error_detail d;
    (void)memset(&d, 0, sizeof d);
    for (int j = 0; j < e->nargs; j++) {
        if (rm_arg_ok(e->kinds[j], a[j]) == 0) {
            return rm_bad(e->name, "argument is not an integer in range");
        }
    }
    int status = e->call(a, single, &v, &d);
    if (status != 0) {
        char id[96];
        const char *kind = rm_optimsmall_error_kind_name(status);
        (void)snprintf(id, sizeof id, "ricemath:optimsmall:%s", kind);
        mexErrMsgIdAndTxt(id, "%s: %s (%s)", kind, d.reason, d.field);
        return 1;
    }
    *num = v.num;
    if (v.kind != RM_VAL_NUM) {
        *out = (v.kind == RM_VAL_STR) ? mxCreateString(v.str) : rm_make_struct(&v);
    }
    return 0;
}

static int rm_call(mxArray *plhs[], int nrhs, const mxArray *prhs[])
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
    const mxArray *shape = NULL;
    size_t count = 1;
    for (int j = 0; j < e->nargs; j++) {
        const mxArray *p = prhs[3 + j];
        size_t n = mxGetNumberOfElements(p);
        if (mxIsDouble(p) == 0 || mxIsComplex(p) != 0) {
            return rm_bad(name, "real double arrays expected");
        }
        if (n != 1 && shape != NULL && n != count) {
            return rm_bad(name, "argument sizes differ");
        }
        shape = (n != 1) ? p : shape;
        count = (n != 1) ? n : count;
    }
    if (e->returns_num == 0 && count != 1) {
        return rm_bad(name, "scalar arguments expected");
    }
    const mwSize one[2] = {1, 1};
    mxArray *result = (shape == NULL) ? mxCreateNumericArray(2, one, mxDOUBLE_CLASS, mxREAL)
                                      : mxCreateNumericArray(mxGetNumberOfDimensions(shape),
                                                             mxGetDimensions(shape),
                                                             mxDOUBLE_CLASS, mxREAL);
    for (size_t k = 0; k < count; k++) {
        double a[RM_MAX_ARGS];
        for (int j = 0; j < e->nargs; j++) {
            a[j] = mxGetPr(prhs[3 + j])[(mxGetNumberOfElements(prhs[3 + j]) == 1) ? 0 : k];
        }
        if (rm_call_one(e, a, mxGetScalar(prhs[2]) != 0.0, &result, &mxGetPr(result)[k]) != 0) {
            return 1;
        }
    }
    plhs[0] = result;
    return 0;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char command[16];
    (void)nlhs;
    if (nrhs < 1 || mxGetString(prhs[0], command, sizeof command) != 0) {
        (void)rm_bad("ricemath_optimsmall_mex", "command name expected");
    } else if (strcmp(command, "version") == 0) {
        plhs[0] = mxCreateString(rm_optimsmall_version());
    } else if (strcmp(command, "functions") == 0) {
        plhs[0] = mxCreateCellMatrix(1, RM_TABLE_LEN);
        for (size_t i = 0; i < RM_TABLE_LEN; i++) {
            mxSetCell(plhs[0], i, mxCreateString(rm_table[i].name));
        }
    } else if (strcmp(command, "call") == 0) {
        (void)rm_call(plhs, nrhs, prhs);
    } else {
        (void)rm_bad(command, "unknown command");
    }
}
