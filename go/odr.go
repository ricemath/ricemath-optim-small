package optimsmall

import "math"

// Curve fits with errors in x and in y (orthogonal distance regression), translated from the
// Rust module odr. Matrices are row-major. model(x, beta, out) writes q values; deriv(x, beta, g, xd)
// writes G = df/dbeta (q by p) and X = df/dx (q by m) at the true point x + delta.

const (
	odrMaxP  = 32
	odrMaxM  = 8
	odrMaxQ  = 8
	odrInner = 50
)

// OdrData holds n points with m x values and q y values each, row-major, with standard deviations
// (0 is allowed). Units are those of x and y. The implicit fit ignores Y and SigmaY.
type OdrData[T Float] struct {
	N, M, Q              int
	X, Y, SigmaX, SigmaY []T
}

// OdrDataCov holds the data of a fit with one symmetric covariance matrix of side m+q per point, in the order [Sxx Sxy; Sxy' Syy].
type OdrDataCov[T Float] struct {
	N, M, Q   int
	X, Y, Cov []T
}

// OdrLimits holds optional fixed flags, lower bounds and upper bounds of length p; nil means none.
type OdrLimits[T Float] struct {
	Fixed        []bool
	Lower, Upper []T
}

// OdrOut holds the slices that a fit writes: Delta (n*m corrections of x) and Cov (p*p covariance A^-1 of beta; NaN when singular).
type OdrOut[T Float] struct{ Delta, Cov []T }

// OdrOutcome holds the sum of squares S, the degrees of freedom n*q-p, Scale=S/Dof (NaN when Dof is 0), the counts and the stop reason.
type OdrOutcome[T Float] struct {
	S                       T
	Dof                     int
	Scale                   T
	Iterations, Evaluations uint32
	Stop                    Stop
}

type odrProb[T Float] struct {
	n, m, q, p int
	x, y       []T
	sx, sy, cv []T
	full       bool
	implicit   bool
}

type odrScr[T Float] struct{ sxx, syy, sxy, xd, gm, wg, om, u, v, fv, xt, dn, k []T }

type odrCb[T Float] struct {
	model func(x, beta, out []T)
	deriv func(x, beta, g, xd []T)
}

type odrLim[T Float] struct {
	fixed        []bool
	lower, upper []T
}

func (l odrLim[T]) isFixed(i int) bool { return i < len(l.fixed) && l.fixed[i] }
func (l odrLim[T]) lo(i int) T {
	if i < len(l.lower) {
		return l.lower[i]
	}
	return -inf[T]()
}

func (l odrLim[T]) hi(i int) T {
	if i < len(l.upper) {
		return l.upper[i]
	}
	return inf[T]()
}

func (l odrLim[T]) frozen(i int, beta, g T) bool {
	return l.isFixed(i) || (beta <= l.lo(i) && g < 0) || (beta >= l.hi(i) && g > 0)
}
func (l odrLim[T]) clamp(i int, v T) T { return fmin(fmax(v, l.lo(i)), l.hi(i)) }

func inf[T Float]() T {
	z := T(0)
	return 1 / z
}

func nan[T Float]() T {
	z := T(0)
	w := z
	return z / w
}

// OdrWorkLen returns n*m + 2*p*p + 4*p + m*m + 2*q*q + 3*m*q + 2*q*p + 3*q + 2*m scalars, saturating at maximum int; no errors.
func OdrWorkLen(n, p, m, q int) int {
	top, size := int(^uint(0)>>1), 0
	for _, t := range [...][2]int{{n, m}, {p, 2 * p}, {p, 4}, {m, m}, {q, 2 * q}, {m, 3 * q}, {q, 2 * p}, {q, 3}, {m, 2}} {
		a, b := t[0], t[1]
		if a < 0 || b < 0 || (b != 0 && a > (top-size)/b) {
			return top
		}
		size += a * b
	}
	return size
}

func odrTake[T Float](w *[]T, n int) []T {
	n = min(n, len(*w))
	a := (*w)[:n:n]
	*w = (*w)[n:]
	return a
}

