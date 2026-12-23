#!/usr/bin/env bash
# Source this script to select a preinstalled runner JDK without an unpinned action.
set -euo pipefail
selected=''
for major in 25 24 23 22; do
  name="JAVA_HOME_${major}_${RUNNER_ARCH}"
  if [[ -n "${!name:-}" ]]; then selected="${!name}"; break; fi
done
if [[ -z "$selected" ]]; then
  echo '::error::The runner must provide a preinstalled JDK 22 or newer' >&2
  exit 1
fi
export JAVA_HOME="$selected"
java_bin="$JAVA_HOME/bin"
if [[ "$RUNNER_OS" == Windows ]]; then java_bin="$(cygpath -u "$JAVA_HOME")/bin"; fi
export PATH="$java_bin:$PATH"
echo "JAVA_HOME=$JAVA_HOME" >> "$GITHUB_ENV"
echo "$JAVA_HOME/bin" >> "$GITHUB_PATH"
javac -version
