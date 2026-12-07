//go:build cgo

package optimsmallcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_optim_small_capi.a -ldl -lpthread -lm
#include "ricemath_optimsmall.h"
extern double goScalar(double, void *);
extern double goObjective(double *, size_t, void *);
extern void goVector(double *, size_t, double *, size_t, void *);
extern void goJacobian(double *, size_t, double *, size_t, void *);
static double objective(const double *x, size_t n, void *ctx) { return goObjective((double *)x, n, ctx); }
static void vector(const double *x, size_t n, double *out, size_t m, void *ctx) { goVector((double *)x, n, out, m, ctx); }
static void jacobian(const double *x, size_t n, double *out, size_t m, void *ctx) { goJacobian((double *)x, n, out, m, ctx); }
static int32_t scalar_call(int kind, void *ctx, double a, double b, const rm_optimsmall_options *o, rm_optimsmall_scalar *out, rm_optimsmall_error_detail *d) {
 return kind == 0 ? rm_optimsmall_golden(goScalar, ctx, a, b, o, out, d) : rm_optimsmall_brent_min(goScalar, ctx, a, b, o, out, d);
}
static int32_t bracket_call(void *ctx, double a, double b, const rm_optimsmall_options *o, rm_optimsmall_bracket *out, rm_optimsmall_error_detail *d) { return rm_optimsmall_bracket_min(goScalar, ctx, a, b, o, out, d); }
static int32_t minimum_call(int kind, void *ctx, double *x, size_t n, size_t m, const rm_optimsmall_options *o, double *w, size_t wn, rm_optimsmall_minimum *out, rm_optimsmall_error_detail *d) {
 switch (kind) {
 case 0: return rm_optimsmall_nelder_mead(objective, ctx, x, n, o, w, wn, out, d);
 case 1: return rm_optimsmall_powell(objective, ctx, x, n, o, w, wn, out, d);
 case 2: return rm_optimsmall_levenberg_marquardt(vector, jacobian, ctx, x, n, m, o, w, wn, out, d);
 default: return rm_optimsmall_levenberg_marquardt_fd(vector, ctx, x, n, m, o, w, wn, out, d);
 }
}
static int32_t gradient_call(void *ctx, double *x, size_t n, double *g, size_t gn, uint32_t *e, rm_optimsmall_error_detail *d) { return rm_optimsmall_gradient_fd(objective, ctx, x, n, g, gn, e, d); }
static int32_t jacobian_call(void *ctx, double *x, size_t n, double *r, size_t rn, double *j, size_t jn, double *w, size_t wn, uint32_t *e, rm_optimsmall_error_detail *d) { return rm_optimsmall_jacobian_fd(vector, ctx, x, n, r, rn, j, jn, w, wn, e, d); }
*/
import "C"

import (
	"fmt"
	"math"
	"runtime/cgo"
	"unsafe"

	pure "github.com/ricemath/ricemath-optim-small-rust/go"
)

type callbacks struct {
	scalar             func(float64) float64
	objective          func([]float64) float64
	residual, jacobian func([]float64, []float64)
}

// Each synchronous call owns its handle; no Go pointer is stored in C.
func context(h *cgo.Handle) unsafe.Pointer { return unsafe.Pointer(h) }

func callback(ctx unsafe.Pointer) callbacks { 
	cb, ok := cgo.Handle(*(*uintptr)(ctx)).Value().(callbacks)
	if !ok {
		panic("optimsmallcgo: callback handle holds no callbacks")
	}
	return cb
}

//export goScalar
func goScalar(x C.double, ctx unsafe.Pointer) C.double {
	return C.double(callback(ctx).scalar(float64(x)))
}

//export goObjective
func goObjective(x *C.double, n C.size_t, ctx unsafe.Pointer) C.double {
	return C.double(callback(ctx).objective(view(x, n)))
}

//export goVector
func goVector(x *C.double, n C.size_t, out *C.double, m C.size_t, ctx unsafe.Pointer) {
	callback(ctx).residual(view(x, n), view(out, m))
}

//export goJacobian
func goJacobian(x *C.double, n C.size_t, out *C.double, m C.size_t, ctx unsafe.Pointer) {
	callback(ctx).jacobian(view(x, n), view(out, m))
}

// view borrows Rust-owned callback memory for the duration of the callback only.
func view(p *C.double, n C.size_t) []float64 {
	return unsafe.Slice((*float64)(unsafe.Pointer(p)), int(n))
}

// ptr borrows pointer-free Go memory for a synchronous C call; empty slices need a nonnull pointer.
func ptr(x []float64) *C.double {
	if len(x) == 0 {
		return new(C.double)
	}
	return (*C.double)(unsafe.Pointer(unsafe.SliceData(x)))
}