func (pr *odrProb[T]) fillCov(i int, s *odrScr[T]) {
	m, q := pr.m, pr.q
	if !pr.full {
		clear(s.sxx)
		clear(s.syy)
		clear(s.sxy)
		for a := 0; a < m; a++ {
			v := pr.sx[i*m+a]
			s.sxx[a*m+a] = v * v
		}
		for b := 0; b < q; b++ {
			v := T(0)
			if !pr.implicit {
				v = pr.sy[i*q+b]
			}
			s.syy[b*q+b] = v * v
		}
		return
	}
	side := m + q
	base := i * side * side
	for a := 0; a < m; a++ {
		for c := 0; c < m; c++ {
			s.sxx[a*m+c] = pr.cv[base+a*side+c]
		}
		for b := 0; b < q; b++ {
			s.sxy[a*q+b] = pr.cv[base+a*side+m+b]
		}
	}
	for b := 0; b < q; b++ {
		for c := 0; c < q; c++ {
			s.syy[b*q+c] = pr.cv[base+(m+b)*side+m+c]
		}
	}
}

func (pr *odrProb[T]) buildOmega(i int, s *odrScr[T]) error {
	m, q := pr.m, pr.q
	for a := 0; a < m; a++ {
		for b := 0; b < q; b++ {
			t := -s.sxy[a*q+b]
			for c := 0; c < m; c++ {
				t += s.sxx[a*m+c] * s.xd[b*m+c]
			}
			s.k[a*q+b] = t
		}
	}
	for b := 0; b < q; b++ {
		for c := 0; c < q; c++ {
			t := s.syy[b*q+c]
			for a := 0; a < m; a++ {
				t += s.xd[b*m+a] * s.k[a*q+c]
				t -= s.xd[c*m+a] * s.sxy[a*q+b]
			}
			s.om[b*q+c] = t
		}
	}
	if CholeskyFactor(s.om, q) != nil {
		return &NotPositiveDefiniteError{Column: i}
	}
	return nil
}

func (pr *odrProb[T]) linearize(i int, beta, delta []T, s *odrScr[T], cb odrCb[T], evals *uint32) error {
	m, q := pr.m, pr.q
	for a := 0; a < m; a++ {
		s.xt[a] = pr.x[i*m+a] + delta[a]
	}
	cb.model(s.xt, beta, s.fv)
	cb.deriv(s.xt, beta, s.gm, s.xd)
	*evals++
	for _, part := range [][]T{s.fv, s.gm, s.xd} {
		for _, v := range part {
			if !isFinite(v) {
				return &NonFiniteValueError{Evaluations: *evals}
			}
		}
	}
	for b := 0; b < q; b++ {
		y := T(0)
		if !pr.implicit {
			y = pr.y[i*q+b]
		}
		t := y - s.fv[b]
		for a := 0; a < m; a++ {
			t += s.xd[b*m+a] * delta[a]
		}
		s.u[b], s.v[b] = t, t
	}
	if err := pr.buildOmega(i, s); err != nil {
		return err
	}
	return CholeskySolve(s.om, q, s.v)
}

func (pr *odrProb[T]) pointSolve(i int, beta, delta []T, s *odrScr[T], cb odrCb[T], evals *uint32) (T, error) {
	m, q := pr.m, pr.q
	tol := epsilon[T]() * 16
	for r := 0; r < odrInner; r++ {
		if err := pr.linearize(i, beta, delta, s, cb, evals); err != nil {
			return 0, err
		}
		same := true
		for a := 0; a < m; a++ {
			t := T(0)
			for b := 0; b < q; b++ {
				t += s.k[a*q+b] * s.v[b]
			}
			s.dn[a] = t
			same = same && abs(t-delta[a]) <= tol*(abs(pr.x[i*m+a])+abs(t))
		}
		copy(delta[:m], s.dn)
		if same {
			break
		}
	}
	if err := pr.linearize(i, beta, delta, s, cb, evals); err != nil {
		return 0, err
	}
	sum := T(0)
	for b := 0; b < q; b++ {
		sum += s.u[b] * s.v[b]
	}
	return sum, nil
}

