package optimsmall

import (
	"errors"
	"fmt"
	"math"
	"strings"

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

// Fixture problem constants, not reference outputs, copied from common/problems.rs.
var (
	expY         = [...]float64{2.05, 1.18, .75, .43, .29, .15, .10, .06}
	quadY        = [...]float64{1.1, 1.9, 3.2, 4.8, 7.1, 9.9}
	circlePoints = [...][2]float64{{4, 2.1}, {3.1, 4.2}, {1, 5}, {-1.9, 2.9}, {-2.1, .8}, {1.2, -1}}
)

func vectorProblem[T Float](name string, x []T) T {
	c := fromF64[T]
	sq := func(v T) T { return v * v }
	switch name {
	case "sphere3":
		return T(sq(x[0]-c(1))+sq(x[1]+c(2))) + sq(x[2]-c(.5))
	case "rosenbrock":
		return T(c(100)*sq(x[1]-T(x[0]*x[0]))) + sq(c(1)-x[0])
	case "beale":
		y := x[1]
		a, b, d := c(1.5)-x[0]+T(x[0]*y), c(2.25)-x[0]+T(x[0]*T(y*y)), c(2.625)-x[0]+T(x[0]*T(T(y*y)*y))
		return T(sq(a)+sq(b)) + sq(d)
	case "booth":
		return T(sq(x[0]+T(c(2)*x[1])-c(7))) + sq(T(c(2)*x[0])+x[1]-c(5))
	case "ellipse4":
		s := T(0)
		for i, w := range [...]float64{1, 10, 100, 1000} {
			s += T(c(w) * sq(x[i]-c([...]float64{1, -1, 2, .5}[i])))
		}
		return s
	case "far2":
		return T(sq(x[0]-c(100.5))) + T(c(2)*sq(x[1]+c(50.25)))
	case "offset2":
		return c(100) + T(sq(x[0]-c(.5))+sq(x[1]-c(.25)))
	default:
		return T(math.NaN())
	}
}

func residualProblem[T Float](name string, x, r []T) {
	c := fromF64[T]
	for k := range r {
		t := fromLen[T](k)
		switch name {
		case "rosen_ls":
			if k == 0 {
				r[k] = c(10) * (x[1] - T(x[0]*x[0]))
			} else {
				r[k] = c(1) - x[0]
			}
		case "exp_fit":
			r[k] = T(x[0]*exp(T(x[1]*t))) - c(expY[k])
		case "quad_fit":
			r[k] = x[0] + T(t*(x[1]+T(t*x[2]))) - c(quadY[k])
		case "circle":
			dx, dy := c(circlePoints[k][0])-x[0], c(circlePoints[k][1])-x[1]
			r[k] = sqrt(T(dx*dx)+T(dy*dy)) - x[2]
		default:
			r[k] = T(math.NaN())
		}
	}
}

func jacobianProblem[T Float](name string, x, j []T) {
	c := fromF64[T]
	for k := 0; k < len(j)/len(x); k++ {
		row, t := j[k*len(x):(k+1)*len(x)], fromLen[T](k)
		switch name {
		case "rosen_ls":
			if k == 0 {
				copy(row, []T{-c(20) * x[0], c(10)})
			} else {
				copy(row, []T{-c(1), 0})
			}
		case "exp_fit":
			e := exp(T(x[1] * t))
			copy(row, []T{e, T(x[0]*t) * e})
		case "quad_fit":
			copy(row, []T{c(1), t, t * t})
		case "circle":
			dx, dy := c(circlePoints[k][0])-x[0], c(circlePoints[k][1])-x[1]
			d := sqrt(T(dx*dx) + T(dy*dy))
			copy(row, []T{-dx / d, -dy / d, -c(1)})
		default:
			for i := range row {
				row[i] = T(math.NaN())
			}
		}
	}
}

func caseList[T Float](text string) []T {
	fields, err := fixture.Floats(text, ",")
	if err != nil {
		panic(err)
	}
	result := make([]T, len(fields))
	for i, v := range fields {
		result[i] = fromF64[T](v)
	}
	return result
}

func replayProblems[T Float](t replayLogger) replayReport {
	return replay(t, "problem", func(c replayCase) (replayOutcome[T], error) {
		x := caseList[T](c["x0"])
		y := []T{scalarProblem(c["problem"], x[0])}
		if c["variant"] == "r" || c["variant"] == "j" {
			m := map[string]int{"rosen_ls": 2, "exp_fit": 8, "quad_fit": 6, "circle": 6}[c["problem"]]
			if c["variant"] == "j" {
				y = make([]T, m*len(x))
				jacobianProblem(c["problem"], x, y)
			} else {
				y = make([]T, m)
				residualProblem(c["problem"], x, y)
			}
		} else if math.IsNaN(float64(y[0])) {
			y[0] = vectorProblem(c["problem"], x)
		}
		return replayOutcome[T]{Values: y}, nil
	})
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

// replay uses exactly the fixture O/X bounds and P evaluation ceiling; it collects all failures in one diagnostic and rejects a function without rows.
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

func replayScalar[T Float](t replayLogger, name string, fn func(func(T) T, T, T, *Options[T]) (Scalar[T], error)) replayReport {
	return replay(t, name, func(c replayCase) (replayOutcome[T], error) {
		o := caseOptions[T](c)
		s, err := fn(func(x T) T { return scalarProblem(c["problem"], x) }, T(c.num("a")), T(c.num("b")), &o)
		if err == nil && (isNaN(s.X) || isNaN(s.Bracket[0]) || isNaN(s.Bracket[1]) || s.Bracket[0] > s.X || s.X > s.Bracket[1]) {
			return replayOutcome[T]{}, fmt.Errorf("point outside bracket")
		}
		return replayOutcome[T]{[]T{s.X, s.Value}, &s.Evaluations}, err
	})
}

func replayBracket[T Float](t replayLogger, fn func(func(T) T, T, T, *Options[T]) (Bracket[T], error)) replayReport {
	return replay(t, "bracket_min", func(c replayCase) (replayOutcome[T], error) {
		o := caseOptions[T](c)
		s, err := fn(func(x T) T { return scalarProblem(c["problem"], x) }, T(c.num("a")), T(c.num("b")), &o)
		valid := s.Fb <= s.Fa && s.Fb <= s.Fc && fmin(s.A, s.C) <= s.B && s.B <= fmax(s.A, s.C)
		if err == nil && !valid {
			return replayOutcome[T]{}, fmt.Errorf("invalid bracket")
		}
		return replayOutcome[T]{[]T{s.A, s.B, s.C, s.Fa, s.Fb, s.Fc}, &s.Evaluations}, err
	})
}

// replayMinimum adapts slice minimizers; each solver supplies its workspace length.
func replayMinimum[T Float](t replayLogger, name string, workLen func(int) int, fn func(func([]T) T, []T, []T, *Options[T]) (Minimum[T], error)) replayReport {
	return replay(t, name, func(c replayCase) (replayOutcome[T], error) {
		x, o := caseList[T](c["x0"]), caseOptions[T](c)
		s, err := fn(func(x []T) T { return vectorProblem(c["problem"], x) }, x, make([]T, workLen(len(x))), &o)
		return replayOutcome[T]{append(x, s.Value), &s.Evaluations}, err
	})
}

// replaySlice adapts derivative, matrix and least-squares argument shapes through
// a typed argument builder; the function value itself remains independent of replay.
func replaySlice[T Float, A any](t replayLogger, name string, args func(replayCase) A, fn func(A) ([]T, error)) replayReport {
	return replay(t, name, func(c replayCase) (replayOutcome[T], error) {
		y, err := fn(args(c))
		return replayOutcome[T]{Values: y}, err
	})
}

func checkOutcome[T Float](c replayCase, out replayOutcome[T], r *replayReport) []string {
	failures := make([]string, 0)
	index := int(c.num("index"))
	if index < 0 || index >= len(out.Values) {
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
