#!/usr/bin/env bash
# Builds the files of the npm package @ricemath/optim-small into wasm/js/: the WebAssembly module
# (wasm32-unknown-unknown, release) as optim-small.wasm, and the licence files of the repository root.
# The copied files are git-ignored; never commit them. Run from anywhere: wasm/build-npm.sh
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml
cp target/wasm32-unknown-unknown/release/ricemath_optim_small_wasm.wasm wasm/js/optim-small.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
