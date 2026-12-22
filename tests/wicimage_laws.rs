//! Laws of the WIC bitmap source model (src/model/wicimage.rs): what the documentation states as
//! properties, exhaustive over small domains or property-based, whatever Windows' measured
//! details turn out to be.
mod pairs;
use pairs::zip_eq;
use proptest::prelude::*;
use kikizake::model::wicimage::{self as wi, Img};

const FMTS: &[&str] = &["bw", "gray2", "gray4", "gray8", "gray16", "bgr565", "bgr24", "bgra", "rgb48", "rgba64", "cmyk", "idx1", "idx4", "idx8"];

fn img(f: &str, w: u32, h: u32, seed: u32) -> Img {
    wi::bitmap(f, w, h, Some(seed)).unwrap()
}

/// the pixels as values, so that bits past a row's end do not count
fn pixels(i: &Img) -> Vec<Vec<u8>> {
    (0..i.h).flat_map(|y| (0..i.w).map(move |x| (x, y))).map(|(x, y)| i.get(x, y)).collect()
}

const OPTS: [u32; 8] = [0, 1, 2, 3, 8, 9, 10, 11];

/// exhaustive over every transform, format and size up to 4x4: the documented group of the
/// square's symmetries (rotations compose by adding, a flip twice is nothing, a rotation by 180
/// is both flips, FlipVertical is FlipHorizontal after a rotation by 180)
#[test]
fn flips_are_the_square_symmetries() {
    for f in FMTS {
        for w in 1..=4 {
            for h in 1..=4 {
                let s = img(f, w, h, w * 7 + h);
                let p = pixels(&s);
                assert_eq!(pixels(&wi::flip(&s, 0)), p);
                for o in OPTS {
                    let once = wi::flip(&s, o);
                    let (ew, eh) = if o & 1 != 0 { (h, w) } else { (w, h) };
                    assert_eq!((once.w, once.h), (ew, eh));
                    assert_eq!(once.fmt, s.fmt);
                }
                let r1 = wi::flip(&s, 1);
                assert_eq!(pixels(&wi::flip(&wi::flip(&wi::flip(&r1, 1), 1), 1)), p, "{f} {w}x{h}: four quarter turns");
                assert_eq!(pixels(&wi::flip(&r1, 1)), pixels(&wi::flip(&s, 2)), "{f}: two quarter turns are a half turn");
                assert_eq!(pixels(&wi::flip(&wi::flip(&s, 8), 8)), p);
                assert_eq!(pixels(&wi::flip(&wi::flip(&s, 16), 16)), p);
                assert_eq!(pixels(&wi::flip(&s, 2)), pixels(&wi::flip(&s, 24)), "{f}: a half turn is both flips");
                assert_eq!(pixels(&wi::flip(&s, 16)), pixels(&wi::flip(&wi::flip(&s, 2), 8)));
                // a clockwise quarter turn: the top left pixel goes to the top right
                assert_eq!(r1.get(r1.w - 1, 0), s.get(0, 0));
                assert_eq!(wi::flip(&s, 3).get(0, s.w - 1), s.get(0, 0));
                assert_eq!(wi::flip(&s, 8).get(s.w - 1, 0), s.get(0, 0));
            }
        }
    }
}

/// nearest neighbor: the same size changes nothing, an integer upscale repeats each pixel, and
/// every output pixel is one of the source's (exhaustive over sizes 1..=8 -> 1..=17)
#[test]
fn nearest_neighbor_picks_pixels() {
    for sw in 1..=8u32 {
        for dw in 1..=17u32 {
            for d in 0..dw {
                let s = wi::nearest(d, sw, dw);
                assert!(s < sw);
                assert!(d + 1 < dw || s == sw - 1);
                // (measured) the source pixel whose span holds the output pixel's right edge, just inside
                let e = ((d + 1) * sw - 1) as u64;
                assert!(s as u64 * dw as u64 <= e && e < (s as u64 + 1) * dw as u64);
                // monotonic, and the last output pixel takes the last source pixel
                assert!(d == 0 || wi::nearest(d - 1, sw, dw) <= s);
            }
            if dw % sw == 0 {
                for d in 0..dw {
                    assert_eq!(wi::nearest(d, sw, dw), d / (dw / sw));
                }
            }
        }
        for d in 0..sw {
            assert_eq!(wi::nearest(d, sw, sw), d);
        }
    }
    // (the formats the scaler answers in as they are)
    for f in FMTS.iter().filter(|f| wi::scale_formats(f, "nn") == (**f, **f)) {
        let s = img(f, 5, 3, 9);
        assert_eq!(pixels(&wi::scale(&s, 5, 3, "nn").unwrap()), pixels(&s));
    }
}

/// predefined palettes: the documented counts, a transparent color one more entry (the last
/// one at 256), the gray palettes gray and evenly spaced from black to white
#[test]
fn predefined_palettes() {
    for (t, n) in [(2u32, 2usize), (10, 4), (11, 16), (12, 256)] {
        let (hr, ty, c) = wi::predefined(t, false).unwrap();
        assert_eq!((hr, ty, c.len()), (0, t, n));
        assert_eq!(c[0], 0xff00_0000);
        assert_eq!(*c.last().unwrap(), 0xffff_ffff);
        assert!(c.windows(2).all(|p| p[0] < p[1]));
        // (black and white and gray: a transparent color is not added)
        assert_eq!(wi::predefined(t, true).unwrap(), (0, t, c));
    }
    // the halftones: the documented cube of each primary's levels, black first, white in it,
    // every color opaque and different; a transparent color one more entry (the last at 256)
    for (t, n) in [(3u32, 16usize), (4, 28), (5, 72), (6, 126), (7, 224), (8, 252), (9, 256)] {
        let (hr, ty, c) = wi::predefined(t, false).unwrap();
        assert_eq!((hr, ty, c.len()), (0, t, n));
        assert_eq!(c[0], 0xff00_0000);
        assert!(c.contains(&0xffff_ffff));
        let mut u = c.clone();
        u.sort();
        u.dedup();
        assert_eq!(u.len(), n);
        let (_, ty, ct) = wi::predefined(t, true).unwrap();
        assert_eq!(ty, t);
        assert_eq!(ct.len(), if n == 256 { 256 } else { n + 1 });
        assert_eq!(*ct.last().unwrap(), 0);
        assert_eq!(ct[..n.min(255)], c[..n.min(255)]);
    }
    for t in [0u32, 1, 13, 14, 0x7fff_ffff] {
        assert_ne!(wi::predefined(t, false).unwrap().0, 0);
    }
}

fn rows_of(i: &Img) -> Vec<Vec<u8>> {
    let st = i.stride();
    i.px.chunks(st).map(<[u8]>::to_vec).collect()
}


/// BMP header, native-format, and palette tables are exact over every documented bit depth,
/// header size, row order, resolution default, and colors-used case on small bitmaps.
#[test]
fn bmp_header_format_and_palette_tables_are_exhaustive() {
    let masks555 = [0x7c00, 0x03e0, 0x001f, 0];
    let masks565 = [0xf800, 0x07e0, 0x001f, 0];
    let masks_bgr = [0x00ff_0000, 0x0000_ff00, 0x0000_00ff, 0];
    let masks_bgra = [0x00ff_0000, 0x0000_ff00, 0x0000_00ff, 0xff00_0000];
    let cases: [(u32, &str, [u32; 4], u32); 10] = [
        (1, "idx1", [0; 4], 0),
        (4, "idx4", [0; 4], 0),
        (8, "idx8", [0; 4], 0),
        (16, "bgr555", [0; 4], 0),
        (16, "bgr555", masks555, 3),
        (16, "bgr565", masks565, 3),
        (24, "bgr24", [0; 4], 0),
        (32, "bgr32", [0; 4], 0),
        (32, "bgr32", masks_bgr, 3),
        (32, "bgra", masks_bgra, 3),
    ];
    for hdr in [12u32, 40, 108, 124] {
        for top in [false, true] {
            if hdr == 12 && top { continue; }
            for &(bpp, fmt, masks, comp) in &cases {
                if (hdr == 12 && comp != 0) || (hdr == 40 && masks[3] != 0) { continue; }
                let (w, h) = (3u32, 2u32);
                let src_stride = (w * bpp).div_ceil(32) * 4;
                let px: Vec<u8> = (0..src_stride * h).map(|i| (i * 37 + bpp * 11 + hdr) as u8).collect();
                let ncol = if bpp <= 8 { 1usize << bpp } else { 0 };
                let used_cases: Vec<usize> = if bpp <= 8 && hdr != 12 { vec![0, ncol.min(3)] } else { vec![0] };
                for used in used_cases {
                    let paln = if used == 0 { ncol } else { used };
                    let pal: Vec<u32> = (0..paln as u32).map(|i| 0x0011_2233u32.wrapping_mul(i + 1)).collect();
                    let ppm = if top { (3780, 0) } else { (0, 3780) };
                    let f = kikizake::generators::wicimage_bmp(hdr, w as i32, h as i32, bpp, comp, masks, used as u32, &pal, &px, top, ppm);
                    let d = wi::decode(&f).unwrap_or_else(|e| panic!("decode hdr {hdr} bpp {bpp} comp {comp} top {top} used {used}: {e:?}"));
                    let d = d.unwrap_or_else(|hr| panic!("image hdr {hdr} bpp {bpp} comp {comp} top {top} used {used}: {hr:x}"));
                    let img = d.frames[0].clone().unwrap_or_else(|hr| panic!("frame hdr {hdr} bpp {bpp}: {hr:?}")).pixels().unwrap();
                    assert_eq!((img.w, img.h, img.fmt), (w, h, fmt), "hdr {hdr} bpp {bpp} comp {comp}");
                    let want_dpi = if hdr == 12 {
                        (96.0, 96.0)
                    } else {
                        (if ppm.0 == 0 { 96.0 } else { ppm.0 as f64 * 0.0254 }, if ppm.1 == 0 { 96.0 } else { ppm.1 as f64 * 0.0254 })
                    };
                    assert_eq!(img.dpi, want_dpi, "hdr {hdr} bpp {bpp} top {top}");
                    if bpp <= 8 {
                        let want: Vec<u32> = pal.iter().map(|c| 0xff00_0000 | (c & 0x00ff_ffff)).collect();
                        assert_eq!(img.pal.as_ref().unwrap(), &want, "palette hdr {hdr} bpp {bpp} used {used}");
                    } else {
                        assert_eq!(img.pal, None);
                    }
                    let n = img.stride();
                    for y in 0..h as usize {
                        let sy = if top { y } else { h as usize - 1 - y };
                        assert_eq!(&rows_of(&img)[y][..], &px[sy * src_stride as usize..sy * src_stride as usize + n], "rows hdr {hdr} bpp {bpp} top {top}");
                    }
                }
            }
        }
    }
}


/// A BMP cut at every byte before its end is rejected with the exact measured error: a cut in
/// the fixed headers is a stream read error, while a cut once the headers are complete but the
/// pixel array is short is a bad image.
#[test]
fn bmp_short_files_have_exact_error_boundaries() {
    let (w, h, bpp) = (3u32, 2u32, 24u32);
    let stride = (w * bpp).div_ceil(32) * 4;
    let px: Vec<u8> = (0..stride * h).map(|i| (i * 29 + 7) as u8).collect();
    let full = kikizake::generators::wicimage_bmp(40, w as i32, h as i32, bpp, 0, [0; 4], 0, &[], &px, false, (0, 0));
    assert!(wi::decode(&full).unwrap().is_ok());
    for cut in 2..full.len() {
        let got = match wi::decode(&full[..cut]).unwrap() { Err(hr) => hr, Ok(_) => panic!("cut {cut} decoded") };
        let want = if cut < 54 { wi::STREAM_READ } else { wi::BAD_IMAGE };
        assert_eq!(got, want, "cut {cut} of {}", full.len());
    }
}


fn widen_field(v: u32, bits: u32) -> u8 {
    if bits >= 8 { return (v >> (bits - 8)) as u8 }
    let (mut out, mut have) = (0u32, 0u32);
    while have < 8 {
        out = out << bits | v;
        have += bits;
    }
    (out >> (have - 8)) as u8
}

/// Nonstandard BMP bit fields are expanded or narrowed exactly: exhaustive 4-bit replication,
/// exhaustive 10-bit high-byte narrowing in every channel, RGBA byte order, and every 565
/// reversed color.
#[test]
fn bmp_bit_fields_expand_and_narrow_exactly() {
    fn decode_fields(bpp: u32, masks: [u32; 4], vals: &[u32]) -> Img {
        let w = vals.len() as u32;
        let stride = (w * bpp).div_ceil(32) * 4;
        let mut px = vec![0u8; stride as usize];
        for (i, &v) in vals.iter().enumerate() {
            let at = i * bpp as usize / 8;
            if bpp == 16 { px[at..at + 2].copy_from_slice(&(v as u16).to_le_bytes()) } else { px[at..at + 4].copy_from_slice(&v.to_le_bytes()) }
        }
        let f = kikizake::generators::wicimage_bmp(40, w as i32, 1, bpp, 3, masks, 0, &[], &px, false, (0, 0));
        wi::decode(&f).unwrap().unwrap().frames[0].clone().unwrap().pixels().unwrap()
    }

    let vals444: Vec<u32> = (0..4096).collect();
    let img = decode_fields(16, [0x0f00, 0x00f0, 0x000f, 0xf000], &vals444);
    for (x, &v) in vals444.iter().enumerate() {
        let (r, g, b) = (v >> 8 & 15, v >> 4 & 15, v & 15);
        assert_eq!(img.get(x as u32, 0), vec![b as u8 * 17, g as u8 * 17, r as u8 * 17, 0]);
    }

    for (ch, shift) in [(0usize, 20u32), (1, 10), (2, 0)] {
        let vals: Vec<u32> = (0..1024u32).map(|v| v << shift).collect();
        let img = decode_fields(32, [0x3ff0_0000, 0x000f_fc00, 0x0000_03ff, 0], &vals);
        for (x, &v) in vals.iter().enumerate() {
            let level = v >> shift;
            let mut want = vec![0u8, 0, 0, 0];
            want[2 - ch] = (level >> 2) as u8;
            assert_eq!(img.get(x as u32, 0), want, "channel {ch} level {level}");
        }
    }

    let vals: Vec<u32> = (0..256u32).map(|v| v | v << 8 | v << 16 | v << 24).collect();
    let img = decode_fields(32, [0x0000_00ff, 0x0000_ff00, 0x00ff_0000, 0xff00_0000], &vals);
    for x in 0..256u32 {
        assert_eq!(img.get(x, 0), vec![x as u8, x as u8, x as u8, 0]);
    }

    let vals565: Vec<u32> = (0..65536).collect();
    let img = decode_fields(16, [0x001f, 0x07e0, 0xf800, 0], &vals565);
    for (x, &v) in vals565.iter().enumerate() {
        let (r, g, b) = (v & 31, v >> 5 & 63, v >> 11);
        assert_eq!(img.get(x as u32, 0), vec![widen_field(b, 5), widen_field(g, 6), widen_field(r, 5), 0], "{v:04x}");
    }
}


fn png_test_file(w: u32, h: u32, depth: u8, ct: u8, interlace: bool, extra: &[(&[u8; 4], Vec<u8>)], filtered: &[u8]) -> Vec<u8> {
    kikizake::generators::wicimage_png(w, h, depth, ct, interlace, extra, filtered, 90)
}

fn png_decode(file: &[u8]) -> Img {
    wi::decode(file).unwrap().unwrap().frames[0].clone().unwrap().pixels().unwrap()
}

fn png_filtered_zero_rows(w: u32, h: u32, depth: u8, ct: u8, seed: u32) -> Vec<u8> {
    let bits = u32::from(depth) * kikizake::generators::wicimage_png_channels(ct);
    let bpr = (w as usize * bits as usize).div_ceil(8);
    let mut out = Vec::new();
    for y in 0..h {
        out.push(0);
        for i in 0..bpr {
            out.push((seed + y * 31 + i as u32 * 17) as u8);
        }
    }
    out
}

/// PNG's native-format table: every color type and bit depth PNG allows maps to the documented
/// WIC pixel format.
#[test]
fn png_native_format_table_is_exhaustive() {
    let cases: [(u8, u8, &str); 14] = [
        (0, 1, "bw"), (0, 2, "gray2"), (0, 4, "gray4"), (0, 8, "gray8"), (0, 16, "gray16"),
        (2, 8, "bgr24"), (2, 16, "rgb48"),
        (3, 1, "idx1"), (3, 2, "idx2"), (3, 4, "idx4"), (3, 8, "idx8"),
        (4, 8, "bgra"), (4, 16, "rgba64"), (6, 8, "bgra"), // (the 15th case follows: alpha RGBA16)
    ];
    for &(ct, depth, fmt) in &cases {
        let filtered = png_filtered_zero_rows(3, 2, depth, ct, 7);
        let mut extra = Vec::new();
        if ct == 3 {
            extra.push((b"PLTE" as &[u8; 4], (0..(1usize << depth) * 3).map(|i| i as u8).collect()));
        }
        let f = png_test_file(3, 2, depth, ct, false, &extra, &filtered);
        let img = png_decode(&f);
        assert_eq!((img.w, img.h, img.fmt), (3, 2, fmt), "ct {ct} depth {depth}");
    }
    let filtered = png_filtered_zero_rows(3, 2, 16, 6, 8);
    let f = png_test_file(3, 2, 16, 6, false, &[], &filtered);
    assert_eq!(png_decode(&f).fmt, "rgba64");
}

/// PNG's zlib stream is joined across IDAT chunks and every one of the five scanline filters
/// reconstructs exactly the rows it encoded.
#[test]
fn png_idat_joining_and_five_filters_are_exact() {
    let raw: Vec<Vec<u8>> = (0..2).map(|y| (0..9u8).map(|x| x.wrapping_mul(31).wrapping_add(y * 47 + 5)).collect()).collect();
    for filter in 0..=4u8 {
        let filtered = kikizake::generators::wicimage_png_filter(&raw, 1, &[filter]);
        let f = png_test_file(9, 2, 8, 0, false, &[], &filtered);
        let img = png_decode(&f);
        assert_eq!(rows_of(&img), raw, "filter {filter}");
    }
}

/// Adam7's seven passes are exhaustive over every size up to 8x8: each pass pixel returns to
/// exactly its interlaced source position.
#[test]
fn png_adam7_positions_are_exhaustive_on_small_images() {
    for w in 1..=8u32 {
        for h in 1..=8u32 {
            let pix: Vec<Vec<u8>> = (0..h).map(|y| (0..w).map(|x| (x + y * 8 + 1) as u8).collect()).collect();
            let mut filtered = Vec::new();
            for &(x0, y0, dx, dy) in &kikizake::generators::WICIMAGE_ADAM7 {
                let raw: Vec<Vec<u8>> = (y0..h).step_by(dy as usize)
                    .map(|y| (x0..w).step_by(dx as usize).map(|x| pix[y as usize][x as usize]).collect())
                    .filter(|r: &Vec<u8>| !r.is_empty()).collect();
                if !raw.is_empty() {
                    filtered.extend(kikizake::generators::wicimage_png_filter(&raw, 1, &[0]));
                }
            }
            let f = png_test_file(w, h, 8, 0, true, &[], &filtered);
            assert_eq!(rows_of(&png_decode(&f)), pix, "{w}x{h}");
        }
    }
}

/// PLTE entries keep their RGB order and tRNS supplies alpha, defaulting to opaque past its
/// end. pHYs in meter units converts to dpi; any other unit is the default 96 dpi.
#[test]
fn png_palette_transparency_and_phys_are_exact() {
    let mut plte = Vec::new();
    for c in [(1u8, 2, 3), (200, 100, 50), (9, 8, 7)] {
        plte.extend([c.0, c.1, c.2]);
    }
    let trns = vec![7u8, 128];
    for unit in [0u8, 1] {
        let mut phys = Vec::new();
        phys.extend(1000u32.to_be_bytes());
        phys.extend(2000u32.to_be_bytes());
        phys.push(unit);
        let extra: Vec<(&[u8; 4], Vec<u8>)> = vec![(b"PLTE", plte.clone()), (b"tRNS", trns.clone()), (b"pHYs", phys)];
        let filtered = [0, 0, 1, 2];
        let f = png_test_file(3, 1, 8, 3, false, &extra, &filtered);
        let img = png_decode(&f);
        assert_eq!(img.pal.as_ref().unwrap(), &vec![0x0701_0203, 0x80c8_6432, 0xff09_0807]);
        let want = if unit == 1 { (25.4, 50.8) } else { (96.0, 96.0) };
        assert_eq!(img.dpi, want, "unit {unit}");
    }
}


fn pack_png_samples(values: &[u32], bits: u32) -> Vec<u8> {
    let mut out = vec![0u8; (values.len() * bits as usize).div_ceil(8)];
    for (i, &v) in values.iter().enumerate() {
        for b in 0..bits {
            if v >> (bits - 1 - b) & 1 != 0 {
                let bit = i * bits as usize + b as usize;
                out[bit / 8] |= 1 << (7 - bit % 8);
            }
        }
    }
    out
}

/// RGB tRNS makes exactly the named color transparent, in both the 8-bit BGRA and 16-bit
/// RGBA64 forms; every other color is opaque and keeps its channel values.
#[test]
fn png_rgb_transparency_keys_are_exact() {
    let row8 = [0, 10, 20, 30, 10, 20, 31];
    let key8 = [0, 10, 0, 20, 0, 30];
    let extra: Vec<(&[u8; 4], Vec<u8>)> = vec![(b"tRNS", key8.to_vec())];
    let img = png_decode(&png_test_file(2, 1, 8, 2, false, &extra, &row8));
    assert_eq!(img.fmt, "bgra");
    assert_eq!(img.get(0, 0), vec![30, 20, 10, 0]);
    assert_eq!(img.get(1, 0), vec![31, 20, 10, 255]);

    let px = [0x1234u16, 0x5678, 0x9abc, 0x1234, 0x5678, 0x9abd];
    let mut row16 = vec![0u8];
    for v in px { row16.extend(v.to_be_bytes()) }
    let key16: Vec<u8> = [0x1234u16, 0x5678, 0x9abc].into_iter().flat_map(u16::to_be_bytes).collect();
    let extra: Vec<(&[u8; 4], Vec<u8>)> = vec![(b"tRNS", key16)];
    let img = png_decode(&png_test_file(2, 1, 16, 2, false, &extra, &row16));
    assert_eq!(img.fmt, "rgba64");
    let le = |c: [u16; 4]| c.into_iter().flat_map(u16::to_le_bytes).collect::<Vec<u8>>();
    assert_eq!(img.get(0, 0), le([0x1234, 0x5678, 0x9abc, 0]));
    assert_eq!(img.get(1, 0), le([0x1234, 0x5678, 0x9abd, 0xffff]));
}

/// Gray tRNS is exact: low-bit-depth pictures become indexed pictures whose palette is the
/// gray ramp with only the key's low bits transparent black; a missing key byte is zero; at
/// 16 bits the keyed level itself keeps its value and loses only alpha.
#[test]
fn png_gray_transparency_tables_are_exact() {
    for depth in [1u32, 2, 4, 8] {
        let n = 1u32 << depth;
        let values: Vec<u32> = (0..n).collect();
        let packed = pack_png_samples(&values, depth);
        let mut filtered = vec![0u8];
        filtered.extend(&packed);
        let key = n + 1;
        let extra: Vec<(&[u8; 4], Vec<u8>)> = vec![(b"tRNS", (key as u16).to_be_bytes().to_vec())];
        let img = png_decode(&png_test_file(n, 1, depth as u8, 0, false, &extra, &filtered));
        assert_eq!(img.fmt, match depth { 1 => "idx1", 2 => "idx2", 4 => "idx4", _ => "idx8" });
        assert_eq!(rows_of(&img)[0], packed);
        let want: Vec<u32> = (0..n).map(|v| {
            if v == key & (n - 1) { 0 } else { 0xff00_0000 | (v * 255 / (n - 1)) * 0x10101 }
        }).collect();
        assert_eq!(img.pal.as_ref().unwrap(), &want, "depth {depth}");
    }

    let extra: Vec<(&[u8; 4], Vec<u8>)> = vec![(b"tRNS", vec![0x12])];
    let img = png_decode(&png_test_file(1, 1, 1, 0, false, &extra, &[0, 0x80]));
    assert_eq!(img.pal.as_ref().unwrap()[0], 0, "a missing low key byte is zero");

    let key = 0x1234u16;
    let mut row = vec![0u8];
    for v in [key, key + 1] { row.extend(v.to_be_bytes()) }
    let extra: Vec<(&[u8; 4], Vec<u8>)> = vec![(b"tRNS", key.to_be_bytes().to_vec())];
    let img = png_decode(&png_test_file(2, 1, 16, 0, false, &extra, &row));
    assert_eq!(img.fmt, "rgba64");
    let le = |v: u16, a: u16| [v, v, v, a].into_iter().flat_map(u16::to_le_bytes).collect::<Vec<u8>>();
    assert_eq!(img.get(0, 0), le(key, 0));
    assert_eq!(img.get(1, 0), le(key + 1, 0xffff));
}


fn png_chunk_positions(b: &[u8]) -> Vec<(usize, usize, usize)> {
    let mut out = Vec::new();
    let mut p = 8usize;
    while p + 12 <= b.len() {
        let len = u32::from_be_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]]) as usize;
        if p + 12 + len > b.len() { break }
        out.push((p, p + 8, len));
        p += 12 + len;
    }
    out
}

/// PNG CRCs are not checked at all: even with every chunk CRC corrupted the picture is
/// unchanged. If the inflated stream completes but its Adler-32 is wrong, the frame still
/// exists and every pixel is zero.
#[test]
fn png_crc_is_ignored_and_bad_adler_zeroes_pixels() {
    let filtered = [0u8, 11, 22, 0, 33, 44];
    let full = png_test_file(2, 2, 8, 0, false, &[], &filtered);
    let img = png_decode(&full);
    assert_eq!(rows_of(&img), vec![vec![11, 22], vec![33, 44]]);

    let mut bad_crc = full.clone();
    for (at, data, len) in png_chunk_positions(&full) {
        bad_crc[data + len] ^= 0xff;
        let _ = at;
    }
    assert_eq!(rows_of(&png_decode(&bad_crc)), rows_of(&img), "CRCs are ignored");

    let mut bad_adler = full.clone();
    let idats: Vec<_> = png_chunk_positions(&full).into_iter().filter(|&(at, _, _)| &full[at + 4..at + 8] == b"IDAT").collect();
    let &(_, data, len) = idats.last().unwrap();
    bad_adler[data + len - 1] ^= 0xff;
    let img = png_decode(&bad_adler);
    assert_eq!((img.w, img.h, img.fmt), (2, 2, "gray8"));
    assert_eq!(rows_of(&img), vec![vec![0, 0], vec![0, 0]]);
}




/// Every cut length of a PNG has the measured boundary behavior: no complete signature selects
/// no decoder; before the first IDAT data byte the PNG decoder is unknown; after that the frame
/// exists, only whole inflated rows are kept, bytes of a later truncated IDAT do not count, and
/// once that later IDAT is whole the picture is complete even before IEND.
#[test]
fn png_short_files_follow_exact_cut_boundaries() {
    let mut filtered = Vec::new();
    for y in 0..3u8 {
        filtered.push(0);
        filtered.extend((0..20u8).map(|x| x + y * 50 + 1));
    }
    let full = png_test_file(20, 3, 8, 0, false, &[], &filtered);
    assert_eq!(full.len(), 143);
    let row = |base: u8| (0..20u8).map(|x| x + base).collect::<Vec<u8>>();
    let zero = vec![0u8; 20];
    for cut in 0..full.len() {
        let got = wi::decode(&full[..cut]).unwrap();
        if cut < 8 {
            assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("cut {cut} decoded") }, wi::COMPONENT_NOT_FOUND, "cut {cut}");
        } else if cut < 42 {
            assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("cut {cut} decoded") }, wi::UNKNOWN_IMAGE_FORMAT, "cut {cut}");
        } else {
            let img = got.unwrap().frames[0].clone().unwrap().pixels().unwrap();
            let want = if cut < 69 {
                vec![zero.clone(), zero.clone(), zero.clone()]
            } else if cut < 131 {
                vec![row(1), zero.clone(), zero.clone()]
            } else {
                vec![row(1), row(51), row(101)]
            };
            assert_eq!(rows_of(&img), want, "cut {cut}");
        }
    }
}


fn gif_frame(w: u32, h: u32, idx: Vec<u8>, local: Option<Vec<u32>>, transparent: Option<u8>, interlace: bool) -> kikizake::generators::WicGifFrame {
    kikizake::generators::WicGifFrame { x: 0, y: 0, w, h, local, transparent, interlace, idx, min: 2 }
}

fn gif_decode(file: &[u8]) -> wi::Decoded {
    wi::decode(file).unwrap().unwrap()
}

fn opaque_table(colors: &[u32], entries: usize) -> Vec<u32> {
    (0..entries).map(|i| 0xff00_0000 | colors.get(i).copied().unwrap_or(0)).collect()
}

/// Every GIF image descriptor becomes its own 8bppIndexed frame of its own size. A local color
/// table replaces the global one; either table is present in full, including its power-of-two
/// padding as opaque black.
#[test]
fn gif_frames_and_color_tables_are_exact() {
    let global = [0x112233, 0x445566, 0x778899];
    let local = vec![0xaa55aa, 0x55aa55];
    let idx0 = vec![0, 1, 2, 3, 1, 0];
    let idx1 = vec![1, 0, 0, 1];
    let frames = [
        gif_frame(3, 2, idx0.clone(), None, None, false),
        gif_frame(2, 2, idx1.clone(), Some(local.clone()), None, false),
    ];
    let file = kikizake::generators::wicimage_gif(20, 20, Some(&global), 0, &frames);
    let d = gif_decode(&file);
    assert_eq!(d.container, "gif");
    assert_eq!(d.frames.len(), 2);
    let a = d.frames[0].clone().unwrap().pixels().unwrap();
    let b = d.frames[1].clone().unwrap().pixels().unwrap();
    assert_eq!((a.w, a.h, a.fmt), (3, 2, "idx8"));
    assert_eq!((b.w, b.h, b.fmt), (2, 2, "idx8"));
    assert_eq!(a.px, idx0);
    assert_eq!(b.px, idx1);
    assert_eq!(a.pal.as_ref().unwrap(), &opaque_table(&global, 4));
    assert_eq!(b.pal.as_ref().unwrap(), &opaque_table(&local, 2));

    // the size lattice: single frames over small widths and heights, with and without a
    // local table — the pixels come back exactly and the table is the present one in full
    for w in 1..=4u32 {
        for h in 1..=3u32 {
            for with_local in [false, true] {
                let idx: Vec<u8> = (0..w * h).map(|i| (i % 3) as u8).collect();
                let frames = [gif_frame(w, h, idx.clone(), with_local.then(|| local.clone()), None, false)];
                let file = kikizake::generators::wicimage_gif(20, 20, Some(&global), 0, &frames);
                let d = gif_decode(&file);
                assert_eq!(d.frames.len(), 1, "w {w} h {h}");
                let f = d.frames[0].clone().unwrap().pixels().unwrap();
                assert_eq!((f.w, f.h, f.fmt), (w, h, "idx8"), "w {w} h {h} local {with_local}");
                assert_eq!(f.px, idx, "w {w} h {h} local {with_local}");
                let want = if with_local { opaque_table(&local, 2) } else { opaque_table(&global, 4) };
                assert_eq!(f.pal.as_ref().unwrap(), &want, "w {w} h {h} local {with_local}");
            }
        }
    }
}

/// GIF interlacing is exhaustive over small widths and heights: the four row passes are put
/// back at exactly their destinations.
#[test]
fn gif_interlaced_rows_return_to_place_on_small_lattice() {
    for w in 1..=5u32 {
        for h in 1..=16u32 {
            let idx: Vec<u8> = (0..w * h).map(|i| (i % 4) as u8).collect();
            let frame = gif_frame(w, h, idx.clone(), None, None, true);
            let file = kikizake::generators::wicimage_gif(w, h, Some(&[0, 1, 2, 3]), 0, &[frame]);
            let img = gif_decode(&file).frames[0].clone().unwrap().pixels().unwrap();
            assert_eq!(img.px, idx, "{w}x{h}");
        }
    }
}

/// For every index in a small table, the graphic control extension's transparent index makes
/// exactly that entry transparent and leaves every other entry opaque.
#[test]
fn gif_transparent_index_table_is_exact() {
    let global = [0x112233, 0x445566, 0x778899, 0xaabbcc];
    for transparent in 0..4u8 {
        let frame = gif_frame(2, 1, vec![0, 1], None, Some(transparent), false);
        let file = kikizake::generators::wicimage_gif(2, 1, Some(&global), 0, &[frame]);
        let img = gif_decode(&file).frames[0].clone().unwrap().pixels().unwrap();
        let pal = img.pal.as_ref().unwrap();
        for i in 0..4usize {
            let alpha = pal[i] >> 24;
            assert_eq!(alpha, if i == transparent as usize { 0 } else { 255 }, "transparent {transparent} index {i}");
            assert_eq!(pal[i] & 0x00ff_ffff, global[i]);
        }
    }
}



/// Every cut length of a small GIF has the measured boundary behavior: an incomplete signature
/// selects no decoder; a cut in the screen descriptor, global color table, or image descriptor
/// is STREAMREAD; immediately after the descriptor is E_INVALIDARG; once the LZW code size is
/// present the frame exists, only whole sub-blocks count, and unreached pixels are zero.
#[test]
fn gif_short_files_follow_exact_cut_boundaries() {
    let pixels = vec![0u8, 1, 2, 3, 3, 2, 1, 0];
    let frame = gif_frame(4, 2, pixels.clone(), None, None, false);
    let full = kikizake::generators::wicimage_gif(4, 2, Some(&[0, 1, 2, 3]), 0, &[frame]);
    assert_eq!(full.len(), 44);
    for cut in 0..full.len() {
        let got = wi::decode(&full[..cut]).unwrap();
        if cut < 6 {
            assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("cut {cut} decoded") }, wi::COMPONENT_NOT_FOUND, "cut {cut}");
        } else if cut < 35 {
            assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("cut {cut} decoded") }, wi::STREAM_READ, "cut {cut}");
        } else if cut == 35 {
            assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("cut {cut} decoded") }, wi::E_INVALIDARG, "cut {cut}");
        } else {
            let img = got.unwrap().frames[0].clone().unwrap().pixels().unwrap();
            let want = if cut < 42 { vec![0u8; 8] } else { pixels.clone() };
            assert_eq!(img.px, want, "cut {cut}");
        }
    }
}


