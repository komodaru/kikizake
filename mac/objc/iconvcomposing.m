// `iconv` の UTF-8-MAC からの合成と、知らない文字コード。
typedef unsigned long word;
extern int printf(const char *, ...);
extern int *__error(void);
extern void *iconv_open(const char *, const char *);
extern word iconv(void *, char **, word *, char **, word *);
extern int iconv_close(void *);

#define ERR (*__error())

static void converted(void *handle, const char *text, word length, word room) {
    static char out[64];
    char *in = (char *)text, *to = out;
    word left = length, free = room;
    ERR = 0;
    word result = iconv(handle, &in, &left, &to, &free);
    printf("%ld %d %lu %lu %ld:", (long)result, ERR, left, free, (long)(in - text));
    for (char *at = out; at < to; at++) printf(" %02x", (unsigned char)*at);
    printf("\n");
}


/* 合成の後ろになりうる文字 (Unicode 15.1 の正準分解の二文字目と、ハングルの中声と終声) */
static const unsigned seconds[] = {0x0300, 0x0301, 0x0302, 0x0303, 0x0304, 0x0306, 0x0307, 0x0308, 0x0309, 0x030a, 0x030b, 0x030c, 0x030f, 0x0311, 0x0313, 0x0314, 0x031b, 0x0323, 0x0324, 0x0325, 0x0326, 0x0327, 0x0328, 0x032d, 0x032e, 0x0330, 0x0331, 0x0338, 0x0342, 0x0345, 0x05b4, 0x05b7, 0x05b8, 0x05b9, 0x05bc, 0x05bf, 0x05c1, 0x05c2, 0x0653, 0x0654, 0x0655, 0x093c, 0x09bc, 0x09be, 0x09d7, 0x0a3c, 0x0b3c, 0x0b3e, 0x0b56, 0x0b57, 0x0bbe, 0x0bd7, 0x0c56, 0x0cc2, 0x0cd5, 0x0cd6, 0x0d3e, 0x0d57, 0x0dca, 0x0dcf, 0x0ddf, 0x0f72, 0x0f74, 0x0f80, 0x0fb5, 0x0fb7, 0x102e, 0x1161, 0x1162, 0x1163, 0x1164, 0x1165, 0x1166, 0x1167, 0x1168, 0x1169, 0x116a, 0x116b, 0x116c, 0x116d, 0x116e, 0x116f, 0x1170, 0x1171, 0x1172, 0x1173, 0x1174, 0x1175, 0x11a8, 0x11a9, 0x11aa, 0x11ab, 0x11ac, 0x11ad, 0x11ae, 0x11af, 0x11b0, 0x11b1, 0x11b2, 0x11b3, 0x11b4, 0x11b5, 0x11b6, 0x11b7, 0x11b8, 0x11b9, 0x11ba, 0x11bb, 0x11bc, 0x11bd, 0x11be, 0x11bf, 0x11c0, 0x11c1, 0x11c2, 0x1b35, 0x3099, 0x309a, 0x110ba, 0x11127, 0x1133e, 0x11357, 0x114b0, 0x114ba, 0x114bd, 0x115af, 0x11930, 0x1d165, 0x1d16e, 0x1d16f, 0x1d170, 0x1d171, 0x1d172};

static int put(char *to, unsigned c) {
    if (c < 0x80) { to[0] = (char)c; return 1; }
    if (c < 0x800) { to[0] = (char)(0xc0 | c >> 6); to[1] = (char)(0x80 | (c & 63)); return 2; }
    if (c < 0x10000) { to[0] = (char)(0xe0 | c >> 12); to[1] = (char)(0x80 | (c >> 6 & 63)); to[2] = (char)(0x80 | (c & 63)); return 3; }
    to[0] = (char)(0xf0 | c >> 18); to[1] = (char)(0x80 | (c >> 12 & 63)); to[2] = (char)(0x80 | (c >> 6 & 63)); to[3] = (char)(0x80 | (c & 63)); return 4;
}

/* 変わらずに移れば 0。変われば 1 で、out と length と result に答え */
static int changed(void *handle, const char *text, int size, char *out, int *length, long *result) {
    char *in = (char *)text, *to = out;
    word left = (word)size, free = 32;
    iconv(handle, 0, 0, 0, 0);
    ERR = 0;
    *result = (long)iconv(handle, &in, &left, &to, &free);
    *length = (int)(to - out);
    if (*result != 0 || left != 0 || *length != size) return 1;
    for (int i = 0; i < size; i++) if (out[i] != text[i]) return 1;
    return 0;
}

static void said(const char *what, unsigned a, unsigned b, const char *out, int length, long result) {
    printf("%s %04x %04x %ld %d:", what, a, b, result, result ? ERR : 0);
    for (int i = 0; i < length; i++) printf(" %02x", (unsigned char)out[i]);
    printf("\n");
}

/* ハングルの算術の合成。合成できなければ 0 */
static unsigned hangul(unsigned a, unsigned b) {
    if (a >= 0x1100 && a <= 0x1112 && b >= 0x1161 && b <= 0x1175) return 0xac00 + ((a - 0x1100) * 21 + (b - 0x1161)) * 28;
    if (a >= 0xac00 && a <= 0xd7a3 && (a - 0xac00) % 28 == 0 && b >= 0x11a8 && b <= 0x11c2) return a + (b - 0x11a7);
    return 0;
}

