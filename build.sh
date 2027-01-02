#!/bin/bash
# build.sh OUT: each src/gdip*.c to an exe
set -e
mkdir -p "$1"
libs=
for d in kernel32 gdiplus gdi32 user32 ole32 dwrite shlwapi advapi32; do llvm-dlltool -m i386 -k -d src/$d.def -l "$1/$d.lib"; libs="$libs $1/$d.lib"; done
libs64=
for d in kernel32 gdiplus gdi32 user32 ole32 dwrite shlwapi advapi32; do sed 's/@[0-9]*$//' src/$d.def > "$1/$d.x64.def"; llvm-dlltool -m i386:x86-64 -d "$1/$d.x64.def" -l "$1/$d.x64.lib"; libs64="$libs64 $1/$d.x64.lib"; done
for c in src/gdip*64.c; do [ -f "$c" ] || continue; n=$(basename "$c" .c)
 clang --target=x86_64-pc-windows-msvc -Os -ffreestanding -fno-builtin -fno-stack-protector -mno-stack-arg-probe -c "$c" -o "$1/$n.obj"
 extra=(); case "$n" in gdipfx*) extra=(-manifest:embed "-manifestdependency:type='win32' name='Microsoft.Windows.GdiPlus' version='1.1.0.0' processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'");; esac
 lld-link "${extra[@]}" -nologo -machine:x64 -subsystem:console -entry:entry -nodefaultlib -fixed:no -dynamicbase -Brepro "-out:$1/$n.exe" "$1/$n.obj" $libs64
done
for c in src/gdip*.c; do n=$(basename "$c" .c); case "$n" in *64) continue;; esac
 clang --target=i686-pc-windows-msvc -march=i686 -mno-sse -Os -ffreestanding -fno-builtin -fno-stack-protector -mno-stack-arg-probe -c "$c" -o "$1/$n.obj"
 res=
 if [ -f "src/$n.rc" ]; then rc=$(command -v llvm-rc || echo /usr/lib/llvm-18/bin/llvm-rc); out=$(cd "$1" && pwd); (cd src && "$rc" -FO "$out/$n.res" "$n.rc"); res="$1/$n.res"; fi
 extra=(); case "$n" in gdipfx*) extra=(-manifest:embed "-manifestdependency:type='win32' name='Microsoft.Windows.GdiPlus' version='1.1.0.0' processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'");; esac
  lld-link "${extra[@]}" -nologo -machine:x86 -subsystem:console -entry:entry -nodefaultlib -fixed:no -dynamicbase -Brepro -SAFESEH:NO "-out:$1/$n.exe" "$1/$n.obj" $res $libs
done
