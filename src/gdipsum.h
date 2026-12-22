/* GDI+ の絵の多い画素を和で書くゲストが共に使う宣言。gdipbmp.h の後に取り込む。 */
#ifndef SAKE_GUEST_GDIPSUM_H
#define SAKE_GUEST_GDIPSUM_H

#define WIDE 256
#define TALL 256

/* 行ごとに 32 ビットずつ混ぜた和。どの並びでも 256 画素の行は 32 ビットの倍数。 */
static inline DWORD digest(const BITMAPDATA *data, DWORD bits) {
    DWORD hash = 0x811c9dc5u, y, x, count = (DWORD)data->width * bits / 32u;
    for (y = 0; y < (DWORD)data->height; y++) {
        const DWORD *row = (const DWORD *)(data->scan0 + (int)y * data->stride);
        for (x = 0; x < count; x++) {
            hash = (hash ^ row[x]) * 0x01000193u;
        }
    }
    return hash;
}

static inline DWORD bits_of(DWORD format) {
    return format >> 8 & 255u;
}

#endif
