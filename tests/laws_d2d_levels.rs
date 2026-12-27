//! Strength zero uses a single weight even for a colored brush (#758).
mod pairs;
use pairs::zip_eq;
use kikizake::model::d2d::cleartype::{Coverage, Ink, ZeroParams};
use std::str::SplitAsciiWhitespace;

fn number(fields: &mut SplitAsciiWhitespace<'_>) -> usize {
    fields.next().unwrap().parse().unwrap()
}

fn rgb(s: &str) -> [u8; 3] {
    assert_eq!(s.len(), 6);
    let [_, r, g, b] = u32::from_str_radix(s, 16).unwrap().to_be_bytes();
    [r, g, b]
}

fn rows(j: i32) -> [[u8; 3]; 5] {
    let y = 20 + j / 3;
    let x = 6 + (31 - y) * 5 / 6 + j % 3 - 1;
    std::array::from_fn(|i| {
        let left = (32 - y) * 5 - 1 - i32::try_from(i).unwrap();
        [-2, 0, 2].map(|s| u8::try_from(((x - 6) * 6 + s + 6 - left).clamp(0, 6)).unwrap())
    })
}

fn ink(id: usize) -> (Ink, [u8; 3]) {
    let color = match id {
        0 | 11 => [0.9, 0.3, 0.1],
        1 | 12 => [0.1, 0.6, 0.8],
        2 | 13 => [0.8, 0.6, 0.2],
        3 => [1.; 3],
        4 => [0.; 3],
        5 => [1., 0., 0.],
        6 => [0., 1., 0.],
        7 => [0., 0., 1.],
        8 => [0., 1., 1.],
        9 => [1., 0., 1.],
        10 => [1., 1., 0.],
        _ => unreachable!(),
    };
    let [r, g, b] = color;
    let (a, opacity) = match id { 1 => (0.7, 0.8), 2 => (1., 0.5), _ => (1., 1.) };
    let bg = match id { 0..=2 => [51, 102, 26], 4 => [255; 3], _ => [0; 3] };
    (Ink::new([r, g, b, a], opacity).unwrap(), bg)
}

fn zero_row(mut fields: SplitAsciiWhitespace<'_>, ink: Ink, bg: [u8; 3], g: usize, k: usize, bgr: bool) {
    let params = match (g,k) {
        (10,0) => ZeroParams::Linear,
        (10,5) => ZeroParams::LinearContrastHalf,
        (18,0) => ZeroParams::Gamma18,
        (18,5) => ZeroParams::Gamma18ContrastHalf,
        _ => unreachable!(),
    };
    for j in 0..18 {
        let Coverage::Zero { mask, .. } = Coverage::from_rows(rows(j), 0.).unwrap() else { panic!() };
        let coverage = Coverage::Zero { mask, params };
        let got = ink.over_coverage(bg, if bgr { coverage.bgr() } else { coverage });
        assert_eq!(got, rgb(fields.next().unwrap()), "{ink:?} {params:?} j={j}");
    }
    assert!(fields.next().is_none());
}

#[test]
fn zero_and_separate_grayscale_controls() {
    let mut lines = include_str!("fixtures/d2d-level-zero.txt").lines();
    let mut ct = Vec::new();
    let mut gray = Vec::new();
    let mut gray_one = Vec::new();
    for aa in 0..3 {
        for geo in ["RGB", "BGR"] {
            for g in [10,18] {
                for k in [0,5] {
                    for c in 0..14 {
                        let mut f = lines.next().unwrap().split_ascii_whitespace();
                        assert_eq!(number(&mut f), aa);
                        assert_eq!(f.next(), Some(geo));
                        assert_eq!([number(&mut f), number(&mut f), number(&mut f)], [g,k,c]);
                        let pixels = f.clone().map(rgb).collect::<Vec<_>>();
                        assert_eq!(pixels.len(), 18);
                        if aa == 0 {
                            let (brush, bg) = ink(c);
                            zero_row(f, brush, bg, g, k, geo=="BGR");
                            ct.push(pixels);
                        } else if aa == 1 {
                            gray.push(pixels);
                        } else {
                            gray_one.push(pixels);
                        }
                    }
                }
            }
        }
    }
    assert!(lines.next().is_none());
    assert_eq!(ct.len(),112);
    assert_eq!(gray,gray_one);
    assert_eq!(ct[3][1],[128;3]);
    assert_eq!(gray[3][1],[96;3]);
    for (i,(a,b)) in zip_eq(ct.chunks_exact(14), gray.chunks_exact(14)).enumerate() {
        let diff = zip_eq(a.iter().flatten().flatten(), b.iter().flatten().flatten()).filter(|(x,y)| x!=y).count();
        assert_eq!(diff,[280,276,286,278][i%4]);
    }
}

