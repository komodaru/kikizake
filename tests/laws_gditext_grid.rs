//! GDI text on a synthetic 1024-unit em at 16 ppem. A design unit is
//! exactly 1/64 pixel. Only font serialization and the command path use
//! kikizake code. Expected values come from the input rectangles.
use kikizake::{case::checked_cases, model::run_case, spec, ttf::{Font, Glyph}};

type Rect = (i32, i32, i32, i32);

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|v| format!("{v:02x}")).collect()
}

// A is variable. B has two separated bars. The space is blank.
// Cell rows are -2 through 5 inclusive, and advances are 4, 5 and 2.
fn font((l, b, r, t): Rect) -> String {
    let font = Font {
        upm: 1024,
        hhea: (384, -128, 0),
        os2: Some(4),
        typo: (384, -128, 0),
        win: (384, 128),
        fs_selection: 0x40,
        x_height: 256,
        cap_height: 384,
        strike: (0, 0),
        underline: (0, 0),
        script: [0; 8],
        fixed_pitch: false,
        symbol: false,
        vertical: false,
        family: "Kz Grid".into(),
        glyphs: vec![
            Glyph::default(),
            Glyph { adv: 256, rects: vec![(l as i16, b as i16, r as i16, t as i16)], vert: (0, 0) },
            Glyph { adv: 320, rects: vec![(0, -64, 128, 64), (64, 128, 192, 320)], vert: (0, 0) },
            Glyph { adv: 128, ..Glyph::default() },
        ],
        cmap: vec![(32, 3), (65, 1), (66, 2)],
    };
    hex(&font.bytes())
}

fn check(file: &str, bold: bool, italic: bool, commands: &str, expected: &[String], clause: &str) {
    let weight = if bold { 700 } else { 400 };
    let slant = u8::from(italic);
    let input = format!("case grid\ndib 0 12 9 32\nmemfont {file}\nfont 0 -16 0 0 {weight} {slant} 3 Kz Grid\n{commands}end\n");
    let cases = checked_cases(&input).unwrap();
    spec::take();
    let got = run_case(&cases[0]).unwrap_or_else(|e| panic!("{e:?} {input}"));
    assert!(spec::take().contains(clause), "{input}");
    assert_eq!(got[0], "memfont 1");
    assert_eq!(&got[1..], expected, "{input}");
}

/// Count centers independently on each axis. At least one dimension spans
/// several pixels. A thin isolated stroke missing all centers on the other
/// axis gets the first center past it, since there is no earlier black pixel.
fn axis(lo: i32, hi: i32, k: i32) -> (i32, Vec<u8>) {
    let mut counts = Vec::new();
    let mut first = 0;
    for pixel in -4..=34 {
        let hits = (0..k).filter(|&i| {
            let center = pixel * 64 + (2 * i + 1) * (32 / k);
            (lo..=hi).contains(&center)
        }).count();
        if hits != 0 {
            if counts.is_empty() {
                first = pixel;
            }
            counts.push(hits as u8);
        }
    }
    if counts.is_empty() {
        let index = (-4 * k..35 * k).find(|&i| (2 * i + 1) * (32 / k) > hi).unwrap();
        return (index.div_euclid(k), vec![1]);
    }
    (first, counts)
}

/// The buffer includes all rows, whereas metrics clip to the cell. Pack
/// mono words from left to right and emit them most-significant byte first.
fn image(left: i32, bottom: i32, rows: &[Vec<u8>], mono: bool, bold: bool) -> Vec<String> {
    let w = rows[0].len();
    let top = bottom + rows.len() as i32;
    let mut bytes = Vec::new();
    for row in rows.iter().rev() {
        if mono {
            for group in row.chunks(32) {
                let word = group.iter().enumerate().fold(0u32, |v, (i, &b)| v | u32::from(b) << (31 - i));
                bytes.extend(word.to_be_bytes());
            }
        } else {
            bytes.extend(row);
            bytes.resize(bytes.len().next_multiple_of(4), 0);
        }
    }
    let high = top.min(6);
    let metrics = format!("{w} {} {left} {high} {} 0", high - bottom.max(-2), 4 + u8::from(bold));
    let mut out = Vec::new();
    if mono {
        out.push(format!("glyph 1 {metrics}"));
    }
    out.push(format!("glyph {} {metrics}", bytes.len()));
    out.push(hex(&bytes));
    out
}

fn rectangle((l, b, r, t): Rect, k: i32, bold: bool) -> Vec<String> {
    let (left, cols) = axis(l, r, k);
    let (bottom, heights) = axis(b, t, k);
    let rows: Vec<_> = heights.into_iter().map(|h| {
        (0..cols.len() + usize::from(bold)).map(|i| {
            let own = cols.get(i).copied().unwrap_or(0);
            let prev = if bold && i > 0 { cols[i - 1] } else { 0 };
            ((own + prev) * h).min((k * k) as u8)
        }).collect()
    }).collect();
    image(left, bottom, &rows, k == 1, bold)
}

