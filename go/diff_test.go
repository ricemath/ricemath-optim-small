package optimsmall

import (
	"math"
	"reflect"
	"testing"

	"github.com/ricemath/ricemath-optim-small-rust/go/internal/fixture"
)

func TestGradientFdJacobianFdGradientRichardsonHessianFdReplay(t *testing.T) {
	replayDiff[float64](t)
	replayDiff[float32](t)
}

func replayDiff[T Float](t *testing.T) {
	for _, name := range []string{"gradient_fd", "jacobian_fd"} {
		r := replay(t, name, func(c replayCase) (replayOutcome[T], error) {
			x := caseList[T](c["x0"])
			if c["variant"] == "empty_x" {
				x = nil
			}
			n, m := len(x), map[string]int{"rosen_ls": 2, "exp_fit": 8, "quad_fit": 6, "circle": 6}[c["problem"]]
			sizes := map[string]int{"short_g": n - 1, "short_jac": m*n - 1, "short_work": m - 1}
			size := func(key string, normal int) int {
				if c["variant"] == key {
					return sizes[key]
				}
				return normal
			}
			g, jac, work, r0 := make([]T, size("short_g", n)), make([]T, size("short_jac", m*n)), make([]T, size("short_work", m)), make([]T, m)
			if name == "gradient_fd" {
				e, err := GradientFd(func(v []T) T { return vectorProblem(c["problem"], v) }, x, g)
				return replayOutcome[T]{g, &e}, err
			}
			residualProblem(c["problem"], x, r0)
			if c["variant"] == "empty_r0" {
				r0 = nil
			}
			e, err := JacobianFd(func(v, r []T) { residualProblem(c["problem"], v, r) }, x, r0, jac, work)
			return replayOutcome[T]{jac, &e}, err
		})
		t.Logf("%s f32=%v: %+v", name, is32[T](), r)
	}
	for _, name := range []string{"gradient_richardson", "hessian_fd"} {
		suffix := ""
		if is32[T]() {
			suffix = "_f32"
		}
		table, err := fixture.Read("../tests/data/" + name + suffix + ".tsv")
		failIf(t, err != nil, err)
		for _, row := range table.Rows {
			replayOracleDiff[T](t, name, row)
		}
		t.Logf("%s f32=%v: rows=%d", name, is32[T](), len(table.Rows))
	}
}

func replayOracleDiff[T Float](t *testing.T, name string, row []string) {
	x := caseList[T](row[2])
	size, offset, unit := len(x), 4, epsilon[T]()
	fn := GradientRichardson[T]
	if name == "hessian_fd" {
		size *= size
		offset = 5
		unit = sqrt(unit)
		fn = HessianFd[T]
	}
	if row[0] == "error" {
		x = []T{1, 1}
		switch row[1] {
		case "empty_x":
			x = nil
		case "nan_x":
			x = []T{T(math.NaN())}
		case "inf_x":
			x = []T{T(math.Inf(1))}
		}
		size = len(x)
		if name == "hessian_fd" {
			size *= size
		}
		if row[1] == "short_g" || row[1] == "short_hess" {
			size--
		}
		_, err := fn(func([]T) T { return T(math.NaN()) }, x, make([]T, size))
		want := map[string]string{"empty_x": "InvalidInput:x", "nan_x": "InvalidInput:x", "inf_x": "InvalidInput:x", "short_g": "InvalidInput:g", "short_hess": "InvalidInput:hess"}[row[1]]
		if want == "" {
			want = "NonFiniteValue"
		}
		failIf(t, !errorMatches(want, err), row, err)
		return
	}
	before := append([]T(nil), x...)
	got := make([]T, size)
	calls := uint32(0)
	e, err := fn(func(v []T) T { calls++; return richProblem(name, row[1], v) }, x, got)
	failIf(t, err != nil || e != calls || !reflect.DeepEqual(before, x), row, err, e, calls)
	if row[0] == "evaluations" {
		want := 4 * len(x)
		if name == "hessian_fd" {
			want = 1 + 2*len(x)*len(x)
		}
		failIf(t, e != uint32(want), e, want)
		return
	}
	o, k, scale := caseList[T](row[offset]), caseList[T](row[offset+1]), caseList[T](row[offset+2])
	for j, v := range got {
		failIf(t, !isFinite(v) || abs(v-o[j]) > T(k[j]*unit)*scale[j], row, j, v, o[j])
	}
}

func richProblem[T Float](method, name string, x []T) T {
	if method != "gradient_richardson" || name != "sphere3" {
		return vectorProblem(name, x)
	}
	s := T(0)
	for _, v := range x {
		s += T(v * v)
	}
	return s
}
func failIf(t *testing.T, failed bool, detail ...any) {
	t.Helper()
	if failed {
		t.Fatal(detail...)
	}
}
