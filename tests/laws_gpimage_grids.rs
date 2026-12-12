//! Integer placement oracles for the four GDI+ scaled image paths.
use kikizake::model::gdiplus::Round;
use kikizake::model::gpimage::{render, Draw, Span};
use kikizake::model::gpstretch::Kernel;
use kikizake::spec;

const ARCHES: [(Round, bool); 2] = [(Round::Nearest, true), (Round::Down, false)];

/// Every source and target extent in {1,2,4,8,16} along each axis, with
/// both pixel offsets. Over these ratios the coordinates in units of
/// 1/32 are exact. x86 bilinear rounds after each pass, x64 only once.
#[test]
fn nearest_and_bilinear_dyadic_grids() {
    let sizes = [1, 2, 4, 8, 16];
    for (r, x86) in ARCHES {
        for half in [false, true] {
            for sw in sizes {
                for sh in sizes {
                    for dw in sizes {
                        for dh in sizes {
                            let d = Draw { src: [0, 0, sw, sh], dst: [0, 0, dw, dh],
                                image: (sw, sh), target: (dw, dh), half };
                            let texel = |x, y| {
                                if (0..sw).contains(&x) && (0..sh).contains(&y) {
                                    u32::from_be_bytes([255, (17 * x) as u8, (17 * y) as u8, ((x ^ y) * 17) as u8])
                                } else { 0 }
                            };
                            let pos = |i, s, t| (32 * i + 16 * i64::from(half)) * s / t - 16 * i64::from(half);
                            for span in [Span::Nearest, Span::Bilinear] {
                                let pixels = render(r, span, &d, x86, |x, y| Ok(texel(x, y))).unwrap();
                                assert_eq!(pixels.len() as i64, dw * dh);
                                for (index, (x, y, pixel)) in pixels.into_iter().enumerate() {
                                    assert_eq!(y * dw + x, index as i64);
                                    let (u, v) = (pos(x, sw, dw), pos(y, sh, dh));
                                    let want = if span == Span::Nearest {
                                        texel((u + 16).div_euclid(32), (v + 16).div_euclid(32))
                                    } else {
                                        let (i, j) = (u.div_euclid(32), v.div_euclid(32));
                                        let (a, b) = (u.rem_euclid(32), v.rem_euclid(32));
                                        let rows = [[texel(i,j), texel(i+1,j)], [texel(i,j+1), texel(i+1,j+1)]];
                                        u32::from_be_bytes([0,1,2,3].map(|lane: usize| {
                                            let [p, q] = rows.map(|pair| {
                                                let [lo, hi] = pair.map(|c| i64::from(c.to_be_bytes()[lane]));
                                                let row = lo * (32-a) + hi * a;
                                                if x86 { (row + 16) / 32 } else { row }
                                            });
                                            let scale = if x86 { 32 } else { 1024 };
                                            ((p * (32-b) + q * b + scale / 2) / scale) as u8
                                        }))
                                    };
                                    assert_eq!(pixel, want, "{r:?} {span:?} {d:?} ({x},{y})");
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Simpson's rule is exact on each polynomial piece. At double scale
/// every boundary index is divisible by 64, away from the measured
/// one-unit adjustments in the single-precision cubic table.
fn integral(k: Kernel, i: i64) -> i64 {
    let x = match k {
        Kernel::Tent => i as f64 / 128.0,
        Kernel::Cubic => (i as f64 + 0.5) / 128.0,
    };
    let kernel = |x: f64| {
        let t = x.abs();
        match k {
            Kernel::Tent => (1.0 - t).max(0.0),
            Kernel::Cubic if t <= 1.0 => 1.0 - 2.0*t*t + t*t*t,
            Kernel::Cubic => (1.0-t)*(2.0-t)*(2.0-t),
        }
    };
    let mut area = 0.0;
    for a in [-2.0, -1.0, 0.0, 1.0] {
        let b = x.clamp(a, a+1.0);
        area += (b-a) * (kernel(a) + 4.0 * kernel((a+b)/2.0) + kernel(b)) / 6.0;
    }
    (area * 65536.0).round() as i64
}

/// Every binary bitmap of width and height 1..3, doubled with the
/// corner offset. Transparent texels surround the bitmap. Check both
/// separable passes, channel saturation, and x86 vertical quantization.
/// The small widths exclude the x86 middle-column MMX fast path.
#[test]
fn high_quality_binary_images() {
    for kernel in [Kernel::Tent, Kernel::Cubic] {
        let weights: [[i64; 3]; 6] = std::array::from_fn(|x| std::array::from_fn(|j| {
            let center = 128 * j as i64 - 64 * x as i64;
            integral(kernel, center + 64) - integral(kernel, center - 64)
        }));
        for (r, x86) in ARCHES {
            spec::take();
            for w in 1..=3 {
                for h in 1..=3 {
                    let d = Draw { src: [0,0,w,h], dst: [0,0,2*w,2*h], image: (w,h), target: (2*w,2*h), half: false };
                    for bits in 0..1_i64 << (w*h) {
                        let texel = |x: i64, y: i64| if bits & (1 << (y*w+x)) != 0 { 255_i64 } else { 0 };
                        let pixels = render(r, Span::Stretch(kernel), &d, x86,
                            |x, y| Ok(u32::from_be_bytes([texel(x,y) as u8; 4]))).unwrap();
                        assert_eq!(pixels.len() as i64, 4*w*h);
                        for (index, (x,y,pixel)) in pixels.into_iter().enumerate() {
                            assert_eq!(y * 2*w + x, index as i64);
                            let shift = if x86 { 2 } else { 0 };
                            let mut sum = 0;
                            for row in 0..h {
                                let horizontal: i64 = (0..w).map(|col| texel(col,row) * weights[x as usize][col as usize]).sum();
                                let byte = ((horizontal + 32768) >> 16).clamp(0,255);
                                sum += byte * (weights[y as usize][row as usize] >> shift);
                            }
                            let want = ((sum + (32768 >> shift)) >> (16-shift)).clamp(0,255) as u8;
                            assert_eq!(pixel.to_be_bytes(), [want; 4], "{r:?} {kernel:?} {w}x{h} mask {bits} ({x},{y})");
                        }
                    }
                }
            }
            let id = match kernel { Kernel::Tent => "GP.DRAW.HQ_BILINEAR", Kernel::Cubic => "GP.DRAW.HQ_BICUBIC" };
            assert!(spec::take().contains(id));
        }
    }
}
