package optimsmall

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"
)

func nnlsNums(t *testing.T, s string) []float64 {
	t.Helper()
	parts := strings.Split(s, ",")
	out := make([]float64, 0, len(parts))
	for _, v := range parts {
		f, err := strconv.ParseFloat(v, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, f)
	}
	return out
}

func nnlsClose(got, want, rel, scale float64) bool {
	return math.Abs(got-want) <= rel*(math.Abs(want)+scale)
}

func nnlsScale(a []float64, m, n int, b []float64) float64 {
	n1, bm := 0.0, 1.0
	for j := 0; j < n; j++ {
		s := 0.0
		for i := 0; i < m; i++ {
			s += math.Abs(a[i*n+j])
		}
		n1 = math.Max(n1, s)
	}
	for _, v := range b {
		bm = math.Max(bm, math.Abs(v))
	}
	return n1 * bm
}

func nnlsDualOf(a []float64, m, n int, b, x []float64) []float64 {
	r := make([]float64, m)
	for i := range r {
		r[i] = b[i]
		for j := 0; j < n; j++ {
			r[i] -= a[i*n+j] * x[j]
		}
	}
	w := make([]float64, n)
	for j := range w {
		for i := 0; i < m; i++ {
			w[j] += a[i*n+j] * r[i]
		}
	}
	return w
}

func nnlsKKT(t *testing.T, a []float64, m, n int, b, x []float64) {
	t.Helper()
	w := nnlsDualOf(a, m, n, b, x)
	sc := nnlsScale(a, m, n, b)
	for j := 0; j < n; j++ {
		if x[j] < 0 || (x[j] == 0 && w[j] > 1e-9*sc) || (x[j] != 0 && math.Abs(w[j]) > 1e-9*sc) {
			t.Fatalf("conditions fail at %d: x %g w %g", j, x[j], w[j])
		}
	}
}

func nnlsRows(t *testing.T, kind string) [][]string {
	t.Helper()
	var rows [][]string
	for _, line := range strings.Split(string(repoFile(t, "tests/data/nnls.tsv")), "\n") {
		if strings.HasPrefix(line, kind+"\t") {
			rows = append(rows, strings.Split(line, "\t"))
		}
	}
	return rows
}

func TestNnlsReplay(t *testing.T) {
	rows := nnlsRows(t, "nnls")
	if len(rows) != 80 {
		t.Fatalf("%d rows", len(rows))
	}
	for _, f := range rows {
		m := mustAtoi(t, f[2])
		n := mustAtoi(t, f[3])
		a, b := nnlsNums(t, f[4]), nnlsNums(t, f[5])
		wx, ww := nnlsNums(t, f[7]), nnlsNums(t, f[8])
		wr := mustFloat(t, f[9])
		x := make([]float64, n)
		work := make([]float64, NnlsWorkLen(m, n))
		out, err := Nnls(a, m, n, b, x, work)
		if err != nil {
			t.Fatalf("%s: %v", f[1], err)
		}
		sc := nnlsScale(a, m, n, b)
		mx := 1.0
		for _, v := range wx {
			mx = math.Max(mx, math.Abs(v))
		}
		for j := 0; j < n; j++ {
			if !nnlsClose(x[j], wx[j], 1e-10, 1e-10*mx) {
				t.Errorf("%s x[%d] %g vs %g", f[1], j, x[j], wx[j])
			}
			if math.Abs(work[j]-ww[j]) > 1e-9*sc {
				t.Errorf("%s w[%d]", f[1], j)
			}
		}
		if math.Abs(out.ResidualNorm-wr) > 1e-10*wr+1e-13*sc {
			t.Errorf("%s residual %g vs %g", f[1], out.ResidualNorm, wr)
		}
		nnlsKKT(t, a, m, n, b, x)
	}
}

func TestNnlsRankDeficient(t *testing.T) {
	rows := nnlsRows(t, "rankdef")
	if len(rows) != 5 {
		t.Fatalf("%d rows", len(rows))
	}
	for _, f := range rows {
		a, b := nnlsNums(t, f[4]), nnlsNums(t, f[5])
		x := make([]float64, 3)
		_, err := Nnls(a, 3, 3, b, x, make([]float64, 64))
		var inv *InvalidInputError
		if err == nil {
			nnlsKKT(t, a, 3, 3, b, x)
		} else if !errors.As(err, &inv) || inv.Name != "a" {
			t.Fatalf("unexpected %v", err)
		}
	}
}

