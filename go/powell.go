package optimsmall

import "math"

// PowellWorkLen returns n*n+3*n workspace entries for n coordinates.
// Counts are dimensionless. No error is returned; arithmetic must fit int.
func PowellWorkLen(n int) int { return n*n + 3*n }

// Powell minimizes f by direction searches, stopping when
// 2*(fs-fx) <= FtolRel*(abs(fs)+abs(fx))+FtolAbs. Coordinates, objective
// values and absolute tolerances use caller units; relative tolerances are
// dimensionless. Nil options select defaults. Work needs PowellWorkLen(len(x))
// entries. InvalidInputError names x, an option, or work in that check order.
// NonFiniteValueError reports a nonfinite start. IterationLimitError reports
// limits or failed line searches. The best point remains in x on a limit.
func Powell[T Float](f func([]T) T, x []T, options *Options[T], work []T) (Minimum[T], error) {
	return powellMinimize(f, x, options, work, nil, nil)
}

// PowellBounded uses the Powell stopping formula with line searches restricted
// to inclusive finite lower/upper bounds. Bounds and coordinates use caller
// units; objective values and absolute function tolerances use objective units.
// Nil options select defaults. InvalidInputError checks lower, upper, bound
// ordering (lower), box membership (x), then Powell inputs in that order.
// NonFiniteValueError and IterationLimitError behave as in Powell, with the best
// point left in x. Work needs PowellWorkLen(len(x)) entries.
func PowellBounded[T Float](f func([]T) T, x, lower, upper []T, options *Options[T], work []T) (Minimum[T], error) {
	for i, bound := range [][]T{lower, upper} {
		name := "lower"
		if i == 1 {
			name = "upper"
		}
		if len(bound) != len(x) {
			return Minimum[T]{}, &InvalidInputError{Name: name, Reason: "must match x and be finite"}
		}
		for _, v := range bound {
			if !isFinite(v) {
				return Minimum[T]{}, &InvalidInputError{Name: name, Reason: "must match x and be finite"}
			}
		}
	}
	for i, l := range lower {
		if l > upper[i] {
			return Minimum[T]{}, &InvalidInputError{Name: "lower", Reason: "must not exceed upper"}
		}
	}
	for i, v := range x {
		if v < lower[i] || v > upper[i] {
			return Minimum[T]{}, &InvalidInputError{Name: "x", Reason: "must be inside the box"}
		}
	}
	return powellMinimize(f, x, options, work, lower, upper)
}

type powellSearch[T Float] struct {
	f                                   func([]T) T
	x, dirs, xs, d, trial, lower, upper []T
	fx                                  T
	iterations, evaluations             uint32
	lineOptions                         Options[T]
}

func powellOptions[T Float](x []T, options *Options[T], work []T) (Options[T], error) {
	o := defaultOptions[T]()
	if len(x) == 0 {
		return o, &InvalidInputError{Name: "x", Reason: "must be nonempty and finite"}
	}
	for _, v := range x {
		if !isFinite(v) {
			return o, &InvalidInputError{Name: "x", Reason: "must be nonempty and finite"}
		}
	}
	if options != nil {
		o = *options
	}
	if err := o.Validate(); err != nil {
		return o, err
	}
	if len(work) < PowellWorkLen(len(x)) {
		return o, &InvalidInputError{Name: "work", Reason: "must hold the directions and trial points"}
	}
	return o, nil
}