func (pr *odrProb[T]) accumulate(s *odrScr[T], a, g []T) {
	p, q := pr.p, pr.q
	col := make([]T, q)
	for j := 0; j < p; j++ {
		for b := 0; b < q; b++ {
			col[b] = s.gm[b*p+j]
		}
		if CholeskySolve(s.om, q, col) != nil {
			continue
		}
		for b := 0; b < q; b++ {
			s.wg[b*p+j] = col[b]
		}
	}
	for j := 0; j < p; j++ {
		for l := 0; l < p; l++ {
			for b := 0; b < q; b++ {
				a[j*p+l] += s.gm[b*p+j] * s.wg[b*p+l]
			}
		}
		for b := 0; b < q; b++ {
			g[j] += s.gm[b*p+j] * s.v[b]
		}
	}
}

func (pr *odrProb[T]) total(beta, delta []T, s *odrScr[T], cb odrCb[T], evals *uint32, a, g []T) (T, error) {
	if a != nil {
		clear(a)
		clear(g)
	}
	sum := T(0)
	for i := 0; i < pr.n; i++ {
		pr.fillCov(i, s)
		t, err := pr.pointSolve(i, beta, delta[i*pr.m:(i+1)*pr.m], s, cb, evals)
		if err != nil {
			return 0, err
		}
		sum += t
		if a != nil {
			pr.accumulate(s, a, g)
		}
	}
	return sum, nil
}

type odrMem[T Float] struct{ a, l, g, step, bt, rhs, dtrial []T }

func (mem *odrMem[T]) dampedStep(p int, lambda T, lim odrLim[T], beta []T) bool {
	for i := 0; i < p; i++ {
		frozen := lim.frozen(i, beta[i], mem.g[i])
		for j := 0; j < p; j++ {
			var v T
			switch {
			case frozen || lim.frozen(j, beta[j], mem.g[j]):
				if i == j {
					v = 1
				}
			case i == j:
				v = mem.a[i*p+j] * (1 + lambda)
			default:
				v = mem.a[i*p+j]
			}
			mem.l[i*p+j] = v
		}
		if frozen {
			mem.rhs[i] = 0
		} else {
			mem.rhs[i] = mem.g[i]
		}
	}
	if CholeskyFactor(mem.l, p) != nil {
		return false
	}
	copy(mem.step, mem.rhs)
	return CholeskySolve(mem.l, p, mem.step) == nil
}

func (mem *odrMem[T]) finishCov(p int, lim odrLim[T], cov []T) {
	for i := 0; i < p; i++ {
		for j := 0; j < p; j++ {
			switch {
			case !lim.isFixed(i) && !lim.isFixed(j):
				mem.l[i*p+j] = mem.a[i*p+j]
			case i == j:
				mem.l[i*p+j] = 1
			default:
				mem.l[i*p+j] = 0
			}
		}
	}
	ok := CholeskyFactor(mem.l, p) == nil && CholeskyInverse(mem.l, p, cov) == nil
	for i := 0; i < p; i++ {
		for j := 0; j < p; j++ {
			if !ok {
				cov[i*p+j] = nan[T]()
			} else if lim.isFixed(i) || lim.isFixed(j) {
				cov[i*p+j] = 0
			}
		}
	}
}

func odrInvalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

func odrFiniteNonNeg[T Float](s []T, n int) bool {
	if len(s) != n {
		return false
	}
	for _, v := range s {
		if !isFinite(v) || v < 0 {
			return false
		}
	}
	return true
}

func odrAllFinite[T Float](s []T) bool {
	for _, v := range s {
		if !isFinite(v) {
			return false
		}
	}
	return true
}

