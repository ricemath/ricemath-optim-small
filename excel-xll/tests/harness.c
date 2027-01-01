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
#include "docs.h"
static unsigned registrations[udf_count];
static unsigned frees;
static unsigned coercions;
static int failures;
const char *const names[] = {
#define UDF(fn, id, shape, help) "OPTIMSMALL." #id,
#include "udf_list.h"
#undef UDF
};
static const char *const types[] = {"QQB$", "QQBQ$", "QQB$", "QQBQ$", "QQBQ$", "QQBBBQQ$", "QQBBQQ$", "QQBQ$", "QQBQ$", "QBB$", "QBB$", "QB$", "QB$", "QQBBQ$", "QQBBQQ$", "QQBBQB$", "QQBBQQQ$", "QBQBB$", "QBQBQBB$", "QBQB$", "QBQBQ$", "QBQBQQBB$", "QBQQQBQB$", "QBQQQQBQB$", "QBQBB$", "QBQBB$", "QBQBQB$", "QBQQBB$", "QQBBQB$", "Q$"};
void check(int ok) { if (!ok) { ++failures; puts("FAIL: harness assertion"); } }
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
    for (size_t i = 0; i < udf_count; ++i) {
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
/* Replay native fixture frames through the DLL's exported cell adapters. */
#include <stdlib.h>
#include <inttypes.h>
#include <math.h>
enum { replay_capacity = 4096 };
static const struct ReplayExport { unsigned id; const char *name; } replay_exports[] = {
    {3,"cholesky_factor"}, {4,"cholesky_solve"}, {5,"covariance"},
    {12,"nelder_mead_work_len"}, {13,"powell_work_len"}, {14,"lm_work_len"},
    {18,"cholesky_logdet"}, {19,"cholesky_inverse"}, {20,"cholesky_rank1_update"},
    {21,"covariance_unscaled"}, {22,"standard_errors"}, {23,"correlation"}, {25,"lm_robust_work_len"}
};
FARPROC replay_proc(HMODULE module, unsigned id) {
    for (size_t i = 0; i < sizeof(replay_exports)/sizeof(*replay_exports); ++i) {
        if (replay_exports[i].id == id) {
            char name[96]; (void)snprintf(name, sizeof(name), "xll_%s", replay_exports[i].name);
            FARPROC proc = GetProcAddress(module, name);
            if (proc == NULL) { printf("Missing UDF for rm_optimsmall_%s\n", replay_exports[i].name); ++failures; }
            return proc;
        }
    }
    return NULL;
}
static size_t replay_numbers(char *text, double *values) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t count = 0; char *context = NULL;
    for (const char *part = strtok_s(text, ",", &context); part != NULL; part = strtok_s(NULL, ",", &context)) {
        char *end = NULL; uint64_t word = strtoull(part, &end, 16);
        if (strlen(part) != 16 || strspn(part, "0123456789abcdefABCDEF") != 16 || end == part || *end != '\0' || count == replay_capacity) { return SIZE_MAX; }
        memcpy(&values[count], &word, sizeof(word)); ++count;
    }
    return count;
}
static XLOPER12 replay_range(XLOPER12 *cells, const double *values, size_t count) {
    for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values == NULL ? 0 : values[i]; }
    XLOPER12 result = {.val.array = {cells, 1, (int32_t)count}, .xltype = xltypeMulti}; return result;
}
static XLOPER12 *replay_dispatch(FARPROC proc, unsigned id, const double *a, size_t count, double n, XLOPER12 *input, XLOPER12 *other, XLOPER12 *work) {
    if (id == 12 || id == 13) {
        XLOPER12 *(WINAPI *fn)(double); memcpy((void *)&fn, (const void *)&proc, sizeof(fn)); return fn(n);
    }
    if (id == 14 || id == 25) {
        if (count != 2) { return NULL; }
        XLOPER12 *(WINAPI *fn)(double, double); memcpy((void *)&fn, (const void *)&proc, sizeof(fn)); return fn(a[0], a[1]);
    }
    if (id == 5) {
        XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double, double, XLOPER12 *, XLOPER12 *);
        memcpy((void *)&fn, (const void *)&proc, sizeof(fn)); return fn(input, a[0], n, a[2], other, work);
    }
    if (id == 21) {
        XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, double, XLOPER12 *, XLOPER12 *);
        memcpy((void *)&fn, (const void *)&proc, sizeof(fn)); return fn(input, a[0], n, other, work);
    }
    if (id == 4 || id == 19 || id == 20 || id == 22 || id == 23) {
        XLOPER12 *(WINAPI *fn)(XLOPER12 *, double, XLOPER12 *);
        memcpy((void *)&fn, (const void *)&proc, sizeof(fn)); return fn(input, n, other);
    }
    XLOPER12 *(WINAPI *fn)(XLOPER12 *, double); memcpy((void *)&fn, (const void *)&proc, sizeof(fn)); return fn(input, n);
}
XLOPER12 *replay_call(FARPROC proc, unsigned id, const double *a, size_t count) {
    static XLOPER12 cells[replay_capacity]; static XLOPER12 extras[replay_capacity]; static XLOPER12 scratch[replay_capacity];
    static XLOPER12 input; static XLOPER12 other; static XLOPER12 work;
    size_t offset = 1;
    if (id == 5) { offset = 3; }
    if (id == 21 || id == 4 || id == 20) { offset = 2; }
    if (count < offset) { return NULL; }
    double n = a[0]; size_t split = count - offset;
    if (id == 4 || id == 20) {
        if (!(a[1] >= 0 && a[1] <= (double)split) || floor(a[1]) != a[1]) { return NULL; }
        split = (size_t)a[1];
    }
    input = replay_range(cells, a + offset, split);
    other = replay_range(extras, a + offset + split, count - offset - split);
    work = replay_range(scratch, NULL, replay_capacity);
    if (id == 5 || id == 21) { n = a[1]; }
    if (id == 19 || id == 22 || id == 23 || id == 5 || id == 21) { other = replay_range(extras, NULL, replay_capacity); }
    return replay_dispatch(proc, id, a, count, n, &input, &other, &work);
}

