#!/bin/bash
# Builds the macOS executors: one static x86-64 Mach-O per suite (mac/cases/<suite>.txt compiled
# in), linked with neither dyld nor libSystem. Run on macOS (Apple's linker makes static files).
#
#   mac/runner/build.sh <out dir>
#   mac/runner/build.sh --check [source]
#
# --check compiles without linking, with the same warnings as errors, which any clang does: a
# mistake in sys.c (or in the source given in its place) is found on Linux, not after the wait for
# a Mac (mac/tests/macos.rs).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${1:?out dir or --check}
source="$here/sys.c"
if [ "$out" = --check ]; then
  source=${2:-$source}
  link=(-fsyntax-only)
else
  mkdir -p "$out"
  link=(-nostdlib -static -Wl,-e,_start)
fi
for cases in "$here"/../cases/*.txt; do
  suite=$(basename "$cases" .txt)
  case "$suite" in loads | dynamic) continue ;; esac # (runner/loads.py runs their files themselves)
  output=()
  if [ "$out" != --check ]; then output=(-o "$out/kikizake_$suite"); fi
  clang -target x86_64-apple-macos13 -std=c17 -O2 -Wall -Wextra -Werror -ffreestanding \
    -fno-stack-protector -mno-red-zone "${link[@]}" \
    -DKIKIZAKE_CASES="\"$cases\"" "${output[@]}" "$source"
done