func (pr *odrProb[T]) checkData() error {
	n, m, q := pr.n, pr.m, pr.q
	if len(pr.x) != n*m || !odrAllFinite(pr.x) {
		return odrInvalid("x", "must have n m finite values")
	}
	if !pr.implicit && (len(pr.y) != n*q || !odrAllFinite(pr.y)) {
		return odrInvalid("y", "must have n q finite values")
	}
	if !pr.full {
		if !odrFiniteNonNeg(pr.sx, n*m) {
			return odrInvalid("sigma_x", "must have n m finite values, at least 0")
		}
		if !pr.implicit && !odrFiniteNonNeg(pr.sy, n*q) {
			return odrInvalid("sigma_y", "must have n q finite values, at least 0")
		}
		return nil
	}
	side := m + q
	diagOK := true
	for r := 0; r < n*side && r*side+r%side < len(pr.cv); r++ {
		diagOK = diagOK && pr.cv[r*side+r%side] >= 0
	}
	if len(pr.cv) != n*side*side || !odrAllFinite(pr.cv) || !diagOK {
		return odrInvalid("cov", "must have n (m+q)^2 finite values, diagonal at least 0")
	}
	return nil
}

func (l odrLim[T]) check(p int) error {
	if l.fixed != nil && len(l.fixed) != p {
		return odrInvalid("fixed", "must have p values")
	}
	for _, c := range [2]struct {
		name string
		v    []T
	}{{"lower", l.lower}, {"upper", l.upper}} {
		if c.v == nil {
			continue
		}
		bad := len(c.v) != p
		for _, v := range c.v {
			bad = bad || isNaN(v)
		}
		if bad {
			return odrInvalid(c.name, "must have p values, none NaN")
		}
	}
	for i := 0; i < p; i++ {
		if l.lo(i) > l.hi(i) {
			return odrInvalid("lower", "must not exceed upper")
		}
	}
	return nil
}

func (pr *odrProb[T]) check(beta []T, out OdrOut[T], lim odrLim[T], options *Options[T], work int) (int, error) {
	n, p, m, q := pr.n, pr.p, pr.m, pr.q
	switch {
	case p < 1 || p > odrMaxP:
		return 0, odrInvalid("beta", "must have 1 to 32 values")
	case m < 1 || m > odrMaxM:
		return 0, odrInvalid("m", "must be 1 to 8")
	case q < 1 || q > odrMaxQ:
		return 0, odrInvalid("q", "must be 1 to 8")
	case n < 1 || n > int(^uint(0)>>1)/q || n*q < p:
		return 0, odrInvalid("n", "must give n q >= p")
	}
	if err := pr.checkData(); err != nil {
		return 0, err
	}
	switch {
	case !odrAllFinite(beta):
		return 0, odrInvalid("beta", "must be finite")
	case len(out.Delta) < n*m:
		return 0, odrInvalid("delta", "must have n m values")
	case len(out.Cov) < p*p:
		return 0, odrInvalid("cov", "must have p p values")
	}
	if err := lim.check(p); err != nil {
		return 0, err
	}
	if err := options.Validate(); err != nil {
		return 0, err
	}
	if work < OdrWorkLen(n, p, m, q) {
		return 0, odrInvalid("work", "shorter than odr_work_len")
	}
	free := p
	for i := 0; i < p; i++ {
		if lim.isFixed(i) {
			free--
		}
	}
	return free, nil
}

type odrCtl[T Float] struct {
	sum, lambda T
	evals       uint32
}

func (pr *odrProb[T]) tryStep(cb odrCb[T], lim odrLim[T], beta, delta []T, mem *odrMem[T], s *odrScr[T], ctl *odrCtl[T], o *Options[T]) (bool, Stop, error) {
	p := pr.p
	if !mem.dampedStep(p, ctl.lambda, lim, beta) {
		ctl.lambda *= 10
		return false, 0, nil
	}
	bmax, smax := T(0), T(0)
	for _, v := range beta {
		bmax = fmax(bmax, abs(v))
	}
	for i := 0; i < p; i++ {
		mem.bt[i] = lim.clamp(i, beta[i]+mem.step[i])
		smax = fmax(smax, abs(mem.bt[i]-beta[i]))
	}
	if smax <= o.XTolerance(bmax) {
		return true, StopSmallStep, nil
	}
	copy(mem.dtrial, delta)
	sn, err := pr.total(mem.bt, mem.dtrial, s, cb, &ctl.evals, nil, nil)
	if err != nil || !isFinite(sn) {
		sn = inf[T]()
	}
	if sn > ctl.sum {
		ctl.lambda *= 10
		return ctl.lambda > 1e30, StopTolerance, nil
	}
	small := ctl.sum-sn <= o.FTolerance(ctl.sum)
	copy(beta, mem.bt)
	copy(delta, mem.dtrial)
	ctl.sum = sn
	ctl.lambda = fmax(ctl.lambda/10, 1e-30)
	if _, err := pr.total(beta, delta, s, cb, &ctl.evals, mem.a, mem.g); err != nil {
		return false, 0, err
	}
	return small, StopTolerance, nil
}

