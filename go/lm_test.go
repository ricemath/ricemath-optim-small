package optimsmall

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-optim-small-rust/go/internal/fixture"
)

func replayLm[T Float](t *testing.T) {
	for _, mode := range []string{"levenberg_marquardt", "levenberg_marquardt_fd", "robust_linear"} {
		name := selectValue(mode == "robust_linear", "levenberg_marquardt", mode)
		report := replay(t, name, func(c replayCase) (replayOutcome[T], error) {
			x, o := caseList[T](c["x0"]), caseOptions[T](c)
			if c["variant"] == "empty_x" {
				x = x[:0]
			}
			m := matrixInt(c["extra"])
			size := LmWorkLen(m, len(x))
			if mode == "robust_linear" {
				size = LmRobustWorkLen(m, len(x))
			}
			if c["variant"] == "short_work" {
				size--
			}
			work := make([]T, size)
			r := func(x, r []T) { residualProblem(c["problem"], x, r) }
			j := func(x, j []T) { jacobianProblem(c["problem"], x, j) }
			var fit Minimum[T]
			var err error
			switch mode {
			case "levenberg_marquardt_fd":
				fit, err = LevenbergMarquardtFd(r, x, m, &o, work)
			case "robust_linear":
				fit, err = LevenbergMarquardtRobust(r, j, LossLinear, 1, x, m, &o, work)
			default:
				fit, err = LevenbergMarquardt(r, j, x, m, &o, work)
			}
			return replayOutcome[T]{append(x, fit.Value), &fit.Evaluations}, err
		})
		failIf(t, report.Rows != 20 || report.ErrorRows != 6, report)
		t.Logf("%s f32=%v: %+v", mode, is32[T](), report)
	}
}

func lmTable[T Float](t *testing.T, name string) []replayCase {
	suffix := selectValue(is32[T](), "_f32.tsv", ".tsv")
	table, err := fixture.Read("../tests/data/" + name + suffix)
	if err != nil {
		t.Fatal(err)
	}
	rows := make([]replayCase, 0, len(table.Rows))
	for _, row := range table.Rows {
		c := replayCase{}
		for i, key := range table.Columns {
			c[key] = row[i]
		}
		rows = append(rows, c)
	}
	return rows
}

func lmRobustProblem[T Float](c replayCase) ([]T, int, func([]T, []T), func([]T, []T)) {
	x := []T{1, T(-.1)}
	m := 8
	switch c["problem"] {
	case "quad_fit":
		x, m = []T{1, .5, .25}, 6
	case "circle":
		x, m = []T{0, 0, 1}, 6
	}
	r := func(x, r []T) {
		residualProblem(c["problem"], x, r)
		if c["outliers"] == "2" {
			r[1] -= 2
			r[len(r)-2] += 2
		}
	}
	j := func(x, j []T) { jacobianProblem(c["problem"], x, j) }
	return x, m, r, j
}

func robustReplay[T Float](t *testing.T) {
	fits := map[string]float64{}
	report := replayReport{}
	for _, c := range lmTable[T](t, "lm_robust") {
		report.Rows++
		loss := map[string]Loss{"linear": LossLinear, "soft_l1": LossSoftL1, "huber": LossHuber, "cauchy": LossCauchy, "arctan": LossArctan}[c["loss"]]
		x, m, r, j := lmRobustProblem[T](c)
		start := append([]T(nil), x...)
		o := defaultOptions[T]()
		o.XtolRel = T(selectValue(is32[T](), 1e-4, 1e-9))
		o.XtolAbs, o.FtolRel = o.XtolRel, o.XtolRel
		work := make([]T, LmRobustWorkLen(m, len(x)))
		fit, err := LevenbergMarquardtRobust(r, j, loss, T(c.num("f_scale")), x, m, &o, work)
		if c["error"] != "-" {
			report.ErrorRows++
			failIf(t, !errorMatches("InvalidInput:f_scale", err) || !equalLm(x, start), c, err)
			continue
		}
		if err != nil {
			t.Fatalf("%v: %v", c, err)
		}
		c["index"], c["unit"] = c["i"], "abs"
		failIf(t, len(checkOutcome(c, replayOutcome[T]{append(append([]T(nil), x...), fit.Value), &fit.Evaluations}, &report)) != 0, c, fit)
		index := matrixInt(c["i"])
		actual := fit.Value
		if index < len(x) {
			actual = x[index]
		}
		fits[c["problem"]+"/"+c["loss"]+"/"+c["f_scale"]+"/"+c["outliers"]+"/"+c["i"]] = float64(actual)
		if loss == LossLinear {
			plain, err := LevenbergMarquardt(r, j, start, m, &o, work)
			failIf(t, err != nil || fit != plain || !equalLm(x, start), c, plain, err)
		}
	}
	failIf(t, report.Rows != 184 || report.ErrorRows != 4 || len(fits) != 180, report)
	for _, name := range []string{"exp_fit", "quad_fit"} {
		distance := func(loss string) float64 {
			sum := 0.0
			for i := 0; i < selectValue(name == "exp_fit", 2, 3); i++ {
				key := name + "/" + loss + "/0.1/"
				d := fits[key+"2/"+string(rune('0'+i))] - fits[key+"0/"+string(rune('0'+i))]
				sum += d * d
			}
			return sum
		}
		for _, loss := range []string{"soft_l1", "huber", "cauchy", "arctan"} {
			failIf(t, distance(loss) >= distance("linear"), name, loss)
		}
	}
	t.Logf("robust f32=%v: %+v", is32[T](), report)
}

