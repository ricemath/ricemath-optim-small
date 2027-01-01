# ricemath_optimsmall: the library for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-optim-small/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-optim-small/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-optim-small/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-optim-small/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-optim-small/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-optim-small/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-optim-small/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-optim-small/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-optim-small/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-optim-small/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-optim-small/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-optim-small/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-optim-small/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-optim-small/blob/main/vb/README.md)

This library finds the best value of something. For example, it finds the lowest point of a curve. It also fits a curve to measured data.
You give it a rule that calculates a number. It tries many inputs and tells you which input gives the lowest number.
Engineers, scientists and programmers use it when they must tune a design or fit a model to measurements.

This page is for people who write COBOL. You need no knowledge of Rust. The calculations run in the library `ricemath-optim-small`. Your COBOL program calls it with `CALL`. The copybooks in the folder `cobol/copybooks` give the record layouts and the codes.

## Install

You need GnuCOBOL 3 or later (the compiler `cobc`), a C compiler and Rust, to build the C library once.

```sh
git clone https://github.com/ricemath/ricemath-optim-small
cd ricemath-optim-small
cargo build --release -p ricemath-optim-small-capi
```

Compile your program with the copybooks, the adapter `cobol/shim/rmcobol_shim.c` and the library:

```sh
cobc -x -free -fstatic-call -I cobol/copybooks -o myprogram myprogram.cob \
  cobol/shim/rmcobol_shim.c target/release/libricemath_optim_small_capi.a -ldl -lpthread -lm
```

To run all the tests of the COBOL folder, run `sh cobol/run_tests.sh`.

## Example

Find the lowest point of the rule (x - 2) squared, between 0 and 5. The lowest point is at 2. Then make one wrong call: both limits are the same number.

```cobol
*> Find the lowest point of the rule (x - 2)^2 between 0 and 5, then make one wrong call.
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMCONST.
COPY RMSTRUCT.
01 FN-1-PTR     USAGE POINTER.
01 CTX-BLOCK.
   05 CTX-CB    USAGE PROCEDURE-POINTER.
   05 CTX-USER  USAGE POINTER.
01 LOW          COMP-2 VALUE 0.0.
01 HIGH         COMP-2 VALUE 5.0.
01 STATUS-CODE  USAGE SIGNED-INT.
01 KIND         USAGE SIGNED-INT.
01 NAME-PTR     USAGE POINTER.
01 NAME-BUF     PIC X(40) BASED.
01 NAME-OUT     PIC X(40).
01 SHOWN        PIC -9.9999.
01 KIND-SHOWN   PIC 9.
PROCEDURE DIVISION.
MAIN-PARA.
    CALL "rmcob_fn_1_ptr" RETURNING FN-1-PTR
    SET CTX-CB TO ENTRY "BOWL"
    SET CTX-USER TO NULL
    CALL "rm_optimsmall_options_default" USING RM-OPTIONS RM-ERROR-DETAIL
        RETURNING STATUS-CODE
    CALL "rm_optimsmall_brent_min" USING BY VALUE FN-1-PTR
        BY REFERENCE CTX-BLOCK BY VALUE LOW HIGH
        BY REFERENCE RM-OPTIONS RM-SCALAR RM-ERROR-DETAIL
        RETURNING STATUS-CODE
    IF STATUS-CODE = RM-OK
        MOVE RM-SCALAR-X TO SHOWN
        DISPLAY "lowest point: " SHOWN
        MOVE RM-SCALAR-VALUE TO SHOWN
        DISPLAY "value:        " SHOWN
    END-IF
    *> a wrong call: both limits are the same number
    MOVE 5.0 TO LOW
    CALL "rm_optimsmall_brent_min" USING BY VALUE FN-1-PTR
        BY REFERENCE CTX-BLOCK BY VALUE LOW HIGH
        BY REFERENCE RM-OPTIONS RM-SCALAR RM-ERROR-DETAIL
        RETURNING STATUS-CODE
    CALL "rm_optimsmall_error_kind" USING BY VALUE STATUS-CODE RETURNING KIND
    CALL "rm_optimsmall_error_kind_name" USING BY VALUE STATUS-CODE
        RETURNING NAME-PTR
    SET ADDRESS OF NAME-BUF TO NAME-PTR
    UNSTRING NAME-BUF DELIMITED BY X"00" INTO NAME-OUT
    MOVE KIND TO KIND-SHOWN
    DISPLAY "kind " KIND-SHOWN ": " FUNCTION TRIM(NAME-OUT)
    UNSTRING RM-DETAIL-FIELD DELIMITED BY X"00" INTO NAME-OUT
    DISPLAY "field: " FUNCTION TRIM(NAME-OUT)
    STOP RUN.
END PROGRAM EXAMPLE.

IDENTIFICATION DIVISION.
PROGRAM-ID. BOWL.
DATA DIVISION.
LINKAGE SECTION.
01 XG.
   05 X COMP-2 OCCURS 1.
01 N USAGE UNSIGNED-LONG.
01 OG.
   05 O COMP-2 OCCURS 1.
01 OL USAGE UNSIGNED-LONG.
01 CTX USAGE POINTER.
PROCEDURE DIVISION USING XG BY VALUE N BY REFERENCE OG BY VALUE OL BY VALUE CTX.
    COMPUTE O(1) = (X(1) - 2.0) ** 2
    GOBACK.
END PROGRAM BOWL.
```

