// The macOS executor: a static x86-64 Mach-O with no dyld and no libSystem, so that every answer
// is the kernel's own. It reads the case file compiled into it, makes the system calls the lines
// name and prints what came back (README.md).
//
// The kernel's convention (xnu osfmk/mach/i386/syscall_sw.h, bsd/dev/i386/systemcalls.c): the
// number in rax with the class in bits 24..31 (2 = BSD), arguments in rdi rsi rdx r10 r8 r9, and
// on return the carry flag set with errno in rax, or clear with the results in rax and rdx.
typedef unsigned char u8;
typedef unsigned short u16;
typedef unsigned int u32;
typedef unsigned long u64;
typedef long i64;

__asm__(".section __TEXT,__const\n"
        ".globl _cases\n_cases:\n.incbin \"" KIKIZAKE_CASES "\"\n"
        ".globl _cases_end\n_cases_end:\n"
        ".text\n"
        ".globl _start\n_start:\n"
        "  xorl %ebp, %ebp\n"
        "  andq $-16, %rsp\n"
        "  callq _run\n"
        "  ud2\n");
extern const char cases[], cases_end[];

struct ret { u64 rax, rdx; u8 carry; };

static struct ret sys(u32 number, const i64 a[6]) {
  struct ret r;
  register i64 r10 __asm__("r10") = a[3];
  register i64 r8 __asm__("r8") = a[4];
  register i64 r9 __asm__("r9") = a[5];
  u64 rdx = (u64)a[2];
  __asm__ volatile("syscall\n\tsetc %b[carry]"
                   : "=a"(r.rax), "+d"(rdx), [carry] "=&r"(r.carry), "+r"(r10), "+r"(r8), "+r"(r9)
                   : "0"((u64)(0x2000000u | number)), "D"(a[0]), "S"(a[1])
                   : "rcx", "r11", "memory", "cc");
  r.rdx = rdx;
  return r;
}

static char text[1 << 16];
static u32 used;

static void flush(void) {
  u32 at = 0;
  while (at < used) {
    struct ret r = sys(4, (i64[6]){1, (i64)(text + at), used - at});
    if (r.carry || r.rax == 0) sys(1, (i64[6]){125});
    at += (u32)r.rax;
  }
  used = 0;
}
static void put(char c) {
  if (used == sizeof text) flush();
  text[used++] = c;
}
static void puts_(const char *s) { while (*s) put(*s++); }
static void dec(i64 v) {
  char d[20];
  int n = 0;
  u64 m = v < 0 ? 0 - (u64)v : (u64)v;
  if (v < 0) put('-');
  do { d[n++] = (char)('0' + m % 10); m /= 10; } while (m);
  while (n) put(d[--n]);
}
static void oct(u32 v) {
  char d[11];
  int n = 0;
  do { d[n++] = (char)('0' + v % 8); v /= 8; } while (v);
  put('0');
  while (n) put(d[--n]);
}

