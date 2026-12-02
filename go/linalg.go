package optimsmall

import "math"

// CholeskyFactor replaces the lower triangle of row-major A with L, A = L L^T.
// L has square-root matrix units; the upper triangle and trailing entries stay intact.
// InvalidInputError reports n or a; NotPositiveDefiniteError gives the first failed
// pivot (including NaN). Earlier columns may already have been overwritten.
func CholeskyFactor[T Float](a []T, n int) error {
	if err := checkMatrix(len(a), n, "a"); err != nil {
		return err
	}
	for j := 0; j < n; j++ {
		s := a[j*n+j]
		for k := 0; k < j; k++ {
			s -= T(a[j*n+k] * a[j*n+k])
		}
		if s <= 0 || isNaN(s) {
			return &NotPositiveDefiniteError{Column: j}
		}
		d := sqrt(s)
		a[j*n+j] = d
		for i := j + 1; i < n; i++ {
			s := a[i*n+j]
			for k := 0; k < j; k++ {
				s -= T(a[i*n+k] * a[j*n+k])
			}
			a[i*n+j] = s / d
		}
	}
	return nil
}

// CholeskySolve replaces b with x solving L L^T x = b, in right-hand-side/matrix
// units. Only the first n entries change; pivots are assumed valid.
// InvalidInputError checks n, l, then b before mutation.
func CholeskySolve[T Float](l []T, n int, b []T) error {
	if err := checkMatrix(len(l), n, "l"); err != nil {
		return err
	}
	if len(b) < n {
		return &InvalidInputError{Name: "b", Reason: "must have at least n elements"}
	}
	for i := 0; i < n; i++ {
		s := b[i]
		for k := 0; k < i; k++ {
			s -= T(l[i*n+k] * b[k])
		}
		b[i] = s / l[i*n+i]
	}
	for i := n - 1; i >= 0; i-- {
		s := b[i]
		for k := i + 1; k < n; k++ {
			s -= T(l[k*n+i] * b[k])
		}
		b[i] = s / l[i*n+i]
	}
	return nil
}

// CholeskyLogdet returns the dimensionless 2 sum log(L_ii), in diagonal order.
// InvalidInputError reports invalid n, short l, size overflow or nonpositive/NaN pivots.
func CholeskyLogdet[T Float](l []T, n int) (T, error) {
	if err := checkFactor(l, n); err != nil {
		return 0, err
	}
	sum := T(0)
	for i := 0; i < n; i++ {
		sum += T(math.Log(float64(l[i*n+i])))
	}
	return 2 * sum, nil
}

// CholeskyInverse writes (L L^T)^-1 to the first n*n row-major out entries,
// in inverse matrix units, using one solve per column.
// InvalidInputError checks n, l and its pivots, then out before mutation.
func CholeskyInverse[T Float](l []T, n int, out []T) error {
	if err := checkFactor(l, n); err != nil {
		return err
	}
	if err := checkMatrix(len(out), n, "out"); err != nil {
		return err
	}
	for j := 0; j < n; j++ {
		row := out[j*n : (j+1)*n]
		clear(row)
		row[j] = 1
		if err := CholeskySolve(l, n, row); err != nil {
			return err
		}
	}
	for i := 0; i < n; i++ {
		for j := 0; j < i; j++ {
			out[i*n+j], out[j*n+i] = out[j*n+i], out[i*n+j]
		}
	}
	return nil
}

// CholeskyRank1Update replaces the lower factor with that of L L^T + v v^T,
// overwriting v (in factor units); upper and trailing entries stay intact.
// InvalidInputError checks n, l and its pivots, then n finite v entries before mutation.
func CholeskyRank1Update[T Float](l []T, n int, v []T) error {
	if err := checkFactor(l, n); err != nil {
		return err
	}
	if len(v) < n {
		return &InvalidInputError{Name: "v", Reason: "must have n finite elements"}
	}
	for _, x := range v[:n] {
		if !isFinite(x) {
			return &InvalidInputError{Name: "v", Reason: "must have n finite elements"}
		}
	}
	for k := 0; k < n; k++ {
		if v[k] == 0 {
			continue
		}
		d := l[k*n+k]
		r := T(math.Hypot(float64(d), float64(v[k])))
		c, s := r/d, v[k]/d
		l[k*n+k] = r
		for i := k + 1; i < n; i++ {
			l[i*n+k] = (l[i*n+k] + T(s*v[i])) / c
			v[i] = T(c*v[i]) - T(s*l[i*n+k])
		}
	}
	return nil
}

func checkMatrix(length, n int, name string) error {
	if n <= 0 {
		return &InvalidInputError{Name: "n", Reason: "must be positive"}
	}
	if n > int(^uint(0)>>1)/n {
		return &InvalidInputError{Name: name, Reason: "matrix size overflow"}
	}
	if length < n*n {
		return &InvalidInputError{Name: name, Reason: "must have at least n * n elements"}
	}
	return nil
}

func checkFactor[T Float](l []T, n int) error {
	if err := checkMatrix(len(l), n, "l"); err != nil {
		return err
	}
	for i := 0; i < n; i++ {
		if d := l[i*n+i]; d <= 0 || isNaN(d) {
			return &InvalidInputError{Name: "l", Reason: "pivots must be positive"}
		}
	}
	return nil
}
