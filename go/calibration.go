package optimsmall

import "math"

// Curve selects a calibration curve. Parameter forms: Logistic4 p=[a,b,ln c,d] with f=d+(a-d)/(1+exp(b(ln x-ln c))); Logistic5 p=[a,b,ln c,d,g] with f=d+(a-d)/(1+exp(u))^g, g>0; MichaelisMenten p=[vmax,ln km] with f=vmax*x/(km+x).
type Curve int

// The calibration curves.
const (
	Logistic4 Curve = iota
	Logistic5
	MichaelisMenten
)

const curveMaxP = 5

// ParamCount returns the number of parameters of the curve: 4, 5 or 2 (0 for an unknown curve).
func (c Curve) ParamCount() int {
	switch c {
	case Logistic4:
		return 4
	case Logistic5:
		return 5
	case MichaelisMenten:
		return 2
	}
	return 0
}

func (c Curve) logistic() bool { return c != MichaelisMenten }

func ln[T Float](v T) T    { return T(math.Log(float64(v))) }
func expm1[T Float](v T) T { return T(math.Expm1(float64(v))) }
func log1p[T Float](v T) T { return T(math.Log1p(float64(v))) }
func curveInvalid(name, reason string) error {
	return &InvalidInputError{Name: name, Reason: reason}
}

func softplus[T Float](u T) (lnDen, sigma T) {
	if u > 0 {
		q := exp(-u)
		return u + log1p(q), 1 / (1 + q)
	}
	q := exp(u)
	return log1p(q), q / (1 + q)
}

type curveEval[T Float] struct{ f, dfdx T }

// above reports x > lo; it is false for NaN.
func above[T Float](x, lo T) bool { return x > lo }

// curveXOK reports whether x is in the domain of the curve; NaN is not.
func curveXOK[T Float](c Curve, x T) bool { return x > 0 || (!c.logistic() && x >= 0) }

// curveEvaluate returns the value and the x slope; the parameter derivatives go into g.
func curveEvaluate[T Float](c Curve, p []T, x T, g *[curveMaxP]T) (curveEval[T], bool) {
	*g = [curveMaxP]T{}
	if !curveXOK(c, x) {
		return curveEval[T]{}, false
	}
	switch {
	case c == MichaelisMenten && len(p) == 2:
		vmax, km := p[0], exp(p[1])
		den := km + x
		g[0] = x / den
		g[1] = -vmax * x * km / (den * den)
		return curveEval[T]{vmax * x / den, vmax * km / (den * den)}, true
	case c == Logistic4 && len(p) == 4:
		return curveLogistic(p[0], p[1], p[2], p[3], 1, x, g), true
	case c == Logistic5 && len(p) == 5 && p[4] > 0:
		return curveLogistic(p[0], p[1], p[2], p[3], p[4], x, g), true
	}
	return curveEval[T]{}, false
}

func curveLogistic[T Float](a, b, lc, d, gam, x T, g *[curveMaxP]T) curveEval[T] {
	lx := ln(x)
	u := b * (lx - lc)
	lnDen, sigma := softplus(u)
	s := exp(-gam * lnDen)
	span := a - d
	du := -span * gam * s * sigma
	g[0] = s
	g[1] = du * (lx - lc)
	g[2] = -du * b
	g[3] = -expm1(-gam * lnDen)
	g[4] = -span * s * lnDen
	return curveEval[T]{d + span*s, du * b / x}
}

func checkCurveParams[T Float](c Curve, p []T) error {
	if len(p) != c.ParamCount() || c.ParamCount() == 0 {
		return curveInvalid("p", "length must equal Curve.ParamCount")
	}
	for _, v := range p {
		if !isFinite(v) {
			return curveInvalid("p", "must be finite")
		}
	}
	if c.logistic() && !above(abs(p[1]), 0) {
		return curveInvalid("p", "the slope factor b must not be 0")
	}
	if c == Logistic5 && !above(p[4], 0) {
		return curveInvalid("p", "the asymmetry factor g must be above 0")
	}
	return nil
}

func checkCurveX[T Float](c Curve, x T) error {
	if isFinite(x) && (x > 0 || (!c.logistic() && x >= 0)) {
		return nil
	}
	return curveInvalid("x", "must be finite and above 0 (MichaelisMenten: 0 or more)")
}