#[test]
fn grid_256_colors() {
    let mut lines = include_str!("fixtures/d2d-level-grid.txt").lines();
    for id in 0..256 {
        for g in [10,18] {
            for k in [0,5] {
                let mut f = lines.next().unwrap().split_ascii_whitespace();
                assert_eq!([number(&mut f), number(&mut f), number(&mut f)], [id,g,k]);
                let [r,gc,b] = std::array::from_fn(|_| f.next().unwrap().parse::<f32>().unwrap());
                let bg = rgb(f.next().unwrap());
                zero_row(f, Ink::new([r,gc,b,1.],1.).unwrap(), bg, g, k, false);
            }
        }
    }
    assert!(lines.next().is_none());
}

#[test]
fn level_selects_path_even_for_equal_masks() {
    let (brush,bg) = ink(0);
    let flat = [[3;3];5];
    let zero = Coverage::from_rows(flat, 0.).unwrap();
    let positive = Coverage::from_rows(flat, 1.).unwrap();
    assert!(matches!(zero, Coverage::Zero { mask: 128, .. }));
    assert!(matches!(positive, Coverage::Positive([128,128,128])));
    assert_eq!(brush.over_coverage(bg,zero),[148,88,26]);
    assert_eq!(brush.over_coverage(bg,positive),[182,89,26]);
    assert_eq!(brush.over(bg,[128;3]),[182,89,26]);
    for v in [f32::NAN,-0.1,1.1] {
        assert!(Coverage::from_rows(flat,v).is_none());
    }
    assert!(Coverage::from_rows([[7;3];5],0.).is_none());
}

#[test]
fn combined_zero_and_positive() {
    let mut lines = include_str!("fixtures/d2d-level-combined.txt").lines();
    for geo in ["RGB","BGR"] {
        for t in [0,1,7,100,125,250,375,500,625,750,875,999,1000] {
            for c in 0..3 {
                let mut f = lines.next().unwrap().split_ascii_whitespace();
                assert_eq!(f.next(), Some(geo));
                assert_eq!([number(&mut f),number(&mut f)], [t,c]);
                let (brush,bg) = ink(c);
                for j in 0..18 {
                    let cov = Coverage::from_rows(rows(j), f32::from(u16::try_from(t).unwrap()) / 1000.).unwrap();
                    let got = brush.over_coverage(bg, if geo=="RGB" { cov } else { cov.bgr() });
                    assert_eq!(got,rgb(f.next().unwrap()));
                }
                assert!(f.next().is_none());
            }
        }
    }
    assert!(lines.next().is_none());
}

#[test]
fn subnormal_strength_uses_the_positive_path() {
    let mut recorded = include_str!("fixtures/d2d-level-tiny.txt").lines();
    for geometry in ["RGB", "BGR"] {
        for bits in [0, 1, 2, 0x00400000, 0x007fffff, 0x00800000, 0x00800001,
                     0x32ffffff, 0x33000000, 0x33000001, 0x33000002,
                     0x332aaaaa, 0x332aaaab, 0x33aaaaaa, 0x33aaaaab,
                     0x34200000, 0x34200001, 0x347fffff, 0x34800000,
                     0x34900000, 0x34900001,
                     0x3a800000, 0x3b000000, 0x3b800000, 0x3b808081, 0x3c000000] {
            for id in 0..3 {
                let mut fields = recorded.next().unwrap().split_ascii_whitespace();
                assert_eq!(fields.next(), Some(geometry));
                assert_eq!(u32::from_str_radix(fields.next().unwrap(), 16).unwrap(), bits);
                assert_eq!(number(&mut fields), id);
                let (brush, bg) = ink(id);
                for j in 0..18 {
                    let cov = Coverage::from_rows(rows(j), f32::from_bits(bits)).unwrap();
                    let actual = brush.over_coverage(bg, if geometry == "RGB" { cov } else { cov.bgr() });
                    assert_eq!(actual, rgb(fields.next().unwrap()), "{geometry} {bits:08x} {id} {j}");
                }
                assert!(fields.next().is_none());
            }
        }
    }
    assert!(recorded.next().is_none());
}

