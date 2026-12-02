package optimsmall

import "testing"

func TestBracketMinReplay(t *testing.T) {
	for _, r := range []replayReport{replayBracket(t, BracketMin[float64]), replayBracket(t, BracketMin[float32])} {
		t.Logf("BracketMin: %+v", r)
	}
}
