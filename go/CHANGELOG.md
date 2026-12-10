# Changelog

All notable changes to this module are in this file.
The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Each release is the git tag `go/v<version>`.

## [0.1.1]

First Go release.

- Scalar minimization: `Golden`, `BracketMin`, `BrentMin`.
- Derivative-free minimization: `NelderMead`, `NelderMeadBounded`, `Powell`, `PowellBounded`.
- Nonlinear least squares: `LevenbergMarquardt`, `LevenbergMarquardtFd`, `LevenbergMarquardtWeighted`, `LevenbergMarquardtRobust`.
- Finite differences: `GradientFd`, `JacobianFd`, `HessianFd`, `GradientRichardson`, `DerivativeRichardson`.
- Covariance: `Covariance`, `CovarianceUnscaled`, `StandardErrors`, `Correlation`.
- Cholesky functions: `CholeskyFactor`, `CholeskySolve`, `CholeskyLogdet`, `CholeskyInverse`, `CholeskyRank1Update`.
- Work length functions: `NelderMeadWorkLen`, `PowellWorkLen`, `LmWorkLen`, `LmRobustWorkLen`.