static void singles(void *handle) {
    unsigned refused = 0;
    for (unsigned c = 1; c < 0x110000; c++) {
        if (c >= 0xd800 && c < 0xe000) continue;
        char text[8], out[32]; int length; long result;
        int size = put(text, c);
        if (!changed(handle, text, size, out, &length, &result)) continue;
        if (c >= 0x10000 && result == -1 && ERR == 92 && length == 0) { refused++; continue; }
        said("one", c, 0, out, length, result);
    }
    printf("supplementary %u\n", refused);
}

static void pairs(void *handle) {
    unsigned syllables = 0;
    for (unsigned a = 1; a < 0xfffe; a++) {
        if (a >= 0xd800 && a < 0xe000) continue;
        for (unsigned i = 0; i < sizeof seconds / sizeof seconds[0]; i++) {
            unsigned b = seconds[i];
            if (b >= 0x10000) continue;
            char text[8], out[32], joined[8]; int length; long result;
            int size = put(text, a);
            size += put(text + size, b);
            if (!changed(handle, text, size, out, &length, &result)) continue;
            unsigned whole = hangul(a, b);
            if (whole && result == 0 && length == put(joined, whole) && out[0] == joined[0] && out[1] == joined[1] && out[2] == joined[2]) { syllables++; continue; }
            said("pair", a, b, out, length, result);
        }
    }
    printf("syllables %u\n", syllables);
}

int main(void) {
    void *handle = iconv_open("UTF-8", "UTF-8-MAC");
    printf("open %d\n", handle != (void *)-1);
    converted(handle, "e\xcc\x81", 3, 64);
    converted(handle, "\xe3\x81\x8b\xe3\x82\x99", 6, 64);
    converted(handle, "\xc3", 1, 64);
    converted(handle, "a\xff" "b", 3, 64);
    printf("two-below-above ");
    converted(handle, "\x65\xcc\xa3\xcc\x82", 5, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("two-above-below ");
    converted(handle, "\x65\xcc\x82\xcc\xa3", 5, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("blocked ");
    converted(handle, "\x61\xcc\x85\xcc\x81", 5, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("same-class ");
    converted(handle, "\x61\xcc\x81\xcc\x82", 5, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("stacked ");
    converted(handle, "\x75\xcc\x9b\xcc\x81", 5, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("starter-between ");
    converted(handle, "\x65\x62\xcc\x81", 4, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("mark-first ");
    converted(handle, "\xcc\x81\x65", 3, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("jamo ");
    converted(handle, "\xe1\x84\x80\xe1\x85\xa1\xe1\x86\xa8", 9, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("composed-in ");
    converted(handle, "\xc3\xa9\xcc\x82", 4, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("kana ");
    converted(handle, "\xe3\x83\x8f\xe3\x82\x9a\xe3\x83\x8f\xe3\x82\x99", 12, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("slash ");
    converted(handle, "\x2f\x65\xcc\x81\x2e\x74", 6, 64);
    iconv(handle, 0, 0, 0, 0);
    /* 場所が足りないときと、途中で切れた入力 */
    for (word room = 0; room < 8; room++) converted(handle, "ae\xcc\x81" "bc", 6, room);
    for (word length = 0; length <= 6; length++) converted(handle, "ae\xcc\x81" "bc", length, 64);
    printf("cedilla-acute ");
    converted(handle, "\x61\xcc\xa7\xcc\x81", 5, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("grave-below-acute ");
    converted(handle, "\x61\xcc\x96\xcc\x81", 5, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("acute-cedilla ");
    converted(handle, "\x65\xcc\x81\xcc\xa7", 5, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("ogonek-ring ");
    converted(handle, "\x41\xcc\xa8\xcc\x8a", 5, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("dot-below-dot-above ");
    converted(handle, "\x73\xcc\x87\xcc\xa3", 5, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("four-bytes ");
    converted(handle, "\x61\xf0\x9f\x98\x80", 5, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("only-four-bytes ");
    converted(handle, "\xf0\x9f\x98\x80\x61", 5, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("cut-four ");
    converted(handle, "\x61\xf0\x9f", 3, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("cut-three ");
    converted(handle, "\x61\x62\x63\xe3\x81", 5, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("bad-follow ");
    converted(handle, "\x61\xc3\x41", 3, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("lone-follow ");
    converted(handle, "\x61\x80\x62", 3, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("surrogate ");
    converted(handle, "\x61\xed\xa0\x80", 4, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("overlong-two ");
    converted(handle, "\x61\xc0\xaf", 3, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("overlong-three ");
    converted(handle, "\x61\xe0\x80\x80", 4, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("noncharacter ");
    converted(handle, "\x61\xef\xbf\xbe", 4, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("bad-first ");
    converted(handle, "\xff\x61\x62", 3, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("composed-then-four ");
    converted(handle, "\x65\xcc\x81\xf0\x9f\x98\x80", 7, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("two-then-bad ");
    converted(handle, "\x61\x62\xff", 3, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("five-bytes ");
    converted(handle, "\x61\xf8\x80\x80\x80\x80", 6, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("beyond ");
    converted(handle, "\x61\xf4\x90\x80\x80", 5, 64);
    iconv(handle, 0, 0, 0, 0);
    printf("nul-mark ");
    converted(handle, "\x61\x00\xcc\x81", 4, 64);
    iconv(handle, 0, 0, 0, 0);
    for (word room = 0; room < 3; room++) converted(handle, "a\xff" "b", 3, room);
    for (word room = 0; room < 3; room++) converted(handle, "ab\xf0\x9f\x98\x80", 6, room);
    singles(handle);
    pairs(handle);
    printf("close %d\n", iconv_close(handle));
    ERR = 0;
    void *bad = iconv_open("UTF-8", "NO-SUCH-CHARSET");
    printf("bad %d %d\n", bad == (void *)-1, ERR);
    return 0;
}
