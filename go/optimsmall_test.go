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
	check(t, err == nil, fmt.Sprint(err))
	check(t, strings.Contains(string(data), "\nversion = \""+Version+"\"\n"), "version differs from Cargo.toml")
	data, err = os.ReadFile("go.mod")
	check(t, err == nil, fmt.Sprint(err))
	if string(data) != "module github.com/ricemath/ricemath-optim-small-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected go.mod: %s", data)
	}
	if _, err = os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", fmt.Sprint(err))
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
		check(t, strings.HasSuffix(err.Error(), "best value "+tc.text), fmt.Sprint(err))
	}
	type real32 float32
	err := &IterationLimitError[real32]{Value: real32(0.1)}
	check(t, strings.HasSuffix(err.Error(), "best value 0.1"), fmt.Sprint(err))
	var typed *IterationLimitError[real32]
	check(t, errors.As(fmt.Errorf("wrapped: %w", err), &typed) && typed.Value == err.Value, "generic errors.As")
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Fields("function problem variant a b x0 xtol ftol max_evals extra index error o o_dec unit scale k x evals")
	for name, count := range map[string]int{"cases.tsv": 545, "cases_f32.tsv": 469} {
		table, err := fixture.Read("../tests/fixtures/" + name)
		check(t, err == nil, fmt.Sprint(err))
		if len(table.Rows) != count || !reflect.DeepEqual(table.Columns, columns) {
			t.Fatalf("%s: rows=%d columns=%v", name, len(table.Rows), table.Columns)
		}
		for i, column := range columns {
			check(t, table.Col(column) == i, column)
		}
		check(t, table.Col("absent") == -1, "missing column found")
	}
	for _, data := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# comment\n"} {
		path := filepath.Join(t.TempDir(), "bad.tsv")
		err := os.WriteFile(path, []byte(data), 0o600)
		check(t, err == nil, fmt.Sprint(err))
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted %q", data)
		}
	}
	_, err := fixture.Read(filepath.Join(t.TempDir(), "absent"))
	check(t, err != nil, "accepted missing file")
}

func TestFixtureNumbers(t *testing.T) {
	for _, tc := range []struct {
		field string
		value float64
		ok    bool
	}{
		{"-", 0, false},
		{"nan", math.NaN(), true},
		{"inf", math.Inf(1), true},
		{"-inf", math.Inf(-1), true},
		{"1.25", 1.25, true},
	} {
		value, ok, err := fixture.Float(tc.field)
		check(t, err == nil && ok == tc.ok && (value == tc.value || math.IsNaN(value) && math.IsNaN(tc.value)), tc.field)
	}
	_, _, err := fixture.Float("broken")
	check(t, err != nil, "invalid number")
	values, err := fixture.Floats("1.25;2.5", ";")
	check(t, err == nil && reflect.DeepEqual(values, []float64{1.25, 2.5}), "list values")
	values, err = fixture.Floats("-", ",")
	check(t, err == nil && len(values) == 0, "missing list")
	for _, field := range []string{"1,broken", "1,-"} {
		_, err := fixture.Floats(field, ",")
		check(t, err != nil, "invalid list")
	}
}

func check(t *testing.T, ok bool, message string) {
	t.Helper()
	if !ok {
		t.Fatal(message)
	}
}
