# C library of ricemath-optim-small

The full page is docs/c-api.md. The header is include/ricemath_optimsmall.h.

## Number types

The plain functions take `double`. Each function that takes real numbers and a callback has two more forms.
`rm_optimsmall_NAME_f32` takes and gives `float`. `rm_optimsmall_NAME_ratio` takes the struct
`rm_ratio { int64_t num; int64_t den; }` for each real input. `rm_optimsmall_NAME_i64` takes an `int64_t`
for each real input. The `_i64` form is necessary because C changes an `int64_t` to `double` with no
message, also above 2^53, and the number is then wrong. An `int32_t` goes into `_i64` with no loss.

These forms give the result of the plain function, rounded. A ratio with a denominator of 0, or an integer
(or a numerator or denominator) above 2^53, is an error with status `1 + 256 * (position + 1)`; the
position is the place of the argument, and the detail names it. The forms come from `docs/number-forms.tsv`
and are written by `tools/gen_capi_forms.py`.

```c
#include "ricemath_optimsmall.h"
#include <stdio.h>

static double square(double x, void *ctx) { (void)ctx; return x * x; }

int main(void) {
    double d = 0.0;
    uint32_t n = 0;
    rm_ratio three = {3, 1};
    int64_t big = 9007199254740993; /* 2^53 + 1 */
    int32_t s = rm_optimsmall_derivative_richardson_i64(square, NULL, 2, &d, &n, NULL);
    printf("i64: status %d, slope %.3f\n", (int)s, d);
    s = rm_optimsmall_derivative_richardson_ratio(square, NULL, three, &d, &n, NULL);
    printf("ratio: status %d, slope %.3f\n", (int)s, d);
    s = rm_optimsmall_derivative_richardson_i64(square, NULL, big, &d, &n, NULL);
    printf("2^53 + 1: status %d\n", (int)s);
    return 0;
}
```

```text
i64: status 0, slope 4.000
ratio: status 0, slope 6.000
2^53 + 1: status 769
```

The forms `_ratio` and `_i64` exist for `bracket_min`, `golden`, `brent_min` and
`derivative_richardson`. The function `rm_optimsmall_jacobian_fd` has no number form here: its real inputs are arrays,
and a converted copy would need an allocation by the library. The functions with no callback and the
functions with a list, a structure or an array as input keep the plain form and `_f32` only.
