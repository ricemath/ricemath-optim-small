//! The Cholesky factorization of a symmetric positive definite matrix, and the solve with it.
//!
//! Status: planned. Row `CHOLESKY-SOLVE` writes this module and its test file
//! `tests/linalg.rs`, and sets `status: implemented` in `spec/linalg.yaml`. Nothing else is in
//! this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn cholesky_factor<T: Float>(a: &mut [T], n: usize) -> Result<(), Error<T>>
//! pub fn cholesky_solve<T: Float>(l: &[T], n: usize, b: &mut [T]) -> Result<(), Error<T>>
//! ```
//!
//! `a` holds the matrix row by row (`a[i n + j]`); only the lower triangle (`j <= i`) is read,
//! and `cholesky_factor` overwrites it with `L` (`A = L L^T`). The upper triangle is not
//! changed. Inputs: `n == 0` gives `InvalidInput` `"n"`; `a.len() < n n` gives `"a"`
//! (`cholesky_solve`: `l.len() < n n` gives `"l"`); `b.len() < n` gives `"b"`. Write the loops
//! without slice indexing (the lint `indexing_slicing` is an error in `src/`): use
//! `chunks_exact_mut(n)`, `split_at_mut`, `get` and iterators.
//!
//! The method (this operation order; the generator mirror follows these steps exactly):
//!
//! ```text
//! cholesky_factor:  for j in 0..n:
//!     s = a[j][j];  for k in 0..j: s = s - a[j][k] a[j][k]
//!     not (s > 0): return Err(NotPositiveDefinite { column: j })
//!     d = sqrt(s);  a[j][j] = d
//!     for i in j+1..n:  s = a[i][j];  for k in 0..j: s = s - a[i][k] a[j][k];  a[i][j] = s / d
//! cholesky_solve (b becomes x):
//!     forward: for i in 0..n:  s = b[i];  for k in 0..i: s = s - l[i][k] b[k];  b[i] = s / l[i][i]
//!     back: for i from n-1 down to 0:  s = b[i];  for k in i+1..n (rising): s = s - l[k][i] b[k];  b[i] = s / l[i][i]
//! ```
//!
//! Fixture rows: `cholesky_solve` (`extra` = `n;a row by row;b`, `index` = component of `x`;
//! the test calls `cholesky_factor` and then `cholesky_solve`), with the error rows
//! `NotPositiveDefinite`, `InvalidInput:n`, `InvalidInput:a` and `InvalidInput:b`.