// What a line's arguments are: i a number, s a path, b bytes (the address and the length),
// o an output buffer of the length the line gives, z an output buffer whose length the kernel
// knows. What the answer shows after the result: d the bytes read, 2 the second register,
// t a struct stat; e its times, w what a file takes on the volume; p where the kernel puts the
// position of a directory, l the entries read; m an address, told from the start of the region
// that the memory calls work in; v two times, each its seconds and microseconds.
struct op { const char *name, *arguments, *shown; u32 number; };
static const struct op ops[] = {
  {"read", "io", "d", 3},        {"write", "ib", "", 4},        {"open", "sii", "", 5},
  {"close", "i", "", 6},         {"link", "ss", "", 9},         {"unlink", "s", "", 10},
  {"chdir", "s", "", 12},        {"chmod", "si", "", 15},       {"access", "si", "", 33},
  {"dup", "i", "", 41},          {"pipe", "", "2", 42},         {"symlink", "ss", "", 57},
  {"readlink", "so", "d", 58},   {"umask", "i", "", 60},        {"dup2", "ii", "", 90},
  {"fcntl", "iii", "", 92},      {"rename", "ss", "", 128},     {"mkdir", "si", "", 136},
  {"rmdir", "s", "", 137},       {"pread", "ioi", "d", 153},    {"pwrite", "ibi", "", 154},
  {"lseek", "iii", "", 199},     {"truncate", "si", "", 200},   {"ftruncate", "ii", "", 201},
  {"stat", "sz", "t", 338},      {"fstat", "iz", "t", 339},     {"lstat", "sz", "t", 340},
  {"times", "sz", "e", 340},     {"ftimes", "iz", "e", 339},    {"space", "sz", "w", 340},
  {"utimes", "sv", "", 138},     {"futimes", "iv", "", 139},    {"touch", "s", "", 138},
  {"fsync", "i", "", 95},        {"list", "iop", "l", 344},     {"mmap", "miiiii", "m", 197},
  {"munmap", "mi", "", 73},      {"mprotect", "mii", "", 74},   {"msync", "mii", "", 65},
  {"fill", "imii", "", 153},     {"spill", "imii", "", 154},   {"take", "imi", "", 3},
  {"isatty", "igz", "", 54},
};

#define WORDS 8
#define WORD 256
static char words[WORDS][WORD];
static u8 buffer[4096];

static int same(const char *a, const char *b) {
  while (*a && *a == *b) a++, b++;
  return *a == *b;
}
static i64 length(const char *s) {
  i64 n = 0;
  while (s[n]) n++;
  return n;
}
static int number(const char *s, i64 *out) {
  u64 base = 10, v = 0;
  int minus = *s == '-';
  if (minus) s++;
  if (s[0] == '0' && s[1] == 'x') base = 16, s += 2;
  else if (s[0] == '0' && s[1]) base = 8, s++;
  if (!*s) return 0;
  for (; *s; s++) {
    u64 d = *s >= '0' && *s <= '9' ? (u64)(*s - '0') : *s >= 'a' && *s <= 'f' ? (u64)(*s - 'a' + 10) : 16;
    if (d >= base) return 0;
    v = v * base + d;
  }
  *out = (i64)(minus ? 0 - v : v);
  return 1;
}

// The clock of a case: `tick` starts a new moment, and a time is shown as the number of the
// moment it is in. Two milliseconds pass around the boundary, more than any clock's step.
#define MOMENTS 64
static i64 moments[MOMENTS];
static u32 moment;

static i64 now(void) {
  i64 tv[2] = {0, 0};
  if (sys(116, (i64[6]){(i64)tv}).carry) sys(1, (i64[6]){125});
  return tv[0] * 1000000 + (u32)tv[1];
}
static void boundary(void) {
  for (i64 from = now(); now() < from + 1000;) {}
  moments[moment] = now();
  while (now() < moments[moment] + 1000) {}
}
// A time of a struct stat: its moment, `old` from before the case, or the time itself when it is
// from the 20th century or is still to come, as only a case sets it.
static void moment_of(const char *name, u32 at) {
  i64 s = *(i64 *)(buffer + at), ns = *(i64 *)(buffer + at + 8);
  puts_(name);
  // (a time after the year 100000 would not fit in microseconds)
  if (s < 978307200 || s > 3155760000000 || s * 1000000 + ns / 1000 > now()) {
    put('='); dec(s); put('.'); dec(ns);
    return;
  }
  i64 us = s * 1000000 + ns / 1000;
  if (us < moments[0]) { puts_("old"); return; }
  u32 m = moment;
  while (us < moments[m]) m--;
  dec(m);
}

