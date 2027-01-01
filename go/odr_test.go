package optimsmall

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

// odrCase reads the reference file of the Rust tests in place; the first case york fills the gaps.
func odrCase(t *testing.T, name string) map[string][]float64 {
	t.Helper()
	raw := repoFile(t, "tests/data/odr.tsv")
	out := map[string][]float64{}
	for _, base := range []string{"york", name} {
		for _, l := range strings.Split(string(raw), "\n") {
			c := strings.Split(l, "\t")
			if strings.HasPrefix(l, "#") || len(c) != 3 || c[0] != base || c[1] == "field" {
				continue
			}
			var vs []float64
			for _, s := range strings.Split(c[2], ",") {
				v, err := strconv.ParseFloat(s, 64)
				if err != nil {
					continue
				}
				vs = append(vs, v)
			}
			out[c[1]] = vs
		}
	}
	return out
}

func odrTight() *Options[float64] {
	return &Options[float64]{XtolAbs: 1e-14, XtolRel: 1e-14, FtolAbs: 0, FtolRel: 1e-15, MaxIter: 10000, MaxEvals: 100000}
}

func odrClose(t *testing.T, a, b, rel float64) {
	t.Helper()
	if math.Abs(a-b) > rel*math.Max(math.Abs(b), 1e-300) {
		t.Fatalf("%v vs %v (rel %v)", a, b, rel)
	}
}

func odrLine(x, b, o []float64) { o[0] = b[0] + b[1]*x[0] }
func odrLineD(x, b, g, xd []float64) {
	g[0], g[1], xd[0] = 1, x[0], b[1]
}

func odrYork(f map[string][]float64) *OdrData[float64] {
	return &OdrData[float64]{N: len(f["x"]), M: 1, Q: 1, X: f["x"], Y: f["y"], SigmaX: f["sx"], SigmaY: f["sy"]}
}

func TestOdrFitYorkMatchesReference(t *testing.T) {
	f := odrCase(t, "york")
	for _, fd := range []bool{false, true} {
		d := odrYork(f)
		beta := append([]float64(nil), f["start"]...)
		out := OdrOut[float64]{make([]float64, d.N), make([]float64, 4)}
		work := make([]float64, OdrWorkLen(d.N, 2, 1, 1))
		var r OdrOutcome[float64]
		var err error
		rel := 1e-9
		if fd {
			rel = 1e-6
			r, err = OdrFitFd(odrLine, d, beta, out, odrTight(), work)
		} else {
			r, err = OdrFit(odrLine, odrLineD, d, beta, out, odrTight(), work)
		}
		if err != nil {
			t.Fatal(err)
		}
		odrClose(t, beta[0], f["beta"][0], rel)
		odrClose(t, beta[1], f["beta"][1], rel)
		odrClose(t, r.S, f["s"][0], rel)
		if r.Dof != 8 {
			t.Fatalf("dof %d", r.Dof)
		}
	}
}

func TestOdrFitExponentialMatchesReference(t *testing.T) {
	f := odrCase(t, "expo")
	d := odrYork(f)
	beta := append([]float64(nil), f["start"]...)
	out := OdrOut[float64]{make([]float64, d.N), make([]float64, 4)}
	model := func(x, b, o []float64) { o[0] = b[0] * math.Exp(b[1]*x[0]) }
	deriv := func(x, b, g, xd []float64) {
		e := math.Exp(b[1] * x[0])
		g[0], g[1], xd[0] = e, b[0]*x[0]*e, b[0]*b[1]*e
	}
	r, err := OdrFit(model, deriv, d, beta, out, odrTight(), make([]float64, OdrWorkLen(d.N, 2, 1, 1)))
	if err != nil {
		t.Fatal(err)
	}
	odrClose(t, beta[0], f["beta"][0], 1e-7)
	odrClose(t, beta[1], f["beta"][1], 1e-7)
	odrClose(t, r.S, f["s"][0], 1e-7)
	for i, e := range f["delta"] {
		if math.Abs(out.Delta[i]-e) > 1e-7 {
			t.Fatalf("delta %d: %v %v", i, out.Delta[i], e)
		}
	}
}

