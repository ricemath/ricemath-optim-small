//go:build cgo

package optimsmallcgo

import (
 "errors"
 "math"
 "reflect"
 "strconv"
 "strings"
 "sync"
 "testing"

 pure "github.com/ricemath/ricemath-optim-small-rust/go"
 "github.com/ricemath/ricemath-optim-small-rust/go/internal/fixture"
)

func identity(x float64) float64 { return x }
func scalarProblem(name string, x float64) float64 {
	switch name {
	case "parabola":
		d := x - identity(2)
		return d * d
	case "cosine":
		return math.Cos(x)
	case "exp_lin":
		return math.Exp(x) - float64(identity(2)*x)
	case "recip":
		return x + identity(1)/x
	case "offset":
		d := x - identity(0.3)
		return identity(1000) + float64(d*d)
	case "far":
		d := x - identity(1000.25)
		return d * d
	case "edge":
		return x
	default:
		return float64(math.NaN())
	}
}

// Fixture problem constants, not reference outputs, copied from common/problems.rs.
var (
	expY         = [...]float64{2.05, 1.18, .75, .43, .29, .15, .10, .06}
	quadY        = [...]float64{1.1, 1.9, 3.2, 4.8, 7.1, 9.9}
	circlePoints = [...][2]float64{{4, 2.1}, {3.1, 4.2}, {1, 5}, {-1.9, 2.9}, {-2.1, .8}, {1.2, -1}}
)

func vectorProblem(name string, x []float64) float64 {
	c := identity
	sq := func(v float64) float64 { return v * v }
	switch name {
	case "sphere3":
		return float64(sq(x[0]-c(1))+sq(x[1]+c(2))) + sq(x[2]-c(.5))
	case "rosenbrock":
		return float64(c(100)*sq(x[1]-float64(x[0]*x[0]))) + sq(c(1)-x[0])
	case "beale":
		y := x[1]
		a, b, d := c(1.5)-x[0]+float64(x[0]*y), c(2.25)-x[0]+float64(x[0]*float64(y*y)), c(2.625)-x[0]+float64(x[0]*float64(float64(y*y)*y))
		return float64(sq(a)+sq(b)) + sq(d)
	case "booth":
		return float64(sq(x[0]+float64(c(2)*x[1])-c(7))) + sq(float64(c(2)*x[0])+x[1]-c(5))
	case "ellipse4":
		s := float64(0)
		for i, w := range [...]float64{1, 10, 100, 1000} {
			s += float64(c(w) * sq(x[i]-c([...]float64{1, -1, 2, .5}[i])))
		}
		return s
	case "far2":
		return float64(sq(x[0]-c(100.5))) + float64(c(2)*sq(x[1]+c(50.25)))
	case "offset2":
		return c(100) + float64(sq(x[0]-c(.5))+sq(x[1]-c(.25)))
	default:
		return float64(math.NaN())
	}
}

func residualProblem(name string, x, r []float64) {
	c := identity
	for k := range r {
		t := float64(k)
		switch name {
		case "rosen_ls":
			if k == 0 {
				r[k] = c(10) * (x[1] - float64(x[0]*x[0]))
			} else {
				r[k] = c(1) - x[0]
			}
		case "exp_fit":
			r[k] = float64(x[0]*math.Exp(float64(x[1]*t))) - c(expY[k])
		case "quad_fit":
			r[k] = x[0] + float64(t*(x[1]+float64(t*x[2]))) - c(quadY[k])
		case "circle":
			dx, dy := c(circlePoints[k][0])-x[0], c(circlePoints[k][1])-x[1]
			r[k] = math.Sqrt(float64(dx*dx)+float64(dy*dy)) - x[2]
		default:
			r[k] = float64(math.NaN())
		}
	}
}

func jacobianProblem(name string, x, j []float64) {
	c := identity
	for k := 0; k < len(j)/len(x); k++ {
		row, t := j[k*len(x):(k+1)*len(x)], float64(k)
		switch name {
		case "rosen_ls":
			if k == 0 {
				copy(row, []float64{-c(20) * x[0], c(10)})
			} else {
				copy(row, []float64{-c(1), 0})
			}
		case "exp_fit":
			e := math.Exp(float64(x[1] * t))
			copy(row, []float64{e, float64(x[0]*t) * e})
		case "quad_fit":
			copy(row, []float64{c(1), t, t * t})
		case "circle":
			dx, dy := c(circlePoints[k][0])-x[0], c(circlePoints[k][1])-x[1]
			d := math.Sqrt(float64(dx*dx) + float64(dy*dy))
			copy(row, []float64{-dx / d, -dy / d, -c(1)})
		default:
			for i := range row {
				row[i] = float64(math.NaN())
			}
		}
	}
}

func numbers(text string) []float64 {
	fields, err := fixture.Floats(text, ",")
	if err != nil {
		panic(err)
	}
	result := make([]float64, len(fields))
	for i, v := range fields {
		result[i] = identity(v)
	}
	return result
}

