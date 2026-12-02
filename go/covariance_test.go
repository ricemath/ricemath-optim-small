package optimsmall

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// Given both fixture precisions, when covariance and its summaries run, then all rows meet their generated bounds.
func TestCovarianceUnscaledCorrelationStandardErrorsReplay(t *testing.T) {
	replayCovariance[float64](t)
	replayCovariance[float32](t)
}

func replayCovariance[T Float](t *testing.T) {
	r := replay(t, "covariance", func(c replayCase) (replayOutcome[T], error) {
		p := strings.Split(c["extra"], ";")
		m, n, jac, cost := matrixInt(p[0]), matrixInt(p[1]), caseList[T](p[2]), caseList[T](p[3])[0]
		sizes := map[string][2]int{"short_cov": {1, 0}, "short_work": {0, 1}}[c["variant"]]
		cov, work := make([]T, max(0, n*n-sizes[0])), make([]T, max(0, n*n+n-sizes[1]))
		err := Covariance(jac, m, n, cost, cov, work)
		return replayOutcome[T]{Values: cov}, err
	})
	failIf(t, r.Rows != 28 || r.ErrorRows != 6, r)
	t.Logf("covariance f32=%v: %+v", is32[T](), r)
	for _, row := range matrixTable[T](t, "covariance_extras", 42).Rows {
		if row[0] == "error" {
			covarianceErrorRow[T](t, row[1])
			continue
		}
		covarianceExtraRow[T](t, row)
	}
}

func covarianceError[T Float](name string, one, out, work []T) (error, string) {
	bad := []T{1, 0, 0, -1}
	switch name {
	case "unscaled_n0":
		return CovarianceUnscaled(one, 4, 0, out, work), "n"
	case "unscaled_m_lt_n":
		return CovarianceUnscaled(one, 1, 2, out, work), "m"
	case "unscaled_short_jac":
		return CovarianceUnscaled(one[:3], 4, 1, out, work), "jac"
	case "unscaled_short_cov":
		return CovarianceUnscaled(one, 2, 2, out[:3], work), "cov"
	case "unscaled_short_work":
		return CovarianceUnscaled(one, 2, 2, out, work[:5]), "work"
	case "unscaled_singular":
		return CovarianceUnscaled([]T{0, 0}, 2, 1, out, work), "npd"
	case "se_negative":
		return StandardErrors(bad, 2, out), "cov"
	case "se_nan":
		return StandardErrors([]T{T(math.NaN())}, 1, out), "cov"
	case "se_short_cov":
		return StandardErrors(one[:3], 2, out), "cov"
	case "se_short_se":
		return StandardErrors(one, 2, out[:1]), "se"
	case "corr_zero_diag":
		return Correlation([]T{1, 0, 0, 0}, 2, out), "cov"
	case "corr_short_corr":
		return Correlation(one, 2, out[:3]), "corr"
	default:
		panic("unknown covariance error fixture: " + name)
	}
}

func covarianceErrorRow[T Float](t *testing.T, name string) {
	one, out, work := []T{1, 1, 1, 1}, make([]T, 4), make([]T, 6)
	for i := range out {
		out[i] = T(math.NaN())
	}
	for i := range work {
		work[i] = T(math.NaN())
	}
	err, want := covarianceError(name, one, out, work)
	expected := "InvalidInput:" + want
	if want == "npd" {
		expected = "NotPositiveDefinite"
	}
	failIf(t, !errorMatches(expected, err), name, err)
	for _, v := range out {
		failIf(t, !isNaN(v), name, out)
	}
	if want != "npd" {
		for _, v := range work {
			failIf(t, !isNaN(v), name, work)
		}
	}
}

func covarianceExtraRow[T Float](t *testing.T, row []string) {
	p := strings.Split(row[2], ";")
	n := matrixInt(p[0])
	var got []T
	if row[0] == "covariance_unscaled" {
		m := n
		n = matrixInt(p[1])
		jac := caseList[T](p[2])
		got = make([]T, n*n)
		failIf(t, CovarianceUnscaled(jac, m, n, got, make([]T, n*n+n)) != nil, row)
		covarianceScaling(t, jac, m, n, got, caseList[float64](row[5])[0]*float64(epsilon[T]())*caseList[float64](row[6])[0])
	} else {
		cov := caseList[T](p[1])
		got = make([]T, n*n)
		if row[0] == "standard_errors" {
			failIf(t, StandardErrors(cov, n, got) != nil, row)
			got = got[:n]
		} else {
			failIf(t, row[0] != "correlation" || Correlation(cov, n, got) != nil, row)
			for i, v := range got {
				failIf(t, v != got[i%n*n+i/n] || abs(v) > 1+1e-6 || (i/n == i%n && v != 1), row, i, v)
			}
		}
	}
	scale, k := caseList[float64](row[6]), caseList[float64](row[5])[0]
	oracle := caseList[float64](row[4])
	failIf(t, len(got) != len(oracle), row)
	for i, o := range oracle {
		sc := scale[0]
		if len(scale) > 1 {
			sc = scale[i]
		}
		failIf(t, !isFinite(got[i]) || math.Abs(float64(got[i])-o) > k*float64(epsilon[T]())*sc, row, i, got[i], o)
	}
}

