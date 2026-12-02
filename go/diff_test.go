package optimsmall

import "testing"

func TestGradientFdReplay(t *testing.T) { replayDiff[float64](t); replayDiff[float32](t) }
func replayDiff[T Float](t *testing.T) {
	r := replay(t, "gradient_fd", func(c replayCase) (replayOutcome[T], error) {
		x := caseList[T](c["x0"])
		if c["variant"] == "empty_x" {
			x = nil
		}
		n := len(x)
		if c["variant"] == "short_g" {
			n--
		}
		g := make([]T, n)
		e, err := GradientFd(func(v []T) T { return vectorProblem(c["problem"], v) }, x, g)
		return replayOutcome[T]{g, &e}, err
	})
	t.Logf("GradientFd: %+v", r)
	r = replay(t, "jacobian_fd", func(c replayCase) (replayOutcome[T], error) {
		x := caseList[T](c["x0"])
		n := len(x)
		m := map[string]int{"rosen_ls": 2, "exp_fit": 8, "quad_fit": 6, "circle": 6}[c["problem"]]
		r0 := make([]T, m)
		residualProblem(c["problem"], x, r0)
		j, w := m*n, m
		if c["variant"] == "short_jac" {
			j--
		}
		if c["variant"] == "short_work" {
			w--
		}
		if c["variant"] == "empty_r0" {
			r0 = nil
		}
		jac := make([]T, j)
		e, err := JacobianFd(func(v, r []T) { residualProblem(c["problem"], v, r) }, x, r0, jac, make([]T, w))
		return replayOutcome[T]{jac, &e}, err
	})
	t.Logf("JacobianFd: %+v", r)
}
