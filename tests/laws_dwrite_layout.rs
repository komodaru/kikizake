//! IDWriteTextLayout's lines and clusters without fallback (spec/dwrite.txt DW.LAYOUT.LINE,
//! WRAP, EMERGENCY, CLUSTERS, DEPTH, NEWLINE, TAB) over every text of up to 5 characters of an alphabet of
//! letters, a space, a hyphen, a no-break space, a digit, Hebrew and a supplementary character,
//! at 4 line widths, wrapping and not, in 4 fonts (kind exhaustive). The breaks and levels are
//! the line break and bidi analyses' (laws_dwrite.rs), the face's metrics Metrics.lean's.
use kikizake::generators::dwrite::font;
mod pairs;
use pairs::zip_eq;
use kikizake::model::dwrite::fallback::{self, LineMetrics, Pick, Range};
use kikizake::model::dwrite::{bidi, linebreak, metrics};
use kikizake::ttf::{glyph_of, parse};

/// the characters the texts are of
const ALPHABET: [u32; 7] = [0x61, 0x20, 0x2d, 0xa0, 0x30, 0x5d0, 0x1f600];

/// every text of 1..=n of the characters
fn texts(of: &[u32], n: u32) -> Vec<Vec<u32>> {
    let k = u32::try_from(of.len()).unwrap();
    let mut v = Vec::new();
    for len in 1..=n {
        for idx in 0..k.pow(len) {
            v.push((0..len).map(|j| of[usize::try_from(idx / k.pow(j) % k).unwrap()]).collect());
        }
    }
    v
}

fn b(v: f32) -> String {
    format!("{:08x}", v.to_bits())
}

/// each character's design advance and its font's metrics without fallback: the face's own
fn own(p: &kikizake::ttf::Parsed, cps: &[u32]) -> Vec<(u16, LineMetrics)> {
    let m = metrics(p);
    let lm = LineMetrics { upm: m.upm, asc: m.asc, desc: m.desc, gap: m.gap };
    cps.iter().map(|&c| (p.hmtx[usize::from(glyph_of(p, c))].0, lm)).collect()
}

