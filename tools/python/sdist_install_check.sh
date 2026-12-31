#!/usr/bin/env bash
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
# Installs the pyrmathoptimsmall source package in a new virtual environment outside the repository,
# with no built C library, checks that the ctypes layer loaded the module file, and replays the fixtures.
# Run from the repository root.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>"; exit 2; }
root=$PWD
shopt -s nullglob
archives=("$1"/pyrmathoptimsmall-*.tar.gz)
shopt -u nullglob
[ "${#archives[@]}" -eq 1 ] || { echo "expected one pyrmathoptimsmall-*.tar.gz in $1, found ${#archives[@]}"; exit 1; }
archive=$(cd "$(dirname "${archives[0]}")" && printf '%s/%s' "$PWD" "$(basename "${archives[0]}")")
results=$(cd "$(dirname "$2")" && printf '%s/%s' "$PWD" "$(basename "$2")")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[ -x "$py" ] || py="$work/venv/Scripts/python"
unset RICEMATH_OPTIM_SMALL_LIB PYTHONPATH
mkdir "$work/src"
tar -xzf "$archive" -C "$work/src"
core=${RICEMATH_CORE_DIR:-"$root/vendor/generated/num-core"}
export RICEMATH_CORE_DIR="$core"
python3 -I - "$work/src/pyrmathoptimsmall-"* "$core" <<'PY_PATCH'
import sys
from pathlib import Path

folder = Path(sys.argv[1])
core = str(Path(sys.argv[2]).resolve()).replace("\\", "\\\\").replace('"', '\\"')
for manifest in (folder / "Cargo.toml", folder / "python/pyo3/Cargo.toml"):
    text = manifest.read_text(encoding="utf-8")
    for relative in ("vendor/generated/num-core", "../../vendor/generated/num-core"):
        text = text.replace(f'path = "{relative}"', f'path = "{core}"')
    manifest.write_text(text, encoding="utf-8")
PY_PATCH
mkdir "$work/wheels"
(cd "$work"/src/pyrmathoptimsmall-*/python && maturin build --quiet --release --offline --out "$work/wheels")
"$py" -m pip install --quiet --no-deps --no-index "$work"/wheels/pyrmathoptimsmall-*.whl
site=$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')
if [ -d "$site/pyrmathoptimsmall/_lib" ]; then
  echo "sdist install check: _lib/ exists in the install"
  exit 1
fi
mkdir "$work/run"
cd "$work/run"
# The ctypes layer must have loaded the module file: the only C library in the install.
"$py" -I -c '
import ctypes
from pyrmathoptimsmall import _native
path = _native._module_path()
assert path is not None and path.is_file(), path
assert not _native._wheel_path().exists()
assert _native.LIB._name == str(path), (_native.LIB._name, path)
print("ctypes layer loaded", path.name)
'
PYTHONDONTWRITEBYTECODE=1 RICEMATH_OPTIM_SMALL_RESULTS="$results" RICEMATH_OPTIM_SMALL_REQUIRE_PYO3=1 \
  "$py" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
echo "source package $(basename "$archive"): installed with no C library file and replayed"
