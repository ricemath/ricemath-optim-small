package optimsmall

import (
	"errors"
	"fmt"
	"math"
	"strconv"
)

// Sentinels identify error variants through errors.Is.
var (
	ErrInvalidInput        = errors.New("invalid input")
	ErrNonFiniteValue      = errors.New("non-finite function value")
	ErrIterationLimit      = errors.New("iteration limit")
	ErrNotPositiveDefinite = errors.New("matrix not positive definite")
)

// InvalidInputError describes an invalid argument.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is the corresponding sentinel.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NonFiniteValueError reports a non-finite value at the start point.
type NonFiniteValueError struct{ Evaluations uint32 }

func (e *NonFiniteValueError) Error() string {
	return fmt.Sprintf("non-finite function value at the start (%d evaluations)", e.Evaluations)
}

// Is reports whether target is the corresponding sentinel.
func (e *NonFiniteValueError) Is(target error) bool { return target == ErrNonFiniteValue }

// IterationLimitError carries the best result when an iteration or evaluation limit is reached.
type IterationLimitError[T Float] struct {
	X, Value                T
	Iterations, Evaluations uint32
}

func (e *IterationLimitError[T]) Error() string {
	return fmt.Sprintf("limit reached after %d iterations and %d evaluations, best value %s",
		e.Iterations, e.Evaluations, formatFloat(e.Value))
}

// Is reports whether target is the corresponding sentinel.
func (e *IterationLimitError[T]) Is(target error) bool { return target == ErrIterationLimit }

// NotPositiveDefiniteError identifies the first failed Cholesky pivot, counting from zero.
type NotPositiveDefiniteError struct{ Column int }

func (e *NotPositiveDefiniteError) Error() string {
	return fmt.Sprintf("matrix not positive definite at column %d", e.Column)
}

// Is reports whether target is the corresponding sentinel.
func (e *NotPositiveDefiniteError) Is(target error) bool { return target == ErrNotPositiveDefinite }

func formatFloat[T Float](value T) string {
	v := float64(value)
	if math.IsInf(v, 1) {
		return "inf"
	}
	if math.IsInf(v, -1) {
		return "-inf"
	}
	bits := 64
	if T(1)+T(0x1p-24) == T(1) {
		bits = 32
	}
	return strconv.FormatFloat(v, 'f', -1, bits)
}
