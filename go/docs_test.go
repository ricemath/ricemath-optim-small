package optimsmall

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readText(t *testing.T, path string) string {
	t.Helper()
	return string(repoFile(t, path))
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
	sameLines(t, "docs/go.md", strings.Split(block, "\n"), want)
}

func sameLines(t *testing.T, name string, got, want []string) {
	t.Helper()
	for i := 0; i < len(want) || i < len(got); i++ {
		switch {
		case i >= len(got) || i >= len(want):
			t.Errorf("output line %d: %s %d lines, example %d lines", i+1, name, len(got), len(want))
			return
		case got[i] != want[i]:
			t.Errorf("output line %d: %s %q, example %q", i+1, name, got[i], want[i])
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

func readLocal(t *testing.T, name string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(name))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func untab(text string) []string {
	lines := strings.Split(text, "\n")
	for i, line := range lines {
		lines[i] = strings.TrimPrefix(line, "\t")
	}
	return lines
}

func TestReadmeSectionsInOrder(t *testing.T) {
	readme, pos := readLocal(t, "README.md"), 0
	for _, name := range strings.Fields("optimsmall Install Example Functions Errors Accuracy Versions Documentation Licence") {
		heading := "\n## " + name + "\n"
		if name == "optimsmall" {
			heading = "# optimsmall\n"
		}
		i := strings.Index(readme[pos:], heading)
		if i < 0 {
			t.Fatalf("README.md lacks %q after byte %d", name, pos)
		}
		pos += i + len(heading)
	}
	if !strings.Contains(readme, "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/optim-small.svg)](https://pkg.go.dev/ricemath.com/optim-small)") {
		t.Error("README.md lacks the badge")
	}
}

func TestReadmeExampleAndOutput(t *testing.T) {
	readme := readLocal(t, "README.md")
	part := regexp.MustCompile(`(?s)// docs:start\n(.*?)\n\s*// docs:end.*?// Output:\n((?:\t// [^\n]*\n?)+)`).FindStringSubmatch(readLocal(t, "example_test.go"))
	goBlock := regexp.MustCompile("(?s)```go\n(.*?)\n```").FindStringSubmatch(readme)
	textBlock := regexp.MustCompile("(?s)```text\n(.*?)\n```").FindStringSubmatch(readme)
	if part == nil || goBlock == nil || textBlock == nil {
		t.Fatal("missing marked example, go block or text block")
	}
	text := strings.Join(untab(goBlock[1]), "\n")
	for _, line := range untab(part[1]) {
		if !strings.Contains(text, line) {
			t.Errorf("README.md go block lacks the example line %q", line)
		}
	}
	var want []string
	for _, line := range strings.Split(strings.TrimSpace(part[2]), "\n") {
		want = append(want, strings.TrimPrefix(strings.TrimSpace(line), "// "))
	}
	sameLines(t, "README.md", strings.Split(textBlock[1], "\n"), want)
}

func TestDocLinksAreRelativeOrHTTPS(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]*)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(readLocal(t, name), -1) {
			file, _, _ := strings.Cut(m[1], "#")
			if strings.HasPrefix(file, "https://") {
				continue
			}
			if _, err := os.Stat(file); err != nil || strings.Contains(file, "://") {
				t.Errorf("%s: link %q is not https or a file in go/", name, m[1])
			}
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	log := readLocal(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(log)
	if m == nil || m[1] != Version || !strings.Contains(log, "go/v<version>") {
		t.Errorf("CHANGELOG.md top version %v, Version %q, or the tag form is missing", m, Version)
	}
}

func TestNoReplaceLines(t *testing.T) {
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	replace := regexp.MustCompile(`replace\s+ricemath\.com/optim-small`)
	for _, entry := range entries {
		if entry.IsDir() || entry.Name() == "docs_test.go" {
			continue
		}
		text := readLocal(t, entry.Name())
		if replace.MatchString(text) || strings.Contains(text, "github.com/ricemath/ricemath-optim-small-rust/go") {
			t.Errorf("%s names a replace line or the old module path", entry.Name())
		}
	}
}
