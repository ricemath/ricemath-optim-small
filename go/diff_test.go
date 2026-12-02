package optimsmall

import (
	"errors"
	"math"
	"reflect"
	"testing"

	"github.com/ricemath/ricemath-optim-small-rust/go/internal/fixture"
)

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
	failIf(t, r.Rows != 38 || r.ErrorRows != 4, r)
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
	failIf(t, r.Rows != 60 || r.ErrorRows != 4, r)
}

func TestGradientRichardsonHessianFdOracleTables(t *testing.T) {
	oracleDiff[float64](t)
	oracleDiff[float32](t)
}

func oracleDiff[T Float](t *testing.T) {
	for _, name := range []string{"gradient_richardson", "hessian_fd"} {
		suffix := ""
		if is32[T]() {
			suffix = "_f32"
		}
		table, err := fixture.Read("../tests/data/" + name + suffix + ".tsv")
		failIf(t, err != nil, err)
		values, counts, errors := 0, 0, 0
		for _, row := range table.Rows {
			if row[0] == "error" {
				diffError[T](t, name, row[1])
				errors++
				continue
			}
			values += oracleDiffRow[T](t, name, row)
			if row[0] == "evaluations" {
				counts++
			}
		}
		t.Logf("%s f32=%v: rows=%d values=%d counts=%d errors=%d", name, is32[T](), len(table.Rows), values, counts, errors)
		want := 10
		if name == "hessian_fd" {
			want = 47
		}
		failIf(t, len(table.Rows) != want, len(table.Rows))
	}
}

func oracleDiffRow[T Float](t *testing.T, name string, row []string) int {
	var err error
	x := caseList[T](row[2])
	before := diffBits(x)
	n := len(x)
	size := n
	f := func(v []T) T { return vectorProblem(row[1], v) }
	if name == "hessian_fd" {
		size = n * n
	} else {
		f = func(v []T) T { return richProblem(row[1], v) }
	}
	got := make([]T, size+1)
	got[size] = T(math.NaN())
	calls := uint32(0)
	objective := func(v []T) T { calls++; return f(v) }
	var e uint32
	if name == "hessian_fd" {
		e, err = HessianFd(objective, x, got)
	} else {
		e, err = GradientRichardson(objective, x, got)
	}
	if err != nil || e != calls || !reflect.DeepEqual(before, diffBits(x)) || !isNaN(got[size]) {
		t.Fatalf("%v: %v calls=%d/%d", row, err, e, calls)
	}
	if row[0] == "evaluations" {
		want := 4 * lenCount(n)
		if name == "hessian_fd" {
			want = 1 + 2*lenCount(n)*lenCount(n)
			failIf(t, float64(e) != float64(caseList[float64](row[5])[0]), e, row)
		}
		failIf(t, e != want, e, want)
		return 0
	}
	return checkDiffOracle(t, name, row, got[:size], n)
}
func lenCount(n int) uint32 { return uint32(n & 0x7fffffff) }
func checkDiffOracle[T Float](t *testing.T, name string, row []string, got []T, n int) int {
	offset, unit := 4, float64(epsilon[T]())
	if name == "hessian_fd" {
		offset = 5
		unit = float64(sqrt(epsilon[T]()))
	}
	columns := make([][]float64, len(row)-3)
	for j := 3; j < len(row); j++ {
		var err error
		columns[j-3], err = fixture.Floats(row[j], ",")
		failIf(t, err != nil, err)
	}
	for j, v := range got {
		index := int(columns[0][j])
		if name == "hessian_fd" {
			index = index*n + int(columns[1][j])
			failIf(t, diffBits([]T{v})[0] != diffBits([]T{got[(j%n)*n+j/n]})[0], "asymmetric Hessian")
		}
		o, k, scale := columns[offset-3][j], columns[offset-2][j], columns[offset-1][j]
		if index != j || math.Abs(float64(v)-o) > k*unit*scale {
			t.Fatalf("%s %s entry=%d got=%g oracle=%g", name, row[1], j, v, o)
		}
	}
	return len(got)
}

func richProblem[T Float](name string, x []T) T {
	if name == "sphere3" {
		s := T(0)
		for _, v := range x {
			s += T(v * v)
		}
		return s
	}
	if name != "beale" {
		return vectorProblem(name, x)
	}
	a, b := x[0], x[1]
	p := T(1.5) - a + T(a*b)
	q := T(2.25) - a + T(T(a*b)*b)
	r := T(2.625) - a + T(T(T(a*b)*b)*b)
	return T(T(p*p)+T(q*q)) + T(r*r)
}

func diffBits[T Float](x []T) []uint64 {
	b := make([]uint64, len(x))
	for i, v := range x {
		b[i] = math.Float64bits(float64(v))
	}
	return b
}

