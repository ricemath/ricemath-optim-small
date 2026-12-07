//go:build cgo

package optimsmallcgo

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	pure "github.com/ricemath/ricemath-optim-small-rust/go"
	"github.com/ricemath/ricemath-optim-small-rust/go/internal/fixture"
)

func identity(x float64) float64 { return x }
func scalarProblem(name string, x float64) float64 {
	switch name {
	case "parabola":
		d := x - identity(2)
		return d * d
	case "cosine":
		return math.Cos(x)
	case "exp_lin":
		return math.Exp(x) - float64(identity(2)*x)
	case "recip":
		return x + identity(1)/x
	case "offset":
		d := x - identity(0.3)
		return identity(1000) + float64(d*d)
	case "far":
		d := x - identity(1000.25)
		return d * d
	case "edge":
		return x
	default:
		return float64(math.NaN())
	}
}

// Fixture problem constants, not reference outputs, copied from common/problems.rs.
var (
	expY         = [...]float64{2.05, 1.18, .75, .43, .29, .15, .10, .06}
	quadY        = [...]float64{1.1, 1.9, 3.2, 4.8, 7.1, 9.9}
	circlePoints = [...][2]float64{{4, 2.1}, {3.1, 4.2}, {1, 5}, {-1.9, 2.9}, {-2.1, .8}, {1.2, -1}}
)

func vectorProblem(name string, x []float64) float64 {
	c := identity
	sq := func(v float64) float64 { return v * v }
	switch name {
	case "sphere3":
		return float64(sq(x[0]-c(1))+sq(x[1]+c(2))) + sq(x[2]-c(.5))
	case "rosenbrock":
		return float64(c(100)*sq(x[1]-float64(x[0]*x[0]))) + sq(c(1)-x[0])
	case "beale":
		y := x[1]
		a, b, d := c(1.5)-x[0]+float64(x[0]*y), c(2.25)-x[0]+float64(x[0]*float64(y*y)), c(2.625)-x[0]+float64(x[0]*float64(float64(y*y)*y))
		return float64(sq(a)+sq(b)) + sq(d)
	case "booth":
		return float64(sq(x[0]+float64(c(2)*x[1])-c(7))) + sq(float64(c(2)*x[0])+x[1]-c(5))
	case "ellipse4":
		s := float64(0)
		for i, w := range [...]float64{1, 10, 100, 1000} {
			s += float64(c(w) * sq(x[i]-c([...]float64{1, -1, 2, .5}[i])))
		}
		return s
	case "far2":
		return float64(sq(x[0]-c(100.5))) + float64(c(2)*sq(x[1]+c(50.25)))
	case "offset2":
		return c(100) + float64(sq(x[0]-c(.5))+sq(x[1]-c(.25)))
	default:
		return float64(math.NaN())
	}
}

func residualProblem(name string, x, r []float64) {
	c := identity
	for k := range r {
		t := float64(k)
		switch name {
		case "rosen_ls":
			if k == 0 {
				r[k] = c(10) * (x[1] - float64(x[0]*x[0]))
			} else {
				r[k] = c(1) - x[0]
			}
		case "exp_fit":
			r[k] = float64(x[0]*math.Exp(float64(x[1]*t))) - c(expY[k])
		case "quad_fit":
			r[k] = x[0] + float64(t*(x[1]+float64(t*x[2]))) - c(quadY[k])
		case "circle":
			dx, dy := c(circlePoints[k][0])-x[0], c(circlePoints[k][1])-x[1]
			r[k] = math.Sqrt(float64(dx*dx)+float64(dy*dy)) - x[2]
		default:
			r[k] = float64(math.NaN())
		}
	}
}

