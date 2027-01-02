// スレッドが終わるときの後始末が見る置き場所と、消した鍵への操作。
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>

static void poke(uint64_t slot, uint64_t value) {
    __asm__ volatile("movq %0, %%gs:(%1)" : : "r"(value), "r"(slot * 8) : "memory");
}

static pthread_key_t low, middle, high;

static void destroyed(void *value) { printf("destructor %llu\n", (unsigned long long)(uintptr_t)value); }

static void *above(void *unused) {
    (void)unused;
    pthread_setspecific(middle, NULL);
    poke(low, 1);
    poke(high, 3);
    return NULL;
}

static void *untouched(void *unused) {
    (void)unused;
    poke(low, 4);
    return NULL;
}

static void *cleared(void *unused) {
    (void)unused;
    pthread_setspecific(high, (void *)5);
    pthread_setspecific(high, NULL);
    poke(low, 6);
    poke(middle, 7);
    return NULL;
}

static void run(const char *name, void *(*body)(void *)) {
    printf("%s\n", name);
    pthread_t thread;
    pthread_create(&thread, NULL, body, NULL);
    pthread_join(thread, NULL);
}

int main(void) {
    setvbuf(stdout, NULL, _IONBF, 0);
    pthread_key_create(&low, destroyed);
    pthread_key_create(&middle, destroyed);
    pthread_key_create(&high, destroyed);
    run("above", above);
    run("untouched", untouched);
    run("cleared", cleared);
    pthread_key_delete(middle);
    printf("get deleted %llu\n", (unsigned long long)(uintptr_t)pthread_getspecific(middle));
    printf("set deleted %d\n", pthread_setspecific(middle, (void *)8));
    printf("get after set %llu\n", (unsigned long long)(uintptr_t)pthread_getspecific(middle));
    printf("delete deleted %d\n", pthread_key_delete(middle));
    printf("set never made %d\n", pthread_setspecific(700, (void *)9));
    printf("get never made %llu\n", (unsigned long long)(uintptr_t)pthread_getspecific(700));
    printf("set system %d set past %d set zero %d\n", pthread_setspecific(5, (void *)1), pthread_setspecific(768, (void *)1), pthread_setspecific(0, (void *)1));
    printf("delete system %d past %d never %d\n", pthread_key_delete(5), pthread_key_delete(768), pthread_key_delete(700));
    return 0;
}
