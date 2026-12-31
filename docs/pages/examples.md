# Worked examples

These examples show how to tune a setting, calibrate a meter, and solve a small system.

## Set a valve opening

A valve opening is a fraction from 0 to 1. The modeled pressure error is `10 (opening - 0.65)` kPa, so its squared error is in kPa².

```rust
use ricemath_optim_small::{Error, Options, brent_min};

let options = Options::<f64>::default();
let minimum = brent_min(|x| (10.0 * (x - 0.65)).powi(2), 0.0, 1.0, &options)?;
println!("Valve opening: {:.1} %", minimum.x * 100.0);
Ok::<(), Error<f64>>(())
```

```python
import pyrmathoptimsmall as optim

minimum = optim.brent_min(lambda x: (10.0 * (x - 0.65)) ** 2, 0.0, 1.0)
print(f"Valve opening: {minimum.x * 100.0:.1f} %")
```

Result:

```text
Valve opening: 65.0 %
```

The setting gives the lowest modeled pressure error.

## Calibrate a flow meter

A meter reports 1, 2, and 3 L/s for three known flows of 1.5, 3, and 4.5 L/s. Fit one gain that converts each reported value to the known flow.

```rust
use ricemath_optim_small::{Error, Options, levenberg_marquardt, lm_work_len};

let raw = [1.0, 2.0, 3.0];
let known = [1.5, 3.0, 4.5];
let residual = |p: &[f64], r: &mut [f64]| {
    for ((out, raw), known) in r.iter_mut().zip(raw).zip(known) {
        *out = p[0] * raw - known;
    }
};
let jacobian = |_: &[f64], j: &mut [f64]| j.copy_from_slice(&raw);
let options = Options::<f64>::default();
let mut gain = [1.0];
let mut work = vec![0.0; lm_work_len(3, 1)];
levenberg_marquardt(residual, jacobian, &mut gain, 3, &options, &mut work)?;
println!("Flow gain: {:.3}", gain[0]);
Ok::<(), Error<f64>>(())
```

```python
import pyrmathoptimsmall as optim

raw = [1.0, 2.0, 3.0]
known = [1.5, 3.0, 4.5]
def residual(p, out):
    out[:] = [p[0] * x - y for x, y in zip(raw, known)]
def jacobian(p, out):
    out[:] = raw
gain = [1.0]
work = [0.0] * optim.lm_work_len(3, 1)
optim.levenberg_marquardt(residual, jacobian, gain, 3, optim.options_default(), work)
print(f"Flow gain: {gain[0]:.3f}")
```

Result:

```text
Flow gain: 1.500
```

Multiply the meter reading by 1.5 to match these known flows.

## Solve two node voltages

A two-node conductance model has a matrix in mS and currents in mA. Solve for the node voltages in volts.

```rust
use ricemath_optim_small::{Error, cholesky_factor, cholesky_solve};

let mut matrix = [4.0_f64, 2.0, 2.0, 3.0];
let mut current = [6.0, 5.0];
cholesky_factor(&mut matrix, 2)?;
cholesky_solve(&matrix, 2, &mut current)?;
println!("Node voltages: {:.3} V, {:.3} V", current[0], current[1]);
Ok::<(), Error<f64>>(())
```

```python
import pyrmathoptimsmall as optim

matrix = [4.0, 2.0, 2.0, 3.0]
current = [6.0, 5.0]
optim.cholesky_factor(matrix, 2)
optim.cholesky_solve(matrix, 2, current)
print(f"Node voltages: {current[0]:.3f} V, {current[1]:.3f} V")
```

Result:

```text
Node voltages: 1.000 V, 1.000 V
```

These voltages satisfy the two current equations.
