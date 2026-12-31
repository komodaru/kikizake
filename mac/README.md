# macOS system calls

What macOS answers to the system calls of a command-line program, for whoever implements them:
an emulator, a compatibility layer. File names, descriptors and rights so far: open, close, read,
write, pread, pwrite, lseek, truncate, ftruncate, stat, lstat, fstat, access, link, symlink,
readlink, unlink, rename, mkdir, rmdir, chdir, chmod, umask, dup, dup2, fcntl and pipe; the times
and blocks of files, utimes, futimes and fsync; the listing of directories, getdirentries64; and
memory: mmap, munmap, mprotect and msync. And which
executable files it starts, with what in memory: static x86-64 Mach-O files, thin and fat.

```
cases/<suite>.txt ──► runner/sys.c (a static Mach-O, no dyld, no libSystem) ──► output
        ▲                      │ on macOS: the reference, golden/<suite>/
  src/{generate,macho}.rs      │ on an implementation: what is tested
                     src/run.rs + src/{model,load}.rs (executable specification) ──► the output macOS gives
```

| suite | cases | what |
|---|---|---|
| open | 6,720 | 30 kinds of name × every combination of O_CREAT, O_EXCL, O_TRUNC, the access mode and seven sets of other flags |
| names | 2,400 | every call that takes a name on every kind of name; rename and link on every pair |
| descriptors | 641 | every descriptor call on 12 kinds of descriptor; what descriptors share |
| rights | 2,748 | which node each call asks which right of |
| times | 1,730 | which of the four times each call changes, for every kind of node; what utimes takes |
| space | 89 | the blocks of a file with holes |
| lists | 247 | the order, the positions and the ends of a directory's listing, and what a change does to one half read |
| memory | 2,444 | mapping, its faults and protections, files and their mappings, copies that end in a page that is not there |
| loads | 490 | execve of right and wrong executable files, and what a program finds in memory |
| programs | 2,000 | random programs of 24 calls from a fixed seed |
| stdin | 1 | standard input that is a pipe: what a read gives before all has arrived, the calls of a pipe on it, reads into pages that are not there |
| terminal | 4 | isatty on descriptors that are no terminal |
| process | 1 | the user, group and process numbers, as their relations |
| dynamic | 560 | files that need dyld: `main` calling libSystem (below) |

The specification gives macOS' answer to every line of the 19,593 cases.

## The reference

