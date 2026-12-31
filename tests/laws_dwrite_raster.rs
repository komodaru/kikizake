//! IDWriteGlyphRunAnalysis' modes (spec/dwrite.txt DW.RUN.GRAY, NATURAL, GDI, CLEARTYPE,
//! CLEARTYPE.6X1, FIT.GDI) and the aliased rasterizer's dropout control (DW.RUN.DROPOUT,
//! DROPOUT.SIZE), each over the whole domain it names (kind exhaustive).
mod pairs;
mod dwcase;
use dwcase::{run, runs};
use pairs::zip_eq;
use std::collections::{BTreeMap, BTreeSet};
use kikizake::generators::dwrite::font;
use kikizake::model::dwrite::raster::{aliased, fixed16, rects, Dropout, Grid, Scale};
use kikizake::ttf::parse;

type Rect = (i64, i64, i64, i64);

/// a / b rounded to the nearest, a half up (b > 0)
fn round(a: i64, b: i64) -> i64 {
    (2 * a + b).div_euclid(2 * b)
}

/// DW.RUN.DROPOUT written from the clause: the pixels whose centers are inside a rectangle;
/// then each row, top to bottom, and each column, left to right: a span of the rectangles'
/// union on its center line holding no pixel center lights the pixel before it (row: left, when
/// that pixel's center is at or right of the union's left edge, else the one after) or after it
/// (column: below, when that pixel's center is at or above the union's bottom edge, else the one
/// before), none when either is already lit
fn dropout_ref(r: &[Rect]) -> BTreeSet<(i64, i64)> {
    let lo = r.iter().map(|q| q.0.min(q.1)).min().unwrap().div_euclid(64) - 3;
    let hi = r.iter().map(|q| q.2.max(q.3)).max().unwrap().div_euclid(64) + 3;
    let centre = |k: i64| 64 * k + 32;
    let mut lit = BTreeSet::new();
    for y in lo..=hi {
        for x in lo..=hi {
            if r.iter().any(|q| q.0 <= centre(x) && centre(x) <= q.2 && q.1 <= centre(y) && centre(y) <= q.3) {
                lit.insert((x, y));
            }
        }
    }
    let left = r.iter().map(|q| q.0).min().unwrap();
    let bottom = r.iter().map(|q| q.3).max().unwrap();
    for row in [true, false] {
        for a in lo..=hi {
            // (the union of the rectangles' extents along the line at a's center)
            let mut ext: Vec<(i64, i64)> = r
                .iter()
                .filter(|q| if row { q.1 <= centre(a) && centre(a) <= q.3 } else { q.0 <= centre(a) && centre(a) <= q.2 })
                .map(|q| if row { (q.0, q.2) } else { (q.1, q.3) })
                .collect();
            ext.sort();
            let mut union: Vec<(i64, i64)> = Vec::new();
            for e in ext {
                match union.last_mut() {
                    Some(u) if e.0 <= u.1 => u.1 = u.1.max(e.1),
                    _ => union.push(e),
                }
            }
            for (s0, s1) in union {
                if (lo..=hi).any(|k| s0 <= centre(k) && centre(k) <= s1) {
                    continue;
                }
                // (the pixels whose centers are just before and just after the span)
                let after = (lo..=hi + 1).find(|&k| centre(k) > s1).unwrap();
                let before = after - 1;
                let at = |k: i64| if row { (k, a) } else { (a, k) };
                if lit.contains(&at(before)) || lit.contains(&at(after)) {
                    continue;
                }
                let k = if row {
                    if centre(before) >= left { before } else { after }
                } else if centre(after) <= bottom {
                    after
                } else {
                    before
                };
                lit.insert(at(k));
            }
        }
    }
    lit
}

