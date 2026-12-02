package optimsmall

// Covariance writes s^2 (J^T J)^-1, s^2=2 cost/(m-n), in parameter-product units. InvalidInputError checks n, m>n, jac, finite nonnegative cost, cov, work in order; NotPositiveDefiniteError identifies a failed normal matrix pivot. Work needs n*n+n entries.
func Covariance[T Float](jac []T, m, n int, cost T, cov, work []T) error {
	if err := checkCovariance(jac, m, n, &cost, cov, work); err != nil {
		return err
	}
	return scaledCovariance(jac, m, n, (cost+cost)/fromLen[T](m-n), cov, work)
}

// CovarianceUnscaled writes (J^T J)^-1 in parameter-product units, requiring m>=n. InvalidInputError checks n, m, jac, cov, work; NotPositiveDefiniteError reports a failed pivot.
func CovarianceUnscaled[T Float](jac []T, m, n int, cov, work []T) error {
	if err := checkCovariance(jac, m, n, nil, cov, work); err != nil {
		return err
	}
	return scaledCovariance(jac, m, n, T(1), cov, work)
}

// StandardErrors writes sqrt(cov_ii) in parameter units. InvalidInputError checks n, cov size, se size, then finite nonnegative diagonals before mutation.
func StandardErrors[T Float](cov []T, n int, se []T) error {
	return covarianceSummary(cov, n, se, false)
}

// Correlation writes unitless cov_ij/sqrt(cov_ii cov_jj), with diagonal 1. InvalidInputError checks n, cov size, corr size, then finite positive diagonals.
func Correlation[T Float](cov []T, n int, corr []T) error {
	return covarianceSummary(cov, n, corr, true)
}

func covarianceSummary[T Float](cov []T, n int, out []T, correlation bool) error {
	if err := checkMatrix(len(cov), n, "cov"); err != nil {
		return err
	}
	size, name := selectValue(correlation, n*n, n), selectValue(correlation, "corr", "se")
	reason := selectValue(correlation, "must have at least n * n elements", "must have at least n elements")
	if len(out) < size {
		return &InvalidInputError{Name: name, Reason: reason}
	}
	for i := 0; i < n; i++ {
		d := cov[i*n+i]
		if !isFinite(d) || d < 0 || (correlation && d == 0) {
			return &InvalidInputError{Name: "cov", Reason: selectValue(correlation, "diagonal must be finite and positive", "diagonal must be finite and nonnegative")}
		}
	}
	for k := range out[:size] {
		i, j := k/n, k%n
		switch {
		case !correlation:
			out[k] = sqrt(cov[k*n+k])
		case i == j:
			out[k] = 1
		default:
			out[k] = cov[k] / sqrt(T(cov[i*n+i]*cov[j*n+j]))
		}
	}
	return nil
}

func checkCovariance[T Float](jac []T, m, n int, cost *T, cov, work []T) error {
	size := n * n
	switch {
	case n <= 0:
		return &InvalidInputError{Name: "n", Reason: "must be positive"}
	case m < n || (cost != nil && m == n):
		return &InvalidInputError{Name: "m", Reason: "must exceed n"}
	case m > int(^uint(0)>>1)/n:
		return &InvalidInputError{Name: "jac", Reason: "matrix size overflow"}
	case len(jac) < m*n:
		return &InvalidInputError{Name: "jac", Reason: "must have at least m * n elements"}
	case cost != nil && (!isFinite(*cost) || *cost < 0):
		return &InvalidInputError{Name: "cost", Reason: "must be finite and nonnegative"}
	case len(cov) < size:
		return &InvalidInputError{Name: "cov", Reason: "must have at least n * n elements"}
	case size > int(^uint(0)>>1)-n:
		return &InvalidInputError{Name: "work", Reason: "work size overflow"}
	case len(work) < size+n:
		return &InvalidInputError{Name: "work", Reason: "must have at least n * n + n elements"}
	}
	return nil
}

func scaledCovariance[T Float](jac []T, m, n int, s2 T, cov, work []T) error {
	a, b := work[:n*n], work[n*n:n*n+n]
	for p := range a {
		i, j, sum := p/n, p%n, T(0)
		for k := 0; k < m; k++ {
			sum += T(jac[k*n+i] * jac[k*n+j])
		}
		a[p] = sum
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
