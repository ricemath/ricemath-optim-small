# Numbers with an uncertainty

This library has one form of uncertainty: an array of standard deviations beside the data. `nnls_weighted` takes one
`sigma` for each measurement in `b`. No function takes a standard deviation for each input of a model.

## A plain call

`nnls` finds the best non-negative amount `x` so that `A x` is close to `b`. Two readings, `1` and `3`, of one amount:

```rust
let plain = nnls(&a, 2, 1, &b, &mut x, &mut work)?;
```

## Without uncertainty nothing changes

`std_dev` means one standard deviation: how far a reading may be from its true value. In the call it is the array
`sigma`, in the units of `b`, one entry for each reading. When all entries are equal, `nnls_weighted` returns the same
`x` as `nnls`; only the residual norm is divided by that value. A reading with a small `sigma` pulls the fit harder.
Use it when readings come with different precision, for example two instruments.

In this library `std_dev` 0 is not an exact number: `sigma` must be finite and above 0, and 0 gives `InvalidInput`.
Leave an exact reading out, or give it a very small `sigma`.

## The same data with an uncertainty

```rust
let sigma = [0.5, 2.0];
let weighted = nnls_weighted(&a, 2, 1, &b, &sigma, &mut x, &mut work)?;
```

The gate runs this example (`tests/guide_uncertainty.rs`) and compares what it prints:

Output:

```text
plain: x=2.0000 norm=1.4142
weighted: x=1.1176 norm=0.9701
equal sigma: x=2.0000 norm=1.4142
```

The first reading is four times as precise, so `x` moves toward `1`.

## Inputs

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `b` | Data units | Finite | `InvalidInput` |
| `sigma` | Data units | At least `m` entries, finite, above 0 | `InvalidInput` (`sigma`) |

## Errors and warnings

A bad `sigma` returns `Error::InvalidInput` with the name `sigma`. The result has no warning list: a call that cannot
finish returns an error and no values. Rows that depend on each other are not modeled: `sigma` is one value for each
row, with no correlation between rows. The method scales each row by `1/sigma`; it is a weighted fit, and it does not
spread the uncertainty of the inputs through a formula (no first-order propagation). The residual norm is the square
root of chi-square. For uncertainty of the fitted amounts see `nnls_covariance`.

## Exact and measured

Exact: the matrix `A` and the sizes `m` and `n`. Measured: `b`, each with its `sigma`.

## Other languages

The call exists as `nnls_weighted` in Rust, the C library and the language folders that list it. Python (documented
in [functions](../pages/functions.md#nnls_weighted)):

```python
x, rnorm = optim.nnls_weighted([[1.0], [1.0]], [1.0, 3.0], [1.0, 1.0])
```

It prints `[2.0] 1.414214`. See the README of each language folder: Python, C#, Java, R, PHP, Swift, VB, Fortran and
COBOL.

## Related

[Solve with limits](../pages/functions.md#nnls_weighted), [parameter covariance](compute-parameter-covariance.md).