/// Variable-length LZW coding is exact for every binary sequence of lengths 1 through 6 at
/// every minimum code size, and deterministic 5000-pixel noise crosses table growth and the
/// encoder's clear code for every minimum size.
#[test]
fn gif_lzw_variable_sizes_and_clear_codes_are_exact() {
    for min in 2..=8u32 {
        let mut frames = Vec::new();
        let mut want = Vec::new();
        for len in 1..=6u32 {
            for bits in 0..1u32 << len {
                let idx: Vec<u8> = (0..len).map(|i| (bits >> i & 1) as u8).collect();
                frames.push(kikizake::generators::WicGifFrame { x: 0, y: 0, w: len, h: 1, local: None, transparent: None, interlace: false, idx: idx.clone(), min });
                want.push(idx);
            }
        }
        let mut x = 0x9e37_79b9u32 ^ min;
        let long: Vec<u8> = (0..5000).map(|_| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            (x % 4) as u8
        }).collect();
        frames.push(kikizake::generators::WicGifFrame { x: 0, y: 0, w: 5000, h: 1, local: None, transparent: None, interlace: false, idx: long.clone(), min });
        want.push(long);
        let pal: Vec<u32> = (0..256).collect();
        let file = kikizake::generators::wicimage_gif(5000, 1, Some(&pal), 0, &frames);
        let d = gif_decode(&file);
        assert_eq!(d.frames.len(), want.len(), "min {min}");
        for (i, w) in want.into_iter().enumerate() {
            let img = d.frames[i].clone().unwrap().pixels().unwrap();
            assert_eq!(img.px, w, "min {min} frame {i}");
        }
    }
}



/// A GIF minimum LZW code size of 1 is accepted, but the decoded indices are then discarded:
/// the whole frame is the logical-screen background index when a global table exists, and zero
/// without one. The generated compressed streams otherwise decode distinct nonzero indices, so
/// the fill is observable rather than an accident of the input.
#[test]
fn gif_code_size_one_fills_the_background_index() {
    for (global, bg, want) in [(Some(&[0x112233u32, 0x445566, 0x778899, 0xaabbcc][..]), 3u8, 3u8), (None, 7, 0)] {
        let frame = kikizake::generators::WicGifFrame {
            x: 0, y: 0, w: 3, h: 2, local: None, transparent: None, interlace: false,
            idx: vec![0, 1, 1, 0, 1, 0], min: 1,
        };
        let file = kikizake::generators::wicimage_gif(3, 2, global, bg, &[frame]);
        let img = wi::decode(&file).unwrap().unwrap().frames[0].clone().unwrap().pixels().unwrap();
        assert_eq!(img.px, vec![want; 6], "global {} bg {bg}", global.is_some());
    }
}

fn decode_bmp_rle(w: u32, h: u32, bpp: u32, comp: u32, data: &[u8]) -> Img {
    let colors = 1usize << bpp;
    let pal: Vec<u32> = (0..colors as u32).map(|i| 0x010101 * i).collect();
    let f = kikizake::generators::wicimage_bmp(40, w as i32, h as i32, bpp, comp, [0; 4], 0, &pal, data, false, (0, 0));
    wi::decode(&f).unwrap().unwrap().frames[0].clone().unwrap().pixels().unwrap()
}

fn bgr32(img: &Img, x: u32, y: u32) -> [u8; 4] {
    img.get(x, y).try_into().unwrap()
}

/// BMP RLE streams are exact: encoded runs, absolute runs with word padding, end-of-line,
/// delta, end-of-bitmap, bottom-up coordinates, RLE4's high-nibble-first order, palette colors,
/// and a zero fourth byte.
#[test]
fn bmp_rle_command_tables_are_exact() {
    let img = decode_bmp_rle(5, 4, 8, 1, &[
        3, 5,
        0, 0,
        0, 2, 1, 1,
        0, 3, 1, 2, 3, 0,
        0, 0,
        4, 7,
        0, 1,
    ]);
    assert_eq!(img.fmt, "bgr32");
    let c = |v: u8| [v, v, v, 0];
    let z = [0, 0, 0, 0];
    let want: [[_; 5]; 4] = [
        [c(7), c(7), c(7), c(7), z],
        [z, c(1), c(2), c(3), z],
        [z; 5],
        [c(5), c(5), c(5), z, z],
    ];
    for y in 0..4u32 {
        for x in 0..5u32 {
            assert_eq!(bgr32(&img, x, y), want[y as usize][x as usize], "8bit {x},{y}");
        }
    }

    let img = decode_bmp_rle(5, 2, 4, 2, &[
        3, 0xab,
        0, 0,
        0, 3, 0x12, 0x30,
        0, 1,
    ]);
    let c4 = |v: u8| [v, v, v, 0];
    let z = [0, 0, 0, 0];
    let want: [[_; 5]; 2] = [
        [c4(1), c4(2), c4(3), z, z],
        [c4(10), c4(11), c4(10), z, z],
    ];
    for y in 0..2u32 {
        for x in 0..5u32 {
            assert_eq!(bgr32(&img, x, y), want[y as usize][x as usize], "4bit {x},{y}");
        }
    }
}

/// Broken BMP RLE data ends the picture exactly where measured: truncation inside a pair,
/// delta, or absolute run writes nothing more; a cut-short absolute run writes nothing at all;
/// runs past a row are clipped, and deltas past the picture end it.
#[test]
fn bmp_rle_broken_streams_have_exact_endings() {
    let z = [0u8, 0, 0, 0];
    let c = |v: u8| [v, v, v, 0];
    let cases: Vec<(&[u8], Vec<[u8; 4]>)> = vec![
        (&[2], vec![z; 6]),
        (&[0, 2, 1], vec![z; 6]),
        (&[0, 4, 1, 2], vec![z; 6]),
        (&[2, 5, 1], vec![z, z, z, c(5), c(5), z]),
        (&[5, 7], vec![z, z, z, c(7), c(7), c(7)]),
        (&[0, 2, 0, 5], vec![z; 6]),
    ];
    for (data, want) in cases {
        let img = decode_bmp_rle(3, 2, 8, 1, data);
        let mut got = Vec::new();
        for y in 0..2u32 { for x in 0..3u32 { got.push(bgr32(&img, x, y)); } }
        assert_eq!(got, want, "data {data:x?}");
    }
}


fn tiff_image(w: u32, h: u32, photometric: u16, bits: u16, samples: u16, extra: Option<u16>, planar: u16, px: Vec<u8>, map: Vec<u16>, res: Option<(u32, u32, u16)>) -> kikizake::generators::WicTiffImage {
    kikizake::generators::WicTiffImage { w, h, photometric, bits, samples, extra, planar, rps: h, px, map, res, format: 1 }
}

fn tiff_frames(images: &[kikizake::generators::WicTiffImage]) -> wi::Decoded {
    wi::decode(&kikizake::generators::wicimage_tiff(false, images)).unwrap().unwrap()
}

fn gray8_image(w: u32, h: u32, px: Vec<u8>) -> kikizake::generators::WicTiffImage {
    tiff_image(w, h, 1, 8, 1, None, 1, px, vec![], None)
}

/// Each TIFF IFD is a frame in file order, with uncompressed strips copied as its pixels.
#[test]
fn tiff_ifds_are_frames_in_order() {
    let images = [
        gray8_image(1, 1, vec![11]),
        gray8_image(2, 1, vec![22, 33]),
        gray8_image(1, 2, vec![44, 55]),
    ];
    let d = tiff_frames(&images);
    assert_eq!(d.container, "tiff");
    assert_eq!(d.frames.len(), 3);
    for (i, (w, h, px)) in [(1, 1, vec![11]), (2, 1, vec![22, 33]), (1, 2, vec![44, 55])].into_iter().enumerate() {
        let img = d.frames[i].clone().unwrap().pixels().unwrap();
        assert_eq!((img.w, img.h, img.fmt), (w, h, "gray8"));
        assert_eq!(img.px, px);
    }
}

/// TIFF resolution rationals use their integer quotients: inches and no unit directly,
/// centimeters times 2.54, and no resolution defaults to 96 dpi.
#[test]
fn tiff_resolution_units_are_exact() {
    for unit in [1u16, 2, 3] {
        let mut im = gray8_image(1, 1, vec![7]);
        im.res = Some((300, 450, unit));
        let img = tiff_frames(&[im]).frames[0].clone().unwrap().pixels().unwrap();
        let k = if unit == 3 { 2.54 } else { 1.0 };
        assert_eq!(img.dpi, (300.0 * k, 450.0 * k), "unit {unit}");
    }
    let img = tiff_frames(&[gray8_image(1, 1, vec![7])]).frames[0].clone().unwrap().pixels().unwrap();
    assert_eq!(img.dpi, (96.0, 96.0));
}

/// TIFF ColorMap entries convert as v * 255 / 65535, truncated, in plane order red, green,
/// blue, and are opaque.
#[test]
fn tiff_palette_entries_are_truncated_exactly() {
    let bits = 2u16;
    let n = 1usize << bits;
    let mut map = Vec::new();
    for plane in 0..3usize {
        for i in 0..n {
            map.push((i * 20000 + plane * 977) as u16);
        }
    }
    let im = tiff_image(4, 1, 3, bits, 1, None, 1, vec![0b1110_0100], map.clone(), None);
    let img = tiff_frames(&[im]).frames[0].clone().unwrap().pixels().unwrap();
    assert_eq!(img.fmt, "idx4");
    let c = |v: u32| v * 255 / 65535;
    let want: Vec<u32> = (0..n).map(|i| {
        0xff00_0000 | c(u32::from(map[i])) << 16 | c(u32::from(map[n + i])) << 8 | c(u32::from(map[2 * n + i]))
    }).collect();
    assert_eq!(img.pal.as_ref().unwrap(), &want);
}

/// WhiteIsZero inversion is exhaustive at 8 and 4 bits: every level becomes its complement in
/// the sample range.
#[test]
fn tiff_white_is_zero_inverts_every_level() {
    let px: Vec<u8> = (0..=255).collect();
    let mut im = gray8_image(256, 1, px);
    im.photometric = 0;
    let img = tiff_frames(&[im]).frames[0].clone().unwrap().pixels().unwrap();
    assert_eq!(img.px, (0..=255u8).rev().collect::<Vec<_>>());

    let mut im = tiff_image(16, 1, 0, 4, 1, None, 1, vec![0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef], vec![], None);
    im.rps = 1;
    let img = tiff_frames(&[im]).frames[0].clone().unwrap().pixels().unwrap();
    assert_eq!(img.px, vec![0xfe, 0xdc, 0xba, 0x98, 0x76, 0x54, 0x32, 0x10]);
}

/// PlanarConfiguration 2 stores each sample plane in turn; the decoder interleaves them back
/// into pixels exactly. The enumeration covers widths and heights 1..=3, every pixel checked
/// against an independent plane-order oracle over a deterministic ramp.
#[test]
fn tiff_planar_planes_interleave_exactly() {
    for w in 1u32..=3 {
        for h in 1u32..=3 {
            let n = (w * h) as usize;
            // distinct values per plane position: R plane 1.., G plane 65.., B plane 129..
            let mut px = Vec::new();
            for plane in 0..3u32 {
                for i in 0..n {
                    px.push((plane * 64 + i as u32 + 1) as u8);
                }
            }
            let im = tiff_image(w, h, 2, 8, 3, None, 2, px, vec![], None);
            let img = tiff_frames(&[im]).frames[0].clone().unwrap().pixels().unwrap();
            assert_eq!(img.fmt, "bgr24");
            for y in 0..h {
                for x in 0..w {
                    let i = (y * w + x) as usize;
                    let want = vec![(129 + i) as u8, (65 + i) as u8, (1 + i) as u8];
                    assert_eq!(img.get(x, y), want, "{w}x{h} pixel {x},{y}");
                }
            }
        }
    }
}


/// A first TIFF page of a transparency mask or YCbCr makes the whole file unknown; such a
/// later page remains a frame whose size and format fail with the measured unsupported-format
/// error.
#[test]
fn tiff_refused_photometrics_have_exact_frame_errors() {
    for ph in [4u16, 6] {
        let bad = tiff_image(1, 1, ph, 8, 3, None, 1, vec![0, 0, 0], vec![], None);
        let first = wi::decode(&kikizake::generators::wicimage_tiff(false, &[bad.clone()])).unwrap();
        assert_eq!(match first { Err(hr) => hr, Ok(_) => panic!("photometric {ph} decoded") }, wi::COMPONENT_NOT_FOUND);

        let d = tiff_frames(&[gray8_image(1, 1, vec![9]), bad]);
        assert_eq!(d.frames.len(), 2);
        assert!(matches!(d.frames[0], Ok(wi::Frame::Pixels(_))));
        match d.frames[1] {
            Ok(wi::Frame::NoInfo(hr)) => assert_eq!(hr, 0x8898_2f80, "photometric {ph}"),
            _ => panic!("photometric {ph} later page had frame info"),
        }
    }
}



fn dds_file(w: u32, h: u32, mips: u32, fourcc: Option<&[u8; 4]>, data: &[u8]) -> Vec<u8> {
    let mut v = b"DDS ".to_vec();
    let le32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    le32(&mut v, 124);
    le32(&mut v, 0x1 | 0x2 | 0x4 | 0x1000 | if mips > 1 { 0x20000 } else { 0 } | if fourcc.is_some() { 0x80000 } else { 0x8 });
    le32(&mut v, h);
    le32(&mut v, w);
    let pitch = match fourcc {
        Some(b"DXT1") => w.div_ceil(4).max(1) * 8 * h.div_ceil(4).max(1),
        Some(_) => w.div_ceil(4).max(1) * 16 * h.div_ceil(4).max(1),
        None => w * 4,
    };
    le32(&mut v, pitch);
    le32(&mut v, 0);
    le32(&mut v, mips);
    v.resize(v.len() + 44, 0);
    le32(&mut v, 32);
    match fourcc {
        Some(f) => {
            le32(&mut v, 4);
            v.extend_from_slice(f);
            v.resize(v.len() + 20, 0);
        }
        None => {
            le32(&mut v, 0x41);
            le32(&mut v, 0);
            le32(&mut v, 32);
            le32(&mut v, 0x00ff_0000);
            le32(&mut v, 0x0000_ff00);
            le32(&mut v, 0x0000_00ff);
            le32(&mut v, 0xff00_0000);
        }
    }
    le32(&mut v, 0x1000 | if mips > 1 { 0x400008 } else { 0 });
    v.resize(v.len() + 16, 0);
    v.extend_from_slice(data);
    v
}

/// A DDS header cut after the magic but before its full 128 bytes is STREAMREAD at every
/// length.
#[test]
fn dds_short_headers_are_streamread_at_every_cut() {
    let full = dds_file(4, 4, 1, Some(b"DXT1"), &[0; 8]);
    for cut in 4..128 {
        let got = wi::decode(&full[..cut]).unwrap();
        assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("cut {cut} decoded") }, wi::STREAM_READ, "cut {cut}");
    }
}

/// Only compressed DDS FourCCs decode: uncompressed and unknown FourCCs fail with the measured
/// bad-header error, while DXT2 and DXT4 are read as premultiplied DXT3 and DXT5 with bytes as
/// stored.
#[test]
fn dds_fourcc_acceptance_and_premultiplied_aliases_are_exact() {
    for file in [
        dds_file(4, 4, 1, None, &[0; 16]),
        dds_file(4, 4, 1, Some(b"ATI1"), &[0; 16]),
        dds_file(4, 4, 1, Some(b"BC4U"), &[0; 16]),
    ] {
        let got = wi::decode(&file).unwrap();
        assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("file decoded") }, 0x8898_2f61);
    }
    for fourcc in [b"DXT2", b"DXT4"] {
        let file = dds_file(4, 4, 1, Some(fourcc), &[0; 16]);
        let img = wi::decode(&file).unwrap().unwrap().frames[0].clone().unwrap().pixels().unwrap();
        assert_eq!(img.fmt, "pbgra");
        assert_eq!(img.px, vec![0; 4 * 4 * 4]);
    }
}

/// Mip frames exist by the header even when data is missing: a level cut into fails CopyPixels
/// with STREAMREAD, and levels starting at or past the file end fail with E_INVALIDARG. Every
/// cut of a three-level file follows that boundary table.
#[test]
fn dds_short_mip_levels_have_exact_frame_errors() {
    let data = vec![0u8; 24];
    let full = dds_file(4, 4, 3, Some(b"DXT1"), &data);
    assert_eq!(full.len(), 152);
    for cut in 128..=152 {
        let d = wi::decode(&full[..cut]).unwrap().unwrap();
        assert_eq!(d.frames.len(), 3, "cut {cut}");
        for (level, frame) in d.frames.into_iter().enumerate() {
            let start = 128 + level * 8;
            let end = start + 8;
            let frame = frame.unwrap();
            if cut >= end {
                assert!(matches!(frame, wi::Frame::Pixels(_)), "cut {cut} level {level}");
            } else {
                let want = if start > cut { wi::E_INVALIDARG } else { wi::STREAM_READ };
                match frame {
                    wi::Frame::NoPixels(img, hr) => {
                        assert_eq!(hr, want, "cut {cut} level {level}");
                        assert_eq!(img.fmt, "pbgra");
                    }
                    _ => panic!("cut {cut} level {level} copied pixels"),
                }
            }
        }
    }
}


fn dds_dx10_file(w: u32, h: u32, mips: u32, fmt: u32, array: u32, data: &[u8]) -> Vec<u8> {
    let mut v = dds_file(w, h, mips, Some(b"DX10"), &[]);
    assert_eq!(v.len(), 128);
    for x in [fmt, 3, 0, array, 0] {
        v.extend_from_slice(&x.to_le_bytes());
    }
    v.extend_from_slice(data);
    v
}

fn bc1_solid(color: u16) -> [u8; 8] {
    let mut b = [0u8; 8];
    b[..2].copy_from_slice(&color.to_le_bytes());
    b
}

fn bc_solid(kind: u8, color: u16) -> Vec<u8> {
    let c = bc1_solid(color);
    if kind == 1 {
        c.to_vec()
    } else {
        let mut b = if kind == 2 { vec![0xff; 8] } else { vec![255, 0, 0, 0, 0, 0, 0, 0] };
        b.extend(c);
        b
    }
}

/// DX10 DDS accepts exactly BC1/BC2/BC3 UNORM over the finite DXGI format lane tested here
/// (0..=130), decoding them as straight BGRA; every other format value is the measured
/// bad-header error. An array size of zero makes the whole file unknown.
#[test]
fn dds_dx10_format_acceptance_is_exact() {
    for fmt in 0..=130u32 {
        let kind = match fmt { 71 => 1, 74 => 2, 77 => 3, _ => 0 };
        let data = if kind == 0 { Vec::new() } else { bc_solid(kind, 0xf800) };
        let file = dds_dx10_file(4, 4, 1, fmt, 1, &data);
        let got = wi::decode(&file).unwrap();
        if kind == 0 {
            assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("fmt {fmt} decoded") }, 0x8898_2f61, "fmt {fmt}");
        } else {
            let img = got.unwrap().frames[0].clone().unwrap().pixels().unwrap();
            assert_eq!(img.fmt, "bgra", "fmt {fmt}");
        }
    }
    let file = dds_dx10_file(4, 4, 1, 71, 0, &bc1_solid(0xf800));
    let got = wi::decode(&file).unwrap();
    assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("array zero decoded") }, 0x8898_2f07);
}

/// A DX10 array of mip chains is framed slice by slice and level by level, including arrays
/// past 64 slices. Distinct solid colors make the frame order observable.
#[test]
fn dds_dx10_array_mip_frame_order_is_exact() {
    let colors = [0xf800u16, 0x07e0, 0x001f, 0xffff];
    let mut data = Vec::new();
    for &c in &colors {
        data.extend(bc1_solid(c));
    }
    let file = dds_dx10_file(4, 4, 2, 71, 2, &data);
    let d = wi::decode(&file).unwrap().unwrap();
    assert_eq!(d.frames.len(), 4);
    let bgra = [[0, 0, 255, 255], [0, 255, 0, 255], [255, 0, 0, 255], [255, 255, 255, 255]];
    for (i, frame) in d.frames.into_iter().enumerate() {
        let img = frame.unwrap().pixels().unwrap();
        assert_eq!((img.w, img.h), if i % 2 == 0 { (4, 4) } else { (2, 2) }, "frame {i}");
        assert_eq!(img.get(0, 0), bgra[i], "frame {i}");
    }

    let mut data = Vec::new();
    for _ in 0..65 {
        data.extend(bc1_solid(0xf800));
    }
    let file = dds_dx10_file(1, 1, 1, 71, 65, &data);
    let d = wi::decode(&file).unwrap().unwrap();
    assert_eq!(d.frames.len(), 65);
    assert!(d.frames.into_iter().all(|f| matches!(f, Ok(wi::Frame::Pixels(_)))));
}


fn bc_color_mix(c0: u32, c1: u32, max: u32, p: u32, q: u32, d: u32) -> u32 {
    (2 * (p * c0 + q * c1) * 255 + d * max - 1) / (2 * d * max)
}

fn bc1_test_block(c0: u16, c1: u16, idx: u32) -> [u8; 8] {
    let mut b = [0u8; 8];
    b[..2].copy_from_slice(&c0.to_le_bytes());
    b[2..4].copy_from_slice(&c1.to_le_bytes());
    b[4..8].copy_from_slice(&idx.to_le_bytes());
    b
}

/// BC1 color interpolation is exhaustive over every pair of endpoint levels in each channel:
/// endpoints scale round-half-down from 5/6 bits, the two four-color entries are weighted
/// thirds in that integer domain, the three-color entry is a half, and its fourth entry is
/// transparent black.
#[test]
fn bc1_interpolation_is_exhaustive_in_every_channel() {
    let idx = 0xe4u32; // the first four pixels select palette entries 0, 1, 2, 3
    let mut saw_four = false;
    let mut saw_three = false;
    for (shift, bits) in [(11u32, 5u32), (5, 6), (0, 5)] {
        let n = 1u32 << bits;
        let max = n - 1;
        for a in 0..n {
            for b in 0..n {
                let c0 = (a << shift) as u16;
                let c1 = (b << shift) as u16;
                let out = wi::bc_block(1, &bc1_test_block(c0, c1, idx)).unwrap();
                let ch = match shift { 11 => 2, 5 => 1, _ => 0 };
                let e0 = bc_color_mix(a, b, max, 1, 0, 1);
                let e1 = bc_color_mix(a, b, max, 0, 1, 1);
                let four = c0 > c1;
                saw_four |= four;
                saw_three |= !four;
                let (e2, e3, a2, a3) = if four {
                    (bc_color_mix(a, b, max, 2, 1, 3), bc_color_mix(a, b, max, 1, 2, 3), 255, 255)
                } else {
                    (bc_color_mix(a, b, max, 1, 1, 2), 0, 255, 0)
                };
                for (pixel, level, alpha) in [(0, e0, 255), (1, e1, 255), (2, e2, a2), (3, e3, a3)] {
                    assert_eq!(out[pixel][ch], level as u8, "shift {shift} a {a} b {b} pixel {pixel}");
                    assert_eq!(out[pixel][3], alpha, "alpha shift {shift} a {a} b {b} pixel {pixel}");
                }
                if !four {
                    assert_eq!(out[3], [0, 0, 0, 0], "three-color transparency a {a} b {b}");
                }
            }
        }
    }
    assert!(saw_four && saw_three);
}

/// BC2 alpha is every 4-bit value repeated to a byte; BC3 alpha interpolation is exhaustive
/// over all 65536 endpoint pairs, in both the eight-alpha and six-alpha endpoint orderings.
#[test]
fn bc2_and_bc3_alpha_tables_are_exact() {
    for v in 0..16u8 {
        let mut blk = [0u8; 16];
        for b in &mut blk[..8] {
            *b = v | v << 4;
        }
        let out = wi::bc_block(2, &blk).unwrap();
        assert!(out.iter().all(|p| p[3] == v * 17), "BC2 alpha {v}");
    }

    let mut abits = 0u64;
    for i in 0..8u64 {
        abits |= i << (3 * i);
    }
    let mut saw_gt = false;
    let mut saw_le = false;
    for a0 in 0..=255u32 {
        for a1 in 0..=255u32 {
            let mut blk = [0u8; 16];
            blk[0] = a0 as u8;
            blk[1] = a1 as u8;
            blk[2..8].copy_from_slice(&abits.to_le_bytes()[..6]);
            let out = wi::bc_block(3, &blk).unwrap();
            let m = |p: u32, q: u32, d: u32| (p * a0 + q * a1 + d / 2) / d;
            let want = if a0 > a1 {
                saw_gt = true;
                [a0, a1, m(6, 1, 7), m(5, 2, 7), m(4, 3, 7), m(3, 4, 7), m(2, 5, 7), m(1, 6, 7)]
            } else {
                saw_le = true;
                [a0, a1, m(4, 1, 5), m(3, 2, 5), m(2, 3, 5), m(1, 4, 5), 0, 255]
            };
            for i in 0..8 {
                assert_eq!(out[i][3], want[i] as u8, "a0 {a0} a1 {a1} index {i}");
            }
        }
    }
    assert!(saw_gt && saw_le);
}

/// Each DDS mip level is a frame in order; BC1 is premultiplied BGRA and BC2/BC3 straight BGRA.
#[test]
fn dds_mip_frames_and_formats_are_exact() {
    for (fourcc, kind, fmt) in [(b"DXT1" as &[u8; 4], 1u8, "pbgra"), (b"DXT3", 2, "bgra"), (b"DXT5", 3, "bgra")] {
        let bytes_per_block = if kind == 1 { 8 } else { 16 };
        let data = vec![0u8; 2 * bytes_per_block];
        let file = dds_file(4, 4, 2, Some(fourcc), &data);
        let d = wi::decode(&file).unwrap().unwrap();
        assert_eq!(d.frames.len(), 2);
        for (i, frame) in d.frames.into_iter().enumerate() {
            let img = frame.unwrap().pixels().unwrap();
            assert_eq!((img.w, img.h, img.fmt), if i == 0 { (4, 4, fmt) } else { (2, 2, fmt) });
        }
    }
}


/// IWICColorTransform::Initialize's acceptance matrix is exhaustive over every executor pixel
/// format as source and target, in both context-equality cases. RGB sources reach only the four
/// RGB targets; BlackWhite/indexed source/target mismatches and rgb48 have the measured pixel
/// format error, while gray/CMYK and non-RGB sources have the transform error.
#[test]
fn color_transform_initialize_matrix_is_exhaustive() {
    let rgb = ["bgr24", "bgr565", "bgra", "pbgra", "rgb24", "rgba", "rgba64"];
    let targets = ["bgr24", "bgra", "pbgra", "rgba64"];
    for &(from, _) in wi::FORMATS.iter().take(23) {
        for &(to, _) in wi::FORMATS {
            for same in [false, true] {
                let want = if same && from == to {
                    0
                } else if from == "bw" || from.starts_with("idx") || (rgb.contains(&from) && (to.starts_with("idx") || to == "rgb48")) {
                    0x88982f80
                } else if !rgb.contains(&from) || !targets.contains(&to) {
                    0x800707db
                } else {
                    0
                };
                assert_eq!(wi::color_transform(from, to, same), want, "{from} -> {to} same {same}");
            }
        }
    }
}

fn wiccolor_run(text: &str) -> Vec<String> {
    kikizake::model::run("wiccolor", &kikizake::case::parse_cases(text)).lines().map(str::to_string).collect()
}

/// Exif color spaces 1 and 2 initialize as ExifColorSpace contexts. Every other value is still
/// accepted, is reported back unchanged, and transforms exactly as sRGB (value 1).
#[test]
fn color_exif_context_values_and_bad_value_behavior_are_exact() {
    for v in [1i64, 2] {
        let out = wiccolor_run(&format!("case c\nwctx {v}\nend\n"));
        assert!(out.iter().any(|l| l == &format!("wctx 00000000 type 2 exif 00000000 {v}")), "{out:?}");
    }
    let reference = wiccolor_run("case c\nwbits bgr24 3 2 17\nwcolor 1 2 bgra\nwpixels\nend\n");
    for bad in [0i64, 3, -1, 65535, 0x7fff_ffff] {
        let out = wiccolor_run(&format!("case c\nwctx {bad}\nwbits bgr24 3 2 17\nwcolor {bad} 2 bgra\nwpixels\nend\n"));
        assert!(out.iter().any(|l| l == &format!("wctx 00000000 type 2 exif 00000000 {}", bad as u32)), "{bad}: {out:?}");
        let transform: Vec<_> = out.iter().filter(|l| l.starts_with("wcolor") || l.starts_with("wpixels")).cloned().collect();
        let want: Vec<_> = reference.iter().filter(|l| l.starts_with("wcolor") || l.starts_with("wpixels")).cloned().collect();
        assert_eq!(transform, want, "bad value {bad} did not transform as sRGB");
    }
}


/// A gray, CMYK or indexed source transformed in the same context to its own format is copied
/// pixel-for-pixel. The finite table covers every gray depth, every indexed depth, format.
#[test]
fn color_same_context_gray_cmyk_and_indexed_pixels_are_identical() {
    for f in ["bw", "gray2", "gray4", "gray8", "gray16", "idx1", "idx2", "idx4", "idx8", "cmyk"] {
        let before = wiccolor_run(&format!("case c\nwbits {f} 5 3 91\nwpixels\nend\n"));
        let after = wiccolor_run(&format!("case c\nwbits {f} 5 3 91\nwcolor 1 1 {f}\nwpixels\nend\n"));
        let before: Vec<_> = before.iter().filter(|l| l.starts_with("wpixels")).cloned().collect();
        let after_pixels: Vec<_> = after.iter().filter(|l| l.starts_with("wpixels")).cloned().collect();
        assert_eq!(after_pixels, before, "{f}: {after:?}");
        assert!(after.iter().any(|l| l == "wcolor 00000000 00000000 00000000"), "{f}: {after:?}");
    }
}


/// Encoder option enumeration boundaries are exhaustive over every byte value: TIFF compression
/// 0..=7 is valid (2/3 CCITT), PNG filters 0..=6 valid, and JPEG subsampling 0..=4 valid with
/// the exact chroma table; one past each end has the measured distinct error.
#[test]
fn encoder_option_range_tables_are_exhaustive_bytes() {
    use kikizake::model::jpeg::Chroma;
    use wi::EncodeOption as O;
    for v in 0..=255u8 {
        let tiff = wi::option("tiff", &format!("TiffCompressionMethod={v}")).unwrap();
        let want_tiff = if v > 7 { O::OutOfRange } else if v == 2 || v == 3 { O::BlackWhite } else { O::Lossless };
        assert_eq!(tiff, want_tiff, "tiff {v}");

        let png = wi::option("png", &format!("FilterOption={v}")).unwrap();
        assert_eq!(png, if v <= 6 { O::Lossless } else { O::OutOfRange }, "png {v}");

        let jpeg = wi::option("jpeg", &format!("JpegYCrCbSubsampling={v}")).unwrap();
        let want_jpeg = match v {
            0 | 1 => O::JpegChroma(Chroma::H2V2),
            2 => O::JpegChroma(Chroma::H2V1),
            3 => O::JpegChroma(Chroma::Full),
            4 => O::JpegChroma(Chroma::H1V2),
            _ => O::InvalidArg,
        };
        assert_eq!(jpeg, want_jpeg, "jpeg {v}");
    }
}

/// Options belonging to another encoder are rejected before their value is interpreted. The
/// measured foreign pairs hold for valid, boundary, malformed and out-of-range values alike.
#[test]
fn foreign_encoder_options_are_rejected_before_value_parsing() {
    use wi::EncodeOption as O;
    for value in ["0", "1", "0.5", "1.0", "-1", "255", "not-a-number", ""] {
        assert_eq!(wi::option("png", &format!("ImageQuality={value}")).unwrap(), O::Rejected, "png {value}");
        assert_eq!(wi::option("gif", &format!("InterlaceOption={value}")).unwrap(), O::Rejected, "gif {value}");
    }
}


/// BlackWhite written to a wider indexed format becomes indices 0/1 with exactly the black,
/// white palette; at the same 1-bit width the complete row bytes, including padding bits past
/// the image end, are copied unchanged. Every final-byte pattern is exercised at every width
/// through sixteen pixels.
#[test]
fn encoder_blackwhite_to_indexed_rows_are_exact() {
    for w in 1..=16u32 {
        let stride = wi::stride("bw", w);
        for last in 0..=255u8 {
            let mut src = Img::new(w, 1, "bw");
            for (i, b) in src.px.iter_mut().enumerate() {
                *b = if i + 1 == stride { last } else { 0x5a };
            }
            for nf in ["idx1", "idx2", "idx4", "idx8"] {
                let out = wi::encode_source(&src, nf).unwrap();
                assert_eq!(out.fmt, nf);
                assert_eq!(out.pal.as_ref().unwrap(), &[0xff00_0000, 0xffff_ffff]);
                if nf == "idx1" {
                    assert_eq!(out.px, src.px, "w {w} last {last}");
                } else {
                    for x in 0..w {
                        assert_eq!(out.get(x, 0), &[u8::from(src.get(x, 0)[0] != 0)], "w {w} x {x} nf {nf}");
                    }
                }
            }
        }
    }
}

/// An indexed source written to a wider indexed format keeps every index and its palette
/// unchanged over the finite small-image lattice and every widening step.
#[test]
fn encoder_indexed_widening_keeps_indices_and_palettes() {
    for (from, targets) in [("idx1", vec!["idx2", "idx4", "idx8"]), ("idx2", vec!["idx4", "idx8"]), ("idx4", vec!["idx8"])] {
        for to in targets {
            for w in 1..=5u32 {
                for h in 1..=3u32 {
                    for seed in 0..4u32 {
                        let src = img(from, w, h, seed + 1000);
                        let out = wi::encode_source(&src, to).unwrap();
                        assert_eq!((out.w, out.h, out.fmt), (w, h, to));
                        assert_eq!(out.pal, src.pal, "{from}->{to} {w}x{h} seed {seed}");
                        assert_eq!(pixels(&out), pixels(&src), "{from}->{to} {w}x{h} seed {seed}");
                    }
                }
            }
        }
    }
}


/// For every executor source format and every non-indexed encoder target except BlackWhite's
/// special dithering lane, WriteSource conversion is exactly IWICFormatConverter's conversion.
/// The finite matrix covers distinct formats on both even and odd-width tiny images.
#[test]
fn encoder_nonindexed_write_source_conversion_matches_wic_conversion() {
    for &(from, _) in wi::FORMATS.iter().take(23) {
        for &(to, _) in wi::FORMATS {
            if from == to || to.starts_with("idx") || to == "bw" {
                continue;
            }
            for (w, h) in [(1u32, 1u32), (3, 2)] {
                let src = img(from, w, h, 77);
                let direct = wi::wic_convert(&src, to);
                let encoded = wi::encode_source(&src, to);
                assert_eq!(encoded.is_ok(), direct.is_ok(), "{from}->{to} {w}x{h}");
                if let (Ok(a), Ok(b)) = (encoded, direct) {
                    assert_eq!(a, b, "{from}->{to} {w}x{h}");
                }
            }
        }
    }
}


