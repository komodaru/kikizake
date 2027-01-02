// APFS の名前の同じさと使えない文字のうち、2 バイトに入らない番号。
typedef unsigned long word;
typedef long off;
extern int printf(const char *, ...);
extern int snprintf(char *, word, const char *, ...);
extern int *__error(void);
extern int open(const char *, int, ...);
extern long read(int, void *, word);
extern long write(int, const void *, word);
extern int close(int);
extern int mkdir(const char *, unsigned short);
extern int chdir(const char *);
extern char *mkdtemp(char *);
extern void *opendir(const char *) __asm("_opendir$INODE64");
struct entry { unsigned long long ino, seek; unsigned short reclen, namlen; unsigned char type; char name[1024]; };
extern struct entry *readdir(void *) __asm("_readdir$INODE64");
extern int closedir(void *);

#define ERR (*__error())
#define O_WRONLY 1
#define O_CREAT 0x200
#define O_EXCL 0x800

static int put(char *to, unsigned c) {
    if (c < 0x80) { to[0] = (char)c; return 1; }
    if (c < 0x800) { to[0] = (char)(0xc0 | c >> 6); to[1] = (char)(0x80 | (c & 63)); return 2; }
    if (c < 0x10000) { to[0] = (char)(0xe0 | c >> 12); to[1] = (char)(0x80 | (c >> 6 & 63)); to[2] = (char)(0x80 | (c & 63)); return 3; }
    to[0] = (char)(0xf0 | c >> 18); to[1] = (char)(0x80 | (c >> 12 & 63)); to[2] = (char)(0x80 | (c >> 6 & 63)); to[3] = (char)(0x80 | (c & 63)); return 4;
}

static int create(const char *name, unsigned number) {
    ERR = 0;
    int fd = open(name, O_WRONLY | O_CREAT | O_EXCL, 0644);
    if (fd < 0) return ERR;
    write(fd, &number, 4);
    close(fd);
    return 0;
}

static long holder(const char *name) {
    unsigned number = 0;
    int fd = open(name, 0);
    if (fd < 0) return -ERR;
    read(fd, &number, 4);
    close(fd);
    return number;
}

/* 続く番号で同じ誤りになる範囲をまとめて書く */
static unsigned first, last;
static int held;
static void refused(unsigned c, int error) {
    if (held && error == held && c == last + 1) { last = c; return; }
    if (held) printf("refused %04x %04x %d\n", first, last, held);
    first = last = c;
    held = error;
}

/* 4096 文字ごとの置き場に一文字の名前を順に作る (大文字と小文字の組は同じ置き場に入る) */
static void block(unsigned from) {
    char place[16];
    snprintf(place, sizeof place, "b%05x", from);
    mkdir(place, 0755);
    chdir(place);
    for (unsigned c = from; c < from + 0x1000; c++) {
        char name[8];
        name[put(name, c)] = 0;
        int error = create(name, c);
        if (error == 17) printf("same %05x %lx\n", c, holder(name));
        else if (error) refused(c, error);
    }
    chdir("..");
}

int main(void) {
    static char top[] = "/tmp/planesXXXXXX";
    if (!mkdtemp(top) || chdir(top)) return 1;
    for (unsigned from = 0x10000; from < 0x40000; from += 0x1000) block(from);
    block(0xe0000);
    refused(0, 0);
    return 0;
}