// CurveValue returns the response of a calibration curve at concentration x (above 0; MichaelisMenten: 0 or more), in the units of the response parameters. InvalidInputError names p or x.
func CurveValue[T Float](c Curve, p []T, x T) (T, error) {
	if err := checkCurveParams(c, p); err != nil {
		return 0, err
	}
	if err := checkCurveX(c, x); err != nil {
		return 0, err
	}
	var g [curveMaxP]T
	e, ok := curveEvaluate(c, p, x, &g)
	if !ok {
		return 0, curveInvalid("p", "not valid")
	}
	return e.f, nil
}

// CurveGradient writes the derivatives of the curve with respect to each parameter (in the order of p) into grad and returns the value. InvalidInputError names p, x or grad (fewer than ParamCount entries).
func CurveGradient[T Float](c Curve, p []T, x T, grad []T) (T, error) {
	if err := checkCurveParams(c, p); err != nil {
		return 0, err
	}
	if err := checkCurveX(c, x); err != nil {
		return 0, err
	}
	n := c.ParamCount()
	if len(grad) < n {
		return 0, curveInvalid("grad", "must hold Curve.ParamCount entries")
	}
	var g [curveMaxP]T
	e, ok := curveEvaluate(c, p, x, &g)
	if !ok {
		return 0, curveInvalid("p", "not valid")
	}
	copy(grad[:n], g[:n])
	return e.f, nil
}

func checkCurveData[T Float](c Curve, x, y []T) error {
	if len(x) != len(y) {
		return curveInvalid("y", "must have the length of x")
	}
	if len(x) < c.ParamCount() || c.ParamCount() == 0 {
		return curveInvalid("x", "needs at least Curve.ParamCount points")
	}
	for _, v := range x {
		if err := checkCurveX(c, v); err != nil {
			return err
		}
	}
	for _, v := range y {
		if !isFinite(v) {
			return curveInvalid("y", "must be finite")
		}
	}
	return nil
}

type curveLine[T Float] struct{ n, sx, sy, sxx, sxy T }

func (l *curveLine[T]) add(x, y T) {
	l.n++
	l.sx += x
	l.sy += y
	l.sxx += x * x
	l.sxy += x * y
}

func (l *curveLine[T]) fit() (slope, icpt T, ok bool) {
	den := l.n*l.sxx - l.sx*l.sx
	if !above(l.n, 1) || !above(den, 0) {
		return 0, 0, false
	}
	slope = (l.n*l.sxy - l.sx*l.sy) / den
	icpt = (l.sy - slope*l.sx) / l.n
	return slope, icpt, isFinite(slope) && isFinite(icpt)
}

func curveNoCurve() error { return curveInvalid("y", "the data has no curve in it") }

// CurveStart writes start values for a fit, computed from the data, into p (at least ParamCount entries). Data with no curve in it (equal plateaus; all-zero MichaelisMenten responses) gives InvalidInputError named y.
func CurveStart[T Float](c Curve, x, y, p []T) error {
	if err := checkCurveData(c, x, y); err != nil {
		return err
	}
	if len(p) < c.ParamCount() {
		return curveInvalid("p", "must hold Curve.ParamCount entries")
	}
	if c.logistic() {
		return curveStartLogistic(x, y, p)
	}
	return curveStartMM(x, y, p)
}

func curveStartLogistic[T Float](x, y, p []T) error {
	lo, hi := 0, 0
	for i, v := range x {
		if v < x[lo] {
			lo = i
		}
		if v > x[hi] {
			hi = i
		}
	}
	a, d := y[lo], y[hi]
	span := a - d
	scale := fmax(abs(a), abs(d))
	if !above(abs(span), 16*epsilon[T]()*scale) {
		return curveNoCurve()
	}
	var line curveLine[T]
	var mean T
	for i, xi := range x {
		lx := ln(xi)
		mean += lx / fromLen[T](len(x))
		t := (y[i] - d) / span
		if t > 0 && t < 1 {
			line.add(lx, ln((1-t)/t))
		}
	}
	b, lc := T(1), mean
	if slope, icpt, ok := line.fit(); ok && slope > 0 {
		b, lc = slope, -icpt/slope
	}
	copy(p, []T{a, b, lc, d, 1})
	return nil
}

func curveStartMM[T Float](x, y, p []T) error {
	var line curveLine[T]
	var ymax, xmean T
	for i, xi := range x {
		yi := y[i]
		if xi > 0 && abs(yi) > 0 {
			line.add(1/xi, 1/yi)
		}
		if abs(yi) > abs(ymax) {
			ymax = yi
		}
		xmean += xi / fromLen[T](len(x))
	}
	if !above(abs(ymax), 0) {
		return curveNoCurve()
	}
	vmax, km := ymax+ymax, xmean
	if slope, icpt, ok := line.fit(); ok && abs(icpt) > 0 && slope/icpt > 0 {
		vmax, km = 1/icpt, slope/icpt
	}
	p[0], p[1] = vmax, ln(km)
	return nil
}