GitHub's `macos-26-intel` runner: macOS 26.7.3 (25G342), an ordinary user, `/private/tmp` on the
APFS data volume, whose names keep their case and are compared without it. An answer that depends
on the machine is not printed (owners, inode numbers; times are told from the case's own clock). The number of descriptors is set to
64. One thing remains: the files are
of a group the user is not in, so chmod refuses the set-group-ID bit with EPERM.

`.github/workflows/macos.yml` builds the executors there (`runner/build.sh`: Apple's linker is
the one that makes static files), runs them and compares with `golden/`. `golden/<suite>/cases.sha256` tells which cases the answers
are to, and kikizake-lint refuses cases that macOS has not answered. To record new cases:

1. change `src/generate.rs`, then `cargo run --release -p kikizake-mac -- gen <suite> > mac/cases/<suite>.txt`;
2. push, and start the workflow `macos` on the branch by hand (Macs are few, so nothing else starts
   it): it fails on the difference and keeps its answers as the artifact `macos`;
3. the workflow runs every suite twice, and `ref/` and `again/` must be equal: an answer that
   changes from one run to the next is none; then copy the artifact's directories in `ref/` over `golden/`, and make `src/model.rs` agree
   (`cargo test --release -p kikizake-mac` names the first line that does not).

## The language

A line is a call and its arguments; `''` is the empty name, a number is decimal, 0x or 0 octal.
`case <name>` starts from an empty current directory of mode 0700, the mask 022 and descriptors 0
to 2 alone open; `end` ends it. The executor prints the call's name and `errno <n>`, or its
result: read, pread and readlink print the count and the bytes in hexadecimal, the stat calls
the mode, the link count and the size. A run ends with `done`.

`feed <text>` is what runner/pass.sh sends to the executor's standard input, a pipe: each some
seconds after the one before, then it is closed. `take fd at size` is read into the region.

In the suites of files that are executed (`dynamic`), `input <times> <hex>` before `run` makes the
program's standard input a pipe that holds those bytes, so many times over, all there before it
starts.

`piped` makes standard output and standard error one pipe that another process reads; a case with
it writes nothing to them.

`tick` goes on to the next second. `times` and `ftimes` print the time of access, of modification,
of change and of creation as the number of ticks before it; `old` is before the case, and `=` a time
that no clock gave, in seconds and nanoseconds. A read shows in the time of access only at the next
look or change, so a case that asks for it looks right after the read: how long it stays unwritten
otherwise is not constant, and the specification refuses such a case. `space` prints st_blocks.
`list fd size` prints what getdirentries64 returned: the length, the position, each entry's
type and name, and the flag at the end of a buffer of 1024 bytes and more.

Addresses are told from the start of a region of 16 pages that nothing else has. `pages` prints for
each page `-`, or `r` or `w` (it can be written) and its first byte. `fill fd at size pos` is pread
into the region, `spill` pwrite from it. macOS never returns from a copy between a page of a file and
a mapping of that page, and cannot kill the process: the specification refuses such a case. One pass of the present cases stood
still too, in one run of three (2026-12-22, which case is not known: the run kept no answers), so the
workflow now gives up a suite after 120 s, names the case before and keeps everything said.

A case neither blocks nor is killed: a pipe is made non-blocking before it is read empty, and is
not written after its last reader closed.

## Loading

A case of the suite `loads` is a file: `file <size>`, its bytes that are not 0 (`at <where>
<hexadecimal>`) and `run`. `runner/loads.py` writes the file on the Mac, executes it with its path
as the only argument and nothing in the environment, and prints `run errno <n>` when execve
fails, else `run exit <status>` or `run signal <n>` with what the program wrote. The programs
write parts of their memory, store in it and call into it; the exit status has a bit for each
write that failed, the first the highest. What an implementation has to run for them is ten kinds
of instruction, write and exit (`step` in `src/load.rs`).

## What it is checked with

* `tests/macos.rs`: the case files are the generators', the specification against macOS.
* `tests/laws.rs`: laws from the manual pages on random programs (a failed call changes nothing,
  a new descriptor is the lowest free one, a rename moves what the name was, the case of the
  names changes no answer, a directory read in pieces is read whole, a private page does not follow
  its file, a range that is unmapped is gone), and on changed executable files (no two ranges overlap, a slide
  moves everything, a slice of a fat file runs as it does alone).
* Kani (`cargo kani -p kikizake-mac`): lseek's arithmetic, F_SETFL's bits, the owner's rights,
  pages and their rights, the ranges of mappings, over every input.
* [SibylFS](sibylfs/README.md), a formal specification of POSIX file systems with a macOS variant,
  on the recorded answers.

## Where macOS surprises

* open: O_ACCMODE 3 and O_CREAT with O_DIRECTORY are EINVAL. O_NOFOLLOW wins over O_SYMLINK.
  O_CREAT without O_EXCL opens an existing directory for reading.
* A slash after a name asks for a directory: ENOTDIR on a file, even through a symbolic link.
* A directory's link count is 2 and its entries, files among them; its size 64 and 32 for each.
* unlink of a directory is EPERM, link of one too. link follows a symbolic link.
* rename asks a directory it replaces for write access, not the directory that holds it: an empty
  directory in a read-only one can be replaced.
* rename of a name to another name of the same file does nothing and succeeds.
* fcntl F_SETFL adds one to its value before it takes the bits: 3 sets O_NONBLOCK, 0xffff clears
  everything. F_GETFL shows 0x10000 once something was written or truncated.
* pwrite through O_APPEND writes at the offset it is given.
* pwrite at offset -1 is EINVAL before the descriptor is looked at, truncate below 0 before the
  name is.
* execve gives an error only for what it finds in the header and the fat table: ENOEXEC,
  EBADARCH, EBADMACHO. A fault in a load command is found too late, and the process gets SIGKILL.
* An executable without a page zero of a page at least is killed.
* A segment gets all the pages of its bytes in the file, though its size in memory is less, and
  then shows what the file has after the segment.
* A page that cannot be read can be neither written nor executed.
* A segment whose size goes past the last address and comes back to its start is mapped nowhere, and
  is no fault.
* A code signature that is wrong is ignored for a program that needs none.
* The volume writes the time of access late: a read marks the file, if its time of access is
  before that of modification, and the time is written when something looks. Times are 64 bits of
  nanoseconds, compared without a sign: 1969 is later than everything after it. utimes sets the
  nearest time that fits, and lowers the time of creation to that of modification.
* rmdir of a directory that is not empty reads it. A listing reads it only when it gives entries.
* The end of a pipe that is read has the last attempt to read as its time of access, though nothing
  was there; both ends have the last write, even of 0 bytes, as the times of modification and change.
* A directory lists its entries by a hash of the name, CRC-32C of the UTF-32 of the name with its
  case folded, decomposed: the low 22 bits. The position's low half is the number of the next entry
  and its high half counts the calls; at the end it is 0x7fffffff.
* A listing with too small a buffer is EINVAL at the start and an empty success later.
* rename to another spelling of the same name changes the name.
* A private mapping of a file keeps what the file had when it was made: later writes to the file do
  not show in pages the program never touched either.
* mmap of 0 bytes succeeds at address 0. Without MAP_FIXED an offset inside a page is taken.
* What a shared mapping writes after the end of the file, in its last page, stays there: a pwrite
  further on makes it part of the file, ftruncate to another size clears it.
* mprotect takes bit 0x20 (sign as code) for a part of one mapping whose pages were all touched.
* pwrite from memory that ends in the middle writes what came before, and is EFAULT.

## Dynamic linking

The suite `dynamic` runs files that `/usr/lib/dyld` starts: chained fixups, `LC_MAIN`, libSystem as
the only library. `mac/src/dynamic.rs` builds each file from a list of steps and tells from the
same steps what it does, so a wrong file and a wrong rule both show against the recorded answers:
how `main` is entered (RSP, its four arguments), what its return value becomes, `errno`, the guard
of the stack and `abort`, what `memcmp`, `strcmp`, `strncmp` and `strlen` return, and that `__DATA_CONST` cannot be written once dyld has written it.
Standard output is a pipe, so stdio holds 16,384 bytes and writes them when more comes: `exit`, a
return from `main` and `abort` write what is left, `_exit` and a fault do not, and `stderr` holds
nothing back. A piece that does not fit fills the buffer, and whole buffers of a large piece are
written from it directly. `malloc`, `calloc` and `realloc` give addresses that are multiples of 16
(NULL and ENOMEM for sizes no machine has), `free` of what they did not give is an `abort`, and
`snprintf` returns the length it would write.
A case can also drive sockets: loopback TCP and UDP through `socket`, `bind`, `listen`, `connect`,
`accept`, `send`, `recv`, `sendto`, `recvfrom`, `setsockopt`, `getsockopt`, `getsockname`,
`getpeername` and `shutdown`, each printed with what it returned and `errno`. No case connects to
another machine, and port numbers are only printed as zero or not.

A case of thread-local variables has a `__DATA` of three descriptors, `__thread_data` and
`__thread_bss`, its thunks bound to `__tlv_bootstrap`. dyld sets such descriptors up only when
the header has `MH_HAS_TLV_DESCRIPTORS`; in a file without it the call of a thunk aborts. A
thread's functions of `_tlv_atexit` run before the destructors of its pthread keys.


## Objective-C

`mac/objc/*.m` are programs of the Objective-C runtime: messages, `super`, categories, reference
counts, autorelease pools, what ARC releases, a selector no class has, and `NSString` with its case
mappings over every code point, and a first AppKit application. They declare what they
use and need no SDK header, so an implementation can build the same sources on Linux.
`objc/run.sh` builds them on the Mac against macOS' libobjc (the job `objc` of the workflow
`macos`); `objc/golden/` holds what each wrote through a pipe and its exit status.