/// Windows x86 (#758), triangle at 32 ppem, RGB pixel (15, 20).
/// The two adjacent levels in the last rows reverse the red step in mode 5.
#[test]
fn natural_and_symmetric_level_boundaries() {
    use kikizake::model::d2d::cleartype::{level_mask, natural_mask};
    let samples = rows(1);
    assert_eq!(samples[2], [1, 3, 5]);
    for (bits, natural, symmetric) in [
        (0x3c40_c0b1, [127, 128, 128], [126, 128, 128]),
        (0x3d40_c0c0, [124, 128, 132], [123, 128, 131]),
        (0x3d40_c0c1, [124, 128, 132], [124, 128, 131]),
    ] {
        let level = f32::from_bits(bits);
        assert_eq!(natural_mask(samples[2], level), Some(natural));
        assert_eq!(level_mask(samples, level), Some(symmetric));
    }
    assert_eq!(natural_mask([0, 3, 6], 0.0), Some([128; 3]));
    assert_eq!(natural_mask([0, 3, 6], 1.0), Some([0, 128, 255]));
    assert_eq!(natural_mask([0, 3, 7], 1.0), None);
    for level in [f32::NAN, -1.0, 1.01, f32::INFINITY] {
        assert_eq!(natural_mask(samples[2], level), None);
    }
}

/// Weighted RGB bytes in the order emitted by windows_d2d_levels --boundary.
#[test]
fn boundary_sweep() {
    use kikizake::model::d2d::cleartype::{level_mask, natural_mask};
    let mut levels = vec![0.0_f32, 0.125, 0.25, 0.5, 0.75, 0.875, 1.0];
    for k in 1u8..85 {
        let bits = (f32::from(k) / 85.0).to_bits();
        for delta in [-16, -2, -1, 0, 1, 2, 16] {
            levels.push(f32::from_bits(bits.checked_add_signed(delta).unwrap()));
        }
    }
    assert_eq!(levels.len(), 595);
    for (natural, bgr, expected) in [
        (true, false, 54874134643u64),
        (true, true, 54873527613),
        (false, false, 54743271368),
        (false, true, 54742664312),
    ] {
        let mut weight = 0u64;
        let mut total = 0u64;
        for &level in &levels {
            for j in 0..18 {
                let samples = rows(j);
                let mut mask = if natural {
                    natural_mask(samples[2], level).unwrap()
                } else {
                    level_mask(samples, level).unwrap()
                };
                if bgr {
                    mask.reverse();
                }
                for value in mask {
                    weight += 1;
                    total += weight * u64::from(value);
                }
            }
        }
        assert_eq!(total, expected);
    }
}

/// Each cell has 45 measurements (three geometries, fifteen strengths).
#[test]
fn software_dc_text_antialiasing() {
    use kikizake::model::d2d::cleartype::{Rendering, TextAa, TextOutcome};
    use TextOutcome::{Aliased, ClearType, Grayscale, InvalidArgument};
    let filtered = [ClearType, ClearType, Grayscale, InvalidArgument];
    for (mode, expected) in [
        (Rendering::Default, [ClearType, ClearType, Grayscale, Aliased]),
        (Rendering::Aliased, [Aliased, InvalidArgument, InvalidArgument, Aliased]),
        (Rendering::GdiClassic, filtered),
        (Rendering::GdiNatural, filtered),
        (Rendering::Natural, filtered),
        (Rendering::NaturalSymmetric, filtered),
        (Rendering::Outline, [Grayscale, InvalidArgument, Grayscale, Aliased]),
    ] {
        let requests = [TextAa::Default, TextAa::ClearType, TextAa::Grayscale, TextAa::Aliased];
        assert_eq!(requests.map(|aa| mode.text_outcome(aa)), expected, "{mode:?}");
    }
}

