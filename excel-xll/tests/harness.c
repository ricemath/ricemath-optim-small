/* Independent Windows host: registration and C ABI bit comparisons. */
/* Keep stddef.h before Windows headers so include-cleaner sees the size_t provider. */
#include <stddef.h>
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "xll_abi.h"
#include "ricemath_optimsmall.h"
static unsigned registrations[13];
static unsigned frees;
static unsigned coercions;
static int failures;
static const char *const names[] = {
#define UDF(fn, id, shape, help) "OPTIMSMALL." #id,
#include "udf_list.h"
#undef UDF
};
static const char *const types[] = {"QQB$", "QQBQ$", "QQB$", "QQBQ$", "QQBQ$", "QQBBBQQ$", "QQBBQQ$", "QQBQ$", "QQBQ$", "QBB$", "QBB$", "QB$", "QB$"};
static void check(int ok) { if (!ok) { ++failures; puts("FAIL: harness assertion"); } }
static int equal_text(const XLOPER12 *value, const char *text) {
    size_t length = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != length) { return 0; }
    for (size_t i = 0; i < length; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR module[] = {8, 't','e','s','t','.','x','l','l'};
    if (fn == xlGetName && count == 0) { result->xltype = xltypeStr; result->val.str = module; return xlretSuccess; }
    if (fn == xlFree && count == 1) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count == 2 && args[1]->val.w == xltypeMulti) { ++coercions; *result = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count != 11) { return 1; }
    int found = 0;
    for (size_t i = 0; i < 13; ++i) {
        if (equal_text(args[3], names[i])) {
            ++registrations[i]; found = 1; check(equal_text(args[2], types[i]));
            check(equal_text(args[6], "ricemath optimsmall"));
            check(args[9]->val.str[0] > 0);
        }
    }
    check(found); result->xltype = xltypeNum; result->val.num = 1; return xlretSuccess;
}
static FARPROC symbol(HMODULE module, const char *name) { FARPROC proc = GetProcAddress(module, name); check(proc != NULL); return proc; }
static uint64_t bits(double value) { uint64_t word = 0; memcpy(&word, &value, sizeof(word)); return word; }
static void compare(const XLOPER12 *result, const double *expected, size_t length) {
    check(result != NULL); if (result == NULL) { return; }
    if (length == 1 && result->xltype == xltypeNum) { check(bits(result->val.num) == bits(*expected)); return; }
    check(result->xltype == xltypeMulti); if (result->xltype != xltypeMulti) { return; }
    check(result->val.array.rows == 1 && result->val.array.columns == (int32_t)length);
    for (size_t i = 0; i < length; ++i) {
        if (i >= (size_t)result->val.array.columns) { break; }
        check(result->val.array.lparray[i].xltype == xltypeNum);
        check(bits(result->val.array.lparray[i].val.num) == bits(expected[i]));
    }
}
#include "replay.c" // NOLINT(bugprone-suspicious-include)
/* The gate compiles one host translation unit, including its document checks. */
#define HARNESS_DOCS "docs.c"
#include HARNESS_DOCS
#undef HARNESS_DOCS
int main(int argc, char **argv) {
    if (argc < 3) { return 2; }
    WCHAR path[32768]; size_t path_len = strlen(argv[1]);
    if (path_len >= 32768) { return 2; }
    for (size_t i = 0; i <= path_len; ++i) { path[i] = (unsigned char)argv[1][i]; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { printf("LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    int (WINAPI *open_addin)(void); FARPROC proc = symbol(module, "xlAutoOpen"); memcpy((void *)&open_addin, (const void *)&proc, sizeof(proc));
    if (open_addin == NULL) { return 1; } check(open_addin() == 1);
    for (size_t i = 0; i < 13; ++i) { check(registrations[i] == 1); }
    const double matrix[] = {4, 2, 2, 3}; double factor[] = {4, 2, 2, 3};
    double rhs[] = {2, 5}; double inverse[4]; double determinant = 0;
    check(rm_optimsmall_cholesky_factor(factor, 4, 2, NULL) == 0);
    XLOPER12 cells[4] = {0}; XLOPER12 extra[4] = {0};
    XLOPER12 input = {.val.array = {cells, 2, 2}, .xltype = xltypeMulti};
    XLOPER12 other = {.val.array = {extra, 1, 2}, .xltype = xltypeMulti};
    for (size_t i = 0; i < 4; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = matrix[i]; extra[i].xltype = xltypeNum; }
    XLOPER12 *(WINAPI *two)(XLOPER12 *, double);
    XLOPER12 *(WINAPI *three)(XLOPER12 *, double, XLOPER12 *);
    proc = symbol(module, "xll_cholesky_factor"); memcpy((void *)&two, (const void *)&proc, sizeof(proc)); if (two == NULL) { return 1; }
    compare(two(&input, 2), factor, 4);
    check(two(&input, 0)->val.err == xlerrNum); check(two(&input, 1.5)->xltype == xltypeErr);
    check(two(&input, 4294967296.0)->val.err == xlerrNum);
    cells[0].val.num = -1; check(two(&input, 2)->val.err == xlerrValue);
    for (size_t i = 0; i < 4; ++i) { cells[i].val.num = factor[i]; }
    extra[0].val.num = rhs[0]; extra[1].val.num = rhs[1];
    check(rm_optimsmall_cholesky_solve(factor, 4, 2, rhs, 2, NULL) == 0);
    proc = symbol(module, "xll_cholesky_solve"); memcpy((void *)&three, (const void *)&proc, sizeof(proc)); if (three == NULL) { return 1; }
    compare(three(&input, 2, &other), rhs, 2); check(three(&input, 0, &other)->val.err == xlerrNum);
    other.val.array.columns = 1; check(three(&input, 2, &other)->val.err == xlerrNum); other.val.array.columns = 4;
    check(rm_optimsmall_cholesky_logdet(factor, 4, 2, &determinant, NULL) == 0);
    proc = symbol(module, "xll_cholesky_logdet"); memcpy((void *)&two, (const void *)&proc, sizeof(proc)); if (two == NULL) { return 1; }
    compare(two(&input, 2), &determinant, 1); check(two(&input, 0)->val.err == xlerrNum);
    check(rm_optimsmall_cholesky_inverse(factor, 4, 2, inverse, 4, NULL) == 0);
    proc = symbol(module, "xll_cholesky_inverse"); memcpy((void *)&three, (const void *)&proc, sizeof(proc)); if (three == NULL) { return 1; }
    compare(three(&input, 2, &other), inverse, 4); check(three(&input, 0, &other)->val.err == xlerrNum);
    replay(module, argv[2]);
    if (failures == 0) { replay_examples(module); }
    if (failures == 0) { docs_check(module, argc > 4 ? argv[4] : "docs/excel-xll.md"); }
    check(coercions > 0 && frees > 0);
    check(FreeLibrary(module) != 0); printf("XLL: thirteen registrations, C bit comparisons, invalid inputs: %d failures\n", failures);
    return failures == 0 ? 0 : 1;
}