static int replay_equal(const XLOPER12 *value, const double *expected, size_t count, int status) {
    if (value == NULL) { return 0; }
    if (status != 0) {
        int kind = status & 255;
        return value->xltype == xltypeErr && value->val.err == (kind == 1 || kind == 2 ? xlerrNum : xlerrValue);
    }
    if (value->xltype == xltypeNum) { return count == 1 && bits(value->val.num) == bits(expected[0]); }
    if (value->xltype != xltypeMulti || value->val.array.rows != 1 || value->val.array.columns != (int32_t)count) { return 0; }
    for (size_t i = 0; i < count; ++i) {
        const XLOPER12 *cell = &value->val.array.lparray[i];
        if (cell->xltype != xltypeNum || bits(cell->val.num) != bits(expected[i])) { return 0; }
    }
    return 1;
}
static void replay_examples(HMODULE module) {
    double matrix[] = {2, 0, 1, 2}; double vector[] = {1, 2}; double expected[6];
    const double update_args[] = {2, 4, 2, 0, 1, 2, 1, 2};
    check(rm_optimsmall_cholesky_rank1_update(matrix, 4, 2, vector, 2, NULL) == 0);
    memcpy(expected, matrix, sizeof(matrix)); memcpy(expected + 4, vector, sizeof(vector));
    compare(replay_call(replay_proc(module, 20), 20, update_args, 8), expected, 6);
    const double jac[] = {1, 0, 1, 1, 1, 2}; double cov[4]; double work[6];
    const double scaled_args[] = {3, 2, 0.5, 1, 0, 1, 1, 1, 2};
    const double unit_args[] = {3, 2, 1, 0, 1, 1, 1, 2};
    check(rm_optimsmall_covariance(jac, 6, 3, 2, 0.5, cov, 4, work, 6, NULL) == 0);
    compare(replay_call(replay_proc(module, 5), 5, scaled_args, 9), cov, 4);
    check(rm_optimsmall_covariance_unscaled(jac, 6, 3, 2, cov, 4, work, 6, NULL) == 0);
    compare(replay_call(replay_proc(module, 21), 21, unit_args, 8), cov, 4);
    double cov_args[5] = {2}; memcpy(cov_args + 1, cov, sizeof(cov));
    check(rm_optimsmall_standard_errors(cov, 4, 2, expected, 2, NULL) == 0);
    compare(replay_call(replay_proc(module, 22), 22, cov_args, 5), expected, 2);
    check(rm_optimsmall_correlation(cov, 4, 2, expected, 4, NULL) == 0);
    compare(replay_call(replay_proc(module, 23), 23, cov_args, 5), expected, 4);
    const unsigned ids[] = {12, 13, 14, 25};
    double sizes[] = {(double)rm_optimsmall_nelder_mead_work_len(3), (double)rm_optimsmall_powell_work_len(3),
        (double)rm_optimsmall_lm_work_len(3, 2), (double)rm_optimsmall_lm_robust_work_len(3, 2)};
    const double dimensions[] = {3, 2};
    for (size_t i = 0; i < 4; ++i) {
        FARPROC proc = replay_proc(module, ids[i]); if (proc == NULL) { continue; }
        compare(replay_call(proc, ids[i], dimensions, i < 2 ? 1 : 2), &sizes[i], 1);
        const double invalid[] = {-1, 2};
        check(replay_equal(replay_call(proc, ids[i], invalid, i < 2 ? 1 : 2), NULL, 0, 1));
    }
}
static void replay_line(HMODULE module, char **fields, unsigned *checked, unsigned *skipped, unsigned *differences) {
    if (strcmp(fields[1], "f64") != 0) { return; }
    unsigned id = (unsigned)strtoul(fields[2], NULL, 10); FARPROC proc = replay_proc(module, id);
    if (proc == NULL) { ++*skipped; return; }
    double args[replay_capacity]; double expected[replay_capacity];
    size_t argc = replay_numbers(fields[4], args); size_t count = replay_numbers(fields[5], expected);
    int ok = 0;
    if (argc != SIZE_MAX && count != SIZE_MAX) { ok = replay_equal(replay_call(proc, id, args, argc), expected, count, (int)strtol(fields[6], NULL, 10)); }
    ++*checked;
    if (!ok) {
        if (*differences < 10) { printf("Replay difference: function %u problem %s row %u\n", id, fields[3], *checked); }
        ++*differences; ++failures;
    }
}
static void replay(HMODULE module, const char *path) {
    for (size_t i = 0; i < sizeof(replay_exports)/sizeof(*replay_exports); ++i) { (void)replay_proc(module, replay_exports[i].id); }
    FILE *file = fopen(path, "r");
    if (file == NULL) { puts("Missing replay results file"); ++failures; return; }
    char line[262144]; unsigned rows = 0; unsigned checked = 0; unsigned skipped = 0; unsigned differences = 0; unsigned end = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end = (unsigned)strtoul(line + 4, NULL, 10); break; }
        char *fields[8]; size_t count = 0; char *context = NULL;
        for (char *part = strtok_s(line, "\t\r\n", &context); part != NULL && count < 8; part = strtok_s(NULL, "\t\r\n", &context)) { fields[count++] = part; }
        if (count != 8 || strcmp(fields[0], "R") != 0) { ++failures; continue; }
        ++rows; replay_line(module, fields, &checked, &skipped, &differences);
    }
    check(ferror(file) == 0); check(fclose(file) == 0); check(end == rows && checked > 0);
    printf("XLL replay: %u rows, %u f64 replayed, %u unregistered f64 skipped, %u differences\n", rows, checked, skipped, differences);
}

int main(int argc, char **argv) {
    if (argc < 3) { return 2; }
    WCHAR path[32768]; size_t path_len = strlen(argv[1]);
    if (path_len >= 32768) { return 2; }
    for (size_t i = 0; i <= path_len; ++i) { path[i] = (unsigned char)argv[1][i]; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { printf("LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    int (WINAPI *open_addin)(void); FARPROC proc = symbol(module, "xlAutoOpen"); memcpy((void *)&open_addin, (const void *)&proc, sizeof(proc));
    if (open_addin == NULL) { return 1; } check(open_addin() == 1);
    for (size_t i = 0; i < udf_count; ++i) { check(registrations[i] == 1); }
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
    reference_check(module, argc > 5 ? argv[5] : "tests/data/nnls.tsv", argc > 6 ? argv[6] : "tests/data/calibration_curves.tsv");
    if (failures == 0) { check(docs_check(module, argc > 4 ? argv[4] : "docs/excel-xll.md")); }
    check(coercions > 0 && frees > 0);
    check(FreeLibrary(module) != 0); printf("XLL: 30 registrations, C bit comparisons, invalid inputs: %d failures\n", failures);
    return failures == 0 ? 0 : 1;
}
