#!/bin/bash
# Builds the macOS executors: one static x86-64 Mach-O per suite (mac/cases/<suite>.txt compiled
# in), linked with neither dyld nor libSystem. Run on macOS (Apple's linker makes static files).
#
#   mac/runner/build.sh <out dir>
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${1:?out dir}
mkdir -p "$out"
for cases in "$here"/../cases/*.txt; do
  suite=$(basename "$cases" .txt)
  if [ "$suite" = loads ]; then continue; fi # (runner/loads.py runs its files themselves)
  clang -target x86_64-apple-macos13 -std=c17 -O2 -Wall -Wextra -Werror -ffreestanding \
    -fno-stack-protector -mno-red-zone -nostdlib -static -Wl,-e,_start \
    -DKIKIZAKE_CASES="\"$cases\"" -o "$out/kikizake_$suite" "$here/sys.c"
done