/// Alpha below 0x80 selects one transparent black entry appended after the source colors, whose
/// alpha is dropped in first-appearance order. Every alpha value is tested in isolation so no
/// error diffusion can hide the threshold; opaque exact colors keep their first-seen order.
#[test]
fn encoder_indexed_transparent_entry_and_alpha_threshold_are_exact() {
    for a in 0..=255u8 {
        let mut src = Img::new(1, 1, "bgra");
        src.px.copy_from_slice(&[30, 20, 10, a]);
        let out = wi::encode_source(&src, "idx8").unwrap();
        let color = 0xff00_0000 | 10 << 16 | 20 << 8 | 30;
        let want = if a < 0x80 { vec![color, 0] } else { vec![color] };
        assert_eq!(out.pal.as_ref().unwrap(), &want, "alpha {a}");
        assert_eq!(out.get(0, 0)[0], if a < 0x80 { 1 } else { 0 }, "alpha {a}");
    }

    let mut src = Img::new(4, 1, "bgra");
    let colors = [[30, 20, 10], [200, 10, 30], [30, 20, 10], [1, 2, 3]];
    for (x, c) in colors.iter().enumerate() {
        src.px[x * 4..x * 4 + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
    }
    let out = wi::encode_source(&src, "idx8").unwrap();
    let want: Vec<u32> = [colors[0], colors[1], colors[3]].iter().map(|c| 0xff00_0000 | (c[2] as u32) << 16 | (c[1] as u32) << 8 | c[0] as u32).collect();
    assert_eq!(out.pal.as_ref().unwrap(), &want);
    assert_eq!(pixels(&out), vec![vec![0], vec![1], vec![0], vec![2]]);

    let cmyk = img("cmyk", 2, 1, 9);
    let out = wi::encode_source(&cmyk, "idx8").unwrap();
    assert_eq!(out.pal.as_ref().unwrap().last(), Some(&0));
}


fn reference_dither(w: usize, h: usize, px: &dyn Fn(usize, usize) -> [i32; 3], pal: &[[i32; 3]]) -> Vec<usize> {
    let mut out = vec![0; w * h];
    let mut cur = vec![[0i32; 3]; w + 2];
    let mut next = vec![[0i32; 3]; w + 2];
    for y in 0..h {
        let rtl = y % 2 == 0;
        for step in 0..w {
            let x = if rtl { w - 1 - step } else { step };
            let s = px(x, y);
            let v: [i32; 3] = std::array::from_fn(|k| (s[k] + (cur[x + 1][k] >> 4)).clamp(0, 255));
            let cell_center = v.map(|c| 17 * (c >> 4));
            let n = (0..pal.len()).min_by_key(|&i| ((0..3).map(|k| (pal[i][k] - cell_center[k]).pow(2)).sum::<i32>(), i)).unwrap();
            out[y * w + x] = n;
            let (ahead, behind) = if rtl { (x, x + 2) } else { (x + 2, x) };
            for k in 0..3 {
                let e = v[k] - pal[n][k];
                cur[ahead][k] += 7 * e;
                next[behind][k] += 3 * e;
                next[x + 1][k] += 5 * e;
                next[ahead][k] += e;
            }
        }
        cur = std::mem::replace(&mut next, vec![[0; 3]; w + 2]);
    }
    out
}

/// BlackWhite encoding uses Floyd-Steinberg error diffusion in sixteenths, serpentine from the
/// first row right to left, clamped input and white from level 128. Every uniform gray level is
/// checked on a 16x16 field, and deterministic mixed fields compare against an independent
/// recurrence; color sources first become exactly their 8bppGray conversion.
#[test]
fn encoder_blackwhite_floyd_steinberg_is_exact() {
    for level in 0..=255u8 {
        let mut g = Img::new(16, 16, "gray8");
        g.px.fill(level);
        let out = wi::dither_bw(&g);
        let want = reference_dither(16, 16, &|_, _| [level as i32; 3], &[[0; 3], [255; 3]]);
        for (k, &n) in want.iter().enumerate() {
            let (x, y) = (k as u32 % 16, k as u32 / 16);
            assert_eq!(out.get(x, y)[0], n as u8, "level {level} pixel {k}");
        }
    }
    for w in 1..=7usize {
        for h in 1..=5usize {
            let mut g = Img::new(w as u32, h as u32, "gray8");
            for k in 0..w * h {
                g.px[k] = (k * 73 + w * 19 + h * 31) as u8;
            }
            let out = wi::dither_bw(&g);
            let want = reference_dither(w, h, &|x, y| [g.px[y * w + x] as i32; 3], &[[0; 3], [255; 3]]);
            for (k, &n) in want.iter().enumerate() {
                assert_eq!(out.get(k as u32 % w as u32, k as u32 / w as u32)[0], n as u8, "{w}x{h} pixel {k}");
            }
        }
    }
    for f in ["bgr24", "rgb24", "bgra", "rgba", "gray8"] {
        let src = img(f, 5, 3, 41);
        let gray = wi::wic_convert(&src, "gray8").unwrap();
        assert_eq!(wi::encode_source(&src, "bw").unwrap(), wi::dither_bw(&gray), "{f}");
    }
}


/// Indexed encoding of a non-indexed source uses the colors' first-appearance palette with
/// alpha dropped, then Floyd-Steinberg into the nearest 4-bit cell center (squared distance,
/// first entry on a tie), with error measured against the chosen entry. Small finite lattices
/// cover every indexed depth and repeated/out-of-order colors.
#[test]
fn encoder_indexed_palette_order_and_dithering_are_exact() {
    let base = [[250, 0, 0], [0, 250, 0], [0, 0, 250], [250, 250, 0], [0, 250, 250], [250, 0, 250]];
    for (nf, ncolors) in [("idx1", 2usize), ("idx2", 4), ("idx4", 5), ("idx8", 6)] {
        for w in 1..=7usize {
            for h in 1..=5usize {
                let mut src = Img::new(w as u32, h as u32, "bgra");
                let mut order = Vec::<[i32; 3]>::new();
                for k in 0..w * h {
                    let mut c = base[(k * 5 + w + h) % ncolors];
                    if k % 3 == 0 {
                        c = base[(k + 1) % ncolors];
                    }
                    if !order.contains(&c) {
                        order.push(c);
                    }
                    src.px[k * 4..k * 4 + 4].copy_from_slice(&[c[2] as u8, c[1] as u8, c[0] as u8, 255]);
                }
                let out = wi::encode_source(&src, nf).unwrap();
                let want_pal: Vec<u32> = order.iter().map(|c| 0xff00_0000 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32).collect();
                assert_eq!(out.pal.as_ref().unwrap(), &want_pal, "{nf} {w}x{h}");
                let pal: Vec<[i32; 3]> = order.clone();
                let srcf = |x: usize, y: usize| {
                    let p = src.get(x as u32, y as u32);
                    [p[2] as i32, p[1] as i32, p[0] as i32]
                };
                let want = reference_dither(w, h, &srcf, &pal);
                for (k, n) in want.into_iter().enumerate() {
                    assert_eq!(out.get(k as u32 % w as u32, k as u32 / w as u32)[0], n as u8, "{nf} {w}x{h} pixel {k}");
                }
            }
        }
    }
}

/// Equal-distance palette entries resolve to the first entry, because the nearest-entry scan is
/// ordered. The enumeration covers entry bases and even and odd spacings against every source
/// value around the bracket: the scan measures the center of the value's 4-bit cell, so the tie
/// structure plays out on the cell lattice, ties resolving to the first entry.
#[test]
fn encoder_palette_nearest_tie_takes_the_first_entry() {
    let mut src = Img::new(1, 1, "bgra");
    // Red channel 128 is the center of cell 7 (17*7=119 is not tied); use green/blue zeros and
    // a two-entry red palette whose distances are equal at 128.
    src.px.copy_from_slice(&[0, 0, 128, 255]);
    let out = wi::encode_source(&src, "idx1").unwrap();
    assert_eq!(out.pal.as_ref().unwrap(), &[0xff00_0000 | 128 << 16]);
    // With only one source color there is one entry; exercise the shared ordered nearest scan
    // directly across the tie lattice instead.
    for base in [0u8, 64, 128, 200] {
        for spacing in [2u8, 15, 16, 32] {
            let hi = base + spacing;
            if hi < base {
                continue;
            }
            for v in base.saturating_sub(1)..=hi.saturating_add(1) {
                let ix = wi::dither(1, 1, &|_, _| [i32::from(v), 0, 0], &[[i32::from(base), 0, 0], [i32::from(hi), 0, 0]], &|_, _| false);
                // the nearest scan measures the center 17*(v>>4) of the value's 4-bit cell,
                // squared distance, the first entry on a tie
                let ctr = 17 * (i32::from(v) >> 4);
                let dlo = (i32::from(base) - ctr).pow(2);
                let dhi = (i32::from(hi) - ctr).pow(2);
                let want = if dlo <= dhi { 0 } else { 1 };
                assert_eq!(ix, vec![Some(want)], "base {base} spacing {spacing} value {v}");
            }
        }
    }
}


fn ico_bmp_entry(w: u32, h: u32, bpp: u16, palette: &[u32], xor_bottom_up: &[u8], and_bottom_up: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    for x in [40, w, 2 * h] {
        v.extend_from_slice(&x.to_le_bytes());
    }
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&bpp.to_le_bytes());
    v.extend_from_slice(&0u32.to_le_bytes());
    v.extend_from_slice(&(xor_bottom_up.len() as u32).to_le_bytes());
    v.extend_from_slice(&0u32.to_le_bytes());
    v.extend_from_slice(&0u32.to_le_bytes());
    v.extend_from_slice(&(palette.len() as u32).to_le_bytes());
    v.extend_from_slice(&0u32.to_le_bytes());
    for &c in palette {
        v.extend_from_slice(&[c as u8, (c >> 8) as u8, (c >> 16) as u8, 0]);
    }
    v.extend_from_slice(xor_bottom_up);
    v.extend_from_slice(and_bottom_up);
    v
}

fn one_icon(entry: Vec<u8>) -> wi::Decoded {
    wi::decode(&kikizake::generators::wicimage_ico(&[(1, 1, 32, entry)])).unwrap().unwrap()
}

/// Icon BMP depths outside 1, 4, 8, 16, 24 and 32 are refused exactly: zero is BADIMAGE and
/// every other depth through the byte-sized enumeration lane is UNKNOWNIMAGEFORMAT.
#[test]
fn ico_bmp_refused_depth_table_is_exact() {
    for bpp in 0..=64u16 {
        if matches!(bpp, 1 | 4 | 8 | 16 | 24 | 32) {
            continue;
        }
        let entry = ico_bmp_entry(1, 1, bpp, &[], &[], &[]);
        let file = kikizake::generators::wicimage_ico(&[(1, 1, bpp as u32, entry)]);
        let got = wi::decode(&file).unwrap();
        let want = if bpp == 0 { wi::BAD_IMAGE } else { wi::UNKNOWN_IMAGE_FORMAT };
        assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("bpp {bpp} decoded") }, want, "bpp {bpp}");
    }
}

/// A 16-bit icon BMP entry is BGR555 widened by bit repetition. Every one of the 65536 colors
/// is placed once in a 256x256 icon and compared channel-by-channel.
#[test]
fn ico_bmp_555_bit_repetition_is_exhaustive() {
    let (w, h) = (256u32, 256u32);
    let mut xor = vec![0u8; (w * h * 2) as usize];
    for y in 0..h {
        for x in 0..w {
            let v = (y * w + x) as u16;
            let sy = h - 1 - y;
            xor[(sy * w + x) as usize * 2..(sy * w + x) as usize * 2 + 2].copy_from_slice(&v.to_le_bytes());
        }
    }
    let and = vec![0u8; (w.div_ceil(32) * 4 * h) as usize];
    let img = one_icon(ico_bmp_entry(w, h, 16, &[], &xor, &and)).frames[0].clone().unwrap().pixels().unwrap();
    assert_eq!((img.w, img.h, img.fmt), (w, h, "bgra"));
    let widen = |v: u32| ((v << 3) | (v >> 2)) as u8;
    for y in 0..h {
        for x in 0..w {
            let v = (y * w + x) as u32;
            assert_eq!(img.get(x, y), [widen(v & 31), widen(v >> 5 & 31), widen(v >> 10 & 31), 255], "color {v}");
        }
    }
}


fn pack_ico_rows(w: u32, h: u32, bpp: u32, logical: &[u8]) -> Vec<u8> {
    let stride = (w * bpp).div_ceil(32) * 4;
    let mut out = vec![0u8; (stride * h) as usize];
    for y in 0..h {
        let sy = h - 1 - y;
        for x in 0..w {
            let v = logical[(y * w + x) as usize];
            match bpp {
                1 => out[(sy * stride + x / 8) as usize] |= v << (7 - x % 8),
                4 => {
                    let at = (sy * stride + x / 2) as usize;
                    out[at] |= if x % 2 == 0 { v << 4 } else { v };
                }
                8 => out[(sy * stride + x) as usize] = v,
                _ => unreachable!(),
            }
        }
    }
    out
}

fn pack_ico_mask(w: u32, h: u32, logical: &[u8]) -> Vec<u8> {
    pack_ico_rows(w, h, 1, logical)
}

/// Every icon BMP entry becomes a bottom-up 32bppBGRA frame: indexed depths look up their file
/// palette, 24-bit colors are copied, and 32-bit colors use their own alpha when any alpha byte
/// is set. Otherwise the AND mask's set bits make transparent black. Multiple directory entries
/// each produce such a frame.
#[test]
fn ico_bmp_pixels_alpha_mask_and_frames_are_exact() {
    for bpp in [1u32, 4, 8] {
        let (w, h) = (9u32, 3u32);
        let n = 1u32 << bpp;
        let pal: Vec<u32> = (0..n).map(|i| 0xff0000 | i << 8 | (n - 1 - i)).collect();
        let idx: Vec<u8> = (0..w * h).map(|i| (i % n) as u8).collect();
        let mask: Vec<u8> = (0..w * h).map(|i| u8::from(i % 5 == 0)).collect();
        let xor = pack_ico_rows(w, h, bpp, &idx);
        let and = pack_ico_mask(w, h, &mask);
        let img = one_icon(ico_bmp_entry(w, h, bpp as u16, &pal, &xor, &and)).frames[0].clone().unwrap().pixels().unwrap();
        assert_eq!((img.w, img.h, img.fmt), (w, h, "bgra"));
        for y in 0..h {
            for x in 0..w {
                let k = (y * w + x) as usize;
                if mask[k] != 0 {
                    assert_eq!(img.get(x, y), [0, 0, 0, 0], "bpp {bpp} masked {x},{y}");
                } else {
                    let c = pal[idx[k] as usize];
                    assert_eq!(img.get(x, y), [c as u8, (c >> 8) as u8, (c >> 16) as u8, 255], "bpp {bpp} {x},{y}");
                }
            }
        }
    }

    let (w, h) = (3u32, 2u32);
    let stride = (w * 24).div_ceil(32) * 4;
    let mut xor24 = vec![0u8; (stride * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let k = (y * w + x) as usize;
            let sy = h - 1 - y;
            xor24[(sy * stride + x * 3) as usize..(sy * stride + x * 3 + 3) as usize].copy_from_slice(&[k as u8, (k + 20) as u8, (k + 40) as u8]);
        }
    }
    let and = vec![0u8; (w.div_ceil(32) * 4 * h) as usize];
    let img = one_icon(ico_bmp_entry(w, h, 24, &[], &xor24, &and)).frames[0].clone().unwrap().pixels().unwrap();
    for y in 0..h {
        for x in 0..w {
            let k = (y * w + x) as u8;
            assert_eq!(img.get(x, y), [k, k + 20, k + 40, 255]);
        }
    }

    for any_alpha in [false, true] {
        let mut xor32 = vec![0u8; (w * h * 4) as usize];
        let mask = vec![1u8, 0, 0, 1, 0, 1];
        for y in 0..h {
            for x in 0..w {
                let k = (y * w + x) as usize;
                let sy = h - 1 - y;
                let a = if any_alpha && k == 2 { 200 } else { 0 };
                xor32[(sy * w + x) as usize * 4..(sy * w + x) as usize * 4 + 4].copy_from_slice(&[k as u8, 50, 100, a]);
            }
        }
        let and = pack_ico_mask(w, h, &mask);
        let img = one_icon(ico_bmp_entry(w, h, 32, &[], &xor32, &and)).frames[0].clone().unwrap().pixels().unwrap();
        for y in 0..h {
            for x in 0..w {
                let k = (y * w + x) as usize;
                let want = if any_alpha {
                    [k as u8, 50, 100, if k == 2 { 200 } else { 0 }]
                } else if mask[k] != 0 {
                    [0, 0, 0, 0]
                } else {
                    [k as u8, 50, 100, 255]
                };
                assert_eq!(img.get(x, y), want, "any_alpha {any_alpha} pixel {k}");
            }
        }
    }

    let entry = ico_bmp_entry(1, 1, 24, &[], &[0, 0, 0, 0], &[0, 0, 0, 0]);
    let d = wi::decode(&kikizake::generators::wicimage_ico(&[(1, 1, 32, entry.clone()), (1, 1, 32, entry)])).unwrap().unwrap();
    assert_eq!(d.frames.len(), 2);
    assert!(d.frames.into_iter().all(|f| f.unwrap().pixels().unwrap().fmt == "bgra"));
}


fn ico_png_file(depth: u8, ctype: u8, filtered: &[u8], extra: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let png = kikizake::generators::wicimage_png(1, 1, depth, ctype, false, extra, filtered, 1 << 16);
    kikizake::generators::wicimage_ico(&[(1, 1, 32, png)])
}

/// An icon PNG entry is accepted only when its PNG decodes to 32bppBGRA. Across the finite
/// color-type/depth matrix that is exactly 8-bit gray+alpha and RGBA; RGB with a transparency
/// key also reaches BGRA, while every other combination is WINCODEC_ERR_BADIMAGE.
#[test]
fn ico_png_rejected_color_type_depth_matrix_is_exact() {
    for ctype in 0..=8u8 {
        for depth in [1u8, 2, 4, 8, 16] {
            let channels = kikizake::generators::wicimage_png_channels(ctype) as usize;
            let row_bytes = (depth as usize * channels).div_ceil(8);
            let mut extra = Vec::new();
            if ctype == 3 {
                extra.push((b"PLTE" as &[u8; 4], vec![0, 0, 0, 255, 255, 255]));
            }
            let file = ico_png_file(depth, ctype, &vec![0; 1 + row_bytes], &extra);
            let got = wi::decode(&file).unwrap();
            let accepted = depth == 8 && matches!(ctype, 4 | 6);
            if accepted {
                let d = match got { Ok(d) => d, Err(hr) => panic!("ctype {ctype} depth {depth}: {hr:x}") };
                assert_eq!(d.frames.len(), 1);
            } else {
                assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("ctype {ctype} depth {depth} decoded") }, wi::BAD_IMAGE, "ctype {ctype} depth {depth}");
            }
        }
    }
    let trns = (b"tRNS" as &[u8; 4], vec![0, 0, 0, 0, 0, 0]);
    let file = ico_png_file(8, 2, &[0, 1, 2, 3], &[trns]);
    assert!(wi::decode(&file).unwrap().is_ok());
}

/// A PNG icon entry is converted into the icon's 32bppBGRA frame: RGBA bytes are reordered to
/// BGRA, gray+alpha expands gray into all color channels, and the frame carries 96 dpi.
#[test]
fn ico_png_entries_convert_to_bgra_pixels() {
    let file = ico_png_file(8, 6, &[0, 10, 20, 30, 40], &[]);
    let img = wi::decode(&file).unwrap().unwrap().frames[0].clone().unwrap().pixels().unwrap();
    assert_eq!((img.w, img.h, img.fmt, img.dpi), (1, 1, "bgra", (96.0, 96.0)));
    assert_eq!(img.get(0, 0), [30, 20, 10, 40]);

    let file = ico_png_file(8, 4, &[0, 77, 99], &[]);
    let img = wi::decode(&file).unwrap().unwrap().frames[0].clone().unwrap().pixels().unwrap();
    assert_eq!(img.get(0, 0), [77, 77, 77, 99]);

    // the conversion lattice: small widths and heights of distinct byte values — every
    // pixel reorders RGBA into BGRA in place, gray+alpha expands the gray channel exactly
    let sized = |w: u32, h: u32, ctype: u8, data: &[u8]| {
        let png = kikizake::generators::wicimage_png(w, h, 8, ctype, false, &[], data, 1 << 16);
        kikizake::generators::wicimage_ico(&[(w, h, 32, png)])
    };
    for w in 1..=2u32 {
        for h in 1..=2u32 {
            let mut data = Vec::new();
            let mut pixels = Vec::new();
            for row in 0..h {
                data.push(0u8);
                for col in 0..w {
                    let base = (row * 16 + col * 4 + 1) as u8;
                    data.extend_from_slice(&[base, base + 40, base + 80, base + 120]);
                    pixels.push((col, row, [base + 80, base + 40, base, base + 120]));
                }
            }
            let file = sized(w, h, 6, &data);
            let img = wi::decode(&file).unwrap().unwrap().frames[0].clone().unwrap().pixels().unwrap();
            assert_eq!((img.w, img.h), (w, h), "rgba w {w} h {h}");
            for (x, y, want) in pixels {
                assert_eq!(img.get(x, y), want, "rgba w {w} h {h} at {x},{y}");
            }

            let mut data = Vec::new();
            let mut pixels = Vec::new();
            for row in 0..h {
                data.push(0u8);
                for col in 0..w {
                    let g = (row * 30 + col * 7 + 5) as u8;
                    let a = (row * 11 + col * 50 + 3) as u8;
                    data.extend_from_slice(&[g, a]);
                    pixels.push((col, row, [g, g, g, a]));
                }
            }
            let file = sized(w, h, 4, &data);
            let img = wi::decode(&file).unwrap().unwrap().frames[0].clone().unwrap().pixels().unwrap();
            for (x, y, want) in pixels {
                assert_eq!(img.get(x, y), want, "gray w {w} h {h} at {x},{y}");
            }
        }
    }
}


fn png_entry_sized(w: u32, h: u32) -> Vec<u8> {
    let row = 1 + 4 * w as usize;
    kikizake::generators::wicimage_png(w, h, 8, 6, false, &[], &vec![0; row * h as usize], 1 << 16)
}

fn bmp_entry_sized(w: u32, h: u32, bpp: u32) -> Vec<u8> {
    let xs = (w * bpp).div_ceil(32) * 4;
    let ms = w.div_ceil(32) * 4;
    let pal = vec![0u32; if bpp <= 8 { 1usize << bpp } else { 0 }];
    ico_bmp_entry(w, h, bpp as u16, &pal, &vec![0; (xs * h) as usize], &vec![0; (ms * h) as usize])
}

#[derive(Clone, Copy, Debug)]
struct IcoKind {
    png: bool,
    w: u32,
    h: u32,
    bpp: u32,
}

fn reference_ico_order(entries: &[IcoKind]) -> Vec<usize> {
    let hdr_h = |x: &IcoKind| if x.png { x.h as i32 } else { (2 * x.h) as i32 };
    let bmps = || entries.iter().filter(|x| !x.png);
    let max_w = bmps().map(|x| x.w as i32).max().unwrap_or(0);
    let max_h = bmps().map(hdr_h).max().unwrap_or(0) >> 1;
    let max_b = bmps().map(|x| x.bpp as i32).max().unwrap_or(0);
    let term = |v: i32, m: i32| {
        let d = v.wrapping_sub(m);
        if d < 0 { d.wrapping_mul(-2) } else { d }
    };
    let score: Vec<i32> = entries.iter().map(|x| {
        let bpp = if x.png { 32 } else { x.bpp as i32 };
        term(hdr_h(x), max_h).wrapping_add(term(bpp, max_b).wrapping_mul(2)).wrapping_add(term(x.w as i32, max_w))
    }).collect();
    let mut order: Vec<usize> = (0..entries.len()).collect();
    let n = order.len();
    let mut gap = n >> 1;
    while gap != 0 {
        for i in 0..n - gap {
            let mut j = i as isize;
            while j >= 0 {
                let ju = j as usize;
                if score[order[ju]] < score[order[ju + 1]] {
                    break;
                }
                order.swap(ju, ju + gap);
                j -= gap as isize;
            }
        }
        gap >>= 1;
    }
    order
}

fn icon_for_kinds(kinds: &[IcoKind]) -> Vec<u8> {
    let entries: Vec<(u32, u32, u32, Vec<u8>)> = kinds.iter().map(|k| {
        let data = if k.png { png_entry_sized(k.w, k.h) } else { bmp_entry_sized(k.w, k.h, k.bpp) };
        (k.w, k.h, k.bpp, data)
    }).collect();
    kikizake::generators::wicimage_ico(&entries)
}

fn assert_icon_order(kinds: &[IcoKind]) {
    let d = wi::decode(&icon_for_kinds(kinds)).unwrap().unwrap();
    assert_eq!(d.frames.len(), kinds.len());
    let got: Vec<(u32, u32)> = d.frames.iter().map(|f| {
        let img = f.clone().unwrap().pixels().unwrap();
        (img.w, img.h)
    }).collect();
    let want: Vec<(u32, u32)> = reference_ico_order(kinds).into_iter().map(|i| (kinds[i].w, kinds[i].h)).collect();
    assert_eq!(got, want, "kinds {kinds:?}");
}

/// Icon frame ordering is the measured distance score from the largest BMP entry followed by
/// the exact gap-narrowing Shell sort, including its unstable treatment of equal scores. Every
/// ordered pair of a finite BMP/PNG lattice is tested, plus every permutation of representative
/// triples and four-entry cases that exercise gaps above one.
#[test]
fn ico_frame_order_matches_distance_scores_and_shell_sort() {
    let mut kinds = Vec::new();
    for (i, bpp) in [1u32, 4, 8, 16, 24, 32].into_iter().enumerate() {
        kinds.push(IcoKind { png: false, w: 2 + i as u32, h: 2 + i as u32, bpp });
    }
    for i in 0..3u32 {
        kinds.push(IcoKind { png: true, w: 10 + i, h: 10 + i, bpp: 32 });
    }
    for &a in &kinds {
        for &b in &kinds {
            assert_icon_order(&[a, b]);
        }
    }
    let triple = [kinds[0], kinds[3], kinds[6]];
    for p0 in 0..3 {
        for p1 in 0..3 {
            for p2 in 0..3 {
                if p0 != p1 && p1 != p2 && p0 != p2 {
                    assert_icon_order(&[triple[p0], triple[p1], triple[p2]]);
                }
            }
        }
    }
    let four = [kinds[0], kinds[2], kinds[5], kinds[7]];
    for perm in [[0, 1, 2, 3], [3, 2, 1, 0], [1, 3, 0, 2], [2, 0, 3, 1], [0, 3, 1, 2], [2, 1, 3, 0]] {
        assert_icon_order(&perm.map(|i| four[i]));
    }
}


/// Every pair on a finite width/height/depth lattice, in both directory orders, follows the
/// measured PNG/BMP ordering exactly. Whenever that order puts a wider BMP before the PNG, the
/// PNG frame's size and format remain available but CopyPixels is INSUFFICIENT_BUFFER.
#[test]
fn ico_png_bmp_pair_order_and_starvation_are_exact() {
    for bpp in [1u32, 4, 8, 16, 24, 32] {
        for bw in 1..=4u32 {
            for bh in 1..=4u32 {
                for pw in 1..=4u32 {
                    for ph in 1..=4u32 {
                        let bmp = IcoKind { png: false, w: bw, h: bh, bpp };
                        let png = IcoKind { png: true, w: pw, h: ph, bpp: 32 };
                        for reverse in [false, true] {
                            let kinds = if reverse { vec![png, bmp] } else { vec![bmp, png] };
                            let d = wi::decode(&icon_for_kinds(&kinds)).unwrap().unwrap();
                            assert_eq!(d.frames.len(), 2);
                            let want_order = reference_ico_order(&kinds);
                            let mut wider_before = 0;
                            for (pos, frame) in d.frames.iter().enumerate() {
                                let k = kinds[want_order[pos]];
                                match frame.clone().unwrap() {
                                    wi::Frame::Pixels(img) => {
                                        assert!(!(k.png && wider_before > k.w), "png unexpectedly copied {kinds:?}");
                                        if k.png {
                                            assert_eq!(img.get(0, 0)[3], 0, "png identity {kinds:?}");
                                        } else {
                                            assert_eq!(img.get(0, 0)[3], 255, "bmp identity {kinds:?}");
                                        }
                                        assert_eq!((img.w, img.h, img.fmt), (k.w, k.h, "bgra"));
                                    }
                                    wi::Frame::NoPixels(img, hr) => {
                                        assert!(k.png && wider_before > k.w, "unexpected NoPixels {kinds:?}");
                                        assert_eq!(hr, wi::INSUFFICIENT_BUFFER);
                                        assert_eq!((img.w, img.h, img.fmt), (k.w, k.h, "bgra"));
                                    }
                                    _ => panic!("unexpected frame kind"),
                                }
                                wider_before = wider_before.max(k.w);
                            }
                        }
                    }
                }
            }
        }
    }
}


/// Every cut of a one-BMP icon follows the measured boundaries: incomplete magic selects no
/// decoder, a cut count is STREAMREAD, and a cut directory or BMP entry is BADIMAGE until the
/// whole file is present.
#[test]
fn ico_short_bmp_files_follow_exact_cut_boundaries() {
    let entry = ico_bmp_entry(1, 1, 24, &[], &[0, 0, 0, 0], &[0, 0, 0, 0]);
    let full = kikizake::generators::wicimage_ico(&[(1, 1, 32, entry)]);
    for cut in 0..=full.len() {
        let got = wi::decode(&full[..cut]).unwrap();
        if cut == full.len() {
            assert!(got.is_ok(), "full icon failed");
        } else if cut < 4 {
            assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("cut {cut} decoded") }, wi::COMPONENT_NOT_FOUND, "cut {cut}");
        } else if cut < 6 {
            assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("cut {cut} decoded") }, wi::STREAM_READ, "cut {cut}");
        } else {
            assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("cut {cut} decoded") }, wi::BAD_IMAGE, "cut {cut}");
        }
    }
}

/// Every cut inside a PNG icon entry behaves as the same cut of the PNG as a standalone file:
/// where no PNG decoder would know it the icon has no frames and is BADIMAGE; once the cut PNG
/// decodes, the icon has exactly that image as its BGRA frame.
#[test]
fn ico_short_png_entries_match_standalone_png_cuts() {
    let png = kikizake::generators::wicimage_png(1, 1, 8, 6, false, &[], &[0, 1, 2, 3, 4], 1 << 16);
    let full = kikizake::generators::wicimage_ico(&[(1, 1, 32, png)]);
    let entry_start = 6 + 16;
    for cut in entry_start..=full.len() {
        let part = &full[entry_start..cut];
        let icon = wi::decode(&full[..cut]).unwrap();
        let standalone = wi::decode(part).unwrap();
        match standalone {
            Err(_) => {
                assert_eq!(match icon { Err(hr) => hr, Ok(_) => panic!("cut {cut} decoded") }, wi::BAD_IMAGE, "cut {cut}");
            }
            Ok(expected) => {
                let d = match icon { Ok(d) => d, Err(hr) => panic!("cut {cut}: {hr:x}") };
                assert_eq!(d.frames.len(), 1, "cut {cut}");
                let got = d.frames[0].clone().unwrap().pixels().unwrap();
                let want = expected.frames[0].clone().unwrap().pixels().unwrap();
                assert_eq!((got.w, got.h, got.fmt, got.px), (want.w, want.h, "bgra", want.px), "cut {cut}");
            }
        }
    }
}


fn reference_encode_bmp(i: &Img) -> Vec<u8> {
    let bpp = wi::bits_of(i.fmt);
    let st = (i.w * bpp).div_ceil(32) * 4;
    let mut px = vec![0u8; st as usize * i.h as usize];
    for y in 0..i.h as usize {
        let src = &i.px[y * i.stride()..(y + 1) * i.stride()];
        let d = (i.h as usize - 1 - y) * st as usize;
        px[d..d + src.len()].copy_from_slice(src);
        if i.fmt == "rgba64fixed" {
            for p in px[d..d + src.len()].chunks_exact_mut(8) {
                p.swap(0, 4);
                p.swap(1, 5);
            }
        }
    }
    let pal = i.pal.clone().unwrap_or_default();
    let masks = i.fmt == "bgr565";
    let off = 14 + 40 + if masks { 12 } else { 0 } + 4 * pal.len();
    let mut v = Vec::new();
    let le32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    let le16 = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());
    v.extend_from_slice(b"BM");
    le32(&mut v, (off + px.len()) as u32);
    le32(&mut v, 0);
    le32(&mut v, off as u32);
    le32(&mut v, 40);
    le32(&mut v, i.w);
    le32(&mut v, i.h);
    le16(&mut v, 1);
    le16(&mut v, bpp as u16);
    le32(&mut v, if masks { 3 } else { 0 });
    le32(&mut v, 0);
    let ppm = (i.dpi.0 / 0.0254 + 0.5) as u32;
    le32(&mut v, ppm);
    le32(&mut v, ppm);
    le32(&mut v, pal.len() as u32);
    le32(&mut v, pal.len() as u32);
    if masks {
        for m in [0xf800, 0x07e0, 0x001f] {
            le32(&mut v, m);
        }
    }
    for c in pal {
        v.extend_from_slice(&c.to_le_bytes());
    }
    v.extend_from_slice(&px);
    v
}

/// BMP encoding is byte-exact against an independent file writer over every encoder-native
/// format on a finite small-image lattice: bottom-up rows padded to four bytes, bitfield masks,
/// palette entries with alpha bytes, zero biSizeImage, and resolution conversion.
#[test]
fn encoder_bmp_files_are_byte_exact() {
    for f in ["idx1", "idx4", "idx8", "bgr555", "bgr565", "bgr24", "bgr32", "bgra", "pbgra", "rgba64fixed"] {
        for w in 1..=5u32 {
            for h in 1..=3u32 {
                for seed in 0..3u32 {
                    let mut src = if f == "rgba64fixed" { wi::wic_convert(&img("rgba64", w, h, seed + 500), f).unwrap() } else { img(f, w, h, seed + 500) };
                    src.dpi = (96.0 + seed as f64, 96.0 + seed as f64);
                    assert_eq!(wi::encode_bmp(&src).unwrap(), reference_encode_bmp(&src), "{f} {w}x{h} seed {seed}");
                }
            }
        }
    }
}


fn reference_gif_lzw(min: u32, px: &[u8]) -> Vec<u8> {
    let clear = 1u32 << min;
    let end = clear + 1;
    let mut out = Vec::new();
    let (mut acc, mut nbits) = (0u64, 0u32);
    macro_rules! emit {
        ($code:expr, $size:expr) => {{
            acc |= u64::from($code) << nbits;
            nbits += $size;
            while nbits >= 8 {
                out.push(acc as u8);
                acc >>= 8;
                nbits -= 8;
            }
        }};
    }
    let mut table = std::collections::HashMap::new();
    let mut width = min + 1;
    let mut next = clear + 2;
    emit!(clear, width);
    let mut cur: Option<u32> = None;
    for &p in px {
        if cur.is_none() {
            cur = Some(p as u32);
            continue;
        }
        let c = cur.unwrap();
        if let Some(&n) = table.get(&(c, p)) {
            cur = Some(n);
            continue;
        }
        emit!(c, width);
        if next < 4096 {
            table.insert((c, p), next);
            next += 1;
            if next > 1 << width && width < 12 {
                width += 1;
            }
        } else {
            emit!(clear, width);
            table.clear();
            width = min + 1;
            next = clear + 2;
        }
        cur = Some(p as u32);
    }
    if let Some(c) = cur {
        emit!(c, width);
    }
    emit!(end, width);
    if nbits != 0 {
        out.push(acc as u8);
    }
    out
}