/// DW.RUN.DROPOUT: every rectangle with corners on 1/8 pixel steps across -1..3 pixels, and
/// every pair of rectangles (a glyph of two contours) with corners on 1/4 pixel steps across
/// 0..1.5 pixels: the pixels lit with dropout control are the clause's
#[test]
fn dropout_lights_one_pixel_beside_each_empty_span() {
    let rects_on = |step: i64, lo: i64, hi: i64| {
        let vs: Vec<i64> = (lo..=hi).step_by(usize::try_from(step).unwrap()).collect();
        let mut v = Vec::new();
        for &x0 in &vs {
            for &x1 in vs.iter().filter(|&&x| x >= x0) {
                for &y0 in &vs {
                    for &y1 in vs.iter().filter(|&&y| y >= y0) {
                        v.push((x0, y0, x1, y1));
                    }
                }
            }
        }
        v
    };
    for r in rects_on(8, -64, 192) {
        assert_eq!(aliased(&[r], Dropout::On).unwrap(), dropout_ref(&[r]), "{r:?}");
    }
    let two = rects_on(16, 0, 96);
    for (i, &a) in two.iter().enumerate() {
        for &b in &two[i..] {
            assert_eq!(aliased(&[a, b], Dropout::On).unwrap(), dropout_ref(&[a, b]), "{a:?} {b:?}");
        }
    }
}

/// The 16x16 case sits exactly at the dense membership threshold, the
/// 15x16 case below it. The translated and overlapping rectangles have
/// at least 256 interior centers in one contour, covering over one fourth
/// of their padded sample extent; the thin contours exercise dropout.
#[test]
fn dense_membership_matches_independent_rectangles() {
    let fixtures: [Vec<Rect>; 4] = [
        vec![(0, 0, 960, 1024)],
        vec![(0, 0, 1024, 1024)],
        vec![(-1024, -1024, 1024, 1024), (1153, -512, 1154, 1024), (-512, 1153, 1024, 1154)],
        vec![(-1280, -640, 768, 1280), (-320, -960, 1280, 640), (1409, 0, 1410, 640)],
    ];
    let mut different = false;
    for r in fixtures {
        let lo = r.iter().map(|q| q.0.min(q.1)).min().unwrap().div_euclid(64) - 3;
        let hi = r.iter().map(|q| q.2.max(q.3)).max().unwrap().div_euclid(64) + 3;
        let centre = |k: i64| 64 * k + 32;
        let mut off = BTreeSet::new();
        for x in lo..=hi {
            for y in lo..=hi {
                if r.iter().any(|q| q.0 <= centre(x) && centre(x) <= q.2 && q.1 <= centre(y) && centre(y) <= q.3) {
                    off.insert((x, y));
                }
            }
        }
        let on = dropout_ref(&r);
        assert_eq!(aliased(&r, Dropout::Off).unwrap(), off);
        assert_eq!(aliased(&r, Dropout::On).unwrap(), on);
        different |= off != on;
    }
    assert!(different);
}

/// DW.RUN.FIT.GDI: every design value -32768..32767 at every size 1..200 pixels an em for each
/// generated font's units per em: em / upm rounded half up to 16.16, 64 v times it rounded to
/// 26.6 half up, an exact half below zero away from zero
#[test]
fn the_gdi_unfitted_scale_is_a_16_16_number() {
    let upms: BTreeSet<u16> = (0..64).map(|s| parse(&font(s).bytes()).unwrap().upm).collect();
    for &upm in &upms {
        let u = i64::from(upm);
        for em in 1..=200i64 {
            let s16 = round(em * 65536, u);
            for v in -32768..=32767i64 {
                let m = 64 * v * s16;
                let want = m.signum() * round(m.abs(), 65536);
                assert_eq!(fixed16(v, em, u), want, "{upm} {em} {v}");
            }
        }
    }
}



/// how a mode counts its samples into pixels
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Count {
    /// DW.RUN.GRAY, NATURAL, GDI: round(lit * 255 / samples)
    Gray,
    /// DW.RUN.CLEARTYPE: 2 x 5 samples a subpixel, rows weighted 4 9 10 9 4 / 36;
    /// round(255 * (its weight and its two neighbours') / 6)
    ClearType,
    /// DW.RUN.CLEARTYPE.6X1: (255 n + 3) / 6 of the n lit among its 2 samples and its
    /// neighbours' 4
    ClearType6x1,
}

