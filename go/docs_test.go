package optimsmall

import (
	"fmt"
	"os"
	"os/exec"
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

func TestReadmeSectionsInOrder(t *testing.T) {
	readme, pos := readLocal(t, "README.md"), 0
	for _, name := range strings.Fields("Install Quick-start Functions Errors Number-types Accuracy Release-notes Help Technical-notes") {
		heading := "\n## " + strings.ReplaceAll(name, "-", " ") + "\n"
		i := strings.Index(readme[pos:], heading)
		if i < 0 {
			t.Fatalf("README.md lacks %q after byte %d", heading, pos)
		}
		pos += i + len(heading)
	}
	if !strings.HasPrefix(readme, "# optimsmall, for Go\n") {
		t.Error("README.md lacks its title")
	}
}

// examplePair is one example block of a page and the printed result that follows it.
type examplePair struct{ code, output string }

// fenced reads the next fenced block with the given tag from line i. It removes the indent of the fence.
func fenced(lines []string, i int, tag string) (text string, next int, found bool) {
	for ; i < len(lines); i++ {
		if strings.TrimSpace(lines[i]) != "```"+tag {
			continue
		}
		indent := lines[i][:len(lines[i])-len(strings.TrimLeft(lines[i], " "))]
		var body []string
		for i++; i < len(lines) && strings.TrimSpace(lines[i]) != "```"; i++ {
			body = append(body, strings.TrimPrefix(lines[i], indent))
		}
		return strings.Join(body, "\n"), i + 1, true
	}
	return "", i, false
}

// examplePairs returns each block of the language with the text block that follows it.
func examplePairs(doc, tag string) []examplePair {
	lines, pairs := strings.Split(doc, "\n"), []examplePair(nil)
	for i := 0; ; {
		code, next, found := fenced(lines, i, tag)
		if !found {
			return pairs
		}
		if strings.HasPrefix(code, "func ") {
			i = next
			continue
		}
		out, after, ok := fenced(lines, next, "text")
		if !ok {
			return pairs
		}
		pairs, i = append(pairs, examplePair{code, out}), after
	}
}

func TestReadmeExamplesRun(t *testing.T) {
	pairs := examplePairs(readLocal(t, "README.md"), "go")
	if len(pairs) < 30 {
		t.Fatalf("README.md has %d examples", len(pairs))
	}
	var parts []string
	var want []string
	for _, pair := range pairs {
		if strings.HasPrefix(pair.code, "package main") {
			if got := runGo(t, pair.code); got != pair.output {
				t.Errorf("program printed %q, README.md shows %q", got, pair.output)
			}
			continue
		}
		parts, want = append(parts, pair.code), append(want, pair.output)
	}
	var program strings.Builder
	program.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\t\"math\"\n\n\toptimsmall \"ricemath.com/optim-small\"\n)\n\nvar (\n\t_ = errors.New\n\t_ = math.Pi\n)\n\n")
	for i, code := range parts {
		fmt.Fprintf(&program, "func ex%d() {\n", i)
		for _, line := range strings.Split(code, "\n") {
			program.WriteString("\t" + line + "\n")
		}
		program.WriteString("}\n\n")
	}
	program.WriteString("func main() {\n")
	for i := range parts {
		fmt.Fprintf(&program, "\tfmt.Println(\"=== %d\")\n\tex%d()\n", i, i)
	}
	program.WriteString("}\n")
	got := strings.Split(runGo(t, program.String()), "=== ")[1:]
	if len(got) != len(want) {
		t.Fatalf("%d outputs, %d examples", len(got), len(want))
	}
	for i, out := range got {
		if _, text, _ := strings.Cut(out, "\n"); strings.TrimRight(text, "\n") != want[i] {
			t.Errorf("example %d printed %q, README.md shows %q", i, text, want[i])
		}
	}
}

// runGo runs a main program inside this module and returns its output without the final newline.
func runGo(t *testing.T, source string) string {
	t.Helper()
	dir, err := os.MkdirTemp(".", "doctmp")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		if rmErr := os.RemoveAll(dir); rmErr != nil {
			t.Errorf("remove %s: %v", dir, rmErr)
		}
	})
	if err = os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run: %v\n%s", err, out)
	}
	return strings.TrimRight(string(out), "\n")
}

func TestPerlPageShowsTheSameResults(t *testing.T) {
	var goFn, perlFn []examplePair
	for _, pair := range examplePairs(readLocal(t, "README.md"), "go") {
		if !strings.HasPrefix(pair.code, "package main") {
			goFn = append(goFn, pair)
		}
	}
	for _, pair := range examplePairs(string(repoFile(t, "docs/perl.md")), "perl") {
		if !strings.HasPrefix(pair.code, "#!") {
			perlFn = append(perlFn, pair)
		}
	}
	if len(goFn) != len(perlFn) || len(goFn) == 0 {
		t.Fatalf("Go page has %d function examples, Perl page has %d", len(goFn), len(perlFn))
	}
	for i := range goFn {
		if goFn[i].output != perlFn[i].output {
			t.Errorf("example %d: Go page shows %q, Perl page shows %q", i, goFn[i].output, perlFn[i].output)
		}
	}
}

// withoutCode removes the fenced code blocks of a page.
func withoutCode(text string) string {
	return regexp.MustCompile("(?s)\n *```.*?\n *```").ReplaceAllString(text, "")
}

func TestDocLinksAreRelativeOrHTTPS(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]*)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(withoutCode(readLocal(t, name)), -1) {
			file, _, _ := strings.Cut(m[1], "#")
			if file == "" || strings.HasPrefix(file, "https://") {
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
	if len(m) < 2 || m[1] != Version || !strings.Contains(log, "go/v<version>") {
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
