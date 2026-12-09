package optimsmall

import "math"

// NelderMeadWorkLen returns (n+1)*n+(n+1)+3*n workspace entries for n
// coordinates. Counts are dimensionless. No error is returned; arithmetic must fit int.
func NelderMeadWorkLen(n int) int { return (n+1)*n + (n + 1) + 3*n }

// NelderMead minimizes f with simplex coefficients 1, 2, 1/2, 1/2 and
// initial steps 0.05*max(abs(x[i]),1). Coordinates, objective and absolute
// tolerances use caller units; relative tolerances are dimensionless. Nil options
// select defaults. Work needs NelderMeadWorkLen(len(x)) entries. The best point
// overwrites x, including on IterationLimitError. InvalidInputError names x,
// an option, or work; NonFiniteValueError reports a nonfinite start value.
// Nonfinite trials count as positive infinity.
func NelderMead[T Float](f func([]T) T, x []T, options *Options[T], work []T) (Minimum[T], error) {
	return nmMinimize(f, x, options, work, nil, nil)
}

// NelderMeadBounded uses the NelderMead simplex formula clipped to inclusive
// finite lower/upper bounds, reversing initial steps that exceed upper. Bounds
// and x use caller coordinate units; f and absolute function tolerances use
// objective units. Nil options select defaults. InvalidInputError names lower,
// upper, x, an option, or work, checked in that order. NonFiniteValueError reports
// a nonfinite start value. IterationLimitError leaves the best vertex in x.
// Work needs NelderMeadWorkLen(len(x)) entries.
func NelderMeadBounded[T Float](f func([]T) T, x, lower, upper []T, options *Options[T], work []T) (Minimum[T], error) {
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
	for i, v := range x {
		if lower[i] > upper[i] {
			return Minimum[T]{}, &InvalidInputError{Name: "lower", Reason: "must not exceed upper"}
		}
		if v < lower[i] || v > upper[i] {
			return Minimum[T]{}, &InvalidInputError{Name: "x", Reason: "must lie inside bounds"}
		}
	}
	return nmMinimize(f, x, options, work, lower, upper)
}

type nmSimplex[T Float] struct {
	vertices, values, lower, upper []T
	n                              int
}

func (s *nmSimplex[T]) vertex(i int) []T { return s.vertices[i*s.n : (i+1)*s.n] }

func (s *nmSimplex[T]) clip(point []T) {
	if s.lower != nil {
		for i, v := range point {
			point[i] = fmin(fmax(v, s.lower[i]), s.upper[i])
		}
	}
}

func nmOptions[T Float](x []T, options *Options[T], work []T) (Options[T], error) {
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
	if len(work) < NelderMeadWorkLen(len(x)) {
		return o, &InvalidInputError{Name: "work", Reason: "must hold the simplex and trial points"}
	}
	return o, nil
}

func nmMinimize[T Float](f func([]T) T, x []T, options *Options[T], work, lower, upper []T) (Minimum[T], error) {
	o, err := nmOptions(x, options, work)
	if err != nil {
		return Minimum[T]{}, err
	}
	n := len(x)
	end := (n + 1) * n
	s := nmSimplex[T]{vertices: work[:end], values: work[end : end+n+1], lower: lower, upper: upper, n: n}
	rest := work[end+n+1:]
	centroid, reflected, trial := rest[:n], rest[n:2*n], rest[2*n:3*n]
	if err := s.initialize(f, x); err != nil {
		return Minimum[T]{}, err
	}
	evaluations, iterations := uint32(min(uint64(n+1), uint64(math.MaxUint32))), uint32(0)
	for {
		b, w, second := s.rank()
		fb := s.values[b]
		converged := s.converged(b, w, o)
		if converged || iterations >= o.MaxIter || evaluations >= o.MaxEvals {
			copy(x, s.vertex(b))
			if !converged {
				return Minimum[T]{}, &IterationLimitError[T]{T(math.NaN()), fb, iterations, evaluations}
			}
			return Minimum[T]{Value: fb, Iterations: iterations, Evaluations: evaluations, Stop: StopTolerance}, nil
		}
		iterations++
		s.reflect(w, centroid, reflected)
		fr := value(f(reflected))
		evaluations++
		evaluations += s.step(f, b, w, second, centroid, reflected, trial, fr)
	}
}

