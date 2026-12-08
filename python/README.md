# pyrmathoptimsmall

Small numerical optimizers for Python: scalar minimization (bracket, golden section, Brent),
Nelder-Mead, Powell, Levenberg-Marquardt, finite-difference derivatives, Cholesky and covariance.
Both f64 and f32 calls are available.

```sh
pip install pyrmathoptimsmall
```

```python
import pyrmathoptimsmall
```

The wheel holds the C library of the Rust crate `ricemath-optim-small` and calls it with
standard-library ctypes. It has no runtime dependency.

Source, guide and licence: <https://github.com/ricemath/ricemath-optim-small-rust>
(`docs/python.md`). Licensed under MIT OR Apache-2.0.
