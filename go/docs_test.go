package optimsmall

import (
	"io/fs"
	"os"
	"regexp"
	"strings"
	"testing"
)

func readText(t *testing.T, path string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS(".."), path)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc, source := readText(t, "docs/go.md"), readText(t, "go/example_test.go")
	parts := regexp.MustCompile(`(?s)// docs:start\n(.*?)\n\s*// docs:end`).FindAllStringSubmatch(source, -1)
	if len(parts) != 2 {
		t.Fatalf("marked parts: %d", len(parts))
	}
	for _, part := range parts {
		lines := make([]string, 0, 32)
		for _, line := range strings.Split(part[1], "\n") {
			lines = append(lines, strings.TrimPrefix(line, "\t"))
		}
		if !strings.Contains(doc, "```go\n"+strings.Join(lines, "\n")+"\n```") {
			t.Errorf("docs/go.md lacks the go block:\n%s", strings.Join(lines, "\n"))
		}
	}
	var want []string
	for _, example := range regexp.MustCompile(`(?s)// docs:start.*?// Output:\n((?:\t// [^\n]*\n?)+)`).FindAllStringSubmatch(source, -1) {
		for _, line := range strings.Split(strings.TrimSpace(example[1]), "\n") {
			want = append(want, strings.TrimPrefix(strings.TrimSpace(line), "// "))
		}
	}
	_, after, found := strings.Cut(doc, "<!-- expected output of go/example_test.go -->\n")
	block, _, _ := strings.Cut(strings.TrimPrefix(after, "\n```text\n"), "\n```")
	if !found || !strings.HasPrefix(after, "\n```text\n") {
		t.Fatal("docs/go.md lacks the expected output block")
	}
	got := strings.Split(block, "\n")
	for i := 0; i < len(want) || i < len(got); i++ {
		switch {
		case i >= len(got) || i >= len(want):
			t.Errorf("output line %d: document %d lines, example %d lines", i+1, len(got), len(want))
			return
		case got[i] != want[i]:
			t.Errorf("output line %d: document %q, example %q", i+1, got[i], want[i])
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := readText(t, "docs/go.md")
	for _, name := range strings.Fields(`Golden BracketMin BrentMin Covariance CovarianceUnscaled StandardErrors Correlation
		GradientRichardson DerivativeRichardson GradientFd JacobianFd HessianFd CholeskyFactor CholeskySolve CholeskyLogdet
		CholeskyInverse CholeskyRank1Update LmWorkLen LmRobustWorkLen LevenbergMarquardt LevenbergMarquardtFd
		LevenbergMarquardtWeighted LevenbergMarquardtRobust NelderMeadWorkLen NelderMead NelderMeadBounded PowellWorkLen Powell PowellBounded`) {
		if !regexp.MustCompile("`" + name + "`").MatchString(doc) {
			t.Errorf("docs/go.md does not name %s", name)
		}
	}
}
