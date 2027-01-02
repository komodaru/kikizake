// スレッドごとの値の置き場所 (GS の指す先) と pthread の鍵の関係。
#include <errno.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <unistd.h>

static uint64_t peek(uint64_t slot) {
    uint64_t value;
    __asm__ volatile("movq %%gs:(%1), %0" : "=r"(value) : "r"(slot * 8));
    return value;
}

static void poke(uint64_t slot, uint64_t value) {
    __asm__ volatile("movq %0, %%gs:(%1)" : : "r"(value), "r"(slot * 8) : "memory");
}

static pthread_key_t kept, dying;
static volatile int stage;

static void await(int wanted) {
    while (stage != wanted) usleep(1000);
}

static void destroyed(void *value) { printf("destructor %llu\n", (unsigned long long)(uintptr_t)value); }

static void shape(const char *who) {
    printf("%s self %d nonzero %d errno %d slot6 %llu\n", who, peek(0) == (uint64_t)pthread_self(), peek(0) != 0,
           peek(1) == (uint64_t)&errno, (unsigned long long)peek(6));
}

static void *other(void *unused) {
    (void)unused;
    shape("other");
    printf("other kept slot %llu get %llu\n", (unsigned long long)peek(kept),
           (unsigned long long)(uintptr_t)pthread_getspecific(kept));
    poke(6, 0x456);
    pthread_setspecific(kept, (void *)0x33);
    poke(dying, 7);
    stage = 1;
    await(2);
    printf("other after delete and create: slot %llu get %llu\n", (unsigned long long)peek(kept),
           (unsigned long long)(uintptr_t)pthread_getspecific(kept));
    return NULL;
}

int main(void) {
    setvbuf(stdout, NULL, _IONBF, 0);
    shape("main");
    poke(6, 0x123);
    printf("main slot6 %llu\n", (unsigned long long)peek(6));
    pthread_key_t first, second;
    pthread_key_create(&first, NULL);
    pthread_key_create(&second, NULL);
    pthread_key_create(&kept, NULL);
    pthread_key_create(&dying, destroyed);
    printf("keys %lu %lu %lu %lu\n", (unsigned long)first, (unsigned long)second, (unsigned long)kept, (unsigned long)dying);
    pthread_setspecific(first, (void *)0x11);
    printf("set then slot %llu\n", (unsigned long long)peek(first));
    poke(second, 0x22);
    printf("poke then get %llu\n", (unsigned long long)(uintptr_t)pthread_getspecific(second));
    pthread_key_delete(first);
    printf("deleted slot %llu\n", (unsigned long long)peek(first));
    pthread_key_t again;
    pthread_key_create(&again, NULL);
    printf("again %lu get %llu\n", (unsigned long)again, (unsigned long long)(uintptr_t)pthread_getspecific(again));
    pthread_setspecific(kept, (void *)0x44);
    pthread_t thread;
    pthread_create(&thread, NULL, other, NULL);
    await(1);
    printf("main keeps %llu slot6 %llu\n", (unsigned long long)(uintptr_t)pthread_getspecific(kept), (unsigned long long)peek(6));
    pthread_key_delete(kept);
    printf("main deleted slot %llu\n", (unsigned long long)peek(kept));
    pthread_key_t renewed;
    pthread_key_create(&renewed, NULL);
    printf("renewed %lu\n", (unsigned long)renewed);
    stage = 2;
    pthread_join(thread, NULL);
    for (int made = 0;; made++) {
        pthread_key_t key;
        int failed = pthread_key_create(&key, NULL);
        if (failed != 0) {
            printf("made %d more, then %d\n", made, failed);
            break;
        }
    }
    return 0;
}