/// a layout's lines as the clauses say: (em, line width in quarters, wrapping, text, each
/// character's design advance and font metrics)
fn layout(em: u16, mw4: u16, wrap: bool, cps: &[u32], fonts: &[(u16, LineMetrics)]) -> Vec<String> {
    let n = cps.len();
    let len = |c: u32| if c >= 0x10000 { 2usize } else { 1 };
    // (each character's break analysis: its first unit's, the break after it its last unit's)
    let bu = linebreak::breaks(cps);
    let mut br = Vec::new();
    let mut u = 0;
    for &c in cps {
        br.push((bu[u].1, bu[u + len(c) - 1].1, bu[u].2, bu[u].3));
        u += len(c);
    }
    // (DW.LAYOUT.FALLBACK: each advance by its own font's em / upm)
    let adv: Vec<f32> = fonts.iter().map(|&(a, m)| f32::from(a) * (f32::from(em) / f32::from(m.upm))).collect();
    let ws = |i: usize| br[i].2 != 0;
    // [s, e) less its trailing whitespace
    let trim = |s: usize, e: usize| (s..e).rev().find(|&k| !ws(k)).map_or(s, |k| k + 1);
    // DW.LAYOUT.NEWLINE: a line feed, and a carriage return no line feed follows
    let newline = |i: usize| cps[i] == 0xa || cps[i] == 0xd && cps.get(i + 1) != Some(&0xa);
    // DW.LAYOUT.TAB: how far [s, e) reaches, a tab to the next multiple of 4 em from the start
    let stop = 4.0 * f32::from(em);
    let pos = |s: usize, e: usize| (s..e).fold(0.0f32, |a, i| if cps[i] == 9 { ((a / stop).floor() + 1.0) * stop } else { a + adv[i] });
    let width = |s: usize, e: usize| pos(s, trim(s, e));
    let maxw = f32::from(mw4) / 4.0;
    // DW.LAYOUT.NEWLINE: the text up to each newline is broken on its own, by DW.LAYOUT.WRAP:
    // greedy, a line that does not fit ending at the last CAN opportunity before the first
    // cluster past the width (after the first cluster, however wide); DW.LAYOUT.EMERGENCY: no
    // opportunity: before that cluster, and the whitespace after
    let mut lines = Vec::new();
    let mut s = 0;
    while s < n {
        let end = (s..n).find(|&i| newline(i)).map_or(n, |i| i + 1);
        while s < end {
            // the first cluster after the line's first that is not whitespace and does not fit
            let over = (s + 1..end).find(|&i| !ws(i) && pos(s, i + 1) > maxw);
            let e = match over.filter(|_| wrap) {
                None => end,
                Some(over) => (s + 1..=over).rev().find(|&e| br[e - 1].1 == linebreak::CAN).unwrap_or_else(|| {
                    let mut f = over;
                    while f < end && ws(f) {
                        f += 1;
                    }
                    f
                }),
            };
            lines.push((s, e));
            s = e;
        }
    }
    // DW.LAYOUT.NEWLINE: one empty line more after a text that ends in a newline
    if n > 0 && newline(n - 1) {
        lines.push((n, n));
    }
    // DW.LAYOUT.LINE: baseline (ascent + lineGap) em / upm, height baseline + descent em / upm;
    // DW.LAYOUT.FALLBACK: a line the greatest baseline and descent of its characters' fonts
    let line = |s: usize, e: usize| {
        let of = if s == e { &fonts[..1] } else { &fonts[s..e] };
        let base = of.iter().map(|&(_, m)| (f32::from(m.asc) + f32::from(m.gap)) * f32::from(em) / f32::from(m.upm)).fold(0.0f32, f32::max);
        let desc = of.iter().map(|&(_, m)| f32::from(m.desc) * f32::from(em) / f32::from(m.upm)).fold(0.0f32, f32::max);
        (base, base + desc)
    };
    let classes: Vec<bidi::Class> = cps.iter().map(|&c| bidi::class(c)).collect();
    let (_, mut lv) = bidi::analyze(&classes, 0);
    for &(s, e) in &lines {
        for k in trim(s, e)..e {
            lv[k] = 0;
        }
    }
    // DW.LAYOUT.DEPTH: the most runs of one level on a line
    let depth = lines.iter().map(|&(s, e)| 1 + lv[s..e].windows(2).filter(|w| w[0] != w[1]).count()).max().unwrap_or(1);
    // DW.LAYOUT.TAB: a tab is whitespace a line's width and trailing length count as text
    let shown = |s: usize, e: usize| (s..e).rev().find(|&k| !ws(k) || cps[k] == 9).map_or(s, |k| k + 1);
    let w = lines.iter().map(|&(s, e)| pos(s, shown(s, e))).fold(0.0f32, f32::max);
    let wt = lines.iter().map(|&(s, e)| pos(s, e)).fold(0.0f32, f32::max);
    let height = lines.iter().fold(0.0f32, |a, &(s, e)| a + line(s, e).1);
    let units = |s: usize, e: usize| cps[s..e].iter().map(|&c| len(c)).sum::<usize>();
    let mut out = vec![format!("metrics hr 00000000 left {} top 00000000 width {} wtrail {} height {} lines {} depth {depth}", b(-0.0), b(w), b(wt), b(height), lines.len())];
    let mut widths = adv.clone();
    for &(s, e) in &lines {
        let (base, lh) = line(s, e);
        let ends = (s..e).rev().take_while(|&k| cps[k] == 0xa || cps[k] == 0xd).count();
        out.push(format!("line {} trail {} nl {ends} height {} base {} trimmed 0", units(s, e), units(shown(s, e), e), b(lh), b(base)));
        for k in s..e {
            if cps[k] == 9 {
                widths[k] = pos(s, k + 1) - pos(s, k);
            }
        }
    }
    // DW.LAYOUT.CLUSTERS: width, UTF-16 length, canWrapLineAfter, isWhitespace, isNewline,
    // isSoftHyphen, isRightToLeft for an odd level
    let cl: String = (0..n).map(|i| format!(" {}/{}/{}{}{}{}{}", b(widths[i]), len(cps[i]), u8::from(br[i].1 == linebreak::CAN || br[i].1 == linebreak::MUST), br[i].2, u8::from(newline(i)), br[i].3, lv[i] % 2)).collect();
    out.push(format!("clusters hr 00000000 n {n}{cl}"));
    out
}