/// each mode's samples a pixel, where its origin snaps (1/q pixel; 0 unsnapped), as its clause
/// says, and how it counts
fn mode(m: &str) -> (Grid, Count) {
    let g = |nx, ny, qx, qy| Grid { nx, ny, qx, qy };
    match m {
        "aliased" | "ctaliased" => (g(1, 1, 1, 1), Count::Gray),
        "gray" => (g(4, 4, 0, 0), Count::Gray),
        "natural" => (g(8, 1, 0, 1), Count::Gray),
        "gdi" | "gdinatural" => (g(8, 1, 1, 1), Count::Gray),
        "cleartype" => (g(6, 5, 6, 5), Count::ClearType),
        "ctnatural" => (g(6, 1, 6, 1), Count::ClearType6x1),
        "ctgdi" | "ctgdinatural" => (g(6, 1, 1, 1), Count::ClearType6x1),
        _ => unreachable!(),
    }
}

/// a pixel's (subpixel's) nonzero values of the samples lit
fn count(lit: &BTreeSet<(i64, i64)>, g: Grid, c: Count) -> BTreeMap<(i64, i64), i64> {
    let mut v = BTreeMap::new();
    match c {
        Count::Gray => {
            let mut n: BTreeMap<(i64, i64), i64> = BTreeMap::new();
            for &(x, y) in lit {
                *n.entry((x.div_euclid(g.nx), y.div_euclid(g.ny))).or_default() += 1;
            }
            for (k, n) in n {
                v.insert(k, round(n * 255, g.nx * g.ny));
            }
        }
        Count::ClearType | Count::ClearType6x1 => {
            let weight = [4, 9, 10, 9, 4];
            let mut w: BTreeMap<(i64, i64), i64> = BTreeMap::new();
            for &(x, y) in lit {
                let r = if g.ny == 1 { 1 } else { weight[usize::try_from(y.rem_euclid(5)).unwrap()] };
                *w.entry((x.div_euclid(2), y.div_euclid(g.ny))).or_default() += r;
            }
            let subs: BTreeSet<(i64, i64)> = w.keys().flat_map(|&(s, y)| [(s - 1, y), (s, y), (s + 1, y)]).collect();
            for (s, y) in subs {
                let t: i64 = (s - 1..=s + 1).map(|k| w.get(&(k, y)).copied().unwrap_or(0)).sum();
                v.insert((s, y), if matches!(c, Count::ClearType) { round(255 * t, 6 * 36) } else { (255 * t + 3).div_euclid(6) });
            }
        }
    }
    v.retain(|_, x| *x != 0);
    v
}

/// the texture of glyph `gid` alone in mode `m` at em pixels an em and origin (x4, y4) quarter
/// pixels, from the clauses: the aliased rasterizer on the mode's grid, dropout control in the
/// texture only up to 32 pixels an em (DW.RUN.DROPOUT.SIZE) and in the bounds at every size;
/// GDI modes with grid fit disabled scaled by fixed16 (DW.RUN.FIT.GDI)
fn want(p: &kikizake::ttf::Parsed, m: &str, nofit: bool, em: i64, x4: i64, y4: i64, gid: u16) -> Vec<String> {
    want_run_with(p, m, nofit, em, (x4, y4), &[(gid, 40)], true)
}

// The deliberately separate reference passes stay available for the multi-glyph evidence test.
fn want_run(p: &kikizake::ttf::Parsed, m: &str, nofit: bool, em: i64, x4: i64, y4: i64, run: &[(u16, i64)]) -> Vec<String> {
    want_run_with(p, m, nofit, em, (x4, y4), run, false)
}

