package optimsmall

import (
	"errors"
	"math"
)

// Loss selects dimensionless rho(z), z=(r/fScale)^2; errors are reported by solvers.
type Loss int

// Supported dimensionless residual losses.
const (
	LossLinear Loss = iota // LossLinear uses rho(z)=z.
	LossSoftL1             // LossSoftL1 uses rho(z)=2*(sqrt(1+z)-1).
	LossHuber              // LossHuber uses z below 1, otherwise 2*sqrt(z)-1.
	LossCauchy             // LossCauchy uses rho(z)=log(1+z).
	LossArctan             // LossArctan uses rho(z)=atan(z).
)

// String returns the unitless loss name, or Unknown for an invalid value; no errors.
func (l Loss) String() string {
	if l < LossLinear || l > LossArctan {
		return "Unknown"
	}
	return [...]string{"Linear", "SoftL1", "Huber", "Cauchy", "Arctan"}[l]
}

func lmAdd(a, b int) int {
	top := int(^uint(0) >> 1)
	if a < 0 || b < 0 || a > top-b {
		return top
	}
	return a + b
}

func lmMul(a, b int) int {
	top := int(^uint(0) >> 1)
	if a < 0 || b < 0 || (b != 0 && a > top/b) {
		return top
	}
	return a * b
}

// LmWorkLen returns m*n+2*m+2*n*n+3*n scalar entries, saturating at maximum int; no errors or dimension validation.
func LmWorkLen(m, n int) int {
	return lmAdd(lmAdd(lmMul(m, n), lmMul(2, m)), lmAdd(lmMul(2, lmMul(n, n)), lmMul(3, n)))
}

// LmRobustWorkLen returns LmWorkLen(m,n)+2*m+n scalar entries, saturating at maximum int; no errors or dimension validation.
func LmRobustWorkLen(m, n int) int { return lmAdd(LmWorkLen(m, n), lmAdd(lmAdd(m, m), n)) }

// LevenbergMarquardt minimizes sum(r*r)/2 with (J^T J+mu I) dx=-J^T r. Cost has squared residual units; x retains the best parameters. Errors: InvalidInputError (x, m, options, work in order), NonFiniteValueError at start, IterationLimitError with best cost. Nil options use defaults.
func LevenbergMarquardt[T Float](residual func([]T, []T), jacobian func([]T, []T), x []T, m int, options *Options[T], work []T) (Minimum[T], error) {
	evaluate := func(x, _, j, _ []T) (uint32, error) { jacobian(x, j); return 0, nil }
	return runLm(residual, evaluate, x, m, options, work)
}

// LevenbergMarquardtFd minimizes sum(r*r)/2 using forward differences with sqrt(eps) relative steps. Cost has squared residual units; x retains the best parameters. Errors and checks match LevenbergMarquardt; NonFiniteValueError also reports difference samples. Each Jacobian counts n residual calls.
func LevenbergMarquardtFd[T Float](residual func([]T, []T), x []T, m int, options *Options[T], work []T) (Minimum[T], error) {
	evaluate := func(x, r, j, w []T) (uint32, error) { return JacobianFd(residual, x, r, j, w) }
	return runLm(residual, evaluate, x, m, options, work)
}

func checkLm[T Float](x []T, m int, options *Options[T], work int) (Options[T], error) {
	o := defaultOptions[T]()
	if options != nil {
		o = *options
	}
	if err := checkDiffX(x); err != nil {
		return o, err
	}
	if m < len(x) {
		return o, &InvalidInputError{Name: "m", Reason: "must be at least x.len()"}
	}
	if err := o.Validate(); err != nil {
		return o, err
	}
	size := LmWorkLen(m, len(x))
	if size == int(^uint(0)>>1) || work < size {
		return o, &InvalidInputError{Name: "work", Reason: "must hold lm_work_len(m, n) entries"}
	}
	return o, nil
}

// LevenbergMarquardtWeighted minimizes sum(weights*r*r)/2, scaling residual and Jacobian rows by sqrt(weights). Cost has weighted squared residual units. Checks LM inputs then m finite nonnegative weights (InvalidInputError name weights); other errors match LevenbergMarquardt. Zero weights are valid; x retains the best parameters.
func LevenbergMarquardtWeighted[T Float](residual func([]T, []T), jacobian func([]T, []T), weights []T, x []T, m int, options *Options[T], work []T) (Minimum[T], error) {
	if _, err := checkLm(x, m, options, len(work)); err != nil {
		return Minimum[T]{}, err
	}
	bad := len(weights) != m
	for _, w := range weights {
		bad = bad || !isFinite(w) || w < 0
	}
	if bad {
		return Minimum[T]{}, &InvalidInputError{Name: "weights", Reason: "must have m finite nonnegative entries"}
	}
	r := func(x, r []T) {
		residual(x, r)
		for k, w := range weights {
			r[k] *= sqrt(w)
		}
	}
	j := func(x, j []T) {
		jacobian(x, j)
		for k, w := range weights {
			scale := sqrt(w)
			for i := range x {
				j[k*len(x)+i] *= scale
			}
		}
	}
	return LevenbergMarquardt(r, j, x, m, options, work)
}