fn reference_encode_gif(i: &Img) -> Vec<u8> {
    let pal = i.pal.as_ref().unwrap();
    let bits = (2..=8u32).find(|&b| 1usize << b >= pal.len()).unwrap();
    let mut v = b"GIF89a".to_vec();
    v.extend_from_slice(&(i.w as u16).to_le_bytes());
    v.extend_from_slice(&(i.h as u16).to_le_bytes());
    v.extend_from_slice(&[0x70, 0, 0]);
    if let Some(t) = pal.iter().position(|&c| c >> 24 == 0) {
        v.extend_from_slice(&[0x21, 0xf9, 4, 1, 0, 0, t as u8, 0]);
    }
    v.extend_from_slice(&[0x2c, 0, 0, 0, 0]);
    v.extend_from_slice(&(i.w as u16).to_le_bytes());
    v.extend_from_slice(&(i.h as u16).to_le_bytes());
    v.push(0x80 | (bits - 1) as u8);
    for k in 0..1usize << bits {
        let c = pal.get(k).copied().unwrap_or(0);
        v.extend_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8]);
    }
    v.push(bits as u8);
    let mask = ((1u32 << bits) - 1) as u8;
    let mut px = Vec::new();
    for y in 0..i.h as usize {
        px.extend(i.px[y * i.stride()..y * i.stride() + i.w as usize].iter().map(|&p| p & mask));
    }
    for chunk in reference_gif_lzw(bits, &px).chunks(255) {
        v.push(chunk.len() as u8);
        v.extend_from_slice(chunk);
    }
    v.extend_from_slice(&[0, 0x3b]);
    v
}

/// GIF encoding is byte-exact against an independent writer: GIF89a without a global table,
/// optional transparent-index control extension, power-of-two local table with zero padding,
/// masked indices, LZW code growth/clear/end codes, 255-byte sub-blocks and trailer. Palette
/// sizes exercise every minimum code width and a long case exercises table clearing.
#[test]
fn encoder_gif_files_are_byte_exact() {
    for colors in [2usize, 3, 4, 5, 16, 17, 255, 256] {
        for transparent in [false, true] {
            let (w, h) = (9u32, 4u32);
            let mut src = Img::new(w, h, "idx8");
            let mut pal: Vec<u32> = (0..colors).map(|i| 0xff00_0000 | (i as u32 * 37 % 256) << 16 | (i as u32 * 71 % 256) << 8 | (i as u32 * 113 % 256)).collect();
            if transparent {
                pal[1] = 0;
            }
            src.pal = Some(pal);
            for k in 0..src.px.len() {
                src.px[k] = (k * 11 + colors) as u8;
            }
            assert_eq!(wi::encode_gif(&src).unwrap(), reference_encode_gif(&src), "colors {colors} transparent {transparent}");
        }
    }
    let (w, h) = (100u32, 100u32);
    let mut src = Img::new(w, h, "idx8");
    src.pal = Some((0..256).map(|i| 0xff00_0000 | i << 16 | i << 8 | i).collect());
    for k in 0..src.px.len() {
        src.px[k] = (k as u32).wrapping_mul(73).wrapping_add(k as u32 / 7) as u8;
    }
    assert_eq!(wi::encode_gif(&src).unwrap(), reference_encode_gif(&src));
}


fn wicencode_run(text: &str) -> Vec<String> {
    kikizake::model::run("wicencode", &kikizake::case::parse_cases(text)).lines().map(str::to_string).collect()
}

fn pixel_lines(out: &[String]) -> Vec<String> {
    out.iter().filter(|l| l.starts_with("wpixels")).cloned().collect()
}

/// TIFF compression methods 2 and 3 make the frame BlackWhite regardless of the requested
/// source format; neighboring lossless compression values keep their negotiated format.
#[test]
fn encoder_tiff_ccitt_options_force_blackwhite() {
    for method in 0..=7u8 {
        for f in ["gray8", "bgr24", "bgra"] {
            let out = wicencode_run(&format!("case c\nwbits {f} 3 2 19\nwencode tiff TiffCompressionMethod={method}\nend\n"));
            let want = if matches!(method, 2 | 3) { "bw" } else { f };
            assert!(out.iter().any(|l| l == &format!("wencode 00000000 {want} ok")), "method {method} {f}: {out:?}");
        }
    }
}

/// Lossless encoder options change only the container, not the decoded pixels. PNG and TIFF
/// cover their full finite option tables, WMP Lossless keeps every pixel, and BMP's V5 option
/// controls whether 32-bit alpha survives as BGRA or is decoded as BGR.
#[test]
fn encoder_lossless_options_decode_to_the_same_pixels() {
    for (cont, option) in [
        ("png", "InterlaceOption=0"), ("png", "InterlaceOption=1"),
        ("png", "FilterOption=0"), ("png", "FilterOption=1"), ("png", "FilterOption=2"), ("png", "FilterOption=3"), ("png", "FilterOption=4"), ("png", "FilterOption=5"), ("png", "FilterOption=6"),
        ("tiff", "TiffCompressionMethod=0"), ("tiff", "TiffCompressionMethod=1"), ("tiff", "TiffCompressionMethod=4"), ("tiff", "TiffCompressionMethod=5"), ("tiff", "TiffCompressionMethod=6"), ("tiff", "TiffCompressionMethod=7"),
        ("wmp", "Lossless=1"),
    ] {
        let before = wicencode_run("case c\nwbits bgra 5 3 23\nwpixels\nend\n");
        let after = wicencode_run(&format!("case c\nwbits bgra 5 3 23\nwencode {cont} {option}\nwredecode\nwframe 0\nwpixels\nend\n"));
        assert_eq!(pixel_lines(&after), pixel_lines(&before), "{cont} {option}: {after:?}");
    }
    for v5 in [0, 1] {
        let out = wicencode_run(&format!("case c\nwbits bgra 3 2 24\nwencode bmp EnableV5Header32bppBGRA={v5}\nwredecode\nwframe 0\nwinfo\nend\n"));
        let fmt = if v5 == 1 { "bgra" } else { "bgr32" };
        assert!(out.iter().any(|l| l.starts_with(&format!("winfo 00000000 3 2 {fmt} "))), "v5 {v5}: {out:?}");
    }
}


/// PNG and TIFF encoding is lossless for every encoder-native format the bitmap source can
/// directly provide: the decoded frame has the negotiated format and exactly the written index,
/// gray, color or alpha bytes. Both even and odd row widths exercise packing boundaries.
#[test]
fn encoder_png_and_tiff_lossless_roundtrips_are_exact() {
    let png = ["idx1", "idx2", "idx4", "idx8", "bw", "gray2", "gray4", "gray8", "gray16", "bgr24", "bgra", "rgb48", "rgba64"];
    let tiff = ["idx1", "idx4", "idx8", "bw", "gray4", "gray8", "gray16", "bgr24", "bgra", "cmyk", "rgb48", "rgba64"];
    for (cont, formats) in [("png", &png[..]), ("tiff", &tiff[..])] {
        for f in formats {
            for (w, h) in [(1u32, 1u32), (5, 3)] {
                let before = wicencode_run(&format!("case c\nwbits {f} {w} {h} 29\nwpixels\nend\n"));
                let after = wicencode_run(&format!("case c\nwbits {f} {w} {h} 29\nwencode {cont}\nwredecode\nwframe 0\nwinfo\nwpixels\nend\n"));
                assert!(after.iter().any(|l| l.starts_with(&format!("winfo 00000000 {w} {h} {f} "))), "{cont} {f}: {after:?}");
                assert_eq!(pixel_lines(&after), pixel_lines(&before), "{cont} {f} {w}x{h}: {after:?}");
            }
        }
    }
}


/// Decoder edge rules outside the ordinary format tables are exact: a table-less GIF is black
/// and white, unknown PNG filters are none, short TIFF strip-offset lists and impossible BMP or
/// GIF dimensions fail with their measured errors, and a partial PNG row is zero-filled before
/// its filter runs across the whole row.
#[test]
fn decoder_format_edge_rules_are_exact() {
    // A GIF with neither a global nor a local table uses opaque black and white.
    let frame = kikizake::generators::WicGifFrame { x: 0, y: 0, w: 2, h: 1, local: None, transparent: None, interlace: false, idx: vec![0, 1], min: 2 };
    let file = kikizake::generators::wicimage_gif(2, 1, None, 0, &[frame]);
    let img = wi::decode(&file).unwrap().unwrap().frames[0].clone().unwrap().pixels().unwrap();
    assert_eq!(img.pal.as_ref().unwrap(), &[0xff00_0000, 0xffff_ffff]);
    assert_eq!(img.px, vec![0, 1]);

    // PNG filter bytes past 4 are the identity filter.
    for f in [5u8, 6, 255] {
        let file = kikizake::generators::wicimage_png(1, 1, 8, 6, false, &[], &[f, 1, 2, 3, 4], 1 << 16);
        let img = wi::decode(&file).unwrap().unwrap().frames[0].clone().unwrap().pixels().unwrap();
        assert_eq!(img.get(0, 0), [3, 2, 1, 4], "filter {f}");
    }

    // A first TIFF page whose StripOffsets count is short of the strips RowsPerStrip implies is
    // unknown to every decoder.
    let im = kikizake::generators::WicTiffImage { w: 1, h: 2, photometric: 1, bits: 8, samples: 1, extra: None, planar: 1, rps: 1, px: vec![0, 1], map: vec![], res: None, format: 1 };
    let mut file = kikizake::generators::wicimage_tiff(false, &[im]);
    let pat = [0x11, 0x01, 0x04, 0x00, 0x02, 0, 0, 0];
    let at = file.windows(pat.len()).position(|w| w == pat).expect("StripOffsets entry");
    file[at + 4..at + 8].copy_from_slice(&1u32.to_le_bytes());
    let got = wi::decode(&file).unwrap();
    assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("short strip offsets decoded") }, wi::COMPONENT_NOT_FOUND);

    // Impossible BMP dimensions are rejected before pixel data is considered.
    let base = kikizake::generators::wicimage_bmp(40, 1, 1, 24, 0, [0; 4], 0, &[], &[0; 4], false, (0, 0));
    for (w, h) in [(0i32, 1i32), (1, 0), (0x0fff_ffff, 1), (1, 0x2000_0000)] {
        let mut file = base.clone();
        file[18..22].copy_from_slice(&w.to_le_bytes());
        file[22..26].copy_from_slice(&h.to_le_bytes());
        let got = wi::decode(&file).unwrap();
        assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("bmp {w}x{h} decoded") }, wi::UNKNOWN_IMAGE_FORMAT, "bmp {w}x{h}");
    }

    // A first GIF image with zero width or height is ERROR_ARITHMETIC_OVERFLOW.
    for (w, h) in [(0u32, 1u32), (1, 0)] {
        let frame = kikizake::generators::WicGifFrame { x: 0, y: 0, w, h, local: None, transparent: None, interlace: false, idx: vec![], min: 2 };
        let file = kikizake::generators::wicimage_gif(1, 1, Some(&[0, 1]), 0, &[frame]);
        let got = wi::decode(&file).unwrap();
        assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("gif {w}x{h} decoded") }, wi::ARITHMETIC_OVERFLOW, "gif {w}x{h}");
    }

    // A whole-inflating PNG whose final row is partial is zero-filled first; its Sub filter then
    // propagates the preceding reconstructed pixel through the zero-filled tail.
    let file = kikizake::generators::wicimage_png(2, 1, 8, 6, false, &[], &[1, 5, 1, 1, 1], 1 << 16);
    let img = wi::decode(&file).unwrap().unwrap().frames[0].clone().unwrap().pixels().unwrap();
    assert_eq!(img.get(0, 0), [1, 1, 5, 1]);
    assert_eq!(img.get(1, 0), [1, 1, 5, 1]);
}


/// Broken interlaced PNGs keep exactly the measured passes at every cut of the 8x8 pass stream:
/// pass one once whole, passes two through six only once the sixth is whole, and pass seven as
/// far as its bytes reach.
#[test]
fn broken_adam7_png_pass_boundaries_are_exhaustive() {
    let sizes = [2usize, 2, 3, 6, 10, 20, 36];
    for seed in [0u8, 1, 255] {
        let mut all = Vec::new();
        for (k, n) in sizes.iter().enumerate() {
            let cols = [1, 1, 2, 2, 4, 4, 8][k];
            for j in 0..*n {
                all.push(if j % (cols + 1) == 0 { 0 } else { 1 + (seed.wrapping_add(j as u8) % 200) });
            }
        }
        for cut in 0..79usize {
            let f = kikizake::generators::wicimage_png(8, 8, 8, 0, true, &[], &all[..cut], 1 << 16);
            let d = wi::decode(&f).unwrap().unwrap();
            let img = d.frames[0].clone().unwrap().pixels().unwrap();
            let px = |x: usize, y: usize| img.px[y * img.stride() + x] != 0;
            assert_eq!(px(0, 0), cut >= 2, "seed {seed} cut {cut} pass1");
            assert_eq!(px(4, 0), cut >= 43, "seed {seed} cut {cut} pass2");
            assert_eq!(px(2, 0), cut >= 43, "seed {seed} cut {cut} pass3");
            assert_eq!(px(1, 0), cut >= 43, "seed {seed} cut {cut} pass4");
            assert_eq!(px(0, 1), cut >= 45, "seed {seed} cut {cut} pass7");
        }
    }
}

/// A chunky TIFF strip whose byte count is short reads none of the strip: rows inside its first
/// 8192 bytes copy as zero, rows past that boundary make CopyPixels BADIMAGE. The finite table
/// crosses the 8192-row boundary at several row widths.
#[test]
fn broken_tiff_short_strip_row_boundaries_are_exact() {
    for (w, h) in [(1u32, 4u32), (1024, 12), (2048, 6), (4096, 4), (8192, 3)] {
        let px = vec![0xa5u8; w as usize * h as usize];
        let im = kikizake::generators::WicTiffImage { w, h, photometric: 1, bits: 8, samples: 1, extra: None, planar: 1, rps: h, px, map: vec![], res: None, format: 1 };
        let mut file = kikizake::generators::wicimage_tiff(false, &[im]);
        let pat = [0x17, 0x01, 0x04, 0x00, 0x01, 0, 0, 0];
        let at = file.windows(pat.len()).position(|x| x == pat).expect("StripByteCounts entry");
        file[at + 8..at + 12].copy_from_slice(&0u32.to_le_bytes());
        let d = wi::decode(&file).unwrap().unwrap();
        assert_eq!(d.frames.len(), 1);
        match d.frames[0].clone().unwrap() {
            wi::Frame::ShortRows(img, rows, hr) => {
                assert_eq!((img.w, img.h, img.fmt), (w, h, "gray8"));
                assert!(img.px.is_empty());
                assert_eq!(rows, (8192 / w).min(h), "{w}x{h}");
                assert_eq!(hr, wi::BAD_IMAGE);
            }
            _ => panic!("{w}x{h} did not make a short-rows frame"),
        }
    }
}

/// A GIF frame past 2^26 pixels still decodes like any other frame. The compressed stream ends
/// early, so the measured row reader zero-fills the unreached tail; the size itself is exact.
#[test]
fn broken_gif_frame_past_two_to_26_pixels_decodes() {
    let (w, h) = (8192u32, 8193u32);
    assert!(u64::from(w) * u64::from(h) > 1 << 26);
    // Clear, one zero index, end at minimum code size 2: bit-packed codes 4, 0 and 5.
    let mut file = b"GIF89a".to_vec();
    let le16 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&(x as u16).to_le_bytes());
    le16(&mut file, w);
    le16(&mut file, h);
    file.extend_from_slice(&[0xf0, 0, 0, 0, 0, 0, 255, 255, 255]);
    file.push(0x2c);
    le16(&mut file, 0);
    le16(&mut file, 0);
    le16(&mut file, w);
    le16(&mut file, h);
    file.extend_from_slice(&[0, 2, 2, 68, 1, 0, 0x3b]);
    let d = wi::decode(&file).unwrap().unwrap();
    let img = d.frames[0].clone().unwrap().pixels().unwrap();
    assert_eq!((img.w, img.h, img.fmt), (w, h, "idx8"));
    assert_eq!(img.px[0], 0);
    assert_eq!(img.px[(w * h - 1) as usize], 0);
}


fn wicscale_run(text: &str) -> Vec<String> {
    kikizake::model::run("wicscale", &kikizake::case::parse_cases(text)).lines().map(str::to_string).collect()
}

fn pixel_row_hex(out: &[String]) -> Vec<String> {
    let at = out.iter().position(|l| l.starts_with("wpixels")).expect("no wpixels");
    out[at + 1..].iter().take_while(|l| l.chars().all(|c| c.is_ascii_hexdigit())).cloned().collect()
}

fn hex_rows(i: &Img, x: u32, y: u32, w: u32, h: u32) -> Vec<String> {
    let c = wi::clip(i, x, y, w, h);
    let st = c.stride();
    c.px.chunks(st).map(|r| r.iter().map(|b| format!("{b:02x}")).collect()).collect()
}

/// A scaler past 2^22 pixels is not held, yet reading a rectangle computes exactly that
/// rectangle of the whole scaled picture. The implementation-independent check clips a fully
/// materialized whole scale and compares every returned row, across byte and gray formats and
/// nearest/cubic/high-quality cubic filtering.
#[test]
fn big_scaler_rectangles_equal_whole_scale_rectangles() {
    let (dw, dh) = (4096u32, 1025u32);
    assert!(u64::from(dw) * u64::from(dh) > 1 << 22);
    for fmt in ["gray8", "bgr24"] {
        for mode in ["nn", "cubic", "hqcubic"] {
            let src = img(fmt, 5, 4, 37);
            let whole = wi::scale(&src, dw, dh, mode).unwrap();
            for (x, y, w, h) in [(0u32, 0u32, 7u32, 3u32), (101, 200, 13, 5), (dw - 9, dh - 4, 9, 4)] {
                let text = format!("case c\nwbits {fmt} 5 4 37\nwscale {dw} {dh} {mode}\nwpixels {x} {y} {w} {h}\nend\n");
                let out = wicscale_run(&text);
                assert!(out.iter().any(|l| l == &format!("wpixels 00000000 {}", wi::bits_of(whole.fmt))), "{fmt} {mode}: {out:?}");
                assert_eq!(pixel_row_hex(&out), hex_rows(&whole, x, y, w, h), "{fmt} {mode} {x},{y}");
            }
        }
    }
}

/// Executor state for a scaler too large to hold is exact: negative rectangles are E_INVALIDARG
/// rather than the bitmap-copy arithmetic overflow, invalid reads and clips preserve the scaler,
/// clipping a small part materializes just that part, and clipping a still-large part moves the
/// scaler's origin so nested clips address the original scaled picture.
#[test]
fn big_scaler_executor_state_and_clipping_are_exact() {
    let (dw, dh) = (4096u32, 2049u32);
    assert!(u64::from(dw) * u64::from(dh) > 1 << 22);
    let src = img("gray8", 5, 4, 41);
    let whole = wi::scale(&src, dw, dh, "nn").unwrap();

    for rect in ["-1 0 1 1", "0 -1 1 1", "0 0 0 1", "4095 2048 2 2"] {
        let out = wicscale_run(&format!("case c\nwbits gray8 5 4 41\nwscale {dw} {dh} nn\nwpixels {rect}\nend\n"));
        assert!(out.iter().any(|l| l == "wpixels 80070057 8"), "{rect}: {out:?}");
    }

    // An out-of-range read does not lose the scaler: a later valid rectangle is still read.
    let out = wicscale_run(&format!("case c\nwbits gray8 5 4 41\nwscale {dw} {dh} nn\nwpixels 4095 2048 2 2\nwpixels 17 19 5 3\nend\n"));
    let rows: Vec<String> = out.iter().skip_while(|l| *l != "wpixels 80070057 8").skip(1)
        .skip_while(|l| !l.starts_with("wpixels 00000000")).skip(1)
        .take_while(|l| l.chars().all(|c| c.is_ascii_hexdigit())).cloned().collect();
    assert_eq!(rows, hex_rows(&whole, 17, 19, 5, 3), "{out:?}");

    // A small clip becomes a real picture; its full read is the corresponding whole-scale part.
    let out = wicscale_run(&format!("case c\nwbits gray8 5 4 41\nwscale {dw} {dh} nn\nwclip 100 200 13 7\nwpixels\nend\n"));
    assert_eq!(pixel_row_hex(&out), hex_rows(&whole, 100, 200, 13, 7), "{out:?}");

    // A still-large clip stays virtual; an invalid nested clip preserves it, and the final small
    // nested clip is addressed through both offsets in the original scaled picture.
    let (x1, y1) = (100u32, 200u32);
    let (w1, h1) = (4096u32, 1025u32);
    assert!(u64::from(w1) * u64::from(h1) > 1 << 22);
    let out = wicscale_run(&format!(
        "case c\nwbits gray8 5 4 41\nwscale {dw} {dh} nn\nwclip {x1} {y1} {w1} {h1}\nwclip 4095 1024 2 2\nwclip 17 19 5 3\nwpixels\nend\n"));
    assert!(out.iter().any(|l| l == "wclip 80070057"), "{out:?}");
    assert_eq!(pixel_row_hex(&out), hex_rows(&whole, x1 + 17, y1 + 19, 5, 3), "{out:?}");

    // At exactly 2^22 pixels the scaler is materialized rather than virtual.
    let out = wicscale_run("case c\nwbits gray8 5 4 41\nwscale 2048 2048 nn\nwscale 1 1 nn\nwpixels\nend\n");
    assert!(out.iter().any(|l| l == "wscale 00000000"), "{out:?}");
    assert!(out.iter().any(|l| l.starts_with("wpixels 00000000")), "{out:?}");
}


/// Cubic's vertical pass is the measured integer recurrence, not a floating-point filter. With
/// width unchanged the horizontal pass is exact identity, so a one-column image isolates the
/// vertical arithmetic. The tap tables themselves are fixed-point Catmull-Rom tables covered by
/// the general cubic-scale law; here every output height 1..=9 is checked against independent
/// arithmetic over a finite field of extreme and half-scale source columns, including negative
/// weights, signed shifts, flooring and clamping.
#[test]
fn cubic_vertical_pass_uses_the_measured_integer_recurrence() {
    fn reference_column(src: &[u8], d: u32) -> Vec<u8> {
        let n = src.len() as u32;
        let ty = wi::taps("cubic", n, d);
        let mut out = Vec::new();
        for taps in &ty.taps {
            let m = |j: usize| i64::from(src[j]);
            let v: i64 = if kikizake::model::arch() == 32 {
                taps.iter().map(|&(j, wt)| ((wt >> 1) * m(j)) >> 13).sum::<i64>() >> 2
            } else {
                taps.iter().map(|&(j, wt)| wt * m(j)).sum::<i64>().div_euclid(ty.den)
            };
            out.push(v.clamp(0, 255) as u8);
        }
        out
    }

    let levels = [0u8, 1, 64, 128, 192, 254, 255];
    for d in 1..=9u32 {
        for a in levels {
            for b in levels {
                for c in levels {
                    for e in levels {
                        let col = [a, b, c, e];
                        let mut s = Img::new(1, 4, "gray8");
                        s.px.copy_from_slice(&col);
                        let got = wi::scale(&s, 1, d, "cubic").unwrap();
                        assert_eq!(got.px, reference_column(&col, d), "d {d} col {col:?}");
                    }
                }
            }
        }
    }

    // Other input heights exercise the edge-clamped tap positions and non-integer ratios. A
    // deterministic alternating/ramp field hits both signs and both clamping directions.
    for n in [2u32, 3, 5, 6, 8] {
        for d in 1..=12u32 {
            let col: Vec<u8> = (0..n).map(|i| ((i * 73 + n * 19) % 256) as u8 ^ if i % 2 == 0 { 0xff } else { 0 }).collect();
            let mut s = Img::new(1, n, "gray8");
            s.px.copy_from_slice(&col);
            let got = wi::scale(&s, 1, d, "cubic").unwrap();
            assert_eq!(got.px, reference_column(&col, d), "n {n} d {d} col {col:?}");
        }
    }

    // Multi-channel pixels use the same recurrence independently in every channel.
    let mut s = Img::new(1, 4, "bgr24");
    s.px.copy_from_slice(&[0, 255, 128, 255, 0, 64, 1, 254, 192, 128, 127, 1]);
    let got = wi::scale(&s, 1, 7, "cubic").unwrap();
    for k in 0..3 {
        let col: Vec<u8> = (0..4).map(|y| s.px[y * 3 + k]).collect();
        let want = reference_column(&col, 7);
        let gotc: Vec<u8> = (0..7usize).map(|y| got.px[y * 3 + k]).collect();
        assert_eq!(gotc, want, "channel {k}");
    }
}


#[derive(Clone, Copy)]
struct GridBoxRef {
    lo: [usize; 3],
    hi: [usize; 3],
    weight: u32,
    sum: [u32; 3],
}

/// An independently written median-cut reference for the encoder's 5-bit RGB grid. It follows
/// the documented weighted-box recurrence rather than calling the production palette builder:
/// empty cells weigh one, counts saturate, the largest weighted axis is split at its floored
/// weighted mean with the upper half kept in place and the lower half appended, boxes are stably
/// ordered by descending weight, and entry means are widened from 5 bits by (m * 255 + 15) / 31.
fn reference_grid_palette(img: &Img, bits: u32, transparent: bool) -> Vec<u32> {
    fn cell(r: usize, g: usize, b: usize) -> usize {
        (r * 32 + g) * 32 + b
    }
    let mut hist = vec![1u32; 32 * 32 * 32];
    for y in 0..img.h {
        for x in 0..img.w {
            let p = img.get(x, y);
            let c = &mut hist[cell(usize::from(p[2] >> 3), usize::from(p[1] >> 3), usize::from(p[0] >> 3))];
            *c = (*c + 1).min(0x1f_ffff);
        }
    }
    let measure = |lo: [usize; 3], hi: [usize; 3]| {
        let mut weight = 0u32;
        let mut sum = [0u32; 3];
        for r in lo[0]..=hi[0] {
            for g in lo[1]..=hi[1] {
                for b in lo[2]..=hi[2] {
                    let wt = hist[cell(r, g, b)];
                    weight = weight.wrapping_add(wt);
                    for (k, v) in [r, g, b].into_iter().enumerate() {
                        sum[k] = sum[k].wrapping_add((v as u32).wrapping_mul(wt));
                    }
                }
            }
        }
        GridBoxRef { lo, hi, weight, sum }
    };
    let want = (1usize << bits) - usize::from(transparent);
    let mut boxes = vec![measure([0; 3], [31; 3])];
    while boxes.len() < want {
        let mut choice = None;
        for (i, bx) in boxes.iter().enumerate() {
            if bx.weight == 1 {
                continue;
            }
            let span = |k: usize| ((bx.hi[k] - bx.lo[k]) as u32).wrapping_mul(bx.weight);
            let axis = if span(0) >= span(1) && span(0) >= span(2) { 0 } else if span(1) >= span(2) { 1 } else { 2 };
            let key = span(axis);
            if key != 0 && choice.is_none_or(|(_, _, old)| key > old) {
                choice = Some((i, axis, key));
            }
        }
        let Some((i, axis, _)) = choice else { break };
        let bx = boxes[i];
        let mid = (bx.sum[axis] / bx.weight) as usize;
        let mut lower_hi = bx.hi;
        let mut upper_lo = bx.lo;
        lower_hi[axis] = mid;
        upper_lo[axis] = mid + 1;
        boxes[i] = measure(upper_lo, bx.hi);
        boxes.push(measure(bx.lo, lower_hi));
    }
    boxes.sort_by_key(|bx| std::cmp::Reverse(bx.weight));
    let mut out = Vec::new();
    for bx in boxes {
        let level = |k: usize| ((bx.sum[k] / bx.weight * 255 + 15) / 31) as u8;
        out.push(u32::from_be_bytes([0xff, level(0), level(1), level(2)]));
    }
    if transparent {
        out.push(0);
    }
    out
}

fn bgra_columns(colors: &[[u8; 4]], w: u32) -> Img {
    let h = colors.len().div_ceil(w as usize) as u32;
    let mut img = Img::new(w, h, "bgra");
    for (i, c) in colors.iter().enumerate() {
        img.put(i as u32 % w, i as u32 / w, c);
    }
    img
}

fn distinct_rgb(colors: &[[u8; 4]]) -> usize {
    let mut v: Vec<[u8; 3]> = vec![];
    for c in colors {
        let rgb = [c[0], c[1], c[2]];
        if !v.contains(&rgb) {
            v.push(rgb);
        }
    }
    v.len()
}

