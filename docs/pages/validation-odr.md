# Validation of the fits with errors in x and in y

The table is made by the test `tests/odr_validation.rs` from `tests/data/odr.tsv`. Each reference has two independent ways to the minimum, both in mpmath at 80 digits (`tools/oracle/gen_odr.py`): the full sum over the parameters and all corrections of x (or all curve parameters), and the reduced sum, where each point is minimized first. The two ways agree to 1e-15 before the test starts. The last column is the largest relative difference of the parameters and of S between this crate and both references (the first of 1e-14, 1e-12, 1e-10, 1e-8 and 1e-6 above it). The standard deviations are the square roots of the diagonal of `out.cov` (from the given errors, not scaled).

| Problem | Kind | Points | Parameters | Standard deviations | S | Largest difference below |
|---|---|---|---|---|---|---|
| york | explicit, line | 10 | 5.47991022e0, -4.80533407e-1 | 2.94970735e-1, 5.79850090e-2 | 1.186635319e1 | 1e-10 |
| york_fixed | explicit, parameter 1 fixed | 10 | 5.50000000e0, -4.84344407e-1 | 0.00000000e0, 1.56610001e-2 | 1.187105978e1 | 1e-12 |
| york_bound | explicit, active bound | 10 | 5.57460600e0, -5.00000000e-1 | 2.99474770e-1, 5.93014697e-2 | 1.197787909e1 | 1e-14 |
| expo | explicit, exponential | 8 | 1.95833186e0, -6.66054606e-1 | 6.87481412e-2, 5.79924283e-2 | 1.131420604e0 | 1e-10 |
| rational | explicit, rational | 9 | 1.02328235e0, 1.91487155e0, 4.68123981e-1 | 9.19377793e-2, 4.83439580e-1, 1.83768553e-1 | 2.822040985e0 | 1e-10 |
| sine | explicit, sine | 8 | 2.01512889e0, 1.50371692e0 | 4.78625424e-2, 2.02085988e-2 | 1.292148675e0 | 1e-12 |
| two_response | explicit, two responses | 6 | 9.87045666e-1, 2.00540327e0, 4.85630020e-1 | 1.59271690e-1, 1.78493098e-1, 9.24722268e-2 | 8.769750854e-2 | 1e-12 |
| circle | implicit | 8 | 3.00000000e-1, -2.00000000e-1, 1.00000000e0 | 1.00000000e-2, 1.00000000e-2, 7.07106781e-3 | 1.800000000e1 | 1e-12 |
| ellipse | implicit | 9 | 1.01228869e0, -1.00668009e0, 2.00687040e0, 1.20191558e0 | 1.62784674e-2, 1.26789603e-2, 1.89931283e-2, 1.60954432e-2 | 4.914202679e0 | 1e-10 |

The NIST StRD sets Misra1a, Hahn1, MGH09, Thurber and Eckerle4 (x error 0) are in the page `validation-odr-nist.md`.
