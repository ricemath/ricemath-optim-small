package optimsmall

import (
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-optim-small-rust/go/internal/fixture"
)

// Atoi saturates overflow, preserving the fixtures' oversized dimension checks.
func matrixInt(s string) int {
	n, _ := strconv.Atoi(s)
	return n
}

// Given the generated matrices, when factored and solved, then every O/X/error row passes.
func TestCholeskyFactorCovarianceUnscaledCorrelationReplay(t *testing.T) {
	replayCholesky[float64](t)
	replayCholesky[float32](t)
	replayCovariance[float64](t)
	replayCovariance[float32](t)
}

func replayCholesky[T Float](t *testing.T) {
	r := replay(t, "cholesky_solve", func(c replayCase) (replayOutcome[T], error) {
		p := strings.Split(c["extra"], ";")
		n, a, b := matrixInt(p[0]), caseList[T](p[1]), caseList[T](p[2])
		err := CholeskyFactor(a, n)
		if err == nil {
			err = CholeskySolve(a, n, b)
		}
		return replayOutcome[T]{Values: b}, err
	})
	failIf(t, r.Rows != 19 || r.ErrorRows != 4, r)
	t.Logf("cholesky_solve f32=%v: %+v", is32[T](), r)
	replayMatrices[T](t, "cholesky_extras", 31, 3, choleskyExtraRow[T])
}

func replayMatrices[T Float](t *testing.T, name string, count, oracle int, run func(*testing.T, []string) []T) {
	table, err := fixture.Read("../tests/data/" + name + selectValue(is32[T](), "_f32", "") + ".tsv")
	failIf(t, err != nil, err)
	failIf(t, len(table.Rows) != count, name, len(table.Rows))
	t.Logf("%s f32=%v: rows=%d", name, is32[T](), len(table.Rows))
	for _, row := range table.Rows {
		got := run(t, row)
		if row[0] == "error" {
			continue
		}
		scale, k := caseList[float64](row[6]), caseList[float64](row[5])[0]
		want := caseList[float64](row[oracle])
		failIf(t, len(got) != len(want), row)
		for i, o := range want {
			sc := scale[min(i, len(scale)-1)]
			failIf(t, !isFinite(got[i]) || math.Abs(float64(got[i])-o) > k*float64(epsilon[T]())*sc, row, i, got[i], o)
		}
	}
}

func choleskyExtraRow[T Float](t *testing.T, row []string) []T {
	p := strings.Split(row[2], ";")
	n, l, v := matrixInt(p[0]), caseList[T](p[1]), caseList[T](p[2])
	if row[0] == "error" {
		out := make([]T, matrixInt(p[3]))
		calls := map[string]func() error{
			"all":     func() error { _, err := CholeskyLogdet(l, n); return err },
			"inverse": func() error { return CholeskyInverse(l, n, out) },
			"update":  func() error { return CholeskyRank1Update(l, n, v) },
		}
		for name, call := range calls {
			if row[4] == "all" || name == row[4] {
				failIf(t, !errorMatches("InvalidInput:"+row[3], call()), row)
			}
		}
		return nil
	}
	got := make([]T, n*n)
	calls := map[string]func() error{
		"cholesky_logdet":       func() error { x, err := CholeskyLogdet(l, n); got = []T{x}; return err },
		"cholesky_inverse":      func() error { return CholeskyInverse(l, n, got) },
		"cholesky_rank1_update": func() error { copy(got, l); return CholeskyRank1Update(got, n, v) },
	}
	call, ok := calls[row[0]]
	failIf(t, !ok, row)
	failIf(t, call() != nil, row)
	return got
}