func powellMinimize[T Float](f func([]T) T, x []T, options *Options[T], work, lower, upper []T) (Minimum[T], error) {
	o, err := powellOptions(x, options, work)
	if err != nil {
		return Minimum[T]{}, err
	}
	n := len(x)
	dirs, rest := work[:n*n], work[n*n:]
	s := powellSearch[T]{f: f, x: x, dirs: dirs, xs: rest[:n], d: rest[n : 2*n], trial: rest[2*n : 3*n], lower: lower, upper: upper, lineOptions: o}
	clear(dirs)
	for i := 0; i < n; i++ {
		dirs[i*n+i] = 1
	}
	s.fx, s.evaluations = f(x), 1
	if !isFinite(s.fx) {
		return Minimum[T]{}, &NonFiniteValueError{Evaluations: 1}
	}
	s.lineOptions.MaxIter, s.lineOptions.MaxEvals = 100, 200
	for {
		if s.iterations >= o.MaxIter || s.evaluations >= o.MaxEvals {
			return Minimum[T]{}, s.limit()
		}
		s.iterations++
		copy(s.xs, x)
		fs, big, ib := s.fx, T(0), 0
		for i := 0; i < n; i++ {
			fp := s.fx
			if !s.line(dirs[i*n : (i+1)*n]) {
				return Minimum[T]{}, s.limit()
			}
			if fp-s.fx > big {
				big, ib = fp-s.fx, i
			}
		}
		if T(2)*(fs-s.fx) <= T(o.FtolRel*(abs(fs)+abs(s.fx)))+o.FtolAbs {
			return Minimum[T]{Value: s.fx, Iterations: s.iterations, Evaluations: s.evaluations, Stop: StopTolerance}, nil
		}
		if !s.extrapolate(fs, big, ib) {
			return Minimum[T]{}, s.limit()
		}
	}
}

func (s *powellSearch[T]) limit() error {
	return &IterationLimitError[T]{X: T(math.NaN()), Value: s.fx, Iterations: s.iterations, Evaluations: s.evaluations}
}

func powellAdd(a, b uint32) uint32 {
	return uint32(min(uint64(a)+uint64(b), uint64(math.MaxUint32)))
}

func (s *powellSearch[T]) clip(x []T) {
	if s.lower != nil {
		for i, v := range x {
			x[i] = fmin(fmax(v, s.lower[i]), s.upper[i])
		}
	}
}

func (s *powellSearch[T]) extrapolate(fs, big T, ib int) bool {
	for i, v := range s.x {
		s.d[i] = v - s.xs[i]
	}
	for i, v := range s.x {
		s.trial[i] = v + s.d[i]
	}
	s.clip(s.trial)
	ft := value(s.f(s.trial))
	s.evaluations = powellAdd(s.evaluations, 1)
	if ft < fs {
		a, b := fs-s.fx-big, fs-ft
		t := T(T(T(2)*(fs-T(T(2)*s.fx)+ft))*(a*a)) - T(big*(b*b))
		if t < 0 {
			if !s.line(s.d) {
				return false
			}
			n := len(s.x)
			last := s.dirs[(n-1)*n:]
			if ib < n-1 {
				copy(s.dirs[ib*n:(ib+1)*n], last)
			}
			copy(last, s.d)
		}
	}
	return true
}

func (s *powellSearch[T]) interval(u []T) (T, T, bool) {
	largest := fromF64[T](math.MaxFloat32)
	if !is32[T]() {
		largest = fromF64[T](math.MaxFloat64)
	}
	amin, amax, nonzero := -largest, largest, false
	for i, uj := range u {
		if abs(uj) > 0 {
			nonzero = true
			a, b := (s.lower[i]-s.x[i])/uj, (s.upper[i]-s.x[i])/uj
			amin, amax = fmax(amin, fmin(a, b)), fmin(amax, fmax(a, b))
		}
	}
	return amin, amax, nonzero && amin < amax
}

func (s *powellSearch[T]) line(u []T) bool {
	a, b, used := T(0), T(0), uint32(0)
	if s.lower != nil {
		var ok bool
		a, b, ok = s.interval(u)
		if !ok {
			return true
		}
	}
	g := func(alpha T) T {
		for i, v := range s.x {
			s.trial[i] = v + T(alpha*u[i])
		}
		s.clip(s.trial)
		return s.f(s.trial)
	}
	if s.lower == nil {
		br, err := BracketMin(g, T(0), T(1), &s.lineOptions)
		if err != nil {
			return false
		}
		a, b, used = br.A, br.C, br.Evaluations
	}
	m, err := BrentMin(g, a, b, &s.lineOptions)
	if err != nil {
		return false
	}
	if m.Value < s.fx {
		for i, v := range s.x {
			s.x[i] = v + T(m.X*u[i])
		}
		s.clip(s.x)
		s.fx = m.Value
	}
	s.evaluations = powellAdd(s.evaluations, used+m.Evaluations)
	return true
}