func TestOdrFitImplicitCircleMatchesReference(t *testing.T) {
	f := odrCase(t, "circle")
	n := len(f["x"]) / 2
	d := &OdrData[float64]{N: n, M: 2, Q: 1, X: f["x"], SigmaX: f["sx"]}
	model := func(x, b, o []float64) {
		o[0] = (x[0]-b[0])*(x[0]-b[0]) + (x[1]-b[1])*(x[1]-b[1]) - b[2]*b[2]
	}
	deriv := func(x, b, g, xd []float64) {
		g[0], g[1], g[2] = -2*(x[0]-b[0]), -2*(x[1]-b[1]), -2*b[2]
		xd[0], xd[1] = 2*(x[0]-b[0]), 2*(x[1]-b[1])
	}
	beta := append([]float64(nil), f["start"]...)
	out := OdrOut[float64]{make([]float64, 2*n), make([]float64, 9)}
	r, err := OdrFitImplicit(model, deriv, d, beta, out, odrTight(), make([]float64, OdrWorkLen(n, 3, 2, 1)))
	if err != nil {
		t.Fatal(err)
	}
	for k := range beta {
		if math.Abs(beta[k]-f["beta"][k]) > 1e-6*math.Max(math.Abs(f["beta"][k]), 1) {
			t.Fatalf("%v", beta)
		}
	}
	odrClose(t, r.S, f["s"][0], 1e-6)
	if r.Dof != n-3 {
		t.Fatalf("dof %d", r.Dof)
	}
}

func TestOdrFitCovAndFixed(t *testing.T) {
	f := odrCase(t, "york")
	d := odrYork(f)
	cov := make([]float64, d.N*4)
	for i := 0; i < d.N; i++ {
		cov[i*4], cov[i*4+3] = f["sx"][i]*f["sx"][i], f["sy"][i]*f["sy"][i]
	}
	dc := &OdrDataCov[float64]{N: d.N, M: 1, Q: 1, X: f["x"], Y: f["y"], Cov: cov}
	beta := append([]float64(nil), f["start"]...)
	out := OdrOut[float64]{make([]float64, d.N), make([]float64, 4)}
	work := make([]float64, OdrWorkLen(d.N, 2, 1, 1))
	r, err := OdrFitCov(odrLine, odrLineD, dc, beta, out, odrTight(), work)
	if err != nil {
		t.Fatal(err)
	}
	odrClose(t, r.S, f["s"][0], 1e-9)
	beta = []float64{f["start"][0], f["start"][1]}
	lim := &OdrLimits[float64]{Fixed: []bool{false, true}}
	r, err = OdrFixed(odrLine, odrLineD, d, lim, beta, out, odrTight(), work)
	if err != nil || beta[1] != f["start"][1] || r.Dof != 9 {
		t.Fatalf("%v %v %v", err, beta, r)
	}
}

func TestOdrInvalidInput(t *testing.T) {
	f := odrCase(t, "york")
	d := odrYork(f)
	d.SigmaX = d.SigmaX[:3]
	beta := []float64{1, 1}
	out := OdrOut[float64]{make([]float64, d.N), make([]float64, 4)}
	_, err := OdrFit(odrLine, odrLineD, d, beta, out, odrTight(), make([]float64, 100))
	var bad *InvalidInputError
	if !errors.As(err, &bad) || bad.Name != "sigma_x" {
		t.Fatalf("%v", err)
	}
	d = odrYork(f)
	_, err = OdrFit(odrLine, odrLineD, d, beta, out, odrTight(), make([]float64, 3))
	if !errors.As(err, &bad) || bad.Name != "work" {
		t.Fatalf("%v", err)
	}
	if OdrWorkLen(10, 2, 1, 1) != 41 {
		t.Fatal("work length")
	}
}