Output:

```
lowest point:  2.0000
value:         0.0000
kind 1: invalid_input
field: b
```

## Errors

Every call gives back a status in `RETURNING`. `RM-OK` (0) means success. Your program does not stop when the library rejects an input, so test the status after each call.

`rm_optimsmall_error_kind` gives the kind of fault: 1 bad input, 2 value not finite, 3 limit of iterations reached, 4 matrix not positive definite, 5 missing pointer, 6 internal fault, 7 unknown. `rm_optimsmall_error_kind_name` gives its name as a C text that ends at the first null character.

The record `RM-ERROR-DETAIL` holds more about the fault. Its fields `RM-DETAIL-FIELD` (the name of the input) and `RM-DETAIL-REASON` are C texts that end at the first null character.

If your rule gives no number, or a number that is not finite, the call ends with kind 2 and your program goes on. No error crosses the C call.

## Functions

A rule with one or several inputs must give back a number. A COBOL program cannot return a number to C. So the adapter `rmcob_fn_1_ptr` (one input) and `rmcob_fn_n_ptr` (several inputs) call your program for you. Put a record `CTX-BLOCK` in working storage: a `PROCEDURE-POINTER` that you set with `SET CTX-CB TO ENTRY "YOURRULE"` and a `POINTER` for your own use. Pass `BY VALUE FN-N-PTR` (the pointer that the adapter gives) and `BY REFERENCE CTX-BLOCK`. Your program has the arguments `x` (by reference), `n` (by value), `out` (by reference, at least one place), `out-len` (by value) and `ctx` (by value), and it writes the result to `out(1)`.

The rules for fitting (`residual` and `jacobian`) are COBOL programs with the same arguments. They need no adapter: pass `BY VALUE` a `PROCEDURE-POINTER` that you set with `SET ... TO ENTRY`. They write `m` residuals, or `m` times `n` slopes row by row, to `out`.

Numbers are `COMP-2` (64 bits) and counts are `UNSIGNED-LONG`. The tables are plain `COMP-2` tables. Get the default settings with `rm_optimsmall_options_default`, then change `RM-XTOL-ABS`, `RM-XTOL-REL`, `RM-FTOL-ABS`, `RM-FTOL-REL`, `RM-GTOL`, `RM-MAX-ITER` or `RM-MAX-EVALS` in `RM-OPTIONS`.

The functions below use the units of your own rule. A slope has the units of the result per unit of the input.

### `version`

Gives the version text of the C library as a pointer to a null-terminated string.
It takes no arguments and has no error-detail record. The library owns the text;
do not change it or free it. `cobol/tests/check.cob` checks that the pointer is not null.

```cobol
CALL "rm_optimsmall_version" RETURNING VER-PTR
```

Declare `VER-PTR` as `USAGE POINTER`. Set the address of a based `PIC X` field
to this pointer and read up to the first null character, as in the error-name example.

### `golden`

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits. Use it when your curve is rough and you want a safe search.

```cobol
CALL "rm_optimsmall_golden" USING BY VALUE FN-1-PTR BY REFERENCE CTX-BLOCK BY VALUE A B BY REFERENCE RM-OPTIONS RM-SCALAR RM-ERROR-DETAIL
```

Inputs: `f`: your rule, through the adapter (see Functions). `a`, `b`: the limits of the search, in the units of the input. `RM-OPTIONS`: the settings.

Result: `RM-SCALAR`: `RM-SCALAR-X` (the lowest point), `RM-SCALAR-VALUE`, `RM-SCALAR-LO` and `RM-SCALAR-HI` (the interval that holds it), the iterations, the evaluations and the stop reason.

### `brent_min`

**In plain words:** Finds the lowest point of a curve with one valley, between two known limits, with few calls of your rule. Use it when your curve is smooth.

```cobol
CALL "rm_optimsmall_brent_min" USING BY VALUE FN-1-PTR BY REFERENCE CTX-BLOCK BY VALUE A B BY REFERENCE RM-OPTIONS RM-SCALAR RM-ERROR-DETAIL
```

Inputs: The same as `golden`.

Result: The same as `golden`.

### `bracket_min`

**In plain words:** Finds an interval that surely holds a valley, when you only know two start points. Use it before `golden` or `brent_min` when you do not know where to search.

```cobol
CALL "rm_optimsmall_bracket_min" USING BY VALUE FN-1-PTR BY REFERENCE CTX-BLOCK BY VALUE A B BY REFERENCE RM-OPTIONS RM-BRACKET RM-ERROR-DETAIL
```

Inputs: `f`: your rule. `a`, `b`: two start points, in the units of the input.

Result: `RM-BRACKET`: the three points `RM-BRACKET-A`, `-B`, `-C`, their values `-FA`, `-FB`, `-FC`, and the evaluations. The middle point has the lowest value.