fn want_run_with(p: &kikizake::ttf::Parsed, m: &str, nofit: bool, em: i64, origin: (i64, i64), run: &[(u16, i64)], share_equal_draws: bool) -> Vec<String> {
    let (x4, y4) = origin;
    let (g, c) = mode(m);
    let scale = if nofit { Scale::Fixed16 } else { Scale::Direct };
    let shared = share_equal_draws && em <= 32;
    let (mut tex, mut bnd) = (BTreeSet::new(), BTreeSet::new());
    for r in rects(p, em, g, scale, x4, y4, run) {
        if !shared {
            tex.extend(aliased(&r, if em <= 32 { Dropout::On } else { Dropout::Off }).unwrap());
        }
        bnd.extend(aliased(&r, Dropout::On).unwrap());
    }
    // At and below the dropout boundary, both passes receive exactly the same rectangles,
    // Dropout::On, grid and count. Their immutable result is a single value.
    let separate = (!shared).then(|| count(&tex, g, c));
    let on = count(&bnd, g, c);
    let val = separate.as_ref().unwrap_or(&on);
    let bpp = if matches!(c, Count::Gray) { 1 } else { 3 };
    let mut out = vec!["dwrun hr 00000000".to_string()];
    let x0 = on.keys().map(|k| k.0.div_euclid(bpp)).min();
    let x1 = on.keys().map(|k| k.0.div_euclid(bpp)).max();
    let y0 = on.keys().map(|k| k.1).min();
    let y1 = on.keys().map(|k| k.1).max();
    match (x0, y0, x1, y1) {
        (Some(x0), Some(y0), Some(x1), Some(y1)) => {
            out.push(format!("bounds hr 00000000 {x0} {y0} {} {}", x1 + 1, y1 + 1));
            for y in y0..=y1 {
                out.push((x0 * bpp..(x1 + 1) * bpp).map(|x| format!("{:02x}", val.get(&(x, y)).copied().unwrap_or(0))).collect());
            }
        }
        _ => {
            let (x, y) = ((x4 + 2).div_euclid(4), (y4 + 2).div_euclid(4));
            out.push(format!("bounds hr 00000000 {x} {y} {x} {y}"));
        }
    }
    out
}

/// DW.RUN.GRAY, NATURAL, GDI, CLEARTYPE, CLEARTYPE.6X1, DROPOUT.SIZE, FIT.GDI: every glyph of
/// 2 fonts alone, at every em 1..40 and the origins (0, 0), (1, 3), (2, 2), (3, 1) quarter
/// pixels (each quarter across and down), in each mode, and GDI and symmetric ClearType with grid fit
/// disabled. ClearType also checks the fixed y origin of the grid fit law.
#[test]
fn each_mode_is_the_aliased_rasterizer_on_its_grid() {
    // Mode names in a family have the same expected grid and sample-count law,
    // but every distinct model command is still generated and compared.
    let families: [&[&str]; 6] = [&["gray"], &["natural"], &["gdi", "gdinatural"], &["cleartype"], &["ctnatural"], &["ctgdi", "ctgdinatural"]];
    for seed in 0..2 {
        let f = font(seed);
        let p = parse(&f.bytes()).unwrap();
        for family in families {
            let m = family[0];
            for &alias in family {
                assert_eq!(mode(alias), mode(m));
                assert_eq!(alias.contains("gdi") || alias == "cleartype", m.contains("gdi") || m == "cleartype");
            }
            let fixed = m.contains("gdi") || m == "cleartype";
            for nofit in [false, true].into_iter().filter(|&n| fixed || !n) {
                let mut suffixes = Vec::new();
                let mut wants = Vec::new();
                for gid in 0..p.num_glyphs {
                    for em in 1..=40i64 {
                        for q in 0..4i64 {
                            let extra = (nofit && m == "cleartype").then_some(1);
                            for y4 in std::iter::once((4 - q) % 4).chain(extra) {
                                suffixes.push(format!("{em} {q} {y4} {gid} 40"));
                                wants.push(want(&p, m, nofit, em, q, y4, gid));
                            }
                        }
                    }
                }
                for &alias in family {
                    let token = if nofit { format!("{alias}.nofit") } else { alias.to_string() };
                    let lines: Vec<_> = suffixes.iter().map(|suffix| format!("dwrun {token} {suffix}")).collect();
                    for (got, (w, l)) in zip_eq(runs(&run(seed, &lines)), zip_eq(&wants, &lines)) {
                        assert_eq!(&got, w, "{seed} {l}");
                    }
                }
            }
        }
    }
}

