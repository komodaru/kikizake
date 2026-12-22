# macOS system calls

What macOS answers to the system calls of a command-line program, for whoever implements them:
an emulator, a compatibility layer. File names, descriptors and rights so far: open, close, read,
write, pread, pwrite, lseek, truncate, ftruncate, stat, lstat, fstat, access, link, symlink,
readlink, unlink, rename, mkdir, rmdir, chdir, chmod, umask, dup, dup2, fcntl and pipe.

```
cases/<suite>.txt ──► runner/sys.c (a static Mach-O, no dyld, no libSystem) ──► output
        ▲                      │ on macOS: the reference, golden/<suite>/
  src/generate.rs              │ on an implementation: what is tested
                     src/run.rs + src/model.rs (executable specification) ──► the output macOS gives
```

| suite | cases | what |
|---|---|---|
| open | 6,720 | 30 kinds of name × every combination of O_CREAT, O_EXCL, O_TRUNC, the access mode and seven sets of other flags |
| names | 2,400 | every call that takes a name on every kind of name; rename and link on every pair |
| descriptors | 641 | every descriptor call on 12 kinds of descriptor; what descriptors share |
| rights | 2,748 | which node each call asks which right of |
| programs | 2,000 | random programs of 24 calls from a fixed seed |

The specification gives macOS' answer to every line of the 14,509 cases.

## The reference

GitHub's `macos-26-intel` runner: macOS 26.7.3 (25G342), an ordinary user, `/private/tmp` on the
APFS data volume, whose names keep their case and are compared without it. An answer that depends
on the machine is not printed (times, owners, inode numbers, blocks). The number of descriptors is set to
64. One thing remains: the files are
of a group the user is not in, so chmod refuses the set-group-ID bit with EPERM.

`.github/workflows/macos.yml` builds the executors there (`runner/build.sh`: Apple's linker is
the one that makes static files), runs them and compares with `golden/`. To record new cases:

1. change `src/generate.rs`, then `cargo run --release -p kikizake-mac -- gen <suite> > mac/cases/<suite>.txt`;
2. push: the run fails on the difference and keeps its answers as the artifact `macos`;
3. copy the artifact's directories over `golden/`, and make `src/model.rs` agree
   (`cargo test --release -p kikizake-mac` names the first line that does not).

## The language

A line is a call and its arguments; `''` is the empty name, a number is decimal, 0x or 0 octal.
`case <name>` starts from an empty current directory of mode 0700, the mask 022 and descriptors 0
to 2 alone open; `end` ends it. The executor prints the call's name and `errno <n>`, or its
result: read, pread and readlink print the count and the bytes in hexadecimal, the stat calls
the mode, the link count and the size. A run ends with `done`.

A case neither blocks nor is killed: a pipe is made non-blocking before it is read empty, and is
not written after its last reader closed.

## What it is checked with

* `tests/macos.rs`: the case files are the generators', the specification against macOS.
* `tests/laws.rs`: laws from the manual pages on random programs (a failed call changes nothing,
  a new descriptor is the lowest free one, a rename moves what the name was, the case of the
  names changes no answer).
* Kani (`cargo kani -p kikizake-mac`): lseek's arithmetic, F_SETFL's bits and the owner's rights,
  over every input.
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
