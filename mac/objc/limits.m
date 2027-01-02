// `sysconf` の表と、`readv`・`writev`、pthread の条件変数・rwlock・鍵・atfork、`faccessat`、名前の引き当て、大文字小文字を
// 除いた比べ方、丸め、プロセスの組、`utimes`、`getrusage`。
typedef unsigned long word;
typedef struct { void *base; word length; } Vector;

extern int printf(const char *, ...);
extern int fflush(void *);
extern long sysconf(int);
extern int *__error(void);
extern int pipe(int *);
extern int close(int);
extern long read(int, void *, word);
extern long write(int, const void *, word);
extern long readv(int, const Vector *, int);
extern long writev(int, const Vector *, int);
extern int open(const char *, int, ...);
extern int unlink(const char *);
extern void *memset(void *, int, word);
extern int pthread_cond_init(void *, const void *);
extern int pthread_cond_signal(void *);
extern int pthread_cond_broadcast(void *);
extern int pthread_cond_destroy(void *);
extern int pthread_cond_timedwait(void *, void *, const void *);
extern int pthread_mutex_init(void *, const void *);
extern int pthread_mutex_lock(void *);
extern int pthread_mutex_unlock(void *);
extern int pthread_rwlock_init(void *, const void *);
extern int pthread_rwlock_rdlock(void *);
extern int pthread_rwlock_wrlock(void *);
extern int pthread_rwlock_unlock(void *);
extern int pthread_rwlock_destroy(void *);
extern int pthread_key_create(word *, void (*)(void *));
extern int pthread_key_delete(word);
extern int pthread_setspecific(word, const void *);
extern void *pthread_getspecific(word);
extern int pthread_atfork(void (*)(void), void (*)(void), void (*)(void));
extern int fork(void);
extern int waitpid(int, int *, int);
extern void _exit(int);
extern int faccessat(int, const char *, int, int);
extern int getpwnam_r(const char *, void *, char *, word, void **);
extern int getgrnam_r(const char *, void *, char *, word, void **);
extern int strcasecmp(const char *, const char *);
extern int strncasecmp(const char *, const char *, word);
extern int __toupper(int);
extern char *__strncpy_chk(char *, const char *, word, word);
extern double floor(double);
extern double trunc(double);
extern int getpid(void);
extern int getpgid(int);
extern int getsid(int);
extern int utimes(const char *, const long *);
extern int stat_inode64(const char *, void *) __asm("_stat$INODE64");
extern int getrusage(int, void *);

#define ERR (*__error())

static void table(void) {
    for (int name = -1; name <= 201; name++) {
        if (name == 57 || name == 58 || name == 200) continue;
        ERR = 0;
        long value = sysconf(name);
        if (value != -1 || ERR != 0) printf("sysconf %d %ld %d\n", name, value, ERR);
    }
}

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

static void threads(void) {
    static word condition[8], mutex[8], lock[32];
    printf("cond %d %d %d\n", pthread_cond_init(condition, 0), pthread_cond_signal(condition), pthread_cond_broadcast(condition));
    pthread_mutex_init(mutex, 0);
    pthread_mutex_lock(mutex);
    long past[2] = {1, 0};
    printf("timedwait %d\n", pthread_cond_timedwait(condition, mutex, past));
    long odd[2] = {1, 2000000000};
    printf("timedwaitbad %d\n", pthread_cond_timedwait(condition, mutex, odd));
    pthread_mutex_unlock(mutex);
    printf("conddestroy %d\n", pthread_cond_destroy(condition));
    printf("rwlock %d", pthread_rwlock_init(lock, 0));
    printf(" %d", pthread_rwlock_rdlock(lock));
    printf(" %d", pthread_rwlock_rdlock(lock));
    printf(" %d", pthread_rwlock_unlock(lock));
    printf(" %d", pthread_rwlock_unlock(lock));
    printf(" %d", pthread_rwlock_wrlock(lock));
    printf(" %d", pthread_rwlock_unlock(lock));
    printf(" %d\n", pthread_rwlock_destroy(lock));
    word key = 0;
    int made = pthread_key_create(&key, 0);
    int set = pthread_setspecific(key, &key);
    int gone = pthread_key_delete(key);
    printf("key %d %d %d %d\n", made, set, gone, pthread_key_delete(key));
    printf("keyafter %d %d\n", pthread_setspecific(key, &key), pthread_getspecific(key) != 0);
}

