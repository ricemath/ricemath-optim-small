package optimsmall

import (
	"errors"
	"fmt"
	"math"
	"os/exec"
	"strings"
	"testing"
)

func TestOptionsDefaults(t *testing.T) {
	o := defaultOptions[float64]()
	if cbrt(27.0) != 3 || o.XtolAbs != math.Sqrt(0x1p-52) || o.FtolRel != 0x1p-52 || o.MaxIter != 10000 || o.MaxEvals != 100000 || o.XTolerance(-2) != 3*o.XtolAbs || o.FTolerance(1) != 2*o.FtolRel {
		t.Fatal(o)
	}
	check(t, defaultOptions[float32]().Validate() == nil, "float32 defaults")
}

func TestOptionsValidate(t *testing.T) {
	names := []string{"xtol_abs", "xtol_rel", "ftol_abs", "ftol_rel", "gtol", "max_iter", "max_evals"}
	for i, name := range names {
		for _, bad := range []float64{-1, math.NaN(), math.Inf(1)} {
			o := defaultOptions[float64]()
			fields := []*float64{&o.XtolAbs, &o.XtolRel, &o.FtolAbs, &o.FtolRel, &o.Gtol}
			switch i {
			case 5:
				o.MaxIter = 0
			case 6:
				o.MaxEvals = 0
			default:
				for j, field := range fields {
					if i == j {
						*field = bad
					}
				}
			}
			var e *InvalidInputError
			reason := "must be finite and at least 0"
			if i >= 5 {
				reason = "must be at least 1"
			}
			if !errors.As(o.Validate(), &e) || e.Name != name || e.Reason != reason {
				t.Fatalf("%s: %v", name, o.Validate())
			}
		}
	}
	o := Options[float64]{MaxIter: 1, MaxEvals: 1}
	check(t, o.Validate() == nil, "zero tolerances")
	o.XtolAbs, o.XtolRel, o.MaxIter = -1, math.NaN(), 0
	var e *InvalidInputError
	check(t, errors.As(o.Validate(), &e) && e.Name == "xtol_abs", fmt.Sprint(e))
}

func TestReplayProblemsAndFloatHelpers(t *testing.T) {
	t.Logf("problems f64: %+v", replayProblems[float64](t))
	t.Logf("problems f32: %+v", replayProblems[float32](t))
	type named32 float32
	if !is32[named32]() || is32[float64]() || fromU32[float32](16777217) != 16777216 || toF64(float32(.5)) != .5 || fromLen[float64](7) != 7 {
		t.Fatal("type/conversion helpers")
	}
	if abs(math.Copysign(0, -1)) != 0 || math.Signbit(abs(math.Copysign(0, -1))) || sqrt(float32(9)) != 3 || cbrt(float32(-8)) != -2 || exp(float32(0)) != 1 || cos(float32(0)) != 1 {
		t.Fatal("math helpers")
	}
	if fmin(math.NaN(), 1) != 1 || fmax(math.NaN(), 1) != 1 || !isNaN(fmin(1, math.NaN())) || !isNaN(fmax(1, math.NaN())) {
		t.Fatal("NaN comparison rule")
	}
}

func TestScalarNonFiniteValuesCountAsInfinity(t *testing.T) {
	check(t, value(1.5) == 1.5, "finite value changed")
	for _, v := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		if !math.IsInf(value(v), 1) || !math.IsInf(float64(value(float32(v))), 1) {
			t.Fatal(v)
		}
	}
}

func TestStop(t *testing.T) {
	for i, want := range []string{"Tolerance", "Gradient", "SmallStep", "NoProgress"} {
		check(t, Stop(i).String() == want, fmt.Sprint(i))
	}
	check(t, Stop(-1).String() == "Unknown" && Stop(4).String() == "Unknown", "invalid stop")
}

func TestGoldenIntervalOrderAndEvaluationCount(t *testing.T) {
	f := func(x float64) float64 { return exp(x) - 2*x }
	up, err := Golden(f, -1, 2, nil)
	check(t, err == nil, fmt.Sprint(err))
	down, err := Golden(f, 2, -1, nil)
	if err != nil || up != down || up.Evaluations != up.Iterations+2 || up.Stop != StopTolerance || math.Abs(up.X-math.Ln2) >= 1e-7 {
		t.Fatalf("%+v %+v %v", up, down, err)
	}
}

