package optimsmall

import (
	"errors"
	"math"
	"reflect"
	"testing"

	"github.com/ricemath/ricemath-optim-small-rust/go/internal/fixture"
)

func replayNelderMead[T Float](t *testing.T, want int) {
	t.Helper()
	r := replay(t, "nelder_mead", func(c replayCase) (replayOutcome[T], error) {
		x, o := caseList[T](c["x0"]), caseOptions[T](c)
		if c["variant"] == "empty_x" {
			x = nil
		}
		n := NelderMeadWorkLen(len(x))
		if c["variant"] == "short_work" {
			n--
		}
		m, err := NelderMead(func(v []T) T { return vectorProblem(c["problem"], v) }, x, &o, make([]T, n))
		return replayOutcome[T]{append(x, m.Value), &m.Evaluations}, err
	})
	t.Logf("NelderMead replay: %+v", r)
	if r.Rows != want || r.ErrorRows != 6 {
		t.Fatalf("report %+v", r)
	}
}

func TestNelderMeadReplay(t *testing.T) {
	t.Run("f64", func(t *testing.T) { replayNelderMead[float64](t, 54) })
	t.Run("f32", func(t *testing.T) { replayNelderMead[float32](t, 30) })
}

func TestNelderMeadWorkLen(t *testing.T) {
	for _, c := range [][2]int{{0, 1}, {1, 7}, {2, 15}, {4, 37}} {
		if got := NelderMeadWorkLen(c[0]); got != c[1] {
			t.Errorf("n=%d: %d", c[0], got)
		}
	}
}

func TestNelderMeadRosenbrockFromTheStandardStart(t *testing.T) {
	x := []float64{-1.2, 1}
	f := func(v []float64) float64 { return vectorProblem("rosenbrock", v) }
	start := f(x)
	m, err := NelderMead(f, x, nil, make([]float64, NelderMeadWorkLen(len(x))))
	if err != nil || m.Value > start || m.Stop != StopTolerance || math.Abs(x[0]-1) >= 1e-6 || math.Abs(x[1]-1) >= 1e-6 {
		t.Fatalf("x=%v m=%+v err=%v", x, m, err)
	}
}

func TestNelderMeadNaNPastThreeCountsAsInfinity(t *testing.T) {
	x := []float64{2.9, .5}
	m, err := NelderMead(func(v []float64) float64 {
		if v[0] > 3 {
			return math.NaN()
		}
		return v[0]*v[0] + v[1]*v[1]
	}, x, nil, make([]float64, NelderMeadWorkLen(len(x))))
	if err != nil || m.Stop != StopTolerance || math.Abs(x[0]) >= 1e-5 || math.Abs(x[1]) >= 1e-5 || m.Value >= 1e-8 {
		t.Fatalf("x=%v m=%+v err=%v", x, m, err)
	}
}

func TestNelderMeadEvaluationLimitKeepsTheBestVertex(t *testing.T) {
	x, o := []float64{-1.2, 1}, defaultOptions[float64]()
	o.MaxEvals = 12
	f := func(v []float64) float64 { return vectorProblem("rosenbrock", v) }
	_, err := NelderMead(f, x, &o, make([]float64, NelderMeadWorkLen(len(x))))
	var limit *IterationLimitError[float64]
	if !errors.As(err, &limit) {
		t.Fatalf("expected limit: %v", err)
	}
	if !isNaN(limit.X) || !isFinite(x[0]) || !isFinite(x[1]) || math.Float64bits(f(x)) != math.Float64bits(limit.Value) {
		t.Fatalf("x=%v limit=%+v", x, limit)
	}
}

