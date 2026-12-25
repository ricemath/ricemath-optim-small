/* Interface between the XLL harness host (harness.c) and the document checks (docs.c). */
#ifndef XLL_TESTS_DOCS_H
#define XLL_TESTS_DOCS_H
#include <stddef.h>
#include <minwindef.h>
#include "xll_abi.h"

enum { udf_count = 23 };

/* Defined in harness.c. */
extern const char *const names[udf_count];
void check(int ok);
FARPROC replay_proc(HMODULE module, unsigned id);
XLOPER12 *replay_call(FARPROC proc, unsigned id, const double *a, size_t count);

/* Defined in docs.c: 1 when the guide matches the live exports, else 0. */
int docs_check(HMODULE module, const char *path);

/* Defined in reference.c: replays the NNLS and calibration curve reference data through the new UDFs. */
void reference_check(HMODULE module, const char *nnls_path, const char *curves_path);

#endif
