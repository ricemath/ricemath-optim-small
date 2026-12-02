package optimsmall

import "testing"

func TestBrentMinReplay(t *testing.T) {
	t.Logf("BrentMin f64/f32: %+v", []replayReport{replayScalar(t, "brent_min", BrentMin[float64]), replayScalar(t, "brent_min", BrentMin[float32])})
}
