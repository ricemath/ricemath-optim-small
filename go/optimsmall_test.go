package optimsmall

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-optim-small-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-optim-small-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected go.mod: %s", data)
	}
	if _, err = os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "a", Reason: "must be finite"}
	nonfinite := &NonFiniteValueError{Evaluations: 1}
	limit := &IterationLimitError[float64]{X: 1, Value: 0.5, Iterations: 3, Evaluations: 5}
	matrix := &NotPositiveDefiniteError{Column: 2}
	sentinels := []error{ErrInvalidInput, ErrNonFiniteValue, ErrIterationLimit, ErrNotPositiveDefinite}
	cases := []struct {
		err    error
		text   string
		target any
	}{
		{invalid, "invalid input a: must be finite", new(*InvalidInputError)},
		{nonfinite, "non-finite function value at the start (1 evaluations)", new(*NonFiniteValueError)},
		{limit, "limit reached after 3 iterations and 5 evaluations, best value 0.5", new(*IterationLimitError[float64])},
		{matrix, "matrix not positive definite at column 2", new(*NotPositiveDefiniteError)},
	}
	for i, tc := range cases {
		if tc.err.Error() != tc.text {
			t.Fatalf("got %q, want %q", tc.err, tc.text)
		}
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		for j, sentinel := range sentinels {
			if errors.Is(wrapped, sentinel) != (i == j) {
				t.Fatalf("sentinel %d for %v", j, wrapped)
			}
		}
		if !errors.As(wrapped, tc.target) || !reflect.DeepEqual(reflect.ValueOf(tc.target).Elem().Interface(), tc.err) {
			t.Fatalf("As lost fields: %v", wrapped)
		}
	}
}

func TestIterationValueFormatting(t *testing.T) {
	for _, tc := range []struct {
		value float64
		text  string
	}{
		{math.Inf(1), "inf"},
		{math.Inf(-1), "-inf"},
		{math.NaN(), "NaN"},
		{1e-9, "0.000000001"},
		{1e20, "100000000000000000000"},
		{math.Copysign(0, -1), "-0"},
	} {
		err := &IterationLimitError[float64]{Value: tc.value}
		if !strings.HasSuffix(err.Error(), "best value "+tc.text) {
			t.Fatal(err)
		}
	}
	type real32 float32
	err := &IterationLimitError[real32]{Value: real32(0.1)}
	if !strings.HasSuffix(err.Error(), "best value 0.1") {
		t.Fatal(err)
	}
	var typed *IterationLimitError[real32]
	if !errors.As(fmt.Errorf("wrapped: %w", err), &typed) || typed.Value != err.Value {
		t.Fatal("generic errors.As")
	}
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Fields("function problem variant a b x0 xtol ftol max_evals extra index error o o_dec unit scale k x evals")
	for name, count := range map[string]int{"cases.tsv": 545, "cases_f32.tsv": 469} {
		table, err := fixture.Read("../tests/fixtures/" + name)
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != count || !reflect.DeepEqual(table.Columns, columns) {
			t.Fatalf("%s: rows=%d columns=%v", name, len(table.Rows), table.Columns)
		}
		for i, column := range columns {
			if table.Col(column) != i {
				t.Fatal(column)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("missing column found")
		}
	}
	for _, data := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# comment\n"} {
		path := filepath.Join(t.TempDir(), "bad.tsv")
		if err := os.WriteFile(path, []byte(data), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted %q", data)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "absent")); err == nil {
		t.Fatal("accepted missing file")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "broken"} {
		value, ok, err := fixture.Float(field)
		switch field {
		case "-":
			if ok || err != nil {
				t.Fatal("missing value")
			}
		case "nan":
			if !ok || err != nil || !math.IsNaN(value) {
				t.Fatal("nan")
			}
		case "inf", "-inf":
			sign := 1
			if field == "-inf" {
				sign = -1
			}
			if !ok || err != nil || !math.IsInf(value, sign) {
				t.Fatal(field)
			}
		case "1.25":
			if !ok || err != nil || value != 1.25 {
				t.Fatal("finite value")
			}
		case "broken":
			if err == nil {
				t.Fatal("accepted invalid number")
			}
		}
	}
	values, err := fixture.Floats("1.25;2.5", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, 2.5}) {
		t.Fatalf("%v: %v", values, err)
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"1,broken", "1,-"} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatal("accepted invalid list")
		}
	}
}
