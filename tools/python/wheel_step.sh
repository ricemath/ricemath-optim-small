#!/usr/bin/env bash
# Wheel step of tools/gate.sh: build the pyrmoptimsmall wheel with maturin (the pyo3 module and the
# ctypes layer with the C library of capi/), install it in a fresh virtual environment and replay the
# fixtures through the pyo3 module. Run from the repository root; J holds the cargo job flags.
set -euo pipefail
J=${J:--j 2}
cmp LICENSE-MIT python/LICENSE-MIT || { echo "python/LICENSE-MIT differs from LICENSE-MIT"; exit 1; }
cmp LICENSE-APACHE python/LICENSE-APACHE || { echo "python/LICENSE-APACHE differs from LICENSE-APACHE"; exit 1; }
case "$(uname -s)" in
  Darwin) LIB_NAME=libricemath_optim_small_capi.dylib ;;
  *) LIB_NAME=libricemath_optim_small_capi.so ;;
esac
root=$PWD
rm -rf target/wheels target/wheel-venv target/wheel-run python/pyrmoptimsmall/_lib
rm -f python/pyrmoptimsmall/_native_pyo3*.so
mkdir -p target/wheels target/wheel-run target/python python/pyrmoptimsmall/_lib
trap 'rm -rf "$root/python/pyrmoptimsmall/_lib"' EXIT
# shellcheck disable=SC2086 # J is a list of flags.
cargo build --offline --locked $J --release -p ricemath-optim-small-capi
cp "target/release/$LIB_NAME" python/pyrmoptimsmall/_lib/
# shellcheck disable=SC2086 # J is a list of flags.
maturin build --quiet --release --offline --locked $J -m python/pyproject.toml -o target/wheels
rm -rf python/pyrmoptimsmall/_lib
shopt -s nullglob
wheels=(target/wheels/pyrmoptimsmall-0.1.0-cp311-abi3-*.whl)
shopt -u nullglob
[ "${#wheels[@]}" -eq 1 ] || { echo "expected one pyrmoptimsmall-0.1.0-cp311-abi3-*.whl, found ${#wheels[@]}"; exit 1; }
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "${wheels[0]}"
# shellcheck disable=SC2086 # J is a list of flags.
cargo run --offline --locked $J --quiet -p ricemath-optim-small-wasm --example fixture_results > target/python/fixture_results.tsv
(
  cd target/wheel-run
  env -u RICEMATH_OPTIM_SMALL_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
    RICEMATH_OPTIM_SMALL_RESULTS="$root/target/python/fixture_results.tsv" \
    RICEMATH_OPTIM_SMALL_REQUIRE_PYO3=1 RICEMATH_OPTIM_SMALL_WHEEL="$root/${wheels[0]}" \
    "$root/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider \
    "$root/python/tests/test_replay.py" "$root/python/tests/test_bdd_pyo3_wheel.py"
)
echo "wheel ${wheels[0]}: pyo3 module and ctypes layer installed and replayed"
