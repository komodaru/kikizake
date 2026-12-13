//! Properties of the specification itself (exhaustive where the domain is finite, property-based
//! where it is not): what must hold whatever Windows' measured details turn out to be. A model
//! change that breaks one is wrong whatever the answers say; cargo-mutants on src/model counts on
//! these together with the Windows answers to catch every mutant.
use proptest::prelude::*;
use kikizake::case::{parse_cases, parse_output, tokens};
use kikizake::model::d3d9::{all_states, Group};
use kikizake::model::gdi::{rop3, uses_d, uses_p, uses_s, Brush, Gdi, Surf};
use kikizake::model::{self, run_case};

/// the documented truth table, bit by bit, for all 256 operations and all 8 operand
/// combinations: a complete proof for the bitwise function (rop3 treats bits independently,
/// checked below on random words)
#[test]
fn rop3_is_the_truth_table() {
    for idx in 0..=255u8 {
        for k in 0..8u32 {
            let bit = |m: u32| if k & m != 0 { 1 } else { 0 };
            assert_eq!(rop3(idx, bit(4), bit(2), bit(1)) & 1, (idx as u32) >> k & 1, "op {idx:#x} operands {k:03b}");
        }
    }
    // the named operations are what windows.h says they compute
    let (p, s, d) = (0xf0f0_f0f0u32, 0xcccc_ccccu32, 0xaaaa_aaaau32);
    for (code, f) in [(0xcc, s), (0xee, s | d), (0x88, s & d), (0x66, s ^ d), (0x44, s & !d), (0x33, !s), (0x11, !(s | d)), (0xc0, p & s), (0xbb, !s | d), (0xf0, p), (0xfb, p | !s | d), (0x5a, p ^ d), (0x55, !d), (0x00, 0), (0xff, !0)] {
        assert_eq!(rop3(code, p, s, d), f, "{code:#x}");
    }
}

#[test]
fn operand_use_is_what_the_truth_table_reads() {
    for idx in 0..=255u8 {
        let flips = |which: u32| (0..8u32).any(|k| {
            let v = |m: u32| (k & m != 0) as u32;
            let (p, s, d) = (v(4), v(2), v(1));
            let (p2, s2, d2) = (p ^ (which >> 2 & 1), s ^ (which >> 1 & 1), d ^ (which & 1));
            rop3(idx, p, s, d) & 1 != rop3(idx, p2, s2, d2) & 1
        });
        assert_eq!(uses_p(idx), flips(4), "{idx:#x} P");
        assert_eq!(uses_s(idx), flips(2), "{idx:#x} S");
        assert_eq!(uses_d(idx), flips(1), "{idx:#x} D");
    }
}

/// Every one of the 32,768 cells of the default 8 bpp palette's inverse table is inspected:
/// a cell the builder writes transfers the true color exactly to the entry byte, and a cell
/// it never writes stops the transfer as unmodeled — the model never freezes a value for what
/// Windows would read from uninitialized memory. The written cells transfer in one image
/// (cell c at pixel c % 256, c / 256); the holes one pixel at a time.
#[test]
fn inverse_table_cells_are_written_or_unmodeled_exactly() {
    use kikizake::model::gdi::{default_palette, Slot};
    use kikizake::model::gdiinvcmap::{table, Cell};
    let pal = default_palette(8);
    let inv = table(&pal);
    let rgb = |c: u16| {
        let (r, g, b) = (u32::from(c >> 10 & 31), u32::from(c >> 5 & 31), u32::from(c & 31));
        (r << 3) << 16 | (g << 3) << 8 | (b << 3)
    };
    let mut written = 0u32;
    let mut holes = 0u32;
    // one transfer of every written cell at once: cell c at pixel (c % 256, c / 256), the
    // holes left black — no hole is read, so the transfer must complete
    let mut src = Surf::new(256, 128, 32, false, true, Vec::new());
    for c in 0..32768u16 {
        if inv.get(Cell(c)).is_some() {
            src.set(i32::from(c % 256), i32::from(c / 256), rgb(c));
            written += 1;
        } else {
            holes += 1;
        }
    }
    assert!(written > 0 && holes > 0, "census {written} written {holes} holes");
    let dst = Surf::new(256, 128, 8, false, true, pal.clone());
    let mut g = Gdi::new();
    g.slots[0] = Some(Slot::new(dst));
    g.slots[1] = Some(Slot::new(src));
    g.blt(0, 0, 0, 256, 128, Some((1, 0, 0)), 0xcc0020, false).unwrap();
    let out = &g.slots[0].as_ref().unwrap().s;
    for c in 0..32768u16 {
        if let Some(entry) = inv.get(Cell(c)) {
            assert_eq!(out.get(i32::from(c % 256), i32::from(c / 256)), u32::from(entry), "cell {c}");
        }
    }
    // each hole on its own: the transfer is unmodeled, never a frozen byte
    for c in 0..32768u16 {
        if inv.get(Cell(c)).is_none() {
            let mut src = Surf::new(1, 1, 32, false, true, Vec::new());
            src.set(0, 0, rgb(c));
            let dst = Surf::new(1, 1, 8, false, true, pal.clone());
            let mut g = Gdi::new();
            g.slots[0] = Some(Slot::new(dst));
            g.slots[1] = Some(Slot::new(src));
            match g.blt(0, 0, 0, 1, 1, Some((1, 0, 0)), 0xcc0020, false) {
                Err(model::Fail::Unmodeled(id)) => assert_eq!(id.as_str(), "GDI.GRAD.HOLE", "cell {c}"),
                other => panic!("hole cell {c} transferred as {other:?}"),
            }
        }
    }
}

