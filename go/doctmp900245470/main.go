package main

import (
	"fmt"

	optimsmall "ricemath.com/optim-small"
)

func main() {
	fmt.Println(optimsmall.LbfgsWorkLen(3, 5))
}