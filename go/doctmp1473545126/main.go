package main

import (
	"errors"
	"fmt"
	"math"

	optimsmall "ricemath.com/optim-small"
)

var (
	_ = errors.New
	_ = math.Pi
)

func ex0() {
	f := func(x float64) float64 { return (x - 2) * (x - 2) }
	r, err := optimsmall.Golden(f, 0, 5, nil)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("x = %.4f, stop = %d\n", r.X, int(r.Stop))
}

func ex1() {
	f := func(x float64) float64 { return (x - 2) * (x - 2) }
	b, err := optimsmall.BracketMin(f, 0, 0.1, nil)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("a = %.4f, b = %.4f, c = %.4f\n", b.A, b.B, b.C)
}

func ex2() {
	f := func(x float64) float64 { return (x - 1) * (x - 1) }
	r, err := optimsmall.BrentMin(f, -3, 3, nil)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("x = %.4f, stop = %d\n", r.X, int(r.Stop))
}

func ex3() {
	f := func(x []float64) float64 { return (x[0]-1)*(x[0]-1) + (x[1]+2)*(x[1]+2) }
	x := []float64{0, 0}
	work := make([]float64, optimsmall.NelderMeadWorkLen(len(x)))
	m, err := optimsmall.NelderMead(f, x, nil, work)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("x = %.3f %.3f, stop = %d\n", x[0], x[1], int(m.Stop))
}

func ex4() {
	f := func(x []float64) float64 { return (x[0]-1)*(x[0]-1) + (x[1]+2)*(x[1]+2) }
	x := []float64{2, -0.5}
	lower := []float64{1.5, -1}
	upper := []float64{3, 0}
	work := make([]float64, optimsmall.NelderMeadWorkLen(len(x)))
	m, err := optimsmall.NelderMeadBounded(f, x, lower, upper, nil, work)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("x = %.2f %.2f, stop = %d\n", x[0], x[1], int(m.Stop))
}

func ex5() {
	fmt.Println("work length =", optimsmall.NelderMeadWorkLen(2))
}

func ex6() {
	f := func(x []float64) float64 { return (x[0]-1)*(x[0]-1) + (x[1]+2)*(x[1]+2) }
	x := []float64{0, 0}
	work := make([]float64, optimsmall.PowellWorkLen(len(x)))
	m, err := optimsmall.Powell(f, x, nil, work)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("x = %.3f %.3f, stop = %d\n", x[0], x[1], int(m.Stop))
}

func ex7() {
	f := func(x []float64) float64 { return (x[0]-1)*(x[0]-1) + (x[1]+2)*(x[1]+2) }
	x := []float64{0.25, 0}
	lower := []float64{0, -3}
	upper := []float64{0.5, 3}
	work := make([]float64, optimsmall.PowellWorkLen(len(x)))
	m, err := optimsmall.PowellBounded(f, x, lower, upper, nil, work)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("x = %.2f %.2f, stop = %d\n", x[0], x[1], int(m.Stop))
}

func ex8() {
	fmt.Println("work length =", optimsmall.PowellWorkLen(2))
}

func ex9() {
	t := []float64{0, 1, 2, 3}
	y := []float64{1, 3, 5, 7}
	residual := func(p, r []float64) {
		for i := range t {
			r[i] = p[0]*t[i] + p[1] - y[i]
		}
	}
	jacobian := func(p, j []float64) {
		for i := range t {
			j[2*i], j[2*i+1] = t[i], 1
		}
	}
	p := []float64{0, 0}
	work := make([]float64, optimsmall.LmWorkLen(4, 2))
	m, err := optimsmall.LevenbergMarquardt(residual, jacobian, p, 4, nil, work)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("slope = %.4f, offset = %.4f, cost < 1e-12: %v\n", p[0], p[1], m.Value < 1e-12)
}