func jacobianProblem(name string, x, j []float64) {
	c := identity
	for k := 0; k < len(j)/len(x); k++ {
		row, t := j[k*len(x):(k+1)*len(x)], float64(k)
		switch name {
		case "rosen_ls":
			if k == 0 {
				copy(row, []float64{-c(20) * x[0], c(10)})
			} else {
				copy(row, []float64{-c(1), 0})
			}
		case "exp_fit":
			e := math.Exp(float64(x[1] * t))
			copy(row, []float64{e, float64(x[0]*t) * e})
		case "quad_fit":
			copy(row, []float64{c(1), t, t * t})
		case "circle":
			dx, dy := c(circlePoints[k][0])-x[0], c(circlePoints[k][1])-x[1]
			d := math.Sqrt(float64(dx*dx) + float64(dy*dy))
			copy(row, []float64{-dx / d, -dy / d, -c(1)})
		default:
			for i := range row {
				row[i] = float64(math.NaN())
			}
		}
	}
}

func numbers(text string) []float64 {
	fields, err := fixture.Floats(text, ",")
	if err != nil {
		panic(err)
	}
	result := make([]float64, len(fields))
	for i, v := range fields {
		result[i] = identity(v)
	}
	return result
}

type row map[string]string

func (c row) num(key string) float64 {
	v, _, err := fixture.Float(c[key])
	if err != nil {
		panic(err)
	}
	return v
}

func integer(s string) int {
	n, err := strconv.Atoi(s)
	if err != nil {
		panic(err)
	}
	return n
}

func options(c row) pure.Options[float64] {
	o := pure.Options[float64]{XtolAbs: math.Sqrt(0x1p-52), XtolRel: math.Sqrt(0x1p-52), FtolAbs: 0x1p-52, FtolRel: 0x1p-52, MaxIter: 10000, MaxEvals: 100000}
	if c["xtol"] != "-" {
		o.XtolAbs, o.XtolRel = c.num("xtol"), c.num("xtol")
	}
	if c["ftol"] != "-" {
		o.FtolAbs, o.FtolRel = c.num("ftol"), c.num("ftol")
	}
	if c["max_evals"] != "-" {
		o.MaxEvals = uint32(c.num("max_evals"))
	}
	return o
}

func rows(t testing.TB) []row {
	t.Helper()
	table, err := fixture.Read("../../tests/fixtures/cases.tsv")
	if err != nil {
		t.Fatal(err)
	}
	out := make([]row, 0, len(table.Rows))
	for _, fields := range table.Rows {
		c := make(row)
		for i, key := range table.Columns {
			c[key] = fields[i]
		}
		out = append(out, c)
	}
	return out
}

func scalarRow(c row, native bool) ([]float64, error) {
	f := func(x float64) float64 { return scalarProblem(c["problem"], x) }
	o := options(c)
	if c["function"] == "bracket_min" {
		fn := pure.BracketMin[float64]
		if native {
			fn = BracketMin
		}
		s, err := fn(f, c.num("a"), c.num("b"), &o)
		return []float64{s.A, s.B, s.C, s.Fa, s.Fb, s.Fc}, err
	}
	fn := pure.Golden[float64]
	if c["function"] == "brent_min" {
		fn = pure.BrentMin[float64]
	}
	if native {
		fn = Golden
		if c["function"] == "brent_min" {
			fn = BrentMin
		}
	}
	s, err := fn(f, c.num("a"), c.num("b"), &o)
	return []float64{s.X, s.Value}, err
}

func matrixRow(c row, native bool) ([]float64, error) {
	p := strings.Split(c["extra"], ";")
	if c["function"] == "cholesky_solve" {
		n, a, b := integer(p[0]), numbers(p[1]), numbers(p[2])
		factor, solve := pure.CholeskyFactor[float64], pure.CholeskySolve[float64]
		if native {
			factor, solve = CholeskyFactor, CholeskySolve
		}
		err := factor(a, n)
		if err == nil {
			err = solve(a, n, b)
		}
		return b, err
	}
	m, n, jac, cost := integer(p[0]), integer(p[1]), numbers(p[2]), numbers(p[3])[0]
	short := map[string][2]int{"short_cov": {1, 0}, "short_work": {0, 1}}[c["variant"]]
	cov, work := make([]float64, max(0, n*n-short[0])), make([]float64, max(0, n*n+n-short[1]))
	fn := pure.Covariance[float64]
	if native {
		fn = Covariance
	}
	return cov, fn(jac, m, n, cost, cov, work)
}

