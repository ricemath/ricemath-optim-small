package optimsmall

import (
	"errors"
	"math"
	"testing"
)

func TestBracketMinReplay(t *testing.T) {
	for _, r := range []replayReport{replayBracket(t, BracketMin[float64]), replayBracket(t, BracketMin[float32])} {
		t.Logf("BracketMin: %+v", r)
		if r.Rows != 52 || r.ErrorRows != 4 {
			t.Fatal(r)
		}
	}
}

func TestBracketMinProperties(t *testing.T) {
	f := func(x float64) float64 { return (x - 2) * (x - 2) }
	down, err := BracketMin(f, 5, 4, nil)
	if err != nil {
		t.Fatal(err)
	}
	up, err := BracketMin(f, 4, 5, nil)
	if err != nil || up != down || !(fmin(up.A, up.C) < 2 && 2 < fmax(up.A, up.C)) {
		t.Fatalf("%+v %v", up, err)
	}
	o := defaultOptions[float64]()
	o.MaxEvals = 10
	_, err = BracketMin(func(x float64) float64 { return x }, 3, 2, &o)
	var limit *IterationLimitError[float64]
	if !errors.As(err, &limit) || limit.Evaluations != 10 || limit.Iterations != 0 || !isFinite(limit.X) || limit.X != limit.Value {
		t.Fatal(err)
	}
	_, err = BracketMin(func(float64) float64 { return math.NaN() }, 0, 1, nil)
	var nf *NonFiniteValueError
	if !errors.As(err, &nf) || nf.Evaluations != 1 {
		t.Fatal(err)
	}
}