// The entries getdirentries64 put in the buffer (xnu bsd/sys/dirent.h): the inode number at 0, the
// position after the entry at 8, the entry's length at 16, the name's at 18, the type at 20,
// the name at 21. Whether the inode number is the one lstat gives is shown, not the number.
static void entries(i64 fd, u64 size, i64 position) {
  static u8 one[144];
  puts_(" at "); dec(position);
  for (u64 at = 0; at + 21 <= size;) {
    const u8 *e = buffer + at;
    u32 step = *(u16 *)(e + 16), count = *(u16 *)(e + 18);
    puts_(" ["); dec(step); put(' '); dec(*(i64 *)(e + 8)); put(' '); dec(e[20]); put(' ');
    for (u32 i = 0; i < count; i++) put((char)e[21 + i]);
    int known = !sys(470, (i64[6]){fd, (i64)(e + 21), (i64)one, 0x20}).carry;
    puts_(!known ? " gone]" : *(u64 *)(one + 8) == *(u64 *)e ? " same]" : " other]");
    if (step == 0) break;
    at += step;
  }
}

// Who the process is, as relations that hold on any machine: the real and effective user and
// group are the same, the process and its parent have numbers and differ, and a file it makes is
// its effective user's.
static void who(void) {
  i64 uid = sys(24, (i64[6]){0}).rax, euid = sys(25, (i64[6]){0}).rax;
  i64 gid = sys(47, (i64[6]){0}).rax, egid = sys(43, (i64[6]){0}).rax;
  i64 pid = sys(20, (i64[6]){0}).rax, parent = sys(39, (i64[6]){0}).rax;
  i64 fd = sys(5, (i64[6]){(i64) "who", 0x202, 0644}).rax;
  sys(339, (i64[6]){fd, (i64)buffer});
  // (st_uid of a struct stat with 64-bit inode numbers is at 16)
  i64 owner = *(u32 *)(buffer + 16);
  sys(6, (i64[6]){fd});
  sys(10, (i64[6]){(i64) "who"});
  i64 held[] = {uid == euid, gid == egid, pid > 1, parent > 0, pid != parent,
                pid == (i64)sys(20, (i64[6]){0}).rax, owner == euid};
  puts_("who");
  for (u32 i = 0; i < sizeof held / sizeof *held; i++) { put(' '); dec(held[i]); }
  put('\n');
}

// The region of the memory calls: nothing else has the 64 pages before this address and after it.
#define REGION 0x500000000000
#define AROUND (64 * 4096)
#define PAGES 16

// What the first pages of the region are: `-` cannot be read, `r` can, `w` can also be written, with
// the first byte. The kernel is asked, whose copies fail with EFAULT: access reads a name there,
// getrlimit writes its answer over the last bytes, which are put back.
static void pages(void) {
  puts_("pages");
  for (i64 at = REGION; at < REGION + PAGES * 4096; at += 4096) {
    put(' ');
    struct ret name = sys(33, (i64[6]){at, 0});
    if (name.carry && name.rax == 14) { put('-'); continue; }
    volatile u64 *last = (volatile u64 *)(at + 4080);
    u64 a = last[0], b = last[1];
    int writes = !sys(194, (i64[6]){8, at + 4080}).carry;
    if (writes) last[0] = a, last[1] = b;
    put(writes ? 'w' : 'r');
    dec(*(volatile u8 *)at);
  }
  put('\n');
}

// Where the cases are: a directory of its own below the suite's, so that making it anew changes
// nothing in the system's directories, which others watch.
#define SUITE "/private/tmp/kikizake"
#define PLACE SUITE "/case"
// Whether the case set a time or read a directory: that stays in the directory it was done to.
static int marked;

static void enter(void) {
  sys(136, (i64[6]){(i64)PLACE, 0700});
  if (sys(12, (i64[6]){(i64)PLACE}).carry) sys(1, (i64[6]){125});
}