func lmCost[T Float](r []T) T {
	sum := T(0)
	for _, v := range r {
		if !isFinite(v) {
			return T(math.Inf(1))
		}
		sum += T(v * v)
	}
	return .5 * sum
}

func lmNorm[T Float](x []T) T {
	norm := T(0)
	for _, v := range x {
		norm = fmax(norm, abs(v))
	}
	return norm
}

func lmNormal[T Float](jac, r, a, g []T) {
	n := len(g)
	for i := range g {
		g[i] = 0
		for k, rk := range r {
			g[i] += T(jac[k*n+i] * rk)
		}
		for j := range g {
			sum := T(0)
			for k := range r {
				sum += T(jac[k*n+i] * jac[k*n+j])
			}
			a[i*n+j] = sum
		}
	}
}

type lmMemory[T Float] struct{ jac, r, rn, a, l, g, dx, xn []T }

func lmSplit[T Float](work []T, m, n int) lmMemory[T] {
	take := func(size int) []T { head := work[:size]; work = work[size:]; return head }
	return lmMemory[T]{take(m * n), take(m), take(m), take(n * n), take(n * n), take(n), take(n), take(n)}
}

func (s lmMemory[T]) step(mu T) (bool, error) {
	n := len(s.g)
	copy(s.l, s.a)
	for i := range s.g {
		s.l[i*n+i] += mu
	}
	positive := CholeskyFactor(s.l, n) == nil
	if positive {
		for i, gi := range s.g {
			s.dx[i] = -gi
		}
		return positive, CholeskySolve(s.l, n, s.dx)
	}
	return positive, nil
}

func lmLimit[T Float](fit Minimum[T]) error {
	return &IterationLimitError[T]{X: T(math.NaN()), Value: fit.Value, Iterations: fit.Iterations, Evaluations: fit.Evaluations}
}

func lmStart[T Float](residual func([]T, []T), jacobian func([]T, []T, []T, []T) (uint32, error), x []T, s lmMemory[T]) (Minimum[T], T, error) {
	residual(x, s.r)
	for _, v := range s.r {
		if !isFinite(v) {
			return Minimum[T]{}, 0, &NonFiniteValueError{Evaluations: 1}
		}
	}
	fit := Minimum[T]{Value: lmCost(s.r), Evaluations: 1, Jacobians: 1, Stop: StopGradient}
	ev, err := jacobian(x, s.r, s.jac, s.rn)
	if err != nil {
		return Minimum[T]{}, 0, err
	}
	fit.Evaluations += ev
	lmNormal(s.jac, s.r, s.a, s.g)
	mu := T(0)
	for i := range x {
		mu = fmax(mu, s.a[i*len(x)+i])
	}
	mu *= T(1e-3)
	return fit, mu, nil
}

func (s lmMemory[T]) trial(residual func([]T, []T), x []T, mu, cost T) (T, T) {
	for i, xi := range x {
		s.xn[i] = xi + s.dx[i]
	}
	residual(s.xn, s.rn)
	next, pred := lmCost(s.rn), T(0)
	for i, d := range s.dx {
		pred += T(d * (T(mu*d) - s.g[i]))
	}
	pred *= .5
	return next, (cost - next) / pred
}

func runLm[T Float](residual func([]T, []T), jacobian func([]T, []T, []T, []T) (uint32, error), x []T, m int, options *Options[T], work []T) (Minimum[T], error) {
	o, err := checkLm(x, m, options, len(work))
	if err != nil {
		return Minimum[T]{}, err
	}
	s := lmSplit(work, m, len(x))
	fit, mu, err := lmStart(residual, jacobian, x, s)
	if err != nil {
		return Minimum[T]{}, err
	}
	nu := T(2)
	for {
		if lmNorm(s.g) <= o.Gtol {
			return fit, nil
		}
		if fit.Iterations >= o.MaxIter || fit.Evaluations >= o.MaxEvals {
			return Minimum[T]{}, lmLimit(fit)
		}
		fit.Iterations++
		ok, err := s.step(mu)
		if err != nil {
			return Minimum[T]{}, err
		}
		if !ok {
			mu *= nu
			nu *= 2
			continue
		}
		if lmNorm(s.dx) <= o.XTolerance(lmNorm(x)) {
			fit.Stop = StopSmallStep
			return fit, nil
		}
		next, rho := s.trial(residual, x, mu, fit.Value)
		fit.Evaluations++
		if isFinite(next) && rho > 0 {
			copy(x, s.xn)
			copy(s.r, s.rn)
			fit.Value = next
			ev, err := jacobian(x, s.r, s.jac, s.rn)
			if err != nil {
				return Minimum[T]{}, err
			}
			fit.Evaluations += ev
			fit.Jacobians++
			lmNormal(s.jac, s.r, s.a, s.g)
			t := T(2*rho) - 1
			mu *= fmax(T(1)/T(3), 1-T(T(t*t)*t))
			nu = 2
		} else {
			mu *= nu
			nu *= 2
		}
	}
}