/// Median-cut palette construction is exact for exact-color and transparent-reserving encodes:
/// exhaustive 2x2 color assignments over four widely separated RGB levels for one- and two-bit
/// palettes, deterministic larger many-color fields for four- and eight-bit palettes, symmetric
/// ties, repeated weighted colors and alpha below 0x80 reserving the final transparent entry.
#[test]
fn encoder_median_cut_grid_palettes_are_exact() {
    let levels = [0u8, 64, 128, 255];
    for bits in [1u32, 2] {
        for a in levels {
            for b in levels {
                for c in levels {
                    for d in levels {
                        let colors = [[b, 0, 0, 255], [0, a, 0, 255], [0, 0, c, 255], [d, a, b, 255]];
                        let src = bgra_columns(&colors, 2);
                        if distinct_rgb(&colors) <= 1usize << bits {
                            continue;
                        }
                        let got = wi::encode_source(&src, if bits == 1 { "idx1" } else { "idx2" }).unwrap().pal.unwrap();
                        assert_eq!(got, reference_grid_palette(&src, bits, false), "bits {bits} {colors:?}");
                    }
                }
            }
        }
    }

    for bits in [4u32, 8] {
        let side = 1usize << bits / 2 + 1;
        let colors: Vec<[u8; 4]> = (0..side * side).map(|i| {
            let x = i % side;
            let y = i / side;
            [((x * 73 + y * 19) % 256) as u8, ((x * 11 + y * 97) % 256) as u8, ((x * 41 + y * 7) % 256) as u8, 255]
        }).collect();
        let src = bgra_columns(&colors, side as u32);
        let got = wi::encode_source(&src, if bits == 4 { "idx4" } else { "idx8" }).unwrap().pal.unwrap();
        assert_eq!(got, reference_grid_palette(&src, bits, false), "bits {bits}");
    }

    // Symmetric fields exercise red-before-green-before-blue axis ties and stable equal-weight
    // box ordering; repeated pixels exercise count weighting.
    let tie_colors = [
        [255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [255, 255, 255, 255],
        [255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [255, 255, 255, 255],
        [128, 0, 0, 255], [0, 128, 0, 255], [0, 0, 128, 255], [128, 128, 128, 255],
    ];
    let src = bgra_columns(&tie_colors, 4);
    for bits in [1u32, 2, 4] {
        if distinct_rgb(&tie_colors) <= 1usize << bits {
            continue;
        }
        let fmt = match bits { 1 => "idx1", 2 => "idx2", _ => "idx4" };
        let got = wi::encode_source(&src, fmt).unwrap().pal.unwrap();
        assert_eq!(got, reference_grid_palette(&src, bits, false), "tie bits {bits}");
    }
}

/// When any pixel is transparent the median cut reserves one palette entry: it builds one fewer
/// color box and appends the transparent entry last. This is exact for the same exhaustive small
/// assignments, now with the first pixel clear, and for larger deterministic fields.
#[test]
fn encoder_transparent_median_cut_grid_palettes_are_exact() {
    let levels = [0u8, 128, 255];
    for bits in [1u32, 2] {
        for a in levels {
            for b in levels {
                for c in levels {
                    let colors = [[b, 0, 0, 0], [0, a, 0, 255], [0, 0, c, 255], [c, a, b, 255]];
                    let src = bgra_columns(&colors, 2);
                    if distinct_rgb(&colors) + 1 <= 1usize << bits {
                        continue;
                    }
                    let got = wi::encode_source(&src, if bits == 1 { "idx1" } else { "idx2" }).unwrap().pal.unwrap();
                    assert_eq!(got, reference_grid_palette(&src, bits, true), "bits {bits} {colors:?}");
                }
            }
        }
    }
    for bits in [4u32, 8] {
        let colors: Vec<[u8; 4]> = (0..300usize).map(|i| {
            let a = if i == 0 { 0 } else { 255 };
            let (r, g, b) = (((i & 31) << 3) as u8, (((i >> 5) & 31) << 3) as u8, (((i >> 10) & 31) << 3) as u8);
            [b, g, r, a]
        }).collect();
        let src = bgra_columns(&colors, 8);
        let got = wi::encode_source(&src, if bits == 4 { "idx4" } else { "idx8" }).unwrap().pal.unwrap();
        assert_eq!(got, reference_grid_palette(&src, bits, true), "transparent bits {bits}");
    }
}

/// The encoder-option interpretation table is finite and exact: every measured name/value maps
/// to its bag effect, out-of-range integer enumerations keep their distinct HRESULT classes, and
/// every name belonging to one encoder is rejected by every other encoder's property bag.
#[test]
fn encoder_option_interpretation_tables_are_exhaustive() {
    use kikizake::model::jpeg::Chroma;
    use wi::EncodeOption as E;
    for v in ["0", "1"] {
        assert_eq!(wi::option("png", &format!("InterlaceOption={v}")).unwrap(), E::Lossless);
    }
    for v in 0..=6u8 {
        assert_eq!(wi::option("png", &format!("FilterOption={v}")).unwrap(), E::Lossless);
    }
    for v in [0u8, 1, 4, 5, 6, 7] {
        assert_eq!(wi::option("tiff", &format!("TiffCompressionMethod={v}")).unwrap(), E::Lossless);
    }
    for v in [2u8, 3] {
        assert_eq!(wi::option("tiff", &format!("TiffCompressionMethod={v}")).unwrap(), E::BlackWhite);
    }
    for v in 8..=255u8 {
        assert_eq!(wi::option("tiff", &format!("TiffCompressionMethod={v}")).unwrap(), E::OutOfRange);
    }
    for v in 7..=255u8 {
        assert_eq!(wi::option("png", &format!("FilterOption={v}")).unwrap(), E::OutOfRange);
    }
    for v in ["0", "0.5", "1.0"] {
        assert_eq!(wi::option("tiff", &format!("CompressionQuality={v}")).unwrap(), E::Default);
    }
    for (cont, bad) in [("jpeg", "ImageQuality"), ("tiff", "CompressionQuality")] {
        for v in ["-0.1", "1.1"] {
            assert_eq!(wi::option(cont, &format!("{bad}={v}")).unwrap(), E::OutOfRange);
        }
    }
    for v in ["-0.1", "1.1"] {
        assert_eq!(wi::option("wmp", &format!("ImageQuality={v}")).unwrap(), E::InvalidArg);
    }
    for v in [0u8, 1] {
        assert_eq!(wi::option("bmp", &format!("EnableV5Header32bppBGRA={v}")).unwrap(), E::V5Header(v != 0));
    }

    for (text, q) in [("0", 0), ("0.5", 50), ("0.9", 90), ("1", 100)] {
        assert_eq!(wi::option("jpeg", &format!("ImageQuality={text}")).unwrap(), E::JpegQuality(q));
    }
    assert_eq!(wi::option("jpeg", "SuppressApp0=0").unwrap(), E::JpegNoApp0(false));
    for v in ["1", "2", "yes"] {
        assert_eq!(wi::option("jpeg", &format!("SuppressApp0={v}")).unwrap(), E::JpegNoApp0(true), "{v}");
    }
    for (v, c) in [(0, Chroma::H2V2), (1, Chroma::H2V2), (2, Chroma::H2V1), (3, Chroma::Full), (4, Chroma::H1V2)] {
        assert_eq!(wi::option("jpeg", &format!("JpegYCrCbSubsampling={v}")).unwrap(), E::JpegChroma(c));
    }
    for v in 5..=255u8 {
        assert_eq!(wi::option("jpeg", &format!("JpegYCrCbSubsampling={v}")).unwrap(), E::InvalidArg);
    }
    for v in [1u32, 2, 3, 5, 8, 9, 16] {
        assert_eq!(wi::option("jpeg", &format!("BitmapTransform={v}")).unwrap(), E::JpegTransform(v));
    }

    assert_eq!(wi::option("wmp", "Lossless=1").unwrap(), E::WmpLossless);
    assert_eq!(wi::option("wmp", "Lossless=0").unwrap(), E::Default);
    for v in ["1", "1.0"] {
        assert_eq!(wi::option("wmp", &format!("ImageQuality={v}")).unwrap(), E::WmpLossless);
    }
    for v in ["0", "0.5", "0.9"] {
        let q = v.parse::<f32>().unwrap();
        assert_eq!(wi::option("wmp", &format!("ImageQuality={v}")).unwrap(), E::WmpQuality(q.to_bits()));
    }
    for v in [1u32, 2, 8, 9, 16] {
        assert_eq!(wi::option("wmp", &format!("BitmapTransform={v}")).unwrap(), E::WmpTransform(v));
    }
    assert_eq!(wi::option("jpeg", "BitmapTransform=0").unwrap(), E::Default);
    assert_eq!(wi::option("wmp", "BitmapTransform=0").unwrap(), E::Default);
    for name in ["Quality", "AlphaQuality"] {
        for v in [0u8, 1, 255] {
            assert_eq!(wi::option("wmp", &format!("{name}={v}")).unwrap(), E::Default);
        }
    }
    for v in 0..=2u8 {
        assert_eq!(wi::option("wmp", &format!("Overlap={v}")).unwrap(), E::Default);
    }
    for v in [3u8, 4] {
        assert_eq!(wi::option("wmp", &format!("Overlap={v}")).unwrap(), E::WmpHardTiles);
    }
    for v in 5..=255u8 {
        assert_eq!(wi::option("wmp", &format!("Overlap={v}")).unwrap(), E::InvalidArg);
    }
    for v in 0..=3u8 {
        assert_eq!(wi::option("wmp", &format!("Subsampling={v}")).unwrap(), E::Default);
    }
    for v in 4..=255u8 {
        assert_eq!(wi::option("wmp", &format!("Subsampling={v}")).unwrap(), E::InvalidArg);
    }

    let own: &[(&str, &[&str])] = &[
        ("bmp", &["EnableV5Header32bppBGRA"]),
        ("png", &["InterlaceOption", "FilterOption"]),
        ("tiff", &["CompressionQuality", "TiffCompressionMethod"]),
        ("jpeg", &["ImageQuality", "BitmapTransform", "JpegYCrCbSubsampling", "SuppressApp0"]),
        ("wmp", &["ImageQuality", "Lossless", "BitmapTransform", "Quality", "Overlap", "Subsampling", "AlphaQuality"]),
        ("gif", &[]),
        ("dds", &[]),
    ];
    let value = |name: &str| match name {
        "EnableV5Header32bppBGRA" | "InterlaceOption" | "FilterOption" | "TiffCompressionMethod" | "BitmapTransform" | "JpegYCrCbSubsampling" | "SuppressApp0" | "Lossless" | "Quality" | "Overlap" | "Subsampling" | "AlphaQuality" => "1",
        _ => "0.5",
    };
    let names: Vec<&str> = own.iter().flat_map(|(_, ns)| ns.iter().copied()).collect();
    for (cont, mine) in own {
        for name in &names {
            if !mine.contains(name) {
                assert_eq!(wi::option(cont, &format!("{name}={}", value(name))).unwrap(), E::Rejected, "{cont} must reject {name}");
            }
        }
    }
}


fn reference_encode_dds(i: &Img) -> Vec<u8> {
    use kikizake::model::bc;
    assert_eq!(i.fmt, "bgra");
    let (bw, bh) = (i.w.div_ceil(4), i.h.div_ceil(4));
    let mut blocks = Vec::new();
    for by in 0..bh {
        for bx in 0..bw {
            let px: [bc::Px; 16] = std::array::from_fn(|k| {
                let k = k as u32;
                let x = (bx * 4 + k % 4).min(i.w - 1);
                let y = (by * 4 + k / 4).min(i.h - 1);
                let p = i.get(x, y);
                [p[0], p[1], p[2], p[3]]
            });
            blocks.extend_from_slice(&bc::encode_bc3(&px));
        }
    }
    let mut v = Vec::new();
    v.extend_from_slice(b"DDS ");
    for x in [124u32, 0x000a_1007, i.h, i.w, blocks.len() as u32, 1, 1] {
        v.extend_from_slice(&x.to_le_bytes());
    }
    v.resize(v.len() + 44, 0);
    for x in [32u32, 4] {
        v.extend_from_slice(&x.to_le_bytes());
    }
    v.extend_from_slice(b"DXT5");
    v.resize(v.len() + 20, 0);
    v.extend_from_slice(&0x1000u32.to_le_bytes());
    v.resize(128, 0);
    v.extend_from_slice(&blocks);
    v
}

fn hex_bytes(b: &[u8]) -> String {
    b.iter().map(|v| format!("{v:02x}")).collect()
}

/// The DDS encoder emits one BC3/DXT5 surface: the exact 124-byte header fields, zero reserved
/// fields, linear block-byte size, depth and mip count one, DXT5 FourCC, TEXTURE caps, then 4x4
/// blocks in row-major order with edge blocks repeating the picture's last row and column. Every
/// byte is compared for all sizes 1..=9, covering every modulo-4 edge case and multi-block order.
#[test]
fn encoder_dds_files_are_byte_exact_over_small_sizes() {
    for w in 1..=9u32 {
        for h in 1..=9u32 {
            let seed = w * 100 + h;
            let src = img("bgra", w, h, seed);
            let want = reference_encode_dds(&src);
            let out = wicencode_run(&format!("case c\nwbits bgra {w} {h} {seed}\nwencode dds\nwbytes\nend\n"));
            let at = out.iter().position(|l| l == &format!("wbytes {}", want.len())).unwrap_or_else(|| panic!("no wbytes {w}x{h}: {out:?}"));
            assert_eq!(out[at + 1], hex_bytes(&want), "{w}x{h}");
        }
    }
}

/// Options documented as defaults are byte-for-byte inert without UseCodecOptions; JPEG's
/// transform turns the source before coding, while WMP's transform is an orientation the decoder
/// applies after decoding. Repeated writes keep only each name's last value, and a refused write
/// fails the bag immediately.
#[test]
fn encoder_option_effects_defaults_transforms_and_rewrites_are_exact() {
    fn outcome(text: &str) -> Vec<String> {
        wicencode_run(text).into_iter().filter(|l| !l.starts_with("case ") && l != "done").collect()
    }
    fn encoded_case(cont: &str, extra: &str) -> String {
        let fmt = if cont == "jpeg" { "bgr24" } else { "bgra" };
        format!("case c\nwbits {fmt} 5 3 23\nwencode {cont}{extra}\nwbytes\nwredecode\nwframe 0\nwinfo\nwpixels\nend\n")
    }
    for (cont, opts) in [
        ("jpeg", vec![" BitmapTransform=0"]),
        ("tiff", vec![" CompressionQuality=0.5"]),
        ("wmp", vec![" BitmapTransform=0", " Quality=1", " AlphaQuality=1", " Overlap=0", " Overlap=1", " Overlap=2", " Subsampling=0", " Subsampling=1", " Subsampling=2", " Subsampling=3", " Lossless=0"]),
    ] {
        let base = outcome(&encoded_case(cont, ""));
        for opt in opts {
            assert_eq!(outcome(&encoded_case(cont, opt)), base, "{cont}{opt}");
        }
    }

    // WMP Overlap 3 and 4 both set the same hard-tiling bit; the file changes, but identically.
    let base = outcome(&encoded_case("wmp", " ImageQuality=0.5"));
    let hard3 = outcome(&encoded_case("wmp", " ImageQuality=0.5 Overlap=3"));
    let hard4 = outcome(&encoded_case("wmp", " ImageQuality=0.5 Overlap=4"));
    assert_ne!(hard3, base);
    assert_eq!(hard3, hard4);

    // JPEG transforms happen before the lossy coding: exactly the same result as flipping the
    // source first and encoding without the option.
    for t in [1u32, 2, 3, 5, 8, 9, 16] {
        let a = outcome(&format!("case c\nwbits bgr24 5 3 23\nwencode jpeg BitmapTransform={t}\nwredecode\nwframe 0\nwinfo\nwpixels\nend\n"));
        let b = outcome(&format!("case c\nwbits bgr24 5 3 23\nwflip {t}\nwencode jpeg\nwredecode\nwframe 0\nwinfo\nwpixels\nend\n"));
        let b: Vec<String> = b.into_iter().filter(|l| !l.starts_with("wflip")).collect();
        assert_eq!(a, b, "jpeg transform {t}");
    }

    // WMP transforms are file orientation: lossless decoding followed by the same WIC flip is
    // exactly the decoder's oriented result. A wide source avoids the tall-quarter-turn lane.
    for t in [1u32, 2, 8, 9, 16] {
        let a = outcome(&format!("case c\nwbits bgra 5 3 23\nwencode wmp Lossless=1 BitmapTransform={t}\nwredecode\nwframe 0\nwinfo\nwpixels\nend\n"));
        let b = outcome(&format!("case c\nwbits bgra 5 3 23\nwencode wmp Lossless=1\nwredecode\nwframe 0\nwflip {t}\nwinfo\nwpixels\nend\n"));
        let tail = |v: &[String]| v.iter().skip_while(|l| !l.starts_with("winfo")).cloned().collect::<Vec<_>>();
        assert_eq!(tail(&a), tail(&b), "wmp transform {t}");
    }

    // The property bag keeps one entry per name, replacing its value in its first position.
    let bag = match wi::Bag::write("jpeg", &["ImageQuality=1", "BitmapTransform=1", "ImageQuality=0.5"]).unwrap() { Ok(b) => b, Err(_) => panic!("JPEG refused its own options") };
    let got: Vec<_> = bag.last().cloned().collect();
    assert_eq!(got, [(wi::EncodeOption::JpegQuality(50), "ImageQuality=0.5".to_string()), (wi::EncodeOption::JpegTransform(1), "BitmapTransform=1".to_string())]);
    assert!(wi::Bag::write("wmp", &["ImageQuality=0.5", "TiffCompressionMethod=1", "Lossless=1"]).unwrap().is_err());
}

/// A TIFF with its IFD first, then any out-of-line strip arrays, then strip data. The builder
/// is intentionally independent of the generator so truncation tests measure the decoder against
/// the file format rather than against the generator's layout choices.
fn ifd_first_gray_tiff(big: bool, strips: u32) -> Vec<u8> {
    let (w, h) = (5u32, 4u32);
    let rps = h / strips;
    let row = w as usize;
    let count = rps as usize * row;
    let entries = 10usize;
    let ifd_end = 8 + 2 + entries * 12 + 4;
    let mut at = ifd_end;
    let arrays = strips > 1;
    let offs_at = at;
    if arrays {
        at += 4 * strips as usize * 2;
    }
    let mut strip_at = Vec::new();
    for _ in 0..strips {
        if at % 2 != 0 {
            at += 1;
        }
        strip_at.push(at as u32);
        at += count;
    }

    let mut v = if big { b"MM\0\x2a".to_vec() } else { b"II\x2a\0".to_vec() };
    let w16 = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&if big { x.to_be_bytes() } else { x.to_le_bytes() });
    let w32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&if big { x.to_be_bytes() } else { x.to_le_bytes() });
    w32(&mut v, 8);
    w16(&mut v, entries as u16);
    let entry = |v: &mut Vec<u8>, tag: u16, ty: u16, n: u32, vals: &[u32]| {
        w16(v, tag);
        w16(v, ty);
        w32(v, n);
        if n == 1 {
            if ty == 3 {
                w16(v, vals[0] as u16);
                w16(v, 0);
            } else {
                w32(v, vals[0]);
            }
        } else {
            w32(v, if tag == 273 { offs_at as u32 } else { (offs_at + 4 * strips as usize) as u32 });
        }
    };
    entry(&mut v, 256, 4, 1, &[w]);
    entry(&mut v, 257, 4, 1, &[h]);
    entry(&mut v, 258, 3, 1, &[8]);
    entry(&mut v, 259, 3, 1, &[1]);
    entry(&mut v, 262, 3, 1, &[1]);
    entry(&mut v, 273, 4, strips, &strip_at);
    entry(&mut v, 277, 3, 1, &[1]);
    entry(&mut v, 278, 4, 1, &[rps]);
    entry(&mut v, 279, 4, strips, &vec![count as u32; strips as usize]);
    entry(&mut v, 284, 3, 1, &[1]);
    w32(&mut v, 0);
    if arrays {
        for &o in &strip_at {
            w32(&mut v, o);
        }
        for _ in 0..strips {
            w32(&mut v, count as u32);
        }
    }
    for s in 0..strips {
        if v.len() % 2 != 0 {
            v.push(0);
        }
        assert_eq!(v.len(), strip_at[s as usize] as usize);
        for i in 0..count {
            v.push((s as usize * count + i + 1) as u8);
        }
    }
    v
}

/// TIFF truncation is exact at every byte length in both endiannesses. Cutting inside the
/// header, IFD count or any 12-byte entry makes the file unknown. An incomplete StripOffsets
/// value is also fatal, while an incomplete StripByteCounts value is treated as absent: the
/// frame keeps size and format but CopyPixels is BADIMAGE. A strip starting exactly at or past
/// the cut is gone; a strip cut part-way contributes zero bytes. Only when no later strip is
/// missing can those zero-filled partial strips copy successfully.
#[test]
fn tiff_truncation_boundaries_are_exhaustive() {
    for big in [false, true] {
        // One strip keeps strip offset/count inline, so the cuts inside the next-IFD offset are
        // reachable and terminate the page list normally.
        let one = ifd_first_gray_tiff(big, 1);
        let entries_end = 8 + 2 + 10 * 12;
        let next_end = entries_end + 4;
        for cut in 0..=one.len() {
            let got = wi::decode(&one[..cut]).unwrap();
            if cut < entries_end {
                assert!(matches!(got, Err(hr) if hr == wi::COMPONENT_NOT_FOUND), "one cut {cut}");
                continue;
            }
            let d = match got { Ok(d) => d, Err(hr) => panic!("one cut {cut} open {hr:08x}") };
            assert_eq!(d.frames.len(), 1, "one cut {cut}");
            let frame = d.frames[0].clone().unwrap();
            let data_at = next_end;
            if cut <= data_at {
                match frame {
                    wi::Frame::NoPixels(img, hr) => {
                        assert_eq!((img.w, img.h, img.fmt, hr), (5, 4, "gray8", wi::BAD_IMAGE), "one cut {cut}");
                    }
                    _ => panic!("one cut {cut} unexpectedly copied"),
                }
            } else {
                match frame {
                    wi::Frame::Pixels(img) => {
                        let want = if cut == one.len() { (1..=20u8).collect::<Vec<_>>() } else { vec![0u8; 20] };
                        assert_eq!(img.px, want, "one cut {cut}");
                    }
                    _ => panic!("one cut {cut} unexpectedly failed"),
                }
            }
            if cut >= next_end && cut < one.len() {
                // After the next offset, only pixel-data truncation remains.
                assert!(cut >= next_end);
            }
        }

        // Two strips put both arrays out of line and distinguish a missing later strip from a
        // partial final strip.
        let two = ifd_first_gray_tiff(big, 2);
        let entries_end = 8 + 2 + 10 * 12;
        let arrays_at = entries_end + 4;
        let counts_at = arrays_at + 8;
        let data0_at = counts_at + 8;
        let data1_at = data0_at + 10;
        assert_eq!(two.len(), data1_at + 10);
        for cut in 0..=two.len() {
            let got = wi::decode(&two[..cut]).unwrap();
            if cut < counts_at {
                assert!(matches!(got, Err(hr) if hr == wi::COMPONENT_NOT_FOUND), "two cut {cut}");
                continue;
            }
            let d = match got { Ok(d) => d, Err(hr) => panic!("two cut {cut} open {hr:08x}") };
            let frame = d.frames[0].clone().unwrap();
            let missing_counts = cut < data0_at;
            let missing_later_strip = cut <= data1_at;
            if missing_counts || missing_later_strip {
                match frame {
                    wi::Frame::NoPixels(img, hr) => {
                        assert_eq!((img.w, img.h, img.fmt, hr), (5, 4, "gray8", wi::BAD_IMAGE), "two cut {cut}");
                    }
                    _ => panic!("two cut {cut} unexpectedly copied"),
                }
            } else {
                match frame {
                    wi::Frame::Pixels(img) => {
                        let mut want = vec![0u8; 20];
                        want[..10].copy_from_slice(&two[data0_at..data0_at + 10]);
                        if cut == two.len() {
                            want[10..].copy_from_slice(&two[data1_at..data1_at + 10]);
                        }
                        assert_eq!(img.px, want, "two cut {cut}");
                    }
                    _ => panic!("two cut {cut} unexpectedly failed"),
                }
            }
        }
    }
}

/// The generator's usual IFD-last layout is exhaustive too: every cut before the complete IFD
/// is unknown, while the complete file decodes normally. This pins the interaction between
/// truncation and IFD placement rather than only the hand-built IFD-first layout.
#[test]
fn tiff_ifd_last_truncation_is_exhaustive() {
    let im = kikizake::generators::WicTiffImage { w: 5, h: 4, photometric: 1, bits: 8, samples: 1, extra: None, planar: 1, rps: 2, px: (1..=20u8).collect(), map: vec![], res: None, format: 1 };
    for big in [false, true] {
        let file = kikizake::generators::wicimage_tiff(big, &[im.clone()]);
        let ifd = if big { u32::from_be_bytes([file[4], file[5], file[6], file[7]]) } else { u32::from_le_bytes([file[4], file[5], file[6], file[7]]) } as usize;
        let entries_end = ifd + 2 + 12 * u16::from(if big { u16::from_be_bytes([file[ifd], file[ifd + 1]]) } else { u16::from_le_bytes([file[ifd], file[ifd + 1]]) }) as usize;
        for cut in 0..=file.len() {
            let got = wi::decode(&file[..cut]).unwrap();
            if cut < entries_end {
                assert!(matches!(got, Err(hr) if hr == wi::COMPONENT_NOT_FOUND), "big {big} cut {cut}");
            } else {
                let d = match got { Ok(d) => d, Err(hr) => panic!("big {big} cut {cut} open {hr:08x}") };
                assert_eq!(d.frames.len(), 1);
                assert!(matches!(d.frames[0], Ok(wi::Frame::Pixels(_))), "big {big} cut {cut}");
            }
        }
    }
}

/// Independent implementation of the documented 16-bit HighQualityCubic tap recurrence. The
/// operation ordering is part of the law because every rounding is an f32 rounding.
fn reference_hq_weight(d: f32, ir: f32) -> f32 {
    if d == 0.0 {
        return 1.0;
    }
    let t = d.abs() * ir;
    if t >= 2.0 {
        0.0
    } else if t < 1.0 {
        ((1.5f32 * t - 2.5f32) * t) * t + 1.0f32
    } else {
        ((-0.5f32 * t + 2.5f32) * t - 4.0f32) * t + 2.0f32
    }
}

fn reference_hq_taps(n: u32, d: u32) -> Vec<wi::HqTaps> {
    let s = n as f32 / d as f32;
    let r = s.max(1.0);
    let ir = 1.0f32 / r;
    let r2 = r + r;
    let tun = if n < d { 6usize } else { ((s + s) + (s + s)).ceil() as usize + 1 };
    let slots = tun.min(n as usize);
    let ni = n as i64;
    (0..d).map(|i| {
        let center = (i as f32 + 0.5f32) * s;
        let first = (center - r2).floor() as i64;
        let start = if first < 0 { 0 } else if first + slots as i64 > ni { ni - slots as i64 } else { first };
        let mut w = vec![0.0f32; slots];
        let mut sum = 0.0f32;
        let fb = first as f32 + 0.5f32;
        for k in 0..tun {
            let wt = reference_hq_weight((k as f32 + fb) - center, ir);
            let slot = ((first + k as i64).clamp(0, ni - 1) - start).clamp(0, slots as i64 - 1) as usize;
            w[slot] += wt;
            sum += wt;
        }
        if sum > 0.0 {
            for v in &mut w {
                *v /= sum;
            }
        }
        wi::HqTaps { start: start as usize, w }
    }).collect()
}

/// Independent two-pass f32 reference for HighQualityCubic over integer channels. It preserves
/// the measured horizontal lane ordering for a one-channel row of five or more slots, vertical
/// slot order with zero weights skipped, and final truncating clamp.
fn reference_hq_integer_scale(s: &Img, w: u32, h: u32) -> Img {
    let wide = matches!(s.fmt, "gray16" | "rgb48" | "rgba64");
    let bytes = if wide { 2 } else { 1 };
    let channels = wi::bits_of(s.fmt) as usize / (8 * bytes);
    let sample = |x: usize, y: usize, k: usize| {
        if wide {
            let i = y * s.stride() + (x * channels + k) * 2;
            f32::from(u16::from_le_bytes([s.px[i], s.px[i + 1]]))
        } else {
            f32::from(s.px[y * s.stride() + x * channels + k])
        }
    };
    let tx = reference_hq_taps(s.w, w);
    let ty = reference_hq_taps(s.h, h);
    let ow = w as usize;
    let mut mid = vec![0.0f32; ow * s.h as usize * channels];
    for y in 0..s.h as usize {
        for (x, t) in tx.iter().enumerate() {
            for k in 0..channels {
                let v = |m: usize| t.w[m] * sample(t.start + m, y, k);
                let n = t.w.len();
                mid[(y * ow + x) * channels + k] = if channels == 1 && n >= 5 {
                    let mut lane = [v(0), v(1), v(2), v(3)];
                    let whole = n / 4 * 4;
                    for group in (4..whole).step_by(4) {
                        for (j, lane) in lane.iter_mut().enumerate() {
                            *lane += v(group + j);
                        }
                    }
                    let mut at = whole;
                    if n - whole >= 2 {
                        lane[0] += v(at);
                        lane[1] += v(at + 1);
                        at += 2;
                    }
                    if at < n {
                        lane[0] += v(at);
                    }
                    (lane[0] + lane[2]) + (lane[1] + lane[3])
                } else {
                    (1..n).fold(v(0), |acc, m| acc + v(m))
                };
            }
        }
    }
    let mut out = Img::new(w, h, s.fmt);
    let ost = out.stride();
    for (y, t) in ty.iter().enumerate() {
        for x in 0..ow {
            for k in 0..channels {
                let sum = t.w.iter().enumerate().filter(|(_, wt)| **wt != 0.0).fold(0.0f32, |acc, (m, wt)| {
                    acc + *wt * mid[((t.start + m) * ow + x) * channels + k]
                });
                if wide {
                    let q = if sum < 0.0 { 0 } else if sum >= 65535.0 { u16::MAX } else { (sum + 0.5f32) as u16 };
                    let at = y * ost + (x * channels + k) * 2;
                    out.px[at..at + 2].copy_from_slice(&q.to_le_bytes());
                } else {
                    let q = if sum < 0.0 { 0 } else if sum >= 255.0 { u8::MAX } else { (sum + 0.5f32) as u8 };
                    out.px[y * ost + x * channels + k] = q;
                }
            }
        }
    }
    out
}

/// HighQualityCubic tap generation is exact over a finite lattice crossing upscale, downscale,
/// edge-clamped windows and the six-tap upscale rule.
#[test]
fn hq16_tap_tables_are_exhaustive_on_small_lattices() {
    for n in 1..=16u32 {
        for d in 1..=20u32 {
            assert_eq!(wi::hq_taps32(n, d), reference_hq_taps(n, d), "{n} -> {d}");
        }
    }
}

/// The 16-bit HighQualityCubic filter is exact in f32 operation order. The matrix includes
/// one-channel rows of five or more slots (the lane-summed SSE order), multi-channel rows that
/// sum in slot order, shrinking and enlargement, zero weights, negative lobes and clamping.
#[test]
fn hq16_scaling_matches_the_independent_f32_recurrence() {
    for fmt in ["gray16", "rgb48"] {
        for sw in 1..=6u32 {
            for sh in 1..=5u32 {
                let src = img(fmt, sw, sh, sw * 100 + sh);
                for dw in [1u32, 2, 3, 5, 7, 11] {
                    for dh in [1u32, 2, 3, 5, 7, 11] {
                        let got = wi::scale(&src, dw, dh, "hqcubic").unwrap();
                        let want = reference_hq_integer_scale(&src, dw, dh);
                        assert_eq!(got.px, want.px, "{fmt} {sw}x{sh} -> {dw}x{dh}");
                    }
                }
            }
        }
    }

    // Extreme 16-bit levels exercise both signs of the Catmull-Rom lobes and both clamps.
    for vals in [
        vec![0u16, 65535, 0, 65535],
        vec![65535, 0, 65535, 0],
        vec![1, 32768, 65534, 2],
    ] {
        let mut src = Img::new(vals.len() as u32, 1, "gray16");
        for (x, v) in vals.iter().enumerate() {
            src.px[x * 2..x * 2 + 2].copy_from_slice(&v.to_le_bytes());
        }
        for dw in 1..=9u32 {
            assert_eq!(wi::scale(&src, dw, 1, "hqcubic").unwrap().px, reference_hq_integer_scale(&src, dw, 1).px, "extreme {vals:?} -> {dw}");
        }
    }
}


/// Full HighQualityCubic scaling composes the measured format negotiation, optional straight-to-
/// premultiplied-alpha conversion, the independently written f32 filter recurrence above, and
/// the measured conversion back. For 64bppRGBA the alpha multiplication and division are written
/// independently here because their bit exactness is part of the scaling law.
fn reference_hqcubic_scale(src: &Img, w: u32, h: u32) -> Img {
    if src.fmt == "rgba64" {
        let mut pre = src.clone();
        for px in pre.px.chunks_exact_mut(8) {
            let a = u32::from(u16::from_le_bytes([px[6], px[7]]));
            for k in 0..3 {
                let c = u32::from(u16::from_le_bytes([px[2 * k], px[2 * k + 1]]));
                let v = ((c * a) >> 16) as u16;
                px[2 * k..2 * k + 2].copy_from_slice(&v.to_le_bytes());
            }
        }
        let mut filtered = reference_hq_integer_scale(&pre, w, h);
        for px in filtered.px.chunks_exact_mut(8) {
            let a = u32::from(u16::from_le_bytes([px[6], px[7]]));
            for k in 0..3 {
                let c = u32::from(u16::from_le_bytes([px[2 * k], px[2 * k + 1]]));
                let v = if a == 0 { 0 } else { u16::try_from(c * 65536 / a).unwrap_or(u16::MAX) };
                px[2 * k..2 * k + 2].copy_from_slice(&v.to_le_bytes());
            }
        }
        return filtered;
    }
    if src.fmt == "rgba" {
        let pre = wi::wic_convert(src, "prgba").unwrap();
        let filtered = reference_hq_integer_scale(&pre, w, h);
        return wi::wic_convert(&filtered, "rgba").unwrap();
    }
    let (work, out) = wi::scale_formats(src.fmt, "hqcubic");
    let pre = wi::wic_convert(src, work).unwrap();
    let filtered = reference_hq_integer_scale(&pre, w, h);
    wi::wic_convert(&filtered, out).unwrap()
}