// Given reference data, when a built-in model runs, then the fit matches the oracle.
func TestOdrFitModelReference(t *testing.T) {
	for _, c := range []struct {
		name  string
		model uint32
	}{{"york", 0}, {"york", 1}, {"expo", 2}, {"circle", 4}} {
		f := odrCase(t, c.name)
		d := odrYork(f)
		if c.model == 4 {
			d.M = 2
			d.N /= 2
		}
		beta := append([]float64(nil), f["start"]...)
		out := OdrOut[float64]{make([]float64, d.N*d.M), make([]float64, len(beta)*len(beta))}
		r, err := OdrFitModel(c.model, d, beta, out, odrTight(), make([]float64, OdrWorkLen(d.N, len(beta), d.M, 1)))
		if err != nil {
			t.Fatal(err)
		}
		odrClose(t, r.S, f["s"][0], 1e-6)
		for i, v := range beta {
			if math.Abs(v-f["beta"][i]) > 1e-6*math.Max(1, math.Abs(v)) {
				t.Fatalf("model %d beta %v", c.model, beta)
			}
		}
	}
}

// Given invalid model codes or parameter counts, when dispatched, then inputs stay unchanged.
func TestOdrFitModelInvalid(t *testing.T) {
	f := odrCase(t, "york")
	for _, c := range []struct {
		model uint32
		p     int
		field string
	}{{5, 2, "model"}, {0, 1, "beta"}, {1, 7, "beta"}, {2, 3, "beta"}, {3, 1, "beta"}, {4, 2, "beta"}} {
		beta := make([]float64, c.p)
		_, err := OdrFitModel(c.model, odrYork(f), beta, OdrOut[float64]{}, nil, nil)
		var bad *InvalidInputError
		if !errors.As(err, &bad) || bad.Name != c.field {
			t.Fatalf("%+v: %v", c, err)
		}
		for _, v := range beta {
			if v != 0 {
				t.Fatal("changed beta")
			}
		}
	}
}

// Given a power law, when evaluated and differentiated, then analytic values agree.
func TestOdrModelPower(t *testing.T) {
	x, b := []float64{2}, []float64{3, 2}
	o, g, xd := make([]float64, 1), make([]float64, 2), make([]float64, 1)
	odrModelValue(3, x, b, o)
	odrModelDeriv(3, x, b, g, xd)
	if o[0] != 12 || g[0] != 4 || g[1] != 12*math.Log(2) || xd[0] != 12 {
		t.Fatalf("%v %v %v", o, g, xd)
	}
	f := odrCase(t, "york")
	d := odrYork(f)
	for i := range d.X {
		d.X[i] = math.Abs(d.X[i]) + 1
	}
	d.Y = append([]float64(nil), d.X...)
	beta := []float64{1, 1}
	out := OdrOut[float64]{make([]float64, d.N), make([]float64, 4)}
	r, err := OdrFitModel(3, d, beta, out, odrTight(), make([]float64, OdrWorkLen(d.N, 2, 1, 1)))
	if err != nil || r.S != 0 {
		t.Fatalf("power law exact fit: %v %v", r, err)
	}
}

// Given float32 York data, when the line runs, then the reference fit is recovered.
func TestOdrFitModelFloat32(t *testing.T) {
	f := odrCase(t, "york")
	cv := func(v []float64) []float32 {
		a := make([]float32, len(v))
		for i := range v {
			a[i] = float32(v[i])
		}
		return a
	}
	d := &OdrData[float32]{N: len(f["x"]), X: cv(f["x"]), Y: cv(f["y"]), SigmaX: cv(f["sx"]), SigmaY: cv(f["sy"])}
	beta := cv(f["start"])
	out := OdrOut[float32]{make([]float32, d.N), make([]float32, 4)}
	r, err := OdrFitModel(0, d, beta, out, nil, make([]float32, OdrWorkLen(d.N, 2, 1, 1)))
	if err != nil {
		t.Fatal(err)
	}
	odrClose(t, float64(r.S), f["s"][0], 1e-4)
	for i, v := range beta {
		odrClose(t, float64(v), f["beta"][i], 1e-3)
	}
}
