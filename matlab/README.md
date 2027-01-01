# MATLAB and Octave API coverage

See [the MATLAB guide](../docs/matlab.md) for installation and the function list.

The MEX gateway supports scalar and vector callbacks with one input vector.
The callback forms `odr_fit`, `odr_fit_cov`, `odr_fit_fd`, `odr_fit_implicit`
and `odr_fixed` need a vector result and two input vectors, which this gateway
cannot adapt. Use `odr_fit_model` for its built-in line, polynomial,
exponential, power-law and circle models. `matlab/tests/test_odr.m` replays
the York data from `tests/data/odr.tsv` through this entry point.
