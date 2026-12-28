#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || { echo "FAIL: Kotlin: $tool is not installed"; exit 1; }
done
stdlib="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "FAIL: Kotlin: kotlin-stdlib.jar is not at $stdlib"; exit 1; }

echo "== Kotlin: the generated files are current"
python3 -I tools/gen_kotlin.py --check

echo "== Kotlin: build the C library"
cargo build --release --offline --locked -p ricemath-optim-small-capi
lib="$PWD/target/release/libricemath_optim_small_capi.so"
[ -f "$lib" ] || { echo "FAIL: Kotlin: $lib was not built"; exit 1; }

echo "== Kotlin: compile"
rm -rf target/kotlin
mkdir -p target/kotlin/java target/kotlin/classes target/kotlin/test target/kotlin/example
javac --release 22 -d target/kotlin/java $(find java/src/main/java -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes \
  $(find kotlin/src/main/kotlin -name '*.kt' | sort)
path="target/kotlin/java:target/kotlin/classes:$stdlib"
kotlinc -Werror -jvm-target 22 -cp "$path" -d target/kotlin/test \
  $(find kotlin/src/test/kotlin -name '*.kt' | sort)

echo "== Kotlin: tests"
for t in coverage replay errors page; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.optim-small.lib="$lib" \
    -cp "$path:target/kotlin/test" TestMainKt "$t"
done

echo "== Kotlin: the examples of the page"
python3 -I - <<'PY'
import re
from pathlib import Path

text = Path("kotlin/README.md").read_text(encoding="utf-8")
count = 0
for title in ("Example", "How to read an error"):
    start = text.index("\n## " + title + "\n")
    end = text.find("\n## ", start + 1)
    body = text[start:end]
    code = re.search(r"```kotlin\n(.*?)```", body, re.DOTALL)
    want = re.search(r"\nOutput:\n\n```text\n(.*?)```", body, re.DOTALL)
    if not code or not want:
        raise SystemExit("FAIL: Kotlin: no example or no output in the section " + title)
    folder = Path("target/kotlin/example") / str(count)
    folder.mkdir(parents=True)
    (folder / "Example.kt").write_text(code.group(1), encoding="utf-8")
    (folder / "expected.txt").write_text(want.group(1), encoding="utf-8")
    count += 1
PY
for dir in target/kotlin/example/*/; do
  kotlinc -Werror -jvm-target 22 -cp "$path" -d "${dir}out" "${dir}Example.kt"
  java --enable-native-access=ALL-UNNAMED -Dricemath.optim-small.lib="$lib" \
    -cp "$path:${dir}out" ExampleKt > "${dir}actual.txt"
  diff "${dir}expected.txt" "${dir}actual.txt" || { echo "FAIL: Kotlin: the output of the example differs"; exit 1; }
done
echo "Kotlin: ok"