func diffError[T Float](t *testing.T, method, name string) {
	x := []T{T(math.Copysign(0, -1)), 1}
	if method == "gradient_richardson" {
		x = []T{1}
	}
	switch name {
	case "empty_x":
		x = nil
	case "nan_x":
		x = []T{T(math.NaN())}
	case "inf_x":
		x = []T{T(math.Inf(1))}
	}
	before := diffBits(x)
	size := len(x)
	if method == "hessian_fd" {
		size *= len(x)
	}
	if name == "short_g" || name == "short_hess" {
		size--
	}
	failures := 1
	if name == "trial_nan" {
		failures = 9
	}
	for fail := 1; fail <= failures; fail++ {
		calls := uint32(0)
		f := func([]T) T {
			calls++
			if name == "inf_f" {
				return T(math.Inf(1))
			}
			if name == "nan_f" || (name == "trial_nan" && int(calls) == fail) {
				return T(math.NaN())
			}
			return 0
		}
		var err error
		if method == "hessian_fd" {
			_, err = HessianFd(f, x, make([]T, size))
		} else {
			_, err = GradientRichardson(f, x, make([]T, size))
		}
		checkDiffError(t, name, err, calls)
		if name == "trial_nan" {
			failIf(t, int(calls) != fail, calls, fail)
		}
		failIf(t, !reflect.DeepEqual(before, diffBits(x)), "input not restored", name)
	}
}

func checkDiffError(t *testing.T, name string, err error, calls uint32) {
	var invalid *InvalidInputError
	var nf *NonFiniteValueError
	if errors.As(err, &invalid) {
		want := "x"
		if name == "short_g" {
			want = "g"
		}
		if name == "short_hess" {
			want = "hess"
		}
		failIf(t, invalid.Name != want || calls != 0, name, err, calls)
	} else if !errors.As(err, &nf) || nf.Evaluations != calls || calls == 0 {
		t.Fatal(name, err, calls)
	}
}

func TestDerivativeRichardsonGradientProperties(t *testing.T) {
	x, g := []float64{0, 2}, make([]float64, 3)
	g[2] = 99
	e, err := GradientRichardson(func(v []float64) float64 { return cubeDiff(v[0]) + cubeDiff(v[1]) }, x, g)
	failIf(t, err != nil || e != 8 || math.Abs(g[0]) >= 1e-10 || math.Abs(g[1]-12) >= 1e-6 || g[2] != 99 || !reflect.DeepEqual(x, []float64{0, 2}), g, e, err)
	d, n, err := DerivativeRichardson(cubeDiff, 2)
	failIf(t, err != nil || n != 4 || math.Abs(d-12) >= 1e-6, d, n, err)
	_, _, err = DerivativeRichardson(func(float64) float64 { return math.NaN() }, 1)
	var nf *NonFiniteValueError
	failIf(t, !errors.As(err, &nf) || nf.Evaluations != 2, err)
	calls := 0
	_, _, err = DerivativeRichardson(func(x float64) float64 { calls++; return x }, math.Inf(1))
	failIf(t, !errors.Is(err, ErrInvalidInput) || calls != 0, err, calls)
}
func cubeDiff(x float64) float64 { return x * x * x }
func TestGradientFdJacobianFdProperties(t *testing.T) {
	x, g := []float64{1, 2}, make([]float64, 2)
	calls := uint32(0)
	e, err := GradientFd(func(v []float64) float64 { calls++; return v[0]*v[0] + 3*v[1] }, x, g)
	failIf(t, err != nil || e != 4 || calls != 4 || math.Abs(g[0]-2) >= 1e-8 || math.Abs(g[1]-3) >= 1e-8, g, e, err)
	x = []float64{.5, 0}
	jac := make([]float64, 4)
	calls = 0
	e, err = JacobianFd(func(v, r []float64) { calls++; r[0] = v[0] + 2*v[1]; r[1] = 3*v[0] - v[1] }, x, []float64{.5, 1.5}, jac, make([]float64, 2))
	failIf(t, err != nil || e != 2 || calls != 2 || !reflect.DeepEqual(jac, []float64{1, 2, 3, -1}), jac, e, err)
}

func TestGradientFdGradientRichardsonJacobianFdRestoration(t *testing.T) {
	restorationDiff[float64](t)
	restorationDiff[float32](t)
}

func restorationDiff[T Float](t *testing.T) {
	for method, limit := range []int{6, 12, 3} {
		for fail := 0; fail <= limit; fail++ {
			x := []T{0, T(math.Copysign(0, -1)), -2}
			before := diffBits(x)
			calls := 0
			f := func(v []T) T {
				calls++
				if calls == fail {
					return T(math.NaN())
				}
				s := T(0)
				for _, a := range v {
					s += T(a * a)
				}
				return s
			}
			var e uint32
			var err error
			switch method {
			case 0:
				e, err = GradientFd(f, x, make([]T, 3))
			case 1:
				e, err = GradientRichardson(f, x, make([]T, 3))
			case 2:
				e, err = JacobianFd(func(v, r []T) { r[0] = f(v) }, x, []T{4}, make([]T, 3), make([]T, 1))
			}
			failIf(t, !reflect.DeepEqual(before, diffBits(x)), "input not restored", method, fail)
			if fail == 0 {
				failIf(t, err != nil || int(e) != limit || calls != limit, e, err, calls)
			} else {
				var nf *NonFiniteValueError
				failIf(t, !errors.As(err, &nf) || int(nf.Evaluations) != calls, err, calls)
			}
		}
	}
}