func TestGoldenEdgeMinimumAndNaNValues(t *testing.T) {
	s, err := Golden(func(x float32) float32 { return x }, 1, 3, nil)
	if err != nil || s.X <= 1 || s.X-1 >= 1e-3 {
		t.Fatalf("%+v %v", s, err)
	}
	r, err := Golden(func(x float64) float64 {
		if x > 2.5 {
			return math.NaN()
		}
		return (x - 1) * (x - 1)
	}, 0, 3, nil)
	if err != nil || math.Abs(r.X-1) >= 1e-7 {
		t.Fatalf("%+v %v", r, err)
	}
}

func TestGoldenEvaluationLimitGivesTheBestPoint(t *testing.T) {
	for _, iterations := range []bool{false, true} {
		o := defaultOptions[float64]()
		if iterations {
			o.MaxIter = 4
		} else {
			o.MaxEvals = 6
		}
		calls, best := uint32(0), math.Inf(1)
		_, err := Golden(func(x float64) float64 { calls++; v := (x - 2) * (x - 2); best = math.Min(best, v); return v }, 0, 5, &o)
		var e *IterationLimitError[float64]
		if !errors.As(err, &e) || e.Evaluations != 6 || calls != 6 || e.Iterations != 4 || math.Abs(e.X-2) >= 1 || e.Value != best || e.Value != (e.X-2)*(e.X-2) {
			t.Fatalf("%+v calls=%d best=%g", err, calls, best)
		}
	}
}

func TestGoldenFindsTheVertexOfAParabola(t *testing.T) {
	s, err := Golden(func(x float64) float64 { return (x - 1) * (x - 1) }, 3, -2, nil)
	if err != nil || math.Abs(s.X-1) >= 1e-7 || s.Stop != StopTolerance || s.Evaluations != s.Iterations+2 || s.Bracket[0] > s.X || s.X > s.Bracket[1] {
		t.Fatalf("%+v %v", s, err)
	}
}

func TestGoldenInputErrors(t *testing.T) {
	for _, c := range []struct {
		a, b         float32
		name, reason string
	}{
		{float32(math.NaN()), float32(math.NaN()), "a", "must be finite"},
		{0, float32(math.Inf(1)), "b", "must be finite"},
		{1, 1, "b", "must differ from a"},
	} {
		_, err := Golden(func(x float32) float32 { t.Fatal("evaluated invalid input"); return x }, c.a, c.b, nil)
		var e *InvalidInputError
		if !errors.As(err, &e) || e.Name != c.name || e.Reason != c.reason {
			t.Fatal(err)
		}
	}
	_, err := Golden(func(float32) float32 { return float32(math.NaN()) }, 0, 1, nil)
	var e *NonFiniteValueError
	check(t, errors.As(err, &e) && e.Evaluations == 2, fmt.Sprint(err))
	o := defaultOptions[float64]()
	o.MaxIter = 0
	_, err = Golden(func(x float64) float64 { t.Fatal("invalid options evaluated"); return x }, 0, 1, &o)
	check(t, errorMatches("InvalidInput:max_iter", err), fmt.Sprint(err))
}

func TestGoldenZeroToleranceEndsWithoutProgress(t *testing.T) {
	for _, target := range []float64{0.5, 0, 1} {
		o := defaultOptions[float64]()
		o.XtolAbs, o.XtolRel = 0, 0
		s, err := Golden(func(x float64) float64 { return (x - target) * (x - target) }, 0, 1, &o)
		if err != nil || s.Stop != StopNoProgress || math.Abs(s.X-target) >= 1e-7 || s.Evaluations != s.Iterations+1 {
			t.Fatalf("%+v %v", s, err)
		}
	}
}

type replayErrors []string

func (e *replayErrors) Errorf(format string, args ...any) {
	*e = append(*e, fmt.Sprintf(format, args...))
}

