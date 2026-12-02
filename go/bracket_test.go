package optimsmall

import "testing"

func TestBracketMinReplay(t *testing.T) {
	t.Logf("BracketMin f64/f32: %+v", []replayReport{replayBracket(t, BracketMin[float64]), replayBracket(t, BracketMin[float32])})
}
