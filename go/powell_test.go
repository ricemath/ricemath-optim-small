package optimsmall

import (
	"errors"
	"math"
	"os"
	"reflect"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-optim-small-rust/go/internal/fixture"
)

func replayPowell[T Float](t *testing.T, want int, inactive bool) {
	t.Helper()
	r := replay(t, "powell", func(c replayCase) (replayOutcome[T], error) {
		x, o := caseList[T](c["x0"]), caseOptions[T](c)
		if c["variant"] == "empty_x" {
			x = nil
		}
		n := PowellWorkLen(len(x))
		if c["variant"] == "short_work" {
			n = max(0, n-1)
		}
		bounded, work := append([]T(nil), x...), make([]T, n)
		f := func(v []T) T { return vectorProblem(c["problem"], v) }
		m, err := Powell(f, x, &o, work)
		if err == nil && inactive {
			lower, upper := make([]T, len(x)), make([]T, len(x))
			for i := range lower {
				lower[i], upper[i] = -10000, 10000
			}
			bm, berr := PowellBounded(f, bounded, lower, upper, &o, work)
			if berr != nil || abs(m.Value-bm.Value) >= fromF64[T](1e-4) {
				t.Errorf("inactive box %v: %+v %+v %v", c, m, bm, berr)
			}
		}
		return replayOutcome[T]{append(x, m.Value), &m.Evaluations}, err
	})
	t.Logf("Powell inactive=%v: %+v", inactive, r)
	if r.Rows != want || r.ErrorRows != 6 {
		t.Fatalf("report %+v", r)
	}
}

func TestPowellReplay(t *testing.T) {
	t.Run("f64", func(t *testing.T) { replayPowell[float64](t, 54, false) })
	t.Run("f32", func(t *testing.T) { replayPowell[float32](t, 30, false) })
}

func TestPowellBoundedInactiveBoxMatches(t *testing.T) { replayPowell[float64](t, 54, true) }

func TestPowellWorkLen(t *testing.T) {
	for _, c := range [][2]int{{0, 0}, {1, 4}, {2, 10}, {4, 28}} {
		if got := PowellWorkLen(c[0]); got != c[1] {
			t.Errorf("n=%d: %d", c[0], got)
		}
	}
}

func TestPowellProperties(t *testing.T) {
	for _, c := range []struct {
		name, problem string
		x             []float64
		maxEvals      uint32
	}{
		{"booth_from_the_origin", "booth", []float64{0, 0}, 100000},
		{"value_not_above_start/sphere3", "sphere3", make([]float64, 3), 100000},
		{"value_not_above_start/beale", "beale", []float64{1, 1}, 100000},
		{"value_not_above_start/ellipse4", "ellipse4", make([]float64, 4), 100000},
		{"value_not_above_start/far2", "far2", []float64{1, 1}, 100000},
		{"evaluation_limit", "rosenbrock", []float64{-1.2, 1}, 12},
	} {
		t.Run(c.name, func(t *testing.T) {
			o := defaultOptions[float64]()
			o.MaxEvals = c.maxEvals
			f := func(v []float64) float64 { return vectorProblem(c.problem, v) }
			start := f(c.x)
			m, err := Powell(f, c.x, &o, make([]float64, PowellWorkLen(len(c.x))))
			if c.maxEvals == 12 {
				var limit *IterationLimitError[float64]
				if !errors.As(err, &limit) || !isNaN(limit.X) || !isFinite(c.x[0]) || !isFinite(c.x[1]) || f(c.x) != limit.Value {
					t.Fatalf("x=%v limit=%+v err=%v", c.x, limit, err)
				}
				return
			}
			if err != nil || m.Value > start || m.Stop != StopTolerance {
				t.Fatalf("x=%v m=%+v err=%v", c.x, m, err)
			}
			if c.problem == "booth" && (math.Abs(c.x[0]-1) >= 1e-6 || math.Abs(c.x[1]-3) >= 1e-6) {
				t.Fatalf("Booth minimum: %v", c.x)
			}
		})
	}
}

