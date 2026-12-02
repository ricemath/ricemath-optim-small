package optimsmall

import (
	"math"
	"slices"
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
	replayMatrices[T](t, "covariance_extras", 42, 4, covarianceExtraRow[T])
}

func covarianceErrorRow[T Float](t *testing.T, name string) {
	one, out, work := []T{1, 1, 1, 1}, []T{7, 7, 7, 7}, []T{9, 9, 9, 9, 9, 9}
	cases := map[string]struct {
		want string
		call func() error
	}{
		"unscaled_n0":         {"n", func() error { return CovarianceUnscaled(one, 4, 0, out, work) }},
		"unscaled_m_lt_n":     {"m", func() error { return CovarianceUnscaled(one, 1, 2, out, work) }},
		"unscaled_short_jac":  {"jac", func() error { return CovarianceUnscaled(one[:3], 4, 1, out, work) }},
		"unscaled_short_cov":  {"cov", func() error { return CovarianceUnscaled(one, 2, 2, out[:3], work) }},
		"unscaled_short_work": {"work", func() error { return CovarianceUnscaled(one, 2, 2, out, work[:5]) }},
		"unscaled_singular":   {"npd", func() error { return CovarianceUnscaled([]T{0, 0}, 2, 1, out, work) }},
		"se_negative":         {"cov", func() error { return StandardErrors([]T{1, 0, 0, -1}, 2, out) }},
		"se_nan":              {"cov", func() error { return StandardErrors([]T{T(math.NaN())}, 1, out) }},
		"se_short_cov":        {"cov", func() error { return StandardErrors(one[:3], 2, out) }},
		"se_short_se":         {"se", func() error { return StandardErrors(one, 2, out[:1]) }},
		"corr_zero_diag":      {"cov", func() error { return Correlation([]T{1, 0, 0, 0}, 2, out) }},
		"corr_short_corr":     {"corr", func() error { return Correlation(one, 2, out[:3]) }},
	}
	item, ok := cases[name]
	failIf(t, !ok, name)
	err := item.call()
	failIf(t, !errorMatches(selectValue(item.want == "npd", "NotPositiveDefinite", "InvalidInput:"+item.want), err), name, err)
	failIf(t, !slices.Equal(out, []T{7, 7, 7, 7}) || (item.want != "npd" && !slices.Equal(work, []T{9, 9, 9, 9, 9, 9})), name)
}

func covarianceExtraRow[T Float](t *testing.T, row []string) []T {
	if row[0] == "error" {
		covarianceErrorRow[T](t, row[1])
		return nil
	}
	p := strings.Split(row[2], ";")
	n := matrixInt(p[0])
	if row[0] == "covariance_unscaled" {
		m := n
		n = matrixInt(p[1])
		got := make([]T, n*n)
		failIf(t, CovarianceUnscaled(caseList[T](p[2]), m, n, got, make([]T, n*n+n)) != nil, row)
		return got
	}
	cov, got := caseList[T](p[1]), make([]T, n*n)
	if row[0] == "standard_errors" {
		failIf(t, StandardErrors(cov, n, got) != nil, row)
		return got[:n]
	}
	failIf(t, row[0] != "correlation" || Correlation(cov, n, got) != nil, row)
	return got
}