### `nelder_mead`

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it for rough or noisy rules.

```cobol
CALL "rm_optimsmall_nelder_mead" USING BY VALUE FN-N-PTR BY REFERENCE CTX-BLOCK X-GRP BY VALUE XLEN BY REFERENCE RM-OPTIONS WORK-GRP BY VALUE WLEN BY REFERENCE RM-MINIMUM RM-ERROR-DETAIL
```

Inputs: `f`: your rule, through the adapter. `x`: the start point, replaced by the answer. `work`: a table of `nelder_mead_work_len(n)` numbers or more.

Result: `x` holds the lowest point. `RM-MINIMUM`: `RM-MIN-VALUE`, the iterations, the evaluations and the stop reason.

### `nelder_mead_work_len`

**In plain words:** Tells you how many spare numbers `nelder_mead` needs. Call it before you make the `work` list.

```cobol
CALL "rm_optimsmall_nelder_mead_work_len" USING BY VALUE N RETURNING SZ
```

Inputs: `n`: the number of inputs.

Result: The size of the `work` table that `nelder_mead` needs, in numbers.

### `powell`

**In plain words:** Finds the inputs that give the lowest value, when your rule has a few inputs and you cannot give its slopes. Use it when the rule is smooth.

```cobol
CALL "rm_optimsmall_powell" USING BY VALUE FN-N-PTR BY REFERENCE CTX-BLOCK X-GRP BY VALUE XLEN BY REFERENCE RM-OPTIONS WORK-GRP BY VALUE WLEN BY REFERENCE RM-MINIMUM RM-ERROR-DETAIL
```

Inputs: The same as `nelder_mead`, with `powell_work_len(n)` for the size of `work`.

Result: The same as `nelder_mead`.

### `powell_work_len`

**In plain words:** Tells you how many spare numbers `powell` needs. Call it before you make the `work` list.

```cobol
CALL "rm_optimsmall_powell_work_len" USING BY VALUE N RETURNING SZ
```

Inputs: `n`: the number of inputs.

Result: The size of the `work` table that `powell` needs, in numbers.

### `nelder_mead_bounded`

**In plain words:** Finds the lowest point of a rule with several inputs when each input must stay between a lower and an upper limit. It needs no slopes.

```cobol
CALL "rm_optimsmall_nelder_mead_bounded" USING BY VALUE FN-N-PTR BY REFERENCE CTX-BLOCK X-GRP BY VALUE XLEN BY REFERENCE LO-GRP BY VALUE LLEN BY REFERENCE HI-GRP BY VALUE ULEN BY REFERENCE RM-OPTIONS WORK-GRP BY VALUE WLEN BY REFERENCE RM-MINIMUM RM-ERROR-DETAIL
```

Inputs: The same as `nelder_mead`, plus `lower` and `upper`: one limit for each input, in the units of that input. The start point must be inside the limits, and each lower limit must be below its upper limit.

Result: The same as `nelder_mead`. The answer is inside the limits.

### `powell_bounded`

**In plain words:** Finds the lowest point of a rule with several inputs when each input must stay between a lower and an upper limit. It needs no slopes. It often needs fewer calls than `nelder_mead_bounded` on smooth rules.

```cobol
CALL "rm_optimsmall_powell_bounded" USING BY VALUE FN-N-PTR BY REFERENCE CTX-BLOCK X-GRP BY VALUE XLEN BY REFERENCE LO-GRP BY VALUE LLEN BY REFERENCE HI-GRP BY VALUE ULEN BY REFERENCE RM-OPTIONS WORK-GRP BY VALUE WLEN BY REFERENCE RM-MINIMUM RM-ERROR-DETAIL
```

Inputs: The same as `nelder_mead_bounded`.

Result: The same as `nelder_mead_bounded`.

### `levenberg_marquardt`

**In plain words:** Fits a model to your measurements, when you can give the slopes of the model. Use it to find the model values that match your data best.

```cobol
CALL "rm_optimsmall_levenberg_marquardt" USING BY VALUE RES-PTR JAC-PTR NULLP BY REFERENCE X-GRP BY VALUE XLEN M BY REFERENCE RM-OPTIONS WORK-GRP BY VALUE WLEN BY REFERENCE RM-MINIMUM RM-ERROR-DETAIL
```

Inputs: `residual`: a COBOL program that writes the `m` residuals (model minus measurement). `jacobian`: a COBOL program that writes the slopes, row by row. `x`: the start values, replaced by the fit. `m`: the number of measurements. `work`: `lm_work_len(m, n)` numbers or more.

Result: `x` holds the fit. `RM-MINIMUM`: `RM-MIN-VALUE` (half the sum of squares), the iterations, the evaluations, the Jacobians and the stop reason.

### `levenberg_marquardt_fd`

**In plain words:** Fits a model to your measurements, when you cannot give the slopes of the model. The library finds the slopes for you. Use it when slopes are hard to write.

