# Method: options

## Options x_tolerance

Position stopping threshold: xtol_abs + xtol_rel * |scale|. `scale` has the units of the coordinate; `xtol_rel` has no unit. No input is validated here; call `Options::validate`.

## Options f_tolerance

Value stopping threshold: ftol_abs + ftol_rel * |f|. Same rules as `x_tolerance`, in the units of the objective.

## Options validate

Checks `xtol_abs`, `xtol_rel`, `ftol_abs`, `ftol_rel` and `gtol` in this order: each must be finite and at least 0, else `InvalidInput` names the field. Then `max_iter` and `max_evals` must be at least 1. It returns `Ok` when all pass. It is a definition, not a calculation.
