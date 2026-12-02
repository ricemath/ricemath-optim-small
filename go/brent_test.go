package optimsmall

import (
	"errors"
	"math"
	"testing"
)

func TestBrentMinReplay(t *testing.T) {
	a, b := replayScalar(t, "brent_min", BrentMin[float64]), replayScalar(t, "brent_min", BrentMin[float32])
	t.Logf("BrentMin f64: %+v; f32: %+v", a, b)
	if a.Rows != 49 || b.Rows != 35 || a.ErrorRows != 7 || b.ErrorRows != 7 {
		t.Fatal(a, b)
	}
}

func TestBrentMinProperties(t *testing.T) {
	f := func(x float64) float64 { return math.Exp(x) - 2*x }
	a, e := BrentMin(f, -1, 2, nil)
	b, e2 := BrentMin(f, 2, -1, nil)
	if e != nil || e2 != nil || a != b || math.Abs(a.X-math.Ln2) >= 1e-7 {
		t.Fatal(a, b, e, e2)
	}
	for _, forced := range []bool{false, true} {
		calls := uint32(0)
		s, err := BrentMin(func(x float64) float64 {
			calls++
			if (forced && calls == 2) || (!forced && x > 2.5) {
				return math.NaN()
			}
			return (x - 1) * (x - 1)
		}, 0, 3, nil)
		if err != nil || math.Abs(s.X-1) >= 1e-7 || s.Evaluations != calls || s.Evaluations != s.Iterations+1 || s.Stop != StopTolerance {
			t.Fatal(s, err)
		}
	}
	calls := 0
	_, err := BrentMin(func(x float32) float32 { calls++; return x * x }, 1, 1, nil)
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || invalid.Name != "b" || calls != 0 {
		t.Fatal(err, calls)
	}
}

func TestBrentMinFewerEvaluationsThanGolden(t *testing.T) {
	var brent, golden uint64
	r := replay(t, "brent_min", func(c replayCase) (replayOutcome[float64], error) {
		o := caseOptions[float64](c)
		f := func(x float64) float64 { return scalarProblem(c["problem"], x) }
		s, err := BrentMin(f, c.num("a"), c.num("b"), &o)
		if err == nil {
			g, e := Golden(f, c.num("a"), c.num("b"), &o)
			if e != nil {
				t.Fatal(e)
			}
			brent += uint64(s.Evaluations)
			golden += uint64(g.Evaluations)
		}
		return replayOutcome[float64]{[]float64{s.X, s.Value}, &s.Evaluations}, err
	})
	t.Logf("BrentMin comparison: %+v; counts %d < %d", r, brent, golden)
	if brent == 0 || brent >= golden {
		t.Fatal(brent, golden)
	}
}
