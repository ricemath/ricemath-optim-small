package optimsmall

import "math"

var (
	posInf   = math.Inf(1)
	nanValue = math.NaN()
)

func minPositive[T Float]() T {
	if is32[T]() {
		return 0x1p-126
	}
	return 0x1p-1022
}

// BfgsWorkLen returns n*n+7*n entries (dimensionless); no errors, arithmetic must fit int.
func BfgsWorkLen(n int) int { return n*n + 7*n }

// BfgsFdWorkLen returns BfgsWorkLen(n)+n entries (dimensionless); no errors.
func BfgsFdWorkLen(n int) int { return BfgsWorkLen(n) + n }

// LbfgsWorkLen returns 2*history*n+2*history+6*n entries (dimensionless); no errors.
func LbfgsWorkLen(n, history int) int { return 2*history*n + 2*history + 6*n }

const bfgsLineCalls = 30

type bfgsCounts struct{ evals, grads, cost, max uint32 }

func (c *bfgsCounts) spent() bool { return c.evals >= c.max }
func (c *bfgsCounts) tick() {
	c.evals = satAdd32(c.evals, c.cost)
	c.grads = satAdd32(c.grads, 1)
}

func satAdd32(a, b uint32) uint32 {
	if a+b < a {
		return ^uint32(0)
	}
	return a + b
}

type bfgsNode[T Float] struct{ a, v, d T }

type bfgsProbe[T Float] struct {
	x, p   []T
	f0, d0 T
}

func bfgsDot[T Float](a, b []T) T {
	s := T(0)
	for i := range a {
		s += a[i] * b[i]
	}
	return s
}

func bfgsNormInf[T Float](a []T) T {
	m := T(0)
	for _, v := range a {
		if m > abs(v) {
			continue
		}
		m = abs(v)
	}
	return m
}

func bfgsProbeAt[T Float](f func([]T, []T) T, pr *bfgsProbe[T], a T, xn, gn []T, c *bfgsCounts) bfgsNode[T] {
	for i := range xn {
		xn[i] = pr.x[i] + a*pr.p[i]
	}
	c.tick()
	v := f(xn, gn)
	d := bfgsDot(gn, pr.p)
	ok := isFinite(v) && isFinite(d)
	for _, g := range gn {
		ok = ok && isFinite(g)
	}
	if ok {
		return bfgsNode[T]{a, v, d}
	}
	return bfgsNode[T]{a, T(posInf), T(nanValue)}
}

func bfgsInterpolate[T Float](lo, hi bfgsNode[T]) T {
	a1, f1, d1 := lo.a, lo.v, lo.d
	a2, f2, d2 := hi.a, hi.v, hi.d
	a := a1 + 0.5*(a2-a1)
	if isFinite(f2) && isFinite(d2) {
		e1 := d1 + d2 - 3*(f1-f2)/(a1-a2)
		disc := e1*e1 - d1*d2
		if disc >= 0 {
			e2 := sqrt(disc)
			if notGreater(a2, a1) {
				e2 = -e2
			}
			c := a2 - (a2-a1)*(d2+e2-e1)/(d2-d1+2*e2)
			if isFinite(c) {
				a = c
			}
		}
	}
	margin := T(0.1) * abs(a2-a1)
	loA, hiA := a1, a2
	if notLess(a1, a2) {
		loA, hiA = a2, a1
	}
	return fmin(fmax(a, loA+margin), hiA-margin)
}

// bfgsWolfe runs the strong Wolfe line search; ok is false when no point fits.
func bfgsWolfe[T Float](f func([]T, []T) T, pr *bfgsProbe[T], a0 T, xn, gn []T, c *bfgsCounts) (T, bool) {
	c1, c2 := T(1e-4), T(0.9)
	slope := -c2 * pr.d0
	limit := func(a T) T { return pr.f0 + c1*a*pr.d0 + 4*epsilon[T]()*abs(pr.f0) }
	calls := 0
	a := a0
	lo := bfgsNode[T]{0, pr.f0, pr.d0}
	var hi bfgsNode[T]
	for {
		if calls >= bfgsLineCalls || c.spent() {
			return 0, false
		}
		calls++
		node := bfgsProbeAt(f, pr, a, xn, gn, c)
		if notLessEq(node.v, limit(a)) || (node.v >= lo.v && lo.a > 0) {
			hi = node
			break
		}
		if abs(node.d) <= slope {
			return node.v, true
		}
		if node.d >= 0 {
			lo, hi = node, lo
			break
		}
		lo = node
		a *= 2
	}
	for {
		if calls >= bfgsLineCalls || c.spent() {
			return 0, false
		}
		calls++
		a := bfgsInterpolate(lo, hi)
		node := bfgsProbeAt(f, pr, a, xn, gn, c)
		if notLessEq(node.v, limit(a)) || node.v >= lo.v {
			hi = node
		} else {
			if abs(node.d) <= slope {
				return node.v, true
			}
			if node.d*(hi.a-lo.a) >= 0 {
				hi = lo
			}
			lo = node
		}
	}
}

