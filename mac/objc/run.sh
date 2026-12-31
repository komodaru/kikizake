#!/usr/bin/env bash
# run.sh <directory>: builds every program of mac/objc/ against macOS' libobjc and libSystem and puts
# what it said through a pipe in <directory>/<name>.stdout and its status in <directory>/<name>.exit.
# A program named *arc* is compiled with ARC. A <name>.xib beside <name>.m is compiled with ibtool, what
# the compiled nib holds is put in <directory>/<name>.nib.txt, and the program is given its path. Run on macOS.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${1:?out dir}
mkdir -p "$out" objc-exe
for source in "$here"/*.m; do
  name=$(basename "$source" .m)
  arc=()
  case "$name" in *arc*) arc=(-fobjc-arc) ;; esac
  # (with Foundation loaded, a selector no class has ends another way, so only those that need it)
  frameworks=()
  case "$name" in
    *string* | *format*) frameworks=(-framework Foundation -framework CoreFoundation) ;;
    *appkit* | *launch* | *events* | *applications* | *toggles* | *state* | *fonts* | *radio* | *slider* | *timer* | *level*) frameworks=(-framework AppKit -framework Foundation -framework CoreFoundation) ;;
  esac
  clang -target x86_64-apple-macos13 -O1 ${arc[@]+"${arc[@]}"} "$source" -lobjc ${frameworks[@]+"${frameworks[@]}"} -o "objc-exe/$name"
  given=()
  if [ -f "$here/$name.xib" ]; then
    xcrun ibtool --compile "objc-exe/$name.nib" "$here/$name.xib"
    python3 -I "$here/nib.py" "objc-exe/$name.nib" > "$out/$name.nib.txt"
    given=("objc-exe/$name.nib")
  fi
  st=0
  # (a program that runs an application ends itself; one that does not is stopped after a minute)
  perl -e 'alarm 60; exec @ARGV' "objc-exe/$name" ${given[@]+"${given[@]}"} 2> "objc-exe/$name.stderr" | cat > "$out/$name.stdout" || st=$?
  echo $st > "$out/$name.exit"
  echo "== $name: exit $st"
  head -c 4000 "$out/$name.stdout"
  echo "-- stderr"
  cat "objc-exe/$name.stderr"
done
