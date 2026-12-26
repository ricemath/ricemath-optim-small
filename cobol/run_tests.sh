#!/bin/sh
# Build and run the COBOL tests over the static C library. Needs cobc 3 or later.
# Usage: cobol/run_tests.sh [folder with libricemath_optim_small_capi.a]
set -eu
here=$(cd "$(dirname "$0")" && pwd)
lib=$(cd "${1:-$here/../target/release}" && pwd)
mkdir -p "${RM_COBOL_OUT:-$here/../target/cobol}"
out=$(cd "${RM_COBOL_OUT:-$here/../target/cobol}" && pwd)
cd "$here"
cobc -x -free -fstatic-call -I copybooks -o "$out/check" tests/check.cob tests/callbacks.cob \
  "$lib/libricemath_optim_small_capi.a" -ldl -lpthread -lm
"$out/check"
cobc -x -free -fstatic-call -I copybooks -o "$out/extra" tests/extra.cob tests/callbacks2.cob \
  shim/rmcobol_shim.c "$lib/libricemath_optim_small_capi.a" -ldl -lpthread -lm
"$out/extra"
cobc -x -free -fstatic-call -I copybooks -o "$out/bfgs" tests/bfgs.cob tests/callbacks3.cob shim/rmcobol_shim.c \
  "$lib/libricemath_optim_small_capi.a" -ldl -lpthread -lm
"$out/bfgs"
cobc -x -free -fstatic-call -I copybooks -o "$out/nnls" tests/nnls.cob \
  "$lib/libricemath_optim_small_capi.a" -ldl -lpthread -lm
"$out/nnls"
cobc -x -free -fstatic-call -I copybooks -o "$out/example" examples/example.cob \
  shim/rmcobol_shim.c "$lib/libricemath_optim_small_capi.a" -ldl -lpthread -lm
"$out/example" > "$out/example.out"
cat "$out/example.out"
cobc -x -free -fstatic-call -I copybooks -o "$out/odr" tests/odr.cob \
  "$lib/libricemath_optim_small_capi.a" -ldl -lpthread -lm
"$out/odr"