func equalLm[T Float](a, b []T) bool {
	if len(a) != len(b) {
		return false
	}
	for i, v := range a {
		if v != b[i] {
			return false
		}
	}
	return true
}

func weightedModel[T Float](name string, x []T, t T) T {
	switch name {
	case "line":
		return x[0] + T(x[1]*t)
	case "decay":
		return x[0] * exp(T(x[1]*t))
	default:
		d := t - x[1]
		return x[0] * exp(-T(d*d))
	}
}

func weightedCallbacks[T Float](name string) (func([]T, []T), func([]T, []T)) {
	r := func(x, r []T) {
		truth := []T{2, 1}
		switch name {
		case "line":
			truth = []T{1, 2}
		case "decay":
			truth = []T{2, -.5}
		}
		for i := range r {
			t, noise := T(i)*.5, (T(i%3)-1)/16
			r[i] = weightedModel(name, x, t) - (weightedModel(name, truth, t) + noise)
		}
	}
	j := func(x, j []T) {
		for i := 0; i < len(j)/2; i++ {
			t, a, b := T(i)*.5, T(1), T(i)*.5
			switch name {
			case "decay":
				a = exp(T(x[1] * t))
				b = T(x[0]*t) * a
			case "line":
			default:
				d := t - x[1]
				a = exp(-T(d * d))
				b = T(T(2*x[0])*d) * a
			}
			j[2*i], j[2*i+1] = a, b
		}
	}
	return r, j
}

func weightedReplay[T Float](t *testing.T) {
	report := replayReport{}
	for _, c := range lmTable[T](t, "lm_weighted") {
		report.Rows++
		x, w, o := caseList[T](c["x0"]), caseList[T](c["weights"]), defaultOptions[T]()
		o.XtolAbs, o.XtolRel = T(c.num("xtol")), T(c.num("xtol"))
		r, j := weightedCallbacks[T](c["problem"])
		work := make([]T, LmWorkLen(6, 2))
		fit, err := LevenbergMarquardtWeighted(r, j, w, x, 6, &o, work)
		if c["error"] != "-" {
			report.ErrorRows++
			failIf(t, !errorMatches("InvalidInput:weights", err), c, err)
			continue
		}
		if err != nil {
			t.Fatalf("%v: %v", c, err)
		}
		failIf(t, float64(fit.Evaluations) > math.Max(2*c.num("evals"), c.num("evals")+30), c, fit)
		if c["variant"] == "evaluations" {
			report.EvalRows++
			continue
		}
		values := append(append([]T(nil), x...), fit.Value)
		failIf(t, len(checkOutcome(c, replayOutcome[T]{values, &fit.Evaluations}, &report)) != 0, c, fit)
		a, b := caseList[T](c["x0"]), caseList[T](c["x0"])
		plain, e1 := LevenbergMarquardt(r, j, a, 6, &o, work)
		unit, e2 := LevenbergMarquardtWeighted(r, j, []T{1, 1, 1, 1, 1, 1}, b, 6, &o, work)
		failIf(t, e1 != nil || e2 != nil || plain != unit || !equalLm(a, b), c, e1, e2)
		for i := range w {
			w[i] *= 4
		}
		y := caseList[T](c["x0"])
		scaled, e := LevenbergMarquardtWeighted(r, j, w, y, 6, &o, work)
		v := append(y, scaled.Value/4)[matrixInt(c["index"])]
		failIf(t, e != nil || abs(v-values[matrixInt(c["index"])]) > T(c.num("k")*c.num("scale")), c, e)
	}
	failIf(t, report.Rows != 28 || report.ErrorRows != 4, report)
	t.Logf("weighted f32=%v: %+v", is32[T](), report)
}