func coptions(o *pure.Options[float64]) *C.rm_optimsmall_options {
	if o == nil {
		var out C.rm_optimsmall_options
		C.rm_optimsmall_options_default(&out, nil)
		return &out
	}
	return &C.rm_optimsmall_options{xtol_abs: C.double(o.XtolAbs), xtol_rel: C.double(o.XtolRel), ftol_abs: C.double(o.FtolAbs), ftol_rel: C.double(o.FtolRel), gtol: C.double(o.Gtol), max_iter: C.uint32_t(o.MaxIter), max_evals: C.uint32_t(o.MaxEvals)}
}

func status(code C.int32_t, d *C.rm_optimsmall_error_detail, x, value float64, iterations, evaluations uint32) error {
	switch C.rm_optimsmall_error_kind(code) {
	case C.RM_OPTIMSMALL_OK:
		return nil
	case C.RM_OPTIMSMALL_INVALID_INPUT:
		return &pure.InvalidInputError{Name: C.GoString(&d.field[0]), Reason: C.GoString(&d.reason[0])}
	case C.RM_OPTIMSMALL_NON_FINITE_VALUE:
		return &pure.NonFiniteValueError{Evaluations: uint32(d.found)}
	case C.RM_OPTIMSMALL_ITERATION_LIMIT:
		return &pure.IterationLimitError[float64]{X: x, Value: value, Iterations: iterations, Evaluations: evaluations}
	case C.RM_OPTIMSMALL_NOT_POSITIVE_DEFINITE:
		return &pure.NotPositiveDefiniteError{Column: int(d.index)}
	default:
		return fmt.Errorf("optimsmall C status %d: %s", int32(code), C.GoString(&d.reason[0]))
	}
}

func scalar(kind C.int, f func(float64) float64, a, b float64, o *pure.Options[float64]) (pure.Scalar[float64], error) {
	h := cgo.NewHandle(callbacks{scalar: f})
	defer h.Delete()
	var out C.rm_optimsmall_scalar
	var d C.rm_optimsmall_error_detail
	code := C.scalar_call(kind, context(&h), C.double(a), C.double(b), coptions(o), &out, &d)
	err := status(code, &d, float64(out.x), float64(out.value), uint32(out.iterations), uint32(out.evaluations))
	if err != nil {
		return pure.Scalar[float64]{}, err
	}
	return pure.Scalar[float64]{X: float64(out.x), Value: float64(out.value), Bracket: [2]float64{float64(out.lo), float64(out.hi)}, Iterations: uint32(out.iterations), Evaluations: uint32(out.evaluations), Stop: pure.Stop(out.stop)}, nil
}

// Golden minimizes f by golden-section search through Rust.
func Golden(f func(float64) float64, a, b float64, o *pure.Options[float64]) (pure.Scalar[float64], error) {
	return scalar(0, f, a, b, o)
}

// BrentMin minimizes f by Brents method through Rust.
func BrentMin(f func(float64) float64, a, b float64, o *pure.Options[float64]) (pure.Scalar[float64], error) {
	return scalar(1, f, a, b, o)
}

// BracketMin finds a downhill bracket through Rust.
func BracketMin(f func(float64) float64, a, b float64, o *pure.Options[float64]) (pure.Bracket[float64], error) {
	h := cgo.NewHandle(callbacks{scalar: f})
	defer h.Delete()
	var out C.rm_optimsmall_bracket
	var d C.rm_optimsmall_error_detail
	code := C.bracket_call(context(&h), C.double(a), C.double(b), coptions(o), &out, &d)
	err := status(code, &d, float64(out.b), float64(out.fb), 0, uint32(out.evaluations))
	if err != nil {
		return pure.Bracket[float64]{}, err
	}
	return pure.Bracket[float64]{A: float64(out.a), B: float64(out.b), C: float64(out.c), Fa: float64(out.fa), Fb: float64(out.fb), Fc: float64(out.fc), Evaluations: uint32(out.evaluations)}, nil
}

// CholeskyFactor factors a row-major matrix in place through Rust.
func CholeskyFactor(a []float64, n int) error {
	var d C.rm_optimsmall_error_detail
	code := C.rm_optimsmall_cholesky_factor(ptr(a), C.size_t(len(a)), C.size_t(n), &d)
	return status(code, &d, 0, 0, 0, 0)
}

// CholeskySolve solves using a lower triangular factor through Rust.
func CholeskySolve(l []float64, n int, b []float64) error {
	var d C.rm_optimsmall_error_detail
	code := C.rm_optimsmall_cholesky_solve(ptr(l), C.size_t(len(l)), C.size_t(n), ptr(b), C.size_t(len(b)), &d)
	return status(code, &d, 0, 0, 0, 0)
}

