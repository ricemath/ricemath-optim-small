package optimsmall

import "math"

// NnlsMaxN is the largest number of unknowns of the NNLS functions.
const NnlsMaxN = 64

// NnlsOutcome is the result of the NNLS functions. ResidualNorm has the units of b, Iterations counts outer passes and FreeCount is the number of unknowns that are not held at a bound.
type NnlsOutcome[T Float] struct {
	ResidualNorm T
	Iterations   uint32
	FreeCount    int
}

// NnlsWorkLen returns the work length m*n + 2*m + 4*n that Nnls, NnlsWeighted and BoundedLeastSquares need.
func NnlsWorkLen(m, n int) int { return m*n + 2*m + 4*n }

type nnlsProb[T Float] struct {
	a, b, sigma []T
	hasSigma    bool
	hasSum      bool
	sumW, sumT  T
	m, n        int
}

func (p *nnlsProb[T]) scale(i int) T {
	if p.hasSigma {
		return 1 / p.sigma[i]
	}
	return 1
}

func (p *nnlsProb[T]) at(i, j int) T {
	if p.hasSum && i+1 == p.m {
		return p.sumW
	}
	return p.a[i*p.n+j] * p.scale(i)
}

func (p *nnlsProb[T]) rhs(i int) T {
	if p.hasSum && i+1 == p.m {
		return p.sumW * p.sumT
	}
	return p.b[i] * p.scale(i)
}

func (p *nnlsProb[T]) norm1() T {
	var best T
	for j := 0; j < p.n; j++ {
		var s T
		for i := 0; i < p.m; i++ {
			s += abs(p.at(i, j))
		}
		best = fmax(best, s)
	}
	return best
}

func (p *nnlsProb[T]) bmax() T {
	var best T
	for i := 0; i < p.m; i++ {
		best = fmax(best, abs(p.rhs(i)))
	}
	return best
}

func nnlsU32(v int) uint32 {
	if v < 0 || v > math.MaxUint32 {
		return math.MaxUint32
	}
	return uint32(v)
}

func nnlsInvalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

func nnlsCheckCommon[T Float](a []T, m, n int, b, x, work []T, workLen int) error {
	if m < 1 {
		return nnlsInvalid("m", "m must be at least 1")
	}
	if n < 1 {
		return nnlsInvalid("n", "n must be at least 1")
	}
	if n > NnlsMaxN {
		return nnlsInvalid("n", "n must be at most 64")
	}
	if len(a) < m*n {
		return nnlsInvalid("a", "a must hold m * n elements")
	}
	if len(b) < m {
		return nnlsInvalid("b", "b must hold m elements")
	}
	if len(x) < n {
		return nnlsInvalid("x", "x must hold n elements")
	}
	if len(work) < workLen {
		return nnlsInvalid("work", "work is shorter than the required length")
	}
	for _, v := range a[:m*n] {
		if !isFinite(v) {
			return nnlsInvalid("a", "a must be finite")
		}
	}
	for _, v := range b[:m] {
		if !isFinite(v) {
			return nnlsInvalid("b", "b must be finite")
		}
	}
	return nil
}

type nnlsLay struct{ w, s, flag, r, qb, qa int }

func nnlsLayout(m, n int) nnlsLay {
	return nnlsLay{0, n, 2 * n, 4 * n, 4*n + m, 4*n + 2*m}
}

func nnlsResidual[T Float](p *nnlsProb[T], x, work []T, l nnlsLay) T {
	var ss T
	for i := 0; i < p.m; i++ {
		s := p.rhs(i)
		for j := 0; j < p.n; j++ {
			s -= p.at(i, j) * x[j]
		}
		work[l.r+i] = s
		ss += s * s
	}
	return sqrt(ss)
}

func nnlsDual[T Float](p *nnlsProb[T], work []T, l nnlsLay) {
	for j := 0; j < p.n; j++ {
		var s T
		for i := 0; i < p.m; i++ {
			s += p.at(i, j) * work[l.r+i]
		}
		work[l.w+j] = s
	}
}