func replayNMBounded[T Float](t *testing.T, file string) {
	t.Helper()
	table, err := fixture.Read("../tests/data/" + file)
	if err != nil {
		t.Fatal(err)
	}
	report := replayReport{}
	for _, row := range table.Rows {
		c := make(replayCase, len(row))
		for i, key := range table.Columns {
			c[key] = row[i]
		}
		x, lower, upper := nmBoundList[T](c["x0"]), nmBoundList[T](c["lower"]), nmBoundList[T](c["upper"])
		o, calls := caseOptions[T](c), uint32(0)
		m, err := NelderMeadBounded(func(v []T) T {
			calls++
			for i, a := range v {
				if lower[i] > a || a > upper[i] || !isFinite(a) {
					t.Fatalf("outside box: %v", v)
				}
			}
			return vectorProblem(c["problem"], v)
		}, x, lower, upper, &o, make([]T, NelderMeadWorkLen(len(x))))
		report.Rows++
		if c["error"] != "-" {
			report.ErrorRows++
			if !errorMatches(c["error"], err) || calls != 0 {
				t.Fatalf("%v: %v calls=%d", c, err, calls)
			}
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		if m.Evaluations != calls || calls != uint32(c.num("evals")) {
			t.Errorf("%s: evaluations %d != %s", file, calls, c["evals"])
		}
		out := replayOutcome[T]{append(append(x, m.Value), T(m.Evaluations)), &m.Evaluations}
		for _, failure := range checkOutcome(c, out, &report) {
			t.Errorf("%s %s %s: %s", file, c["problem"], c["variant"], failure)
		}
	}
	t.Logf("NelderMeadBounded %s: %+v", file, report)
	if report.Rows != 31 || report.ErrorRows != 8 {
		t.Fatalf("report %+v", report)
	}
}

func TestNelderMeadBoundedReplayBothPrecisions(t *testing.T) {
	t.Run("f64", func(t *testing.T) { replayNMBounded[float64](t, "nm_bounded.tsv") })
	t.Run("f32", func(t *testing.T) { replayNMBounded[float32](t, "nm_bounded_f32.tsv") })
}

func nmTrace[T Float](t *testing.T, bounded bool) ([]uint64, Minimum[T]) {
	t.Helper()
	x, trace := make([]T, 3), []uint64{}
	f := func(v []T) T {
		for _, a := range v {
			trace = append(trace, math.Float64bits(float64(a)))
		}
		return vectorProblem("sphere3", v)
	}
	w := make([]T, NelderMeadWorkLen(len(x)))
	var m Minimum[T]
	var err error
	if bounded {
		largest := fromF64[T](math.MaxFloat32)
		if !is32[T]() {
			largest = fromF64[T](math.MaxFloat64)
		}
		m, err = NelderMeadBounded(f, x, []T{-largest, -largest, -largest}, []T{largest, largest, largest}, nil, w)
	} else {
		m, err = NelderMead(f, x, nil, w)
	}
	if err != nil {
		t.Fatal(err)
	}
	for _, a := range x {
		trace = append(trace, math.Float64bits(float64(a)))
	}
	trace = append(trace, math.Float64bits(float64(m.Value)))
	return trace, m
}

func checkNMInactiveBox[T Float](t *testing.T) {
	t.Helper()
	a, m := nmTrace[T](t, false)
	b, n := nmTrace[T](t, true)
	if !reflect.DeepEqual(a, b) || m != n {
		t.Fatal("inactive bounds changed trace or result")
	}
}

func TestNelderMeadBoundedInactiveBoxMatches(t *testing.T) {
	t.Run("f64", checkNMInactiveBox[float64])
	t.Run("f32", checkNMInactiveBox[float32])
}

// nmBoundList accepts the empty bounds used by invalid-input fixture rows.
func nmBoundList[T Float](text string) []T {
	if text == "" {
		return nil
	}
	return caseList[T](text)
}

func checkNMValidationOrder[T Float](t *testing.T) {
	t.Helper()
	bad := defaultOptions[T]()
	bad.FtolAbs = -1
	nan, inf := T(math.NaN()), T(math.Inf(1))
	cases := []struct {
		name            string
		x, lower, upper []T
		bounded         bool
		options         *Options[T]
		work            int
		field           string
	}{
		{"empty", nil, nil, nil, false, &bad, 0, "x"},
		{"nan", []T{nan}, nil, nil, false, &bad, 0, "x"},
		{"infinity", []T{inf}, nil, nil, false, nil, 7, "x"},
		{"options_before_work", []T{0}, nil, nil, false, &bad, 0, "ftol_abs"},
		{"work", []T{0}, nil, nil, false, nil, 6, "work"},
		{"lower_length", []T{nan}, nil, []T{inf}, true, &bad, 0, "lower"},
		{"lower_finite", []T{0}, []T{inf}, nil, true, &bad, 0, "lower"},
		{"upper_length", []T{nan}, []T{0}, nil, true, &bad, 0, "upper"},
		{"upper_finite", []T{0}, []T{0}, []T{nan}, true, &bad, 0, "upper"},
		{"reversed", []T{nan}, []T{1}, []T{0}, true, &bad, 0, "lower"},
		{"outside", []T{2}, []T{0}, []T{1}, true, &bad, 0, "x"},
		{"bounded_nan", []T{nan}, []T{0}, []T{1}, true, &bad, 0, "x"},
		{"bounded_empty", nil, nil, nil, true, &bad, 0, "x"},
	}
	for i := range cases {
		c := &cases[i]
		t.Run(c.name, func(t *testing.T) {
			before := make([]uint64, len(c.x))
			for i, v := range c.x {
				before[i] = math.Float64bits(float64(v))
			}
			calls := 0
			f := func([]T) T { calls++; return 0 }
			var err error
			work := make([]T, c.work)
			if c.bounded {
				_, err = NelderMeadBounded(f, c.x, c.lower, c.upper, c.options, work)
			} else {
				_, err = NelderMead(f, c.x, c.options, work)
			}
			var invalid *InvalidInputError
			if !errors.As(err, &invalid) || invalid.Name != c.field || calls != 0 {
				t.Fatalf("got %v calls=%d; want %s", err, calls, c.field)
			}
			for i, v := range c.x {
				if math.Float64bits(float64(v)) != before[i] {
					t.Fatal("invalid input changed x")
				}
			}
		})
	}
}

func TestNelderMeadValidationOrder(t *testing.T) {
	t.Run("f64", checkNMValidationOrder[float64])
	t.Run("f32", checkNMValidationOrder[float32])
}

func checkNMStartAndFixedBox[T Float](t *testing.T) {
	t.Helper()
	for _, raw := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
		x, calls := []T{1}, 0
		_, err := NelderMead(func([]T) T { calls++; return raw }, x, nil, make([]T, 7))
		var nonfinite *NonFiniteValueError
		if !errors.As(err, &nonfinite) || nonfinite.Evaluations != 1 || calls != 1 || x[0] != 1 {
			t.Fatalf("start: %v, calls=%d x=%v", err, calls, x)
		}
	}
	x, o := []T{1}, defaultOptions[T]()
	o.MaxEvals = 1
	calls := uint32(0)
	m, err := NelderMeadBounded(func(v []T) T {
		calls++
		if v[0] != 1 {
			t.Fatal("fixed bound escaped")
		}
		return v[0] * v[0]
	}, x, []T{1}, []T{1}, &o, make([]T, 7))
	if err != nil || m.Stop != StopTolerance || m.Iterations != 0 || m.Evaluations != calls || calls != 2 || m.Value != 1 {
		t.Fatalf("fixed box: %+v %v calls=%d", m, err, calls)
	}
}

func TestNelderMeadStartAndFixedBox(t *testing.T) {
	t.Run("f64", checkNMStartAndFixedBox[float64])
	t.Run("f32", checkNMStartAndFixedBox[float32])
}
