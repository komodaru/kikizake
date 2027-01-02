// 触れられない番地を含む列への `readv` (パイプとファイル)。
typedef unsigned long word;
typedef struct { void *base; word length; } Vector;
extern long write(int, const void *, word);
extern long read(int, void *, word);
extern int open(const char *, int, ...);
extern int unlink(const char *);
extern long lseek(int, long, int);
extern int printf(const char *, ...);
extern int *__error(void);
extern int pipe(int *);
extern int close(int);
extern long readv(int, const Vector *, int);
extern long writev(int, const Vector *, int);

#define ERR (*__error())

static void pipes(void) {
    int ends[2];
    char x[2] = {'-', '-'}, rest[8];
    pipe(ends);
    write(ends[1], "abcd", 4);
    Vector wild[2] = {{x, 2}, {(void *)1, 4}};
    ERR = 0;
    printf("readvbase %ld %d %.2s\n", readv(ends[0], wild, 2), ERR, x);
    write(ends[1], "z", 1);
    long left = read(ends[0], rest, 8);
    printf("readvleft %ld %.*s\n", left, (int)left, rest);
    close(ends[0]);
    close(ends[1]);
}

static void files(void) {
    const char *path = "/private/tmp/sake-vectorread";
    unlink(path);
    int fd = open(path, 0x602, 0644);
    write(fd, "abcabcdef", 9);
    lseek(fd, 0, 0);
    char x[2] = {'-', '-'}, rest[12];
    Vector wild[2] = {{x, 2}, {(void *)1, 4}};
    ERR = 0;
    printf("filereadv %ld %d %.2s\n", readv(fd, wild, 2), ERR, x);
    printf("fileat %ld\n", lseek(fd, 0, 1));
    long left = read(fd, rest, 12);
    printf("filerest %ld %.*s\n", left, (int)left, rest);
    close(fd);
    unlink(path);
}

int main(void) {
    pipes();
    files();
    return 0;
}