/// DW.RUN.DROPOUT.SIZE: glyphs of stems and bars thinner than a pixel (1, 3, 7, 15 and 31
/// units of 2048 across and down, and one of each crossing), in each mode at every em 1..64 and
/// the origins as above: the texture has dropout control up to 32 pixels an em and none above,
/// the bounds have it at every size
#[test]
fn dropout_control_ends_above_32_pixels_an_em() {
    use kikizake::model::dwrite::raster::{run as texture, Mode};
    let mut glyphs = Vec::new();
    for w in [1i16, 3, 7, 15, 31] {
        let stem = vec![(100, -200), (100 + w, -200), (100 + w, 1400), (100, 1400)];
        let bar = vec![(-200, 300), (1400, 300), (1400, 300 + w), (-200, 300 + w)];
        glyphs.push(Some(((0, 0, 0, 0), vec![stem.clone()])));
        glyphs.push(Some(((0, 0, 0, 0), vec![bar.clone()])));
        glyphs.push(Some(((0, 0, 0, 0), vec![stem, bar])));
    }
    let p = kikizake::ttf::Parsed { upm: 2048, num_glyphs: u16::try_from(glyphs.len()).unwrap(), glyphs, ..Default::default() };
    let mut empty = 0;
    for m in ["gray", "natural", "gdi", "gdinatural", "cleartype", "ctnatural", "ctgdi", "ctgdinatural"] {
        let (mode, fit) = Mode::parse(m).unwrap();
        for gid in 0..p.num_glyphs {
            for em in 1..=64i64 {
                for q in 0..4i64 {
                    let (x4, y4) = (q, (4 - q) % 4);
                    let got = texture(&p, mode, fit, em, x4, y4, &[(gid, 40)]).unwrap();
                    let w = want(&p, m, false, em, x4, y4, gid);
                    assert_eq!(got, w[1..], "{m} {gid} {em} {q}");
                    if em > 32 && w.len() > 2 && w[2..].iter().all(|r| r.bytes().all(|b| b == b'0')) {
                        empty += 1;
                    }
                }
            }
        }
    }
    // (above 32 pixels an em some of these textures are empty where their bounds are not)
    assert!(empty > 0);
}


/// Render empty, thin and overlapping multi-glyph runs on both sides of the
/// dropout boundary. The independent reference still draws texture and bounds
/// separately, and clause evidence must not disappear when they are shared.
#[test]
fn shared_texture_bounds_keep_pixels_and_dropout_evidence() {
    use kikizake::model::dwrite::raster::{run as texture, Mode};
    use kikizake::spec::{clause, take};
    let stem = vec![(100, -200), (101, -200), (101, 1400), (100, 1400)];
    let bar = vec![(-200, 300), (1400, 300), (1400, 301), (-200, 301)];
    let box_ = vec![(0, 0), (1024, 0), (1024, 1024), (0, 1024)];
    let p = kikizake::ttf::Parsed {
        upm: 2048,
        num_glyphs: 4,
        glyphs: vec![
            None,
            Some(((0, 0, 0, 0), vec![stem.clone()])),
            Some(((0, 0, 0, 0), vec![stem, bar])),
            Some(((0, 0, 0, 0), vec![box_])),
        ],
        ..Default::default()
    };
    let mut dropout_seen = [false; 2];
    for m in ["aliased", "ctaliased", "gray", "natural", "gdi", "gdinatural", "cleartype", "ctnatural", "ctgdi", "ctgdinatural"] {
        for nofit in [false, true].into_iter().filter(|&n| !n || m.contains("gdi")) {
            let token = if nofit { format!("{m}.nofit") } else { m.to_string() };
            let (mode, fit) = Mode::parse(&token).unwrap();
            for em in [31, 32, 33, 34] {
                for q in 0..4i64 {
                    let (x4, y4) = (q - 2, (4 - q) % 4);
                    // An empty initial union must not lose a later glyph; an
                    // already populated union still merges overlapping samples.
                    for glyphs in [
                        &[(0, 40), (0, 40)][..],
                        &[(1, 0), (2, 8)][..],
                        &[(3, -4), (2, 40)][..],
                        &[(0, 0), (3, 40)][..],
                        &[(3, 0), (3, 40)][..],
                        &[(3, 0), (0, 40)][..],
                    ] {
                        let _ = take();
                        let got = texture(&p, mode, fit, em, x4, y4, glyphs).unwrap();
                        let actual = take();
                        let want = want_run(&p, m, nofit, em, x4, y4, glyphs);
                        let expected = take();
                        let shared = want_run_with(&p, m, nofit, em, (x4, y4), glyphs, true);
                        let shared_evidence = take();
                        assert_eq!(shared, want, "oracle {m} {em} {q} {glyphs:?}");
                        assert_eq!(shared_evidence, expected, "oracle evidence {m} {em} {q} {glyphs:?}");
                        assert_eq!(got, want[1..], "{m} {em} {q} {glyphs:?}");
                        for id in [clause::DW_RUN_DROPOUT, clause::DW_RUN_DROPOUT_SIZE] {
                            assert_eq!(actual.contains(id.as_str()), expected.contains(id.as_str()), "{m} {em} {q}");
                        }
                        assert!(actual.contains(clause::DW_RUN_PEN.as_str()));
                        if actual.contains(clause::DW_RUN_DROPOUT.as_str()) {
                            dropout_seen[usize::from(em > 32)] = true;
                        }
                        if em <= 32 {
                            assert!(!actual.contains(clause::DW_RUN_DROPOUT_SIZE.as_str()));
                        }
                    }
                }
            }
        }
    }
    assert_eq!(dropout_seen, [true, true]);
}


