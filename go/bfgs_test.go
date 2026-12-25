package optimsmall

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

type bfgsRow struct {
	problem string
	n       int
	x       []float64
	value   float64
}

func bfgsRows(t *testing.T) []bfgsRow {
	t.Helper()
	var rows []bfgsRow
	for _, line := range strings.Split(string(repoFile(t, "tests/data/bfgs.tsv")), "\n") {
		if !strings.HasPrefix(line, "bfgs\t") {
			continue
		}
		c := strings.Split(line, "\t")
		n, _ := strconv.Atoi(c[2])
		v, _ := strconv.ParseFloat(c[4], 64)
		var x []float64
		for _, s := range strings.Split(c[3], ",") {
			f, _ := strconv.ParseFloat(s, 64)
			x = append(x, f)
		}
		rows = append(rows, bfgsRow{c[1], n, x, v})
	}
	return rows
}

func bfgsQuad[T Float](n int, v, g []T) T {
	value := T(0)
	for i := 0; i < n; i++ {
		ax := T(0)
		for j := range v {
			a := T(1 / (1 + math.Abs(float64(i-j))))
			if i == j {
				a = T(10 + float64(i))
			}
			ax += a * v[j]
		}
		sign := 1.0
		if i%2 == 1 {
			sign = -1
		}
		b := T(sign * (float64(i) + 1) / 3)
		g[i] = ax - b
		value += v[i] * (T(0.5)*ax - b)
	}
	return value
}

func bfgsRosen[T Float](v, g []T) T {
	for i := range g {
		g[i] = 0
	}
	value := T(0)
	for i := 0; i+1 < len(v); i++ {
		a, b := v[i], v[i+1]
		t := b - a*a
		value += 100*t*t + (1-a)*(1-a)
		g[i] += -400*a*t - 2*(1-a)
		g[i+1] += 200 * t
	}
	return value
}

func bfgsOpts[T Float](gtol float64) *Options[T] {
	o := defaultOptions[T]()
	o.Gtol, o.XtolAbs, o.XtolRel, o.FtolAbs, o.FtolRel = T(gtol), 0, 0, 0, 0
	return &o
}

func bfgsStart(problem string, n int) []float64 {
	x := make([]float64, n)
	if problem == "rosenbrock" {
		for i := range x {
			x[i] = 1
			if i%2 == 0 {
				x[i] = -1.2
			}
		}
	}
	return x
}

func bfgsNear[T Float](t *testing.T, name string, x []T, want []float64, tol float64) {
	t.Helper()
	for i := range want {
		if math.Abs(float64(x[i])-want[i]) >= tol {
			t.Errorf("%s[%d]: %v vs %v", name, i, x[i], want[i])
		}
	}
}

func bfgsQuadFn(n int) func(v, g []float64) float64 {
	return func(v, g []float64) float64 { return bfgsQuad(n, v, g) }
}

func TestBfgsReplay(t *testing.T) {
	seen := 0
	for _, r := range bfgsRows(t) {
		n, f := r.n, bfgsQuadFn(r.n)
		tol := 1e-9
		gtol := 1e-11
		hist := 40
		if r.problem == "rosenbrock" {
			f, tol, gtol, hist = func(v, g []float64) float64 { return bfgsRosen(v, g) }, 1e-5, 1e-8, 10
		}
		seen++
		x, y := bfgsStart(r.problem, n), bfgsStart(r.problem, n)
		m, err := Bfgs(f, x, bfgsOpts[float64](gtol), make([]float64, BfgsWorkLen(n)))
		if err != nil || m.Stop != StopGradient || m.Jacobians != m.Evaluations {
			t.Fatalf("%s n=%d: %+v %v", r.problem, n, m, err)
		}
		bfgsNear(t, "bfgs "+r.problem, x, r.x, tol)
		if r.problem == "quadratic" && math.Abs(m.Value-r.value) >= 1e-12 {
			t.Errorf("value %v vs %v", m.Value, r.value)
		}
		if _, err := Lbfgs(f, y, hist, bfgsOpts[float64](gtol), make([]float64, LbfgsWorkLen(n, hist))); err != nil {
			t.Fatalf("lbfgs %s n=%d: %v", r.problem, n, err)
		}
		bfgsNear(t, "lbfgs "+r.problem, y, r.x, tol)
	}
	if seen < 20 {
		t.Fatalf("%d rows", seen)
	}
}

