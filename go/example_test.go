package optimsmall_test

import (
	"errors"
	"fmt"
	"math"

	optimsmall "github.com/ricemath/ricemath-optim-small-rust/go"
)

func ExampleGolden() {
	// docs:start
	f := func(x float64) float64 { return (x - 2) * (x - 2) }
	options := optimsmall.Options[float64]{XtolAbs: 1e-8, XtolRel: 1e-8, FtolAbs: 0x1p-52, FtolRel: 0x1p-52, MaxIter: 10000, MaxEvals: 100000}
	result, err := optimsmall.Golden(f, 0, 5, &options)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("x = %.10g, value < 1e-12: %v, stop = %v\n", result.X, result.Value < 1e-12, result.Stop)
	// docs:end

	// Output:
	// x = 1.999999991, value < 1e-12: true, stop = Tolerance
}

func ExampleBracketMin() {
	f := func(x float64) float64 { return (x - 2) * (x - 2) }
	b, err := optimsmall.BracketMin(f, 0, 0.1, nil)
	fmt.Printf("err = %v, a = %.10g, b = %.10g, c = %.10g\n", err, b.A, b.B, b.C)
	// Output:
	// err = <nil>, a = 0.9472135955, b = 1.632623792, c = 2.741640786
}

func ExampleCholeskyFactor() {
	a := []float64{4, 2, 0.4, 2, 5, 1, 0.4, 1, 3}
	err := optimsmall.CholeskyFactor(a, 3)
	fmt.Printf("err = %v, l00 = %.10g, l11 = %.10g, l22 = %.10g\n", err, a[0], a[4], a[8])
	// Output:
	// err = <nil>, l00 = 2, l11 = 2, l22 = 1.673320053
}

func ExampleLmWorkLen() {
	fmt.Println("work length for m = 2, n = 2:", optimsmall.LmWorkLen(2, 2))
	// Output:
	// work length for m = 2, n = 2: 22
}

func Example_errors() {
	// docs:start
	f := func(x float64) float64 { return x * x }
	_, err := optimsmall.Golden(f, math.NaN(), 5, nil)
	var invalid *optimsmall.InvalidInputError
	fmt.Println(errors.Is(err, optimsmall.ErrInvalidInput), errors.As(err, &invalid))
	if invalid != nil {
		fmt.Printf("name = %s, text = %v\n", invalid.Name, err)
	}
	// docs:end

	// Output:
	// true true
	// name = a, text = invalid input a: must be finite
}
