package optimsmall_test

import (
	"fmt"

	optimsmall "ricemath.com/optim-small"
)

func ExampleOdrFit() {
	x := []float64{0, 1, 2, 3, 4}
	y := []float64{1, 3, 5, 7, 9}
	sx := []float64{0.1, 0.1, 0.1, 0.1, 0.1}
	sy := []float64{0.2, 0.2, 0.2, 0.2, 0.2}
	data := &optimsmall.OdrData[float64]{N: 5, M: 1, Q: 1, X: x, Y: y, SigmaX: sx, SigmaY: sy}
	model := func(x, b, out []float64) { out[0] = b[0] + b[1]*x[0] }
	deriv := func(x, b, g, xd []float64) { g[0], g[1], xd[0] = 1, x[0], b[1] }
	beta := []float64{0, 1}
	out := optimsmall.OdrOut[float64]{Delta: make([]float64, 5), Cov: make([]float64, 4)}
	work := make([]float64, optimsmall.OdrWorkLen(5, 2, 1, 1))
	r, err := optimsmall.OdrFit(model, deriv, data, beta, out, nil, work)
	fmt.Printf("err = %v, b0 = %.4f, b1 = %.4f, S < 1e-9: %v, dof = %d\n", err, beta[0], beta[1], r.S < 1e-9, r.Dof)
	// Output:
	// err = <nil>, b0 = 1.0000, b1 = 2.0000, S < 1e-9: true, dof = 3
}

func ExampleOdrWorkLen() {
	fmt.Println(optimsmall.OdrWorkLen(10, 2, 1, 1))
	// Output:
	// 41
}