func sliceRow(c row, native bool) ([]float64, error) {
	x, o := numbers(c["x0"]), options(c)
	if c["variant"] == "empty_x" {
		x = nil
	}
	n := len(x)
	f := func(v []float64) float64 { return vectorProblem(c["problem"], v) }
	r := func(v, out []float64) { residualProblem(c["problem"], v, out) }
	switch c["function"] {
	case "gradient_fd", "jacobian_fd":
		return diffRow(c, native, x, f, r)
	case "nelder_mead", "powell":
		fn, size := pure.NelderMead[float64], pure.NelderMeadWorkLen(n)
		if c["function"] == "powell" {
			fn, size = pure.Powell[float64], pure.PowellWorkLen(n)
		}
		if native {
			fn = NelderMead
			if c["function"] == "powell" {
				fn = Powell
			}
		}
		if c["variant"] == "short_work" {
			size--
		}
		s, err := fn(f, x, &o, make([]float64, size))
		return append(x, s.Value), err
	default:
		return lmRow(c, native, x, &o, r)
	}
}

func lmRow(c row, native bool, x []float64, o *pure.Options[float64], r func([]float64, []float64)) ([]float64, error) {
	n := len(x)
	j := func(v, out []float64) { jacobianProblem(c["problem"], v, out) }
	m := integer(c["extra"])
	size := pure.LmWorkLen(m, n)
	if c["variant"] == "short_work" {
		size--
	}
	work := make([]float64, size)
	if c["function"] == "levenberg_marquardt_fd" {
		fn := pure.LevenbergMarquardtFd[float64]
		if native {
			fn = LevenbergMarquardtFd
		}
		s, err := fn(r, x, m, o, work)
		return append(x, s.Value), err
	}
	fn := pure.LevenbergMarquardt[float64]
	if native {
		fn = LevenbergMarquardt
	}
	s, err := fn(r, j, x, m, o, work)
	return append(x, s.Value), err
}

func diffRow(c row, native bool, x []float64, f func([]float64) float64, r func([]float64, []float64)) ([]float64, error) {
	n := len(x)
	m := map[string]int{"rosen_ls": 2, "exp_fit": 8, "quad_fit": 6, "circle": 6}[c["problem"]]
	short := map[string][3]int{"short_g": {1, 0, 0}, "short_jac": {0, 1, 0}, "short_work": {0, 0, 1}}[c["variant"]]
	g, jac, work, r0 := make([]float64, n-short[0]), make([]float64, m*n-short[1]), make([]float64, m-short[2]), make([]float64, m)
	if c["function"] == "gradient_fd" {
		fn := pure.GradientFd[float64]
		if native {
			fn = GradientFd
		}
		_, err := fn(f, x, g)
		return g, err
	}
	r(x, r0)
	if c["variant"] == "empty_r0" {
		r0 = nil
	}
	fn := pure.JacobianFd[float64]
	if native {
		fn = JacobianFd
	}
	_, err := fn(r, x, r0, jac, work)
	return jac, err
}

func errorKind(err error) string {
	var invalid *pure.InvalidInputError
	if errors.As(err, &invalid) {
		return "InvalidInput:" + invalid.Name
	}
	for name, e := range map[string]error{"NonFiniteValue": pure.ErrNonFiniteValue, "IterationLimit": pure.ErrIterationLimit, "NotPositiveDefinite": pure.ErrNotPositiveDefinite} {
		if errors.Is(err, e) {
			return name
		}
	}
	if err == nil {
		return "-"
	}
	return err.Error()
}

