package optimsmall

import "math"

// Abs and widening conversions are exact, and sqrt is correctly rounded. These
// agree with libm for both types. Cbrt, exp and cos use Go math algorithms rather
// than libm; float32 calls round a float64 calculation to the fixture tolerances.
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func fromU32[T Float](v uint32) T  { return T(v) }
func fromLen[T Float](n int) T     { return T(fmin(float64(n), float64(math.MaxUint32))) }
func toF64[T Float](v T) float64   { return float64(v) }
func isNaN[T Float](v T) bool      { return math.IsNaN(float64(v)) }
func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func cbrt[T Float](x T) T          { return T(math.Cbrt(float64(x))) }
func exp[T Float](x T) T           { return T(math.Exp(float64(x))) }
func cos[T Float](x T) T           { return T(math.Cos(float64(x))) }
func isFinite[T Float](x T) bool   { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}

func checkFinite[T Float](name string, x T) error {
	if !isFinite(x) {
		return &InvalidInputError{Name: name, Reason: "must be finite"}
	}
	return nil
}
