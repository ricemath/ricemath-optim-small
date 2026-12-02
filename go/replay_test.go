package optimsmall

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-optim-small-rust/go/internal/fixture"
)

type (
	replayReport struct {
		Rows, ErrorRows, XRows, EvalRows int
		Worst                            float64
	}
	replayCase map[string]string
)

func (c replayCase) num(key string) float64 {
	v, ok, err := fixture.Float(c[key])
	if err != nil {
		panic(err)
	}
	if !ok {
		return math.NaN()
	}
	return v
}

func caseOptions[T Float](c replayCase) Options[T] {
	o := defaultOptions[T]()
	if c["xtol"] != "-" {
		o.XtolAbs, o.XtolRel = T(c.num("xtol")), T(c.num("xtol"))
	}
	if c["ftol"] != "-" {
		o.FtolAbs, o.FtolRel = T(c.num("ftol")), T(c.num("ftol"))
	}
	if c["max_evals"] != "-" {
		o.MaxEvals = uint32(c.num("max_evals"))
	}
	return o
}

func scalarProblem[T Float](name string, x T) T {
	switch name {
	case "parabola":
		d := x - fromF64[T](2)
		return d * d
	case "cosine":
		return cos(x)
	case "exp_lin":
		return exp(x) - T(fromF64[T](2)*x)
	case "recip":
		return x + fromF64[T](1)/x
	case "offset":
		d := x - fromF64[T](0.3)
		return fromF64[T](1000) + T(d*d)
	case "far":
		d := x - fromF64[T](1000.25)
		return d * d
	case "edge":
		return x
	default:
		return T(math.NaN())
	}
}

func errorMatches(want string, err error) bool {
	var invalid *InvalidInputError
	if strings.HasPrefix(want, "InvalidInput:") {
		return errors.As(err, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:")
	}
	return errors.Is(err, map[string]error{"NonFiniteValue": ErrNonFiniteValue, "IterationLimit": ErrIterationLimit, "NotPositiveDefinite": ErrNotPositiveDefinite}[want]) && err != nil
}

type (
	replayOutcome[T Float] struct {
		Values []T
		Evals  *uint32
	}
	replayLogger interface{ Errorf(string, ...any) }
)

// replay uses exactly the fixture O/X bounds and P evaluation ceiling; it collects
// all failures in one diagnostic and rejects a function without rows.
func replay[T Float](t replayLogger, name string, fn func(replayCase) (replayOutcome[T], error)) replayReport {
	file := "cases.tsv"
	if is32[T]() {
		file = "cases_f32.tsv"
	}
	table, err := fixture.Read("../tests/fixtures/" + file)
	if err != nil {
		t.Errorf("failed rows: %v", err)
		return replayReport{}
	}
	r := replayReport{}
	failures := make([]string, 0)
	for _, row := range table.Rows {
		if row[0] != name {
			continue
		}
		r.Rows++
		c := make(replayCase, len(row))
		for i, key := range table.Columns {
			c[key] = row[i]
		}
		out, err := fn(c)
		at := fmt.Sprintf("%s %s %s %s index=%s", file, name, c["problem"], c["variant"], c["index"])
		if c["error"] != "-" {
			r.ErrorRows++
			if !errorMatches(c["error"], err) {
				failures = append(failures, fmt.Sprintf("%s: want %s, got %v", at, c["error"], err))
			}
			continue
		}
		if err != nil {
			failures = append(failures, fmt.Sprintf("%s: %v", at, err))
			continue
		}
		for _, failure := range checkOutcome(c, out, &r) {
			failures = append(failures, at+": "+failure)
		}
	}
	if r.Rows == 0 {
		failures = append(failures, "no rows of "+name)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %s", strings.Join(failures, "\n"))
	}
	return r
}

func replayScalar[T Float](t *testing.T, name string, fn func(func(T) T, T, T, *Options[T]) (Scalar[T], error)) replayReport {
	t.Helper()
	return replay(t, name, func(c replayCase) (replayOutcome[T], error) {
		o := caseOptions[T](c)
		s, err := fn(func(x T) T { return scalarProblem(c["problem"], x) }, T(c.num("a")), T(c.num("b")), &o)
		if err == nil && (s.Bracket[0] > s.X || s.X > s.Bracket[1]) {
			return replayOutcome[T]{}, fmt.Errorf("point outside bracket")
		}
		return replayOutcome[T]{[]T{s.X, s.Value}, &s.Evaluations}, err
	})
}

func checkOutcome[T Float](c replayCase, out replayOutcome[T], r *replayReport) []string {
	failures := make([]string, 0)
	index := int(c.num("index"))
	if index >= len(out.Values) {
		failures = append(failures, "missing value")
		return failures
	}
	y, oracle, u := float64(out.Values[index]), c.num("o"), 1.0
	if c["unit"] == "eps" {
		u = float64(epsilon[T]())
	}
	scale, k := c.num("scale"), c.num("k")
	bound := k * u * scale
	r.Worst = math.Max(r.Worst, math.Abs(y-oracle)/(u*scale))
	if math.IsNaN(y) || math.Abs(y-oracle) > bound {
		failures = append(failures, fmt.Sprintf("route O got %g oracle %g bound %g", y, oracle, bound))
	}
	if c["x"] != "-" {
		r.XRows++
		x := c.num("x")
		if math.Abs(y-x) > bound+math.Abs(x-oracle) {
			failures = append(failures, "route X")
		}
	}
	if c["evals"] != "-" && out.Evals != nil {
		r.EvalRows++
		e := c.num("evals")
		if float64(*out.Evals) > math.Max(2*e, e+30) {
			failures = append(failures, "route P")
		}
	}
	return failures
}