/// The grayscale single-glyph path must use the same materialized sample
/// oracle, including negative origins, fit, sparse/empty cases and dropout.
#[test]
fn single_gray_glyphs_match_materialized_texture_and_bounds() {
    use kikizake::model::dwrite::raster::{run as texture, Fit, Mode};
    use kikizake::spec::{clause, take};

    let box_ = vec![(-512, -512), (1536, -512), (1536, 1536), (-512, 1536)];
    let overlap = vec![(512, -256), (1792, -256), (1792, 1024), (512, 1024)];
    let stem = vec![(1800, -200), (1801, -200), (1801, 1400), (1800, 1400)];
    let p = kikizake::ttf::Parsed {
        upm: 2048,
        num_glyphs: 4,
        glyphs: vec![
            None,
            Some(((0, 0, 0, 0), vec![box_.clone()])),
            Some(((0, 0, 0, 0), vec![stem.clone()])),
            Some(((0, 0, 0, 0), vec![box_, overlap, stem])),
        ],
        ..Default::default()
    };
    let mut nonempty = [false; 4];
    for (m, grid_clause) in [
        ("aliased", clause::DW_RUN_ALIASED),
        ("ctaliased", clause::DW_RUN_ALIASED),
        ("gray", clause::DW_RUN_GRAY),
        ("natural", clause::DW_RUN_NATURAL),
        ("gdi", clause::DW_RUN_GDI),
        ("gdinatural", clause::DW_RUN_GDI),
    ] {
        let (mode, _) = Mode::parse(m).unwrap();
        let is_gdi = matches!(mode, Mode::Gdi | Mode::GdiNatural);
        for fit in [Fit::Default, Fit::Enabled, Fit::Disabled] {
            let nofit = fit == Fit::Disabled && is_gdi;
            for em in [1, 32, 33] {
                for (x4, y4) in [(-7, -5), (3, -2)] {
                    for gid in 0..p.num_glyphs {
                        let glyph = [(gid, 40)];
                        let _ = take();
                        let got = texture(&p, mode, fit, em, x4, y4, &glyph).unwrap();
                        let actual = take();
                        let want = want_run(&p, m, nofit, em, x4, y4, &glyph);
                        let expected = take();
                        assert_eq!(got, want[1..], "{mode:?} {fit:?} {em} {x4} {y4} {gid}");
                        for id in [clause::DW_RUN_DROPOUT, clause::DW_RUN_DROPOUT_SIZE] {
                            assert_eq!(actual.contains(id.as_str()), expected.contains(id.as_str()));
                        }
                        assert_eq!(actual.contains(clause::DW_RUN_EMPTY.as_str()), want.len() == 2);
                        assert!(actual.contains(grid_clause.as_str()));
                        assert_eq!(actual.contains(clause::DW_RUN_FIT.as_str()), fit != Fit::Default && !nofit);
                        assert_eq!(actual.contains(clause::DW_RUN_FIT_GDI.as_str()), nofit);
                        assert!(!actual.contains(clause::DW_RUN_PEN.as_str()));
                        nonempty[usize::from(gid)] |= want.len() > 2;
                    }
                }
            }
        }
    }
    assert_eq!(nonempty, [false, true, true, true]);
}