// nnlsAssemble copies the free columns into qa and the reduced right side into qb; it returns the number of free columns.
func nnlsAssemble[T Float](p *nnlsProb[T], work []T, l nnlsLay, fixed []T) int {
	m, n := p.m, p.n
	cols := nnlsFreeCount(work, l, n)
	for i := 0; i < m; i++ {
		t := p.rhs(i)
		for j := 0; j < n; j++ {
			t -= p.at(i, j) * fixed[j]
		}
		work[l.qb+i] = t
		c := 0
		for j := 0; j < n; j++ {
			if work[l.flag+j] > 0.5 {
				work[l.qa+i*cols+c] = p.at(i, j)
				c++
			}
		}
	}
	for j := 0; j < n; j++ {
		work[l.s+j] = 0
	}
	return cols
}

// nnlsReflect applies the Householder reflection of column k to the other columns and to qb; it reports false for a dependent column.
func nnlsReflect[T Float](m, n, cols, k int, work []T, l nnlsLay) bool {
	var full, tail T
	for i := 0; i < m; i++ {
		v := work[l.qa+i*cols+k]
		full += v * v
		if i >= k {
			tail += v * v
		}
	}
	norm := sqrt(tail)
	if norm <= epsilon[T]()*fromLen[T](m+n)*sqrt(full) || norm == 0 {
		return false
	}
	x0 := work[l.qa+k*cols+k]
	alpha := norm
	if x0 > 0 {
		alpha = -norm
	}
	vk := x0 - alpha
	work[l.qa+k*cols+k] = vk
	utu := tail - x0*x0 + vk*vk
	for jj := k + 1; jj < cols; jj++ {
		var d T
		for i := k; i < m; i++ {
			d += work[l.qa+i*cols+k] * work[l.qa+i*cols+jj]
		}
		f := 2 * d / utu
		for i := k; i < m; i++ {
			work[l.qa+i*cols+jj] -= f * work[l.qa+i*cols+k]
		}
	}
	var d T
	for i := k; i < m; i++ {
		d += work[l.qa+i*cols+k] * work[l.qb+i]
	}
	f := 2 * d / utu
	for i := k; i < m; i++ {
		work[l.qb+i] -= f * work[l.qa+i*cols+k]
	}
	work[l.qa+k*cols+k] = alpha
	return true
}

// nnlsSolveFree solves the least squares problem of the free columns by Householder QR; it reports false for dependent columns.
func nnlsSolveFree[T Float](p *nnlsProb[T], work []T, l nnlsLay, fixed []T) bool {
	m, n := p.m, p.n
	cols := nnlsAssemble(p, work, l, fixed)
	for k := 0; k < cols; k++ {
		if !nnlsReflect(m, n, cols, k, work, l) {
			return false
		}
	}
	for k := cols - 1; k >= 0; k-- {
		s := work[l.qb+k]
		for jj := k + 1; jj < cols; jj++ {
			s -= work[l.qa+k*cols+jj] * work[l.qb+jj]
		}
		work[l.qb+k] = s / work[l.qa+k*cols+k]
	}
	c := 0
	for j := 0; j < n; j++ {
		if work[l.flag+j] > 0.5 {
			work[l.s+j] = work[l.qb+c]
			c++
		}
	}
	return true
}

func nnlsRankError() error { return nnlsInvalid("a", "free columns are rank deficient") }

func nnlsNoConvergence[T Float](iterations uint32) error {
	nan := T(math.NaN())
	return &IterationLimitError[T]{X: nan, Value: nan, Iterations: iterations}
}

func nnlsFreeCount[T Float](work []T, l nnlsLay, n int) int {
	free := 0
	for j := 0; j < n; j++ {
		if work[l.flag+j] > 0.5 {
			free++
		}
	}
	return free
}

// nnlsInnerFree repeats the free-set solve until all free unknowns are positive.
func nnlsInnerFree[T Float](p *nnlsProb[T], x, work []T, l nnlsLay) error {
	n := p.n
	var zeros [NnlsMaxN]T
	for {
		if !nnlsSolveFree(p, work, l, zeros[:]) {
			return nnlsRankError()
		}
		ok := true
		alpha := T(math.Inf(1))
		arg := n
		for j := 0; j < n; j++ {
			if work[l.flag+j] > 0.5 && work[l.s+j] <= 0 {
				ok = false
				xj := x[j]
				a := xj / (xj - work[l.s+j])
				if a < alpha {
					alpha = a
					arg = j
				}
			}
		}
		if ok {
			copy(x[:n], work[l.s:l.s+n])
			return nil
		}
		for j := 0; j < n; j++ {
			x[j] += alpha * (work[l.s+j] - x[j])
		}
		x[arg] = 0
		for j := 0; j < n; j++ {
			if work[l.flag+j] > 0.5 && x[j] <= 0 {
				x[j] = 0
				work[l.flag+j] = 0
			}
		}
	}
}

