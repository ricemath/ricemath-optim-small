package optimsmall

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"
)

type calRow struct {
	kind                              string
	curve                             Curve
	p, xs, ys, weights, cov, extra, e []float64
}

func calList(s string) []float64 {
	var out []float64
	for _, v := range strings.Split(s, ",") {
		if v == "" {
			continue
		}
		f, err := strconv.ParseFloat(v, 64)
		if err != nil {
			panic(err)
		}
		out = append(out, f)
	}
	return out
}

// calRows reads the shared reference rows of the repository in place.
func calRows(t *testing.T, kind string) []calRow {
	t.Helper()
	data := repoFile(t, "tests/data/calibration_curves.tsv")
	var rows []calRow
	for i, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "kind\t") {
			continue
		}
		c := strings.Split(line, "\t")
		if len(c) != 9 {
			t.Fatalf("line %d: %d columns", i+1, len(c))
		}
		if c[0] != kind {
			continue
		}
		curve := MichaelisMenten
		switch c[1] {
		case "logistic4":
			curve = Logistic4
		case "logistic5":
			curve = Logistic5
		}
		rows = append(rows, calRow{c[0], curve, calList(c[2]), calList(c[3]), calList(c[4]), calList(c[5]), calList(c[6]), calList(c[7]), calList(c[8])})
	}
	if len(rows) == 0 {
		t.Fatalf("no rows of kind %s", kind)
	}
	return rows
}

func calClose(t *testing.T, got, want, rel, floor float64, what string, r *calRow) {
	t.Helper()
	if math.Abs(got-want) > rel*math.Abs(want)+floor {
		t.Errorf("%s: %e vs %e in %s %v", what, got, want, r.kind, r.p)
	}
}

func TestCalibrationValueAndGradient(t *testing.T) {
	rows0 := calRows(t, "value")
	for ri := range rows0 {
		r := &rows0[ri]
		f, err := CurveValue(r.curve, r.p, r.xs[0])
		if err != nil {
			t.Fatal(err)
		}
		calClose(t, f, r.e[0], 1e-13, 1e-14, "value", r)
		g := make([]float64, len(r.p))
		f2, err := CurveGradient(r.curve, r.p, r.xs[0], g)
		if err != nil || f != f2 {
			t.Fatalf("gradient value %v %v %v", f, f2, err)
		}
		scale := 0.0
		for _, v := range r.e[1:] {
			scale = math.Max(scale, math.Abs(v))
		}
		for i, v := range g {
			calClose(t, v, r.e[1+i], 1e-11, 1e-13*scale, "gradient", r)
		}
	}
	rows1 := calRows(t, "value_u")
	for ri := range rows1 {
		r := &rows1[ri]
		f, sd, err := CurveValueU(r.curve, r.p, r.cov, r.xs[0])
		if err != nil {
			t.Fatal(err)
		}
		calClose(t, f, r.e[0], 1e-13, 1e-14, "value", r)
		calClose(t, sd, r.e[1], 1e-9, 1e-14, "sd", r)
	}
}

func TestCalibrationInverseAndHalf(t *testing.T) {
	rows2 := calRows(t, "inverse")
	for ri := range rows2 {
		r := &rows2[ri]
		x, err := CurveInverse(r.curve, r.p, r.ys[0])
		if err != nil {
			t.Fatal(err)
		}
		calClose(t, x, r.e[0], 1e-9, 0, "inverse", r)
	}
	rows3 := calRows(t, "inverse_u")
	for ri := range rows3 {
		r := &rows3[ri]
		x, sd, err := CurveInverseU(r.curve, r.p, r.cov, r.ys[0], r.extra[0])
		if err != nil {
			t.Fatal(err)
		}
		calClose(t, x, r.e[0], 1e-9, 0, "x", r)
		calClose(t, sd, r.e[1], 1e-7, 0, "sd", r)
	}
	rows4 := calRows(t, "half")
	for ri := range rows4 {
		r := &rows4[ri]
		x, err := CurveHalfResponse(r.curve, r.p)
		if err != nil {
			t.Fatal(err)
		}
		calClose(t, x, r.e[0], 1e-10, 0, "half", r)
	}
	rows5 := calRows(t, "half_u")
	for ri := range rows5 {
		r := &rows5[ri]
		x, sd, err := CurveHalfResponseU(r.curve, r.p, r.cov)
		if err != nil {
			t.Fatal(err)
		}
		calClose(t, x, r.e[0], 1e-10, 0, "half", r)
		calClose(t, sd, r.e[1], 1e-7, 0, "half sd", r)
	}
}

