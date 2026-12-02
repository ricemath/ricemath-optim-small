package optimsmall

import "testing"

func TestBrentMinReplay(t *testing.T) {
	a, b := replayScalar(t, "brent_min", BrentMin[float64]), replayScalar(t, "brent_min", BrentMin[float32])
	t.Logf("BrentMin f64: %+v; f32: %+v", a, b)
}