proptest! {
    #[test]
    fn rop3_is_bitwise(idx: u8, p: u32, s: u32, d: u32, bit in 0u32..32) {
        let k = (p >> bit & 1) << 2 | (s >> bit & 1) << 1 | (d >> bit & 1);
        prop_assert_eq!(rop3(idx, p, s, d) >> bit & 1, (idx as u32) >> k & 1);
    }
}

const BPPS: &[(u32, bool)] = &[(1, false), (4, false), (8, false), (16, false), (16, true), (24, false), (32, false)];

fn surf(fmt: (u32, bool), w: i32, h: i32, seed: u32) -> Surf {
    let mut s = Surf::new(w, h, fmt.0, fmt.1, true, kikizake::model::gdi::default_palette(fmt.0));
    let mut r = kikizake::rng::XorShift32::new(seed);
    for row in s.rows.iter_mut() {
        for b in row.iter_mut() {
            *b = r.next() as u8;
        }
    }
    s
}

fn gdi_with(d: Surf, s: Surf, brush: Brush, org: (i32, i32), clip: Option<(i32, i32, i32, i32)>) -> Gdi {
    let mut g = Gdi::new();
    for (i, x) in [d, s].into_iter().enumerate() {
        let mut sl = kikizake::model::gdi::Slot::new(x);
        sl.org = org;
        sl.clip = clip.map(|c| kikizake::model::rgn::Rgn::rect(c.0, c.1, c.2, c.3));
        sl.brush = brush.clone();
        g.slots[i] = Some(sl);
    }
    g
}

/// With these operands the output byte is the operation index itself.
/// Check all indices and both memory-DC flags, then all driver words for PATCOPY.
#[test]
fn blit_codes_and_source_requirements() {
    let mut d = surf((32, false), 1, 1, 1);
    let mut s = d.clone();
    d.set(0, 0, 0xaa);
    s.set(0, 0, 0xcc);
    for index in 0..=255u32 {
        let needs_source = [0, 1, 4, 5].into_iter().any(|i| (index >> i ^ index >> (i + 2)) & 1 != 0);
        for flags in 0..4u32 {
            let code = flags << 30 | index << 16;
            for pat in [false, true] {
                let mut g = gdi_with(d.clone(), s.clone(), Brush::Solid(0xf0), (0, 0), None);
                let ok = g.blt(0, 0, 0, 1, 1, (!pat).then_some((1, 0, 0)), code, pat).unwrap();
                assert_eq!(ok, !(pat && needs_source));
                let v = g.slots[0].as_ref().unwrap().s.get(0, 0);
                assert_eq!(v & 255, if ok { index } else { 0xaa });
                if !ok {
                    assert_eq!(v, 0xaa);
                }
            }
        }
    }
    let mut g = gdi_with(d, s, Brush::Solid(0x123456), (0, 0), None);
    for low in 0..=0xffff {
        g.slots[0].as_mut().unwrap().s.set(0, 0, 0xaa);
        assert!(g.blt(0, 0, 0, 1, 1, None, 0xf00000 | low, true).unwrap());
        assert_eq!(g.slots[0].as_ref().unwrap().s.get(0, 0), 0x123456);
    }
}

/// All ordered endpoint pairs in the 3x3 grid and source offsets in [-2,2]^2.
/// Visit the original pixels by signed distance from the start, even on a self-copy.
#[test]
fn signed_copies_read_the_original_surface() {
    let grid: Vec<_> = (0..=2).flat_map(|y| (0..=2).map(move |x| (x, y))).collect();
    for &fmt in BPPS {
        let d = surf(fmt, 2, 2, 7);
        let s = surf(fmt, 2, 2, 19);
        for &(x, y) in &grid {
            for &(r, b) in &grid {
                for (dx, dy) in (-2..=2).flat_map(|i| (-2..=2).map(move |j| (i, j))) {
                    for source in 0..=1 {
                        let mut g = gdi_with(d.clone(), s.clone(), Brush::Null, (0, 0), None);
                        let mut expected = d.clone();
                        let input = if source == 0 { &d } else { &s };
                        for j in 0..2 {
                            for i in 0..2 {
                                let (u, v) = (i + dx, j + dy);
                                if (i < x) != (i < r) && (j < y) != (j < b) && (0..2).contains(&u) && (0..2).contains(&v) {
                                    expected.set(i, j, input.get(u, v));
                                }
                            }
                        }
                        assert!(g.blt(0, x, y, r - x, b - y, Some((source, x + dx, y + dy)), 0xcc0020, false).unwrap());
                        assert_eq!(g.slots[0].as_ref().unwrap().s, expected);
                    }
                }
            }
        }
    }
}

/// Decode every word using arithmetic on the channel ranges. Independently
/// check every 8-bit channel value at each position, including discarded bits.
#[test]
fn packed_color_channels() {
    for (green, radix) in [(false, 32), (true, 64)] {
        let s = surf((16, green), 1, 1, 1);
        let expand = |v: u32, n| (v % n) * 256 / n + (v % n) / (n * n / 256);
        for word in 0..=0xffff {
            let r = expand(word / (32 * radix), 32);
            let g = expand(word / 32, radix);
            let b = expand(word, 32);
            assert_eq!(s.to_rgb(word), r * 65536 + g * 256 + b);
        }
        for c in 0..256 {
            assert_eq!(s.from_rgb(c * 65536), c / 8 * 32 * radix);
            assert_eq!(s.from_rgb(c * 256), c * radix / 256 * 32);
            assert_eq!(s.from_rgb(c), c / 8);
        }
    }
    let s = surf((32, false), 1, 1, 1);
    for rgb in 0..=0xffffff {
        assert_eq!(s.from_rgb(rgb), rgb);
    }
}

