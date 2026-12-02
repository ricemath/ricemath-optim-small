package optimsmall

// Covariance writes s^2 (J^T J)^-1, s^2 = 2 cost/(m-n), from a row-major
// m by n Jacobian. Entry (i,j) has parameter-i times parameter-j units.
// InvalidInputError checks n, m>n, jac, finite nonnegative cost, cov, work in order.
// NotPositiveDefiniteError identifies a singular/indefinite normal matrix pivot.
// Caller supplies n*n cov and n*n+n work entries; trailing entries stay intact.
func Covariance[T Float](jac []T, m, n int, cost T, cov, work []T) error {
	if err := checkCovariance(jac, m, n, &cost, cov, work); err != nil {
		return err
	}
	return scaledCovariance(jac, m, n, (cost+cost)/fromLen[T](m-n), cov, work)
}

// CovarianceUnscaled writes (J^T J)^-1 for known residual standard deviations,
// in parameter-product units. It requires m>=n and caller-owned cov/work memory.
// InvalidInputError checks n, m, jac, cov, work before mutation;
// NotPositiveDefiniteError reports the first failed normal matrix pivot.
func CovarianceUnscaled[T Float](jac []T, m, n int, cov, work []T) error {
	if err := checkCovariance(jac, m, n, nil, cov, work); err != nil {
		return err
	}
	return scaledCovariance(jac, m, n, T(1), cov, work)
}

// StandardErrors writes se_i = sqrt(cov_ii) in parameter units.
// InvalidInputError checks n, cov size, se size, then finite nonnegative diagonals
// before writing the first n entries of se.
func StandardErrors[T Float](cov []T, n int, se []T) error {
	if err := checkMatrix(len(cov), n, "cov"); err != nil {
		return err
	}
	if len(se) < n {
		return &InvalidInputError{Name: "se", Reason: "must have at least n elements"}
	}
	if err := checkCovDiagonal(cov, n, false); err != nil {
		return err
	}
	for i := 0; i < n; i++ {
		se[i] = sqrt(cov[i*n+i])
	}
	return nil
}

// Correlation writes the unitless cov_ij/sqrt(cov_ii cov_jj), with diagonal 1.
// InvalidInputError checks n, cov size, corr size, then finite positive diagonals
// before writing the first n*n entries of corr.
func Correlation[T Float](cov []T, n int, corr []T) error {
	if err := checkMatrix(len(cov), n, "cov"); err != nil {
		return err
	}
	if len(corr) < n*n {
		return &InvalidInputError{Name: "corr", Reason: "must have at least n * n elements"}
	}
	if err := checkCovDiagonal(cov, n, true); err != nil {
		return err
	}
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			if i == j {
				corr[i*n+j] = 1
			} else {
				corr[i*n+j] = cov[i*n+j] / sqrt(T(cov[i*n+i]*cov[j*n+j]))
			}
		}
	}
	return nil
}

func checkCovDiagonal[T Float](cov []T, n int, positive bool) error {
	for i := 0; i < n; i++ {
		d := cov[i*n+i]
		if !isFinite(d) || d < 0 || (positive && d == 0) {
			reason := "diagonal must be finite and nonnegative"
			if positive {
				reason = "diagonal must be finite and positive"
			}
			return &InvalidInputError{Name: "cov", Reason: reason}
		}
	}
	return nil
}

func checkCovariance[T Float](jac []T, m, n int, cost *T, cov, work []T) error {
	if n <= 0 {
		return &InvalidInputError{Name: "n", Reason: "must be positive"}
	}
	if m < n || (cost != nil && m == n) {
		return &InvalidInputError{Name: "m", Reason: "must exceed n"}
	}
	if m > int(^uint(0)>>1)/n {
		return &InvalidInputError{Name: "jac", Reason: "matrix size overflow"}
	}
	if len(jac) < m*n {
		return &InvalidInputError{Name: "jac", Reason: "must have at least m * n elements"}
	}
	if cost != nil && (!isFinite(*cost) || *cost < 0) {
		return &InvalidInputError{Name: "cost", Reason: "must be finite and nonnegative"}
	}
	if err := checkMatrix(len(cov), n, "cov"); err != nil {
		return err
	}
	size := n * n
	if size > int(^uint(0)>>1)-n {
		return &InvalidInputError{Name: "work", Reason: "work size overflow"}
	}
	if len(work) < size+n {
		return &InvalidInputError{Name: "work", Reason: "must have at least n * n + n elements"}
	}
	return nil
}

func scaledCovariance[T Float](jac []T, m, n int, s2 T, cov, work []T) error {
	a, b := work[:n*n], work[n*n:n*n+n]
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			sum := T(0)
			for k := 0; k < m; k++ {
				sum += T(jac[k*n+i] * jac[k*n+j])
			}
			a[i*n+j] = sum
		}
	}
	if err := CholeskyFactor(a, n); err != nil {
		return err
	}
	for j := 0; j < n; j++ {
		clear(b)
		b[j] = 1
		if err := CholeskySolve(a, n, b); err != nil {
			return err
		}
		for i := 0; i < n; i++ {
			cov[i*n+j] = s2 * b[i]
		}
	}
	return nil
}