// carve splits work into the step memory and the per-point scratch.
func (pr *odrProb[T]) carve(work []T) (*odrMem[T], *odrScr[T]) {
	n, p, m, q := pr.n, pr.p, pr.m, pr.q
	w := work
	mem := &odrMem[T]{
		dtrial: odrTake(&w, n*m), a: odrTake(&w, p*p), l: odrTake(&w, p*p), g: odrTake(&w, p),
		step: odrTake(&w, p), bt: odrTake(&w, p), rhs: odrTake(&w, p),
	}
	s := &odrScr[T]{
		sxx: odrTake(&w, m*m), syy: odrTake(&w, q*q), sxy: odrTake(&w, m*q), xd: odrTake(&w, q*m),
		gm: odrTake(&w, q*p), wg: odrTake(&w, q*p), om: odrTake(&w, q*q), u: odrTake(&w, q), v: odrTake(&w, q),
		fv: odrTake(&w, q), xt: odrTake(&w, m), dn: odrTake(&w, m), k: odrTake(&w, m*q),
	}
	return mem, s
}

// iterate runs the damped steps until a stop rule fires; it returns the final sum, counts and stop.
func (pr *odrProb[T]) iterate(cb odrCb[T], lim odrLim[T], beta, delta []T, mem *odrMem[T], s *odrScr[T], o *Options[T], sum T, evals uint32) (T, uint32, uint32, Stop, error) {
	p := pr.p
	lambda := T(1e-3)
	var iterations uint32
	var stop Stop
	for {
		gmax := T(0)
		for i := 0; i < p; i++ {
			if !lim.frozen(i, beta[i], mem.g[i]) {
				gmax = fmax(gmax, abs(mem.g[i]))
			}
		}
		if gmax <= o.Gtol {
			stop = StopGradient
			break
		}
		if iterations >= o.MaxIter || evals >= o.MaxEvals {
			return 0, 0, 0, 0, &IterationLimitError[T]{X: nan[T](), Value: sum, Iterations: iterations, Evaluations: evals}
		}
		iterations++
		ctl := odrCtl[T]{sum, lambda, evals}
		done, st, err := pr.tryStep(cb, lim, beta, delta, mem, s, &ctl, o)
		sum, lambda, evals = ctl.sum, ctl.lambda, ctl.evals
		if err != nil {
			return 0, 0, 0, 0, err
		}
		if done {
			stop = st
			break
		}
	}
	return sum, iterations, evals, stop, nil
}

func (pr *odrProb[T]) run(cb odrCb[T], lim odrLim[T], beta []T, out OdrOut[T], options *Options[T], work []T) (OdrOutcome[T], error) {
	o := defaultOptions[T]()
	if options != nil {
		o = *options
	}
	free, err := pr.check(beta, out, lim, &o, len(work))
	if err != nil {
		return OdrOutcome[T]{}, err
	}
	n, p := pr.n, pr.p
	mem, s := pr.carve(work)
	delta := out.Delta[:n*pr.m]
	clear(delta)
	for i := range beta {
		beta[i] = lim.clamp(i, beta[i])
	}
	var evals uint32
	sum, err := pr.total(beta, delta, s, cb, &evals, mem.a, mem.g)
	if err != nil {
		return OdrOutcome[T]{}, err
	}
	if !isFinite(sum) {
		return OdrOutcome[T]{}, &NonFiniteValueError{Evaluations: evals}
	}
	sum, iterations, evals, stop, err := pr.iterate(cb, lim, beta, delta, mem, s, &o, sum, evals)
	if err != nil {
		return OdrOutcome[T]{}, err
	}
	mem.finishCov(p, lim, out.Cov)
	dof := n*pr.q - free
	scale := nan[T]()
	if dof != 0 {
		scale = sum / fromLen[T](dof)
	}
	return OdrOutcome[T]{S: sum, Dof: dof, Scale: scale, Iterations: iterations, Evaluations: evals, Stop: stop}, nil
}

