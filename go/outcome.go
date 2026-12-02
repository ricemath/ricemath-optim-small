package optimsmall

import "math"

// Stop identifies a successful stop rule; it has no units and carries no error.
type Stop int

// Successful stop reasons.
const (
	StopTolerance  Stop = iota // StopTolerance means the method's tolerance rule holds.
	StopGradient               // StopGradient means max(abs(J^T r)) <= Gtol.
	StopSmallStep              // StopSmallStep means the step meets the coordinate tolerance.
	StopNoProgress             // StopNoProgress means no new inner floating-point point exists.
)

// String returns the stop name, or "Unknown" for an invalid value; it returns no error.
func (s Stop) String() string {
	if s < StopTolerance || s > StopNoProgress {
		return "Unknown"
	}
	return [...]string{"Tolerance", "Gradient", "SmallStep", "NoProgress"}[s]
}

// Scalar holds a minimizer X in Bracket and its objective Value, dimensionless
// iteration/evaluation counts and Stop. Solver errors are returned separately.
type Scalar[T Float] struct {
	X, Value                T
	Bracket                 [2]T
	Iterations, Evaluations uint32
	Stop                    Stop
}

// Bracket holds coordinates A,B,C and objective values Fa,Fb,Fc with Fb <= Fa,Fc;
// B lies between A and C. Evaluations counts calls; errors are returned separately.
type Bracket[T Float] struct {
	A, B, C, Fa, Fb, Fc T
	Evaluations         uint32
}

// Minimum holds the best objective Value (least squares: sum(r*r)/2), counts and
// Stop. Coordinates remain in the caller's slice; errors are returned separately.
type Minimum[T Float] struct {
	Value                              T
	Iterations, Evaluations, Jacobians uint32
	Stop                               Stop
}

func value[T Float](v T) T {
	if isFinite(v) {
		return v
	}
	return T(math.Inf(1))
}
