# Validation of the fits against the NIST StRD nonlinear sets

The test `tests/odr_nist.rs` reads the data and the certified values from `docs/sources/nist-strd/*.dat` (no value is typed in the test) and fits each set with `odr_fit`, `sigma_x` 0 and `sigma_y` 1, so the fit is an ordinary least squares fit. The columns give the largest relative difference to the certified parameters and to the certified residual sum of squares, and to the certified standard deviations (the covariance of the fit times `S / dof`). The start is Start 1 for Misra1a and Start 2 for the other sets.

| Set | Points | Parameters | Parameters and S differ by less than | Standard deviations differ by less than |
|---|---|---|---|---|
| Misra1a | 14 | 2 | 1e-10 | 1e-10 |

| MGH09 | 11 | 4 | 1e-7 | 1e-7 |

| Thurber | 37 | 7 | 1e-8 | 1e-7 |

| Eckerle4 | 35 | 3 | 1e-9 | 1e-9 |

| Hahn1 | 236 | 7 | 1e-7 | 1e-7 |