func (s *nmSimplex[T]) initialize(f func([]T) T, x []T) error {
	for i := range s.values {
		v := s.vertex(i)
		copy(v, x)
		if i > 0 {
			j := i - 1
			step := T(.05) * fmax(abs(v[j]), T(1))
			if j < len(s.upper) && v[j]+step > s.upper[j] {
				step = -step
			}
			v[j] += step
		}
		s.clip(v)
	}
	for i := range s.values {
		raw := f(s.vertex(i))
		if i == 0 && !isFinite(raw) {
			return &NonFiniteValueError{Evaluations: 1}
		}
		s.values[i] = value(raw)
	}
	return nil
}

func (s *nmSimplex[T]) rank() (best, worst, secondWorst int) {
	b, w := 0, 0
	for i, v := range s.values {
		if v < s.values[b] {
			b = i
		}
		if v >= s.values[w] {
			w = i
		}
	}
	second := 0
	if w == 0 {
		second = 1
	}
	for i, v := range s.values {
		if i != w && v > s.values[second] {
			second = i
		}
	}
	return b, w, second
}

func (s *nmSimplex[T]) converged(b, w int, o Options[T]) bool {
	best, scale, size := s.vertex(b), T(0), T(0)
	for _, v := range best {
		scale = fmax(scale, abs(v))
	}
	for i, v := range s.vertices {
		size = fmax(size, abs(v-best[i%s.n]))
	}
	return size <= o.XTolerance(scale) && s.values[w]-s.values[b] <= o.FTolerance(s.values[b])
}

func (s *nmSimplex[T]) reflect(w int, centroid, reflected []T) {
	clear(centroid)
	for i := range s.values {
		if i != w {
			for j, v := range s.vertex(i) {
				centroid[j] += v
			}
		}
	}
	for j := range centroid {
		centroid[j] /= fromLen[T](s.n)
	}
	for j, v := range s.vertex(w) {
		reflected[j] = centroid[j] + (centroid[j] - v)
	}
	s.clip(reflected)
}

func (s *nmSimplex[T]) replace(i int, point []T, fv T) {
	copy(s.vertex(i), point)
	s.values[i] = fv
}

func (s *nmSimplex[T]) step(f func([]T) T, b, w, second int, centroid, reflected, trial []T, fr T) uint32 {
	if fr < s.values[b] {
		for j, v := range s.vertex(w) {
			trial[j] = centroid[j] + T(T(2)*(centroid[j]-v))
		}
		s.clip(trial)
		fe := value(f(trial))
		if fe < fr {
			s.replace(w, trial, fe)
		} else {
			s.replace(w, reflected, fr)
		}
		return 1
	}
	if fr < s.values[second] {
		s.replace(w, reflected, fr)
		return 0
	}
	outside := fr < s.values[w]
	target := s.vertex(w)
	if outside {
		target = reflected
	}
	for j, v := range target {
		trial[j] = centroid[j] + T(T(.5)*(v-centroid[j]))
	}
	s.clip(trial)
	fc := value(f(trial))
	if (outside && fc <= fr) || (!outside && fc < s.values[w]) {
		s.replace(w, trial, fc)
		return 1
	}
	copy(trial, s.vertex(b))
	evaluations := uint32(1)
	for i := range s.values {
		if i == b {
			continue
		}
		v := s.vertex(i)
		for j, best := range trial {
			v[j] = best + T(T(.5)*(v[j]-best))
		}
		s.clip(v)
		s.values[i] = value(f(v))
		evaluations++
	}
	return evaluations
}