/// Failure releases the previous object even if the slot was populated.
#[test]
fn failed_creations_clear_the_slot() {
    for k in 0..8 {
        let mut g = Gdi::new();
        let mut out = Vec::new();
        let op = |s: String| kikizake::case::Op { line: 1, tok: tokens(&s) };
        for w in 1..=256 {
            for h in 1..=256 {
                g.slots[k] = Some(kikizake::model::gdi::Slot::new(surf((32, false), 1, 1, 1)));
                assert!(g.op(&op(format!("dib {k} {w} {h} 2")), &mut out).unwrap());
                assert!(g.slots[k].is_none());
                assert_eq!(out, ["dib failed 0"]);
                out.clear();
            }
        }
        for mode in i8::MIN..=i8::MAX {
            g.rgns[k] = Some(kikizake::model::rgn::Rgn::rect(0, 0, 1, 1));
            assert!(g.op(&op(format!("rgn {k} poly {mode} 0 0 2 0 0 2")), &mut out).unwrap());
            let valid = matches!(mode, 1 | 2);
            assert_eq!(g.rgns[k].is_some(), valid);
            if valid {
                assert!(out.is_empty());
            } else {
                assert_eq!(out, ["rgn failed"]);
            }
            out.clear();
        }
    }
}

#[test]
fn null_brush_preserves_destination_for_pattern_ops() {
    for &fmt in BPPS {
        let d = surf(fmt, 2, 2, 19);
        let s = surf(fmt, 2, 2, 73);
        for idx in (0..=255u8).filter(|&idx| uses_p(idx)) {
            for pat in [false, true] {
                if pat && uses_s(idx) {
                    continue;
                }
                let mut g = gdi_with(d.clone(), s.clone(), Brush::Null, (0, 0), None);
                let src = (!pat).then_some((1, 0, 0));
                assert!(g.blt(0, 0, 0, 2, 2, src, u32::from(idx) << 16, pat).unwrap());
                assert_eq!(g.slots[0].as_ref().unwrap().s.rows, d.rows, "{fmt:?} {idx:#04x} {pat}");
            }
        }
    }
}

#[test]
fn hatch_tiles_repeat_at_the_brush_origin() {
    let tiles = [
        [0, 0, 0, 255, 0, 0, 0, 0],
        [16; 8],
        [1, 2, 4, 8, 16, 32, 64, 128],
        [128, 64, 32, 16, 8, 4, 2, 1],
        [16, 16, 16, 255, 16, 16, 16, 16],
        [129, 66, 36, 24, 24, 36, 66, 129],
    ];
    for (style, tile) in tiles.into_iter().enumerate() {
        let d = surf((32, false), 16, 16, 93);
        let s = surf((32, false), 1, 1, 72);
        let org = (-3, 5);
        let mut g = gdi_with(d, s, Brush::Hatch(style as i64, 0x12ab34), org, None);
        assert!(g.blt(0, 0, 0, 16, 16, None, 0xf00021, true).unwrap());
        let surface = &g.slots[0].as_ref().unwrap().s;
        for y in 0..16 {
            for x in 0..16 {
                let row = tile[(y - org.1).rem_euclid(8) as usize];
                let foreground = row & (1 << (x - org.0).rem_euclid(8)) != 0;
                assert_eq!(surface.get(x, y), if foreground { 0x12ab34 } else { 0xffffff });
            }
        }
    }
}

#[test]
fn short_mono_brush_uses_its_palette_and_wraps_phase() {
    let mut pattern = Surf::new(3, 2, 1, false, true, vec![0x91652a, 0x219c6a]);
    let tile = [[0, 0, 1], [1, 0, 0]];
    for y in 0..2 {
        for x in 0..3 {
            pattern.set(x, y, tile[y as usize][x as usize]);
        }
    }
    let d = surf((32, false), 9, 6, 19);
    let s = surf((32, false), 1, 1, 73);
    let mut g = gdi_with(d, s, Brush::Pattern(pattern), (3, 1), None);
    let slot = g.slots[0].as_mut().unwrap();
    slot.bk = 0x00ff00;
    slot.text = 0xff0000;
    assert!(g.blt(0, 0, 0, 9, 6, None, 0xf00021, true).unwrap());
    let surface = &g.slots[0].as_ref().unwrap().s;
    // The unsigned byte offset of -12 is four bytes into the repeating row.
    for y in 0..6 {
        for x in 0..9 {
            let bit = tile[(y as usize + 1) % 2][(x as usize + 1) % 3];
            assert_eq!(surface.get(x, y), if bit == 0 { 0x91652a } else { 0x219c6a });
        }
    }
}