/// the layouts of `all`, of the font of each seed, at each em, width and wrapping, are [`layout`]'s
/// (tabs, line feeds and carriage returns draw no glyph: 0 wide)
fn agree(all: &[Vec<u32>], sizes: &[(u16, u16)]) {
    let blank = |c: u32| matches!(c, 9 | 0xa | 0xd);
    for seed in [0u32, 3, 5, 9] {
        let f = font(seed);
        let p = parse(&f.bytes()).unwrap();
        let ok: Vec<&Vec<u32>> = all.iter().filter(|t| t.iter().all(|&c| blank(c) || glyph_of(&p, c) != 0)).collect();
        assert!(ok.len() > 1000, "{seed}");
        let hex: String = f.bytes().iter().map(|x| format!("{x:02x}")).collect();
        let name: String = p.family.encode_utf16().map(|u| format!(" {u}")).collect();
        for &(em, mw4) in sizes {
            for wrap in [false, true] {
                let mut lines = format!("case c\ndwfont {hex}");
                for t in &ok {
                    lines += &format!("\ndwlayoutnf {em} {mw4} {}{}", u8::from(wrap), t.iter().map(|c| format!(" {c}")).collect::<String>());
                }
                lines += "\nend\n";
                let out = kikizake::model::run_case(&kikizake::case::parse_cases(&lines)[0]).unwrap();
                let mut it = out[2..].split(|l| l.starts_with("dwlayout families")).skip(1);
                assert!(out[2].starts_with("dwlayout families 1 hr 00000000"));
                for t in &ok {
                    let got = it.next().unwrap();
                    let fonts: Vec<_> = zip_eq(&own(&p, t), t.iter()).map(|(&(a, m), &c)| (if blank(c) { 0 } else { a }, m)).collect();
                    assert_eq!(got, layout(em, mw4, wrap, t, &fonts), "{seed} {em} {mw4} {wrap} {t:x?}");
                }
                assert!(out.iter().filter(|l| l.starts_with("dwlayout families")).all(|l| l == &format!("dwlayout families 1 hr 00000000 name{name}")));
            }
        }
    }
}

#[test]
fn layouts_are_the_lines_and_clusters() {
    agree(&texts(&ALPHABET, 5), &[(20, 1), (20, 90), (20, 300), (13, 4000)]);
}

#[test]
fn layouts_break_at_newlines_and_tab_stops() {
    agree(&texts(&[0x61, 0x20, 0x2d, 0xa0, 9, 0xa, 0xd], 5), &[(20, 1), (20, 90), (20, 400), (13, 4000)]);
}

/// the characters of the fallback's table (DW.FALLBACK.FONTS): every one the cases name
const TABLE: [u32; 20] = [0x4e00, 0x3042, 0x30a2, 0xac00, 0x627, 0x628, 0x5d1, 0x915, 0xe01, 0x3b1, 0x430, 0x1f601, 0x2603, 0x2192, 0x378, 0xe000, 0x10fffd, 0x20ac, 0xe9, 0x7e];

/// DW.FALLBACK.FONTS: the table is the fallback's whole answer: for every code point the
/// lookup answers exactly the table's characters, each with its font's glyph and design advance
/// (or none), the fonts' names and metrics the machine's
#[test]
fn the_fallback_table_is_the_lookup() {
    use fallback::Sys::*;
    let want: [(u32, Option<(fallback::Sys, u16, u16)>); 20] = [
        (0x4e00, Some((YuGothicUi, 1202, 2048))),
        (0x3042, Some((YuGothicUi, 23644, 1671))),
        (0x30a2, Some((YuGothicUi, 23727, 1589))),
        (0xac00, Some((MalgunGothic, 636, 2048))),
        (0x627, Some((SegoeUi, 2317, 513))),
        (0x628, Some((SegoeUi, 2318, 1881))),
        (0x5d1, Some((SegoeUi, 2921, 1168))),
        (0x915, Some((NirmalaUi, 248, 1768))),
        (0xe01, Some((LeelawadeeUi, 251, 1175))),
        (0x3b1, Some((SegoeUi, 303, 1258))),
        (0x430, Some((SegoeUi, 519, 1042))),
        (0x1f601, Some((SegoeUiEmoji, 2267, 2812))),
        (0x2603, Some((SegoeUiEmoji, 3869, 2812))),
        (0x2192, Some((SegoeUi, 2862, 1767))),
        (0x378, None),
        (0xe000, None),
        (0x10fffd, None),
        (0x20ac, Some((SegoeUi, 189, 1104))),
        (0xe9, Some((SegoeUi, 112, 1071))),
        (0x7e, Some((SegoeUi, 97, 1401))),
    ];
    for c in 0..0x11_0000u32 {
        let got = fallback::sys(c).map(|x| x.1);
        let w = want.iter().find(|w| w.0 == c).map(|w| w.1);
        assert_eq!(got, w, "{c:x}");
    }
    let names = [(SegoeUi, "Segoe UI"), (SegoeUiEmoji, "Segoe UI Emoji"), (YuGothicUi, "Yu Gothic UI"), (NirmalaUi, "Nirmala UI"), (MalgunGothic, "Malgun Gothic"), (LeelawadeeUi, "Leelawadee UI")];
    for (s, n) in names {
        assert_eq!(s.name(), n);
        let m = s.metrics();
        let ad = if s == MalgunGothic { (2229, 495) } else { (2210, 514) };
        assert_eq!((m.upm, m.asc, m.desc, m.gap), (2048, ad.0, ad.1, 0), "{n}");
    }
}