func lmProperties[T Float](t *testing.T) {
	for _, fd := range []bool{false, true} {
		x := []T{T(-1.2), 1}
		r := func(x, r []T) { residualProblem("rosen_ls", x, r) }
		j := func(x, j []T) { jacobianProblem("rosen_ls", x, j) }
		work := make([]T, LmWorkLen(2, 2))
		solve := func(r, j func([]T, []T), x []T) (Minimum[T], error) {
			if fd {
				return LevenbergMarquardtFd(r, x, 2, nil, work)
			}
			return LevenbergMarquardt(r, j, x, 2, nil, work)
		}
		fit, err := solve(r, j, x)
		tol := T(selectValue(is32[T](), 1e-3, 1e-7))
		failIf(t, err != nil || abs(x[0]-1) > tol || abs(x[1]-1) > tol || fit.Value > 12.1, fit, x, err)
		failIf(t, fit.Stop != StopGradient && fit.Stop != StopSmallStep, fit)
		failIf(t, fd && fit.Evaluations <= 2*fit.Jacobians, fit)
		x = []T{0, 0}
		near := selectValue(fd, sqrt(epsilon[T]()), T(0))
		r = func(x, r []T) {
			r[0], r[1] = x[0]-5, x[1]-4
			if abs(x[0]) > near || abs(x[1]) > near {
				r[0], r[1] = T(math.NaN()), T(math.NaN())
			}
		}
		j = func(_, j []T) { copy(j, []T{1, 0, 0, 1}) }
		fit, err = solve(r, j, x)
		failIf(t, err != nil || !equalLm(x, []T{0, 0}) || fit.Stop != StopSmallStep || fit.Iterations <= 1 || fit.Jacobians != 1 || fit.Evaluations <= 3, fit, x, err)
	}
}

func TestLevenbergMarquardt(t *testing.T) {
	replayLm[float64](t)
	replayLm[float32](t)
	lmProperties[float64](t)
	lmProperties[float32](t)
}

func TestLevenbergMarquardtRobust(t *testing.T) { robustReplay[float64](t); robustReplay[float32](t) }

func TestLevenbergMarquardtWeighted(t *testing.T) {
	weightedReplay[float64](t)
	weightedReplay[float32](t)
}

func TestLmWorkLen(t *testing.T) {
	failIf(t, LmWorkLen(8, 2) != 46 || LmRobustWorkLen(8, 2) != 64, "eight blocks")
	top := int(^uint(0) >> 1)
	failIf(t, LmWorkLen(top, 2) != top || LmRobustWorkLen(top, 2) != top, "saturation")
}

func TestLoss(t *testing.T) {
	for i, name := range []string{"Linear", "SoftL1", "Huber", "Cauchy", "Arctan"} {
		failIf(t, Loss(i).String() != name, name)
	}
	failIf(t, Loss(-1).String() != "Unknown" || Loss(5).String() != "Unknown", "invalid loss")
}

func lmValidationInputs[T Float](kind, bad string) ([]T, int, Options[T], []T, []T, T, string) {
	x, m, o := []T{0}, 1, defaultOptions[T]()
	work, weights, scale := make([]T, LmRobustWorkLen(1, 1)), []T{1}, T(1)
	want := "InvalidInput:" + bad
	switch bad {
	case "x":
		x = nil
		m = 0
		o.MaxIter = 0
		work = nil
	case "finite_x":
		x[0] = T(math.NaN())
		want = "InvalidInput:x"
	case "m":
		m = 0
		o.MaxIter = 0
		work = nil
	case "xtol_abs":
		o.XtolAbs = -1
		work = nil
	case "work":
		work = nil
	case "extra":
		switch kind {
		case "weighted":
			weights = []T{-1}
			want = "InvalidInput:weights"
		case "robust":
			scale = 0
			want = "InvalidInput:f_scale"
		default:
			return nil, 0, o, nil, nil, 0, ""
		}
	case "start":
		want = "NonFiniteValue"
	case "limit":
		o.MaxEvals = 1
		want = "IterationLimit"
	case "difference":
		if kind != "fd" {
			return nil, 0, o, nil, nil, 0, ""
		}
		want = "NonFiniteValue"
	}
	return x, m, o, work, weights, scale, want
}

func lmValidation[T Float](t *testing.T) {
	for _, kind := range []string{"plain", "fd", "weighted", "robust"} {
		for _, bad := range []string{"x", "finite_x", "m", "xtol_abs", "work", "extra", "start", "limit", "difference"} {
			x, m, o, work, weights, scale, want := lmValidationInputs[T](kind, bad)
			if want == "" {
				continue
			}
			calls := 0
			r := func(v, r []T) {
				calls++
				r[0] = v[0] + 1
				if bad == "start" || (bad == "difference" && calls > 1) {
					r[0] = T(math.NaN())
				}
			}
			j := func(_, j []T) { j[0] = 1 }
			var err error
			switch kind {
			case "plain":
				_, err = LevenbergMarquardt(r, j, x, m, &o, work)
			case "fd":
				_, err = LevenbergMarquardtFd(r, x, m, &o, work)
			case "weighted":
				_, err = LevenbergMarquardtWeighted(r, j, weights, x, m, &o, work)
			case "robust":
				_, err = LevenbergMarquardtRobust(r, j, LossLinear, scale, x, m, &o, work)
			}
			failIf(t, !errorMatches(want, err), kind, bad, err)
			failIf(t, len(want) > 13 && want[:13] == "InvalidInput:" && calls != 0, kind, bad, calls)
		}
	}
}

func TestLevenbergMarquardtValidation(t *testing.T) {
	lmValidation[float64](t)
	lmValidation[float32](t)
}