func TestFixtureAgreement(t *testing.T) {
	funcs := map[string]func(row, bool) ([]float64, error){"golden": scalarRow, "brent_min": scalarRow, "bracket_min": scalarRow, "cholesky_solve": matrixRow, "covariance": matrixRow, "gradient_fd": sliceRow, "jacobian_fd": sliceRow, "nelder_mead": sliceRow, "powell": sliceRow, "levenberg_marquardt": sliceRow, "levenberg_marquardt_fd": sliceRow}
	counts := make(map[string]int)
	equal, values := 0, 0
	for _, c := range rows(t) {
		fn, ok := funcs[c["function"]]
		if !ok {
			continue
		}
		counts[c["function"]]++
		a, ea := fn(c, false)
		b, eb := fn(c, true)
		if errorKind(ea) != c["error"] || errorKind(eb) != c["error"] {
			t.Errorf("%v: Go %v C %v", c, ea, eb)
			continue
		}
		if ea != nil {
			continue
		}
		i := integer(c["index"])
		unit := 1.0
		if c["unit"] == "eps" {
			unit = 0x1p-52
		}
		bound := c.num("k") * unit * c.num("scale")
		oracle := c.num("o")
		if math.IsNaN(a[i]) || math.IsNaN(b[i]) || math.Abs(a[i]-oracle) > bound || math.Abs(b[i]-oracle) > bound || math.Abs(a[i]-b[i]) > 2*bound {
			t.Errorf("%s %s %s[%d]: Go %g C %g oracle %g bound %g", c["function"], c["problem"], c["variant"], i, a[i], b[i], oracle, bound)
		}
		values++
		if math.Float64bits(a[i]) == math.Float64bits(b[i]) {
			equal++
		}
	}
	for name := range funcs {
		if counts[name] == 0 {
			t.Errorf("no rows: %s", name)
		}
	}
	t.Logf("equal bits: %d/%d value rows; counts: %v", equal, values, counts)
}

func TestConcurrentCallDetails(t *testing.T) {
	var wg sync.WaitGroup
	for i := 0; i < 8; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for k := 0; k < 10; k++ {
				a, z := float64(i), float64(i)+2
				o := pure.Options[float64]{XtolAbs: 1e-8, XtolRel: 1e-8, FtolAbs: 0x1p-52, FtolRel: 0x1p-52, MaxIter: 10000, MaxEvals: 100000}
				switch i {
				case 0:
					a = math.NaN()
				case 1:
					z = math.NaN()
				case 2:
					o.XtolRel = -1
				case 3:
					o.MaxIter = 0
				}
				f := func(x float64) float64 { d := x - float64(i); return d * d }
				got, err := Golden(f, a, z, &o)
				want, expected := pure.Golden(f, a, z, &o)
				if !reflect.DeepEqual(got, want) || errorKind(err) != errorKind(expected) {
					t.Errorf("call %d: %v %v want %v %v", i, got, err, want, expected)
				}
				var invalid *pure.InvalidInputError
				if i < 4 && (!errors.As(err, &invalid) || invalid.Name != []string{"a", "b", "xtol_rel", "max_iter"}[i]) {
					t.Errorf("call %d: %v", i, err)
				}
			}
		}()
	}
	wg.Wait()
}

var (
	benchSize   int
	benchScalar pure.Scalar[float64]
)

func benchmarkSize(b *testing.B, native bool) {
	for _, c := range rows(b) {
		if c["function"] != "powell" || c["error"] != "-" {
			continue
		}
		n := len(numbers(c["x0"]))
		fn := pure.PowellWorkLen
		if native {
			fn = PowellWorkLen
		}
		b.ResetTimer()
		for i := 0; i < b.N; i++ {
			benchSize = fn(n)
		}
		return
	}
	b.Fatal("no powell row")
}

func benchmarkGolden(b *testing.B, native bool) {
	for _, c := range rows(b) {
		if c["function"] != "golden" || c["error"] != "-" {
			continue
		}
		o := options(c)
		a, z := c.num("a"), c.num("b")
		f := func(x float64) float64 { return scalarProblem(c["problem"], x) }
		fn := pure.Golden[float64]
		if native {
			fn = Golden
		}
		b.ResetTimer()
		for i := 0; i < b.N; i++ {
			var err error
			benchScalar, err = fn(f, a, z, &o)
			if err != nil {
				b.Fatal(err)
			}
		}
		return
	}
	b.Fatal("no golden row")
}
func BenchmarkPowellWorkLenGo(b *testing.B)  { benchmarkSize(b, false) }
func BenchmarkPowellWorkLenCgo(b *testing.B) { benchmarkSize(b, true) }
func BenchmarkGoldenGo(b *testing.B)         { benchmarkGolden(b, false) }
func BenchmarkGoldenCgo(b *testing.B)        { benchmarkGolden(b, true) }