// Covariance computes the scaled inverse normal matrix through Rust.
func Covariance(jac []float64, m, n int, cost float64, cov, work []float64) error {
	var d C.rm_optimsmall_error_detail
	code := C.rm_optimsmall_covariance(ptr(jac), C.size_t(len(jac)), C.size_t(m), C.size_t(n), C.double(cost), ptr(cov), C.size_t(len(cov)), ptr(work), C.size_t(len(work)), &d)
	return status(code, &d, 0, 0, 0, 0)
}

// GradientFd computes central finite differences through Rust.
func GradientFd(f func([]float64) float64, x, g []float64) (uint32, error) {
	h := cgo.NewHandle(callbacks{objective: f})
	defer h.Delete()
	var e C.uint32_t
	var d C.rm_optimsmall_error_detail
	code := C.gradient_call(context(&h), ptr(x), C.size_t(len(x)), ptr(g), C.size_t(len(g)), &e, &d)
	return uint32(e), status(code, &d, 0, 0, 0, 0)
}

// JacobianFd computes a forward-difference Jacobian through Rust.
func JacobianFd(f func([]float64, []float64), x, r0, jac, work []float64) (uint32, error) {
	h := cgo.NewHandle(callbacks{residual: f})
	defer h.Delete()
	var e C.uint32_t
	var d C.rm_optimsmall_error_detail
	code := C.jacobian_call(context(&h), ptr(x), C.size_t(len(x)), ptr(r0), C.size_t(len(r0)), ptr(jac), C.size_t(len(jac)), ptr(work), C.size_t(len(work)), &e, &d)
	return uint32(e), status(code, &d, 0, 0, 0, 0)
}

func minimum(kind C.int, cb callbacks, x []float64, m int, o *pure.Options[float64], work []float64) (pure.Minimum[float64], error) {
	h := cgo.NewHandle(cb)
	defer h.Delete()
	var out C.rm_optimsmall_minimum
	var d C.rm_optimsmall_error_detail
	code := C.minimum_call(kind, context(&h), ptr(x), C.size_t(len(x)), C.size_t(m), coptions(o), ptr(work), C.size_t(len(work)), &out, &d)
	err := status(code, &d, math.NaN(), float64(out.value), uint32(out.iterations), uint32(out.evaluations))
	if err != nil {
		return pure.Minimum[float64]{}, err
	}
	return pure.Minimum[float64]{Value: float64(out.value), Iterations: uint32(out.iterations), Evaluations: uint32(out.evaluations), Jacobians: uint32(out.jacobians), Stop: pure.Stop(out.stop)}, nil
}

// NelderMead minimizes an objective through Rust, leaving the best point in x.
func NelderMead(f func([]float64) float64, x []float64, o *pure.Options[float64], work []float64) (pure.Minimum[float64], error) {
	return minimum(0, callbacks{objective: f}, x, 0, o, work)
}

// Powell minimizes an objective through Rust, leaving the best point in x.
func Powell(f func([]float64) float64, x []float64, o *pure.Options[float64], work []float64) (pure.Minimum[float64], error) {
	return minimum(1, callbacks{objective: f}, x, 0, o, work)
}

// LevenbergMarquardt fits residuals with a caller Jacobian through Rust.
func LevenbergMarquardt(r, j func([]float64, []float64), x []float64, m int, o *pure.Options[float64], work []float64) (pure.Minimum[float64], error) {
	if j == nil {
		return LevenbergMarquardtFd(r, x, m, o, work)
	}
	return minimum(2, callbacks{residual: r, jacobian: j}, x, m, o, work)
}

// LevenbergMarquardtFd fits residuals with a finite-difference Jacobian through Rust.
func LevenbergMarquardtFd(r func([]float64, []float64), x []float64, m int, o *pure.Options[float64], work []float64) (pure.Minimum[float64], error) {
	return minimum(3, callbacks{residual: r}, x, m, o, work)
}

// NelderMeadWorkLen returns the Rust workspace length.
func NelderMeadWorkLen(n int) int { return int(C.rm_optimsmall_nelder_mead_work_len(C.size_t(n))) }

// PowellWorkLen returns the Rust workspace length.
func PowellWorkLen(n int) int { return int(C.rm_optimsmall_powell_work_len(C.size_t(n))) }

// LmWorkLen returns the Rust workspace length.
func LmWorkLen(m, n int) int { return int(C.rm_optimsmall_lm_work_len(C.size_t(m), C.size_t(n))) }
