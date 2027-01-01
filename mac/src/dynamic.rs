//! The suite `dynamic`: x86-64 Mach-O files that need dyld, whose `main` calls functions of
//! libSystem. Each case is a program of [`Step`]s, from which both its file and what the
//! specification says it does are made (README.md, "Dynamic linking").
//!
//! The file is what a linker makes: `__PAGEZERO`, `__TEXT`, `__DATA_CONST` with the slots that
//! dyld fills (chained fixups), `__LINKEDIT`, `LC_MAIN`, `/usr/lib/dyld` and libSystem.

use std::cmp::Ordering;
use std::collections::VecDeque;

use crate::calendar::{self, Fields};
use crate::macho::described;
use crate::math;
use crate::strptime;

mod calls;
use calls::{Action, Arg, Show};
mod locals;
use locals::Locals;
mod signals;
mod threading;
use signals::{Fault, Handled, Reader, Signals};
use threading::Threading;

/// Where the file is put, before the slide.
const BASE: u64 = 0x1_0000_0000;
/// Where the code is in the file, and the slots, and `__LINKEDIT`.
const CODE: u64 = 0x800;
const SLOTS: u64 = 0x1000;
const LINKEDIT: u64 = 0x2000;
const PAGE: u64 = 0x1000;

/// The functions of libm that the cases call.
#[derive(Clone, Copy, Debug)]
enum Libm {
    Fma,
    Fmod,
    Remainder,
    Frexp,
    Ldexp,
    Scalbln,
    Scalb,
    Modf,
    Nextafter,
    Nexttoward,
    Fdim,
    Logb,
}

impl Libm {
    const fn function(self) -> Function {
        match self {
            Libm::Fma => Function::Fma,
            Libm::Fmod => Function::Fmod,
            Libm::Remainder => Function::Remainder,
            Libm::Frexp => Function::Frexp,
            Libm::Ldexp => Function::Ldexp,
            Libm::Scalbln => Function::Scalbln,
            Libm::Scalb => Function::Scalb,
            Libm::Modf => Function::Modf,
            Libm::Nextafter => Function::Nextafter,
            Libm::Nexttoward => Function::Nexttoward,
            Libm::Fdim => Function::Fdim,
            Libm::Logb => Function::Logb,
        }
    }
}

/// An argument behind a va_list.
#[derive(Clone, Copy, Debug)]
enum Argument {
    Int(i64),
    Double(u64),
    Text(&'static str),
    Null,
}

/// Where the arguments of a va_list lie: in the registers' save area (the general ones up to
/// 48, the vector ones up to 176), and past it on the stack.
#[derive(Clone, Copy)]
struct Places {
    general: u32,
    vector: u32,
    overflow: u32,
}

impl Places {
    const fn start() -> Places {
        Places { general: 8, vector: 48, overflow: 0 }
    }

    /// Takes the place of the next argument: its offset from the start of the save area.
    const fn next(&mut self, argument: Argument) -> u32 {
        let (register, size, end) = match argument {
            Argument::Double(_) => (&mut self.vector, 16, 176),
            Argument::Int(_) | Argument::Text(_) | Argument::Null => (&mut self.general, 8, 48),
        };
        if *register < end {
            let at = *register;
            *register = register.saturating_add(size);
            at
        } else {
            let at = self.overflow.saturating_add(OVERFLOW_AREA);
            self.overflow = self.overflow.saturating_add(8);
            at
        }
    }
}

/// Where the arguments on the stack start, counted from the save area.
const OVERFLOW_AREA: u32 = 192;

/// What the slot of a function that `main` calls holds: libSystem's address of the name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Function {
    Sigaction,
    Sigprocmask,
    Sigpending,
    Sigaltstack,
    Kill,
    Signal,
    PthreadSigmask,
    Pipe,
    Write,
    Error,
    Close,
    Open,
    Lseek,
    Exit,
    ExitNow,
    Dup,
    Dup2,
    Getuid,
    Geteuid,
    Getpid,
    Getppid,
    Abort,
    StackFail,
    Guard,
    Memcmp,
    Strcmp,
    Strncmp,
    Strlen,
    Strcpy,
    Strncpy,
    Strrchr,
    Strstr,
    Strspn,
    Memchr,
    Memmem,
    PatternFill,
    Getc,
    Clearerr,
    Isatty,
    AssertRtn,
    Chkstk,
    PthreadOnce,
    KeyCreate,
    SetSpecific,
    GetSpecific,
    Rand,
    Environ,
    Stat64,
    Fstat64,
    FopenExtended,
    FdopenExtended,
    Strerror,
    Perror,
    Time,
    Gettimeofday,
    Maskrune,
    RuneLocale,
    ChkstkDirect,
    Gmtime,
    Localtime,
    Timegm,
    Strftime,
    Dirname,
    Fma,
    Fmod,
    Remainder,
    Frexp,
    Ldexp,
    Scalbln,
    Scalb,
    Modf,
    Nextafter,
    Nexttoward,
    Fdim,
    Logb,
    Puts,
    Putchar,
    Printf,
    Fputs,
    Fwrite,
    Fprintf,
    Fflush,
    Stdout,
    Stderr,
    Malloc,
    Calloc,
    Realloc,
    Free,
    Memset,
    Snprintf,
    Sprintf,
    Strtol,
    Strtoul,
    Atoi,
    Atol,
    Strdup,
    Getenv,
    Fopen,
    Fdopen,
    Fclose,
    Fputc,
    Fileno,
    Unlink,
    Read,
    Fgetc,
    Fgets,
    Fread,
    Fseek,
    Ftell,
    Feof,
    Ferror,
    Atexit,
    Qsort,
    Stdin,
    Getchar,
    Ungetc,
    Socket,
    Bind,
    Listen,
    Accept,
    Connect,
    Send,
    Recv,
    SendTo,
    RecvFrom,
    SetSockOpt,
    GetSockOpt,
    GetSockName,
    GetPeerName,
    Shutdown,
    Poll,
    Select,
    Raise,
    Setlocale,
    Pathconf,
    Vsnprintf,
    Realpath,
    Strptime,
    PthreadCreate,
    PthreadJoin,
    Syslog,
    SyslogExtended,
    TlvAtexit,
    Mmap,
    Munmap,
    Mprotect,
    Fcntl,
    Chdir,
    Chmod,
    Link,
    Rename,
    Access,
    Fsync,
    Readlink,
    CloseNocancel,
    Pread,
    Pwrite,
    NsArgc,
    NsArgv,
    NsEnviron,
    Getentropy,
    Sysconf,
    PthreadSelf,
    StackAddr,
    StackSize,
    SetName,
    MutexAttrInit,
    MutexAttrDestroy,
    MutexAttrSetType,
    MutexInit,
    MutexDestroy,
    MutexLock,
    MutexTryLock,
    MutexUnlock,
    SemaphoreCreate,
    SemaphoreSignal,
    SemaphoreWait,
    DispatchTime,
    DispatchRelease,
    ClockGettime,
    Nanosleep,
    SchedYield,
    PosixMemalign,
    Madvise,
    PosixMadvise,
    SigEmptySet,
    SigAddSet,
    StrerrorR,
    ToLowerLocale,
    NsExecutablePath,
    AttrSetStackSize,
    PthreadDetach,
    PthreadAttrInit,
    PthreadAttrDestroy,
    Mkdir,
    Rmdir,
    Symlink,
    Opendir,
    Readdir,
    ReaddirR,
    Closedir,
    Dirfd,
    Lstat,
    Getcwd,
    Uname,
    Gethostname,
    Ioctl,
    Setuid,
    Setgid,
    Setgroups,
    Setpgid,
    ImageCount,
    ImageHeader,
    ImageName,
    ImageSlide,
    Sysctl,
    GetpwuidR,
    Dlsym,
}

/// The functions in the order of their slots.
const FUNCTIONS: [(Function, &str); 218] = [
    (Function::Write, "_write"),
    (Function::Error, "___error"),
    (Function::Close, "_close"),
    (Function::Open, "_open"),
    (Function::Lseek, "_lseek"),
    (Function::Exit, "_exit"),
    (Function::ExitNow, "__exit"),
    (Function::Dup, "_dup"),
    (Function::Dup2, "_dup2"),
    (Function::Getuid, "_getuid"),
    (Function::Geteuid, "_geteuid"),
    (Function::Getpid, "_getpid"),
    (Function::Getppid, "_getppid"),
    (Function::Abort, "_abort"),
    (Function::StackFail, "___stack_chk_fail"),
    (Function::Guard, "___stack_chk_guard"),
    (Function::Memcmp, "_memcmp"),
    (Function::Strcmp, "_strcmp"),
    (Function::Strncmp, "_strncmp"),
    (Function::Strlen, "_strlen"),
    (Function::Strcpy, "_strcpy"),
    (Function::Strncpy, "_strncpy"),
    (Function::Strrchr, "_strrchr"),
    (Function::Strstr, "_strstr"),
    (Function::Strspn, "_strspn"),
    (Function::Memchr, "_memchr"),
    (Function::Memmem, "_memmem"),
    (Function::PatternFill, "_memset_pattern16"),
    (Function::Getc, "_getc"),
    (Function::Clearerr, "_clearerr"),
    (Function::Isatty, "_isatty"),
    (Function::AssertRtn, "___assert_rtn"),
    (Function::Chkstk, "___chkstk_darwin"),
    (Function::PthreadOnce, "_pthread_once"),
    (Function::KeyCreate, "_pthread_key_create"),
    (Function::SetSpecific, "_pthread_setspecific"),
    (Function::GetSpecific, "_pthread_getspecific"),
    (Function::Rand, "_rand"),
    (Function::Environ, "_environ"),
    (Function::Stat64, "_stat$INODE64"),
    (Function::Fstat64, "_fstat$INODE64"),
    (Function::FopenExtended, "_fopen$DARWIN_EXTSN"),
    (Function::FdopenExtended, "_fdopen$DARWIN_EXTSN"),
    (Function::Strerror, "_strerror"),
    (Function::Perror, "_perror"),
    (Function::Time, "_time"),
    (Function::Gettimeofday, "_gettimeofday"),
    (Function::Maskrune, "___maskrune"),
    (Function::RuneLocale, "__DefaultRuneLocale"),
    (Function::ChkstkDirect, "____chkstk_darwin"),
    (Function::Gmtime, "_gmtime_r"),
    (Function::Localtime, "_localtime_r"),
    (Function::Timegm, "_timegm"),
    (Function::Strftime, "_strftime"),
    (Function::Dirname, "_dirname"),
    (Function::Fma, "_fma"),
    (Function::Sigaction, "_sigaction"),
    (Function::Sigprocmask, "_sigprocmask"),
    (Function::Sigpending, "_sigpending"),
    (Function::Sigaltstack, "_sigaltstack"),
    (Function::Kill, "_kill"),
    (Function::Signal, "_signal"),
    (Function::PthreadSigmask, "_pthread_sigmask"),
    (Function::Pipe, "_pipe"),
    (Function::Fmod, "_fmod"),
    (Function::Remainder, "_remainder"),
    (Function::Frexp, "_frexp"),
    (Function::Ldexp, "_ldexp"),
    (Function::Scalbln, "_scalbln"),
    (Function::Scalb, "_scalb"),
    (Function::Modf, "_modf"),
    (Function::Nextafter, "_nextafter"),
    (Function::Nexttoward, "_nexttoward"),
    (Function::Fdim, "_fdim"),
    (Function::Logb, "_logb"),
    (Function::Raise, "_raise"),
    (Function::Setlocale, "_setlocale"),
    (Function::Pathconf, "_pathconf"),
    (Function::Vsnprintf, "_vsnprintf"),
    (Function::Realpath, "_realpath$DARWIN_EXTSN"),
    (Function::Strptime, "_strptime"),
    (Function::PthreadCreate, "_pthread_create"),
    (Function::PthreadJoin, "_pthread_join"),
    (Function::Puts, "_puts"),
    (Function::Putchar, "_putchar"),
    (Function::Printf, "_printf"),
    (Function::Fputs, "_fputs"),
    (Function::Fwrite, "_fwrite"),
    (Function::Fprintf, "_fprintf"),
    (Function::Fflush, "_fflush"),
    (Function::Stdout, "___stdoutp"),
    (Function::Stderr, "___stderrp"),
    (Function::Malloc, "_malloc"),
    (Function::Calloc, "_calloc"),
    (Function::Realloc, "_realloc"),
    (Function::Free, "_free"),
    (Function::Memset, "_memset"),
    (Function::Snprintf, "_snprintf"),
    (Function::Sprintf, "_sprintf"),
    (Function::Strtol, "_strtol"),
    (Function::Strtoul, "_strtoul"),
    (Function::Atoi, "_atoi"),
    (Function::Atol, "_atol"),
    (Function::Strdup, "_strdup"),
    (Function::Getenv, "_getenv"),
    (Function::Fopen, "_fopen"),
    (Function::Fdopen, "_fdopen"),
    (Function::Fclose, "_fclose"),
    (Function::Fputc, "_fputc"),
    (Function::Fileno, "_fileno"),
    (Function::Unlink, "_unlink"),
    (Function::Read, "_read"),
    (Function::Fgetc, "_fgetc"),
    (Function::Fgets, "_fgets"),
    (Function::Fread, "_fread"),
    (Function::Fseek, "_fseek"),
    (Function::Ftell, "_ftell"),
    (Function::Feof, "_feof"),
    (Function::Ferror, "_ferror"),
    (Function::Atexit, "_atexit"),
    (Function::Qsort, "_qsort"),
    (Function::Stdin, "___stdinp"),
    (Function::Getchar, "_getchar"),
    (Function::Ungetc, "_ungetc"),
    (Function::Socket, "_socket"),
    (Function::Bind, "_bind"),
    (Function::Listen, "_listen"),
    (Function::Accept, "_accept"),
    (Function::Connect, "_connect"),
    (Function::Send, "_send"),
    (Function::Recv, "_recv"),
    (Function::SendTo, "_sendto"),
    (Function::RecvFrom, "_recvfrom"),
    (Function::SetSockOpt, "_setsockopt"),
    (Function::GetSockOpt, "_getsockopt"),
    (Function::GetSockName, "_getsockname"),
    (Function::GetPeerName, "_getpeername"),
    (Function::Shutdown, "_shutdown"),
    (Function::Poll, "_poll"),
    (Function::Select, "_select$1050"),
    (Function::Syslog, "_syslog"),
    (Function::SyslogExtended, "_syslog$DARWIN_EXTSN"),
    (Function::TlvAtexit, "__tlv_atexit"),
    (Function::Mmap, "_mmap"),
    (Function::Munmap, "_munmap"),
    (Function::Mprotect, "_mprotect"),
    (Function::Fcntl, "_fcntl"),
    (Function::Chdir, "_chdir"),
    (Function::Chmod, "_chmod"),
    (Function::Link, "_link"),
    (Function::Rename, "_rename"),
    (Function::Access, "_access"),
    (Function::Fsync, "_fsync"),
    (Function::Readlink, "_readlink"),
    (Function::CloseNocancel, "_close$NOCANCEL"),
    (Function::Pread, "_pread"),
    (Function::Pwrite, "_pwrite"),
    (Function::NsArgc, "__NSGetArgc"),
    (Function::NsArgv, "__NSGetArgv"),
    (Function::NsEnviron, "__NSGetEnviron"),
    (Function::Getentropy, "_getentropy"),
    (Function::Sysconf, "_sysconf"),
    (Function::PthreadSelf, "_pthread_self"),
    (Function::StackAddr, "_pthread_get_stackaddr_np"),
    (Function::StackSize, "_pthread_get_stacksize_np"),
    (Function::SetName, "_pthread_setname_np"),
    (Function::MutexAttrInit, "_pthread_mutexattr_init"),
    (Function::MutexAttrDestroy, "_pthread_mutexattr_destroy"),
    (Function::MutexAttrSetType, "_pthread_mutexattr_settype"),
    (Function::MutexInit, "_pthread_mutex_init"),
    (Function::MutexDestroy, "_pthread_mutex_destroy"),
    (Function::MutexLock, "_pthread_mutex_lock"),
    (Function::MutexTryLock, "_pthread_mutex_trylock"),
    (Function::MutexUnlock, "_pthread_mutex_unlock"),
    (Function::SemaphoreCreate, "_dispatch_semaphore_create"),
    (Function::SemaphoreSignal, "_dispatch_semaphore_signal"),
    (Function::SemaphoreWait, "_dispatch_semaphore_wait"),
    (Function::DispatchTime, "_dispatch_time"),
    (Function::DispatchRelease, "_dispatch_release"),
    (Function::ClockGettime, "_clock_gettime"),
    (Function::Nanosleep, "_nanosleep"),
    (Function::SchedYield, "_sched_yield"),
    (Function::PosixMemalign, "_posix_memalign"),
    (Function::Madvise, "_madvise"),
    (Function::PosixMadvise, "_posix_madvise"),
    (Function::SigEmptySet, "_sigemptyset"),
    (Function::SigAddSet, "_sigaddset"),
    (Function::StrerrorR, "_strerror_r"),
    (Function::ToLowerLocale, "___tolower"),
    (Function::NsExecutablePath, "__NSGetExecutablePath"),
    (Function::AttrSetStackSize, "_pthread_attr_setstacksize"),
    (Function::PthreadDetach, "_pthread_detach"),
    (Function::PthreadAttrInit, "_pthread_attr_init"),
    (Function::PthreadAttrDestroy, "_pthread_attr_destroy"),
    (Function::Mkdir, "_mkdir"),
    (Function::Rmdir, "_rmdir"),
    (Function::Symlink, "_symlink"),
    (Function::Opendir, "_opendir$INODE64"),
    (Function::Readdir, "_readdir$INODE64"),
    (Function::ReaddirR, "_readdir_r$INODE64"),
    (Function::Closedir, "_closedir"),
    (Function::Dirfd, "_dirfd"),
    (Function::Lstat, "_lstat$INODE64"),
    (Function::Getcwd, "_getcwd"),
    (Function::Uname, "_uname"),
    (Function::Gethostname, "_gethostname"),
    (Function::Ioctl, "_ioctl"),
    (Function::Setuid, "_setuid"),
    (Function::Setgid, "_setgid"),
    (Function::Setgroups, "_setgroups"),
    (Function::Setpgid, "_setpgid"),
    (Function::ImageCount, "__dyld_image_count"),
    (Function::ImageHeader, "__dyld_get_image_header"),
    (Function::ImageName, "__dyld_get_image_name"),
    (Function::ImageSlide, "__dyld_get_image_vmaddr_slide"),
    (Function::Sysctl, "_sysctl"),
    (Function::GetpwuidR, "_getpwuid_r"),
    (Function::Dlsym, "_dlsym"),
];
/// The slot of the address of the text that is written, and of a name that no file has.
const TEXT_SLOT: u32 = 218;
const MISSING_SLOT: u32 = 219;
const SLOT_COUNT: usize = 220;

const TEXT: &[u8] = b"hi\n";
const MISSING: &[u8] = b"/private/tmp/kikizake-no-such-file\0";
/// The file that the steps of a stream open.
const STREAM: &[u8] = b"/private/tmp/kikizake-dynamic-stream";
const FILE_NAME: &str = "/private/tmp/kikizake-dynamic-stream";

/// One thing that `main` does. What a step adds to is the status that `main` returns.
#[derive(Clone, Copy, Debug)]
enum Step {
    /// calls of libSystem, and what they print
    Calls(&'static [Action], &'static str),
    /// thread-local variables: their values, their addresses, and what runs when a thread ends
    Locals(Locals),
    /// raise of this signal: print what it gave and errno, if it comes back
    Raise(i32),
    /// setlocale of the category to the name: print what it gave, and errno when that is NULL
    Locale(i32, Option<&'static str>),
    /// pathconf of the path and this name: print what it gave and errno
    PathConf(&'static str, i32),
    /// vsnprintf into this many bytes, of a va_list that stands after one argument: print the
    /// text (which is here the C standard's), what it gave, and where the va_list stands
    Va(&'static str, &'static [Argument], u8, &'static str),
    /// realpath of the path (None for NULL), into a buffer of the caller's when the flag is set:
    /// print what it gave, errno when that is NULL, and then the caller's buffer
    Resolve(Option<&'static str>, bool),
    /// strptime of the text by the format into a struct tm whose every byte is 1: print how far it
    /// read (-1 for NULL), the nine fields and tm_gmtoff
    Parsed(&'static str, &'static str),
    /// threads made and joined
    Threads(Threading),
    /// the handling of signals, and the output that the specification says
    Signals(Signals, &'static str),
    /// a function of libm on the bits of its arguments, then errno
    Math(Libm, u64, u64, u64),
    /// write(fd, the text)
    Write(u8),
    /// add RSP & 15 as `main` was entered
    Alignment,
    /// add argc * 16
    Arguments,
    /// add 1 when the environment is empty
    NoEnvironment,
    /// write the first `n` bytes of argv[0]
    Argument(u8),
    /// write the first `n` bytes of apple[0]
    Apple(u8),
    /// add errno
    Errno,
    /// write(99, ..), and add 64 if it did not return -1
    BadWrite,
    /// lseek(1, 0, SEEK_CUR), and add 64 if it did not return -1
    Seek,
    /// open of a name that is not there, and add 64 if it did not return -1
    OpenMissing,
    /// add 1 when getuid and geteuid agree
    SameUser,
    /// add 1 when getpid and getppid differ
    OwnProcess,
    /// dup(1), and write the text to what it gave
    Duplicate,
    /// dup2(1, 9), and write the text to 9
    DuplicateTo,
    /// close(fd)
    Close(u8),
    /// exit(status) (`_exit`) or _exit(status) (`__exit`)
    Exit(u8),
    ExitNow(u8),
    /// store a byte in the slot of `_write`
    StoreSlot,
    /// add 1 when the guard of the stack is not 0
    Guard,
    /// abort()
    Abort,
    /// __stack_chk_fail()
    StackFail,
    /// add what `function` gives of the text and the text from its third byte on, 3 bytes
    /// at most: in this order, or the other way round
    Compare(Function, bool),
    /// add strlen of the name that no file has
    Length,
    /// a function of <string.h> on literal texts, and what it gave
    Text(TextCall),
    /// getc of the stream, printed
    GetByGetc,
    /// clearerr of the stream
    Clear,
    /// print what isatty gave and errno after it
    Terminal(i8),
    /// __assert_rtn, with or without the name of a function
    Assertion(bool),
    /// ___chkstk_darwin of this many bytes: print RAX and RCX after it
    Probe(u32),
    /// pthread_once twice with a function that prints: print what each call gave
    Once,
    /// two keys of pthread_key_create, their values, and a key that was never made
    Keys,
    /// keys until pthread_key_create fails: print how many were made and what it gave
    AllKeys,
    /// print rand
    Random,
    /// print whether environ is main's envp, and its first entry
    Environ,
    /// print what stat$INODE64 and fstat$INODE64 give and the size in each
    Sizes,
    /// print whether fopen$DARWIN_EXTSN of the file and fdopen$DARWIN_EXTSN of stdout give a stream
    Extended,
    /// print strerror of this number and errno after it
    Describe(i8),
    /// perror with this prefix, or with NULL, while errno is ENOENT
    Complaint(Option<&'static str>),
    /// time and gettimeofday: print whether they agree with each other and with the time of the
    /// stream's file, which was just written, and print the zone
    Clocks,
    /// print the names and the invalid rune at the start of _DefaultRuneLocale
    RuneHead,
    /// print the 256 words of _DefaultRuneLocale from this offset
    RuneWords(u32),
    /// print what __maskrune gives of this character with every bit of the mask
    Masked(i32),
    /// ____chkstk_darwin of this many bytes: print RAX and RCX after it
    ProbeDirect(u32),
    /// gmtime_r (or localtime_r) of this time: print the fields, the offset, the zone and what
    /// timegm makes of them
    Broken(i64, bool),
    /// timegm of these seconds, minutes, hours, day, month and year since 1900: print the time
    /// and the fields it leaves
    Normalized([i32; 6]),
    /// the same, with errno after it
    Refused([i32; 6]),
    /// strftime of the gmtime_r of this time: print the text and the length
    Dated(i64, &'static str),
    /// strftime of "%s" of the gmtime_r of this time, with this tm_gmtoff (mktime ignores it)
    Sought(i64, i32),
    /// strftime of "%Z|%z" of the gmtime_r of time 0, with this tm_isdst and tm_gmtoff, and
    /// tm_zone as gmtime_r left it (true) or NULL (false): print the text and the length
    Zoned(i32, i32, bool),
    /// syslog of this priority, format and the number 42 (without openlog); true calls the
    /// `$DARWIN_EXTSN` symbol, which <syslog.h> gives by default
    Syslog(u32, &'static str, bool),
    /// strftime of "%Y-%m-%d" of time 0 into this many bytes: print the length
    Cramped(u8),
    /// print the dirname of the path, or of NULL
    Parent(Option<&'static str>),
    /// add a number
    Add(u32),
    /// dup2(1, 2)
    Join,
    /// add what puts("out") gave
    Puts,
    /// add what putchar(c) gave
    Putchar(u8),
    /// add what printf("n=%d\n", value) gave
    Printf(u32),
    /// printf("%*d", width, 7)
    Wide(u32),
    /// add what fputs("put\n", stdout) gave
    Fputs,
    /// add what fwrite("write\n", 2, 3, stdout) gave
    Fwrite,
    /// add what fprintf(stderr, "e%d\n", 5) gave
    Complain,
    /// add what fflush(stdout) or, when false, fflush(NULL) gave
    Flush(bool),
    /// keep malloc(size) (the block that the steps below name)
    Malloc(u64),
    /// keep calloc(count, size)
    Calloc(u64, u64),
    /// keep realloc(the block, size), or realloc(NULL, size) when true
    Realloc(u64, bool),
    /// add 1 when the block is not NULL
    Nonzero,
    /// add the block's address & 15
    Aligned,
    /// memset(the block, byte, count)
    Fill(u8, u32),
    /// write the first `n` bytes of the block
    Show(u32),
    /// free(the block)
    Free,
    /// free(NULL)
    FreeNull,
    /// free of an address on the stack
    FreeStack,
    /// fwrite(the block, 1, n, stdout)
    Fwritten(u32),
    /// add what puts(the block) gave
    PutsBlock,
    /// add what fputs(the block, stdout) gave
    FputsBlock,
    /// add what printf("x%sy", the block) gave
    PrintfBlock,
    /// add what snprintf(buffer of 8 '.', size, "n=%d", 12345) gave and write the 8 bytes
    Snprintf(u32),
    /// the same with sprintf
    Sprintf,
    /// with errno 99 before it: convert the text in the base, and printf the value, how far
    /// the end pointer is from the text, and errno
    Long(&'static str, u32),
    Unsigned(&'static str, u32),
    /// with errno 99 before it: printf what atoi or atol gave of the text, and errno
    Whole(&'static str),
    Wider(&'static str),
    /// keep strdup(the text)
    Duplicated(&'static str),
    /// make the text the first entry of envp (the next entry is apple[0], then its end)
    Environment(&'static str),
    /// printf("[%s]\n", getenv(name))
    Lookup(&'static str),
    /// unlink the stream's file
    Unlink,
    /// keep fopen(the stream's file, mode) (the stream that the steps below name)
    Fopen(&'static str),
    /// keep fdopen(1, "w")
    Fdopen,
    /// open the stream's file with these flags (nothing: descriptor 9, which is not open), move it
    /// to this position, and fdopen the descriptor with this mode; the stream is kept
    Adopt(Option<u8>, u8, &'static str),
    /// add 1 when the stream is not NULL
    Opened,
    /// add fileno(the stream)
    Fileno,
    /// add what fputs(the text, the stream) gave
    Sent(&'static str),
    /// add what fwrite(the block, 1, n, the stream) gave
    Filled(u32),
    /// add what fprintf(the stream, "n=%d\n", value) gave
    Recorded(u32),
    /// add what fputc(c, the stream) gave
    Fputc(u8),
    /// add what fflush(the stream) gave
    Emptied,
    /// add what fclose(the stream) gave
    Fclose,
    /// open the stream's file, printf("size=%ld;") of its end, write its first 8 bytes,
    /// close
    Peek,
    /// printf("%ld;") of fgetc(the stream)
    Get,
    /// printf("%s;") of fgets(a buffer of 64, size, the stream): "(null)" when it gave NULL
    Line(u32),
    /// printf("%ld;") of fread(a buffer of 16384 on the stack, size, count, the stream), and
    /// write the first 4 bytes of the buffer
    Take(u32, u32),
    /// printf("%ld;") of fseek(the stream, offset, whence)
    Seek2(i32, u8),
    /// printf("%ld;") of ftell(the stream)
    Tell,
    /// printf("@%ld;") of lseek(fileno(the stream), 0, SEEK_CUR)
    Offset,
    /// printf("%ld;") of feof and of ferror
    AtEnd,
    Failed,
    /// add what atexit(a function that puts the name, then does `after`) gave
    Later(&'static str, After),
    /// qsort of `count` elements of 8 bytes (a key, then the number of its first place) with a
    /// function that printfs the numbers of the two it compares; then printf of the numbers
    Sorted(u8, Keys),
    /// the case's standard input: a pipe that holds the text, so many times over
    Input(&'static str, u32),
    /// r15 = stdin: the steps of a stream are on it
    UseStdin,
    /// r15 = stdout (1) or stderr (2): the steps of a stream are on it
    UseOutput(u8),
    /// add ferror of the stream
    TallyFailed,
    /// printf("%ld;") of getchar()
    Getchar,
    /// printf("%ld;") of ungetc(value, the stream)
    Unget(i32),
    /// printf("%ld;") of read(0, a buffer, size) and then of its first 4 bytes
    ReadInput(u32),
    /// calls of the socket functions, each printed with what it returned and errno
    Net(&'static [Net]),
}

/// One thing done with the sockets of a program: it keeps four descriptors, one address
/// (`struct sockaddr_in`) and a buffer. The first number of an operation says which
/// descriptor it is on.
#[derive(Clone, Copy, Debug)]
enum Net {
    /// socket(AF_INET, type, 0)
    Open(u8, u8),
    /// write an address into the one that bind, connect and sendto take
    Address(Place),
    Bind(u8),
    Listen(u8, u8),
    /// getsockname and getpeername into the address, which is printed too
    Name(u8),
    Peer(u8),
    Connect(u8),
    /// accept, keeping what it returns as the second descriptor; the peer's address is kept
    Accept(u8, u8),
    /// send the first bytes of the text "abcdefgh"
    Send(u8, u8),
    /// recv with a size and flags, printing what came
    Recv(u8, u8, u8),
    SendTo(u8, u8),
    RecvFrom(u8, u8, u8),
    Shutdown(u8, u8),
    Close(u8),
    /// write(the descriptor, the first bytes of the text) and read into the buffer
    Write(u8, u8),
    Read(u8, u8),
    /// setsockopt(SOL_SOCKET, SO_REUSEADDR, 1)
    Reuse(u8),
    /// getsockopt(SOL_SOCKET, name), printing the value
    Option(u8, u16),
    /// poll of the watched descriptors and events, waiting that many milliseconds; the answer
    /// and each revents are printed
    Poll(&'static [(Watched, u8)], u16),
    /// select of the descriptors for reading and for writing, waiting that many
    /// milliseconds; the answer and the first word of each set are printed
    Select(&'static [u8], &'static [u8], u16),
    /// select on empty sets with these seconds and microseconds
    SelectFor(i8, i32),
}

/// A call of <string.h>. A function that writes does so on sixteen dots, and what it gave
/// (the distance from the start of the dots) and the dots are printed. A search prints the
/// distance from the start of its text, or -1 for NULL.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TextCall {
    Copy(&'static str),
    CopyUpTo(&'static str, u8),
    /// memset_pattern16 of this length with "0123456789abcdef"
    Pattern(u8),
    Last(&'static str, u8),
    Find(&'static str, &'static str),
    Span(&'static str, &'static str),
    Byte(&'static str, u8, u8),
    /// memmem of the first bytes of each
    Bytes(&'static str, u8, &'static str, u8),
}

/// What memset_pattern16 repeats.
const PATTERN: &str = "0123456789abcdef";

/// The bytes of a literal with its terminating zero.
fn terminated(text: &str) -> Vec<u8> {
    text.bytes().chain([0]).collect()
}

/// What a call of <string.h> prints.
fn text_answer(call: TextCall) -> String {
    let written = |returned: Option<usize>, buffer: &[u8]| {
        let shown: String = buffer.iter().take_while(|&&byte| byte != 0).map(|&byte| char::from(byte)).collect();
        match returned {
            Some(returned) => format!("{returned};{shown};"),
            None => format!("{shown};"),
        }
    };
    let found = |at: Option<usize>| at.map_or_else(|| "-1;".to_owned(), |at| format!("{at};"));
    let mut dots = [b'.'; 16].to_vec();
    dots.push(0);
    let put = |dots: &mut Vec<u8>, bytes: &[u8]| {
        for (to, &byte) in dots.iter_mut().zip(bytes) {
            *to = byte;
        }
    };
    let first = |text: &str, size: u8| terminated(text).into_iter().take(usize::from(size)).collect::<Vec<u8>>();
    match call {
        TextCall::Copy(source) => {
            put(&mut dots, &terminated(source));
            written(Some(0), &dots)
        }
        TextCall::CopyUpTo(source, size) => {
            let bytes: Vec<u8> = source.bytes().chain(std::iter::repeat(0)).take(usize::from(size)).collect();
            put(&mut dots, &bytes);
            written(Some(0), &dots)
        }
        TextCall::Pattern(size) => {
            let bytes: Vec<u8> = PATTERN.bytes().cycle().take(usize::from(size)).collect();
            put(&mut dots, &bytes);
            written(None, &dots)
        }
        TextCall::Last(text, byte) => found(terminated(text).iter().rposition(|&each| each == byte)),
        TextCall::Find(text, needle) => found(text.find(needle)),
        TextCall::Span(text, accept) => format!("{};", text.bytes().take_while(|&byte| accept.bytes().any(|each| each == byte)).count()),
        TextCall::Byte(text, byte, size) => found(first(text, size).iter().position(|&each| each == byte)),
        // (memmem of macOS finds no empty needle)
        TextCall::Bytes(text, size, needle, length) => {
            let (text, needle) = (first(text, size), first(needle, length));
            found(if needle.is_empty() { None } else { text.windows(needle.len()).position(|window| window == needle) })
        }
    }
}

/// What a pollfd names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Watched {
    /// what a place of the program holds
    Place(u8),
    /// -1
    Skipped,
    /// standard input
    Input,
    /// standard output
    Output,
    /// a number that nothing was opened on
    Unopened,
}

impl Watched {
    fn number(self) -> Option<i32> {
        match self {
            Self::Place(_) => None,
            Self::Skipped => Some(-1),
            Self::Input => Some(0),
            Self::Output => Some(1),
            Self::Unopened => Some(60),
        }
    }
}

/// POLLIN, POLLOUT, POLLHUP and POLLNVAL.
const POLLIN: u8 = 1;
const POLLOUT: u8 = 4;
const POLLHUP: u8 = 0x10;
const POLLNVAL: u8 = 0x20;

/// An address with port 0, or the one that the address already holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// 0.0.0.0
    Any,
    /// 127.0.0.1
    Loopback,
    /// 192.0.2.1, which no machine has
    Elsewhere,
}

impl Place {
    fn address(self) -> [u8; 4] {
        match self {
            Self::Any => [0; 4],
            Self::Loopback => [127, 0, 0, 1],
            Self::Elsewhere => [192, 0, 2, 1],
        }
    }
}

/// Where the parts of the frame of [`Step::Net`] are.
const ADDRESS: u8 = 16;
const LENGTH: u8 = 32;
const VALUE: u8 = 36;
const BUFFER_AT: u8 = 40;
const RESULT: u8 = 64;
const FRAME: u8 = 96;
/// What a socket program sends.
const PAYLOAD: &[u8] = b"abcdefgh";
/// What MSG_DONTWAIT and the two names of getsockopt are.
const DONTWAIT: u8 = 0x80;
const SO_ERROR: u16 = 0x1007;
const SO_TYPE: u16 = 0x1008;
const SOCK_STREAM: u8 = 1;
const SOCK_DGRAM: u8 = 2;

/// What a function given to atexit does after its puts.
#[derive(Clone, Copy, Debug)]
enum After {
    Return,
    /// exit(status)
    Exit(u8),
    /// _exit(status)
    Quit(u8),
    /// atexit(a function that puts "inner")
    Register,
}

/// The keys of the elements that are sorted.
#[derive(Clone, Copy, Debug)]
enum Keys {
    Rising,
    Falling,
    Same,
    /// (i * 37 + 11) modulo the number
    Mixed(u8),
    /// rising to the middle, then falling
    Hill,
    /// rising, but the last one is the least
    LastLeast,
}

impl Keys {
    fn key(self, at: u8, count: u8) -> u32 {
        let at = u32::from(at);
        let count = u32::from(count);
        match self {
            Self::Rising => at,
            Self::Falling => count.saturating_sub(at),
            Self::Same => 5,
            Self::Mixed(modulus) => at.saturating_mul(37).saturating_add(11).checked_rem(u32::from(modulus)).unwrap_or(0),
            Self::Hill => at.min(count.saturating_sub(at)),
            Self::LastLeast => {
                if at.saturating_add(1) == count {
                    0
                } else {
                    at.saturating_add(1)
                }
            }
        }
    }
}

/// The cases: a name and what `main` does.
/// EOVERFLOW
const OVERFLOW: i32 = 84;

/// what the function of libm answers, and what it stores through its pointer
fn libm(function: Libm, first: u64, second: u64, third: u64) -> (u64, u64) {
    let [x, y, z] = [first, second, third].map(f64::from_bits);
    let n = i64::from_le_bytes(second.to_le_bytes());
    let value = match function {
        Libm::Fma => x.mul_add(y, z),
        Libm::Fmod => math::fmod(x, y),
        Libm::Remainder => math::remainder(x, y),
        Libm::Frexp => {
            let (mantissa, exponent) = math::frexp(x);
            let [a, b, c, d, ..] = exponent.to_le_bytes();
            return (mantissa.to_bits(), u64::from(u32::from_le_bytes([a, b, c, d])));
        }
        Libm::Modf => {
            let (fraction, whole) = math::modf(x);
            return (fraction.to_bits(), whole.to_bits());
        }
        Libm::Ldexp | Libm::Scalbln => math::ldexp(x, n),
        Libm::Scalb => math::scalb(x, y),
        Libm::Nextafter => math::nextafter(x, y),
        Libm::Nexttoward => {
            let [low, high, ..] = third.to_le_bytes();
            math::nexttoward(x, second, u16::from_le_bytes([low, high]))
        }
        Libm::Fdim => math::fdim(x, y),
        Libm::Logb => math::logb(x),
    };
    (value.to_bits(), 0)
}

/// The directories that the cases of realpath walk, the links that macOS has at its root, and
/// the one file that a case makes before it asks.
const DIRECTORIES: [&str; 5] = ["/private", "/private/tmp", "/private/var", "/private/var/tmp", "/usr"];
const LINKS: [(&str, &str); 2] = [("/tmp", "/private/tmp"), ("/var", "/private/var")];

/// The path that realpath walked to, or errno and how far it got (what it leaves in the
/// caller's buffer).
fn walked(path: &str) -> Result<String, (u32, String)> {
    let Some(rest) = path.strip_prefix('/') else { return Err((ENOENT, String::new())) };
    let mut done = String::new();
    for component in rest.split('/') {
        match component {
            "" | "." => {}
            ".." => done.truncate(done.rfind('/').unwrap_or_default()),
            name => {
                let next = format!("{done}/{name}");
                // (only a name under a file fails: a slash, `.` or `..` after it does not)
                if done == FILE_NAME {
                    return Err((ENOTDIR, next));
                }
                let spelled = |known: &&str| known.eq_ignore_ascii_case(&next);
                if let Some((_, target)) = LINKS.iter().find(|(link, _)| spelled(link)) {
                    done = (*target).to_owned();
                } else if let Some(known) = DIRECTORIES.iter().chain([&FILE_NAME]).find(|known| spelled(known)) {
                    done = (*known).to_owned();
                } else {
                    return Err((ENOENT, next));
                }
            }
        }
    }
    Ok(if done.is_empty() { "/".to_owned() } else { done })
}

/// what realpath gave and errno, then the caller's buffer
fn resolved(path: Option<&str>, buffered: bool) -> String {
    let (answer, buffer) = match path.map(walked) {
        None => (format!("(null),{EINVAL};"), String::new()),
        Some(Ok(path)) => (format!("{path},0;"), path),
        Some(Err((errno, reached))) => (format!("(null),{errno};"), reached),
    };
    if buffered { format!("{answer}[{buffer}];") } else { answer }
}

/// what pathconf of this file system answers, and errno
fn path_conf(path: &str, name: i32) -> String {
    let value = match (path, name) {
        ("" | "/no/such", _) => return "-1,2;".to_owned(),
        // (devfs)
        ("/dev/null", 1) => Some(32767),
        ("/dev/null", 2 | 3) => Some(1024),
        ("/dev/null", 6) => Some(512),
        ("/dev/null", 7) => Some(200_112),
        ("/dev/null", 9 | 24) => Some(255),
        ("/dev/null", 13 | 14 | 19 | 25) => Some(0),
        ("/dev/null", 15..=17) => Some(1),
        ("/dev/null", 20 | 22 | 23) => Some(4096),
        ("/dev/null", 21) => Some(65536),
        ("/dev/null", 26) => Some(31),
        ("/dev/null", _) => None,
        // (APFS, a directory or a regular file)
        (_, 1) => Some(32767),
        (_, 4 | 10 | 24) => Some(255),
        (_, 5) => Some(1024),
        (_, 6) => Some(512),
        (_, 7 | 8) => Some(200_112),
        (_, 11 | 14 | 19 | 25) => Some(0),
        (_, 12 | 13 | 15..=17) => Some(1),
        (_, 18 | 26) => Some(56),
        (_, 20 | 22 | 23 | 27) => Some(4096),
        (_, 21) => Some(65536),
        _ => None,
    };
    match value {
        Some(value) => format!("{value},0;"),
        None => format!("-1,{EINVAL};"),
    }
}

static CASES: [(&str, &[Step]); 651] = [
    ("write", &[Step::Write(1), Step::Add(3)]),
    ("start", &[Step::Alignment, Step::Arguments, Step::NoEnvironment]),
    ("paths", &[Step::Argument(13), Step::Apple(29)]),
    ("status", &[Step::Add(0x1234)]),
    ("exit", &[Step::Write(1), Step::Exit(7), Step::Write(1)]),
    ("exit_now", &[Step::ExitNow(8), Step::Write(1)]),
    ("errno", &[Step::BadWrite, Step::Errno]),
    ("errno_stays", &[Step::BadWrite, Step::Write(1), Step::Errno]),
    ("seek_pipe", &[Step::Seek, Step::Errno]),
    ("open_missing", &[Step::OpenMissing, Step::Errno]),
    ("who", &[Step::SameUser, Step::OwnProcess]),
    ("duplicates", &[Step::Duplicate, Step::DuplicateTo]),
    ("closed", &[Step::Close(1), Step::Write(1), Step::Errno]),
    ("sealed", &[Step::Write(1), Step::StoreSlot, Step::Write(1)]),
    ("guard", &[Step::Guard]),
    ("abort", &[Step::Write(1), Step::Abort, Step::Write(1)]),
    ("stack_fail", &[Step::Write(1), Step::StackFail, Step::Write(1)]),
    ("memcmp_more", &[Step::Compare(Function::Memcmp, true)]),
    ("memcmp_less", &[Step::Compare(Function::Memcmp, false)]),
    ("strcmp_more", &[Step::Compare(Function::Strcmp, true)]),
    ("strcmp_less", &[Step::Compare(Function::Strcmp, false)]),
    ("strncmp_more", &[Step::Compare(Function::Strncmp, true)]),
    ("strncmp_less", &[Step::Compare(Function::Strncmp, false)]),
    ("strlen", &[Step::Length]),
    ("getc", &[Step::Unlink, Step::Fopen("w"), Step::Fputc(65), Step::Fputc(255), Step::Fclose, Step::Fopen("r"), Step::GetByGetc, Step::GetByGetc, Step::GetByGetc, Step::AtEnd]),
    ("clearerr", &[Step::Unlink, Step::Fopen("w"), Step::GetByGetc, Step::Failed, Step::Clear, Step::Failed, Step::Fclose, Step::Fopen("r"), Step::GetByGetc, Step::AtEnd, Step::Clear, Step::AtEnd]),
    ("isatty", &[Step::Input("", 1), Step::Terminal(0), Step::Terminal(1), Step::Terminal(9), Step::Terminal(-1)]),
    ("assertion", &[Step::Join, Step::Puts, Step::Assertion(true)]),
    ("assertion_nameless", &[Step::Join, Step::Assertion(false)]),
    ("once", &[Step::Once]),
    ("keys", &[Step::Keys]),
    ("keys_all", &[Step::AllKeys]),
    ("rand", &[Step::Random, Step::Random, Step::Random, Step::Random]),
    ("environ", &[Step::Environ]),
    ("stat_inode64", &[Step::Unlink, Step::Fopen("w"), Step::Fputc(65), Step::Fputc(66), Step::Fclose, Step::Sizes]),
    ("extended", &[Step::Unlink, Step::Fopen("w"), Step::Fclose, Step::Extended]),
    ("strerror_0", &[Step::Describe(-1), Step::Describe(0), Step::Describe(1), Step::Describe(2), Step::Describe(3), Step::Describe(4), Step::Describe(5), Step::Describe(6), Step::Describe(7), Step::Describe(8), Step::Describe(9), Step::Describe(10), Step::Describe(11), Step::Describe(12)]),
    ("strerror_1", &[Step::Describe(13), Step::Describe(14), Step::Describe(15), Step::Describe(16), Step::Describe(17), Step::Describe(18), Step::Describe(19), Step::Describe(20), Step::Describe(21), Step::Describe(22), Step::Describe(23), Step::Describe(24), Step::Describe(25), Step::Describe(26)]),
    ("strerror_2", &[Step::Describe(27), Step::Describe(28), Step::Describe(29), Step::Describe(30), Step::Describe(31), Step::Describe(32), Step::Describe(33), Step::Describe(34), Step::Describe(35), Step::Describe(36), Step::Describe(37), Step::Describe(38), Step::Describe(39), Step::Describe(40)]),
    ("strerror_3", &[Step::Describe(41), Step::Describe(42), Step::Describe(43), Step::Describe(44), Step::Describe(45), Step::Describe(46), Step::Describe(47), Step::Describe(48), Step::Describe(49), Step::Describe(50), Step::Describe(51), Step::Describe(52), Step::Describe(53), Step::Describe(54)]),
    ("strerror_4", &[Step::Describe(55), Step::Describe(56), Step::Describe(57), Step::Describe(58), Step::Describe(59), Step::Describe(60), Step::Describe(61), Step::Describe(62), Step::Describe(63), Step::Describe(64), Step::Describe(65), Step::Describe(66), Step::Describe(67), Step::Describe(68)]),
    ("strerror_5", &[Step::Describe(69), Step::Describe(70), Step::Describe(71), Step::Describe(72), Step::Describe(73), Step::Describe(74), Step::Describe(75), Step::Describe(76), Step::Describe(77), Step::Describe(78), Step::Describe(79), Step::Describe(80), Step::Describe(81), Step::Describe(82)]),
    ("strerror_6", &[Step::Describe(83), Step::Describe(84), Step::Describe(85), Step::Describe(86), Step::Describe(87), Step::Describe(88), Step::Describe(89), Step::Describe(90), Step::Describe(91), Step::Describe(92), Step::Describe(93), Step::Describe(94), Step::Describe(95), Step::Describe(96)]),
    ("strerror_7", &[Step::Describe(97), Step::Describe(98), Step::Describe(99), Step::Describe(100), Step::Describe(101), Step::Describe(102), Step::Describe(103), Step::Describe(104), Step::Describe(105), Step::Describe(106), Step::Describe(107), Step::Describe(108), Step::Describe(109)]),
    ("perror", &[Step::Join, Step::Complaint(Some("x")), Step::Complaint(Some("")), Step::Complaint(None)]),
    ("clocks", &[Step::Unlink, Step::Fopen("w"), Step::Fclose, Step::Clocks]),
    ("rune_head", &[Step::RuneHead]),
    ("rune_types", &[Step::RuneWords(60)]),
    ("rune_lower", &[Step::RuneWords(1084)]),
    ("rune_upper", &[Step::RuneWords(2108)]),
    ("maskrune", &[Step::Masked(0), Step::Masked(32), Step::Masked(65), Step::Masked(102), Step::Masked(127), Step::Masked(128), Step::Masked(160), Step::Masked(233), Step::Masked(255), Step::Masked(256), Step::Masked(0x3042), Step::Masked(-1)]),
    ("chkstk_direct", &[Step::ProbeDirect(8), Step::ProbeDirect(9000)]),
    ("gmtime_a", &[Step::Broken(0, false), Step::Broken(1, false), Step::Broken(-1, false), Step::Broken(951782400, false)]),
    ("gmtime_b", &[Step::Broken(1609459199, false), Step::Broken(1735516800, false), Step::Broken(-2208988800, false), Step::Broken(253402300800, false)]),
    ("localtime", &[Step::Broken(-62009366400, true), Step::Broken(2147483648, true), Step::Broken(0, true), Step::Broken(951782400, true)]),
    ("timegm_a", &[Step::Normalized([0, 0, 0, 1, 0, 70]), Step::Normalized([61, 0, 0, 1, 0, 70]), Step::Normalized([0, 0, 25, 31, 11, 99])]),
    ("timegm_b", &[Step::Normalized([0, 0, 0, 0, 2, 100]), Step::Normalized([-1, -1, -1, 1, 13, 101]), Step::Normalized([0, 0, 0, 400, -1, 124])]),
    ("strftime_0", &[Step::Dated(1735516799, "%a %A %b %B %h"), Step::Dated(1735516799, "%c"), Step::Dated(1735516799, "%C %d %D %e %F %g %G"), Step::Dated(1735516799, "%H %I %j %k %l %m %M %n %p"), Step::Dated(1735516799, "%r|%R|%S|%t|%T|%u")]),
    ("strftime_1", &[Step::Dated(1735516799, "%U %V %v %w %W %x %X"), Step::Dated(1735516799, "%y %Y %z %Z %% %+"), Step::Dated(1735516799, "%s %Ey %Od %q"), Step::Dated(1735516799, "plain %"), Step::Dated(1735516799, "")]),
    ("strftime_2", &[Step::Dated(45296, "%a %A %b %B %h"), Step::Dated(45296, "%c"), Step::Dated(45296, "%C %d %D %e %F %g %G"), Step::Dated(45296, "%H %I %j %k %l %m %M %n %p"), Step::Dated(45296, "%r|%R|%S|%t|%T|%u")]),
    ("strftime_3", &[Step::Dated(45296, "%U %V %v %w %W %x %X"), Step::Dated(45296, "%y %Y %z %Z %% %+"), Step::Dated(45296, "%s %Ey %Od %q"), Step::Dated(45296, "plain %"), Step::Dated(45296, "")]),
    ("strftime_4", &[Step::Dated(-62009319600, "%a %A %b %B %h"), Step::Dated(-62009319600, "%c"), Step::Dated(-62009319600, "%C %d %D %e %F %g %G"), Step::Dated(-62009319600, "%H %I %j %k %l %m %M %n %p"), Step::Dated(-62009319600, "%r|%R|%S|%t|%T|%u")]),
    ("strftime_5", &[Step::Dated(-62009319600, "%U %V %v %w %W %x %X"), Step::Dated(-62009319600, "%y %Y %z %Z %% %+"), Step::Dated(-62009319600, "%s %Ey %Od %q"), Step::Dated(-62009319600, "plain %"), Step::Dated(-62009319600, "")]),
    ("syslog", &[Step::Syslog(8, "one line", false), Step::Puts]),
    ("syslog_format", &[Step::Syslog(6, "%d and %%", true), Step::Puts]),
    ("syslog_errno", &[Step::Syslog(6, "x", false), Step::Errno]),
    ("syslog_errno_extended", &[Step::Syslog(6, "x", true), Step::Errno]),
    ("syslog_errno_emergency", &[Step::Syslog(8, "x", false), Step::Errno]),
    ("syslog_errno_kept", &[Step::BadWrite, Step::Syslog(6, "x", false), Step::Errno]),
    ("syslog_errno_again", &[Step::Syslog(6, "x", false), Step::BadWrite, Step::Syslog(8, "x", false), Step::Errno]),
    ("syslog_errno_masked", &[Step::BadWrite, Step::Syslog(7, "x", false), Step::Errno]),
    ("syslog_closed", &[Step::Close(2), Step::Syslog(8, "one line", false), Step::Errno, Step::Puts]),
    ("strftime_zoneless", &[Step::Zoned(0, 3600, false), Step::Zoned(1, 3600, false), Step::Zoned(-1, 3600, false), Step::Zoned(2, 3600, false)]),
    ("strftime_offsets", &[Step::Zoned(0, 0, true), Step::Zoned(0, 3600, true), Step::Zoned(0, -19800, true), Step::Zoned(1, 3600, true), Step::Zoned(-1, 3600, true), Step::Zoned(0, -19800, false), Step::Zoned(1, 0, false)]),
    ("strftime_weeks", &[Step::Dated(1609459200, "%G-W%V %g %U %W %j"), Step::Dated(1451606400, "%G-W%V %g %U %W %j"), Step::Dated(1388534400, "%G-W%V %g %U %W %j"), Step::Dated(1293840000, "%G-W%V %g %U %W %j"), Step::Dated(1262304000, "%G-W%V %g %U %W %j"), Step::Dated(1104537600, "%G-W%V %g %U %W %j"), Step::Dated(978220800, "%G-W%V %g %U %W %j")]),
    ("strftime_cramped", &[Step::Cramped(11), Step::Cramped(10), Step::Cramped(4), Step::Cramped(0)]),
    ("dirname", &[Step::Parent(None), Step::Parent(Some("")), Step::Parent(Some("/")), Step::Parent(Some("//")), Step::Parent(Some("a")), Step::Parent(Some("a/")), Step::Parent(Some("/a")), Step::Parent(Some("a/b")), Step::Parent(Some("/a//b//")), Step::Parent(Some("./x")), Step::Parent(Some("..")), Step::Parent(Some("a/b/c"))]),
    ("timegm_early_0", &[Step::Refused([0, 0, 0, 1, 0, 0]), Step::Refused([-1, 0, 0, 1, 0, 0]), Step::Refused([59, 59, 23, 31, 11, -1]), Step::Refused([0, 0, 0, 1, 12, -1])]),
    ("timegm_early_1", &[Step::Refused([0, 0, 0, 1, -1, 0]), Step::Refused([0, 0, 24, 31, 11, -1]), Step::Refused([0, 0, 0, 400, 0, -1]), Step::Refused([0, 0, 0, 1, 0, -1895])]),
    ("timegm_errno", &[Step::Refused([0, 0, 0, 1, 0, 100]), Step::Refused([0, 0, 0, 1, 0, 70]), Step::Refused([0, 0, 0, 19, 0, 138]), Step::Refused([61, 0, 0, 1, 0, 1])]),
    ("timegm_edge_a", &[Step::Refused([60, 59, 23, 31, 11, -1]), Step::Refused([-60, 0, 0, 1, 0, 0]), Step::Refused([0, 60, 23, 31, 11, -1]), Step::Refused([0, -1, 0, 1, 0, 0])]),
    ("timegm_edge_b", &[Step::Refused([0, 0, 0, 1, 0, 2147483647]), Step::Refused([0, 0, 0, 1, 0, 2147481747]), Step::Refused([0, 0, 0, 1, 0, 2147481748]), Step::Refused([0, 0, 0, 1, 12, 2147481747])]),
    ("timegm_edge_c", &[Step::Refused([0, 0, 0, 1, 12, 2147483647]), Step::Refused([61, 59, 23, 31, 11, -1]), Step::Refused([-3600, 0, 0, 1, 0, 0]), Step::Refused([-1, -1, 0, 1, 0, 0])]),
    ("strftime_seconds", &[Step::Sought(1735516799, 0), Step::Sought(1735516799, 3600), Step::Sought(-62009319600, 0), Step::Sought(-2208988801, 0)]),
    ("fma_0", &[Step::Math(Libm::Fma, 0x3FB999999999999A, 0x4024000000000000, 0xBFF0000000000000), Step::Math(Libm::Fma, 0x3FF8000000000000, 0x4000000000000000, 0x3FD0000000000000), Step::Math(Libm::Fma, 0x7FEFFFFFFFFFFFFF, 0x4000000000000000, 0xFFEFFFFFFFFFFFFF), Step::Math(Libm::Fma, 0x0000000000000001, 0x3FE0000000000000, 0x0000000000000001), Step::Math(Libm::Fma, 0x7FF0000000000000, 0, 0x3FF0000000000000), Step::Math(Libm::Fma, 0x7FF0000000000000, 0x3FF0000000000000, 0xFFF0000000000000), Step::Math(Libm::Fma, 0, 0xBFF0000000000000, 0), Step::Math(Libm::Fma, 0x8000000000000000, 0x3FF0000000000000, 0x8000000000000000)]),
    ("fma_1", &[Step::Math(Libm::Fma, 0x7FF8000000000123, 0x3FF0000000000000, 0x3FF0000000000000), Step::Math(Libm::Fma, 0x3FF0000000000000, 0xFFF8000000000456, 0x3FF0000000000000), Step::Math(Libm::Fma, 0x3FF0000000000000, 0x3FF0000000000000, 0x7FF8000000000123), Step::Math(Libm::Fma, 0x7FF8000000000123, 0xFFF8000000000456, 0x7FF0000000000789), Step::Math(Libm::Fma, 0x7FF0000000000789, 0x3FF0000000000000, 0xFFF8000000000456), Step::Math(Libm::Fma, 0, 0x7FF0000000000000, 0x7FF8000000000123), Step::Math(Libm::Fma, 0x0010000000000000, 0x0010000000000000, 0x0010000000000000), Step::Math(Libm::Fma, 0x4008000000000000, 0x3FD5555555555555, 0xBFF0000000000000)]),
    ("fmod_0", &[Step::Math(Libm::Fmod, 0x4016000000000000, 0x4000000000000000, 0), Step::Math(Libm::Fmod, 0xC016000000000000, 0x4000000000000000, 0), Step::Math(Libm::Fmod, 0x4014000000000000, 0x4008000000000000, 0), Step::Math(Libm::Fmod, 0x401C000000000000, 0x4000000000000000, 0), Step::Math(Libm::Fmod, 0x4014000000000000, 0x4000000000000000, 0), Step::Math(Libm::Fmod, 0x7E37E43C8800759C, 0x4008000000000000, 0), Step::Math(Libm::Fmod, 0x4018000000000000, 0xC008000000000000, 0), Step::Math(Libm::Fmod, 0xC018000000000000, 0x4008000000000000, 0)]),
    ("fmod_1", &[Step::Math(Libm::Fmod, 0x3FF0000000000000, 0, 0), Step::Math(Libm::Fmod, 0x7FF0000000000000, 0x3FF0000000000000, 0), Step::Math(Libm::Fmod, 0x3FF0000000000000, 0x7FF0000000000000, 0), Step::Math(Libm::Fmod, 0, 0x3FF0000000000000, 0), Step::Math(Libm::Fmod, 0x8000000000000000, 0x3FF0000000000000, 0), Step::Math(Libm::Fmod, 0x7FF8000000000123, 0x3FF0000000000000, 0), Step::Math(Libm::Fmod, 0x3FF0000000000000, 0xFFF8000000000456, 0), Step::Math(Libm::Fmod, 0x7FF8000000000123, 0xFFF8000000000456, 0)]),
    ("fmod_2", &[Step::Math(Libm::Fmod, 0x7FF0000000000789, 0x3FF0000000000000, 0), Step::Math(Libm::Fmod, 0x3FF0000000000000, 0x7FF0000000000789, 0), Step::Math(Libm::Fmod, 0x7FEFFFFFFFFFFFFF, 0x00000000000017B8, 0), Step::Math(Libm::Fmod, 0x000FFFFFFFFFFFFF, 0x0000000000000001, 0), Step::Math(Libm::Fmod, 0x7FEFFFFFFFFFFFFF, 0x7FEFFFFFFFFFFFFF, 0), Step::Math(Libm::Fmod, 0x7FEAB36D48E1ACF0, 0x7FE1CCF385EBC8A0, 0), Step::Math(Libm::Fmod, 0x0000000000000003, 0x0000000000000002, 0), Step::Math(Libm::Fmod, 0x7FF0000000000000, 0, 0)]),
    ("remainder_0", &[Step::Math(Libm::Remainder, 0x4016000000000000, 0x4000000000000000, 0), Step::Math(Libm::Remainder, 0xC016000000000000, 0x4000000000000000, 0), Step::Math(Libm::Remainder, 0x4014000000000000, 0x4008000000000000, 0), Step::Math(Libm::Remainder, 0x401C000000000000, 0x4000000000000000, 0), Step::Math(Libm::Remainder, 0x4014000000000000, 0x4000000000000000, 0), Step::Math(Libm::Remainder, 0x7E37E43C8800759C, 0x4008000000000000, 0), Step::Math(Libm::Remainder, 0x4018000000000000, 0xC008000000000000, 0), Step::Math(Libm::Remainder, 0xC018000000000000, 0x4008000000000000, 0)]),
    ("remainder_1", &[Step::Math(Libm::Remainder, 0x3FF0000000000000, 0, 0), Step::Math(Libm::Remainder, 0x7FF0000000000000, 0x3FF0000000000000, 0), Step::Math(Libm::Remainder, 0x3FF0000000000000, 0x7FF0000000000000, 0), Step::Math(Libm::Remainder, 0, 0x3FF0000000000000, 0), Step::Math(Libm::Remainder, 0x8000000000000000, 0x3FF0000000000000, 0), Step::Math(Libm::Remainder, 0x7FF8000000000123, 0x3FF0000000000000, 0), Step::Math(Libm::Remainder, 0x3FF0000000000000, 0xFFF8000000000456, 0), Step::Math(Libm::Remainder, 0x7FF8000000000123, 0xFFF8000000000456, 0)]),
    ("remainder_2", &[Step::Math(Libm::Remainder, 0x7FF0000000000789, 0x3FF0000000000000, 0), Step::Math(Libm::Remainder, 0x3FF0000000000000, 0x7FF0000000000789, 0), Step::Math(Libm::Remainder, 0x7FEFFFFFFFFFFFFF, 0x00000000000017B8, 0), Step::Math(Libm::Remainder, 0x000FFFFFFFFFFFFF, 0x0000000000000001, 0), Step::Math(Libm::Remainder, 0x7FEFFFFFFFFFFFFF, 0x7FEFFFFFFFFFFFFF, 0), Step::Math(Libm::Remainder, 0x7FEAB36D48E1ACF0, 0x7FE1CCF385EBC8A0, 0), Step::Math(Libm::Remainder, 0x0000000000000003, 0x0000000000000002, 0), Step::Math(Libm::Remainder, 0x7FF0000000000000, 0, 0)]),
    ("frexp_0", &[Step::Math(Libm::Frexp, 0, 0, 0), Step::Math(Libm::Frexp, 0x8000000000000000, 0, 0), Step::Math(Libm::Frexp, 0x3FF0000000000000, 0, 0), Step::Math(Libm::Frexp, 0xC004000000000000, 0, 0), Step::Math(Libm::Frexp, 0x4020000000000000, 0, 0), Step::Math(Libm::Frexp, 0x0000000000000001, 0, 0), Step::Math(Libm::Frexp, 0x000FFFFFFFFFFFFF, 0, 0), Step::Math(Libm::Frexp, 0x0010000000000000, 0, 0)]),
    ("frexp_1", &[Step::Math(Libm::Frexp, 0x7FEFFFFFFFFFFFFF, 0, 0), Step::Math(Libm::Frexp, 0x7FF0000000000000, 0, 0), Step::Math(Libm::Frexp, 0xFFF0000000000000, 0, 0), Step::Math(Libm::Frexp, 0x7FF8000000000123, 0, 0), Step::Math(Libm::Frexp, 0xFFF8000000000456, 0, 0), Step::Math(Libm::Frexp, 0x7FF0000000000789, 0, 0), Step::Math(Libm::Frexp, 0x3FE8000000000000, 0, 0), Step::Math(Libm::Frexp, 0x800012688B70E62B, 0, 0)]),
    ("modf_0", &[Step::Math(Libm::Modf, 0, 0, 0), Step::Math(Libm::Modf, 0x8000000000000000, 0, 0), Step::Math(Libm::Modf, 0x3FF0000000000000, 0, 0), Step::Math(Libm::Modf, 0xC004000000000000, 0, 0), Step::Math(Libm::Modf, 0x4020000000000000, 0, 0), Step::Math(Libm::Modf, 0x0000000000000001, 0, 0), Step::Math(Libm::Modf, 0x000FFFFFFFFFFFFF, 0, 0), Step::Math(Libm::Modf, 0x0010000000000000, 0, 0)]),
    ("modf_1", &[Step::Math(Libm::Modf, 0xC00E000000000000, 0, 0), Step::Math(Libm::Modf, 0x4330000000000001, 0, 0), Step::Math(Libm::Modf, 0x7FF0000000000000, 0, 0), Step::Math(Libm::Modf, 0xFFF0000000000000, 0, 0), Step::Math(Libm::Modf, 0x7FF8000000000123, 0, 0), Step::Math(Libm::Modf, 0xFFF8000000000456, 0, 0), Step::Math(Libm::Modf, 0x7FF0000000000789, 0, 0), Step::Math(Libm::Modf, 0xBFD0000000000000, 0, 0)]),
    ("logb_0", &[Step::Math(Libm::Logb, 0, 0, 0), Step::Math(Libm::Logb, 0x8000000000000000, 0, 0), Step::Math(Libm::Logb, 0x3FF0000000000000, 0, 0), Step::Math(Libm::Logb, 0xC004000000000000, 0, 0), Step::Math(Libm::Logb, 0x4020000000000000, 0, 0), Step::Math(Libm::Logb, 0x0000000000000001, 0, 0), Step::Math(Libm::Logb, 0x000FFFFFFFFFFFFF, 0, 0), Step::Math(Libm::Logb, 0x0010000000000000, 0, 0)]),
    ("logb_1", &[Step::Math(Libm::Logb, 0x7FEFFFFFFFFFFFFF, 0, 0), Step::Math(Libm::Logb, 0x7FF0000000000000, 0, 0), Step::Math(Libm::Logb, 0xFFF0000000000000, 0, 0), Step::Math(Libm::Logb, 0x7FF8000000000123, 0, 0), Step::Math(Libm::Logb, 0xFFF8000000000456, 0, 0), Step::Math(Libm::Logb, 0x7FF0000000000789, 0, 0), Step::Math(Libm::Logb, 0x3FE8000000000000, 0, 0), Step::Math(Libm::Logb, 0x800012688B70E62B, 0, 0)]),
    ("ldexp_0", &[Step::Math(Libm::Ldexp, 0x3FF0000000000000, 0x0000000000000003, 0), Step::Math(Libm::Ldexp, 0x3FF0000000000000, 0xFFFFFFFFFFFFFBCE, 0), Step::Math(Libm::Ldexp, 0x3FF0000000000000, 0xFFFFFFFFFFFFFBCD, 0), Step::Math(Libm::Ldexp, 0x3FF8000000000000, 0xFFFFFFFFFFFFFBCD, 0), Step::Math(Libm::Ldexp, 0x4008000000000000, 0xFFFFFFFFFFFFFBCD, 0), Step::Math(Libm::Ldexp, 0x7FEFFFFFFFFFFFFF, 0x0000000000000001, 0), Step::Math(Libm::Ldexp, 0x7FEFFFFFFFFFFFFF, 0xFFFFFFFFFFFFF7CE, 0), Step::Math(Libm::Ldexp, 0x0000000000000001, 0x0000000000000831, 0)]),
    ("ldexp_1", &[Step::Math(Libm::Ldexp, 0x0010000000000000, 0xFFFFFFFFFFFFFFFF, 0), Step::Math(Libm::Ldexp, 0x000FFFFFFFFFFFFF, 0xFFFFFFFFFFFFFFFF, 0), Step::Math(Libm::Ldexp, 0x8000000000000000, 0x0000000000000005, 0), Step::Math(Libm::Ldexp, 0x7FF0000000000000, 0xFFFFFFFFFFFFFFFB, 0), Step::Math(Libm::Ldexp, 0x7FF8000000000123, 0x0000000000000003, 0), Step::Math(Libm::Ldexp, 0x7FF0000000000789, 0, 0), Step::Math(Libm::Ldexp, 0xBFF4000000000000, 0x0000000000000400, 0), Step::Math(Libm::Ldexp, 0x0000000000000001, 0xFFFFFFFFFFFFFFFF, 0)]),
    ("ldexp_2", &[Step::Math(Libm::Ldexp, 0x3FF0000000000000, 0x00000000000003FF, 0), Step::Math(Libm::Ldexp, 0x3FF0000000000000, 0x0000000000000400, 0), Step::Math(Libm::Ldexp, 0x3FFFFFFFFFFFFFFF, 0xFFFFFFFFFFFFFC01, 0), Step::Math(Libm::Ldexp, 0x3FF0000000000000, 0xFFFFFFFFFFFFEC78, 0)]),
    ("scalbln_0", &[Step::Math(Libm::Scalbln, 0x3FF0000000000000, 0x0000000000000003, 0), Step::Math(Libm::Scalbln, 0x3FF0000000000000, 0xFFFFFFFFFFFFFBCE, 0), Step::Math(Libm::Scalbln, 0x3FF0000000000000, 0xFFFFFFFFFFFFFBCD, 0), Step::Math(Libm::Scalbln, 0x3FF8000000000000, 0xFFFFFFFFFFFFFBCD, 0), Step::Math(Libm::Scalbln, 0x4008000000000000, 0xFFFFFFFFFFFFFBCD, 0), Step::Math(Libm::Scalbln, 0x7FEFFFFFFFFFFFFF, 0x0000000000000001, 0), Step::Math(Libm::Scalbln, 0x7FEFFFFFFFFFFFFF, 0xFFFFFFFFFFFFF7CE, 0), Step::Math(Libm::Scalbln, 0x0000000000000001, 0x0000000000000831, 0)]),
    ("scalbln_1", &[Step::Math(Libm::Scalbln, 0x3FF0000000000000, 0x0000010000000000, 0), Step::Math(Libm::Scalbln, 0x3FF0000000000000, 0xFFFFFF0000000000, 0), Step::Math(Libm::Scalbln, 0x7FEFFFFFFFFFFFFF, 0x8000000000000000, 0), Step::Math(Libm::Scalbln, 0x0000000000000001, 0x7FFFFFFFFFFFFFFF, 0)]),
    ("scalb_0", &[Step::Math(Libm::Scalb, 0x3FF0000000000000, 0x4008000000000000, 0), Step::Math(Libm::Scalb, 0x3FF0000000000000, 0x3FE0000000000000, 0), Step::Math(Libm::Scalb, 0x4000000000000000, 0xBFF0000000000000, 0), Step::Math(Libm::Scalb, 0, 0x7FF0000000000000, 0), Step::Math(Libm::Scalb, 0x7FF0000000000000, 0xFFF0000000000000, 0), Step::Math(Libm::Scalb, 0x3FF0000000000000, 0x7FF0000000000000, 0), Step::Math(Libm::Scalb, 0x3FF0000000000000, 0xFFF0000000000000, 0), Step::Math(Libm::Scalb, 0xBFF0000000000000, 0x7FF0000000000000, 0)]),
    ("scalb_1", &[Step::Math(Libm::Scalb, 0x7FF8000000000123, 0x3FF0000000000000, 0), Step::Math(Libm::Scalb, 0x3FF0000000000000, 0xFFF8000000000456, 0), Step::Math(Libm::Scalb, 0x7FF8000000000123, 0xFFF8000000000456, 0), Step::Math(Libm::Scalb, 0x7FF0000000000789, 0x3FF0000000000000, 0), Step::Math(Libm::Scalb, 0x3FF0000000000000, 0x7E37E43C8800759C, 0), Step::Math(Libm::Scalb, 0x3FF0000000000000, 0xFE37E43C8800759C, 0), Step::Math(Libm::Scalb, 0x7FF0000000000000, 0x3FE0000000000000, 0), Step::Math(Libm::Scalb, 0, 0x3FE0000000000000, 0)]),
    ("nextafter_0", &[Step::Math(Libm::Nextafter, 0x3FF0000000000000, 0x4000000000000000, 0), Step::Math(Libm::Nextafter, 0x3FF0000000000000, 0, 0), Step::Math(Libm::Nextafter, 0xBFF0000000000000, 0, 0), Step::Math(Libm::Nextafter, 0, 0x3FF0000000000000, 0), Step::Math(Libm::Nextafter, 0, 0xBFF0000000000000, 0), Step::Math(Libm::Nextafter, 0x8000000000000000, 0, 0), Step::Math(Libm::Nextafter, 0, 0x8000000000000000, 0), Step::Math(Libm::Nextafter, 0x3FF0000000000000, 0x3FF0000000000000, 0)]),
    ("nextafter_1", &[Step::Math(Libm::Nextafter, 0x7FEFFFFFFFFFFFFF, 0x7FF0000000000000, 0), Step::Math(Libm::Nextafter, 0x7FF0000000000000, 0x3FF0000000000000, 0), Step::Math(Libm::Nextafter, 0x0000000000000001, 0, 0), Step::Math(Libm::Nextafter, 0x8000000000000001, 0x3FF0000000000000, 0), Step::Math(Libm::Nextafter, 0x0010000000000000, 0, 0), Step::Math(Libm::Nextafter, 0x000FFFFFFFFFFFFF, 0x3FF0000000000000, 0), Step::Math(Libm::Nextafter, 0x7FF8000000000123, 0x3FF0000000000000, 0), Step::Math(Libm::Nextafter, 0x3FF0000000000000, 0xFFF8000000000456, 0)]),
    ("nextafter_2", &[Step::Math(Libm::Nextafter, 0x7FF8000000000123, 0xFFF8000000000456, 0), Step::Math(Libm::Nextafter, 0x7FF0000000000789, 0x3FF0000000000000, 0), Step::Math(Libm::Nextafter, 0x3FF0000000000000, 0x7FF0000000000789, 0), Step::Math(Libm::Nextafter, 0xFFF0000000000000, 0, 0)]),
    ("fdim_0", &[Step::Math(Libm::Fdim, 0x4014000000000000, 0x4008000000000000, 0), Step::Math(Libm::Fdim, 0x4008000000000000, 0x4014000000000000, 0), Step::Math(Libm::Fdim, 0x8000000000000000, 0, 0), Step::Math(Libm::Fdim, 0, 0x8000000000000000, 0), Step::Math(Libm::Fdim, 0x7FF0000000000000, 0x7FF0000000000000, 0), Step::Math(Libm::Fdim, 0xFFF0000000000000, 0x7FF0000000000000, 0), Step::Math(Libm::Fdim, 0x7FF0000000000000, 0xFFF0000000000000, 0), Step::Math(Libm::Fdim, 0x7FEFFFFFFFFFFFFF, 0xFFEFFFFFFFFFFFFF, 0)]),
    ("fdim_1", &[Step::Math(Libm::Fdim, 0x7FF8000000000123, 0x3FF0000000000000, 0), Step::Math(Libm::Fdim, 0x3FF0000000000000, 0xFFF8000000000456, 0), Step::Math(Libm::Fdim, 0x7FF8000000000123, 0xFFF8000000000456, 0), Step::Math(Libm::Fdim, 0x7FF0000000000789, 0x3FF0000000000000, 0), Step::Math(Libm::Fdim, 0x3FF0000000000000, 0x7FF0000000000789, 0), Step::Math(Libm::Fdim, 0x3FF0000000000000, 0x3FF0000000000000, 0), Step::Math(Libm::Fdim, 0xFFF0000000000000, 0xFFF0000000000000, 0), Step::Math(Libm::Fdim, 0x0000000000000001, 0x000FFFFFFFFFFFFF, 0)]),
    ("nexttoward_0", &[Step::Math(Libm::Nexttoward, 0x3FF0000000000000, 0x8000000000000000, 0x0000000000003FFF), Step::Math(Libm::Nexttoward, 0x3FF0000000000000, 0x8000000000000001, 0x0000000000003FFF), Step::Math(Libm::Nexttoward, 0x3FF0000000000000, 0xFFFFFFFFFFFFFFFF, 0x0000000000003FFE), Step::Math(Libm::Nexttoward, 0x3FF0000000000000, 0x8000000000000000, 0x0000000000004000), Step::Math(Libm::Nexttoward, 0, 0, 0x0000000000008000), Step::Math(Libm::Nexttoward, 0x8000000000000000, 0, 0), Step::Math(Libm::Nexttoward, 0, 0x0000000000000001, 0), Step::Math(Libm::Nexttoward, 0, 0x0000000000000001, 0x0000000000008000)]),
    ("nexttoward_1", &[Step::Math(Libm::Nexttoward, 0x7FEFFFFFFFFFFFFF, 0x8000000000000000, 0x00000000000043FF), Step::Math(Libm::Nexttoward, 0x7FEFFFFFFFFFFFFF, 0x8000000000000000, 0x0000000000007FFF), Step::Math(Libm::Nexttoward, 0x7FF0000000000000, 0x8000000000000000, 0x0000000000007FFF), Step::Math(Libm::Nexttoward, 0x7FF0000000000000, 0x8000000000000000, 0x00000000000043FF), Step::Math(Libm::Nexttoward, 0xBFF0000000000000, 0x8000000000000001, 0x000000000000BFFF), Step::Math(Libm::Nexttoward, 0x0000000000000001, 0x8000000000000000, 0x0000000000003BCD), Step::Math(Libm::Nexttoward, 0x0000000000000001, 0x8000000000000001, 0x0000000000003BCD), Step::Math(Libm::Nexttoward, 0x0000000000000001, 0x8000000000000000, 0x0000000000003BCC)]),
    ("nexttoward_2", &[Step::Math(Libm::Nexttoward, 0x7FF8000000000123, 0x8000000000000000, 0x0000000000003FFF), Step::Math(Libm::Nexttoward, 0x3FF0000000000000, 0xC00000000002A800, 0x0000000000007FFF), Step::Math(Libm::Nexttoward, 0x7FF0000000000789, 0x8000000000000000, 0x0000000000003FFF), Step::Math(Libm::Nexttoward, 0x3FF0000000000000, 0x8000000000000000, 0x000000000000FFFF)]),
    ("scalb_2", &[Step::Math(Libm::Scalb, 0x3FF0000000000000, 0x400599999999999A, 0), Step::Math(Libm::Scalb, 0x3FF0000000000000, 0xC00599999999999A, 0), Step::Math(Libm::Scalb, 0x3FF0000000000000, 0x3FF8000000000000, 0), Step::Math(Libm::Scalb, 0x3FF0000000000000, 0x4004000000000000, 0), Step::Math(Libm::Scalb, 0x3FF0000000000000, 0xBFF8000000000000, 0), Step::Math(Libm::Scalb, 0x3FF0000000000000, 0x3FE8000000000000, 0), Step::Math(Libm::Scalb, 0x4008000000000000, 0xBFE8000000000000, 0), Step::Math(Libm::Scalb, 0x0000000000000001, 0x3FE0000000000000, 0)]),
    ("scalb_3", &[Step::Math(Libm::Scalb, 0, 0x7FF8000000000123, 0), Step::Math(Libm::Scalb, 0x7FF0000000000000, 0x7FF8000000000123, 0), Step::Math(Libm::Scalb, 0x8000000000000000, 0x7FF0000000000000, 0), Step::Math(Libm::Scalb, 0xFFF0000000000000, 0x7FF0000000000000, 0), Step::Math(Libm::Scalb, 0, 0xFFF0000000000000, 0), Step::Math(Libm::Scalb, 0x7FF0000000000000, 0x7FF0000000000000, 0), Step::Math(Libm::Scalb, 0x7FEFFFFFFFFFFFFF, 0x3FE0000000000000, 0), Step::Math(Libm::Scalb, 0x3FF0000000000000, 0x7FF0000000000789, 0)]),
    ("raise_1", &[Step::Puts, Step::Write(1), Step::Raise(1), Step::Write(1)]),
    ("raise_2", &[Step::Puts, Step::Write(1), Step::Raise(2), Step::Write(1)]),
    ("raise_3", &[Step::Puts, Step::Write(1), Step::Raise(3), Step::Write(1)]),
    ("raise_4", &[Step::Puts, Step::Write(1), Step::Raise(4), Step::Write(1)]),
    ("raise_5", &[Step::Puts, Step::Write(1), Step::Raise(5), Step::Write(1)]),
    ("raise_6", &[Step::Puts, Step::Write(1), Step::Raise(6), Step::Write(1)]),
    ("raise_7", &[Step::Puts, Step::Write(1), Step::Raise(7), Step::Write(1)]),
    ("raise_8", &[Step::Puts, Step::Write(1), Step::Raise(8), Step::Write(1)]),
    ("raise_9", &[Step::Puts, Step::Write(1), Step::Raise(9), Step::Write(1)]),
    ("raise_10", &[Step::Puts, Step::Write(1), Step::Raise(10), Step::Write(1)]),
    ("raise_11", &[Step::Puts, Step::Write(1), Step::Raise(11), Step::Write(1)]),
    ("raise_12", &[Step::Puts, Step::Write(1), Step::Raise(12), Step::Write(1)]),
    ("raise_14", &[Step::Puts, Step::Write(1), Step::Raise(14), Step::Write(1)]),
    ("raise_15", &[Step::Puts, Step::Write(1), Step::Raise(15), Step::Write(1)]),
    ("raise_24", &[Step::Puts, Step::Write(1), Step::Raise(24), Step::Write(1)]),
    ("raise_26", &[Step::Puts, Step::Write(1), Step::Raise(26), Step::Write(1)]),
    ("raise_27", &[Step::Puts, Step::Write(1), Step::Raise(27), Step::Write(1)]),
    ("raise_30", &[Step::Puts, Step::Write(1), Step::Raise(30), Step::Write(1)]),
    ("raise_31", &[Step::Puts, Step::Write(1), Step::Raise(31), Step::Write(1)]),
    ("raise_ignored", &[Step::Raise(0), Step::Raise(16), Step::Raise(19), Step::Raise(20), Step::Raise(23), Step::Raise(28), Step::Raise(29)]),
    ("raise_invalid", &[Step::Raise(32), Step::Raise(-1), Step::Raise(1000)]),
    ("setlocale_0", &[Step::Locale(0, None), Step::Locale(2, None), Step::Locale(0, Some("")), Step::Locale(0, None), Step::Locale(1, Some("C")), Step::Locale(0, Some("POSIX")), Step::Locale(2, Some("C")), Step::Locale(6, Some(""))]),
    ("setlocale_1", &[Step::Locale(7, None), Step::Locale(-1, None), Step::Locale(100, Some("C")), Step::Locale(0, None), Step::Locale(3, Some("POSIX")), Step::Locale(5, Some(""))]),
    ("pathconf_0", &[Step::PathConf("/", -1), Step::PathConf("/", 0), Step::PathConf("/", 1), Step::PathConf("/", 2), Step::PathConf("/", 3), Step::PathConf("/", 4), Step::PathConf("/", 5), Step::PathConf("/", 6)]),
    ("pathconf_1", &[Step::PathConf("/", 7), Step::PathConf("/", 8), Step::PathConf("/", 9), Step::PathConf("/", 10), Step::PathConf("/", 11), Step::PathConf("/", 12), Step::PathConf("/", 13), Step::PathConf("/", 14)]),
    ("pathconf_2", &[Step::PathConf("/", 15), Step::PathConf("/", 16), Step::PathConf("/", 17), Step::PathConf("/", 18), Step::PathConf("/", 19), Step::PathConf("/", 20), Step::PathConf("/", 21), Step::PathConf("/", 22)]),
    ("pathconf_3", &[Step::PathConf("/", 23), Step::PathConf("/", 24), Step::PathConf("/", 25), Step::PathConf("/", 26), Step::PathConf("/", 27)]),
    ("pathconf_other", &[Step::PathConf("/dev/null", 5), Step::PathConf("/dev/null", 4), Step::PathConf("/no/such", 5), Step::PathConf("", 5), Step::PathConf("/no/such", 0), Step::PathConf("/", 100), Step::PathConf("/usr", 5), Step::PathConf(".", 4)]),
    ("va_ints", &[Step::Va("%d %ld %u", &[Argument::Int(-5), Argument::Int(1099511627776), Argument::Int(7)], 100, "-5 1099511627776 7"), Step::Va("%x|%5d|%-5d|", &[Argument::Int(255), Argument::Int(42), Argument::Int(42)], 100, "ff|   42|42   |"), Step::Va("%d%d%d%d%d%d%d%d", &[Argument::Int(1), Argument::Int(2), Argument::Int(3), Argument::Int(4), Argument::Int(5), Argument::Int(6), Argument::Int(7), Argument::Int(8)], 100, "12345678")]),
    ("va_doubles", &[Step::Va("%.2f %f %g", &[Argument::Double(0x3FF8000000000000), Argument::Double(0xBFD0000000000000), Argument::Double(0x4415AF1D78B58C40)], 100, "1.50 -0.250000 1e+20"), Step::Va("%g%g%g%g%g%g%g%g%g%g", &[Argument::Double(0x0000000000000000), Argument::Double(0x3FF0000000000000), Argument::Double(0x4000000000000000), Argument::Double(0x4008000000000000), Argument::Double(0x4010000000000000), Argument::Double(0x4014000000000000), Argument::Double(0x4018000000000000), Argument::Double(0x401C000000000000), Argument::Double(0x4020000000000000), Argument::Double(0x4022000000000000)], 100, "0123456789")]),
    ("va_mixed", &[Step::Va("%d %.1f %d %.1f %d %d %d %d %.1f %d", &[Argument::Int(1), Argument::Double(0x4000000000000000), Argument::Int(3), Argument::Double(0x4010000000000000), Argument::Int(5), Argument::Int(6), Argument::Int(7), Argument::Int(8), Argument::Double(0x4022000000000000), Argument::Int(10)], 100, "1 2.0 3 4.0 5 6 7 8 9.0 10")]),
    ("va_texts", &[Step::Va("%s,%c,%s", &[Argument::Text("ab"), Argument::Int(122), Argument::Null], 100, "ab,z,(null)"), Step::Va("%10.4s|", &[Argument::Text("abcdefg")], 100, "      abcd|"), Step::Va("plain %%", &[], 100, "plain %")]),
    ("va_cut", &[Step::Va("%d-%s", &[Argument::Int(123), Argument::Text("xyz")], 4, "123-xyz"), Step::Va("%d", &[Argument::Int(98765)], 0, "98765"), Step::Va("%s", &[Argument::Text("")], 1, "")]),
    ("setlocale_2", &[Step::Locale(0, Some("POSIX")), Step::Locale(0, None), Step::Locale(2, None), Step::Locale(0, Some("")), Step::Locale(0, None)]),
    ("setlocale_3", &[Step::Locale(3, Some("POSIX")), Step::Locale(0, None), Step::Locale(3, None), Step::Locale(2, None), Step::Locale(3, Some("C")), Step::Locale(0, None)]),
    ("setlocale_4", &[Step::Locale(2, Some("POSIX")), Step::Locale(0, None), Step::Locale(1, Some("POSIX")), Step::Locale(0, None), Step::Locale(0, Some("C")), Step::Locale(0, None)]),
    ("setlocale_7", &[Step::Locale(1, Some("POSIX")), Step::Locale(2, Some("POSIX")), Step::Locale(3, Some("POSIX")), Step::Locale(4, Some("POSIX")), Step::Locale(5, Some("POSIX")), Step::Locale(6, Some("POSIX")), Step::Locale(0, None)]),
    ("pathconf_device_0", &[Step::PathConf("/dev/null", 0), Step::PathConf("/dev/null", 1), Step::PathConf("/dev/null", 2), Step::PathConf("/dev/null", 3), Step::PathConf("/dev/null", 4), Step::PathConf("/dev/null", 5), Step::PathConf("/dev/null", 6), Step::PathConf("/dev/null", 7)]),
    ("pathconf_device_1", &[Step::PathConf("/dev/null", 8), Step::PathConf("/dev/null", 9), Step::PathConf("/dev/null", 10), Step::PathConf("/dev/null", 11), Step::PathConf("/dev/null", 12), Step::PathConf("/dev/null", 13), Step::PathConf("/dev/null", 14), Step::PathConf("/dev/null", 15)]),
    ("pathconf_device_2", &[Step::PathConf("/dev/null", 16), Step::PathConf("/dev/null", 17), Step::PathConf("/dev/null", 18), Step::PathConf("/dev/null", 19), Step::PathConf("/dev/null", 20), Step::PathConf("/dev/null", 21), Step::PathConf("/dev/null", 22), Step::PathConf("/dev/null", 23)]),
    ("pathconf_device_3", &[Step::PathConf("/dev/null", 24), Step::PathConf("/dev/null", 25), Step::PathConf("/dev/null", 26), Step::PathConf("/dev/null", 27), Step::PathConf("/dev/null", 28), Step::PathConf("/dev/null", 29), Step::PathConf("/dev/null", 30), Step::PathConf("/dev/null", 31)]),
    ("pathconf_device_4", &[Step::PathConf("/dev/null", 32), Step::PathConf("/dev/null", 33), Step::PathConf("/dev/null", 34), Step::PathConf("/dev/null", 35)]),
    ("pathconf_file_0", &[Step::Unlink, Step::Fopen("w"), Step::Fclose, Step::PathConf(FILE_NAME, 0), Step::PathConf(FILE_NAME, 1), Step::PathConf(FILE_NAME, 2), Step::PathConf(FILE_NAME, 3), Step::PathConf(FILE_NAME, 4), Step::PathConf(FILE_NAME, 5), Step::PathConf(FILE_NAME, 6), Step::PathConf(FILE_NAME, 7)]),
    ("pathconf_file_1", &[Step::Unlink, Step::Fopen("w"), Step::Fclose, Step::PathConf(FILE_NAME, 8), Step::PathConf(FILE_NAME, 9), Step::PathConf(FILE_NAME, 10), Step::PathConf(FILE_NAME, 11), Step::PathConf(FILE_NAME, 12), Step::PathConf(FILE_NAME, 13), Step::PathConf(FILE_NAME, 14), Step::PathConf(FILE_NAME, 15)]),
    ("pathconf_file_2", &[Step::Unlink, Step::Fopen("w"), Step::Fclose, Step::PathConf(FILE_NAME, 16), Step::PathConf(FILE_NAME, 17), Step::PathConf(FILE_NAME, 18), Step::PathConf(FILE_NAME, 19), Step::PathConf(FILE_NAME, 20), Step::PathConf(FILE_NAME, 21), Step::PathConf(FILE_NAME, 22), Step::PathConf(FILE_NAME, 23)]),
    ("pathconf_file_3", &[Step::Unlink, Step::Fopen("w"), Step::Fclose, Step::PathConf(FILE_NAME, 24), Step::PathConf(FILE_NAME, 25), Step::PathConf(FILE_NAME, 26), Step::PathConf(FILE_NAME, 27), Step::PathConf(FILE_NAME, 28), Step::PathConf(FILE_NAME, 29), Step::PathConf(FILE_NAME, 30), Step::PathConf(FILE_NAME, 31)]),
    ("pathconf_file_4", &[Step::Unlink, Step::Fopen("w"), Step::Fclose, Step::PathConf(FILE_NAME, 32), Step::PathConf(FILE_NAME, 33), Step::PathConf(FILE_NAME, 34), Step::PathConf(FILE_NAME, 35)]),
    ("pathconf_directory_0", &[Step::PathConf("/private/tmp", 0), Step::PathConf("/private/tmp", 1), Step::PathConf("/private/tmp", 2), Step::PathConf("/private/tmp", 3), Step::PathConf("/private/tmp", 4), Step::PathConf("/private/tmp", 5), Step::PathConf("/private/tmp", 6), Step::PathConf("/private/tmp", 7)]),
    ("pathconf_directory_1", &[Step::PathConf("/private/tmp", 8), Step::PathConf("/private/tmp", 9), Step::PathConf("/private/tmp", 10), Step::PathConf("/private/tmp", 11), Step::PathConf("/private/tmp", 12), Step::PathConf("/private/tmp", 13), Step::PathConf("/private/tmp", 14), Step::PathConf("/private/tmp", 15)]),
    ("pathconf_directory_2", &[Step::PathConf("/private/tmp", 16), Step::PathConf("/private/tmp", 17), Step::PathConf("/private/tmp", 18), Step::PathConf("/private/tmp", 19), Step::PathConf("/private/tmp", 20), Step::PathConf("/private/tmp", 21), Step::PathConf("/private/tmp", 22), Step::PathConf("/private/tmp", 23)]),
    ("pathconf_directory_3", &[Step::PathConf("/private/tmp", 24), Step::PathConf("/private/tmp", 25), Step::PathConf("/private/tmp", 26), Step::PathConf("/private/tmp", 27), Step::PathConf("/private/tmp", 28), Step::PathConf("/private/tmp", 29), Step::PathConf("/private/tmp", 30), Step::PathConf("/private/tmp", 31)]),
    ("pathconf_directory_4", &[Step::PathConf("/private/tmp", 32), Step::PathConf("/private/tmp", 33), Step::PathConf("/private/tmp", 34), Step::PathConf("/private/tmp", 35)]),
    ("pathconf_root_more", &[Step::PathConf("/", 28), Step::PathConf("/", 29), Step::PathConf("/", 30), Step::PathConf("/", 31), Step::PathConf("/", 32), Step::PathConf("/", 33), Step::PathConf("/", 34), Step::PathConf("/", 35)]),
    ("chkstk", &[Step::Probe(0), Step::Probe(100), Step::Probe(4096), Step::Probe(20000)]),
    ("strcpy", &[Step::Text(TextCall::Copy("abc")), Step::Text(TextCall::Copy("")), Step::Text(TextCall::Copy("0123456789abcde"))]),
    ("strncpy", &[Step::Text(TextCall::CopyUpTo("abc", 8)), Step::Text(TextCall::CopyUpTo("abc", 3)), Step::Text(TextCall::CopyUpTo("abc", 2)), Step::Text(TextCall::CopyUpTo("abc", 0)), Step::Text(TextCall::CopyUpTo("", 4))]),
    ("memset_pattern16", &[Step::Text(TextCall::Pattern(0)), Step::Text(TextCall::Pattern(1)), Step::Text(TextCall::Pattern(15)), Step::Text(TextCall::Pattern(16))]),
    ("strrchr", &[Step::Text(TextCall::Last("banana", b'a')), Step::Text(TextCall::Last("banana", b'b')), Step::Text(TextCall::Last("banana", b'z')), Step::Text(TextCall::Last("banana", 0)), Step::Text(TextCall::Last("", 0)), Step::Text(TextCall::Last("", b'a'))]),
    ("strstr", &[Step::Text(TextCall::Find("banana", "ana")), Step::Text(TextCall::Find("banana", "")), Step::Text(TextCall::Find("", "")), Step::Text(TextCall::Find("", "a")), Step::Text(TextCall::Find("banana", "nab")), Step::Text(TextCall::Find("ab", "abc")), Step::Text(TextCall::Find("aaab", "aab"))]),
    ("strspn", &[Step::Text(TextCall::Span("123abc", "0123456789")), Step::Text(TextCall::Span("abc", "")), Step::Text(TextCall::Span("", "a")), Step::Text(TextCall::Span("aaaa", "a")), Step::Text(TextCall::Span("abc", "cba"))]),
    ("memchr", &[Step::Text(TextCall::Byte("banana", b'n', 6)), Step::Text(TextCall::Byte("banana", b'n', 2)), Step::Text(TextCall::Byte("banana", b'z', 7)), Step::Text(TextCall::Byte("banana", 0, 7)), Step::Text(TextCall::Byte("banana", b'b', 0))]),
    ("memmem", &[Step::Text(TextCall::Bytes("banana", 6, "ana", 3)), Step::Text(TextCall::Bytes("banana", 3, "ana", 3)), Step::Text(TextCall::Bytes("banana", 6, "", 0)), Step::Text(TextCall::Bytes("banana", 0, "a", 1)), Step::Text(TextCall::Bytes("banana", 6, "banana", 6)), Step::Text(TextCall::Bytes("ab", 2, "abc", 3)), Step::Text(TextCall::Bytes("", 0, "", 0))]),
    ("puts", &[Step::Puts, Step::Write(1)]),
    ("printf", &[Step::Printf(42), Step::Write(1), Step::Putchar(b'x'), Step::Write(1)]),
    ("flush", &[Step::Puts, Step::Flush(true), Step::Write(1), Step::Puts, Step::Flush(false), Step::Write(1), Step::Puts]),
    ("exit_flushes", &[Step::Puts, Step::Write(1), Step::Exit(3)]),
    ("exit_now_drops", &[Step::Puts, Step::Write(1), Step::ExitNow(3)]),
    ("abort_buffered", &[Step::Puts, Step::Write(1), Step::Abort]),
    ("fault_buffered", &[Step::Puts, Step::Write(1), Step::StoreSlot]),
    ("streams", &[Step::Fputs, Step::Fwrite, Step::Write(1)]),
    ("stderr", &[Step::Join, Step::Puts, Step::Complain, Step::Write(1)]),
    ("wide_1023", &[Step::Wide(1023), Step::Write(1)]),
    ("wide_4096", &[Step::Wide(4096), Step::Write(1)]),
    ("wide_5000", &[Step::Wide(5000), Step::Write(1)]),
    ("wide_16384", &[Step::Wide(16384), Step::Write(1)]),
    ("wide_20000", &[Step::Wide(20000), Step::Write(1)]),
    ("pieces", &[Step::Wide(3000), Step::Write(1), Step::Wide(3000), Step::Write(1), Step::Wide(12000), Step::Write(1), Step::Wide(3000), Step::Write(1)]),
    ("puts_closed", &[Step::Close(1), Step::Puts, Step::Errno]),
    ("flush_closed", &[Step::Puts, Step::Close(1), Step::Flush(true), Step::Errno]),
    ("std_flags", &[Step::UseOutput(1), Step::AtEnd, Step::Failed, Step::UseOutput(2), Step::AtEnd, Step::Failed]),
    ("std_err_closed", &[Step::Join, Step::Close(2), Step::UseOutput(2), Step::Sent("abc"), Step::Failed, Step::AtEnd, Step::Errno, Step::Clear, Step::Failed]),
    ("std_err_close", &[Step::Join, Step::Puts, Step::UseOutput(2), Step::Fclose, Step::Write(2), Step::Errno, Step::Write(1)]),
    ("std_out_close", &[Step::Puts, Step::UseOutput(1), Step::Fclose, Step::Write(1), Step::Errno]),
    ("std_out_close_closed", &[Step::Close(1), Step::UseOutput(1), Step::Fclose, Step::Errno]),
    ("std_out_failed", &[Step::Puts, Step::Close(1), Step::Flush(true), Step::UseOutput(1), Step::TallyFailed, Step::Errno]),
    ("std_out_cleared", &[Step::Puts, Step::Close(1), Step::Flush(true), Step::UseOutput(1), Step::Clear, Step::TallyFailed]),
    ("malloc", &[Step::Malloc(1), Step::Nonzero, Step::Aligned, Step::Fill(b'a', 1), Step::Show(1), Step::Free]),
    ("malloc_zero", &[Step::Malloc(0), Step::Nonzero, Step::Aligned, Step::Free]),
    ("malloc_sizes", &[Step::Malloc(100), Step::Aligned, Step::Malloc(5000), Step::Aligned, Step::Malloc(200_000), Step::Aligned, Step::Fill(b'z', 200_000), Step::Show(3)]),
    ("malloc_huge", &[Step::Malloc(u64::MAX), Step::Nonzero, Step::Errno]),
    ("calloc_zero", &[Step::Malloc(64), Step::Fill(b'x', 64), Step::Free, Step::Calloc(8, 8), Step::Show(8)]),
    ("calloc_overflow", &[Step::Calloc(1 << 63, 2), Step::Nonzero, Step::Errno]),
    ("calloc_nothing", &[Step::Calloc(0, 8), Step::Nonzero, Step::Free]),
    ("realloc_keeps", &[Step::Malloc(8), Step::Fill(b'q', 8), Step::Realloc(100_000, false), Step::Show(8), Step::Realloc(4, false), Step::Show(4), Step::Free]),
    ("realloc_null", &[Step::Realloc(16, true), Step::Nonzero, Step::Free]),
    ("realloc_zero", &[Step::Malloc(8), Step::Realloc(0, false), Step::Nonzero, Step::Free]),
    ("realloc_huge", &[Step::Malloc(8), Step::Realloc(u64::MAX, false), Step::Nonzero, Step::Errno]),
    ("free_null", &[Step::FreeNull, Step::Add(2)]),
    ("free_stack", &[Step::Puts, Step::FreeStack, Step::Write(1)]),
    ("free_twice", &[Step::Puts, Step::Malloc(16), Step::Free, Step::Free, Step::Write(1)]),
    ("errno_after_puts", &[Step::Puts, Step::Errno]),
    ("errno_after_malloc", &[Step::Malloc(16), Step::Errno]),
    ("stack_fail_buffered", &[Step::Puts, Step::StackFail]),
    ("fwrite_16383", &[Step::Malloc(40_000), Step::Fill(b'a', 40_000), Step::Fwritten(16_383), Step::Write(1)]),
    ("fwrite_16384", &[Step::Malloc(40_000), Step::Fill(b'a', 40_000), Step::Fwritten(16_384), Step::Write(1)]),
    ("fwrite_20000", &[Step::Malloc(40_000), Step::Fill(b'a', 40_000), Step::Fwritten(20_000), Step::Write(1)]),
    ("fwrite_after", &[Step::Puts, Step::Malloc(40_000), Step::Fill(b'a', 40_000), Step::Fwritten(40_000), Step::Write(1)]),
    ("snprintf_cut", &[Step::Snprintf(4)]),
    ("snprintf_fits", &[Step::Snprintf(64)]),
    ("snprintf_nothing", &[Step::Snprintf(0)]),
    ("sprintf", &[Step::Sprintf]),
    ("puts_long", &[Step::Calloc(40_000, 1), Step::Fill(b'a', 20_000), Step::PutsBlock, Step::Write(1)]),
    ("fputs_long", &[Step::Puts, Step::Calloc(40_000, 1), Step::Fill(b'a', 20_000), Step::FputsBlock, Step::Write(1)]),
    ("printf_long", &[Step::Puts, Step::Calloc(40_000, 1), Step::Fill(b'a', 20_000), Step::PrintfBlock, Step::Write(1)]),
    ("strtol_spaces", &[Step::Long(" \t\n\x0b\x0c\r -42xyz", 10)]),
    ("strtol_hex_auto", &[Step::Long("+0x1Ag", 0)]),
    ("strtol_octal_auto", &[Step::Long("0109", 0)]),
    ("strtol_hex_given", &[Step::Long("0x1A", 16)]),
    ("strtol_letters", &[Step::Long("zZ!", 36)]),
    ("strtol_binary", &[Step::Long("10102", 2)]),
    ("strtol_empty", &[Step::Long("", 10)]),
    ("strtol_blank", &[Step::Long("  ", 10)]),
    ("strtol_sign_only", &[Step::Long("-", 10)]),
    ("strtol_base_one", &[Step::Long("123", 1)]),
    ("strtol_base_big", &[Step::Long("123", 37)]),
    ("strtol_prefix_only", &[Step::Long("0x", 16)]),
    ("strtol_prefix_bad", &[Step::Long("0xg", 0)]),
    ("strtol_0b_auto", &[Step::Long("0b101", 0)]),
    ("strtol_0b_two", &[Step::Long("0b101", 2)]),
    ("strtol_max", &[Step::Long("9223372036854775807", 10)]),
    ("strtol_past_max", &[Step::Long("9223372036854775808x", 10)]),
    ("strtol_min", &[Step::Long("-9223372036854775808", 10)]),
    ("strtol_past_min", &[Step::Long("-99999999999999999999", 10)]),
    ("strtoul_negative", &[Step::Unsigned("-5", 10)]),
    ("strtoul_max", &[Step::Unsigned("18446744073709551615", 10)]),
    ("strtoul_past", &[Step::Unsigned("18446744073709551616x", 10)]),
    ("strtoul_negative_max", &[Step::Unsigned("-18446744073709551615", 10)]),
    ("strtoul_negative_past", &[Step::Unsigned("-18446744073709551616", 10)]),
    ("atoi_plain", &[Step::Whole("  123abc")]),
    ("atoi_letters", &[Step::Whole("x")]),
    ("atoi_past_int", &[Step::Whole("-2147483649")]),
    ("atoi_past_long", &[Step::Whole("99999999999999999999")]),
    ("atol_past", &[Step::Wider("-99999999999999999999")]),
    ("strdup", &[Step::Duplicated("copy me"), Step::PutsBlock, Step::Free]),
    ("strdup_empty", &[Step::Duplicated(""), Step::Nonzero, Step::PutsBlock, Step::Free]),
    ("getenv_missing", &[Step::Lookup("KIKI")]),
    ("getenv_found", &[Step::Environment("KIKI=a=b"), Step::Lookup("KIKI")]),
    ("getenv_prefix", &[Step::Environment("KIKI=a=b"), Step::Lookup("KIK")]),
    ("getenv_longer", &[Step::Environment("KIKI=a=b"), Step::Lookup("KIKIZ")]),
    ("getenv_equals", &[Step::Environment("KIKI=a=b"), Step::Lookup("KIKI=a")]),
    ("getenv_no_name", &[Step::Environment("KIKI=a=b"), Step::Lookup("")]),
    ("stream_small", &[Step::Unlink, Step::Fopen("w"), Step::Opened, Step::Fileno, Step::Sent("abc"), Step::Peek, Step::Fclose, Step::Peek]),
    ("stream_fill", &[Step::Unlink, Step::Calloc(40_000, 1), Step::Fill(b'a', 40_000), Step::Fopen("w"), Step::Filled(4095), Step::Peek, Step::Filled(1), Step::Peek, Step::Filled(1), Step::Peek, Step::Fclose, Step::Peek]),
    ("stream_large", &[Step::Unlink, Step::Calloc(40_000, 1), Step::Fill(b'a', 40_000), Step::Fopen("w"), Step::Filled(10_000), Step::Peek, Step::Fclose, Step::Peek]),
    ("stream_after", &[Step::Unlink, Step::Calloc(40_000, 1), Step::Fill(b'a', 40_000), Step::Fopen("w"), Step::Sent("abc"), Step::Filled(10_000), Step::Peek, Step::Fclose, Step::Peek]),
    ("stream_flush", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abc"), Step::Emptied, Step::Peek, Step::Sent("de"), Step::Flush(false), Step::Peek]),
    ("stream_bytes", &[Step::Unlink, Step::Fopen("w"), Step::Fputc(b'x'), Step::Recorded(5), Step::Fputc(200), Step::Fclose, Step::Peek]),
    ("stream_append", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abc"), Step::Fclose, Step::Fopen("a"), Step::Sent("de"), Step::Fclose, Step::Peek, Step::Fopen("w"), Step::Fclose, Step::Peek]),
    ("stream_missing", &[Step::Unlink, Step::Fopen("r"), Step::Opened, Step::Errno]),
    ("stream_binary", &[Step::Unlink, Step::Fopen("wb"), Step::Sent("abc"), Step::Fclose, Step::Fopen("rb"), Step::Opened, Step::Fclose, Step::Peek]),
    ("stream_mode", &[Step::Unlink, Step::Fopen("z"), Step::Opened, Step::Errno]),
    ("stream_exclusive", &[Step::Unlink, Step::Fopen("wx"), Step::Opened, Step::Fclose, Step::Fopen("wx"), Step::Opened, Step::Errno]),
    ("stream_read_only", &[Step::Unlink, Step::Fopen("w"), Step::Fclose, Step::Fopen("r"), Step::Sent("abc"), Step::Errno]),
    ("stream_exit", &[Step::Unlink, Step::Puts, Step::Fdopen, Step::Sent("file"), Step::Fputc(b'\n')]),
    ("stream_quit", &[Step::Unlink, Step::Puts, Step::Fdopen, Step::Sent("file"), Step::ExitNow(0)]),
    ("stream_abort", &[Step::Unlink, Step::Puts, Step::Fdopen, Step::Sent("file"), Step::Abort]),
    ("read_getc", &[Step::Unlink, Step::Fopen("w"), Step::Sent("ab"), Step::Fclose, Step::Fopen("r"), Step::Get, Step::Offset, Step::Tell, Step::Get, Step::AtEnd, Step::Get, Step::AtEnd, Step::Failed, Step::Get]),
    ("read_gets", &[Step::Unlink, Step::Fopen("w"), Step::Sent("one\ntwo\nthree"), Step::Fclose, Step::Fopen("r"), Step::Line(64), Step::Line(3), Step::Line(64), Step::Line(64), Step::AtEnd, Step::Line(64), Step::AtEnd]),
    ("read_gets_small", &[Step::Unlink, Step::Fopen("w"), Step::Sent("xyz\n"), Step::Fclose, Step::Fopen("r"), Step::Line(1), Step::Line(0), Step::Line(64), Step::AtEnd, Step::Line(64), Step::AtEnd]),
    ("read_fread", &[Step::Unlink, Step::Fopen("w"), Step::Calloc(40_000, 1), Step::Fill(b'a', 40_000), Step::Filled(10_000), Step::Fclose, Step::Fopen("r"), Step::Take(1, 100), Step::Offset, Step::Tell, Step::Take(1, 5000), Step::Offset, Step::Take(1, 16000), Step::Offset, Step::AtEnd, Step::Take(1, 1), Step::Failed]),
    ("read_items", &[Step::Unlink, Step::Fopen("w"), Step::Sent("0123456789"), Step::Fclose, Step::Fopen("r"), Step::Take(3, 5), Step::Tell, Step::AtEnd, Step::Take(3, 1), Step::Take(0, 5), Step::Take(5, 0)]),
    ("read_exact", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abcd"), Step::Fclose, Step::Fopen("r"), Step::Take(1, 4), Step::AtEnd, Step::Take(1, 4), Step::AtEnd]),
    ("seek_read", &[Step::Unlink, Step::Fopen("w"), Step::Calloc(40_000, 1), Step::Fill(b'a', 40_000), Step::Filled(10_000), Step::Fclose, Step::Fopen("r"), Step::Get, Step::Seek2(5000, 0), Step::Offset, Step::Tell, Step::Get, Step::Offset, Step::Seek2(-2, 2), Step::Offset, Step::Tell, Step::Get, Step::Get, Step::Get, Step::AtEnd, Step::Seek2(0, 0), Step::AtEnd, Step::Offset, Step::Get, Step::Seek2(1, 1), Step::Tell, Step::Offset]),
    ("seek_bad", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abc"), Step::Fclose, Step::Fopen("r"), Step::Get, Step::Seek2(-100, 0), Step::Errno, Step::Tell, Step::Seek2(0, 7), Step::Errno, Step::Get]),
    ("seek_write", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abc"), Step::Tell, Step::Offset, Step::Seek2(1, 0), Step::Offset, Step::Sent("z"), Step::Tell, Step::Fclose, Step::Peek]),
    ("read_write_only", &[Step::Unlink, Step::Fopen("w"), Step::Get, Step::Errno, Step::Failed, Step::AtEnd, Step::Line(64), Step::Take(1, 4)]),
    ("seek_past", &[Step::Unlink, Step::Fopen("w"), Step::Calloc(40_000, 1), Step::Fill(b'a', 40_000), Step::Filled(10_000), Step::Fclose, Step::Fopen("r"), Step::Get, Step::Seek2(4095, 0), Step::Offset, Step::Seek2(4096, 0), Step::Offset, Step::Seek2(10_000, 0), Step::Offset, Step::Get, Step::AtEnd, Step::Seek2(20_000, 0), Step::Offset, Step::Tell, Step::AtEnd, Step::Get, Step::AtEnd]),
    ("append_tell", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abc"), Step::Fclose, Step::Fopen("a"), Step::Tell, Step::Offset, Step::Sent("de"), Step::Tell, Step::Offset, Step::Seek2(0, 0), Step::Tell, Step::Sent("fg"), Step::Tell, Step::Fclose, Step::Peek]),
    ("seek_fresh", &[Step::Unlink, Step::Fopen("w"), Step::Calloc(40_000, 1), Step::Fill(b'a', 40_000), Step::Filled(10_000), Step::Fclose, Step::Fopen("r"), Step::Seek2(5000, 0), Step::Offset, Step::Tell, Step::Get, Step::Offset]),
    ("adopt_read", &[Step::Fopen("w"), Step::Sent("0123456789"), Step::Fclose, Step::Adopt(Some(0), 0, "r"), Step::Opened, Step::Errno, Step::Fileno, Step::Take(1, 4), Step::Offset, Step::Tell, Step::Take(1, 100), Step::AtEnd, Step::Failed, Step::Fclose, Step::Adopt(Some(0), 0, "r"), Step::Fileno]),
    ("adopt_at", &[Step::Fopen("w"), Step::Sent("0123456789"), Step::Fclose, Step::Adopt(Some(0), 3, "r"), Step::Tell, Step::Offset, Step::Get, Step::Offset, Step::Seek2(0, 0), Step::Get]),
    ("adopt_lines", &[Step::Fopen("w"), Step::Sent("one\ntwo\nthree"), Step::Fclose, Step::Adopt(Some(0), 0, "r"), Step::Line(64), Step::Get, Step::Unget(97), Step::Line(64), Step::Line(64), Step::AtEnd]),
    ("adopt_large", &[Step::Fopen("w"), Step::Calloc(40_000, 1), Step::Fill(b'a', 40_000), Step::Filled(10_000), Step::Fclose, Step::Adopt(Some(0), 0, "r"), Step::Take(1, 100), Step::Offset, Step::Tell, Step::Take(1, 5000), Step::Offset, Step::Take(1, 16000), Step::Offset, Step::AtEnd]),
    ("adopt_both", &[Step::Fopen("w"), Step::Sent("abc"), Step::Fclose, Step::Adopt(Some(2), 0, "r"), Step::Opened, Step::Get, Step::Sent("z"), Step::Errno, Step::Fclose, Step::Peek]),
    ("adopt_write", &[Step::Fopen("w"), Step::Sent("abcdef"), Step::Fclose, Step::Adopt(Some(1), 2, "w"), Step::Opened, Step::Sent("XY"), Step::Peek, Step::Tell, Step::Fclose, Step::Peek]),
    ("adopt_unreadable", &[Step::Fopen("w"), Step::Fclose, Step::Adopt(Some(1), 0, "r"), Step::Opened, Step::Errno]),
    ("adopt_unwritable", &[Step::Fopen("w"), Step::Fclose, Step::Adopt(Some(0), 0, "w"), Step::Opened, Step::Errno]),
    ("adopt_closed", &[Step::Adopt(None, 0, "r"), Step::Opened, Step::Errno]),
    ("atexit_order", &[Step::Later("one", After::Return), Step::Later("two", After::Return), Step::Puts]),
    ("atexit_exit", &[Step::Later("one", After::Return), Step::Later("two", After::Return), Step::Puts, Step::Exit(3)]),
    ("atexit_quit", &[Step::Later("one", After::Return), Step::ExitNow(4)]),
    ("atexit_abort", &[Step::Later("one", After::Return), Step::Puts, Step::Abort]),
    ("atexit_again", &[Step::Later("one", After::Return), Step::Later("two", After::Exit(9)), Step::Later("three", After::Return), Step::Exit(3)]),
    ("atexit_stops", &[Step::Later("one", After::Return), Step::Later("two", After::Quit(8)), Step::Puts, Step::Exit(3)]),
    ("atexit_nested", &[Step::Later("one", After::Return), Step::Later("two", After::Register)]),
    ("atexit_status", &[Step::Later("one", After::Return), Step::Add(5)]),
    ("atexit_stream", &[Step::Unlink, Step::Puts, Step::Fdopen, Step::Sent("file"), Step::Later("one", After::Return)]),
    ("qsort_mixed_0", &[Step::Sorted(0, Keys::Mixed(101))]),
    ("qsort_mixed_1", &[Step::Sorted(1, Keys::Mixed(101))]),
    ("qsort_mixed_2", &[Step::Sorted(2, Keys::Mixed(101))]),
    ("qsort_mixed_3", &[Step::Sorted(3, Keys::Mixed(101))]),
    ("qsort_mixed_7", &[Step::Sorted(7, Keys::Mixed(101))]),
    ("qsort_mixed_8", &[Step::Sorted(8, Keys::Mixed(101))]),
    ("qsort_mixed_13", &[Step::Sorted(13, Keys::Mixed(101))]),
    ("qsort_mixed_40", &[Step::Sorted(40, Keys::Mixed(101))]),
    ("qsort_mixed_41", &[Step::Sorted(41, Keys::Mixed(101))]),
    ("qsort_mixed_64", &[Step::Sorted(64, Keys::Mixed(101))]),
    ("qsort_rising_7", &[Step::Sorted(7, Keys::Rising)]),
    ("qsort_rising_20", &[Step::Sorted(20, Keys::Rising)]),
    ("qsort_rising_50", &[Step::Sorted(50, Keys::Rising)]),
    ("qsort_falling_7", &[Step::Sorted(7, Keys::Falling)]),
    ("qsort_falling_20", &[Step::Sorted(20, Keys::Falling)]),
    ("qsort_falling_50", &[Step::Sorted(50, Keys::Falling)]),
    ("qsort_same_7", &[Step::Sorted(7, Keys::Same)]),
    ("qsort_same_20", &[Step::Sorted(20, Keys::Same)]),
    ("qsort_same_50", &[Step::Sorted(50, Keys::Same)]),
    ("qsort_few_7", &[Step::Sorted(7, Keys::Mixed(3))]),
    ("qsort_few_20", &[Step::Sorted(20, Keys::Mixed(3))]),
    ("qsort_few_50", &[Step::Sorted(50, Keys::Mixed(3))]),
    ("qsort_hill_7", &[Step::Sorted(7, Keys::Hill)]),
    ("qsort_hill_20", &[Step::Sorted(20, Keys::Hill)]),
    ("qsort_hill_50", &[Step::Sorted(50, Keys::Hill)]),
    ("qsort_last_7", &[Step::Sorted(7, Keys::LastLeast)]),
    ("qsort_last_20", &[Step::Sorted(20, Keys::LastLeast)]),
    ("qsort_last_50", &[Step::Sorted(50, Keys::LastLeast)]),
    ("stdin_getchar", &[Step::Input("ab\n", 1), Step::UseStdin, Step::Getchar, Step::Getchar, Step::Getchar, Step::Getchar, Step::AtEnd, Step::Failed]),
    ("stdin_empty", &[Step::Input("", 1), Step::UseStdin, Step::Getchar, Step::AtEnd, Step::Getchar, Step::Line(64)]),
    ("stdin_gets", &[Step::Input("one\ntwo\nthree", 1), Step::UseStdin, Step::Line(64), Step::Line(3), Step::Line(64), Step::Line(64), Step::AtEnd, Step::Line(64), Step::AtEnd]),
    ("stdin_fread", &[Step::Input("0123456789", 1), Step::UseStdin, Step::Take(3, 5), Step::Take(1, 1), Step::AtEnd]),
    ("stdin_read_after", &[Step::Input("abcdef", 1), Step::UseStdin, Step::Getchar, Step::ReadInput(8)]),
    ("stdin_read_before", &[Step::Input("abcdef", 1), Step::UseStdin, Step::ReadInput(2), Step::Getchar]),
    ("stdin_read_big", &[Step::Input("0123456789", 2000), Step::UseStdin, Step::Getchar, Step::ReadInput(8)]),
    ("stdin_fread_big", &[Step::Input("0123456789", 2000), Step::UseStdin, Step::Take(1, 16000), Step::Take(1, 100), Step::ReadInput(8)]),
    ("stdin_seek", &[Step::Input("abc", 1), Step::UseStdin, Step::Tell, Step::Errno, Step::Getchar, Step::Seek2(0, 1), Step::Errno, Step::Offset, Step::Tell, Step::Getchar]),
    ("stdin_order", &[Step::Input("x", 1), Step::UseStdin, Step::Printf(5), Step::Getchar, Step::Write(1)]),
    ("unget_stdin", &[Step::Input("ab", 1), Step::UseStdin, Step::Getchar, Step::Unget(122), Step::Getchar, Step::Getchar, Step::Getchar, Step::AtEnd, Step::Unget(113), Step::AtEnd, Step::Getchar, Step::Getchar]),
    ("unget_none", &[Step::Input("a", 1), Step::UseStdin, Step::Unget(-1), Step::Getchar, Step::Unget(-1), Step::Getchar, Step::AtEnd]),
    ("unget_fresh_stdin", &[Step::Input("a", 1), Step::UseStdin, Step::Unget(122), Step::Getchar, Step::Getchar]),
    ("unget_file", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abc"), Step::Fclose, Step::Fopen("r"), Step::Get, Step::Unget(97), Step::Tell, Step::Offset, Step::Get, Step::Unget(122), Step::Tell, Step::Get, Step::Get]),
    ("unget_file_fresh", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abc"), Step::Fclose, Step::Fopen("r"), Step::BadWrite, Step::Unget(122), Step::Tell, Step::Errno, Step::Get, Step::Get, Step::Tell]),
    ("unget_twice", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abc"), Step::Fclose, Step::Fopen("r"), Step::Get, Step::Get, Step::Unget(120), Step::Unget(121), Step::Tell, Step::Get, Step::Get, Step::Get]),
    ("unget_seek", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abc"), Step::Fclose, Step::Fopen("r"), Step::Get, Step::Unget(122), Step::Seek2(0, 1), Step::Get]),
    ("unget_line", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abc"), Step::Fclose, Step::Fopen("r"), Step::Unget(10), Step::Line(64), Step::Line(64)]),
    ("unget_write", &[Step::Fopen("w"), Step::BadWrite, Step::Unget(122), Step::Errno, Step::Failed]),
    ("unget_wide", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abc"), Step::Fclose, Step::Fopen("r"), Step::Unget(321), Step::Get, Step::Unget(-2), Step::Get]),
    ("plus_missing", &[Step::Unlink, Step::Fopen("r+"), Step::Opened, Step::Errno]),
    ("plus_read_write", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abcdef"), Step::Fclose, Step::Fopen("r+"), Step::Get, Step::Offset, Step::Tell, Step::Fputc(88), Step::Offset, Step::Tell, Step::Fclose, Step::Peek]),
    ("plus_seek_write", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abcdef"), Step::Fclose, Step::Fopen("r+"), Step::Get, Step::Seek2(1, 0), Step::Sent("XY"), Step::Tell, Step::Offset, Step::Fclose, Step::Peek]),
    ("plus_write_read", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abcdef"), Step::Fclose, Step::Fopen("r+"), Step::Sent("XY"), Step::Offset, Step::Tell, Step::Get, Step::Offset, Step::Tell, Step::Fclose, Step::Peek]),
    ("plus_new", &[Step::Unlink, Step::Fopen("w+"), Step::Sent("abc"), Step::Peek, Step::Seek2(0, 0), Step::Peek, Step::Line(64), Step::AtEnd, Step::Fclose, Step::Peek]),
    ("plus_new_read", &[Step::Unlink, Step::Fopen("w+"), Step::Sent("abc"), Step::Get, Step::AtEnd, Step::Failed, Step::Tell, Step::Peek, Step::Fclose]),
    ("plus_after_end", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abcdef"), Step::Fclose, Step::Fopen("r+"), Step::Take(1, 100), Step::AtEnd, Step::Get, Step::AtEnd, Step::Sent("Z"), Step::AtEnd, Step::Tell, Step::Offset, Step::Fclose, Step::Peek]),
    ("plus_truncates", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abcdef"), Step::Fclose, Step::Fopen("w+"), Step::Get, Step::AtEnd, Step::Tell, Step::Fclose, Step::Peek]),
    ("plus_append", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abcdef"), Step::Fclose, Step::Fopen("a+"), Step::Tell, Step::Offset, Step::Get, Step::AtEnd, Step::Seek2(0, 0), Step::Get, Step::Tell, Step::Sent("z"), Step::Tell, Step::Offset, Step::Fclose, Step::Peek]),
    ("plus_append_read_write", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abcdef"), Step::Fclose, Step::Fopen("a+"), Step::Seek2(0, 0), Step::Get, Step::Sent("z"), Step::Get, Step::AtEnd, Step::Tell, Step::Fclose, Step::Peek]),
    ("plus_append_missing", &[Step::Unlink, Step::Fopen("a+"), Step::Tell, Step::Sent("q"), Step::Tell, Step::Seek2(0, 0), Step::Get, Step::Fclose, Step::Peek]),
    ("plus_exclusive", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abcdef"), Step::Fclose, Step::Fopen("w+x"), Step::Opened, Step::Errno, Step::Unlink, Step::Fopen("w+x"), Step::Opened, Step::Sent("e"), Step::Fclose, Step::Peek]),
    ("plus_binary", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abcdef"), Step::Fclose, Step::Fopen("rb+"), Step::Get, Step::Fclose, Step::Fopen("r+b"), Step::Get, Step::Fclose]),
    ("plus_flush_read", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abcdef"), Step::Fclose, Step::Fopen("r+"), Step::Get, Step::Emptied, Step::Offset, Step::Tell, Step::Get, Step::Flush(false), Step::Offset, Step::Get, Step::Fclose]),
    ("plus_seek_current", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abcdef"), Step::Fclose, Step::Fopen("r+"), Step::Get, Step::Get, Step::Seek2(1, 1), Step::Tell, Step::Offset, Step::Get, Step::Seek2(-2, 2), Step::Get, Step::Offset]),
    ("plus_unget_write", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abcdef"), Step::Fclose, Step::Fopen("r+"), Step::Get, Step::Unget(113), Step::Tell, Step::Sent("Z"), Step::Tell, Step::Offset, Step::Fclose, Step::Peek]),
    ("plus_unget_after_write", &[Step::Unlink, Step::Fopen("w"), Step::Sent("abcdef"), Step::Fclose, Step::Fopen("r+"), Step::Sent("XY"), Step::Unget(113), Step::Offset, Step::Get, Step::Get, Step::Fclose, Step::Peek]),
    ("plus_long", &[Step::Unlink, Step::Fopen("w"), Step::Calloc(40_000, 1), Step::Fill(b'a', 40_000), Step::Filled(10_000), Step::Fclose, Step::Fopen("r+"), Step::Get, Step::Fputc(88), Step::Tell, Step::Offset, Step::Fputc(89), Step::Get, Step::Tell, Step::Offset, Step::Fclose, Step::Peek]),
    ("socket_tcp", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Listen(0, 4), Net::Name(0), Net::Open(1, SOCK_STREAM), Net::Connect(1), Net::Accept(0, 2), Net::Peer(2), Net::Name(1), Net::Send(1, 5), Net::Recv(2, 16, 0), Net::Send(2, 3), Net::Recv(1, 2, 0), Net::Recv(1, 16, 0), Net::Close(1), Net::Recv(2, 16, 0)])]),
    ("socket_tcp_shutdown", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Listen(0, 4), Net::Name(0), Net::Open(1, SOCK_STREAM), Net::Connect(1), Net::Accept(0, 2), Net::Shutdown(1, 1), Net::Recv(2, 16, 0), Net::Send(2, 3), Net::Recv(1, 16, 0)])]),
    ("socket_tcp_shutdown_both", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Listen(0, 4), Net::Name(0), Net::Open(1, SOCK_STREAM), Net::Connect(1), Net::Accept(0, 2), Net::Shutdown(2, 3), Net::Shutdown(2, 2), Net::Recv(2, 16, 0), Net::Recv(1, 16, 0)])]),
    ("socket_tcp_dontwait", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Listen(0, 4), Net::Name(0), Net::Open(1, SOCK_STREAM), Net::Connect(1), Net::Accept(0, 2), Net::Recv(2, 16, DONTWAIT), Net::Send(1, 8), Net::Recv(2, 3, 0), Net::Recv(2, 16, DONTWAIT), Net::Recv(2, 16, DONTWAIT), Net::Connect(1), Net::Accept(1, 3)])]),
    ("socket_refused", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Name(0), Net::Close(0), Net::Open(1, SOCK_STREAM), Net::Connect(1), Net::Connect(1), Net::Option(1, SO_ERROR)])]),
    ("socket_in_use", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Listen(0, 4), Net::Name(0), Net::Open(1, SOCK_STREAM), Net::Bind(1), Net::Open(2, SOCK_STREAM), Net::Reuse(2), Net::Bind(2), Net::Bind(0)])]),
    ("socket_unconnected", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Name(0), Net::Peer(0), Net::Send(0, 3), Net::Recv(0, 4, 0), Net::Shutdown(0, 2), Net::Accept(0, 1), Net::Address(Place::Elsewhere), Net::Bind(0), Net::Listen(0, 1), Net::Name(0)])]),
    ("socket_options", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Option(0, SO_TYPE), Net::Option(0, SO_ERROR), Net::Open(1, SOCK_DGRAM), Net::Option(1, SO_TYPE), Net::Close(0), Net::Close(0), Net::Listen(0, 1), Net::Open(2, SOCK_STREAM)])]),
    ("socket_any", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Address(Place::Any), Net::Bind(0), Net::Listen(0, 4), Net::Name(0), Net::Open(1, SOCK_STREAM), Net::Connect(1), Net::Peer(1), Net::Accept(0, 2)])]),
    ("socket_tcp_read_write", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Listen(0, 4), Net::Name(0), Net::Open(1, SOCK_STREAM), Net::Connect(1), Net::Accept(0, 2), Net::Write(1, 6), Net::Read(2, 4), Net::Read(2, 16), Net::Write(2, 2), Net::Read(1, 16), Net::Close(2), Net::Read(1, 16), Net::Read(2, 16)])]),
    ("socket_udp", &[Step::Net(&[Net::Open(0, SOCK_DGRAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Name(0), Net::Open(1, SOCK_DGRAM), Net::SendTo(1, 4), Net::RecvFrom(0, 16, 0), Net::SendTo(0, 3), Net::RecvFrom(1, 16, 0), Net::Name(1)])]),
    ("socket_udp_short", &[Step::Net(&[Net::Open(0, SOCK_DGRAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Name(0), Net::Open(1, SOCK_DGRAM), Net::SendTo(1, 8), Net::SendTo(1, 2), Net::Recv(0, 3, 0), Net::Recv(0, 16, 0), Net::Recv(0, 16, DONTWAIT)])]),
    ("socket_udp_connected", &[Step::Net(&[Net::Open(0, SOCK_DGRAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Name(0), Net::Open(1, SOCK_DGRAM), Net::Send(1, 3), Net::Connect(1), Net::Peer(1), Net::Send(1, 3), Net::Recv(0, 16, 0), Net::Listen(1, 1), Net::Accept(1, 2)])]),
    ("socket_poll_listener", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Listen(0, 4), Net::Name(0), Net::Poll(&[(Watched::Place(0), POLLIN)], 0), Net::Open(1, SOCK_STREAM), Net::Connect(1), Net::Poll(&[(Watched::Place(0), POLLIN)], 1000), Net::Poll(&[(Watched::Place(0), POLLIN | POLLOUT)], 0), Net::Accept(0, 2), Net::Poll(&[(Watched::Place(0), POLLIN)], 0)])]),
    ("socket_poll_stream", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Listen(0, 4), Net::Name(0), Net::Open(1, SOCK_STREAM), Net::Connect(1), Net::Accept(0, 2), Net::Poll(&[(Watched::Place(1), POLLIN | POLLOUT), (Watched::Place(2), POLLIN | POLLOUT)], 0), Net::Send(1, 3), Net::Poll(&[(Watched::Place(2), POLLIN)], 1000), Net::Poll(&[(Watched::Place(2), POLLIN | POLLOUT), (Watched::Place(1), POLLIN)], 0), Net::Recv(2, 16, 0), Net::Poll(&[(Watched::Place(2), POLLIN)], 20)])]),
    ("socket_poll_shutdown", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Listen(0, 4), Net::Name(0), Net::Open(1, SOCK_STREAM), Net::Connect(1), Net::Accept(0, 2), Net::Shutdown(1, 1), Net::Poll(&[(Watched::Place(2), POLLIN)], 1000), Net::Poll(&[(Watched::Place(2), POLLIN | POLLOUT), (Watched::Place(1), POLLIN | POLLOUT)], 0)])]),
    ("socket_poll_closed_peer", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Listen(0, 4), Net::Name(0), Net::Open(1, SOCK_STREAM), Net::Connect(1), Net::Accept(0, 2), Net::Close(1), Net::Poll(&[(Watched::Place(2), POLLIN)], 1000), Net::Poll(&[(Watched::Place(2), POLLIN | POLLOUT)], 0), Net::Recv(2, 16, 0), Net::Poll(&[(Watched::Place(2), POLLIN)], 0)])]),
    ("socket_poll_special", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Poll(&[(Watched::Skipped, POLLIN), (Watched::Unopened, POLLIN), (Watched::Output, POLLOUT)], 0), Net::Poll(&[(Watched::Place(0), POLLIN | POLLOUT)], 0), Net::Poll(&[(Watched::Place(0), 0)], 0)])]),
    ("socket_poll_udp", &[Step::Net(&[Net::Open(0, SOCK_DGRAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Name(0), Net::Open(1, SOCK_DGRAM), Net::Poll(&[(Watched::Place(0), POLLIN | POLLOUT)], 0), Net::SendTo(1, 4), Net::Poll(&[(Watched::Place(0), POLLIN)], 1000), Net::Poll(&[(Watched::Place(0), POLLIN | POLLOUT)], 0), Net::Recv(0, 16, 0), Net::Poll(&[(Watched::Place(0), POLLIN)], 0)])]),
    ("socket_select_stream", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Listen(0, 4), Net::Name(0), Net::Open(1, SOCK_STREAM), Net::Connect(1), Net::Accept(0, 2), Net::Select(&[1, 2], &[1, 2], 0), Net::Send(1, 3), Net::Select(&[2], &[], 1000), Net::Select(&[1, 2], &[1, 2], 0), Net::Recv(2, 16, 0), Net::Select(&[2], &[], 20)])]),
    ("socket_select_listener", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Listen(0, 4), Net::Name(0), Net::Select(&[0], &[], 20), Net::Open(1, SOCK_STREAM), Net::Connect(1), Net::Select(&[0], &[], 1000)])]),
    ("socket_select_closed", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Close(0), Net::Select(&[0], &[], 0)])]),
    ("socket_poll_hung", &[Step::Net(&[Net::Open(0, SOCK_STREAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Listen(0, 4), Net::Name(0), Net::Open(1, SOCK_STREAM), Net::Connect(1), Net::Accept(0, 2), Net::Shutdown(1, 1), Net::Poll(&[(Watched::Place(1), POLLIN)], 0), Net::Poll(&[(Watched::Place(1), 0)], 0), Net::Poll(&[(Watched::Place(2), 0)], 0), Net::Poll(&[(Watched::Place(2), POLLHUP)], 1000), Net::Poll(&[(Watched::Place(2), POLLOUT)], 0), Net::Shutdown(1, 0), Net::Poll(&[(Watched::Place(1), POLLIN)], 0), Net::Poll(&[(Watched::Place(1), POLLOUT)], 0), Net::Close(1), Net::Poll(&[(Watched::Place(2), POLLOUT)], 20)])]),
    ("socket_poll_udp_shut", &[Step::Net(&[Net::Open(0, SOCK_DGRAM), Net::Address(Place::Loopback), Net::Bind(0), Net::Name(0), Net::Connect(0), Net::Shutdown(0, 1), Net::Poll(&[(Watched::Place(0), POLLIN | POLLOUT)], 0), Net::Poll(&[(Watched::Place(0), POLLIN)], 0), Net::Shutdown(0, 0), Net::Poll(&[(Watched::Place(0), POLLIN)], 0), Net::Poll(&[(Watched::Place(0), POLLOUT)], 0)])]),
    ("socket_select_times", &[Step::Net(&[Net::SelectFor(0, 999_999), Net::SelectFor(0, 1_000_000), Net::SelectFor(0, -1), Net::SelectFor(-1, 0), Net::SelectFor(1, 0)])]),
    ("stdin_poll", &[Step::Input("ab", 1), Step::Net(&[Net::Poll(&[(Watched::Input, POLLIN | POLLOUT)], 0)]), Step::ReadInput(8), Step::Net(&[Net::Poll(&[(Watched::Input, POLLIN)], 1000)])]),
    ("stdin_poll_empty", &[Step::Input("", 1), Step::Net(&[Net::Poll(&[(Watched::Input, POLLIN | POLLOUT)], 0), Net::Poll(&[(Watched::Input, 0)], 0)])]),
    ("realpath_links", &[Step::Resolve(Some("/tmp"), false), Step::Resolve(Some("/tmp/."), true), Step::Resolve(Some("/tmp/.."), true), Step::Resolve(Some("/var/tmp"), false), Step::Resolve(Some("/var/tmp/../tmp"), true)]),
    ("realpath_dots", &[Step::Resolve(Some("/"), true), Step::Resolve(Some("//usr///"), true), Step::Resolve(Some("/usr/.."), true), Step::Resolve(Some("/.."), false), Step::Resolve(Some("/private/./tmp/../tmp"), true)]),
    ("realpath_missing", &[Step::Resolve(Some("/private/tmp/kikizake-none"), true), Step::Resolve(Some("/tmp/kikizake-none/x"), true), Step::Resolve(Some("/tmp/kikizake-none"), false), Step::Resolve(Some(""), true), Step::Resolve(None, true), Step::Resolve(Some("/kikizake-none/.."), true), Step::Resolve(Some("kikizake-none"), false)]),
    ("realpath_case", &[Step::Unlink, Step::Fopen("w"), Step::Fclose, Step::Resolve(Some("/PRIVATE/Tmp"), true), Step::Resolve(Some("/TMP"), false), Step::Resolve(Some("/private/tmp/KIKIZAKE-Dynamic-Stream"), true)]),
    ("realpath_file", &[Step::Unlink, Step::Fopen("w"), Step::Fclose, Step::Resolve(Some(FILE_NAME), true), Step::Resolve(Some("/tmp/kikizake-dynamic-stream"), false), Step::Resolve(Some("/private/tmp/kikizake-dynamic-stream/"), true), Step::Resolve(Some("/private/tmp/kikizake-dynamic-stream/x"), true), Step::Resolve(Some("/private/tmp/kikizake-dynamic-stream/.."), true)]),
    ("strptime_iso_0", &[Step::Parsed("2024-03-05T14:30:59Z", "%Y-%m-%dT%H:%M:%SZ")]),
    ("strptime_iso_1", &[Step::Parsed("2024-03-05 14:30:59", "%Y-%m-%d %H:%M:%S")]),
    ("strptime_iso_2", &[Step::Parsed("2000-02-29", "%F")]),
    ("strptime_iso_3", &[Step::Parsed("2023-02-29", "%F")]),
    ("strptime_iso_4", &[Step::Parsed("2024-12-31", "%Y-%m-%d")]),
    ("strptime_1", &[Step::Parsed("Tue Mar 5", "%a %b %d"), Step::Parsed("tuesday MARCH 05", "%A %B %e"), Step::Parsed("Sun", "%a")]),
    ("strptime_1b", &[Step::Parsed("Janu", "%b"), Step::Parsed("Xyz", "%a")]),
    ("strptime_2", &[Step::Parsed("  2024", "%Y"), Step::Parsed("2024  x", "%Y x"), Step::Parsed("12:34", "%H : %M")]),
    ("strptime_2b", &[Step::Parsed("1234", "%H%M"), Step::Parsed("a%b", "a%%b")]),
    ("strptime_3", &[Step::Parsed("24", "%H"), Step::Parsed("23", "%k"), Step::Parsed("13", "%m")]),
    ("strptime_3b", &[Step::Parsed("0", "%d"), Step::Parsed("32", "%d")]),
    ("strptime_4", &[Step::Parsed("60", "%M"), Step::Parsed("61", "%S"), Step::Parsed("60", "%S")]),
    ("strptime_4b", &[Step::Parsed("0", "%I"), Step::Parsed("13", "%l")]),
    ("strptime_5", &[Step::Parsed("03/05/24", "%D"), Step::Parsed("14:30", "%R"), Step::Parsed("14:30:59", "%T")]),
    ("strptime_5b", &[Step::Parsed("02:30:59 PM", "%r"), Step::Parsed("12 AM", "%I %p")]),
    ("strptime_6", &[Step::Parsed("12 pm", "%I %p"), Step::Parsed("Tue Mar  5 14:30:59 2024", "%c"), Step::Parsed("03/05/24", "%x")]),
    ("strptime_6b", &[Step::Parsed("14:30:59", "%X"), Step::Parsed("PM 3", "%p %I")]),
    ("strptime_7", &[Step::Parsed("68", "%y"), Step::Parsed("69", "%y"), Step::Parsed("20", "%C")]),
    ("strptime_7b", &[Step::Parsed("2024", "%C%y"), Step::Parsed("99999", "%Y")]),
    ("strptime_8", &[Step::Parsed("-1", "%Y"), Step::Parsed("5", "%Y"), Step::Parsed("2024 060", "%Y %j")]),
    ("strptime_8b", &[Step::Parsed("366", "%j"), Step::Parsed("367", "%j")]),
    ("strptime_9", &[Step::Parsed("2024 10 1", "%Y %U %w"), Step::Parsed("2024 10 3", "%Y %W %u"), Step::Parsed("3", "%w")]),
    ("strptime_9b", &[Step::Parsed("7", "%u"), Step::Parsed("7", "%w")]),
    ("strptime_10", &[Step::Parsed("+0900", "%z"), Step::Parsed("-05:30", "%z"), Step::Parsed("Z", "%z")]),
    ("strptime_10b", &[Step::Parsed("GMT", "%Z"), Step::Parsed("UTC", "%Z")]),
    ("strptime_11", &[Step::Parsed("JST", "%Z"), Step::Parsed("0", "%s"), Step::Parsed("1700000000", "%s")]),
    ("strptime_11b", &[Step::Parsed("abc", "%q"), Step::Parsed("abc", "%")]),
    ("strptime_12", &[Step::Parsed("2024-03", "%Y-%m-%d"), Step::Parsed("", "%Y"), Step::Parsed("x", "")]),
    ("strptime_12b", &[Step::Parsed("12\n\t34", "%H%n%M"), Step::Parsed("12:34 rest", "%H:%M")]),
    ("strptime_13", &[Step::Parsed("24", "%Ey"), Step::Parsed("05", "%Od"), Step::Parsed("  5", "%e")]),
    ("strptime_13b", &[Step::Parsed(" 5", "%d"), Step::Parsed("005", "%d")]),
    ("strptime_14", &[Step::Parsed("2024-13-01", "%Y-%m-%d"), Step::Parsed("March", "%h"), Step::Parsed("mar", "%B")]),
    ("strptime_14b", &[Step::Parsed("12 13", "%H%t%M"), Step::Parsed("2024", "%G")]),
    ("strptime_15", &[Step::Parsed("10", "%g"), Step::Parsed("10", "%V"), Step::Parsed("2024 366", "%Y %j")]),
    ("strptime_15b", &[Step::Parsed("2023 366", "%Y %j"), Step::Parsed("31 2 2023", "%d %m %Y")]),
    ("strptime_more_0", &[Step::Parsed("x", "%Y"), Step::Parsed("+5", "%Y"), Step::Parsed("  2024-03", "%Y-%m")]),
    ("strptime_more_0b", &[Step::Parsed("-", "%Y"), Step::Parsed("x", "%y")]),
    ("strptime_more_1", &[Step::Parsed("x", "%m"), Step::Parsed("x", "%d"), Step::Parsed("x", "%H")]),
    ("strptime_more_1b", &[Step::Parsed("x", "%j"), Step::Parsed("x", "%C")]),
    ("strptime_more_2", &[Step::Parsed(" 5", "%m"), Step::Parsed(" 5", "%H"), Step::Parsed(" 5", "%y")]),
    ("strptime_more_2b", &[Step::Parsed(" 5", "%M"), Step::Parsed("5", "%y")]),
    ("strptime_more_3", &[Step::Parsed("x", "%S"), Step::Parsed("x", "%I"), Step::Parsed("x", "%U")]),
    ("strptime_more_3b", &[Step::Parsed("x", "%w"), Step::Parsed("x", "%s")]),
    ("strptime_more_4", &[Step::Parsed("5", "%C"), Step::Parsed("0", "%j"), Step::Parsed("54", "%U")]),
    ("strptime_more_4b", &[Step::Parsed("53", "%W"), Step::Parsed("123", "%m")]),
    ("strptime_more_5", &[Step::Parsed("pM", "%p"), Step::Parsed("mArCh 1", "%b %d"), Step::Parsed("Tues", "%a")]),
    ("strptime_more_5b", &[Step::Parsed("a  b", "a b"), Step::Parsed("ab", "a b")]),
    ("strptime_more_6", &[Step::Parsed("x", "x "), Step::Parsed("x  ", "x"), Step::Parsed("  ", "%n")]),
    ("strptime_more_6b", &[Step::Parsed("5", "%e"), Step::Parsed("31", "%k")]),
    ("strptime_more_7", &[Step::Parsed("-1", "%s"), Step::Parsed("2024-03-05T14:30:59+0900", "%Y-%m-%dT%H:%M:%S%z"), Step::Parsed("2024-03-05T14:30:59-0530", "%Y-%m-%dT%H:%M:%S%z")]),
    ("strptime_more_8", &[Step::Parsed("2024-03-05 14:30:59 +09:00", "%Y-%m-%d %H:%M:%S %z"), Step::Parsed("2024-03-05 14:30:59 +09", "%Y-%m-%d %H:%M:%S %z"), Step::Parsed("2024-03-05 14:30:59 Z", "%Y-%m-%d %H:%M:%S %z")]),
    ("strptime_more_9", &[Step::Parsed("2024-03-05 14:30:59 GMT", "%Y-%m-%d %H:%M:%S %Z"), Step::Parsed("2024-03-05 14:30:59 UTC", "%Y-%m-%d %H:%M:%S %Z"), Step::Parsed("2024-03-05 14:30:59 gmt", "%Y-%m-%d %H:%M:%S %Z")]),
    ("strptime_more_10", &[Step::Parsed("2024 03", "%Y %m"), Step::Parsed("03 05", "%m %d"), Step::Parsed("2024 05", "%Y %d")]),
    ("strptime_more_10b", &[Step::Parsed("2024 Tue 03 05", "%Y %a %m %d"), Step::Parsed("Mon 2024 060", "%a %Y %j")]),
    ("strptime_more_11", &[Step::Parsed("2024 10", "%Y %U"), Step::Parsed("10 1", "%U %w"), Step::Parsed("2024 0 0", "%Y %U %w")]),
    ("strptime_more_11b", &[Step::Parsed("2024 53 6", "%Y %U %w"), Step::Parsed("2023 0 1", "%Y %W %w")]),
    ("strptime_more_12", &[Step::Parsed("24 03 05", "%y %m %d"), Step::Parsed("1969-12-31", "%Y-%m-%d"), Step::Parsed("1600-02-29", "%Y-%m-%d")]),
    ("strptime_more_12b", &[Step::Parsed("0001-01-01", "%Y-%m-%d"), Step::Parsed("9999-12-31", "%Y-%m-%d")]),
    ("strptime_edge_0", &[Step::Parsed("", "%d"), Step::Parsed(" 1", "%d"), Step::Parsed("-1", "%d")]),
    ("strptime_edge_0b", &[Step::Parsed("", "%e"), Step::Parsed(" 1", "%e")]),
    ("strptime_edge_1", &[Step::Parsed("-1", "%e"), Step::Parsed("", "%j"), Step::Parsed(" 1", "%j")]),
    ("strptime_edge_1b", &[Step::Parsed("-1", "%j"), Step::Parsed("", "%C")]),
    ("strptime_edge_2", &[Step::Parsed(" 1", "%C"), Step::Parsed("-1", "%C"), Step::Parsed("", "%m")]),
    ("strptime_edge_2b", &[Step::Parsed(" 1", "%m"), Step::Parsed("-1", "%m")]),
    ("strptime_edge_3", &[Step::Parsed("", "%H"), Step::Parsed(" 1", "%H"), Step::Parsed("-1", "%H")]),
    ("strptime_edge_3b", &[Step::Parsed("", "%k"), Step::Parsed(" 1", "%k")]),
    ("strptime_edge_4", &[Step::Parsed("-1", "%k"), Step::Parsed("", "%I"), Step::Parsed(" 1", "%I")]),
    ("strptime_edge_4b", &[Step::Parsed("-1", "%I"), Step::Parsed("", "%l")]),
    ("strptime_edge_5", &[Step::Parsed(" 1", "%l"), Step::Parsed("-1", "%l"), Step::Parsed("", "%M")]),
    ("strptime_edge_5b", &[Step::Parsed(" 1", "%M"), Step::Parsed("-1", "%M")]),
    ("strptime_edge_6", &[Step::Parsed("", "%S"), Step::Parsed(" 1", "%S"), Step::Parsed("-1", "%S")]),
    ("strptime_edge_6b", &[Step::Parsed("", "%y"), Step::Parsed(" 1", "%y")]),
    ("strptime_edge_7", &[Step::Parsed("-1", "%y"), Step::Parsed("", "%Y"), Step::Parsed(" 1", "%Y")]),
    ("strptime_edge_7b", &[Step::Parsed("-1", "%Y"), Step::Parsed("", "%U")]),
    ("strptime_edge_8", &[Step::Parsed(" 1", "%U"), Step::Parsed("-1", "%U"), Step::Parsed("", "%W")]),
    ("strptime_edge_8b", &[Step::Parsed(" 1", "%W"), Step::Parsed("-1", "%W")]),
    ("strptime_edge_9", &[Step::Parsed("", "%V"), Step::Parsed(" 1", "%V"), Step::Parsed("-1", "%V")]),
    ("strptime_edge_9b", &[Step::Parsed("", "%w"), Step::Parsed(" 1", "%w")]),
    ("strptime_edge_10", &[Step::Parsed("-1", "%w"), Step::Parsed("", "%u"), Step::Parsed(" 1", "%u")]),
    ("strptime_edge_10b", &[Step::Parsed("-1", "%u"), Step::Parsed("", "%s")]),
    ("strptime_edge_11", &[Step::Parsed(" 1", "%s"), Step::Parsed("-1", "%s"), Step::Parsed("", "%p")]),
    ("strptime_edge_11b", &[Step::Parsed(" 1", "%p"), Step::Parsed("-1", "%p")]),
    ("strptime_edge_12", &[Step::Parsed("", "%a"), Step::Parsed(" 1", "%a"), Step::Parsed("-1", "%a")]),
    ("strptime_edge_12b", &[Step::Parsed("", "%b"), Step::Parsed(" 1", "%b")]),
    ("strptime_edge_13", &[Step::Parsed("-1", "%b"), Step::Parsed("", "%z"), Step::Parsed(" 1", "%z")]),
    ("strptime_edge_13b", &[Step::Parsed("-1", "%z"), Step::Parsed("", "%Z")]),
    ("strptime_edge_14", &[Step::Parsed(" 1", "%Z"), Step::Parsed("-1", "%Z"), Step::Parsed("", "%D")]),
    ("strptime_edge_14b", &[Step::Parsed("", "%R"), Step::Parsed("", "%T")]),
    ("strptime_edge_15", &[Step::Parsed("", "%r"), Step::Parsed("", "%F"), Step::Parsed("", "%c")]),
    ("strptime_edge_15b", &[Step::Parsed("", "%x"), Step::Parsed("", "%X")]),
    ("strptime_edge_16", &[Step::Parsed("+1", "%y"), Step::Parsed("+1", "%m"), Step::Parsed("0", "%m")]),
    ("strptime_edge_16b", &[Step::Parsed("0", "%y"), Step::Parsed("\t 1", "%d")]),
    ("strptime_edge_17", &[Step::Parsed(" x", "%d"), Step::Parsed("\n 1", "%e"), Step::Parsed("24 20", "%y %C")]),
    ("strptime_edge_17b", &[Step::Parsed("20 24", "%C %y"), Step::Parsed("19 2024", "%C %Y")]),
    ("strptime_edge_18", &[Step::Parsed("2024 19", "%Y %C"), Step::Parsed("19 24 5", "%C %Y %y"), Step::Parsed("+900", "%z")]),
    ("strptime_edge_18b", &[Step::Parsed("+09000", "%z"), Step::Parsed("+9999", "%z")]),
    ("strptime_edge_19", &[Step::Parsed("-0000", "%z"), Step::Parsed(" +0900", "%z"), Step::Parsed("GMTX", "%Z")]),
    ("strptime_edge_19b", &[Step::Parsed("Z", "%Z"), Step::Parsed("UTCx", "%Z")]),
    ("strptime_edge_20", &[Step::Parsed("gMT", "%Z"), Step::Parsed("UT", "%Z"), Step::Parsed(" 5", "%s")]),
    ("strptime_edge_20b", &[Step::Parsed("+5x", "%s"), Step::Parsed("99999999999999999999", "%s")]),
    ("strptime_edge_21", &[Step::Parsed(" Tue", "%a"), Step::Parsed(" Mar", "%b"), Step::Parsed("Ma", "%b")]),
    ("strptime_edge_21b", &[Step::Parsed(" PM", "%p"), Step::Parsed("2024 060 12", "%Y %j %m")]),
    ("strptime_edge_22", &[Step::Parsed("2024 060 12", "%Y %j %d"), Step::Parsed("2024 12 060", "%Y %m %j"), Step::Parsed("2024 10 3 5", "%Y %U %m %d")]),
    ("strptime_edge_22b", &[Step::Parsed("13 PM", "%H %p"), Step::Parsed("12 Pm", "%H %p")]),
    ("strptime_edge_23", &[Step::Parsed("-99999", "%Y"), Step::Parsed("-2024-03-05", "%Y-%m-%d"), Step::Parsed("2024 53 0", "%Y %W %w")]),
    ("strptime_edge_23b", &[Step::Parsed("2023 0", "%Y %U"), Step::Parsed("2024 0", "%Y %W")]),
    ("strptime_edge_24", &[Step::Parsed("2024 1", "%Y %U")]),
    ("strptime_last_0", &[Step::Parsed("\t1", "%d"), Step::Parsed("\t1", "%e"), Step::Parsed("\n1", "%d")]),
    ("strptime_last_0b", &[Step::Parsed("\n1", "%e"), Step::Parsed("\r1", "%d")]),
    ("strptime_last_1", &[Step::Parsed("\r1", "%e"), Step::Parsed(" \t1", "%d"), Step::Parsed(" \t1", "%e")]),
    ("strptime_last_1b", &[Step::Parsed("\t 1", "%d"), Step::Parsed("\t 1", "%e")]),
    ("strptime_last_2", &[Step::Parsed(" \n1", "%d"), Step::Parsed(" \n1", "%e"), Step::Parsed("\n\n1", "%d")]),
    ("strptime_last_2b", &[Step::Parsed("\n\n1", "%e"), Step::Parsed("  1", "%d")]),
    ("strptime_last_3", &[Step::Parsed("  1", "%e"), Step::Parsed("\x0b1", "%d"), Step::Parsed("\x0c1", "%e")]),
    ("strptime_last_3b", &[Step::Parsed("\t1", "%M"), Step::Parsed("-", "%y")]),
    ("strptime_last_4", &[Step::Parsed("+", "%C"), Step::Parsed("-x", "%Y"), Step::Parsed("-", "%s")]),
    ("strptime_last_4b", &[Step::Parsed("- 5", "%y"), Step::Parsed("001", "%j")]),
    ("strptime_last_5", &[Step::Parsed("0010", "%j"), Step::Parsed("005", "%H"), Step::Parsed("+12ab", "%z")]),
    ("strptime_last_5b", &[Step::Parsed("+0900 10", "%z %H"), Step::Parsed("+0900x", "%z!")]),
    ("strptime_last_6", &[Step::Parsed("0 1999", "%s %Y"), Step::Parsed("GMT 10", "%Z %H"), Step::Parsed("10 GMT x", "%H %Z y")]),
    ("strptime_last_6b", &[Step::Parsed("20 03 05", "%C %m %d"), Step::Parsed("1 2", "%E")]),
    ("strptime_last_7", &[Step::Parsed("5", "%Eq"), Step::Parsed("5", "%O"), Step::Parsed("%", "%%")]),
    ("strptime_last_7b", &[Step::Parsed("x", "%%"), Step::Parsed("Sunda", "%A")]),
    ("strptime_last_8", &[Step::Parsed("Septembe", "%B"), Step::Parsed("5 Tue", "%d %c"), Step::Parsed("2024 5", "%Y %e")]),
    ("strptime_last_8b", &[Step::Parsed("10 2024", "%j %Y"), Step::Parsed("2024 03 100", "%Y %m %j")]),
    ("strptime_last_9", &[Step::Parsed("2024 15 200", "%Y %d %j"), Step::Parsed("1969 366", "%Y %j"), Step::Parsed("9999 366", "%Y %j")]),
    ("strptime_last_9b", &[Step::Parsed("0 1", "%C %j"), Step::Parsed("-1 0", "%Y %U")]),
    ("strptime_last_10", &[Step::Parsed("2024 10 3", "%Y %U %u"), Step::Parsed("2024 10", "%Y %W")]),
    ("strptime_width_0", &[Step::Parsed("   1", "%e"), Step::Parsed("    1", "%e"), Step::Parsed("-12", "%y")]),
    ("strptime_width_0b", &[Step::Parsed("-12", "%C"), Step::Parsed("123", "%y")]),
    ("strptime_width_1", &[Step::Parsed("2024 0 3", "%Y %U %w"), Step::Parsed("12", "%I%p")]),
    ("strptime_width_2", &[Step::Parsed("54", "%V"), Step::Parsed("00", "%V"), Step::Parsed("53", "%V")]),
    ("strptime_width_2b", &[Step::Parsed("0", "%u"), Step::Parsed("+0900 x", "%z y")]),
    ("thread_value", &[Step::Threads(Threading::Value)]),
    ("thread_twice", &[Step::Threads(Threading::Twice)]),
    ("thread_junk_0", &[Step::Threads(Threading::Junk(0))]),
    ("thread_junk_1", &[Step::Threads(Threading::Junk(4096))]),
    ("thread_errno", &[Step::Threads(Threading::Errno)]),
    ("thread_keys", &[Step::Threads(Threading::Keys)]),
    ("thread_again", &[Step::Threads(Threading::Again)]),
    ("thread_order", &[Step::Threads(Threading::Order)]),
    ("thread_exit", &[Step::Threads(Threading::Exit)]),
    ("thread_many", &[Step::Threads(Threading::Many)]),
    ("thread_nested", &[Step::Threads(Threading::Nested)]),
    ("thread_own", &[Step::Threads(Threading::Own)]),
    ("thread_both", &[Step::Threads(Threading::Both)]),
    ("thread_deep_0", &[Step::Threads(Threading::Deep(409_600))]),
    ("thread_deep_1", &[Step::Threads(Threading::Deep(520_000))]),
    ("thread_deep_2", &[Step::Threads(Threading::Deep(540_000))]),
    ("thread_deep_3", &[Step::Threads(Threading::Deep(8_388_608))]),
    ("tlv_values", &[Step::Locals(Locals::Values)]),
    ("tlv_threads", &[Step::Locals(Locals::Threads)]),
    ("tlv_registers", &[Step::Locals(Locals::Registers)]),
    ("tlv_atexit", &[Step::Locals(Locals::Atexit)]),
    ("tlv_again", &[Step::Locals(Locals::Again)]),
    ("tlv_thread_end", &[Step::Locals(Locals::ThreadEnd)]),
    ("tlv_thread_exit", &[Step::Locals(Locals::ThreadExit)]),
    ("tlv_quit", &[Step::Locals(Locals::Quit)]),
    ("tlv_unflagged", &[Step::Locals(Locals::Unflagged)]),
    ("calls_mmap", &[Step::Calls(&[Action::Call(Function::Mmap, &[Arg::Int(0), Arg::Int(4096), Arg::Int(3), Arg::Int(0x1002), Arg::Int(-1), Arg::Int(0)], Show::Keep(0)), Action::Poke(0, 7), Action::Peek(0), Action::Call(Function::Munmap, &[Arg::Kept(0), Arg::Int(4096)], Show::Value), Action::Call(Function::Mmap, &[Arg::Int(0), Arg::Int(0), Arg::Int(3), Arg::Int(0x1002), Arg::Int(-1), Arg::Int(0)], Show::Keep(1)), Action::Call(Function::Mmap, &[Arg::Int(0), Arg::Int(4096), Arg::Int(3), Arg::Int(2), Arg::Int(-1), Arg::Int(0)], Show::Keep(1)), Action::Call(Function::Munmap, &[Arg::Int(1), Arg::Int(4096)], Show::Value)], "0;7;0;1;e22;1;e9;-1;e22;")]),
    ("calls_mprotect", &[Step::Calls(&[Action::Call(Function::Mmap, &[Arg::Int(0), Arg::Int(4096), Arg::Int(3), Arg::Int(0x1002), Arg::Int(-1), Arg::Int(0)], Show::Keep(0)), Action::Call(Function::Mprotect, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(1)], Show::Value), Action::Peek(0), Action::Call(Function::Mprotect, &[Arg::Int(1), Arg::Int(4096), Arg::Int(1)], Show::Value)], "0;0;0;-1;e22;")]),
    ("calls_mprotect_write", &[Step::Calls(&[Action::Call(Function::Mmap, &[Arg::Int(0), Arg::Int(4096), Arg::Int(3), Arg::Int(0x1002), Arg::Int(-1), Arg::Int(0)], Show::Keep(0)), Action::Call(Function::Mprotect, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(1)], Show::Value), Action::Poke(0, 1)], "signal 10")]),
    ("calls_fcntl", &[Step::Calls(&[Action::Call(Function::Fcntl, &[Arg::Int(0), Arg::Int(1)], Show::Value), Action::Call(Function::Fcntl, &[Arg::Int(99), Arg::Int(1)], Show::Value), Action::Call(Function::Fcntl, &[Arg::Int(1), Arg::Int(2), Arg::Int(1)], Show::Value), Action::Call(Function::Fcntl, &[Arg::Int(1), Arg::Int(1)], Show::Value), Action::Call(Function::Fcntl, &[Arg::Int(0), Arg::Int(0), Arg::Int(10)], Show::Value)], "0;-1;e9;0;1;10;")]),
    ("calls_paths", &[Step::Calls(&[Action::Call(Function::Chdir, &[Arg::Text("/private/tmp/kikizake-no-such-file")], Show::Value), Action::Call(Function::Access, &[Arg::Text("/private/tmp/kikizake-no-such-file"), Arg::Int(0)], Show::Value), Action::Call(Function::Chmod, &[Arg::Text("/private/tmp/kikizake-no-such-file"), Arg::Int(0o644)], Show::Value), Action::Call(Function::Rename, &[Arg::Text("/private/tmp/kikizake-no-such-file"), Arg::Text("/private/tmp/kikizake-renamed")], Show::Value), Action::Call(Function::Readlink, &[Arg::Text("/private/tmp/kikizake-no-such-file"), Arg::Scratch(0), Arg::Int(64)], Show::Value), Action::Call(Function::Link, &[Arg::Text("/private/tmp/kikizake-no-such-file"), Arg::Text("/private/tmp/kikizake-linked")], Show::Value), Action::Call(Function::Chdir, &[Arg::Text("/private/tmp")], Show::Value), Action::Call(Function::Access, &[Arg::Text("/private/tmp"), Arg::Int(0)], Show::Value)], "-1;e2;-1;e2;-1;e2;-1;e2;-1;e2;-1;e2;0;0;")]),
    ("calls_files", &[Step::Calls(&[Action::Call(Function::Open, &[Arg::Text("/private/tmp/kikizake-dynamic-calls"), Arg::Int(0x602), Arg::Int(0o644)], Show::Keep(0)), Action::Call(Function::Pwrite, &[Arg::Kept(0), Arg::Text("abcdef"), Arg::Int(6), Arg::Int(0)], Show::Value), Action::Call(Function::Pread, &[Arg::Kept(0), Arg::Scratch(0), Arg::Int(4), Arg::Int(2)], Show::Value), Action::Call(Function::Pread, &[Arg::Kept(0), Arg::Scratch(0), Arg::Int(4), Arg::Int(6)], Show::Value), Action::Call(Function::Mmap, &[Arg::Int(0), Arg::Int(4096), Arg::Int(1), Arg::Int(2), Arg::Kept(0), Arg::Int(1)], Show::Keep(1)), Action::Call(Function::Mmap, &[Arg::Int(0), Arg::Int(4096), Arg::Int(1), Arg::Int(2), Arg::Kept(0), Arg::Int(0)], Show::Keep(1)), Action::Peek(1), Action::Call(Function::Fsync, &[Arg::Kept(0)], Show::Value), Action::Call(Function::Fsync, &[Arg::Int(99)], Show::Value), Action::Call(Function::CloseNocancel, &[Arg::Kept(0)], Show::Value), Action::Call(Function::CloseNocancel, &[Arg::Kept(0)], Show::Value)], "0;6;4;0;1;e22;0;97;0;-1;e9;0;-1;e9;")]),
    ("calls_given", &[Step::Calls(&[Action::Call(Function::NsArgc, &[], Show::Keep(0)), Action::Int(0), Action::Given(0, 12), Action::Call(Function::NsArgv, &[], Show::Keep(1)), Action::Given(1, 13), Action::Call(Function::NsEnviron, &[], Show::Keep(2)), Action::Given(2, 14)], "0;1;1;0;1;0;1;")]),
    ("calls_self", &[Step::Calls(&[Action::Call(Function::PthreadSelf, &[], Show::Keep(0)), Action::Call(Function::StackSize, &[Arg::Kept(0)], Show::Keep(1)), Action::Call(Function::StackSize, &[Arg::Kept(0)], Show::Value), Action::Call(Function::StackAddr, &[Arg::Kept(0)], Show::Keep(2)), Action::Within(2, 1), Action::Call(Function::SetName, &[Arg::Text("kikizake")], Show::Value), Action::Call(Function::SetName, &[Arg::Text("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx")], Show::Value), Action::Call(Function::SetName, &[Arg::Text("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx")], Show::Value), Action::Errno], "0;0;8388608;0;1;0;0;4294967295;e63;")]),
    ("calls_sysconf", &[Step::Calls(&[Action::Call(Function::Sysconf, &[Arg::Int(29)], Show::Value), Action::Call(Function::Sysconf, &[Arg::Int(3)], Show::Value), Action::Call(Function::Sysconf, &[Arg::Int(1)], Show::Value), Action::Call(Function::Sysconf, &[Arg::Int(71)], Show::Value), Action::Call(Function::Sysconf, &[Arg::Int(93)], Show::Value), Action::Call(Function::Sysconf, &[Arg::Int(9999)], Show::Value)], "4096;100;1048576;4096;8192;-1;e22;")]),
    ("calls_entropy", &[Step::Calls(&[Action::Call(Function::Getentropy, &[Arg::Scratch(0), Arg::Int(16)], Show::Value), Action::Call(Function::Getentropy, &[Arg::Scratch(0), Arg::Int(0)], Show::Value), Action::Call(Function::Getentropy, &[Arg::Scratch(0), Arg::Int(256)], Show::Value), Action::Call(Function::Getentropy, &[Arg::Scratch(0), Arg::Int(257)], Show::Value), Action::Call(Function::Getentropy, &[Arg::Int(1), Arg::Int(16)], Show::Value)], "0;0;0;-1;e22;-1;e14;")]),
    ("mutex_normal", &[Step::Calls(&[Action::Call(Function::MutexInit, &[Arg::Scratch(0), Arg::Int(0)], Show::Value), Action::Call(Function::MutexLock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexTryLock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexUnlock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexUnlock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexTryLock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexDestroy, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexUnlock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexDestroy, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexLock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexTryLock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexUnlock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexDestroy, &[Arg::Scratch(0)], Show::Value)], "0;0;16;0;0;0;16;0;0;22;22;22;22;")]),
    ("semaphore_counts", &[Step::Calls(&[Action::Call(Function::SemaphoreCreate, &[Arg::Int(1)], Show::Keep(0)), Action::Call(Function::SemaphoreWait, &[Arg::Kept(0), Arg::Int(-1)], Show::Value), Action::Call(Function::SemaphoreWait, &[Arg::Kept(0), Arg::Int(0)], Show::Value), Action::Call(Function::SemaphoreSignal, &[Arg::Kept(0)], Show::Value), Action::Call(Function::SemaphoreWait, &[Arg::Kept(0), Arg::Int(0)], Show::Value), Action::Call(Function::DispatchTime, &[Arg::Int(0), Arg::Int(1_000_000)], Show::Keep(1)), Action::Call(Function::SemaphoreWait, &[Arg::Kept(0), Arg::Kept(1)], Show::Value), Action::Call(Function::SemaphoreSignal, &[Arg::Kept(0)], Show::Value), Action::Call(Function::SemaphoreSignal, &[Arg::Kept(0)], Show::Value), Action::Call(Function::SemaphoreWait, &[Arg::Kept(0), Arg::Int(0)], Show::Value), Action::Call(Function::SemaphoreWait, &[Arg::Kept(0), Arg::Int(0)], Show::Value), Action::Call(Function::SemaphoreWait, &[Arg::Kept(0), Arg::Int(0)], Show::Value), Action::Call(Function::SemaphoreSignal, &[Arg::Kept(0)], Show::Value), Action::Call(Function::DispatchRelease, &[Arg::Kept(0)], Show::Keep(2)), Action::Call(Function::SemaphoreCreate, &[Arg::Int(-1)], Show::Value), Action::Call(Function::SemaphoreCreate, &[Arg::Int(0)], Show::Keep(3)), Action::Call(Function::SemaphoreSignal, &[Arg::Kept(3)], Show::Value), Action::Call(Function::DispatchRelease, &[Arg::Kept(3)], Show::Keep(2))], "0;0;49;0;0;0;49;0;0;0;0;49;0;0;0;0;0;0;")]),
    ("semaphore_release_in_use", &[Step::Calls(&[Action::Call(Function::SemaphoreCreate, &[Arg::Int(1)], Show::Keep(0)), Action::Call(Function::SemaphoreWait, &[Arg::Kept(0), Arg::Int(-1)], Show::Value), Action::Call(Function::DispatchRelease, &[Arg::Kept(0)], Show::Keep(1))], "signal 4")]),
    ("semaphore_wakes", &[Step::Threads(Threading::Semaphore)]),
    ("calls_clocks", &[Step::Calls(&[Action::Call(Function::ClockGettime, &[Arg::Int(0), Arg::Scratch(0)], Show::Value), Action::Call(Function::ClockGettime, &[Arg::Int(6), Arg::Scratch(0)], Show::Value), Action::Call(Function::ClockGettime, &[Arg::Int(4), Arg::Scratch(0)], Show::Value), Action::Call(Function::ClockGettime, &[Arg::Int(8), Arg::Scratch(0)], Show::Value), Action::Call(Function::ClockGettime, &[Arg::Int(999), Arg::Scratch(0)], Show::Value), Action::Store(0, 0), Action::Store(8, 1000), Action::Call(Function::Nanosleep, &[Arg::Scratch(0), Arg::Int(0)], Show::Value), Action::Store(8, 1000000000), Action::Call(Function::Nanosleep, &[Arg::Scratch(0), Arg::Int(0)], Show::Value), Action::Store(0, -1), Action::Store(8, 0), Action::Call(Function::Nanosleep, &[Arg::Scratch(0), Arg::Int(0)], Show::Value), Action::Call(Function::SchedYield, &[], Show::Value)], "0;0;0;0;4294967295;0;4294967295;4294967295;0;")]),
    ("calls_memalign", &[Step::Calls(&[Action::Call(Function::PosixMemalign, &[Arg::Scratch(0), Arg::Int(64), Arg::Int(100)], Show::Value), Action::Call(Function::PosixMemalign, &[Arg::Scratch(0), Arg::Int(3), Arg::Int(100)], Show::Value), Action::Call(Function::PosixMemalign, &[Arg::Scratch(0), Arg::Int(4), Arg::Int(100)], Show::Value), Action::Call(Function::PosixMemalign, &[Arg::Scratch(0), Arg::Int(24), Arg::Int(100)], Show::Value), Action::Call(Function::PosixMemalign, &[Arg::Scratch(0), Arg::Int(16), Arg::Int(0)], Show::Value), Action::Call(Function::PosixMemalign, &[Arg::Scratch(0), Arg::Int(8), Arg::Int(1 << 62)], Show::Value)], "0;22;22;22;0;12;")]),
    ("calls_madvise", &[Step::Calls(&[Action::Call(Function::Mmap, &[Arg::Int(0), Arg::Int(8192), Arg::Int(3), Arg::Int(0x1002), Arg::Int(-1), Arg::Int(0)], Show::Keep(0)), Action::Call(Function::Madvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(4)], Show::Value), Action::Call(Function::Madvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(5)], Show::Value), Action::Call(Function::Madvise, &[Arg::Kept(0), Arg::Int(0), Arg::Int(4)], Show::Value), Action::Call(Function::Madvise, &[Arg::Int(1), Arg::Int(4096), Arg::Int(4)], Show::Value), Action::Call(Function::Madvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(99)], Show::Value), Action::Call(Function::PosixMadvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(0)], Show::Value), Action::Call(Function::PosixMadvise, &[Arg::Int(1), Arg::Int(4096), Arg::Int(0)], Show::Value), Action::Call(Function::PosixMadvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(99)], Show::Value)], "0;0;0;0;-1;e12;-1;e22;0;-1;e12;-1;e22;")]),
    ("calls_sigsets", &[Step::Calls(&[Action::Store(0, -1), Action::Call(Function::SigEmptySet, &[Arg::Scratch(0)], Show::Value), Action::Word(0), Action::Call(Function::SigAddSet, &[Arg::Scratch(0), Arg::Int(2)], Show::Value), Action::Word(0), Action::Call(Function::SigAddSet, &[Arg::Scratch(0), Arg::Int(31)], Show::Value), Action::Word(0), Action::Call(Function::SigAddSet, &[Arg::Scratch(0), Arg::Int(32)], Show::Value), Action::Call(Function::SigAddSet, &[Arg::Scratch(0), Arg::Int(0)], Show::Value), Action::Call(Function::SigAddSet, &[Arg::Scratch(0), Arg::Int(-1)], Show::Value), Action::Word(0)], "0;0;0;2;0;1073741826;0;0;4294967295;-1073741822;")]),
    ("calls_strerror_r", &[Step::Calls(&[Action::Call(Function::StrerrorR, &[Arg::Int(2), Arg::Scratch(0), Arg::Int(64)], Show::Value), Action::Text(0), Action::Call(Function::StrerrorR, &[Arg::Int(2), Arg::Scratch(0), Arg::Int(5)], Show::Value), Action::Text(0), Action::Call(Function::StrerrorR, &[Arg::Int(0), Arg::Scratch(0), Arg::Int(64)], Show::Value), Action::Text(0), Action::Call(Function::StrerrorR, &[Arg::Int(999), Arg::Scratch(0), Arg::Int(64)], Show::Value), Action::Text(0), Action::Call(Function::StrerrorR, &[Arg::Int(-1), Arg::Scratch(0), Arg::Int(64)], Show::Value), Action::Text(0), Action::Store(0, 0), Action::Call(Function::StrerrorR, &[Arg::Int(2), Arg::Scratch(0), Arg::Int(0)], Show::Value), Action::Word(0)], "0;No such file or directory;34;No s;0;Undefined error: 0;22;Unknown error: 999;22;Unknown error: -1;34;0;")]),
    ("calls_tolower", &[Step::Calls(&[Action::Call(Function::ToLowerLocale, &[Arg::Int(65)], Show::Value), Action::Call(Function::ToLowerLocale, &[Arg::Int(90)], Show::Value), Action::Call(Function::ToLowerLocale, &[Arg::Int(91)], Show::Value), Action::Call(Function::ToLowerLocale, &[Arg::Int(97)], Show::Value), Action::Call(Function::ToLowerLocale, &[Arg::Int(48)], Show::Value), Action::Call(Function::ToLowerLocale, &[Arg::Int(201)], Show::Value), Action::Call(Function::ToLowerLocale, &[Arg::Int(-1)], Show::Value), Action::Call(Function::ToLowerLocale, &[Arg::Int(321)], Show::Value)], "97;122;91;97;48;201;4294967295;321;")]),
    ("calls_executable", &[Step::Calls(&[Action::Store(0, 4), Action::Call(Function::NsExecutablePath, &[Arg::Scratch(16), Arg::Scratch(0)], Show::Value), Action::Store(0, 400), Action::Call(Function::NsExecutablePath, &[Arg::Scratch(16), Arg::Scratch(0)], Show::Value), Action::Word(0), Action::Byte(16)], "4294967295;0;400;47;")]),
    ("calls_attributes", &[Step::Calls(&[Action::Call(Function::PthreadAttrInit, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::AttrSetStackSize, &[Arg::Scratch(0), Arg::Int(1 << 20)], Show::Value), Action::Call(Function::AttrSetStackSize, &[Arg::Scratch(0), Arg::Int(100)], Show::Value), Action::Call(Function::AttrSetStackSize, &[Arg::Scratch(0), Arg::Int((1 << 20) + 1)], Show::Value), Action::Call(Function::AttrSetStackSize, &[Arg::Scratch(0), Arg::Int(8192)], Show::Value), Action::Call(Function::AttrSetStackSize, &[Arg::Scratch(0), Arg::Int(0)], Show::Value), Action::Call(Function::PthreadAttrDestroy, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::PthreadSelf, &[], Show::Keep(0)), Action::Call(Function::PthreadDetach, &[Arg::Kept(0)], Show::Value), Action::Call(Function::PthreadDetach, &[Arg::Kept(0)], Show::Value)], "0;0;22;22;0;22;0;0;0;22;")]),
    ("calls_clock_errors", &[Step::Calls(&[Action::Call(Function::ClockGettime, &[Arg::Int(999), Arg::Scratch(0)], Show::Value), Action::Errno, Action::Store(0, 0), Action::Store(8, 1000000000), Action::Call(Function::Nanosleep, &[Arg::Scratch(0), Arg::Int(0)], Show::Value), Action::Errno, Action::Store(0, -1), Action::Store(8, 0), Action::Call(Function::Nanosleep, &[Arg::Scratch(0), Arg::Int(0)], Show::Value), Action::Errno, Action::Store(0, 0), Action::Store(8, -1), Action::Call(Function::Nanosleep, &[Arg::Scratch(0), Arg::Int(0)], Show::Value), Action::Errno, Action::Store(0, 0), Action::Store(8, 0), Action::Call(Function::Nanosleep, &[Arg::Scratch(0), Arg::Int(0)], Show::Value)], "4294967295;e22;4294967295;e22;4294967295;e22;4294967295;e22;0;")]),
    ("calls_sigaddset_bounds", &[Step::Calls(&[Action::Call(Function::SigEmptySet, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::SigAddSet, &[Arg::Scratch(0), Arg::Int(0)], Show::Value), Action::Word(0), Action::Call(Function::SigEmptySet, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::SigAddSet, &[Arg::Scratch(0), Arg::Int(32)], Show::Value), Action::Word(0), Action::Call(Function::SigAddSet, &[Arg::Scratch(0), Arg::Int(33)], Show::Value), Action::Errno, Action::Call(Function::SigAddSet, &[Arg::Scratch(0), Arg::Int(-1)], Show::Value), Action::Errno, Action::Word(0)], "0;0;0;0;0;-2147483648;4294967295;e22;4294967295;e22;-2147483648;")]),
    ("calls_advice", &[Step::Calls(&[Action::Call(Function::Mmap, &[Arg::Int(0), Arg::Int(8192), Arg::Int(3), Arg::Int(0x1002), Arg::Int(-1), Arg::Int(0)], Show::Keep(0)), Action::Call(Function::Madvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(1)], Show::Value), Action::Call(Function::Madvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(2)], Show::Value), Action::Call(Function::Madvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(3)], Show::Value), Action::Call(Function::Madvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(6)], Show::Value), Action::Call(Function::Madvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(7)], Show::Value), Action::Call(Function::Madvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(8)], Show::Value), Action::Call(Function::Madvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(9)], Show::Value), Action::Call(Function::Madvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(10)], Show::Value), Action::Call(Function::Madvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(11)], Show::Value), Action::Call(Function::Madvise, &[Arg::Past(0, 1), Arg::Int(100), Arg::Int(4)], Show::Value), Action::Call(Function::Madvise, &[Arg::Kept(0), Arg::Int(100), Arg::Int(4)], Show::Value), Action::Call(Function::Madvise, &[Arg::Kept(0), Arg::Int(16384), Arg::Int(4)], Show::Value)], "0;0;0;0;0;0;0;0;-1;e45;0;0;0;-1;e22;")]),
    ("calls_advice_zero", &[Step::Calls(&[Action::Call(Function::Mmap, &[Arg::Int(0), Arg::Int(8192), Arg::Int(3), Arg::Int(0x1002), Arg::Int(-1), Arg::Int(0)], Show::Keep(0)), Action::Poke(0, 7), Action::Call(Function::Madvise, &[Arg::Kept(0), Arg::Int(8192), Arg::Int(11)], Show::Value), Action::Peek(0), Action::Poke(0, 7), Action::Call(Function::Madvise, &[Arg::Kept(0), Arg::Int(100), Arg::Int(11)], Show::Value), Action::Peek(0), Action::Poke(0, 7), Action::Call(Function::Madvise, &[Arg::Past(0, 1), Arg::Int(100), Arg::Int(11)], Show::Value), Action::Peek(0)], "0;0;0;0;0;0;0;")]),
    ("calls_posix_advice", &[Step::Calls(&[Action::Call(Function::Mmap, &[Arg::Int(0), Arg::Int(8192), Arg::Int(3), Arg::Int(0x1002), Arg::Int(-1), Arg::Int(0)], Show::Keep(0)), Action::Call(Function::PosixMadvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(1)], Show::Value), Action::Call(Function::PosixMadvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(2)], Show::Value), Action::Call(Function::PosixMadvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(3)], Show::Value), Action::Call(Function::PosixMadvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(4)], Show::Value), Action::Call(Function::PosixMadvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(5)], Show::Value), Action::Call(Function::PosixMadvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(6)], Show::Value), Action::Call(Function::PosixMadvise, &[Arg::Kept(0), Arg::Int(4096), Arg::Int(7)], Show::Value), Action::Call(Function::PosixMadvise, &[Arg::Past(0, 1), Arg::Int(100), Arg::Int(0)], Show::Value)], "0;0;0;0;0;0;0;0;0;")]),
    ("calls_executable_size", &[Step::Calls(&[Action::Store(0, 0), Action::Call(Function::NsExecutablePath, &[Arg::Scratch(16), Arg::Scratch(0)], Show::Value), Action::Store(4, 400), Action::Call(Function::NsExecutablePath, &[Arg::Scratch(16), Arg::Scratch(4)], Show::Value), Action::Call(Function::Strlen, &[Arg::Scratch(16)], Show::Keep(0)), Action::Excess(0, 0)], "4294967295;0;0;1;")]),
    ("mutex_static", &[Step::Calls(&[Action::Store(0, 0x32AA_ABA7), Action::Store(8, 0), Action::Store(16, 0), Action::Store(24, 0), Action::Store(32, 0), Action::Store(40, 0), Action::Store(48, 0), Action::Store(56, 0), Action::Call(Function::MutexLock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexTryLock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexUnlock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexDestroy, &[Arg::Scratch(0)], Show::Value)], "0;16;0;0;")]),
    ("mutex_errorcheck", &[Step::Calls(&[Action::Call(Function::MutexAttrInit, &[Arg::Scratch(128)], Show::Value), Action::Call(Function::MutexAttrSetType, &[Arg::Scratch(128), Arg::Int(1)], Show::Value), Action::Call(Function::MutexInit, &[Arg::Scratch(0), Arg::Scratch(128)], Show::Value), Action::Call(Function::MutexLock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexLock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexTryLock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexUnlock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexUnlock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexDestroy, &[Arg::Scratch(0)], Show::Value)], "0;0;0;0;11;16;0;1;0;")]),
    ("mutex_recursive", &[Step::Calls(&[Action::Call(Function::MutexAttrInit, &[Arg::Scratch(128)], Show::Value), Action::Call(Function::MutexAttrSetType, &[Arg::Scratch(128), Arg::Int(2)], Show::Value), Action::Call(Function::MutexInit, &[Arg::Scratch(0), Arg::Scratch(128)], Show::Value), Action::Call(Function::MutexAttrDestroy, &[Arg::Scratch(128)], Show::Value), Action::Call(Function::MutexLock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexLock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexTryLock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexUnlock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexUnlock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexUnlock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexUnlock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexDestroy, &[Arg::Scratch(0)], Show::Value)], "0;0;0;0;0;0;0;0;0;0;1;0;")]),
    ("mutex_attributes", &[Step::Calls(&[Action::Call(Function::MutexAttrInit, &[Arg::Scratch(128)], Show::Value), Action::Call(Function::MutexAttrSetType, &[Arg::Scratch(128), Arg::Int(9)], Show::Value), Action::Call(Function::MutexAttrSetType, &[Arg::Scratch(128), Arg::Int(-1)], Show::Value), Action::Call(Function::MutexAttrDestroy, &[Arg::Scratch(128)], Show::Value), Action::Call(Function::MutexAttrSetType, &[Arg::Scratch(128), Arg::Int(1)], Show::Value), Action::Call(Function::MutexInit, &[Arg::Scratch(0), Arg::Scratch(128)], Show::Value), Action::Call(Function::MutexAttrInit, &[Arg::Scratch(128)], Show::Value), Action::Call(Function::MutexInit, &[Arg::Scratch(0), Arg::Scratch(128)], Show::Value), Action::Call(Function::MutexLock, &[Arg::Scratch(0)], Show::Value), Action::Call(Function::MutexUnlock, &[Arg::Scratch(0)], Show::Value)], "0;22;22;0;22;22;0;0;0;0;")]),
    ("mutex_threads", &[Step::Threads(Threading::Mutex(1))]),
    ("mutex_threads_normal", &[Step::Threads(Threading::Mutex(0))]),
    ("signal_old", &[Step::Signals(Signals::Old, "0;0;1,fffefeff,53;-1;e22;-1;e22;1,0,0;-1;e22;-1;e22;1,0,0;-1;e22;-1;e22;1,0,0;-1;e22;-1;e22;1,0,0;-1;e22;-1;e22;1,0,0;-1;e22;-1;e22;")]),
    ("signal_ignored", &[Step::Signals(Signals::Ignored, "0;0;0;-1;e22;")]),
    ("signal_handled", &[Step::Signals(Signals::Handled(Handled { mask: 0, flags: 0 }), "h30;m20000000;0;h30;m20000000;0;m0;0;1,0,0;")]),
    ("signal_handled_masked", &[Step::Signals(Signals::Handled(Handled { mask: 1 << 30, flags: 0 }), "h30;m60000000;0;h30;m60000000;0;m0;0;1,40000000,0;")]),
    ("signal_handled_nodefer", &[Step::Signals(Signals::Handled(Handled { mask: 1 << 30, flags: 0x10 }), "h30;m40000000;0;h30;m40000000;0;m0;0;1,40000000,10;")]),
    ("signal_again", &[Step::Signals(Signals::Again(Handled { mask: 0, flags: 0 }), "(30;0;)30;h30;m20000000;0;m0;")]),
    ("signal_again_nodefer", &[Step::Signals(Signals::Again(Handled { mask: 0, flags: 0x10 }), "(30;h30;m20000000;0;)30;0;m0;")]),
    ("signal_nested_other", &[Step::Signals(Signals::Nested(Handled { mask: 0, flags: 0 }, 31), "(30;(31;)31;0;)30;0;m0;")]),
    ("signal_nested_held", &[Step::Signals(Signals::Nested(Handled { mask: 1 << 30, flags: 0 }, 31), "(30;0;)30;(31;)31;0;m0;")]),
    ("signal_pending", &[Step::Signals(Signals::Pending, "0;o0;0;0;0;0;p60000000;h31;m60000000;h30;m20000000;0;o60000000;m0;0;o0;mfffefeff;0;offfefeff;-1;e22;offfefeff;")]),
    ("signal_reset", &[Step::Signals(Signals::Reset, "signal 30 6833303b6d32303030303030303b303b303b302c302c303b")]),
    ("signal_info", &[Step::Signals(Signals::Info, "0;o0;s30,30,0;c0,30;v0,0;u0,1,0;l0,1032;1;1;a1;d0;0;m4;")]),
    ("signal_stack", &[Step::Signals(Signals::Stack, "0;k0,0,4;-1;e12;-1;e22;0;0;k1,10000,0;yffffffffffffffd8,428,490,20;u0,0,10000;in0;0;k1,10000,1;wfab8;-1;e1;0;0;k1,10000,0;")]),
    ("signal_stack_disabled", &[Step::Signals(Signals::NoStack, "0;-1;e12;0;k1,10000,0;0;0;k1,10000,4;yffffffffffffffd8,420,488,18;u0,0,0;in0;0;k1,10000,4;wfffffffffffffac0;0;0;")]),
    ("fault_read", &[Step::Signals(Signals::Fault(Fault::Read(16), 11), "s11,11,0;c1,0;v0,0;u0,0,0;l0,1032;t14,4;f0,0;m400;r77,1234,63;m0;")]),
    ("fault_read_bus", &[Step::Signals(Signals::Fault(Fault::Read(16), 10), "signal 11")]),
    ("fault_write", &[Step::Signals(Signals::Fault(Fault::Write(0x10_0000_0000), 11), "s11,11,0;c1,0;v0,0;u0,0,0;l0,1032;t14,6;f0,0;m400;r77,1234,63;m0;")]),
    ("fault_write_code", &[Step::Signals(Signals::Fault(Fault::WriteCode, 10), "s10,10,0;c2,0;v0,0;u0,0,0;l0,1032;t14,7;f0,0;m200;r77,1234,63;m0;")]),
    ("fault_divide", &[Step::Signals(Signals::Fault(Fault::Divide, 8), "s8,8,0;c7,0;v0,0;u0,0,0;l0,1032;t0,0;f0,0;m80;r77,1234,63;m0;")]),
    ("fault_undefined", &[Step::Signals(Signals::Fault(Fault::Undefined, 4), "s4,4,0;c1,0;v0,0;u0,0,0;l0,1032;t6,0;f0,0;m8;r77,1234,63;m0;")]),
    ("fault_breakpoint", &[Step::Signals(Signals::Fault(Fault::Breakpoint, 5), "s5,5,0;c1,0;v0,0;u0,0,0;l0,1032;t3,0;f0,0;m10;r77,1234,63;m0;")]),
    ("fault_returns", &[Step::Signals(Signals::FaultReturns, "signal 11 6831313b")]),
    ("signal_threads", &[Step::Signals(Signals::ThreadMask(true), "0;o0;m2;0;o2;m6;0;0;0;m2;")]),
    ("signal_threads_process", &[Step::Signals(Signals::ThreadMask(false), "0;o0;m2;0;o2;m6;0;0;0;m6;")]),
    ("signal_pipe", &[Step::Signals(Signals::Pipe(Reader::Handled), "0;s13,13,0;c0,13;v0,0;u0,0,0;l0,1032;1;1;a1;d0;-1;e32;m4;")]),
    ("signal_pipe_ignored", &[Step::Signals(Signals::Pipe(Reader::Ignored), "0;-1;e32;m0;")]),
    ("signal_from_thread", &[Step::Signals(Signals::FromThread(false), "0;o0;0;t;h30;m20000000;0;0;0;m;")]),
    ("signal_from_thread_held", &[Step::Signals(Signals::FromThread(true), "0;o0;0;o20000000;0;t;0;0;0;m;")]),
    ("fault_frames", &[Step::Signals(Signals::Aligned, "g548,8,490;g547,8,48f;g546,8,48e;g545,8,48d;g544,8,48c;g543,8,48b;g542,8,48a;g541,8,489;g540,8,488;g54f,8,497;g54e,8,496;g54d,8,495;g54c,8,494;g54b,8,493;g54a,8,492;g549,8,491;")]),
    ("signal_child", &[Step::Signals(Signals::Child, "0;0;1,0,7b;0;1,0,2;")]),
    ("signal_values", &[Step::Calls(&[Action::Call(Function::Signal, &[Arg::Int(2), Arg::Int(1)], Show::Value), Action::Call(Function::Signal, &[Arg::Int(2), Arg::Int(0)], Show::Value), Action::Call(Function::Signal, &[Arg::Int(9), Arg::Int(1)], Show::Value), Action::Call(Function::Signal, &[Arg::Int(17), Arg::Int(0)], Show::Value), Action::Call(Function::Signal, &[Arg::Int(0), Arg::Int(1)], Show::Value), Action::Call(Function::Signal, &[Arg::Int(32), Arg::Int(1)], Show::Value), Action::Call(Function::Signal, &[Arg::Int(31), Arg::Int(1)], Show::Value)], "0;1;-1;e22;-1;e22;-1;e22;-1;e22;0;")]),
    ("calls_readdir_r", &[Step::Calls(&[Action::Call(Function::Mkdir, &[Arg::Text("/private/tmp/k"), Arg::Int(0o755)], Show::Value), Action::Call(Function::Open, &[Arg::Text("/private/tmp/k/a"), Arg::Int(0x201), Arg::Int(0o644)], Show::Keep(0)), Action::Call(Function::Close, &[Arg::Kept(0)], Show::Value), Action::Call(Function::Mkdir, &[Arg::Text("/private/tmp/k/sub"), Arg::Int(0o755)], Show::Value), Action::Call(Function::Symlink, &[Arg::Text("a"), Arg::Text("/private/tmp/k/link")], Show::Value), Action::Call(Function::Opendir, &[Arg::Text("/private/tmp/k")], Show::Keep(1)), Action::Call(Function::Dirfd, &[Arg::Kept(1)], Show::Value), Action::ReadEach(1), Action::Call(Function::ReaddirR, &[Arg::Kept(1), Arg::Scratch(0), Arg::Scratch(200)], Show::Value), Action::Word(200), Action::Call(Function::Closedir, &[Arg::Kept(1)], Show::Value), Action::Call(Function::Unlink, &[Arg::Text("/private/tmp/k/a")], Show::Value), Action::Call(Function::Unlink, &[Arg::Text("/private/tmp/k/link")], Show::Value), Action::Call(Function::Rmdir, &[Arg::Text("/private/tmp/k/sub")], Show::Value), Action::Call(Function::Rmdir, &[Arg::Text("/private/tmp/k")], Show::Value)], "0;0;0;0;0;0;3;32,1,4,.;32,2,4,..;32,1,8,a;32,3,4,sub;32,4,10,link;0;0;0;0;0;0;0;")]),
    ("calls_readdir", &[Step::Calls(&[Action::Call(Function::Mkdir, &[Arg::Text("/private/tmp/k"), Arg::Int(0o755)], Show::Value), Action::Call(Function::Open, &[Arg::Text("/private/tmp/k/a"), Arg::Int(0x201), Arg::Int(0o644)], Show::Keep(0)), Action::Call(Function::Close, &[Arg::Kept(0)], Show::Value), Action::Call(Function::Mkdir, &[Arg::Text("/private/tmp/k/sub"), Arg::Int(0o755)], Show::Value), Action::Call(Function::Symlink, &[Arg::Text("a"), Arg::Text("/private/tmp/k/link")], Show::Value), Action::Call(Function::Opendir, &[Arg::Text("/private/tmp/k")], Show::Keep(1)), Action::NextEach(1), Action::Call(Function::Readdir, &[Arg::Kept(1)], Show::Value), Action::Call(Function::Dirfd, &[Arg::Kept(1)], Show::Keep(3)), Action::Call(Function::Closedir, &[Arg::Kept(1)], Show::Value), Action::Call(Function::Close, &[Arg::Kept(3)], Show::Value), Action::Errno, Action::Call(Function::Unlink, &[Arg::Text("/private/tmp/k/a")], Show::Value), Action::Call(Function::Unlink, &[Arg::Text("/private/tmp/k/link")], Show::Value), Action::Call(Function::Rmdir, &[Arg::Text("/private/tmp/k/sub")], Show::Value), Action::Call(Function::Rmdir, &[Arg::Text("/private/tmp/k")], Show::Value)], "0;0;0;0;0;0;32,1,4,.;32,2,4,..;32,1,8,a;32,3,4,sub;32,4,10,link;0;0;0;-1;e9;e9;0;0;0;0;")]),
    ("calls_opendir_errors", &[Step::Calls(&[Action::Call(Function::Mkdir, &[Arg::Text("/private/tmp/k"), Arg::Int(0o755)], Show::Value), Action::Call(Function::Open, &[Arg::Text("/private/tmp/k/a"), Arg::Int(0x201), Arg::Int(0o644)], Show::Keep(0)), Action::Call(Function::Close, &[Arg::Kept(0)], Show::Value), Action::Call(Function::Mkdir, &[Arg::Text("/private/tmp/k/sub"), Arg::Int(0o755)], Show::Value), Action::Call(Function::Symlink, &[Arg::Text("a"), Arg::Text("/private/tmp/k/link")], Show::Value), Action::Call(Function::Mkdir, &[Arg::Text("/private/tmp/k"), Arg::Int(0o755)], Show::Value), Action::Errno, Action::Call(Function::Opendir, &[Arg::Text("/private/tmp/k/missing")], Show::Value), Action::Errno, Action::Call(Function::Opendir, &[Arg::Text("/private/tmp/k/a")], Show::Value), Action::Errno, Action::Call(Function::Opendir, &[Arg::Text("")], Show::Value), Action::Errno, Action::Call(Function::Unlink, &[Arg::Text("/private/tmp/k/a")], Show::Value), Action::Call(Function::Unlink, &[Arg::Text("/private/tmp/k/link")], Show::Value), Action::Call(Function::Rmdir, &[Arg::Text("/private/tmp/k/sub")], Show::Value), Action::Call(Function::Rmdir, &[Arg::Text("/private/tmp/k")], Show::Value)], "0;0;0;0;0;-1;e17;e17;0;e2;0;e20;0;e2;0;0;0;0;")]),
    ("calls_lstat", &[Step::Calls(&[Action::Call(Function::Mkdir, &[Arg::Text("/private/tmp/k"), Arg::Int(0o755)], Show::Value), Action::Call(Function::Open, &[Arg::Text("/private/tmp/k/a"), Arg::Int(0x201), Arg::Int(0o644)], Show::Keep(0)), Action::Call(Function::Close, &[Arg::Kept(0)], Show::Value), Action::Call(Function::Mkdir, &[Arg::Text("/private/tmp/k/sub"), Arg::Int(0o755)], Show::Value), Action::Call(Function::Symlink, &[Arg::Text("a"), Arg::Text("/private/tmp/k/link")], Show::Value), Action::Call(Function::Lstat, &[Arg::Text("/private/tmp/k/link"), Arg::Scratch(0)], Show::Value), Action::Word(4), Action::Word(96), Action::Call(Function::Stat64, &[Arg::Text("/private/tmp/k/link"), Arg::Scratch(0)], Show::Value), Action::Word(4), Action::Call(Function::Lstat, &[Arg::Text("/private/tmp/k/missing"), Arg::Scratch(0)], Show::Value), Action::Errno, Action::Call(Function::Unlink, &[Arg::Text("/private/tmp/k/a")], Show::Value), Action::Call(Function::Unlink, &[Arg::Text("/private/tmp/k/link")], Show::Value), Action::Call(Function::Rmdir, &[Arg::Text("/private/tmp/k/sub")], Show::Value), Action::Call(Function::Rmdir, &[Arg::Text("/private/tmp/k")], Show::Value)], "0;0;0;0;0;0;106989;1;0;98724;-1;e2;e2;0;0;0;0;")]),
    ("calls_getcwd", &[Step::Calls(&[Action::Call(Function::Chdir, &[Arg::Text("/")], Show::Value), Action::Call(Function::Getcwd, &[Arg::Scratch(0), Arg::Int(2)], Show::Keep(0)), Action::Text(0), Action::Call(Function::Getcwd, &[Arg::Scratch(0), Arg::Int(1)], Show::Value), Action::Errno, Action::Call(Function::Getcwd, &[Arg::Scratch(0), Arg::Int(0)], Show::Value), Action::Errno, Action::Call(Function::Getcwd, &[Arg::Int(0), Arg::Int(0)], Show::Keep(1)), Action::Call(Function::Strlen, &[Arg::Kept(1)], Show::Value)], "0;0;/;0;e34;0;e22;0;1;")]),
    ("calls_uname", &[Step::Calls(&[Action::Call(Function::Malloc, &[Arg::Int(1280)], Show::Keep(0)), Action::Call(Function::Uname, &[Arg::Kept(0)], Show::Value), Action::Field(0, 0), Action::Field(0, 2), Action::Field(0, 3), Action::Field(0, 4)], "0;0;Darwin;25.6.0;Darwin Kernel Version 25.6.0: Mon Oct 12 00:33:09 PDT 2026; root:xnu-12377.161.15.701.48~2/RELEASE_X86_64;x86_64;")]),
    ("calls_gethostname", &[Step::Calls(&[Action::Call(Function::Gethostname, &[Arg::Scratch(0), Arg::Int(256)], Show::Value), Action::Store(0, -1), Action::Call(Function::Gethostname, &[Arg::Scratch(0), Arg::Int(1)], Show::Value), Action::Byte(0), Action::Call(Function::Gethostname, &[Arg::Scratch(0), Arg::Int(0)], Show::Value)], "0;0;0;0;")]),
    ("calls_ioctl_exec", &[Step::Calls(&[Action::Call(Function::Dup, &[Arg::Int(1)], Show::Keep(0)), Action::Call(Function::Ioctl, &[Arg::Kept(0), Arg::Int(536897025)], Show::Value), Action::Call(Function::Fcntl, &[Arg::Kept(0), Arg::Int(1)], Show::Value), Action::Call(Function::Ioctl, &[Arg::Kept(0), Arg::Int(536897026)], Show::Value), Action::Call(Function::Fcntl, &[Arg::Kept(0), Arg::Int(1)], Show::Value), Action::Call(Function::Close, &[Arg::Kept(0)], Show::Value), Action::Call(Function::Ioctl, &[Arg::Kept(0), Arg::Int(536897025)], Show::Value), Action::Errno], "0;0;1;0;0;0;-1;e9;e9;")]),
    ("calls_set_ids", &[Step::Calls(&[Action::Call(Function::Getuid, &[], Show::Keep(0)), Action::Call(Function::Setuid, &[Arg::Kept(0)], Show::Value), Action::Call(Function::Setuid, &[Arg::Int(0)], Show::Value), Action::Errno, Action::Call(Function::Setgid, &[Arg::Int(20)], Show::Value), Action::Call(Function::Setgid, &[Arg::Int(0)], Show::Value), Action::Errno, Action::Call(Function::Setgroups, &[Arg::Int(0), Arg::Int(0)], Show::Value), Action::Errno, Action::Call(Function::Setpgid, &[Arg::Int(0), Arg::Int(0)], Show::Value), Action::Call(Function::Setpgid, &[Arg::Int(99999), Arg::Int(0)], Show::Value), Action::Errno], "0;0;-1;e1;e1;0;-1;e1;e1;-1;e1;e1;0;-1;e3;e3;")]),
    ("calls_images", &[Step::Calls(&[Action::Call(Function::ImageCount, &[], Show::Keep(0)), Action::NonZero(0), Action::Call(Function::ImageHeader, &[Arg::Int(0)], Show::Keep(1)), Action::Int(1), Action::Call(Function::ImageHeader, &[Arg::Int(99999)], Show::Value), Action::Call(Function::ImageName, &[Arg::Int(99999)], Show::Value), Action::Call(Function::ImageSlide, &[Arg::Int(99999)], Show::Value), Action::Call(Function::ImageName, &[Arg::Int(0)], Show::Keep(2)), Action::Call(Function::Malloc, &[Arg::Int(1024)], Show::Keep(3)), Action::Store(0, 1024), Action::Call(Function::NsExecutablePath, &[Arg::Kept(3), Arg::Scratch(0)], Show::Value), Action::Call(Function::Strcmp, &[Arg::Kept(2), Arg::Kept(3)], Show::Value)], "0;1;0;-17958193;0;0;0;0;0;0;0;")]),
    ("calls_dlsym", &[Step::Calls(&[Action::Call(Function::Dlsym, &[Arg::Int(-2), Arg::Text("strlen")], Show::Keep(0)), Action::NonZero(0)], "0;1;")]),
    ("calls_sysctl_dump_a", &[Step::Calls(&[Action::Call(Function::Getpid, &[], Show::Keep(0)), Action::Call(Function::Malloc, &[Arg::Int(648)], Show::Keep(1)), Action::Store(0, 0x000E_0000_0001), Action::Store(8, 1), Action::Put(12, 0), Action::Store(24, 648), Action::Call(Function::Sysctl, &[Arg::Scratch(0), Arg::Int(4), Arg::Kept(1), Arg::Scratch(24), Arg::Int(0), Arg::Int(0)], Show::Value), Action::Word(24), Action::Long(1, 0), Action::Long(1, 8), Action::Long(1, 16), Action::Long(1, 24), Action::Long(1, 32), Action::Long(1, 40), Action::Long(1, 48), Action::Long(1, 56), Action::Long(1, 64), Action::Long(1, 72), Action::Long(1, 80), Action::Long(1, 88), Action::Long(1, 96), Action::Long(1, 104), Action::Long(1, 112), Action::Long(1, 120), Action::Long(1, 128), Action::Long(1, 136), Action::Long(1, 144), Action::Long(1, 152), Action::Long(1, 160), Action::Long(1, 168), Action::Long(1, 176), Action::Long(1, 184), Action::Long(1, 192), Action::Long(1, 200), Action::Long(1, 208), Action::Long(1, 216), Action::Long(1, 224), Action::Long(1, 232), Action::Long(1, 240), Action::Long(1, 248), Action::Long(1, 256), Action::Long(1, 264), Action::Long(1, 272), Action::Long(1, 280), Action::Long(1, 288), Action::Long(1, 296), Action::Long(1, 304), Action::Long(1, 312), Action::Long(1, 320)], "")]),
    ("calls_sysctl_dump_b", &[Step::Calls(&[Action::Call(Function::Getpid, &[], Show::Keep(0)), Action::Call(Function::Malloc, &[Arg::Int(648)], Show::Keep(1)), Action::Store(0, 0x000E_0000_0001), Action::Store(8, 1), Action::Put(12, 0), Action::Store(24, 648), Action::Call(Function::Sysctl, &[Arg::Scratch(0), Arg::Int(4), Arg::Kept(1), Arg::Scratch(24), Arg::Int(0), Arg::Int(0)], Show::Value), Action::Word(24), Action::Long(1, 328), Action::Long(1, 336), Action::Long(1, 344), Action::Long(1, 352), Action::Long(1, 360), Action::Long(1, 368), Action::Long(1, 376), Action::Long(1, 384), Action::Long(1, 392), Action::Long(1, 400), Action::Long(1, 408), Action::Long(1, 416), Action::Long(1, 424), Action::Long(1, 432), Action::Long(1, 440), Action::Long(1, 448), Action::Long(1, 456), Action::Long(1, 464), Action::Long(1, 472), Action::Long(1, 480), Action::Long(1, 488), Action::Long(1, 496), Action::Long(1, 504), Action::Long(1, 512), Action::Long(1, 520), Action::Long(1, 528), Action::Long(1, 536), Action::Long(1, 544), Action::Long(1, 552), Action::Long(1, 560), Action::Long(1, 568), Action::Long(1, 576), Action::Long(1, 584), Action::Long(1, 592), Action::Long(1, 600), Action::Long(1, 608), Action::Long(1, 616), Action::Long(1, 624), Action::Long(1, 632), Action::Long(1, 640)], "")]),
    ("calls_sysctl_sizes", &[Step::Calls(&[Action::Call(Function::Getpid, &[], Show::Keep(0)), Action::Call(Function::Malloc, &[Arg::Int(1296)], Show::Keep(1)), Action::Store(0, 0x000E_0000_0001), Action::Store(8, 1), Action::Put(12, 0), Action::Store(24, 0), Action::Call(Function::Sysctl, &[Arg::Scratch(0), Arg::Int(4), Arg::Int(0), Arg::Scratch(24), Arg::Int(0), Arg::Int(0)], Show::Value), Action::Word(24), Action::Store(24, 100), Action::Call(Function::Sysctl, &[Arg::Scratch(0), Arg::Int(4), Arg::Kept(1), Arg::Scratch(24), Arg::Int(0), Arg::Int(0)], Show::Value), Action::Word(24), Action::Store(24, 1296), Action::Call(Function::Sysctl, &[Arg::Scratch(0), Arg::Int(4), Arg::Kept(1), Arg::Scratch(24), Arg::Int(0), Arg::Int(0)], Show::Value), Action::Word(24), Action::Store(12, 99999), Action::Store(24, 648), Action::Call(Function::Sysctl, &[Arg::Scratch(0), Arg::Int(4), Arg::Kept(1), Arg::Scratch(24), Arg::Int(0), Arg::Int(0)], Show::Value), Action::Word(24)], "")]),
    ("calls_passwd_root", &[Step::Calls(&[Action::Call(Function::Malloc, &[Arg::Int(1024)], Show::Keep(0)), Action::Call(Function::Malloc, &[Arg::Int(72)], Show::Keep(1)), Action::Store(32, 1), Action::Call(Function::GetpwuidR, &[Arg::Int(0), Arg::Kept(1), Arg::Kept(0), Arg::Int(1024), Arg::Scratch(32)], Show::Value), Action::Word(32), Action::Pointed(1, 0), Action::Pointed(1, 8), Action::Long(1, 16), Action::Long(1, 24), Action::Pointed(1, 32), Action::Pointed(1, 40), Action::Pointed(1, 48), Action::Pointed(1, 56), Action::Long(1, 64)], "")]),
    ("calls_passwd_small", &[Step::Calls(&[Action::Call(Function::Malloc, &[Arg::Int(1024)], Show::Keep(0)), Action::Call(Function::Malloc, &[Arg::Int(72)], Show::Keep(1)), Action::Store(32, 1), Action::Call(Function::GetpwuidR, &[Arg::Int(0), Arg::Kept(1), Arg::Kept(0), Arg::Int(0), Arg::Scratch(32)], Show::Value), Action::Word(32), Action::Store(32, 1), Action::Call(Function::GetpwuidR, &[Arg::Int(0), Arg::Kept(1), Arg::Kept(0), Arg::Int(32), Arg::Scratch(32)], Show::Value), Action::Word(32), Action::Store(32, 1), Action::Call(Function::GetpwuidR, &[Arg::Int(0), Arg::Kept(1), Arg::Kept(0), Arg::Int(48), Arg::Scratch(32)], Show::Value), Action::Word(32), Action::Store(32, 1), Action::Call(Function::GetpwuidR, &[Arg::Int(0), Arg::Kept(1), Arg::Kept(0), Arg::Int(56), Arg::Scratch(32)], Show::Value), Action::Word(32), Action::Store(32, 1), Action::Call(Function::GetpwuidR, &[Arg::Int(0), Arg::Kept(1), Arg::Kept(0), Arg::Int(64), Arg::Scratch(32)], Show::Value), Action::Word(32), Action::Store(32, 1), Action::Call(Function::GetpwuidR, &[Arg::Int(0), Arg::Kept(1), Arg::Kept(0), Arg::Int(72), Arg::Scratch(32)], Show::Value), Action::Word(32), Action::Store(32, 1), Action::Call(Function::GetpwuidR, &[Arg::Int(0), Arg::Kept(1), Arg::Kept(0), Arg::Int(80), Arg::Scratch(32)], Show::Value), Action::Word(32), Action::Store(32, 1), Action::Call(Function::GetpwuidR, &[Arg::Int(0), Arg::Kept(1), Arg::Kept(0), Arg::Int(88), Arg::Scratch(32)], Show::Value), Action::Word(32)], "")]),
    ("calls_passwd_none", &[Step::Calls(&[Action::Call(Function::Malloc, &[Arg::Int(1024)], Show::Keep(0)), Action::Call(Function::Malloc, &[Arg::Int(72)], Show::Keep(1)), Action::Store(32, 1), Action::Call(Function::GetpwuidR, &[Arg::Int(99999), Arg::Kept(1), Arg::Kept(0), Arg::Int(1024), Arg::Scratch(32)], Show::Value), Action::Word(32), Action::Call(Function::Getuid, &[], Show::Keep(2)), Action::Call(Function::GetpwuidR, &[Arg::Kept(2), Arg::Kept(1), Arg::Kept(0), Arg::Int(1024), Arg::Scratch(32)], Show::Value), Action::Pointed(1, 8), Action::Pointed(1, 32), Action::Pointed(1, 56), Action::Long(1, 64)], "")]),
];

/// The code of a `main`, built at its place in the file.
#[derive(Default)]
struct Code(Vec<u8>);

impl Code {
    fn put(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }

    /// An instruction that names a slot relative to the next instruction: `before`, the
    /// distance, `after`.
    fn slot(&mut self, before: &[u8], slot: u32, after: &[u8]) {
        self.put(before);
        let next = CODE.saturating_add(long(self.0.len())).saturating_add(4).saturating_add(long(after.len()));
        let target = SLOTS.saturating_add(u64::from(slot).saturating_mul(8));
        let [a, b, c, d, ..] = target.saturating_sub(next).to_le_bytes();
        self.put(&[a, b, c, d]);
        self.put(after);
    }

    /// call [rip + the slot of a function]
    fn call(&mut self, function: Function) {
        let at = (0_u32..).zip(FUNCTIONS).find(|(_, (known, _))| *known == function).map_or(MISSING_SLOT, |(at, _)| at);
        self.slot(&[0xFF, 0x15], at, &[]);
    }

    /// mov edi, value
    /// r15 = fdopen of the stream's file, opened with these flags and moved to this position
    fn adopt(&mut self, flags: Option<u8>, at: u8, mode: &str) {
        let fd = match flags {
            Some(flags) => {
                self.text(0x3D, STREAM);
                self.put(&[0xBE, flags, 0, 0, 0]); // mov esi, flags
                self.call(Function::Open);
                if at > 0 {
                    self.edi(3);
                    self.put(&[0xBE, at, 0, 0, 0, 0x31, 0xD2]); // mov esi, at; xor edx, edx: SEEK_SET
                    self.call(Function::Lseek);
                }
                3
            }
            None => 9,
        };
        self.edi(fd);
        self.text(0x35, mode.as_bytes());
        self.call(Function::Fdopen);
        self.put(&[0x49, 0x89, 0xC7]); // mov r15, rax
    }

    fn edi(&mut self, value: u8) {
        self.put(&[0xBF, value, 0, 0, 0]);
    }

    /// write(edi, the text)
    fn write_text(&mut self) {
        self.slot(&[0x48, 0x8B, 0x35], TEXT_SLOT, &[]); // mov rsi, [the text's slot]
        self.put(&[0xBA, 3, 0, 0, 0]); // mov edx, 3
        self.call(Function::Write);
    }

    /// write(1, rax, count)
    fn write_at_rax(&mut self, count: u8) {
        self.put(&[0x48, 0x89, 0xC6]); // mov rsi, rax
        self.edi(1);
        self.put(&[0xBA, count, 0, 0, 0]);
        self.call(Function::Write);
    }

    /// lea of a register at `text` (with its 0), which lies behind a jump over it. `register` is
    /// the ModRM byte of `lea r64, [rip+2]` (0x3D rdi, 0x35 rsi, 0x15 rdx).
    fn text(&mut self, register: u8, text: &[u8]) {
        let [skip, ..] = text.len().saturating_add(1).to_le_bytes();
        self.put(&[0x48, 0x8D, register, 2, 0, 0, 0, 0xEB, skip]);
        self.put(text);
        self.put(&[0]);
    }

    /// mov the register (0x3D rdi, 0x35 rsi, 0x0D rcx), [the FILE * that a slot names]
    fn stream(&mut self, register: u8, which: Function) {
        let at = (0_u32..).zip(FUNCTIONS).find(|(_, (known, _))| *known == which).map_or(MISSING_SLOT, |(at, _)| at);
        self.slot(&[0x48, 0x8B, 0x05], at, &[]); // mov rax, [the slot]
        self.put(&[0x48, 0x8B, register & 0x38]); // mov register, [rax]
    }

    /// mov rdi, value
    fn rdi(&mut self, value: u64) {
        self.put(&[0x48, 0xBF]);
        self.put(&value.to_le_bytes());
    }

    /// mov rsi, value
    fn rsi(&mut self, value: u64) {
        self.put(&[0x48, 0xBE]);
        self.put(&value.to_le_bytes());
    }

    /// The formats into a buffer of 64 bytes on the stack, whose first 8 bytes are '.' before
    /// the call, and are written after it.
    fn formatted(&mut self, size: Option<u32>) {
        self.put(&[0x48, 0x83, 0xEC, 0x40]); // sub rsp, 64
        self.put(&[0x48, 0xB8]); // mov rax, "........"
        self.put(b"........");
        self.put(&[0x48, 0x89, 0x04, 0x24]); // mov [rsp], rax
        self.put(&[0x48, 0x89, 0xE7]); // mov rdi, rsp
        let function = match size {
            Some(size) => {
                self.put(&[0xBE]); // mov esi, size
                self.put(&size.to_le_bytes());
                self.text(0x15, b"n=%d");
                self.put(&[0xB9, 0x39, 0x30, 0, 0]); // mov ecx, 12345
                Function::Snprintf
            }
            None => {
                self.text(0x35, b"n=%d");
                self.put(&[0xBA, 0x39, 0x30, 0, 0]); // mov edx, 12345
                Function::Sprintf
            }
        };
        self.put(&[0x31, 0xC0]); // xor eax, eax
        self.call(function);
        self.take();
        self.edi(1);
        self.put(&[0x48, 0x89, 0xE6, 0xBA, 8, 0, 0, 0]); // mov rsi, rsp; mov edx, 8
        self.call(Function::Write);
        self.put(&[0x48, 0x83, 0xC4, 0x40]); // add rsp, 64
    }

    /// Converts `text` (in `base`, with an end pointer) with errno 99 before, and printfs
    /// by `format` what came back, how far the end is (with a base) and errno.
    fn converted(&mut self, function: Function, text: &str, base: Option<u32>, format: &[u8]) {
        self.put(&[0x48, 0x83, 0xEC, 0x10]); // sub rsp, 16
        self.call(Function::Error);
        self.put(&[0xC7, 0x00, 99, 0, 0, 0]); // mov dword [rax], 99
        self.text(0x3D, text.as_bytes());
        self.put(&[0x48, 0x89, 0xFD]); // mov rbp, rdi
        if let Some(base) = base {
            self.put(&[0x48, 0x89, 0xE6, 0xBA]); // mov rsi, rsp; mov edx, base
            self.put(&base.to_le_bytes());
        }
        self.call(function);
        self.put(&[0x48, 0x89, 0x44, 0x24, 0x08]); // mov [rsp+8], rax
        self.call(Function::Error);
        if base.is_some() {
            // mov ecx, [rax]; mov rdx, [rsp]; sub rdx, rbp
            self.put(&[0x8B, 0x08, 0x48, 0x8B, 0x14, 0x24, 0x48, 0x29, 0xEA]);
        } else {
            self.put(&[0x8B, 0x10]); // mov edx, [rax]
        }
        self.put(&[0x48, 0x8B, 0x74, 0x24, 0x08]); // mov rsi, [rsp+8]
        self.text(0x3D, format);
        self.put(&[0x31, 0xC0]); // xor eax, eax
        self.call(Function::Printf);
        self.put(&[0x48, 0x83, 0xC4, 0x10]); // add rsp, 16
    }

    /// add atexit(a function that puts `name` and then does `after`); the function lies
    /// behind a jump over it.
    fn later(&mut self, name: &str, after: After) {
        let mut body = Code(Vec::new());
        // (the place where the body will be, so that its slots are right)
        let start = self.0.len().saturating_add(5);
        body.0.resize(start, 0);
        body.put(&[0x48, 0x83, 0xEC, 0x08]); // sub rsp, 8
        body.text(0x3D, name.as_bytes());
        body.call(Function::Puts);
        match after {
            After::Return => {}
            After::Exit(status) => {
                body.edi(status);
                body.call(Function::Exit);
            }
            After::Quit(status) => {
                body.edi(status);
                body.call(Function::ExitNow);
            }
            After::Register => body.later("inner", After::Return),
        }
        body.put(&[0x48, 0x83, 0xC4, 0x08, 0xC3]); // add rsp, 8; ret
        let function = body.0.split_off(start);
        self.put(&[0xE9]); // jmp past the function
        self.put(&u32::try_from(function.len()).unwrap_or(u32::MAX).to_le_bytes());
        self.put(&function);
        // lea rdi, [rip - the function and this instruction]
        self.put(&[0x48, 0x8D, 0x3D]);
        let back = u32::try_from(function.len().saturating_add(7)).unwrap_or(u32::MAX);
        self.put(&back.wrapping_neg().to_le_bytes());
        self.call(Function::Atexit);
        self.take();
    }

    /// printf whether RAX is not null
    fn shown_whether_given(&mut self) {
        self.put(&[0x31, 0xC9, 0x48, 0x85, 0xC0, 0x0F, 0x95, 0xC1, 0x89, 0xCE]); // xor ecx, ecx; test rax, rax; setne cl; mov esi, ecx
        self.show(b"%d;");
    }

    /// printf what a function gave in EAX
    fn shown_int(&mut self) {
        self.put(&[0x48, 0x63, 0xF0]); // movsxd rsi, eax
        self.show(b"%ld;");
    }

    /// Twice pthread_once of a control on the stack, with a function that lies behind a jump.
    fn once(&mut self) {
        let mut body = Code(Vec::new());
        // (the place where the body will be, so that its slots are right)
        let start = self.0.len().saturating_add(5);
        body.0.resize(start, 0);
        body.put(&[0x48, 0x83, 0xEC, 0x08]); // sub rsp, 8
        body.text(0x3D, b"init");
        body.call(Function::Puts);
        body.put(&[0x48, 0x83, 0xC4, 0x08, 0xC3]); // add rsp, 8; ret
        let function = body.0.split_off(start);
        self.put(&[0xE9]); // jmp past the function
        self.put(&u32::try_from(function.len()).unwrap_or(u32::MAX).to_le_bytes());
        let begins = self.0.len();
        self.put(&function);
        // sub rsp, 16; mov qword [rsp], PTHREAD_ONCE_INIT's signature; mov qword [rsp+8], 0
        self.put(&[0x48, 0x83, 0xEC, 0x10, 0x48, 0xC7, 0x04, 0x24, 0xBA, 0xBC, 0xB1, 0x30, 0x48, 0xC7, 0x44, 0x24, 0x08, 0, 0, 0, 0]);
        for _ in 0..2 {
            self.put(&[0x48, 0x89, 0xE7, 0x48, 0x8D, 0x35]); // mov rdi, rsp; lea rsi, [rip - back]
            let back = u32::try_from(self.0.len().saturating_add(4).saturating_sub(begins)).unwrap_or(u32::MAX);
            self.put(&back.wrapping_neg().to_le_bytes());
            self.call(Function::PthreadOnce);
            self.shown_int();
        }
        self.put(&[0x48, 0x83, 0xC4, 0x10]); // add rsp, 16
    }

    /// pthread_getspecific of the key at `[rsp + at]`
    fn value_of_key(&mut self, at: u8) {
        self.put(&[0x48, 0x8B, 0x7C, 0x24, at]); // mov rdi, [rsp + at]
        self.call(Function::GetSpecific);
        self.put(&[0x48, 0x89, 0xC6]); // mov rsi, rax
        self.show(b"%lx;");
    }

    /// pthread_setspecific of the key at `[rsp + at]`
    fn set_key(&mut self, at: u8, value: u8) {
        self.put(&[0x48, 0x8B, 0x7C, 0x24, at, 0xBE, value, 0, 0, 0]); // mov rdi, [rsp + at]; mov esi, value
        self.call(Function::SetSpecific);
        self.shown_int();
    }

    fn keys(&mut self) {
        self.put(&[0x48, 0x83, 0xEC, 0x10]); // sub rsp, 16
        for at in [0, 8] {
            self.put(&[0x48, 0x8D, 0x7C, 0x24, at, 0x31, 0xF6]); // lea rdi, [rsp + at]; xor esi, esi
            self.call(Function::KeyCreate);
            self.shown_int();
        }
        // xor eax, eax; mov rcx, [rsp]; cmp rcx, [rsp+8]; setne al; mov esi, eax
        self.put(&[0x31, 0xC0, 0x48, 0x8B, 0x0C, 0x24, 0x48, 0x3B, 0x4C, 0x24, 0x08, 0x0F, 0x95, 0xC0, 0x89, 0xC6]);
        self.show(b"%d;");
        self.value_of_key(0);
        self.set_key(0, 5);
        self.set_key(8, 7);
        self.value_of_key(0);
        self.value_of_key(8);
        self.put(&[0xBF, 0xA0, 0x86, 0x01, 0, 0xBE, 1, 0, 0, 0]); // mov edi, 100000; mov esi, 1
        self.call(Function::SetSpecific);
        self.shown_int();
        self.put(&[0x48, 0x83, 0xC4, 0x10]); // add rsp, 16
    }

    fn all_keys(&mut self) {
        self.put(&[0x48, 0x83, 0xEC, 0x10, 0x31, 0xED]); // sub rsp, 16; xor ebp, ebp
        let top = self.0.len();
        self.put(&[0x48, 0x89, 0xE7, 0x31, 0xF6]); // mov rdi, rsp; xor esi, esi
        self.call(Function::KeyCreate);
        // test eax, eax; jne out; inc ebp; cmp ebp, 10000; jae out; jmp top
        self.put(&[0x85, 0xC0, 0x75, 0x0C, 0xFF, 0xC5, 0x81, 0xFD, 0x10, 0x27, 0, 0, 0x73, 0x02, 0xEB, 0]);
        let back = top.wrapping_sub(self.0.len()).to_le_bytes();
        if let (Some(last), [low, ..]) = (self.0.last_mut(), back) {
            *last = low;
        }
        self.put(&[0x89, 0x44, 0x24, 0x08, 0x89, 0xEE]); // out: mov [rsp+8], eax; mov esi, ebp
        self.show(b"%d,");
        self.put(&[0x8B, 0x74, 0x24, 0x08]); // mov esi, [rsp+8]
        self.show(b"%d;");
        self.put(&[0x48, 0x83, 0xC4, 0x10]); // add rsp, 16
    }

    fn sizes(&mut self) {
        self.put(&[0x48, 0x81, 0xEC, 0xA0, 0, 0, 0]); // sub rsp, 160
        self.text(0x3D, STREAM);
        self.put(&[0x48, 0x89, 0xE6]); // mov rsi, rsp
        self.call(Function::Stat64);
        self.shown_int();
        self.put(&[0x48, 0x8B, 0x74, 0x24, 0x60]); // mov rsi, [rsp + 96]: st_size
        self.show(b"%ld;");
        self.text(0x3D, STREAM);
        self.put(&[0x31, 0xF6]); // xor esi, esi: O_RDONLY
        self.call(Function::Open);
        self.put(&[0x89, 0xC7, 0x48, 0x89, 0xE6]); // mov edi, eax; mov rsi, rsp
        self.put(&[0x48, 0xC7, 0x44, 0x24, 0x60, 0, 0, 0, 0]); // mov qword [rsp + 96], 0
        self.call(Function::Fstat64);
        self.shown_int();
        self.put(&[0x48, 0x8B, 0x74, 0x24, 0x60]);
        self.show(b"%ld;");
        self.put(&[0x48, 0x81, 0xC4, 0xA0, 0, 0, 0]); // add rsp, 160
    }

    /// printf 1 when the flags say so (the condition of SETcc), 0 when not
    fn shown_condition(&mut self, set: u8) {
        self.put(&[0x0F, set, 0xC1, 0x0F, 0xB6, 0xF1]); // setcc cl; movzx esi, cl
        self.show(b"%d,");
    }

    fn clocks(&mut self) {
        // sub rsp, 208: time's seconds at [rsp], the timeval at [rsp+16], the zone at [rsp+32],
        // the stat of the file at [rsp+48]
        self.put(&[0x48, 0x81, 0xEC, 0xD0, 0, 0, 0]);
        self.text(0x3D, STREAM);
        self.put(&[0x48, 0x8D, 0x74, 0x24, 0x30]); // lea rsi, [rsp+48]
        self.call(Function::Stat64);
        self.put(&[0x48, 0x89, 0xE7]); // mov rdi, rsp
        self.call(Function::Time);
        self.put(&[0x48, 0x3B, 0x04, 0x24]); // cmp rax, [rsp]
        self.shown_condition(0x94); // sete
        // mov rax, [rsp]; sub rax, [rsp+96] (st_mtime); cmp rax, 2
        self.put(&[0x48, 0x8B, 0x04, 0x24, 0x48, 0x2B, 0x44, 0x24, 0x60, 0x48, 0x83, 0xF8, 0x02]);
        self.shown_condition(0x96); // setbe
        self.put(&[0x48, 0xC7, 0x44, 0x24, 0x20, 0xFF, 0xFF, 0xFF, 0xFF]); // mov qword [rsp+32], -1
        self.put(&[0x48, 0x8D, 0x7C, 0x24, 0x10, 0x48, 0x8D, 0x74, 0x24, 0x20]); // lea rdi, [rsp+16]; lea rsi, [rsp+32]
        self.call(Function::Gettimeofday);
        self.shown_int();
        // mov rax, [rsp+16]; sub rax, [rsp]; cmp rax, 2
        self.put(&[0x48, 0x8B, 0x44, 0x24, 0x10, 0x48, 0x2B, 0x04, 0x24, 0x48, 0x83, 0xF8, 0x02]);
        self.shown_condition(0x96); // setbe
        self.put(&[0x81, 0x7C, 0x24, 0x18]); // cmp dword [rsp+24], 1000000
        self.put(&1_000_000_u32.to_le_bytes());
        self.shown_condition(0x92); // setb
        self.put(&[0x48, 0x8B, 0x74, 0x24, 0x20]); // mov rsi, [rsp+32]
        self.show(b"%lx;");
        self.put(&[0x48, 0x81, 0xC4, 0xD0, 0, 0, 0]); // add rsp, 208
    }

    /// mov rax, the address of _DefaultRuneLocale
    fn rune_locale(&mut self) {
        let at = (0_u32..).zip(FUNCTIONS).find(|(_, (known, _))| *known == Function::RuneLocale).map_or(MISSING_SLOT, |(at, _)| at);
        self.slot(&[0x48, 0x8B, 0x05], at, &[]); // mov rax, [the slot]
    }

    /// printf of the magic (8 bytes), the encoding (a string) and the invalid rune
    fn rune_head(&mut self) {
        self.rune_locale();
        self.put(&[0x48, 0x89, 0xC6]); // mov rsi, rax
        self.show(b"%.8s,");
        self.rune_locale();
        self.put(&[0x48, 0x8D, 0x70, 0x08]); // lea rsi, [rax+8]
        self.show(b"%.32s,");
        self.rune_locale();
        self.put(&[0x8B, 0x70, 0x38]); // mov esi, [rax+56]
        self.show(b"%x;");
    }

    /// printf of the 256 words at `from` of _DefaultRuneLocale
    fn rune_words(&mut self, from: u32) {
        self.put(&[0x31, 0xED]); // xor ebp, ebp
        let top = self.0.len();
        self.rune_locale();
        self.put(&[0x8B, 0xB4, 0xA8]); // mov esi, [rax + rbp * 4 + from]
        self.put(&from.to_le_bytes());
        self.show(b"%x,");
        self.put(&[0xFF, 0xC5, 0x81, 0xFD, 0, 1, 0, 0, 0x72, 0]); // inc ebp; cmp ebp, 256; jb top
        let back = top.wrapping_sub(self.0.len()).to_le_bytes();
        if let (Some(last), [low, ..]) = (self.0.last_mut(), back) {
            *last = low;
        }
    }

    /// sub rsp, 256: the time at [rsp], the struct tm at [rsp+8], a buffer at [rsp+64]
    fn calendar_room(&mut self) {
        self.put(&[0x48, 0x81, 0xEC, 0, 1, 0, 0]);
    }

    /// mov rax, time; mov [rsp], rax; gmtime_r (or localtime_r) of them into [rsp+8]
    fn fields_of(&mut self, time: i64, local: bool) {
        self.put(&[0x48, 0xB8]);
        self.put(&time.to_le_bytes());
        self.put(&[0x48, 0x89, 0x04, 0x24, 0x48, 0x89, 0xE7, 0x48, 0x8D, 0x74, 0x24, 0x08]); // mov [rsp], rax; mov rdi, rsp; lea rsi, [rsp+8]
        self.call(if local { Function::Localtime } else { Function::Gmtime });
    }

    /// printf of the int at [rsp+at]
    fn shown_word(&mut self, at: u8) {
        self.put(&[0x48, 0x63, 0x74, 0x24, at]); // movsxd rsi, dword [rsp+at]
        self.show(b"%ld,");
    }

    /// The frame of calendar_room: the text's address at [rsp], the struct tm at [rsp+8]
    fn parsed(&mut self, input: &str, format: &str) {
        self.calendar_room();
        // lea rdi, [rsp+8]; mov rax, 0x01..01; mov ecx, 7; rep stosq
        self.put(&[0x48, 0x8D, 0x7C, 0x24, 0x08, 0x48, 0xB8, 1, 1, 1, 1, 1, 1, 1, 1, 0xB9, 7, 0, 0, 0, 0xF3, 0x48, 0xAB]);
        self.text(0x3D, input.as_bytes());
        self.put(&[0x48, 0x89, 0x3C, 0x24]); // mov [rsp], rdi
        self.text(0x35, format.as_bytes());
        self.put(&[0x48, 0x8D, 0x54, 0x24, 0x08]); // lea rdx, [rsp+8]
        self.call(Function::Strptime);
        // mov rsi, -1; test rax, rax; jz +7; mov rsi, rax; sub rsi, [rsp]
        self.put(&[0x48, 0xC7, 0xC6, 0xFF, 0xFF, 0xFF, 0xFF, 0x48, 0x85, 0xC0, 0x74, 0x07, 0x48, 0x89, 0xC6, 0x48, 0x2B, 0x34, 0x24]);
        self.show(b"%ld:");
        for at in 0..9_u8 {
            self.shown_word(at.saturating_mul(4).saturating_add(8));
        }
        self.put(&[0x48, 0x8B, 0x74, 0x24, 0x30]); // mov rsi, [rsp+48]: tm_gmtoff
        self.show(b"%ld;");
        self.put(&[0x48, 0x81, 0xC4, 0, 1, 0, 0]);
    }

    /// timegm of [rsp+8], printed, then the nine fields
    fn summed_and_shown(&mut self) {
        self.put(&[0x48, 0x8D, 0x7C, 0x24, 0x08]); // lea rdi, [rsp+8]
        self.call(Function::Timegm);
        self.put(&[0x48, 0x89, 0xC6]);
        self.show(b"%ld:");
        for at in 0..9_u8 {
            self.shown_word(at.saturating_mul(4).saturating_add(8));
        }
    }

    fn broken(&mut self, time: i64, local: bool) {
        self.calendar_room();
        self.fields_of(time, local);
        self.put(&[0x48, 0x8B, 0x74, 0x24, 0x30]); // mov rsi, [rsp+48]: tm_gmtoff
        self.show(b"%ld,");
        self.put(&[0x48, 0x8B, 0x74, 0x24, 0x38]); // mov rsi, [rsp+56]: tm_zone
        self.show(b"%s,");
        self.summed_and_shown();
        self.put(&[0x48, 0x81, 0xC4, 0, 1, 0, 0]); // add rsp, 256
    }

    fn normalized(&mut self, fields: [i32; 6]) {
        self.calendar_room();
        // (the whole struct is 0 first: the day of the week and of the year are not read)
        self.put(&[0x48, 0x8D, 0x7C, 0x24, 0x08, 0x31, 0xC0, 0xB9, 7, 0, 0, 0, 0xF3, 0x48, 0xAB]); // lea rdi, [rsp+8]; xor eax, eax; mov ecx, 7; rep stosq
        for (at, field) in (0_u8..).zip(fields) {
            self.put(&[0xC7, 0x44, 0x24, at.saturating_mul(4).saturating_add(8)]); // mov dword [rsp+at], field
            self.put(&field.to_le_bytes());
        }
        self.summed_and_shown();
        self.put(&[0x48, 0x81, 0xC4, 0, 1, 0, 0]);
    }

    fn dated(&mut self, time: i64, pattern: &str, size: u8, offset: i32, zoned: Option<(i32, bool)>) {
        self.calendar_room();
        self.fields_of(time, false);
        self.put(&[0x48, 0xC7, 0x44, 0x24, 0x30]); // mov qword [rsp+48], offset
        self.put(&offset.to_le_bytes());
        if let Some((isdst, named)) = zoned {
            if !named {
                self.put(&[0x48, 0xC7, 0x44, 0x24, 0x38, 0, 0, 0, 0]); // mov qword [rsp+56], 0
            }
            self.put(&[0xC7, 0x44, 0x24, 0x28]); // mov dword [rsp+40], isdst
            self.put(&isdst.to_le_bytes());
        }
        self.put(&[0x48, 0x8D, 0x7C, 0x24, 0x40, 0xBE, size, 0, 0, 0]); // lea rdi, [rsp+64]; mov esi, size
        self.text(0x15, pattern.as_bytes());
        self.put(&[0x48, 0x8D, 0x4C, 0x24, 0x08]); // lea rcx, [rsp+8]
        self.call(Function::Strftime);
        self.put(&[0x48, 0x89, 0x04, 0x24]); // mov [rsp], rax
        // (the text is only there when it fitted)
        self.put(&[0x48, 0x85, 0xC0, 0x75, 0x05, 0xC6, 0x44, 0x24, 0x40, 0x00]); // test rax, rax; jne +5; mov byte [rsp+64], 0
        self.put(&[0x48, 0x8D, 0x74, 0x24, 0x40]); // lea rsi, [rsp+64]
        self.show(b"[%s]");
        self.put(&[0x48, 0x8B, 0x34, 0x24]); // mov rsi, [rsp]
        self.show(b"%ld;");
        self.put(&[0x48, 0x81, 0xC4, 0, 1, 0, 0]);
    }

    /// Copies the elements onto the stack, sorts them with a function that lies behind a jump
    /// over it, and printfs the numbers in their order.
    fn sorted(&mut self, count: u8, keys: Keys) {
        let room = u32::from(count).saturating_mul(8).saturating_add(15) & !15;
        self.put(&[0x48, 0x81, 0xEC]); // sub rsp, room
        self.put(&room.to_le_bytes());
        // the elements lie behind a jump over them, and are copied onto the stack
        let elements: Vec<u8> = (0..count).flat_map(|at| (u64::from(at) << 32 | u64::from(keys.key(at, count))).to_le_bytes()).collect();
        self.put(&[0xE9]);
        self.put(&u32::try_from(elements.len()).unwrap_or(u32::MAX).to_le_bytes());
        self.put(&elements);
        self.put(&[0x48, 0x8D, 0x35]); // lea rsi, [rip - the elements and this instruction]
        let back = u32::try_from(elements.len().saturating_add(7)).unwrap_or(u32::MAX);
        self.put(&back.wrapping_neg().to_le_bytes());
        self.put(&[0x48, 0x89, 0xE7, 0xB9, count, 0, 0, 0, 0xFC, 0xF3, 0x48, 0xA5]); // mov rdi, rsp; mov ecx; cld; rep movsq
        // the function, whose slots are right for where it will lie
        let start = self.0.len().saturating_add(5);
        let mut body = Code(vec![0; start]);
        body.put(&[0x48, 0x83, 0xEC, 0x08]); // sub rsp, 8
        body.put(&[0x8B, 0x56, 0x04, 0x8B, 0x07, 0x2B, 0x06]); // mov edx, [rsi+4]; mov eax, [rdi]; sub eax, [rsi]
        body.put(&[0x89, 0x04, 0x24, 0x8B, 0x77, 0x04]); // mov [rsp], eax; mov esi, [rdi+4]
        body.show(b"%d,%d;");
        body.put(&[0x8B, 0x04, 0x24, 0x48, 0x83, 0xC4, 0x08, 0xC3]); // mov eax, [rsp]; add rsp, 8; ret
        let function = body.0.split_off(start);
        self.put(&[0xE9]); // jmp past the function
        self.put(&u32::try_from(function.len()).unwrap_or(u32::MAX).to_le_bytes());
        self.put(&function);
        self.put(&[0x48, 0x89, 0xE7, 0xBE, count, 0, 0, 0, 0xBA, 8, 0, 0, 0]); // mov rdi, rsp; mov esi; mov edx, 8
        // lea rcx, [rip - the function and the instructions since it]
        self.put(&[0x48, 0x8D, 0x0D]);
        let back = u32::try_from(function.len().saturating_add(13).saturating_add(7)).unwrap_or(u32::MAX);
        self.put(&back.wrapping_neg().to_le_bytes());
        self.call(Function::Qsort);
        self.put(&[0x45, 0x31, 0xE4]); // xor r12d, r12d
        let top = self.0.len();
        self.put(&[0x41, 0x83, 0xFC, count, 0x73, 0]); // cmp r12d, count; jae past the loop
        let body = self.0.len();
        self.put(&[0x42, 0x8B, 0x74, 0xE4, 0x04]); // mov esi, [rsp + r12 * 8 + 4]
        self.show(b"%d ");
        self.put(&[0x41, 0xFF, 0xC4, 0xEB, 0]); // inc r12d; jmp to the top
        let end = self.0.len();
        let [forward, ..] = end.saturating_sub(body).to_le_bytes();
        let [again, ..] = end.saturating_sub(top).to_le_bytes();
        if let Some(jump) = self.0.get_mut(body.saturating_sub(1)) {
            *jump = forward;
        }
        if let Some(jump) = self.0.last_mut() {
            *jump = again.wrapping_neg();
        }
        self.put(&[0x48, 0x81, 0xC4]); // add rsp, room
        self.put(&room.to_le_bytes());
    }

    /// mov rdi, r15: the stream
    /// call rel32 to a place in this code
    fn near(&mut self, target: usize) {
        let next = self.0.len().saturating_add(5);
        let [a, b, c, d, ..] = long(target).wrapping_sub(long(next)).to_le_bytes();
        self.put(&[0xE8, a, b, c, d]);
    }

    /// mov edi, [the descriptor]
    fn descriptor(&mut self, at: u8) {
        self.put(&[0x8B, 0x7C, 0x24, at.saturating_mul(4)]);
    }

    /// lea of a register (ModRM of `lea r64, [rsp+disp8]`) at a place in the frame
    fn framed(&mut self, rex: u8, register: u8, at: u8) {
        self.put(&[rex, 0x8D, register, 0x24, at]);
    }

    /// The two subroutines of the socket operations, and where they are: errno = 0, and
    /// printf("%d,%d;") of eax and errno.
    fn subroutines(&mut self) -> (usize, usize) {
        let mut body = Vec::new();
        std::mem::swap(&mut body, &mut self.0);
        let start = body.len();
        // jmp rel32 over them
        body.extend_from_slice(&[0xE9, 0, 0, 0, 0]);
        self.0 = body;
        let clear = self.0.len();
        self.put(&[0x48, 0x83, 0xEC, 0x08]); // sub rsp, 8
        self.call(Function::Error);
        self.put(&[0xC7, 0x00, 0, 0, 0, 0, 0x48, 0x83, 0xC4, 0x08, 0xC3]); // mov dword [rax], 0; add rsp, 8; ret
        let report = self.0.len();
        self.put(&[0x48, 0x83, 0xEC, 0x08, 0x89, 0x04, 0x24]); // sub rsp, 8; mov [rsp], eax
        self.call(Function::Error);
        self.put(&[0x8B, 0x10, 0x8B, 0x34, 0x24]); // mov edx, [rax]; mov esi, [rsp]
        self.show(b"%d,%d;");
        self.put(&[0x48, 0x83, 0xC4, 0x08, 0xC3]); // add rsp, 8; ret
        let [a, b, c, d, ..] = long(self.0.len().saturating_sub(start).saturating_sub(5)).to_le_bytes();
        for (at, byte) in (start.saturating_add(1)..).zip([a, b, c, d]) {
            if let Some(place) = self.0.get_mut(at) {
                *place = byte;
            }
        }
        (clear, report)
    }

    /// printf of the address: the length that came back, sin_len, sin_family, sin_addr and
    /// whether there is a port.
    fn show_address(&mut self) {
        self.put(&[0x8B, 0x74, 0x24, LENGTH]); // mov esi, [length]
        self.put(&[0x0F, 0xB6, 0x54, 0x24, ADDRESS]); // movzx edx, byte sin_len
        self.put(&[0x0F, 0xB6, 0x4C, 0x24, ADDRESS.saturating_add(1)]); // movzx ecx, byte sin_family
        self.put(&[0x44, 0x8B, 0x44, 0x24, ADDRESS.saturating_add(4)]); // mov r8d, sin_addr
        self.put(&[0x45, 0x31, 0xC9, 0x66, 0x83, 0x7C, 0x24, ADDRESS.saturating_add(2), 0, 0x41, 0x0F, 0x95, 0xC1]); // xor r9d; cmp word sin_port, 0; setne r9b
        self.show(b"<%d,%d,%d,%x,%d>;");
    }

    /// printf of the buffer as text
    fn show_buffer(&mut self) {
        self.framed(0x48, 0x74, BUFFER_AT); // lea rsi, [buffer]
        self.show(b"[%s];");
    }

    fn clear_buffer(&mut self) {
        // mov qword [buffer + 0, 8, 16], 0
        for at in [BUFFER_AT, BUFFER_AT.saturating_add(8), BUFFER_AT.saturating_add(16)] {
            self.put(&[0x48, 0xC7, 0x44, 0x24, at, 0, 0, 0, 0]);
        }
    }

    fn length_of_address(&mut self) {
        self.put(&[0xC7, 0x44, 0x24, LENGTH, 16, 0, 0, 0]); // mov dword [length], 16
    }

    /// the dots are at [rsp] and the start of the searched text at [rsp + 32]
    fn text_call(&mut self, call: TextCall) {
        self.put(&[0x48, 0x83, 0xEC, 0x30]); // sub rsp, 48
        self.put(&[0x48, 0xB8, b'.', b'.', b'.', b'.', b'.', b'.', b'.', b'.']); // mov rax, "........"
        self.put(&[0x48, 0x89, 0x04, 0x24, 0x48, 0x89, 0x44, 0x24, 8, 0xC6, 0x44, 0x24, 16, 0]); // mov [rsp], rax; mov [rsp+8], rax; mov byte [rsp+16], 0
        let number = |code: &mut Self, opcode: u8, value: u8| code.put(&[opcode, value, 0, 0, 0]);
        let searched = |code: &mut Self, text: &str| {
            code.text(0x3D, text.as_bytes());
            code.put(&[0x48, 0x89, 0x7C, 0x24, 32]); // mov [rsp+32], rdi
        };
        const DOTS: [u8; 3] = [0x48, 0x89, 0xE7]; // mov rdi, rsp
        match call {
            TextCall::Copy(source) => {
                self.put(&DOTS);
                self.text(0x35, source.as_bytes());
                self.call(Function::Strcpy);
            }
            TextCall::CopyUpTo(source, size) => {
                self.put(&DOTS);
                self.text(0x35, source.as_bytes());
                number(self, 0xBA, size); // mov edx, size
                self.call(Function::Strncpy);
            }
            TextCall::Pattern(size) => {
                self.put(&DOTS);
                self.text(0x35, PATTERN.as_bytes());
                number(self, 0xBA, size);
                self.call(Function::PatternFill);
            }
            TextCall::Last(text, byte) => {
                searched(self, text);
                number(self, 0xBE, byte); // mov esi, byte
                self.call(Function::Strrchr);
            }
            TextCall::Find(text, needle) => {
                searched(self, text);
                self.text(0x35, needle.as_bytes());
                self.call(Function::Strstr);
            }
            TextCall::Span(text, accept) => {
                searched(self, text);
                self.text(0x35, accept.as_bytes());
                self.call(Function::Strspn);
            }
            TextCall::Byte(text, byte, size) => {
                searched(self, text);
                number(self, 0xBE, byte);
                number(self, 0xBA, size);
                self.call(Function::Memchr);
            }
            TextCall::Bytes(text, size, needle, length) => {
                searched(self, text);
                self.text(0x15, needle.as_bytes());
                number(self, 0xBE, size);
                number(self, 0xB9, length); // mov ecx, length
                self.call(Function::Memmem);
            }
        }
        let format: &[u8] = match call {
            TextCall::Copy(_) | TextCall::CopyUpTo(..) => {
                self.put(&[0x48, 0x29, 0xE0]); // sub rax, rsp
                b"%ld;%s;"
            }
            TextCall::Pattern(_) => b"%.0ld%s;",
            TextCall::Span(..) => b"%ld;",
            TextCall::Last(..) | TextCall::Find(..) | TextCall::Byte(..) | TextCall::Bytes(..) => {
                // test rax, rax; jz +7; sub rax, [rsp+32]; jmp +7; mov rax, -1
                self.put(&[0x48, 0x85, 0xC0, 0x74, 0x07, 0x48, 0x2B, 0x44, 0x24, 32, 0xEB, 0x07, 0x48, 0xC7, 0xC0, 0xFF, 0xFF, 0xFF, 0xFF]);
                b"%ld;"
            }
        };
        if matches!(call, TextCall::Pattern(_)) {
            self.put(&[0x31, 0xF6, 0x48, 0x89, 0xE2]); // xor esi, esi; mov rdx, rsp
        } else {
            self.put(&[0x48, 0x89, 0xC6, 0x48, 0x89, 0xE2]); // mov rsi, rax; mov rdx, rsp
        }
        self.show(format);
        self.put(&[0x48, 0x83, 0xC4, 0x30]); // add rsp, 48
    }

    fn net(&mut self, operations: &[Net]) {
        let (clear, report) = self.subroutines();
        self.put(&[0x48, 0x83, 0xEC, FRAME]); // sub rsp, FRAME
        // mov qword [rsp + 0, 8, 16, 24], 0
        for at in [0, 8, ADDRESS, ADDRESS.saturating_add(8)] {
            self.put(&[0x48, 0xC7, 0x44, 0x24, at, 0, 0, 0, 0]);
        }
        for operation in operations {
            self.operation(*operation, clear, report);
        }
        self.put(&[0x48, 0x83, 0xC4, FRAME]); // add rsp, FRAME
    }

    /// The call of a socket function after its arguments, and what it printed.
    fn done(&mut self, function: Function, report: usize) {
        self.call(function);
        self.put(&[0x89, 0x44, 0x24, RESULT]); // mov [result], eax
        self.near(report);
    }

    fn operation(&mut self, operation: Net, clear: usize, report: usize) {
        if let Net::Address(place) = operation {
            let [a, b, c, d] = place.address();
            self.put(&[0x48, 0xB8, 16, 2, 0, 0, a, b, c, d]); // mov rax, sin_len, sin_family, 0 port, address
            self.put(&[0x48, 0x89, 0x44, 0x24, ADDRESS]);
            return;
        }
        self.near(clear);
        match operation {
            Net::Address(_) => {}
            Net::Open(at, kind) => {
                self.put(&[0xBF, 2, 0, 0, 0, 0xBE, kind, 0, 0, 0, 0x31, 0xD2]); // mov edi, AF_INET; mov esi, type; xor edx, edx
                self.call(Function::Socket);
                self.put(&[0x89, 0x44, 0x24, at.saturating_mul(4)]); // mov [descriptor], eax
                self.near(report);
            }
            Net::Bind(at) | Net::Connect(at) => {
                self.descriptor(at);
                self.framed(0x48, 0x74, ADDRESS); // lea rsi, [address]
                self.put(&[0xBA, 16, 0, 0, 0]);
                let function = if matches!(operation, Net::Bind(_)) { Function::Bind } else { Function::Connect };
                self.done(function, report);
            }
            Net::Listen(at, backlog) => {
                self.descriptor(at);
                self.put(&[0xBE, backlog, 0, 0, 0]);
                self.done(Function::Listen, report);
            }
            Net::Name(at) | Net::Peer(at) => {
                self.length_of_address();
                self.descriptor(at);
                self.framed(0x48, 0x74, ADDRESS);
                self.framed(0x48, 0x54, LENGTH); // lea rdx, [length]
                let function = if matches!(operation, Net::Name(_)) { Function::GetSockName } else { Function::GetPeerName };
                self.done(function, report);
                self.show_address();
            }
            Net::Accept(at, to) => {
                self.length_of_address();
                self.descriptor(at);
                self.framed(0x48, 0x74, ADDRESS);
                self.framed(0x48, 0x54, LENGTH);
                self.call(Function::Accept);
                self.put(&[0x89, 0x44, 0x24, to.saturating_mul(4)]);
                self.near(report);
                self.show_address();
            }
            Net::Send(at, size) => {
                self.descriptor(at);
                self.text(0x35, PAYLOAD); // lea rsi
                self.put(&[0xBA, size, 0, 0, 0, 0x31, 0xC9]); // mov edx, size; xor ecx, ecx
                self.done(Function::Send, report);
            }
            Net::Recv(at, size, flags) => {
                self.clear_buffer();
                self.descriptor(at);
                self.framed(0x48, 0x74, BUFFER_AT);
                self.put(&[0xBA, size, 0, 0, 0, 0xB9, flags, 0, 0, 0]); // mov edx, size; mov ecx, flags
                self.done(Function::Recv, report);
                self.show_buffer();
            }
            Net::SendTo(at, size) => {
                self.descriptor(at);
                self.text(0x35, PAYLOAD);
                self.put(&[0xBA, size, 0, 0, 0, 0x31, 0xC9]);
                self.framed(0x4C, 0x44, ADDRESS); // lea r8, [address]
                self.put(&[0x41, 0xB9, 16, 0, 0, 0]); // mov r9d, 16
                self.done(Function::SendTo, report);
            }
            Net::RecvFrom(at, size, flags) => {
                self.clear_buffer();
                self.length_of_address();
                self.descriptor(at);
                self.framed(0x48, 0x74, BUFFER_AT);
                self.put(&[0xBA, size, 0, 0, 0, 0xB9, flags, 0, 0, 0]);
                self.framed(0x4C, 0x44, ADDRESS); // lea r8, [address]
                self.framed(0x4C, 0x4C, LENGTH); // lea r9, [length]
                self.done(Function::RecvFrom, report);
                self.show_buffer();
                self.show_address();
            }
            Net::Shutdown(at, how) => {
                self.descriptor(at);
                self.put(&[0xBE, how, 0, 0, 0]);
                self.done(Function::Shutdown, report);
            }
            Net::Write(at, size) => {
                self.descriptor(at);
                self.text(0x35, PAYLOAD);
                self.put(&[0xBA, size, 0, 0, 0]);
                self.done(Function::Write, report);
            }
            Net::Read(at, size) => {
                self.clear_buffer();
                self.descriptor(at);
                self.framed(0x48, 0x74, BUFFER_AT);
                self.put(&[0xBA, size, 0, 0, 0]);
                self.done(Function::Read, report);
                self.show_buffer();
            }
            Net::Close(at) => {
                self.descriptor(at);
                self.done(Function::Close, report);
            }
            Net::Reuse(at) => {
                self.put(&[0xC7, 0x44, 0x24, VALUE, 1, 0, 0, 0]); // mov dword [value], 1
                self.descriptor(at);
                self.put(&[0xBE, 0xFF, 0xFF, 0, 0, 0xBA, 4, 0, 0, 0]); // mov esi, SOL_SOCKET; mov edx, SO_REUSEADDR
                self.framed(0x48, 0x4C, VALUE); // lea rcx, [value]
                self.put(&[0x41, 0xB8, 4, 0, 0, 0]); // mov r8d, 4
                self.done(Function::SetSockOpt, report);
            }
            Net::Poll(watched, wait) => self.poll(watched, wait, report),
            Net::Select(read, write, wait) => self.select(read, write, (i64::from(wait / 1000), u32::from(wait % 1000).saturating_mul(1000).cast_signed()), report),
            Net::SelectFor(seconds, micros) => self.select(&[], &[], (i64::from(seconds), micros), report),
            Net::Option(at, name) => {
                let [low, high] = name.to_le_bytes();
                self.put(&[0xC7, 0x44, 0x24, VALUE, 0, 0, 0, 0]);
                self.put(&[0xC7, 0x44, 0x24, LENGTH, 4, 0, 0, 0]);
                self.descriptor(at);
                self.put(&[0xBE, 0xFF, 0xFF, 0, 0, 0xBA, low, high, 0, 0]);
                self.framed(0x48, 0x4C, VALUE);
                self.framed(0x4C, 0x44, LENGTH); // lea r8, [length]
                self.done(Function::GetSockOpt, report);
                self.put(&[0x8B, 0x74, 0x24, VALUE]); // mov esi, [value]
                self.show(b"{%d};");
            }
        }
    }

    /// poll over pollfds built in the buffer
    fn poll(&mut self, watched: &[(Watched, u8)], wait: u16, report: usize) {
        let places = (BUFFER_AT..).step_by(8);
        for (at, (descriptor, events)) in places.clone().zip(watched) {
            match *descriptor {
                Watched::Place(place) => self.put(&[0x8B, 0x44, 0x24, place.saturating_mul(4)]), // mov eax, [descriptor]
                Watched::Skipped | Watched::Input | Watched::Output | Watched::Unopened => {
                    let [a, b, c, d] = descriptor.number().unwrap_or(-1).to_le_bytes();
                    self.put(&[0xB8, a, b, c, d]); // mov eax, number
                }
            }
            self.put(&[0x89, 0x44, 0x24, at]); // mov [fd], eax
            self.put(&[0xC7, 0x44, 0x24, at.saturating_add(4), *events, 0, 0x77, 0x77]); // mov dword [events, revents], events | 0x7777 << 16
        }
        self.framed(0x48, 0x7C, BUFFER_AT); // lea rdi, [pollfds]
        let count = u8::try_from(watched.len()).unwrap_or(0);
        let [low, high] = wait.to_le_bytes();
        self.put(&[0xBE, count, 0, 0, 0, 0xBA, low, high, 0, 0]); // mov esi, count; mov edx, wait
        self.done(Function::Poll, report);
        for (at, _) in places.zip(watched) {
            self.put(&[0x0F, 0xB7, 0x74, 0x24, at.saturating_add(6)]); // movzx esi, word [revents]
            self.show(b"%x;");
        }
    }

    /// select over one word of each set, built in the buffer, with the timeval after them
    fn select(&mut self, read: &[u8], write: &[u8], (seconds, micros): (i64, i32), report: usize) {
        for (at, places) in [(BUFFER_AT, read), (BUFFER_AT.saturating_add(4), write)] {
            self.put(&[0x31, 0xC0]); // xor eax, eax
            for place in places {
                self.put(&[0x8B, 0x4C, 0x24, place.saturating_mul(4), 0x0F, 0xAB, 0xC8]); // mov ecx, [descriptor]; bts eax, ecx
            }
            self.put(&[0x89, 0x44, 0x24, at]); // mov [set], eax
        }
        for (at, value) in [(BUFFER_AT.saturating_add(8), seconds), (BUFFER_AT.saturating_add(16), i64::from(micros))] {
            let [a, b, c, d, ..] = value.to_le_bytes();
            self.put(&[0x48, 0xC7, 0x44, 0x24, at, a, b, c, d]); // mov qword [timeval], value (sign extended)
        }
        self.put(&[0xBF, 32, 0, 0, 0]); // mov edi, 32
        self.framed(0x48, 0x74, BUFFER_AT); // lea rsi, [read]
        self.framed(0x48, 0x54, BUFFER_AT.saturating_add(4)); // lea rdx, [write]
        self.put(&[0x31, 0xC9]); // xor ecx, ecx
        self.framed(0x4C, 0x44, BUFFER_AT.saturating_add(8)); // lea r8, [timeval]
        self.done(Function::Select, report);
        self.put(&[0x8B, 0x74, 0x24, BUFFER_AT, 0x8B, 0x54, 0x24, BUFFER_AT.saturating_add(4)]); // mov esi, [read]; mov edx, [write]
        self.show(b"(%x,%x);");
    }

    fn stream_in(&mut self) {
        self.put(&[0x4C, 0x89, 0xFF]);
    }

    /// printf(format, rsi)
    /// errno = 0; the doubles in xmm0..2, the other arguments where the function takes them;
    /// prints what came back, what was stored through the pointer, and errno
    fn math(&mut self, function: Libm, first: u64, second: u64, third: u64) {
        self.call(Function::Error);
        self.put(&[0xC7, 0x00, 0, 0, 0, 0]); // mov dword [rax], 0
        self.put(&[0x48, 0x83, 0xEC, 0x20, 0x48, 0xC7, 0x04, 0x24, 0, 0, 0, 0]); // sub rsp, 32; mov qword [rsp], 0
        for (register, value) in [(0xC0_u8, first), (0xC8, second), (0xD0, third)] {
            self.put(&[0x48, 0xB8]); // mov rax, value
            self.put(&value.to_le_bytes());
            self.put(&[0x66, 0x48, 0x0F, 0x6E, register]); // movq xmm, rax
        }
        match function {
            Libm::Frexp | Libm::Modf => self.put(&[0x48, 0x8D, 0x3C, 0x24]), // lea rdi, [rsp]
            Libm::Ldexp | Libm::Scalbln => {
                self.put(&[0x48, 0xBF]); // mov rdi, n
                self.put(&second.to_le_bytes());
            }
            Libm::Nexttoward => {
                self.put(&[0x48, 0xB8]);
                self.put(&second.to_le_bytes());
                self.put(&[0x48, 0x89, 0x04, 0x24, 0x48, 0xB8]); // mov [rsp], rax; mov rax, top
                self.put(&third.to_le_bytes());
                self.put(&[0x48, 0x89, 0x44, 0x24, 0x08]); // mov [rsp+8], rax
            }
            Libm::Fma | Libm::Fmod | Libm::Remainder | Libm::Scalb | Libm::Nextafter | Libm::Fdim | Libm::Logb => {}
        }
        self.call(function.function());
        self.put(&[0x66, 0x0F, 0xD6, 0x44, 0x24, 0x10]); // movq [rsp+16], xmm0
        self.call(Function::Error);
        self.put(&[0x8B, 0x08, 0x48, 0x8B, 0x74, 0x24, 0x10, 0x31, 0xD2]); // mov ecx, [rax]; mov rsi, [rsp+16]; xor edx, edx
        if matches!(function, Libm::Frexp | Libm::Modf) {
            self.put(&[0x48, 0x8B, 0x14, 0x24]); // mov rdx, [rsp]
        }
        self.show(b"%lx,%lx,%d;");
        self.put(&[0x48, 0x83, 0xC4, 0x20]);
    }

    /// mov [rsp + at], rax
    fn keep(&mut self, at: u32) {
        self.put(&[0x48, 0x89, 0x84, 0x24]);
        self.put(&at.to_le_bytes());
    }

    fn raise(&mut self, signal: i32) {
        self.put(&[0x48, 0x83, 0xEC, 0x10]); // sub rsp, 16
        self.call(Function::Error);
        self.put(&[0xC7, 0x00, 0, 0, 0, 0, 0xBF]); // mov dword [rax], 0; mov edi, signal
        self.put(&signal.to_le_bytes());
        self.call(Function::Raise);
        self.put(&[0x89, 0x04, 0x24]); // mov [rsp], eax
        self.call(Function::Error);
        self.put(&[0x8B, 0x10, 0x8B, 0x34, 0x24]); // mov edx, [rax]; mov esi, [rsp]
        self.show(b"%d,%d;");
        self.put(&[0x48, 0x83, 0xC4, 0x10]);
    }

    fn locale(&mut self, category: i32, name: Option<&str>) {
        self.put(&[0x48, 0x83, 0xEC, 0x10]);
        self.call(Function::Error);
        self.put(&[0xC7, 0x00, 0, 0, 0, 0]);
        match name {
            Some(name) => self.text(0x35, name.as_bytes()),
            None => self.put(&[0x31, 0xF6]), // xor esi, esi
        }
        self.put(&[0xBF]); // mov edi, category
        self.put(&category.to_le_bytes());
        self.call(Function::Setlocale);
        self.keep(0);
        self.call(Function::Error);
        // mov edx, [rax]; mov rsi, [rsp]; test rsi, rsi; je +2; xor edx, edx
        self.put(&[0x8B, 0x10, 0x48, 0x8B, 0x34, 0x24, 0x48, 0x85, 0xF6, 0x74, 0x02, 0x31, 0xD2]);
        self.show(b"%s,%d;");
        self.put(&[0x48, 0x83, 0xC4, 0x10]);
    }

    fn path_conf(&mut self, path: &str, name: i32) {
        self.put(&[0x48, 0x83, 0xEC, 0x10]);
        self.call(Function::Error);
        self.put(&[0xC7, 0x00, 0, 0, 0, 0]);
        self.text(0x3D, path.as_bytes());
        self.put(&[0xBE]); // mov esi, name
        self.put(&name.to_le_bytes());
        self.call(Function::Pathconf);
        self.keep(0);
        self.call(Function::Error);
        self.put(&[0x8B, 0x10, 0x48, 0x8B, 0x34, 0x24]); // mov edx, [rax]; mov rsi, [rsp]
        self.show(b"%ld,%d;");
        self.put(&[0x48, 0x83, 0xC4, 0x10]);
    }

    /// The frame: the buffer of PATH_MAX bytes at rsp, what realpath gave at rsp+1024.
    fn resolve(&mut self, path: Option<&str>, buffered: bool) {
        self.put(&[0x48, 0x81, 0xEC, 0x20, 0x04, 0, 0, 0xC6, 0x04, 0x24, 0x00]); // sub rsp, 1056; mov byte [rsp], 0
        self.call(Function::Error);
        self.put(&[0xC7, 0x00, 0, 0, 0, 0]);
        match path {
            Some(path) => self.text(0x3D, path.as_bytes()),
            None => self.put(&[0x31, 0xFF]), // xor edi, edi
        }
        if buffered {
            self.put(&[0x48, 0x89, 0xE6]); // mov rsi, rsp
        } else {
            self.put(&[0x31, 0xF6]); // xor esi, esi
        }
        self.call(Function::Realpath);
        self.keep(1024);
        self.call(Function::Error);
        // mov edx, [rax]; mov rsi, [rsp+1024]; test rsi, rsi; je +2; xor edx, edx
        self.put(&[0x8B, 0x10, 0x48, 0x8B, 0xB4, 0x24, 0, 4, 0, 0, 0x48, 0x85, 0xF6, 0x74, 0x02, 0x31, 0xD2]);
        self.show(b"%s,%d;");
        if buffered {
            self.put(&[0x48, 0x89, 0xE6]); // mov rsi, rsp
            self.show(b"[%s];");
        }
        self.put(&[0x48, 0x81, 0xC4, 0x20, 0x04, 0, 0]);
    }

    /// The frame: the buffer at rsp, the va_list at rsp+128, the save area at rsp+256.
    fn va(&mut self, pattern: &str, arguments: &[Argument], size: u8) {
        self.put(&[0x48, 0x81, 0xEC, 0, 2, 0, 0, 0xC6, 0x04, 0x24, 0x00]); // sub rsp, 512; mov byte [rsp], 0
        let mut places = Places::start();
        for argument in arguments {
            let at = places.next(*argument).saturating_add(256);
            match *argument {
                Argument::Int(value) => {
                    self.put(&[0x48, 0xB8]); // mov rax, value
                    self.put(&value.to_le_bytes());
                }
                Argument::Double(bits) => {
                    self.put(&[0x48, 0xB8]);
                    self.put(&bits.to_le_bytes());
                }
                Argument::Text(text) => self.text(0x05, text.as_bytes()),
                Argument::Null => self.put(&[0x31, 0xC0]), // xor eax, eax
            }
            self.keep(at);
        }
        // mov dword [rsp+128], 8; mov dword [rsp+132], 48
        self.put(&[0xC7, 0x84, 0x24, 128, 0, 0, 0, 8, 0, 0, 0, 0xC7, 0x84, 0x24, 132, 0, 0, 0, 48, 0, 0, 0]);
        self.put(&[0x48, 0x8D, 0x84, 0x24, 0xC0, 0x01, 0, 0]); // lea rax, [rsp+448]
        self.keep(136);
        self.put(&[0x48, 0x8D, 0x84, 0x24, 0, 1, 0, 0]); // lea rax, [rsp+256]
        self.keep(144);
        self.put(&[0x48, 0x89, 0xE7, 0xBE, size, 0, 0, 0]); // mov rdi, rsp; mov esi, size
        self.text(0x15, pattern.as_bytes());
        self.put(&[0x48, 0x8D, 0x8C, 0x24, 128, 0, 0, 0]); // lea rcx, [rsp+128]
        self.call(Function::Vsnprintf);
        self.put(&[0x89, 0xC2, 0x48, 0x89, 0xE6]); // mov edx, eax; mov rsi, rsp
        self.show(b"[%s]%d,");
        // mov esi, [rsp+128]; mov edx, [rsp+132]; mov rcx, [rsp+136]; lea rax, [rsp+448]; sub rcx, rax
        self.put(&[0x8B, 0xB4, 0x24, 128, 0, 0, 0, 0x8B, 0x94, 0x24, 132, 0, 0, 0, 0x48, 0x8B, 0x8C, 0x24, 136, 0, 0, 0, 0x48, 0x8D, 0x84, 0x24, 0xC0, 0x01, 0, 0, 0x48, 0x29, 0xC1]);
        self.show(b"%u,%u,%ld;");
        self.put(&[0x48, 0x81, 0xC4, 0, 2, 0, 0]);
    }

    fn show(&mut self, format: &[u8]) {
        self.text(0x3D, format);
        self.put(&[0x31, 0xC0]);
        self.call(Function::Printf);
    }

    /// The size and the first 8 bytes of the stream's file, through a descriptor of its own.
    fn peek(&mut self) {
        self.text(0x3D, STREAM);
        self.put(&[0x31, 0xF6]); // xor esi, esi: O_RDONLY
        self.call(Function::Open);
        self.put(&[0x48, 0x83, 0xEC, 0x10, 0x89, 0x04, 0x24]); // sub rsp, 16; mov [rsp], eax
        self.put(&[0x89, 0xC7, 0x31, 0xF6, 0xBA, 2, 0, 0, 0]); // mov edi, eax; xor esi, esi; mov edx, SEEK_END
        self.call(Function::Lseek);
        self.put(&[0x48, 0x89, 0xC6]); // mov rsi, rax
        self.text(0x3D, b"size=%ld;");
        self.put(&[0x31, 0xC0]);
        self.call(Function::Printf);
        self.stream(0x3D, Function::Stdout);
        self.call(Function::Fflush);
        self.put(&[0x8B, 0x3C, 0x24, 0x31, 0xF6, 0x31, 0xD2]); // mov edi, [rsp]; xor esi, esi; xor edx, edx
        self.call(Function::Lseek);
        self.put(&[0x8B, 0x3C, 0x24, 0x48, 0x8D, 0x74, 0x24, 0x08, 0xBA, 8, 0, 0, 0]); // mov edi, [rsp]; lea rsi, [rsp+8]; mov edx, 8
        self.call(Function::Read);
        self.put(&[0x48, 0x89, 0xC2, 0x48, 0x8D, 0x74, 0x24, 0x08, 0xBF, 1, 0, 0, 0]); // mov rdx, rax; lea rsi, [rsp+8]; mov edi, 1
        self.call(Function::Write);
        self.put(&[0x8B, 0x3C, 0x24]); // mov edi, [rsp]
        self.call(Function::Close);
        self.put(&[0x48, 0x83, 0xC4, 0x10]); // add rsp, 16
    }

    /// add ebx, eax
    fn take(&mut self) {
        self.put(&[0x01, 0xC3]);
    }

    /// add 64 unless the ssize_t or off_t that came back is -1
    fn expect_long_failure(&mut self) {
        self.put(&[0x48, 0x83, 0xF8, 0xFF, 0x74, 0x03, 0x83, 0xC3, 0x40]); // cmp rax, -1; je +3; add ebx, 64
    }

    /// add 64 unless the int that came back is -1 (the upper half of rax is not said)
    fn expect_int_failure(&mut self) {
        self.put(&[0x83, 0xF8, 0xFF, 0x74, 0x03, 0x83, 0xC3, 0x40]); // cmp eax, -1; je +3; add ebx, 64
    }

    fn step(&mut self, step: Step) {
        match step {
            Step::Write(fd) => {
                self.edi(fd);
                self.write_text();
            }
            // lea rax, [rsp+56]; and eax, 15; add ebx, eax
            Step::Alignment => self.put(&[0x48, 0x8D, 0x44, 0x24, 0x38, 0x83, 0xE0, 0x0F, 0x01, 0xC3]),
            // mov eax, r12d; shl eax, 4; add ebx, eax
            Step::Arguments => self.put(&[0x44, 0x89, 0xE0, 0xC1, 0xE0, 0x04, 0x01, 0xC3]),
            // xor eax, eax; cmp qword [r14], 0; sete al; add ebx, eax
            Step::NoEnvironment => self.put(&[0x31, 0xC0, 0x49, 0x83, 0x3E, 0x00, 0x0F, 0x94, 0xC0, 0x01, 0xC3]),
            Step::Argument(count) => {
                self.put(&[0x49, 0x8B, 0x45, 0x00]); // mov rax, [r13]
                self.write_at_rax(count);
            }
            Step::Apple(count) => {
                self.put(&[0x49, 0x8B, 0x07]); // mov rax, [r15]
                self.write_at_rax(count);
            }
            Step::Syslog(priority, format, extended) => {
                self.put(&[0xBF]); // mov edi, priority
                self.put(&priority.to_le_bytes());
                self.text(0x35, format.as_bytes());
                self.put(&[0xBA, 42, 0, 0, 0, 0x31, 0xC0]); // mov edx, 42; xor eax, eax
                self.call(if extended { Function::SyslogExtended } else { Function::Syslog });
            }
            Step::Errno => {
                self.call(Function::Error);
                self.put(&[0x03, 0x18]); // add ebx, [rax]
            }
            Step::BadWrite => {
                self.edi(99);
                self.put(&[0x31, 0xF6, 0x31, 0xD2]); // xor esi, esi; xor edx, edx
                self.call(Function::Write);
                self.expect_long_failure();
            }
            Step::Seek => {
                self.edi(1);
                self.put(&[0x31, 0xF6, 0xBA, 1, 0, 0, 0]); // xor esi, esi; mov edx, SEEK_CUR
                self.call(Function::Lseek);
                self.expect_long_failure();
            }
            Step::OpenMissing => {
                self.slot(&[0x48, 0x8B, 0x3D], MISSING_SLOT, &[]); // mov rdi, [the name's slot]
                self.put(&[0x31, 0xF6]);
                self.call(Function::Open);
                self.expect_int_failure();
            }
            Step::SameUser => self.compare(Function::Getuid, Function::Geteuid, 0x94),
            Step::OwnProcess => self.compare(Function::Getpid, Function::Getppid, 0x95),
            Step::Duplicate => {
                self.edi(1);
                self.call(Function::Dup);
                self.put(&[0x89, 0xC7]); // mov edi, eax
                self.write_text();
            }
            Step::DuplicateTo => {
                self.edi(1);
                self.put(&[0xBE, 9, 0, 0, 0]); // mov esi, 9
                self.call(Function::Dup2);
                self.edi(9);
                self.write_text();
            }
            Step::Close(fd) => {
                self.edi(fd);
                self.call(Function::Close);
            }
            Step::Exit(status) => {
                self.edi(status);
                self.call(Function::Exit);
            }
            Step::ExitNow(status) => {
                self.edi(status);
                self.call(Function::ExitNow);
            }
            Step::StoreSlot => self.slot(&[0xC6, 0x05], 0, &[0]), // mov byte [slot 0], 0
            Step::Guard => {
                let at = (0_u32..).zip(FUNCTIONS).find(|(_, (known, _))| *known == Function::Guard).map_or(MISSING_SLOT, |(at, _)| at);
                self.slot(&[0x48, 0x8B, 0x05], at, &[]); // mov rax, [the guard's slot]
                // xor ecx, ecx; cmp qword [rax], 0; setne cl; add ebx, ecx
                self.put(&[0x31, 0xC9, 0x48, 0x83, 0x38, 0x00, 0x0F, 0x95, 0xC1, 0x01, 0xCB]);
            }
            Step::Compare(function, forward) => {
                // mov rdi or rsi, [the text's slot]; lea the other, [it + 2]; mov edx, 3
                let (load, other): (&[u8], &[u8]) =
                    if forward { (&[0x48, 0x8B, 0x3D], &[0x48, 0x8D, 0x77, 0x02]) } else { (&[0x48, 0x8B, 0x35], &[0x48, 0x8D, 0x7E, 0x02]) };
                self.slot(load, TEXT_SLOT, &[]);
                self.put(other);
                self.put(&[0xBA, 3, 0, 0, 0]);
                self.call(function);
                self.put(&[0x01, 0xC3]); // add ebx, eax
            }
            Step::Length => {
                self.slot(&[0x48, 0x8B, 0x3D], MISSING_SLOT, &[]); // mov rdi, [the name's slot]
                self.call(Function::Strlen);
                self.put(&[0x01, 0xC3]); // add ebx, eax
            }
            Step::Text(call) => self.text_call(call),
            Step::GetByGetc => {
                self.stream_in();
                self.call(Function::Getc);
                self.put(&[0x48, 0x63, 0xF0]); // movsxd rsi, eax
                self.show(b"%ld;");
            }
            Step::Once => self.once(),
            Step::Keys => self.keys(),
            Step::AllKeys => self.all_keys(),
            Step::Random => {
                self.call(Function::Rand);
                self.put(&[0x48, 0x63, 0xF0]); // movsxd rsi, eax
                self.show(b"%ld;");
            }
            Step::Environ => {
                self.stream(0x3D, Function::Environ);
                self.put(&[0x31, 0xC0, 0x4C, 0x39, 0xF7, 0x0F, 0x94, 0xC0, 0x89, 0xC6]); // xor eax, eax; cmp rdi, r14; sete al; mov esi, eax
                self.show(b"%d,");
                self.stream(0x3D, Function::Environ);
                self.put(&[0x48, 0x8B, 0x37]); // mov rsi, [rdi]
                self.show(b"%lx;");
            }
            Step::Sizes => self.sizes(),
            Step::Extended => {
                self.text(0x3D, STREAM);
                self.text(0x35, b"r");
                self.call(Function::FopenExtended);
                self.shown_whether_given();
                self.edi(1);
                self.text(0x35, b"w");
                self.call(Function::FdopenExtended);
                self.shown_whether_given();
            }
            Step::Describe(number) => {
                self.call(Function::Error);
                self.put(&[0xC7, 0x00, 0, 0, 0, 0]); // mov dword [rax], 0
                let [a, b, c, d] = i32::from(number).to_le_bytes();
                self.put(&[0xBF, a, b, c, d]); // mov edi, number
                self.call(Function::Strerror);
                self.put(&[0x48, 0x89, 0xC6]); // mov rsi, rax
                self.show(b"%s,");
                self.call(Function::Error);
                self.put(&[0x8B, 0x30]); // mov esi, [rax]
                self.show(b"%d;");
            }
            Step::Complaint(prefix) => {
                self.call(Function::Error);
                self.put(&[0xC7, 0x00, 2, 0, 0, 0]); // mov dword [rax], ENOENT
                match prefix {
                    Some(prefix) => self.text(0x3D, prefix.as_bytes()),
                    None => self.put(&[0x31, 0xFF]), // xor edi, edi
                }
                self.call(Function::Perror);
            }
            Step::Clocks => self.clocks(),
            Step::RuneHead => self.rune_head(),
            Step::RuneWords(from) => self.rune_words(from),
            Step::Masked(character) => {
                self.put(&[0xBF]);
                self.put(&character.to_le_bytes()); // mov edi, character
                self.put(&[0xBE, 0xFF, 0xFF, 0xFF, 0xFF]); // mov esi, -1
                self.call(Function::Maskrune);
                self.put(&[0x89, 0xC6]); // mov esi, eax
                self.show(b"%x;");
            }
            Step::ProbeDirect(size) => {
                self.put(&[0xB9, 0x34, 0x12, 0, 0, 0xB8]); // mov ecx, 0x1234; mov eax, size
                self.put(&size.to_le_bytes());
                self.call(Function::ChkstkDirect);
                self.put(&[0x48, 0x89, 0xC6, 0x48, 0x89, 0xCA]); // mov rsi, rax; mov rdx, rcx
                self.show(b"%lx,%lx;");
            }
            Step::Broken(time, local) => self.broken(time, local),
            Step::Normalized(fields) => self.normalized(fields),
            Step::Math(function, first, second, third) => self.math(function, first, second, third),
            Step::Raise(signal) => self.raise(signal),
            Step::Locale(category, name) => self.locale(category, name),
            Step::PathConf(path, name) => self.path_conf(path, name),
            Step::Va(pattern, arguments, size, _) => self.va(pattern, arguments, size),
            Step::Resolve(path, buffered) => self.resolve(path, buffered),
            Step::Parsed(input, format) => self.parsed(input, format),
            Step::Threads(what) => self.threading(what),
            Step::Signals(what, _) => self.signals(what),
            Step::Locals(what) => self.locals(what),
            Step::Calls(actions, _) => self.calls(actions),
            Step::Refused(fields) => {
                self.call(Function::Error);
                self.put(&[0xC7, 0x00, 0, 0, 0, 0]); // mov dword [rax], 0
                self.normalized(fields);
                self.call(Function::Error);
                self.put(&[0x8B, 0x30]); // mov esi, [rax]
                self.show(b"%d;");
            }
            Step::Dated(time, pattern) => self.dated(time, pattern, 128, 0, None),
            Step::Sought(time, offset) => self.dated(time, "%s", 128, offset, None),
            Step::Zoned(isdst, offset, named) => self.dated(0, "%Z|%z", 128, offset, Some((isdst, named))),
            Step::Cramped(size) => self.dated(0, "%Y-%m-%d", size, 0, None),
            Step::Parent(path) => {
                match path {
                    Some(path) => self.text(0x3D, path.as_bytes()),
                    None => self.put(&[0x31, 0xFF]), // xor edi, edi
                }
                self.call(Function::Dirname);
                self.put(&[0x48, 0x89, 0xC6]); // mov rsi, rax
                self.show(b"%s;");
            }
            Step::Clear => {
                self.stream_in();
                self.call(Function::Clearerr);
            }
            Step::Terminal(fd) => {
                self.call(Function::Error);
                self.put(&[0xC7, 0x00, 0, 0, 0, 0]); // mov dword [rax], 0
                let [a, b, c, d] = i32::from(fd).to_le_bytes();
                self.put(&[0xBF, a, b, c, d]); // mov edi, fd
                self.call(Function::Isatty);
                self.put(&[0x48, 0x63, 0xF0]);
                self.show(b"%ld,");
                self.call(Function::Error);
                self.put(&[0x8B, 0x30]); // mov esi, [rax]
                self.show(b"%d;");
            }
            Step::Assertion(named) => {
                if named {
                    self.text(0x3D, b"probe");
                } else {
                    self.put(&[0x48, 0xC7, 0xC7, 0xFF, 0xFF, 0xFF, 0xFF]); // mov rdi, -1
                }
                self.text(0x35, b"a.c");
                self.text(0x0D, b"x > 0");
                self.put(&[0xBA, 7, 0, 0, 0]); // mov edx, 7
                self.call(Function::AssertRtn);
            }
            Step::Probe(size) => {
                self.put(&[0xB9, 0x34, 0x12, 0, 0, 0xB8]); // mov ecx, 0x1234; mov eax, size
                self.put(&size.to_le_bytes());
                self.call(Function::Chkstk);
                self.put(&[0x48, 0x89, 0xC6, 0x48, 0x89, 0xCA]); // mov rsi, rax; mov rdx, rcx
                self.show(b"%lx,%lx;");
            }
            Step::Join => {
                self.edi(1);
                self.put(&[0xBE, 2, 0, 0, 0]); // mov esi, 2
                self.call(Function::Dup2);
            }
            Step::Puts => {
                self.text(0x3D, b"out");
                self.call(Function::Puts);
                self.take();
            }
            Step::Putchar(byte) => {
                self.edi(byte);
                self.call(Function::Putchar);
                self.take();
            }
            Step::Printf(value) => {
                self.text(0x3D, b"n=%d\n");
                self.put(&[0xBE]); // mov esi, value
                self.put(&value.to_le_bytes());
                self.put(&[0x31, 0xC0]); // xor eax, eax: no vector registers
                self.call(Function::Printf);
                self.take();
            }
            Step::Wide(width) => {
                self.text(0x3D, b"%*d");
                self.put(&[0xBE]); // mov esi, width
                self.put(&width.to_le_bytes());
                self.put(&[0xBA, 7, 0, 0, 0, 0x31, 0xC0]); // mov edx, 7; xor eax, eax
                self.call(Function::Printf);
            }
            Step::Fputs => {
                self.stream(0x35, Function::Stdout);
                self.text(0x3D, b"put\n");
                self.call(Function::Fputs);
                self.take();
            }
            Step::Fwrite => {
                self.stream(0x0D, Function::Stdout);
                self.text(0x3D, b"write\n");
                self.put(&[0xBE, 2, 0, 0, 0, 0xBA, 3, 0, 0, 0]); // mov esi, 2; mov edx, 3
                self.call(Function::Fwrite);
                self.take();
            }
            Step::Complain => {
                self.stream(0x3D, Function::Stderr);
                self.text(0x35, b"e%d\n");
                self.put(&[0xBA, 5, 0, 0, 0, 0x31, 0xC0]); // mov edx, 5; xor eax, eax
                self.call(Function::Fprintf);
                self.take();
            }
            Step::Flush(one) => {
                if one {
                    self.stream(0x3D, Function::Stdout);
                } else {
                    self.put(&[0x31, 0xFF]); // xor edi, edi
                }
                self.call(Function::Fflush);
                self.take();
            }
            Step::Malloc(size) => {
                self.rdi(size);
                self.call(Function::Malloc);
                self.put(&[0x48, 0x89, 0xC5]); // mov rbp, rax
            }
            Step::Calloc(count, size) => {
                self.rdi(count);
                self.rsi(size);
                self.call(Function::Calloc);
                self.put(&[0x48, 0x89, 0xC5]);
            }
            Step::Realloc(size, from_nothing) => {
                if from_nothing {
                    self.put(&[0x31, 0xFF]); // xor edi, edi
                } else {
                    self.put(&[0x48, 0x89, 0xEF]); // mov rdi, rbp
                }
                self.rsi(size);
                self.call(Function::Realloc);
                self.put(&[0x48, 0x89, 0xC5]);
            }
            // xor eax, eax; test rbp, rbp; setne al; add ebx, eax
            Step::Nonzero => self.put(&[0x31, 0xC0, 0x48, 0x85, 0xED, 0x0F, 0x95, 0xC0, 0x01, 0xC3]),
            // mov eax, ebp; and eax, 15; add ebx, eax
            Step::Aligned => self.put(&[0x89, 0xE8, 0x83, 0xE0, 0x0F, 0x01, 0xC3]),
            Step::Fill(byte, count) => {
                self.put(&[0x48, 0x89, 0xEF, 0xBE, byte, 0, 0, 0, 0xBA]); // mov rdi, rbp; mov esi; mov edx
                self.put(&count.to_le_bytes());
                self.call(Function::Memset);
            }
            Step::Show(count) => {
                self.edi(1);
                self.put(&[0x48, 0x89, 0xEE, 0xBA]); // mov rsi, rbp; mov edx, count
                self.put(&count.to_le_bytes());
                self.call(Function::Write);
            }
            Step::Free => {
                self.put(&[0x48, 0x89, 0xEF]);
                self.call(Function::Free);
            }
            Step::FreeNull => {
                self.put(&[0x31, 0xFF]);
                self.call(Function::Free);
            }
            Step::FreeStack => {
                self.put(&[0x48, 0x89, 0xE7]); // mov rdi, rsp
                self.call(Function::Free);
            }
            Step::Fwritten(count) => {
                self.stream(0x0D, Function::Stdout);
                self.put(&[0x48, 0x89, 0xEF, 0xBE, 1, 0, 0, 0, 0xBA]); // mov rdi, rbp; mov esi, 1; mov edx
                self.put(&count.to_le_bytes());
                self.call(Function::Fwrite);
            }
            Step::PutsBlock => {
                self.put(&[0x48, 0x89, 0xEF]); // mov rdi, rbp
                self.call(Function::Puts);
                self.take();
            }
            Step::FputsBlock => {
                self.stream(0x35, Function::Stdout);
                self.put(&[0x48, 0x89, 0xEF]);
                self.call(Function::Fputs);
                self.take();
            }
            Step::PrintfBlock => {
                self.text(0x3D, b"x%sy");
                self.put(&[0x48, 0x89, 0xEE, 0x31, 0xC0]); // mov rsi, rbp; xor eax, eax
                self.call(Function::Printf);
                self.take();
            }
            Step::Snprintf(size) => self.formatted(Some(size)),
            Step::Sprintf => self.formatted(None),
            Step::Long(text, base) => self.converted(Function::Strtol, text, Some(base), b"%ld %ld %d\n"),
            Step::Unsigned(text, base) => self.converted(Function::Strtoul, text, Some(base), b"%lu %ld %d\n"),
            Step::Whole(text) => self.converted(Function::Atoi, text, None, b"%d %d\n"),
            Step::Wider(text) => self.converted(Function::Atol, text, None, b"%ld %d\n"),
            Step::Duplicated(text) => {
                self.text(0x3D, text.as_bytes());
                self.call(Function::Strdup);
                self.put(&[0x48, 0x89, 0xC5]); // mov rbp, rax
            }
            Step::Environment(text) => {
                self.text(0x3D, text.as_bytes());
                self.put(&[0x49, 0x89, 0x3E]); // mov [r14], rdi
            }
            Step::Lookup(name) => {
                self.text(0x3D, name.as_bytes());
                self.call(Function::Getenv);
                self.put(&[0x48, 0x89, 0xC6]); // mov rsi, rax
                self.text(0x3D, b"[%s]\n");
                self.put(&[0x31, 0xC0]); // xor eax, eax
                self.call(Function::Printf);
            }
            Step::Unlink => {
                self.text(0x3D, STREAM);
                self.call(Function::Unlink);
            }
            Step::Fopen(mode) => {
                self.text(0x3D, STREAM);
                self.text(0x35, mode.as_bytes());
                self.call(Function::Fopen);
                self.put(&[0x49, 0x89, 0xC7]); // mov r15, rax
            }
            Step::Fdopen => {
                self.edi(1);
                self.text(0x35, b"w");
                self.call(Function::Fdopen);
                self.put(&[0x49, 0x89, 0xC7]);
            }
            Step::Adopt(flags, at, mode) => self.adopt(flags, at, mode),
            // xor eax, eax; test r15, r15; setne al; add ebx, eax
            Step::Opened => self.put(&[0x31, 0xC0, 0x4D, 0x85, 0xFF, 0x0F, 0x95, 0xC0, 0x01, 0xC3]),
            Step::Fileno => {
                self.put(&[0x4C, 0x89, 0xFF]); // mov rdi, r15
                self.call(Function::Fileno);
                self.take();
            }
            Step::Sent(text) => {
                self.text(0x3D, text.as_bytes());
                self.put(&[0x4C, 0x89, 0xFE]); // mov rsi, r15
                self.call(Function::Fputs);
                self.take();
            }
            Step::Filled(count) => {
                self.put(&[0x48, 0x89, 0xEF, 0xBE, 1, 0, 0, 0, 0xBA]); // mov rdi, rbp; mov esi, 1; mov edx
                self.put(&count.to_le_bytes());
                self.put(&[0x4C, 0x89, 0xF9]); // mov rcx, r15
                self.call(Function::Fwrite);
                self.take();
            }
            Step::Recorded(value) => {
                self.put(&[0x4C, 0x89, 0xFF]);
                self.text(0x35, b"n=%d\n");
                self.put(&[0xBA]); // mov edx, value
                self.put(&value.to_le_bytes());
                self.put(&[0x31, 0xC0]);
                self.call(Function::Fprintf);
                self.take();
            }
            Step::Fputc(byte) => {
                self.edi(byte);
                self.put(&[0x4C, 0x89, 0xFE]);
                self.call(Function::Fputc);
                self.take();
            }
            Step::Emptied => {
                self.put(&[0x4C, 0x89, 0xFF]);
                self.call(Function::Fflush);
                self.take();
            }
            Step::Fclose => {
                self.put(&[0x4C, 0x89, 0xFF]);
                self.call(Function::Fclose);
                self.take();
            }
            Step::Peek => self.peek(),
            Step::Get => {
                self.stream_in();
                self.call(Function::Fgetc);
                self.put(&[0x48, 0x63, 0xF0]); // movsxd rsi, eax
                self.show(b"%ld;");
            }
            Step::Line(size) => {
                self.put(&[0x48, 0x83, 0xEC, 0x40, 0x48, 0x89, 0xE7, 0xBE]); // sub rsp, 64; mov rdi, rsp; mov esi
                self.put(&size.to_le_bytes());
                self.put(&[0x4C, 0x89, 0xFA]); // mov rdx, r15
                self.call(Function::Fgets);
                self.put(&[0x48, 0x89, 0xC6]); // mov rsi, rax
                self.show(b"%s;");
                self.put(&[0x48, 0x83, 0xC4, 0x40]); // add rsp, 64
            }
            Step::Take(size, count) => {
                self.put(&[0x48, 0x81, 0xEC, 0x00, 0x40, 0x00, 0x00, 0x48, 0x89, 0xE7]); // sub rsp, 16384; mov rdi, rsp
                self.put(&[0xC7, 0x04, 0x24, b'.', b'.', b'.', b'.', 0xBE]); // mov dword [rsp], "...."; mov esi
                self.put(&size.to_le_bytes());
                self.put(&[0xBA]); // mov edx
                self.put(&count.to_le_bytes());
                self.put(&[0x4C, 0x89, 0xF9]); // mov rcx, r15
                self.call(Function::Fread);
                self.put(&[0x48, 0x89, 0xC6]);
                self.show(b"%ld;");
                self.put(&[0x48, 0x89, 0xE6]); // mov rsi, rsp
                self.text(0x3D, b"%.4s;");
                self.put(&[0x31, 0xC0]);
                self.call(Function::Printf);
                self.put(&[0x48, 0x81, 0xC4, 0x00, 0x40, 0x00, 0x00]); // add rsp, 16384
            }
            Step::Seek2(offset, whence) => {
                self.stream_in();
                self.put(&[0x48, 0xC7, 0xC6]); // mov rsi, offset
                self.put(&offset.to_le_bytes());
                self.put(&[0xBA, whence, 0, 0, 0]);
                self.call(Function::Fseek);
                self.put(&[0x48, 0x63, 0xF0]);
                self.show(b"%ld;");
            }
            Step::Tell => {
                self.stream_in();
                self.call(Function::Ftell);
                self.put(&[0x48, 0x89, 0xC6]);
                self.show(b"%ld;");
            }
            Step::Offset => {
                self.stream_in();
                self.call(Function::Fileno);
                self.put(&[0x89, 0xC7, 0x31, 0xF6, 0xBA, 1, 0, 0, 0]); // mov edi, eax; xor esi, esi; mov edx, SEEK_CUR
                self.call(Function::Lseek);
                self.put(&[0x48, 0x89, 0xC6]);
                self.show(b"@%ld;");
            }
            Step::AtEnd | Step::Failed => {
                self.stream_in();
                self.call(if matches!(step, Step::AtEnd) { Function::Feof } else { Function::Ferror });
                self.put(&[0x48, 0x63, 0xF0]);
                self.show(b"%ld;");
            }
            Step::Later(name, after) => self.later(name, after),
            // (no code, only bytes behind a jump: they tell the files of two inputs apart)
            Step::Input(text, times) => {
                self.put(&[0xE9]);
                self.put(&u32::try_from(text.len().saturating_add(4)).unwrap_or(u32::MAX).to_le_bytes());
                self.put(&times.to_le_bytes());
                self.put(text.as_bytes());
            }
            Step::UseOutput(fd) => {
                self.stream(0x3D, if fd == 1 { Function::Stdout } else { Function::Stderr });
                self.put(&[0x49, 0x89, 0xFF]); // mov r15, rdi
            }
            Step::TallyFailed => {
                self.stream_in();
                self.call(Function::Ferror);
                self.take();
            }
            Step::UseStdin => {
                self.stream(0x3D, Function::Stdin);
                self.put(&[0x49, 0x89, 0xFF]); // mov r15, rdi
            }
            Step::Getchar => {
                self.call(Function::Getchar);
                self.put(&[0x48, 0x63, 0xF0]); // movsxd rsi, eax
                self.show(b"%ld;");
            }
            Step::Unget(value) => {
                self.put(&[0xBF]); // mov edi, value
                self.put(&value.to_le_bytes());
                self.put(&[0x4C, 0x89, 0xFE]); // mov rsi, r15
                self.call(Function::Ungetc);
                self.put(&[0x48, 0x63, 0xF0]); // movsxd rsi, eax
                self.show(b"%ld;");
            }
            Step::Net(operations) => self.net(operations),
            Step::ReadInput(size) => {
                self.put(&[0x48, 0x83, 0xEC, 0x40, 0xC7, 0x04, 0x24, b'.', b'.', b'.', b'.']); // sub rsp, 64; mov dword [rsp], "...."
                self.put(&[0x31, 0xFF, 0x48, 0x89, 0xE6, 0xBA]); // xor edi, edi; mov rsi, rsp; mov edx
                self.put(&size.to_le_bytes());
                self.call(Function::Read);
                self.put(&[0x48, 0x89, 0xC6]); // mov rsi, rax
                self.show(b"%ld;");
                self.put(&[0x48, 0x89, 0xE6]); // mov rsi, rsp
                self.text(0x3D, b"%.4s;");
                self.put(&[0x31, 0xC0]);
                self.call(Function::Printf);
                self.put(&[0x48, 0x83, 0xC4, 0x40]); // add rsp, 64
            }
            Step::Sorted(count, keys) => self.sorted(count, keys),
            Step::Abort => self.call(Function::Abort),
            Step::StackFail => self.call(Function::StackFail),
            Step::Add(value) => {
                self.put(&[0x81, 0xC3]); // add ebx, value
                self.put(&value.to_le_bytes());
            }
        }
    }

    /// add 1 to ebx when `set` (0x94 equal, 0x95 differ) holds of what two calls gave
    fn compare(&mut self, first: Function, second: Function, set: u8) {
        self.call(first);
        self.put(&[0x89, 0xC5]); // mov ebp, eax
        self.call(second);
        // cmp eax, ebp; mov eax, 0; sete/setne al; add ebx, eax
        self.put(&[0x39, 0xE8, 0xB8, 0, 0, 0, 0, 0x0F, set, 0xC0, 0x01, 0xC3]);
    }
}

fn long(length: usize) -> u64 {
    u64::try_from(length).unwrap_or(u64::MAX)
}

/// The code of `main(argc, argv, envp, apple)`.
fn main_of(steps: &[Step]) -> Vec<u8> {
    let mut code = Code::default();
    // push rbx, rbp, r12..r15; sub rsp, 8 (RSP is a multiple of 16 at every call)
    code.put(&[0x53, 0x55, 0x41, 0x54, 0x41, 0x55, 0x41, 0x56, 0x41, 0x57, 0x48, 0x83, 0xEC, 0x08]);
    // mov r12, rdi; mov r13, rsi; mov r14, rdx; mov r15, rcx; xor ebx, ebx
    code.put(&[0x49, 0x89, 0xFC, 0x49, 0x89, 0xF5, 0x49, 0x89, 0xD6, 0x49, 0x89, 0xCF, 0x31, 0xDB]);
    for step in steps {
        code.step(*step);
    }
    // mov eax, ebx; add rsp, 8; pop r15..r12, rbp, rbx; ret
    code.put(&[0x89, 0xD8, 0x48, 0x83, 0xC4, 0x08, 0x41, 0x5F, 0x41, 0x5E, 0x41, 0x5D, 0x41, 0x5C, 0x5D, 0x5B, 0xC3]);
    code.0
}

/// `bytes` at `at` of `file`, which grows to hold them.
fn put_at(file: &mut Vec<u8>, at: u64, bytes: &[u8]) {
    let at = usize::try_from(at).unwrap_or(usize::MAX);
    let end = at.saturating_add(bytes.len());
    if file.len() < end {
        file.resize(end, 0);
    }
    file.iter_mut().skip(at).zip(bytes).for_each(|(to, byte)| *to = *byte);
}

fn words(out: &mut Vec<u8>, values: &[u32]) {
    values.iter().for_each(|value| out.extend_from_slice(&value.to_le_bytes()));
}

fn longs(out: &mut Vec<u8>, values: &[u64]) {
    values.iter().for_each(|value| out.extend_from_slice(&value.to_le_bytes()));
}

/// A load command: its number, its size (a multiple of 8) and `body`.
fn command(id: u32, body: &[u8]) -> Vec<u8> {
    let size = body.len().next_multiple_of(8).saturating_add(8);
    let mut out = Vec::new();
    words(&mut out, &[id, u32::try_from(size).unwrap_or(u32::MAX)]);
    out.extend_from_slice(body);
    out.resize(size, 0);
    out
}

fn name16(name: &str) -> [u8; 16] {
    let mut out = [0; 16];
    out.iter_mut().zip(name.bytes()).for_each(|(to, byte)| *to = byte);
    out
}

/// A section of a segment: names, address, size, offset in the file, flags.
struct Section {
    name: &'static str,
    at: u64,
    size: u64,
    flags: u32,
}

/// LC_SEGMENT_64: name, [vmaddr, vmsize, fileoff, filesize], rights, flags, its sections.
fn segment(name: &str, place: [u64; 4], rights: u32, flags: u32, sections: &[Section]) -> Vec<u8> {
    let mut body = name16(name).to_vec();
    longs(&mut body, &place);
    words(&mut body, &[rights, rights, u32::try_from(sections.len()).unwrap_or(u32::MAX), flags]);
    for section in sections {
        body.extend_from_slice(&name16(section.name));
        body.extend_from_slice(&name16(name));
        longs(&mut body, &[BASE.saturating_add(section.at), section.size]);
        let offset = u32::try_from(section.at).unwrap_or(u32::MAX);
        words(&mut body, &[offset, 3, 0, 0, section.flags, 0, 0, 0]);
    }
    command(0x19, &body)
}

/// The slots, and the blob of `dyld_chained_fixups_header` that says what dyld writes in them.
fn fixups(text: u64, missing: u64, local: bool) -> (Vec<u8>, Vec<u8>) {
    let mut names = vec![0];
    let mut imports = Vec::new();
    let mut slots = Vec::new();
    let own = [text, missing];
    let count = FUNCTIONS.len();
    for (number, (_, name)) in (0_u32..).zip(FUNCTIONS) {
        let at = u32::try_from(names.len()).unwrap_or(u32::MAX);
        names.extend_from_slice(name.as_bytes());
        names.push(0);
        // (the first library)
        words(&mut imports, &[1 | at << 9]);
        // (a bind; the next slot is 2 words of 4 bytes further)
        longs(&mut slots, &[1 << 63 | 2 << 51 | u64::from(number)]);
    }
    for (number, offset) in (count.saturating_add(1)..).zip(own) {
        let next = if number == SLOT_COUNT { 0 } else { 2 << 51 };
        longs(&mut slots, &[offset | next]);
    }
    // (the thunk of the descriptors is bound in `__DATA`, not in a slot)
    let count = if local {
        let at = u32::try_from(names.len()).unwrap_or(u32::MAX);
        names.extend_from_slice(b"__tlv_bootstrap\0");
        words(&mut imports, &[1 | at << 9]);
        count.saturating_add(1)
    } else {
        count
    };
    // the header of 28 bytes, padded; the table of the four or five segments; one of 24 bytes
    // for each segment with pointers that dyld writes
    let (starts, table) = (32_u32, 24_u32);
    let data = if local { 24 } else { 0 };
    let entries = starts.saturating_add(table).saturating_add(24).saturating_add(data);
    let strings = entries.saturating_add(u32::try_from(imports.len()).unwrap_or(u32::MAX));
    let mut blob = Vec::new();
    words(&mut blob, &[0, starts, entries, strings, u32::try_from(count).unwrap_or(u32::MAX), 1, 0, 0]);
    if local {
        words(&mut blob, &[5, 0, 0, table, table.saturating_add(24), 0]);
    } else {
        words(&mut blob, &[4, 0, 0, table, 0, 0]);
    }
    // size, page size 0x1000 and pointer format 6 (offsets), the segment's offset, no
    // weak pointers, one page whose first slot is at its start
    words(&mut blob, &[24, 0x0006_1000]);
    longs(&mut blob, &[SLOTS]);
    words(&mut blob, &[0, 1]);
    if local {
        words(&mut blob, &[24, 0x0006_1000]);
        longs(&mut blob, &[locals::DATA]);
        words(&mut blob, &[0, 1]);
    }
    blob.extend_from_slice(&imports);
    blob.extend_from_slice(&names);
    (slots, blob)
}

/// The file whose `main` is `code`.
/// `local` is what the program has of thread-local variables, which have a `__DATA` of their own:
/// `None` for none, else whether the header says that it has them.
fn file(code: &[u8], local: Option<bool>) -> Vec<u8> {
    // MH_NOUNDEFS, MH_DYLDLINK, MH_TWOLEVEL, MH_PIE, and MH_HAS_TLV_DESCRIPTORS
    let flags = 0x0020_0085 | if local == Some(true) { 0x0080_0000 } else { 0 };
    let local = local.is_some();
    let linkedit = if local { locals::DATA.saturating_add(PAGE) } else { LINKEDIT };
    let text = CODE.saturating_add(long(code.len()));
    let missing = text.saturating_add(long(TEXT.len()));
    let (slots, blob) = fixups(text, missing, local);
    let symbols = linkedit.saturating_add(long(blob.len()).next_multiple_of(8));
    let strings = symbols;
    let end = strings.saturating_add(8);
    let linkedit_size = end.saturating_sub(linkedit);
    let number = |value: u64| u32::try_from(value).unwrap_or(u32::MAX);
    let commands = [
        segment("__PAGEZERO", [0, BASE, 0, 0], 0, 0, &[]),
        segment("__TEXT", [BASE, PAGE, 0, PAGE], 5, 0, &[Section { name: "__text", at: CODE, size: long(code.len()), flags: 0x8000_0400 }]),
        segment("__DATA_CONST", [BASE.saturating_add(SLOTS), PAGE, SLOTS, PAGE], 3, 0x10, &[Section { name: "__got", at: SLOTS, size: long(slots.len()), flags: 0 }]),
        segment("__LINKEDIT", [BASE.saturating_add(linkedit), PAGE, linkedit, linkedit_size], 1, 0, &[]),
        command(0x8000_0034, &[number(linkedit), number(long(blob.len()))].map(u32::to_le_bytes).concat()),
        // LC_SYMTAB: no symbols, an empty string table
        command(2, &[number(symbols), 0, number(strings), 8].map(u32::to_le_bytes).concat()),
        command(0xB, &[0; 72]),
        command(0xE, b"\x0c\0\0\0/usr/lib/dyld\0"),
        command(0x1B, b"kikizake-dynamic"),
        // LC_BUILD_VERSION: macOS, at least 13.0, SDK 13.0, no tools
        command(0x32, &[1, 0x000D_0000, 0x000D_0000, 0].map(u32::to_le_bytes).concat()),
        command(0x8000_0028, &[CODE, 0].map(u64::to_le_bytes).concat()),
        command(0xC, b"\x18\0\0\0\x02\0\0\0\0\0\x01\0\0\0\x01\0/usr/lib/libSystem.B.dylib\0"),
    ];
    let mut commands = commands.to_vec();
    if local {
        // (before `__LINKEDIT`)
        commands.insert(3, locals::segment_of());
    }
    let count = u32::try_from(commands.len()).unwrap_or(u32::MAX);
    let commands = commands.concat();
    let mut out = Vec::new();
    // MH_EXECUTE
    words(&mut out, &[0xFEED_FACF, 0x0100_0007, 3, 2, count, u32::try_from(commands.len()).unwrap_or(u32::MAX), flags, 0]);
    out.extend_from_slice(&commands);
    put_at(&mut out, CODE, code);
    put_at(&mut out, text, TEXT);
    put_at(&mut out, missing, MISSING);
    put_at(&mut out, SLOTS, &slots);
    if local {
        put_at(&mut out, locals::DATA, &locals::bytes(long(FUNCTIONS.len())));
    }
    put_at(&mut out, linkedit, &blob);
    put_at(&mut out, end.saturating_sub(1), &[0]);
    out
}

#[cfg(test)]
mod tests {
    use super::{CASES, CODE, FUNCTIONS, MISSING_SLOT, SLOT_COUNT, SLOTS, TEXT_SLOT, long, main_of};

    /// A function added to the table takes a slot of its own, not that of the written text.
    #[test]
    fn no_function_takes_the_slot_of_a_text() {
        let functions = u32::try_from(FUNCTIONS.len()).unwrap_or(u32::MAX);
        assert_eq!((TEXT_SLOT, MISSING_SLOT), (functions, functions.saturating_add(1)));
        assert_eq!(SLOT_COUNT, FUNCTIONS.len().saturating_add(2));
    }

    /// The code of a `main` ends before the slots, or dyld's writes would land in it.
    #[test]
    fn the_code_of_every_case_fits() {
        for (name, steps) in CASES {
            assert!(CODE.saturating_add(long(main_of(steps).len())).saturating_add(64) <= SLOTS, "{name}");
        }
    }
}

/// The file of the case that does `steps`.
fn program(steps: &[Step]) -> Vec<u8> {
    let local = steps.iter().find_map(|step| if let Step::Locals(what) = step { Some(!matches!(what, Locals::Unflagged)) } else { None });
    file(&main_of(steps), local)
}

fn files() -> Vec<(String, Vec<u8>)> {
    CASES.iter().map(|(name, steps)| ((*name).to_owned(), program(steps))).collect()
}

/// The case file.
pub fn cases() -> String {
    // (an `input <times> <hex>` line before the run of a case that has standard input)
    let mut out = String::new();
    let mut input = None;
    for line in described("dynamic", files()).lines() {
        if let Some(name) = line.strip_prefix("case ") {
            input = CASES.iter().find(|(known, _)| *known == name).and_then(|(_, steps)| {
                steps.iter().find_map(|step| if let Step::Input(text, times) = step { Some((*text, *times)) } else { None })
            });
        }
        if line == "run"
            && let Some((text, times)) = input
        {
            let hex: String = text.bytes().map(|byte| format!("{byte:02x}")).collect();
            out.push_str(&format!("input {times} {hex}").trim_end());
            out.push('\n');
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// What a program does: what reaches the pipe that is its standard output, and how it ends.
struct Run {
    shown: Vec<u8>,
    status: u32,
    errno: u32,
    /// whether syslog was called
    logged: bool,
    /// the descriptors that are the pipe
    pipe: Vec<u8>,
    /// what stdout holds back
    held: Vec<u8>,
    /// the block's bytes, and whether it is there
    block: Vec<u8>,
    kept: bool,
    /// the entry that was put into envp
    environment: Option<&'static str>,
    posix: [bool; 6],
    /// what rand gave last, 0 before the first call
    random: u64,
    /// what atexit was given, the last one last
    later: Vec<(&'static str, After)>,
    /// the stream's file, when it is there, and the open stream
    disk: Option<Vec<u8>>,
    stream: Option<Stream>,
    /// the descriptor of stdout or stderr when the steps of a stream are on it, and the ferror
    /// flags of the two
    output: Option<u8>,
    failed: [bool; 2],
    /// standard input, and how much of its pipe was read
    input: Vec<u8>,
    taken: usize,
}

/// An open stream other than stdout: where it writes, and what it holds back.
struct Stream {
    target: Target,
    writes: bool,
    reads: bool,
    held: Vec<u8>,
    /// where the descriptor is, what was read and not yet taken, and the flags
    offset: usize,
    appends: bool,
    ahead: Vec<u8>,
    /// how much the last read brought
    read: usize,
    ended: bool,
    failed: bool,
}

impl Stream {
    fn new(target: Target, writes: bool) -> Self {
        Self { target, writes, reads: !writes, held: Vec::new(), offset: 0, appends: false, ahead: Vec::new(), read: 0, ended: false, failed: false }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    File,
    Output,
    Input,
}

/// What a stream on a file holds back (the st_blksize of the volume).
const BLOCK: usize = 4096;
const EEXIST: u32 = 17;

/// What stdout holds back when it is a pipe.
const BUFFER: usize = 16384;
const BIG_PIPE: usize = 65536;

/// POSIX's dirname
fn parent(path: &str) -> String {
    let rooted = path.starts_with('/');
    let trimmed = path.trim_end_matches('/');
    let directory = trimmed.rsplit_once('/').map_or("", |(directory, _)| directory.trim_end_matches('/'));
    match directory {
        "" if rooted => "/".to_owned(),
        "" => ".".to_owned(),
        directory => directory.to_owned(),
    }
}

const EBADF: u32 = 9;
/// where the types start in _DefaultRuneLocale
const RUNE_TYPES: u32 = 60;
/// the 768 words of _DefaultRuneLocale from the types on (the types, the lower cases, the upper
/// cases), in hex as macOS printed them
const RUNES: &str = include_str!("runes.txt");
/// macOS's sys_errlist, one message a line in the order of errno (data, not prose: ENOSYS's text
/// reads like an excuse)
const MESSAGES: &str = include_str!("errlist.txt");

const ENOENT: u32 = 2;
const ESPIPE: u32 = 29;
const ENOMEM: u32 = 12;
const EINVAL: u32 = 22;
const ENOTDIR: u32 = 20;
const ENOTTY: u32 = 25;
const ERANGE: u32 = 34;
/// The path that runner/loads.py executes begins so.
const DIRECTORY: &[u8] = b"/private/tmp/kikizake-loads/";

impl Run {
    fn write(&mut self, fd: u8, bytes: &[u8]) {
        if self.pipe.contains(&fd) {
            self.shown.extend_from_slice(bytes);
        } else {
            self.errno = EBADF;
        }
    }

    /// One piece that stdio hands to stdout. A held buffer is filled and written when more
    /// comes; with nothing held, whole buffers are written from the piece itself. The buffer is
    /// made with fstat of the descriptor, which leaves EBADF when it is closed.
    fn print(&mut self, mut bytes: &[u8]) {
        if !self.pipe.contains(&1) {
            self.errno = EBADF;
        }
        while !bytes.is_empty() {
            let space = BUFFER.saturating_sub(self.held.len());
            if !self.held.is_empty() && bytes.len() > space {
                let (filling, rest) = bytes.split_at(space);
                self.held.extend_from_slice(filling);
                let full = std::mem::take(&mut self.held);
                self.write(1, &full);
                bytes = rest;
            } else if self.held.is_empty() && bytes.len() >= BUFFER {
                let whole = bytes.len().checked_div(BUFFER).map_or(0, |count| count.saturating_mul(BUFFER));
                let (direct, rest) = bytes.split_at(whole);
                self.write(1, direct);
                bytes = rest;
            } else {
                self.held.extend_from_slice(bytes);
                bytes = &[];
            }
        }
    }

    /// Writes what stdout holds; 0, or -1 when its descriptor is closed.
    /// The ferror flag of the standard stream that the steps are on.
    fn flag(&mut self) -> Option<&mut bool> {
        let at = usize::from(self.output?.checked_sub(1)?);
        self.failed.get_mut(at)
    }

    /// fputs on stdout or stderr: what it answers.
    fn sent(&mut self, fd: u8, text: &[u8]) -> u32 {
        if fd == 1 {
            self.print(text);
        } else if self.pipe.contains(&fd) {
            self.write(fd, text);
        } else {
            self.errno = EBADF;
            if let Some(flag) = self.flag() {
                *flag = true;
            }
            return u32::MAX;
        }
        u32::try_from(text.len()).unwrap_or(u32::MAX)
    }

    /// fclose of stdout or stderr: it writes what is held and closes the descriptor.
    fn closed(&mut self, fd: u8) -> u32 {
        if fd == 1 {
            self.flush();
        }
        if !self.pipe.contains(&fd) {
            self.errno = EBADF;
            return u32::MAX;
        }
        self.pipe.retain(|open| *open != fd);
        0
    }

    fn flush(&mut self) -> u32 {
        let held = std::mem::take(&mut self.held);
        if held.is_empty() {
            return 0;
        }
        let open = self.pipe.contains(&1);
        self.write(1, &held);
        if !open && let Some(failed) = self.failed.first_mut() {
            *failed = true;
        }
        if open { 0 } else { u32::MAX }
    }

    /// A block of `size` bytes of 0, or none (ENOMEM) when no machine has that much.
    fn allocate(&mut self, size: u64) {
        match usize::try_from(size).ok().filter(|size| *size <= 1 << 30) {
            Some(size) => {
                self.block = vec![0; size];
                self.kept = true;
            }
            None => {
                self.block = Vec::new();
                self.kept = false;
                self.errno = ENOMEM;
            }
        }
    }

    /// "n=12345" with its 0, cut to `size`, over 8 bytes of '.'.
    fn format(&mut self, size: usize) {
        let text = b"n=12345";
        let mut buffer = *b"........";
        if size > 0 {
            let kept = text.len().min(size.saturating_sub(1));
            buffer.iter_mut().zip(text.iter().take(kept).chain([&0])).for_each(|(to, byte)| *to = *byte);
        }
        self.add(u32::try_from(text.len()).unwrap_or(u32::MAX));
        self.write(1, &buffer);
    }

    /// The block's bytes before its first 0.
    fn text_of_block(&self) -> Vec<u8> {
        self.block.iter().copied().take_while(|byte| *byte != 0).collect()
    }

    /// One printf, whose arguments stdio takes as one piece per part.
    /// timegm of these six fields: what it gives, then the nine fields, which are carried only
    /// when it takes them. Gives errno: macOS leaves EOVERFLOW behind a call that succeeds
    fn timegm(&mut self, [second, minute, hour, day, month, year]: [i32; 6]) -> i32 {
        let fields = Fields { second: second.into(), minute: minute.into(), hour: hour.into(), day: day.into(), month: month.into(), year: i64::from(year).saturating_add(1900), weekday: 0, yearday: 0 };
        if let Some(answer) = calendar::timegm(&fields) {
            self.answered(answer, &calendar::broken_down(answer));
            OVERFLOW
        } else {
            self.answered(-1, &fields);
            0
        }
    }

    /// what timegm gives for fields that gmtime_r made, then the nine fields
    /// setlocale with an empty environment: which of the six categories (collate, ctype,
    /// monetary, numeric, time, messages) were set to "POSIX" rather than "C"
    fn locale_of(&mut self, category: i32, name: Option<&str>) -> String {
        let invalid = format!("(null),{EINVAL};");
        let Ok(category) = usize::try_from(category) else { return invalid };
        if category > 6 {
            return invalid;
        }
        if let Some(name) = name {
            let posix = name == "POSIX";
            match category.checked_sub(1) {
                Some(at) => {
                    if let Some(slot) = self.posix.get_mut(at) {
                        *slot = posix;
                    }
                }
                None => self.posix = [posix; 6],
            }
        }
        let named = |posix: bool| if posix { "POSIX" } else { "C" };
        let text = match category.checked_sub(1) {
            Some(at) => named(self.posix.get(at).copied().unwrap_or(false)).to_owned(),
            None if self.posix.iter().all(|posix| *posix == self.posix[0]) => named(self.posix[0]).to_owned(),
            None => self.posix.map(named).join("/"),
        };
        format!("{text},0;")
    }

    fn shown_fields(&mut self, fields: &Fields) {
        self.answered(calendar::timegm(fields).unwrap_or(-1), fields);
    }

    /// what a call answered, then the nine fields
    fn answered(&mut self, answer: i64, fields: &Fields) {
        self.printed(&format!("{answer}:"));
        for field in [fields.second, fields.minute, fields.hour, fields.day, fields.month, fields.year.saturating_sub(1900), fields.weekday, fields.yearday, 0] {
            self.printed(&format!("{field},"));
        }
    }

    fn printed(&mut self, text: &str) {
        self.print(text.as_bytes());
    }

    fn sorted(&mut self, count: u8, keys: Keys) {
        let mut array: Vec<(u32, u8)> = (0..count).map(|at| (keys.key(at, count), at)).collect();
        let mut shown = Vec::new();
        sort(&mut array, 0, usize::from(count), 2_u32.saturating_mul(u32::from(count).checked_ilog2().unwrap_or(0)), &mut |left: (u32, u8), right: (u32, u8)| {
            shown.push(format!("{},{};", left.1, right.1));
            left.0.cmp(&right.0)
        });
        for text in shown {
            self.printed(&text);
        }
        for (_, at) in array {
            self.printed(&format!("{at} "));
        }
    }

    /// Up to `wanted` bytes of the stream, reading a block at a time; a read that finds
    /// nothing marks the end, and a stream that does not read fails.
    fn pull(&mut self, wanted: usize) -> Vec<u8> {
        let disk = self.disk.clone().unwrap_or_default();
        let Some(stream) = self.stream.as_mut() else {
            return Vec::new();
        };
        if !stream.reads {
            stream.failed = true;
            self.errno = EBADF;
            return Vec::new();
        }
        // (a stream for both writes what it holds before it reads)
        let held = std::mem::take(&mut stream.held);
        let mut out = Vec::new();
        if !held.is_empty() {
            let Some(mut taken) = self.stream.take() else {
                return out;
            };
            self.deliver(&mut taken, &held);
            self.stream = Some(taken);
            return self.pull(wanted);
        }
        while out.len() < wanted {
            if stream.ahead.is_empty() && stream.target == Target::Input {
                let rest = self.input.get(self.taken..).unwrap_or_default();
                if rest.is_empty() {
                    stream.ended = true;
                    break;
                }
                // (stdio reads as much as the pipe holds: 16 KiB, or 64 KiB once more than
                // that was written into it at once)
                let block = if self.input.len() > BUFFER { BIG_PIPE } else { BUFFER };
                let got = rest.get(..block).unwrap_or(rest);
                self.taken = self.taken.saturating_add(got.len());
                stream.ahead = got.to_vec();
            } else if stream.ahead.is_empty() {
                let rest = disk.get(stream.offset..).unwrap_or_default();
                if rest.is_empty() {
                    stream.ended = true;
                    break;
                }
                let got = rest.get(..BLOCK).unwrap_or(rest);
                stream.offset = stream.offset.saturating_add(got.len());
                stream.read = got.len();
                stream.ahead = got.to_vec();
            }
            let count = stream.ahead.len().min(wanted.saturating_sub(out.len()));
            out.extend(stream.ahead.drain(..count));
        }
        out
    }

    /// fgets into `size` bytes.
    fn line(&mut self, size: usize) -> Option<Vec<u8>> {
        if size == 0 {
            return None;
        }
        let mut line = Vec::new();
        while line.len() < size.saturating_sub(1) {
            let byte = self.pull(1);
            let Some(&byte) = byte.first() else {
                if line.is_empty() {
                    return None;
                }
                break;
            };
            line.push(byte);
            if byte == b'\n' {
                break;
            }
        }
        Some(line)
    }

    /// fseek: held bytes are written, what was read ahead is dropped.
    fn seek(&mut self, offset: i64, whence: u8) -> i32 {
        self.empty();
        if self.stream.as_ref().is_some_and(|stream| stream.target == Target::Input) {
            self.errno = ESPIPE;
            return -1;
        }
        let size = self.disk.as_ref().map_or(0, Vec::len);
        let Some(stream) = self.stream.as_mut() else {
            return -1;
        };
        let base = match whence {
            0 => Some(0),
            1 => Some(stream.offset.saturating_sub(stream.ahead.len())),
            2 => Some(size),
            _ => None,
        };
        let target = base.and_then(|base| usize::try_from(i64::try_from(base).ok()?.saturating_add(offset)).ok());
        let Some(target) = target else {
            self.errno = EINVAL;
            return -1;
        };
        stream.ended = false;
        // (a stream that writes moves the descriptor)
        if stream.writes {
            stream.offset = target;
            stream.ahead.clear();
            return 0;
        }
        // (within what was read, only the place in it moves)
        let start = stream.offset.saturating_sub(stream.read);
        if target >= start && target < stream.offset {
            let disk = self.disk.clone().unwrap_or_default();
            stream.ahead = disk.get(target..stream.offset).unwrap_or_default().to_vec();
            return 0;
        }
        // (else the block that holds the target is read, up to the target)
        let block = target.checked_rem(BLOCK).map_or(0, |rest| target.saturating_sub(rest));
        let disk = self.disk.clone().unwrap_or_default();
        let got = disk.get(block..).unwrap_or_default();
        let got = got.get(..BLOCK).unwrap_or(got);
        let skip = target.saturating_sub(block);
        stream.offset = block;
        stream.ahead.clear();
        stream.read = 0;
        if skip > 0 {
            if got.len() < skip {
                stream.offset = target;
            } else {
                stream.offset = block.saturating_add(got.len());
                stream.read = got.len();
                stream.ahead = got.get(skip..).unwrap_or_default().to_vec();
            }
        }
        0
    }

    /// fopen: "r", "w", "a", "wx"; anything else is EINVAL.
    fn open_stream(&mut self, mode: &str) {
        let update = mode.contains('+');
        let (writes, fresh) = match mode {
            "r" | "rb" => (false, false),
            "r+" | "rb+" | "r+b" => (true, false),
            "w" | "wx" | "wb" | "w+" | "w+x" => (true, true),
            "a" | "a+" => (true, false),
            _ => {
                self.stream = None;
                self.errno = EINVAL;
                return;
            }
        };
        let refused = match (&self.disk, mode) {
            (None, "r" | "rb" | "r+" | "rb+" | "r+b") => Some(ENOENT),
            (Some(_), "wx" | "w+x") => Some(EEXIST),
            _ => None,
        };
        if let Some(error) = refused {
            self.stream = None;
            self.errno = error;
            return;
        }
        if fresh || self.disk.is_none() {
            self.disk = Some(Vec::new());
        }
        // (a stream that appends starts at the end)
        let appends = mode.starts_with('a');
        let offset = if appends { self.disk.as_ref().map_or(0, Vec::len) } else { 0 };
        self.stream = Some(Stream { appends, offset, reads: update || !writes, ..Stream::new(Target::File, writes) });
    }

    fn adopt_stream(&mut self, flags: Option<u8>, at: u8, mode: &str) {
        self.stream = None;
        let Some(flags) = flags else {
            self.errno = EBADF;
            return;
        };
        let writes = mode.starts_with('w');
        // (the access mode: 0 reads, 1 writes, 2 both)
        let allowed = flags & 3 == 2 || flags & 3 == u8::from(writes);
        if !allowed {
            self.errno = EINVAL;
            return;
        }
        self.stream = Some(Stream { offset: usize::from(at), reads: !writes, ..Stream::new(Target::File, writes) });
    }

    /// Writes to where the stream writes.
    fn deliver(&mut self, stream: &mut Stream, bytes: &[u8]) {
        match stream.target {
            Target::File => {
                let disk = self.disk.get_or_insert_default();
                if stream.appends {
                    stream.offset = disk.len();
                }
                let end = stream.offset.saturating_add(bytes.len());
                disk.resize(disk.len().max(end), 0);
                disk.iter_mut().skip(stream.offset).zip(bytes).for_each(|(to, byte)| *to = *byte);
                stream.offset = end;
            }
            Target::Output => self.write(1, bytes),
            // (a stream of standard input does not write)
            Target::Input => {}
        }
    }

    /// One piece of stdio to the stream, which gives `gave` when it takes it and EOF when it
    /// does not write.
    fn send(&mut self, mut bytes: &[u8], gave: usize) -> u32 {
        let Some(mut stream) = self.stream.take() else {
            return u32::MAX;
        };
        if !stream.writes {
            self.errno = EBADF;
            self.stream = Some(stream);
            return u32::MAX;
        }
        // (writing drops what was read ahead: the descriptor stays past it)
        if stream.reads {
            stream.ahead.clear();
            stream.ended = false;
        }
        // (a pipe's buffer is 16384, a file's the block of its volume)
        let size = if stream.target == Target::File { BLOCK } else { BUFFER };
        while !bytes.is_empty() {
            let space = size.saturating_sub(stream.held.len());
            if !stream.held.is_empty() && bytes.len() > space {
                let (filling, rest) = bytes.split_at(space);
                stream.held.extend_from_slice(filling);
                let full = std::mem::take(&mut stream.held);
                self.deliver(&mut stream, &full);
                bytes = rest;
            } else if stream.held.is_empty() && bytes.len() >= size {
                let whole = bytes.len().checked_div(size).map_or(0, |count| count.saturating_mul(size));
                let (direct, rest) = bytes.split_at(whole);
                self.deliver(&mut stream, direct);
                bytes = rest;
            } else {
                stream.held.extend_from_slice(bytes);
                bytes = &[];
            }
        }
        self.stream = Some(stream);
        u32::try_from(gave).unwrap_or(u32::MAX)
    }

    /// Writes what the stream holds.
    fn empty(&mut self) {
        if let Some(mut stream) = self.stream.take() {
            let held = std::mem::take(&mut stream.held);
            if !held.is_empty() {
                self.deliver(&mut stream, &held);
            }
            self.stream = Some(stream);
        }
    }

    /// fflush of a stream for both that has read ahead: the descriptor goes back to where
    /// the stream is.
    fn rewind(&mut self) {
        if let Some(stream) = self.stream.as_mut()
            && stream.reads
            && stream.writes
        {
            stream.offset = stream.offset.saturating_sub(stream.ahead.len());
            stream.ahead.clear();
        }
    }

    /// What exit and abort write: stdout, then the other streams.
    /// exit: the functions of atexit, the last first, then what the streams hold.
    fn exit(&mut self, mut status: u32) -> String {
        while let Some((name, after)) = self.later.pop() {
            self.print(name.as_bytes());
            self.print(b"\n");
            match after {
                After::Return => {}
                // (exit in such a function goes on with the ones that are left)
                After::Exit(new) => status = u32::from(new),
                After::Quit(new) => return format!("exit {new}"),
                After::Register => self.later.push(("inner", After::Return)),
            }
        }
        self.leave();
        format!("exit {}", status & 0xFF)
    }

    fn leave(&mut self) {
        self.flush();
        self.empty();
    }

    fn add(&mut self, value: u32) {
        self.status = self.status.wrapping_add(value);
    }

    /// The step, and Some(how the process ended) if it did.
    fn step(&mut self, step: Step) -> Option<String> {
        match step {
            Step::Write(fd) => self.write(fd, TEXT),
            // (a function is entered 8 bytes below a multiple of 16)
            Step::Alignment => self.status = self.status.wrapping_add(8),
            // (argc is 1 and the environment is empty)
            Step::Arguments => self.status = self.status.wrapping_add(16),
            Step::NoEnvironment | Step::SameUser | Step::OwnProcess => self.status = self.status.wrapping_add(1),
            Step::Argument(count) => self.write(1, DIRECTORY.get(..usize::from(count)).unwrap_or(DIRECTORY)),
            Step::Apple(count) => {
                let apple = [b"executable_path=".as_slice(), DIRECTORY].concat();
                self.write(1, apple.get(..usize::from(count)).unwrap_or(&apple));
            }
            // (nothing is written to the process's descriptors; the first call leaves EINVAL,
            // the later ones keep errno)
            Step::Syslog(..) => {
                if !std::mem::replace(&mut self.logged, true) {
                    self.errno = EINVAL;
                }
            }
            Step::Errno => self.status = self.status.wrapping_add(self.errno),
            Step::BadWrite => self.errno = EBADF,
            Step::Seek => self.errno = ESPIPE,
            Step::OpenMissing => self.errno = ENOENT,
            // (the lowest free descriptor is 3)
            Step::Duplicate => {
                self.pipe.push(3);
                self.write(3, TEXT);
            }
            Step::DuplicateTo => {
                self.pipe.push(9);
                self.write(9, TEXT);
            }
            Step::Close(fd) => self.pipe.retain(|open| *open != fd),
            // (exit and abort write what stdout holds; _exit and a fault do not)
            Step::Exit(status) => {
                return Some(self.exit(u32::from(status)));
            }
            Step::ExitNow(status) => return Some(format!("exit {status}")),
            Step::Join => self.pipe.push(2),
            Step::Puts => {
                self.print(b"out\n");
                self.add(10);
            }
            Step::Putchar(byte) => {
                self.print(&[byte]);
                self.add(u32::from(byte));
            }
            Step::Printf(value) => {
                let text = format!("n={value}\n");
                self.print(text.as_bytes());
                self.add(u32::try_from(text.len()).unwrap_or(u32::MAX));
            }
            Step::Wide(width) => {
                let text = format!("{:>width$}", 7, width = usize::try_from(width).unwrap_or(usize::MAX));
                text.as_bytes().chunks(16).for_each(|piece| self.print(piece));
            }
            Step::Fputs => {
                self.print(b"put\n");
                self.add(4);
            }
            Step::Fwrite => {
                self.print(b"write\n");
                self.add(3);
            }
            // (stderr holds nothing back)
            Step::Complain => {
                self.write(2, b"e5\n");
                self.add(3);
            }
            Step::Flush(one) => {
                if !one {
                    self.empty();
                    self.rewind();
                }
                let value = self.flush();
                self.add(value);
            }
            // (`__DATA_CONST` is read only once dyld has written it: SIGBUS)
            Step::StoreSlot => return Some("signal 10".to_owned()),
            Step::Add(value) => self.status = self.status.wrapping_add(value),
            Step::Guard => self.status = self.status.wrapping_add(1),
            // (the first bytes that differ, as unsigned numbers, subtracted: 'h' and '\n')
            Step::Compare(_, forward) => {
                let difference = u32::from(b'h').wrapping_sub(u32::from(b'\n'));
                self.status = self.status.wrapping_add(if forward { difference } else { difference.wrapping_neg() });
            }
            Step::Length => self.status = self.status.wrapping_add(u32::try_from(MISSING.len()).unwrap_or(u32::MAX).wrapping_sub(1)),
            // (SIGABRT)
            Step::Abort => {
                self.leave();
                return Some("signal 6".to_owned());
            }
            Step::StackFail => return Some("signal 6".to_owned()),
            Step::Malloc(size) => self.allocate(size),
            Step::Calloc(count, size) => self.allocate(count.checked_mul(size).unwrap_or(u64::MAX)),
            Step::Realloc(size, from_nothing) => {
                let old = if from_nothing { Vec::new() } else { self.block.clone() };
                self.allocate(size);
                self.block.iter_mut().zip(old).for_each(|(to, byte)| *to = byte);
            }
            Step::Nonzero => self.add(u32::from(self.kept)),
            Step::Aligned | Step::FreeNull => {}
            Step::Fill(byte, count) => {
                let count = usize::try_from(count).unwrap_or(usize::MAX);
                self.block.iter_mut().take(count).for_each(|to| *to = byte);
            }
            Step::Show(count) => {
                let count = usize::try_from(count).unwrap_or(usize::MAX);
                let bytes = self.block.get(..count).unwrap_or(&self.block).to_vec();
                self.write(1, &bytes);
            }
            Step::Free => {
                if self.kept {
                    self.kept = false;
                } else {
                    self.flush();
                    return Some("signal 6".to_owned());
                }
            }
            Step::FreeStack => {
                self.flush();
                return Some("signal 6".to_owned());
            }
            Step::Fwritten(count) => {
                let count = usize::try_from(count).unwrap_or(usize::MAX);
                let bytes = self.block.get(..count).unwrap_or(&self.block).to_vec();
                self.print(&bytes);
            }
            Step::PutsBlock => {
                let text = self.text_of_block();
                self.print(&text);
                self.print(b"\n");
                self.add(10);
            }
            Step::FputsBlock => {
                let text = self.text_of_block();
                self.print(&text);
                self.add(u32::try_from(text.len()).unwrap_or(u32::MAX));
            }
            Step::PrintfBlock => {
                let text = self.text_of_block();
                for piece in [b"x".as_slice(), &text, b"y"] {
                    self.print(piece);
                }
                self.add(u32::try_from(text.len().saturating_add(2)).unwrap_or(u32::MAX));
            }
            Step::Snprintf(size) => self.format(usize::try_from(size).unwrap_or(usize::MAX)),
            Step::Sprintf => self.format(usize::MAX),
            Step::Long(text, base) => {
                let read = read(text.as_bytes(), base);
                let limit = if read.negative { 1_u128 << 63 } else { (1_u128 << 63).saturating_sub(1) };
                let (magnitude, over) = (read.magnitude.min(limit), read.magnitude > limit);
                let value = if read.negative { magnitude.wrapping_neg() } else { magnitude };
                self.errno = if over { ERANGE } else { read.errno.unwrap_or(99) };
                let [a, b, c, d, e, f, g, h, ..] = value.to_le_bytes();
                let value = i64::from_le_bytes([a, b, c, d, e, f, g, h]);
                self.printed(&format!("{value} {} {}\n", read.end, self.errno));
            }
            Step::Unsigned(text, base) => {
                let read = read(text.as_bytes(), base);
                let over = read.magnitude > u128::from(u64::MAX);
                let magnitude = u64::try_from(read.magnitude).unwrap_or(u64::MAX);
                let value = if read.negative && !over { magnitude.wrapping_neg() } else { magnitude };
                self.errno = if over { ERANGE } else { read.errno.unwrap_or(99) };
                self.printed(&format!("{value} {} {}\n", read.end, self.errno));
            }
            Step::Whole(text) | Step::Wider(text) => {
                let read = read(text.as_bytes(), 10);
                let limit = if read.negative { 1_u128 << 63 } else { (1_u128 << 63).saturating_sub(1) };
                let (magnitude, over) = (read.magnitude.min(limit), read.magnitude > limit);
                let value = if read.negative { magnitude.wrapping_neg() } else { magnitude };
                self.errno = if over { ERANGE } else { read.errno.unwrap_or(99) };
                let [a, b, c, d, e, f, g, h, ..] = value.to_le_bytes();
                let text = if matches!(step, Step::Whole(_)) {
                    format!("{} {}\n", i32::from_le_bytes([a, b, c, d]), self.errno)
                } else {
                    format!("{} {}\n", i64::from_le_bytes([a, b, c, d, e, f, g, h]), self.errno)
                };
                self.printed(&text);
            }
            Step::Duplicated(text) => {
                self.block = [text.as_bytes(), &[0]].concat();
                self.kept = true;
            }
            Step::Environment(entry) => self.environment = Some(entry),
            // (BSD reads the name up to its first '=')
            Step::Unlink => self.disk = None,
            Step::Fopen(mode) => self.open_stream(mode),
            Step::Fdopen => self.stream = Some(Stream::new(Target::Output, true)),
            Step::Adopt(flags, at, mode) => self.adopt_stream(flags, at, mode),
            Step::Opened => self.add(u32::from(self.stream.is_some())),
            // (0, 1 and 2 are taken)
            Step::Fileno => self.add(3),
            Step::Sent(text) => {
                let gave = match self.output {
                    Some(fd) => self.sent(fd, text.as_bytes()),
                    None => self.send(text.as_bytes(), text.len()),
                };
                self.add(gave);
            }
            Step::Filled(count) => {
                let count = usize::try_from(count).unwrap_or(usize::MAX);
                let bytes = self.block.get(..count).unwrap_or(&self.block).to_vec();
                let gave = self.send(&bytes, bytes.len());
                self.add(gave);
            }
            Step::Recorded(value) => {
                let text = format!("n={value}\n");
                let gave = self.send(text.as_bytes(), text.len());
                self.add(gave);
            }
            Step::Fputc(byte) => {
                let gave = self.send(&[byte], usize::from(byte));
                self.add(gave);
            }
            Step::Emptied => {
                self.empty();
                self.rewind();
            }
            Step::Fclose => {
                if let Some(fd) = self.output {
                    let gave = self.closed(fd);
                    self.add(gave);
                } else {
                    self.empty();
                    self.stream = None;
                }
            }
            Step::Peek => {
                let disk = self.disk.clone().unwrap_or_default();
                self.print(format!("size={};", disk.len()).as_bytes());
                self.flush();
                self.write(1, disk.get(..8).unwrap_or(&disk));
            }
            Step::Get => {
                let taken = self.pull(1);
                let value = taken.first().map_or(-1, |byte| i64::from(*byte));
                self.printed(&format!("{value};"));
            }
            Step::Line(size) => {
                let line = self.line(usize::try_from(size).unwrap_or(usize::MAX));
                let shown = line.map_or_else(|| "(null)".to_owned(), |line| String::from_utf8_lossy(&line).into_owned());
                self.printed(&format!("{shown};"));
            }
            Step::Take(size, count) => {
                let size = usize::try_from(size).unwrap_or(usize::MAX);
                let wanted = size.saturating_mul(usize::try_from(count).unwrap_or(usize::MAX));
                let taken = if wanted == 0 { Vec::new() } else { self.pull(wanted) };
                let gave = taken.len().checked_div(size).unwrap_or(0);
                self.printed(&format!("{gave};"));
                let mut buffer = *b"....";
                buffer.iter_mut().zip(&taken).for_each(|(to, byte)| *to = *byte);
                let shown: Vec<u8> = buffer.iter().copied().take_while(|byte| *byte != 0).collect();
                self.print(&[shown.as_slice(), b";"].concat());
            }
            Step::Seek2(offset, whence) => {
                let gave = self.seek(i64::from(offset), whence);
                self.printed(&format!("{gave};"));
            }
            Step::Tell => {
                if self.stream.as_ref().is_some_and(|stream| stream.target == Target::Input) {
                    self.errno = ESPIPE;
                    self.printed("-1;");
                    return None;
                }
                let (offset, ahead) = self.stream.as_ref().map_or((0, 0), |stream| (stream.offset.saturating_add(stream.held.len()), stream.ahead.len()));
                // (a byte put back before the start: there is no place to name)
                let Some(at) = offset.checked_sub(ahead) else {
                    self.errno = ESPIPE;
                    self.printed("-1;");
                    return None;
                };
                self.printed(&format!("{at};"));
            }
            Step::Offset => {
                if self.stream.as_ref().is_some_and(|stream| stream.target == Target::Input) {
                    self.errno = ESPIPE;
                    self.printed("@-1;");
                    return None;
                }
                let at = self.stream.as_ref().map_or(0, |stream| stream.offset);
                self.printed(&format!("@{at};"));
            }
            Step::AtEnd => {
                let ended = self.stream.as_ref().is_some_and(|stream| stream.ended);
                self.printed(&format!("{};", u8::from(ended)));
            }
            Step::Failed => {
                let failed = match self.flag() {
                    Some(flag) => *flag,
                    None => self.stream.as_ref().is_some_and(|stream| stream.failed),
                };
                self.printed(&format!("{};", u8::from(failed)));
            }
            Step::Later(name, after) => self.later.push((name, after)),
            Step::Input(text, times) => self.input = text.repeat(usize::try_from(times).unwrap_or(usize::MAX)).into_bytes(),
            Step::UseStdin => {
                self.output = None;
                self.stream = Some(Stream::new(Target::Input, false));
            }
            Step::UseOutput(fd) => self.output = Some(fd),
            Step::TallyFailed => {
                let failed = u32::from(self.flag().is_some_and(|flag| *flag));
                self.add(failed);
            }
            Step::Getchar => {
                let value = self.pull(1).first().map_or(-1, |byte| i64::from(*byte));
                self.printed(&format!("{value};"));
            }
            Step::Unget(value) => {
                let [byte, ..] = value.to_le_bytes();
                if value != -1 && self.stream.as_ref().is_some_and(|stream| stream.reads) {
                    self.empty();
                }
                let gave = match self.stream.as_mut() {
                    Some(stream) if value != -1 && stream.reads => {
                        stream.ahead.insert(0, byte);
                        stream.ended = false;
                        i32::from(byte)
                    }
                    _ => -1,
                };
                self.printed(&format!("{gave};"));
            }
            Step::Text(call) => self.printed(&text_answer(call)),
            Step::GetByGetc => {
                let value = self.pull(1).first().map_or(-1, |byte| i64::from(*byte));
                self.printed(&format!("{value};"));
            }
            Step::Once => {
                self.print(b"init\n");
                self.printed("0;");
                self.printed("0;");
            }
            // (the keys are new, their values are null until set, and a key never made is EINVAL)
            Step::Keys => {
                for text in ["0;", "0;", "1;", "0;", "0;", "0;", "5;", "7;", "22;"] {
                    self.printed(text);
                }
            }
            // (512 keys, less the ones macOS has for itself; EAGAIN after them)
            Step::AllKeys => self.printed("510,35;"),
            Step::Random => {
                // (Park and Miller's generator, from 1)
                self.random = self.random.max(1).wrapping_mul(16807) % 0x7FFF_FFFF;
                self.printed(&format!("{};", self.random));
            }
            Step::Environ => {
                self.printed("1,");
                self.printed("0;");
            }
            Step::Sizes => {
                let size = self.disk.as_ref().map_or(0, Vec::len);
                for text in ["0;".to_owned(), format!("{size};"), "0;".to_owned(), format!("{size};")] {
                    self.printed(&text);
                }
            }
            Step::Extended => {
                self.printed("1;");
                self.printed("1;");
            }
            Step::Describe(number) => {
                let known = usize::try_from(number).ok().and_then(|at| MESSAGES.lines().nth(at));
                let error = if known.is_some() { 0 } else { EINVAL };
                let text = known.map_or_else(|| format!("Unknown error: {number}"), str::to_owned);
                self.errno = error;
                self.printed(&format!("{text},{error};"));
            }
            Step::Complaint(prefix) => {
                self.errno = ENOENT;
                let line = match prefix {
                    Some(prefix) if !prefix.is_empty() => format!("{prefix}: No such file or directory\n"),
                    Some(_) | None => "No such file or directory\n".to_owned(),
                };
                self.write(2, line.as_bytes());
            }
            // (the zone of the kernel is 0)
            Step::Clocks => {
                for text in ["1,", "1,", "0;", "1,", "1,", "0;"] {
                    self.printed(text);
                }
            }
            Step::RuneHead => self.printed("RuneMagA,NONE,fffd;"),
            Step::RuneWords(from) => {
                let skipped = usize::try_from(from.saturating_sub(RUNE_TYPES) / 4).unwrap_or(usize::MAX);
                for word in RUNES.split_whitespace().skip(skipped).take(256) {
                    self.printed(&format!("{word},"));
                }
            }
            Step::Masked(character) => {
                let word = usize::try_from(character).ok().filter(|at| *at < 256).and_then(|at| RUNES.split_whitespace().nth(at));
                self.printed(&format!("{};", word.unwrap_or("0")));
            }
            Step::ProbeDirect(size) => self.printed(&format!("{size:x},1234;")),
            Step::Broken(time, _) => {
                let fields = calendar::broken_down(time);
                self.printed("0,");
                self.printed("UTC,");
                self.shown_fields(&fields);
            }
            Step::Normalized(fields) => {
                self.timegm(fields);
            }
            Step::Dated(time, pattern) => {
                let text = calendar::format_of(pattern, &calendar::broken_down(time));
                self.printed(&format!("[{text}]{};", text.len()));
            }
            Step::Raise(signal) => match signal {
                // (the default action of these is to end the process, with what stdio holds lost)
                1..=15 | 24..=27 | 30 | 31 => return Some(format!("signal {signal}")),
                0 | 16 | 19 | 20 | 23 | 28 | 29 => self.printed("0,0;"),
                _ => self.printed("-1,22;"),
            },
            Step::Locale(category, name) => {
                let text = self.locale_of(category, name);
                self.printed(&text);
            }
            Step::PathConf(path, name) => {
                let text = path_conf(path, name);
                self.printed(&text);
            }
            Step::Parsed(input, format) => self.printed(&strptime::answer(input, format)),
            Step::Threads(what) => return self.threaded(what),
            Step::Locals(what) => return self.localized(what),
            Step::Signals(_, expected) | Step::Calls(_, expected) => {
                if expected.starts_with("signal ") {
                    return Some(expected.to_owned());
                }
                self.printed(expected);
            }
            Step::Resolve(path, buffered) => {
                let text = resolved(path, buffered);
                self.printed(&text);
            }
            Step::Va(_, arguments, size, expected) => {
                let mut places = Places::start();
                for argument in arguments {
                    places.next(*argument);
                }
                let kept = expected.len().min(usize::from(size).saturating_sub(1));
                let shown = expected.get(..kept).unwrap_or_default();
                self.printed(&format!("[{shown}]{},{},{},{};", expected.len(), places.general, places.vector, places.overflow));
            }
            Step::Math(function, first, second, third) => {
                let (result, stored) = libm(function, first, second, third);
                self.printed(&format!("{result:x},{stored:x},0;"));
            }
            Step::Refused(fields) => {
                let errno = self.timegm(fields);
                self.printed(&format!("{errno};"));
            }
            Step::Sought(time, _) => {
                let text = calendar::format_of("%s", &calendar::broken_down(time));
                self.printed(&format!("[{text}]{};", text.len()));
            }
            Step::Zoned(isdst, _, named) => {
                // (%Z is tm_zone, or else tzname[tm_isdst != 0]; %z is of the local zone, not of
                // tm_gmtoff; a negative tm_isdst writes neither of those two)
                let zone = match (named, isdst) {
                    (true, _) | (false, 0) => "UTC",
                    (false, ..0) => "",
                    (false, 1..) => "   ",
                };
                let text = format!("{zone}|{}", if isdst < 0 { "" } else { "+0000" });
                self.printed(&format!("[{text}]{};", text.len()));
            }
            Step::Cramped(size) => {
                let text = calendar::format_of("%Y-%m-%d", &calendar::broken_down(0));
                let fits = text.len() < usize::from(size);
                let shown = if fits { text.as_str() } else { "" };
                self.printed(&format!("[{shown}]{};", if fits { text.len() } else { 0 }));
            }
            Step::Parent(path) => {
                let text = parent(path.unwrap_or_default());
                self.printed(&format!("{text};"));
            }
            Step::Clear => {
                if let Some(flag) = self.flag() {
                    *flag = false;
                } else if let Some(stream) = self.stream.as_mut() {
                    (stream.ended, stream.failed) = (false, false);
                }
            }
            // (none of the three standard descriptors of a case is a terminal)
            Step::Terminal(fd) => {
                let error = if u8::try_from(fd).is_ok_and(|fd| fd <= 2) { ENOTTY } else { EBADF };
                self.errno = error;
                self.printed(&format!("0,{error};"));
            }
            Step::Assertion(named) => {
                // (a function of -1 gives the old form of the message)
                let message: &[u8] = if named { b"Assertion failed: (x > 0), function probe, file a.c, line 7.\n" } else { b"a.c:7: failed assertion `x > 0'\n" };
                self.write(2, message);
                self.leave();
                return Some("signal 6".to_owned());
            }
            Step::Probe(size) => self.printed(&format!("{size:x},1234;")),
            Step::Net(operations) => {
                let mut sockets = Sockets::default();
                for operation in operations {
                    let text = sockets.answer(*operation);
                    self.printed(&text);
                }
            }
            Step::ReadInput(size) => {
                let rest = self.input.get(self.taken..).unwrap_or_default();
                let got = rest.get(..usize::try_from(size).unwrap_or(usize::MAX)).unwrap_or(rest).to_vec();
                self.taken = self.taken.saturating_add(got.len());
                self.printed(&format!("{};", got.len()));
                let mut buffer = *b"....";
                buffer.iter_mut().zip(&got).for_each(|(to, byte)| *to = *byte);
                self.print(&[buffer.as_slice(), b";"].concat());
            }
            Step::Sorted(count, keys) => self.sorted(count, keys),
            Step::Lookup(name) => {
                let name = name.split('=').next().unwrap_or(name);
                let found = self.environment.and_then(|entry| {
                    let (known, value) = entry.split_once('=')?;
                    (known == name).then_some(value)
                });
                self.printed(&format!("[{}]\n", found.unwrap_or("(null)")));
            }
        }
        None
    }
}

/// What can be done with a descriptor without waiting.
#[derive(Clone, Copy, Debug, Default)]
struct Ready {
    readable: bool,
    writable: bool,
    reads_ended: bool,
    writes_ended: bool,
}

/// What a socket program holds: its descriptors, the sockets behind them and its address.
#[derive(Default)]
struct Sockets {
    /// what the four places of the program hold
    places: [i32; 4],
    /// the descriptors from 3 on, and the socket each one is
    table: Vec<Option<usize>>,
    sockets: Vec<Socket>,
    address: Address,
    /// the last port that was given out: a port is only told apart from 0
    ports: u32,
}

#[derive(Clone, Copy, Default)]
struct Address {
    length: u8,
    family: u8,
    host: [u8; 4],
    port: u32,
}

#[derive(Default)]
struct Socket {
    datagram: bool,
    local: Address,
    listening: bool,
    waiting: VecDeque<usize>,
    peer: Option<usize>,
    refused: bool,
    closed: bool,
    input_shut: bool,
    output_shut: bool,
    bytes: Vec<u8>,
    datagrams: VecDeque<(Vec<u8>, Address)>,
}

const LOOPBACK: [u8; 4] = [127, 0, 0, 1];
const EPIPE: u32 = 32;
const EAGAIN: u32 = 35;
const EDESTADDRREQ: u32 = 39;
const EADDRINUSE: u32 = 48;
const EADDRNOTAVAIL: u32 = 49;
const EISCONN: u32 = 56;
const ENOTCONN: u32 = 57;
const ECONNREFUSED: u32 = 61;
const EOPNOTSUPP: u32 = 102;

impl Sockets {
    /// What the operation prints.
    fn answer(&mut self, operation: Net) -> String {
        let shown = |result: Result<i32, u32>| match result {
            Ok(value) => format!("{value},0;"),
            Err(error) => format!("-1,{error};"),
        };
        match operation {
            Net::Address(place) => {
                self.address = Address { length: 16, family: 2, host: place.address(), port: 0 };
                String::new()
            }
            Net::Open(at, kind) => {
                let made = self.make(Socket { datagram: kind == SOCK_DGRAM, local: Address { length: 16, family: 2, host: [0; 4], port: 0 }, ..Socket::default() });
                self.keep(at, made);
                shown(Ok(made))
            }
            Net::Bind(at) => shown(self.bind(at)),
            Net::Listen(at, _) => shown(self.listen(at)),
            Net::Name(at) => {
                let result = self.socket(at).map(|index| self.local(index));
                let result = result.map(|local| self.address = local);
                shown(result.map(|()| 0)) + &self.show_address()
            }
            Net::Peer(at) => {
                let result = self.peer(at).map(|peer| self.address = self.local(peer));
                shown(result.map(|()| 0)) + &self.show_address()
            }
            Net::Connect(at) => shown(self.connect(at)),
            Net::Accept(at, to) => {
                let result = self.accept(at);
                self.keep(to, result.unwrap_or(-1));
                shown(result) + &self.show_address()
            }
            Net::Send(at, size) => shown(self.send(at, size, None)),
            Net::SendTo(at, size) => shown(self.send(at, size, Some(self.address))),
            Net::Recv(at, size, flags) => {
                let (result, data) = self.receive(at, size, flags);
                shown(result.map(|(count, _)| count)) + &format!("[{data}];")
            }
            Net::RecvFrom(at, size, flags) => {
                let (result, data) = self.receive(at, size, flags);
                if let Ok((_, from)) = result {
                    self.address = from;
                }
                shown(result.map(|(count, _)| count)) + &format!("[{data}];") + &self.show_address()
            }
            Net::Shutdown(at, how) => shown(self.shutdown(at, how)),
            Net::Close(at) => shown(self.close(at)),
            Net::Write(at, size) => shown(self.send(at, size, None)),
            Net::Read(at, size) => {
                let (result, data) = self.receive(at, size, 0);
                shown(result.map(|(count, _)| count)) + &format!("[{data}];")
            }
            Net::Reuse(at) => shown(self.socket(at).map(|_| 0)),
            Net::Poll(watched, _) => {
                let returned: Vec<u8> = watched.iter().map(|&(descriptor, events)| self.returned(descriptor, events)).collect();
                let happened = returned.iter().filter(|&&events| events != 0).count();
                let mut said = shown(Ok(i32::try_from(happened).unwrap_or(i32::MAX)));
                for events in returned {
                    said.push_str(&format!("{events:x};"));
                }
                said
            }
            Net::SelectFor(seconds, micros) => {
                // (itimerfix refuses a time that is negative or has a whole second of microseconds)
                let result = if seconds < 0 || !(0..1_000_000).contains(&micros) { Err(EINVAL) } else { Ok(0) };
                shown(result) + "(0,0);"
            }
            Net::Select(read, write, _) => {
                let answer = self.selected(read, write);
                let (result, sets) = match answer {
                    Ok((count, sets)) => (Ok(count), sets),
                    // (断られた select は、組を変えない)
                    Err(error) => (Err(error), (self.bits(read), self.bits(write))),
                };
                shown(result) + &format!("({:x},{:x});", sets.0, sets.1)
            }
            Net::Option(at, name) => {
                let result = self.socket(at).and_then(|index| self.sockets.get(index).map(|socket| socket.datagram).ok_or(EBADF));
                let value = match result {
                    Ok(datagram) if name == SO_TYPE => u32::from(if datagram { SOCK_DGRAM } else { SOCK_STREAM }),
                    Ok(_) | Err(_) => 0,
                };
                shown(result.map(|_| 0)) + &format!("{{{value}}};")
            }
        }
    }

    fn show_address(&self) -> String {
        let a = self.address;
        format!("<16,{},{},{:x},{}>;", a.length, a.family, u32::from_le_bytes(a.host), u8::from(a.port != 0))
    }

    fn descriptor(&self, at: u8) -> i32 {
        self.places.get(usize::from(at)).copied().unwrap_or(-1)
    }

    fn keep(&mut self, at: u8, descriptor: i32) {
        if let Some(place) = self.places.get_mut(usize::from(at)) {
            *place = descriptor;
        }
    }

    fn make(&mut self, socket: Socket) -> i32 {
        let index = self.sockets.len();
        self.sockets.push(socket);
        let free = self.table.iter().position(Option::is_none).unwrap_or(self.table.len());
        if free == self.table.len() {
            self.table.push(Some(index));
        } else if let Some(entry) = self.table.get_mut(free) {
            *entry = Some(index);
        }
        i32::try_from(free.saturating_add(3)).unwrap_or(i32::MAX)
    }

    fn slot(&self, at: u8) -> Option<usize> {
        usize::try_from(self.descriptor(at)).ok()?.checked_sub(3)
    }

    fn socket(&self, at: u8) -> Result<usize, u32> {
        self.slot(at).and_then(|slot| self.table.get(slot).copied().flatten()).ok_or(EBADF)
    }

    fn at(&mut self, index: usize) -> Result<&mut Socket, u32> {
        self.sockets.get_mut(index).ok_or(EBADF)
    }

    fn local(&self, index: usize) -> Address {
        self.sockets.get(index).map(|socket| socket.local).unwrap_or_default()
    }

    fn fresh(&mut self) -> u32 {
        self.ports = self.ports.saturating_add(1);
        self.ports
    }

    /// The open socket that a port belongs to.
    fn holder(&self, port: u32, datagram: bool) -> Option<usize> {
        self.sockets.iter().position(|socket| !socket.closed && socket.datagram == datagram && socket.local.port == port && port != 0)
    }

    fn bind(&mut self, at: u8) -> Result<i32, u32> {
        let index = self.socket(at)?;
        let wanted = self.address;
        let datagram = self.at(index)?.datagram;
        if self.at(index)?.local.port != 0 {
            return Err(EINVAL);
        }
        if wanted.host != [0; 4] && wanted.host != LOOPBACK {
            return Err(EADDRNOTAVAIL);
        }
        if self.holder(wanted.port, datagram).is_some() {
            return Err(EADDRINUSE);
        }
        let port = if wanted.port == 0 { self.fresh() } else { wanted.port };
        self.at(index)?.local = Address { port, ..wanted };
        Ok(0)
    }

    /// A socket without a port is given one.
    fn settle(&mut self, index: usize, host: [u8; 4]) -> Result<(), u32> {
        if self.at(index)?.local.port == 0 {
            let port = self.fresh();
            self.at(index)?.local = Address { length: 16, family: 2, host, port };
        }
        Ok(())
    }

    fn listen(&mut self, at: u8) -> Result<i32, u32> {
        let index = self.socket(at)?;
        if self.at(index)?.datagram {
            return Err(EOPNOTSUPP);
        }
        if self.at(index)?.peer.is_some() {
            return Err(EINVAL);
        }
        self.settle(index, [0; 4])?;
        self.at(index)?.listening = true;
        Ok(0)
    }

    fn connect(&mut self, at: u8) -> Result<i32, u32> {
        let index = self.socket(at)?;
        let to = self.address;
        if self.at(index)?.datagram {
            self.settle(index, LOOPBACK)?;
            let peer = self.holder(to.port, true);
            self.at(index)?.peer = peer;
            return Ok(0);
        }
        if self.at(index)?.peer.is_some() {
            return Err(EISCONN);
        }
        // (断られた接続の二度目は、つながっていると答える)
        if self.at(index)?.refused {
            return Err(EISCONN);
        }
        let Some(listener) = self.holder(to.port, false).filter(|found| self.sockets.get(*found).is_some_and(|socket| socket.listening)) else {
            self.at(index)?.refused = true;
            return Err(ECONNREFUSED);
        };
        self.settle(index, LOOPBACK)?;
        self.at(index)?.local.host = LOOPBACK;
        let other = self.sockets.len();
        let local = Address { host: LOOPBACK, ..self.local(listener) };
        self.sockets.push(Socket { local, peer: Some(index), closed: true, ..Socket::default() });
        self.at(index)?.peer = Some(other);
        self.at(listener)?.waiting.push_back(other);
        Ok(0)
    }

    fn accept(&mut self, at: u8) -> Result<i32, u32> {
        let index = self.socket(at)?;
        if self.at(index)?.datagram {
            return Err(EOPNOTSUPP);
        }
        if !self.at(index)?.listening {
            return Err(EINVAL);
        }
        let other = self.at(index)?.waiting.pop_front().ok_or(EAGAIN)?;
        let free = self.table.iter().position(Option::is_none).unwrap_or(self.table.len());
        if free == self.table.len() {
            self.table.push(Some(other));
        } else if let Some(entry) = self.table.get_mut(free) {
            *entry = Some(other);
        }
        let peer = self.at(other)?.peer.ok_or(ENOTCONN)?;
        self.address = self.local(peer);
        Ok(i32::try_from(free.saturating_add(3)).unwrap_or(i32::MAX))
    }

    fn peer(&mut self, at: u8) -> Result<usize, u32> {
        let index = self.socket(at)?;
        self.at(index)?.peer.ok_or(ENOTCONN)
    }

    fn send(&mut self, at: u8, size: u8, to: Option<Address>) -> Result<i32, u32> {
        let index = self.socket(at)?;
        let data = PAYLOAD.iter().copied().take(usize::from(size)).collect::<Vec<u8>>();
        if self.at(index)?.datagram {
            let peer = match to {
                Some(address) => {
                    self.settle(index, [0; 4])?;
                    self.holder(address.port, true)
                }
                None => Some(self.at(index)?.peer.ok_or(EDESTADDRREQ)?),
            };
            let from = Address { host: LOOPBACK, ..self.local(index) };
            if let Some(peer) = peer {
                self.at(peer)?.datagrams.push_back((data, from));
            }
            return Ok(i32::from(size));
        }
        if self.at(index)?.output_shut {
            return Err(EPIPE);
        }
        let peer = self.at(index)?.peer.ok_or(ENOTCONN)?;
        self.at(peer)?.bytes.extend(data);
        Ok(i32::from(size))
    }

    /// What came, the count with the address it is from, and the bytes as text.
    fn receive(&mut self, at: u8, size: u8, flags: u8) -> (Result<(i32, Address), u32>, String) {
        let mut data = Vec::new();
        let result = self.take_in(at, usize::from(size), flags, &mut data);
        (result, String::from_utf8_lossy(&data).into_owned())
    }

    fn take_in(&mut self, at: u8, size: usize, flags: u8, data: &mut Vec<u8>) -> Result<(i32, Address), u32> {
        let index = self.socket(at)?;
        let count = |data: &[u8]| i32::try_from(data.len()).unwrap_or(i32::MAX);
        if self.at(index)?.datagram {
            let (mut bytes, from) = self.at(index)?.datagrams.pop_front().ok_or(EAGAIN)?;
            bytes.truncate(size);
            data.extend(bytes);
            return Ok((count(data), from));
        }
        let peer = self.at(index)?.peer.ok_or(ENOTCONN)?;
        let socket = self.at(index)?;
        let taken = socket.bytes.len().min(size);
        data.extend(socket.bytes.drain(..taken));
        let shut = socket.input_shut;
        let over = self.at(peer)?.output_shut;
        if data.is_empty() && !shut && !over && flags == DONTWAIT {
            return Err(EAGAIN);
        }
        Ok((count(data), Address::default()))
    }

    fn shutdown(&mut self, at: u8, how: u8) -> Result<i32, u32> {
        let index = self.socket(at)?;
        if how > 2 {
            return Err(EINVAL);
        }
        let socket = self.at(index)?;
        if socket.peer.is_none() {
            return Err(ENOTCONN);
        }
        socket.input_shut |= how != 1;
        socket.output_shut |= how != 0;
        Ok(0)
    }

    /// What can be done with the socket without waiting, and which of its directions have
    /// ended.
    fn ready(&self, index: usize) -> Ready {
        let none = Ready::default();
        let Some(socket) = self.sockets.get(index) else { return none };
        let writes = socket.output_shut;
        if socket.datagram {
            return Ready { readable: !socket.datagrams.is_empty() || socket.input_shut, writable: true, reads_ended: socket.input_shut, writes_ended: writes };
        }
        if socket.listening {
            return Ready { readable: !socket.waiting.is_empty(), ..none };
        }
        let Some(peer) = socket.peer.and_then(|peer| self.sockets.get(peer)) else { return none };
        let ended = socket.input_shut || peer.output_shut;
        Ready { readable: !socket.bytes.is_empty() || ended, writable: true, reads_ended: ended, writes_ended: writes }
    }

    /// The revents of a pollfd. A side of the socket is looked at only when the events ask
    /// for it (POLLHUP asks for the reading side), and a side that has ended answers
    /// POLLHUP, which leaves POLLOUT out.
    fn returned(&self, descriptor: Watched, events: u8) -> u8 {
        let ready = match descriptor {
            Watched::Skipped => return 0,
            Watched::Unopened => return POLLNVAL,
            Watched::Output => Ready { writable: true, ..Ready::default() },
            // (the runner fills the pipe and closes it before the program starts)
            Watched::Input => Ready { readable: true, reads_ended: true, ..Ready::default() },
            Watched::Place(at) => match self.socket(at) {
                Ok(index) => self.ready(index),
                Err(_) => return POLLNVAL,
            },
        };
        let reads = events & (POLLIN | POLLHUP) != 0;
        let writes = events & POLLOUT != 0;
        let mut returned = 0;
        if reads && ready.readable {
            returned |= events & POLLIN;
        }
        if reads && ready.reads_ended || writes && ready.writes_ended {
            returned |= POLLHUP;
        } else if ready.writable {
            returned |= events & POLLOUT;
        }
        returned
    }

    fn bits(&self, places: &[u8]) -> u32 {
        places.iter().fold(0, |bits, &at| bits | 1_u32.checked_shl(self.descriptor(at).cast_unsigned()).unwrap_or(0))
    }

    /// The count of ready bits and the two sets that select leaves.
    fn selected(&self, read: &[u8], write: &[u8]) -> Result<(i32, (u32, u32)), u32> {
        let mut count = 0_i32;
        let mut sets = [0_u32; 2];
        for (kind, (places, set)) in [read, write].into_iter().zip(&mut sets).enumerate() {
            for &at in places {
                let Ready { readable, writable, .. } = self.ready(self.socket(at)?);
                if if kind == 0 { readable } else { writable } {
                    *set |= self.bits(&[at]);
                    count = count.saturating_add(1);
                }
            }
        }
        let [reading, writing] = sets;
        Ok((count, (reading, writing)))
    }

    fn close(&mut self, at: u8) -> Result<i32, u32> {
        let index = self.socket(at)?;
        if let Some(entry) = self.slot(at).and_then(|slot| self.table.get_mut(slot)) {
            *entry = None;
        }
        let socket = self.at(index)?;
        socket.closed = true;
        socket.output_shut = true;
        socket.input_shut = true;
        Ok(0)
    }
}

type Element = (u32, u8);

fn insertion(array: &mut [Element], first: usize, count: usize, limit: usize, compare: &mut dyn FnMut(Element, Element) -> Ordering) -> bool {
    let mut swaps = 0_usize;
    for at in first.saturating_add(1)..first.saturating_add(count) {
        let mut place = at;
        while place > first && compare(item(array, place.saturating_sub(1)), item(array, place)) == Ordering::Greater {
            array.swap(place, place.saturating_sub(1));
            place = place.saturating_sub(1);
            swaps = swaps.saturating_add(1);
            if swaps > limit {
                return false;
            }
        }
    }
    true
}

fn median(array: &[Element], [a, b, c]: [usize; 3], compare: &mut dyn FnMut(Element, Element) -> Ordering) -> usize {
    if compare(item(array, a), item(array, b)) == Ordering::Less {
        if compare(item(array, b), item(array, c)) == Ordering::Less {
            b
        } else if compare(item(array, a), item(array, c)) == Ordering::Less {
            c
        } else {
            a
        }
    } else if compare(item(array, b), item(array, c)) == Ordering::Greater {
        b
    } else if compare(item(array, a), item(array, c)) == Ordering::Less {
        a
    } else {
        c
    }
}

/// The element at `at`. The places are all in the array: one past it would show in the
/// answers as 255.
fn item(array: &[Element], at: usize) -> Element {
    array.get(at).copied().unwrap_or((u32::MAX, u8::MAX))
}

/// Writes the element at `at`.
fn set(array: &mut [Element], at: usize, element: Element) {
    if let Some(slot) = array.get_mut(at) {
        *slot = element;
    }
}

/// The heapsort of Libc (Floyd's form: the hole goes to the bottom, then the kept element up).
fn heap(array: &mut [Element], first: usize, count: usize, compare: &mut dyn FnMut(Element, Element) -> Ordering) {
    let Some(part) = array.get_mut(first..first.saturating_add(count)) else { return };
    let under = |node: usize| node.saturating_sub(1);
    for root in (1..=count / 2).rev() {
        let mut parent = root;
        loop {
            let mut child = parent.saturating_mul(2);
            if child > count {
                break;
            }
            if child < count && compare(item(part, under(child)), item(part, child)) == Ordering::Less {
                child = child.saturating_add(1);
            }
            if compare(item(part, under(child)), item(part, under(parent))) != Ordering::Greater {
                break;
            }
            part.swap(under(parent), under(child));
            parent = child;
        }
    }
    for size in (1..count).rev() {
        let kept = item(part, size);
        set(part, size, item(part, 0));
        let mut hole = 1_usize;
        loop {
            let mut child = hole.saturating_mul(2);
            if child > size {
                break;
            }
            if child < size && compare(item(part, under(child)), item(part, child)) == Ordering::Less {
                child = child.saturating_add(1);
            }
            set(part, under(hole), item(part, under(child)));
            hole = child;
        }
        while hole > 1 && compare(kept, item(part, under(hole / 2))) != Ordering::Less {
            set(part, under(hole), item(part, under(hole / 2)));
            hole /= 2;
        }
        set(part, under(hole), kept);
    }
}

/// qsort as the BSD libraries have it (Bentley and McIlroy, "Engineering a Sort Function"):
/// insertion sort up to 7, the median of 3 (of 9 above 40) as the pivot, the elements equal
/// to it kept at both ends, insertion sort when nothing was swapped, the smaller side first, heapsort below twice the binary logarithm of the whole count.
fn sort(array: &mut [Element], mut first: usize, mut count: usize, mut depth: u32, compare: &mut dyn FnMut(Element, Element) -> Ordering) {
    loop {
        let Some(deeper) = depth.checked_sub(1) else {
            heap(array, first, count, compare);
            return;
        };
        depth = deeper;
        if count <= 7 {
            insertion(array, first, count, usize::MAX, compare);
            return;
        }
        let mut middle = first.saturating_add(count / 2);
        let mut low = first;
        let mut high = first.saturating_add(count.saturating_sub(1));
        if count > 40 {
            let step = count / 8;
            low = median(array, [low, low.saturating_add(step), low.saturating_add(step.saturating_mul(2))], compare);
            middle = median(array, [middle.saturating_sub(step), middle, middle.saturating_add(step)], compare);
            high = median(array, [high.saturating_sub(step.saturating_mul(2)), high.saturating_sub(step), high], compare);
        }
        middle = median(array, [low, middle, high], compare);
        array.swap(first, middle);
        let (mut equal_low, mut next) = (first.saturating_add(1), first.saturating_add(1));
        let (mut last, mut equal_high) = (first.saturating_add(count.saturating_sub(1)), first.saturating_add(count.saturating_sub(1)));
        let mut swapped = false;
        loop {
            while next <= last {
                let order = compare(item(array, next), item(array, first));
                if order == Ordering::Greater {
                    break;
                }
                if order == Ordering::Equal {
                    swapped = true;
                    array.swap(equal_low, next);
                    equal_low = equal_low.saturating_add(1);
                }
                next = next.saturating_add(1);
            }
            while next <= last {
                let order = compare(item(array, last), item(array, first));
                if order == Ordering::Less {
                    break;
                }
                if order == Ordering::Equal {
                    swapped = true;
                    array.swap(last, equal_high);
                    equal_high = equal_high.saturating_sub(1);
                }
                last = last.saturating_sub(1);
            }
            if next > last {
                break;
            }
            array.swap(next, last);
            swapped = true;
            next = next.saturating_add(1);
            last = last.saturating_sub(1);
        }
        let end = first.saturating_add(count);
        let run = equal_low.saturating_sub(first).min(next.saturating_sub(equal_low));
        for at in 0..run {
            array.swap(first.saturating_add(at), next.saturating_sub(run).saturating_add(at));
        }
        let run = equal_high.saturating_sub(last).min(end.saturating_sub(equal_high).saturating_sub(1));
        for at in 0..run {
            array.swap(next.saturating_add(at), end.saturating_sub(run).saturating_add(at));
        }
        if !swapped && insertion(array, first, count, 1_usize.saturating_add(count / 4), compare) {
            return;
        }
        let left = next.saturating_sub(equal_low);
        let right = equal_high.saturating_sub(last);
        let (below, above) = ((first, left), (end.saturating_sub(right), right));
        let (sooner, rest) = if left <= right { (below, above) } else { (above, below) };
        if sooner.1 > 1 {
            sort(array, sooner.0, sooner.1, depth, compare);
        }
        if rest.1 <= 1 {
            return;
        }
        (first, count) = rest;
    }
}

/// What the digits of a text say: their value (capped far above 64 bits), the sign, how far
/// they end, and errno when nothing was converted.
struct Read {
    magnitude: u128,
    negative: bool,
    end: usize,
    errno: Option<u32>,
}

/// The subject sequence of strtol (C17 7.22.1.4), with BSD's EINVAL for a bad base or for no
/// digits.
fn read(text: &[u8], base: u32) -> Read {
    let none = Read { magnitude: 0, negative: false, end: 0, errno: Some(EINVAL) };
    let mut at = text.iter().take_while(|byte| matches!(byte, b' ' | 9..=13)).count();
    let negative = text.get(at) == Some(&b'-');
    if matches!(text.get(at), Some(b'+' | b'-')) {
        at = at.saturating_add(1);
    }
    let rest = text.get(at..).unwrap_or_default();
    let prefixed = matches!(rest, [b'0', b'x' | b'X', digit, ..] if digit.is_ascii_hexdigit());
    let (base, at) = match base {
        0 | 16 if prefixed => (16, at.saturating_add(2)),
        0 if rest.first() == Some(&b'0') => (8, at),
        0 => (10, at),
        other => (other, at),
    };
    if !(2..=36).contains(&base) {
        return none;
    }
    let digits = text.get(at..).unwrap_or_default().iter().map_while(|byte| char::from(*byte).to_digit(base));
    let (count, magnitude) = digits.fold((0_usize, 0_u128), |(count, value), digit| {
        (count.saturating_add(1), value.saturating_mul(u128::from(base)).saturating_add(u128::from(digit)).min(1 << 100))
    });
    if count == 0 {
        return none;
    }
    Read { magnitude, negative, end: at.saturating_add(count), errno: None }
}

/// What runner/loads.py prints for execve of a file of this suite; None for any other file.
pub fn answer(candidate: &[u8]) -> Option<String> {
    let (_, steps) = CASES.iter().find(|(_, steps)| program(steps) == candidate)?;
    let mut run = Run { shown: Vec::new(), status: 0, errno: 0, logged: false, pipe: vec![1], held: Vec::new(), block: Vec::new(), kept: false, environment: None, posix: [false; 6], random: 0, later: Vec::new(), disk: None, stream: None, output: None, failed: [false; 2], input: Vec::new(), taken: 0 };
    let end = steps.iter().find_map(|step| run.step(*step));
    // (returning from main is exit of the status)
    let mut line = end.unwrap_or_else(|| run.exit(run.status));
    if !run.shown.is_empty() {
        line.push(' ');
        run.shown.iter().for_each(|byte| line.push_str(&format!("{byte:02x}")));
    }
    Some(line)
}

