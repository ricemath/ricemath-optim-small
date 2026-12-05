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
enum Shape { factor, solve, logdet, inverse };
static XLOPER12 *calculate(enum Shape shape, XLOPER12 *a, double dimension, XLOPER12 *b) {
    if (!(dimension >= 1 && dimension <= UINT32_MAX) || floor(dimension) != dimension) { return error(xlerrNum); }
    size_t n = (size_t)dimension;
    if (n > (size_t)INT32_MAX / n || n * n > SIZE_MAX / sizeof(XLOPER12)) { return error(xlerrNum); }
    size_t count = n * n; size_t length = shape == solve ? n : count;
    double *matrix = range(a, count); double *other = NULL; double value = 0;
    if (matrix == NULL) { return error(xlerrNum); }
    if (shape == solve || shape == inverse) { other = range(b, length); }
    if ((shape == solve || shape == inverse) && other == NULL) { release(matrix); return error(xlerrNum); }
    int32_t status = 0;
    switch (shape) {
        case factor: status = rm_optimsmall_cholesky_factor(matrix, count, n, NULL); break;
        case solve: status = rm_optimsmall_cholesky_solve(matrix, count, n, other, length, NULL); break;
        case logdet: status = rm_optimsmall_cholesky_logdet(matrix, count, n, &value, NULL); break;
        case inverse: status = rm_optimsmall_cholesky_inverse(matrix, count, n, other, length, NULL); break;
    }
    const double *numbers = other == NULL ? matrix : other;
    if (shape == logdet) { numbers = &value; }
    XLOPER12 *answer = finish(status, numbers, length, shape == logdet);
    release(other); release(matrix); return answer;
}
#define ARGS_factor XLOPER12 *a, double n
#define ARGS_logdet ARGS_factor
#define ARGS_solve XLOPER12 *a, double n, XLOPER12 *b
#define ARGS_inverse ARGS_solve
#define EXTRA_factor NULL
#define EXTRA_logdet NULL
#define EXTRA_solve b
#define EXTRA_inverse b
#define UDF(fn, id, shape, help) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn(ARGS_##shape); \
    XLOPER12 *WINAPI xll_##fn(ARGS_##shape) { return calculate(shape, a, n, EXTRA_##shape); }
#include "udf_list.h"
#undef UDF
static XLOPER12 text(const char *source, XCHAR *storage) {
    size_t length = strlen(source); if (length > 255) { length = 255; }
    storage[0] = (XCHAR)length;
    for (size_t i = 0; i < length; ++i) { storage[i + 1] = (unsigned char)source[i]; }
    XLOPER12 value = {.val.str = storage, .xltype = xltypeStr}; return value;
}
#define TYPE_factor "QQB$"
#define TYPE_logdet TYPE_factor
#define TYPE_solve "QQBQ$"
#define TYPE_inverse TYPE_solve
static int registration(XLOPER12 *module, const char *fn, const char *id, const char *type, const char *help) {
    const char *texts[] = {fn, type, id, strlen(type) == 4 ? "matrix,n" : "matrix,n,range", "", "ricemath optimsmall", "", "", help, ""};
    XCHAR storage[10][256]; XLOPER12 values[10]; XLOPER12 registered = {0}; XLOPER12 *args[11]; args[0] = module;
    for (size_t i = 0; i < 10; ++i) { values[i] = text(texts[i], storage[i]);
        if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1; }
        args[i + 1] = &values[i]; }
    return Excel12v(xlfRegister, &registered, 11, args) == xlretSuccess && registered.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12"); memcpy((void *)&callback, (const void *)&address, sizeof(callback));
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0}; if (Excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(fn, id, shape, help) ok = registration(&module, "xll_" #fn, "OPTIMSMALL." #id, TYPE_##shape, help) && ok;
#include "udf_list.h"
#undef UDF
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
