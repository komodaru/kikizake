//! DirectWrite design metrics and pixel advances on finite integer
//! domains. Keep the oracle in design units and exact fractions.
use kikizake::{
    case::checked_cases,
    generators::dwrite::font,
    model::{
        dwrite::{GlyphMetrics, Step, classic_px, glyph_metrics, metrics, phantom_px},
        run_case,
    },
    spec,
    ttf::{Glyph, Os2, Parsed},
};

/// Every nonzero units-per-em word and all combinations of absent,
/// explicit zero and explicit nonzero underline settings. The head
/// bounds vary independently of the generated glyphs.
#[test]
fn head_and_missing_table_defaults() {
    for upm in 1..=u16::MAX {
        for post in [None, Some((-25, 0, 0)), Some((-26, 17, 0))] {
            let x = upm as i16;
            let p = Parsed {
                upm,
                head_box: (x.min(0), -5, x.max(0), 7),
                hhea: Some((700, -211, -13)),
                post,
                ..Default::default()
            };
            let m = metrics(&p);
            assert_eq!((m.upm, m.bbox), (upm, [x.min(0), 7, x.max(0), -5]));
            assert_eq!((m.asc, m.desc, m.gap, m.typo), (700, 211, 0, false));
            let thick = if let Some((_, 17, _)) = post { 17 } else { upm / 14 + u16::from(upm % 14 >= 7) };
            assert_eq!((m.ulthick, m.stthick, m.stpos), (thick, thick, (upm / 3) as i16));
            assert_eq!(m.ulpos, post.map_or(-((upm / 10) as i16), |v| v.0));
            assert_eq!((m.x, m.cap), (upm / 2, ((7 * u32::from(upm)) / 10) as u16));
        }
    }
}

/// Exercise every signed script offset, including -32768, and the
/// independently signed interpretation of the Win descent field.
#[test]
fn script_and_win_words() {
    for y in i16::MIN..=i16::MAX {
        let o = Os2 { win: (600, y as u16), script: [11, 13, 17, y, 19, 23, 29, 31], ..Default::default() };
        let m = metrics(&Parsed { upm: 1024, os2: Some(o), ..Default::default() });
        assert_eq!(m.sub, [17, (-i32::from(y)) as i16, 11, 13]);
        assert_eq!(m.sup, [29, 31, 19, 23]);
        assert_eq!(m.desc, y.unsigned_abs());
    }
}

/// Cross every low byte of fsSelection with OS/2 versions 0..5,
/// both signs and zero for both descenders and line gaps, and zero or
/// explicit cap/x heights. Typographic values override only line metrics.
#[test]
fn typographic_and_win_precedence() {
    for version in 0..=5 {
        for fs_selection in 0..=255 {
            for desc in [-200, 0, 200] {
                for td in [-95, 0, 95] {
                    for gap in [-50, 0, 50] {
                        for (x_height, cap_height) in [(0, 0), (451, 710), (0, 710), (451, 0)] {
                            let o = Os2 {
                                version,
                                fs_selection,
                                win: (740, 160),
                                typo: (640, td, -11),
                                x_height,
                                cap_height,
                                strike: (51, 304),
                                ..Default::default()
                            };
                            let p =
                                Parsed { upm: 1000, hhea: Some((750, desc, gap)), os2: Some(o), ..Default::default() };
                            let m = metrics(&p);
                            let typo = fs_selection >= 128;
                            let want = if typo {
                                (640, (-td).max(0) as u16, -11)
                            } else {
                                (740, 160, (desc.abs() + gap.max(0) - 150).max(0))
                            };
                            assert_eq!((m.asc, m.desc, m.gap, m.typo), (want.0, want.1, want.2, typo));
                            assert_eq!((m.stthick, m.stpos), (51, 304));
                            assert_eq!(m.x, if version < 2 || x_height == 0 { 500 } else { x_height as u16 });
                            assert_eq!(m.cap, if version < 2 || cap_height == 0 { 700 } else { cap_height as u16 });
                        }
                    }
                }
            }
        }
    }
}

