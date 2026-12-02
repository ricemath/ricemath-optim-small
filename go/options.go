package optimsmall

// Options holds coordinate and objective absolute tolerances, dimensionless
// relative tolerances, gradient tolerance and iteration/evaluation count limits.
// Validate reports invalid fields. Nil solver options select the Rust defaults.
type Options[T Float] struct {
	XtolAbs, XtolRel, FtolAbs, FtolRel, Gtol T
	MaxIter, MaxEvals                        uint32
}

func defaultOptions[T Float]() Options[T] {
	e := epsilon[T]()
	return Options[T]{sqrt(e), sqrt(e), e, e, 0, 10000, 100000}
}

// XTolerance returns XtolAbs + XtolRel*abs(scale), in coordinate units, without validation or errors.
func (o Options[T]) XTolerance(scale T) T { return o.XtolAbs + T(o.XtolRel*abs(scale)) }

// FTolerance returns FtolAbs + FtolRel*abs(f), in objective units, without validation or errors.
func (o Options[T]) FTolerance(f T) T { return o.FtolAbs + T(o.FtolRel*abs(f)) }

// Validate checks finite nonnegative tolerances then positive count limits, in
// field order; it returns InvalidInputError naming the first invalid field.
func (o Options[T]) Validate() error {
	for i, v := range []T{o.XtolAbs, o.XtolRel, o.FtolAbs, o.FtolRel, o.Gtol} {
		if !isFinite(v) || v < 0 {
			return &InvalidInputError{Name: []string{"xtol_abs", "xtol_rel", "ftol_abs", "ftol_rel", "gtol"}[i], Reason: "must be finite and at least 0"}
		}
	}
	for i, v := range []uint32{o.MaxIter, o.MaxEvals} {
		if v == 0 {
			return &InvalidInputError{Name: []string{"max_iter", "max_evals"}[i], Reason: "must be at least 1"}
		}
	}
	return nil
}