func calFit(t *testing.T, r *calRow, tolP, tolCov float64) {
	t.Helper()
	n, m := len(r.p), len(r.xs)
	p := make([]float64, n)
	if err := CurveStart(r.curve, r.xs, r.ys, p); err != nil {
		t.Fatal(err)
	}
	work := make([]float64, CurveWorkLen(r.curve, m))
	opt := Options[float64]{XtolAbs: 1e-13, XtolRel: 1e-13, FtolAbs: epsilon[float64](), FtolRel: epsilon[float64](), MaxIter: 2000, MaxEvals: 20000}
	fit, err := CurveFit(r.curve, r.xs, r.ys, r.weights, p, &opt, work)
	if err != nil {
		t.Fatal(err)
	}
	for i, v := range p {
		calClose(t, v, r.e[i], tolP, tolP, "parameter", r)
	}
	calClose(t, fit.Value, r.e[n], 1e-6, 1e-12, "cost", r)
	cov := make([]float64, n*n)
	if err := CurveCovariance(r.curve, r.xs, r.weights, p, fit.Value, cov, work); err != nil {
		t.Fatal(err)
	}
	scale := 0.0
	for _, v := range r.e[n+1:] {
		scale = math.Max(scale, math.Abs(v))
	}
	for i, v := range cov {
		calClose(t, v, r.e[n+1+i], tolCov, tolCov*scale+1e-14, "covariance", r)
	}
}

func TestCalibrationFit(t *testing.T) {
	rows6 := calRows(t, "fit_exact")
	for ri := range rows6 {
		r := &rows6[ri]
		calFit(t, r, 1e-6, 1e-3)
	}
	rows7 := calRows(t, "fit_noise")
	for ri := range rows7 {
		r := &rows7[ri]
		calFit(t, r, 1e-5, 1e-3)
	}
}

func TestCalibrationInvalidInput(t *testing.T) {
	p := []float64{0.1, 1.3, 0.7, 4.0}
	_, err := CurveInverse(Logistic4, p, 5.0)
	var bad *InvalidInputError
	if !errors.As(err, &bad) || bad.Name != "y" {
		t.Fatalf("signal above the plateau: %v", err)
	}
	if _, err := CurveValue(Logistic4, p, -1); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("negative x: %v", err)
	}
	if _, err := CurveValue(Logistic5, []float64{0, 1, 0, 1, -1}, 1); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("g <= 0: %v", err)
	}
	rows8 := calRows(t, "no_curve")
	for ri := range rows8 {
		r := &rows8[ri]
		pp := make([]float64, r.curve.ParamCount())
		if err := CurveStart(r.curve, r.xs, r.ys, pp); !errors.As(err, &bad) || bad.Name != "y" {
			t.Fatalf("no curve: %v", err)
		}
	}
}

func ExampleCurveInverse() {
	p := []float64{0.1, 1.3, 0.7, 4.0}
	y, err := CurveValue(Logistic4, p, 2.5)
	if err != nil {
		panic(err)
	}
	x, err := CurveInverse(Logistic4, p, y)
	if err != nil {
		panic(err)
	}
	_, err = CurveInverse(Logistic4, p, 5.0)
	fmt.Printf("x = %.6f, error = %v\n", x, err)
	// Output:
	// x = 2.500000, error = invalid input y: the signal is outside the two plateaus
}