func TestBoundedLeastSquaresReplay(t *testing.T) {
	rows := nnlsRows(t, "bounded")
	if len(rows) != 3+9+27+81+243 {
		t.Fatalf("%d rows", len(rows))
	}
	for _, f := range rows {
		m := mustAtoi(t, f[2])
		n := mustAtoi(t, f[3])
		a, b := nnlsNums(t, f[4]), nnlsNums(t, f[5])
		lh := strings.Split(f[6], ";")
		lo, hi := nnlsNums(t, lh[0]), nnlsNums(t, lh[1])
		wx := nnlsNums(t, f[7])
		wr := mustFloat(t, f[9])
		x := make([]float64, n)
		work := make([]float64, NnlsWorkLen(m, n))
		out, err := BoundedLeastSquares(a, m, n, b, lo, hi, x, work)
		if err != nil {
			t.Fatalf("%s: %v", f[1], err)
		}
		sc := nnlsScale(a, m, n, b) + 10
		for j := 0; j < n; j++ {
			if x[j] < lo[j] || x[j] > hi[j] || math.Abs(x[j]-wx[j]) > 1e-9*(1+math.Abs(wx[j])) {
				t.Errorf("%s x[%d] %g vs %g", f[1], j, x[j], wx[j])
			}
			w := work[j]
			atLo, atHi := math.Abs(x[j]-lo[j]) <= 1e-12, math.Abs(x[j]-hi[j]) <= 1e-12
			switch {
			case atLo && !atHi:
				if w > 1e-9*sc {
					t.Errorf("%s lower w", f[1])
				}
			case atHi && !atLo:
				if w < -1e-9*sc {
					t.Errorf("%s upper w", f[1])
				}
			default:
				if math.Abs(w) > 1e-9*sc {
					t.Errorf("%s free w", f[1])
				}
			}
		}
		if !nnlsClose(out.ResidualNorm, wr, 1e-9, 1e-12) {
			t.Errorf("%s residual", f[1])
		}
	}
}

func TestNnlsSmallCases(t *testing.T) {
	a := []float64{1, 0, 1, 1, 1, 2}
	x := make([]float64, 2)
	work := make([]float64, 20)
	out, err := Nnls(a, 3, 2, []float64{4, 2, 1}, x, work)
	if err != nil || !nnlsClose(x[0], 7.0/3.0, 1e-14, 0) || x[1] != 0 {
		t.Fatalf("x %v err %v", x, err)
	}
	if !nnlsClose(work[1], -3, 1e-12, 0) || !nnlsClose(out.ResidualNorm, 2.160246899469287, 1e-13, 0) {
		t.Fatalf("dual %v residual %g", work[:2], out.ResidualNorm)
	}
	sigma := []float64{1, 2, 4}
	b := []float64{4, 2, 1}
	o1, err1 := NnlsWeighted(a, 3, 2, b, sigma, x, work)
	if err1 != nil {
		t.Fatal(err1)
	}
	a2 := make([]float64, 6)
	b2 := make([]float64, 3)
	for k := range a2 {
		a2[k] = a[k] / sigma[k/2]
	}
	for i := range b2 {
		b2[i] = b[i] / sigma[i]
	}
	y := make([]float64, 2)
	o2, err2 := Nnls(a2, 3, 2, b2, y, work)
	if err2 != nil {
		t.Fatal(err2)
	}
	if !nnlsClose(x[0], y[0], 1e-13, 0) || !nnlsClose(o1.ResidualNorm, o2.ResidualNorm, 1e-13, 0) {
		t.Fatalf("weighted %v vs %v", x, y)
	}
	inf := math.Inf(1)
	_, err = BoundedLeastSquares(a, 3, 2, b, []float64{-inf, -inf}, []float64{inf, inf}, x, work)
	if err != nil || !nnlsClose(x[0], 23.0/6.0, 1e-13, 0) || !nnlsClose(x[1], -1.5, 1e-13, 0) {
		t.Fatalf("bounded %v %v", x, err)
	}
	x32 := make([]float32, 2)
	if _, err := Nnls([]float32{1, 0, 1, 1, 1, 2}, 3, 2, []float32{4, 2, 1}, x32, make([]float32, 20)); err != nil || math.Abs(float64(x32[0])-7.0/3.0) > 1e-5 {
		t.Fatalf("float32 %v %v", x32, err)
	}
}

