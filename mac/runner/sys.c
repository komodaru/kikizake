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
// t a struct stat.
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

static void reset(void) {
  // The current directory goes back to the suite's own, which is then emptied of every name a
  // case may use: up to three levels of the letters a to d (and A, for the names that differ
  // only in case).
  static const char letters[] = "abcdA";
  sys(15, (i64[6]){(i64) "/private/tmp/kikizake", 0700});
  if (sys(12, (i64[6]){(i64) "/private/tmp/kikizake"}).carry) sys(1, (i64[6]){125});
  sys(60, (i64[6]){022});
  for (i64 fd = 3; fd < 256; fd++) sys(6, (i64[6]){fd});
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
}

// The suite's directory is empty when a case starts (its link count and size on APFS): anything
// left by an earlier case would change the answers of this one.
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
  for (const char *k = op->arguments; *k; k++) {
    if (*k == 'z') { a[to++] = (i64)buffer; continue; }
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
      a[to++] = v;
    }
  }
  if (from != count) return bad(line);
  for (u32 i = 0; i < sizeof buffer; i++) buffer[i] = 0xa5;
  struct ret r = sys(op->number, a);
  puts_(op->name);
  if (r.carry) {
    puts_(" errno ");
    dec((i64)r.rax);
  } else {
    put(' ');
    dec((i64)r.rax);
    if (*op->shown == '2') { put(' '); dec((i64)r.rdx); }
    if (*op->shown == 'd') {
      put(' ');
      for (u64 i = 0; i < r.rax; i++) {
        put("0123456789abcdef"[buffer[i] >> 4]);
        put("0123456789abcdef"[buffer[i] & 15]);
      }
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
  sys(136, (i64[6]){(i64) "/private/tmp/kikizake", 0700});
  if (sys(12, (i64[6]){(i64) "/private/tmp/kikizake"}).carry) sys(1, (i64[6]){125});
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
      puts_("case "); puts_(words[1]); put('\n');
    } else if (same(words[0], "end") && count == 1) {
      puts_("end\n");
      flush();
    } else call(count, line);
  }
  reset();
  sys(12, (i64[6]){(i64) "/"});
  sys(137, (i64[6]){(i64) "/private/tmp/kikizake"});
  puts_("done\n");
  flush();
  sys(1, (i64[6]){0});
}