func lmLossTerms[T Float](loss Loss, z T) (T, T) {
	switch loss {
	case LossSoftL1:
		s := sqrt(1 + z)
		return 2 * (z / (s + 1)), 1 / s
	case LossHuber:
		if z > 1 {
			s := sqrt(z)
			return T(2*s) - 1, 1 / s
		}
		return z, 1
	case LossCauchy:
		return T(math.Log1p(float64(z))), 1 / (1 + z)
	case LossArctan:
		return T(math.Atan(float64(z))), 1 / (1 + T(z*z))
	case LossLinear:
		return z, 1
	default:
		return z, 1
	}
}

func lmRobustCost[T Float](r, weights []T, loss Loss, scale T) T {
	sum := T(0)
	for k, v := range r {
		q := v / scale
		rho, w := lmLossTerms(loss, q*q)
		weights[k] = w
		sum += T(T(T(T(.5)*scale)*scale) * rho)
	}
	return sum
}

// LevenbergMarquardtRobust minimizes sum(fScale^2*rho((r/fScale)^2))/2 by iteratively reweighted LM. fScale has residual units and cost has squared residual units. Checks LM inputs, robust workspace, then finite positive f_scale; errors are InvalidInputError, NonFiniteValueError or IterationLimitError with best cost. Linear loss delegates to ordinary LM; x retains the best parameters.
func LevenbergMarquardtRobust[T Float](residual func([]T, []T), jacobian func([]T, []T), loss Loss, fScale T, x []T, m int, options *Options[T], work []T) (Minimum[T], error) {
	o, err := checkLm(x, m, options, len(work))
	if err != nil {
		return Minimum[T]{}, err
	}
	if len(work) < LmRobustWorkLen(m, len(x)) {
		return Minimum[T]{}, &InvalidInputError{Name: "work", Reason: "too short for robust LM"}
	}
	if !isFinite(fScale) || fScale <= 0 {
		return Minimum[T]{}, &InvalidInputError{Name: "f_scale", Reason: "must be finite and positive"}
	}
	if loss == LossLinear {
		return LevenbergMarquardt(residual, jacobian, x, m, &o, work)
	}
	r, weights, previous, scratch := work[:m], work[m:2*m], work[2*m:2*m+len(x)], work[2*m+len(x):]
	residual(x, r)
	for _, v := range r {
		if !isFinite(v) {
			return Minimum[T]{}, &NonFiniteValueError{Evaluations: 1}
		}
	}
	fit := Minimum[T]{Value: lmRobustCost(r, weights, loss, fScale), Evaluations: 1, Stop: StopTolerance}
	for fit.Iterations < o.MaxIter && fit.Evaluations < o.MaxEvals-1 {
		copy(previous, x)
		oldCost, inner := fit.Value, o
		inner.MaxEvals = o.MaxEvals - fit.Evaluations - 1
		result, err := LevenbergMarquardtWeighted(residual, jacobian, weights, x, m, &inner, scratch)
		fit.Iterations++
		var limit *IterationLimitError[T]
		exhausted := errors.As(err, &limit)
		if err != nil && !exhausted {
			return Minimum[T]{}, err
		}
		ev, nj := result.Evaluations, result.Jacobians
		if exhausted {
			ev, nj = limit.Evaluations, 0
		}
		fit.Jacobians += nj
		residual(x, r)
		fit.Evaluations += ev + 1
		fit.Value = lmRobustCost(r, weights, loss, fScale)
		change := T(0)
		for i, a := range x {
			change = fmax(change, abs(a-previous[i]))
		}
		if !exhausted && change <= T(o.XtolRel*(1+lmNorm(x))) && abs(fit.Value-oldCost) <= T(o.FtolRel*(1+abs(fit.Value))) {
			return fit, nil
		}
		if exhausted {
			break
		}
	}
	return Minimum[T]{}, lmLimit(fit)
}
