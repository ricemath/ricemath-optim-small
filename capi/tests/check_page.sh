#!/bin/sh
# Checks the examples of docs/c-api.md. Each fenced c block is a complete C99 program.
# The fenced text block after it is its printed output. This script builds each program
# against the static library, runs it and compares the output with the text block.
# Usage: capi/tests/check_page.sh docs/c-api.md target/release/libricemath_optim_small_capi.a target/capi/page
set -eu
page=$1
lib=$2
out=$3
mkdir -p "$out"
awk -v out="$out" '
  $0 == "```c" { mode = "c"; n++; file = sprintf("%s/%02d.c", out, n); printf "" > file; next }
  $0 == "```text" && n > 0 && !seen[n]++ { mode = "t"; file = sprintf("%s/%02d.expected", out, n); printf "" > file; next }
  $0 == "```" { mode = ""; close(file); next }
  mode != "" { print > file }
  END { print n > (out "/count") }
' "$page"
count=$(cat "$out/count")
test "$count" -ge 15
for c in "$out"/*.c; do
  base=${c%.c}
  test -s "$base.expected"
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include "$c" "$lib" -ldl -lpthread -lm -o "$base.bin"
  "$base.bin" > "$base.actual"
  diff -u "$base.expected" "$base.actual"
done
echo "check_page: $count examples ok"
