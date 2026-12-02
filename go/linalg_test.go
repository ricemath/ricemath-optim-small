package optimsmall

import (
	"errors"
	"math"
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
	if len(a) != len(b) {
		return false
	}
	for i, v := range a {
		if math.Float64bits(float64(v)) != math.Float64bits(float64(b[i])) {
			return false
		}
	}
	return true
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
	for _, row := range matrixTable[T](t, "cholesky_extras", 31).Rows {
		if row[0] == "error" {
			choleskyErrorRow[T](t, row)
			continue
		}
		choleskyExtraRow[T](t, row)
	}
}

func choleskyErrorRow[T Float](t *testing.T, row []string) {
	p := strings.Split(row[2], ";")
	n, l, v := matrixInt(p[0]), caseList[T](p[1]), caseList[T](p[2])
	out := make([]T, matrixInt(p[3]))
	for i := range out {
		out[i] = T(math.NaN())
	}
	beforeL, beforeV := append([]T(nil), l...), append([]T(nil), v...)
	results := make([]error, 0, 3)
	if row[4] == "all" {
		_, err := CholeskyLogdet(l, n)
		results = append(results, err)
	}
	if row[4] != "update" {
		results = append(results, CholeskyInverse(l, n, out))
	}
	if row[4] != "inverse" {
		results = append(results, CholeskyRank1Update(l, n, v))
	}
	for _, err := range results {
		failIf(t, !errorMatches("InvalidInput:"+row[3], err), row, err)
	}
	failIf(t, !sameMatrix(l, beforeL) || !sameMatrix(v, beforeV), row)
	for _, x := range out {
		failIf(t, !isNaN(x), row, out)
	}
}

func choleskyExtraRow[T Float](t *testing.T, row []string) {
	p := strings.Split(row[2], ";")
	n, l, v := matrixInt(p[0]), caseList[T](p[1]), caseList[T](p[2])
	got, a := make([]T, n*n), make([]T, n*n)
	bound := caseList[float64](row[5])[0] * float64(epsilon[T]()) * caseList[float64](row[6])[0]
	for i := range a {
		for k := 0; k <= min(i/n, i%n); k++ {
			a[i] += T(l[i/n*n+k] * l[i%n*n+k])
		}
	}
	switch row[0] {
	case "cholesky_logdet":
		x, err := CholeskyLogdet(l, n)
		failIf(t, err != nil, err)
		got = []T{x}
	case "cholesky_inverse":
		failIf(t, CholeskyInverse(l, n, got) != nil, row)
		for i := range a {
			sum := 0.0
			for k := 0; k < n; k++ {
				sum += float64(got[i/n*n+k]) * float64(a[k*n+i%n])
			}
			failIf(t, math.Abs(sum-selectValue(i/n == i%n, 1.0, 0.0)) > bound, row, sum)
		}
	case "cholesky_rank1_update":
		copy(got, l)
		failIf(t, CholeskyRank1Update(got, n, make([]T, n)) != nil || !sameMatrix(got, l), row)
		for i := range a {
			a[i] += T(v[i/n] * v[i%n])
		}
		failIf(t, CholeskyFactor(a, n) != nil || CholeskyRank1Update(got, n, v) != nil, row)
		for i := range a {
			if i%n <= i/n {
				failIf(t, float64(abs(got[i]-a[i])) > bound, row, i)
			}
		}
	default:
		t.Fatal(row)
	}
	for i, o := range caseList[float64](row[3]) {
		failIf(t, !isFinite(got[i]) || math.Abs(float64(got[i])-o) > bound, row, i, got[i], o)
	}
	for i, x := range caseList[float64](row[4]) {
		o := caseList[float64](row[3])[i]
		failIf(t, math.Abs(x-o) > 1e-2*(1+math.Abs(o)), row)
	}
}

func TestCholeskyFactorSolveProperties(t *testing.T) {
	choleskyProperties[float64](t)
	choleskyProperties[float32](t)
}

func choleskyProperties[T Float](t *testing.T) {
	for _, upper := range []T{2, T(math.NaN())} {
		a, b := []T{4, upper, 2, 3, 9}, []T{2, 1, 8}
		failIf(t, CholeskyFactor(a, 2) != nil || CholeskySolve(a, 2, b) != nil, a, b)
		failIf(t, !sameMatrix(a, []T{2, upper, 1, sqrt(T(2)), 9}) || !sameMatrix(b, []T{.5, 0, 8}), a, b)
	}
	a, b := []T{1, 2, 3, 2, 5, 10, 3, 10, 26}, []T{6, 17, 39}
	failIf(t, CholeskyFactor(a, 3) != nil || CholeskySolve(a, 3, b) != nil, a, b)
	failIf(t, !sameMatrix(a, []T{1, 2, 3, 2, 1, 10, 3, 4, 1}) || !sameMatrix(b, []T{1, 1, 1}), a, b)
	for _, item := range []struct {
		a      []T
		column int
	}{{[]T{1, 2, 2, 1}, 1}, {[]T{0, 1, 1, 1}, 0}, {[]T{-1, 0, 0, 1}, 0}, {[]T{T(math.NaN()), 0, 0, 1}, 0}} {
		err := CholeskyFactor(item.a, 2)
		failIf(t, !errorMatches("NotPositiveDefinite", err), err)
		// errorMatches checks the sentinel; this checks the typed pivot detail.
		var pivot *NotPositiveDefiniteError
		failIf(t, !errors.As(err, &pivot) || pivot.Column != item.column, err)
	}
	for _, item := range []struct {
		l, b []T
		n    int
	}{{[]T{1, 0, 0, 1}, []T{3, -4, 5}, 2}, {[]T{1}, []T{7}, 1}} {
		before := append([]T(nil), item.b...)
		failIf(t, CholeskySolve(item.l, item.n, item.b) != nil || !sameMatrix(before, item.b), item)
	}
	eye, short := []T{1, 0, 0, 1}, []T{8}
	for _, item := range []struct {
		err  error
		name string
	}{
		{CholeskyFactor([]T{1}, 0), "n"},
		{CholeskyFactor([]T{4, 2, 2}, 2), "a"},
		{CholeskySolve([]T{1}, 0, short), "n"},
		{CholeskySolve([]T{1}, 2, short), "l"},
		{CholeskySolve(eye, 2, short), "b"},
		{CholeskySolve[T](nil, 0, nil), "n"},
		{CholeskyFactor[T](nil, int(^uint(0)>>1)), "a"},
		{CholeskySolve[T](nil, int(^uint(0)>>1), nil), "l"},
		{CholeskyFactor([]T{1}, -1), "n"},
	} {
		failIf(t, !errorMatches("InvalidInput:"+item.name, item.err), item)
	}
	failIf(t, short[0] != 8, short)
}

func TestCholeskyInverseRank1UpdateTrailingBuffers(t *testing.T) {
	choleskyBuffers[float64](t)
	choleskyBuffers[float32](t)
}

func choleskyBuffers[T Float](t *testing.T) {
	l, v, out := []T{2, T(math.NaN()), 1, 2, 19}, []T{1, 2, T(math.NaN())}, []T{0, 0, 0, 0, 23}
	failIf(t, CholeskyInverse(l, 2, out) != nil || out[4] != 23, l, out)
	failIf(t, CholeskyRank1Update(l, 2, v) != nil || !isNaN(l[1]) || l[4] != 19 || !isNaN(v[2]), l, v)
	short := []T{4, 2, 2}
	failIf(t, !errorMatches("InvalidInput:a", CholeskyFactor(short, 2)) || !sameMatrix(short, []T{4, 2, 2}), short)
}
