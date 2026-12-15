package main

import (
	"fmt"

	optimsmall "ricemath.com/optim-small"
)

func main() {
	f := func(x float64) float64 { return (x - 2) * (x - 2) }
	result, err := optimsmall.Golden(f, 0, 5, nil)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("x = %.4f, stop = %v\n", result.X, result.Stop)
}