```cobol
CALL "rm_optimsmall_levenberg_marquardt_fd" USING BY VALUE RES-PTR NULLP BY REFERENCE X-GRP BY VALUE XLEN M BY REFERENCE RM-OPTIONS WORK-GRP BY VALUE WLEN BY REFERENCE RM-MINIMUM RM-ERROR-DETAIL
```

Inputs: The same as `levenberg_marquardt`, but there is no `jacobian` program: the library finds the slopes.

Result: The same as `levenberg_marquardt`.

### `levenberg_marquardt_weighted`

**In plain words:** Fits a model to measurements when some measurements are more sure than others. Each measurement gets a weight. A high weight makes the fit follow that measurement more.

```cobol
CALL "rm_optimsmall_levenberg_marquardt_weighted" USING BY VALUE RES-PTR JAC-PTR NULLP BY REFERENCE WT-GRP BY VALUE WLEN2 BY REFERENCE X-GRP BY VALUE XLEN M BY REFERENCE RM-OPTIONS WORK-GRP BY VALUE WLEN BY REFERENCE RM-MINIMUM RM-ERROR-DETAIL
```

Inputs: The same as `levenberg_marquardt`, plus `weights`: `m` numbers, one for each measurement. Give the plain residuals; the library applies the weights.

Result: The same as `levenberg_marquardt`.

### `levenberg_marquardt_robust`

**In plain words:** Fits a model to measurements when a few measurements are wrong. A loss rule makes the large misses count less, so a wrong measurement pulls the fit less.

```cobol
CALL "rm_optimsmall_levenberg_marquardt_robust" USING BY VALUE RES-PTR JAC-PTR NULLP LOSS FSCALE BY REFERENCE X-GRP BY VALUE XLEN M BY REFERENCE RM-OPTIONS WORK-GRP BY VALUE WLEN BY REFERENCE RM-MINIMUM RM-ERROR-DETAIL
```

Inputs: The same as `levenberg_marquardt`, plus `loss`: 0 linear, 1 soft L1, 2 Huber, 3 Cauchy, 4 arctan; and `f_scale`: the size of a miss that still counts as normal, in the units of the residual (above zero). `work`: `lm_robust_work_len(m, n)` numbers or more.

Result: The same as `levenberg_marquardt`. `RM-MIN-VALUE` is the value of the loss.

### `lm_work_len`

**In plain words:** Tells you how many spare numbers the two fitting functions need. Call it before you make the `work` list.

```cobol
CALL "rm_optimsmall_lm_work_len" USING BY VALUE M N RETURNING SZ
```

Inputs: `m`: the number of measurements. `n`: the number of values to fit.

Result: The size of the `work` table that the fits need, in numbers.

### `covariance`

**In plain words:** Tells you how uncertain your fitted values are. Use it after a fit, to give error bars to the values.

```cobol
CALL "rm_optimsmall_covariance" USING J-GRP BY VALUE JLEN M N COST BY REFERENCE COV-GRP BY VALUE CLEN BY REFERENCE WORK-GRP BY VALUE WLEN BY REFERENCE RM-ERROR-DETAIL
```

Inputs: `jac`: the slopes at the fit, row by row (`m` rows, `n` columns). `cost`: half the sum of squares of the residuals at the fit.

Result: `cov`: the `n` by `n` table of the covariance of the fitted values, row by row. The square root of a diagonal place is the error of that value, in the units of that value.

### `gradient_fd`

**In plain words:** Finds the slopes of a rule with several inputs, at one point. Use it to check a slope or to feed a method that needs slopes.

```cobol
CALL "rm_optimsmall_gradient_fd" USING BY VALUE FN-N-PTR BY REFERENCE CTX-BLOCK X-GRP BY VALUE XLEN BY REFERENCE G-GRP BY VALUE GLEN BY REFERENCE EVALS RM-ERROR-DETAIL
```

Inputs: `f`: your rule, through the adapter. `x`: the point. `g`: the output table, at least as long as `x`.

Result: `g` holds the slopes, in the units of the result per unit of each input. `evals`: the number of calls of `f`.

### `gradient_richardson`

**In plain words:** Finds the slopes of a rule with several inputs, at one point, with a method that is more exact than `gradient_fd`. Use it when `gradient_fd` is not exact enough.

```cobol
CALL "rm_optimsmall_gradient_richardson" USING BY VALUE FN-N-PTR BY REFERENCE CTX-BLOCK X-GRP BY VALUE XLEN BY REFERENCE G-GRP BY VALUE GLEN BY REFERENCE EVALS RM-ERROR-DETAIL
```

Inputs: The same as `gradient_fd`.

Result: The same as `gradient_fd`.

### `derivative_richardson`

**In plain words:** Finds the slope of a rule with one input, at one point, with a method that is more exact than a plain difference. Use it to check a slope or to feed a method that needs a slope.

```cobol
CALL "rm_optimsmall_derivative_richardson" USING BY VALUE FN-1-PTR BY REFERENCE CTX-BLOCK BY VALUE X BY REFERENCE OUT EVALS RM-ERROR-DETAIL
```

