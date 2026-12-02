package optimsmall

import "math"

func checkDiffX[T Float](x []T) error {
	if len(x) == 0 {
		return &InvalidInputError{Name: "x", Reason: "must be nonempty and finite"}
	}
	for _, v := range x {
		if !isFinite(v) {
			return &InvalidInputError{Name: "x", Reason: "must be nonempty and finite"}
		}
	}
	return nil
}

func diffStep[T Float](x, h0 T) T {
	h := h0 * abs(x)
	if h == 0 {
		return h0
	}
	return h
}

func addEvaluations(n, step uint32) uint32 {
	if n > math.MaxUint32-step {
		return math.MaxUint32
	}
	return n + step
}

// GradientRichardson computes d2+(d2-d1)/3 from central differences at h and
// h/2, h=sqrt(cbrt(eps))*abs(x[j]) (use sqrt(cbrt(eps)) at zero).
// Entries have objective/coordinate units. It restores x and returns 4*len(x)
// calls. Errors are InvalidInputError (x, g) or NonFiniteValueError with counts.
func GradientRichardson[T Float](f func([]T) T, x, g []T) (uint32, error) {
	return centralGradient(f, x, g, true)
}

// GradientFd computes (f(x+h)-f(x-h))/(xp-xm), h=cbrt(eps)*abs(x[j]),
// using cbrt(eps) at zero. Entries have objective/coordinate units. It restores
// x and returns 2*len(x) calls. Errors are InvalidInputError (x, g) or
// NonFiniteValueError with the number of calls through the failing pair.
func GradientFd[T Float](f func([]T) T, x, g []T) (uint32, error) {
	return centralGradient(f, x, g, false)
}

func centralGradient[T Float](f func([]T) T, x, g []T, richardson bool) (uint32, error) {
	if err := checkDiffX(x); err != nil {
		return 0, err
	}
	if len(g) < len(x) {
		return 0, &InvalidInputError{Name: "g", Reason: "must hold at least x.len() entries"}
	}
	h0 := cbrt(epsilon[T]())
	steps := 1
	if richardson {
		h0 = sqrt(h0)
		steps = 2
	}
	evaluations := uint32(0)
	for j, xj := range x {
		h := diffStep(xj, h0)
		var d [2]T
		for i := 0; i < steps; i++ {
			step := h / T(i+1)
			xp, xm := xj+step, xj-step
			x[j] = xp
			fp := f(x)
			x[j] = xm
			fm := f(x)
			x[j] = xj
			evaluations = addEvaluations(evaluations, 2)
			if !isFinite(fp) || !isFinite(fm) {
				return 0, &NonFiniteValueError{Evaluations: evaluations}
			}
			d[i] = (fp - fm) / (xp - xm)
		}
		g[j] = d[0]
		if richardson {
			g[j] = d[1] + (d[1]-d[0])/3
		}
	}
	return evaluations, nil
}

// DerivativeRichardson computes d2+(d2-d1)/3 from central steps h and h/2,
// h=sqrt(cbrt(eps))*abs(x), using sqrt(cbrt(eps)) at zero. The derivative has
// objective/coordinate units. It returns four calls; errors are InvalidInputError
// for non-finite x or NonFiniteValueError with calls through the failing pair.
func DerivativeRichardson[T Float](f func(T) T, x T) (T, uint32, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, 0, err
	}
	point, g := []T{x}, []T{0}
	n, err := GradientRichardson(func(v []T) T { return f(v[0]) }, point, g)
	return g[0], n, err
}

// JacobianFd writes row-major (r(x+h)-r0)/h with h=sqrt(eps)*abs(x[j]),
// using sqrt(eps) at zero and the represented displacement. Entries have
// residual/coordinate units. It restores x and returns len(x) calls. Errors are
// InvalidInputError (x, r0, jac, work in order) or NonFiniteValueError.
func JacobianFd[T Float](f func([]T, []T), x, r0, jac, work []T) (uint32, error) {
	if err := checkDiffX(x); err != nil {
		return 0, err
	}
	n, m := len(x), len(r0)
	if m == 0 {
		return 0, &InvalidInputError{Name: "r0", Reason: "must be nonempty"}
	}
	if len(jac)/m < n {
		return 0, &InvalidInputError{Name: "jac", Reason: "must hold r0.len() * x.len() entries"}
	}
	if len(work) < m {
		return 0, &InvalidInputError{Name: "work", Reason: "must hold at least r0.len() entries"}
	}
	work = work[:m]
	evaluations := uint32(0)
	for j, xj := range x {
		xp := xj + diffStep(xj, sqrt(epsilon[T]()))
		x[j] = xp
		h := xp - xj
		f(x, work)
		x[j] = xj
		evaluations = addEvaluations(evaluations, 1)
		for _, v := range work {
			if !isFinite(v) {
				return 0, &NonFiniteValueError{Evaluations: evaluations}
			}
		}
		for k, r := range work {
			jac[k*n+j] = (r - r0[k]) / h
		}
	}
	return evaluations, nil
}

// HessianFd computes diagonal (fp-2*f0+fm)/(h*h) and mixed four-point
// differences divided by 4*hi*hj, with h=sqrt(sqrt(eps))*abs(x[j]) (at zero,
// sqrt(sqrt(eps))) adjusted to the represented displacement. Entries have
// objective/coordinate-squared units. It restores x and uses 1+2*len(x)^2
// calls. Errors are InvalidInputError (x, hess) or NonFiniteValueError.
func HessianFd[T Float](f func([]T) T, x, hess []T) (uint32, error) {
	if err := checkDiffX(x); err != nil {
		return 0, err
	}
	n := len(x)
	if len(hess)/n < n {
		return 0, &InvalidInputError{Name: "hess", Reason: "must hold x.len() * x.len() entries"}
	}
	evaluations := uint32(1)
	f0 := f(x)
	if !isFinite(f0) {
		return 0, &NonFiniteValueError{Evaluations: evaluations}
	}
	h0 := sqrt(sqrt(epsilon[T]()))
	for i, xi := range x {
		hi := T(xi+diffStep(xi, h0)) - xi
		fp, err := hessianSample(f, x, i, xi+hi, i, xi+hi, &evaluations)
		if err != nil {
			return 0, err
		}
		fm, err := hessianSample(f, x, i, xi-hi, i, xi-hi, &evaluations)
		if err != nil {
			return 0, err
		}
		hess[i*n+i] = (fp - T(2*f0) + fm) / (hi * hi)
		for j := i + 1; j < n; j++ {
			xj := x[j]
			hj := T(xj+diffStep(xj, h0)) - xj
			var v [4]T
			for k, sign := range [4][2]T{{1, 1}, {1, -1}, {-1, 1}, {-1, -1}} {
				v[k], err = hessianSample(f, x, i, xi+T(sign[0]*hi), j, xj+T(sign[1]*hj), &evaluations)
				if err != nil {
					return 0, err
				}
			}
			entry := (v[0] - v[1] - v[2] + v[3]) / (T(4*hi) * hj)
			hess[i*n+j], hess[j*n+i] = entry, entry
		}
	}
	return evaluations, nil
}

func hessianSample[T Float](f func([]T) T, x []T, i int, vi T, j int, vj T, evaluations *uint32) (T, error) {
	xi, xj := x[i], x[j]
	x[i], x[j] = vi, vj
	v := f(x)
	x[i], x[j] = xi, xj
	*evaluations = addEvaluations(*evaluations, 1)
	if !isFinite(v) {
		return 0, &NonFiniteValueError{Evaluations: *evaluations}
	}
	return v, nil
}