func nnlsCore[T Float](p *nnlsProb[T], x, work []T) (NnlsOutcome[T], error) {
	m, n := p.m, p.n
	l := nnlsLayout(m, n)
	for j := 0; j < n; j++ {
		x[j] = 0
		work[l.flag+j] = 0
	}
	tol := 10 * epsilon[T]() * p.norm1() * p.bmax()
	limit := nnlsU32(3 * n)
	var passes uint32
	for {
		rn := nnlsResidual(p, x, work, l)
		nnlsDual(p, work, l)
		best := n
		bw := tol
		for j := 0; j < n; j++ {
			if work[l.flag+j] < 0.5 && work[l.w+j] > bw {
				bw = work[l.w+j]
				best = j
			}
		}
		if best == n {
			return NnlsOutcome[T]{rn, passes, nnlsFreeCount(work, l, n)}, nil
		}
		if passes >= limit {
			return NnlsOutcome[T]{}, nnlsNoConvergence[T](passes)
		}
		passes++
		work[l.flag+best] = 1
		if err := nnlsInnerFree(p, x, work, l); err != nil {
			return NnlsOutcome[T]{}, err
		}
	}
}

// Nnls solves min ||A x - b||_2 with x_j >= 0 (active set method). a is m by n, row-major; work holds at least NnlsWorkLen(m, n) values and on return work[:n] is the dual vector w = A'(b - A x). Errors: InvalidInputError for m < 1, n outside 1..64, short slices, non-finite values or dependent free columns; IterationLimitError after 3 n passes.
func Nnls[T Float](a []T, m, n int, b, x, work []T) (NnlsOutcome[T], error) {
	if err := nnlsCheckCommon(a, m, n, b, x, work, NnlsWorkLen(m, n)); err != nil {
		return NnlsOutcome[T]{}, err
	}
	p := nnlsProb[T]{a: a, b: b, m: m, n: n}
	return nnlsCore(&p, x, work)
}

// NnlsWeighted is Nnls with row i divided by sigma[i], which has the units of b and must be finite and positive.
func NnlsWeighted[T Float](a []T, m, n int, b, sigma, x, work []T) (NnlsOutcome[T], error) {
	if err := nnlsCheckCommon(a, m, n, b, x, work, NnlsWorkLen(m, n)); err != nil {
		return NnlsOutcome[T]{}, err
	}
	if len(sigma) < m {
		return NnlsOutcome[T]{}, nnlsInvalid("sigma", "sigma must hold m elements")
	}
	for _, s := range sigma[:m] {
		if !isFinite(s) || s <= 0 {
			return NnlsOutcome[T]{}, nnlsInvalid("sigma", "sigma must be finite and positive")
		}
	}
	p := nnlsProb[T]{a: a, b: b, sigma: sigma, hasSigma: true, m: m, n: n}
	return nnlsCore(&p, x, work)
}

// BoundedLeastSquares solves min ||A x - b||_2 with lower[j] <= x_j <= upper[j]; bounds may be infinite. The limit is 3 n + 10 passes. Errors as for Nnls; lower > upper or NaN gives InvalidInputError named lower.
func BoundedLeastSquares[T Float](a []T, m, n int, b, lower, upper, x, work []T) (NnlsOutcome[T], error) {
	if err := nnlsCheckCommon(a, m, n, b, x, work, NnlsWorkLen(m, n)); err != nil {
		return NnlsOutcome[T]{}, err
	}
	if len(lower) < n || len(upper) < n {
		return NnlsOutcome[T]{}, nnlsInvalid("lower", "lower and upper must hold n elements")
	}
	for j := 0; j < n; j++ {
		lo, hi := lower[j], upper[j]
		if isNaN(lo) || isNaN(hi) || lo > hi {
			return NnlsOutcome[T]{}, nnlsInvalid("lower", "need lower <= upper, no NaN")
		}
	}
	p := nnlsProb[T]{a: a, b: b, m: m, n: n}
	return nnlsBounded(&p, lower, upper, x, work)
}

