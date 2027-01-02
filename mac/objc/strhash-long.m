// hash_search の、長い鍵 (32 ビットの値が負になる) の列の番号と、asprintf の確保の大きさ。
typedef unsigned long word;
typedef struct node { char *key; void *data; struct node *next; } node;
typedef struct { int size; node **buckets; } table;
extern int printf(const char *, ...);
extern int fflush(void *);
extern table *hash_create(int);
extern void *hash_search(table *, char *, void *, void (*)(void *));
extern int asprintf(char **, const char *, ...);
extern word malloc_size(const void *);
extern void free(void *);

int main(void) {
    static char key[128];
    static int datum;
    int lengths[] = {16, 20, 24, 25, 26, 27, 28, 40, 64, 100};
    for (int byte = 0; byte < 3; byte++) {
        for (word l = 0; l < sizeof lengths / sizeof lengths[0]; l++) {
            table *t = hash_create(97);
            int n = lengths[l];
            for (int i = 0; i < n; i++) key[i] = byte == 0 ? 'a' : byte == 1 ? (char)0xff : 33 + (i * 7) % 90;
            key[n] = 0;
            printf("key %d %d", byte, n);
            fflush(0);
            void *made = hash_search(t, key, &datum, 0);
            long place = 100000;
            for (long i = -96; i < 97; i++)
                if (t->buckets[i] == made) place = i;
            printf(" place %ld found %d\n", place, hash_search(t, key, 0, 0) == &datum);
            fflush(0);
        }
    }

    int widths[] = {1, 15, 16, 126, 127, 128, 129, 200, 255, 256, 300, 500, 1000, 1007, 1008, 1009, 2000, 3000, 4095, 4096, 10000, 32768, 70000, 200000};
    for (word w = 0; w < sizeof widths / sizeof widths[0]; w++) {
        char *out = 0;
        int length = asprintf(&out, "%*s", widths[w], "");
        printf("asprintf %d room %lu\n", length, malloc_size(out));
        free(out);
    }
    return 0;
}