func bfgsCheckCommon[T Float](x []T, o *Options[T]) (Options[T], error) {
	if len(x) == 0 {
		return Options[T]{}, &InvalidInputError{Name: "x", Reason: "must not be empty and must be finite"}
	}
	for _, v := range x {
		if !isFinite(v) {
			return Options[T]{}, &InvalidInputError{Name: "x", Reason: "must not be empty and must be finite"}
		}
	}
	opt := defaultOptions[T]()
	if o != nil {
		opt = *o
	}
	return opt, opt.Validate()
}

// bfgsMemory keeps the inverse Hessian: full (h != nil) or as pairs.
type bfgsMemory[T Float] struct {
	h, hy               []T
	updates             int
	ps, py, rho, alpha  []T
	n, m, count, newest int
}

func (m *bfgsMemory[T]) limited() bool { return m.h == nil }

func (m *bfgsMemory[T]) slot(k int) int { return (m.newest + m.m - k) % m.m }

func (m *bfgsMemory[T]) reset() {
	if m.limited() {
		m.count = 0
		return
	}
	for i := 0; i < m.n; i++ {
		for j := 0; j < m.n; j++ {
			v := T(0)
			if i == j {
				v = 1
			}
			m.h[i*m.n+j] = v
		}
	}
	m.updates = 0
}

func (m *bfgsMemory[T]) isIdentity() bool {
	if m.limited() {
		return m.count == 0
	}
	return m.updates == 0
}

func (m *bfgsMemory[T]) pair(i int) (s, y []T) {
	return m.ps[i*m.n : (i+1)*m.n], m.py[i*m.n : (i+1)*m.n]
}

func (m *bfgsMemory[T]) twoLoop(p []T) {
	if m.count == 0 {
		return
	}
	for k := 0; k < m.count; k++ {
		i := m.slot(k)
		si, yi := m.pair(i)
		a := m.rho[i] * bfgsDot(si, p)
		m.alpha[i] = a
		for j := range p {
			p[j] -= a * yi[j]
		}
	}
	si, yi := m.pair(m.slot(0))
	gamma := bfgsDot(si, yi) / bfgsDot(yi, yi)
	for j := range p {
		p[j] *= gamma
	}
	for k := m.count - 1; k >= 0; k-- {
		i := m.slot(k)
		si, yi := m.pair(i)
		beta := m.rho[i] * bfgsDot(yi, p)
		c := m.alpha[i] - beta
		for j := range p {
			p[j] += si[j] * c
		}
	}
}

// direction sets p = -H g.
func (m *bfgsMemory[T]) direction(g, p []T) {
	copy(p, g)
	if m.limited() {
		m.twoLoop(p)
		for i := range p {
			p[i] = -p[i]
		}
		return
	}
	for i := range p {
		p[i] = -bfgsDot(m.h[i*m.n:(i+1)*m.n], g)
	}
}

func (m *bfgsMemory[T]) update(s, y []T) {
	sy := bfgsDot(s, y)
	if sy <= epsilon[T]()*sqrt(bfgsDot(y, y))*sqrt(bfgsDot(s, s)) || isNaN(sy) {
		return
	}
	rho := 1 / sy
	n := m.n
	if m.limited() {
		m.newest = (m.newest + 1) % m.m
		i := m.newest
		ds, dy := m.pair(i)
		copy(ds, s)
		copy(dy, y)
		m.rho[i] = rho
		if m.count < m.m {
			m.count++
		}
		return
	}
	if m.updates == 0 {
		gamma := sy / bfgsDot(y, y)
		for i := range m.h {
			m.h[i] *= gamma
		}
	}
	for i := 0; i < n; i++ {
		m.hy[i] = bfgsDot(m.h[i*n:(i+1)*n], y)
	}
	c := rho*rho*bfgsDot(y, m.hy) + rho
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			m.h[i*n+j] = m.h[i*n+j] - rho*(s[i]*m.hy[j]+m.hy[i]*s[j]) + c*s[i]*s[j]
		}
	}
	m.updates++
}

