//! BMP serialization and PNG format primitives used by WIC cases and models.
//! Pixel conversion, codec decisions and Windows-specific fields belong to the model.

pub(crate) fn le16(v: &mut Vec<u8>, x: u32) {
    let [lo, hi, ..] = x.to_le_bytes();
    v.extend_from_slice(&[lo, hi]);
}
pub(crate) fn le32(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_le_bytes());
}

/// a BMP: `hdr` the header size (12 core, 40 info, 108 v4, 124 v5), `bpp`, `comp` (0 RGB, 1 RLE8,
/// 2 RLE4, 3 bitfields), masks for bitfields (and alpha for v4/v5), `top` for a top-down
/// picture, `colors` palette entries written (biClrUsed), the pixel bytes as they are stored
#[allow(clippy::too_many_arguments)]
pub fn bmp(hdr: u32, w: i32, h: i32, bpp: u32, comp: u32, masks: [u32; 4], colors: u32, pal: &[u32], px: &[u8], top: bool, ppm: (u32, u32)) -> Vec<u8> {
    // BMP stores file lengths and offsets in DWORDs.
    let size = |n: usize| {
        let [a, b, c, d, ..] = n.to_le_bytes();
        u32::from_le_bytes([a, b, c, d])
    };
    let entry: u32 = if hdr == 12 { 3 } else { 4 };
    let masks_extra = if hdr == 40 && comp == 3 { 12 } else { 0 };
    let off = 14u32.wrapping_add(hdr).wrapping_add(masks_extra).wrapping_add(entry.wrapping_mul(size(pal.len())));
    let mut v = Vec::new();
    v.extend_from_slice(b"BM");
    le32(&mut v, off.wrapping_add(size(px.len())));
    le32(&mut v, 0);
    le32(&mut v, off);
    le32(&mut v, hdr);
    if hdr == 12 {
        le16(&mut v, w.cast_unsigned());
        le16(&mut v, h.cast_unsigned());
        le16(&mut v, 1);
        le16(&mut v, bpp);
    } else {
        le32(&mut v, w.cast_unsigned());
        le32(&mut v, if top { h.wrapping_neg() } else { h }.cast_unsigned());
        le16(&mut v, 1);
        le16(&mut v, bpp);
        le32(&mut v, comp);
        le32(&mut v, size(px.len()));
        le32(&mut v, ppm.0);
        le32(&mut v, ppm.1);
        le32(&mut v, colors);
        le32(&mut v, 0);
        if hdr == 40 && comp == 3 {
            for m in masks.iter().take(3) {
                le32(&mut v, *m);
            }
        }
        if hdr >= 108 {
            for m in masks {
                le32(&mut v, m);
            }
            le32(&mut v, 0x7352_4742); // LCS_sRGB
            v.extend_from_slice(&[0; 48]); // CIEXYZTRIPLE and the three gamma values
            if hdr == 124 {
                le32(&mut v, 4); // LCS_GM_IMAGES
                le32(&mut v, 0);
                le32(&mut v, 0);
                le32(&mut v, 0);
            }
        }
    }
    for c in pal {
        let [b, g, r, a] = c.to_le_bytes();
        v.extend_from_slice(&[b, g, r]);
        if hdr != 12 {
            v.push(a);
        }
    }
    v.extend_from_slice(px);
    v
}

pub fn png_channels(ctype: u8) -> u32 {
    match ctype {
        0 | 3 => 1,
        2 => 3,
        4 => 2,
        _ => 4,
    }
}

/// Adam7 passes: (x0, y0, dx, dy)
pub const ADAM7: [(u32, u32, u32, u32); 7] = [(0, 0, 8, 8), (4, 0, 8, 8), (0, 4, 4, 8), (2, 0, 4, 4), (0, 2, 2, 4), (1, 0, 2, 2), (0, 1, 1, 2)];

/// zlib's Adler-32 (RFC 1950 8)
pub(crate) fn adler32(b: &[u8]) -> u32 {
    let (mut a, mut s) = (1u32, 0u32);
    for &x in b {
        a = a.wrapping_add(u32::from(x)) % 65521;
        s = s.wrapping_add(a) % 65521;
    }
    s << 16 | a
}

/// PNG's CRC-32 (ISO 3309, reflected 0xedb88320)
pub(crate) fn crc32(b: &[u8]) -> u32 {
    let mut c = !0u32;
    for &x in b {
        c ^= u32::from(x);
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_checksums() {
        assert_eq!(adler32(b"Wikipedia"), 0x11e6_0398);
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn core_and_info_headers_use_different_palette_strides() {
        for (header, offset) in [(12, 29u32), (40, 58)] {
            let file = bmp(header, 1, 1, 8, 0, [0; 4], 1, &[0x44332211], &[42; 4], false, (0, 0));
            assert_eq!(&file[10..14], &offset.to_le_bytes());
            assert_eq!(&file[2..6], &(offset + 4).to_le_bytes());
            let expected: &[u8] = if header == 12 { &[17, 34, 51] } else { &[17, 34, 51, 68] };
            assert_eq!(&file[14 + usize::try_from(header).unwrap()..usize::try_from(offset).unwrap()], expected);
        }
    }
}
