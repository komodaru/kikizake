#!/usr/bin/env bash
# pass.sh <directory>: runs every executor of exe/ and puts what it said in <directory>/<suite>/:
# stdout.txt, exit (its status, or `stuck`) and cases.sha256, which cases the answers are to. It
# fails when an executor got stuck, after all of them.
set -euo pipefail
stuck=''
for x in exe/*; do
  n=$(basename "$x"); n=${n#kikizake_}
  mkdir -p "$1/$n"
  st=0
  SECONDS=0
  # (a call that never returns inside the kernel cannot be killed: it is left behind)
  "$x" > "$1/$n/stdout.txt" & pid=$!
  while kill -0 $pid 2> /dev/null && [ $SECONDS -lt 120 ]; do sleep 1; done
  if kill -0 $pid 2> /dev/null; then
    kill -9 $pid; st=stuck; stuck="$stuck $n"
    echo "$n: stuck after $(grep '^case' "$1/$n/stdout.txt" | tail -1)"
  else
    wait $pid || st=$?
  fi
  echo $st > "$1/$n/exit"
  echo "$n: exit $st, $(wc -l < "$1/$n/stdout.txt") lines, $SECONDS s"
done
mkdir -p "$1/loads"
st=0
python3 mac/runner/loads.py mac/cases/loads.txt > "$1/loads/stdout.txt" || st=$?
echo $st > "$1/loads/exit"
for n in $(ls "$1"); do shasum -a 256 < "mac/cases/$n.txt" | cut -d' ' -f1 > "$1/$n/cases.sha256"; done
[ -z "$stuck" ]