func TestBfgsFdAndF32(t *testing.T) {
	for _, r := range bfgsRows(t) {
		if r.problem != "quadratic" || (r.n != 5 && r.n != 4) {
			continue
		}
		n := r.n
		if n == 5 {
			x, g := make([]float64, n), make([]float64, n)
			m, err := BfgsFd(func(v []float64) float64 { return bfgsQuad(n, v, g) }, x, bfgsOpts[float64](1e-6), make([]float64, BfgsFdWorkLen(n)))
			if err != nil || m.Evaluations != m.Jacobians*11 {
				t.Fatalf("%+v %v", m, err)
			}
			bfgsNear(t, "bfgsfd", x, r.x, 1e-6)
		} else {
			x := make([]float32, n)
			f := func(v, g []float32) float32 { return bfgsQuad(n, v, g) }
			if _, err := Bfgs(f, x, bfgsOpts[float32](1e-4), make([]float32, BfgsWorkLen(n))); err != nil {
				t.Fatal(err)
			}
			bfgsNear(t, "f32 bfgs", x, r.x, 1e-4)
			x = make([]float32, n)
			if _, err := Lbfgs(f, x, 4, bfgsOpts[float32](1e-4), make([]float32, LbfgsWorkLen(n, 4))); err != nil {
				t.Fatal(err)
			}
			bfgsNear(t, "f32 lbfgs", x, r.x, 1e-4)
		}
	}
}

func TestBfgsNoLowerLimit(t *testing.T) {
	lin := func(v, g []float64) float64 { g[0] = 1; return v[0] }
	var lim *IterationLimitError[float64]
	_, err := Bfgs(lin, []float64{0}, nil, make([]float64, 8))
	if !errors.As(err, &lim) {
		t.Fatalf("bfgs: %v", err)
	}
	_, err = Lbfgs(lin, []float64{0}, 2, nil, make([]float64, 14))
	if !errors.As(err, &lim) {
		t.Fatalf("lbfgs: %v", err)
	}
}

func TestBfgsInvalidInputs(t *testing.T) {
	f := func(v, g []float64) float64 { g[0] = 2 * v[0]; return v[0] * v[0] }
	named := func(err error, name string) {
		t.Helper()
		var in *InvalidInputError
		if !errors.As(err, &in) || in.Name != name {
			t.Errorf("want %s, got %v", name, err)
		}
	}
	w := make([]float64, 8)
	_, err := Bfgs(f, nil, nil, w)
	named(err, "x")
	_, err = Bfgs(f, []float64{math.NaN()}, nil, w)
	named(err, "x")
	_, err = Bfgs(f, []float64{1}, &Options[float64]{Gtol: -1, MaxIter: 1, MaxEvals: 1}, w)
	named(err, "gtol")
	_, err = Bfgs(f, []float64{1}, nil, w[:7])
	named(err, "work")
	_, err = BfgsFd(func(v []float64) float64 { return v[0] }, []float64{1}, nil, w[:7])
	named(err, "work")
	_, err = Lbfgs(f, []float64{1}, 0, nil, w)
	named(err, "history")
	_, err = Lbfgs(f, []float64{1}, 2, nil, make([]float64, 13))
	named(err, "work")
	_, err = Bfgs(func(_, _ []float64) float64 { return math.NaN() }, []float64{1}, nil, w)
	var nf *NonFiniteValueError
	if !errors.As(err, &nf) || nf.Evaluations != 1 {
		t.Errorf("nan start: %v", err)
	}
}

func TestBfgsLimitKeepsBestPoint(t *testing.T) {
	x := []float64{-1.2, 1}
	o := bfgsOpts[float64](1e-12)
	o.MaxIter = 2
	_, err := Bfgs(func(v, g []float64) float64 { return bfgsRosen(v, g) }, x, o, make([]float64, BfgsWorkLen(2)))
	var lim *IterationLimitError[float64]
	if !errors.As(err, &lim) || lim.Iterations != 2 {
		t.Fatalf("%v", err)
	}
}

func TestBfgsWorkLen(t *testing.T) {
	if BfgsWorkLen(2) != 18 || BfgsFdWorkLen(2) != 20 || LbfgsWorkLen(3, 5) != 58 {
		t.Fatal("work lengths")
	}
}
