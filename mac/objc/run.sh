#!/usr/bin/env bash
# run.sh <directory>: builds every program of mac/objc/ against macOS' libobjc and libSystem and puts
# what it said through a pipe in <directory>/<name>.stdout and its status in <directory>/<name>.exit.
# A program named *arc* is compiled with ARC. A <name>.xib beside <name>.m is compiled with ibtool, what
# the compiled nib holds is put in <directory>/<name>.nib.txt (what one compiled for macOS 10.9 holds in
# <directory>/<name>.keyed.txt), and the program is given its path. A program
# with a <name>.plist beside it is put in a bundle <name>.app with that Info.plist, its nib as
# Contents/Resources/MainMenu.nib, and run with no argument. Run on macOS.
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
  # (AppKit does not re-export the functions of CoreGraphics a program that covers a screen calls)
  case "$name" in *screen*) frameworks+=(-framework CoreGraphics) ;; esac
  case "$name" in *secure*) frameworks+=(-framework Security) ;; esac
  case "$name" in *zlib*) frameworks+=(-lz) ;; esac
  case "$name" in *iconv*) frameworks+=(-liconv) ;; esac
  # (the constants of types and code signing live in frameworks AppKit does not re-export)
  case "$name" in *cfconstants*) frameworks+=(-framework CoreServices -framework Security) ;; esac
  program="objc-exe/$name"
  nib="objc-exe/$name.nib"
  if [ -f "$here/$name.plist" ]; then
    mkdir -p "objc-exe/$name.app/Contents/MacOS" "objc-exe/$name.app/Contents/Resources"
    cp "$here/$name.plist" "objc-exe/$name.app/Contents/Info.plist"
    program="objc-exe/$name.app/Contents/MacOS/$name"
    nib="objc-exe/$name.app/Contents/Resources/MainMenu.nib"
  fi
  clang -target x86_64-apple-macos13 -O1 ${arc[@]+"${arc[@]}"} "$source" -lobjc ${frameworks[@]+"${frameworks[@]}"} -o "$program"
  given=()
  if [ -f "$here/$name.xib" ]; then
    xcrun ibtool --compile "$nib" "$here/$name.xib"
    python3 -I "$here/nib.py" "$nib" > "$out/$name.nib.txt"
    # (the form distributed applications built for older systems ship: a keyed archive)
    xcrun ibtool --minimum-deployment-target 10.9 --compile "objc-exe/$name.keyed.nib" "$here/$name.xib"
    python3 -I "$here/keyed.py" "objc-exe/$name.keyed.nib" > "$out/$name.keyed.txt"
    [ -f "$here/$name.plist" ] || given=("$nib")
  fi
  st=0
  # (a program that runs an application ends itself; one that does not is stopped after a minute;
  # the one that makes a file for every character takes longer)
  limit=60
  case "$name" in *filenames*) limit=900 ;; esac
  perl -e 'alarm shift; exec @ARGV' "$limit" "$program" ${given[@]+"${given[@]}"} 2> "objc-exe/$name.stderr" | cat > "$out/$name.stdout" || st=$?
  echo $st > "$out/$name.exit"
  echo "== $name: exit $st"
  # (a program given its nib is also given the one compiled for macOS 10.9, to see what that one makes)
  if [ ${#given[@]} -gt 0 ]; then
    old=0
    # (compiled for an older macOS a nib may be a directory, whose objects are in keyedobjects.nib)
    keyed="objc-exe/$name.keyed.nib"
    [ -d "$keyed" ] && keyed="$keyed/keyedobjects.nib"
    ls -l "objc-exe/$name.keyed.nib"
    perl -e 'alarm 60; exec @ARGV' "$program" "$keyed" 2> "objc-exe/$name.keyed.stderr" | cat > "$out/$name.keyed.stdout" || old=$?
    echo $old > "$out/$name.keyed.exit"
    echo "== $name with the keyed nib: exit $old"
    cat "$out/$name.keyed.stdout" "objc-exe/$name.keyed.stderr"
  fi
  head -c 4000 "$out/$name.stdout"
  echo "-- stderr"
  cat "objc-exe/$name.stderr"
done
