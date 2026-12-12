//! Independent integer oracles for the fixed-function pixel pipeline.

use kikizake::case::checked_cases;
use kikizake::model::d3d9draw::{BlendStates, blend_float};
use kikizake::{model::run_case, spec};

/// The factors in units of 1/m. Resolve a BOTH factor before indexing
/// the ordinary table. Under separate alpha, both slots act independently.
fn coefficients(pair: [usize; 2], separate: bool, [x, y, a, b, c]: [i32; 5], m: i32, alpha: bool) -> [i32; 2] {
    if !separate {
        if let Some(first) = pair.iter().find(|&&f| f == 12 || f == 13) {
            return if *first == 12 { [a, m - a] } else { [m - a, a] };
        }
    }
    let sat = if alpha { m } else { a.min(m - b) };
    let slots = [0, m, x, m - x, a, m - a, b, m - b, y, m - y, sat, 0, 0, c, m - c];
    pair.map(|i| slots[i - 1])
}

/// Exact quarter inputs make the f32 products and sums exact sixteenths.
/// All 15 x 15 factor pairs and byte opcodes, with and without separate alpha.
/// Include out-of-range colors on both sides to distinguish source clamping.
#[test]
fn float_blend_uses_independent_rgb_and_alpha_tables() {
    let s = [-2, 3, 6, 1];
    let d = [1, 5, -1, 2];
    let unit = |n: i32| f64::from(n) / 4.0;
    spec::take();
    for src in 1..=15 {
        for dst in 1..=15 {
            for op in (0..=255).chain([u32::MAX]) {
                for separate in [false, true] {
                    let states = BlendStates {
                        src, dst, op, separate, src_alpha: dst, dst_alpha: src,
                        op_alpha: 1 + op % 5, factor: 0xff00ff00,
                    };
                    let got = blend_float(s.map(unit), d.map(unit), &states).unwrap();
                    for k in 0..4 {
                        let alpha = separate && k == 3;
                        let (x, y) = (s[k].clamp(0, 4), d[k]);
                        let pair = if alpha { [dst, src] } else { [src, dst] };
                        let [f, g] = coefficients(pair.map(|v| v as usize), alpha, [x, y, s[3], d[3], [0, 4, 0, 4][k]], 4, k == 3);
                        let n = match if alpha { states.op_alpha } else { op } {
                            1 => x * f + y * g,
                            2 => x * f - y * g,
                            3 => y * g - x * f,
                            4 => 4 * x.min(y),
                            _ => 4 * x.max(y),
                        };
                        assert_eq!(got[k], f64::from(n) / 16.0, "{states:?} channel {k}");
                    }
                }
            }
        }
    }
    let hits = spec::take();
    for id in ["D3D9.BLEND.FORMAT", "D3D9.BLEND.BOTHALPHA", "D3D9.BLEND.OP"] {
        assert!(hits.contains(id), "{id}");
    }
}

fn point(device: &str, fmt: u32, clear: u32, states: &str, diffuse: u32, specular: u32) -> [u8; 4] {
    let text = format!("case draw
{device} swvp
d9target 1 1 {fmt}
d9clear 1 {clear:#x} 0 0
rs set 7 0
{states}
d9fvf 0xc4
d9draw 1 1 0 0 0x3f000000 0x3f800000 {diffuse:#x} {specular:#x}
d9rt
end
");
    let case = checked_cases(&text).unwrap();
    let out = run_case(&case[0]).unwrap_or_else(|e| panic!("{text}{e:?}"));
    assert_eq!(out.len(), 3, "{text}{out:?}");
    assert_eq!(out[1], "px rt 1 1 32");
    u32::from_str_radix(&out[2], 16).unwrap().to_be_bytes()
}

/// Every pair of the fifteen source and destination factors, under each
/// operation on ARGB and XRGB. The high byte of an XRGB draw must be zero
/// even though the clear color contains nonzero alpha.
#[test]
fn byte_blend_distinguishes_fixed_products_from_exact_sums() {
    let s = [27, 153, 229, 97];
    let d = [214, 88, 1, 151];
    spec::take();
    let mut different = 0;
    for device in ["device", "device8"] {
        for fmt in [21, 22] {
            for src in 1..=15 {
                for dst in 1..=15 {
                    for op in 1..=5 {
                        let factor = if device == "device" { "rs set 193 0x8e20e05a\n" } else { "" };
                        let states = format!("{factor}tss set 0 1 1\nrs set 27 1\nrs set 19 {src}\nrs set 20 {dst}\nrs set 171 {op}");
                        let got = point(device, fmt, u32::from_le_bytes(d), &states, u32::from_le_bytes(s), 0);
                        let exact = fmt == 22 || src == 11 || dst == 11;
                        for k in 0..4 {
                            let (x, y) = (i32::from(s[k]), i32::from(d[k]));
                            let b = if fmt == 22 { 255 } else { i32::from(d[3]) };
                            let c = if device == "device8" { 255 } else { [90, 224, 32, 142][k] };
                            let [f, g] = coefficients([src, dst], false, [x, y, i32::from(s[3]), b, c], 255, k == 3);
                            let product = |v: i32, coeff: i32, slot| {
                                if slot == 2 && !matches!(src, 12 | 13) && !matches!(dst, 12 | 13) {
                                    v * 256
                                } else {
                                    v * coeff + v * coeff / 256
                                }
                            };
                            let eval = |a: i32, b: i32, scale: i32| match op {
                                1 => a + b,
                                2 => a - b,
                                3 => b - a,
                                4 => x.min(y) * scale,
                                _ => x.max(y) * scale,
                            };
                            let fixed = (eval(product(x, f, src), product(y, g, dst), 256) + 128) / 256;
                            let rational = (eval(x * f, y * g, 255) + 127) / 255;
                            let expected = if fmt == 22 && k == 3 { 0 } else if exact { rational } else { fixed };
                            different += usize::from(rational.clamp(0, 255) != fixed.clamp(0, 255));
                            assert_eq!(i32::from(got[k]), expected.clamp(0, 255), "{device} {fmt} {src} {dst} {op} channel {k}");
                        }
                    }
                }
            }
        }
    }
    assert!(different > 0);
    let hits = spec::take();
    for id in ["D3D9.BLEND", "D3D9.BLEND.FACTOR", "D3D9.BLEND.TIE", "D3D9.DRAW.XZERO"] {
        assert!(hits.contains(id), "{id}");
    }
}

/// The sum saturates before vertex fog. Test every specular alpha and
/// every possible diffuse byte with a distinct specular and fog colors.
#[test]
fn fog_mixes_the_saturated_specular_sum() {
    spec::take();
    for alpha in 0..=255u8 {
        for value in 0..=255u8 {
            let color = [value, value ^ 0x80, value ^ 0x3f, value ^ 0x55];
            let glint = [37, 177, 254, alpha];
            let states = "tss set 0 1 1\nrs set 28 1\nrs set 29 1\nrs set 34 0x006f1af3";
            let got = point("device", 21, 0, states, u32::from_le_bytes(color), u32::from_le_bytes(glint));
            let mut expected = color;
            for i in 0..3 {
                let lit = u32::from(color[i].saturating_add(glint[i]));
                let a = u32::from(alpha);
                expected[i] = ((lit * a + [243, 26, 111][i] * (255 - a) + 127) / 255) as u8;
            }
            assert_eq!(got, expected, "{alpha} {value}");
        }
    }
    let hits = spec::take();
    assert!(hits.contains("D3D9.SPECULAR") && hits.contains("D3D9.FOG"));
}
