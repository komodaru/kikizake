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
  if grep -q '^feed ' "mac/cases/$n.txt"; then
    # each `feed` is sent to standard input some seconds after the one before; the executor
    # starts when the first is there
    { wait_for=0; while read -r _ text; do sleep $wait_for; printf %s "$text"; wait_for=4; done < <(grep '^feed ' "mac/cases/$n.txt"); } |
      { sleep 1; exec "$x" > "$1/$n/stdout.txt"; } & pid=$!
  elif grep -q '^piped$' "mac/cases/$n.txt"; then
    # standard output and standard error are one pipe, which `cat` reads
    ( set -o pipefail; "$x" 2>&1 | cat > "$1/$n/stdout.txt" ) & pid=$!
  else
    "$x" > "$1/$n/stdout.txt" & pid=$!
  fi
  while kill -0 $pid 2> /dev/null && [ $SECONDS -lt 120 ]; do sleep 1; done
  if kill -0 $pid 2> /dev/null; then
    kill -9 $pid; st=stuck; stuck="$stuck $n"
    # (the case that runs is a child of the executor under the same name; it would hold the
    # output of the step open)
    pkill -9 -f "^$x" || true
    echo "$n: stuck after $(grep '^case' "$1/$n/stdout.txt" | tail -1)"
  else
    wait $pid || st=$?
  fi
  echo $st > "$1/$n/exit"
  echo "$n: exit $st, $(wc -l < "$1/$n/stdout.txt") lines, $SECONDS s"
done
for n in loads dynamic; do
  mkdir -p "$1/$n"
  st=0
  python3 mac/runner/loads.py "mac/cases/$n.txt" > "$1/$n/stdout.txt" || st=$?
  echo $st > "$1/$n/exit"
done
for n in $(ls "$1"); do shasum -a 256 < "mac/cases/$n.txt" | cut -d' ' -f1 > "$1/$n/cases.sha256"; done
[ -z "$stuck" ]
