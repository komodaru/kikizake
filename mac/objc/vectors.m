// `readv`・`writev`。
typedef unsigned long word;
typedef struct { void *base; word length; } Vector;
extern int printf(const char *, ...);
extern int *__error(void);
extern int pipe(int *);
extern int close(int);
extern long readv(int, const Vector *, int);
extern long writev(int, const Vector *, int);

#define ERR (*__error())

static void vectors(void) {
    int ends[2];
    pipe(ends);
    char a[] = "abc", b[] = "defgh";
    Vector out[3] = {{a, 3}, {0, 0}, {b, 5}};
    printf("writev %ld\n", writev(ends[1], out, 3));
    char x[2], y[10];
    Vector in[2] = {{x, 2}, {y, 10}};
    long got = readv(ends[0], in, 2);
    printf("readv %ld %.2s %.6s\n", got, x, y);
    ERR = 0;
    printf("writev0 %ld %d\n", writev(ends[1], out, 0), ERR);
    ERR = 0;
    printf("writevmany %ld %d\n", writev(ends[1], out, 1025), ERR);
    ERR = 0;
    printf("writevbad %ld %d\n", writev(99, out, 1), ERR);
    ERR = 0;
    printf("readv0 %ld %d\n", readv(ends[0], in, 0), ERR);
    ERR = 0;
    printf("writevorder %ld %d\n", writev(99, out, 0), ERR);
    ERR = 0;
    printf("writevreadend %ld %d\n", writev(ends[0], out, 1), ERR);
    ERR = 0;
    printf("readvwriteend %ld %d\n", readv(ends[1], in, 2), ERR);
    ERR = 0;
    printf("writevvector %ld %d\n", writev(ends[1], (const Vector *)1, 1), ERR);
    Vector wild[2] = {{a, 1}, {(void *)1, 3}};
    ERR = 0;
    printf("writevbase %ld %d\n", writev(ends[1], wild, 2), ERR);
    Vector huge[2] = {{a, 1}, {a, (word)-1}};
    ERR = 0;
    printf("writevhuge %ld %d\n", writev(ends[1], huge, 2), ERR);
    close(ends[1]);
    printf("drained %ld\n", readv(ends[0], in, 2));
    printf("readvend %ld\n", readv(ends[0], in, 2));
    close(ends[0]);
}

int main(void) {
    vectors();
    return 0;
}