Inputs: `f`: your rule, through the adapter. `x`: the point, in the units of the input.

Result: `out`: the slope, in the units of the result per unit of the input. `evals`: the number of calls (4).

### `jacobian_fd`

**In plain words:** Finds the table of slopes of a rule that gives several results, at one point. Use it to find slopes for a fit when you cannot write them.

```cobol
CALL "rm_optimsmall_jacobian_fd" USING BY VALUE RES-PTR NULLP BY REFERENCE X-GRP BY VALUE XLEN BY REFERENCE R0-GRP BY VALUE M BY REFERENCE JAC-GRP BY VALUE JLEN BY REFERENCE WORK-GRP BY VALUE WLEN BY REFERENCE EVALS RM-ERROR-DETAIL
```

Inputs: `residual`: your COBOL program for the residuals. `x`: the point. `r0`: the residuals at `x`. `jac`: the output table of `m` times `n` places.

Result: `jac` holds the slopes, row by row. `evals`: the number of calls.

### `hessian_fd`

**In plain words:** Finds how fast the slopes of a rule change, at one point. The answer is a square table with one row and one column for each input. Use it to see how sharp a valley is.

```cobol
CALL "rm_optimsmall_hessian_fd" USING BY VALUE FN-N-PTR BY REFERENCE CTX-BLOCK X-GRP BY VALUE XLEN BY REFERENCE H-GRP BY VALUE HLEN BY REFERENCE EVALS RM-ERROR-DETAIL
```

Inputs: `f`: your rule, through the adapter. `x`: the point. `h`: the output table, at least `n` times `n` places.

Result: `h` holds the second slopes, row by row (the table is symmetric). `evals`: the number of calls of `f`.

### `cholesky_factor`

**In plain words:** Splits a symmetric matrix into a triangle that you can reuse. Use it as the first step to solve equations with that matrix, as many times as you wish.

```cobol
CALL "rm_optimsmall_cholesky_factor" USING A-GRP BY VALUE ALEN N BY REFERENCE RM-ERROR-DETAIL
```

Inputs: `a`: the `n` by `n` symmetric matrix, row by row. Only the lower part is read.

Result: `a` holds the factor `L` in its lower part. It fails with kind 4 when the matrix is not positive definite.

### `cholesky_solve`

**In plain words:** Solves a set of equations that has a symmetric matrix, after you have split the matrix. Use it for each new right-hand side.

```cobol
CALL "rm_optimsmall_cholesky_solve" USING A-GRP BY VALUE ALEN N BY REFERENCE B-GRP BY VALUE BLEN BY REFERENCE RM-ERROR-DETAIL
```

Inputs: `a`: the factor from `cholesky_factor`. `b`: the right side, `n` numbers.

Result: `b` is replaced by the solution.

Also in the library, and tested in `cobol/tests/check.cob`: `cholesky_logdet`, `cholesky_inverse`, `cholesky_rank1_update`, `covariance_unscaled`, `standard_errors` and `correlation`. Each has the same form as `cholesky_solve`, with a table in and a table or a number out.

### `bfgs`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule, when you can give the slopes. It needs far fewer calls than a method without slopes.

```cobol
CALL "rm_optimsmall_bfgs" USING BY VALUE GRAD-PTR BY REFERENCE CTX-BLOCK X-GRP BY VALUE XLEN BY REFERENCE RM-OPTIONS WORK-GRP BY VALUE WLEN BY REFERENCE RM-MINIMUM RM-ERROR-DETAIL RETURNING ST
```

Inputs: `GRAD-PTR`: the pointer that `CALL "rmcob_fn_grad_ptr" RETURNING GRAD-PTR` gives. `CTX-BLOCK`: as for `nelder_mead`. Your program has the arguments `x`, `n`, `out`, `out-len` and `ctx` of the other rules. It writes the `n` slopes to `out(1)` to `out(n)` and the value to `out(n + 1)`. `x`: the start point, replaced by the answer. `RM-OPTIONS`: the settings. Set `RM-GTOL` (the default is 0): the run stops when the largest slope is at most `RM-GTOL`. `work`: a table of `bfgs_work_len(n)` numbers or more; its first `n` times `n` places hold an estimate of the inverse of the second-derivative matrix.

Result: `ST` is 0 when the run is good. `RM-MINIMUM` holds the value, the count of calls and the stop reason. An error in your program cannot cross the call: a rule that writes no value gives NaN, and the library answers with the status `non-finite value`. A `work` table that is too short gives `invalid input`.

### `bfgs_fd`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule when you cannot give the slopes. The library finds the slopes by central differences.

```cobol
CALL "rm_optimsmall_bfgs_fd" USING BY VALUE FN-N-PTR BY REFERENCE CTX-BLOCK X-GRP BY VALUE XLEN BY REFERENCE RM-OPTIONS WORK-GRP BY VALUE WLEN BY REFERENCE RM-MINIMUM RM-ERROR-DETAIL RETURNING ST
```

Inputs: as `bfgs`, but your rule goes through the adapter `rmcob_fn_n_ptr` and writes only the value to `out(1)`. `work`: `bfgs_fd_work_len(n)` numbers or more.