// CurveWorkLen returns the work length, in numbers of T, that CurveFit and CurveCovariance need for m points.
func CurveWorkLen(c Curve, m int) int {
	n := c.ParamCount()
	cov := m*n + n*n + n
	if w := LmWorkLen(m, n); w > cov {
		return w
	}
	return cov
}

func checkCurveWeights[T Float](weights []T, m int) error {
	bad := len(weights) != m
	for _, w := range weights {
		bad = bad || !isFinite(w) || w < 0
	}
	if bad {
		return curveInvalid("weights", "must have one finite nonnegative entry per point")
	}
	return nil
}

// CurveFit fits a calibration curve by weighted least squares (weights 1/s^2; ones for none). p holds the start values (see CurveStart) and receives the best parameters; the returned Minimum.Value is the cost, 1/2 sum w r^2. Nil options select the defaults. work needs CurveWorkLen entries. Errors: InvalidInputError, NonFiniteValueError, IterationLimitError.
func CurveFit[T Float](c Curve, x, y, weights, p []T, options *Options[T], work []T) (Minimum[T], error) {
	if err := checkCurveData(c, x, y); err != nil {
		return Minimum[T]{}, err
	}
	if err := checkCurveWeights(weights, len(x)); err != nil {
		return Minimum[T]{}, err
	}
	if len(p) != c.ParamCount() {
		return Minimum[T]{}, curveInvalid("p", "length must equal Curve.ParamCount")
	}
	n := c.ParamCount()
	nan := T(math.NaN())
	resid := func(q, r []T) {
		var g [curveMaxP]T
		for i, xi := range x {
			e, ok := curveEvaluate(c, q, xi, &g)
			if !ok {
				e.f = nan
			}
			r[i] = e.f - y[i]
		}
	}
	jac := func(q, j []T) {
		var g [curveMaxP]T
		for i, xi := range x {
			_, ok := curveEvaluate(c, q, xi, &g)
			for k := 0; k < n; k++ {
				if ok {
					j[i*n+k] = g[k]
				} else {
					j[i*n+k] = nan
				}
			}
		}
	}
	return LevenbergMarquardtWeighted(resid, jac, weights, p, len(x), options, work)
}

// CurveCovariance writes the n*n row-major covariance of the fitted parameters into cov, n=ParamCount. Pass the x and weights of the fit, the fitted p, the Minimum.Value as cost and work of CurveWorkLen entries. Needs len(x)>n. Errors: InvalidInputError, NotPositiveDefiniteError.
func CurveCovariance[T Float](c Curve, x, weights, p []T, cost T, cov, work []T) error {
	if err := checkCurveParams(c, p); err != nil {
		return err
	}
	if err := checkCurveWeights(weights, len(x)); err != nil {
		return err
	}
	m, n := len(x), c.ParamCount()
	if len(work) < m*n {
		return curveInvalid("work", "must hold CurveWorkLen entries")
	}
	jac, rest := work[:m*n], work[m*n:]
	var g [curveMaxP]T
	for i, xi := range x {
		if err := checkCurveX(c, xi); err != nil {
			return err
		}
		if _, ok := curveEvaluate(c, p, xi, &g); !ok {
			return curveInvalid("p", "not valid")
		}
		for k := 0; k < n; k++ {
			jac[i*n+k] = g[k] * sqrt(weights[i])
		}
	}
	return Covariance(jac, m, n, cost, cov, rest)
}

func checkCurveCov[T Float](c Curve, cov []T) error {
	n := c.ParamCount()
	if len(cov) < n*n {
		return curveInvalid("cov", "must hold n * n finite entries")
	}
	for _, v := range cov {
		if !isFinite(v) {
			return curveInvalid("cov", "must hold n * n finite entries")
		}
	}
	return nil
}

func curveQuad[T Float](cov []T, n int, v *[curveMaxP]T) T {
	var s T
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			s += v[i] * cov[i*n+j] * v[j]
		}
	}
	return fmax(s, 0)
}