// All 64 phases × 8 stroke thicknesses × 2 orientations, followed by
// widths surrounding a DWORD boundary with rows beyond both cell edges.
fn rectangles() -> impl Iterator<Item = Rect> {
    (-32..32).flat_map(|p| {
        [1, 31, 32, 63, 64, 65, 95, 128].into_iter().flat_map(move |d| {
            [(p, -80, p + d, 144), (-80, p, 144, p + d)]
        })
    }).chain((31..=33).map(|w| (-64, -192, (w - 1) * 64, 448)))
}

/// 1,027 rectangles × both weights. Check GGO_METRICS and GGO_BITMAP,
/// including the empty glyph's distinct size in each mode.
#[test]
fn every_mono_stroke_phase() {
    let mut count = 0;
    for rect in rectangles() {
        let file = font(rect);
        for bold in [false, true] {
            let mut expected = rectangle(rect, 1, bold);
            let inc = 2 + u8::from(bold);
            expected.extend([format!("glyph 1 1 1 0 0 {inc} 0"), format!("glyph 0 1 1 0 0 {inc} 0")]);
            check(&file, bold, false, "glyph 0 65 0\nglyph 0 65 1\nglyph 0 32 0\nglyph 0 32 1\n", &expected, "GDI.TEXT.BITMAP");
            count += 1;
        }
    }
    assert_eq!(count, 2054);
}

/// Same grid for GGO_GRAY2/4/8_BITMAP, including fractional coverage,
/// bold saturation and zero padding to a whole number of DWORDs.
#[test]
fn every_gray_stroke_phase() {
    let mut count = 0;
    for rect in rectangles() {
        let file = font(rect);
        for bold in [false, true] {
            let mut expected = Vec::new();
            for k in [2, 4, 8] {
                expected.extend(rectangle(rect, k, bold));
                count += 1;
            }
            check(&file, bold, false, "glyph 0 65 4\nglyph 0 65 5\nglyph 0 65 6\n", &expected, "GDI.TEXT.GRAY");
        }
    }
    assert_eq!(count, 6162);
}

/// Signed shear 87/256 in design units. The endpoints at ±2 pixels
/// exercise both half ties. Widths are unchanged by the slant.
fn shift(y: i32) -> i32 {
    y.signum() * ((87 * y.abs() + 128) / 256)
}

/// 64 left-edge phases × 3 bottoms × 6 tops × 3 widths × both weights.
/// Check ABC and advance on the whole grid. At integral left edges also
/// compare mono pixels by a point-in-parallelogram determinant, avoiding
/// the unmeasured slanted dropout cases.
#[test]
fn every_italic_bearing_phase() {
    let mut count = 0;
    for l in -32..32 {
        for b in [-128, -64, 0] {
            for t in (64..=384).step_by(64) {
                for width in [64, 128, 256] {
                    let file = font((l, b, l + width, t));
                    let lo = l + shift(b);
                    let hi = l + width + shift(t);
                    for bold in [false, true] {
                        let left = (lo + 31).div_euclid(64);
                        let right = (hi + 32).div_euclid(64) + i32::from(bold);
                        let advance = 4 + i32::from(bold);
                        let mut expected = vec![
                            format!("widths 1 {advance}"),
                            format!("abc 1 {left},{},{}", right - left, advance - right),
                        ];
                        let mut commands = String::from("widths 0 65 65\nabc 0 65 65\n");
                        if l == 0 {
                            let rows: Vec<_> = (b / 64..t / 64).map(|j| {
                                let y = 64 * j + 32 - b;
                                (left..right).map(|i| {
                                    let cross = (64 * i + 32 - lo) * (t - b) - y * (shift(t) - shift(b));
                                    u8::from((0..=(width + 64 * i32::from(bold)) * (t - b)).contains(&cross))
                                }).collect()
                            }).collect();
                            expected.extend(image(left, b / 64, &rows, true, bold));
                            commands.push_str("glyph 0 65 0\nglyph 0 65 1\n");
                        }
                        check(&file, bold, true, &commands, &expected, "GDI.TEXT.ITALIC");
                        count += 1;
                    }
                }
            }
        }
    }
    assert_eq!(count, 6912);
}

/// Probe every target pixel against the three glyph shapes after undoing
/// the pen translation. The tall A is clipped by both cell edges. A marker
/// pixel tests transparency, including when the foreground overwrites it.
fn text_pixel(text: &str, mut x: i32, y: i32, bold: bool) -> bool {
    if !(0..8).contains(&y) {
        return false;
    }
    let extra = i32::from(bold);
    for c in text.chars() {
        let (advance, hit) = match c {
            'A' => (4, (-1..2 + extra).contains(&x)),
            'B' => (5, (5..7).contains(&y) && (0..2 + extra).contains(&x)
                || (1..4).contains(&y) && (1..3 + extra).contains(&x)),
            '_' => (2, false),
            _ => unreachable!(),
        };
        if hit {
            return true;
        }
        x -= advance + extra;
    }
    false
}

