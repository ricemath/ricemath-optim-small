# Changelog

## Unreleased

- Repository seeded (gate with lint standard v1, rules, licences, plan).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error`, `Options`, `Stop`, `Scalar`,
  `Bracket` and `Minimum`, and the rule for non-finite function values.
- `golden` (golden-section search on a closed interval), with unit tests and the replay of every
  fixture row (f64 and f32); the test problems checked against the oracle.
- Stub modules and specs for Brent's method, the bracket search, Nelder-Mead, Powell, the Cholesky
  solve, finite differences, Levenberg-Marquardt and the parameter covariance; fixtures for all of
  them from an mpmath oracle (closed-form or root-found minimizers, exact derivatives, exact solves),
  an independent mpmath route, scipy values and a float mirror of each method; fixture, spec and
  lint checks in the gate.
