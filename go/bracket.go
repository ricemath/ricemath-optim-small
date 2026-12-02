package optimsmall

// BracketMin grows c = b + phi*(b-a) downhill until Fb <= Fa,Fc. Coordinates and objective values have caller units. Nil options use defaults. Errors are InvalidInputError (a, b, options), NonFiniteValueError at the first point, or IterationLimitError with the best point and evaluation count.
func BracketMin[T Float](f func(T) T, a, b T, options *Options[T]) (Bracket[T], error) {
	o, err := searchOptions(a, b, options)
	if err != nil {
		return Bracket[T]{}, err
	}
	fa, evaluations := f(a), uint32(1)
	if !isFinite(fa) {
		return Bracket[T]{}, &NonFiniteValueError{Evaluations: evaluations}
	}
	fb, evaluations := value(f(b)), evaluations+1
	if fb > fa {
		a, b, fa, fb = b, a, fb, fa
	}
	phi := fromF64[T](1.618033988749895)
	c := b + T(phi*(b-a))
	fc, evaluations := value(f(c)), evaluations+1
	for fc < fb {
		if evaluations >= o.MaxEvals {
			return Bracket[T]{}, &IterationLimitError[T]{X: c, Value: fc, Evaluations: evaluations}
		}
		a, fa, b, fb = b, fb, c, fc
		c = b + T(phi*(b-a))
		if !isFinite(c) {
			return Bracket[T]{}, &IterationLimitError[T]{X: b, Value: fb, Evaluations: evaluations}
		}
		fc, evaluations = value(f(c)), evaluations+1
	}
	return Bracket[T]{a, b, c, fa, fb, fc, evaluations}, nil
}

func searchOptions[T Float](a, b T, options *Options[T]) (Options[T], error) {
	o := defaultOptions[T]()
	if err := checkFinite("a", a); err != nil {
		return o, err
	}
	if err := checkFinite("b", b); err != nil {
		return o, err
	}
	if a == b {
		return o, &InvalidInputError{Name: "b", Reason: "must differ from a"}
	}
	if options != nil {
		o = *options
	}
	return o, o.Validate()
}
