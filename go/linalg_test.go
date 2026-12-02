package optimsmall

import (
	"math"
	"slices"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-optim-small-rust/go/internal/fixture"
)

func matrixInt(s string) int {
	n, err := strconv.Atoi(s)
	if err != nil {
		return int(^uint(0) >> 1)
	}
	return n
}

func sameMatrix[T Float](a, b []T) bool {
	return slices.EqualFunc(a, b, func(x, y T) bool { return math.Float64bits(float64(x)) == math.Float64bits(float64(y)) })
}

func matrixTable[T Float](t *testing.T, name string, count int) *fixture.Table {
	t.Helper()
	suffix := selectValue(is32[T](), "_f32", "")
	table, err := fixture.Read("../tests/data/" + name + suffix + ".tsv")
	failIf(t, err != nil, err)
	failIf(t, len(table.Rows) != count, name, len(table.Rows))
	t.Logf("%s f32=%v: rows=%d", name, is32[T](), len(table.Rows))
	return table
}

// Given the generated matrices, when factored and solved, then every O/X/error row passes.
func TestCholeskyFactorSolveReplay(t *testing.T) {
	replayCholesky[float64](t)
	replayCholesky[float32](t)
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
	for _, row := range matrixTable[T](t, name, count).Rows {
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
		beforeL, beforeV := append([]T(nil), l...), append([]T(nil), v...)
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
		failIf(t, !sameMatrix(l, beforeL) || !sameMatrix(v, beforeV), row)
		return nil
	}
	got := make([]T, n*n)
	var err error
	switch row[0] {
	case "cholesky_logdet":
		got = make([]T, 1)
		got[0], err = CholeskyLogdet(l, n)
	case "cholesky_inverse":
		err = CholeskyInverse(l, n, got)
	case "cholesky_rank1_update":
		copy(got, l)
		err = CholeskyRank1Update(got, n, v)
	default:
		t.Fatal(row)
	}
	failIf(t, err != nil, row, err)
	return got
}
