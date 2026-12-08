#!/bin/bash
# Builds the probes (*.c) for x86 and x86-64 into $1 (default target/probes/exe).
# A "libs:" line in a source names its import libraries; "arch: 32" builds it for x86 only.
# Every exe carries ja.manifest: code page 932 as the process's ANSI code page (activeCodePage),
# as on the Japanese Windows games expect; the runner itself is en-US.
#
# The compile lines are byte-identical to the ones these probes were recorded with in masu
# (github.com/a-kaibu/masu, tests/winref/build.sh): same flags, same fpu53.c linkage, same
# resources, so the exes are the programs whose output golden/probes/ records.
set -euo pipefail
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/.." && pwd)
OUT=${1:-$ROOT/target/probes/exe}
mkdir -p "$OUT"
OUT=$(cd "$OUT" && pwd)
(cd "$HERE" && i686-w64-mingw32-windres ja.rc -O coff -o "$OUT/ja32.res" && x86_64-w64-mingw32-windres ja.rc -O coff -o "$OUT/ja64.res")
libs() { sed -n 's/.*libs: *\([-a-zA-Z0-9_ ,=]*\).*/\1/p' "$1" | head -1; }
# probes marked "run: browser" draw through the GPU: a consumer with a GPU runs them in its
# browser adapter (masu: run-browser.mjs)
: > "$OUT/browser.txt"
# (and "lines: all" ones print more at once than the page shows a console: alllines.txt, every
# line kept)
: > "$OUT/alllines.txt"
for src in "$HERE"/src/*.c; do
  n=$(basename "$src" .c)
  if grep -q 'run: browser' "$src"; then
    echo "$n-32" >> "$OUT/browser.txt"
    grep -q 'arch: 32' "$src" || echo "$n-64" >> "$OUT/browser.txt"
    if grep -q 'lines: all' "$src"; then
      echo "$n-32" >> "$OUT/alllines.txt"
      grep -q 'arch: 32' "$src" || echo "$n-64" >> "$OUT/alllines.txt"
    fi
  fi
  l=$(libs "$src")
  # (a probe with its own resources: <name>.rc beside it, which carries the manifest too)
  r32=$OUT/ja32.res r64=$OUT/ja64.res
  if [ -f "$HERE/src/$n.rc" ]; then
    r32=$OUT/$n-32.res r64=$OUT/$n-64.res
    (cd "$HERE/src" && i686-w64-mingw32-windres "$n.rc" -O coff -o "$r32" && x86_64-w64-mingw32-windres "$n.rc" -O coff -o "$r64")
  fi
  # ("dlls: a b": the source also builds $n-a-NN.dll with -DPROBE_A, importing from the ones
  # named after it, beside the exe)
  dlls=$(sed -n 's/.*dlls: *\([a-z0-9 ]*\).*/\1/p' "$src" | head -1)
  for arch in 32 64; do
    [ "$arch" = 64 ] && grep -q 'arch: 32' "$src" && continue
    cc=i686-w64-mingw32-gcc; [ "$arch" = 64 ] && cc=x86_64-w64-mingw32-gcc
    rest=
    for dl in $(echo $dlls | tr ' ' '\n' | tac); do
      up=$(echo "$dl" | tr a-z A-Z)
      $cc -O2 -Wall -Wno-format -Wno-unused -shared -DPROBE_$up -o "$OUT/$n-$dl-$arch.dll" "$src" $rest -Wl,--out-implib,"$OUT/lib$n-$dl-$arch.a" $l
      rest="-L$OUT -l$n-$dl-$arch $rest"
    done
    rm -f "$OUT"/lib$n-*-$arch.a
  done
  i686-w64-mingw32-gcc -O2 -msse2 -Wall -Wno-format -Wno-unused -o "$OUT/$n-32.exe" "$src" "$r32" "$HERE/fpu53.c" $l
  if ! grep -q 'arch: 32' "$src"; then
    x86_64-w64-mingw32-gcc -O2 -Wall -Wno-format -Wno-unused -o "$OUT/$n-64.exe" "$src" "$r64" $l
  fi
done
rm -f "$OUT"/*.res
ls "$OUT" | wc -l