func TestGoldenReplayRejectsPerturbation(t *testing.T) {
	for _, factor := range []float64{1 + 0x1p-40, 1 + 1e-6} {
		var diagnostics replayErrors
		r := replayScalar(&diagnostics, "golden", func(f func(float64) float64, a, b float64, o *Options[float64]) (Scalar[float64], error) {
			s, err := Golden(f, a, b, o)
			s.Value *= factor
			return s, err
		})
		if r.Rows != 49 || len(diagnostics) != 1 || !strings.HasPrefix(diagnostics[0], "failed rows") {
			t.Fatalf("mutation %g: %+v %v", factor, r, diagnostics)
		}
		t.Logf("mutation factor %.17g rejected: %s", factor, strings.Split(diagnostics[0], "\n")[0])
	}
	var diagnostics replayErrors
	replay[float64](&diagnostics, "absent", func(replayCase) (replayOutcome[float64], error) {
		t.Fatal("called without rows")
		return replayOutcome[float64]{}, nil
	})
	check(t, len(diagnostics) == 1 && strings.Contains(diagnostics[0], "no rows"), fmt.Sprint(diagnostics))
}

func TestReplayAdaptersRejectInvalidResults(t *testing.T) {
	var bracket, minimum, slice replayErrors
	replayBracket(&bracket, func(func(float64) float64, float64, float64, *Options[float64]) (Bracket[float64], error) {
		return Bracket[float64]{Fb: 1}, nil
	})
	replayMinimum(&minimum, "nelder_mead", func(int) int { return 0 }, func(func([]float64) float64, []float64, []float64, *Options[float64]) (Minimum[float64], error) {
		return Minimum[float64]{}, nil
	})
	replaySlice(&slice, "golden", func(c replayCase) replayCase { return c }, func(replayCase) ([]float64, error) { return nil, nil })
	for _, diagnostics := range []replayErrors{bracket, minimum, slice} {
		if len(diagnostics) != 1 || !strings.HasPrefix(diagnostics[0], "failed rows") {
			t.Fatal(diagnostics)
		}
	}
}

func TestOptionsGivenDocumentationWhenCheckedThenMatchRust(t *testing.T) {
	repoPath(t, "tools/lint/check_fn_docs.py")
	sections := "/// # Usage\n/// # Examples\n/// # See also\n"
	cases := []struct {
		name, source string
		ok           bool
		wants        []string
	}{
		{"given_missing_sections_when_checked_then_report_file_line_and_sections", "pub fn missing() {}\n", false, []string{"<stdin>:1", "# Usage", "# Examples", "# See also"}},
		{"given_result_return_when_errors_missing_then_reject", sections + "pub fn f<T>(x: T)\n -> core::result::Result<T, ()> { Ok(x) }", false, []string{"# Errors"}},
		{"given_documented_functions_when_checked_then_accept", sections + "#[must_use]\npub const fn size(n: usize) -> usize { n }\n" + sections + "/// # Errors\n#[cfg(\n feature = \"std\"\n)]\npub fn f<T: Fn() -> Result<(), ()>>(callback: T) -> Result<(), ()>\nwhere T: Copy { callback() }\n" + sections + "pub fn callback(f: impl Fn() -> Result<(), ()>) {}", true, nil},
		{"given_comment_and_string_lookalikes_when_checked_then_ignore", "// pub fn comment() {}\n/* pub fn block() {} /* nested */ */\nconst TEXT: &str = r###\"pub fn raw() {}\"###;\nconst OTHER: &str = \"pub fn quoted() {}\";\npub(crate) fn private() {}\nfn helper() {}", true, nil},
		{"given_example_headings_when_not_sections_then_reject", "/// Example:\n/// ```rust\n" + sections + "/// ```\npub fn missing() {}", false, nil},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			cmd := exec.Command("python3", "-I", "tools/lint/check_fn_docs.py", "--stdin")
			cmd.Dir = ".."
			cmd.Stdin = strings.NewReader(c.source)
			out, err := cmd.CombinedOutput()
			if (err == nil) != c.ok {
				t.Fatalf("%v: %s", err, out)
			}
			for _, want := range c.wants {
				if !strings.Contains(string(out), want) {
					t.Fatalf("missing %s: %s", want, out)
				}
			}
		})
	}
	t.Run("given_crate_when_checked_then_accept", func(t *testing.T) {
		cmd := exec.Command("python3", "-I", "tools/lint/check_fn_docs.py")
		cmd.Dir = ".."
		if out, err := cmd.CombinedOutput(); err != nil {
			t.Fatalf("%v: %s", err, out)
		}
		t.Logf("documented Golden replay: %+v", replayScalar(t, "golden", Golden[float64]))
	})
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