/// a character's piece key: the own font's, or the table's font and range
fn key(p: &kikizake::ttf::Parsed, c: u32) -> (Pick, Option<Range>) {
    if glyph_of(p, c) != 0 {
        return (Pick::Own, None);
    }
    match fallback::sys(c).unwrap() {
        (r, Some((s, _, _))) => (Pick::Sys(s), Some(r)),
        (r, None) => (Pick::None, Some(r)),
    }
}

/// DW.FALLBACK.MAP: every text of up to 3 of the table's characters and 3 the font maps (a
/// space, A and a): a mapped character is the own font's; another the table's font, or none; a
/// piece ends where the font changes and, among the machine's fonts and none, where the
/// table's range changes; each piece's glyphs the font's
#[test]
fn the_fallback_pieces_for_every_short_text() {
    let f = font(0x0fe1_0000);
    let p = parse(&f.bytes()).unwrap();
    let chars: Vec<u32> = TABLE.iter().copied().chain([0x20, 0x41, 0x61]).collect();
    let k = u32::try_from(chars.len()).unwrap();
    for len in 1..=3u32 {
        for idx in 0..k.pow(len) {
            let t: Vec<u32> = (0..len).map(|j| chars[usize::try_from(idx / k.pow(j) % k).unwrap()]).collect();
            let got = fallback::pieces(&p, &t).unwrap();
            let mut want: Vec<(Pick, Vec<u32>)> = Vec::new();
            let mut last = None;
            for &c in &t {
                let kc = key(&p, c);
                match want.last_mut() {
                    Some(w) if last == Some(kc) => w.1.push(c),
                    _ => want.push((kc.0, vec![c])),
                }
                last = Some(kc);
            }
            assert_eq!(got.iter().map(|x| (x.pick, x.cps.clone())).collect::<Vec<_>>(), want, "{t:x?}");
            for pc in &got {
                for (&c, &(g, a)) in zip_eq(&pc.cps, &pc.glyphs) {
                    let w = match pc.pick {
                        Pick::Own => (glyph_of(&p, c), p.hmtx[usize::from(glyph_of(&p, c))].0),
                        Pick::Sys(_) => fallback::sys(c).unwrap().1.map(|x| (x.1, x.2)).unwrap(),
                        Pick::None => (0, p.hmtx[0].0),
                    };
                    assert_eq!((g, a), w, "{t:x?} {c:x}");
                }
            }
        }
    }
}

/// DW.LAYOUT.FALLBACK: every text of up to 3 of the table's characters, a space and A, at 2
/// line widths, wrapping and not: each character in the font the fallback picks (none: the
/// own font's glyph 0), its advance by that font's em / upm, a line the greatest baseline and
/// descent of its characters' fonts
#[test]
fn fallback_layouts_take_each_fonts_metrics() {
    let f = font(0x0fe1_0000);
    let p = parse(&f.bytes()).unwrap();
    let m = metrics(&p);
    let ownm = LineMetrics { upm: m.upm, asc: m.asc, desc: m.desc, gap: m.gap };
    let hex: String = f.bytes().iter().map(|x| format!("{x:02x}")).collect();
    let chars: Vec<u32> = TABLE.iter().copied().chain([0x20, 0x41]).collect();
    let k = u32::try_from(chars.len()).unwrap();
    let mut texts = Vec::new();
    for len in 1..=3u32 {
        for idx in 0..k.pow(len) {
            texts.push((0..len).map(|j| chars[usize::try_from(idx / k.pow(j) % k).unwrap()]).collect::<Vec<u32>>());
        }
    }
    for (em, mw4) in [(20u16, 90u16), (13, 4000)] {
        for wrap in [false, true] {
            let mut lines = format!("case c\ndwfont {hex}");
            for t in &texts {
                lines += &format!("\ndwlayout {em} {mw4} {}{}", u8::from(wrap), t.iter().map(|c| format!(" {c}")).collect::<String>());
            }
            lines += "\nend\n";
            let out = kikizake::model::run_case(&kikizake::case::parse_cases(&lines)[0]).unwrap();
            let mut it = out[2..].split(|l| l.starts_with("dwlayout families")).skip(1);
            for t in &texts {
                let fonts: Vec<(u16, LineMetrics)> = t
                    .iter()
                    .map(|&c| match key(&p, c).0 {
                        Pick::Own => (p.hmtx[usize::from(glyph_of(&p, c))].0, ownm),
                        Pick::Sys(s) => (fallback::sys(c).unwrap().1.unwrap().2, s.metrics()),
                        Pick::None => (p.hmtx[0].0, ownm),
                    })
                    .collect();
                assert_eq!(it.next().unwrap(), layout(em, mw4, wrap, t, &fonts), "{em} {mw4} {wrap} {t:x?}");
            }
        }
    }
}