func ex10() {
	t := []float64{0, 1, 2, 3}
	y := []float64{1, 3, 5, 7}
	residual := func(p, r []float64) {
		for i := range t {
			r[i] = p[0]*t[i] + p[1] - y[i]
		}
	}
	p := []float64{0, 0}
	work := make([]float64, optimsmall.LmWorkLen(4, 2))
	m, err := optimsmall.LevenbergMarquardtFd(residual, p, 4, nil, work)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("slope = %.4f, offset = %.4f, cost < 1e-12: %v\n", p[0], p[1], m.Value < 1e-12)
}

func ex11() {
	t := []float64{0, 1, 2, 3}
	y := []float64{1, 3, 5, 7}
	residual := func(p, r []float64) {
		for i := range t {
			r[i] = p[0]*t[i] + p[1] - y[i]
		}
	}
	jacobian := func(p, j []float64) {
		for i := range t {
			j[2*i], j[2*i+1] = t[i], 1
		}
	}
	weights := []float64{1, 1, 1, 0.5}
	p := []float64{0, 0}
	work := make([]float64, optimsmall.LmWorkLen(4, 2))
	m, err := optimsmall.LevenbergMarquardtWeighted(residual, jacobian, weights, p, 4, nil, work)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("slope = %.4f, offset = %.4f, cost < 1e-12: %v\n", p[0], p[1], m.Value < 1e-12)
}

func ex12() {
	t := []float64{0, 1, 2, 3}
	y := []float64{1, 3, 5, 7}
	residual := func(p, r []float64) {
		for i := range t {
			r[i] = p[0]*t[i] + p[1] - y[i]
		}
	}
	jacobian := func(p, j []float64) {
		for i := range t {
			j[2*i], j[2*i+1] = t[i], 1
		}
	}
	p := []float64{0, 0}
	work := make([]float64, optimsmall.LmRobustWorkLen(4, 2))
	m, err := optimsmall.LevenbergMarquardtRobust(residual, jacobian, optimsmall.LossHuber, 1, p, 4, nil, work)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("slope = %.4f, offset = %.4f, cost < 1e-12: %v\n", p[0], p[1], m.Value < 1e-12)
}

func ex13() {
	fmt.Println("work length =", optimsmall.LmWorkLen(4, 2))
}

func ex14() {
	fmt.Println("work length =", optimsmall.LmRobustWorkLen(4, 2))
}

func ex15() {
	jac := []float64{0, 1, 1, 1, 2, 1, 3, 1}
	cov := make([]float64, 4)
	work := make([]float64, 6)
	err := optimsmall.Covariance(jac, 4, 2, 0.1, cov, work)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("cov = %.4f %.4f %.4f\n", cov[0], cov[1], cov[3])
}

func ex16() {
	jac := []float64{0, 1, 1, 1, 2, 1, 3, 1}
	cov := make([]float64, 4)
	work := make([]float64, 6)
	err := optimsmall.CovarianceUnscaled(jac, 4, 2, cov, work)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("cov = %.4f %.4f %.4f\n", cov[0], cov[1], cov[3])
}

func ex17() {
	cov := []float64{0.02, -0.03, -0.03, 0.07}
	se := make([]float64, 2)
	err := optimsmall.StandardErrors(cov, 2, se)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("se = %.4f %.4f\n", se[0], se[1])
}

func ex18() {
	cov := []float64{0.02, -0.03, -0.03, 0.07}
	corr := make([]float64, 4)
	err := optimsmall.Correlation(cov, 2, corr)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("corr = %.4f %.4f\n", corr[0], corr[1])
}

func ex19() {
	f := func(x []float64) float64 { return x[0]*x[0] + 3*x[1] }
	x := []float64{1, 2}
	g := make([]float64, 2)
	n, err := optimsmall.GradientFd(f, x, g)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("g = %.3f %.3f, evaluations = %d\n", g[0], g[1], n)
}

func ex20() {
	f := func(x []float64) float64 { return x[0]*x[0] + 3*x[1] }
	x := []float64{1, 2}
	g := make([]float64, 2)
	n, err := optimsmall.GradientRichardson(f, x, g)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("g = %.3f %.3f, evaluations = %d\n", g[0], g[1], n)
}

func ex21() {
	f := func(x float64) float64 { return x * x * x }
	d, n, err := optimsmall.DerivativeRichardson(f, 2)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("derivative = %.4f, evaluations = %d\n", d, n)
}

