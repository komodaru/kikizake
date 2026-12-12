//! Independent byte arithmetic and scan conversion on finite pixel grids.
use kikizake::model::{
    gdi::{Slot, Surf},
    gdiblend::{Grad, Vert, alpha, gradient},
};

fn rounded(x: u32) -> u32 {
    x / 255 + u32::from(x % 255 >= 128)
}

/// Every pair of byte alphas, every source intensity including non-premultiplied
/// colors, and complementary destination intensities. Carry crosses byte lanes.
#[test]
fn packed_alpha_carries() {
    for sa in 0..=255u32 {
        for a in 0..=255u32 {
            let opacity = rounded(sa * a);
            for v in 0..=255u8 {
                let src = [v, !v, v, sa as u8];
                let dst = [!v, v, 255, 127];
                let mut expected = [0u8; 4];
                let mut carry = 0;
                for i in 0..4 {
                    let s = u32::from(src[i]) * a;
                    let d = u32::from(dst[i]) * (255 - opacity);
                    let sum = if sa == 255 { rounded(s + d) } else { rounded(s) + rounded(d) } + carry;
                    carry = sum / 256;
                    expected[i] = sum.to_le_bytes()[0];
                }
                let actual = alpha(u32::from_le_bytes(src), u32::from_le_bytes(dst), a, true);
                assert_eq!(actual.to_le_bytes(), expected, "sa={sa}, a={a}, v={v}");
            }
        }
    }
}

fn canvas() -> Slot {
    Slot::new(Surf::new(8, 8, 32, false, true, Vec::new()))
}

/// Every positive extent through 8, both axes, both vertex orders, every
/// starting high byte. Increment a fixed-point accumulator at each step.
#[test]
fn rectangle_ramps() {
    for n in 1..=8 {
        for high in 0..=255i64 {
            let start = high * 256 + 255;
            let end = 65535 - start;
            let a = Vert { x: 0, y: 0, c: [start; 4] };
            let b = Vert { x: n, y: n, c: [end; 4] };
            for mode in [Grad::H, Grad::V] {
                for pair in [[a, b], [b, a]] {
                    let mut d = canvas();
                    assert!(gradient(&mut d, mode, [pair[0], pair[1], Vert::default()]).unwrap());
                    let mut acc = start * i64::from(n);
                    for i in 0..n {
                        let byte = u8::try_from(acc / (256 * i64::from(n))).unwrap();
                        for j in 0..n {
                            let (x, y) = if mode == Grad::H { (i, j) } else { (j, i) };
                            assert_eq!(d.s.get(x, y), u32::from_le_bytes([byte; 4]));
                        }
                        acc += end - start;
                    }
                }
            }
        }
    }
}

/// For every byte boundary on right triangles of side 1..8, interpolate
/// between the two adjacent 16-bit values. Ties round up before truncation.
#[test]
fn triangle_half_steps() {
    for n in 1..=8 {
        for high in 1..=255i64 {
            let edge = [high * 256; 4];
            let a = Vert { x: 0, y: 0, c: [high * 256 - 1; 4] };
            let b = Vert { x: n, y: 0, c: edge };
            let c = Vert { x: 0, y: n, c: edge };
            for vertices in [[a, b, c], [b, a, c]] {
                let mut d = canvas();
                assert!(gradient(&mut d, Grad::Triangle, vertices).unwrap());
                for y in 0..n {
                    for x in 0..n {
                        let byte = if x + y >= n { 0 } else { high - i64::from(2 * (x + y) < n) };
                        assert_eq!(d.s.get(x, y), u32::from_le_bytes([byte as u8; 4]), "n={n} at {x},{y}");
                    }
                }
            }
        }
    }
}
