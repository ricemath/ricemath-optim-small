package main

import (
	"errors"
	"fmt"
	"math"

	optimsmall "ricemath.com/optim-small"
)

func main() {
	f := func(x float64) float64 { return x * x }
	_, err := optimsmall.Golden(f, math.NaN(), 5, nil)
	var invalid *optimsmall.InvalidInputError
	fmt.Println(errors.Is(err, optimsmall.ErrInvalidInput), errors.As(err, &invalid))
	if invalid != nil {
		fmt.Printf("name = %s, text = %v\n", invalid.Name, err)
	}
}