/// All ordered bounding boxes within [-3,3]^2, including an empty
/// glyph, advances 0..8, with and without vmtx/OS2 and both signs
/// of the descender. Recover each edge from its side bearing.
#[test]
fn glyph_edges_and_vertical_origin() {
    for vertical in [false, true] {
        for fs in [None, Some(0), Some(128)] {
            for d in [-3, 0, 3] {
                let mut p = Parsed {
                    upm: 16,
                    hhea: Some((9, d, 0)),
                    os2: fs.map(|fs_selection| Os2 {
                        fs_selection,
                        typo: (6, d, 1),
                        win: (13, 4),
                        ..Default::default()
                    }),
                    vmtx: vertical.then(|| vec![(11, -2)]),
                    hmtx: vec![(0, -4)],
                    glyphs: vec![None],
                    num_glyphs: 1,
                    ..Default::default()
                };
                let m = metrics(&p);
                for adv in 0..=8 {
                    p.hmtx[0].0 = adv;
                    let mut verify = |bbox: Option<(i16, i16, i16, i16)>| {
                        p.glyphs[0] = bbox.map(|b| (b, Vec::new()));
                        let (l, b, r, t) = bbox.unwrap_or((-4, 0, -4, 0));
                        let (l, b, r, t) = (i32::from(l), i32::from(b), i32::from(r), i32::from(t));
                        let (height, origin) = if vertical {
                            (11, t - 2)
                        } else if fs.is_some() {
                            (6 + i32::from(d.abs()), 6)
                        } else {
                            (9 + i32::from(d.max(0)), 9)
                        };
                        let g = glyph_metrics(&p, &m, 0).unwrap();
                        assert_eq!(
                            g,
                            GlyphMetrics {
                                adv: u32::from(adv),
                                lsb: l,
                                rsb: i32::from(adv) - r,
                                advh: height as u32,
                                voy: origin,
                                tsb: origin - t,
                                bsb: b + height - origin
                            }
                        );
                    };
                    verify(None);
                    for l in -3..=3 {
                        for r in l..=3 {
                            for b in -3..=3 {
                                for t in b..=3 {
                                    verify(Some((l, b, r, t)));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// Collapse the cascade of roundings into one Euclidean quotient.
// Rounding at 26.6 and then to pixels adds 32.5/64, with the
// intermediate sixteenth step 34.5/64. A negative 16.16 tie goes
// away from zero, hence one integer unit less in the numerator.
fn phantom(a: i64, p: i64, u: i64, natural: bool) -> i64 {
    let bias = if natural { 69 } else { 65 };
    (131072 * a * p + (1024 * bias + 1) * u - i64::from(a < 0)).div_euclid(131072 * u)
}
fn classic(a: i64, p: i64, u: i64) -> i64 {
    if p > 255 {
        return phantom(a, p, u, false);
    }
    let trunc = (65536 * p - (65536 * p) % u) / u;
    (a * trunc + 32768).div_euclid(65536)
}

/// Every signed design advance in [-em,em] for the given binary and
/// decimal em sizes, and every ppem across the 255/256 transition.
#[test]
fn advance_rounding_thresholds() {
    for u in [16, 500, 1000, 1024, 2000, 2048, 4096] {
        for p in 1..=320 {
            for a in -u..=u {
                assert_eq!(phantom_px(a, p, u, Step::Sixteenth), phantom(a, p, u, true));
                assert_eq!(phantom_px(a, p, u, Step::Pixel), phantom(a, p, u, false));
                assert_eq!(classic_px(a, p, u), classic(a, p, u));
            }
        }
    }
}

/// Place each advance from zero through one em at every power of two
/// ppem below 1024. Blank outlines isolate both advance dimensions and
/// the origin. The fractions are exact multiples of 1/1024. Sideways
/// vertical conversion can lose one fixed-point unit, less than half
/// a design unit. Check serialized placements and the complete glyph.
#[test]
fn glyph_and_shape_advances_through_api() {
    for first in (0..=1024).step_by(16) {
        let mut f = font(0);
        f.upm = 1024;
        f.symbol = false;
        f.vertical = true;
        f.glyphs.truncate(1);
        f.cmap.clear();
        let mut codes = String::new();
        let mut gids = String::new();
        let widths = first..=(first + 15).min(1024);
        for a in widths.clone() {
            let g = f.glyphs.len() as u16;
            f.glyphs.push(Glyph { adv: a, rects: vec![], vert: (1024 - a, a as i16) });
            let code = 64 + u32::from(g);
            f.cmap.push((code, g));
            codes += &format!(" {code}");
            gids += &format!(" {g}");
        }
        let hex: String = f.bytes().iter().map(|b| format!("{b:02x}")).collect();
        let mut input = format!("case dw\ndwfont {hex}\n");
        let mut want = Vec::new();
        for exp in 0..=9 {
            let p = 1_i64 << exp;
            let scale = 1024 / p;
            input += &format!("dwshape {p}{codes}\n");
            for (label, natural) in [("gdiplace", false), ("natplace", true)] {
                let mut row = format!("{label} hr 00000000");
                for a in widths.clone().map(i64::from) {
                    let px = if natural { phantom(a, p, 1024, true) } else { classic(a, p, 1024) };
                    row += &format!(" {:08x}/00000000/00000000", (px as f32).to_bits());
                }
                want.push(row);
            }
            for natural in 0..=1 {
                for side in 0..=1 {
                    input += &format!("dwgdiglyph {p} 1 {natural} {side}{gids}\n");
                    for a in widths.clone().map(i64::from) {
                        let adv = scale
                            * if side == 1 {
                                phantom(a, p, 1024, false)
                            } else if natural == 1 {
                                phantom(a, p, 1024, true)
                            } else {
                                classic(a, p, 1024)
                            };
                        let h = -scale * phantom(a - 1024, p, 1024, false);
                        let y = scale * ((128 * a * p + 65 * 1024) / (128 * 1024));
                        want.push(format!("glyph adv {adv} lsb 0 rsb {adv} tsb {y} advh {h} bsb {} voy {y}", h - y));
                    }
                }
            }
        }
        input += "end\n";
        spec::take();
        let out = run_case(&checked_cases(&input).unwrap()[0]).unwrap();
        let hits = spec::take();
        for clause in ["DW.GDI.GLYPH", "DW.GDI.GLYPH.H", "DW.SHAPE.NATPLACE", "DW.SHAPE.GDIPLACE"] {
            assert!(hits.contains(clause));
        }
        let actual: Vec<_> = out
            .iter()
            .filter(|s| s.starts_with("glyph ") || s.starts_with("gdiplace ") || s.starts_with("natplace "))
            .collect();
        assert_eq!(actual.len(), want.len());
        for (i, row) in actual.into_iter().enumerate() {
            assert_eq!(row, &want[i], "first={first}, line={i}");
        }
    }
}
