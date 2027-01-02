// 機械の情報 (CTL_HW) を尋ねた答えと、入れ物の大きさの扱い。CPU の数と記憶の量は機械で変わるので、形だけを書く。
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include <sys/sysctl.h>
#include <unistd.h>

static void ask(const char *label, int which, size_t room, int show) {
    int name[2] = {CTL_HW, which};
    unsigned char buffer[16];
    memset(buffer, 0xAA, sizeof buffer);
    size_t length = room;
    errno = 0;
    int result = sysctl(name, 2, buffer, &length, NULL, 0);
    printf("%s room %zu result %d errno %d length %zu", label, room, result, result ? errno : 0, length);
    if (show) {
        printf(" bytes");
        for (int at = 0; at < 12; at++) printf(" %02x", buffer[at]);
    } else {
        unsigned long long value = 0;
        memcpy(&value, buffer, length < 8 ? length : 8);
        printf(" positive %d rest %02x", value > 0, buffer[length < 15 ? length : 15]);
    }
    printf("\n");
}

static void size(const char *label, int which) {
    int name[2] = {CTL_HW, which};
    size_t length = 99;
    int result = sysctl(name, 2, NULL, &length, NULL, 0);
    printf("%s size result %d length %zu\n", label, result, length);
}

int main(void) {
    size("ncpu", HW_NCPU);
    size("pagesize", HW_PAGESIZE);
    size("memsize", HW_MEMSIZE);
    size("availcpu", HW_AVAILCPU);
    ask("ncpu", HW_NCPU, 4, 0);
    ask("ncpu", HW_NCPU, 8, 0);
    ask("ncpu", HW_NCPU, 2, 1);
    ask("ncpu", HW_NCPU, 0, 1);
    ask("pagesize", HW_PAGESIZE, 4, 1);
    ask("pagesize", HW_PAGESIZE, 8, 1);
    ask("pagesize", HW_PAGESIZE, 2, 1);
    ask("memsize", HW_MEMSIZE, 8, 0);
    ask("memsize", HW_MEMSIZE, 4, 0);
    ask("availcpu", HW_AVAILCPU, 4, 0);
    int ncpu = 0, online = (int)sysconf(_SC_NPROCESSORS_ONLN), configured = (int)sysconf(_SC_NPROCESSORS_CONF), byname = 0;
    size_t length = 4;
    int name[2] = {CTL_HW, HW_NCPU};
    sysctl(name, 2, &ncpu, &length, NULL, 0);
    length = 4;
    int result = sysctlbyname("hw.ncpu", &byname, &length, NULL, 0);
    printf("same online %d configured %d byname %d result %d\n", online == ncpu, configured == ncpu, byname == ncpu, result);
    printf("getpagesize %d sysconf %ld\n", getpagesize(), sysconf(_SC_PAGESIZE));
    return 0;
}
