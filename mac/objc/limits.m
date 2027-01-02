// `sysconf` の表。
typedef unsigned long word;
typedef struct { void *base; word length; } Vector;
extern int printf(const char *, ...);
extern long sysconf(int);
extern int *__error(void);

#define ERR (*__error())

static void table(void) {
    for (int name = -1; name <= 201; name++) {
        if (name == 57 || name == 58 || name == 200) continue;
        ERR = 0;
        long value = sysconf(name);
        if (value != -1 || ERR != 0) printf("sysconf %d %ld %d\n", name, value, ERR);
    }
}

int main(void) {
    table();
    return 0;
}
