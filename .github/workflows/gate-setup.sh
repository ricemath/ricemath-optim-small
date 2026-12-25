#!/usr/bin/env bash
# Install prerequisites on the CI runner before the offline gate.
set -euo pipefail
cd "$(dirname "$0")/../.."

sudo apt-get update
sudo apt-get install -y gnat gprbuild libaunit22-dev alire build-essential clang-tidy cppcheck octave liboctave-dev libffi-platypus-perl libperl-critic-perl libtest2-suite-perl perltidy r-base r-cran-testthat gfortran gnucobol3 openjdk-22-jdk-headless
alr install gnatcheck
alr install gnatformat
alr install gnatprove
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 fpm==0.14.0
if [ -n "${GITHUB_PATH:-}" ]; then
  printf '%s\n' "$HOME/.local/bin" "$HOME/.alire/bin" "$(go env GOPATH)/bin" >> "$GITHUB_PATH"
fi
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