type bfgsVectors[T Float] struct{ g, gn, p, xn, s, y []T }

type bfgsState[T Float] struct{ g, p, xn, gn []T }

// notGreater, notLess and notLessEq are the negated tests; they are true for a NaN, as !(a > b) is.
func notGreater[T Float](a, b T) bool { return a <= b || isNaN(a) || isNaN(b) }
func notLess[T Float](a, b T) bool    { return a >= b || isNaN(a) || isNaN(b) }
func notLessEq[T Float](a, b T) bool  { return a > b || isNaN(a) || isNaN(b) }

// bfgsDescend picks the direction, restarts with -g when it is not a descent direction, and runs the line search.
func bfgsDescend[T Float](f func([]T, []T) T, x []T, st bfgsState[T], mem *bfgsMemory[T], fx T, fresh bool, c *bfgsCounts) (T, bool) {
	g, p, xn, gn := st.g, st.p, st.xn, st.gn
	mem.direction(g, p)
	d0 := bfgsDot(g, p)
	steepest := func() {
		for i := range p {
			p[i] = -g[i]
		}
		d0 = -bfgsDot(g, g)
	}
	if notLessEq(d0, -minPositive[T]()) {
		mem.reset()
		fresh = true
		steepest()
	}
	for {
		a0 := T(1)
		if fresh {
			a0 = fmin(1, 1/sqrt(bfgsDot(g, g)))
		}
		fnew, found := bfgsWolfe(f, &bfgsProbe[T]{x, p, fx, d0}, a0, xn, gn, c)
		if found || mem.isIdentity() || c.spent() {
			return fnew, found
		}
		mem.reset()
		fresh = true
		steepest()
	}
}

func bfgsRun[T Float](f func([]T, []T) T, x []T, o Options[T], mem *bfgsMemory[T], v bfgsVectors[T], cost uint32) (Minimum[T], error) {
	g, gn, p, xn, s, y := v.g, v.gn, v.p, v.xn, v.s, v.y
	c := &bfgsCounts{cost: cost, max: o.MaxEvals}
	c.tick()
	fx := f(x, g)
	finite := isFinite(fx)
	for _, gv := range g {
		finite = finite && isFinite(gv)
	}
	if !finite {
		return Minimum[T]{}, &NonFiniteValueError{Evaluations: c.evals}
	}
	var iterations uint32
	fresh := true
	limit := func(fx T, it uint32) error {
		return &IterationLimitError[T]{X: x[0], Value: fx, Iterations: it, Evaluations: c.evals}
	}
	done := func(fx T, it uint32, stop Stop) (Minimum[T], error) {
		return Minimum[T]{Value: fx, Iterations: it, Evaluations: c.evals, Jacobians: c.grads, Stop: stop}, nil
	}
	for {
		if bfgsNormInf(g) <= o.Gtol {
			return done(fx, iterations, StopGradient)
		}
		if iterations >= o.MaxIter || c.spent() {
			return Minimum[T]{}, limit(fx, iterations)
		}
		iterations++
		fnew, found := bfgsDescend(f, x, bfgsState[T]{g, p, xn, gn}, mem, fx, fresh, c)
		if !found {
			return Minimum[T]{}, limit(fx, iterations)
		}
		for i := range s {
			s[i] = xn[i] - x[i]
			y[i] = gn[i] - g[i]
		}
		mem.update(s, y)
		fresh = false
		smallF := abs(fx-fnew) <= o.FTolerance(fnew)
		smallX := bfgsNormInf(s) <= o.XTolerance(bfgsNormInf(xn))
		copy(x, xn)
		copy(g, gn)
		fx = fnew
		if bfgsNormInf(g) <= o.Gtol {
			return done(fx, iterations, StopGradient)
		}
		if smallF && smallX {
			return done(fx, iterations, StopTolerance)
		}
	}
}

