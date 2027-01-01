#!/bin/bash
# build.sh OUT: each src/gdip*.c to an exe
set -e
mkdir -p "$1"
libs=
for d in kernel32 gdiplus gdi32 user32 ole32 dwrite shlwapi advapi32; do llvm-dlltool -m i386 -k -d src/$d.def -l "$1/$d.lib"; libs="$libs $1/$d.lib"; done
for c in src/gdip*.c; do n=$(basename "$c" .c)
 clang --target=i686-pc-windows-msvc -march=i686 -mno-sse -Os -ffreestanding -fno-builtin -fno-stack-protector -mno-stack-arg-probe -c "$c" -o "$1/$n.obj"
 res=
 if [ -f "src/$n.rc" ]; then rc=$(command -v llvm-rc || echo /usr/lib/llvm-18/bin/llvm-rc); out=$(cd "$1" && pwd); (cd src && "$rc" -FO "$out/$n.res" "$n.rc"); res="$1/$n.res"; fi
 lld-link -nologo -machine:x86 -subsystem:console -entry:entry -nodefaultlib -fixed:no -dynamicbase -Brepro -SAFESEH:NO "-out:$1/$n.exe" "$1/$n.obj" $res $libs
done
