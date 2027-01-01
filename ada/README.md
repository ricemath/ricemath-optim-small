# Ada API coverage

See [the Ada guide](../docs/ada.md) for installation, types, units and examples.

Workspace helpers use package names: `Generic_Lm.Robust_Work_Len`,
`Generic_Nelder_Mead.Work_Len`, and `Generic_Powell.Work_Len`.
Default settings come from `Generic_Types.Default_Options`.
The existing AUnit tests replay the fixtures using these functions.

`Generic_Odr.Odr_Fit_Model (Model, N, X, Y, Sigma_X, Sigma_Y, Beta,
Shift, Cov, Options, Work)` fits built-in models without callbacks.
Codes are 0 line, 1 polynomial (1 to 6 ascending coefficients),
2 `a exp(b x)`, 3 `a x**b`, and 4 implicit circle `[cx, cy, radius]`.
Line, exponential and power law have two parameters. Circle inputs have two
coordinates per point; other models have one. Circle ignores Y and Sigma_Y.
All units, output buffers, options, workspace and errors match `Odr_Fit`.
Unknown codes and wrong parameter counts report `Invalid_Input` with name
`model` or `beta` before fitting. `Check_Odr` replays `tests/data/odr.tsv`.