func bfgsCore[T Float](f func([]T, []T) T, x []T, o Options[T], work []T, cost uint32) (Minimum[T], error) {
	n := len(x)
	h, w := work[:n*n], work[n*n:]
	mem := &bfgsMemory[T]{h: h, hy: w[:n], n: n}
	v := bfgsVectors[T]{w[n : 2*n], w[2*n : 3*n], w[3*n : 4*n], w[4*n : 5*n], w[5*n : 6*n], w[6*n : 7*n]}
	mem.reset()
	return bfgsRun(f, x, o, mem, v, cost)
}

// Bfgs minimizes f with the BFGS method until max(abs(g)) <= Gtol or the value and step tolerances hold.
// f(x, g) writes the gradient into g and returns the value (caller units). Nil options select the
// Rust defaults; set Gtol, its default is 0. Work needs BfgsWorkLen(len(x)) entries, and its first
// n*n entries hold an estimate of the inverse Hessian, row by row. InvalidInputError checks x,
// options, then work; NonFiniteValueError reports a nonfinite start; IterationLimitError leaves the
// best point in x. Jacobians counts gradient calls.
func Bfgs[T Float](f func(x, g []T) T, x []T, options *Options[T], work []T) (Minimum[T], error) {
	o, err := bfgsCheckCommon(x, options)
	if err != nil {
		return Minimum[T]{}, err
	}
	if len(work) < BfgsWorkLen(len(x)) {
		return Minimum[T]{}, &InvalidInputError{Name: "work", Reason: "must hold at least BfgsWorkLen(n) values"}
	}
	return bfgsCore(f, x, o, work, 1)
}

// BfgsFd is Bfgs with a central-difference gradient. Work needs BfgsFdWorkLen(len(x)) entries;
// Evaluations equals Jacobians*(2n+1). Other units, defaults and errors are as in Bfgs.
func BfgsFd[T Float](f func([]T) T, x []T, options *Options[T], work []T) (Minimum[T], error) {
	o, err := bfgsCheckCommon(x, options)
	if err != nil {
		return Minimum[T]{}, err
	}
	n := len(x)
	if len(work) < BfgsFdWorkLen(n) {
		return Minimum[T]{}, &InvalidInputError{Name: "work", Reason: "must hold at least BfgsFdWorkLen(n) values"}
	}
	scratch := work[BfgsWorkLen(n) : BfgsWorkLen(n)+n]
	fg := func(v, g []T) T {
		value := f(v)
		copy(scratch, v)
		if _, err := GradientFd(f, scratch, g); err != nil {
			return T(nanValue)
		}
		return value
	}
	return bfgsCore(fg, x, o, work[:BfgsWorkLen(n)], uint32(min(2*n+1, math.MaxInt32)))
}

// Lbfgs minimizes f with limited-memory BFGS that keeps the last history (at least 1) pairs.
// Work needs LbfgsWorkLen(len(x), history) entries. InvalidInputError checks x, options, history,
// then work. Units, defaults and other errors are as in Bfgs.
func Lbfgs[T Float](f func(x, g []T) T, x []T, history int, options *Options[T], work []T) (Minimum[T], error) {
	o, err := bfgsCheckCommon(x, options)
	if err != nil {
		return Minimum[T]{}, err
	}
	if history < 1 {
		return Minimum[T]{}, &InvalidInputError{Name: "history", Reason: "must be at least 1"}
	}
	n := len(x)
	if len(work) < LbfgsWorkLen(n, history) {
		return Minimum[T]{}, &InvalidInputError{Name: "work", Reason: "must hold at least LbfgsWorkLen(n, history) values"}
	}
	hn := history * n
	mem := &bfgsMemory[T]{
		ps: work[:hn], py: work[hn : 2*hn], rho: work[2*hn : 2*hn+history],
		alpha: work[2*hn+history : 2*hn+2*history], n: n, m: history, newest: history - 1,
	}
	w := work[2*hn+2*history:]
	v := bfgsVectors[T]{w[:n], w[n : 2*n], w[2*n : 3*n], w[3*n : 4*n], w[4*n : 5*n], w[5*n : 6*n]}
	return bfgsRun(f, x, o, mem, v, 1)
}