func nnlsBlockStep[T Float](lower, upper, x, work []T, l nnlsLay, n int) (T, int, bool) {
	alpha := T(1)
	arg := n
	atUpper := false
	for j := 0; j < n; j++ {
		if work[l.flag+j] <= 0.5 {
			continue
		}
		xj, sj := x[j], work[l.s+j]
		lo, hi := lower[j], upper[j]
		var ratio T
		up := false
		switch {
		case sj < lo:
			ratio = (xj - lo) / (xj - sj)
		case sj > hi:
			ratio = (hi - xj) / (sj - xj)
			up = true
		default:
			continue
		}
		if ratio < alpha {
			alpha, arg, atUpper = ratio, j, up
		}
	}
	return alpha, arg, atUpper
}

func nnlsReleaseCandidate[T Float](lower, upper, x, work []T, l nnlsLay, n int, tol T) int {
	best := n
	bw := tol
	for j := 0; j < n; j++ {
		if work[l.flag+j] >= 0.5 {
			continue
		}
		wj, xj := work[l.w+j], x[j]
		can := (wj > 0 && xj < upper[j]) || (wj < 0 && xj > lower[j])
		if can && abs(wj) > bw {
			bw = abs(wj)
			best = j
		}
	}
	return best
}

// nnlsBoundedInner repeats the free-set solve and the block step until the step is not blocked.
func nnlsBoundedInner[T Float](p *nnlsProb[T], lower, upper, x, work []T, l nnlsLay) error {
	n := p.n
	var held [NnlsMaxN]T
	for {
		for j := 0; j < n; j++ {
			if work[l.flag+j] > 0.5 {
				held[j] = 0
			} else {
				held[j] = x[j]
			}
		}
		if !nnlsSolveFree(p, work, l, held[:]) {
			return nnlsRankError()
		}
		alpha, arg, atUpper := nnlsBlockStep(lower, upper, x, work, l, n)
		if arg == n {
			for j := 0; j < n; j++ {
				if work[l.flag+j] > 0.5 {
					x[j] = work[l.s+j]
				}
			}
			return nil
		}
		for j := 0; j < n; j++ {
			if work[l.flag+j] > 0.5 {
				x[j] += alpha * (work[l.s+j] - x[j])
			}
		}
		if atUpper {
			x[arg] = upper[arg]
		} else {
			x[arg] = lower[arg]
		}
		work[l.flag+arg] = 0
	}
}

func nnlsBounded[T Float](p *nnlsProb[T], lower, upper, x, work []T) (NnlsOutcome[T], error) {
	m, n := p.m, p.n
	l := nnlsLayout(m, n)
	var xmax T
	for j := 0; j < n; j++ {
		lo, hi := lower[j], upper[j]
		x[j] = fmin(fmax(0, lo), hi)
		work[l.flag+j] = 0
		for _, bd := range [2]T{lo, hi} {
			if isFinite(bd) {
				xmax = fmax(xmax, abs(bd))
			}
		}
	}
	n1 := p.norm1()
	tol := 10 * epsilon[T]() * n1 * (p.bmax() + n1*xmax)
	limit := nnlsU32(3*n + 10)
	var passes uint32
	for {
		rn := nnlsResidual(p, x, work, l)
		nnlsDual(p, work, l)
		best := nnlsReleaseCandidate(lower, upper, x, work, l, n, tol)
		if best == n {
			return NnlsOutcome[T]{rn, passes, nnlsFreeCount(work, l, n)}, nil
		}
		if passes >= limit {
			return NnlsOutcome[T]{}, nnlsNoConvergence[T](passes)
		}
		passes++
		work[l.flag+best] = 1
		if err := nnlsBoundedInner(p, lower, upper, x, work, l); err != nil {
			return NnlsOutcome[T]{}, err
		}
	}
}

