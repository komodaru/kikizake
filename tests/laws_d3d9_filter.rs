//! Direct3D 9 texture filtering through the complete draw path. Use an exact
//! integer grid for texel and tap positions, independently of the f32 sampler.

use kikizake::{case::checked_cases, model::run_case, spec};

/// A ramp byte at offset i has value i mod 256. Read a channel of an
/// 8-by-8 ramp texture directly in the render target's B,G,R,A order.
fn channel(fmt: u32, x: i32, y: i32, k: usize, aniso: bool) -> f64 {
    let pixel = 8 * y + x.rem_euclid(8);
    let word = |offset: i32| 257 * (offset % 256) + 256;
    if fmt == 23 {
        let value = word(2 * pixel);
        let (shift, mask) = [(0, 31), (5, 63), (11, 31), (0, 0)][k];
        return if mask == 0 { 1.0 } else { f64::from((value >> shift) & mask) / f64::from(mask) };
    }
    let value = word(8 * pixel + [4, 2, 0, 6][k]);
    if fmt == 36 {
        return f64::from(value) / 65535.0;
    }
    // In this ramp the only exponent-31 words are NaNs.
    let sign = if value >= 32768 { -1.0 } else { 1.0 };
    let fraction = f64::from(value % 1024);
    sign * match value / 1024 % 32 {
        0 => fraction / 16777216.0,
        31 if aniso => f64::NAN,
        31 => 0.0,
        exp => (1024.0 + fraction) * 2f64.powi(exp - 25),
    }
}

fn reference(fmt: u32, filter: u32, ratio: i32, origin: i32, x: i32, y: i32) -> String {
    // Units of 1/640 texel represent each 1/128 phase, the 1/64 point
    // threshold, the 1/32 linear weights and both exact tap patterns.
    let center = 5 * origin + 160 * ratio * (2 * x + 1);
    let offsets: &[i32] = match (filter, ratio) {
        (3, 3) => &[-160, 160], // r=1.5: +/- 1/4
        (3, 6) => &[-576, -192, 192, 576], // r=3: +/- 3/10 and +/- 9/10
        _ => &[0],
    };
    let mut pixel = String::new();
    for k in 0..4 {
        let texel = |i, j| channel(fmt, i, j, k, filter == 3);
        let sample = |offset: i32| {
            if filter == 1 {
                return texel((center + 5) / 640, y);
            }
            let q = (center + offset - 320_i32).div_euclid(20);
            let u = q.div_euclid(32);
            let t = f64::from(q.rem_euclid(32)) / 32.0;
            // v is a texel center. The other row still matters for NaNs.
            let top = texel(u, y) * (1.0 - t) + texel(u + 1, y) * t;
            let bottom = texel(u, y + 1) + texel(u + 1, y + 1);
            if bottom.is_nan() { f64::NAN } else { top }
        };
        let result = offsets.iter().copied().map(sample).sum::<f64>() / offsets.len() as f64;
        let byte = (result.clamp(0.0, 1.0) as f32 * 255.0).round_ties_even() as u8;
        pixel.push_str(&format!("{byte:02x}"));
    }
    pixel
}

/// Every 1/128 texel phase across one full wrap period. The horizontal
/// derivative is 1.5 or 3 texels, the vertical derivative exactly one.
#[test]
fn nonbyte_texture_filters_follow_the_rational_tap_grid() {
    for fmt in [23, 36, 113] {
        for (filter, ratio) in [(1, 3), (2, 3), (3, 3), (3, 6)] {
            for origin in 0..1024 {
                let vertex = |x: i32, y: i32| {
                    let bits = |v: f32| format!("{:#x}", v.to_bits());
                    let u = (origin as f32 / 128.0 + x as f32 * ratio as f32 / 2.0) / 8.0;
                    let v = y as f32 / 8.0;
                    format!("{} {} 0 0x3f800000 0xffffffff {} {}", bits(x as f32 - 0.5), bits(y as f32 - 0.5), bits(u), bits(v))
                };
                let mag = filter.min(2);
                let text = format!("case filter
device swvp
d9target 4 4 21
d9clear 1 0 0 0
d9tex 0 8 8 {fmt}
d9texfill 0 ramp
d9settex 0 0
tss set 0 1 2
tss set 0 4 2
ss set 0 5 {mag}
ss set 0 6 {filter}
ss set 0 7 0
ss set 0 10 4
d9fvf 0x144
d9draw 5 4 {} {} {} {}
d9rt
end
", vertex(0, 0), vertex(4, 0), vertex(0, 4), vertex(4, 4));
                let cases = checked_cases(&text).unwrap();
                spec::take();
                let out = run_case(&cases[0]).unwrap_or_else(|e| panic!("{text}{e:?}"));
                let hits = spec::take();
                let id = match (filter, ratio) {
                    (1, _) => "D3D9.TEX.POINT",
                    (2, _) => "D3D9.TEX.LINEAR",
                    (3, 3) => "D3D9.TEX.ANISO2",
                    _ => "D3D9.TEX.ANISON",
                };
                assert!(hits.contains(id), "{text}{id}");
                assert_eq!(hits.contains("D3D9.TEX.FILTER"), filter == 3);
                assert_eq!(out.len(), 6, "{text}{out:?}");
                assert_eq!(out[1], "px rt 4 4 32");
                for y in 0..4 {
                    let expected: String = (0..4).map(|x| reference(fmt, filter, ratio, origin, x, y)).collect();
                    assert_eq!(out[2 + y as usize], expected, "format {fmt}, filter {filter}, ratio {ratio}/2, origin {origin}/128, row {y}");
                }
            }
        }
    }
}