// sameError reports whether got and want both hold an error of type *E with equal fields.
func sameError[E any, P interface {
	*E
	error
}](got, want error) bool {
	var g, w P
	return errors.As(got, &g) && errors.As(want, &w) && reflect.DeepEqual(*g, *w)
}

func TestWorkspaceAndErrorRecords(t *testing.T) {
	for _, c := range rows(t) {
		x := numbers(c["x0"])
		n := len(x)
		if c["function"] == "powell" && PowellWorkLen(n) != pure.PowellWorkLen(n) {
			t.Fatal("Powell workspace")
		}
		if c["function"] == "nelder_mead" && NelderMeadWorkLen(n) != pure.NelderMeadWorkLen(n) {
			t.Fatal("Nelder-Mead workspace")
		}
		if strings.HasPrefix(c["function"], "levenberg_marquardt") && LmWorkLen(integer(c["extra"]), n) != pure.LmWorkLen(integer(c["extra"]), n) {
			t.Fatal("LM workspace")
		}
	}
	f := func(float64) float64 { return math.NaN() }
	_, got := Golden(f, 0, 1, nil)
	_, want := pure.Golden(f, 0, 1, nil)
	if !sameError[pure.NonFiniteValueError](got, want) {
		t.Fatalf("nonfinite: %v / %v", got, want)
	}
	a := []float64{1, 0, 0, -1}
	b := append([]float64(nil), a...)
	got, want = CholeskyFactor(a, 2), pure.CholeskyFactor(b, 2)
	if !sameError[pure.NotPositiveDefiniteError](got, want) {
		t.Fatalf("pivot: %v / %v", got, want)
	}
	o := pure.Options[float64]{XtolAbs: 1e-8, XtolRel: 1e-8, FtolAbs: 0x1p-52, FtolRel: 0x1p-52, MaxIter: 1, MaxEvals: 100}
	square := func(x float64) float64 { return x * x }
	_, got = Golden(square, -1, 2, &o)
	_, want = pure.Golden(square, -1, 2, &o)
	if !sameError[pure.IterationLimitError[float64]](got, want) {
		t.Fatalf("limit: %v / %v", got, want)
	}
	o.MaxIter = 0
	_, got = Golden(square, -1, 2, &o)
	_, want = pure.Golden(square, -1, 2, &o)
	if !sameError[pure.InvalidInputError](got, want) {
		t.Fatalf("option: %v / %v", got, want)
	}
}

func TestMinimumLimitDetails(t *testing.T) {
	o := pure.Options[float64]{XtolAbs: 1e-8, XtolRel: 1e-8, FtolAbs: 0x1p-52, FtolRel: 0x1p-52, MaxIter: 1, MaxEvals: 10000}
	a, b := []float64{0, 0, 0}, []float64{0, 0, 0}
	f := func(x []float64) float64 { return vectorProblem("sphere3", x) }
	_, got := NelderMead(f, a, &o, make([]float64, NelderMeadWorkLen(len(a))))
	_, want := pure.NelderMead(f, b, &o, make([]float64, pure.NelderMeadWorkLen(len(b))))
	var g, w *pure.IterationLimitError[float64]
	if !errors.As(got, &g) || !errors.As(want, &w) {
		t.Fatalf("limits: %v / %v", got, want)
	}
	if !math.IsNaN(g.X) || g.Value != w.Value || g.Iterations != w.Iterations || g.Evaluations != w.Evaluations || !reflect.DeepEqual(a, b) {
		t.Fatalf("limit fields: %+v / %+v", g, w)
	}
}
