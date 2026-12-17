/* Check the user guide against registered names and live exported UDF results. */
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <minwindef.h>
#include "xll_abi.h"
#include "docs.h"
static int docs_numbers(char *line, size_t capacity, size_t offset, const XLOPER12 *value, size_t count) {
    for (size_t i = 0; i < count; ++i) {
        const XLOPER12 *cell = value->xltype == xltypeMulti ? &value->val.array.lparray[i] : value;
        if (cell->xltype != xltypeNum) { return 0; }
        int used = snprintf(line + offset, capacity - offset, "%s%.12g", i == 0 ? "" : "; ", cell->val.num);
        if (used < 0 || (size_t)used >= capacity - offset) { return 0; }
        offset += (size_t)used;
    }
    return 1;
}
static int docs_result(char *line, size_t capacity, const char *formula, const XLOPER12 *value) {
    int used = snprintf(line, capacity, "%s | ", formula);
    if (used < 0 || (size_t)used >= capacity || value == NULL) { return 0; }
    size_t offset = (size_t)used;
    if (value->xltype == xltypeErr) {
        if (value->val.err != xlerrNum) { return 0; }
        used = snprintf(line + offset, capacity - offset, "#NUM!");
        return used >= 0 && (size_t)used < capacity - offset;
    }
    size_t count = 1;
    if (value->xltype == xltypeMulti) {
        if (value->val.array.rows != 1 || value->val.array.columns < 1 || value->val.array.lparray == NULL) { return 0; }
        count = (size_t)value->val.array.columns;
    } else if (value->xltype != xltypeNum) { return 0; }
    return docs_numbers(line, capacity, offset, value, count);
}
static int docs_examples(HMODULE module, char lines[4][512]) {
    static const struct { unsigned id; const char *formula; double args[6]; size_t count; } examples[] = {
        {3, "=OPTIMSMALL.CHOLESKY_FACTOR({4,2;2,3},2)", {2, 4, 2, 2, 3}, 5},
        {5, "=OPTIMSMALL.COVARIANCE({1;1},2,1,1,{0},{0;0})", {2, 1, 1, 1, 1}, 5},
        {14, "=OPTIMSMALL.LM_WORK_LEN(3,2)", {3, 2}, 2},
        {18, "=OPTIMSMALL.CHOLESKY_LOGDET({2},0)", {0, 2}, 2}
    };
    for (size_t i = 0; i < 4; ++i) {
        FARPROC proc = replay_proc(module, examples[i].id);
        if (proc == NULL || !docs_result(lines[i], 512, examples[i].formula,
                replay_call(proc, examples[i].id, examples[i].args, examples[i].count))) { return 0; }
        puts(lines[i]);
    }
    return 1;
}
static int docs_line(FILE *file, char *line, size_t capacity, unsigned *number) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    ++*number;
    size_t length = strcspn(line, "\r\n");
    if (length >= capacity - 1) { printf("Document line %u is too long\n", *number); return 0; }
    line[length] = '\0'; return 1;
}
static int docs_output(FILE *file, const char lines[4][512], unsigned *number) {
    char actual[2048];
    const char *const expected_lines[] = {"```text", lines[0], lines[1], lines[2], lines[3], "```"};
    for (size_t i = 0; i < 6; ++i) {
        const char *expected = expected_lines[i];
        if (!docs_line(file, actual, sizeof(actual), number)) {
            printf("Document line %u: expected [%s], got end of file\n", *number + 1, expected); return 0;
        }
        if (strcmp(actual, expected) != 0) {
            printf("Document line %u: expected [%s], got [%s]\n", *number, expected, actual); return 0;
        }
    }
    return 1;
}
static int docs_contents(FILE *file, const char lines[4][512]) {
    unsigned found[udf_count] = {0};
    char line[2048]; unsigned number = 0; unsigned blocks = 0;
    while (docs_line(file, line, sizeof(line), &number)) {
        for (size_t i = 0; i < udf_count; ++i) {
            char row[128]; (void)snprintf(row, sizeof(row), "| `%s` |", names[i]);
            if (strstr(line, row) != NULL) { ++found[i]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++blocks;
            if (!docs_output(file, lines, &number)) { return 0; }
        }
    }
    if (ferror(file) != 0 || !feof(file) || blocks != 1) { puts("Document: expected exactly one complete example block"); return 0; }
    for (size_t i = 0; i < udf_count; ++i) {
        if (found[i] != 1) { printf("Document: expected one function table row for %s, got %u\n", names[i], found[i]); return 0; }
    }
    return 1;
}
int docs_check(HMODULE module, const char *path) {
    char lines[4][512];
    if (!docs_examples(module, lines)) { puts("Document: cannot produce UDF example"); return 0; }
    FILE *file = fopen(path, "r");
    if (file == NULL) { printf("Document: cannot open %s\n", path); return 0; }
    int ok = docs_contents(file, (const char (*)[512])lines);
    if (fclose(file) != 0) { ok = 0; }
    return ok;
}
