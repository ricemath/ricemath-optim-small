#!/usr/bin/env bash
# Wheel step of tools/gate.sh: build the pyrmathoptimsmall wheel with maturin (the pyo3 module and the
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
rm -rf target/wheels target/wheel-venv target/wheel-run python/pyrmathoptimsmall/_lib
rm -f python/pyrmathoptimsmall/_native_pyo3*.so
mkdir -p target/wheels target/wheel-run target/python python/pyrmathoptimsmall/_lib
trap 'rm -rf "$root/python/pyrmathoptimsmall/_lib"' EXIT
# shellcheck disable=SC2086 # J is a list of flags.
cargo build --offline --locked $J --release -p ricemath-optim-small-capi
cp "target/release/$LIB_NAME" python/pyrmathoptimsmall/_lib/
bash tools/python/stage_licences.sh
# shellcheck disable=SC2086 # J is a list of flags.
(cd python && maturin build --quiet --release --offline --locked $J -o ../target/wheels)
rm -rf python/pyrmathoptimsmall/_lib
shopt -s nullglob
wheels=(target/wheels/pyrmathoptimsmall-0.1.2-cp311-abi3-*.whl)
shopt -u nullglob
[ "${#wheels[@]}" -eq 1 ] || { echo "expected one pyrmathoptimsmall-0.1.2-cp311-abi3-*.whl, found ${#wheels[@]}"; exit 1; }
python3 -I tools/python/check_wheel_licences.py target/wheels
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
