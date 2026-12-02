package optimsmall

import (
	"math"
	"slices"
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

func replayLmData[T Float](t *testing.T, robust bool) {
	name := selectValue(robust, "lm_robust", "lm_weighted")
	table, err := fixture.Read("../tests/data/" + name + selectValue(is32[T](), "_f32", "") + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	report := replayReport{}
	for _, row := range table.Rows {
		c := replayCase{}
		for i, key := range table.Columns {
			c[key] = row[i]
		}
		report.Rows++
		x, m := []T{1, -.1}, 8
		if c["problem"] == "quad_fit" {
			x, m = []T{1, .5, .25}, 6
		}
		if c["problem"] == "circle" {
			x, m = []T{0, 0, 1}, 6
		}
		if !robust {
			x, m = caseList[T](c["x0"]), 6
		}
		r := func(x, r []T) {
			residualProblem(c["problem"], x, r)
			if c["outliers"] == "2" {
				r[1] -= 2
				r[len(r)-2] += 2
			}
		}
		j := func(x, j []T) { jacobianProblem(c["problem"], x, j) }
		o := defaultOptions[T]()
		o.XtolRel = T(selectValue(is32[T](), 1e-4, 1e-9))
		if !robust {
			r, j = weightedCallbacks[T](c["problem"])
			o.XtolRel = T(c.num("xtol"))
		}
		o.XtolAbs, o.FtolRel = o.XtolRel, selectValue(robust, o.XtolRel, o.FtolRel)
		work, start := make([]T, LmRobustWorkLen(m, len(x))), append([]T(nil), x...)
		var fit Minimum[T]
		if robust {
			loss := map[string]Loss{"linear": LossLinear, "soft_l1": LossSoftL1, "huber": LossHuber, "cauchy": LossCauchy, "arctan": LossArctan}[c["loss"]]
			fit, err = LevenbergMarquardtRobust(r, j, loss, T(c.num("f_scale")), x, m, &o, work)
			c["index"], c["unit"] = c["i"], "abs"
		} else {
			fit, err = LevenbergMarquardtWeighted(r, j, caseList[T](c["weights"]), x, m, &o, work)
		}
		if c["error"] != "-" {
			report.ErrorRows++
			failIf(t, !errorMatches(selectValue(robust, "InvalidInput:f_scale", "InvalidInput:weights"), err) || !slices.Equal(x, start), c, err)
		} else {
			failIf(t, err != nil, c, err)
			if c["variant"] == "evaluations" {
				failIf(t, float64(fit.Evaluations) > math.Max(2*c.num("evals"), c.num("evals")+30), c, fit)
			} else {
				failIf(t, len(checkOutcome(c, replayOutcome[T]{append(x, fit.Value), &fit.Evaluations}, &report)) != 0, c, fit)
			}
		}
	}
	failIf(t, report.Rows != selectValue(robust, 184, 28) || report.ErrorRows != 4, report)
	t.Logf("%s f32=%v: %+v", name, is32[T](), report)
}

func TestLevenbergMarquardt(t *testing.T) { replayLm[float64](t); replayLm[float32](t) }
func TestLevenbergMarquardtRobust(t *testing.T) {
	replayLmData[float64](t, true)
	replayLmData[float32](t, true)
}

func TestLevenbergMarquardtWeighted(t *testing.T) {
	replayLmData[float64](t, false)
	replayLmData[float32](t, false)
}

func TestLmWorkLen(t *testing.T) {
	top := int(^uint(0) >> 1)
	failIf(t, LmWorkLen(8, 2) != 46 || LmRobustWorkLen(8, 2) != 64 || LmWorkLen(top, 2) != top || LmRobustWorkLen(top, 2) != top, "work lengths")
}

func TestLoss(t *testing.T) {
	for i, name := range []string{"Linear", "SoftL1", "Huber", "Cauchy", "Arctan", "Unknown"} {
		failIf(t, Loss(i).String() != name, name)
	}
}