fn arb_fmt() -> impl Strategy<Value = (u32, bool)> {
    prop::sample::select(BPPS)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]

    /// a color format's values survive the trip through a color (the palette formats: each
    /// table entry's color maps back to an entry of that color)
    #[test]
    fn colors_round_trip(fmt in arb_fmt(), v: u32) {
        let s = Surf::new(1, 1, fmt.0, fmt.1, true, kikizake::model::gdi::default_palette(fmt.0));
        let v = v & s.mask();
        if fmt.0 > 8 {
            let back = s.from_rgb(s.to_rgb(v));
            let m = if fmt.0 == 16 { 0x7fff | if fmt.1 { 0x8000 } else { 0 } } else { 0xffffff };
            prop_assert_eq!(back, v & m);
        } else {
            prop_assert_eq!(s.to_rgb(s.from_rgb(s.to_rgb(v))), s.to_rgb(v));
        }
    }

    /// BitBlt with an operation that ignores the source is PatBlt
    #[test]
    fn bitblt_without_source_is_patblt(fmt in arb_fmt(), sfmt in arb_fmt(), seed: u32, idx: u8, x in -3i32..10, y in -3i32..8, w in 0i32..12, h in 0i32..9, c in 0u32..0x1000000) {
        // (the 16 operations of P and D alone: bit p<<2|s<<1|d is bit p<<1|d of a 4-bit table)
        let t = idx & 15;
        let idx = (0..8u8).fold(0u8, |a, k| a | (t >> ((k >> 2 & 1) << 1 | (k & 1)) & 1) << k);
        prop_assert!(!uses_s(idx));
        let mut a = gdi_with(surf(fmt, 9, 6, seed), surf(sfmt, 5, 5, seed ^ 1), Brush::Solid(c), (0, 0), None);
        let mut b = a_clone(&a);
        a.blt(0, x, y, w, h, Some((1, 1, 1)), (idx as u32) << 16, false).unwrap();
        b.blt(0, x, y, w, h, None, (idx as u32) << 16, true).unwrap();
        prop_assert_eq!(&a.slots[0].as_ref().unwrap().s, &b.slots[0].as_ref().unwrap().s);
    }

    /// clipping only keeps pixels outside the clip rectangle as they were
    #[test]
    fn clipping_is_masking(fmt in arb_fmt(), seed: u32, idx: u8, x in -3i32..10, y in -3i32..8, w in 0i32..12, h in 0i32..9, cx in -2i32..10, cy in -2i32..7, cw in 0i32..12, ch in 0i32..9) {
        let clip = (cx, cy, cx + cw, cy + ch);
        let d = surf(fmt, 9, 6, seed);
        let mut clipped = gdi_with(d.clone(), surf(fmt, 9, 6, !seed), Brush::Solid(0x123456), (0, 0), Some(clip));
        let mut free = gdi_with(d.clone(), surf(fmt, 9, 6, !seed), Brush::Solid(0x123456), (0, 0), None);
        clipped.blt(0, x, y, w, h, Some((1, 2, 1)), (idx as u32) << 16, false).unwrap();
        free.blt(0, x, y, w, h, Some((1, 2, 1)), (idx as u32) << 16, false).unwrap();
        let (c, f) = (&clipped.slots[0].as_ref().unwrap().s, &free.slots[0].as_ref().unwrap().s);
        for py in 0..6 {
            for px in 0..9 {
                let inside = px >= clip.0 && px < clip.2 && py >= clip.1 && py < clip.3;
                prop_assert_eq!(c.get(px, py), if inside { f.get(px, py) } else { d.get(px, py) });
            }
        }
    }

    /// one blit is two blits of its halves (source and destination apart)
    #[test]
    fn blits_split(fmt in arb_fmt(), sfmt in arb_fmt(), seed: u32, idx: u8, x in -2i32..8, y in -2i32..6, w in 0i32..12, h in 0i32..8, cut in 0i32..12, sx in -2i32..6, sy in -2i32..6) {
        let cut = cut.min(w);
        let mk = || gdi_with(surf(fmt, 9, 6, seed), surf(sfmt, 10, 8, seed ^ 7), Brush::Pattern(surf((32, false), 3, 2, seed ^ 9)), (1, -1), None);
        let (mut one, mut two) = (mk(), mk());
        let rop = (idx as u32) << 16;
        let whole = one.blt(0, x, y, w, h, Some((1, sx, sy)), rop, false);
        let halves = two.blt(0, x, y, cut, h, Some((1, sx, sy)), rop, false)
            .and_then(|_| two.blt(0, x + cut, y, w - cut, h, Some((1, sx + cut, sy)), rop, false));
        prop_assert_eq!(&whole, &halves);
        // Undefined inverse cells can stop the two traversals at different pixels.
        match whole {
            Ok(true) => prop_assert_eq!(&one.slots[0].as_ref().unwrap().s, &two.slots[0].as_ref().unwrap().s),
            Err(model::Fail::Unmodeled(id)) => prop_assert!(matches!(id.as_str(), "GDI.GRAD.HOLE" | "GDI.FMT.NEAREST")),
            other => prop_assert!(false, "unexpected blit outcome {other:?}"),
        }
    }

    /// DSTINVERT twice changes nothing; SRCCOPY between equal formats copies the values
    #[test]
    fn involution_and_copy(fmt in arb_fmt(), seed: u32, x in -3i32..9, y in -3i32..6, w in 0i32..12, h in 0i32..9) {
        let d = surf(fmt, 9, 6, seed);
        let mut g = gdi_with(d.clone(), surf(fmt, 9, 6, !seed), Brush::Solid(0), (0, 0), None);
        g.blt(0, x, y, w, h, None, 0x550009, true).unwrap();
        g.blt(0, x, y, w, h, None, 0x550009, true).unwrap();
        prop_assert_eq!(&g.slots[0].as_ref().unwrap().s, &d);
        g.blt(0, 0, 0, 9, 6, Some((1, 0, 0)), 0xcc0020, false).unwrap();
        let s = &g.slots[1].as_ref().unwrap().s;
        for py in 0..6 {
            for px in 0..9 {
                prop_assert_eq!(g.slots[0].as_ref().unwrap().s.get(px, py), s.get(px, py));
            }
        }
    }

    /// moving the brush origin by the pattern's size draws the same
    #[test]
    fn brush_origin_is_modular(fmt in arb_fmt(), seed: u32, ox in -9i32..9, oy in -9i32..9, pw in 1i32..9, ph in 1i32..9, idx: u8) {
        prop_assume!(fmt.0 != 1);
        let pat = surf((24, false), pw, ph, seed ^ 3);
        let mut a = gdi_with(surf(fmt, 9, 6, seed), surf(fmt, 9, 6, seed), Brush::Pattern(pat.clone()), (ox, oy), None);
        let mut b = gdi_with(surf(fmt, 9, 6, seed), surf(fmt, 9, 6, seed), Brush::Pattern(pat), (ox + pw, oy - 2 * ph), None);
        let rop = if uses_s(idx) { 0xf00021 } else { (idx as u32) << 16 };
        let first = a.blt(0, -1, -1, 11, 8, None, rop, true);
        let shifted = b.blt(0, -1, -1, 11, 8, None, rop, true);
        prop_assert_eq!(&first, &shifted);
        if let Err(model::Fail::Unmodeled(id)) = first {
            prop_assert_eq!(id.as_str(), "GDI.GRAD.HOLE");
        } else {
            prop_assert_eq!(first, Ok(true));
        }
        prop_assert_eq!(&a.slots[0].as_ref().unwrap().s, &b.slots[0].as_ref().unwrap().s);
    }

    /// whatever text comes in, parsing and the models never panic
    #[test]
    fn never_panics(text in "(case [a-z]{1,3}\n|end\n|(dib|fill|poke|dump|brush|patblt|bitblt|text|bk|org|clip|noclip|device|rs|tss|ss|sb|device11|blend|depth|raster|sampler)( (-?[0-9]{1,4}|0x[0-9a-f]{1,8}|#[0-9a-f]{6}|solid|dib|hatch|null|get|set|begin|end|create|apply|capture|release|td|bu|565|check|nodesc)){0,9}\n){0,40}") {
        let cases = parse_cases(&text);
        for c in &cases {
            let _ = run_case(c);
        }
        let out = model::run("x", &cases);
        prop_assert_eq!(parse_output(&out).cases.len(), cases.len());
        for l in text.lines() {
            let _ = tokens(l);
        }
    }
}

