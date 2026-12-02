package optimsmall

import (
	"math"
	"testing"
)

func TestOptionsDefaults(t *testing.T) {
	o := defaultOptions[float64]()
	if cbrt(27.0) != 3 || o.XtolAbs != math.Sqrt(0x1p-52) || o.FtolRel != 0x1p-52 || o.MaxIter != 10000 || o.MaxEvals != 100000 || o.XTolerance(-2) != 3*o.XtolAbs || o.FTolerance(1) != 2*o.FtolRel {
		t.Fatal(o)
	}
	if err := defaultOptions[float32]().Validate(); err != nil {
		t.Fatal(err)
	}
}

func TestGoldenReplay(t *testing.T) {
	r := replayScalar(t, "golden", Golden[float64])
	t.Logf("f64: %+v", r)
	if r.Rows != 49 || r.ErrorRows != 7 || r.XRows != 42 {
		t.Fatal(r)
	}
	s := replayScalar(t, "golden", Golden[float32])
	t.Logf("f32: %+v", s)
	if s.Rows != 35 || s.ErrorRows != 7 || s.XRows != 0 {
		t.Fatal(s)
	}
}