static void reset(void) {
  // The directory of the cases is emptied of every name a case may use: up to three levels of the
  // letters a to d (and A, for the names that differ only in case).
  static const char letters[] = "abcdA";
  sys(15, (i64[6]){(i64)PLACE, 0700});
  if (sys(12, (i64[6]){(i64)PLACE}).carry) sys(1, (i64[6]){125});
  sys(60, (i64[6]){022});
  for (i64 fd = 3; fd < 256; fd++) sys(6, (i64[6]){fd});
  sys(73, (i64[6]){REGION - AROUND, 2 * AROUND});
  for (int pass = 0; pass < 2; pass++)
    for (int step = 1; step <= 3; step++) {
      // (a directory is made searchable before what is in it, and emptied before it is removed)
      int depth = pass == 0 ? step : 4 - step, total = 1;
      for (int i = 0; i < depth; i++) total *= 5;
      for (int n = 0; n < total; n++) {
        char path[8];
        int v = n, at = 0;
        for (int i = 0; i < depth; i++) {
          if (i) path[at++] = '/';
          path[at++] = letters[v % 5];
          v /= 5;
        }
        path[at] = 0;
        if (pass == 0) sys(15, (i64[6]){(i64)path, 0700});
        else {
          sys(10, (i64[6]){(i64)path});
          sys(137, (i64[6]){(i64)path});
        }
      }
    }
  if (!marked) return;
  marked = 0;
  sys(12, (i64[6]){(i64) "/"});
  sys(137, (i64[6]){(i64)PLACE});
  enter();
}

// The directory is empty when a case starts (its link count and size on APFS): anything left by
// an earlier case would change the answers of this one.
static void empty(void) {
  sys(338, (i64[6]){(i64) ".", (i64)buffer});
  if (*(u16 *)(buffer + 6) != 2 || *(i64 *)(buffer + 96) != 64) {
    puts_("not empty\n");
    flush();
    sys(1, (i64[6]){125});
  }
}

static void bad(u32 line) {
  puts_("bad line ");
  dec(line);
  put('\n');
  flush();
  sys(1, (i64[6]){2});
}

static void call(int count, u32 line) {
  const struct op *op = 0;
  for (u32 i = 0; i < sizeof ops / sizeof *ops; i++)
    if (same(words[0], ops[i].name)) op = &ops[i];
  if (!op) return bad(line);
  i64 a[6] = {0};
  int to = 0, from = 1;
  i64 position = -1;
  static i64 times[4];
  for (const char *k = op->arguments; *k; k++) {
    if (*k == 'z') { a[to++] = (i64)buffer; continue; }
    if (*k == 'p') { a[to++] = (i64)&position; continue; }
    // (ioctl's TIOCGETA, the request isatty(3) makes: _IOR('t', 19, struct termios))
    if (*k == 'g') { a[to++] = 0x40487413; continue; }
    if (*k == 'v') {
      for (int i = 0; i < 4; i++)
        if (from >= count || !number(words[from++], &times[i])) return bad(line);
      a[to++] = (i64)times;
      continue;
    }
    if (from >= count) return bad(line);
    const char *w = words[from++];
    if (*k == 's') a[to++] = (i64)(same(w, "''") ? "" : w);
    else if (*k == 'b') {
      a[to++] = (i64)w;
      a[to++] = same(w, "''") ? 0 : length(w);
    } else {
      i64 v;
      if (!number(w, &v)) return bad(line);
      if (*k == 'o') {
        if (v < 0 || v > (i64)sizeof buffer) return bad(line);
        a[to++] = (i64)buffer;
      }
      if (*k == 'm') v += REGION;
      a[to++] = v;
    }
  }
  if (from != count) return bad(line);
  for (u32 i = 0; i < sizeof buffer; i++) buffer[i] = 0xa5;
  marked |= op->number == 138 || op->number == 139 || op->number == 344;
  struct ret r = sys(op->number, a);
  puts_(op->name);
  if (r.carry) {
    puts_(" errno ");
    dec((i64)r.rax);
  } else {
    put(' ');
    if (*op->shown != 'm') dec((i64)r.rax);
    else if (r.rax - (REGION - AROUND) < 2 * AROUND) dec((i64)(r.rax - REGION));
    else if (!r.rax) puts_("null");
    else puts_("elsewhere");
    if (*op->shown == '2') { put(' '); dec((i64)r.rdx); }
    if (*op->shown == 'd') {
      put(' ');
      for (u64 i = 0; i < r.rax; i++) {
        put("0123456789abcdef"[buffer[i] >> 4]);
        put("0123456789abcdef"[buffer[i] & 15]);
      }
    }
    if (*op->shown == 'l') {
      entries(a[0], r.rax, position);
      // (a buffer of 1024 bytes and more ends in flags: 1, nothing is left)
      if (a[2] >= 1024) { puts_(" flags "); dec(*(u32 *)(buffer + a[2] - 4)); }
    }
    if (*op->shown == 'e') {
      moment_of(" a ", 32); moment_of(" m ", 48); moment_of(" c ", 64); moment_of(" b ", 80);
    }
    if (*op->shown == 'w') {
      puts_(" size "); dec(*(i64 *)(buffer + 96));
      puts_(" blocks "); dec(*(i64 *)(buffer + 104));
      puts_(" of "); dec(*(int *)(buffer + 112));
      puts_(" flags "); dec(*(u32 *)(buffer + 116));
    }
    if (*op->shown == 't') {
      // struct stat with 64-bit inode numbers (xnu bsd/sys/stat.h): the mode at 4, the link
      // count at 6, the size at 96. Times, owners, blocks and inode numbers differ per run.
      u32 mode = *(u16 *)(buffer + 4), links = *(u16 *)(buffer + 6);
      puts_(" mode "); oct(mode);
      puts_(" links "); dec(links);
      puts_(" size "); dec(*(i64 *)(buffer + 96));
    }
  }
  put('\n');
}