fn a_clone(g: &Gdi) -> Gdi {
    let mut n = Gdi::new();
    n.slots = g.slots.clone();
    n
}

/// the state block types: pixel and vertex states together are every state but the ALL-only
/// ones, the two only meet in the states documented in both lists
#[test]
fn state_block_groups_partition() {
    let s = all_states();
    let all = s.len();
    let pixel = s.iter().filter(|x| matches!(x.2, Group::Pixel | Group::Both)).count();
    let vertex = s.iter().filter(|x| matches!(x.2, Group::Vertex | Group::Both)).count();
    let both = s.iter().filter(|x| x.2 == Group::Both).count();
    let only_all = s.iter().filter(|x| x.2 == Group::All).count();
    let nowhere = s.iter().filter(|x| x.2 == Group::Nowhere).count();
    assert_eq!(pixel + vertex - both + only_all + nowhere, all);
    // SHADEMODE, FOGSTART, FOGEND, FOGDENSITY; TEXCOORDINDEX, TEXTURETRANSFORMFLAGS of 8 stages
    assert_eq!(both, 4 + 16);
    // D3DTSS_CONSTANT of 8 stages
    assert_eq!(nowhere, 8);
    // DMAPOFFSET of 21 samplers
    assert_eq!(only_all, 21);
}

/// D3D9 state machine: a D3DSBT_ALL block made at any point and applied after any sets brings
/// back every state; capture right after apply changes nothing
#[test]
fn state_blocks_restore() {
    use kikizake::case::Case;
    let mut r = kikizake::rng::XorShift32::new(5);
    for _ in 0..30 {
        let text = {
            let mut t = String::from("case x\ndevice\n");
            let st = all_states();
            for _ in 0..r.range(0, 20) {
                if let kikizake::model::d3d9::Key::Rs(i) = r.pick(&st).0 {
                    t += &format!("rs set {i} {}\n", r.next() % 1000);
                }
            }
            t += "sb create 0 1\n";
            for _ in 0..r.range(0, 40) {
                if let kikizake::model::d3d9::Key::Rs(i) = r.pick(&st).0 {
                    t += &format!("rs set {i} {}\n", r.next() % 1000);
                }
            }
            t
        };
        let get_all: String = (0..256).map(|i| format!("rs get {i}\n")).collect();
        let before = parse_cases(&format!("{}{get_all}", text.split("sb create 0 1").next().unwrap()));
        let after = parse_cases(&format!("{text}sb apply 0\nsb capture 0\nsb apply 0\n{get_all}"));
        let a: Case = before[0].clone();
        let b: Case = after[0].clone();
        let (x, y) = (run_case(&a).unwrap(), run_case(&b).unwrap());
        assert_eq!(x[1..], y[1..]);
    }
}

// Direct3D 11 state objects

use kikizake::model::d3d11::{normalize, Kind};