Result: as `bfgs`. The count of value calls is `RM-MIN-JACOBIANS` times (2 n + 1).

### `lbfgs`

**In plain words:** Finds the inputs that give the lowest value of a smooth rule with many inputs, when you can give the slopes. It keeps only the last few steps, so it needs little memory.

```cobol
CALL "rm_optimsmall_lbfgs" USING BY VALUE GRAD-PTR BY REFERENCE CTX-BLOCK X-GRP BY VALUE XLEN HIST BY REFERENCE RM-OPTIONS WORK-GRP BY VALUE WLEN BY REFERENCE RM-MINIMUM RM-ERROR-DETAIL RETURNING ST
```

Inputs: as `bfgs`, plus `HIST` (`UNSIGNED-LONG`, by value): how many past steps to keep, at least 1 (5 to 20 is usual). `work`: `lbfgs_work_len(n, HIST)` numbers or more.

Result: as `bfgs`. A `HIST` of 0 gives `invalid input`.

### `bfgs_work_len`

**In plain words:** Tells you how many spare numbers `bfgs` needs. Call it before you make the `work` list.

```cobol
CALL "rm_optimsmall_bfgs_work_len" USING BY VALUE N RETURNING SZ
```

Inputs: `n`: the number of inputs.

Result: The size of the `work` table, in numbers. For `n` = 3 it is 30.

### `bfgs_fd_work_len`

**In plain words:** Tells you how many spare numbers `bfgs_fd` needs. Call it before you make the `work` list.

```cobol
CALL "rm_optimsmall_bfgs_fd_work_len" USING BY VALUE N RETURNING SZ
```

Inputs: `n`: the number of inputs.

Result: The size of the `work` table, in numbers. For `n` = 3 it is 33.

### `lbfgs_work_len`

**In plain words:** Tells you how many spare numbers `lbfgs` needs. Call it before you make the `work` list.

```cobol
CALL "rm_optimsmall_lbfgs_work_len" USING BY VALUE N HIST RETURNING SZ
```

Inputs: `n`: the number of inputs. `HIST`: how many past steps `lbfgs` keeps.

Result: The size of the `work` table, in numbers. For `n` = 3 and `HIST` 2 it is 34.


Not in this language: the 32-bit forms of the added functions (`bracket_min`, `brent_min`, `derivative_richardson`, `gradient_fd`, `gradient_richardson`, `hessian_fd`, `levenberg_marquardt_robust`, `levenberg_marquardt_weighted`, `nelder_mead_bounded`, `powell_bounded`): the C library has them with the suffix `_f32`, but this page and its tests use the 64-bit forms only. 
Not in this language: the 32-bit forms of `bfgs`, `bfgs_fd` and `lbfgs`: the C library has them with the suffix `_f32`, but this page and its tests use the 64-bit forms only.

### `nnls`

**In plain words:** Finds the amounts that fit your measurements best, when no amount may be below zero. Use it to split a mixture into its parts.

```cobol
CALL "rm_optimsmall_nnls" USING BY REFERENCE A-GRP BY VALUE ALEN M N BY REFERENCE B-GRP BY VALUE BLEN BY REFERENCE X-GRP BY VALUE N BY REFERENCE W-GRP BY VALUE WLEN BY REFERENCE RESNORM ITERS FREEC RM-ERROR-DETAIL RETURNING ST
```

Inputs: `A-GRP` is the `m` by `n` matrix, row by row. `B-GRP` is the `m` measurements. `W-GRP` is the work table; its size is the result of `rm_optimsmall_nnls_work_len(m, n)`.

Result: `X-GRP` holds the `n` amounts. `RESNORM` is the size of the remaining error. `ST` is 0 when all is well. An invalid input (for example `m` = 0) gives the kind 1.

### `nnls_weighted`

**In plain words:** The same as `nnls`, but each row has its own standard deviation. A row with a large standard deviation counts less.

```cobol
CALL "rm_optimsmall_nnls_weighted" USING BY REFERENCE A-GRP BY VALUE ALEN M N BY REFERENCE B-GRP BY VALUE BLEN BY REFERENCE SIG-GRP BY VALUE M BY REFERENCE X-GRP BY VALUE N BY REFERENCE W-GRP BY VALUE WLEN BY REFERENCE RESNORM ITERS FREEC RM-ERROR-DETAIL RETURNING ST
```

Inputs: The inputs of `nnls`, and `SIG-GRP`: `m` standard deviations, each more than 0.

Result: The result of `nnls` for the scaled problem. A standard deviation of 0 or less gives the kind 1.

### `nnls_with_sum_constraint`

**In plain words:** The same as `nnls`, but the amounts must add up to a total that you give. Use it for shares of a whole.

```cobol
CALL "rm_optimsmall_nnls_with_sum_constraint" USING BY REFERENCE A-GRP BY VALUE ALEN M N BY REFERENCE B-GRP BY VALUE BLEN TOTAL BY REFERENCE X-GRP BY VALUE N BY REFERENCE W-GRP BY VALUE WLEN BY REFERENCE RESNORM ITERS FREEC RM-ERROR-DETAIL RETURNING ST
```

