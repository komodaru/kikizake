# The recorded answers against SibylFS

[SibylFS](https://github.com/sibylfs/sibylfs_src) (Ridge, Sheets, Tuerk, Giugliano, Madhavapeddy,
Sewell, SOSP 2015; ISC licence) is a formal specification of POSIX file systems in Lem, with
variants for Linux, FreeBSD and OS X. `check.ml` follows each recorded case through its transition
system (`ARCH_MAC_OS_X`, an ordinary user) and stops at the first answer the specification does
not allow.

`build.sh <sibylfs_src> <lem> <out>` builds it from checkouts of SibylFS 30675bc and Lem 3802cb0
(built, `make` in Lem) with OCaml 4.14; then

    <out>/check mac/cases/open.txt mac/golden/open/stdout.txt

| suite | calls judged | cases followed to the end | left the specification | refused |
|---|---|---|---|---|
| open | 24,796 | 3,372 | 3,240 | 108 |
| names | 19,441 | 2,145 | 83 | 166 |
| descriptors | 1,095 | 211 | 360 | 32 |
| rights | 37,172 | 2,734 | 0 | 14 |
| programs | 31,654 | 990 | 996 | 14 |

A case leaves the specification at what SibylFS does not have: names compared without case,
O_SYMLINK, O_ACCMODE 3, dup, pipe, ftruncate and most of fcntl. Not compared: the permissions of
a symbolic link, the link count and size of a directory (the file system's choice), access and
fstat.

`refused.txt` lists the refused answers. They are macOS 26's all the same, and `../src/model.rs`
follows macOS: SibylFS was fitted to the OS X and HFS+ of 2015. Most are

* a slash after a symbolic link to a file or to nothing;
* rename from or to `.` and `..`, and with a slash after the new name;
* rename over a directory whose parent is read-only, which macOS allows;
* pwrite through O_APPEND, SEEK_HOLE and SEEK_DATA, an lseek that overflows;
* the order in which wrong arguments are noticed;
* names in a current directory that was removed.