#[test]
fn state_identity_distinguishes_zero_signs() {
    for (kind, fields) in [(Kind::Raster, &[4, 5][..]), (Kind::Sampler, &[4, 7, 8, 9, 10, 11, 12][..])] {
        let mut base = kikizake::generators::d3d11_base(kind);
        if kind == Kind::Sampler {
            base[1] = 4;
            base[12] = 0;
        }
        let lines: Vec<_> = (0..(1 << fields.len())).map(|mask| {
            let mut d = base.clone();
            for (bit, &field) in fields.iter().enumerate() {
                d[field] = if (mask >> bit) & 1 == 0 { 0 } else { 0x8000_0000 };
            }
            let words: Vec<_> = d.iter().map(|word| format!("{word:#x}")).collect();
            format!("{} {}", kind.name(), words.join(" "))
        }).collect();
        for (a, first) in lines.iter().enumerate() {
            for (b, second) in lines.iter().enumerate() {
                let script = format!("case sign\ndevice11\n{first}\n{second}\n{first}\n{second}\nend\n");
                let cases = parse_cases(&script);
                let out = run_case(&cases[0]).unwrap();
                assert!(out[1].ends_with(" same -"));
                assert!(out[2].ends_with(if a == b { " same 0" } else { " same -" }));
                assert!(out[3].ends_with(" same 0"));
                assert!(out[4].ends_with(if a == b { " same 0" } else { " same 1" }));
            }
        }
    }
}





/// Direct3D 11 blend-state validation: byte write masks, Boolean normalization, blend/op
/// enumeration boundaries, alpha factors, dual-source factors by target, disabled-target
/// normalization, and the shared target copy.
#[test]
fn d3d11_blend_validation_follows_the_target_rules() {
    let base = kikizake::generators::d3d11_base(Kind::Blend);
    for field in [0, 1, 2] {
        for v in [0, 1, 2, u32::MAX] {
            let mut d = base.clone();
            d[field] = v;
            let n = normalize(Kind::Blend, &d).unwrap();
            assert_eq!(n[field], u32::from(v != 0), "bool field {field} value {v}");
        }
    }
    for independent in [0, 1] {
        let used = if independent == 0 { 1 } else { 8 };
        for target in 0..used {
            for mask in 0..=255u32 {
                let mut d = base.clone();
                d[1] = independent;
                d[2 + target * 8 + 7] = mask;
                assert_eq!(normalize(Kind::Blend, &d).is_some(), mask <= 0xf, "independent {independent} target {target} mask {mask}");
            }
        }
    }
    let blend = |v: u32| matches!(v, 1..=11 | 14..=19);
    let alpha_color = |v: u32| matches!(v, 3 | 4 | 9 | 10 | 16 | 17);
    for field in [1, 2, 4, 5] {
        for v in 0..=20u32 {
            let mut d = base.clone();
            d[2] = 1;
            d[2 + field] = v;
            let want = blend(v) && !(field >= 4 && alpha_color(v));
            assert_eq!(normalize(Kind::Blend, &d).is_some(), want, "blend field {field} value {v}");
        }
    }
    for field in [3, 6] {
        for v in 0..=6u32 {
            let mut d = base.clone();
            d[2] = 1;
            d[2 + field] = v;
            assert_eq!(normalize(Kind::Blend, &d).is_some(), (1..=5).contains(&v), "op field {field} value {v}");
        }
    }
    for target in [0, 1] {
        for field in [1, 2, 4, 5] {
            for v in 16..=19u32 {
                let mut d = base.clone();
                d[1] = 1;
                d[10..18].copy_from_slice(&base[2..10]);
                d[2] = 1;
                d[10] = 1;
                d[2 + target * 8 + field] = v;
                let want = target == 0 && !(field >= 4 && alpha_color(v));
                assert_eq!(normalize(Kind::Blend, &d).is_some(), want, "target {target} field {field} src1 value {v}: {d:02x?}");
            }
        }
    }
    let mut d = base.clone();
    d[2] = 0;
    for v in &mut d[3..9] {
        *v = u32::MAX;
    }
    d[9] = 0xf;
    let n = normalize(Kind::Blend, &d).unwrap();
    assert_eq!(&n[3..9], [2, 1, 1, 2, 1, 1], "disabled target normalization");
    let mut d = base.clone();
    d[2] = 1;
    for v in &mut d[10..18] {
        *v = u32::MAX;
    }
    let n = normalize(Kind::Blend, &d).unwrap();
    for target in 1..8 {
        assert_eq!(n[2 + target * 8..10 + target * 8], n[2..10], "shared target {target}");
    }
}

/// Direct3D 11 device creation, validation-only calls, NULL descriptions and object identity,
/// enumerated over all four state-object kinds.
#[test]
fn d3d11_device_check_nodesc_and_dedup_follow_creation() {
    for kind in Kind::ALL {
        let valid = kikizake::generators::d3d11_base(kind);
        let mut invalid = valid.clone();
        match kind {
            Kind::Blend => { invalid[2] = 1; invalid[9] = 0x1f; }
            Kind::Depth => invalid[1] = 2,
            Kind::Raster => invalid[0] = 0,
            Kind::Sampler => invalid[1] = 0,
        }
        let words = |d: &[u32]| d.iter().map(|w| format!("{w:#x}")).collect::<Vec<_>>().join(" ");
        let input = format!(
            "case p\ndevice11\n{k} nodesc\n{k} check {valid}\n{k} {valid}\n{k} {valid}\n{k} check {invalid}\nend\n",
            k = kind.name(), valid = words(&valid), invalid = words(&invalid)
        );
        let cases = parse_cases(&input);
        let out = run_case(&cases[0]).unwrap();
        assert_eq!(out[0], "device11 ok");
        assert_eq!(out[1], format!("{} hr 80070057", kind.name()));
        assert_eq!(out[2], format!("{} hr 00000001", kind.name()));
        assert!(out[3].ends_with(" same -"), "{}: {}", kind.name(), out[3]);
        assert!(out[4].ends_with(" same 2"), "{}: {}", kind.name(), out[4]);
        assert_eq!(out[5], format!("{} hr 80070057", kind.name()));
    }
}