/// The dense single-glyph ClearType path has the same samples and evidence as
/// the separate materialized reference, including the sparse and empty fallback.
#[test]
fn single_cleartype_glyphs_match_materialized_texture_and_bounds() {
    use kikizake::model::dwrite::raster::{run as texture, Fit, Mode};
    use kikizake::spec::{clause, take};

    // 1 em is small, while the large rectangles occupy dense bounded
    // sample grids at 31 ppem and above. Thin separated contours and the
    // empty glyph exercise the original sparse and empty paths.
    let box_ = vec![(-512, -512), (1536, -512), (1536, 1536), (-512, 1536)];
    let overlap = vec![(512, -256), (1792, -256), (1792, 1024), (512, 1024)];
    let stem = vec![(1800, -200), (1801, -200), (1801, 1400), (1800, 1400)];
    let bar = vec![(-200, 300), (1400, 300), (1400, 301), (-200, 301)];
    let p = kikizake::ttf::Parsed {
        upm: 2048,
        num_glyphs: 4,
        glyphs: vec![
            None,
            Some(((0, 0, 0, 0), vec![box_.clone()])),
            Some(((0, 0, 0, 0), vec![stem.clone(), bar])),
            Some(((0, 0, 0, 0), vec![box_, overlap, stem])),
        ],
        ..Default::default()
    };
    let mut dropout_seen = [false; 2];
    let mut nonempty = [false; 4];
    for m in ["cleartype", "ctnatural", "ctgdi", "ctgdinatural"] {
        let (mode, _) = Mode::parse(m).unwrap();
        let is_gdi = matches!(mode, Mode::CtGdi | Mode::CtGdiNatural);
        let grid_clause = if mode == Mode::ClearType {
            clause::DW_RUN_CLEARTYPE
        } else {
            clause::DW_RUN_CLEARTYPE_6X1
        };
        for fit in [Fit::Default, Fit::Enabled, Fit::Disabled] {
            let nofit = fit == Fit::Disabled && (is_gdi || mode == Mode::ClearType);
            let fixed_gdi = fit == Fit::Disabled && is_gdi;
            for em in [1, 31, 32, 33, 64] {
                for (x4, y4) in [(-7, -5), (-1, 3), (0, 0), (3, -2)] {
                    for gid in 0..p.num_glyphs {
                        let glyph = [(gid, 40)];
                        let _ = take();
                        let got = texture(&p, mode, fit, em, x4, y4, &glyph).unwrap();
                        let actual = take();
                        let want = want_run(&p, m, nofit, em, x4, y4, &glyph);
                        let expected = take();
                        assert_eq!(got, want[1..], "{mode:?} {fit:?} {em} {x4} {y4} {gid}");
                        for id in [clause::DW_RUN_DROPOUT, clause::DW_RUN_DROPOUT_SIZE] {
                            assert_eq!(actual.contains(id.as_str()), expected.contains(id.as_str()));
                        }
                        assert_eq!(actual.contains(clause::DW_RUN_EMPTY.as_str()), want.len() == 2);
                        assert!(actual.contains(grid_clause.as_str()));
                        assert_eq!(actual.contains(clause::DW_RUN_FIT.as_str()), fit != Fit::Default && !fixed_gdi);
                        assert_eq!(actual.contains(clause::DW_RUN_FIT_GDI.as_str()), fixed_gdi);
                        assert!(!actual.contains(clause::DW_RUN_PEN.as_str()));
                        nonempty[usize::from(gid)] |= want.len() > 2;
                        if actual.contains(clause::DW_RUN_DROPOUT.as_str()) {
                            dropout_seen[usize::from(em > 32)] = true;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(nonempty, [false, true, true, true]);
    assert_eq!(dropout_seen, [true, true]);
}

/// The dense texture may contain unlit rows between disconnected contours.
/// Its nonzero extent still comes from the dropout-on pass above 32 ppem,
/// including positions outside the actual texture's nonzero pixels.
#[test]
fn disconnected_dense_cleartype_keeps_black_rows_and_dropout_bounds() {
    use kikizake::model::dwrite::raster::{run as texture, Fit, Mode};
    use kikizake::spec::{clause, take};

    let box_ = vec![(-768, -768), (768, -768), (768, 768), (-768, 768)];
    let island = vec![(1024, 1024), (1792, 1024), (1792, 1792), (1024, 1792)];
    let stem = vec![(-900, -850), (-899, -850), (-899, -700), (-900, -700)];
    let p = kikizake::ttf::Parsed {
        upm: 2048,
        num_glyphs: 1,
        glyphs: vec![Some(((0, 0, 0, 0), vec![box_, island, stem]))],
        ..Default::default()
    };
    let mut black_row = [false; 2];
    let mut separate_bounds = false;
    let extent = |values: &BTreeMap<(i64, i64), i64>| {
        let xs = values.keys().map(|k| k.0.div_euclid(3));
        let ys = values.keys().map(|k| k.1);
        Some((xs.clone().min()?, ys.clone().min()?, xs.max()?, ys.max()?))
    };
    for m in ["cleartype", "ctnatural", "ctgdi", "ctgdinatural"] {
        let (draw, _) = Mode::parse(m).unwrap();
        let is_gdi = matches!(draw, Mode::CtGdi | Mode::CtGdiNatural);
        let is_symmetric = draw == Mode::ClearType;
        let (g, c) = mode(m);
        let grid_clause = if is_symmetric { clause::DW_RUN_CLEARTYPE } else { clause::DW_RUN_CLEARTYPE_6X1 };
        for fit in [Fit::Default, Fit::Enabled, Fit::Disabled] {
            let nofit = fit == Fit::Disabled && (is_gdi || is_symmetric);
            let fixed_gdi = fit == Fit::Disabled && is_gdi;
            for em in [1, 31, 32, 33, 64] {
                for (x4, y4) in [(-7, -5), (-1, 3), (0, 0), (3, -2)] {
                    let glyph = [(0, 40)];
                    let _ = take();
                    let got = texture(&p, draw, fit, em, x4, y4, &glyph).unwrap();
                    let actual = take();
                    let want = want_run(&p, m, nofit, em, x4, y4, &glyph);
                    let mut expected = take();
                    expected.insert(grid_clause.as_str());
                    if fit != Fit::Default && !fixed_gdi {
                        expected.insert(clause::DW_RUN_FIT.as_str());
                    }
                    if fixed_gdi {
                        expected.insert(clause::DW_RUN_FIT_GDI.as_str());
                    }
                    if want.len() == 2 {
                        expected.insert(clause::DW_RUN_EMPTY.as_str());
                    }
                    assert_eq!(got, want[1..], "{draw:?} {fit:?} {em} {x4} {y4}");
                    assert_eq!(actual, expected, "{draw:?} {fit:?} {em} {x4} {y4}");
                    // Exclude the first and last texture rows: the gap is
                    // between visible contours, not merely outside the box.
                    if em >= 31 && got.len() > 3 {
                        black_row[usize::from(is_symmetric)] |= got[2..got.len() - 1].iter().any(|row| !row.is_empty() && row.bytes().all(|b| b == b'0'));
                    }
                    if em > 32 {
                        let scale = if nofit { Scale::Fixed16 } else { Scale::Direct };
                        let geometry = rects(&p, em, g, scale, x4, y4, &glyph);
                        let r = &geometry[0];
                        let off = count(&aliased(r, Dropout::Off).unwrap(), g, c);
                        let on = count(&aliased(r, Dropout::On).unwrap(), g, c);
                        let _ = take();
                        separate_bounds |= extent(&off) != extent(&on);
                    }
                }
            }
        }
    }
    assert_eq!(black_row, [true, true]);
    assert!(separate_bounds);
}
