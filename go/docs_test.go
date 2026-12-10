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

func readLocal(t *testing.T, name string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(name))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func firstExample(t *testing.T) (code, output []string) {
	t.Helper()
	source := readLocal(t, "example_test.go")
	part := regexp.MustCompile(`(?s)// docs:start\n(.*?)\n\s*// docs:end.*?// Output:\n((?:\t// [^\n]*\n?)+)`).FindStringSubmatch(source)
	if part == nil {
		t.Fatal("example_test.go has no marked example")
	}
	for _, line := range strings.Split(part[1], "\n") {
		code = append(code, strings.TrimPrefix(line, "\t"))
	}
	for _, line := range strings.Split(strings.TrimSpace(part[2]), "\n") {
		output = append(output, strings.TrimPrefix(strings.TrimSpace(line), "// "))
	}
	return code, output
}

func TestReadmeSectionsInOrder(t *testing.T) {
	readme := readLocal(t, "README.md")
	pos := 0
	headings := []string{
		"# optimsmall\n", "\n## Install\n", "\n## Example\n", "\n## Functions\n", "\n## Errors\n",
		"\n## Accuracy\n", "\n## Versions\n", "\n## Documentation\n", "\n## Licence\n",
	}
	for _, heading := range headings {
		i := strings.Index(readme[pos:], heading)
		if i < 0 {
			t.Fatalf("README.md lacks %q after byte %d", strings.TrimSpace(heading), pos)
		}
		pos += i + len(heading)
	}
	if !strings.Contains(readme, "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/optim-small.svg)](https://pkg.go.dev/ricemath.com/optim-small)") {
		t.Error("README.md lacks the badge")
	}
}

func TestReadmeExampleAndOutput(t *testing.T) {
	readme := readLocal(t, "README.md")
	code, want := firstExample(t)
	goBlock := regexp.MustCompile("(?s)```go\n(.*?)\n```").FindStringSubmatch(readme)
	textBlock := regexp.MustCompile("(?s)```text\n(.*?)\n```").FindStringSubmatch(readme)
	if goBlock == nil || textBlock == nil {
		t.Fatal("README.md lacks the go block or the text block")
	}
	body := make([]string, 0, 32)
	for _, line := range strings.Split(goBlock[1], "\n") {
		body = append(body, strings.TrimPrefix(line, "\t"))
	}
	text := strings.Join(body, "\n")
	for _, line := range code {
		if !strings.Contains(text, line) {
			t.Errorf("README.md go block lacks the example line %q", line)
		}
	}
	got := strings.Split(textBlock[1], "\n")
	for i := 0; i < len(want) || i < len(got); i++ {
		if i >= len(got) || i >= len(want) {
			t.Fatalf("output line %d: README.md %d lines, example %d lines", i+1, len(got), len(want))
		}
		if got[i] != want[i] {
			t.Errorf("output line %d: README.md %q, example %q", i+1, got[i], want[i])
		}
	}
}

func TestDocLinksAreRelativeOrHTTPS(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]*)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(readLocal(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, "://") {
				t.Errorf("%s: link %q is not https", name, target)
				continue
			}
			file, _, _ := strings.Cut(target, "#")
			if _, err := os.Stat(file); err != nil {
				t.Errorf("%s: link %q names no file in go/", name, target)
			}
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	log := readLocal(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(log)
	if m == nil || m[1] != Version {
		t.Errorf("top version of CHANGELOG.md is %v, Version is %q", m, Version)
	}
	if !strings.Contains(log, "go/v<version>") {
		t.Error("CHANGELOG.md lacks the tag form go/v<version>")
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