func odrSigmaProb[T Float](d *OdrData[T], p int, implicit bool) *odrProb[T] {
	q := d.Q
	if implicit {
		q = 1
	}
	return &odrProb[T]{n: d.N, m: d.M, q: q, p: p, x: d.X, y: d.Y, sx: d.SigmaX, sy: d.SigmaY, implicit: implicit}
}

// OdrFixed fits beta (in place, start values in, result out) to data with errors in x and y, with optional fixed parameters and bounds in limits (nil means none). model and deriv are described above; Delta and Cov are written to out; work must hold OdrWorkLen(n, p, m, q) entries. nil options select the defaults. Errors: InvalidInputError (beta, m, q, n, x, y, sigma_x, sigma_y, delta, cov, fixed, lower, upper, work or an option), NotPositiveDefiniteError (Column is the point), NonFiniteValueError, IterationLimitError. The result has the sum of squares S and degrees of freedom n*q-p (without fixed parameters).
func OdrFixed[T Float](model func(x, beta, out []T), deriv func(x, beta, g, xd []T), data *OdrData[T], limits *OdrLimits[T], beta []T, out OdrOut[T], options *Options[T], work []T) (OdrOutcome[T], error) {
	var lim odrLim[T]
	if limits != nil {
		lim = odrLim[T]{limits.Fixed, limits.Lower, limits.Upper}
	}
	return odrSigmaProb(data, len(beta), false).run(odrCb[T]{model, deriv}, lim, beta, out, options, work)
}

// OdrFit is OdrFixed without limits: it fits beta to data with standard deviations in x and y using analytic derivatives. Result, units and errors are those of OdrFixed.
func OdrFit[T Float](model func(x, beta, out []T), deriv func(x, beta, g, xd []T), data *OdrData[T], beta []T, out OdrOut[T], options *Options[T], work []T) (OdrOutcome[T], error) {
	return OdrFixed(model, deriv, data, nil, beta, out, options, work)
}

// OdrFitCov fits beta to data with a full covariance matrix per point (OdrDataCov), using analytic derivatives. Errors are those of OdrFixed; a bad Cov gives InvalidInputError named cov.
func OdrFitCov[T Float](model func(x, beta, out []T), deriv func(x, beta, g, xd []T), data *OdrDataCov[T], beta []T, out OdrOut[T], options *Options[T], work []T) (OdrOutcome[T], error) {
	pr := &odrProb[T]{n: data.N, m: data.M, q: data.Q, p: len(beta), x: data.X, y: data.Y, cv: data.Cov, full: true}
	return pr.run(odrCb[T]{model, deriv}, odrLim[T]{}, beta, out, options, work)
}

// OdrFitFd fits beta like OdrFit but takes the derivatives by forward differences of model. Errors are those of OdrFixed.
func OdrFitFd[T Float](model func(x, beta, out []T), data *OdrData[T], beta []T, out OdrOut[T], options *Options[T], work []T) (OdrOutcome[T], error) {
	deriv := func(x, b, g, xd []T) { odrFdDeriv(model, x, b, g, xd) }
	return odrSigmaProb(data, len(beta), false).run(odrCb[T]{model, deriv}, odrLim[T]{}, beta, out, options, work)
}

func odrFdDeriv[T Float](f func(x, beta, out []T), x, beta, g, xd []T) {
	m, p := len(x), len(beta)
	q := len(xd) / max(m, 1)
	z := make([]T, m+p)
	copy(z, x)
	copy(z[m:], beta)
	r0, wk, jac := make([]T, q), make([]T, q), make([]T, q*(m+p))
	call := func(v, r []T) { f(v[:m], v[m:], r) }
	call(z, r0)
	if _, err := JacobianFd(call, z, r0, jac, wk); err != nil {
		for i := range g {
			g[i] = nan[T]()
		}
		return
	}
	for b := 0; b < q; b++ {
		copy(xd[b*m:(b+1)*m], jac[b*(m+p):b*(m+p)+m])
		copy(g[b*p:(b+1)*p], jac[b*(m+p)+m:(b+1)*(m+p)])
	}
}

