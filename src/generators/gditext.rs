//! The text suite: fonts (metrics, faces, widths, glyphs) and text drawn into DIB sections.
use super::*;

/// a font the suite writes (rectangle glyphs, every table field chosen, as the dwrite suite's):
/// AddFontMemResourceEx of its file and CreateFontA by its family. Windows' own fonts are not
/// asked: what they measure and draw is their own data, not GDI's rules
fn mem_font(seed: u32, h: i64, wt: i64, it: i64) -> String {
    let f = super::dwrite::font(seed);
    let hex: String = f.bytes().iter().map(|b| format!("{b:02x}")).collect();
    format!("memfont {hex}\nfont 0 {h} 0 0 {wt} {it} 3 {}", f.family)
}

/// strings of the characters the suite's fonts map (and '_', a space)
const TEXTS: &[&str] = &["ABab", "Ab_01", "a-b", "E0D1", "BAD", "-_-", "e", "CAB_E"];

pub fn text() -> String {
    let mut s = String::from("# kikizake suite text: GDI fonts and text (SPEC.md). Made by `kikizake gen text`.\n");
    let mut r = XorShift32::new(0x7e47_0000);
    // the DC's defaults (the System font), text alignment and character extra
    writeln!(s, "case state\ndib 0 8 8 32\nalign 0 24\nalign 0 0\nalign 0 1\nextra 0 3\nextra 0 -2\nextra 0 0\nend");
    writeln!(s, "case defaults\ndib 0 8 8 32\nalign 0 24\nalign 0 0\nextra 0 3\nextra 0 0\nobjtype 0 font\nend");
    // text drawn: TextOut and ExtTextOut, opaque and transparent, every alignment, clipping,
    // in one of 8 fonts (italic: the last two)
    for i in 0..80 {
        writeln!(s, "case mdraw-{i}");
        let fi = r.range(0, 7);
        let bpp = *r.pick(&[1, 8, 32]);
        let (h, wt) = (r.range(-16, -8), *r.pick(&[400, 700]));
        writeln!(s, "dib 0 48 20 {bpp}\n{}", mem_font(0x7e47_3000 + fi as u32, h, wt, if fi >= 6 { 1 } else { 0 }));
        writeln!(s, "text 0 #ffffff\nbk 0 #{:06x}\nbkmode 0 {}", if bpp == 1 { 0 } else { r.next() & 0xffffff }, r.range(1, 2));
        if r.chance(2) {
            writeln!(s, "align 0 {}", *r.pick(&[0, 2, 6, 8, 24, 1, 9, 26]));
        }
        let t = *r.pick(&TEXTS[..6]);
        let (x, y) = (r.range(-4, 40), r.range(-4, 18));
        if r.chance(2) {
            writeln!(s, "textout 0 {x} {y} {t}");
        } else {
            let (a, b) = (r.range(-2, 30), r.range(-2, 14));
            writeln!(s, "exttext 0 {x} {y} {} {a} {b} {} {} {t}", *r.pick(&[0, 2, 4, 6]), a + r.range(0, 30), b + r.range(0, 14));
        }
        writeln!(s, "getpos 0\ndump 0\nend");
    }
    // ExtTextOut with no text: only the rectangle (ETO_OPAQUE fills it with the background color)
    for i in 0..24 {
        let (a, b) = (r.range(-3, 10), r.range(-3, 8));
        writeln!(s, "case opaque-{i}\ndib 0 12 8 32\nfill 0 {}\nbk 0 #{:06x}\nexttext 0 {} {} {} {a} {b} {} {}\ndump 0\nend", r.next(), r.next() & 0xffffff, r.range(0, 5), r.range(0, 5), *r.pick(&[0, 2, 4, 6]), a + r.range(-2, 10), b + r.range(-2, 8));
    }
    // TA_UPDATECP: the current position moves with the text
    writeln!(s, "case updatecp\ndib 0 64 16 1\n{}\nalign 0 1\nmoveto 0 2 2\ntextout 0 0 0 ab\ngetpos 0\ntextout 0 0 0 AB\ngetpos 0\nexttext 0 0 0 0 0 0 0 0 E-\ngetpos 0\ndump 0\nend", mem_font(0x7e47_3fff, -11, 400, 0));
    // the opaque mode's fill measured pure: the text in the background's own colour (nothing
    // of the glyphs shows), the shapes of the rectangle for spaces and for ink, upright, bold
    // and italic, plus the extents of the same strings for the width's arithmetic
    for i in 0..24u32 {
        let fi = i % 8;
        let (h, wt) = (*r.pick(&[-8, -11, -14, -16]), *r.pick(&[400, 700]));
        let t = *r.pick(&["___", "ABab", "a-b", "-", "e"]);
        let al = *r.pick(&[0, 0, 0, 2, 6, 8, 24]);
        writeln!(s, "case fillprobe-{i}
dib 0 64 24 32
{}
text 0 #336699
bk 0 #336699
bkmode 0 2
align 0 {al}
extent 0 {t}
textout 0 20 4 {t}
metrics 0
dump 0
end", mem_font(0x7e47_3000 | fi, h, wt, if fi >= 6 { 1 } else { 0 }));
    }
    // fonts made for the suite (rectangle glyphs, every table field chosen, as the dwrite
    // suite's), added with AddFontMemResourceEx and taken by their family name: what GDI
    // measures and draws from a font's own tables (their own stream)
    let mut r = XorShift32::new(0x7e47_f0f0);
    let mut glyphs = String::new();
    for i in 0..48 {
        let f = super::dwrite::font(0x7e47_1000 + i);
        let fam = &f.family;
        let hex: String = f.bytes().iter().map(|b| format!("{b:02x}")).collect();
        let h = *r.pick(&[-8, -9, -11, -12, -13, -16, -20, -32, 10, 13, 16, 24, 0]);
        let wt = *r.pick(&[400, 400, 700]);
        let font = format!("memfont {hex}\nfont 0 {h} 0 0 {wt} 0 3 {fam}");
        writeln!(s, "case mfont-{i}\ndib 0 40 24 32\n{font}\nface 0\nmetrics 0\nwidths 0 32 98\nabc 0 48 69\nextent 0 ABab01\nextentex 0 30 ABCDE\nend");
        // (the same font drawn: its glyphs' outlines and bitmaps, and TextOut)
        writeln!(glyphs, "case mglyph-{i}\ndib 0 40 24 32\n{font}");
        for ch in [b'A', b'b', b'0', b' '] {
            for fmt in [0, 1, 6] {
                writeln!(glyphs, "glyph 0 {ch} {fmt}");
            }
        }
        writeln!(glyphs, "text 0 #ffffff\nbk 0 #000000\nbkmode 0 1\ntextout 0 {} {} ABab01-\ndump 0\nend", r.range(-2, 6), r.range(-2, 8));
    }
    s += &glyphs;
    // measuring with character extra and italic; the gray levels GGO_GRAY2 and GGO_GRAY4
    let mut r = XorShift32::new(0x7e47_e0e0);
    for i in 0..32 {
        let h = *r.pick(&[-8, -11, -13, -16, -20, 12, 16, 0]);
        let (wt, it) = (*r.pick(&[400, 400, 700]), if r.chance(2) { 1 } else { 0 });
        let extra = r.range(-3, 5);
        writeln!(s, "case mext-{i}\ndib 0 40 24 32\n{}\nmetrics 0\nwidths 0 32 98\nabc 0 48 69\nextent 0 ABab01\nextra 0 {extra}\nextent 0 ABab01\nextentex 0 30 ABCDE\nextent 0 _\nend", mem_font(0x7e47_2000 + i, h, wt, it));
        writeln!(s, "case mgray-{i}\ndib 0 40 24 32\n{}", mem_font(0x7e47_2000 + i, h, wt, it));
        for ch in [b'A', b'b', b'0', b' '] {
            for fmt in [1, 4, 5, 6] {
                writeln!(s, "glyph 0 {ch} {fmt}");
            }
        }
        writeln!(s, "end");
    }
    // the single glyph's opaque fill width against the ink the same string shows transparent:
    // one font, one height at a time, the string's shape varied ('e' repeated, spaced, mixed)
    for (i, (h, wt, it, t, bkmode)) in [
        (-11, 400, 1, "e", 2), (-11, 400, 1, "e", 1),
        (-11, 400, 1, "ee", 2), (-11, 400, 1, "ee", 1),
        (-11, 400, 1, "eee", 2), (-11, 400, 1, "eeee", 2),
        (-11, 400, 1, "e ", 2), (-11, 400, 1, " e", 2),
        (-11, 400, 1, "Ae", 2), (-11, 400, 1, "eA", 2),
        (-16, 400, 1, "e", 2), (-16, 400, 1, "e", 1),
        (-11, 700, 1, "e", 2), (-11, 700, 1, "e", 1),
        (-8, 400, 1, "e", 2), (-8, 400, 1, "e", 1),
        (-11, 400, 0, "e", 2), (-11, 400, 0, "e", 1),
    ].iter().enumerate() {
        writeln!(s, "case fill2-{i}
dib 0 64 24 32
{}
text 0 #336699
bk 0 #336699
bkmode 0 {bkmode}
extent 0 {t}
textout 0 20 8 {t}
metrics 0
dump 0
end", mem_font(0x7e47_3006, *h, *wt, *it));
    }
    // the italic dropout against the height's scaling: one font and glyph, heights in a sweep
    for (i, h) in [-8, -9, -10, -11, -12, -13, -14, -15, -16, -20].iter().enumerate() {
        writeln!(s, "case sweep-{i}\ndib 0 40 24 32\n{}", mem_font(0x7e47_3006, *h, 400, 1));
        for ch in [b'A', b'b'] {
            for fmt in [1, 4] {
                writeln!(s, "glyph 0 {ch} {fmt}");
            }
        }
        writeln!(s, "end");
    }
    // the em's 16.16 rounding, upright beside italic: the same font and request but for
    // lfItalic, at cell heights 1..60 and em heights -1..-60
    let heights = [-1, -2, -3, -5, -7, -9, -11, -13, -17, -23, -31, -47, -59, -60, 1, 2, 3, 5, 7, 11, 17, 23, 37, 59, 60];
    let faces = [0x7e47_4000u32, 0x7e47_4001, 0x7e47_4002, 0x7e47_4003, 0x7e47_4004];
    for (i, (h, face)) in heights.iter().zip(faces.into_iter().cycle()).enumerate() {
        for wt in [400, 700] {
            for it in [0, 1] {
                // (the italic's box is compared up to 40 pixels, GDI.TEXT.ITALIC)
                let abc = if it == 0 || (-40..=40).contains(h) { "abc 0 48 69\n" } else { "" };
                writeln!(s, "case emit-{i}-{wt}-{it}\ndib 0 8 8 32\n{}\nmetrics 0\nwidths 0 32 98\n{abc}extent 0 ABab01\nend", mem_font(face, *h, wt, it));
            }
        }
    }
    // where a small glyph falls outside the cell, upright against italic: (font, height) pairs
    // at which the row test and the font-unit edge test answer differently
    let edges: [(u32, i64); 41] = [
        (2656, 3), (2, -1), (10, -1), (18, -1), (24, -1), (33, -1), (42, -1), (80, -1), (81, -1), (90, -1), (100, -1),
        (25, 8), (27, 2), (28, 2), (29, 4), (45, 3), (48, 2), (54, 2), (56, 2), (63, 2), (66, 3),
        (159, -1), (319, -1), (322, -1), (374, -1), (380, -1), (616, -1), (667, -1), (674, -1), (681, -1), (103, -1),
        (773, 1), (795, 1), (811, 1), (925, 1), (954, 1), (1010, 1), (1112, 1), (1134, 1), (1137, 1), (1181, 1),
    ];
    for (i, (face, h)) in edges.iter().enumerate() {
        for it in [0, 1] {
            writeln!(s, "case edge-{i}-{it}\ndib 0 8 8 32\n{}\nmetrics 0\nwidths 0 97 102\nabc 0 97 102\nend", mem_font(0x5eed_0000 | face, *h, 400, it));
        }
    }
    // bold at 51 ppem and above from a height under 40, upright against italic
    let thick: [(u32, i64); 18] = [
        (255, 26), (840, 35), (21, 35), (46, 39), (64, 36), (74, 39), (76, 34), (109, 39), (119, 35),
        (137, 32), (143, 31), (159, 19), (170, 37), (178, 38), (179, 39), (180, 33), (186, 32), (209, 34),
    ];
    for (i, (face, h)) in thick.iter().enumerate() {
        for it in [0, 1] {
            // (these fonts' italic boxes are cut at the font's sides, GDI.TEXT.ITALIC)
            let cut = it == 1 && [840, 46, 74, 109, 137, 143, 179].contains(face);
            let abc = if cut { "" } else { "abc 0 48 70\n" };
            writeln!(s, "case thick-{i}-{it}\ndib 0 8 8 32\n{}\nmetrics 0\nwidths 0 48 70\n{abc}end", mem_font(0x5eed_0000 | face, *h, 700, it));
        }
    }
    s
}
