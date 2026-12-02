package optimsmall

// Golden minimizes unimodal f between a and b, in either order. Coordinates and
// XtolAbs share units; Value has f's units. Nil options select defaults. It stops
// when hi-lo <= 2*XTolerance(best), or no new inner point exists. Each iteration
// costs one evaluation. Trial non-finite values count as positive infinity.
// Errors are InvalidInputError (a,b, then options), NonFiniteValueError when both
// initial trials are non-finite, or IterationLimitError carrying the best point.
func Golden[T Float](f func(T) T, a, b T, options *Options[T]) (Scalar[T], error) {
	var zero Scalar[T]
	if err := checkFinite("a", a); err != nil {
		return zero, err
	}
	if err := checkFinite("b", b); err != nil {
		return zero, err
	}
	if a == b {
		return zero, &InvalidInputError{Name: "b", Reason: "must differ from a"}
	}
	o := defaultOptions[T]()
	if options != nil {
		o = *options
	}
	if err := o.Validate(); err != nil {
		return zero, err
	}
	g := fromF64[T](0.3819660112501051)
	lo, hi := fmin(a, b), fmax(a, b)
	x1, x2 := lo+T(g*(hi-lo)), hi-T(g*(hi-lo))
	v1, v2 := f(x1), f(x2)
	if !isFinite(v1) && !isFinite(v2) {
		return zero, &NonFiniteValueError{Evaluations: 2}
	}
	f1, f2 := value(v1), value(v2)
	s := Scalar[T]{Evaluations: 2}
	for {
		s.X, s.Value = x2, f2
		if f1 <= f2 {
			s.X, s.Value = x1, f1
		}
		s.Bracket = [2]T{lo, hi}
		if hi-lo <= 2*o.XTolerance(s.X) {
			s.Stop = StopTolerance
			return s, nil
		}
		if s.Iterations >= o.MaxIter || s.Evaluations >= o.MaxEvals {
			return zero, &IterationLimitError[T]{X: s.X, Value: s.Value, Iterations: s.Iterations, Evaluations: s.Evaluations}
		}
		s.Iterations++
		if f1 <= f2 {
			hi, x2, f2 = x2, x1, f1
			x1 = lo + T(g*(hi-lo))
			if x1 >= x2 {
				s.X, s.Value = x2, f2
				break
			}
			f1 = value(f(x1))
		} else {
			lo, x1, f1 = x1, x2, f2
			x2 = hi - T(g*(hi-lo))
			if x2 <= x1 {
				s.X, s.Value = x1, f1
				break
			}
			f2 = value(f(x2))
		}
		s.Evaluations++
	}
	s.Bracket, s.Stop = [2]T{lo, hi}, StopNoProgress
	return s, nil
}
