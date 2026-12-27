#!/usr/bin/env bash
# Copies the licence files of the repository root into python/, so that maturin ships them in each wheel
# (pyproject license-files). Run from the repository root before every `maturin build`; stops when a file is missing.
set -euo pipefail
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  [ -f "$f" ] || { echo "stage_licences: missing $f in the repository root"; exit 1; }
  cp "$f" "python/$f"
done
echo "stage_licences: LICENSE-MIT, LICENSE-APACHE and NOTICE copied into python/"