func nnlsCheckCov[T Float](a []T, m, n int, x []T, residualNorm T, cov, work []T) error {
	if m < 1 {
		return nnlsInvalid("m", "m must be at least 1")
	}
	if n < 1 || n > NnlsMaxN {
		return nnlsInvalid("n", "n must be in 1..=64")
	}
	if len(a) < m*n {
		return nnlsInvalid("a", "a must hold m * n elements")
	}
	if len(x) < n {
		return nnlsInvalid("x", "x must hold n elements")
	}
	if len(cov) < n*n {
		return nnlsInvalid("cov", "cov must hold n * n elements")
	}
	if len(work) < 2*n*n {
		return nnlsInvalid("work", "work must hold 2 n n elements")
	}
	for _, v := range a[:m*n] {
		if !isFinite(v) {
			return nnlsInvalid("a", "a and x must be finite")
		}
	}
	for _, v := range x[:n] {
		if !isFinite(v) {
			return nnlsInvalid("a", "a and x must be finite")
		}
	}
	if !isFinite(residualNorm) || residualNorm < 0 {
		return nnlsInvalid("residual_norm", "must be finite and not negative")
	}
	return nil
}

// NnlsCovariance returns in cov (n by n, row-major) the covariance of the free unknowns (x_j > 0) for the fixed free set: s2 (A_P' A_P)^-1 with s2 = residualNorm^2 / (m - p). Rows and columns of unknowns at zero are zero. work holds at least 2*n*n values. It is not valid near a bound. Errors: InvalidInputError (m must be larger than the number of free unknowns) or NotPositiveDefiniteError.
func NnlsCovariance[T Float](a []T, m, n int, x []T, residualNorm T, cov, work []T) error {
	if err := nnlsCheckCov(a, m, n, x, residualNorm, cov, work); err != nil {
		return err
	}
	var idx [NnlsMaxN]int
	p := 0
	for j := 0; j < n; j++ {
		if x[j] > 0 {
			idx[p] = j
			p++
		}
	}
	for k := range cov[:n*n] {
		cov[k] = 0
	}
	if p == 0 {
		return nil
	}
	if m <= p {
		return nnlsInvalid("m", "m must be larger than the number of free unknowns")
	}
	for r := 0; r < p; r++ {
		for c := 0; c <= r; c++ {
			var s T
			for i := 0; i < m; i++ {
				s += a[i*n+idx[r]] * a[i*n+idx[c]]
			}
			work[r*p+c] = s
		}
	}
	fac, inv := work[:p*p], work[p*p:]
	if err := CholeskyFactor(fac, p); err != nil {
		return err
	}
	if err := CholeskyInverse(fac, p, inv); err != nil {
		return err
	}
	s2 := residualNorm * residualNorm / fromLen[T](m-p)
	for r := 0; r < p; r++ {
		for c := 0; c < p; c++ {
			cov[idx[r]*n+idx[c]] = s2 * inv[r*p+c]
		}
	}
	return nil
}

// NnlsWithSumConstraint solves Nnls with the extra condition sum(x) = total (not negative, same units as x), by one heavy row of weight 1e6 ||A||_1. The sum holds to about 1e-6 relative. work holds at least NnlsWorkLen(m+1, n) values.
func NnlsWithSumConstraint[T Float](a []T, m, n int, b []T, total T, x, work []T) (NnlsOutcome[T], error) {
	if err := nnlsCheckCommon(a, m, n, b, x, work, 0); err != nil {
		return NnlsOutcome[T]{}, err
	}
	if len(work) < NnlsWorkLen(m+1, n) {
		return NnlsOutcome[T]{}, nnlsInvalid("work", "work is shorter than NnlsWorkLen(m + 1, n)")
	}
	if !isFinite(total) || total < 0 {
		return NnlsOutcome[T]{}, nnlsInvalid("total", "total must be finite and not negative")
	}
	plain := nnlsProb[T]{a: a, b: b, m: m, n: n}
	n1 := plain.norm1()
	if n1 <= 0 {
		n1 = 1
	}
	w := T(1e6) * n1
	p := nnlsProb[T]{a: a, b: b, hasSum: true, sumW: w, sumT: total, m: m + 1, n: n}
	return nnlsCore(&p, x, work)
}