// OdrFitImplicit fits beta to an implicit model f(x, beta) = 0 (a circle, an ellipse): q is 1, Y and SigmaY are ignored and the sum of squares is of the orthogonal distances in the units of f. Errors are those of OdrFixed.
func OdrFitImplicit[T Float](model func(x, beta, out []T), deriv func(x, beta, g, xd []T), data *OdrData[T], beta []T, out OdrOut[T], options *Options[T], work []T) (OdrOutcome[T], error) {
	return odrSigmaProb(data, len(beta), true).run(odrCb[T]{model, deriv}, odrLim[T]{}, beta, out, options, work)
}

// OdrFitModel fits a built-in model: 0 line, 1 polynomial (1 to 6 parameters),
// 2 a*exp(b*x), 3 a*x^b, or 4 implicit circle (cx, cy, radius).
// Data.M and Data.Q are inferred from model; all other arguments, units, and
// errors are those of OdrFit. Unknown codes and wrong parameter counts give
// InvalidInputError named model or beta before any output is changed.
func OdrFitModel[T Float](model uint32, data *OdrData[T], beta []T, out OdrOut[T], options *Options[T], work []T) (OdrOutcome[T], error) {
	if model > 4 {
		return OdrOutcome[T]{}, &InvalidInputError{Name: "model", Reason: "the model number is unknown"}
	}
	p := len(beta)
	if (model == 1 && (p < 1 || p > 6)) || (model == 4 && p != 3) || (model != 1 && model != 4 && p != 2) {
		return OdrOutcome[T]{}, &InvalidInputError{Name: "beta", Reason: "wrong number of parameters for the model"}
	}
	d := *data
	d.M, d.Q = 1, 1
	if model == 4 {
		d.M = 2
	}
	f := func(x, b, o []T) { odrModelValue(model, x, b, o) }
	deriv := func(x, b, g, xd []T) { odrModelDeriv(model, x, b, g, xd) }
	if model == 4 {
		return OdrFitImplicit(f, deriv, &d, beta, out, options, work)
	}
	return OdrFit(f, deriv, &d, beta, out, options, work)
}

func odrModelValue[T Float](model uint32, x, b, o []T) {
	switch model {
	case 0, 1:
		v := T(0)
		for i := len(b) - 1; i >= 0; i-- {
			v = T(v*x[0]) + b[i]
		}
		o[0] = v
	case 2:
		o[0] = b[0] * T(math.Exp(float64(b[1])*float64(x[0])))
	case 3:
		o[0] = b[0] * T(math.Pow(float64(x[0]), float64(b[1])))
	case 4:
		o[0] = T((x[0]-b[0])*(x[0]-b[0])) + T((x[1]-b[1])*(x[1]-b[1])) - T(b[2]*b[2])
	}
}

func odrModelDeriv[T Float](model uint32, x, b, g, xd []T) {
	switch model {
	case 0, 1:
		power := T(1)
		for i := range g {
			g[i] = power
			power *= x[0]
		}
		slope := T(0)
		for i := len(b) - 1; i > 0; i-- {
			slope = T(slope*x[0]) + T(T(i)*b[i])
		}
		xd[0] = slope
	case 2:
		e := T(math.Exp(float64(b[1]) * float64(x[0])))
		g[0], g[1], xd[0] = e, b[0]*x[0]*e, b[0]*b[1]*e
	case 3:
		v := math.Pow(float64(x[0]), float64(b[1]))
		g[0], g[1], xd[0] = T(v), b[0]*T(v*math.Log(float64(x[0]))), b[0]*T(float64(b[1])*v/float64(x[0]))
	case 4:
		g[0], g[1], g[2] = -2*(x[0]-b[0]), -2*(x[1]-b[1]), -2*b[2]
		xd[0], xd[1] = 2*(x[0]-b[0]), 2*(x[1]-b[1])
	}
}