func replayPowellBounded[T Float](t *testing.T, file string) {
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
		m, err := PowellBounded(func(v []T) T {
			calls++
			for i, a := range v {
				if !isFinite(a) || a < lower[i] || a > upper[i] {
					t.Fatalf("outside box: %v", v)
				}
			}
			return vectorProblem(c["problem"], v)
		}, x, lower, upper, &o, make([]T, PowellWorkLen(len(x))))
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
		if c["variant"] == "f" {
			checkPowellProjected(t, c, x, lower, upper, o)
		}
		for _, failure := range checkOutcome(c, replayOutcome[T]{append(x, m.Value), &m.Evaluations}, &report) {
			t.Errorf("%s %s %s: %s", file, c["problem"], c["variant"], failure)
		}
	}
	t.Logf("PowellBounded %s: %+v", file, report)
	if report.Rows != 23 || report.ErrorRows != 6 {
		t.Fatalf("report %+v", report)
	}
}

func checkPowellProjected[T Float](t *testing.T, c replayCase, x, lower, upper []T, o Options[T]) {
	t.Helper()
	v := make([]float64, len(x))
	for i, a := range x {
		v[i] = float64(a)
	}
	for j := range v {
		plus, minus := append([]float64(nil), v...), append([]float64(nil), v...)
		plus[j] += 1e-5
		minus[j] -= 1e-5
		g := (vectorProblem(c["problem"], plus) - vectorProblem(c["problem"], minus)) / 2e-5
		projected := v[j] - math.Min(math.Max(v[j]-g, float64(lower[j])), float64(upper[j]))
		if math.Abs(projected) >= 2*math.Sqrt(float64(o.XtolAbs)) {
			t.Errorf("%v: projected gradient %g", c, projected)
		}
	}
}

func TestPowellBoundedReplayBothPrecisions(t *testing.T) {
	t.Run("f64", func(t *testing.T) { replayPowellBounded[float64](t, "powell_bounded.tsv") })
	t.Run("f32", func(t *testing.T) { replayPowellBounded[float32](t, "powell_bounded_f32.tsv") })
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"golden": Golden[float64], "bracket_min": BracketMin[float64], "brent_min": BrentMin[float64],
		"covariance": Covariance[float64], "covariance_unscaled": CovarianceUnscaled[float64], "standard_errors": StandardErrors[float64], "correlation": Correlation[float64],
		"gradient_richardson": GradientRichardson[float64], "derivative_richardson": DerivativeRichardson[float64], "gradient_fd": GradientFd[float64], "jacobian_fd": JacobianFd[float64], "hessian_fd": HessianFd[float64],
		"cholesky_factor": CholeskyFactor[float64], "cholesky_solve": CholeskySolve[float64], "cholesky_logdet": CholeskyLogdet[float64], "cholesky_inverse": CholeskyInverse[float64], "cholesky_rank1_update": CholeskyRank1Update[float64],
		"lm_work_len": LmWorkLen, "lm_robust_work_len": LmRobustWorkLen, "levenberg_marquardt": LevenbergMarquardt[float64], "levenberg_marquardt_fd": LevenbergMarquardtFd[float64], "levenberg_marquardt_weighted": LevenbergMarquardtWeighted[float64], "levenberg_marquardt_robust": LevenbergMarquardtRobust[float64],
		"nelder_mead_work_len": NelderMeadWorkLen, "nelder_mead": NelderMead[float64], "nelder_mead_bounded": NelderMeadBounded[float64],
		"powell_work_len": PowellWorkLen, "powell": Powell[float64], "powell_bounded": PowellBounded[float64],
	}
	names := make(map[string]bool)
	pattern := regexp.MustCompile(`(?m)^pub (?:const )?fn ([a-z0-9_]+)`)
	for _, module := range strings.Fields("bracket brent covariance diff golden linalg lm nelder_mead powell") {
		data, err := os.ReadFile("../src/" + module + ".rs")
		if err != nil {
			t.Fatal(err)
		}
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			names[match[1]] = true
		}
	}
	if len(ports) != 29 || len(names) != len(ports) {
		t.Fatalf("Rust=%d Go=%d", len(names), len(ports))
	}
	for name, fn := range ports {
		if !names[name] || reflect.TypeOf(fn).Kind() != reflect.Func || reflect.ValueOf(fn).IsNil() {
			t.Errorf("invalid port: %s", name)
		}
	}
}
