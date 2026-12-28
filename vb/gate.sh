#!/usr/bin/env bash
# Gate of the Visual Basic package: build, tests and the examples of the page.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$(readlink -f "$0")")/.."
for tool in python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || { echo "FAIL: Visual Basic: $tool is not installed"; exit 1; }
done

echo "== Visual Basic: build the C library"
cargo build --release --offline --locked -p ricemath-optim-small-capi
lib="$PWD/target/release/libricemath_optim_small_capi.so"
[ -f "$lib" ] || { echo "FAIL: Visual Basic: $lib was not built"; exit 1; }

echo "== Visual Basic: the examples of the page"
rm -rf target/vb
mkdir -p target/vb/nosrc target/vb/page
python3 -I - <<'PY'
import re
from pathlib import Path

text = Path("vb/README.md").read_text(encoding="utf-8")
count = 0
for title in ("Example", "How to read an error"):
    start = text.index("\n## " + title + "\n")
    end = text.find("\n## ", start + 1)
    body = text[start:end]
    code = re.search(r"```vb\n(.*?)```", body, re.DOTALL)
    want = re.search(r"\nOutput:\n\n```text\n(.*?)```", body, re.DOTALL)
    if not code or not want:
        raise SystemExit("FAIL: Visual Basic: no example or no output in the section " + title)
    folder = Path("target/vb/page") / str(count)
    folder.mkdir(parents=True)
    (folder / "Program.vb").write_text(code.group(1), encoding="utf-8")
    (folder / "expected.txt").write_text(want.group(1), encoding="utf-8")
    (folder / "Page.vbproj").write_text(
        '<Project Sdk="Microsoft.NET.Sdk">\n  <PropertyGroup>\n'
        "    <OutputType>Exe</OutputType>\n    <TargetFramework>net10.0</TargetFramework>\n"
        "    <OptionStrict>On</OptionStrict>\n    <OptionExplicit>On</OptionExplicit>\n"
        "    <OptionInfer>On</OptionInfer>\n    <RootNamespace>Page</RootNamespace>\n"
        "  </PropertyGroup>\n  <ItemGroup>\n"
        '    <ProjectReference Include="../../../../csharp/src/RiceMath.OptimSmall.csproj" />\n'
        "  </ItemGroup>\n</Project>\n",
        encoding="utf-8",
    )
    count += 1
PY

nosrc="$PWD/target/vb/nosrc"
build() {
  dotnet build "$1" -c Release -warnaserror -p:RestoreSources="$nosrc" --nologo -v q
}

echo "== Visual Basic: build"
build vb/example/Example.vbproj
build vb/tests/RiceMath.OptimSmall.Vb.Tests.vbproj
for dir in target/vb/page/*/; do
  build "${dir}Page.vbproj"
done

echo "== Visual Basic: tests"
RICEMATH_OPTIM_SMALL_LIB="$lib" dotnet target/vb/RiceMath.OptimSmall.Vb.Tests/bin/Release/net10.0/RiceMath.OptimSmall.Vb.Tests.dll

echo "== Visual Basic: the example and the examples of the page"
RICEMATH_OPTIM_SMALL_LIB="$lib" dotnet target/vb/Example/bin/Release/net10.0/Example.dll > target/vb/example.txt
diff target/vb/page/0/expected.txt target/vb/example.txt || { echo "FAIL: Visual Basic: the output of vb/example differs from the page"; exit 1; }
for dir in target/vb/page/*/; do
  RICEMATH_OPTIM_SMALL_LIB="$lib" dotnet "${dir}bin/Release/net10.0/Page.dll" > "${dir}actual.txt"
  diff "${dir}expected.txt" "${dir}actual.txt" || { echo "FAIL: Visual Basic: the output of the page example differs"; exit 1; }
done
echo "Visual Basic: ok"
