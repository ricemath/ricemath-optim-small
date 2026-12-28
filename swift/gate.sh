#!/usr/bin/env bash
# Swift gate: generated files are current, the package builds without a warning, the tests run,
# and the example of the page gives the output of the page.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { echo "swift gate: $*" >&2; exit 1; }

echo "== Swift: generated files are current"
python3 -I tools/gen_swift.py --check

echo "== Swift: build the C library"
cargo build --release --offline --locked -p ricemath-optim-small-capi
LIB="$PWD/target/release"
[ -f "$LIB/libricemath_optim_small_capi.so" ] || fail "the C library was not built"
! grep -q unsafeFlags swift/Package.swift || fail "Package.swift has unsafeFlags"

echo "== Swift: tests"
mkdir -p target/swift
LINK=(-Xlinker -L -Xlinker "$LIB" -Xlinker -rpath -Xlinker "$LIB")
swift test --package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors "${LINK[@]}" 2>&1 | tee target/swift/test.log
total=$(grep -E "Test Suite 'All tests'" -A1 target/swift/test.log | grep -oE "Executed [0-9]+" | head -1 | grep -oE "[0-9]+" || true)
[ -n "$total" ] && [ "$total" -gt 0 ] || fail "no executed test"
grep -qE "Executed ${total} tests?, with 0 failures \(0 unexpected\)" target/swift/test.log || fail "tests failed"
! grep -qiE "skipped|XCTSkip" target/swift/test.log || fail "a test was skipped"

echo "== Swift: the example of the page"
swift build --package-path swift --scratch-path "$PWD/target/swift" -Xswiftc -warnings-as-errors "${LINK[@]}"
python3 -I - <<'PY'
import re
from pathlib import Path

page = Path("swift/README.md").read_text(encoding="utf-8")
code = re.search(r"## Example\n\n```swift\n(.*?)```\n\nOutput:\n\n```text\n(.*?)```", page, re.DOTALL)
if code is None:
    raise SystemExit("swift gate: the page has no example with output")
Path("target/swift/example-source.swift").write_text(code.group(1), encoding="utf-8")
Path("target/swift/example-want.txt").write_text(code.group(2), encoding="utf-8")
PY
cmp -s target/swift/example-source.swift swift/Sources/RiceMathOptimSmallExample/main.swift || fail "the example of the page is not the program RiceMathOptimSmallExample"
"$PWD/target/swift/debug/RiceMathOptimSmallExample" > target/swift/example-got.txt
cmp target/swift/example-want.txt target/swift/example-got.txt || fail "the output of the example differs from the page"
echo "Swift gate ok: $total tests, example output equals the page"