// CurveValueU returns the response at x and its first-order standard uncertainty from the parameter covariance cov (n*n entries). The uncertainty is of the curve, not of a new reading.
func CurveValueU[T Float](c Curve, p, cov []T, x T) (value, sd T, err error) {
	if err = checkCurveParams(c, p); err != nil {
		return
	}
	if err = checkCurveX(c, x); err != nil {
		return
	}
	if err = checkCurveCov(c, cov); err != nil {
		return
	}
	var g [curveMaxP]T
	e, ok := curveEvaluate(c, p, x, &g)
	if !ok {
		return 0, 0, curveInvalid("p", "not valid")
	}
	return e.f, sqrt(curveQuad(cov, c.ParamCount(), &g)), nil
}

func curveInverseT[T Float](c Curve, p []T, t T) T {
	var lx T
	switch c {
	case MichaelisMenten:
		lx = p[1] + ln(t/(1-t))
	case Logistic4:
		lx = p[2] + ln((1-t)/t)/p[1]
	case Logistic5:
		lx = p[2] + ln(expm1(-ln(t)/p[4]))/p[1]
	}
	return exp(lx)
}

func curveNormalized[T Float](c Curve, p []T, y T) (T, error) {
	if err := checkCurveParams(c, p); err != nil {
		return 0, err
	}
	if !isFinite(y) {
		return 0, curveInvalid("y", "must be finite")
	}
	low, high := p[3%len(p)], p[0]
	if c == MichaelisMenten {
		low = 0
	}
	t := (y - low) / (high - low)
	if t > 0 && t < 1 {
		return t, nil
	}
	return 0, curveInvalid("y", "the signal is outside the two plateaus")
}

// CurveInverse returns the concentration that gives the signal y, in the concentration units of the fit. y must lie strictly between the plateaus (MichaelisMenten: 0 and vmax); otherwise InvalidInputError named y.
func CurveInverse[T Float](c Curve, p []T, y T) (T, error) {
	t, err := curveNormalized(c, p, y)
	if err != nil {
		return 0, err
	}
	return curveInverseT(c, p, t), nil
}

// CurveInverseU returns the concentration for the signal y and its first-order standard uncertainty from cov and sigmaY (the standard uncertainty of the signal, 0 or more, in response units). It is poor near a plateau.
func CurveInverseU[T Float](c Curve, p, cov []T, y, sigmaY T) (x, sd T, err error) {
	if x, err = CurveInverse(c, p, y); err != nil {
		return 0, 0, err
	}
	if err := checkCurveCov(c, cov); err != nil {
		return 0, 0, err
	}
	if !isFinite(sigmaY) || sigmaY < 0 {
		return 0, 0, curveInvalid("sigma_y", "must be finite and not negative")
	}
	var g [curveMaxP]T
	e, ok := curveEvaluate(c, p, x, &g)
	if !ok {
		return 0, 0, curveInvalid("p", "not valid")
	}
	if !above(abs(e.dfdx), 0) || !isFinite(e.dfdx) {
		return 0, 0, curveInvalid("y", "the curve is flat at this signal")
	}
	var dxdp [curveMaxP]T
	for i := range dxdp {
		dxdp[i] = -g[i] / e.dfdx
	}
	noise := sigmaY / e.dfdx
	return x, sqrt(curveQuad(cov, c.ParamCount(), &dxdp) + noise*noise), nil
}

// CurveHalfResponse returns the concentration at half response, halfway between the plateaus, in concentration units. InvalidInputError names p (also when the plateaus are equal).
func CurveHalfResponse[T Float](c Curve, p []T) (T, error) {
	if err := checkCurveParams(c, p); err != nil {
		return 0, err
	}
	if c.logistic() && !above(abs(p[0]-p[3]), 0) {
		return 0, curveInvalid("p", "the two plateaus must differ")
	}
	return curveInverseT(c, p, 0.5), nil
}

// CurveHalfResponseU returns the half-response concentration and its first-order standard uncertainty sd = x*sqrt(h^T cov h) from cov.
func CurveHalfResponseU[T Float](c Curve, p, cov []T) (x, sd T, err error) {
	if x, err = CurveHalfResponse(c, p); err != nil {
		return 0, 0, err
	}
	if err := checkCurveCov(c, cov); err != nil {
		return 0, 0, err
	}
	var h [curveMaxP]T
	switch c {
	case MichaelisMenten:
		h[1] = 1
	case Logistic4:
		h[2] = 1
	case Logistic5:
		b, gam := p[1], p[4]
		ln2 := ln(T(2))
		r := exp(ln2 / gam)
		h[1] = -ln(r-1) / (b * b)
		h[2] = 1
		h[4] = -r * ln2 / (gam * gam * (r - 1) * b)
	}
	return x, x * sqrt(curveQuad(cov, c.ParamCount(), &h)), nil
}