/// Direct3D 11 sampler validation over the whole 9-bit filter field and the finite enumeration
/// boundaries: addresses, anisotropy, comparison filters, floating-point bias/LOD and border use.
#[test]
fn d3d11_sampler_validation_follows_the_filter_and_float_rules() {
    let base = kikizake::generators::d3d11_base(Kind::Sampler);
    let valid_low = [0, 1, 4, 5, 0x10, 0x11, 0x14, 0x15, 0x55];
    for filter in 0..=0x1ffu32 {
        let mut d = base.clone();
        d[0] = filter;
        assert_eq!(normalize(Kind::Sampler, &d).is_some(), valid_low.contains(&(filter & 0x7f)), "filter {filter:x}");
    }
    for field in 1..4 {
        for v in 0..=6u32 {
            let mut d = base.clone();
            d[field] = v;
            assert_eq!(normalize(Kind::Sampler, &d).is_some(), (1..=5).contains(&v), "address field {field} value {v}");
        }
    }
    for filter in [0x15, 0x55] {
        for v in [0, 1, 16, 17, u32::MAX] {
            let mut d = base.clone();
            d[0] = filter;
            d[5] = v;
            let n = normalize(Kind::Sampler, &d);
            assert_eq!(n.is_some(), v <= 16, "filter {filter:x} aniso {v}");
            if let Some(n) = n {
                assert_eq!(n[5], if filter == 0x55 { v } else { 0 });
            }
        }
    }
    for filter in [0x15, 0x95] {
        for v in 0..=9u32 {
            let mut d = base.clone();
            d[0] = filter;
            d[6] = v;
            let n = normalize(Kind::Sampler, &d);
            assert_eq!(n.is_some(), filter == 0x15 || (1..=8).contains(&v), "filter {filter:x} cmp {v}");
            if let Some(n) = n {
                assert_eq!(n[6], if filter == 0x15 { 1 } else { v });
            }
        }
    }
    for bias in [-17.0f32, -16.0, -15.99, 0.0, 15.99, 16.0, f32::INFINITY, f32::NAN] {
        let mut d = base.clone();
        d[4] = bias.to_bits();
        assert_eq!(normalize(Kind::Sampler, &d).is_some(), (-16.0..=15.99).contains(&bias), "bias {bias}");
    }
    for field in [11, 12] {
        for bits in [0, 0x7f80_0000, 0x7fc0_0000] {
            let mut d = base.clone();
            d[field] = bits;
            assert_eq!(normalize(Kind::Sampler, &d).is_some(), !f32::from_bits(bits).is_nan(), "lod field {field} bits {bits:08x}");
        }
    }
    let mut d = base.clone();
    d[11] = 0x4000_0000;
    d[12] = 0;
    assert!(normalize(Kind::Sampler, &d).is_some(), "MinLOD over MaxLOD is accepted");
    let mut d = base.clone();
    d[7..11].fill(0x3f80_0000);
    let n = normalize(Kind::Sampler, &d).unwrap();
    assert_eq!(&n[7..11], [0; 4], "border cleared without ADDRESS_BORDER");
}

/// Direct3D 11 rasterizer validation: fill/cull enumeration ranges, Boolean normalization,
/// NaN clamps, and NaN versus infinite slope-scaled bias.
#[test]
fn d3d11_raster_validation_follows_the_float_and_enum_rules() {
    let base = kikizake::generators::d3d11_base(Kind::Raster);
    for fill in 0..=5u32 {
        for cull in 0..=5u32 {
            let mut d = base.clone();
            d[0] = fill;
            d[1] = cull;
            assert_eq!(normalize(Kind::Raster, &d).is_some(), (2..=3).contains(&fill) && (1..=3).contains(&cull), "fill {fill} cull {cull}");
        }
    }
    for field in [2, 6, 7, 8, 9] {
        for v in [0, 1, 2, u32::MAX] {
            let mut d = base.clone();
            d[field] = v;
            let n = normalize(Kind::Raster, &d).unwrap();
            assert_eq!(n[field], u32::from(v != 0), "bool field {field} value {v}");
        }
    }
    for bits in [0, 0x8000_0000, 0x7f80_0000, 0xff80_0000, 0x7f80_0001, 0x7fc0_0000, 0xffc0_0000] {
        let mut d = base.clone();
        d[4] = bits;
        assert_eq!(normalize(Kind::Raster, &d).is_some(), !f32::from_bits(bits).is_nan(), "clamp {bits:08x}");
    }
    for bits in [0, 0x8000_0000, 0x7f80_0000, 0xff80_0000, 0x7f80_0001, 0x7fc0_0000, 0xffc0_0000] {
        let mut d = base.clone();
        d[5] = bits;
        let n = normalize(Kind::Raster, &d);
        assert_eq!(n.is_some(), !f32::from_bits(bits).is_nan(), "slope {bits:08x}");
        if let Some(n) = n {
            assert_eq!(n[5], bits);
        }
    }
}

