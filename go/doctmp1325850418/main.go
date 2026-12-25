package main

import (
	"fmt"

	optimsmall "ricemath.com/optim-small"
)

func main() {
	f := func(x []float64) float64 { return (x[0]-1)*(x[0]-1) + (x[1]+2)*(x[1]+2) }
	x := []float64{0, 0}
	o := optimsmall.Options[float64]{XtolAbs: 1e-12, XtolRel: 1e-12, FtolAbs: 1e-14, FtolRel: 1e-14, Gtol: 1e-6, MaxIter: 1000, MaxEvals: 10000}
	work := make([]float64, optimsmall.BfgsFdWorkLen(len(x)))
	m, err := optimsmall.BfgsFd(f, x, &o, work)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("x = %.3f %.3f, stop = %d\n", x[0], x[1], int(m.Stop))
}