/// 15 horizontal × 11 vertical placements × 3 strings × both weights
/// on a transparent 12 × 9 DIB, comparing all BGRA bytes.
#[test]
fn every_transparent_text_placement() {
    let file = font((-64, -192, 128, 448));
    let mut count = 0;
    for x in -7..=7 {
        for y in -5..=5 {
            for text in ["AB", "B_A", "AAB"] {
                for bold in [false, true] {
                    let commands = format!("poke 0 5 4 12345678\ntext 0 #19a5f0\nbkmode 0 1\ntextout 0 {x} {y} {text}\ndump 0\n");
                    let mut out = vec!["ret 1".into(), "px 0 12 9 32".into()];
                    for j in 0..9 {
                        out.push((0..12).map(|i| {
                            if text_pixel(text, i - x, j - y, bold) {
                                "f0a51900"
                            } else if (i, j) == (5, 4) {
                                "12345678"
                            } else {
                                "00000000"
                            }
                        }).collect::<String>());
                    }
                    check(&file, bold, false, &commands, &out, "GDI.TEXT.DRAW");
                    count += 1;
                }
            }
        }
    }
    assert_eq!(count, 990);
}

/// An italic horizontal stroke between rows belongs to the first row of
/// its own box, not the row below it. The selected cell clips the reported
/// metrics only: an entirely clipped stroke keeps its packed buffer.
#[test]
fn every_thin_italic_boundary() {
    let mut count = 0;
    for bottom in [-192, -128, -64, 0, 64, 128] {
        for thickness in 1..=24 {
            let top = bottom + thickness;
            let file = font((0, bottom, 128, top));
            // The four corners project onto the x interval below; a column
            // through it crosses one stroke and has no competing neighbour.
            let left = (shift(bottom) + 31).div_euclid(64);
            let right = (128 + shift(top) + 32).div_euclid(64);
            for bold in [false, true] {
                let width = right - left + i32::from(bold);
                let row = (0xffu8 << (8 - width)).to_be_bytes();
                let advance = 4 + i32::from(bold);
                let metrics = if bottom < -128 {
                    format!("1 1 0 0 {advance} 0")
                } else {
                    format!("{width} 1 {left} {} {advance} 0", bottom / 64 + 1)
                };
                let expected = [format!("glyph 1 {metrics}"), format!("glyph 4 {metrics}"), format!("{}000000", hex(&row))];
                check(&file, bold, true, "glyph 0 65 0\nglyph 0 65 1\n", &expected, "GDI.TEXT.ITALIC");
                count += 1;
            }
        }
    }
    assert_eq!(count, 288);
}

/// A linked strike advances independently of the synthetic face's .notdef.
/// Compare every destination byte after placement, clipping, two separate
/// opaque fills and bold. The two e's are never looked up as a string.
#[test]
fn every_linked_pair_placement() {
    let file = font((0, 0, 128, 128));
    let mut count = 0;
    for bold in [false, true] {
        let advance = 4 + i32::from(bold);
        for x in -3..=3 {
            for y in -3..=2 {
                for mode in [1, 2] {
                    for flags in [0, 2, 4, 6] {
                        let commands = format!("widths 0 101 101\nextent 0 ee\nextentex 0 {advance} ee\ntext 0 #19a5f0\nbk 0 #336699\nbkmode 0 {mode}\nexttext 0 {x} {y} {flags} 3 1 11 7 ee\ndump 0\n");
                        let width = 2 * advance;
                        let mut out = vec!["widths 1 0".into(), format!("extent 1 {width} 8"),
                            format!("extentex 1 1 {width} 8 {advance}"), "ret 1".into(), "px 0 12 9 32".into()];
                        for j in 0..9 {
                            out.push((0..12).map(|i| {
                                let rect = (3..11).contains(&i) && (1..7).contains(&j);
                                let ink = [x, x + advance].iter().any(|pen| (0..=i32::from(bold)).any(|d| {
                                    let col = i - pen - d;
                                    match j - y {
                                        3 => (2..=4).contains(&col),
                                        4 => (1..=4).contains(&col),
                                        5 => matches!(col, 1 | 4),
                                        6 => (1..=3).contains(&col),
                                        _ => false,
                                    }
                                }));
                                let cell = (x..x + width).contains(&i) && (y..y + 8).contains(&j);
                                if flags & 4 != 0 && !rect {
                                    "00000000"
                                } else if ink {
                                    "f0a51900"
                                } else if (flags & 2 != 0 && rect) || (mode == 2 && cell) {
                                    "99663300"
                                } else {
                                    "00000000"
                                }
                            }).collect::<String>());
                        }
                        check(&file, bold, true, &commands, &out, "GDI.TEXT.FONT");
                        count += 1;
                    }
                }
            }
        }
    }
    assert_eq!(count, 672);
}