static void first(void) { printf("prepare 1\n"); }
static void second(void) { printf("prepare 2\n"); }
static void parent1(void) { printf("parent 1\n"); }
static void parent2(void) { printf("parent 2\n"); }
static void child1(void) { printf("child 1\n"); }
static void child2(void) { printf("child 2\n"); fflush(0); }

static void forking(void) {
    printf("atfork %d %d\n", pthread_atfork(first, parent1, child1), pthread_atfork(second, parent2, child2));
    fflush(0);
    int child = fork();
    if (child == 0) _exit(0);
    int status = 0;
    waitpid(child, &status, 0);
}

static void names(void) {
    const char *path = "/private/tmp/sake-limits";
    unlink(path);
    close(open(path, 0x601, 0644));
    ERR = 0;
    printf("faccessat %d %d", faccessat(-2, path, 0, 0), faccessat(-2, path, 4, 0x10));
    printf(" %d", faccessat(-2, path, 1, 0));
    printf(" %d", ERR);
    printf(" %d", faccessat(-2, "/private/tmp/sake-none", 0, 0));
    printf(" %d\n", ERR);
    long times[4] = {1000, 5, 2000, 7};
    static long held[64];
    printf("utimes %d", utimes(path, times));
    stat_inode64(path, held);
    printf(" %ld %ld %ld %ld", held[4], held[5], held[6], held[7]);
    printf(" %d", utimes("/private/tmp/sake-none", times));
    printf(" %d\n", ERR);
    unlink(path);
    static word record[32];
    static char room[4096];
    void *found = 0;
    int result = getpwnam_r("root", record, room, sizeof room, &found);
    printf("pwnam %d %d %d\n", result, found != 0, found ? (int)((unsigned *)record)[4] : -1);
    result = getpwnam_r("sake-nobody-here", record, room, sizeof room, &found);
    printf("pwmissing %d %d\n", result, found != 0);
    result = getgrnam_r("wheel", record, room, sizeof room, &found);
    printf("grnam %d %d %d\n", result, found != 0, found ? (int)((unsigned *)record)[4] : -1);
    result = getgrnam_r("sake-nobody-here", record, room, sizeof room, &found);
    printf("grmissing %d %d\n", result, found != 0);
    result = getgrnam_r("wheel", record, room, 1, &found);
    printf("grsmall %d %d\n", result, found != 0);
}

static void strings(void) {
    printf("case %d %d %d\n", strcasecmp("Hello", "hELLO"), strcasecmp("a", "C"), strcasecmp("\xc0", "a"));
    printf("ncase %d %d %d\n", strncasecmp("abcX", "ABCy", 3), strncasecmp("abcX", "ABCy", 4), strncasecmp("a", "b", 0));
    printf("upper %d %d %d %d\n", __toupper('a'), __toupper('Z'), __toupper(-1), __toupper(0xe9));
    char to[8];
    memset(to, '#', 8);
    __strncpy_chk(to, "ab", 6, 8);
    printf("strncpy %d %d %d %d %d %d %d\n", to[0], to[1], to[2], to[3], to[4], to[5], to[6]);
    double inputs[] = {2.5, -2.5, -0.5, 0.5, -0.0, 1e300, 4503599627370495.5, -__builtin_inf(), __builtin_nan("")};
    for (int i = 0; i < 9; i++) {
        volatile double value = inputs[i];
        double low = floor(value), cut = trunc(value);
        word a, b;
        __builtin_memcpy(&a, &low, 8);
        __builtin_memcpy(&b, &cut, 8);
        printf("round %d %lx %lx\n", i, a, b);
    }
}

static void processes(void) {
    printf("pgid %d %d", getpgid(0) == getpgid(getpid()), getsid(0) == getsid(getpid()));
    ERR = 0;
    printf(" %d", getpgid(99999999));
    printf(" %d", ERR);
    printf(" %d", getsid(99999999));
    printf(" %d\n", ERR);
    static long usage[32];
    memset(usage, 0x55, sizeof usage);
    int result = getrusage(0, usage);
    printf("rusage %d %d %d %d", result, usage[0] >= 0, usage[4] > 0, usage[18] == 0x5555555555555555);
    printf(" %d", getrusage(-1, usage));
    ERR = 0;
    printf(" %d", getrusage(7, usage));
    printf(" %d\n", ERR);
}

int main(void) {
    table();
    vectors();
    threads();
    forking();
    names();
    strings();
    processes();
    return 0;
}
