package optimsmall

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-optim-small-rust/go/internal/fixture"
)

func weightedModel[T Float](name string, x []T, t T) (T, T, T) {
	switch name {
	case "line":
		return x[0] + T(x[1]*t), 1, t
	case "decay":
		e := exp(T(x[1] * t))
		return x[0] * e, e, T(x[0]*t) * e
	default:
		d := t - x[1]
		e := exp(-T(d * d))
		return x[0] * e, e, T(T(2*x[0])*d) * e
	}
}

func weightedCallbacks[T Float](name string) (func([]T, []T), func([]T, []T)) {
	truth := selectValue(name == "line", []T{1, 2}, selectValue(name == "decay", []T{2, -.5}, []T{2, 1}))
	r := func(x, r []T) {
		for i := range r {
			t := T(i) * .5
			v, _, _ := weightedModel(name, x, t)
			target, _, _ := weightedModel(name, truth, t)
			r[i] = v - (target + (T(i%3)-1)/16)
		}
	}
	j := func(x, j []T) {
		for i := 0; i < len(j)/2; i++ {
			_, j[2*i], j[2*i+1] = weightedModel(name, x, T(i)*.5)
		}
	}
	return r, j
}

func lmRow[T Float](c replayCase) (replayOutcome[T], error) {
	robust, weighted := c["function"] == "levenberg_marquardt_robust", c["function"] == "levenberg_marquardt_weighted"
	x, m, o := []T(nil), matrixInt(c["extra"]), defaultOptions[T]()
	if robust {
		x = map[string][]T{"exp_fit": {1, -.1}, "quad_fit": {1, .5, .25}, "circle": {0, 0, 1}}[c["problem"]]
		m = selectValue(c["problem"] == "exp_fit", 8, 6)
		o.XtolRel = T(selectValue(is32[T](), 1e-4, 1e-9))
		o.XtolAbs, o.FtolRel = o.XtolRel, o.XtolRel
		c["index"], c["unit"] = c["i"], "abs"
	} else {
		x, o = caseList[T](c["x0"]), caseOptions[T](c)
	}
	x = x[:selectValue(c["variant"] == "empty_x", 0, len(x))]
	size := selectValue(robust, LmRobustWorkLen(m, len(x)), LmWorkLen(m, len(x))) - selectValue(c["variant"] == "short_work", 1, 0)
	work := make([]T, size)
	r := func(x, r []T) {
		residualProblem(c["problem"], x, r)
		if c["outliers"] == "2" {
			r[1] -= 2
			r[len(r)-2] += 2
		}
	}
	j := func(x, j []T) { jacobianProblem(c["problem"], x, j) }
	var fit Minimum[T]
	var err error
	switch {
	case robust:
		loss := map[string]Loss{"linear": LossLinear, "soft_l1": LossSoftL1, "huber": LossHuber, "cauchy": LossCauchy, "arctan": LossArctan}[c["loss"]]
		fit, err = LevenbergMarquardtRobust(r, j, loss, T(c.num("f_scale")), x, m, &o, work)
	case weighted:
		r, j = weightedCallbacks[T](c["problem"])
		fit, err = LevenbergMarquardtWeighted(r, j, caseList[T](c["weights"]), x, m, &o, work)
	case c["function"] == "levenberg_marquardt_fd":
		fit, err = LevenbergMarquardtFd(r, x, m, &o, work)
	default:
		fit, err = LevenbergMarquardt(r, j, x, m, &o, work)
	}
	return replayOutcome[T]{append(x, fit.Value), &fit.Evaluations}, err
}

func replayLm[T Float](t *testing.T) {
	for _, name := range []string{"levenberg_marquardt", "levenberg_marquardt_fd"} {
		report := replay(t, name, lmRow[T])
		failIf(t, report.Rows != 20 || report.ErrorRows != 6, report)
		t.Logf("%s f32=%v: %+v", name, is32[T](), report)
	}
	for _, name := range []string{"lm_robust", "lm_weighted"} {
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
			out, err := lmRow[T](c)
			if c["error"] != "-" {
				report.ErrorRows++
				failIf(t, !errorMatches(selectValue(name == "lm_robust", "InvalidInput:f_scale", c["error"]), err), c, err)
			} else {
				failIf(t, err != nil, c, err)
				if c["variant"] == "evaluations" {
					failIf(t, float64(*out.Evals) > math.Max(2*c.num("evals"), c.num("evals")+30), c, out)
				} else {
					failIf(t, len(checkOutcome(c, out, &report)) != 0, c, out)
				}
			}
		}
		failIf(t, report.Rows != selectValue(name == "lm_robust", 184, 28) || report.ErrorRows != 4, report)
		t.Logf("%s f32=%v: %+v", name, is32[T](), report)
	}
}

func TestLevenbergMarquardtRobustWeightedFd(t *testing.T) { replayLm[float64](t); replayLm[float32](t) }

func TestLmWorkLenLoss(t *testing.T) {
	top := int(^uint(0) >> 1)
	failIf(t, LmWorkLen(8, 2) != 46 || LmRobustWorkLen(8, 2) != 64 || LmWorkLen(top, 2) != top || LmRobustWorkLen(top, 2) != top, "work lengths")
	for i, name := range []string{"Linear", "SoftL1", "Huber", "Cauchy", "Arctan", "Unknown"} {
		failIf(t, Loss(i).String() != name, name)
	}
}