func ex22() {
	f := func(x, r []float64) { r[0], r[1] = x[0]*x[0]+x[1], x[0]*x[1] }
	x := []float64{1, 2}
	r0 := []float64{3, 2}
	jac := make([]float64, 4)
	work := make([]float64, 2)
	n, err := optimsmall.JacobianFd(f, x, r0, jac, work)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("jac = %.3f %.3f %.3f %.3f, evaluations = %d\n", jac[0], jac[1], jac[2], jac[3], n)
}

func ex23() {
	f := func(x []float64) float64 { return x[0]*x[0] + x[0]*x[1] + x[1]*x[1] }
	x := []float64{1, 2}
	h := make([]float64, 4)
	n, err := optimsmall.HessianFd(f, x, h)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("h = %.2f %.2f %.2f %.2f, evaluations = %d\n", h[0], h[1], h[2], h[3], n)
}

func ex24() {
	a := []float64{4, 2, 2, 3}
	if err := optimsmall.CholeskyFactor(a, 2); err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("l = %.4f %.4f %.4f\n", a[0], a[2], a[3])
}

func ex25() {
	a := []float64{4, 2, 2, 3}
	if err := optimsmall.CholeskyFactor(a, 2); err != nil {
		fmt.Println("error:", err)
		return
	}
	b := []float64{2, 1}
	if err := optimsmall.CholeskySolve(a, 2, b); err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("b = %.4f %.4f\n", b[0], b[1])
}

func ex26() {
	a := []float64{4, 2, 2, 3}
	if err := optimsmall.CholeskyFactor(a, 2); err != nil {
		fmt.Println("error:", err)
		return
	}
	v, err := optimsmall.CholeskyLogdet(a, 2)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("logdet = %.4f\n", v)
}

func ex27() {
	a := []float64{4, 2, 2, 3}
	if err := optimsmall.CholeskyFactor(a, 2); err != nil {
		fmt.Println("error:", err)
		return
	}
	out := make([]float64, 4)
	if err := optimsmall.CholeskyInverse(a, 2, out); err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("inverse = %.4f %.4f %.4f\n", out[0], out[1], out[3])
}

func ex28() {
	a := []float64{4, 2, 2, 3}
	if err := optimsmall.CholeskyFactor(a, 2); err != nil {
		fmt.Println("error:", err)
		return
	}
	v := []float64{1, 0}
	if err := optimsmall.CholeskyRank1Update(a, 2, v); err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("l = %.4f %.4f %.4f\n", a[0], a[2], a[3])
}

func main() {
	fmt.Println("=== 0")
	ex0()
	fmt.Println("=== 1")
	ex1()
	fmt.Println("=== 2")
	ex2()
	fmt.Println("=== 3")
	ex3()
	fmt.Println("=== 4")
	ex4()
	fmt.Println("=== 5")
	ex5()
	fmt.Println("=== 6")
	ex6()
	fmt.Println("=== 7")
	ex7()
	fmt.Println("=== 8")
	ex8()
	fmt.Println("=== 9")
	ex9()
	fmt.Println("=== 10")
	ex10()
	fmt.Println("=== 11")
	ex11()
	fmt.Println("=== 12")
	ex12()
	fmt.Println("=== 13")
	ex13()
	fmt.Println("=== 14")
	ex14()
	fmt.Println("=== 15")
	ex15()
	fmt.Println("=== 16")
	ex16()
	fmt.Println("=== 17")
	ex17()
	fmt.Println("=== 18")
	ex18()
	fmt.Println("=== 19")
	ex19()
	fmt.Println("=== 20")
	ex20()
	fmt.Println("=== 21")
	ex21()
	fmt.Println("=== 22")
	ex22()
	fmt.Println("=== 23")
	ex23()
	fmt.Println("=== 24")
	ex24()
	fmt.Println("=== 25")
	ex25()
	fmt.Println("=== 26")
	ex26()
	fmt.Println("=== 27")
	ex27()
	fmt.Println("=== 28")
	ex28()
}
