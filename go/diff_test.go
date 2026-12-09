package optimsmall

import (
	"errors"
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
			short := map[string][3]int{"short_g": {1, 0, 0}, "short_jac": {0, 1, 0}, "short_work": {0, 0, 1}}[c["variant"]]
			g, jac, work, r0 := make([]T, n-short[0]), make([]T, m*n-short[1]), make([]T, m-short[2]), make([]T, m)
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
		suffix := map[bool]string{true: "_f32"}[is32[T]()]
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
	fn, unit := selectValue(name == "hessian_fd", HessianFd[T], GradientRichardson[T]), selectValue(name == "hessian_fd", sqrt(epsilon[T]()), epsilon[T]())
	size, offset := selectValue(name == "hessian_fd", len(x)*len(x), len(x)), selectValue(name == "hessian_fd", 5, 4)
	if row[0] == "error" {
		x = map[string][]T{"empty_x": nil, "nan_x": {T(math.NaN())}, "inf_x": {T(math.Inf(1))}, "short_g": {1}, "short_hess": {1}, "nan_f": {1}, "inf_f": {1}, "trial_nan": {1}}[row[1]]
		errSize := selectValue(row[1] == "short_g" || row[1] == "short_hess", 0, 1)
		calls := uint32(0)
		_, err := fn(func([]T) T {
			calls++
			return selectValue(row[1] == "trial_nan" && calls == 1, T(0), selectValue(row[1] == "inf_f", T(math.Inf(1)), T(math.NaN())))
		}, x, make([]T, errSize))
		want := map[string]string{"empty_x": "InvalidInput:x", "nan_x": "InvalidInput:x", "inf_x": "InvalidInput:x", "short_g": "InvalidInput:g", "short_hess": "InvalidInput:hess"}[row[1]]
		want = selectValue(want == "", "NonFiniteValue", want)
		var nf *NonFiniteValueError
		failIf(t, !errorMatches(want, err) || (want == "NonFiniteValue" && (!errors.As(err, &nf) || nf.Evaluations != calls)) || (want != "NonFiniteValue" && calls != 0), row, err, calls)
		return
	}
	before := append([]T(nil), x...)
	got, calls := make([]T, size), uint32(0)
	e, err := fn(func(v []T) T { calls++; return richProblem(name, row[1], v) }, x, got)
	failIf(t, err != nil || e != calls || !reflect.DeepEqual(before, x), row, err, e, calls)
	if row[0] == "evaluations" {
		want := map[string]int{"gradient_richardson": 4 * len(x), "hessian_fd": 1 + 2*len(x)*len(x)}[name]
		failIf(t, float64(e) != float64(want), e, want)
		return
	}
	o, k, scale := caseList[float64](row[offset]), caseList[float64](row[offset+1]), caseList[float64](row[offset+2])
	for j, v := range got {
		failIf(t, !isFinite(v) || math.Abs(float64(v)-o[j]) > k[j]*float64(unit)*scale[j], row, j, v, o[j])
	}
}

func richProblem[T Float](method, name string, x []T) T {
	if method != "gradient_richardson" || name != "sphere3" {
		return vectorProblem(name, x)
	}
	return T(T(x[0]*x[0])+T(x[1]*x[1])) + T(x[2]*x[2])
}

func failIf(t *testing.T, failed bool, detail ...any) {
	t.Helper()
	if failed {
		t.Fatal(detail...)
	}
}

func TestDerivativeRichardson(t *testing.T) {
	d, n, err := DerivativeRichardson(func(x float64) float64 { return x * x * x }, 2)
	failIf(t, err != nil || n != 4 || math.Abs(d-12) > 1e-6, d, n, err)
}