func covarianceScaling[T Float](t *testing.T, jac []T, m, n int, got []T, bound float64) {
	if m > n {
		scaled := make([]T, n*n)
		failIf(t, Covariance(jac, m, n, T(.75)*fromLen[T](m-n), scaled, make([]T, n*n+n)) != nil, m, n)
		for i, v := range scaled {
			failIf(t, math.Abs(float64(v)-1.5*float64(got[i])) > bound, i, v)
		}
	}
	for i, v := range got {
		failIf(t, float64(abs(v-got[i%n*n+i/n])) > bound, i, v)
	}
}

func TestCovarianceProperties(t *testing.T) {
	covarianceProperties[float64](t)
	covarianceProperties[float32](t)
}

func covarianceProperties[T Float](t *testing.T) {
	jac, cov, work := []T{1, 2, 2, -1, 1, 1, 3, 1}, []T{0, 0, 0, 0, 19}, []T{0, 0, 0, 0, 0, 0, 23}
	failIf(t, Covariance(jac, 4, 2, T(3), cov, work) != nil, cov)
	eps := float64(epsilon[T]())
	failIf(t, float64(abs(cov[1]-cov[2])) > 64*eps*float64(abs(cov[1])) || cov[4] != 19 || work[6] != 23, cov, work)
	for i, row := range [][2]float64{{15, 4}, {4, 7}} {
		for j := 0; j < 2; j++ {
			a, b := row[0]*float64(cov[j]), row[1]*float64(cov[2+j])
			failIf(t, math.Abs(a+b-selectValue(i == j, 3.0, 0.0)) > 64*eps*(math.Abs(a)+math.Abs(b)), i, j, cov)
		}
	}
	c, w := []T{0}, make([]T, 2)
	failIf(t, Covariance([]T{1, 1, 1}, 3, 1, T(1), c, w) != nil || abs(c[0]-1/T(3)) > epsilon[T](), c)
	failIf(t, Covariance([]T{1, 1, 1}, 3, 1, T(0), c, w) != nil || math.Float64bits(float64(c[0])) != 0, c)
	err := Covariance([]T{1, 0, 1, 0, 1, 0}, 3, 2, T(1), cov, work)
	var pivot *NotPositiveDefiniteError
	failIf(t, !errors.As(err, &pivot) || pivot.Column != 1, err)
}

func TestCovarianceInputOrderAndUnchangedBuffers(t *testing.T) {
	covarianceInputs[float64](t)
	covarianceInputs[float32](t)
}

func covarianceInputs[T Float](t *testing.T) {
	cov, work := []T{7}, []T{9, 9}
	for _, item := range []struct {
		m, n   int
		jac    []T
		cost   T
		cl, wl int
		name   string
	}{
		{0, 0, nil, T(math.NaN()), 1, 2, "n"},
		{1, 1, nil, T(math.NaN()), 1, 2, "m"},
		{3, 1, nil, T(math.NaN()), 1, 2, "jac"},
		{3, 1, []T{1, 1, 1}, -1, 0, 0, "cost"},
		{3, 1, []T{1, 1, 1}, T(math.NaN()), 0, 0, "cost"},
		{3, 1, []T{1, 1, 1}, T(math.Inf(1)), 0, 0, "cost"},
		{3, 1, []T{1, 1, 1}, 1, 0, 0, "cov"},
		{3, 1, []T{1, 1, 1}, 1, 1, 1, "work"},
		{int(^uint(0) >> 1), 2, nil, 1, 1, 2, "jac"},
		{-1, 1, nil, 1, 1, 2, "m"},
	} {
		err := Covariance(item.jac, item.m, item.n, item.cost, cov[:item.cl], work[:item.wl])
		failIf(t, !errorMatches("InvalidInput:"+item.name, err), item, err)
		failIf(t, !sameMatrix(cov, []T{7}) || !sameMatrix(work, []T{9, 9}), cov, work)
	}
}

func TestCorrelationStandardErrorsInputOrder(t *testing.T) {
	covarianceSummaries[float64](t)
	covarianceSummaries[float32](t)
}

func covarianceSummaries[T Float](t *testing.T) {
	out := []T{7, 9, 11, 13, 17}
	for _, item := range []struct {
		cov     []T
		n, size int
		name    string
	}{
		{nil, 0, 0, "n"},
		{nil, -1, 0, "n"},
		{nil, int(^uint(0) >> 1), 0, "cov"},
		{[]T{1, 0, 0}, 2, 0, "cov"},
		{[]T{1, 0, 0, -1}, 2, 0, "out"},
		{[]T{1, 0, 0, -1}, 2, 4, "cov"},
		{[]T{1, 0, 0, T(math.Inf(1))}, 2, 4, "cov"},
	} {
		seName, corrName := item.name, item.name
		if item.name == "out" {
			seName, corrName = "se", "corr"
		}
		failIf(t, !errorMatches("InvalidInput:"+seName, StandardErrors(item.cov, item.n, out[:item.size])), item)
		failIf(t, !errorMatches("InvalidInput:"+corrName, Correlation(item.cov, item.n, out[:item.size])), item)
		failIf(t, !sameMatrix(out, []T{7, 9, 11, 13, 17}), out)
	}
	cov := []T{4, 3, 3, 9, 19}
	failIf(t, StandardErrors(cov, 2, out) != nil || !sameMatrix(out, []T{2, 3, 11, 13, 17}), out)
	failIf(t, Correlation(cov, 2, out) != nil || !sameMatrix(out, []T{1, .5, .5, 1, 17}), out)
	failIf(t, StandardErrors([]T{0}, 1, out) != nil || out[0] != 0, out)
}