/// HighQualityCubic's full format matrix is exact. The small lattice crosses nearest, enlarged
/// and shrunken windows in representative byte, alpha and 16-bit formats; custom alpha fields hit
/// zero, one, half and full alpha so both premultiplication and division clamp lanes execute.
#[test]
fn hqcubic_format_matrix_and_alpha_paths_are_exact() {
    for fmt in ["bw", "gray2", "gray4", "gray8", "bgr24", "bgra", "pbgra", "rgba", "alpha8", "gray16", "rgb48", "rgba64"] {
        for (sw, sh) in [(1u32, 1u32), (3, 2), (5, 4)] {
            let src = img(fmt, sw, sh, sw * 31 + sh);
            for (dw, dh) in [(1u32, 1u32), (2, 3), (7, 5)] {
                let got = wi::scale(&src, dw, dh, "hqcubic").unwrap();
                let want = reference_hqcubic_scale(&src, dw, dh);
                assert_eq!(got.fmt, want.fmt, "{fmt} fmt");
                assert_eq!(got.px, want.px, "{fmt} {sw}x{sh} -> {dw}x{dh}");
            }
        }
    }

    let alphas = [0u8, 1, 128, 255];
    let mut rgba = Img::new(4, 1, "rgba");
    for (x, &a) in alphas.iter().enumerate() {
        rgba.put(x as u32, 0, &[255 - a, (x * 70) as u8, (255 - x * 60) as u8, a]);
    }
    for dw in [2u32, 4, 7] {
        assert_eq!(wi::scale(&rgba, dw, 1, "hqcubic").unwrap().px, reference_hqcubic_scale(&rgba, dw, 1).px, "rgba alpha {dw}");
    }

    let alphas16 = [0u16, 1, 32768, 65535];
    let mut rgba64 = Img::new(4, 1, "rgba64");
    for (x, &a) in alphas16.iter().enumerate() {
        let px = [65535 - a, (x as u16) * 16000, 65535 - x as u16 * 15000, a];
        rgba64.put(x as u32, 0, &px.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>());
    }
    for dw in [2u32, 4, 7] {
        assert_eq!(wi::scale(&rgba64, dw, 1, "hqcubic").unwrap().px, reference_hqcubic_scale(&rgba64, dw, 1).px, "rgba64 alpha {dw}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    /// a clipper and CopyPixels of a rectangle show the same pixels, and the whole picture
    /// clipped is the picture
    #[test]
    fn clip_and_copy_agree(fi in 0..FMTS.len(), w in 1u32..12, h in 1u32..8, seed: u32, a: u32, b: u32, c: u32, d: u32) {
        let s = img(FMTS[fi], w, h, seed | 1);
        let (x, y) = (a % w, b % h);
        let (cw, ch) = (1 + c % (w - x), 1 + d % (h - y));
        let cl = wi::clip(&s, x, y, cw, ch);
        let (hr, rows) = wi::copy(&s, Some((x as i64, y as i64, cw as i64, ch as i64)), None);
        prop_assert_eq!(hr, 0);
        let (hr2, rows2) = wi::copy(&cl, None, None);
        prop_assert_eq!(hr2, 0);
        prop_assert_eq!(rows, rows2);
        prop_assert_eq!(pixels(&wi::clip(&s, 0, 0, w, h)), pixels(&s));
        // (a rectangle reaching outside is refused, whatever the format)
        prop_assert_ne!(wi::copy(&s, Some((x as i64, y as i64, (w - x + 1) as i64, ch as i64)), None).0, 0);
    }

    /// a buffer is enough exactly when it holds stride * (height - 1) + one row
    #[test]
    fn copy_buffer_bounds(fi in 0..FMTS.len(), w in 1u32..9, h in 1u32..6, extra in 0i64..9, short in 0i64..2) {
        let s = img(FMTS[fi], w, h, 5);
        let row = wi::stride(FMTS[fi], w) as i64;
        let st = row + extra;
        let need = st * (h as i64 - 1) + row;
        prop_assert_eq!(wi::copy(&s, None, Some((st, need - short))).0 == 0, short == 0);
        prop_assert_ne!(wi::copy(&s, None, Some((row - 1, 1 << 20))).0, 0);
    }

    /// files written by the generators (from the formats' specifications) decode to what was
    /// written: BMP (both row orders), PNG (every filter, Adam7), GIF (LZW, interlace)
    #[test]
    fn bmp_round_trip(w in 1i32..20, h in 1i32..9, bpp_i in 0usize..3, top: bool, seed: u32) {
        let bpp = [8u32, 24, 32][bpp_i];
        let st = (w as u32 * bpp).div_ceil(32) * 4;
        let mut r = kikizake::rng::XorShift32::new(seed);
        let px: Vec<u8> = (0..st * h as u32).map(|_| r.next() as u8).collect();
        let pal: Vec<u32> = if bpp == 8 { (0..256).map(|i| i * 0x010101).collect() } else { vec![] };
        let f = kikizake::generators::wicimage_bmp(40, w, h, bpp, 0, [0; 4], 0, &pal, &px, top, (0, 0));
        let d = wi::decode(&f).unwrap().unwrap();
        let i = d.frames[0].clone().unwrap().pixels().unwrap();
        prop_assert_eq!((i.w, i.h), (w as u32, h as u32));
        let n = i.stride();
        for y in 0..h as usize {
            let sy = if top { y } else { h as usize - 1 - y };
            prop_assert_eq!(&rows_of(&i)[y][..], &px[sy * st as usize..sy * st as usize + n]);
        }
    }

    #[test]
    fn png_round_trip(w in 1u32..14, h in 1u32..10, il: bool, f0 in 0u8..5, f1 in 0u8..5, seed: u32, block in 1usize..90) {
        // 8-bit gray: a sample is a pixel
        let mut r = kikizake::rng::XorShift32::new(seed);
        let pix: Vec<Vec<u8>> = (0..h).map(|_| (0..w).map(|_| r.next() as u8).collect()).collect();
        let mut filtered = Vec::new();
        let passes: Vec<(u32, u32, u32, u32)> = if il { kikizake::generators::WICIMAGE_ADAM7.to_vec() } else { vec![(0, 0, 1, 1)] };
        for (x0, y0, dx, dy) in passes {
            let raw: Vec<Vec<u8>> = (y0..h).step_by(dy as usize).map(|y| (x0..w).step_by(dx as usize).map(|x| pix[y as usize][x as usize]).collect()).filter(|r: &Vec<u8>| !r.is_empty()).collect();
            if raw.is_empty() {
                continue;
            }
            filtered.extend(kikizake::generators::wicimage_png_filter(&raw, 1, &[f0, f1]));
        }
        let f = kikizake::generators::wicimage_png(w, h, 8, 0, il, &[], &filtered, block);
        let i = wi::decode(&f).unwrap().unwrap().frames[0].clone().unwrap().pixels().unwrap();
        prop_assert_eq!(i.fmt, "gray8");
        prop_assert_eq!(rows_of(&i), pix);
    }

    #[test]
    fn gif_round_trip(w in 1u32..40, h in 1u32..20, bits in 1u32..9, il: bool, seed: u32) {
        let mut r = kikizake::rng::XorShift32::new(seed);
        let idx: Vec<u8> = (0..w * h).map(|_| (r.next() % (1 << bits)) as u8).collect();
        let pal: Vec<u32> = (0..1u32 << bits).collect();
        let fr = kikizake::generators::WicGifFrame { x: 0, y: 0, w, h, local: None, transparent: None, interlace: il, idx: idx.clone(), min: bits.max(2) };
        let f = kikizake::generators::wicimage_gif(w, h, Some(&pal), 0, &[fr]);
        let i = wi::decode(&f).unwrap().unwrap().frames[0].clone().unwrap().pixels().unwrap();
        prop_assert_eq!(i.px, idx);
    }

    /// a long run of one index and noise both survive LZW, past the 12-bit table and its clear
    #[test]
    fn lzw_round_trip(n in 1usize..9000, bits in 1u32..9, seed: u32, runs: bool) {
        let mut r = kikizake::rng::XorShift32::new(seed);
        let idx: Vec<u8> = (0..n).map(|i| if runs { ((i / 37) as u32 % (1 << bits)) as u8 } else { (r.next() % (1 << bits)) as u8 }).collect();
        let pal: Vec<u32> = (0..1u32 << bits).collect();
        let fr = kikizake::generators::WicGifFrame { x: 0, y: 0, w: n as u32, h: 1, local: None, transparent: None, interlace: false, idx: idx.clone(), min: bits.max(2) };
        let f = kikizake::generators::wicimage_gif(n as u32, 1, Some(&pal), 0, &[fr]);
        let i = wi::decode(&f).unwrap().unwrap().frames[0].clone().unwrap().pixels().unwrap();
        prop_assert_eq!(i.px, idx);
    }

    /// BC blocks: the endpoints decode to themselves, BC1's index 3 of a 3-color block is
    /// transparent, BC2's alpha is a multiple of 17
    #[test]
    fn bc_blocks(blk in prop::collection::vec(any::<u8>(), 16)) {
        for kind in 1..=3u8 {
            let b = if kind == 1 { &blk[..8] } else { &blk[..] };
            let col = if kind == 1 { b } else { &b[8..] };
            let c0 = u16::from_le_bytes([col[0], col[1]]) as u32;
            let c1 = u16::from_le_bytes([col[2], col[3]]) as u32;
            let idx = u32::from_le_bytes([col[4], col[5], col[6], col[7]]);
            let px = wi::bc_block(kind, b).unwrap();
            for (i, p) in px.iter().enumerate() {
                let k = idx >> (2 * i) & 3;
                let e = if k == 0 { Some(c0) } else if k == 1 { Some(c1) } else { None };
                if let Some(c) = e {
                    prop_assert_eq!(p[2] >> 3, (c >> 11) as u8);
                    prop_assert_eq!(p[1] >> 2, (c >> 5 & 63) as u8);
                    prop_assert_eq!(p[0] >> 3, (c & 31) as u8);
                }
                if kind == 1 && c0 <= c1 && k == 3 {
                    prop_assert_eq!(p[3], 0);
                }
                if kind == 2 {
                    prop_assert_eq!(p[3] % 17, 0);
                }
            }
        }
    }
}

/// exhaustive over every size 1..=24 -> 1..=40: each filter's weights cover each output pixel
/// once (a flat picture stays flat), only source pixels, and the same size is the identity for
/// Linear, Fant and HighQualityCubic (whose centers fall on the source's)
#[test]
fn filter_weights_are_partitions_of_one() {
    for n in 1..=24u32 {
        for d in 1..=40u32 {
            for m in ["linear", "cubic", "fant"] {
                let t = wi::taps(m, n, d);
                assert_eq!(t.taps.len(), d as usize);
                for (i, ws) in t.taps.iter().enumerate() {
                    assert_eq!(ws.iter().map(|w| w.1).sum::<i64>(), t.den, "{m} {n}->{d} at {i}");
                    assert!(ws.iter().all(|w| w.0 < n as usize));
                    // (Linear and Fant only blend: no weight below 0)
                    if m != "cubic" {
                        assert!(ws.iter().all(|w| w.1 >= 0));
                    }
                }
                if n == d && m != "cubic" {
                    for (i, ws) in t.taps.iter().enumerate() {
                        assert!(ws.iter().all(|w| w.1 == 0 || w.0 == i), "{m} {n} at {i}: {ws:?}");
                    }
                }
            }
            let h = wi::hq_taps(n, d);
            for ws in &h {
                assert!((ws.iter().map(|w| w.1).sum::<f64>() - 1.0).abs() < 1e-9);
                assert!(ws.iter().all(|w| w.0 < n as usize));
            }
        }
    }
}

/// Fant's averages over the output pixels' spans together cover the whole row once: the weights
/// of all output pixels sum to d whole pixels, exactly
#[test]
fn fant_spends_every_source_span() {
    for n in 1..=24u32 {
        for d in 1..=40u32 {
            let t = wi::taps("fant", n, d);
            // (all output pixels together are the whole row: the weights sum to d whole pixels)
            let all: i64 = t.taps.iter().flatten().map(|w| w.1).sum();
            assert_eq!(all, d as i64 * t.den);
        }
    }
}


fn reference_lab_srgb(l: u32, a: u32, b: u32) -> [u8; 3] {
    let signed = |v: u32| f64::from(v as u8 as i8);
    let fy = (f64::from(l) * 100.0 / 255.0 + 16.0) / 116.0;
    let fx = fy + signed(a) / 500.0;
    let fz = fy - signed(b) / 200.0;
    let inverse = |t: f64| {
        if t > 6.0 / 29.0 { t * t * t } else { 3.0 * (6.0f64 / 29.0).powi(2) * (t - 4.0 / 29.0) }
    };
    let x = (0.9642 * inverse(fx)).max(0.0);
    let y = inverse(fy).max(0.0);
    let z = (0.8249 * inverse(fz)).max(0.0);
    const MATRIX: [[f64; 3]; 3] = [
        [3.1338561, -1.6168667, -0.4906146],
        [-0.9787684, 1.9161415, 0.0334540],
        [0.0719453, -0.2289914, 1.4052427],
    ];
    MATRIX.map(|m| {
        let linear = (m[0] * x + m[1] * y + m[2] * z).clamp(0.0, 1.0);
        let gamma = if linear <= 0.0031308 { 12.92 * linear } else { 1.055 * linear.powf(1.0 / 2.4) - 0.055 };
        (gamma * 255.0 + 0.5).floor() as u8
    })
}

/// The TIFF CIELab-to-sRGB conversion is exact over its whole finite 8-bit input cube: all
/// 256^3 L/a/b triples agree with the independent D50 Lab -> XYZ -> Bradford-adapted sRGB
/// reference recurrence, including signed a/b bytes, piecewise inverse Lab nonlinearity,
/// clamping, gamma, and rounded byte conversion. A representative TIFF frame confirms that this
/// conversion is the one used for photometric-8 pixels.
#[test]
fn tiff_cielab_conversion_is_exact_for_every_byte_triple() {
    for l in 0..=255u32 {
        for a in 0..=255u32 {
            for b in 0..=255u32 {
                assert_eq!(wi::lab_srgb(l, a, b), reference_lab_srgb(l, a, b), "lab {l} {a} {b}");
            }
        }
    }

    let samples = [(0u8, 0u8, 0u8), (255, 0, 0), (128, 127, 129), (54, 255, 128), (200, 128, 0)];
    let px: Vec<u8> = samples.into_iter().flat_map(|(l, a, b)| [l, a, b]).collect();
    let im = tiff_image(samples.len() as u32, 1, 8, 8, 3, None, 1, px, vec![], None);
    let img = tiff_frames(&[im]).frames[0].clone().unwrap().pixels().unwrap();
    assert_eq!(img.fmt, "bgr24");
    for (x, (l, a, b)) in samples.into_iter().enumerate() {
        let [r, g, blue] = reference_lab_srgb(u32::from(l), u32::from(a), u32::from(b));
        assert_eq!(img.get(x as u32, 0), vec![blue, g, r], "pixel {x}");
    }
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TiffLayoutReference {
    Known(&'static str, bool),
    Refused,
    Unasked,
}

/// Independent transcription of the measured finite TIFF layout table. The bool is whether
/// CopyPixels has pixel data; false is the measured WINCODEC_ERR_BADIMAGE frame.
fn reference_tiff_layout(ph: u32, bits: u32, spp: u32, extra: Option<u32>, sf: u32) -> TiffLayoutReference {
    use TiffLayoutReference::{Known, Refused, Unasked};
    let base = match ph {
        2 | 6 | 8 | 9 | 10 => 3,
        5 => 4,
        _ => 1,
    };
    let asked_ph = matches!(ph, 0..=10 | 32844 | 32845);
    let asked_bits = matches!(bits, 1 | 2 | 4 | 8 | 12 | 16 | 24 | 32 | 64);
    let asked_extra = match extra {
        None => true,
        Some(e) => e <= 2 && spp > base && (matches!(bits, 8 | 16) || bits == 32 && ph == 2 && spp == 4 && sf == 3),
    };
    let asked_sf = sf == 1 || matches!(sf, 2 | 3) && matches!(bits, 16 | 32 | 64) && spp <= base + 1;
    if !asked_ph || !asked_bits || !asked_extra || !asked_sf || spp == 0 || spp > 6 {
        return Unasked;
    }
    if spp == 6 {
        return Refused;
    }
    let one = spp == 1;
    match (ph, bits) {
        (0 | 1, 1) => Known("bw", one),
        (0 | 1, 2 | 4) => Known("gray4", one),
        (0 | 1, 8) => match (spp, extra) {
            (1, _) | (2, Some(0)) => Known("gray8", true),
            (3, Some(0)) => Refused,
            (3, _) => Known("bgr24", true),
            (_, Some(1)) => Known("pbgra", true),
            _ => Known("bgra", true),
        },
        (0 | 1, 12) => Known(if spp == 1 { "gray16" } else { "rgba64" }, spp <= 2),
        (0 | 1, 16) => match (spp, extra) {
            (1, _) | (2, Some(0)) => Known("gray16", true),
            (_, Some(1)) => Known("prgba64", true),
            _ => Known("rgba64", true),
        },
        (0 | 1, 32) => Known(if spp == 1 { "grayfloat" } else { "rgbafloat" }, spp <= 2),
        (2, _) if spp < 3 => Refused,
        (2, 1 | 2 | 4) => Known(if spp == 3 { "bgr24" } else { "bgra" }, spp <= 4),
        (2, 8) => Known(if spp == 3 { "bgr24" } else if extra == Some(1) { "pbgra" } else { "bgra" }, true),
        (2, 12) => Known(if spp == 3 { "rgb48" } else { "rgba64" }, spp <= 4),
        (2, 16) if sf == 2 => Refused,
        (2, 16) => Known(if spp == 3 { "rgb48" } else if extra == Some(1) { "prgba64" } else { "rgba64" }, true),
        (2, 32) => Known(if spp == 3 { "rgb96float" } else { "rgbafloat" }, spp <= 4),
        (3, 1) => Known("idx1", one),
        (3, 2 | 4) => Known("idx4", one),
        (3, 8) => Known("idx8", true),
        (5, 8) if spp >= 4 => Known(if spp == 4 { "cmyk" } else { "cmyka40" }, true),
        (5, 16) if spp >= 4 => Known(if spp == 4 { "cmyk64" } else { "cmyka80" }, true),
        (8, 8) if spp >= 3 => Known("bgr24", true),
        _ => Refused,
    }
}

/// The measured TIFF layout table is exhaustive over its finite asked domain: every photometric,
/// bit depth, sample count, extra-sample tag, and sample-format combination either makes the
/// first page unrecognised with WINCODEC_ERR_COMPONENTNOTFOUND, or produces the independently
/// tabulated format with the correct pixels/no-pixels CopyPixels boundary.
#[test]
fn tiff_layout_table_is_exact_for_the_whole_asked_domain() {
    let photometrics = (0u32..=10).chain([32844, 32845]).collect::<Vec<_>>();
    let mut asked = 0usize;
    for &ph in &photometrics {
        for bits in [1u32, 2, 4, 8, 12, 16, 24, 32, 64] {
            for spp in 1u32..=6 {
                for extra in [None, Some(0), Some(1), Some(2)] {
                    for sf in 1u32..=3 {
                        let want = reference_tiff_layout(ph, bits, spp, extra, sf);
                        if want == TiffLayoutReference::Unasked {
                            continue;
                        }
                        asked += 1;
                        let row = (bits as usize * spp as usize).div_ceil(8);
                        let map = if ph == 3 && bits <= 8 {
                            (0..3usize << bits).map(|i| (i * 257) as u16).collect()
                        } else {
                            vec![]
                        };
                        let mut im = tiff_image(1, 1, ph as u16, bits as u16, spp as u16, extra.map(|v| v as u16), 1, vec![0; row], map, None);
                        im.format = sf as u16;
                        let got = wi::decode(&kikizake::generators::wicimage_tiff(false, &[im])).unwrap();
                        let label = format!("ph {ph} bits {bits} spp {spp} extra {extra:?} sf {sf}");
                        match want {
                            TiffLayoutReference::Refused => {
                                assert_eq!(match got { Err(hr) => hr, Ok(_) => panic!("{label} decoded") }, wi::COMPONENT_NOT_FOUND, "{label}");
                            }
                            TiffLayoutReference::Known(fmt, copies) => {
                                let d = got.unwrap();
                                match (&d.frames[0], copies) {
                                    (Ok(wi::Frame::Pixels(img)), true) => assert_eq!(img.fmt, fmt, "{label}"),
                                    (Ok(wi::Frame::NoPixels(img, hr)), false) => {
                                        assert_eq!((img.fmt, *hr), (fmt, wi::BAD_IMAGE), "{label}");
                                    }
                                    (_, _) => panic!("{label}: wrong frame kind"),
                                }
                            }
                            TiffLayoutReference::Unasked => unreachable!(),
                        }
                    }
                }
            }
        }
    }
    assert!(asked > 1000);
}

proptest! {
    /// any TIFF layout around Windows' table (WICIMAGE.TIFF.OTHER) gets an answer, never a panic
    /// or a missing model; a big-endian file of the same samples (16-bit ones swapped) decodes to
    /// the same frame
    #[test]
    fn tiff_layouts_answer_alike_in_both_orders(ph in prop::sample::select(vec![0u16, 1, 2, 3, 5, 7, 8, 9, 10, 32844, 32845]), bits in prop::sample::select(vec![1u16, 2, 4, 8, 12, 16, 24, 32, 64]), spp in 1u16..=6, ex in prop::option::of(0u16..=2), format in 1u16..=3, seed in any::<u32>()) {
        use kikizake::generators::{wicimage_tiff as tiff, WicTiffImage as TiffImage};
        let (w, h) = (3u32, 2u32);
        let total = ((w * bits as u32 * spp as u32).div_ceil(8) * h) as usize;
        let mut x = seed | 1;
        let px: Vec<u8> = (0..total).map(|_| { x ^= x << 13; x ^= x >> 17; x ^= x << 5; x as u8 }).collect();
        let map = if ph == 3 && bits <= 8 { (0..3usize << bits).map(|i| (i * 977) as u16).collect() } else { vec![] };
        let im = TiffImage { w, h, photometric: ph, bits, samples: spp, extra: ex, planar: 1, rps: h, px: px.clone(), map, res: None, format };
        let le = wi::decode(&tiff(false, &[im.clone()]));
        let swapped = if bits == 16 { px.chunks(2).flat_map(|c| [c[1], c[0]]).collect() } else { px.clone() };
        let be = wi::decode(&tiff(true, &[TiffImage { px: swapped, ..im }]));
        let show = |r: &kikizake::model::Res<Result<wi::Decoded, u32>>| match r {
            Ok(Ok(d)) => d.frames.iter().map(|f| match f {
                Ok(wi::Frame::Pixels(i)) => format!("{} {:?}", i.fmt, i.px),
                Ok(wi::Frame::NoPixels(i, hr)) => format!("{} no pixels {hr:08x}", i.fmt),
                Ok(wi::Frame::NoInfo(hr)) => format!("no info {hr:08x}"),
                Ok(wi::Frame::ShortRows(i, n, hr)) => format!("{} short {n} {hr:08x}", i.fmt),
                Err(e) => format!("{e:?}"),
            }).collect::<Vec<_>>().join("; "),
            Ok(Err(hr)) => format!("{hr:08x}"),
            Err(e) => format!("{e:?}"),
        };
        let (l, b) = (show(&le), show(&be));
        prop_assert!(!l.contains("Unmodeled"), "{}", l);
        if bits == 8 || bits == 16 || bits < 8 {
            prop_assert_eq!(l, b);
        }
    }

    /// CIELab with a = b = 0 is gray, darker to lighter with L, and L = 0 black, L = 255 white
    #[test]
    fn lab_gray_axis_is_gray(l in 0u32..255) {
        let [r, g, b] = wi::lab_srgb(l, 0, 0);
        let [r1, g1, b1] = wi::lab_srgb(l + 1, 0, 0);
        prop_assert!(r.abs_diff(g) <= 1 && g.abs_diff(b) <= 1, "{} {} {}", r, g, b);
        prop_assert!(r1 >= r && g1 >= g && b1 >= b);
        prop_assert_eq!(wi::lab_srgb(0, 0, 0), [0, 0, 0]);
        prop_assert_eq!(wi::lab_srgb(255, 0, 0), [255, 255, 255]);
    }
}

proptest! {
    /// a part of a scaler made alone (as of one too large to hold, WICIMAGE.SCALE.BIG) is that
    /// part of the whole picture, in every mode and format
    #[test]
    fn scaler_parts_are_parts_of_the_whole(w in 1u32..7, h in 1u32..7, dw in 1u32..14, dh in 1u32..14, seed in 0u32..1000, f in 0usize..6, m in 0usize..5, cut in (0u32..14, 0u32..14, 1u32..14, 1u32..14)) {
        let fmt = ["bgr24", "bgra", "gray8", "gray16", "rgba64", "rgb48"][f];
        let mode = ["nn", "linear", "cubic", "fant", "hqcubic"][m];
        let (x, y) = (cut.0 % dw, cut.1 % dh);
        let (cw, ch) = (1 + (cut.2 - 1) % (dw - x), 1 + (cut.3 - 1) % (dh - y));
        let s = img(fmt, w, h, seed);
        let whole = wi::scale(&s, dw, dh, mode).unwrap();
        let part = wi::scale_in(&s, dw, dh, mode, &wi::Win { xs: x..x + cw, ys: y..y + ch }).unwrap();
        prop_assert_eq!(pixels(&part), pixels(&wi::clip(&whole, x, y, cw, ch)));
    }
}

proptest! {
    /// a filter of only nonnegative weights (Linear, Fant) keeps every channel between the
    /// source's least and greatest; every filter keeps a flat picture flat, but Cubic down,
    /// whose four floored products may lose up to a level (MEASURED: Windows' flat columns come
    /// out one lower on x86), never more and never higher
    #[test]
    fn filters_stay_in_range(w in 1u32..7, h in 1u32..7, dw in 1u32..12, dh in 1u32..12, seed in 0u32..1000, flat in 0u8..=255) {
        for m in ["linear", "fant", "cubic", "hqcubic"] {
            let s = img("gray8", w, h, seed);
            let o = wi::scale(&s, dw, dh, m);
            let Ok(o) = o else { continue };
            let lo = *s.px.iter().min().unwrap();
            let hi = *s.px.iter().max().unwrap();
            if m == "linear" || m == "fant" {
                prop_assert!(o.px.iter().all(|&v| lo <= v && v <= hi), "{} {:?}", m, o.px);
            }
            let mut f = s.clone();
            f.px.fill(flat);
            if let Ok(o) = wi::scale(&f, dw, dh, m) {
                let low = if m == "cubic" && dh != h { flat.saturating_sub(1) } else { flat };
                prop_assert!(o.px.iter().all(|&v| low <= v && v <= flat), "{} flat {} {:?}", m, flat, o.px);
            }
        }
    }
}

/// (found by fuzzing) an output compared with itself has no differences, even when a case name
/// repeats after an unmodeled case of that name
#[test]
fn repeated_case_names_compare_with_themselves() {
    let out = "case a\nunmodeled WIC.SCALE\ncase b\nunmodeled WIC.SCALE\ncase a\nvalue\ndone\n";
    let r = kikizake::compare::compare_text(out, out);
    assert!(r.differ.is_empty(), "{:?}", r.differ);
    assert_eq!((r.same, r.unmodeled), (1, 2));
}

/// Every generated case the model leaves unmodeled is listed in tests/wicimage_unmodeled.txt,
/// and nothing else: a change that stops answering a case (a mutant that falls back to
/// Unmodeled) fails here. (Over the cases, not Windows' answers, so goldens arriving do not
/// change it.) KIKIZAKE_BLESS=1 rewrites the list.
#[test]
fn unmodeled_cases_are_the_listed_ones() {
    use kikizake::{case, generators, model};
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut now = Vec::new();
    for s in ["wicpalette", "wicscale", "wictransform", "wiccolor", "wicdecode", "wicencode"] {
        model::set_arch(32);
        let out = model::run(s, &case::parse_cases(&generators::suite(s).unwrap()));
        let mut name = "";
        for l in out.lines() {
            if let Some(n) = l.strip_prefix("case ") {
                name = n;
            } else if l.starts_with("unmodeled") {
                now.push(format!("{s} {name}"));
            }
        }
    }
    now.sort();
    now.dedup();
    let path = root.join("tests/wicimage_unmodeled.txt");
    if std::env::var("KIKIZAKE_BLESS").is_ok() {
        std::fs::write(&path, now.iter().map(|n| format!("{n}\n")).collect::<String>()).unwrap();
        return;
    }
    let listed: Vec<String> = std::fs::read_to_string(&path).unwrap_or_default().lines().filter(|l| !l.is_empty()).map(String::from).collect();
    let new: Vec<&String> = now.iter().filter(|n| !listed.contains(n)).collect();
    let gone: Vec<&String> = listed.iter().filter(|n| !now.contains(n)).collect();
    assert!(new.is_empty() && gone.is_empty(), "unmodeled cases changed (KIKIZAKE_BLESS=1 after settling some):\nnewly unmodeled: {new:?}\nnow modeled: {gone:?}");
}

proptest! {
    /// (found by fuzzing: a depth of 0 read samples of no bytes) any IHDR, any image data: the
    /// PNG decoder answers or says it has no model, it does not panic, and an IHDR the format
    /// does not allow is no PNG to it
    #[test]
    fn png_any_ihdr_never_panics(w in 1u32..6, h in 1u32..4, depth in any::<u8>(), ct in 0u8..9, il in any::<bool>(), data in proptest::collection::vec(any::<u8>(), 0..200)) {
        let f = kikizake::generators::wicimage_png(w, h, depth, ct, il, &[(b"PLTE", vec![7; 768])], &data, 50);
        let r = wi::decode(&f);
        let allowed = matches!((ct, depth), (0, 1 | 2 | 4 | 8 | 16) | (3, 1 | 2 | 4 | 8) | (2 | 4 | 6, 8 | 16));
        // (Windows knows no decoder for such a file: 0x88982f07)
        if !allowed {
            prop_assert!(matches!(r, Ok(Err(0x8898_2f07))), "{ct} {depth}");
        }
    }
}

proptest! {
    /// BlackWhite's error diffusion: a gray of only black and white has no error to spread and
    /// comes out as it is; any gray comes out with as many white pixels as its levels make,
    /// within what the edges lose (the errors carried off the right, left and bottom edges)
    #[test]
    fn bw_dither_keeps_black_white_and_the_mean(w in 1u32..24, h in 1u32..24, seed in any::<u32>(), bw in any::<bool>()) {
        let mut g = Img::new(w, h, "gray8");
        let mut x = seed | 1;
        for y in 0..h as usize {
            for i in 0..w as usize {
                x ^= x << 13; x ^= x >> 17; x ^= x << 5;
                let v = if bw { if x & 1 == 0 { 0 } else { 255 } } else { (x >> 8) as u8 };
                let st = g.stride();
                g.px[y * st + i] = v;
            }
        }
        let o = wi::dither_bw(&g);
        let bit = |y: usize, i: usize| o.px[y * o.stride() + i / 8] >> (7 - i % 8) & 1;
        let mut whites = 0i64;
        let mut sum = 0i64;
        for y in 0..h as usize {
            for i in 0..w as usize {
                let v = g.px[y * g.stride() + i];
                if bw {
                    prop_assert_eq!(bit(y, i), (v == 255) as u8);
                }
                whites += bit(y, i) as i64;
                sum += v as i64;
            }
        }
        // (each pixel's error is below 256; what leaves the picture is at most its edge pixels'
        // errors, so the levels written and asked differ by less than 256 per edge pixel)
        let edge = 2 * (w as i64 + h as i64);
        prop_assert!((whites * 255 - sum).abs() <= 256 * edge, "{whites} {sum}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    /// the GIF encoder's file decodes to its pixels and palette, through runs and noise long
    /// enough to fill the 12-bit table and clear it
    #[test]
    fn gif_encoder_round_trips(w in 1u32..120, h in 1u32..80, colors in 1usize..=256, seed: u32, runs: bool) {
        let mut r = kikizake::rng::XorShift32::new(seed);
        let mut i = Img::new(w, h, "idx8");
        i.pal = Some((0..colors as u32).map(|k| 0xff00_0000 | k.wrapping_mul(0x01_0f_3b)).collect());
        for k in 0..(w * h) as usize {
            i.px[k] = if runs { (k / 53 % colors) as u8 } else { (r.next() as usize % colors) as u8 };
        }
        let f = wi::encode_gif(&i).unwrap();
        let d = wi::decode(&f).unwrap().unwrap().frames[0].clone().unwrap().pixels().unwrap();
        prop_assert_eq!(&d.px, &i.px);
        let bits = (2..=8u32).find(|&b| 1usize << b >= colors).unwrap();
        prop_assert_eq!(f[13 + 9], 0x80 | (bits - 1) as u8);
        let pal = d.pal.unwrap();
        prop_assert_eq!(&pal[..colors], &i.pal.unwrap()[..]);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    /// colors at their cells' centers that are all in the palette spend no error and keep their
    /// own entries; any color's pixels stay inside the palette, and transparent ones get none
    #[test]
    fn dither_keeps_cell_centers(w in 1usize..20, h in 1usize..20, n in 1usize..40, seed: u32, extra in proptest::collection::vec(any::<[u8; 3]>(), 0..20)) {
        let mut r = kikizake::rng::XorShift32::new(seed);
        let mut pal: Vec<[i32; 3]> = vec![];
        while pal.len() < n {
            let c = [0; 3].map(|_: i32| 17 * (r.next() % 16) as i32);
            if !pal.contains(&c) {
                pal.push(c);
            }
        }
        let px: Vec<usize> = (0..w * h).map(|_| r.next() as usize % n).collect();
        let at = |x: usize, y: usize| pal[px[y * w + x]];
        let ix = wi::dither(w, h, &at, &pal, &|_, _| false);
        prop_assert_eq!(ix, px.iter().map(|&i| Some(i)).collect::<Vec<_>>());
        let any = |x: usize, y: usize| { let c = extra.get((x + y * w) % extra.len().max(1)).copied().unwrap_or([7, 77, 177]); c.map(i32::from) };
        let clear = |x: usize, y: usize| (x * 3 + y) % 5 == 0;
        let ix = wi::dither(w, h, &any, &pal, &clear);
        let opaque = wi::dither(w, h, &any, &pal, &|_, _| false);
        for (k, i) in ix.iter().enumerate() {
            prop_assert_eq!(i.is_none(), clear(k % w, k / w));
            prop_assert!(i.is_none_or(|i| i < n));
            // (a transparent pixel spends its error as an opaque one would)
            prop_assert!(i.is_none() || *i == opaque[k]);
        }
    }
}

/// an option the encoder takes for lossless changes nothing the decoder gives back; every option
/// line parses into a measured effect or an open clause, never a bad line
#[test]
fn encoder_options_are_typed() {
    use wi::EncodeOption as O;
    for (c, o, want) in [("png", "FilterOption=3", O::Lossless), ("tiff", "TiffCompressionMethod=2", O::BlackWhite), ("tiff", "TiffCompressionMethod=3", O::BlackWhite), ("tiff", "TiffCompressionMethod=4", O::Lossless), ("tiff", "TiffCompressionMethod=5", O::Lossless), ("tiff", "TiffCompressionMethod=8", O::OutOfRange), ("bmp", "EnableV5Header32bppBGRA=1", O::V5Header(true)), ("png", "ImageQuality=0.5", O::Rejected), ("wmp", "Lossless=1", O::WmpLossless), ("wmp", "ImageQuality=1.0", O::WmpLossless), ("wmp", "ImageQuality=0.5", O::WmpQuality(0.5f32.to_bits())), ("jpeg", "ImageQuality=0.5", O::JpegQuality(50)), ("jpeg", "SuppressApp0=1", O::JpegNoApp0(true)), ("jpeg", "JpegYCrCbSubsampling=3", O::JpegChroma(kikizake::model::jpeg::Chroma::Full)), ("jpeg", "JpegYCrCbSubsampling=2", O::JpegChroma(kikizake::model::jpeg::Chroma::H2V1)), ("jpeg", "BitmapTransform=1", O::JpegTransform(1)), ("jpeg", "JpegYCrCbSubsampling=5", O::InvalidArg), ("jpeg", "JpegYCrCbSubsampling=4", O::JpegChroma(kikizake::model::jpeg::Chroma::H1V2)), ("png", "FilterOption=0", O::Lossless), ("png", "FilterOption=7", O::OutOfRange), ("gif", "InterlaceOption=1", O::Rejected), ("jpeg", "SuppressApp0=2", O::JpegNoApp0(true)), ("bmp", "Overlap=1", O::Rejected), ("dds", "Quality=1", O::Rejected), ("gif", "ImageQuality=1", O::Rejected), ("wmp", "Quality=1", O::Default), ("wmp", "BitmapTransform=0", O::Default), ("tiff", "CompressionQuality=0.5", O::Default)] {
        assert_eq!(wi::option(c, o).ok(), Some(want), "{c} {o}");
    }
    for (c, o, want) in [("wmp", "ImageQuality=1.5", O::InvalidArg), ("wmp", "Subsampling=4", O::InvalidArg), ("wmp", "Overlap=3", O::WmpHardTiles), ("wmp", "BitmapTransform=9", O::WmpTransform(9)), ("jpeg", "BitmapTransform=2", O::JpegTransform(2)), ("jpeg", "ImageQuality=1.5", O::OutOfRange), ("tiff", "CompressionQuality=-1", O::OutOfRange), ("wmp", "AlphaQuality=255", O::Default)] {
        assert_eq!(wi::option(c, o).ok(), Some(want), "{c} {o}");
    }
    // (a value of a bag's name no case sets: never silently an effect)
    for (c, o) in [("jpeg", "BitmapTransform=4"), ("wmp", "BitmapTransform=3")] {
        assert!(matches!(wi::option(c, o), Err(kikizake::model::Fail::Bad)), "{c} {o}");
    }
    assert!(matches!(wi::option("png", "FilterOption"), Err(kikizake::model::Fail::Bad)));
}

/// the measured linear table rises with the level, from 0 to 1, and the float formats agree
/// with each other: gray is the channels' weighted sum, premultiplied is the straight times alpha
#[test]
fn linear16_is_a_curve_and_the_floats_agree() {
    assert_eq!(wi::linear16(0), 0.0);
    assert_eq!(wi::linear16(65535), 1.0);
    for v in 1..=65535u16 {
        assert!(wi::linear16(v) > wi::linear16(v - 1), "{v}");
    }
    let mut src = Img::new(64, 4, "rgba64");
    let mut r = kikizake::rng::XorShift32::new(7);
    for b in src.px.iter_mut() {
        *b = r.next() as u8;
    }
    let f = |to| wi::wic_convert(&src, to).unwrap();
    let (s, p, g) = (f("rgbafloat"), f("prgbafloat"), f("grayfloat"));
    let at = |i: &Img, k: usize| f32::from_le_bytes(i.px[k * 4..k * 4 + 4].try_into().unwrap());
    for x in 0..64 * 4 {
        let a = at(&s, x * 4 + 3);
        for c in 0..3 {
            assert_eq!(at(&p, x * 4 + c), at(&s, x * 4 + c) * a);
        }
        assert_eq!(at(&g, x), (at(&s, x * 4) * 0.2126 + at(&s, x * 4 + 1) * 0.7152) + at(&s, x * 4 + 2) * 0.0722);
    }
}

/// a conversion out of an indexed format drops the palette, one into it takes the executor's
#[test]
fn conversions_carry_the_palette_they_should() {
    let i = img("idx8", 4, 3, 5);
    assert!(i.pal.is_some());
    assert!(wi::wic_convert(&i, "bgra").unwrap().pal.is_none());
    let b = img("bgra", 4, 3, 5);
    assert!(wi::wic_convert(&b, "idx8").map(|o| o.pal.is_some()).unwrap_or(true));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// at quality 100 every quantizer is 1, so (ITU T.81 A.3.3's DCT being near-orthonormal) a
    /// decoded sample lands within a couple of steps of its source, whatever the size, the
    /// padding blocks and (at 4:4:4) the color; the stream is one SOI ... EOI and decodes to w x h
    #[test]
    fn jpeg_at_quality_100_is_nearly_lossless(w in 1usize..40, h in 1usize..40, seed: u32, color: bool) {
        use kikizake::model::jpeg::{self, Kind, Quality};
        let mut s = seed | 1;
        let mut px = Vec::new();
        let n = if color { 3 } else { 1 };
        for _ in 0..w * h * n {
            s ^= s << 13; s ^= s >> 17; s ^= s << 5;
            px.push((s >> 24) as u8);
        }
        let kind = if color { Kind::Color } else { Kind::Gray };
        let j = jpeg::encode(kind, w, h, &px, Quality::new(100), true, jpeg::Chroma::Full);
        prop_assert_eq!(&j.bytes[..2], &[0xff, 0xd8]);
        prop_assert_eq!(&j.bytes[j.bytes.len() - 2..], &[0xff, 0xd9]);
        prop_assert_eq!(j.px.len(), px.len());
        let worst = zip_eq(px.iter(), &j.px).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);
        prop_assert!(worst <= if color { 4 } else { 2 }, "worst {}", worst);
    }
}

/// BC3 as Microsoft Learn's "Texture block compression in Direct3D 11" decodes it: two 5:6:5
/// colors and the thirds between them (color0 > color1), two alpha ends and the steps between
/// (6 and the ends 0 and 255 when alpha0 <= alpha1)
fn bc3_decode(b: &[u8; 16]) -> [[u8; 4]; 16] {
    let c = |w: u16| [(w >> 11) & 31, (w >> 5) & 63, w & 31];
    let up = |v: u16, bits: u32| f64::from(v) * 255.0 / f64::from((1u16 << bits) - 1);
    let (w0, w1) = (u16::from_le_bytes([b[8], b[9]]), u16::from_le_bytes([b[10], b[11]]));
    let (c0, c1) = (c(w0), c(w1));
    let e0 = [up(c0[0], 5), up(c0[1], 6), up(c0[2], 5)];
    let e1 = [up(c1[0], 5), up(c1[1], 6), up(c1[2], 5)];
    let pal: [[f64; 3]; 4] = [e0, e1, std::array::from_fn(|k| (2.0 * e0[k] + e1[k]) / 3.0), std::array::from_fn(|k| (e0[k] + 2.0 * e1[k]) / 3.0)];
    let (a0, a1) = (f64::from(b[0]), f64::from(b[1]));
    let apal: Vec<f64> = if b[0] > b[1] {
        (0..8).map(|i| match i { 0 => a0, 1 => a1, _ => ((8 - i) as f64 * a0 + (i - 1) as f64 * a1) / 7.0 }).collect()
    } else {
        (0..8).map(|i| match i { 0 => a0, 1 => a1, 6 => 0.0, 7 => 255.0, _ => ((6 - i) as f64 * a0 + (i - 1) as f64 * a1) / 5.0 }).collect()
    };
    let abits = (0..6).fold(0u64, |a, i| a | u64::from(b[2 + i]) << (8 * i));
    let cbits = u32::from_le_bytes([b[12], b[13], b[14], b[15]]);
    std::array::from_fn(|i| {
        let p = pal[((cbits >> (2 * i)) & 3) as usize];
        let a = apal[((abits >> (3 * i)) & 7) as usize];
        [p[0], p[1], p[2], a].map(|v| v.round() as u8)
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// a block of one color decodes to that color within the 5:6:5 rounding, its alpha exactly;
    /// a block of two alphas (or 0 and 255 with one more) keeps every alpha exactly
    #[test]
    fn bc3_keeps_what_it_can_hold(c: [u8; 3], alphas: [u8; 2], pick: u16, gray: bool) {
        use kikizake::model::bc;
        let rgb = if gray { [c[0]; 3] } else { c };
        let px: [bc::Px; 16] = std::array::from_fn(|i| {
            let a = alphas[usize::from(pick >> i & 1)];
            [rgb[2], rgb[1], rgb[0], a]
        });
        let b = bc::encode_bc3(&px);
        let d = bc3_decode(&b);
        for (i, p) in d.iter().enumerate() {
            for k in 0..3 {
                let tol = if k == 1 { 3 } else { 5 };
                prop_assert!(p[k].abs_diff(rgb[k]) <= tol, "{:?} vs {:?}", p, rgb);
            }
            prop_assert_eq!(p[3], alphas[usize::from(pick >> i & 1)]);
        }
    }
}

/// an ICO of one PNG entry and one BMP entry: both file orders give the same two frames, in the
/// same order or each with the later entry first (the rule is of the pair, not of the file), and
/// a PNG frame's CopyPixels fails exactly when it comes after a wider frame
#[test]
fn ico_pairs_order_alike_in_both_file_orders() {
    use kikizake::generators::{wicimage_bmp, wicimage_ico, wicimage_png, wicimage_png_filter};
    use wi::Frame;
    proptest!(ProptestConfig::with_cases(400), |(pw in 1u32..20, ph in 1u32..20, bw in 1u32..20, bh in 1u32..20, depth in prop::sample::select(vec![1u32, 4, 8, 24, 32]), seed in any::<u8>())| {
        let raw: Vec<Vec<u8>> = (0..ph).map(|y| (0..pw * 4).map(|x| (x * 31 + y * 7 + seed as u32) as u8).collect()).collect();
        let p = wicimage_png(pw, ph, 8, 6, false, &[], &wicimage_png_filter(&raw, 4, &[0]), 100);
        let stride = (bw * depth).div_ceil(32) * 4;
        let pal: Vec<u32> = if depth <= 8 { (0..1u32 << depth).map(|i| i * 0x10101).collect() } else { vec![] };
        let px: Vec<u8> = (0..(stride + bw.div_ceil(32) * 4) * bh).map(|i| (i * 13 + seed as u32) as u8).collect();
        let b = wicimage_bmp(40, bw as i32, (2 * bh) as i32, depth, 0, [0; 4], 0, &pal, &px, false, (0, 0))[14..].to_vec();
        let order = |f: &[u8]| -> Vec<(u32, u32, bool)> {
            let d = wi::decode(f).unwrap().unwrap();
            d.frames.into_iter().map(|fr| match fr.unwrap() {
                Frame::Pixels(i) => (i.w, i.h, false),
                Frame::NoPixels(i, hr) => { assert_eq!(hr, wi::INSUFFICIENT_BUFFER); (i.w, i.h, true) }
                Frame::NoInfo(hr) => panic!("no frame info {hr:x}"),
                Frame::ShortRows(i, ..) => panic!("an ICO frame of short rows {}x{}", i.w, i.h),
            }).collect()
        };
        let pb = order(&wicimage_ico(&[(pw, ph, 32, p.clone()), (bw, bh, depth, b.clone())]));
        let bp = order(&wicimage_ico(&[(bw, bh, depth, b), (pw, ph, 32, p)]));
        prop_assert_eq!(pb.len(), 2);
        let png_first = |o: &[(u32, u32, bool)], png_in_file_first: bool| if (pw, ph) == (bw, bh) { None } else { Some((o[0].0, o[0].1) == (pw, ph)) }.map(|x| x != png_in_file_first);
        // (each file order: did the later entry come first)
        let (a, z) = (png_first(&pb, true), png_first(&bp, false));
        if let (Some(a), Some(z)) = (a, z) {
            // (the same frame first in both, or the later first in both)
            prop_assert!(a != z || a, "{pw}x{ph} PNG, {bw}x{bh} {depth}-bit BMP: {pb:?} {bp:?}");
        }
        for o in [&pb, &bp] {
            let starved = o[1].2;
            let second_is_png = (o[1].0, o[1].1) == (pw, ph) && ((o[0].0, o[0].1) != (pw, ph) || starved);
            prop_assert_eq!(starved, second_is_png && o[0].0 > o[1].0);
            prop_assert!(!o[0].2);
        }
    });
}

/// every 16-bit gray level: into 64bppRGBAFixedPoint directly, or first into any s2.13 format,
/// is the same (both go through 48bppRGB, and s2.13 into 64bppRGBAFixedPoint keeps the values)
#[test]
fn gray16_into_fixed_point_through_any_s2_13_format() {
    let mut g = Img::new(256, 256, "gray16");
    for v in 0..65536usize {
        g.px[2 * v..2 * v + 2].copy_from_slice(&(v as u16).to_le_bytes());
    }
    let direct = wi::wic_convert(&g, "rgba64fixed").unwrap();
    for mid in ["grayfix16", "rgb48fixed", "rgb64fixed", "bgra64fixed"] {
        let m = wi::wic_convert(&g, mid).unwrap();
        let back = wi::wic_convert(&m, "rgba64fixed").unwrap();
        assert!(back.px == direct.px, "through {mid}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(40))]

    /// more colors than 8bppIndexed holds with transparent pixels: 255 grid entries, all
    /// different, then the transparent one, which every transparent pixel and no other takes
    #[test]
    fn grid_leaves_the_last_entry_transparent(w in 17u32..40, h in 16u32..30, seed: u32, every in 1usize..50) {
        let mut r = kikizake::rng::XorShift32::new(seed);
        let mut i = Img::new(w, h, "bgra");
        for k in 0..(w * h) as usize {
            let c = r.next().to_le_bytes();
            i.px[k * 4..k * 4 + 4].copy_from_slice(&[c[0], c[1], c[2], if k % every == 0 { 0 } else { 255 }]);
        }
        let o = wi::encode_source(&i, "idx8").unwrap();
        let pal = o.pal.clone().unwrap();
        prop_assert_eq!(pal.len(), 256);
        prop_assert_eq!(pal[255], 0);
        let mut seen = pal[..255].to_vec();
        seen.sort_unstable();
        seen.dedup();
        prop_assert_eq!(seen.len(), 255);
        for k in 0..(w * h) as usize {
            prop_assert_eq!(o.px[k] == 255, k % every == 0);
        }
    }
}

/// s2.13 back into 16 bits climbs from black to white; every 8-bit level through
/// 64bppRGBAFixedPoint and back keeps its alpha and its color or the one below (the 8-bit
/// tables of the two ways are not each other's inverse)
#[test]
fn fixed_point_goes_back_where_it_came_from() {
    for t in [wi::FixBack::Color, wi::FixBack::Gray] {
        let at = |v: i16| wi::fix13_srgb16(wi::Fix13::new(v).unwrap(), t);
        assert_eq!((at(0), at(8192)), (0, 65535));
        assert!((1..=8192).all(|v| at(v - 1) <= at(v)));
    }
    assert!(wi::Fix13::new(-1).is_none() && wi::Fix13::new(8193).is_none());
    let mut i = Img::new(256, 256, "bgra");
    for k in 0..65536usize {
        i.px[k * 4..k * 4 + 4].copy_from_slice(&[k as u8, (k * 7) as u8, (k * 13) as u8, (k >> 8) as u8]);
    }
    let f = wi::wic_convert(&i, "rgba64fixed").unwrap();
    let b = wi::wic_convert(&f, "bgra").unwrap();
    for (k, (&got, &was)) in zip_eq(b.px.iter(), &i.px).enumerate() {
        match k % 4 {
            3 => assert_eq!(got, was),
            _ => assert!(got == was || got + 1 == was, "{k}: {was} back as {got}"),
        }
    }
}

/// floats back into 8 and 16 bits climb with the value from black to white, every 16-bit
/// level's float lands within one level of where it came from, and nothing outside 0..=1 or NaN
/// gets an answer
#[test]
fn floats_go_back_in_order() {
    for t in [wi::FloatBack::Bits16, wi::FloatBack::Bits8] {
        let top = if t == wi::FloatBack::Bits16 { 65535 } else { 255 };
        assert_eq!((wi::float_srgb(0.0, t), wi::float_srgb(1.0, t)), (0, top));
        for (x, want) in [(-0.0001f32, 0), (-0.0, 0), (f32::NEG_INFINITY, 0), (f32::NAN, 0), (-f32::NAN, 0), (1.0001, top), (f32::INFINITY, top)] {
            assert_eq!(wi::float_srgb(x, t), want, "{x}");
        }
        let mut was = 0;
        for v in 0..=65535u16 {
            let got = wi::float_srgb(wi::linear16(v), t);
            assert!(got >= was);
            was = got;
            if t == wi::FloatBack::Bits16 {
                assert!(got.abs_diff(v) <= 1, "{v} back as {got}");
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    /// every float of 0..1 has a level of its own steps, the levels climb with the bits of the float,
    /// and the 8-bit level is never far from the 16-bit one's 257ths
    #[test]
    fn every_float_has_its_level(a in 0u32..=0x3f80_0000, b in 0u32..=0x3f80_0000) {
        let (lo, hi) = (a.min(b), a.max(b));
        for t in [wi::FloatBack::Bits16, wi::FloatBack::Bits8] {
            let l = wi::float_srgb(f32::from_bits(lo), t);
            let h = wi::float_srgb(f32::from_bits(hi), t);
            prop_assert!(l <= h);
        }
        // (Windows spreads its 8.8 position over 16 bits so that no multiple of 256 but 0 is reached)
        let w16 = wi::float_srgb(f32::from_bits(hi), wi::FloatBack::Bits16);
        prop_assert!(w16 == 0 || w16 % 256 != 0, "{hi:#x}: {w16}");
        let x = f32::from_bits(lo);
        let (w, n) = (wi::float_srgb(x, wi::FloatBack::Bits16), wi::float_srgb(x, wi::FloatBack::Bits8));
        prop_assert!((f64::from(w) / 257.0 - f64::from(n)).abs() <= 1.0, "{x}: {w} and {n}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    /// 16bppGrayFixedPoint of a color lies between its darkest and brightest channel as
    /// 64bppRGBAFixedPoint, and a gray color (r = g = b) keeps its level exactly
    #[test]
    fn grayfix_is_a_mean_of_the_channels(w in 1u32..20, h in 1u32..10, seed: u32) {
        let i = img("bgra", w, h, seed);
        let f = wi::wic_convert(&i, "rgba64fixed").unwrap();
        let g = wi::wic_convert(&i, "grayfix16").unwrap();
        for k in 0..(w * h) as usize {
            let c = |j: usize| i16::from_le_bytes([f.px[k * 8 + j * 2], f.px[k * 8 + j * 2 + 1]]);
            let y = i16::from_le_bytes([g.px[k * 2], g.px[k * 2 + 1]]);
            let (lo, hi) = (c(0).min(c(1)).min(c(2)), c(0).max(c(1)).max(c(2)));
            prop_assert!(lo <= y && y <= hi);
        }
        let gray = img("gray8", w, h, seed);
        let a = wi::wic_convert(&gray, "grayfix16").unwrap();
        let b = wi::wic_convert(&wi::wic_convert(&gray, "bgr24").unwrap(), "grayfix16").unwrap();
        prop_assert_eq!(a.px, b.px);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    /// a 16-bit HighQualityCubic pass's weights: one window per output inside the source, its
    /// weights adding to 1 within f32 rounding, and a pass of the same size the source itself
    #[test]
    fn hq16_weights_add_to_one(n in 1u32..200, d in 1u32..200) {
        let t = wi::hq_taps32(n, d);
        prop_assert_eq!(t.len(), d as usize);
        for o in &t {
            prop_assert!(!o.w.is_empty() && o.start + o.w.len() <= n as usize);
            let sum: f32 = o.w.iter().sum();
            prop_assert!((sum - 1.0).abs() < 1e-5, "{n}->{d}: {sum}");
        }
        if n == d {
            for (i, o) in wi::hq_taps32(n, n).iter().enumerate() {
                for (m, &w) in o.w.iter().enumerate() {
                    prop_assert_eq!(w, if o.start + m == i { 1.0 } else { 0.0 });
                }
            }
        }
    }
}

/// a JPEG XR test picture's values, channel by channel, in its own units: bits past a row's
/// end, the pad of 32bppBGR and 16bppBGR555's top bit do not count
fn jxr_values(f: &str, w: usize, h: usize, stride: usize, px: &[u8]) -> Vec<i64> {
    let mut v = vec![];
    for y in 0..h {
        let r = &px[y * stride..];
        for x in 0..w {
            match f {
                "bw" => v.push(i64::from(r[x / 8] >> (7 - x % 8) & 1)),
                "bgr555" | "bgr565" => {
                    let u = u16::from_le_bytes([r[2 * x], r[2 * x + 1]]);
                    let c = if f == "bgr555" { [u & 31, u >> 5 & 31, u >> 10 & 31] } else { [u & 31, u >> 5 & 63, u >> 11] };
                    v.extend(c.map(i64::from));
                }
                "gray16" | "rgb48" | "rgba64" => {
                    let n = match f {
                        "gray16" => 1,
                        "rgb48" => 3,
                        _ => 4,
                    };
                    v.extend((0..n).map(|k| i64::from(u16::from_le_bytes([r[2 * (x * n + k)], r[2 * (x * n + k) + 1]]))));
                }
                "bgr32" => v.extend(r[4 * x..4 * x + 3].iter().map(|&b| i64::from(b))),
                _ => {
                    let n = match f {
                        "gray8" => 1,
                        "bgr24" | "rgb24" => 3,
                        _ => 4,
                    };
                    v.extend(r[n * x..n * (x + 1)].iter().map(|&b| i64::from(b)));
                }
            }
        }
    }
    v
}

const JXR_FMTS: &[&str] = &["bw", "gray8", "gray16", "bgr555", "bgr565", "bgr24", "rgb24", "bgr32", "bgra", "pbgra", "rgb48", "rgba64", "cmyk"];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(150))]

    /// the JPEG XR model (src/model/jxr.rs) decodes what its encoder wrote: QP index 0 and 1
    /// (T.832's step 1) give back every value whatever the overlap; a coarser QP index up to 32
    /// (WIC's 0.9 is 16) gives 8-bit values back within 2 x index + 2; planar alpha is coded lossless
    /// at any quality; and the file holds the HD Photo header, the IFD's size and the codestream
    #[test]
    fn jxr_decodes_what_it_encodes(fi in 0usize..13, w in 1usize..40, h in 1usize..40, seed: u32, index in 0u8..=32, ov in 0usize..3, smooth: bool) {
        use kikizake::model::jxr::{self, Format, Overlap};
        let name = JXR_FMTS[fi];
        let fmt = Format::from_name(name).unwrap();
        let stride = (w * fmt.bits()).div_ceil(8);
        let mut r = kikizake::rng::XorShift32::new(seed);
        let px: Vec<u8> = (0..stride * h).map(|k| if smooth { (k / 7 * 3 % 251) as u8 } else { r.next() as u8 }).collect();
        let p = jxr::Picture { fmt, w, h, stride, px: &px, dpi: (0.0, 0.0), orient: 0, hard_tiles: false };
        let ov = [Overlap::None, Overlap::One, Overlap::Two][ov];
        let src = jxr_values(name, w, h, stride, &px);
        let lossless = jxr::encode_at(&p, index.min(1), ov);
        prop_assert_eq!(&jxr_values(name, w, h, stride, &lossless.decoded), &src, "{} {}x{} lossless", name, w, h);
        prop_assert_eq!(&lossless.file[..4], b"II\xbc\x01");
        let lossy = jxr::encode_at(&p, index, ov);
        let got = jxr_values(name, w, h, stride, &lossy.decoded);
        if matches!(name, "gray8" | "bgr24" | "rgb24" | "bgr32" | "bgra" | "pbgra" | "cmyk") {
            let worst = zip_eq(src.iter(), &got).map(|(a, b)| (a - b).abs()).max().unwrap_or(0);
            prop_assert!(worst <= 2 * i64::from(index) + 2, "{} {}x{} index {}: off by {}", name, w, h, index, worst);
        }
        if matches!(name, "bgra" | "pbgra" | "rgba64") {
            let alpha = |v: &[i64]| v.iter().skip(3).step_by(4).copied().collect::<Vec<_>>();
            prop_assert_eq!(alpha(&got), alpha(&src), "{} alpha", name);
        }
        // (the image codestream's offset: the IFD's 9 entries, 11 with planar alpha, then its
        // next-IFD word and the 16-byte pixel format GUID)
        let at = if fmt.bits() == 64 || matches!(name, "bgra" | "pbgra") { 162 } else { 138 };
        prop_assert_eq!(&lossy.file[at..at + 8], b"WMPHOTO\0");
        let wq = jxr::encode(&p, jxr::Quality::new(0.9).unwrap());
        prop_assert_eq!(&wq.file, &jxr::encode(&p, jxr::Quality::default_wic()).file);
    }
}

proptest! {
    /// icm32's engine (model::icm): sRGB to sRGB stays within 3 of each channel (the coarse
    /// grid near black), white stays white and black black, every space; and the 16-bit path
    /// agrees with the 8-bit one on the levels 8 bits name, within 5 past the darkest levels (near black the 16-bit path interpolates the steep curves between ALUT entries, where the 8-bit one takes the lower)
    #[test]
    fn icm_transforms_stay_near(r in any::<u8>(), g in any::<u8>(), b in any::<u8>()) {
        use kikizake::model::icm::{transform, Space};
        let same = transform(Space::Srgb, Space::Srgb).rgb8([r, g, b]);
        for (x, y) in zip_eq(same.iter(), [r, g, b]) {
            prop_assert!(x.abs_diff(y) <= 3, "{same:?} {r} {g} {b}");
        }
        for (f, t) in [(Space::Srgb, Space::Adobe), (Space::Adobe, Space::Srgb), (Space::Adobe, Space::Adobe), (Space::Srgb, Space::Srgb)] {
            let x = transform(f, t);
            prop_assert_eq!(x.rgb8([255; 3]), [255; 3]);
            prop_assert_eq!(x.rgb8([0; 3]), [0; 3]);
            let e8 = x.rgb8([r, g, b]);
            let e16 = x.rgb16([r, g, b].map(|v| u16::from(v) * 257));
            for (a, (w, v)) in zip_eq(e8.iter(), zip_eq(e16, [r, g, b])) {
                prop_assert!(v < 32 || (i32::from(*a) - i32::from(w >> 8)).abs() <= 5, "{e8:?} {e16:?}");
            }
        }
    }
}

/// a float reference for WIC's CMYK: RSWOP's A2B0 read as plain numbers, its input curves and
/// grid interpolated multilinearly, ICC v2 Lab to XYZ (D50), the inverse of the sRGB colorants,
/// the sRGB function; 8-bit B, G, R as reals
fn cmyk_float_reference(c: [u8; 4]) -> [f64; 3] {
    use kikizake::model::cmyk::SwopTag;
    let b = SwopTag::A2B0.bytes();
    let be = |o: usize| f64::from(u16::from_be_bytes([b[o], b[o + 1]]));
    let g = usize::from(b[10]);
    let nin = be(48) as usize;
    let curve = |k: usize, x: f64| {
        let p = x * (nin - 1) as f64;
        let i = (p as usize).min(nin - 2);
        let f = p - i as f64;
        (be(52 + 2 * (k * nin + i)) * (1.0 - f) + be(52 + 2 * (k * nin + i + 1)) * f) / 65535.0
    };
    let pos: [f64; 4] = std::array::from_fn(|k| curve(k, f64::from(c[k]) / 255.0) * (g - 1) as f64);
    let idx = pos.map(|p| (p as usize).min(g - 2));
    let clut = 52 + 2 * 4 * nin;
    let mut lab = [0.0f64; 3];
    for corner in 0..16usize {
        let mut w = 1.0;
        let mut at = 0;
        for k in 0..4 {
            let up = corner >> (3 - k) & 1;
            let f = pos[k] - idx[k] as f64;
            w *= if up == 1 { f } else { 1.0 - f };
            at = at * g + idx[k] + up;
        }
        for (ch, v) in lab.iter_mut().enumerate() {
            *v += w * be(clut + 2 * (3 * at + ch));
        }
    }
    let (l, a, bb) = (lab[0] / 65280.0 * 100.0, lab[1] / 256.0 - 128.0, lab[2] / 256.0 - 128.0);
    let fi = |t: f64| if t > 6.0 / 29.0 { t * t * t } else { 3.0 * (6.0f64 / 29.0).powi(2) * (t - 4.0 / 29.0) };
    let fy = (l + 16.0) / 116.0;
    let xyz = [0.9642 * fi(fy + a / 500.0), fi(fy), 0.8249 * fi(fy - bb / 200.0)];
    let m: [[f64; 3]; 3] = std::array::from_fn(|r| std::array::from_fn(|k| f64::from(kikizake::model::icm::SRGB_XYZ[k][r]) / 65536.0));
    let cof = |r: usize, k: usize| m[(r + 1) % 3][(k + 1) % 3] * m[(r + 2) % 3][(k + 2) % 3] - m[(r + 1) % 3][(k + 2) % 3] * m[(r + 2) % 3][(k + 1) % 3];
    let det = m[0][0] * cof(0, 0) + m[0][1] * cof(0, 1) + m[0][2] * cof(0, 2);
    let rgb: [f64; 3] = std::array::from_fn(|r| (0..3).map(|k| cof(k, r) / det * xyz[k]).sum());
    let enc = |v: f64| {
        let v = v.clamp(0.0, 1.0);
        255.0 * if v <= 0.0031308 { 12.92 * v } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
    };
    [enc(rgb[2]), enc(rgb[1]), enc(rgb[0])]
}

/// a float reference for WIC's RGB to CMYK: the sRGB function and colorants to XYZ, CIE Lab (D50)
/// as ICC v2 numbers, RSWOP's B2A0 read as plain numbers, its input curves and grid
/// interpolated multilinearly; 8-bit C, M, Y, K as reals
fn rgb_to_cmyk_float_reference([b, g, r]: [u8; 3]) -> [f64; 4] {
    use kikizake::model::cmyk::SwopTag;
    let t = SwopTag::B2A0.bytes();
    let be = |o: usize| f64::from(u16::from_be_bytes([t[o], t[o + 1]]));
    let grid = usize::from(t[10]);
    let nin = be(48) as usize;
    let dec = |v: u8| {
        let v = f64::from(v) / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    let lin = [dec(r), dec(g), dec(b)];
    let xyz: [f64; 3] = std::array::from_fn(|row| (0..3).map(|c| f64::from(kikizake::model::icm::SRGB_XYZ[c][row]) / 65536.0 * lin[c]).sum());
    let f = |v: f64| if v > 216.0 / 24389.0 { v.cbrt() } else { (24389.0 / 27.0 * v + 16.0) / 116.0 };
    let (fx, fy, fz) = (f(xyz[0] / 0.9642), f(xyz[1]), f(xyz[2] / 0.8249));
    let lab = [(116.0 * fy - 16.0) / 100.0 * 65280.0, (500.0 * (fx - fy) + 128.0) * 256.0, (200.0 * (fy - fz) + 128.0) * 256.0].map(|v| v.clamp(0.0, 65535.0) / 65535.0);
    let curve = |k: usize, x: f64| {
        let p = x * (nin - 1) as f64;
        let i = (p as usize).min(nin - 2);
        let fr = p - i as f64;
        (be(52 + 2 * (k * nin + i)) * (1.0 - fr) + be(52 + 2 * (k * nin + i + 1)) * fr) / 65535.0
    };
    let pos: [f64; 3] = std::array::from_fn(|k| curve(k, lab[k]) * (grid - 1) as f64);
    let idx = pos.map(|p| (p as usize).min(grid - 2));
    let clut = 52 + 2 * 3 * nin;
    let mut o = [0.0f64; 4];
    for corner in 0..8usize {
        let mut w = 1.0;
        let mut at = 0;
        for k in 0..3 {
            let up = corner >> (2 - k) & 1;
            let fr = pos[k] - idx[k] as f64;
            w *= if up == 1 { fr } else { 1.0 - fr };
            at = at * grid + idx[k] + up;
        }
        for (ch, v) in o.iter_mut().enumerate() {
            *v += w * be(clut + 2 * (4 * at + ch));
        }
    }
    o.map(|v| v / 257.0)
}

proptest! {
    /// WIC's RGB to CMYK (model::cmyk, icm32's integer pipeline): within 34 levels of the float
    /// reading of the same B2A0 table (a 32^3 integer table against float throughout; a sweep of
    /// every third level found 31.6 at deep blue, out of SWOP's gamut); white
    /// and black as Windows gives them (golden wic ramp-cmyk's ends)
    #[test]
    fn rgb_to_cmyk_stays_near_float_reference(c in any::<[u8; 3]>()) {
        let t = kikizake::model::cmyk::from_rgb().ok_or_else(|| TestCaseError::fail("no CMYK table"))?;
        let got = t.cmyk8(c);
        let want = rgb_to_cmyk_float_reference(c);
        for (g, w) in zip_eq(got.iter(), want) {
            prop_assert!((f64::from(*g) - w).abs() <= 34.0, "{c:?}: {got:?} against {want:?}");
        }
        prop_assert_eq!(t.cmyk16([65535; 3]), [0, 14, 6, 0]);
        prop_assert_eq!(t.cmyk16([0; 3]), [0, 0, 0, 65533]);
    }
}

proptest! {
    /// WIC's CMYK (model::cmyk, icm32's integer pipeline): within 28 levels of the float
    /// colorimetric reading of the same RSWOP table (the integer simplex in a 16^4 table against
    /// multilinear float; a sweep found 24.8 at full black ink, where Lab to XYZ is steepest); no ink is paper white, all ink near black
    #[test]
    fn cmyk_stays_near_float_reference(c in any::<[u8; 4]>()) {
        let t = kikizake::model::cmyk::to_rgb().ok_or_else(|| TestCaseError::fail("no CMYK table"))?;
        let got = t.bgr8(c);
        let want = cmyk_float_reference(c);
        for (g, w) in zip_eq(got.iter(), want) {
            prop_assert!((f64::from(*g) - w).abs() <= 28.0, "{c:?}: {got:?} against {want:?}");
        }
        prop_assert_eq!(t.rgb16([0; 4]), [65535, 65362, 65033]);
        prop_assert!(t.bgr8([255; 4]).iter().all(|&v| v <= 3));
    }
}

proptest! {
    /// WIC's GIF row reader (model::gifread): the encoder's own LZW, in sub-blocks of 255,
    /// reads back as the pixels it was made of, row by row; any bytes at all read without a
    /// panic, each row whole or WINCODEC_ERR_BADIMAGE
    #[test]
    fn gif_rows_read_back_and_never_panic(w in 1u32..40, h in 1u32..20, bits in 2u32..9, seed in any::<u32>(), junk in proptest::collection::vec(any::<u8>(), 0..400), min in 0u8..12) {
        use kikizake::model::gifread::Rows;
        let mut x = seed | 1;
        let px: Vec<u8> = (0..w * h).map(|_| { x ^= x << 13; x ^= x >> 17; x ^= x << 5; (x as u8) & ((1u16 << bits) - 1) as u8 }).collect();
        let lzw = wi::lzw_encode(bits, &px);
        let mut data = Vec::new();
        for c in lzw.chunks(255) {
            data.push(c.len() as u8);
            data.extend_from_slice(c);
        }
        data.push(0);
        let mut r = Rows::new(&data, bits as u8, w).ok_or_else(|| TestCaseError::fail("no decoder"))?;
        for y in 0..h as usize {
            let mut row = vec![0xaa; w as usize];
            prop_assert_eq!(r.row(&mut row), Ok(()));
            prop_assert_eq!(&row[..], &px[y * w as usize..(y + 1) * w as usize]);
        }
        if let Some(mut r) = Rows::new(&junk, min, w) {
            for _ in 0..h {
                let mut row = vec![0xaa; w as usize];
                match r.row(&mut row) {
                    Ok(()) => {}
                    Err(e) => prop_assert_eq!(e, wi::BAD_IMAGE),
                }
            }
        } else {
            prop_assert!(min > 8);
        }
    }
}

/// JPEG 4:4:0 (WICJpegYCrCbSubsampling440, chroma halved vertically only): the decoder
/// interpolates the chroma rows 3:1 (h1v2 fancy upsampling), it does not repeat them (the
/// review of 8480456: repeating gave 35/72, 723/819 and 95/102 bytes wrong). The three cases
/// Windows answered, pinned against their goldens on both architectures: an odd height, a
/// narrow image and edge rows, whatever KIKIZAKE_SUITES selects for the windows test
#[test]
fn jpeg_440_chroma_is_interpolated() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let all = kikizake::case::parse_cases(&std::fs::read_to_string(root.join("cases/wicencode.txt")).unwrap());
    let names = ["opt-jpeg-subs-2-4-bgra", "opt-jpeg-subs-4-4-bgr24", "opt-jpeg-subs-8-4-bgra"];
    let cases: Vec<_> = all.into_iter().filter(|c| names.contains(&c.name.as_str())).collect();
    assert_eq!(cases.len(), 3);
    for arch in [32, 64] {
        let g = std::fs::read_to_string(root.join(format!("golden/wicencode-{arch}/stdout.txt"))).unwrap();
        let want = kikizake::model::ModelContext::recorded(arch, &g).evaluate(|| kikizake::model::run("wicencode", &cases));
        let golden = kikizake::case::parse_output(&g);
        let mine = kikizake::case::parse_output(&want);
        for n in names {
            let (a, b) = (mine.cases.iter().find(|c| c.0 == n), golden.cases.iter().find(|c| c.0 == n));
            assert!(a.is_some() && a == b, "{arch} {n}: {a:?} {b:?}");
        }
    }
}


proptest! {
    /// JPEG XR's floats (model::jxr, jxrlib's float2pixel and pixel2float at WIC's 13-bit
    /// mantissa and exponent bias 4): a normal float comes back rounded to 13 mantissa bits,
    /// within half a unit of it, its sign kept; 0 is 0
    #[test]
    fn jxr_float_keeps_thirteen_bits(m in 0u32..(1 << 23), e in -2i32..60, neg in any::<bool>()) {
        let f = f32::from_bits(((e + 127) as u32) << 23 | m) * if neg { -1.0 } else { 1.0 };
        let g = kikizake::model::jxr::float_through(f);
        let ulp = f64::from(f.abs()).log2().floor().exp2() / 8192.0;
        prop_assert!((f64::from(g) - f64::from(f)).abs() <= ulp / 2.0 + 1e-30, "{f} -> {g}");
        prop_assert_eq!(g.is_sign_negative(), neg);
        prop_assert_eq!(kikizake::model::jxr::float_through(0.0), 0.0);
    }
}

proptest! {
    /// WIC's PNG decoder on an 8x8 interlaced picture whose data ends early (golden wicdecode
    /// broken-adam7-*): the first pass's pixel is there once its row is whole, the second to the
    /// sixth passes' only once the sixth is whole, the seventh's as far as the data goes
    #[test]
    fn png_cut_in_its_passes(cut in 0usize..79, seed in any::<u8>()) {
        use kikizake::generators::wicimage_png;
        let sizes = [2usize, 2, 3, 6, 10, 20, 36];
        let mut all = Vec::new();
        for (k, n) in sizes.iter().enumerate() {
            let cols = [1, 1, 2, 2, 4, 4, 8][k];
            for j in 0..*n {
                all.push(if j % (cols + 1) == 0 { 0 } else { 1 + (seed.wrapping_add(j as u8) % 200) });
            }
        }
        let f = wicimage_png(8, 8, 8, 0, true, &[], &all[..cut], 1 << 16);
        let d = wi::decode(&f).map_err(|e| TestCaseError::fail(format!("{e:?}")))?.map_err(|hr| TestCaseError::fail(format!("{hr:x}")))?;
        let Some(Ok(wi::Frame::Pixels(img))) = d.frames.into_iter().next() else { return Err(TestCaseError::fail("no pixels")) };
        let px = |x: usize, y: usize| img.px[y * img.stride() + x] != 0;
        prop_assert_eq!(px(0, 0), cut >= 2);
        prop_assert_eq!(px(4, 0), cut >= 43);
        prop_assert_eq!(px(2, 0), cut >= 43);
        prop_assert_eq!(px(1, 0), cut >= 43);
        prop_assert_eq!(px(0, 1), cut >= 45);
    }
}

/// float2pixel at every exponent (the review of 84b05c8, 5): the JPEG XR integer of a float
/// is odd in its sign, grows with the float while the denormalizing shift 1 - e1 is below 32,
/// and past it shifts by the count mod 32 as x86's SAR does (float-shift-* answer which)
#[test]
fn float2pixel_at_every_shift() {
    use kikizake::model::jxr::float2pixel;
    // (jxrlib's float2pixel in 64-bit arithmetic, the shift's count taken mod 32)
    let reference = |f: f32| -> i64 {
        if f == 0.0 {
            return 0;
        }
        let x = i64::from(f.to_bits());
        let (mut e, mut m) = ((x >> 23) & 0xff, (x & 0x7f_ffff) | 0x80_0000);
        if e == 0 {
            m ^= 0x80_0000;
            e = 1;
        }
        let mut e1 = e - 127 + 4;
        if e1 <= 1 {
            if e1 < 1 {
                m >>= (1 - e1) & 31;
            }
            e1 = i64::from(m & 0x80_0000 != 0);
        }
        let h = (e1 << 13) + (((m & 0x7f_ffff) + (1 << 9)) >> 10);
        if f.is_sign_negative() { -h } else { h }
    };
    let mut last = (0i64, false);
    for e in 0u32..255 {
        for m in [0u32, 1, 0x1ff, 0x200, 0x3ff, 0x40_0000, 0x7f_fdff, 0x7f_fe00, 0x7f_ffff] {
            let f = f32::from_bits(e << 23 | m);
            let (p, n) = (i64::from(float2pixel(f)), i64::from(float2pixel(-f)));
            assert_eq!(p, reference(f), "{f:e}");
            assert_eq!(n, -p, "{f:e}");
            // (exponents 124 - e of 31 or less: no wrap, the integers in order)
            let wraps = 124 - i64::from(e.max(1)) >= 32;
            if !wraps && last.1 {
                assert!(p >= last.0, "{f:e}: {p} < {}", last.0);
            }
            last = (p, !wraps);
        }
    }
}

/// options written again (the review of 84b05c8, 3.4): an encoder given a name twice encodes as
/// given its last value alone, where the first one was written, as IWICBitmapFrameEncode's
/// Initialize reads the property bag; a value the bag refuses fails whatever comes after
mod options_again {
    use super::*;
    const WMP: [&str; 12] = ["ImageQuality=1", "ImageQuality=0.5", "ImageQuality=0.8", "Lossless=1", "Lossless=0", "BitmapTransform=0", "BitmapTransform=2", "BitmapTransform=9", "Overlap=0", "Overlap=2", "Subsampling=1", "Subsampling=3"];
    const JPEG: [&str; 6] = ["ImageQuality=1", "ImageQuality=0.5", "BitmapTransform=0", "BitmapTransform=8", "JpegYCrCbSubsampling=0", "JpegYCrCbSubsampling=3"];
    fn encode(c: &str, opts: &[&str], seed: u32) -> String {
        let text = format!("case o\nwbits bgra 6 4 {seed}\nwencode {c} {}\nwredecode\nwframe 0\nwinfo\nwpixels\nend\n", opts.join(" "));
        kikizake::model::run("wicencode", &kikizake::case::parse_cases(&text))
    }
    /// each name once, at its first place, holding its last value
    fn last(opts: &[&str]) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for o in opts {
            let name = o.split('=').next().unwrap_or("");
            match v.iter_mut().find(|w| w.split('=').next() == Some(name)) {
                Some(w) => *w = (*o).to_string(),
                None => v.push((*o).to_string()),
            }
        }
        v
    }
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]
        #[test]
        fn the_last_value_of_a_name_is_encoded(jpeg: bool, picks in proptest::collection::vec(0usize..12, 1..5), seed: u32) {
            let (c, all): (&str, &[&str]) = if jpeg { ("jpeg", &JPEG) } else { ("wmp", &WMP) };
            let opts: Vec<&str> = picks.iter().map(|&i| all[i % all.len()]).collect();
            let once = last(&opts);
            let once: Vec<&str> = once.iter().map(String::as_str).collect();
            prop_assert_eq!(encode(c, &opts, seed), encode(c, &once, seed), "{:?}", opts);
        }

        #[test]
        fn a_refused_write_fails_whatever_follows(at in 0usize..3, picks in proptest::collection::vec(0usize..12, 0..3), seed: u32) {
            // (TIFF's compression is no option of JPEG XR's: the bag refuses it)
            let mut opts: Vec<&str> = picks.iter().map(|&i| WMP[i]).collect();
            opts.insert(at.min(opts.len()), "TiffCompressionMethod=1");
            let got = encode("wmp", &opts, seed);
            prop_assert!(got.lines().any(|l| l == "wencode 80004005 bgra option"), "{:?}: {}", opts, got);
        }
    }
}

/// a JPEG XR decoder's frame written again by JPEG XR's encoder with no option keeps the frame's
/// pixels (WICIMAGE.ENCODE.WMP.FRAME), and a quarter turned 8bppGray file's frame copies
/// nothing when taller than wide (WICIMAGE.ENCODE.WMP.TURNTALL), whatever the size, quality and seed
mod wmp_frames {
    use super::*;
    fn run(text: &str) -> Vec<String> {
        kikizake::model::run("wicencode", &kikizake::case::parse_cases(text)).lines().map(str::to_string).collect()
    }
    fn pixels(out: &[String]) -> Vec<String> {
        out.iter().skip_while(|l| !l.starts_with("wpixels")).take_while(|l| !l.starts_with("case") && *l != "done").cloned().collect()
    }
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(48))]
        #[test]
        fn a_frame_written_again_keeps_its_pixels(f in prop_oneof![Just("bgra"), Just("gray8"), Just("bgr24")], w in 1u32..12, h in 1u32..12, q in prop_oneof![Just(" ImageQuality=0.5"), Just(" Lossless=1"), Just("")], o in prop_oneof![Just(""), Just(" ImageQuality=0.5"), Just(" ImageQuality=0.9"), Just(" Lossless=1"), Just(" Overlap=0")], seed: u32) {
            let first = format!("case a\nwbits {f} {w} {h} {seed}\nwencode wmp{q}\nwredecode\nwframe 0\nwpixels\nend\n");
            let again = format!("case a\nwbits {f} {w} {h} {seed}\nwencode wmp{q}\nwredecode\nwframe 0\nwencode wmp{o}\nwredecode\nwframe 0\nwpixels\nend\n");
            prop_assert_eq!(pixels(&run(&first)), pixels(&run(&again)));
        }


        #[test]
        fn a_quarter_turned_tall_file_copies_nothing(w in 1u32..12, h in 1u32..12, f in prop_oneof![Just("gray8"), Just("gray16"), Just("bgra")], t in prop_oneof![Just(1u32), Just(9), Just(2)], q in prop_oneof![Just("Lossless=1"), Just("ImageQuality=1"), Just("ImageQuality=0.5")], again: bool, seed: u32) {
            // (written once, or its frame written again by JPEG XR's encoder with the turn)
            let text = if again {
                format!("case a\nwbits {f} {w} {h} {seed}\nwencode wmp {q}\nwredecode\nwframe 0\nwencode wmp BitmapTransform={t}\nwredecode\nwframe 0\nwinfo\nwpixels\nend\n")
            } else {
                format!("case a\nwbits {f} {w} {h} {seed}\nwencode wmp {q} BitmapTransform={t}\nwredecode\nwframe 0\nwinfo\nwpixels\nend\n")
            };
            let out = run(&text);
            let (tw, th) = if t & 1 != 0 { (h, w) } else { (w, h) };
            prop_assert!(out.iter().any(|l| *l == format!("winfo 00000000 {tw} {th} {f} 0.000 0.000")), "{:?}", out);
            let fails = t & 1 != 0 && w < h;
            prop_assert_eq!(out.iter().any(|l| l.starts_with("wpixels 88982f48")), fails, "{:?}", out);
        }
    }

    /// Deterministic exhaustive form of the frame rewrite law: every small representative
    /// format, size, first quality and rewrite option keeps exactly the first decoded frame's
    /// pixels when a JPEG XR decoder frame is written again with no rotation.
    #[test]
    fn wmp_frames_written_again_keep_pixels_exhaustively() {
        for f in ["bgra", "gray8", "bgr24"] {
            for (w, h) in [(1u32, 1u32), (2, 3), (5, 4)] {
                for first_q in ["", " ImageQuality=0.5", " Lossless=1"] {
                    for again_q in ["", " ImageQuality=0.5", " ImageQuality=0.9", " Lossless=1", " Overlap=0"] {
                        for seed in [3u32, 4] {
                            let first = format!("case a\nwbits {f} {w} {h} {seed}\nwencode wmp{first_q}\nwredecode\nwframe 0\nwpixels\nend\n");
                            let again = format!("case a\nwbits {f} {w} {h} {seed}\nwencode wmp{first_q}\nwredecode\nwframe 0\nwencode wmp{again_q}\nwredecode\nwframe 0\nwpixels\nend\n");
                            assert_eq!(pixels(&run(&first)), pixels(&run(&again)), "{f} {w}x{h} {first_q} then {again_q} seed {seed}");
                        }
                    }
                }
            }
        }
    }

    /// Deterministic exhaustive form of the tall quarter-turn law over every size in 1..=4,
    /// every representative format, both quarter-turn encodings and the half turn control,
    /// lossless and lossy quality, and direct or rewritten-frame encoding. Exactly the odd
    /// transforms of sources taller than wide copy no pixels with WINCODEC_ERR_INSUFFICIENT_BUFFER.
    #[test]
    fn wmp_quarter_turned_tall_files_copy_nothing_exhaustively() {
        for f in ["gray8", "gray16", "bgra"] {
            for w in 1..=4u32 {
                for h in 1..=4u32 {
                    for t in [1u32, 9, 2] {
                        for q in ["Lossless=1", "ImageQuality=0.5"] {
                            for again in [false, true] {
                                let text = if again {
                                    format!("case a\nwbits {f} {w} {h} 5\nwencode wmp {q}\nwredecode\nwframe 0\nwencode wmp BitmapTransform={t}\nwredecode\nwframe 0\nwinfo\nwpixels\nend\n")
                                } else {
                                    format!("case a\nwbits {f} {w} {h} 5\nwencode wmp {q} BitmapTransform={t}\nwredecode\nwframe 0\nwinfo\nwpixels\nend\n")
                                };
                                let out = run(&text);
                                let (tw, th) = if t & 1 != 0 { (h, w) } else { (w, h) };
                                assert!(out.iter().any(|l| *l == format!("winfo 00000000 {tw} {th} {f} 0.000 0.000")), "{f} {w}x{h} t{t} {q} again{again}: {out:?}");
                                assert_eq!(out.iter().any(|l| l.starts_with("wpixels 88982f48")), t & 1 != 0 && w < h, "{f} {w}x{h} t{t} {q} again{again}: {out:?}");
                            }
                        }
                    }
                }
            }
        }
    }

}

/// clipping and CopyPixels agree exhaustively on small bitmaps: valid rectangles copy their
/// rows, negative origins overflow, empty/outside rectangles and short strides are invalid, and
/// the buffer bound is exact.
#[test]
fn clip_and_copy_rectangles_are_exhaustive_on_small_bitmaps() {
    for f in FMTS {
        for w in 1..=3u32 {
            for h in 1..=2u32 {
                let src = img(f, w, h, w * 11 + h);
                for x in 0..w {
                    for y in 0..h {
                        for cw in 1..=w - x {
                            for ch in 1..=h - y {
                                let clipped = wi::clip(&src, x, y, cw, ch);
                                let (hr, rows) = wi::copy(&src, Some((x as i64, y as i64, cw as i64, ch as i64)), None);
                                assert_eq!(hr, 0, "{f} {x},{y} {cw}x{ch}");
                                let (whole_hr, whole_rows) = wi::copy(&clipped, None, None);
                                assert_eq!(whole_hr, 0);
                                assert_eq!(rows, whole_rows, "{f} clip/copy {x},{y} {cw}x{ch}");
                                assert_eq!(rows.len(), ch as usize);
                                let row = wi::stride(f, cw) as i64;
                                assert!(rows.iter().all(|r| r.len() == row as usize));
                                for extra in 0..2i64 {
                                    let stride = row + extra;
                                    let need = stride * (ch as i64 - 1) + row;
                                    assert_eq!(wi::copy(&src, Some((x as i64, y as i64, cw as i64, ch as i64)), Some((stride, need))).0, 0);
                                    assert_eq!(wi::copy(&src, Some((x as i64, y as i64, cw as i64, ch as i64)), Some((stride, need - 1))).0, wi::INSUFFICIENT_BUFFER);
                                }
                                assert_eq!(wi::copy(&src, Some((x as i64, y as i64, cw as i64, ch as i64)), Some((row - 1, 1 << 20))).0, wi::E_INVALIDARG);
                            }
                        }
                    }
                }
                for rect in [(-1, 0, 1, 1), (0, -1, 1, 1)] {
                    assert_eq!(wi::copy(&src, Some(rect), None).0, wi::ARITHMETIC_OVERFLOW, "{f} negative");
                }
                for rect in [(0, 0, 0, 1), (0, 0, 1, 0), (w as i64, 0, 1, 1), (0, h as i64, 1, 1), (0, 0, w as i64 + 1, 1)] {
                    assert_eq!(wi::copy(&src, Some(rect), None).0, wi::E_INVALIDARG, "{f} bad rect {rect:?}");
                }
            }
        }
    }
}

/// CreateBitmapFromMemory's structural contract on small bitmaps: exact byte layout and zero
/// dpi, the indexed palette attached exactly for indexed formats, and 8bppAlpha's byte as the
/// alpha of white.
#[test]
fn bitmap_creation_and_alpha8_are_exact_on_small_lattices() {
    for f in FMTS {
        for w in 1..=4u32 {
            for h in 1..=3u32 {
                let i = wi::bitmap(f, w, h, Some(w * 31 + h)).unwrap();
                assert_eq!((i.w, i.h, i.fmt), (w, h, *f));
                assert_eq!(i.dpi, (0.0, 0.0));
                assert_eq!(i.px.len(), wi::stride(f, w) * h as usize);
                assert_eq!(i.pal.is_some(), f.starts_with("idx"), "{f}");
                if let Some(pal) = &i.pal {
                    assert_eq!(pal.len(), 16);
                }
            }
        }
    }
    let mut a = Img::new(4, 1, "alpha8");
    a.px.copy_from_slice(&[0, 1, 128, 255]);
    let bgra = wi::wic_convert(&a, "bgra").unwrap();
    for (x, &alpha) in [0u8, 1, 128, 255].iter().enumerate() {
        assert_eq!(&bgra.px[x * 4..x * 4 + 4], &[255, 255, 255, alpha]);
    }
}

/// every byte level through the float and fixed-point conversion tables: colors use the linear
/// value of c*257, alpha c/255, gray the measured Rec.709 luma, and fixed gray the s2.13 luma.
#[test]
fn byte_float_and_grayfix_tables_are_exhaustive() {
    let mut i = Img::new(256, 4, "bgra");
    for x in 0..256u32 {
        let c = x as u8;
        i.put(x, 0, &[0, 0, c, 255]);
        i.put(x, 1, &[0, c, 0, 255]);
        i.put(x, 2, &[c, 0, 0, 255]);
        i.put(x, 3, &[c, c, c, c]);
    }
    let linear = |c: u8| wi::linear16(u16::from(c) * 257);
    let fixed = |c: u8| (f64::from(linear(c)) * 8192.0 + 0.5).floor() as i16;
    let floats = wi::wic_convert(&i, "rgbafloat").unwrap();
    let half = wi::wic_convert(&i, "rgba64half").unwrap();
    let grayf = wi::wic_convert(&i, "grayfloat").unwrap();
    let grayx = wi::wic_convert(&i, "grayfix16").unwrap();
    let f32at = |im: &Img, x: u32, y: u32, k: usize| {
        let p = im.get(x, y);
        f32::from_le_bytes(p[k * 4..k * 4 + 4].try_into().unwrap())
    };
    for x in 0..256u32 {
        let c = x as u8;
        for (y, rgb) in [(0u32, [c, 0, 0]), (1, [0, c, 0]), (2, [0, 0, c]), (3, [c, c, c])] {
            let want = [linear(rgb[0]), linear(rgb[1]), linear(rgb[2]), if y == 3 { f32::from(c) / 255.0 } else { 1.0 }];
            for k in 0..4 {
                assert_eq!(f32at(&floats, x, y, k).to_bits(), want[k].to_bits(), "float {x} {y} {k}");
                let hp = half.get(x, y);
                assert_eq!(u16::from_le_bytes([hp[k * 2], hp[k * 2 + 1]]), kikizake::model::d3d9draw::f32_to_f16(want[k]), "half {x} {y} {k}");
            }
            assert_eq!(f32at(&grayf, x, y, 0).to_bits(), wi::gray_luma(want[0], want[1], want[2]).to_bits(), "gray float {x} {y}");
            let cf = [fixed(rgb[0]), fixed(rgb[1]), fixed(rgb[2])].map(f32::from);
            let wx = ((cf[0] * 0.2126f32 + cf[1] * 0.7152f32) + cf[2] * 0.0722f32 + 0.5f32).floor() as i16;
            let gp = grayx.get(x, y);
            assert_eq!(i16::from_le_bytes([gp[0], gp[1]]), wx, "grayfix {x} {y}");
        }
    }
    let mut g = Img::new(256, 1, "gray8");
    for x in 0..256u32 { g.put(x, 0, &[x as u8]); }
    let out = wi::wic_convert(&g, "grayfix16").unwrap();
    for x in 0..256u32 {
        let p = out.get(x, 0);
        let cf = [fixed(x as u8); 3].map(f32::from);
        let wx = ((cf[0] * 0.2126f32 + cf[1] * 0.7152f32) + cf[2] * 0.0722f32 + 0.5f32).floor() as i16;
        assert_eq!(i16::from_le_bytes([p[0], p[1]]), wx, "gray8 level {x}");
    }
}

/// the encoder pixel-format negotiation matrix for all 23 WIC source formats and all seven
/// containers is the measured finite table; a natively supported format is left unchanged.
#[test]
fn encoder_negotiation_matrix_is_exhaustive() {
    fn want(cont: &str, f: &'static str) -> &'static str {
        let gray = ["bw", "gray2", "gray4", "gray8", "gray16"].contains(&f);
        let wide = ["gray16", "rgb48", "rgba64"].contains(&f);
        let straight = ["rgba", "prgba", "alpha8"].contains(&f);
        match cont {
            "bmp" => match f {
                "bw" | "idx1" => "idx1",
                "gray2" | "gray4" | "idx2" | "idx4" => "idx4",
                "gray8" | "idx8" => "idx8",
                _ if wide => "rgba64fixed",
                "bgr555" | "bgr565" | "bgr24" | "bgr32" | "bgra" | "pbgra" => f,
                _ if straight => "bgra",
                _ => "bgr24",
            },
            "png" | "tiff" => match f {
                "gray2" if cont == "tiff" => "gray4",
                "idx2" if cont == "tiff" => "idx4",
                "cmyk" if cont == "tiff" => "cmyk",
                _ if gray || wide => f,
                "bgr24" | "bgra" | "idx1" | "idx2" | "idx4" | "idx8" => f,
                "pbgra" => "bgra",
                _ if straight => "bgra",
                _ => "bgr24",
            },
            "gif" => "idx8",
            "jpeg" => match f {
                _ if gray || f == "alpha8" => "gray8",
                "cmyk" => "cmyk",
                _ => "bgr24",
            },
            "wmp" => match f {
                "bw" | "gray8" | "gray16" | "bgr555" | "bgr565" | "bgr24" | "rgb24" | "bgr32" | "bgra" | "pbgra" | "rgb48" | "rgba64" | "cmyk" => f,
                "gray2" | "gray4" | "alpha8" => "gray8",
                "rgba" => "bgra",
                "prgba" => "pbgra",
                _ => "rgb24",
            },
            "dds" => "bgra",
            _ => panic!("container"),
        }
    }
    for cont in ["bmp", "png", "tiff", "gif", "jpeg", "wmp", "dds"] {
        for &(f, _) in &wi::FORMATS[..23] {
            assert_eq!(wi::negotiate(cont, f), Some(want(cont, f)), "{cont} {f}");
            if wi::encoder_formats(cont).contains(&f) {
                assert_eq!(wi::negotiate(cont, f), Some(f), "native {cont} {f}");
            }
        }
    }
    assert_eq!(wi::negotiate("unknown", "bgra"), None);
}


/// The executor's `wconv` operation delegates to exactly the pure WIC format converter: for
/// representative byte, wide, float, fixed-point, gray, color, and alpha paths its success line,
/// target bit depth, and every copied row byte are those of `wic_convert` on the same source.
/// The conversion arithmetic itself is exhausted by the format-specific conversion laws.
#[test]
fn wconv_dispatcher_matches_the_format_converter_exactly() {
    for (from, to) in [
        ("bgr24", "bgra"),
        ("bgra", "bgr24"),
        ("gray8", "bgra"),
        ("bgra", "gray8"),
        ("gray16", "rgba64"),
        ("rgba64", "gray16"),
    ] {
        let src = img(from, 3, 2, 91);
        let converted = wi::wic_convert(&src, to).unwrap();
        let (_, rows) = wi::copy(&converted, None, None);
        let out = wicencode_run(&format!("case c\nwbits {from} 3 2 91\nwconv {to}\nwpixels\nend\n"));
        let at = out.iter().position(|l| l == "wconv 00000000").unwrap_or_else(|| panic!("no wconv {from}->{to}: {out:?}"));
        assert_eq!(out[at + 1], format!("wpixels 00000000 {}", wi::bits_of(to)), "{from}->{to}");
        for (k, row) in rows.iter().enumerate() {
            assert_eq!(out[at + 2 + k], hex_bytes(row), "{from}->{to} row {k}");
        }
    }
}

/// basic source metadata, no-source answers, ignored flip bits and palette exposure follow the
/// measured finite tables.
#[test]
fn source_metadata_errors_flipbits_and_palettes_are_exhaustive() {
    for opt in [0u32, 1, 2, 3, 4, 8, 0x10, 0x1b, 0x1c, 0x20, 0xffff_ffff] {
        let i = img("bgra", 4, 3, 11);
        assert_eq!(wi::flip(&i, opt), wi::flip(&i, opt & 0x1b), "flip {opt:#x}");
    }
    for (fmt, w, h) in [("bw", 1, 1), ("gray8", 3, 2), ("bgra", 7, 5), ("rgba64", 2, 9)] {
        let text = format!("case law\nwbits {fmt} {w} {h} 9\nwinfo\nend");
        let out = kikizake::model::run_case(&kikizake::case::parse_cases(&text)[0]).unwrap();
        assert_eq!(&out[1..], [format!("winfo 00000000 {w} {h} {fmt} 0.000 0.000")], "info {fmt}");
    }
    let text = "case law\nwinfo\nwpixels\nwscale 2 2 nn\nwflip 0\nwclip 0 0 1 1\nwconv bgra\nwcolor 0\nwsrcpal\nwencode bmp\nend";
    let out = kikizake::model::run_case(&kikizake::case::parse_cases(text)[0]).unwrap();
    assert_eq!(out, ["winfo -", "wpixels -", "wscale -", "wflip -", "wclip -", "wconv -", "wcolor -", "wsrcpal -", "wencode -"]);
    let pal: Vec<String> = (0..16u32).map(|i| {
        format!("{:08x}", (if i == 5 { 0x4000_0000 } else { 0xff00_0000 }) | (i * 17) << 16 | (255 - i * 13) << 8 | ((i * 71) & 255))
    }).collect();
    for fmt in ["idx1", "idx4", "idx8"] {
        let text = format!("case law
wbits {fmt} 3 2 9
wsrcpal
end");
        let out = kikizake::model::run_case(&kikizake::case::parse_cases(&text)[0]).unwrap();
        assert_eq!(&out[1..], &[String::from("wsrcpal 00000000 type 0 count 16 bw 0 gray 0 alpha 1"), pal.concat()], "{fmt}");
    }
    let text = "case law\nwbits bgra 3 2 9\nwsrcpal\nend";
    let out = kikizake::model::run_case(&kikizake::case::parse_cases(text)[0]).unwrap();
    assert_eq!(&out[1..], ["wsrcpal 88982f45 type 0 count 0 bw 0 gray 0 alpha 0"]);
}

/// selecting an existing decoder frame succeeds, while an index past the frames fails with
/// WINCODEC_ERR_FRAMEMISSING and leaves the current source untouched.
#[test]
fn frame_selection_and_missing_error_are_exact() {
    let px = vec![0u8; 12 * 3];
    let bmp = kikizake::generators::wicimage_bmp(40, 4, 3, 24, 0, [0; 4], 0, &[], &px, false, (0, 0));
    let hex = bmp.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let text = format!("case law\nwdecode {hex}\nwframe 0\nwinfo\nwframe 1\nwinfo\nwframe -1\nwinfo\nend");
    let out = kikizake::model::run_case(&kikizake::case::parse_cases(&text)[0]).unwrap();
    assert_eq!(out[1], "wframe 00000000");
    assert_eq!(out[2], "winfo 00000000 4 3 bgr24 96.000 96.000");
    assert_eq!(out[3], "wframe 88982f62");
    assert_eq!(out[4], out[2]);
    assert_eq!(out[5], "wframe 88982f62");
    assert_eq!(out[6], out[2]);
}

/// scaler format selection is a finite 23x5 table, and size validation follows the 32-bit row
/// and byte arithmetic-overflow rules while preserving the source on failure.
#[test]
fn scaler_format_matrix_and_size_errors_are_exhaustive() {
    fn want(f: &'static str, mode: &str) -> (&'static str, &'static str) {
        match (f, mode) {
            ("gray16", "fant") => ("grayfloat", "grayfloat"),
            ("rgba64", "fant") => ("prgbafloat", "prgbafloat"),
            ("gray16" | "rgb48" | "rgba64" | "rgba" | "alpha8" | "rgb32" | "prgba", "hqcubic") => (f, f),
            ("bw" | "gray2" | "gray4" | "gray8", _) => ("gray8", "gray8"),
            ("bgr24" | "rgb24" | "bgr32", _) => (f, f),
            ("bgra" | "rgba" | "alpha8" | "rgb32" | "prgba", _) => ("pbgra", "bgra"),
            _ => ("pbgra", "pbgra"),
        }
    }
    for f in FMTS.iter().chain(&["bgr555", "rgb24", "bgr32", "pbgra", "rgb32", "rgba", "prgba", "alpha8", "idx2"]) {
        for mode in ["nn", "linear", "cubic", "fant", "hqcubic"] {
            assert_eq!(wi::scale_formats(f, mode), want(f, mode), "{f} {mode}");
        }
    }
    for (w, h) in [(0, 1), (1, 0)] {
        let text = format!("case law\nwbits gray8 3 2 9\nwscale {w} {h} nn\nwinfo\nend");
        let out = kikizake::model::run_case(&kikizake::case::parse_cases(&text)[0]).unwrap();
        assert_eq!(&out[1..], ["wscale 80070057", "winfo 00000000 3 2 gray8 0.000 0.000"], "zero {w}x{h}");
    }
    // gray8 rows have one byte a pixel: 2^32 pixels wide overflows the row-bit arithmetic even at height 1.
    let text = "case law\nwbits gray8 3 2 9\nwscale 2147483647 1 nn\nwinfo\nend";
    let out = kikizake::model::run_case(&kikizake::case::parse_cases(text)[0]).unwrap();
    assert_eq!(&out[1..], ["wscale 80070216", "winfo 00000000 3 2 gray8 0.000 0.000"]);
    // the limits (as on windows-2025, a-kaibu/sake guest/wicscaler.golden sizes *): a row's bits and 7
    // more are past 2^31 - 1, or its bytes padded to 4 times the height are 2^32 or more
    const SIZES: [(u32, u32); 18] = [
        (1, 0x7fff_ffff), (1, 0x8000_0000), (0x8000_0000, 1), (0xffff_ffff, 1), (1, 0xffff_ffff), (1, 0x4000_0000),
        (65536, 65536), (65535, 65535), (65536, 32768), (65536, 32767), (65536, 16384), (65536, 16383), (65536, 8192), (65536, 8191),
        (0, 0xffff_ffff), (0xffff_ffff, 0), (0x8000_0000, 0), (0xffff_ffff, 0xffff_ffff),
    ];
    for (fmt, answers) in [("bw", "oooooo........iiio"), ("gray8", "ooooooo.......iiio"), ("bgr24", "oooooooooo....iiio"), ("bgra", "ooooooooooo...iiio"), ("rgba64", "ooooooooooooo.iiio")] {
        for ((w, h), answer) in SIZES.into_iter().zip(answers.chars()) {
            let text = format!("case law\nwbits {fmt} 1 1 9\nwscale {w} {h} nn\nend");
            let out = kikizake::model::run_case(&kikizake::case::parse_cases(&text)[0]).unwrap();
            let hr = match answer {
                '.' => "00000000",
                'i' => "80070057",
                _ => "80070216",
            };
            assert_eq!(out[1], format!("wscale {hr}"), "{fmt} {w}x{h}");
        }
    }
    // A valid small scale replaces the source and reports the negotiated working output format.
    let text = "case law\nwbits gray8 3 2 9\nwscale 2 2 nn\nwinfo\nend";
    let out = kikizake::model::run_case(&kikizake::case::parse_cases(&text)[0]).unwrap();
    assert_eq!(&out[1..], ["wscale 00000000", "winfo 00000000 2 2 gray8 0.000 0.000"]);
}

/// The formats the wicscale suite does not scale: Windows' own answers (windows-2025, a-kaibu/sake
/// guest/wicscaler.golden) for a 3 x 2 picture made 4 x 3: format, first row, last row.
#[test]
fn scaled_reordered_formats_are_windows_own() {
    let data: Vec<u8> = (0..48usize).map(|i| ((i * 29 + 3 + i / 9) % 256) as u8).collect();
    let hex = |b: &[u8]| b.iter().map(|b| format!("{b:02x}")).collect::<String>();
    for (fmt, mode, answer, first, last) in [
        ("rgb24", "nn", "rgb24", "03203d5a7794b1ceebb1ceeb", "bddaf715324f6c89a66c89a6"),
        ("rgb24", "linear", "rgb24", "03203d3956737a97b4b1ceeb", "bddaf754718e35526f6c89a6"),
        ("rgb24", "cubic", "rgb24", "000e2b33506d829fbcb8d5f2", "cfecff486582203d5a6b88a5"),
        ("rgb24", "fant", "rgb24", "03203d53708d94b1ceb1ceeb", "bddaf723405d4f6c896c89a6"),
        ("rgb24", "hqcubic", "rgb24", "00102d34516e84a1beb9d6f3", "d1eeff4a6784223f5c6c89a6"),
        ("bgr32", "nn", "bgr32", "03203d5a7794b1ceeb092643eb092643", "bddaf715324f6c89a6c3e0fda6c3e0fd"),
        ("bgr32", "linear", "bgr32", "03203d5a4b6885a2a25f7c99eb092643", "bddaf7156683a05d5d7a97b4a6c3e0fd"),
        ("bgr32", "cubic", "bgr32", "000e2b57447592b4ab6b88a4f3001330", "cdeaff0a59759252496b88b9a6d2efff"),
        ("bgr32", "fant", "bgr32", "03203d5a6d8aa7c4c4375471eb092643", "bddaf7153e5b787f7f9cb9d6a6c3e0fd"),
        ("bgr32", "hqcubic", "bgr32", "000f2c58457693b5ad6c89a5f5001431", "cfecff0b5b7794534b6d8abba8d4f1ff"),
        ("rgb32", "nn", "bgra", "3d2003ffb19477ff2609ebff2609ebff", "f7dabdff6c4f32ffe0c3a6ffe0c3a6ff"),
        ("rgb32", "linear", "bgra", "3d2003ff85684bff7c5fa2ff2609ebff", "f7dabdffa08366ff977a5dffe0c3a6ff"),
        ("rgb32", "cubic", "bgra", "2b0e00fe927544fe886babfe1300f3fe", "ffeacdfe927559fe886b49feefd2a6fe"),
        ("rgb32", "fant", "bgra", "3d2003ffa78a6dff5437c4ff2609ebff", "f7dabdff785b3effb99c7fffe0c3a6ff"),
        ("rgb32", "hqcubic", "rgb32", "000f2c58457693b5ad6c89a5f5001431", "cfecff0b5b7794534b6d8abba8d4f1ff"),
        ("prgba", "nn", "bgra", "ac5a085adbb793ce9022fe439022fe43", "fefefe15c9935d89e0c3a7fde0c3a7fd"),
        ("prgba", "linear", "bgra", "ac5a085ad1a376a2ce9ea4999022fe43", "fefefe15cd9c6a5dd5ac83b4e0c3a7fd"),
        ("prgba", "cubic", "bgra", "a74c0057d5ab76b4d1a4a9a46400ff30", "ffffff0ac78b5352d4a97cb9eed1b0ff"),
        ("prgba", "fant", "bgra", "ac5a085ad9b38dc4bd7cbd719022fe43", "fefefe15ca94607fdcb997d6e0c3a7fd"),
        ("prgba", "hqcubic", "prgba", "000f2c58457693b5ad6c89a5f5001431", "cfecff0b5b7794534b6d8abba8d4f1ff"),
    ] {
        let mut s = img(fmt, 3, 2, 1);
        let (row, stride) = (first.len() / 8 * 3, s.stride());
        for y in 0..2 {
            s.px[y * stride..][..row].copy_from_slice(&data[y * 24..][..row]);
        }
        let o = wi::scale(&s, 4, 3, mode).unwrap();
        let (row, stride) = (first.len() / 2, o.stride());
        assert_eq!((o.fmt, hex(&o.px[..row]).as_str(), hex(&o.px[2 * stride..][..row]).as_str()), (answer, first, last), "{fmt} {mode}");
    }
}

/// bytes matching no decoder are COMPONENTNOTFOUND, and the two encoder codecs absent from
/// windows-2025 fail at CreateEncoder with their measured distinct errors.
#[test]
fn unknown_decoders_and_missing_encoders_are_exact() {
    for hex in ["00", "8f733f97f2718791f93147a721d7e42afd206db9c33b3fe95a9dd942354570f8fb612bbe9c80c1d6"] {
        let text = format!("case law\nwdecode {hex}\nwframe 0\nwinfo\nwpixels\nend");
        let out = kikizake::model::run_case(&kikizake::case::parse_cases(&text)[0]).unwrap();
        assert_eq!(out, ["wdecode 88982f50 - frames 0", "wframe -", "winfo -", "wpixels -"], "hex {hex}");
    }
    for (cont, hr) in [("heif", "88982f8b"), ("webp", "88982f50")] {
        for explicit in [false, true] {
            let text = format!("case law\nwbits bw 5 3 9\nwencode {cont}{}\nwredecode\nwframe 0\nwinfo\nend", if explicit { " gray8" } else { "" });
            let out = kikizake::model::run_case(&kikizake::case::parse_cases(&text)[0]).unwrap();
            let fmt = if explicit { "gray8" } else { "bw" };
            assert_eq!(&out[1..], [
                format!("wencode {hr} {fmt} create"), "wredecode -".to_string(), "wframe -".to_string(), "winfo 00000000 5 3 bw 0.000 0.000".to_string()
            ], "{cont} explicit {explicit}");
        }
    }
}
