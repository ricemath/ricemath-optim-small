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
static int rm_call_one(const rm_entry *e, const double *a, int single, rm_value *v)
{
    rm_optimsmall_error_detail d;
    (void)memset(&d, 0, sizeof d);
    for (int j = 0; j < e->nargs; j++) {
        if (rm_arg_ok(e->kinds[j], a[j]) == 0) {
            return rm_bad(e->name, "argument is not an integer in range");
        }
    }
    int status = e->call(a, single, v, &d);
    if (status != 0) {
        char id[96];
        const char *kind = rm_optimsmall_error_kind_name(status);
        (void)snprintf(id, sizeof id, "ricemath:optimsmall:%s", kind);
        mexErrMsgIdAndTxt(id, "%s: %s (%s)", kind, d.reason, d.field);
    }
    return status;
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
static int rm_apply(const rm_entry *e, const mxArray *prhs[], size_t count, mxArray **result)
{
    mxArray *output = *result;
    for (size_t k = 0; k < count; k++) {
        double a[RM_MAX_ARGS] = {0};
        rm_value v = {0};
        for (int j = 0; j < e->nargs; j++) {
            a[j] = mxGetPr(prhs[3 + j])[(mxGetNumberOfElements(prhs[3 + j]) == 1) ? 0 : k];
        }
        if (rm_call_one(e, a, mxGetScalar(prhs[2]) != 0.0, &v) != 0) {
            return 1;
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
    if (rm_shape(e, prhs, &shape, &count) != 0) {
        return 1;
    }
    const mwSize one[2] = {1, 1};
    mxArray *result = mxCreateNumericArray((shape == NULL) ? 2 : mxGetNumberOfDimensions(shape),
                                           (shape == NULL) ? one : mxGetDimensions(shape),
                                           mxDOUBLE_CLASS, mxREAL);
    if (rm_apply(e, prhs, count, &result) != 0) {
        mxDestroyArray(result);
        return 1;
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
        plhs[0] = mxCreateCellMatrix(1, (mwSize)RM_TABLE_LEN);
        for (size_t i = 0; i < RM_TABLE_LEN; i++) {
            mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rm_table[i].name));
        }
    } else if (strcmp(command, "call") == 0) {
        (void)rm_call(plhs, nrhs, prhs);
    } else {
        (void)rm_bad(command, "unknown command");
    }
}