func TestNnlsCovarianceAndSum(t *testing.T) {
	a := []float64{1, 0, 0, 1, 1, 1}
	cov := []float64{9, 9, 9, 9}
	work := make([]float64, 40)
	if err := NnlsCovariance(a, 3, 2, []float64{1, 0}, 2, cov, work); err != nil {
		t.Fatal(err)
	}
	if !nnlsClose(cov[0], 1, 1e-14, 0) || cov[1] != 0 || cov[2] != 0 || cov[3] != 0 {
		t.Fatalf("cov %v", cov)
	}
	if err := NnlsCovariance(a, 3, 2, []float64{1, 1}, math.Sqrt(3), cov, work); err != nil {
		t.Fatal(err)
	}
	for k, w := range []float64{2, -1, -1, 2} {
		if !nnlsClose(cov[k], w, 1e-13, 0) {
			t.Fatalf("cov %v", cov)
		}
	}
	x := make([]float64, 2)
	if _, err := NnlsWithSumConstraint(a, 3, 2, []float64{0.9, 0.5, 1.2}, 1, x, work); err != nil {
		t.Fatal(err)
	}
	if math.Abs(x[0]+x[1]-1) >= 1e-6 || x[0] < 0 || x[1] < 0 || x[0] <= x[1] {
		t.Fatalf("sum %v", x)
	}
}

func TestNnlsInvalidInput(t *testing.T) {
	a := []float64{1, 0, 0, 1}
	b := []float64{1, 1}
	x := make([]float64, 2)
	work := make([]float64, 64)
	name := func(err error) string {
		var inv *InvalidInputError
		if !errors.As(err, &inv) || !errors.Is(err, ErrInvalidInput) {
			t.Fatalf("not InvalidInputError: %v", err)
		}
		return inv.Name
	}
	_, err := Nnls(a, 0, 2, b, x, work)
	if name(err) != "m" {
		t.Error("m")
	}
	_, err = Nnls(a, 2, 2, b, x, work[:5])
	if name(err) != "work" {
		t.Error("work")
	}
	_, err = Nnls([]float64{math.NaN(), 0, 0, 1}, 2, 2, b, x, work)
	if name(err) != "a" {
		t.Error("a")
	}
	_, err = NnlsWeighted(a, 2, 2, b, []float64{1, 0}, x, work)
	if name(err) != "sigma" {
		t.Error("sigma")
	}
	_, err = BoundedLeastSquares(a, 2, 2, b, []float64{0, 2}, []float64{1, 1}, x, work)
	if name(err) != "lower" {
		t.Error("lower")
	}
	_, err = NnlsWithSumConstraint(a, 2, 2, b, math.NaN(), x, work)
	if name(err) != "total" {
		t.Error("total")
	}
	err = NnlsCovariance(a, 2, 2, []float64{1, 1}, 1, make([]float64, 4), work)
	if name(err) != "m" {
		t.Error("cov m")
	}
}

func ExampleNnls() {
	a := []float64{1, 0, 1, 1, 1, 2}
	b := []float64{4, 2, 1}
	x := make([]float64, 2)
	work := make([]float64, NnlsWorkLen(3, 2))
	out, err := Nnls(a, 3, 2, b, x, work)
	fmt.Printf("x = %.4f %.4f, residual = %.4f, error = %v\n", x[0], x[1], out.ResidualNorm, err)
	// Output:
	// x = 2.3333 0.0000, residual = 2.1602, error = <nil>
}

func mustAtoi(t *testing.T, s string) int {
	t.Helper()
	v, err := strconv.Atoi(s)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func mustFloat(t *testing.T, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}