Inputs: The inputs of `nnls`, and `TOTAL` (a `COMP-2` number, 0 or more). The work table has the size `rm_optimsmall_nnls_work_len(m + 1, n)`.

Result: The amounts add up to `TOTAL` (to 1e-6). A negative `TOTAL` gives the kind 1.

### `bounded_least_squares`

**In plain words:** The same as `nnls`, but each amount has a lower and an upper limit that you give.

```cobol
CALL "rm_optimsmall_bounded_least_squares" USING BY REFERENCE A-GRP BY VALUE ALEN M N BY REFERENCE B-GRP BY VALUE BLEN BY REFERENCE LO-GRP BY VALUE N BY REFERENCE HI-GRP BY VALUE N BY REFERENCE X-GRP BY VALUE N BY REFERENCE W-GRP BY VALUE WLEN BY REFERENCE RESNORM ITERS FREEC RM-ERROR-DETAIL RETURNING ST
```

Inputs: The inputs of `nnls`, and `LO-GRP` and `HI-GRP`: `n` limits each.

Result: Each amount is between its limits. A lower limit above its upper limit gives the kind 1.

### `nnls_covariance`

**In plain words:** Tells you how sure the amounts of `nnls` are.

```cobol
CALL "rm_optimsmall_nnls_covariance" USING BY REFERENCE A-GRP BY VALUE ALEN M N BY REFERENCE X-GRP BY VALUE N RESNORM BY REFERENCE COV-GRP BY VALUE CLEN BY REFERENCE W-GRP BY VALUE WLEN BY REFERENCE RM-ERROR-DETAIL RETURNING ST
```

Inputs: `A-GRP`, `X-GRP` and `RESNORM` from `nnls`. `COV-GRP` has `n` times `n` places. The work table has `2 * n * n` places.

Result: The covariance in `COV-GRP`. The test calls it with `m` = 0 only (kind 1).

### `curve_start`

**In plain words:** Gives start values for a curve fit from your measurements.

```cobol
CALL "rm_optimsmall_curve_start" USING BY VALUE CURVE BY REFERENCE XS-GRP BY VALUE NX BY REFERENCE YS-GRP BY VALUE NY BY REFERENCE P-GRP BY VALUE NP BY REFERENCE RM-ERROR-DETAIL RETURNING ST
```

Inputs: `CURVE` is 0 (four-parameter logistic), 1 (five-parameter logistic) or 2 (Michaelis-Menten). `XS-GRP` and `YS-GRP` are the concentrations and the signals. `NP` is the number of parameters of the curve.

Result: The start values in `P-GRP`. An unknown `CURVE` gives the kind 1.

### `curve_covariance`

**In plain words:** Tells you how sure the fitted curve parameters are.

```cobol
CALL "rm_optimsmall_curve_covariance" USING BY VALUE CURVE BY REFERENCE XS-GRP BY VALUE NX BY REFERENCE WS-GRP BY VALUE NX BY REFERENCE P-GRP BY VALUE NP COST BY REFERENCE COV-GRP BY VALUE CLEN BY REFERENCE W-GRP BY VALUE WLEN BY REFERENCE RM-ERROR-DETAIL RETURNING ST
```

Inputs: The curve, the points `XS-GRP` with their weights `WS-GRP`, the fitted parameters `P-GRP`, and `COST` of the fit. `WLEN` is the result of `rm_optimsmall_curve_work_len(curve, nx)`.

Result: The `np` by `np` covariance in `COV-GRP`.

### `curve_inverse_u`

**In plain words:** The same as `curve_inverse`, with the standard deviation of the answer.

```cobol
CALL "rm_optimsmall_curve_inverse_u" USING BY VALUE CURVE BY REFERENCE P-GRP BY VALUE NP BY REFERENCE COV-GRP BY VALUE CLEN Y-VALUE SIGMA-Y BY REFERENCE OUT-VALUE OUT-SD RM-ERROR-DETAIL RETURNING ST
```

Inputs: The inputs of `curve_inverse`, the covariance `COV-GRP` of the parameters, and `SIGMA-Y`, the standard deviation of the signal.

Result: The concentration in `OUT-VALUE` and its standard deviation in `OUT-SD`.

### `curve_half_response_u`

**In plain words:** The same as `curve_half_response`, with the standard deviation of the answer.

```cobol
CALL "rm_optimsmall_curve_half_response_u" USING BY VALUE CURVE BY REFERENCE P-GRP BY VALUE NP BY REFERENCE COV-GRP BY VALUE CLEN BY REFERENCE OUT-VALUE OUT-SD RM-ERROR-DETAIL RETURNING ST
```

Inputs: The inputs of `curve_half_response` and the covariance `COV-GRP` of the parameters.

Result: The concentration in `OUT-VALUE` and its standard deviation in `OUT-SD`.


### `curve_value`

**In plain words:** Gives the response of the curve at one concentration.