/// Direct3D 11 depth/stencil validation at the enumeration boundaries: Boolean normalization,
/// the write mask and comparison/stencil-operation ranges, and the exact disabled-state descriptions.
#[test]
fn d3d11_depth_validation_follows_the_enumeration_boundaries() {
    let base = kikizake::generators::d3d11_base(Kind::Depth);
    for field in [0, 3] {
        for v in [0, 1, 2, u32::MAX] {
            let mut d = base.clone();
            d[3] = 1;
            d[field] = v;
            let n = normalize(Kind::Depth, &d).unwrap();
            assert_eq!(n[field], u32::from(v != 0), "bool field {field} value {v}");
        }
    }
    for v in [0, 1, 2, u32::MAX] {
        let mut d = base.clone();
        d[1] = v;
        assert_eq!(normalize(Kind::Depth, &d).is_some(), v <= 1, "write mask {v}");
    }
    for depth in [0, 1] {
        for func in 0..=9u32 {
            let mut d = base.clone();
            d[0] = depth;
            d[2] = func;
            let n = normalize(Kind::Depth, &d);
            assert_eq!(n.is_some(), depth == 0 || (1..=8).contains(&func), "depth {depth} func {func}");
            if let Some(n) = n {
                assert_eq!(n[1], 1);
                assert_eq!(n[2], if depth == 0 { 2 } else { func });
            }
        }
    }
    for stencil in [0, 1] {
        for field in 5..13 {
            for v in 0..=9u32 {
                let mut d = base.clone();
                d[3] = stencil;
                d[field] = v;
                let n = normalize(Kind::Depth, &d);
                assert_eq!(n.is_some(), stencil == 0 || (1..=8).contains(&v), "stencil {stencil} field {field} value {v}");
                if let Some(n) = n {
                    let off_default = [1, 1, 1, 8][(field - 5) % 4];
                    assert_eq!(n[field], if stencil == 0 { off_default } else { v });
                }
            }
        }
    }
    let mut d = base.clone();
    d[0] = 0;
    d[1] = 0;
    d[2] = u32::MAX;
    d[3] = 1;
    d[6] = 8;
    d[10] = 8;
    let n = normalize(Kind::Depth, &d).unwrap();
    assert_eq!((n[1], n[2], n[6], n[10]), (1, 2, 1, 1));
}

/// a description near the valid ones: the base with some words from the generators' pools, or
/// any word
fn arb_desc(k: Kind) -> impl Strategy<Value = Vec<u32>> {
    let n = k.words();
    proptest::collection::vec((0..n, prop_oneof![0u32..24, any::<u32>(), prop::sample::select(kikizake::generators::d3d11_floats())]), 0..6).prop_map(move |ch| {
        let mut d = kikizake::generators::d3d11_base(k);
        for (at, v) in ch {
            d[at] = v;
        }
        d
    })
}

fn arb_kind() -> impl Strategy<Value = Kind> {
    prop::sample::select(Kind::ALL.to_vec())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    /// what GetDesc gives is a description the runtime accepts as it is
    #[test]
    fn normalization_is_idempotent((k, d) in arb_kind().prop_flat_map(|k| (Just(k), arb_desc(k)))) {
        if let Some(n) = normalize(k, &d) {
            prop_assert_eq!(normalize(k, &n), Some(n.clone()));
        }
    }

    /// the parts the documentation says are not used do not change anything: targets past 0
    /// without IndependentBlendEnable, a disabled target's blends, a disabled stencil, the
    /// comparison function of a non-comparison filter, the border color without BORDER
    #[test]
    fn unused_parts_are_ignored((k, d) in arb_kind().prop_flat_map(|k| (Just(k), arb_desc(k))), junk in proptest::collection::vec(any::<u32>(), 66)) {
        let mut e = d.clone();
        match k {
            Kind::Blend if d[1] == 0 => e[10..66].copy_from_slice(&junk[10..66]),
            Kind::Blend if d[2] == 0 => e[3..9].copy_from_slice(&junk[3..9]),
            Kind::Depth if d[3] == 0 => e[4..13].copy_from_slice(&junk[4..13]),
            Kind::Depth if d[0] == 0 => e[2] = junk[2],
            Kind::Sampler if d[0] & 0x180 != 0x80 && !d[1..4].contains(&4) => {
                e[6] = junk[6];
                e[7..11].copy_from_slice(&junk[7..11]);
            }
            _ => return Ok(()),
        }
        prop_assert_eq!(normalize(k, &d), normalize(k, &e));
    }

    /// validation only (ppState NULL) answers as creation does; equal descriptions give the
    /// same object, and an object is never the same as one of another kind
    #[test]
    fn check_create_and_same_agree((k, d) in arb_kind().prop_flat_map(|k| (Just(k), arb_desc(k)))) {
        let line = |check: bool| {
            let w: Vec<String> = d.iter().map(|w| format!("{w:#x}")).collect();
            format!("{}{} {}\n", k.name(), if check { " check" } else { "" }, w.join(" "))
        };
        let other = Kind::ALL[(k as usize + 1) % 4];
        let ow: Vec<String> = kikizake::generators::d3d11_base(other).iter().map(|w| format!("{w:#x}")).collect();
        let text = format!("case p\ndevice11\n{}{}{} {}\n{}end\n", line(true), line(false), other.name(), ow.join(" "), line(false));
        let c = &parse_cases(&text)[0];
        let out = run_case(c).unwrap();
        let ok = normalize(k, &d).is_some();
        prop_assert_eq!(&out[1], &format!("{} hr {:08x}", k.name(), if ok { 1u32 } else { 0x8007_0057 }));
        if ok {
            prop_assert!(out[2].ends_with(" same -"));
            prop_assert!(out[3].ends_with(" same -"));
            prop_assert!(out[4].ends_with(" same 1"), "{}", out[4]);
        } else {
            prop_assert!(out[4].contains(" hr 80070057"));
        }
    }
}

mod pairs;

/// An empty side must fail even when the comparison loop would run zero times.
#[test]
fn pair_comparisons_reject_missing_results() {
    for (left, right) in [(0, 1), (1, 0), (3, 2), (2, 3)] {
        assert!(std::panic::catch_unwind(|| pairs::zip_eq(0..left, 0..right).count()).is_err());
    }
    assert_eq!(pairs::zip_eq(0..2, 3..5).collect::<Vec<_>>(), [(0, 3), (1, 4)]);
}