void run(void) {
  // the number of descriptors differs from shell to shell: setrlimit(RLIMIT_NOFILE, 64)
  if (sys(195, (i64[6]){8, (i64)(u64[2]){64, 64}}).carry) sys(1, (i64[6]){125});
  sys(136, (i64[6]){(i64)SUITE, 0700});
  enter();
  u32 line = 0;
  for (const char *p = cases; p < cases_end;) {
    int count = 0;
    line++;
    int comment = *p == '#';
    while (p < cases_end && *p != '\n') {
      if (*p == ' ') { p++; continue; }
      int n = 0;
      while (p < cases_end && *p != ' ' && *p != '\n') {
        if (!comment) {
          if (count == WORDS || n == WORD - 1) return bad(line);
          words[count][n] = *p;
        }
        n++;
        p++;
      }
      if (!comment) words[count++][n] = 0;
    }
    p++;
    if (comment || !count) continue;
    if (same(words[0], "case") && count == 2) {
      reset();
      empty();
      moment = 0;
      boundary();
      puts_("case "); puts_(words[1]); put('\n');
    } else if (same(words[0], "end") && count == 1) {
      puts_("end\n");
      flush();
    } else if (same(words[0], "tick") && count == 1) {
      if (++moment == MOMENTS) return bad(line);
      boundary();
      puts_("tick\n");
    } else if (same(words[0], "pages") && count == 1) pages();
    else if (same(words[0], "who") && count == 1) who();
    else if (same(words[0], "feed") && count == 2) continue; // (what runner/pass.sh sends to standard input)
    else if (same(words[0], "piped") && count == 1) continue; // (runner/pass.sh made the pipe)
    else call(count, line);
  }
  reset();
  sys(12, (i64[6]){(i64) "/"});
  sys(137, (i64[6]){(i64)PLACE});
  sys(137, (i64[6]){(i64)SUITE});
  puts_("done\n");
  flush();
  sys(1, (i64[6]){0});
}