```cobol
CALL "rm_optimsmall_curve_value" USING BY VALUE CURVE BY REFERENCE P-GRP BY VALUE NP X-VALUE BY REFERENCE OUT-VALUE RM-ERROR-DETAIL RETURNING ST
```

**Inputs:** `curve`; `p`, the parameters in the order above (finite; `b` not 0; `g` above 0); `x`, the concentration (above 0; for Michaelis-Menten 0 or more).

**Result:** the response, in the units of your readings.

**It fails when:** `p` has the wrong length or a value that is not valid, or `x` is out of range.

### `curve_work_len`

**In plain words:** Tells how many spare numbers [curve_fit](#curve_fit) and [curve_covariance](#curve_covariance) need for `m` points.

```cobol
CALL "rm_optimsmall_curve_work_len" USING BY VALUE CURVE M RETURNING SZ
```

**Inputs:** `curve`; `m`, the number of points.

**Result:** the length of the `work` list.

**It fails when:** it does not fail.

### `nnls_work_len`

**In plain words:** Tells how many spare numbers [nnls](#nnls) needs for `m` rows and `n` columns.

```cobol
CALL "rm_optimsmall_nnls_work_len" USING BY VALUE M N RETURNING SZ
```

**Inputs:**
- `m`, `n`: the sizes.

**Result:** `m * n + 2 * m + 4 * n`.

**It fails when:** it does not fail.


### `odr_work_len`

**In plain words:** Tells you how many spare numbers the fits with errors in x and y need. `rm_optimsmall_odr_fit_model` fits a fixed model when both x and y have errors (orthogonal distance regression). The model number is 0 for a line, 1 for a polynomial (to degree 5), 2 for `a exp(b x)`, 3 for `a x^b` and 4 for a circle. `rm_optimsmall_odr_work_len(n, p, m, q)` gives the size of `work`.

**Inputs:** `x`, `y`, `sigma_x` and `sigma_y` hold one value for each point, in the units of x and y. `beta` is the start value and receives the result.

**Result:** `RM-ODR` (copybook `RMSTRUCT`) with `RM-ODR-S` (the sum of squares), `RM-ODR-DOF` and the counts.

**Errors:** A bad input, such as an unknown model number, gives kind 1 in `rm_optimsmall_error_kind`.

The functions that take a model as a callback (`odr_fit`, `odr_fit_cov`, `odr_fit_fd`, `odr_fit_implicit` and `odr_fixed`) are not offered in COBOL: the fixed models cover the common cases.

```cobol
CALL "rm_optimsmall_odr_fit_model" USING BY VALUE MODEL N BY REFERENCE X-GRP BY VALUE N
    BY REFERENCE Y-GRP BY VALUE N BY REFERENCE SX-GRP BY VALUE N BY REFERENCE SY-GRP BY VALUE N
    BY REFERENCE BETA-GRP BY VALUE N2 BY REFERENCE DELTA-GRP BY VALUE N BY REFERENCE COV-GRP
    BY VALUE N4 BY REFERENCE RM-OPTIONS W-GRP BY VALUE WLEN BY REFERENCE RM-ODR RM-ERROR-DETAIL
    RETURNING ST
```


Not in this language: odr_fit, odr_fit_cov, odr_fit_fd, odr_fit_implicit, odr_fixed (they need a callback; COBOL offers the fixed models of `rm_optimsmall_odr_fit_model`).

## Release notes

Newest first. Only changes that a COBOL user can see.

### Unreleased

- The functions `bracket_min`, `brent_min`, `derivative_richardson`, `gradient_fd`, `gradient_richardson`, `hessian_fd`, `levenberg_marquardt_robust`, `levenberg_marquardt_weighted`, `nelder_mead_bounded` and `powell_bounded` are tested against the reference data.
- The adapter `rmcob_fn_1_ptr` and `rmcob_fn_n_ptr` lets a COBOL rule give a number to the library.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-optim-small/blob/main/CHANGELOG.md).

## Source

The source is in the folder [cobol](https://github.com/ricemath/ricemath-optim-small/tree/main/cobol).

## Technical notes

### Tests

The tests of this folder run in the gate.

Tests: `cobol/tests/bfgs.cob` (with `cobol/tests/callbacks3.cob`) replays the quadratic rows of `tests/data/bfgs.tsv` in place, with the bound 1e-9 of `tests/bfgs.rs` (1e-6 for `bfgs_fd`), and tests a short `work` table and a `HIST` of 0.

Tests: `cobol/tests/nnls.cob` replays `tests/data/nnls.tsv` (80 `nnls` rows and 363 `bounded_least_squares` rows) with the bounds 1e-10 and 1e-9 of `tests/nnls.rs`, and the rows `inverse_u`, `half_u`, `value`, `fit_exact` and `fit_noise` of `tests/data/calibration_curves.tsv`. It calls each new function with one invalid input. `curve_fit`, `curve_gradient` and `curve_value_u` are also called there.

Tests: `cobol/tests/odr.cob` replays the york case of `tests/data/odr.tsv` in place and calls the function with an invalid model number.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-optim-small/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
