#!/usr/bin/env bash
# Gate of the PHP package: generator check, build, syntax, tests and the example of the page.
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || dirname "$(dirname "$(readlink -f "$0")")")"

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

if ! php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);'; then
  echo "FAIL: PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')"
  exit 1
fi
if [ "$(php -d ffi.enable=1 -r 'echo extension_loaded("ffi") ? "yes" : "no";')" != "yes" ]; then
  echo "FAIL: the PHP extension ffi is not loaded"
  exit 1
fi

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-optim-small-capi
LIB="$PWD/target/release/libricemath_optim_small_capi.so"
mkdir -p target/php

# The replay data is the committed file tests/fixtures/cases.tsv, the data of the Java step.
for f in $(find php/src php/tests -name '*.php' | sort); do
  php -l "$f" >/dev/null
done

for t in coverage replay errors loader page; do
  RICEMATH_OPTIM_SMALL_LIB="$LIB" php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$t.php"
done
echo "PHP package tests passed"
