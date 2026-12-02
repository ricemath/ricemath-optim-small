package optimsmall

// BrentMin minimizes f between a and b using golden and parabolic steps.
// It stops at abs(x-mid) <= 2*XTolerance(x)-(hi-lo)/2. Coordinates and
// objective values have caller units; nil options use defaults. Errors are
// InvalidInputError (a, b, options), NonFiniteValueError at the first trial,
// or IterationLimitError carrying the best result. Later non-finite trials
// count as positive infinity.
func BrentMin[T Float](f func(T) T, a, b T, options *Options[T]) (Scalar[T], error) {
	var zero Scalar[T]
	o, err := searchOptions(a, b, options)
	if err != nil {
		return zero, err
	}
	lo, hi := fmin(a, b), fmax(a, b)
	x := lo + T(fromF64[T](0.3819660112501051)*(hi-lo))
	fx := f(x)
	if !isFinite(fx) {
		return zero, &NonFiniteValueError{Evaluations: 1}
	}
	s := brentSearch[T]{lo: lo, hi: hi, x: x, w: x, v: x, fx: fx, fw: fx, fv: fx}
	evaluations, iterations := uint32(1), uint32(0)
	for {
		mid := T(.5) * (s.lo + s.hi)
		t1 := o.XTolerance(s.x)
		t2 := 2 * t1
		if abs(s.x-mid) <= t2-T(.5)*(s.hi-s.lo) {
			return Scalar[T]{s.x, s.fx, [2]T{s.lo, s.hi}, iterations, evaluations, StopTolerance}, nil
		}
		if iterations >= o.MaxIter || evaluations >= o.MaxEvals {
			return zero, &IterationLimitError[T]{s.x, s.fx, iterations, evaluations}
		}
		iterations++
		u := s.trial(mid, t1, t2)
		fu := value(f(u))
		evaluations++
		s.update(u, fu)
	}
}

type brentSearch[T Float] struct{ lo, hi, x, w, v, fx, fw, fv, d, e T }

func (s *brentSearch[T]) trial(mid, t1, t2 T) T {
	parabolic := false
	if abs(s.e) > t1 {
		r := (s.x - s.w) * (s.fx - s.fv)
		q := (s.x - s.v) * (s.fx - s.fw)
		p := T((s.x-s.v)*q) - T((s.x-s.w)*r)
		q = 2 * (q - r)
		if q > 0 {
			p = -p
		} else {
			q = -q
		}
		if abs(p) < abs(T(T(.5)*q)*s.e) && p > T(q*(s.lo-s.x)) && p < T(q*(s.hi-s.x)) {
			s.e, s.d = s.d, p/q
			u := s.x + s.d
			if u-s.lo < t2 || s.hi-u < t2 {
				s.d = -t1
				if s.x < mid {
					s.d = t1
				}
			}
			parabolic = true
		}
	}
	if !parabolic {
		s.e = s.lo - s.x
		if s.x < mid {
			s.e = s.hi - s.x
		}
		s.d = fromF64[T](0.3819660112501051) * s.e
	}
	if abs(s.d) >= t1 {
		return s.x + s.d
	}
	if s.d > 0 {
		return s.x + t1
	}
	return s.x - t1
}

func (s *brentSearch[T]) update(u, fu T) {
	if fu <= s.fx {
		if u < s.x {
			s.hi = s.x
		} else {
			s.lo = s.x
		}
		s.v, s.fv, s.w, s.fw, s.x, s.fx = s.w, s.fw, s.x, s.fx, u, fu
	} else {
		if u < s.x {
			s.lo = u
		} else {
			s.hi = u
		}
		if fu <= s.fw || s.w == s.x {
			s.v, s.fv, s.w, s.fw = s.w, s.fw, u, fu
		} else if fu <= s.fv || s.v == s.x || s.v == s.w {
			s.v, s.fv = u, fu
		}
	}
}