/// The last float before one still selects the filled path, even though
/// its rounded alpha byte is 255. Both alpha inputs participate.
#[test]
fn outline_opacity_boundary() {
    use kikizake::model::d2d::cleartype::OutlineBrush;
    use kikizake::model::d2d::cleartype::OutlineCoverage::{FilledPath, OpaqueText};
    let below = f32::from_bits(0x3f7f_ffff);
    let values = [0.0, 0.5, 254.0 / 255.0, below, 1.0];
    for (i, alpha) in values.into_iter().enumerate() {
        for (j, opacity) in values.into_iter().enumerate() {
            let expected = if (i, j) == (4, 4) { OpaqueText } else { FilledPath };
            for [r, g, b] in [[223, 87, 15], [49, 102, 225]] {
                let channel = |v: u8| f32::from(v) / 255.0;
                let ink = Ink::new([channel(r), channel(g), channel(b), alpha], opacity).unwrap();
                assert_eq!(OutlineBrush::Solid(ink).grayscale_outline(), expected, "alpha {i}, opacity {j}");
            }
        }
    }
    for brush in [OutlineBrush::LinearGradient, OutlineBrush::RadialGradient, OutlineBrush::Bitmap] {
        assert_eq!(brush.grayscale_outline(), FilledPath);
    }
}

#[test]
fn aliased_triangle_vertical_edge() {
    use kikizake::model::d2d::cleartype::triangle_aliased_edge;
    let mut rows = include_str!("fixtures/d2d-edge-x86-cp932.txt").lines();
    for size in 10..=41 {
        let first = triangle_aliased_edge(size).unwrap();
        for k in 0..1024 {
            let mut fields = rows.next().unwrap().split_ascii_whitespace();
            assert_eq!(number(&mut fields), usize::from(size));
            assert_eq!(number(&mut fields), usize::from(k));
            let lit = |on| if on { Some("ffffff") } else { Some("000000") };
            assert_eq!(fields.next(), lit(k >= first), "text {size} {k}");
            assert_eq!(fields.next(), lit(k > 512), "fill {size} {k}");
            assert!(fields.next().is_none());
        }
    }
    assert!(rows.next().is_none());
    assert_eq!(triangle_aliased_edge(9), None);
    assert_eq!(triangle_aliased_edge(42), None);
}

#[test]
fn aliased_triangle_under_vertical_shear() {
    use kikizake::model::d2d::cleartype::triangle_shear_lit;
    let mut rows = include_str!("fixtures/d2d-shear-x86-cp932.txt").lines();
    let sizes = [24, 28, 32, 36, 37];
    for u in sizes {
        for v in sizes {
            for step in -48..=48 {
                let mut fields = rows.next().unwrap().split_ascii_whitespace();
                assert_eq!(number(&mut fields), usize::from(u));
                assert_eq!(number(&mut fields), usize::from(v));
                assert_eq!(fields.next().unwrap().parse::<i8>().unwrap(), step);
                let lit = triangle_shear_lit(u, v, step).unwrap();
                let text = if lit { "ffffff" } else { "000000" };
                assert_eq!(fields.next(), Some(text), "{u} {v} {step}");
                assert_eq!(fields.next(), Some("000000"));
                assert!(fields.next().is_none());
            }
        }
    }
    assert!(rows.next().is_none());
    assert_eq!(triangle_shear_lit(25, 32, 0), None);
    assert_eq!(triangle_shear_lit(32, 38, 0), None);
    assert_eq!(triangle_shear_lit(32, 32, -49), None);
    assert_eq!(triangle_shear_lit(32, 32, 49), None);
}
