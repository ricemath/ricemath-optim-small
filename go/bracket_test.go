package optimsmall

import (
	"errors"
	"math"
	"testing"
)

func TestBracketMinReplay(t *testing.T) {
	for _, r := range []replayReport{replayBracket(t, BracketMin[float64]), replayBracket(t, BracketMin[float32])} {
		t.Logf("BracketMin: %+v", r)
		failIf(t, r.Rows != 52 || r.ErrorRows != 4, r)
	}
}

func TestBracketMinProperties(t *testing.T) {
	f := func(x float64) float64 { return (x - 2) * (x - 2) }
	down, err := BracketMin(f, 5, 4, nil)
	failIf(t, err != nil, err)
	up, err := BracketMin(f, 4, 5, nil)
	if err != nil || up != down || !(fmin(up.A, up.C) < 2 && 2 < fmax(up.A, up.C)) {
		t.Fatalf("%+v %v", up, err)
	}
	o := defaultOptions[float64]()
	o.MaxEvals = 10
	_, err = BracketMin(func(x float64) float64 { return x }, 3, 2, &o)
	var limit *IterationLimitError[float64]
	failIf(t, !errors.As(err, &limit) || limit.Evaluations != 10 || limit.Iterations != 0 || !isFinite(limit.X) || limit.X != limit.Value, err)
	_, err = BracketMin(func(float64) float64 { return math.NaN() }, 0, 1, nil)
	var nf *NonFiniteValueError
	failIf(t, !errors.As(err, &nf) || nf.Evaluations != 1, err)
}

func TestBracketMinValidationOrder(t *testing.T) {
	bad := defaultOptions[float64]()
	bad.MaxEvals = 0
	for _, c := range []struct {
		a, b float64
		name string
	}{{math.NaN(), math.Inf(1), "a"}, {0, math.Inf(1), "b"}, {1, 1, "b"}, {0, 1, "max_evals"}} {
		calls := 0
		_, err := BracketMin(func(x float64) float64 { calls++; return x }, c.a, c.b, &bad)
		var invalid *InvalidInputError
		failIf(t, !errors.As(err, &invalid) || invalid.Name != c.name || calls != 0, err, calls)
	}
}

func failIf(t *testing.T, failed bool, detail ...any) {
	t.Helper()
	if failed {
		t.Fatal(detail...)
	}
}
