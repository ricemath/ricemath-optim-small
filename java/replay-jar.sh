#!/usr/bin/env bash
# Run every Java binding check using only the combined jar and test classes.
set -euo pipefail
unset RICEMATH_OPTIM_SMALL_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH JAVA_TOOL_OPTIONS JDK_JAVA_OPTIONS _JAVA_OPTIONS
version=$(sed -n 's/^  <version>\([^<]*\)<\/version>/\1/p' java/pom.xml)
archive="java/target/ricemath-optim-small-$version.jar"
mkdir -p java/target/test-classes java/target/loader-tmp
sep=:
if [[ "${RUNNER_OS:-}" == Windows ]]; then sep=';'; fi
javac --release 22 -Xlint:all -Werror -cp "$archive" -d java/target/test-classes $(find java/src/test/java -name '*.java' | sort)
for t in CoverageTest ReplayTest ErrorTest ThreadsTest; do
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= -Djava.io.tmpdir="$PWD/java/target/loader-tmp" \
    -cp "$archive${sep}java/target/test-classes" "com.ricemath.optimsmall.$t"
done
for mode in aliases missing packed; do
  if [[ "$mode" == aliases ]]; then args=(); else args=("$mode"); fi
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= -Djava.io.tmpdir="$PWD/java/target/loader-tmp" \
    -cp "$archive${sep}java/target/test-classes" com.ricemath.optimsmall.LoaderTest "${args[@]}"
done
if [[ -n "$(find java/target/loader-tmp -mindepth 1 -print -quit)" ]]; then
  echo 'Java loader left temporary files' >&2
  exit 1
fi
