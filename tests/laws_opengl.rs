//! Laws of the OpenGL model: what the GL 1.1 specification states as properties, whatever
//! Windows' measured details turn out to be.
mod casefile;
mod pairs;
use casefile::{golden_case, input_case};
use pairs::zip_eq;
use kikizake::compare::line_matches;
use kikizake::model::opengl::e::*;
use kikizake::model::opengl::tri::{self, Sub, Vertex};
use kikizake::model::opengl::{blend_bytes, color_material_lit, Given, blend_undefined, logic, logic_reads_dst, smooth_line_wu_blend, smooth_line_wu_weight, wu_product, Fog, FogMode, hex};
use proptest::prelude::*;

/// GL.POLYGON.OFFSET and GL.RASTER.INTERPOLATE.DEPTH, x86 GDI Generic.
/// glOrtho(0,16,0,16,-1,1), the triangle of raster-open-42 with different
/// vertex depths. Compare the high word of GL_DEPTH_COMPONENT / GL_UNSIGNED_INT.
#[test]
fn d16_rounds_the_vertices_before_the_depth_slopes() {
    let snap = |v: f64| Sub::snap(v / 8.0 - 1.0, 16.0, Sub(2048));
    let v = [(2.0, 2.0), (13.0, 4.0), (6.0, 13.0)].map(|(x, y)| Vertex { x: snap(x), y: snap(y) });
    let bits = tri::DepthBits::D16;
    for (obj, factor, units, x, y, expected) in [
        ([-0.5f32, 0.25, 0.0], 0.25, 0.5, 6, 7, 0x8d84),
        ([0.0, 0.0, 0.5], 0.0, 0.5, 5, 5, 0x6e2a),
        ([0.71875, 0.5, -0.4375], -0.828125, 6.875, 5, 5, 0x483e),
        ([-0.21875, -0.734375, 0.078125], 0.0, 0.0, 5, 7, 0x93a0),
    ] {
        let z = obj.map(|d| -d);
        let rows = tri::projected_depths(v, z, [0.0, 1.0], 16, 16, bits, tri::Offset { factor, units });
        let sample = rows.iter().find(|p| (p.0, p.1) == (x, y)).map(|p| bits.stored(p.2));
        assert_eq!(sample, Some(expected), "{obj:?} at ({x},{y})");
    }
    // Keep the input bits exact to distinguish rounding the depth range sum early.
    let z = [0xbf48a6bf, 0xbf082b5a, 0x3f0aa9db].map(f32::from_bits);
    let range = [0x3e90c00d, 0x3f4f9ace].map(f32::from_bits);
    let offset = tri::Offset { factor: f32::from_bits(0xbd8c3e4a), units: f32::from_bits(0x3cffac5b) };
    let rows = tri::projected_depths(v, z, range, 16, 16, bits, offset);
    let sample = rows.iter().find(|p| (p.0, p.1) == (6, 9)).map(|p| bits.stored(p.2));
    assert_eq!(sample, Some(0x93ac));
}

fn fog(mode: FogMode, density: f32, start: f32, end: f32) -> Fog {
    Fog { mode, density, start, end, index: 0.0, color: [0.0; 4] }
}


/// A fragment depth is first rounded to the window's f32 depth, clamped, multiplied by 2^32 and
/// truncated toward zero. The table pins the quantization boundary, the measured 0.85 word, the
/// largest below-one word, saturation above one, and non-finite inputs.
#[test]
fn fragment_depth_fixed_point_table_is_exact() {
    use kikizake::model::opengl::Ctx;
    for (z, want) in [
        (-1.0f64, 0u64),
        (0.0, 0),
        (2.0f64.powi(-33), 0),
        (2.0f64.powi(-32), 1),
        (0.25, 0x4000_0000),
        (0.5, 0x8000_0000),
        (0.85, 0xd999_9a00),
        (0.99999994, 0xffff_ff00),
        (1.0, 0x1_0000_0000),
        (1.0 + 2.0f64.powi(-24), 0x1_0000_0000),
        (2.0, 0x1_0000_0000),
        (f64::INFINITY, 0x1_0000_0000),
        (f64::NEG_INFINITY, 0),
        (f64::NAN, 0),
    ] {
        assert_eq!(Ctx::depth_fixed(z, 32).unwrap(), want, "{z}");
    }
}

proptest! {
    /// GL 1.1 2.6.1: a polygon's area flips its sign when its corners turn the other way, and
    /// does not change when they start elsewhere (what GL_CULL_FACE reads)
    #[test]
    fn signed_areas_flip_with_the_turn(w in proptest::collection::vec(proptest::array::uniform2(-64i32..64), 3..8), k in 0usize..8) {
        let w: Vec<[f64; 2]> = w.iter().map(|p| p.map(f64::from)).collect();
        let a = tri::signed_area(&w);
        let reversed: Vec<[f64; 2]> = w.iter().rev().copied().collect();
        prop_assert_eq!(tri::signed_area(&reversed), -a);
        let mut rotated = w.clone();
        rotated.rotate_left(k % w.len());
        prop_assert_eq!(tri::signed_area(&rotated), a);
    }

    /// GL 1.1 2.13.8: a lit color is clamped to 0..1 at the vertex; under GL_COLOR_MATERIAL
    /// alpha is the current color's, and more light never darkens a channel
    #[test]
    fn color_material_lights_hold_to_one(ambient in 0f32..1.0, nl in 0f32..1.0, more in 0f32..1.0, c in proptest::array::uniform4(0f32..=1.0)) {
        let a = color_material_lit(ambient, nl, c);
        let b = color_material_lit(ambient, nl + more, c);
        prop_assert_eq!(a[3], c[3]);
        for k in 0..3 {
            prop_assert!((0.0..=1.0).contains(&a[k]));
            prop_assert!(b[k] >= a[k]);
        }
    }

    /// GL 1.1 3.9: the factor is held to 0..1, is 1 at the eye for the exponential modes, 1 at
    /// the start and 0 at the end for the linear one, never grows with the distance, and depends
    /// on the distance only (|z|)
    #[test]
    fn fog_factor_follows_the_modes(density in 0f32..8.0, start in 0f32..4.0, len in 0.01f32..4.0, z0 in 0f64..8.0, dz in 0f64..8.0) {
        let end = start + len;
        for mode in [FogMode::Exp, FogMode::Exp2, FogMode::Linear] {
            let f = fog(mode, density, start, end);
            let (a, b) = (f.factor(z0), f.factor(z0 + dz));
            prop_assert!((0.0..=1.0).contains(&a) && (0.0..=1.0).contains(&b));
            prop_assert!(b <= a, "{mode:?}: {a} at {z0}, {b} at {}", z0 + dz);
            prop_assert_eq!(f.factor(-z0), a);
            if mode != FogMode::Linear {
                prop_assert_eq!(f.factor(0.0), 1.0);
            }
        }
        let f = fog(FogMode::Linear, density, start, end);
        prop_assert_eq!(f.factor(f64::from(start)), 1.0);
        prop_assert!(f.factor(f64::from(end)).abs() < 1e-6);
    }

    /// GL 1.1 3.9: a mode's name round-trips and no other name is a mode
    #[test]
    fn fog_modes_round_trip(m in 0u32..0x3000) {
        match FogMode::try_from(m) {
            Ok(mode) => prop_assert_eq!(mode.name(), m),
            Err(()) => prop_assert!(![0x800, 0x801, 0x2601].contains(&m)),
        }
    }

    /// GL.UNDEFINED: what blend_undefined calls defined does not depend on the undefined
    /// destination channels: any bytes in them leave those result channels as they are
    #[test]
    fn blend_undefined_is_sound(sf in 0usize..11, df in 0usize..11, s in any::<[u8; 4]>(), d in any::<[u8; 4]>(), junk in any::<[u8; 4]>(), und in any::<[bool; 4]>()) {
        let names = [ZERO, ONE, SRC_COLOR, ONE_MINUS_SRC_COLOR, SRC_ALPHA, ONE_MINUS_SRC_ALPHA, DST_ALPHA, ONE_MINUS_DST_ALPHA, DST_COLOR, ONE_MINUS_DST_COLOR, SRC_ALPHA_SATURATE];
        let f = (names[sf], names[df]);
        let s = s.map(u32::from);
        let d0 = d.map(u32::from);
        let d1: [u32; 4] = [0, 1, 2, 3].map(|k| if und[k] { u32::from(junk[k]) } else { d0[k] });
        let (a, b) = (blend_bytes(f, s, d0, Some(d0[3])), blend_bytes(f, s, d1, Some(d1[3])));
        let out = blend_undefined(f, und);
        for k in 0..4 {
            if !out[k] {
                prop_assert_eq!(a[k], b[k], "{:x?} channel {}", f, k);
            }
        }
        prop_assert_eq!(blend_undefined(f, [false; 4]), [false; 4]);
    }

    /// GL.UNDEFINED: the same for the logic operations
    #[test]
    fn logic_reads_dst_is_sound(op in 0x1500u32..0x1510, s in any::<u8>(), d0 in any::<u8>(), d1 in any::<u8>()) {
        if !logic_reads_dst(op) {
            prop_assert_eq!(logic(op, u32::from(s), u32::from(d0)) & 0xff, logic(op, u32::from(s), u32::from(d1)) & 0xff);
        }
    }

    /// GL.UNDEFINED: a line with some bytes given as "??" matches the line with any bytes there,
    /// and a defined byte still has to be the same
    #[test]
    fn undefined_bytes_match_any(b in proptest::collection::vec(any::<u8>(), 1..64), other in any::<u8>(), mask in any::<u64>(), at in any::<prop::sample::Index>()) {
        let got: String = b.iter().map(|x| format!("{x:02x}")).collect();
        let want: String = b.iter().enumerate().map(|(i, x)| if mask >> (i % 64) & 1 != 0 { "??".into() } else { format!("{x:02x}") }).collect();
        let (w, g) = (format!("read {want}"), format!("read {got}"));
        prop_assert!(line_matches(Some(&w), Some(&g)));
        let i = at.index(b.len());
        if mask >> (i % 64) & 1 == 0 && other != b[i] {
            let mut c = b.clone();
            c[i] = other;
            let got: String = c.iter().map(|x| format!("{x:02x}")).collect();
            let g = format!("read {got}");
            prop_assert!(!line_matches(Some(&w), Some(&g)));
        }
    }

    /// GL 1.1 4.1.6 (GL.BLEND.DSTALPHA): with destination alpha (ONE, ZERO) gives the source and
    /// (ZERO, ONE) the destination
    #[test]
    fn blend_dstalpha_identities(s in any::<[u8; 4]>(), d in any::<[u8; 4]>()) {
        let (s, d) = (s.map(u32::from), d.map(u32::from));
        prop_assert_eq!(blend_bytes((ONE, ZERO), s, d, Some(d[3])), s);
        prop_assert_eq!(blend_bytes((ZERO, ONE), s, d, Some(d[3])), d);
    }

    /// GL.RASTER.TRIANGLE: the rounding is the same either side of the viewport's center, stays
    /// within half a step of NDC times half the size less 1/256, and never moves a coordinate
    /// past another
    #[test]
    fn snap_is_symmetric_and_monotone(o in -4096i64..4096, size in 1u32..4096, a in -1f64..1.0, b in -1f64..1.0) {
        let (o, size) = (Sub(o), f64::from(size));
        let (sa, sm) = (Sub::snap(a, size, o), Sub::snap(-a, size, o));
        prop_assert_eq!(sa.0 - o.0, o.0 - sm.0);
        let want = a * (size * 128.0 - 1.0);
        // (snap rounds to 1/65536 before the half to even, so a value up to 2^-17 under a half
        // rounds as the half: 0.5 + 2^-17 at most, as o 0, size 583, a 0.24502499231386463 found)
        prop_assert!(((sa.0 - o.0) as f64 - want).abs() <= 0.5 + 1.0 / 131072.0 + 1e-12);
        if a <= b {
            prop_assert!(sa <= Sub::snap(b, size, o));
        }
    }

    /// GL.RASTER.TRIANGLE: the view volume's sides land 1/256 inside the viewport's
    #[test]
    fn snap_keeps_the_sides_inside(o in -4096i64..4096, size in 1i64..4096) {
        let o = Sub(o);
        prop_assert_eq!(Sub::snap(1.0, size as f64, o), Sub(o.0 + size * 128 - 1));
        prop_assert_eq!(Sub::snap(-1.0, size as f64, o), Sub(o.0 - size * 128 + 1));
    }

    /// GL.RASTER.CLIP.XY: a triangle inside the view volume is left as it is; any other is cut to
    /// a convex polygon inside it whose every vertex lies on the triangle
    #[test]
    fn clip_cuts_to_the_volume(v in any::<[(i16, i16); 3]>(), scale in 1f64..8.0) {
        let t = v.map(|(x, y)| [f64::from(x) / 32768.0 * scale, f64::from(y) / 32768.0 * scale]);
        let h = t.map(|c| [c[0] as f32, c[1] as f32, 0.0, 1.0]);
        let t = h.map(|c| [f64::from(c[0]), f64::from(c[1])]);
        let p: Vec<[f64; 2]> = tri::clip(&h).iter().map(|c| {
            assert!(c[2] == 0.0 && c[3] == 1.0);
            [f64::from(c[0]), f64::from(c[1])]
        }).collect();
        if t.iter().all(|c| c[0].abs() <= 1.0 && c[1].abs() <= 1.0) {
            prop_assert_eq!(p, t.to_vec());
            return Ok(());
        }
        let area = (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1]);
        let side = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        for c in &p {
            prop_assert!(c[0].abs() <= 1.0 + 1e-6 && c[1].abs() <= 1.0 + 1e-6);
            for k in 0..3 {
                let s = side(t[k], t[(k + 1) % 3], *c) * area.signum();
                prop_assert!(s >= -1e-5 * (1.0 + area.abs()), "{c:?} off the triangle");
            }
        }
        if p.len() >= 3 {
            let turns: Vec<f64> = (0..p.len()).map(|k| side(p[k], p[(k + 1) % p.len()], p[(k + 2) % p.len()]) * area.signum()).collect();
            prop_assert!(turns.iter().all(|t| *t >= -1e-5), "not convex: {p:?}");
        }
    }

    /// GL 1.1 3.4.1: a 1-pixel line has at most one pixel per column when x-major (per row
    /// when y-major), each within a pixel of the segment, as many as it spans along that axis
    /// give or take two, and moving both ends and the viewport by whole pixels moves the
    /// pixels with them (the ends snap toward the viewport's center, GL.RASTER.LINE)
    #[test]
    fn line_is_thin_and_moves_with_its_ends(v in any::<[(u8, u8); 2]>(), dx in -3i64..4, dy in -3i64..4) {
        let end = |(x, y): (u8, u8)| [f64::from(x) / 32.0 + 4.0, f64::from(y) / 32.0 + 4.0];
        let (a, b) = (end(v[0]), end(v[1]));
        let p = tri::line(a, b, [0, 0, 16, 16], tri::Stroke::Aliased(tri::LineWidth::ONE));
        let xmajor = (b[0] - a[0]).abs() > (b[1] - a[1]).abs();
        let mut seen = std::collections::BTreeSet::new();
        for &(x, y) in &p {
            prop_assert!(seen.insert(if xmajor { x } else { y }), "two pixels in one column or row: {p:?}");
            let (xc, yc) = (x as f64 + 0.5, y as f64 + 0.5);
            let t = (0..=256).map(|k| f64::from(k) / 256.0).map(|t| (a[0] + t * (b[0] - a[0]) - xc).hypot(a[1] + t * (b[1] - a[1]) - yc)).fold(f64::INFINITY, f64::min);
            prop_assert!(t <= 1.5, "({x}, {y}) {t} from the line");
        }
        let span = if xmajor { (b[0] - a[0]).abs() } else { (b[1] - a[1]).abs() };
        prop_assert!((p.len() as f64 - span).abs() <= 2.0, "{} pixels for {span}", p.len());
        let shift = |c: [f64; 2]| [c[0] + dx as f64, c[1] + dy as f64];
        let q = tri::line(shift(a), shift(b), [dx, dy, 16, 16], tri::Stroke::Aliased(tri::LineWidth::ONE));
        let moved: Vec<(i64, i64)> = p.iter().map(|(x, y)| (x + dx, y + dy)).collect();
        prop_assert_eq!(q, moved);
    }

    /// GL.RASTER.LINE.WIDE: a line of width n (not a diagonal, inside the viewport) has n
    /// pixels in a run across each of its 1-pixel line's steps, the 1-pixel line's pixel among
    /// them
    #[test]
    fn wide_lines_hold_the_thin_line(v in any::<[(u8, u8); 2]>(), w in 1f32..10.4) {
        let end = |(x, y): (u8, u8)| [f64::from(x) / 64.0 + 6.0, f64::from(y) / 64.0 + 6.0];
        let (a, b) = (end(v[0]), end(v[1]));
        let thin = tri::line(a, b, [0, 0, 16, 16], tri::Stroke::Aliased(tri::LineWidth::ONE));
        let n = tri::LineWidth::of(w);
        let wide = tri::line(a, b, [0, 0, 16, 16], tri::Stroke::Aliased(n));
        let (dx, dy) = ((b[0] - a[0]).abs(), (b[1] - a[1]).abs());
        // (not within the snapping of a diagonal)
        prop_assume!((dx - dy).abs() > 1.0 / 32.0);
        let xmajor = dx > dy;
        prop_assert_eq!(wide.len() as i64, thin.len() as i64 * n.pixels());
        for (x, y) in &thin {
            let run: Vec<i64> = wide.iter().filter(|p| if xmajor { p.0 == *x } else { p.1 == *y }).map(|p| if xmajor { p.1 } else { p.0 }).collect();
            prop_assert_eq!(run.len() as i64, n.pixels());
            prop_assert!(run.windows(2).all(|r| r[1] == r[0] + 1), "not one run: {run:?}");
            prop_assert!(run.contains(if xmajor { y } else { x }), "({x}, {y}) not in {run:?}");
        }
    }

    /// A window position's DIB pixel only moves on as the position does: a 32nd further right
    /// (or down) never lands left (or up) of where it was, nor more than a pixel on; a position
    /// exactly between two 16ths lands on one of its neighbors' pixels, whichever its
    /// normalized coordinate; off the window, the pixel goes on past its edge
    #[test]
    fn device_pixels_move_on_with_the_position(x in -800i32..800, y in -800i32..800, n in any::<[i8; 2]>()) {
        let at = |x: i32, y: i32| tri::DevicePixel::of([f64::from(x) / 32.0, f64::from(y) / 32.0], [f64::from(n[0]) / 64.0, f64::from(n[1]) / 64.0], 16);
        let (p, right, down) = (at(x, y), at(x + 1, y), at(x, y - 1));
        prop_assert!(right.x - p.x == 0 || right.x - p.x == 1, "{p:?} {right:?}");
        prop_assert!(down.row - p.row == 0 || down.row - p.row == 1, "{p:?} {down:?}");
        prop_assert_eq!((right.row, down.x), (p.row, p.x));
        if x.rem_euclid(2) == 1 {
            prop_assert!(p.x == at(x - 1, y).x || p.x == right.x);
        }
    }

    /// GL.RASTER.LINE.FLAT: a flat-shaded line is one pixel per major step from its first end's,
    /// each next to the last, the second end's not drawn; drawn the other way it lights the same
    /// pixels between the ends (the ties go the same way whichever way it runs), each within half
    /// a pixel across of the line between the ends' pixels
    #[test]
    fn flat_lines_run_alike_both_ways(v in any::<[(i8, i8); 2]>()) {
        let p = |(x, row): (i8, i8)| tri::DevicePixel { x: i64::from(x), row: i64::from(row) };
        let (a, b) = (p(v[0]), p(v[1]));
        let fwd = tri::flat_line(a, b);
        let (dx, dy) = (b.x - a.x, b.row - a.row);
        prop_assert_eq!(fwd.len() as i64, dx.abs().max(dy.abs()));
        if let Some(first) = fwd.first() {
            prop_assert_eq!(*first, a);
        }
        prop_assert!(!fwd.contains(&b));
        for w in fwd.windows(2) {
            prop_assert!((w[1].x - w[0].x).abs() <= 1 && (w[1].row - w[0].row).abs() <= 1);
        }
        for q in &fwd {
            // twice the distance across, in units of the major length
            let across = (dx * (q.row - a.row) - dy * (q.x - a.x)).abs() * 2;
            prop_assert!(across <= dx.abs().max(dy.abs()), "{q:?} off the line {a:?} {b:?}");
        }
        let mut one: Vec<_> = fwd.iter().copied().chain([b]).collect();
        let mut other: Vec<_> = tri::flat_line(b, a).into_iter().chain([a]).collect();
        one.sort_by_key(|q| (q.x, q.row));
        other.sort_by_key(|q| (q.x, q.row));
        one.dedup();
        other.dedup();
        prop_assert_eq!(one, other);
    }

    /// GL.RASTER.LINE.WIDE: a wide y-major line entering through the left edge has the
    /// window's first width columns at its first row, whatever its slope
    #[test]
    fn entering_lines_start_at_the_edge(y in 256u16..3584, b in any::<(u16, u16)>(), w in 2i64..10) {
        let a = [0.0, f64::from(y) / 256.0];
        let b = [f64::from(b.0 % 1024) / 256.0 + 1.0, f64::from(b.1 % 2048) / 256.0 + if b.1 % 2 == 0 { 8.0 } else { -6.0 } + 4.0];
        prop_assume!((b[1] - a[1]).abs() > (b[0] - a[0]).abs() + 0.1);
        let p = tri::line(a, b, [0, 0, 16, 16], tri::Stroke::Entering(tri::LineWidth::of(w as f32), tri::WindowEdge(0)));
        let Some(&(_, row)) = p.first() else { return Ok(()) };
        let mut first: Vec<i64> = p.iter().filter(|q| q.1 == row).map(|q| q.0).collect();
        first.sort();
        prop_assert_eq!(first, (0..w).collect::<Vec<i64>>());
    }

    /// GL.RASTER.INTERPOLATE.LINECOLOR: a smooth line's first pixel has its first end's color,
    /// and the color moves by the same amount at each pixel, reaching the other end's color one
    /// major length on, whichever way the line runs
    #[test]
    fn line_colors_run_between_the_ends(a in 0i64..16, len in 1i64..16, down in any::<bool>(), c in any::<[[u8; 4]; 2]>()) {
        let c = c.map(|e| e.map(|v| f32::from(v) / 255.0));
        let (m0, m1) = if down { (a + len, a) } else { (a, a + len) };
        let major = [Sub(m0 * 256 + 128), Sub(m1 * 256 + 128)];
        let at = |j| tri::line_color(major, c, m0, j);
        prop_assert_eq!(at(m0), c[0]);
        let end = at(m1);
        for k in 0..4 {
            prop_assert!((end[k] - c[1][k]).abs() < 1e-5, "{k}: {} for {}", end[k], c[1][k]);
        }
    }

    /// GL.DRAW.BUFFER: the bytes glDrawPixels reads are the given ones, then the runner's
    /// zeros to the end of its buffer; past the buffer is no answer
    #[test]
    fn draw_reads_the_given_bytes_then_zeros(bytes in proptest::collection::vec(any::<u8>(), 1..512), at in 0usize..1024, n in 1usize..16) {
        let g = Given::new(bytes.clone());
        let want: Vec<u8> = (at..at + n).map(|i| bytes.get(i).copied().unwrap_or(0)).collect();
        prop_assert_eq!(g.bytes(at, n).ok().map(<[u8]>::to_vec), Some(want));
        prop_assert!(g.bytes(Given::BUFFER - n + 1, n).is_err());
        prop_assert!(g.bytes(Given::BUFFER - n, n).is_ok());
    }

    /// GL.RASTER.LINE.SMOOTH, GL.RASTER.LINE.SMOOTH.WIDE: a smooth line by the general path
    /// covers each pixel by more than 0 and at most 1, once per row it walks, and a line of one
    /// color keeps it (only alpha takes the coverage)
    #[test]
    fn aa_lines_cover_at_most_one(v in any::<[(u16, u16); 2]>(), w in 1u16..80, c in any::<[u8; 4]>()) {
        let r = v.map(|(x, y)| tri::Raster([tri::RASTER_BIAS + f32::from(x % 1024) / 64.0, tri::RASTER_BIAS + f32::from(y % 1024) / 64.0]));
        let c = c.map(f32::from);
        let p = tri::aa_line(r[0], r[1], [c, c], tri::AaWidth::of(f32::from(w) / 8.0), None);
        let mut seen = std::collections::BTreeSet::new();
        for f in &p {
            prop_assert!(f.cover > 0.0 && f.cover <= 1.0);
            prop_assert_eq!(&f.c[..3], &c[..3]);
            prop_assert_eq!(f.c[3], c[3] * f.cover);
            prop_assert!(seen.insert((f.x, f.row)), "{:?} twice", (f.x, f.row));
        }
    }

    /// GL.RASTER.LINE.STIPPLE: a smooth line stippled by all ones is the line unstippled, by
    /// none nothing, and by any pattern no pixel covered more than unstippled
    #[test]
    fn aa_stipples_only_take_coverage(v in any::<[(u16, u16); 2]>(), pattern in any::<u16>(), repeat in 1u8..=255) {
        let r = v.map(|(x, y)| tri::Raster([tri::RASTER_BIAS + f32::from(x % 1024) / 64.0, tri::RASTER_BIAS + f32::from(y % 1024) / 64.0]));
        let (c, w) = ([[255.0; 4]; 2], tri::AaWidth::of(1.0));
        let plain = tri::aa_line(r[0], r[1], c, w, None);
        prop_assert_eq!(&tri::aa_line(r[0], r[1], c, w, Some(tri::AaStipple { pattern: 0xffff, repeat, at: (0, 0) })), &plain);
        let none = tri::aa_line(r[0], r[1], c, w, Some(tri::AaStipple { pattern: 0, repeat, at: (0, 0) }));
        prop_assert!(none.is_empty());
        for f in tri::aa_line(r[0], r[1], c, w, Some(tri::AaStipple { pattern, repeat, at: (0, 0) })) {
            let p = plain.iter().find(|p| (p.x, p.row) == (f.x, f.row));
            prop_assert!(p.is_some_and(|p| f.cover <= p.cover));
        }
    }

    /// GL.RASTER.LINE.SMOOTH.WIDE: the width held to 0.5 ..= 10 and a multiple of 1/8, the
    /// nearest one
    #[test]
    fn aa_widths_round_to_eighths(w in 0.01f32..20.0) {
        let g = tri::AaWidth::of(w).get();
        prop_assert!((0.5..=10.0).contains(&g));
        prop_assert_eq!((g * 8.0).fract(), 0.0);
        prop_assert!((0.5..10.0).contains(&w) == false || (g - w).abs() <= 1.0 / 16.0 + 1e-6);
    }

    /// GL.RASTER.LINE.SMOOTH.BLEND: a fast smooth line's two pixels at each step are next to
    /// each other across it, weighing 255 between them, one step along apart from the last
    #[test]
    fn fast_aa_line_pairs_weigh_one_pixel(v in any::<[(u16, u16); 2]>()) {
        let r = v.map(|(x, y)| tri::Raster([tri::RASTER_BIAS + 2.0 + f32::from(x % 768) / 64.0, tri::RASTER_BIAS + 2.0 + f32::from(y % 768) / 64.0]));
        let b = tri::RASTER_BIAS as i64;
        let p = tri::aa_line_fast(r[0], r[1], [[255.0; 4]; 2], 255.0, [[b, b + 16], [b, b + 16]]);
        prop_assert_eq!(p.len() % 2, 0);
        for pair in p.chunks(2) {
            prop_assert_eq!(u16::from(pair[0].weight) + u16::from(pair[1].weight), 255);
            prop_assert_eq!((pair[0].x - pair[1].x).abs() + (pair[0].row - pair[1].row).abs(), 1);
        }
        for two in p.chunks(2).collect::<Vec<_>>().windows(2) {
            let (s, t) = (two[0][0], two[1][0]);
            prop_assert!((s.x - t.x).abs() <= 1 && (s.row - t.row).abs() <= 1);
        }
    }

    /// GL.RASTER.LINE.SMOOTH: a fast smooth line's step colors in channel units (5-bit ones,
    /// raster-open-32) stay between its ends' for its first |major| steps (later ones go on
    /// past the second end's, wrapping), the two pixels of a step in one color
    #[test]
    fn fast_aa_line_colors_stay_between_the_ends(v in any::<[(u16, u16); 2]>(), c in any::<[[u8; 3]; 2]>()) {
        let r = v.map(|(x, y)| tri::Raster([tri::RASTER_BIAS + 2.0 + f32::from(x % 768) / 64.0, tri::RASTER_BIAS + 2.0 + f32::from(y % 768) / 64.0]));
        let b = tri::RASTER_BIAS as i64;
        let unit = |k: [u8; 3]| [f32::from(k[0] % 32), f32::from(k[1] % 32), f32::from(k[2] % 32), 0.0];
        let ends = [unit(c[0]), unit(c[1])];
        let p = tri::aa_line_fast(r[0], r[1], ends, 255.0, [[b, b + 16], [b, b + 16]]);
        let major = (r[1].0[0] - r[0].0[0]).abs().max((r[1].0[1] - r[0].0[1]).abs());
        for (step, pair) in p.chunks(2).enumerate() {
            prop_assert_eq!(pair[0].c, pair[pair.len() - 1].c);
            if step as f32 > major {
                continue;
            }
            for k in 0..3 {
                let (lo, hi) = (ends[0][k].min(ends[1][k]), ends[0][k].max(ends[1][k]));
                prop_assert!((lo..=hi).contains(&f32::from(pair[0].c[k])), "{:?} {:?}", pair[0].c, ends);
            }
        }
    }

    /// GL.RASTER.INTERPOLATE.LINE: a line inside the view volume is not cut; one with both ends
    /// past the same plane is gone; a cut end lies on the plane it was cut at, within rounding,
    /// and its color between the ends'
    #[test]
    fn cut_lines_end_on_the_plane(v in any::<[(i16, i16); 2]>(), c in any::<[u8; 2]>()) {
        let end = |(x, y): (i16, i16), c: u8| tri::ClipEnd { clip: [f32::from(x) / 8192.0, f32::from(y) / 8192.0, 0.0, 1.0], c: [f32::from(c); 4] };
        let (a, b) = (end(v[0], c[0]), end(v[1], c[1]));
        let inside = |e: &tri::ClipEnd| e.clip[..2].iter().all(|v| v.abs() <= 1.0);
        match tri::cut_line(a, b, true) {
            None => prop_assert!(!(inside(&a) && inside(&b))),
            Some((e, cut)) => {
                prop_assert_eq!(cut, [!inside(&a), !inside(&b)]);
                let (lo, hi) = (f32::from(c[0].min(c[1])), f32::from(c[0].max(c[1])));
                for (k, e) in e.iter().enumerate() {
                    prop_assert!(e.clip[..2].iter().all(|v| v.abs() <= 1.0 + 1e-5), "{:?}", e);
                    if cut[k] {
                        prop_assert!(e.clip[..2].iter().any(|v| (v.abs() - 1.0).abs() <= 1e-5));
                    }
                    prop_assert!(e.c[0] >= lo - 1e-3 && e.c[0] <= hi + 1e-3);
                }
            }
        }
    }

    /// GL.POLYGON.SMOOTH: a smooth triangle covers the same samples, with the same color
    /// points, whichever order its corners are listed in (each edge's line is built from its
    /// end of smaller y, its side from the third corner)
    #[test]
    fn aa_triangles_ignore_the_corner_order(v in any::<[(u16, u16); 3]>(), nicest in any::<bool>()) {
        let grid = if nicest { tri::AaGrid::Eight } else { tri::AaGrid::Four };
        let r = v.map(|(x, y)| tri::Raster([tri::RASTER_BIAS + f32::from(x % 1024) / 64.0, tri::RASTER_BIAS + f32::from(y % 1024) / 64.0]));
        let a = tri::aa_triangle(r, grid);
        for p in [[1, 2, 0], [2, 0, 1], [0, 2, 1], [2, 1, 0], [1, 0, 2]] {
            prop_assert_eq!(&a, &tri::aa_triangle(p.map(|i| r[i]), grid));
        }
        let n = grid.side() * grid.side();
        prop_assert!(a.iter().all(|p| (1..=n).contains(&p.cover.hits()) && p.cover.fraction() > 0.0 && p.cover.fraction() <= 1.0));
    }

    /// GL.POLYGON.SMOOTH: the two triangles of a convex quad split along a diagonal take each
    /// sample at most once between them (a sample on the diagonal goes to one side only), and
    /// a pixel wholly inside one is wholly covered
    #[test]
    fn aa_triangles_share_a_diagonal(v in any::<[(u16, u16); 2]>(), lean in 0u16..256) {
        let at = |c: u16| f32::from(c % 512) / 32.0;
        let (x0, x1) = (at(v[0].0).min(at(v[1].0)), at(v[0].0).max(at(v[1].0)));
        let (y0, y1) = (at(v[0].1).min(at(v[1].1)), at(v[0].1).max(at(v[1].1)));
        let d = f32::from(lean) / 256.0 * (x1 - x0);
        let q = [(x0, y0), (x1, y0), (x1 + d, y1), (x0 + d, y1)].map(|(x, y)| tri::Raster([tri::RASTER_BIAS + x, tri::RASTER_BIAS + y]));
        let mut got = std::collections::BTreeMap::new();
        for t in [[0, 1, 2], [0, 2, 3]] {
            for p in tri::aa_triangle(t.map(|i| q[i]), tri::AaGrid::Four) {
                *got.entry((p.x, p.row)).or_insert(0u16) += p.cover.hits();
            }
        }
        prop_assert!(got.values().all(|n| *n <= 16));
    }

    /// GL.POLYGON.SMOOTH: a pixel whose every sample a triangle covers takes its colors at the
    /// pixel's center, and a plane through equal values gives that value back within a step
    #[test]
    fn aa_planes_of_one_value_hold_it(v in any::<[(u16, u16); 3]>(), c in 0u8..=255) {
        let r = v.map(|(x, y)| tri::Raster([tri::RASTER_BIAS + f32::from(x % 1024) / 64.0, tri::RASTER_BIAS + f32::from(y % 1024) / 64.0]));
        let c = f32::from(c);
        for p in tri::aa_triangle(r, tri::AaGrid::Four) {
            if p.cover.hits() == 16 {
                prop_assert_eq!(p.at, [(p.x + 40960) as f32 + 0.5, (p.row + 40960) as f32 + 0.5]);
            }
            let got = tri::aa_plane(r, [c; 3], p.at);
            prop_assert!((got - c).abs() <= c.max(1.0) * 4.0 * f32::EPSILON, "{} {}", got, c);
        }
    }

    /// A triangle (convex) crosses each plane of the view volume at most twice; a bow tie
    /// moved past one plane by more than its middle crosses it four times
    #[test]
    fn convex_outlines_cross_a_plane_at_most_twice(v in any::<[(i16, i16); 3]>(), scale in 1f32..8.0, shift in 1.3f32..1.7) {
        let t = v.map(|(x, y)| [f32::from(x) / 32768.0 * scale, f32::from(y) / 32768.0 * scale, 0.0, 1.0]);
        prop_assert!(tri::clip_crossing(&t).1 <= 2);
        let tie = [[-1.0, -1.0], [1.0, 1.0], [1.0, -1.0], [-1.0, 1.0]].map(|[x, y]: [f32; 2]| [x * 0.75, y * 0.75 + shift, 0.0, 1.0]);
        let (p, n) = tri::clip_crossing(&tie);
        prop_assert_eq!(n, 4, "{:?}", p);
    }

    /// GL 1.1 3.5.1: which pixels a triangle covers does not depend on the order of its vertices
    #[test]
    fn triangle_ignores_vertex_order(v in any::<[(i16, i16); 3]>()) {
        let v = v.map(|(x, y)| Vertex { x: Sub(i64::from(x) / 8), y: Sub(i64::from(y) / 8) });
        let sorted = |mut p: Vec<(i64, i64)>| { p.sort(); p };
        let a = sorted(tri::pixels(&v, 16, 16));
        for p in [[0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            prop_assert_eq!(&a, &sorted(tri::pixels(&p.map(|k| v[k]), 16, 16)));
        }
    }

    /// GL 1.1 3.5.1: two triangles sharing an edge (a convex quad split along a diagonal) draw
    /// no pixel twice and leave no center 1/128 pixel inside the quad undrawn
    #[test]
    fn shared_edges_tile(c in (-2000i64..6000, -2000i64..6000), r in (256f64..3000.0, 256f64..3000.0), t in 0f64..1.0, j in any::<[u8; 4]>()) {
        // four points on an ellipse around c at increasing angles: a convex quad
        let q: Vec<Vertex> = (0..4).map(|k| {
            let a = t * std::f64::consts::TAU + k as f64 * std::f64::consts::FRAC_PI_2 + f64::from(j[k]) / 256.0 * 1.2;
            Vertex { x: Sub(c.0 + (r.0 * a.cos()) as i64), y: Sub(c.1 + (r.1 * a.sin()) as i64) }
        }).collect();
        let turn = |a: Vertex, b: Vertex, c: Vertex| (b.x.0 - a.x.0) * (c.y.0 - b.y.0) - (b.y.0 - a.y.0) * (c.x.0 - b.x.0);
        // (rounding to whole units can flatten a corner)
        if !(0..4).all(|k| turn(q[k], q[(k + 1) % 4], q[(k + 2) % 4]) > 0) {
            return Ok(());
        }
        let (p, s) = (tri::pixels(&[q[0], q[1], q[2]], 32, 32), tri::pixels(&[q[0], q[2], q[3]], 32, 32));
        let mut both: Vec<(i64, i64)> = p.iter().chain(&s).copied().collect();
        both.sort();
        let n = both.len();
        both.dedup();
        prop_assert_eq!(both.len(), n);
        let cross = |a: Vertex, b: Vertex, x: i64, y: i64| (b.x.0 - a.x.0) as i128 * (y - a.y.0) as i128 - (b.y.0 - a.y.0) as i128 * (x - a.x.0) as i128;
        for y in 0..32i64 {
            for x in 0..32i64 {
                let (cx, cy) = (x * 256 + 128, y * 256 + 128);
                let e: Vec<i128> = (0..4).map(|k| cross(q[k], q[(k + 1) % 4], cx, cy)).collect();
                // (the walk strays from the line by its first x's rounding, at most 1/512 pixel,
                // and its step's, 2^-23 a row: a center 1/128 pixel inside along x is drawn)
                let clear = (0..4).all(|k| {
                    let dy = i128::from((q[(k + 1) % 4].y.0 - q[k].y.0).abs());
                    dy == 0 || e[k].abs() >= 2 * dy
                });
                if clear && (e.iter().all(|v| *v > 0) || e.iter().all(|v| *v < 0)) {
                    prop_assert!(both.binary_search(&(x, y)).is_ok(), "center ({x}, {y}) inside the quad undrawn");
                }
            }
        }
    }

    /// GL.RASTER.TRIANGLE: a convex polygon walked as a whole draws what its fan's triangles
    /// draw, except at centers within 1/128 pixel of a diagonal, and any rotation of its
    /// vertices draws the same
    #[test]
    fn whole_polygon_is_its_fan_off_the_diagonals(c in (-2000i64..6000, -2000i64..6000), r in (256f64..3000.0, 256f64..3000.0), t in 0f64..1.0, j in any::<[u8; 5]>(), back in any::<bool>()) {
        let mut q: Vec<Vertex> = (0..5).map(|k| {
            let a = t * std::f64::consts::TAU + k as f64 * (std::f64::consts::TAU / 5.0) + f64::from(j[k]) / 256.0;
            Vertex { x: Sub(c.0 + (r.0 * a.cos()) as i64), y: Sub(c.1 + (r.1 * a.sin()) as i64) }
        }).collect();
        if back {
            q.reverse();
        }
        let turn = |a: Vertex, b: Vertex, c: Vertex| (b.x.0 - a.x.0) * (c.y.0 - b.y.0) - (b.y.0 - a.y.0) * (c.x.0 - b.x.0);
        let sign = turn(q[0], q[1], q[2]).signum();
        if sign == 0 || !(0..5).all(|k| turn(q[k], q[(k + 1) % 5], q[(k + 2) % 5]).signum() == sign) {
            return Ok(());
        }
        let sorted = |mut p: Vec<(i64, i64)>| { p.sort(); p };
        let whole = sorted(tri::pixels(&q, 32, 32));
        for k in 1..5 {
            let rot: Vec<Vertex> = (0..5).map(|i| q[(i + k) % 5]).collect();
            prop_assert_eq!(&whole, &sorted(tri::pixels(&rot, 32, 32)));
        }
        let fan = sorted((1..4).flat_map(|k| tri::pixels(&[q[0], q[k], q[k + 1]], 32, 32)).collect());
        let near = |x: i64, y: i64| (2..4).any(|k| {
            let (a, b) = (q[0], q[k]);
            let dy = i128::from((b.y.0 - a.y.0).abs()).max(1);
            let e = i128::from(b.x.0 - a.x.0) * i128::from(y * 256 + 128 - a.y.0) - i128::from(b.y.0 - a.y.0) * i128::from(x * 256 + 128 - a.x.0);
            e.abs() < 2 * dy
        });
        let off = |p: &Vec<(i64, i64)>| p.iter().copied().filter(|(x, y)| !near(*x, *y)).collect::<Vec<_>>();
        prop_assert_eq!(off(&whole), off(&fan));
    }

    /// GL.RASTER.TRIANGLE: moving a triangle by whole pixels moves its pixels the same
    #[test]
    fn triangle_moves_with_whole_pixels(v in any::<[(i16, i16); 3]>(), dx in -4i64..4, dy in -4i64..4) {
        let v = v.map(|(x, y)| Vertex { x: Sub(i64::from(x) / 16 + 4096), y: Sub(i64::from(y) / 16 + 4096) });
        let m = v.map(|p| Vertex { x: Sub(p.x.0 + dx * 256), y: Sub(p.y.0 + dy * 256) });
        let (a, mut b) = (tri::pixels(&v, 40, 40), tri::pixels(&m, 40, 40));
        let mut a: Vec<(i64, i64)> = a.into_iter().map(|(x, y)| (x + dx, y + dy)).filter(|(x, y)| (0..40).contains(x) && (0..40).contains(y)).collect();
        a.sort();
        b.retain(|(x, y)| (x - dx) >= 0 && (x - dx) < 40 && (y - dy) >= 0 && (y - dy) < 40);
        b.sort();
        prop_assert_eq!(a, b);
    }
    /// GL 1.1 3.5.1 (smooth shading): a fan triangle's color plane does not depend on the order
    /// of its corners, gives each corner its own color, and keeps every covered pixel's color
    /// between the corners' colors, but for the rasterizer's rounding of its edges
    #[test]
    fn color_plane_is_barycentric(v in any::<[(i16, i16); 3]>(), c in any::<[[u8; 4]; 3]>()) {
        color_plane_holds(v, c)?;
    }
    /// GL.RASTER.INTERPOLATE.DEPTH: a triangle's depths cover exactly its pixels, one depth
    /// everywhere when its corners share it, and do not depend on the order of corners at
    /// different heights
    #[test]
    fn depths_cover_the_pixels_and_ignore_order(v in any::<[(i16, i16); 3]>(), z in any::<[u16; 3]>(), wide in any::<bool>()) {
        let v = v.map(|(x, y)| Vertex { x: Sub(i64::from(x) / 8), y: Sub(i64::from(y) / 8) });
        let z = z.map(|q| f32::from(q) / 65535.0);
        let bits = if wide { tri::DepthBits::D32 } else { tri::DepthBits::D16 };
        let sorted = |mut p: Vec<(i64, i64, tri::Fixed)>| { p.sort_by_key(|q| (q.0, q.1)); p };
        let d = sorted(tri::depths(v, z, 16, 16, bits));
        let mut at: Vec<(i64, i64)> = d.iter().map(|q| (q.0, q.1)).collect();
        at.sort();
        let mut px = tri::pixels(&v, 16, 16);
        px.sort();
        prop_assert_eq!(&at, &px);
        let flat = sorted(tri::depths(v, [z[0]; 3], 16, 16, bits));
        prop_assert!(flat.windows(2).all(|w| w[0].2 == w[1].2));
        if v[0].y != v[1].y && v[1].y != v[2].y && v[0].y != v[2].y {
            for p in [[0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
                prop_assert_eq!(&d, &sorted(tri::depths(p.map(|k| v[k]), p.map(|k| z[k]), 16, 16, bits)));
            }
        }
    }

    /// GL.POLYGON.SMOOTH: in color index mode an antialiased fragment keeps its index's whole
    /// part above the low 4 bits and carries the coverage, rounded to fifteenths, in them
    /// (raster-open-45, 46)
    #[test]
    fn index_coverage_fills_the_low_four_bits(index in 0u16..4096, frac in 0.0f32..1.0, cover in 0.0f32..=1.0) {
        let v = tri::index_coverage(f32::from(index) + frac * 0.99, cover);
        prop_assert_eq!(v.fract(), 0.0);
        let k = v as i64;
        prop_assert_eq!(k & !15, i64::from(index) & !15);
        prop_assert!(((k & 15) as f32 - cover * 15.0).abs() <= 0.5 + 1e-4);
    }

    /// GL.POLYGON.OFFSET: an offset fill covers the same pixels, no offset is `depths`, and each
    /// pixel moves by the offset (max |slope| times the factor plus the units) to the start's
    /// rounding (raster-open-29, 31)
    #[test]
    fn offset_depths_move_by_the_offset(v in any::<[(i16, i16); 3]>(), z in any::<[u16; 3]>(), factor in -4.0f32..4.0, units in -64i8..64) {
        let v = v.map(|(x, y)| Vertex { x: Sub(i64::from(x) / 8 + 2048), y: Sub(i64::from(y) / 8 + 2048) });
        // (depths a little apart, so most planes are gentle)
        let z = z.map(|q| f32::from(q) / 65535.0 * 2f32.powi(-12) + 0.5);
        let bits = tri::DepthBits::D32;
        // (planes gentle enough that every row's start, seen or not, stays inside the 32-bit
        // range with the offset: a start past it is i32::MIN, and the rows below step from it)
        let (a, b) = tri::depth_slopes(v, z);
        prop_assume!(a.abs().max(b.abs()) < 1.0 / 256.0);
        let plain = tri::depths(v, z, 16, 16, bits);
        prop_assert_eq!(&plain, &tri::depths_offset(v, z, 16, 16, bits, tri::Offset::NONE));
        let offset = tri::Offset { factor, units: f32::from(units) * 2f32.powi(-23) };
        let moved = tri::depths_offset(v, z, 16, 16, bits, offset);
        prop_assert_eq!(plain.len(), moved.len());
        // (the plane's slopes, as depths has them, bounded by the moves seen)
        let scale = f64::from(1u32 << 31);
        for (p, q) in zip_eq(plain.iter(), &moved) {
            prop_assert_eq!((p.0, p.1), (q.0, q.1));
            let shift = f64::from(q.2 .0.wrapping_sub(p.2 .0));
            let first = f64::from(moved[0].2 .0.wrapping_sub(plain[0].2 .0));
            // (every pixel alike to the rounding of each left edge's start: a float32 ulp of
            // the start, the depth plus the offset)
            prop_assume!(first.abs() < scale / 4.0);
            // (a start past the 32-bit range is the buffer's i32::MIN, not moved by the offset)
            prop_assume!(q.2 .0 > 0 && p.2 .0 > 0 && moved[0].2 .0 > 0 && plain[0].2 .0 > 0);
            prop_assert!((shift - first).abs() <= 512.0 + first.abs() * 2f64.powi(-21), "{shift} {first}");
            prop_assert!(first.abs() <= f64::from(factor.abs()) * 4.0 * scale + 64.0 * 256.0 + 512.0);
        }
    }

    /// GL.RASTER.INTERPOLATE.DEPTH: where the depth changes by less than 1/64 per pixel, each
    /// pixel's depth is within 2^-16 of the plane through the corners
    #[test]
    fn depths_follow_the_plane(v in any::<[(i16, i16); 3]>(), z in any::<[u16; 3]>()) {
        let v = v.map(|(x, y)| Vertex { x: Sub(i64::from(x) / 8 + 2048), y: Sub(i64::from(y) / 8 + 2048) });
        let z = z.map(|q| f32::from(q) / 65535.0 * 0.5 + 0.25);
        let c = z.map(f64::from);
        for (x, y, d) in tri::depths(v, z, 16, 16, tri::DepthBits::D32) {
            let plane = tri::plane(v, [[c[0]; 4], [c[1]; 4], [c[2]; 4]], x, y)[0];
            let near = |k: usize| tri::plane(v, [[c[0]; 4], [c[1]; 4], [c[2]; 4]], x + [1, 0][k], y + [0, 1][k])[0];
            prop_assume!((near(0) - plane).abs() < 1.0 / 64.0 && (near(1) - plane).abs() < 1.0 / 64.0);
            let got = f64::from(d.0) / f64::from(1u32 << 31);
            prop_assert!((got - plane).abs() < 1.0 / 65536.0, "{got} vs {plane}");
        }
    }

    /// GL.RASTER.INTERPOLATE.LINE: a line cut to the view volume keeps its ends inside it (to
    /// float32 rounding) and on the line; one inside it is not cut; the cut is the same whichever
    /// end comes first (to rounding)
    #[test]
    fn cut_lines_stay_on_the_line_inside(a in any::<[i16; 4]>(), b in any::<[i16; 4]>()) {
        let c = |v: [i16; 4]| [f32::from(v[0]) / 4096.0, f32::from(v[1]) / 4096.0, f32::from(v[2]) / 4096.0, f32::from(v[3]) / 8192.0 + 4.5];
        let (a, b) = (c(a), c(b));
        let Some((p, q)) = tri::clip_segment(a, b) else {
            return Ok(());
        };
        let inside = |v: [f32; 4]| (0..3).all(|k| v[k].abs() <= v[3] * (1.0 + 1e-5));
        prop_assert!(inside(p) && inside(q), "{p:?} {q:?}");
        // (on the line: each a + t (b - a), one t for every coordinate)
        for v in [p, q] {
            let k = (0..4).max_by(|i, j| (b[*i] - a[*i]).abs().total_cmp(&(b[*j] - a[*j]).abs())).unwrap_or(0);
            let t = if b[k] == a[k] { 0.0 } else { (v[k] - a[k]) / (b[k] - a[k]) };
            for j in 0..4 {
                prop_assert!((a[j] + t * (b[j] - a[j]) - v[j]).abs() < 1e-3, "{v:?} off the line");
            }
        }
        if inside(a) && inside(b) {
            prop_assert_eq!((p, q), (a, b));
        }
        if let Some((q2, p2)) = tri::clip_segment(b, a) {
            for (u, v) in [(p, p2), (q, q2)] {
                prop_assert!((0..4).all(|k| (u[k] - v[k]).abs() < 1e-3), "{u:?} {v:?}");
            }
        }
    }

    /// GL.RASTER.INTERPOLATE.LINE: a line's depths change by one fixed step per pixel, and stay
    /// within 2^-16 of the line between its ends where the step is under 1/64
    #[test]
    fn line_depths_step_evenly(a in 0i64..4096, len in 256i64..4096, back in any::<bool>(), z in any::<[u16; 2]>(), first in 0i64..4) {
        let (a, b) = if back { (Sub(a + len), Sub(a)) } else { (Sub(a), Sub(a + len)) };
        let z = z.map(|q| f32::from(q) / 65535.0 * 0.5 + 0.25);
        let step = (b.0 - a.0).signum();
        let j0 = (a.0 - 128).div_euclid(256) + first * step;
        let d: Vec<i32> = (0..8).map(|n| tri::line_depth([a, b], z, j0, j0 + n * step, tri::DepthBits::D32).0).collect();
        // (as 32-bit integers, wrapping)
        prop_assert!(d.windows(3).all(|w| w[1].wrapping_sub(w[0]) == w[2].wrapping_sub(w[1])));
        let per = f64::from(z[1] - z[0]) / ((b.0 - a.0).abs() as f64 / 256.0);
        prop_assume!(per.abs() < 1.0 / 64.0);
        for (n, got) in d.iter().enumerate() {
            let j = j0 + n as i64 * step;
            let t = ((j * 256 + 128 - a.0) as f64) / ((b.0 - a.0) as f64);
            let want = f64::from(z[0]) + t * f64::from(z[1] - z[0]);
            prop_assume!((0.0..1.0).contains(&want));
            prop_assert!((f64::from(*got) / f64::from(1u32 << 31) - want).abs() < 1.0 / 65536.0, "{got} vs {want}");
        }
    }
}

/// (the case proptest found, CI 2026-11-20) 0.245025 of 583 pixels scales to 18284.499998...:
/// the 1/65536 pre-rounding makes it a half, which goes to even, 2^-17 more than half a step
#[test]
fn snap_pre_rounding_bound() {
    let a = 0.24502499231386463f64;
    let s = Sub::snap(a, 583.0, Sub(0));
    let want = a * (583.0 * 128.0 - 1.0);
    let err = (s.0 as f64 - want).abs();
    assert!(err > 0.5 && err <= 0.5 + 1.0 / 131072.0, "{err}");
}

proptest! {
    /// GL 1.1 3.8.12: glGenTextures gives names no texture and no other glGenTextures holds; the
    /// generic implementation's run is the lowest run of free names from 1 that fits
    #[test]
    fn texture_names_are_fresh_runs(steps in proptest::collection::vec((0u8..3, 1u32..6, 1u32..24), 1..24)) {
        use kikizake::model::opengl::tex::Tex;
        let mut tex = Tex::new();
        let mut held: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
        for (op, n, name) in steps {
            match op {
                0 => {
                    let names = tex.gen_names(n);
                    prop_assert_eq!(names.len(), usize::try_from(n).unwrap());
                    let first = names[0];
                    for (k, v) in names.iter().enumerate() {
                        prop_assert_eq!(*v, first + u32::try_from(k).unwrap());
                        prop_assert!(!held.contains(v));
                    }
                    // (no lower run of n free names)
                    for start in 1..first {
                        prop_assert!((start..start + n).any(|v| held.contains(&v)));
                    }
                    held.extend(names);
                }
                1 => {
                    tex.delete(&[name]);
                    held.remove(&name);
                    prop_assert!(!tex.is_texture(name));
                }
                _ => {
                    prop_assert!(tex.bind(0xde1, name).is_ok() || tex.objects.get(&name).is_some_and(|o| o.target != kikizake::model::opengl::tex::Target::Two));
                    held.insert(name);
                    prop_assert!(tex.is_texture(name));
                }
            }
        }
    }

    /// GL 1.1 3.8.1: a texel kept as a byte is the nearest of 255 steps, so keeping it again
    /// changes nothing, and no stored component leaves [0, 1]
    #[test]
    fn byte_texels_keep_their_steps(units in 0f32..=255.0) {
        use kikizake::model::opengl::tex::{kept, Store};
        let b = kept(Store::Bytes, units);
        prop_assert!((0.0..=1.0).contains(&b));
        prop_assert_eq!(kept(Store::Bytes, b * 255.0).to_bits(), b.to_bits());
        prop_assert!((b * 255.0 - units).abs() <= 0.5 + 1e-3);
        let f = kept(Store::Floats, units);
        prop_assert!((f * 255.0 - units).abs() <= 1e-3 * units.max(1.0));
    }

    /// C's %.9g, as the executor prints float queries: nine significant digits, so a float reads
    /// back to itself
    #[test]
    fn nine_digits_read_back_to_the_float(bits in any::<u32>()) {
        use kikizake::model::opengl::tex::g9;
        let v = f32::from_bits(bits);
        prop_assume!(v.is_finite());
        let s = g9(f64::from(v));
        let back: f64 = s.parse().unwrap();
        prop_assert_eq!(back as f32, v, "{}", s);
    }

    /// GL 1.1 3.8.5: NEAREST's texel is inside the level for any s, REPEAT's repeats with
    /// period 1 off texel boundaries and CLAMP's never goes back as s grows (GL.RASTER.TEXTURE.FILTER)
    #[test]
    fn nearest_texels_stay_in_the_level(q in -4096i32..4096, d in 1i32..64, log in 0u32..11) {
        use kikizake::model::opengl::texdraw::{index, Wrap};
        let n = 1u32 << log;
        let s = q as f32 / 256.0;
        for wrap in [Wrap::Repeat, Wrap::Clamp] {
            let i = index(s, n, wrap);
            prop_assert!((0..i64::from(n)).contains(&i));
        }
        // (off texel boundaries: on one a negative s is taken from the top, texture.md 4.3)
        if (s * n as f32).fract() != 0.0 {
            prop_assert_eq!(index(s, n, Wrap::Repeat), index(s + 1.0, n, Wrap::Repeat));
        }
        prop_assert!(index(s, n, Wrap::Clamp) <= index(s + d as f32 / 256.0, n, Wrap::Clamp));
    }

    /// GL 1.1 3.8.6: LINEAR's two texels are neighbours (REPEAT wrapping round), its weight in
    /// [0, 1) (GL.RASTER.TEXTURE.FILTER)
    #[test]
    fn linear_texels_are_neighbours(q in -4096i32..4096, log in 0u32..11) {
        use kikizake::model::opengl::texdraw::{pair, Wrap};
        let n = 1u32 << log;
        let s = q as f32 / 256.0;
        let (i0, i1, a) = pair(s, n, Wrap::Repeat);
        prop_assert!((0..i64::from(n)).contains(&i0));
        prop_assert_eq!(i1, (i0 + 1) % i64::from(n));
        prop_assert!((0.0..1.0).contains(&a));
        let (c0, c1, b) = pair(s, n, Wrap::Clamp);
        prop_assert_eq!(c1, c0 + 1);
        prop_assert!((-1..=i64::from(n)).contains(&c0));
        prop_assert!((0.0..1.0).contains(&b));
    }

    /// GL 1.1 3.8.7: lambda is log2 of rho; the piecewise-linear log2 of rho squared, halved,
    /// is within 0.05 of it (GL.RASTER.TEXTURE.FILTER)
    #[test]
    fn lambda_follows_log2_of_rho(r in 1e-6f32..1e6) {
        use kikizake::model::opengl::texdraw::log2_half;
        prop_assert!((log2_half(r) - 0.5 * r.log2()).abs() <= 0.05);
    }

    /// GL 1.1 3.8.9 table 3.18: REPLACE on RGBA gives the texel whatever the fragment, MODULATE
    /// by a white texel leaves the fragment as it is (GL.RASTER.TEXTURE)
    #[test]
    fn replace_takes_the_texel_and_white_modulates_nothing(c in proptest::array::uniform4(0f32..=255.0), t in proptest::array::uniform4(0f32..=1.0)) {
        use kikizake::model::opengl::tex::Base;
        use kikizake::model::opengl::texdraw::{env, Env};
        let scale = [255.0; 4];
        let r = env(Env::Replace, Base::Rgba, c, t, [0.0; 4], scale);
        prop_assert_eq!(r, t.map(|v| v * 255.0));
        let m = env(Env::Modulate, Base::Rgba, c, [1.0; 4], [0.0; 4], scale);
        prop_assert_eq!(m, c);
    }

    /// GL 1.1 5.4: glGenLists gives n names in one run none of which names a list, the lowest
    /// such run from 1, each then a list (GL.LIST)
    #[test]
    fn list_names_are_fresh_runs(held in proptest::collection::btree_set(1u32..40, 0..20), n in 1u32..6) {
        use kikizake::model::opengl::list::Lists;
        let mut l = Lists::default();
        for k in &held {
            l.lists.insert(*k, Vec::new());
        }
        let first = l.gen_names(n);
        prop_assert!(first >= 1);
        for v in first..first + n {
            prop_assert!(!held.contains(&v));
            prop_assert!(l.lists.contains_key(&v));
        }
        for start in 1..first {
            prop_assert!((start..start + n).any(|v| held.contains(&v)));
        }
    }

    // GL.TEX.GEN: the eye plane is kept times the inverse modelview, so the inverse undoes
    // the matrix to float32's precision: M^-1 M is the identity for a matrix of rotation, scale
    // and translation (the affine path) and with a last row other than 0 0 0 1 (the general one)
    #[test]
    fn eye_plane_inverse_undoes_the_modelview(angle in -3.0f32..3.0, sx in 0.25f32..4.0, sy in 0.25f32..4.0, sz in 0.25f32..4.0, t in proptest::array::uniform3(-8.0f32..8.0), w in proptest::array::uniform3(-0.25f32..0.25)) {
        let (c, s) = (angle.cos(), angle.sin());
        for last in [[0.0, 0.0, 0.0], w] {
            let m: [f32; 16] = [c * sx, s * sx, 0.0, last[0], -s * sy, c * sy, 0.0, last[1], 0.0, 0.0, sz, last[2], t[0], t[1], t[2], 1.0];
            let inv = kikizake::model::opengl::tex::invert(&m).ok_or_else(|| TestCaseError::fail("singular"))?;
            // The normwise residual bound scales with the matrix condition number.
            let norm = |matrix: &[f32; 16]| (0..4).map(|r| (0..4)
                .map(|c| f64::from(matrix[4 * c + r]).abs()).sum::<f64>()).fold(0.0, f64::max);
            let scale = norm(&m) * norm(&inv);
            for r in 0..4 {
                for col in 0..4 {
                    let v: f64 = (0..4).map(|k| f64::from(inv[k * 4 + r]) * f64::from(m[col * 4 + k])).sum();
                    let want = if r == col { 1.0 } else { 0.0 };
                    prop_assert!((v - want).abs() <= 32.0 * f64::from(f32::EPSILON) * scale, "({r}, {col}) {v}, scale {scale}");
                }
            }
        }
    }

    // GL.TEX.GEN: a singular modelview (a zero scale) has no inverse, and the plane is kept
    #[test]
    fn singular_modelviews_have_no_inverse(k in 0usize..3, s in -4.0f32..4.0) {
        let mut m = [1.0f32, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        m[k * 5] = 0.0;
        m[12] = s;
        prop_assert!(kikizake::model::opengl::tex::invert(&m).is_none());
    }

    // GL.RASTER.TEXTURE.PRIM: an antialiased line's rows each count their pixels from 0 and its
    // colors are the first end's plus the count times the step, so texture coordinates stepped
    // by the same count follow its colors exactly
    #[test]
    fn aa_line_rows_count_as_their_colors_step(x0 in 1.0f32..30.0, y0 in 1.0f32..30.0, x1 in 1.0f32..30.0, y1 in 1.0f32..30.0, w in 1.0f32..4.0) {
        let (a, b) = (tri::Raster([x0, y0]), tri::Raster([x1, y1]));
        let c = [[0.0, 10.0, 20.0, 1.0], [100.0, 50.0, 0.0, 1.0]];
        let length = (x1 - x0).abs().max((y1 - y0).abs());
        prop_assume!(length > 0.5);
        let dc: Vec<f32> = (0..3).map(|k| (c[1][k] - c[0][k]) * (1.0 / length)).collect();
        for p in tri::aa_line(a, b, c, tri::AaWidth::of(w), None) {
            prop_assert!(p.k >= 0);
            let mut col: [f32; 3] = [c[0][0], c[0][1], c[0][2]];
            for _ in 0..p.k {
                for k in 0..3 {
                    col[k] += dc[k];
                }
            }
            for k in 0..3 {
                prop_assert_eq!(p.c[k].to_bits(), col[k].to_bits());
            }
        }
    }

    // GL.ARRAY: an integer color or normal component maps to [0, 1] unsigned, [-1, 1] signed,
    // the extremes onto the ends, in order (GL 1.1 table 2.6)
    #[test]
    fn array_components_map_in_order(a in any::<i16>(), b in any::<i16>()) {
        use kikizake::model::opengl::array::normalized;
        let (lo, hi) = (a.min(b), a.max(b));
        prop_assert!(normalized(SHORT, f64::from(lo)) <= normalized(SHORT, f64::from(hi)));
        prop_assert!(normalized(0x1403, f64::from(lo.unsigned_abs())) <= 1.0);
        prop_assert_eq!(normalized(SHORT, -32768.0), -1.0);
        prop_assert_eq!(normalized(SHORT, 32767.0), 1.0);
        prop_assert_eq!(normalized(UNSIGNED_BYTE, 255.0), 1.0);
        prop_assert_eq!(normalized(UNSIGNED_BYTE, 0.0), 0.0);
        prop_assert_eq!(normalized(BYTE, -128.0), -1.0);
    }

    // GL.ARRAY: a color array's integer component in order, within a few float32 ulps of
    // GL 1.1 table 2.6 (the rounded reciprocals: 1 + 4 ulps at most past it), and a normal's
    // INT component the color's
    #[test]
    fn array_colors_stay_in_order_near_the_table(a in any::<i32>(), b in any::<i32>(), u in any::<u32>()) {
        use kikizake::model::opengl::array::{color_component, normal_component};
        const INT: u32 = 0x1404;
        const UNSIGNED_INT: u32 = 0x1405;
        let (lo, hi) = (a.min(b), a.max(b));
        prop_assert!(color_component(INT, f64::from(lo)) <= color_component(INT, f64::from(hi)));
        prop_assert_eq!(normal_component(INT, f64::from(a)).to_bits(), color_component(INT, f64::from(a)).to_bits());
        let exact = f64::from(u) / 4_294_967_295.0;
        let got = f64::from(color_component(UNSIGNED_INT, f64::from(u)));
        prop_assert!((got - exact).abs() <= exact * 1e-6 + 1e-9, "{} {}", got, exact);
        let s = (a & 0xFFFF) as i16;
        let exact = (2.0 * f64::from(s) + 1.0) / 65535.0;
        let got = f64::from(color_component(SHORT, f64::from(s)));
        prop_assert!((got - exact).abs() <= exact.abs() * 1e-6 + 1e-9, "{} {}", got, exact);
    }

    // GL.ARRAY: a glp line's values read back as their type from the executor's layout
    #[test]
    fn glp_values_read_back(v in proptest::collection::vec(any::<i16>(), 1..64)) {
        use kikizake::model::opengl::array::{glp_bytes, read};
        let mut t: Vec<String> = ["glp", "glVertexPointer", "iii", "2", "0x1402", "0", "s"].iter().map(|x| x.to_string()).collect();
        t.extend(v.iter().map(|x| x.to_string()));
        let bytes = glp_bytes(&t).map_err(|_| TestCaseError::fail("bytes"))?.ok_or_else(|| TestCaseError::fail("none"))?;
        prop_assert_eq!(bytes.len(), v.len() * 2);
        for (k, x) in v.iter().enumerate() {
            let got = read(SHORT, &bytes[k * 2..k * 2 + 2]).map_err(|_| TestCaseError::fail("read"))?;
            prop_assert_eq!(got, f64::from(*x));
        }
    }
}


/// one OpenGL case's lines in an ortho 0..16 window, after `body`
fn gl_lines(body: &str) -> Vec<String> {
    let text = format!("case p\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glMatrixMode 0x1701\ngl glLoadIdentity\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\n{body}\nend\n");
    let c = kikizake::case::parse_cases(&text);
    c.first().map_or_else(Vec::new, |c| kikizake::model::run_case(c).unwrap_or_else(|e| vec![format!("{e:?}")]))
}

proptest! {
    // GL.VARIANTS: a short or int color, by value or by pointer, is the float color its values
    // map to as the color arrays map them, alpha 1
    #[test]
    fn color_forms_act_as_their_float_form(s in proptest::array::uniform3(any::<i16>()), i in proptest::array::uniform3(any::<i32>())) {
        use kikizake::model::opengl::array::color_component;
        const INT: u32 = 0x1404;
        let get = "glget f 0xb00 4\nglget i 0xb00 4";
        let float = |ty: u32, v: [f64; 3]| {
            let [r, g, b] = v.map(|x| color_component(ty, x));
            gl_lines(&format!("gl glColor4f {r} {g} {b} 1\n{get}"))
        };
        let [s0, s1, s2] = s;
        let want = float(SHORT, s.map(f64::from));
        prop_assert_eq!(&gl_lines(&format!("gl glColor3s {s0} {s1} {s2}\n{get}")), &want);
        prop_assert_eq!(&gl_lines(&format!("glp glColor3sv - s {s0} {s1} {s2}\n{get}")), &want);
        let [i0, i1, i2] = i;
        let want = float(INT, i.map(f64::from));
        prop_assert_eq!(&gl_lines(&format!("gl glColor3i {i0} {i1} {i2}\n{get}")), &want);
        prop_assert_eq!(&gl_lines(&format!("glp glColor3iv - i {i0} {i1} {i2}\n{get}")), &want);
    }

    // GL.VARIANTS, GL.RASTER.POS: every form of a raster position reads back within the
    // rasterizer's 1/256 steps of where it was given, valid, at the middle depth, w 1
    #[test]
    fn raster_positions_read_back_near_where_given(x in 0i32..16, y in 0i32..16) {
        let get = "glget f 0xb07 4\nglget i 0xb08 1";
        let want = gl_lines(&format!("gl glRasterPos2f {x} {y}\n{get}"));
        prop_assert_eq!(&gl_lines(&format!("gl glRasterPos2s {x} {y}\n{get}")), &want);
        prop_assert_eq!(&gl_lines(&format!("gl glRasterPos3d {x} {y} 0\n{get}")), &want);
        prop_assert_eq!(&gl_lines(&format!("glp glRasterPos2iv - i {x} {y}\n{get}")), &want);
        let line = want.iter().find(|l| l.starts_with("get b07")).ok_or_else(|| TestCaseError::fail("no b07"))?;
        let v: Vec<f32> = line.split_whitespace().skip(3).filter_map(|h| u32::from_str_radix(h, 16).ok().map(f32::from_bits)).collect();
        prop_assert_eq!(v.len(), 4);
        let near = |got: f32, want: i32| (f64::from(got) - f64::from(want)).abs() <= 1.0 / 128.0;
        prop_assert!(v.first().is_some_and(|g| near(*g, x)) && v.get(1).is_some_and(|g| near(*g, y)), "{:?}", v);
        prop_assert_eq!(v.get(2..), Some(&[0.5f32, 1.0][..]));
        prop_assert!(want.iter().any(|l| l == "get b08 = 1"), "{:?}", want);
    }
}

proptest! {
    // GL.POLYGON.SMOOTH, GL 1.1 2.6.1: a smooth triangle with a corner behind the eye is culled
    // as front or as back facing, never both; culling the other face draws it as with no culling
    #[test]
    fn smooth_triangles_behind_the_eye_cull_one_face(x in -4i32..=4, y in -4i32..=4, z in 1i32..=4, cw in any::<bool>()) {
        let tri = |cull: &str| {
            let face = if cw { "gl glFrontFace 0x900\n" } else { "" };
            let text = format!("case p\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glMatrixMode 0x1701\ngl glLoadIdentity\ngl glFrustum -1 1 -1 1 1 10\ngl glMatrixMode 0x1700\ngl glDisable 0xbd0\ngl glClear 0x4000\ngl glEnable 0xb41\n{face}{cull}gl glBegin 4\ngl glColor4ub 255 0 0 255\ngl glVertex3f -1 -1 -2\ngl glColor4ub 0 255 0 255\ngl glVertex3f 1 -0.5 -2\ngl glColor4ub 0 0 255 255\ngl glVertex3f {} {} {z}\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nend\n", f64::from(x) / 4.0, f64::from(y) / 4.0);
            let c = kikizake::case::parse_cases(&text);
            c.first().map(|c| kikizake::model::run_case(c).map_err(|e| format!("{e:?}")))
        };
        let none = tri("").ok_or_else(|| TestCaseError::fail("no case"))?.map_err(TestCaseError::fail)?;
        let back = tri("gl glEnable 0xb44\ngl glCullFace 0x405\n").ok_or_else(|| TestCaseError::fail("no case"))?.map_err(TestCaseError::fail)?;
        let front = tri("gl glEnable 0xb44\ngl glCullFace 0x404\n").ok_or_else(|| TestCaseError::fail("no case"))?.map_err(TestCaseError::fail)?;
        let clear = tri("gl glEnable 0xb44\ngl glCullFace 0x408\n").ok_or_else(|| TestCaseError::fail("no case"))?.map_err(TestCaseError::fail)?;
        prop_assert!(back == none || front == none, "drawn neither way");
        prop_assert!(back == clear || front == clear, "culled neither way");
    }
}

/// color_plane_is_barycentric's law for one triangle (corners in 1/2048 pixels, colors in bytes)
fn color_plane_holds(v: [(i16, i16); 3], c: [[u8; 4]; 3]) -> Result<(), TestCaseError> {
    let v = v.map(|(x, y)| Vertex { x: Sub(i64::from(x) / 8), y: Sub(i64::from(y) / 8) });
    let c = c.map(|q| q.map(|b| f64::from(b) / 255.0));
    let [p0, p1, p2] = v.map(|p| (p.x.0 as f64, p.y.0 as f64));
    let area = (p1.0 - p0.0) * (p2.1 - p0.1) - (p2.0 - p0.0) * (p1.1 - p0.1);
    prop_assume!(area != 0.0);
    // (each corner's height over the edge across from it, in 1/256 pixels; no slivers: every
    // height at least a pixel)
    let len = |a: (f64, f64), b: (f64, f64)| (b.0 - a.0).hypot(b.1 - a.1);
    let heights = [area.abs() / len(p1, p2), area.abs() / len(p2, p0), area.abs() / len(p0, p1)];
    prop_assume!(heights.iter().all(|h| *h >= 256.0));
    // (the rasterizer walks each edge in fixed point: a covered pixel's center lies at most one
    // 1/256 step outside the triangle, each corner's weight at least -1 / its height, so a color
    // at most its spread over the least height past the corners')
    let slack = heights.iter().map(|h| 1.0 / h).fold(0.0, f64::max);
    let near = |a: [f64; 4], b: [f64; 4]| zip_eq(a.iter(), b).all(|(x, y)| (x - y).abs() < 1e-6);
    for (x, y) in tri::pixels(&v, 16, 16) {
        let (cx, cy) = ((x * 256 + 128) as f64, (y * 256 + 128) as f64);
        let l1 = ((cx - p0.0) * (p2.1 - p0.1) - (p2.0 - p0.0) * (cy - p0.1)) / area;
        let l2 = ((p1.0 - p0.0) * (cy - p0.1) - (cx - p0.0) * (p1.1 - p0.1)) / area;
        for (l, h) in zip_eq([1.0 - l1 - l2, l1, l2].iter(), heights) {
            prop_assert!(*l >= -1.0 / h - 1e-12, "pixel {:?} {} past an edge", (x, y), -l * h);
        }
        let at = tri::plane(v, c, x, y);
        for p in [[0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            prop_assert!(near(at, tri::plane(p.map(|k| v[k]), p.map(|k| c[k]), x, y)));
        }
        for k in 0..4 {
            let (lo, hi) = (c.iter().map(|q| q[k]).fold(f64::INFINITY, f64::min), c.iter().map(|q| q[k]).fold(f64::NEG_INFINITY, f64::max));
            let past = (hi - lo) * slack + 1e-9;
            prop_assert!(at[k] >= lo - past && at[k] <= hi + past, "{at:?} out of {c:?}");
        }
    }
    for k in 0..3 {
        // a corner on a pixel center gets its own color
        let w = v.map(|p| Vertex { x: Sub(p.x.0 * 256 + 128), y: Sub(p.y.0 * 256 + 128) });
        prop_assert!(near(tri::plane(w, c, v[k].x.0, v[k].y.0), c[k]));
    }
    Ok(())
}

/// color_plane_is_barycentric's failing input: pixel (2, 12)'s center 0.026 of a 1/256 step past
/// the edge from corner 0 to 2, covered by the rasterizer's rounding, green 0.2156909 over the
/// corners' 0.2156863
#[test]
fn color_plane_allows_the_edge_rounding() {
    let r = color_plane_holds([(-15288, -30920), (5968, 0), (7616, 32512)], [[0, 55, 0, 0], [0, 0, 0, 0], [0, 55, 0, 0]]);
    assert!(r.is_ok(), "{r:?}");
}

/// GL.ATTRIB.POP: glPopAttrib gives back the groups pushed and leaves the others as changed:
/// the current texture coordinates, raster position and index (CURRENT_BIT), the line stipple
/// and width (LINE_BIT), the list base (LIST_BIT), the clear index and index mask
/// (COLOR_BUFFER_BIT), the pixel zoom, index shift and depth scale (PIXEL_MODE_BIT), every mask
/// of the five, random values (the review of 84b05c8, 3.3)
mod attrib_pop {
    use super::*;
    /// (group bit, the state set from value v, what glGet reads of it)
    fn groups(v: u32) -> [(u32, String, &'static str); 5] {
        let f = |k: u32| f64::from(v.wrapping_add(k) % 61) / 8.0;
        [
            (0x1, format!("gl glTexCoord4f {} {} {} {}\ngl glRasterPos2f {} {}\ngl glIndexf {}", f(1), f(2), f(3), f(4), f(5), f(6), f(7)), "glget f 0xb03 4\nglget f 0xb07 4\nglget f 0xb06 4\nglget f 0xb01 1"),
            (0x4, format!("gl glLineStipple {} {:#x}\ngl glLineWidth {}", v % 255 + 1, v % 65536, f(8) + 1.0), "glget i 0xb25 1\nglget i 0xb26 1\nglget f 0xb21 1"),
            (0x20000, format!("gl glListBase {}", v % 1000), "glget i 0xb32 1"),
            (0x4000, format!("gl glClearIndex {}\ngl glIndexMask {}", f(9), v % 256), "glget f 0xc20 1\nglget i 0xc21 1"),
            (0x20, format!("gl glPixelZoom {} {}\ngl glPixelTransferi 0xd12 {}\ngl glPixelTransferf 0xd1e {}", f(10), f(11), v % 7, f(12)), "glget f 0xd16 1\nglget f 0xd17 1\nglget i 0xd12 1\nglget f 0xd1e 1"),
        ]
    }
    fn reads(set: &str) -> Vec<String> {
        let gets: Vec<&str> = groups(0).iter().map(|g| g.2).collect();
        let text = format!("case p\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glMatrixMode 0x1701\ngl glLoadIdentity\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\n{set}\n{}\nglerr\nend\n", gets.join("\n"));
        let c = kikizake::case::parse_cases(&text);
        c.first().map_or_else(Vec::new, |c| kikizake::model::run_case(c).unwrap_or_else(|e| vec![format!("{e:?}")]))
    }
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(256))]
        #[test]
        fn popped_groups_come_back(mask in 0u32..32, a: u32, b: u32) {
            prop_assume!(a % 61 != b % 61 && a % 1000 != b % 1000);
            let (ga, gb) = (groups(a), groups(b));
            let bits: u32 = ga.iter().enumerate().filter(|(i, _)| mask >> i & 1 == 1).map(|(_, g)| g.0).sum();
            let set = |g: &[(u32, String, &str); 5]| g.iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join("\n");
            let popped = reads(&format!("{}\ngl glPushAttrib {bits:#x}\n{}\ngl glPopAttrib", set(&ga), set(&gb)));
            // (what each group reads when it holds a's values, or b's)
            let want: String = (0..5).map(|i| if mask >> i & 1 == 1 { ga[i].1.clone() } else { gb[i].1.clone() }).collect::<Vec<_>>().join("\n");
            prop_assert_eq!(popped, reads(&want), "mask {:#x}", bits);
        }
    }
}

/// glDeleteLists of a range however wide (the review of 84b05c8, 5: lists past 2^20 names of
/// the first stayed) and a proxy glTexImage, which runs at once and is not kept in a list
/// (GL 1.1 3.8.3; the review's 3.5): the model's answers against the rules
mod lists_far {
    use super::*;
    fn run(body: &str) -> Vec<String> {
        let text = format!("case p\nglctx 32 choose 0x38 0 32 0 0 32 8\n{body}\nglerr\nend\n");
        let c = kikizake::case::parse_cases(&text);
        c.first().map_or_else(Vec::new, |c| kikizake::model::run_case(c).unwrap_or_else(|e| vec![format!("{e:?}")]))
    }
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(256))]
        #[test]
        fn deleted_lists_are_their_range(first in 1u32.., range in prop_oneof![0i64..4, 1_048_570i64..1_048_600, 0i64..=0x7fff_ffff], offs in proptest::collection::vec(prop_oneof![0u32..8, 1_048_570u32..1_048_600, any::<u32>()], 1..6)) {
            // (lists named first + off, list 0 not being one)
            let ids: Vec<u32> = offs.iter().map(|&o| first.wrapping_add(o)).filter(|&k| k != 0).collect();
            prop_assume!(!ids.is_empty());
            let make: String = ids.iter().map(|k| format!("gl glNewList {k} 0x1300\ngl glColor4ub 1 2 3 4\ngl glEndList\n")).collect();
            let ask: String = ids.iter().map(|k| format!("glr glIsList b i {k}\n")).collect();
            let got = run(&format!("{make}gl glDeleteLists {first} {range}\n{ask}"));
            let want: Vec<String> = std::iter::once("glctx ok 1".to_string())
                .chain(ids.iter().map(|&k| format!("ret {}", u8::from(u64::from(k.wrapping_sub(first)) >= u64::try_from(range).unwrap_or(0)))))
                .chain(std::iter::once("glerr 0".to_string()))
                .collect();
            prop_assert_eq!(got, want);
        }

        #[test]
        fn proxy_images_run_outside_lists(a in 0u32..4, b in 0u32..4, execute: bool) {
            // (PROXY_TEXTURE_2D: the executor's gltex of any target but TEXTURE_1D is glTexImage2D)
            let target = "0x8064";
            let image = |n: u32| {
                let side = 1u32 << n;
                format!("gltex {target} 0 4 {side} {side} 0 0x1908 0x1401 21 {}", side * side * 4)
            };
            let q = format!("gltexq level {target} 0 0x1000 i 1");
            let mode = if execute { "0x1301" } else { "0x1300" };
            let got = run(&format!("gl glNewList 1 {mode}\n{}\n{q}\ngl glEndList\n{q}\n{}\n{q}\ngl glCallList 1\n{q}", image(a), image(b)));
            // (the proxy holds the size of the last image given it, a list's call giving none)
            let (sa, sb) = (1u32 << a, 1u32 << b);
            let want = vec!["glctx ok 1".to_string(), format!("texq {sa}"), format!("texq {sa}"), format!("texq {sb}"), format!("texq {sb}"), "glerr 0".to_string()];
            prop_assert_eq!(got, want);
        }
    }
}
#[test]
fn stipple_display_lists_capture_unpack_and_attribute_stack_restores_pattern() {
    let text = "case state
glctx 32 choose 0x38 0 32 0 0 32 8
gl glPixelStorei 0xcf1 1
gl glNewList 17 0x1300
glp glPolygonStipple - ub 1
gl glEndList
gl glPixelStorei 0xcf1 0
glq glGetPolygonStipple - ub 2
gl glCallList 17
glq glGetPolygonStipple - ub 2
gl glPushAttrib 0x10
glp glPolygonStipple - ub 127
glq glGetPolygonStipple - ub 2
gl glPopAttrib
glq glGetPolygonStipple - ub 2
glerr
end";
    let output = kikizake::model::run_case(&kikizake::case::parse_cases(text)[0]).unwrap();
    assert_eq!(&output[1..], ["q 255 255", "q 128 0", "q 127 0", "q 128 0", "glerr 0"]);
}

proptest! {
    // glq starts with 0xcc, so partial destination bytes test preservation too.
    #[test]
    fn polygon_stipple_pack_unpack(words in prop::collection::vec(any::<u32>(), 64),
        layouts in prop::collection::vec((any::<bool>(), 0u32..4, 0usize..49, 0usize..4, 0usize..12), 2)) {
        use std::fmt::Write;
        let mut text = String::from("case law\nglctx 32 choose 0x38 0 32 0 0 32 8\n");
        let mut src = words.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<_>>();
        src.resize(4096, 0);
        for (k, &(lsb, shift, row, skip_y, skip_x)) in layouts.iter().enumerate() {
            let base = if k == 0 { 0xcf0 } else { 0xd00 };
            for (i, v) in [usize::from(lsb), row, skip_y, skip_x, 1 << shift].into_iter().enumerate() {
                writeln!(text, "gl glPixelStorei {} {v}", base + i + 1).unwrap();
            }
            if k == 0 {
                text.push_str("glp glPolygonStipple - ui");
                for word in &words { write!(text, " {word}").unwrap(); }
                text.push('\n');
            }
        }
        text.push_str("glq glGetPolygonStipple - ub 400\nend\n");
        let address = |k: usize, x: usize, y: usize| {
            let (lsb, shift, row, skip_y, skip_x) = layouts[k];
            let align = 1usize << shift;
            let bytes = (if row == 0 { 32 } else { row }).div_ceil(8);
            let stride = bytes.next_multiple_of(align);
            let pos = skip_x + x;
            ((skip_y + y) * stride + pos / 8, 1u8 << if lsb { pos % 8 } else { 7 - pos % 8 })
        };
        let mut expected = [0xcc; 400];
        for y in 0..32 {
            for x in 0..32 {
                let (from, source_mask) = address(0, x, y);
                let (to, mask) = address(1, x, y);
                if src[from] & source_mask != 0 { expected[to] |= mask; } else { expected[to] &= !mask; }
            }
        }
        let case = kikizake::case::parse_cases(&text);
        let actual = kikizake::model::run_case(&case[0]).unwrap();
        let query = format!("q {}", expected.map(|b| b.to_string()).join(" "));
        prop_assert_eq!(actual.last(), Some(&query));
    }
}
proptest! {
    #[test]
    fn pixel_map_queries_preserve_entries_and_query_tail(
        entries in prop::collection::vec(any::<u16>(), 8),
        slot in 0xc70u32..=0xc79,
    ) {
        let input = entries.iter().map(u16::to_string).collect::<Vec<_>>().join(" ");
        let text = format!("case map\nglctx 32 choose 0x38 0 32 0 0 32 8\n\
            glp glPixelMapusv ii {slot} 8 us {input}\n\
            glget i {} 1\nglq glGetPixelMapusv i {slot} us 9\nglerr\nend", slot + 0x40);
        let actual = kikizake::model::run_case(&kikizake::case::parse_cases(&text)[0]).unwrap();
        let size = format!("get {:x} = 8", slot + 0x40);
        let query = format!("q {input} 52428");
        prop_assert_eq!(&actual[1..], &[size, query, "glerr 0".into()]);
    }
}

#[test]
fn pixel_map_native_integer_scales_and_zero_reset() {
    let text = "case map
glctx 32 choose 0x38 0 32 0 0 32 8
glp glPixelMapfv ii 0xc70 4 f -1.5 -0.5 0.5 1.5
glq glGetPixelMapfv i 0xc70 f 4
glp glPixelMapuiv ii 0xc76 4 ui 1 2147483647 2147483648 4294967295
glq glGetPixelMapuiv i 0xc76 ui 5
glq glGetPixelMapusv i 0xc76 us 5
glp glPixelMapfv ii 0xc76 0 f 0.75
glget i 0xcb6 1
glq glGetPixelMapfv i 0xc76 f 3
glerr
end";
    let output = kikizake::model::run_case(&kikizake::case::parse_cases(text)[0]).unwrap();
    assert_eq!(&output[1..], ["q -2 -1 1 2", "q 1 2147483520 2147483520 4294967040 2125315823",
        "q 0 32768 32768 65535 52428", "get cb6 = 1", "q 0 -12345 -12345", "glerr 0"]);
}
#[test]
fn index_and_stencil_pixel_maps_match_windows() {
    let cases = kikizake::case::parse_cases(include_str!("fixtures/opengl_pixelmap.txt"));
    // RGBA bytes or stencil indices, with mapping off/on and index shift 0/1.
    let expected = [
        ["7f7fffff7f7fffff3fff00ff3fff00ffff0000ffff0000ffbf3f7fffff0000ff",
         "bf3f7fffbf3f7fff3fff00ff3fff00ffbf3f7fffbf3f7fff3fff00ffbf3f7fff",
         "808000ff808000ff400000ff400000ffffff00ffffff00ffbfffffffffff00ff",
         "bfffffffbfffffff400000ff400000ffbfffffffbfffffff400000ffbfffffff"],
        ["6941b0f08f7f122f", "a404c0c03cfc48bc", "0101000003030203", "0303020203030203"],
    ];
    for (case, reads) in zip_eq(&cases, expected) {
        let output = kikizake::model::run_case(case).unwrap();
        let mut want = vec!["glctx ok 1".to_string()];
        for bytes in reads {
            want.extend([format!("read {bytes}"), "glerr 0".to_string()]);
        }
        assert_eq!(output, want, "{}", case.name);
    }
}

fn bitmap_row(byte: u8, lsb: bool, skip: u8, width: u8) -> (String, String) {
    let text = format!("case bitmap\nglctx 32 choose 0x38 0 32 0 0 32 8\n\
        gl glMatrixMode 0x1701\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\n\
        gl glDisable 0xbd0\ngl glClear 0x4000\ngl glColor3ub 255 0 0\n\
        gl glRasterPos2f 2.25 2.25\ngl glColor3ub 0 0 255\n\
        gl glPixelStorei 0xcf1 {}\ngl glPixelStorei 0xcf4 {skip}\n\
        glp glBitmap iiffff {width} 1 0 0 1 2 ub {byte}\n\
        glread 2 2 8 1 0x1908 0x1401 32\nglerr\nend", u8::from(lsb));
    let output = kikizake::model::run_case(&kikizake::case::parse_cases(&text)[0]).unwrap();
    assert_eq!(output.last().unwrap(), "glerr 0");
    let mut expected = String::from("read ");
    for x in 0..8 {
        let bit = x + skip;
        let set = x < width && bit < 8 && byte & (1 << if lsb { bit } else { 7 - bit }) != 0;
        expected.push_str(if set { "ff0000ff" } else { "000000ff" });
    }
    (output[1].clone(), expected)
}

#[test]
fn bitmap_every_byte_in_both_orders() {
    for byte in u8::MIN..=u8::MAX {
        for lsb in [false, true] {
            let (pixels, expected) = bitmap_row(byte, lsb, 0, 8);
            assert_eq!(pixels, expected, "byte {byte}, lsb {lsb}");
        }
    }
}

proptest! {
    #[test]
    fn bitmap_unpack_skip_and_width(byte in any::<u8>(), lsb in any::<bool>(),
        skip in 0u8..8, width in 0u8..=8) {
        let (pixels, expected) = bitmap_row(byte, lsb, skip, width);
        prop_assert_eq!(pixels, expected);
    }
}

#[test]
fn bitmap_fractional_moves_match_windows() {
    let case = kikizake::case::parse_cases(include_str!("fixtures/opengl_bitmap_moves.txt"));
    let output = kikizake::model::run_case(&case[0]).unwrap();
    let mut expected = vec![String::from("glctx ok 1")];
    for xy in [
        "40004000 40000000",
        "40004000 40000000",
        "40004000 40000000",
        "40008000 3fff8000",
        "4000c000 3fff0000",
        "40008000 3fff8000",
        "40088000 3fef8000",
        "42fb2e00 c2f32c00",
        "40088000 3fef8000",
    ] {
        expected.push(format!("get b07 = {xy} 3f000000 3f800000"));
    }
    expected.push(String::from("glerr 0"));
    assert_eq!(output, expected);
}

#[test]
fn copy_pixels_matches_initialized_windows_buffers() {
    let cases = kikizake::case::parse_cases(include_str!("fixtures/opengl_copypixels.txt"));
    let reads: Vec<_> = include_str!("fixtures/opengl_copypixels_reads.txt").lines().collect();
    for (case, read) in zip_eq(&cases, reads) {
        let output = kikizake::model::run_case(case).unwrap();
        assert_eq!(output.len(), 3, "{}", case.name);
        assert_eq!(output[0], "glctx ok 1");
        assert_eq!(output[2], "glerr 0");
        let bytes = |line: &str| {
            let hex = line.strip_prefix("read ").unwrap();
            (0..hex.len()).step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                .collect::<Vec<_>>()
        };
        let (actual, expected) = (bytes(&output[1]), bytes(read));
        assert_eq!(actual.len(), expected.len());
        for (i, (got, want)) in zip_eq(&actual, &expected).enumerate() {
            assert_eq!(got, want, "{} at byte {i}", case.name);
        }
    }
}

fn copy_bitmap_row(pattern: u8, src: usize, dst: usize, width: usize) -> (String, String) {
    let text = format!("case overlap\nglctx 32 choose 0x38 0 32 0 0 32 8\n\
        gl glMatrixMode 0x1701\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\n\
        gl glDisable 0xbd0\ngl glClear 0x4000\ngl glRasterPos2i 0 0\n\
        glp glBitmap iiffff 8 1 0 0 0 0 ub {pattern}\ngl glRasterPos2i {dst} 0\n\
        gl glCopyPixels {src} 0 {width} 1 0x1800\nglread 0 0 8 1 0x1908 0x1401 32\nglerr\nend");
    let result = kikizake::model::run_case(&kikizake::case::parse_cases(&text)[0]).unwrap();
    assert_eq!(result.last().unwrap(), "glerr 0");
    let mut expected = String::from("read ");
    for x in 0..8 {
        let from = if (dst..dst + width).contains(&x) { src + x - dst } else { x };
        expected.push_str(if from < 8 && pattern & (128 >> from) != 0 { "ffffffff" } else { "000000ff" });
    }
    (result[1].clone(), expected)
}

#[test]
fn copy_pixels_every_overlapping_byte() {
    for pattern in u8::MIN..=u8::MAX {
        for (src, dst) in [(0, 1), (1, 0)] {
            let (actual, expected) = copy_bitmap_row(pattern, src, dst, 7);
            assert_eq!(actual, expected);
        }
    }
}

proptest! {
    #[test]
    fn copy_pixels_region_uses_original_source(pattern in any::<u8>(), src in 0usize..8,
        dst in 0usize..8, width in 0usize..=8) {
        let (actual, expected) = copy_bitmap_row(pattern, src, dst, width);
        prop_assert_eq!(actual, expected);
    }
}

#[test]
fn clip_plane_equations_match_windows() {
    let cases = kikizake::case::parse_cases(include_str!("fixtures/opengl_clip_state.txt"));
    assert_eq!(cases.len(), 18);
    for case in cases {
        let result = kikizake::model::run_case(&case).unwrap();
        let equation = if case.name.ends_with("-scaled") {
            "q 0.5 2 -2 3 -12345"
        } else {
            "q 1 8 -16 3 -12345"
        };
        assert_eq!(&result[1..], ["q 0 0 0 0 -12345", equation, "glerr 0"], "{}", case.name);
    }
}

proptest! {
    #[test]
    fn filled_rectangle_obeys_enabled_clip_planes(slot in 0u32..6, xcut in 0i32..=8, ycut in 0i32..=8, mask in 0u8..4) {
        let xplane = 0x3000 + slot;
        let yplane = 0x3000 + (slot + 1) % 6;
        let enable_x = if mask & 1 != 0 { format!("gl glEnable {xplane}\n") } else { String::new() };
        let enable_y = if mask & 2 != 0 { format!("gl glEnable {yplane}\n") } else { String::new() };
        let text = format!("case clip\nglctx 32 choose 0x38 0 32 0 0 32 8\n\
            gl glMatrixMode 0x1701\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\n\
            glp glClipPlane i {xplane} d 1 0 0 {}\nglp glClipPlane i {yplane} d 0 1 0 {}\n\
            {enable_x}{enable_y}gl glClear 0x4000\ngl glRectf 0 0 8 8\n\
            glread 0 0 8 8 0x1908 0x1401 256\nglerr\nend\n", -xcut, -ycut);
        let cases = kikizake::case::parse_cases(&text);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        let mut read = String::from("read ");
        for y in 0..8 {
            for x in 0..8 {
                let inside = (mask & 1 == 0 || x >= xcut) && (mask & 2 == 0 || y >= ycut);
                read.push_str(if inside { "ffffffff" } else { "000000ff" });
            }
        }
        prop_assert_eq!(&output[1..], [read.as_str(), "glerr 0"]);
    }
}

#[test]
fn point_and_raster_position_include_the_clip_boundary() {
    let cases = kikizake::case::parse_cases(include_str!("fixtures/opengl_clip_point.txt"));
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(&output[1..], ["get b08 = 0", "get b08 = 1", "get b08 = 1", "read 000000ffffffffffffffffff", "glerr 0"]);
}

#[test]
fn crossing_lines_match_windows_in_both_directions() {
    let cases = kikizake::case::parse_cases(include_str!("fixtures/opengl_clip_line.txt"));
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    let pixels = concat!("read ", "000000ff000000ffbf003fff9f005fff7f007fff5f009fff000000ff000000ff000000ff",
        "000000ff000000ff000000ff9f005fff7f007fff5f009fff3f00bfff000000ff000000ff",
        "000000ff000000ff000000ff000000ff000000ff000000ff000000ff000000ff000000ff");
    assert_eq!(&output[1..], [pixels, "glerr 0"]);
}

#[test]
fn clipped_polygon_draws_new_corners_and_edge() {
    let cases = kikizake::case::parse_cases(include_str!("fixtures/opengl_clip_outline.txt"));
    let reads = ["read ffffffff000000ff000000ff000000ffffffffff000000ff", "read ffffffffffffffffffffffffffffffffffffffff000000ff"];
    for (case, read) in zip_eq(&cases, reads) {
        let output = kikizake::model::run_case(case).unwrap();
        assert_eq!(&output[1..], [read, "glerr 0"], "{}", case.name);
    }
}

/// All eight triangle flags, with one corner inside or outside the left plane,
/// in point, thin line, wide line and antialiased line modes on Windows.
#[test]
fn every_outline_edge_mask_matches_windows() {
    use std::fmt::Write;
    let mut golden = include_str!("fixtures/opengl_edge_masks.txt").lines();
    for textured in [false, true] {
        for first in [-4, 2] {
            for (mode, extra) in [(0x1b00, ""), (0x1b01, ""), (0x1b01, "gl glLineWidth 3\n"), (0x1b01, "gl glEnable 0xb20\n")] {
                for mask in 0..8 {
                    let setup = if textured { "gltex 3553 0 4 4 4 0 0x1908 0x1401 19 64\ngl glTexParameteri 3553 10241 9728\ngl glTexEnvi 8960 8704 8448\ngl glEnable 3553\n" } else { "" };
                    let head = format!("case edge\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glMatrixMode 0x1701\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\ngl glDisable 0xbd0\n{setup}gl glClear 0x4000\ngl glPolygonMode 0x408 {mode}\n{extra}");
                    let mut input = format!("{head}gl glBegin 4\n");
                    for (i, (x, y)) in [(first, 2), (13, 4), (6, 13)].into_iter().enumerate() {
                        if textured { writeln!(input, "gl glTexCoord2f {}", ["0 0", "1 0", "0.5 1"][i]).unwrap(); }
                        writeln!(input, "gl glEdgeFlag {}\ngl glVertex2f {x} {y}", (mask >> i) & 1).unwrap();
                    }
                    input.push_str("gl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr\nend\n");
                    let cases = kikizake::case::parse_cases(&input);
                    let output = kikizake::model::run_case(&cases[0]).unwrap();
                    let mut read = String::from("read ");
                    for run in golden.next().unwrap().split_whitespace() {
                        let (count, rgba) = run.split_once('*').unwrap();
                        read.push_str(&rgba.repeat(count.parse().unwrap()));
                    }
                    assert_eq!(&output[1..], [read.as_str(), "glerr 0"], "{first} {mode} {extra} {mask}");
                    if !textured {
                        let flags = [mask & 1, (mask >> 1) & 1, (mask >> 2) & 1];
                        let [a, b, c] = flags;
                        let array = format!("{head}glp glVertexPointer iii 2 0x1406 0 f {first} 2 13 4 6 13\ngl glEnableClientState 0x8074\nglp glEdgeFlagPointer i 2 ub {a} 99 {b} 99 {c} 99\ngl glEnableClientState 0x8079\ngl glDrawArrays 4 0 3\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr\nend\n");
                        let cases = kikizake::case::parse_cases(&array);
                        assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(), output);
                    }
                }
            }
        }
    }
    assert!(golden.next().is_none());
}

proptest! {
    #[test]
    fn edge_flags_select_only_their_polygon_points(x in 1u8..5, y in 1u8..5, mask in 0u8..8) {
        use std::fmt::Write;
        let points = [(x, y), (x + 6, y + 1), (x + 1, y + 6)];
        let mut input = String::from("case points\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glMatrixMode 0x1701\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\ngl glClear 0x4000\ngl glPolygonMode 0x408 0x1b00\ngl glBegin 4\n");
        for (i, (px, py)) in points.iter().enumerate() {
            writeln!(input, "gl glEdgeFlag {}\ngl glVertex2f {px}.5 {py}.5", (mask >> i) & 1).unwrap();
        }
        input.push_str("gl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr\nend\n");
        let cases = kikizake::case::parse_cases(&input);
        let result = kikizake::model::run_case(&cases[0]).unwrap();
        let mut read = String::from("read ");
        for py in 0..16 {
            for px in 0..16 {
                let drawn = points.iter().enumerate().any(|(i, p)| *p == (px, py) && mask & (1 << i) != 0);
                read.push_str(if drawn { "ffffffff" } else { "000000ff" });
            }
        }
        prop_assert_eq!(&result[1..], [read.as_str(), "glerr 0"]);
    }
}

// Windows RGBA reads from the centers of the 4x4 texture in the fixture.
const RASTER_TEXELS: [[&str; 4]; 4] = [
    ["525093ff", "aef7c5ff", "3f6b72ff", "ea29b9ff"],
    ["2f9661ff", "56155aff", "f7f618ff", "3d7135ff"],
    ["291a21ff", "8c7678ff", "829163ff", "082fc0ff"],
    ["ef751fff", "b89cb1ff", "538de5ff", "be64e9ff"],
];

fn check_raster_texel(x: usize, y: usize, s: f32, t: f32) {
    let input = include_str!("fixtures/opengl_raster_texel.txt").replace("{s}", &s.to_string()).replace("{t}", &t.to_string());
    let cases = kikizake::case::parse_cases(&input);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    let pixel = format!("read {}", RASTER_TEXELS[y][x]);
    assert_eq!(&output[1..], [pixel.as_str(), pixel.as_str(), pixel.as_str(), "glerr 0"]);
}

#[test]
fn pixel_images_use_the_latched_raster_texel() {
    for y in 0u8..4 {
        for x in 0u8..4 {
            check_raster_texel(usize::from(x), usize::from(y), (f32::from(x) + 0.5) / 4.0, (f32::from(y) + 0.5) / 4.0);
        }
    }
}

proptest! {
    #[test]
    fn pixel_images_agree_inside_each_nearest_texel(x in 0u8..4, y in 0u8..4, ds in 1u8..64, dt in 1u8..64) {
        let coord = |cell, offset| (f32::from(cell) + f32::from(offset) / 64.0) / 4.0;
        check_raster_texel(usize::from(x), usize::from(y), coord(x, ds), coord(y, dt));
    }
}

#[test]
fn clipped_outlines_select_the_minification_filter() {
    let cases = kikizake::case::parse_cases(include_str!("fixtures/opengl_outline_min_filter.txt"));
    let minified = format!("read {}{}", "88914dff".repeat(6), "313e2cff".repeat(7));
    let magnified = "read 8a6e44ff857248ff746947ff625f46ff515645ff3f4c43ff474445ff5e3e48ff75374bff8c304effa32a51ff9e2c49ff962f3fff";
    for (case, expected) in zip_eq(&cases, [minified.as_str(), minified.as_str(), magnified]) {
        let output = kikizake::model::run_case(case).unwrap();
        assert_eq!(&output[1..], [expected, "glerr 0"], "{}", case.name);
    }
}

#[test]
fn clipped_outline_fog_matches_windows() {
    let mut expected = include_str!("fixtures/opengl_outline_fog_reads.txt").lines();
    for fog in ["0 0 0", "0.25 0.5 0.75"] {
        for mode in ["gl glPolygonMode 0x408 0x1b01", "gl glPolygonMode 0x408 0x1b00",
                     "gl glEnable 0xb20\ngl glPolygonMode 0x408 0x1b01"] {
            for [a, b, c] in [["0"; 3], ["0.5"; 3], ["0.25", "0.75", "-0.5"]] {
                let input = include_str!("fixtures/opengl_outline_fog.txt").replace("{fog}", fog)
                    .replace("{mode}", mode).replace("{a}", a).replace("{b}", b).replace("{c}", c);
                let cases = kikizake::case::parse_cases(&input);
                let output = kikizake::model::run_case(&cases[0]).unwrap();
                let mut read = String::from("read ");
                for run in expected.next().unwrap().split_whitespace() {
                    let (count, pixel) = run.split_once('*').unwrap();
                    read.push_str(&pixel.repeat(count.parse().unwrap()));
                }
                assert_eq!(&output[1..], [read.as_str(), "glerr 0"], "{fog} {mode} {a} {b} {c}");
            }
        }
    }
    assert!(expected.next().is_none());
}

#[test]
fn wgl_dib_swap_counts_and_pixel_format_results() {
    let mut input = String::from("case wgl-dib\nglctx 32 choose 0x38 0 32 0 0 32 8\n");
    input.push_str("wglx getpf\nwglx choose 0x38 0 32 0 0 32 8\nwglx setpf 1\nwglx setpf 2\nwglx setpf 0\nwglx descpf 99\nwglx swap\n");
    let mut expected = ["glctx ok 1", "wglx getpf 1", "wglx choose 1", "wglx setpf 1 0",
        "wglx setpf 0 2000", "wglx setpf 0 87", "wglx descpf 0", "wglx swap 1 0"]
        .map(String::from).to_vec();
    for mask in [-1, 0, 1, 2, 3, 65536] {
        input.push_str(&format!("wglx swaplayer {mask}\n"));
        expected.push("wglx swaplayer 1 0".into());
    }
    for count in 0..=16 {
        input.push_str(&format!("wglx swapmultiple {count}\n"));
        expected.push(format!("wglx swapmultiple {} 0", (1u32 << count) - 1));
    }
    input.push_str("glerr\nend\n");
    expected.push("glerr 0".into());
    let cases = kikizake::case::parse_cases(&input);
    assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(), expected);
}

#[test]
fn wgl_layer_planes_and_temporary_contexts() {
    let operations = [
        ("layer 1 0", "layer 0 0"), ("layer 0 0", "layer 0 87"),
        ("layer 1 -1", "layer 0 87"), ("layer 36 1", "layer 0 87"),
        ("getlayerpal -1 -1 0", "getlayerpal 0 87"),
        ("setlayerpal 1 0 256", "setlayerpal 0 87"), ("realize 1 1", "realize 0 87"),
        ("layerctx -1", "layerctx 0 5"), ("layerctx 0", "layerctx 1 0"),
        ("layerctx 1", "layerctx 0 87"), ("share", "share 1 0"),
        ("copy -1", "copy 1 0"), ("copy 0", "copy 1 0"),
    ];
    let mut input = String::from("case layers\nglctx 32 choose 0x38 0 32 0 0 32 8\n");
    let mut expected = vec![String::from("glctx ok 1")];
    for (command, result) in operations {
        input.push_str(&format!("wglx {command}\n"));
        expected.push(format!("wglx {result}"));
    }
    input.push_str("wglx getpf\nglerr\nend\n");
    expected.extend(["wglx getpf 1", "glerr 0"].map(String::from));
    let cases = kikizake::case::parse_cases(&input);
    assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(), expected);
}

#[test]
fn wgl_generic_extension_lookup_matches_windows() {
    let mut input = String::from("case extensions\nglctx 32 choose 0x38 0 32 0 0 32 8\n");
    let mut expected = vec![String::from("glctx ok 1")];
    for (names, available) in [
        ("glAddSwapHintRectWIN glColorTableEXT glColorSubTableEXT glGetColorTableEXT glGetColorTableParameterivEXT glGetColorTableParameterfvEXT glDrawRangeElementsWIN", 1),
        ("glDrawRangeElementsEXT glBegin glcolortableEXT wglSwapIntervalEXT unknown", 0),
    ] {
        for name in names.split_whitespace() {
            for query in ["proc", "defproc"] {
                input.push_str(&format!("wglx {query} {name}\n"));
                expected.push(format!("wglx {query} {available}"));
            }
        }
    }
    input.push_str("glerr\nend\n");
    expected.push(String::from("glerr 0"));
    let cases = kikizake::case::parse_cases(&input);
    assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(), expected);
}

#[test]
fn wgl_empty_font_ranges_and_invalid_outline_formats_preserve_lists() {
    for encoding in ["a", "w"] {
        let mut input = String::from("case fonts\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glNewList 100 0x1300\ngl glEndList\n");
        let mut expected = vec![String::from("glctx ok 1")];
        for base in [100, 101] {
            for (cmd, suffix, result) in [
                ("fontbmp", "0", "0 87"), ("fontoutline", "0", "1 0"),
                ("fontoutline", "1", "1 0"), ("fontoutline", "2", "0 8"),
            ] {
                let format = if cmd == "fontbmp" { String::new() } else { format!(" {suffix}") };
                input.push_str(&format!("wglx {cmd} {encoding} 65 0 {base}{format}\n"));
                expected.push(format!("wglx {cmd} {result}"));
            }
            input.push_str(&format!("wglx fontoutline {encoding} 65 1 {base} 2\nglr glIsList b i {base}\nglerr\n"));
            expected.extend(["wglx fontoutline 0 8", if base == 100 { "ret 1" } else { "ret 0" }, "glerr 0"].map(String::from));
        }
        input.push_str("end\n");
        let cases = kikizake::case::parse_cases(&input);
        assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(), expected);
    }
}

#[test]
fn wgl_ansi_bitmap_range_failure_preserves_the_whole_list_range() {
    for (first, count) in [(255, 2), (256, 1), (257, 2), (12354, 1), (65535, 2)] {
        let input = format!("case ansi-range\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glNewList 101 0x1300\ngl glEndList\nwglx fontbmp a {first} {count} 100\nglr glIsList b i 100\nglr glIsList b i 101\nglerr\nend\n");
        let cases = kikizake::case::parse_cases(&input);
        assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(),
            ["glctx ok 1", "wglx fontbmp 0 87", "ret 0", "ret 1", "glerr 0"]);
    }
}

#[test]
fn wgl_bitmap_lists_draw_and_advance_like_windows() {
    let input = include_str!("../cases/opengl.txt").lines().skip_while(|line| *line != "case gap-wgl-1")
        .skip(1).take_while(|line| !line.starts_with("wglx fontbmp w")).collect::<Vec<_>>().join("\n");
    let cases = kikizake::case::parse_cases(&format!("case bitmap\n{input}\nend\n"));
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    for recording in [include_str!("../golden/opengl-32/stdout.txt"), include_str!("../golden/opengl-64/stdout.txt")] {
        let expected: Vec<_> = recording.lines().skip_while(|line| *line != "case gap-wgl-1")
            .skip(1).take_while(|line| !line.starts_with("read ")).collect();
        assert_eq!(&output[..expected.len()], expected);
        let pixels = recording.lines().skip_while(|line| *line != "case gap-wgl-1")
            .find(|line| line.starts_with("read ")).unwrap();
        assert_eq!(output.last().unwrap(), pixels);
    }
}

#[test]
fn wgl_byte_range_bitmaps_match_native_pixels_and_positions() {
    // FNV-1a of the raster-position and RGBA readback lines from both Windows runners.
    let mut digest = 2166136261u32;
    for encoding in ["a", "w"] {
        for code in (0..256).chain((12354..=12355).filter(|_| encoding == "w")) {
            let input = format!("case glyph\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glMatrixMode 0x1701\ngl glLoadIdentity\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\ngl glRasterPos2i 2 4\nwglx fontbmp {encoding} {code} 1 100\ngl glCallList 100\nglget f 0xb07 4\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr\nend\n");
            let cases = kikizake::case::parse_cases(&input);
            let output = kikizake::model::run_case(&cases[0]).unwrap();
            assert_eq!(output[1], "wglx fontbmp 1 0");
            assert_eq!(output[4], "glerr 0");
            for line in &output[2..4] {
                for byte in line.bytes().chain([b'\n']) {
                    digest = (digest ^ u32::from(byte)).wrapping_mul(16777619);
                }
            }
        }
    }
    assert_eq!(digest, 0xb452b9f8);
}

#[test]
fn wgl_wide_bitmap_code_units_match_native_readback() {
    let fnv = |hash: u64, byte: u8| (hash ^ u64::from(byte)).wrapping_mul(1099511628211);
    let mut blocks = include_str!("fixtures/opengl_wide_bitmap_readback.txt").lines();
    let mut hash = 0;
    for code in 0..=65535 {
        if code % 256 == 0 { hash = 14695981039346656037u64; }
        let input = format!("case bitmap\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glMatrixMode 0x1701\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\ngl glColor4ub 255 255 255 255\ngl glDisable 0xbd0\nwglx fontbmp w {code} 1 100\nglr glIsList b i 100\ngl glClear 0x4000\ngl glRasterPos2i 2 4\ngl glCallList 100\nglget f 0xb07 4\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr\ngl glClear 0x4000\ngl glRasterPos2i 8 5\ngl glCallList 100\nglget f 0xb07 4\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr\nend\n");
        let output = kikizake::model::run_case(&kikizake::case::parse_cases(&input)[0]).unwrap();
        let [ctx, result, defined, poses @ ..] = output.as_slice() else { panic!("missing bitmap result"); };
        assert_eq!(ctx, "glctx ok 1");
        assert_eq!(result, "wglx fontbmp 1 0");
        assert_eq!(defined, if code == 65535 { "ret 0" } else { "ret 1" });
        hash = [1, 0, 0, 0, 0, u8::from(code != 65535)].into_iter().fold(hash, fnv);
        assert_eq!(poses.len(), 6);
        for [position, pixels, error] in poses.as_chunks::<3>().0 {
            let position: Vec<_> = position.strip_prefix("get b07 = ").unwrap().split_whitespace()
                .map(|word| u32::from_str_radix(word, 16).unwrap()).collect();
            assert_eq!(position.len(), 4);
            hash = position.into_iter().flat_map(u32::to_le_bytes).fold(hash, fnv);
            let pixels = pixels.strip_prefix("read ").unwrap();
            assert_eq!(pixels.len(), 2048);
            hash = pixels.as_bytes().chunks_exact(2)
                .map(|byte| u8::from_str_radix(std::str::from_utf8(byte).unwrap(), 16).unwrap())
                .fold(hash, fnv);
            assert_eq!(error, "glerr 0");
            hash = [0; 4].into_iter().fold(hash, fnv);
        }
        if code % 256 == 255 {
            let measured = u64::from_str_radix(blocks.next().unwrap(), 16).unwrap();
            assert_eq!(hash, measured, "native bitmap block up to U+{code:04X}");
        }
    }
    assert!(blocks.next().is_none());
}

#[test]
fn wgl_bitmap_range_results_match_native_error_and_list_state() {
    use std::fmt::Write;
    let fixtures = include_str!("fixtures/opengl_bitmap_ranges.txt");
    assert_eq!(fixtures.lines().count(), 408);
    for fixture in fixtures.lines() {
        let fields: Vec<_> = fixture.split_whitespace().collect();
        let [wide, first, count, pending, ok, error, list_count, gl_error] = fields.as_slice() else {
            panic!("invalid bitmap range fixture {fixture}");
        };
        let list_count: usize = list_count.parse().unwrap();
        let encoding = if *wide == "1" { "w" } else { "a" };
        let mut input = String::from("case range\nglctx 32 choose 0x38 0 32 0 0 32 8\n");
        if *pending == "1" { input.push_str("gl glEnable 0xffff\n"); }
        writeln!(input, "wglx fontbmp {encoding} 0x{first} {count} 100").unwrap();
        for name in 100..164 { writeln!(input, "glr glIsList b i {name}").unwrap(); }
        input.push_str("glerr\nend\n");
        let output = kikizake::model::run_case(&kikizake::case::parse_cases(&input)[0]).unwrap();
        assert_eq!(output[1], format!("wglx fontbmp {ok} {error}"), "{fixture}");
        assert_eq!(output.len(), 67);
        for (index, line) in output[2..66].iter().enumerate() {
            assert_eq!(line, if index < list_count { "ret 1" } else { "ret 0" }, "{fixture}, list {index}");
        }
        assert_eq!(output[66], format!("glerr {gl_error}"), "{fixture}");
    }
}

#[test]
fn wgl_outline_spaces_apply_state_only_when_called() {
    for encoding in ["a", "w"] {
        for code in [32, 160] {
            for format in [0, 1] {
                let input = format!("case space\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glNormal3f 1 0 0\ngl glFrontFace 0x900\nwglx fontoutline {encoding} {code} 1 100 {format}\nglget f 0xb02 3\nglget i 0xb46 1\nglr glIsList b i 100\ngl glCallList 100\nglget f 0xb02 3\nglget i 0xb46 1\nglget f 0xba6 16\nglerr\nend\n");
                let cases = kikizake::case::parse_cases(&input);
                assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(), [
                    "glctx ok 1", "wglx fontoutline 1 0",
                    "glyph 0.00048828125 0.00048828125 0 0 0.248535156 0",
                    "get b02 = 3f800000 00000000 00000000", "get b46 = 2304", "ret 1",
                    "get b02 = 00000000 00000000 3f800000", "get b46 = 2305",
                    "get ba6 = 3f800000 00000000 00000000 00000000 00000000 3f800000 00000000 00000000 00000000 00000000 3f800000 00000000 3e7e8000 00000000 00000000 3f800000",
                    "glerr 0",
                ]);
            }
        }
    }
}

#[test]
fn wgl_outline_lists_draw_native_lines_and_faces() {
    let mut masks = include_str!("fixtures/opengl_outline_glyph_pixels.txt").lines();
    for format in [0, 1] {
        for code in [65, 66, 67, 68, 69, 70] {
            let mut expected = String::from("read ");
            for pixel in masks.next().unwrap().bytes() {
                expected.push_str(if pixel == b'#' { "ffffffff" } else { "000000ff" });
            }
            for encoding in ["a", "w"] {
                let input = format!("case outline\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glTranslatef -0.75 -0.75 0\ngl glScalef 2 2 1\nwglx fontoutline {encoding} {code} 1 100 {format}\ngl glCallList 100\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr\nend\n");
                let cases = kikizake::case::parse_cases(&input);
                let output = kikizake::model::run_case(&cases[0]).unwrap();
                assert_eq!(output[3], expected, "{encoding} format {format} code {code}");
                assert_eq!(output[4], "glerr 0");
            }
        }
    }
    assert!(masks.next().is_none());
}

// The older geometry recordings printed metrics with a different decimal tie
// rule. Compare their exact float values and check runner text in the batch fixtures.
fn outline_metric_bits(line: &str) -> [u32; 6] {
    let mut fields = line.strip_prefix("glyph ").unwrap().split_whitespace();
    let bits = std::array::from_fn(|_| fields.next().unwrap().parse::<f32>().unwrap().to_bits());
    assert!(fields.next().is_none(), "{line}");
    bits
}

#[test]
fn wgl_outline_feedback_matches_the_native_vertices() {
    for fixture in include_str!("fixtures/opengl_outline_feedback.txt").lines() {
        let (parameters, measured) = fixture.split_once(" | ").unwrap();
        let (metrics, expected) = measured.split_once(" | ").unwrap();
        let parameters: Vec<_> = parameters.split_whitespace().collect();
        let [code, format, size, words, written] = parameters.as_slice() else {
            panic!("invalid fixture header {parameters:?}");
        };
        let input = format!("case outline-feedback
glctx 32 choose 0x38 0 32 0 0 32 8
gl glViewport 0 0 {size} {size}
wglx fontoutline a {code} 1 100 {format}
glp glFeedbackBuffer ii 1024 0x600 obuf
glr glRenderMode i i 0x1c01
gl glCallList 100
glr glRenderMode i i 0x1c00
globuf f {words}
glerr
end
");
        let cases = kikizake::case::parse_cases(&input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        assert_eq!(output[1], "wglx fontoutline 1 0");
        assert_eq!(outline_metric_bits(&output[2]), outline_metric_bits(metrics), "glyph {code}");
        assert_eq!(&output[3..], [
            "ret 0".into(), format!("ret {written}"), expected.into(), "glerr 0".into(),
        ], "glyph {code} format {format} viewport {size}");
    }
}

#[test]
fn wgl_byte_range_outlines_match_native_drawing_and_feedback() {
    // Each row comes from identical native x86 and x64 captures. The feedback digest
    // covers the first 1024 words, including when the runner's buffer overflows.
    fn checksum(bytes: impl IntoIterator<Item = u8>) -> u32 {
        bytes.into_iter().fold(2166136261u32, |hash, byte| {
            (hash ^ u32::from(byte)).wrapping_mul(16777619)
        })
    }

    let mut failures = Vec::new();
    let fixtures: Vec<_> = include_str!("fixtures/opengl_outline_byte_range.txt").lines().collect();
    assert_eq!(fixtures.len(), 2 * 256 * 2);
    for (index, fixture) in fixtures.into_iter().enumerate() {
        let (values, expected_metrics) = fixture.split_once(" | ").unwrap();
        let mut values = values.split_whitespace();
        let encoding = values.next().unwrap();
        let code: u32 = values.next().unwrap().parse().unwrap();
        let format = values.next().unwrap();
        assert_eq!(encoding, if index < 512 { "a" } else { "w" });
        assert_eq!(usize::try_from(code).unwrap(), index / 2 % 256);
        assert_eq!(format.parse::<usize>().unwrap(), index % 2);
        let pixels = u32::from_str_radix(values.next().unwrap(), 16).unwrap();
        let start = |code: u32| {
            format!("case outline\nglctx 32 choose 0x38 0 32 0 0 32 8\nwglx fontoutline {encoding} {code:#x} 1 100 {format}\n")
        };
        let offsets: &[u32] = if encoding == "a" {
            &[0, 0x100, 0x10000, 0x80000000, 0xffffff00]
        } else {
            &[0, 0x10000, 0x80000000]
        };
        for offset in offsets {
            let alias = code | offset;
            let input = format!("{}gl glTranslatef -0.75 -0.75 0\ngl glScalef 2 2 1\ngl glCallList 100\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr\nend\n", start(alias));
            let rendered = kikizake::model::run_case(&kikizake::case::parse_cases(&input)[0]).unwrap();
            assert_eq!(&rendered[..2], ["glctx ok 1", "wglx fontoutline 1 0"]);
            assert_eq!(outline_metric_bits(&rendered[2]), outline_metric_bits(expected_metrics),
                "{encoding} {alias:#x} {format}");
            assert_eq!(rendered[4], "glerr 0");
            let view = rendered[3].strip_prefix("read ").unwrap();
            assert_eq!(view.len(), 2048);
            let readback = view.as_bytes().chunks_exact(2)
                .map(|byte| u8::from_str_radix(std::str::from_utf8(byte).unwrap(), 16).unwrap());
            if checksum(readback) != pixels {
                failures.push(format!("{encoding} {alias:#x} {format} pixels"));
            }
        }

        let start = start(code);
        for (size, value) in zip_eq([4096, 8192, 16384], values) {
            let (length, digest) = value.split_once(':').unwrap();
            let length: usize = length.parse().unwrap();
            let digest = u32::from_str_radix(digest, 16).unwrap();
            let prefix = length.clamp(1, 1024);
            let input = format!("{start}gl glViewport 0 0 {size} {size}\ngl glScalef 0.5 0.5 1\nglp glFeedbackBuffer ii 1024 0x600 obuf\nglr glRenderMode i i 0x1c01\ngl glCallList 100\nglr glRenderMode i i 0x1c00\nglobuf u {prefix}\nglerr\nend\n");
            let output = kikizake::model::run_case(&kikizake::case::parse_cases(&input)[0]).unwrap();
            let expected_return = if length > 1024 { "ret -1".into() } else { format!("ret {length}") };
            let words = output[5].split_whitespace().skip(1).take(length)
                .flat_map(|value| value.parse::<u32>().unwrap().to_le_bytes());
            if output[4] != expected_return || checksum(words) != digest || output[6] != "glerr 0" {
                failures.push(format!("{encoding} {code} {format} feedback {size}"));
            }
        }
    }
    assert!(failures.is_empty(), "{} differences: {:?}", failures.len(), &failures[..failures.len().min(70)]);
}

#[test]
fn wgl_ansi_outline_wrapped_batches_fill_consecutive_lists() {
    let run = |calls: &str| {
        let input = format!("case wrap\nglctx 32 choose 0x38 0 32 0 0 32 8\n{calls}\nglr glIsList b i 99\nglr glIsList b i 100\nglr glIsList b i 101\nglr glIsList b i 102\nglr glIsList b i 103\nglerr\nend\n");
        kikizake::model::run_case(&kikizake::case::parse_cases(&input)[0]).unwrap()
    };
    for format in [0, 1] {
        let singles = run(&format!("wglx fontoutline a 254 1 100 {format}\nwglx fontoutline a 255 1 101 {format}\nwglx fontoutline a 0 1 102 {format}"));
        for first in ["254", "0xfffffffe"] {
            let batch = run(&format!("wglx fontoutline a {first} 3 100 {format}"));
            let glyphs = |v: &[String]| v.iter().filter(|line| line.starts_with("glyph ")).cloned().collect::<Vec<_>>();
            assert_eq!(batch[1], "wglx fontoutline 1 0");
            assert_eq!(glyphs(&batch), glyphs(&singles));
            assert_eq!(&batch[5..], ["ret 0", "ret 1", "ret 1", "ret 1", "ret 0", "glerr 0"]);
        }
    }
}

#[test]
fn wgl_wide_outline_metrics_round_decimal_ties_away() {
    let input = "case metrics\nglctx 32 choose 0x38 0 32 0 0 32 8\nwglx fontoutline w 0x2500 1 100 0\nwglx fontoutline w 0x3042 1 101 1\nglerr\nend\n";
    let cases = kikizake::case::parse_cases(input);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(output, [
        "glctx ok 1", "wglx fontoutline 1 0",
        "glyph 0.653808594 0.0766601563 -0.0102539063 0.310058594 0.634277344 0",
        "wglx fontoutline 1 0", "glyph 0.447753906 0.559570313 0.111816406 0.559570313 0.671386719 0",
        "glerr 0",
    ]);
}

#[test]
fn wgl_wide_outline_code_units_match_native_feedback() {
    fn fnv(hash: u64, byte: u8) -> u64 { (hash ^ u64::from(byte)).wrapping_mul(1099511628211) }
    const OFFSET: u64 = 14695981039346656037;
    let mut fixture = include_str!("fixtures/opengl_wide_outline_feedback.txt").lines();
    let default: Vec<i32> = fixture.next().unwrap().split_whitespace().map(|v| v.parse().unwrap()).collect();
    let mut counts = vec![<[i32; 2]>::try_from(default).unwrap(); 65536];
    for row in fixture.by_ref().take_while(|row| !row.is_empty()) {
        let values: Vec<_> = row.split_whitespace().collect();
        let [code, lines, faces] = values.as_slice() else { panic!("invalid wide outline fixture {row}"); };
        counts[usize::from_str_radix(code, 16).unwrap()] = [lines.parse().unwrap(), faces.parse().unwrap()];
    }

    let mut block = 0;
    for (code, formats) in counts.into_iter().enumerate() {
        if code % 256 == 0 { block = OFFSET; }
        for (format, expected) in formats.into_iter().enumerate() {
            let words = usize::try_from(expected).unwrap_or(1024);
            let prefix = words.max(1);
            let input = format!("case outline\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glViewport 0 0 4096 4096\ngl glScalef 0.5 0.5 1\nwglx fontoutline w {code} 1 100 {format}\nglp glFeedbackBuffer ii 1024 0x600 obuf\nglr glRenderMode i i 0x1c01\ngl glCallList 100\nglr glRenderMode i i 0x1c00\nglobuf u {prefix}\nglerr\nend\n");
            let output = kikizake::model::run_case(&kikizake::case::parse_cases(&input)[0]).unwrap();
            let [ctx, result, metrics, start, written, contents, error] = output.as_slice() else {
                panic!("missing wide outline output for U+{code:04X}, format {format}");
            };
            assert_eq!(ctx, "glctx ok 1");
            assert_eq!(result, "wglx fontoutline 1 0");
            assert_eq!(start, "ret 0");
            assert_eq!(written, &format!("ret {expected}"), "U+{code:04X} format {format}");
            assert_eq!(error, "glerr 0");
            let metrics: Vec<_> = metrics.strip_prefix("glyph ").unwrap().split_whitespace().collect();
            assert_eq!(metrics.len(), 6);
            let contents: Vec<_> = contents.strip_prefix("obuf ").unwrap().split_whitespace().collect();
            assert_eq!(contents.len(), prefix);
            let glyph = metrics.into_iter().flat_map(|value| value.parse::<f32>().unwrap().to_bits().to_le_bytes());
            let feedback = contents.into_iter().take(words).flat_map(|word| word.parse::<u32>().unwrap().to_le_bytes());
            let observed = glyph.chain(feedback).fold(OFFSET, fnv);
            block = expected.to_le_bytes().into_iter().chain(observed.to_le_bytes()).fold(block, fnv);
        }
        if code % 256 == 255 {
            let expected = u64::from_str_radix(fixture.next().unwrap(), 16).unwrap();
            assert_eq!(block, expected, "native outline block up to U+{code:04X}");
        }
    }
    assert!(fixture.next().is_none());
}

#[test]
fn wgl_font_modes_match_native_results() {
    let fixtures = include_str!("fixtures/opengl_font_modes.txt");
    assert_eq!(fixtures.lines().count(), 72);
    for row in fixtures.lines() {
        let (inputs, expected) = row.split_once(" | ").unwrap();
        let inputs: Vec<_> = inputs.split_whitespace().collect();
        let [mode, api, wide, base, pending] = inputs.as_slice() else { panic!("invalid inputs {row}"); };
        let expected: Vec<_> = expected.split_whitespace().collect();
        let [ok, last_error, gl_error, written, defined, next, ink, x, y, z, w, buffer @ ..] = expected.as_slice() else {
            panic!("invalid output {row}");
        };
        let encoding = if *wide == "1" { "w" } else { "a" };
        let mut input = String::from("case font-mode\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glRasterPos2f -0.5 -0.5\n");
        if *pending == "1" { input.push_str("gl glEnable 0xffff\n"); }
        input.push_str(match *mode {
            "0" => "glr glRenderMode i i 0x1c00\n",
            "1" => "glp glFeedbackBuffer ii 64 0x600 obuf\nglr glRenderMode i i 0x1c01\n",
            "2" => "glp glSelectBuffer i 64 obuf\nglr glRenderMode i i 0x1c02\ngl glInitNames\ngl glPushName 42\n",
            _ => panic!("invalid mode {mode}"),
        });
        let (name, format) = match *api {
            "0" => ("fontbmp", ""),
            "1" => ("fontoutline", " 0"),
            "2" => ("fontoutline", " 1"),
            _ => panic!("invalid font API {api}"),
        };
        let base: u32 = base.parse().unwrap();
        input.push_str(&format!("wglx {name} {encoding} 65 2 {base}{format}\nglerr\nglget f 0xb07 4\nglr glRenderMode i i 0x1c00\nglr glIsList b i {base}\nglr glIsList b i {}\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr\n", base + 1));
        if !buffer.is_empty() { input.push_str(&format!("globuf u {}\n", buffer.len())); }
        input.push_str("end\n");
        let output = kikizake::model::run_case(&kikizake::case::parse_cases(&input)[0]).unwrap();
        let glyphs = output.iter().filter(|s| s.starts_with("glyph ")).count();
        assert_eq!(glyphs, if name == "fontoutline" && *ok == "1" { 2 } else { 0 }, "{row}");
        let output: Vec<_> = output.iter().filter(|s| !s.starts_with("glyph ")).map(String::as_str).collect();
        assert_eq!(&output[..8], [
            "glctx ok 1".to_string(), "ret 0".into(), format!("wglx {name} {ok} {last_error}"),
            format!("glerr {gl_error}"), format!("get b07 = {x} {y} {z} {w}"),
            format!("ret {written}"), format!("ret {defined}"), format!("ret {next}"),
        ], "{row}");
        let pixels = output[8].strip_prefix("read ").unwrap();
        assert_eq!(pixels.len(), 2048);
        let colored = pixels.as_bytes().chunks_exact(8).filter(|pixel| pixel[..2] != *b"00").count();
        assert_eq!(colored, ink.parse::<usize>().unwrap(), "{row}");
        assert_eq!(output[9], "glerr 0", "{row}");
        if buffer.is_empty() {
            assert_eq!(output.len(), 10, "{row}");
        } else {
            assert_eq!(&output[10..], [format!("obuf {}", buffer.join(" "))], "{row}");
        }
    }
}

#[test]
fn wgl_bitmap_primitives_match_native_rejection() {
    let fixtures = include_str!("fixtures/opengl_bitmap_primitives.txt");
    assert_eq!(fixtures.lines().count(), 216);
    for fixture in fixtures.lines() {
        let (input, output) = fixture.split_once(" | ").unwrap();
        let input: Vec<_> = input.split_whitespace().collect();
        let output: Vec<_> = output.split_whitespace().collect();
        let [phase, base, pending, first, count] = input.as_slice() else { panic!("invalid input {fixture}"); };
        let [result, last_error, gl_error, caller, defined, next] = output.as_slice() else { panic!("invalid output {fixture}"); };
        let mut input = String::from("case bitmap-primitive\nglctx 32 choose 0x38 0 32 0 0 32 8\n");
        if *pending == "1" { input.push_str("gl glEnable 0xffff\n"); }
        input.push_str(match *phase {
            "0" => "",
            "1" => "gl glNewList 55 0x1300\n",
            "2" => "gl glNewList 55 0x1301\n",
            _ => panic!("invalid list mode {fixture}"),
        });
        let base: u32 = base.parse().unwrap();
        input.push_str(&format!("gl glBegin 0\nwglx fontbmp w {first} {count} {base}\ngl glEnd\n"));
        if *phase != "0" { input.push_str("gl glEndList\n"); }
        input.push_str(&format!("glerr\nglr glIsList b i 55\nglr glIsList b i {base}\nglr glIsList b i {}\nend\n", base + 1));
        let cases = kikizake::case::parse_cases(&input);
        assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(), [
            "glctx ok 1".into(), format!("wglx fontbmp {result} {last_error}"), format!("glerr {gl_error}"),
            format!("ret {caller}"), format!("ret {defined}"), format!("ret {next}"),
        ], "{fixture}");
    }
}

proptest! {
    #[test]
    fn wgl_stalled_outline_stops_the_executor(
        phase in 0..3,
        wide in any::<bool>(),
        first in any::<i32>(),
        count in 0..=64,
        base in any::<i32>(),
        format in any::<i32>(),
    ) {
        let encoding = if wide { "w" } else { "a" };
        let compile = match phase {
            0 => "",
            1 => "gl glNewList 55 0x1300\n",
            _ => "gl glNewList 55 0x1301\n",
        };
        let input = format!(
            "case stalled-outline\nglctx 32 choose 0x38 0 32 0 0 32 8\n{compile}gl glBegin 0\n             wglx fontoutline {encoding} {first} {count} {base} {format}\ngl glEnd\nend\ncase later\nend\n"
        );
        let cases = kikizake::case::parse_cases(&input);
        prop_assert_eq!(kikizake::model::run("opengl", &cases), "kikizake opengl\ncase stalled-outline\n");
    }
}

#[test]
fn wgl_outline_calls_within_primitives_do_not_return() {
    // The watchdog measurements record an incomplete call for both encodings.
    for compile in ["", "gl glNewList 55 0x1300\n", "gl glNewList 55 0x1301\n"] {
        for encoding in ["a", "w"] {
            for count in [0, 1] {
                for format in [0, 1, 2] {
                    let input = format!("case outline-primitive\nglctx 32 choose 0x38 0 32 0 0 32 8\n{compile}gl glBegin 0\nwglx fontoutline {encoding} 65 {count} 100 {format}\ngl glEnd\nend\n");
                    let cases = kikizake::case::parse_cases(&input);
                    let (result, ended) = kikizake::model::run_case_ended(&cases[0]);
                    assert_eq!(ended, kikizake::model::Ended::Stalled);
                    assert!(result.unwrap().is_empty());
                }
            }
        }
    }
}

#[test]
fn wgl_malformed_outline_is_rejected_before_calling_windows() {
    let input = "case bad-outline\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glBegin 0\nwglx fontoutline w 65 1 100 invalid\nend\n";
    let cases = kikizake::case::parse_cases(input);
    assert_eq!(kikizake::model::run_case_ended(&cases[0]), (Err(kikizake::model::Fail::Bad), kikizake::model::Ended::Next));
}

#[test]
fn wgl_incomplete_outline_recordings_match_a_stalled_call() {
    let recordings = include_str!("fixtures/opengl_outline_watchdog.txt");
    assert_eq!(recordings.lines().count(), 24);
    for row in recordings.lines() {
        let (arguments, output) = row.split_once(" | ").unwrap();
        let arguments: Vec<_> = arguments.split_whitespace().collect();
        let [phase, encoding, first, count, base, format, watchdog_ms] = arguments.as_slice()
            else { panic!("invalid outline recording {row}"); };
        let caller = match (*encoding, *watchdog_ms) {
            ("w", "1500") => 55,
            ("a" | "w", "6000") => 17,
            _ => panic!("invalid watchdog probe {row}"),
        };
        assert_eq!(output, "calling", "{row}");
        let compile = match *phase {
            "0" => String::new(),
            "1" => format!("gl glNewList {caller} 0x1300\n"),
            "2" => format!("gl glNewList {caller} 0x1301\n"),
            _ => panic!("invalid primitive phase {phase}"),
        };
        let input = format!("case outline-watchdog\nglctx 32 choose 0x38 0 32 0 0 32 8\n{compile}gl glBegin 0\nwglx fontoutline {encoding} {first} {count} {base} {format}\nend\n");
        let cases = kikizake::case::parse_cases(&input);
        let (result, ended) = kikizake::model::run_case_ended(&cases[0]);
        assert_eq!(ended, kikizake::model::Ended::Stalled, "{row}");
        assert!(result.unwrap().is_empty(), "{row}");
    }
}

#[test]
fn wgl_font_compiler_names_match_native_state() {
    let fixtures = include_str!("fixtures/opengl_font_compiles.txt");
    assert_eq!(fixtures.lines().count(), 192);
    for row in fixtures.lines() {
        let (inputs, expected) = row.split_once(" | ").unwrap();
        let inputs: Vec<_> = inputs.split_whitespace().collect();
        let expected: Vec<_> = expected.split_whitespace().collect();
        let [mode, api, wide, base, pending, count] = inputs.as_slice() else { panic!("invalid input {row}"); };
        let [ok, last_error, gl_error, index, list_base, raster, matrix, names, close_error, replay_base,
             replay_raster, replay_matrix, replay_error] = expected.as_slice() else { panic!("invalid output {row}"); };
        let (name, format) = match *api {
            "0" => ("fontbmp", ""),
            "1" => ("fontoutline", " 0"),
            "2" => ("fontoutline", " 1"),
            _ => panic!("invalid font API {row}"),
        };
        let base: u32 = base.parse().unwrap();
        let encoding = if *wide == "1" { "w" } else { "a" };
        let mode = if *mode == "0" { "0x1300" } else { "0x1301" };
        let mut input = String::from("case font-compiling\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glRasterPos2f -0.5 -0.5\ngl glListBase 3\n");
        if *pending == "1" { input.push_str("gl glEnable 0xffff\n"); }
        input.push_str(&format!("gl glNewList 55 {mode}\ngl glListBase 222\nwglx {name} {encoding} 65 {count} {base}{format}\nglerr\nglget i 0xb33 1\nglget i 0xb32 1\nglget f 0xb07 4\nglget f 0xba6 16\n"));
        if *index != "0" { input.push_str("gl glEndList\n"); }
        input.push_str(&format!("glr glIsList b i 55\nglr glIsList b i {base}\nglr glIsList b i {}\nglerr\n", base + 1));
        input.push_str("gl glLoadIdentity\ngl glRasterPos2f -0.5 -0.5\ngl glListBase 3\ngl glCallList 55\nglget i 0xb32 1\nglget f 0xb07 4\nglget f 0xba6 16\nglerr\nend\n");
        let output = kikizake::model::run_case(&kikizake::case::parse_cases(&input)[0]).unwrap();
        assert_eq!(&output[..5], [
            "glctx ok 1".into(), format!("wglx {name} {ok} {last_error}"), format!("glerr {gl_error}"),
            format!("get b33 = {index}"), format!("get b32 = {list_base}"),
        ], "{row}");
        let lane = |line: &str, prefix: &str, lane: usize| {
            line.strip_prefix(prefix).unwrap().split_whitespace().nth(lane).unwrap().to_string()
        };
        assert_eq!(lane(&output[5], "get b07 = ", 0), *raster, "{row}");
        assert_eq!(lane(&output[6], "get ba6 = ", 12), *matrix, "{row}");
        assert_eq!(names.len(), 3);
        for (line, defined) in zip_eq(&output[7..10], names.chars()) {
            assert_eq!(line, &format!("ret {defined}"), "{row}");
        }
        assert_eq!(output[10], format!("glerr {close_error}"), "{row}");
        assert_eq!(output[11], format!("get b32 = {replay_base}"), "{row}");
        assert_eq!(lane(&output[12], "get b07 = ", 0), *replay_raster, "{row}");
        assert_eq!(lane(&output[13], "get ba6 = ", 12), *replay_matrix, "{row}");
        assert_eq!(&output[14..], [format!("glerr {replay_error}")], "{row}");
    }
}

#[test]
fn wgl_large_list_names_match_native_state_before_release() {
    use kikizake::model::{Api, Fail, opengl::Gl};
    let fixtures = include_str!("fixtures/opengl_large_list_state.txt");
    assert_eq!(fixtures.lines().count(), 17);
    for row in fixtures.lines() {
        let sections: Vec<Vec<_>> = row.split(" | ").map(|part| part.split_whitespace().collect()).collect();
        let [args, returned, state] = sections.as_slice() else { panic!("invalid recording {row}"); };
        let [kind, base, action, exit] = args.as_slice() else { panic!("invalid arguments {row}"); };
        let ["returned", ok, error] = returned.as_slice() else { panic!("invalid WGL result {row}"); };
        let ["state", gl_error, defined, next, call_error, raster, translation] = state.as_slice() else {
            panic!("invalid list state {row}");
        };
        let base = if let Some(hex) = base.strip_prefix("0x") {
            u32::from_str_radix(hex, 16).unwrap()
        } else {
            base.parse().unwrap()
        };
        let following = base.wrapping_add(1);
        let (create, prefix) = match *kind {
            "0" => (format!("wglx fontbmp a 32 1 {base}"), 2),
            "1" => (format!("wglx fontoutline w 32 1 {base} 0"), 3),
            "2" => (format!("gl glNewList {base} 0x1300\ngl glEndList"), 1),
            _ => panic!("invalid operation {row}"),
        };
        let input = format!("case upper-list\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glRasterPos2f -0.5 -0.5\n{create}\nglerr\nglr glIsList b i {base}\nglr glIsList b i {following}\ngl glCallList {base}\nglget f 0xb07 4\nglget f 0xba6 16\nglerr\nend\n");
        let mut model = Gl::default();
        let mut output = Vec::new();
        for op in &kikizake::case::parse_cases(&input)[0].ops {
            assert!(model.op(op, &mut output).unwrap(), "{row}");
        }
        assert_eq!(output[0], "glctx ok 1");
        match *kind {
            "0" => assert_eq!(output[1], format!("wglx fontbmp {ok} {error}"), "{row}"),
            "1" => {
                assert_eq!(output[1], format!("wglx fontoutline {ok} {error}"), "{row}");
                assert!(output[2].starts_with("glyph "), "{row}");
            }
            _ => {}
        }
        let rest = &output[prefix..];
        assert_eq!(rest.len(), 6, "{row}");
        assert_eq!(&rest[..3], [format!("glerr {gl_error}"), format!("ret {defined}"), format!("ret {next}")], "{row}");
        assert_eq!(rest[3].strip_prefix("get b07 = ").unwrap().split_whitespace().next(), Some(*raster), "{row}");
        assert_eq!(rest[4].strip_prefix("get ba6 = ").unwrap().split_whitespace().nth(12), Some(*translation), "{row}");
        assert_eq!(rest[5], format!("glerr {call_error}"), "{row}");
        let observed_exit = match *exit {
            "0" => Ok(()),
            "-1073741819" => Err(Fail::Crash),
            _ => panic!("invalid process status {row}"),
        };
        let deletion = match *action {
            "release" => None,
            "delete" => Some("gl glDeleteLists 0xffffffff 1"),
            "adjacent-1" => Some("gl glDeleteLists 0xfffffffe 1"),
            "adjacent-2" => Some("gl glDeleteLists 0xfffffffe 2"),
            _ => panic!("invalid terminal operation {row}"),
        };
        if let Some(deletion) = deletion {
            let input = format!("case delete\n{deletion}\nend\n");
            let cases = kikizake::case::parse_cases(&input);
            let step = model.op(&cases[0].ops[0], &mut output);
            if *action == "adjacent-1" {
                assert_eq!(step, Ok(true), "{row}");
            } else {
                assert_eq!(step.map(|_| ()), observed_exit, "{row}");
                continue;
            }
        }
        assert_eq!(model.end(), observed_exit, "{row}");
    }
}

#[test]
fn wgl_maximum_list_name_lifetime_matches_windows() {
    use kikizake::model::Ended;
    let mut lines = include_str!("fixtures/opengl_max_list_lifetime.txt").lines().peekable();
    for _ in 0..7 {
        let header: Vec<_> = lines.next().unwrap().split_whitespace().collect();
        let ["===", name, exit] = header.as_slice() else { panic!("invalid recording header {header:?}"); };
        let (mut input, mut recorded) = (String::new(), String::new());
        while let Some(line) = lines.next_if(|line| !line.starts_with("=== ")) {
            if let Some(line) = line.strip_prefix('>') {
                input.push_str(line);
                input.push('\n');
            } else {
                let line = line.strip_prefix('<').unwrap();
                // The generic DIB format occupies a different slot on this Windows host.
                recorded.push_str(if line == "glctx ok 185" { "glctx ok 1" } else { line });
                recorded.push('\n');
            }
        }
        let cases = kikizake::case::parse_cases(&input);
        assert_eq!(kikizake::model::run("glstipple", &cases), recorded, "{name}");
        let (_, _, ended) = kikizake::model::evaluate_cases(&cases).last().unwrap();
        let expected_end = match *exit {
            "0" => Ended::Next,
            "-1073741819" => Ended::Crash,
            _ => panic!("invalid process status {exit}"),
        };
        assert_eq!(ended, expected_end, "{name}");
    }
    assert!(lines.next().is_none());
}

#[test]
fn wgl_upper_font_batches_match_windows() {
    use kikizake::model::{Api, Fail, opengl::Gl};
    let mut lines = include_str!("fixtures/opengl_upper_font_batches.txt").lines().peekable();
    let mut count = 0;
    while let Some(header) = lines.next() {
        let header: Vec<_> = header.split_whitespace().collect();
        let ["===", name, status] = header.as_slice() else { panic!("invalid recording header {header:?}"); };
        let (mut input, mut expected) = (String::new(), Vec::new());
        while let Some(line) = lines.next_if(|line| !line.starts_with("=== ")) {
            if let Some(line) = line.strip_prefix('>') {
                input.push_str(line);
                input.push('\n');
            } else {
                let line = line.strip_prefix('<').unwrap();
                expected.push(if line == "glctx ok 185" { "glctx ok 1" } else { line });
            }
        }
        let cases = kikizake::case::parse_cases(&input);
        let [case] = cases.as_slice() else { panic!("expected one case in {name}"); };
        assert_eq!(case.name.as_str(), *name);
        let mut model = Gl::default();
        let mut output = Vec::new();
        for op in &case.ops {
            assert!(model.op(op, &mut output).unwrap(), "{name}");
        }
        assert_eq!(output, expected, "{name}");
        let expected_end = match *status {
            "0" => Ok(()),
            "-1073741819" => Err(Fail::Crash),
            _ => panic!("invalid process exit {status} from {name}"),
        };
        assert_eq!(model.end(), expected_end, "{name}");
        count += 1;
    }
    assert_eq!(count, 25);
}

#[test]
fn wgl_upper_batch_keeps_the_buffered_crash_prefix() {
    let recording = include_str!("fixtures/opengl_upper_batch_prefix.txt");
    let (input, stdout) = recording.split_once("--- stdout ---").unwrap();
    let cases = kikizake::case::parse_cases(input);
    assert_eq!(cases.len(), 1);
    let modeled = kikizake::model::run("wgl_names", &cases);
    assert_eq!(modeled.lines().collect::<Vec<_>>(), stdout.trim_start_matches(['\r', '\n']).lines().collect::<Vec<_>>());
    let (_, _, ended) = kikizake::model::evaluate_cases(&cases).last().unwrap();
    assert_eq!(ended, kikizake::model::Ended::Crash);
}

#[test]
fn wgl_font_validation_preserves_lists_near_the_maximum() {
    let fixtures = include_str!("fixtures/opengl_upper_font_validation.txt");
    assert_eq!(fixtures.lines().count(), 24);
    for row in fixtures.lines() {
        let fields: Vec<_> = row.split(" | ").collect();
        let [pending, command, readback @ ..] = fields.as_slice() else { panic!("invalid fixture {row}"); };
        assert_eq!(readback.len(), 6, "{row}");
        let enable = match *pending {
            "0" => "",
            "1" => "gl glEnable 0xffff\n",
            _ => panic!("invalid error state {row}"),
        };
        let input = format!("case validation\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glNewList 0xfffffffe 0x1300\ngl glListBase 73\ngl glEndList\n{enable}{command}\nglerr\nglr glIsList b i 0xfffffffe\nglr glIsList b i 0xffffffff\ngl glCallList 0xfffffffe\nglget i 0xb32 1\nglrelease\nend\n");
        let output = kikizake::model::run_case(&kikizake::case::parse_cases(&input)[0]).unwrap();
        assert_eq!(output[0], "glctx ok 1");
        assert_eq!(&output[1..], readback, "{row}");
    }
}

proptest! {
    #[test]
    fn wgl_font_batches_replace_only_the_requested_lists(
        base in 2u32..4096, length in 1u32..=64, selector in any::<u16>(),
        wide in any::<bool>(), outline in any::<bool>(), filled in any::<bool>(),
        bits in prop::sample::select(vec![4, 8, 16, 24, 32]),
        color_index in any::<bool>(), want_alpha in any::<bool>(),
    ) {
        use std::fmt::Write;
        let encoding = if wide { "w" } else { "a" };
        let count = length;
        let code_units = match (wide, outline) {
            (true, true) => 65536,
            (true, false) => 65535,
            (false, _) => 256,
        };
        let first = u32::from(selector) % (code_units + 1 - count);
        let end = base + count;
        let ty = u8::from(color_index);
        let alpha = if bits == 32 && !color_index && want_alpha { 8 } else { 0 };
        let mut input = format!("case replace\nglchoose {bits} 0x38 {ty} {bits} {alpha} 0 32 8\nglctx {bits} choose 0x38 {ty} {bits} {alpha} 0 32 8\n");
        // A neighboring list changes the list base when called. The overwritten
        // list had the same observable effect, which its replacement must erase.
        for name in [base - 1, base, end] {
            writeln!(input, "gl glNewList {name} 0x1300\ngl glListBase {name}\ngl glEndList").unwrap();
        }
        if outline {
            writeln!(input, "wglx fontoutline {encoding} {first} {count} {base} {}", u8::from(filled)).unwrap();
        } else {
            writeln!(input, "wglx fontbmp {encoding} {first} {count} {base}").unwrap();
        }
        for name in base..end {
            writeln!(input, "glr glIsList b i {name}").unwrap();
        }
        writeln!(input, "gl glCallList {base}\nglget i 0xb32 1\ngl glDeleteLists {base} {count}").unwrap();
        for name in base..end {
            writeln!(input, "glr glIsList b i {name}").unwrap();
        }
        for name in [base - 1, end] {
            writeln!(input, "gl glCallList {name}\nglget i 0xb32 1").unwrap();
        }
        input.push_str("glerr\nend\n");
        let cases = kikizake::case::parse_cases(&input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        let mut actual = output.iter().map(String::as_str).filter(|s| !s.starts_with("glyph "));
        let chosen = actual.next().and_then(|line| line.strip_prefix("glchoose ")).expect("missing chosen format");
        let context = format!("glctx ok {chosen}");
        prop_assert_eq!(actual.next(), Some(context.as_str()));
        prop_assert_eq!(actual.next(), Some(if outline { "wglx fontoutline 1 0" } else { "wglx fontbmp 1 0" }));
        for _ in base..end { prop_assert_eq!(actual.next(), Some("ret 1")); }
        prop_assert_eq!(actual.next(), Some("get b32 = 0"));
        for _ in base..end { prop_assert_eq!(actual.next(), Some("ret 0")); }
        for name in [base - 1, end] {
            let expected = format!("get b32 = {name}");
            prop_assert_eq!(actual.next(), Some(expected.as_str()));
        }
        prop_assert_eq!(actual.next(), Some("glerr 0"));
        prop_assert_eq!(actual.next(), None);
    }
}

proptest! {
    #[test]
    fn debug_entry_preserves_pending_gl_errors(a in any::<i32>(), b in any::<i32>()) {
        let input = format!("case debug\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glEnable -1\nglr glDebugEntry i ii {a} {b}\nglerr\ngl glBegin 0\nglr glDebugEntry i ii {b} {a}\ngl glEnd\nglerr\nend\n");
        let cases = kikizake::case::parse_cases(&input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        prop_assert_eq!(output, ["glctx ok 1", "ret 0", "glerr 500", "ret 0", "glerr 0"]);
    }
}

#[test]
fn wgl_format_exports_cover_every_generic_dib_descriptor() {
    use std::fmt::Write;
    for recording in [include_str!("../golden/opengl-32/stdout.txt"), include_str!("../golden/opengl-64/stdout.txt")] {
        let descriptors: Vec<_> = recording.lines().skip_while(|line| *line != "glpf 32 n 36")
            .skip(1).take_while(|line| line.starts_with("pf ")).collect();
        assert_eq!(descriptors.len(), 36);
        for descriptor in &descriptors {
            let fields: Vec<_> = descriptor.split_whitespace().collect();
            let index = fields[1].parse::<usize>().unwrap();
            let flags = u32::from_str_radix(fields[2], 16).unwrap();
            if flags & 8 == 0 { continue; } // PFD_DRAW_TO_BITMAP
            let mut input = format!("case descriptors\nglctx {} {index}\n", fields[4]);
            let mut expected = vec![format!("glctx ok {index}")];
            for (i, description) in descriptors.iter().enumerate() {
                let requested = i + 1;
                writeln!(input, "wglx descpf {requested}\nwglx setpf {requested}\nwglx getpf").unwrap();
                expected.extend([String::from("wglx descpf 36"), description.to_string(),
                    String::from(if requested == index { "wglx setpf 1 0" } else { "wglx setpf 0 2000" }),
                    format!("wglx getpf {index}")]);
            }
            input.push_str("glerr\nend\n");
            expected.push(String::from("glerr 0"));
            let cases = kikizake::case::parse_cases(&input);
            assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(), expected);
        }
    }
}

#[test]
fn pixel_format_requests_use_windows_field_widths_at_every_entry_point() {
    for request in ["0x38 0 32 0 0 32 8", "070 256 288 -256 512 040 264",
                    "+0x38 -256 -224 256 0x100 0x120 -248"] {
        let input = format!("case pfd\nglchoose 32 {request}\nglctx 32 choose {request}\nwglx choose {request}\nend\n");
        let cases = kikizake::case::parse_cases(&input);
        assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(),
            ["glchoose 1", "glctx ok 1", "wglx choose 1"], "{request}");
    }
}


/// ChoosePixelFormat is the first format with the least measured weighted mismatch. The
/// enumerating values are the equivalence classes of the finite comparisons: every table color,
/// the table alpha/accumulation/depth boundaries and their neighbors, and every type kind.
#[test]
fn choose_pixel_format_is_the_first_least_mismatch() {
    use kikizake::model::opengl::{choose, formats};
    let table = formats();
    let weight = |f: &kikizake::model::opengl::Pfd, ty: u32, color: u32, alpha: u32, accum: u32, depth: u32| {
        let mut p = 0;
        if accum > 0 && f.accum < accum { p += 3; }
        if accum > 0 && f.accum > accum { p += 1; }
        if f.ty != ty { p += 2; }
        if color > 0 && f.color != color { p += 1; }
        if f.rgba[3].0 < alpha { p += 2; }
        if f.depth < depth { p += 7; } else { p += (f.depth - depth) / 16; }
        p
    };
    for flags in [0, 1, 4, 5, 8, 0xc, 0x20, 0xffff_ffff] {
        for ty in [0, 1, 2, 255] {
            for color in [0, 1, 4, 8, 16, 24, 32, 33, 255] {
                for alpha in [0, 1, 8, 9, 255] {
                    for accum in [0, 1, 15, 16, 17, 31, 32, 33, 63, 64, 65, 255] {
                        for depth in [0, 1, 15, 16, 17, 31, 32, 33, 47, 48, 49, 64, 255] {
                            let mut best = (u32::MAX, 0);
                            for (i, f) in table.iter().enumerate() {
                                if flags & PFD_DRAW_TO_WINDOW != 0 && f.flags & PFD_DRAW_TO_WINDOW == 0 {
                                    continue;
                                }
                                let p = weight(f, ty, color, alpha, accum, depth);
                                if p < best.0 {
                                    best = (p, i + 1);
                                }
                            }
                            let req = [i64::from(flags), i64::from(ty), i64::from(color), i64::from(alpha), i64::from(accum), i64::from(depth), 8];
                            assert_eq!(choose(&req), best.1, "flags {flags:x} type {ty} color {color} alpha {alpha} accum {accum} depth {depth}");
                        }
                    }
                }
            }
        }
    }
}

/// On a DIB section every pixel-format index follows the table: a format without
/// PFD_DRAW_TO_BITMAP is ERROR_INVALID_PARAMETER, one of the wrong color depth is
/// ERROR_INVALID_FUNCTION, and a good one creates a current context which release unbinds.
/// Zero and the first indices past the table are invalid parameter.
#[test]
fn dib_pixel_format_lifecycle_follows_the_format_table() {
    use kikizake::model::opengl::formats;
    let table = formats();
    for bpp in [4, 8, 16, 24, 32] {
        for index in 0..=table.len() + 2 {
            let mut input = format!("case pfd\nglctx {bpp} {index}\nglcur\n");
            let mut expected = Vec::new();
            let good = index.checked_sub(1).and_then(|i| table.get(i));
            match good {
                None => expected.push(String::from("glctx set failed 87")),
                Some(f) if f.flags & PFD_DRAW_TO_BITMAP == 0 => expected.push(String::from("glctx set failed 87")),
                Some(f) if f.color != bpp => expected.push(String::from("glctx set failed 1")),
                Some(_) => expected.push(format!("glctx ok {index}")),
            }
            if good.is_some_and(|f| f.flags & PFD_DRAW_TO_BITMAP != 0 && f.color == bpp) {
                expected.push(String::from("glcur 1 1"));
                input.push_str("glrelease\nglcur\n");
                expected.extend([String::from("glrelease 1 1"), String::from("glcur 0 0")]);
            } else {
                expected.push(String::from("glcur 0 0"));
            }
            input.push_str("end\n");
            let cases = kikizake::case::parse_cases(&input);
            assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(), expected, "bpp {bpp} index {index}");
        }
    }
}

#[test]
fn light_defaults_match_native_queries_and_write_widths() {
    use std::fmt::Write;
    let recorded: Vec<_> = include_str!("fixtures/opengl_light_defaults.txt").lines().collect();
    assert_eq!(recorded.len(), 40);
    for light in 0x4000..=0x4007 {
        let mut input = String::from("case defaults\nglctx 32 choose 0x38 0 32 0 0 32 8\n");
        for parameter in 0x1200..=0x1209 {
            for ty in ["f", "i"] {
                writeln!(input, "glq glGetLight{ty}v ii {light} {parameter} {ty} 4").unwrap();
            }
        }
        input.push_str("glerr\nend\n");
        let cases = kikizake::case::parse_cases(&input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        let offset = if light == 0x4000 { 0 } else { 20 };
        assert_eq!(&output[1..21], &recorded[offset..offset + 20]);
        assert_eq!(output[21], "glerr 0");
    }
}

#[test]
fn invalid_light_queries_preserve_output_and_prioritize_begin_errors() {
    use std::fmt::Write;
    for inside in [false, true] {
        for ty in ["i", "f"] {
            for (light, pname) in [(0x4008, 0x1200), (0x4000, 0x120a), (0x4008, 0x120a), (0x4000, 0x1200)] {
                let mut input = String::from("case invalid-light\nglctx 32 choose 0x38 0 32 0 0 32 8\n");
                if inside { input.push_str("gl glBegin 0\n"); }
                writeln!(input, "glq glGetLight{ty}v ii {light} {pname} {ty} 4").unwrap();
                if inside { input.push_str("gl glEnd\n"); }
                input.push_str("glerr\nglerr\nend\n");
                let error = if inside { "glerr 502" } else if light == 0x4000 && pname == 0x1200 {
                    "glerr 0"
                } else { "glerr 500" };
                let query = match (error == "glerr 0", ty) {
                    (true, "i") => "q 0 0 0 2147482496",
                    (true, _) => "q 0 0 0 1",
                    (false, "i") => "q 2125315823 2125315823 2125315823 2125315823",
                    (false, _) => "q -12345 -12345 -12345 -12345",
                };
                let cases = kikizake::case::parse_cases(&input);
                assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(), ["glctx ok 1", query, error, "glerr 0"]);
            }
        }
    }
}

#[test]
fn material_shininess_tracks_faces_and_the_lighting_stack() {
    let input = "case shine\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glMateriali 0x408 0x1601 20\ngl glPushAttrib 0x40\ngl glMaterialf 0x404 0x1601 2.5\ngl glMateriali 0x405 0x1601 129\nglerr\nglq glGetMaterialiv ii 0x404 0x1601 i 1\nglq glGetMaterialfv ii 0x404 0x1601 f 2\nglq glGetMaterialfv ii 0x405 0x1601 f 1\ngl glPopAttrib\nglq glGetMaterialfv ii 0x404 0x1601 f 1\nglq glGetMaterialiv ii 0x405 0x1603 i 4\nglerr\nend\n";
    let cases = kikizake::case::parse_cases(input);
    assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(), ["glctx ok 1", "glerr 501",
        "q 3", "q 2.5 -12345", "q 20", "q 20", "q 0 1 1 2125315823", "glerr 0"]);
}

#[test]
fn material_vectors_preserve_face_selection_and_round_indices() {
    let input = "case vectors\nglctx 32 choose 0x38 0 32 0 0 32 8\nglp glMaterialfv ii 0x408 0x1603 f -1.5 2.5 4.75\nglq glGetMaterialfv ii 0x404 0x1603 f 4\nglq glGetMaterialiv ii 0x405 0x1603 i 4\ngl glPushAttrib 0x40\nglp glMaterialiv ii 0x405 0x1603 i -3 4 7\nglq glGetMaterialfv ii 0x405 0x1603 f 3\ngl glPopAttrib\nglq glGetMaterialfv ii 0x405 0x1603 f 3\nglp glMaterialfv ii 0x408 0x1601 f 2.5\nglq glGetMaterialiv ii 0x405 0x1601 i 1\nglerr\nend\n";
    let cases = kikizake::case::parse_cases(input);
    assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(), ["glctx ok 1", "q -1.5 2.5 4.75 -12345",
        "q -2 3 5 2125315823", "q -3 4 7", "q -1.5 2.5 4.75", "q 3", "glerr 0"]);
}

proptest! {
    #[test]
    fn wgl_layer_palette_results_depend_on_plane(
        plane in prop_oneof![Just(0i32), any::<i32>()], start in any::<i32>(),
        count in 0u16..=256, realize in any::<i32>(),
    ) {
        let input = format!("case palette\nglctx 32 choose 0x38 0 32 0 0 32 8\nwglx getlayerpal {plane} {start} {count}\nwglx setlayerpal {plane} {start} {count}\nwglx realize {plane} {realize}\nglerr\nend\n");
        let cases = kikizake::case::parse_cases(&input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        let error = if plane == 0 { 0 } else { 87 };
        prop_assert_eq!(output, ["glctx ok 1".into(), format!("wglx getlayerpal 0 {error}"),
            format!("wglx setlayerpal 0 {error}"), format!("wglx realize 0 {error}"), "glerr 0".into()]);
    }
}

proptest! {
    #[test]
    fn single_buffer_swaps_preserve_pixels_and_gl_error(
        color in proptest::array::uniform3(any::<u8>()), mask in any::<i32>(),
    ) {
        let [r, g, b] = color.map(|v| f32::from(v) / 255.0);
        let input = format!("case swap\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glClearColor {r} {g} {b} 1\ngl glClear 0x4000\nglread 0 0 1 1 0x1908 0x1401 4\ngl glEnable -1\nwglx swap\nwglx swaplayer {mask}\nglerr\nglread 0 0 1 1 0x1908 0x1401 4\nend\n");
        let cases = kikizake::case::parse_cases(&input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        prop_assert_eq!(&output[2..5], ["wglx swap 1 0", "wglx swaplayer 1 0", "glerr 500"]);
        prop_assert_eq!(&output[1], &output[5]);
    }
}

#[test]
fn bitmap_font_creation_inside_a_primitive_preserves_existing_lists() {
    for encoding in ["a", "w"] {
        for count in [0, 1, 3] {
            let input = format!("case bmp-begin\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glNewList 100 0x1300\ngl glListBase 12\ngl glEndList\ngl glBegin 0\nwglx fontbmp {encoding} 65 {count} 100\ngl glVertex2i 0 0\ngl glEnd\nglerr\ngl glCallList 100\nglget i 0xb32 1\nglr glIsList b i 101\nglerr\nend\n");
            let cases = kikizake::case::parse_cases(&input);
            let (call, error) = if count == 0 { ("wglx fontbmp 0 87", "glerr 0") }
                else { ("wglx fontbmp 0 0", "glerr 502") };
            assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(),
                ["glctx ok 1", call, error, "get b32 = 12", "ret 0", "glerr 0"]);
        }
    }
}

#[test]
fn light_scalar_validation_preserves_the_previous_value() {
    use std::fmt::Write;
    let mut input = String::from("case scalars\nglctx 32 choose 0x38 0 32 0 0 32 8\n");
    for pname in 0x1205..=0x1209 {
        for value in ["2.5", "-1", "91", "129", "180"] {
            writeln!(input, "gl glLightf 0x4007 {pname} {value}\nglq glGetLightiv ii 0x4007 {pname} i 1\nglerr").unwrap();
        }
    }
    input.push_str("end\n");
    let cases = kikizake::case::parse_cases(&input);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(output[1..], include_str!("fixtures/opengl_light_scalars.txt").lines().collect::<Vec<_>>());
}

proptest! {
    #[test]
    fn scalar_and_vector_light_calls_share_per_light_state(
        light in 0x4000u32..=0x4007, pname in 0x1205u32..=0x1209,
        value in -2i32..=182, use_float in any::<bool>(),
    ) {
        let ty = if use_float { "f" } else { "i" };
        let run = |set: &str| {
            let input = format!("case light\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glPushAttrib 0x40\n{set}\nglerr\nglq glGetLightfv ii {light} {pname} f 1\ngl glPopAttrib\nglq glGetLightfv ii {light} {pname} f 1\nend\n");
            let cases = kikizake::case::parse_cases(&input);
            kikizake::model::run_case(&cases[0]).unwrap()
        };
        let scalar = run(&format!("gl glLight{ty} {light} {pname} {value}"));
        let vector = run(&format!("glp glLight{ty}v ii {light} {pname} {ty} {value} 93"));
        prop_assert_eq!(scalar, vector);
    }
}

#[test]
fn light_position_is_transformed_when_specified() {
    let input = "case position\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glTranslatef 3 4 5\ngl glScalef 2 3 4\nglp glLightfv ii 0x4002 0x1203 f 1 2 -1 0\nglp glLightiv ii 0x4003 0x1203 i 1 2 -1 1\ngl glLoadIdentity\nglq glGetLightfv ii 0x4002 0x1203 f 4\nglq glGetLightfv ii 0x4003 0x1203 f 4\nglerr\nend\n";
    let cases = kikizake::case::parse_cases(input);
    assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(),
        ["glctx ok 1", "q 2 6 -4 0", "q 5 10 1 1", "glerr 0"]);
}

#[test]
fn spot_direction_is_transformed_without_translation_or_normalization() {
    let input = "case dir\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glTranslatef 3 4 5\ngl glScalef 2 3 4\nglp glLightfv ii 0x4002 0x1204 f 4 6 -8\nglp glLightiv ii 0x4003 0x1204 i 1 2 -1\ngl glLoadIdentity\nglq glGetLightfv ii 0x4002 0x1204 f 4\nglq glGetLightfv ii 0x4003 0x1204 f 4\nglerr\nend\n";
    let cases = kikizake::case::parse_cases(input);
    assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(),
        ["glctx ok 1", "q 2 2 -2 -12345", "q 0.5 0.666666687 -0.25 -12345", "glerr 0"]);
}

#[test]
fn light_color_conversions_match_windows_outside_the_unit_interval() {
    let input = "case lightcolor\nglctx 32 choose 0x38 0 32 0 0 32 8\nglp glLightfv ii 0x4003 0x1201 f -0.5 0.25 1 2\nglq glGetLightfv ii 0x4003 0x1201 f 4\nglq glGetLightiv ii 0x4003 0x1201 i 4\nglp glLightiv ii 0x4003 0x1202 i -2147483648 -1 0 2147483647\nglq glGetLightfv ii 0x4003 0x1202 f 4\nglq glGetLightiv ii 0x4003 0x1202 i 4\nglerr\nend\n";
    let cases = kikizake::case::parse_cases(input);
    assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(), ["glctx ok 1", "q -0.5 0.25 1 2",
        "q -1073741248 536870624 2147482496 -2147483648",
        "q -1.0000006 -2.32830782e-10 2.32830782e-10 1.0000006",
        "q -2147483648 -1 0 -2147483648", "glerr 0"]);
}

#[test]
fn scene_light_model_preserves_per_channel_ambient_and_flags() {
    let input = "case scene\nglctx 32 choose 0x38 0 32 0 0 32 8\nglp glLightModelfv i 0xb53 f -0.5 0.1 0.3 2\nglget f 0xb53 4\ngl glPushAttrib 0x40\nglp glLightModeliv i 0xb53 i -2147483648 -1 0 2147483647\nglget f 0xb53 4\ngl glLightModelf 0xb51 -0.25\nglget i 0xb51 1\ngl glLightModeli 0xb52 -5\nglget i 0xb52 1\ngl glPopAttrib\nglget f 0xb53 4\nglget i 0xb51 1\nglget i 0xb52 1\nglerr\nend\n";
    let cases = kikizake::case::parse_cases(input);
    assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(), ["glctx ok 1",
        "get b53 = bf000000 3dccccce 3e99999a 40000000", "get b53 = bf800005 af800005 2f800005 3f800005",
        "get b51 = 1", "get b52 = 1", "get b53 = bf000000 3dccccce 3e99999a 40000000",
        "get b51 = 0", "get b52 = 0", "glerr 0"]);
}

#[test]
fn scene_ambient_channels_match_native_point_pixels() {
    for (ambient, default, tracked) in [
        ("1 0 0", "330000ff", "3f0000ff"),
        ("0 1 0", "003300ff", "007f00ff"),
        ("0 0 1", "000033ff", "0000ffff"),
        ("1 0.5 0.25", "33190cff", "3f3f3fff"),
    ] {
        for (material, pixel) in [("", default), ("gl glEnable 0xb57\ngl glColor4f 0.25 0.5 1 1\n", tracked)] {
            let input = format!("case ambient\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glDisable 0xbd0\ngl glEnable 0xb50\n{material}glp glLightModelfv i 0xb53 f {ambient} 1\ngl glBegin 0\ngl glVertex2i 0 0\ngl glEnd\nglread 7 7 2 2 0x1908 0x1401 16\nglerr\nend\n");
            let cases = kikizake::case::parse_cases(&input);
            let output = kikizake::model::run_case(&cases[0]).unwrap();
            let expected = format!("read 000000ff{pixel}000000ff000000ff");
            assert_eq!(&output[1..], [expected.as_str(), "glerr 0"], "{ambient} {material}");
        }
    }
}

#[test]
fn directional_light_colors_match_native_point_pixels() {
    for (z, pixel) in [(-1, "001900ff"), (0, "001900ff"), (1, "cc1966ff")] {
        let input = format!("case directional\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glDisable 0xbd0\ngl glEnable 0xb50\ngl glEnable 0x4003\nglp glLightModelfv i 0xb53 f 0 0 0 1\nglp glLightfv ii 0x4003 0x1200 f 0 0.5 0 1\nglp glLightfv ii 0x4003 0x1201 f 1 0 0.5 1\nglp glLightfv ii 0x4003 0x1203 f 0 0 {z} 0\ngl glBegin 0\ngl glVertex2i 0 0\ngl glEnd\nglread 7 7 2 2 0x1908 0x1401 16\nglerr\nend\n");
        let cases = kikizake::case::parse_cases(&input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        let expected = format!("read 000000ff{pixel}000000ff000000ff");
        assert_eq!(&output[1..], [expected.as_str(), "glerr 0"]);
    }
}

#[test]
fn positional_light_attenuation_matches_native_point_pixels() {
    for (z, pixels) in [(1, ["cc", "66", "66", "66"]), (2, ["cc", "66", "44", "28"])] {
        for ([c, l, q], pixel) in zip_eq([[1,0,0], [2,0,0], [1,1,0], [1,0,1]], pixels) {
            let input = format!("case positional\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glDisable 0xbd0\ngl glEnable 0xb50\ngl glEnable 0x4000\nglp glLightModelfv i 0xb53 f 0 0 0 1\nglp glLightfv ii 0x4000 0x1203 f 0 0 {z} 1\ngl glLightf 0x4000 0x1207 {c}\ngl glLightf 0x4000 0x1208 {l}\ngl glLightf 0x4000 0x1209 {q}\ngl glBegin 0\ngl glVertex2i 0 0\ngl glEnd\nglread 8 7 1 1 0x1908 0x1401 4\nglerr\nend\n");
            let cases = kikizake::case::parse_cases(&input);
            let output = kikizake::model::run_case(&cases[0]).unwrap();
            let expected = format!("read {pixel}{pixel}{pixel}ff");
            assert_eq!(&output[1..], [expected.as_str(), "glerr 0"]);
        }
    }
}

#[test]
fn spot_cutoff_and_exponent_match_native_point_pixels() {
    for w in [0, 1] {
        for (direction, pixels) in [
            ("0 0 -1", ["cc"; 6]), ("0.6 0 -0.8", ["00","00","cc","82","cc","cc"]),
            ("0 0 1", ["00","00","00","00","cc","cc"]),
        ] {
            for (i, (angle, exponent)) in [(30,0),(30,2),(60,0),(60,2),(180,0),(180,2)].into_iter().enumerate() {
                let input = format!("case spot\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glDisable 0xbd0\ngl glEnable 0xb50\ngl glEnable 0x4000\nglp glLightModelfv i 0xb53 f 0 0 0 1\nglp glLightfv ii 0x4000 0x1203 f 0 0 1 {w}\nglp glLightfv ii 0x4000 0x1204 f {direction}\ngl glLightf 0x4000 0x1206 {angle}\ngl glLightf 0x4000 0x1205 {exponent}\ngl glBegin 0\ngl glVertex2i 0 0\ngl glEnd\nglread 8 7 1 1 0x1908 0x1401 4\nglerr\nend\n");
                let cases = kikizake::case::parse_cases(&input);
                let output = kikizake::model::run_case(&cases[0]).unwrap();
                let expected = format!("read {}ff", pixels[i].repeat(3));
                assert_eq!(&output[1..], [expected.as_str(), "glerr 0"]);
            }
        }
    }
}

#[test]
fn emission_draws_with_lights_off_and_specular_is_per_face() {
    let input = "case mat\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glDisable 0xbd0\ngl glEnable 0xb50\nglp glLightModelfv i 0xb53 f 0 0 0 1\nglp glMaterialfv ii 0x404 0x1600 f 0.25 0.5 0.75 1\nglp glMaterialiv ii 0x405 0x1202 i -2147483648 -1 0 2147483647\nglq glGetMaterialfv ii 0x405 0x1202 f 4\nglq glGetMaterialiv ii 0x404 0x1600 i 4\ngl glBegin 0\ngl glVertex2i 0 0\ngl glEnd\nglread 8 7 1 1 0x1908 0x1401 4\nglerr\nend\n";
    let cases = kikizake::case::parse_cases(input);
    assert_eq!(kikizake::model::run_case(&cases[0]).unwrap(), ["glctx ok 1",
        "q -1.00000048 -2.32830755e-10 2.32830755e-10 1.00000048",
        "q 536870624 1073741248 1610611968 2147482496", "read 3f7fbfff", "glerr 0"]);
}

#[test]
fn specular_highlights_follow_light_viewer_and_shininess() {
    for (local, dir, native) in [
        (0, "0 0 1", [255, 255, 255]), (0, "0.6 0 0.8", [255, 207, 108]),
        (0, "0 0 -1", [0; 3]), (1, "0 0 1", [255, 0, 0]),
        (1, "0.6 0 0.8", [0; 3]), (1, "0 0 -1", [0; 3]),
    ] {
        for (shine, red) in zip_eq([0, 4, 16], native) {
            let input = format!("case spec\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glDisable 0xbd0\ngl glEnable 0xb50\ngl glEnable 0x4000\nglp glLightModelfv i 0xb53 f 0 0 0 1\nglp glLightfv ii 0x4000 0x1201 f 0 0 0 1\nglp glLightfv ii 0x4000 0x1203 f {dir} 0\nglp glMaterialfv ii 0x404 0x1202 f 1 0.5 0.25 1\ngl glMateriali 0x404 0x1601 {shine}\ngl glLightModeli 0xb51 {local}\ngl glBegin 0\ngl glVertex3f 0 0 0.5\ngl glEnd\nglread 8 7 1 1 0x1908 0x1401 4\nglerr\nend\n");
            let cases = kikizake::case::parse_cases(&input);
            let output = kikizake::model::run_case(&cases[0]).unwrap();
            let pixel = output[1].strip_prefix("read ").unwrap();
            for (k, expected) in [red, red / 2, red / 4, 255u8].into_iter().enumerate() {
                let channel = u8::from_str_radix(&pixel[2*k..2*k+2], 16).unwrap();
                let oblique = local == 0 && dir == "0.6 0 0.8" && shine > 0 && k < 3;
                assert!(channel.abs_diff(expected) <= u8::from(oblique), "{dir} {shine} {pixel}");
            }
            assert_eq!(output[2], "glerr 0");
        }
    }
}

#[test]
fn combined_material_update_keeps_face_selection_and_diffuse_alpha() {
    let input = "case materials\nglctx 32 choose 0x38 0 32 8 0 32 8\ngl glDisable 0xbd0\ngl glEnable 0xb50\nglp glLightModelfv i 0xb53 f 1 1 1 1\nglp glMaterialfv ii 0x408 0x1602 f 0.1 0.25 0.75 0.5\nglp glMaterialfv ii 0x405 0x1200 f 0 1 0 1\nglq glGetMaterialfv ii 0x404 0x1200 f 4\nglq glGetMaterialfv ii 0x405 0x1200 f 4\nglq glGetMaterialiv ii 0x405 0x1201 i 4\ngl glBegin 0\ngl glVertex2i 0 0\ngl glEnd\nglread 8 7 1 1 0x1908 0x1401 4\nglerr\nend\n";
    let cases = kikizake::case::parse_cases(input);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(&output[1..], ["q 0.100000001 0.25 0.75 0.5", "q 0 1 0 1",
        "q 214748256 536870624 1610611840 1073741248", "read 193fbf7f", "glerr 0"]);
}

#[test]
fn color_material_protects_only_the_tracked_face_and_property() {
    let input = "case material-switch
glctx 32 choose 0x38 0 32 8 0 32 8
gl glColor4f 0.25 0.5 0.75 1
gl glColorMaterial 0x404 0x1201
gl glEnable 0xb57
glq glGetMaterialfv ii 0x404 0x1201 f 4
glp glMaterialfv ii 0x408 0x1602 f 1 0 0 1
glq glGetMaterialfv ii 0x404 0x1201 f 4
glq glGetMaterialfv ii 0x404 0x1200 f 4
glq glGetMaterialfv ii 0x405 0x1201 f 4
gl glColorMaterial 0x405 0x1202
glq glGetMaterialfv ii 0x405 0x1202 f 4
gl glColor4f 0 1 0 1
gl glDisable 0xb57
gl glColor4f 1 1 1 1
glq glGetMaterialfv ii 0x405 0x1202 f 4
glerr
end
";
    let cases = kikizake::case::parse_cases(input);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(&output[1..], ["q 0.25 0.5 0.75 1", "q 0.25 0.5 0.75 1", "q 1 0 0 1",
        "q 1 0 0 1", "q 0.25 0.5 0.75 1", "q 0 1 0 1", "glerr 0"]);
}

#[test]
fn every_color_material_selector_protects_exactly_its_components() {
    use std::fmt::Write;
    let faces = [(FRONT, 1), (BACK, 2), (FRONT_AND_BACK, 3)];
    // Bit positions represent ambient, diffuse, specular and emission respectively.
    let modes = [(0x1200, 1), (0x1201, 2), (0x1202, 4), (0x1600, 8), (0x1602, 3)];
    for (track_face, tracked_faces) in faces {
        for (track_mode, tracked_properties) in modes {
            for (write_face, written_faces) in faces {
                for (write_mode, written_properties) in modes {
                    let mut input = String::from("case selectors\nglctx 32 choose 0x38 0 32 8 0 32 8\n");
                    for &(property, _) in &modes[..4] {
                        writeln!(input, "glp glMaterialfv ii {FRONT_AND_BACK} {property} f 0 0 0 1").unwrap();
                    }
                    writeln!(input, "gl glColor4f 1 0 0 1\ngl glColorMaterial {track_face} {track_mode}\ngl glEnable 0xb57").unwrap();
                    writeln!(input, "glp glMaterialfv ii {write_face} {write_mode} f 0 1 0 1").unwrap();
                    let mut expected = Vec::new();
                    for &(face, side) in &faces[..2] {
                        for &(property, channel) in &modes[..4] {
                            writeln!(input, "glq glGetMaterialfv ii {face} {property} f 4").unwrap();
                            expected.push(if tracked_faces & side != 0 && tracked_properties & channel != 0 {
                                "q 1 0 0 1"
                            } else if written_faces & side != 0 && written_properties & channel != 0 {
                                "q 0 1 0 1"
                            } else {
                                "q 0 0 0 1"
                            });
                        }
                    }
                    input.push_str("glerr\nend\n");
                    expected.push("glerr 0");
                    let cases = kikizake::case::parse_cases(&input);
                    let output = kikizake::model::run_case(&cases[0]).unwrap();
                    assert_eq!(&output[1..], expected, "{input}");
                }
            }
        }
    }
}

#[test]
fn two_sided_lighting_selects_material_and_reverses_back_normals() {
    let input = "case sides
glctx 32 choose 0x38 0 32 8 0 32 8
gl glDisable 0xbd0
gl glEnable 0xb50
gl glEnable 0x4000
gl glLightModeli 0xb52 1
glp glLightModelfv i 0xb53 f 0 0 0 1
glp glMaterialfv ii 0x404 0x1201 f 1 0 0 1
glp glMaterialfv ii 0x405 0x1201 f 0 1 0 0.5
gl glFrontFace 2305
gl glNormal3f 0 0 1
gl glRectf -1 -1 1 1
glread 8 8 1 1 0x1908 0x1401 4
gl glFrontFace 2304
gl glNormal3f 0 0 -1
gl glRectf -1 -1 1 1
glread 8 8 1 1 0x1908 0x1401 4
gl glFrontFace 2304
gl glNormal3f 0 0 1
gl glRectf -1 -1 1 1
glread 8 8 1 1 0x1908 0x1401 4
glerr
end
";
    let cases = kikizake::case::parse_cases(input);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(&output[1..], ["read ff0000ff", "read 00ff007f", "read 0000007f", "glerr 0"]);
}

#[test]
fn debug_entry_preserves_each_gl_error_inside_and_outside_primitives() {
    let overflow = "gl glPushMatrix\n".repeat(64);
    for (setup, error) in [("", "0"), ("gl glEnable -1\n", "500"), ("gl glLineWidth -1\n", "501"),
                           ("gl glEnd\n", "502"), (overflow.as_str(), "503"), ("gl glPopMatrix\n", "504")] {
        for inside in [false, true] {
            let (begin, end) = if inside { ("gl glBegin 0\n", "gl glEnd\n") } else { ("", "") };
            let input = format!("case debug\nglctx 32 choose 0x38 0 32 0 0 32 8\n{setup}{begin}glr glDebugEntry i ii -2147483648 2147483647\n{end}glerr\nglerr\nend\n");
            let cases = kikizake::case::parse_cases(&input);
            let output = kikizake::model::run_case(&cases[0]).unwrap();
            assert_eq!(&output[1..], ["ret 0".to_string(), format!("glerr {error}"), "glerr 0".to_string()], "{input}");
        }
    }
}

#[test]
fn bitmap_fonts_finish_an_active_list_with_the_first_glyph() {
    for encoding in ["a", "w"] {
        for (mode, immediate_x) in [(4864, "41000000"), (4865, "41700000")] {
            let input = format!("case bitmap\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glRasterPos2i 0 0\ngl glNewList 55 {mode}\ngl glListBase 12\nwglx fontbmp {encoding} 65 2 100\nglerr\nglget i 0xb33 1\nglget f 0xb07 4\ngl glEndList\nglerr\nglr glIsList b i 100\nglr glIsList b i 101\ngl glRasterPos2i 0 0\ngl glListBase 9\ngl glCallList 55\nglget i 0xb32 1\nglget f 0xb07 4\ngl glCallList 101\nglget f 0xb07 4\nglerr\nend\n");
            let cases = kikizake::case::parse_cases(&input);
            let output = kikizake::model::run_case(&cases[0]).unwrap();
            let immediate = format!("get b07 = {immediate_x} 40ffe000 3f000000 3f800000");
            assert_eq!(&output[1..], ["wglx fontbmp 1 0", "glerr 502", "get b33 = 0", &immediate,
                "glerr 502", "ret 0", "ret 1", "get b32 = 12", "get b07 = 41700000 40ffe000 3f000000 3f800000",
                "get b07 = 41b80000 40ffe000 3f000000 3f800000", "glerr 0"]);
        }
    }
}

#[test]
fn outline_failure_finishes_the_active_list_and_deletes_only_the_first_target() {
    for encoding in ["a", "w"] {
        for fmt in [0, 1] {
            for (mode, immediate) in [(4864, "00000000"), (4865, "3f18e000")] {
                let input = format!("case outline\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glNewList 100 4864\ngl glEndList\ngl glNewList 101 4864\ngl glListBase 11\ngl glEndList\ngl glEnable -1\ngl glNewList 55 {mode}\ngl glListBase 12\nwglx fontoutline {encoding} 65 2 100 {fmt}\nglerr\nglget i 0xb33 1\nglget f 0xba6 16\ngl glEndList\nglerr\nglr glIsList b i 100\nglr glIsList b i 101\ngl glLoadIdentity\ngl glCallList 55\nglget i 0xb32 1\nglget f 0xba6 16\ngl glCallList 101\nglget i 0xb32 1\nglerr\nend\n");
                let cases = kikizake::case::parse_cases(&input);
                let output = kikizake::model::run_case(&cases[0]).unwrap();
                let matrix = |x| format!("get ba6 = 3f800000 00000000 00000000 00000000 00000000 3f800000 00000000 00000000 00000000 00000000 3f800000 00000000 {x} 00000000 00000000 3f800000");
                assert_eq!(&output[1..], ["wglx fontoutline 0 8", "glerr 0", "get b33 = 0", &matrix(immediate),
                    "glerr 502", "ret 0", "ret 1", "get b32 = 12", &matrix("3f18e000"), "get b32 = 11", "glerr 0"]);
            }
        }
    }
}

#[test]
fn font_exports_handle_pending_errors_before_replacing_lists() {
    for (setup, error) in [("gl glEnable -1", "500"), ("gl glPopMatrix", "504")] {
        for encoding in ["a", "w"] {
            for (api, count, suffix, result, pending, bases) in [
                ("fontbmp", 0, "", "0 87", error, [10, 11]),
                ("fontbmp", 1, "", "0 0", "0", [10, 11]),
                ("fontbmp", 2, "", "0 0", "0", [10, 11]),
                ("fontoutline", 0, " 1", "1 0", "0", [10, 11]),
                ("fontoutline", 1, " 2", "0 8", "0", [10, 11]),
                ("fontoutline", 1, " 1", "1 0", "0", [0, 11]),
                ("fontoutline", 2, " 1", "1 0", "0", [0, 0]),
            ] {
                let input = format!("case pending\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glNewList 100 4864\ngl glListBase 10\ngl glEndList\ngl glNewList 101 4864\ngl glListBase 11\ngl glEndList\n{setup}\nwglx {api} {encoding} 65 {count} 100{suffix}\nglerr\nglr glIsList b i 100\nglr glIsList b i 101\ngl glCallList 100\nglget i 0xb32 1\ngl glCallList 101\nglget i 0xb32 1\nend\n");
                let cases = kikizake::case::parse_cases(&input);
                let output = kikizake::model::run_case(&cases[0]).unwrap();
                let mut expected = vec![format!("wglx {api} {result}")];
                if api == "fontoutline" && result == "1 0" {
                    expected.extend(["glyph 0.599609375 0.640625 -0.0009765625 0.640625 0.597167969 0",
                        "glyph 0.483886719 0.640625 0.0654296875 0.640625 0.597167969 0"].into_iter().take(count).map(String::from));
                }
                expected.extend([format!("glerr {pending}"), "ret 1".into(), "ret 1".into(),
                    format!("get b32 = {}", bases[0]), format!("get b32 = {}", bases[1])]);
                assert_eq!(&output[1..], expected, "{input}");
            }
        }
    }
}

#[test]
fn zero_font_base_executes_the_first_glyph_without_defining_list_zero() {
    for encoding in ["a", "w"] {
        for count in [1, 2] {
            for (api, format, result, error, raster_x, translate) in [
                ("fontbmp", "", "1 0", "501", "41700000", "00000000"),
                ("fontoutline", " 0", "0 8", "0", "41000000", "3f18e000"),
                ("fontoutline", " 1", "0 8", "0", "41000000", "3f18e000"),
            ] {
                let input = format!("case zero\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glRasterPos2i 0 0\nwglx {api} {encoding} 65 {count} 0{format}\nglerr\nglget f 0xb07 4\nglget f 0xba6 16\nglr glIsList b i 0\nglr glIsList b i 1\nglerr\nend\n");
                let cases = kikizake::case::parse_cases(&input);
                let output = kikizake::model::run_case(&cases[0]).unwrap();
                assert_eq!(&output[1..], [format!("wglx {api} {result}"), format!("glerr {error}"),
                    format!("get b07 = {raster_x} 40ffe000 3f000000 3f800000"),
                    format!("get ba6 = 3f800000 00000000 00000000 00000000 00000000 3f800000 00000000 00000000 00000000 00000000 3f800000 00000000 {translate} 00000000 00000000 3f800000"),
                    "ret 0".into(), format!("ret {}", u8::from(api == "fontbmp" && count == 2)), "glerr 0".into()]);
            }
        }
    }
}

#[test]
fn evaluator_grids_preserve_native_domains_and_segments() {
    let input = "case grid
glctx 32 choose 0x38 0 32 0 0 32 8
gl glMapGrid1d 3 0.1000000000001 -4.5
gl glMapGrid2d 2 4 4 5 2.5 -3.25
glget d 0xdd0 2
glget i 0xdd1 1
glget d 0xdd2 4
glget i 0xdd3 2
gl glPushAttrib 0x10000
gl glMapGrid1f 6 3 -2
gl glMapGrid2f 7 1 2 8 3 4
glget f 0xdd0 2
glget i 0xdd3 2
gl glPopAttrib
gl glMapGrid2f 1 -1 0 0 8 9
glerr
gl glMapGrid1f -2 1 1
glerr
gl glBegin 0
gl glMapGrid1d 0 0 1
gl glEnd
glerr
glget d 0xdd0 2
glget i 0xdd1 1
glget d 0xdd2 4
glget i 0xdd3 2
end
";
    let cases = kikizake::case::parse_cases(input);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    let u = "get dd0 = 3fb99999a0000000 c012000000000000";
    let uv = "get dd2 = 4010000000000000 4010000000000000 4004000000000000 c00a000000000000";
    assert_eq!(&output[1..], [u, "get dd1 = 3", uv, "get dd3 = 2 5",
        "get dd0 = 40400000 c0000000", "get dd3 = 7 8", "glerr 501", "glerr 501", "glerr 502",
        u, "get dd1 = 3", uv, "get dd3 = 2 5"]);
}

proptest! {
    #[test]
    fn invalid_evaluator_grid_keeps_both_axes(
        u in 1..=i32::MAX, v in 1..=i32::MAX, invalid in i32::MIN..=0, first in any::<bool>(),
    ) {
        let (bad_u, bad_v) = if first { (invalid, 1) } else { (1, invalid) };
        let input = format!("case grid\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glMapGrid2d {u} 2 1 {v} -1 -2\ngl glMapGrid2f {bad_u} 0 1 {bad_v} 0 1\nglerr\nglget i 0xdd3 2\nglget i 0xdd2 4\nend\n");
        let cases = kikizake::case::parse_cases(&input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        prop_assert_eq!(&output[1..], ["glerr 501".to_string(), format!("get dd3 = {u} {v}"), "get dd2 = 2 1 -1 -2".into()]);
    }
}

#[test]
fn grid_segment_counts_keep_integer_precision_in_double_queries() {
    let input = "case wide\nglctx 32 choose 0x38 0 32 0 0 32 8\ngl glMapGrid2d 2147483647 0 1 16777217 2 3\nglget i 0xdd3 2\nglget d 0xdd3 2\nglerr\nend\n";
    let cases = kikizake::case::parse_cases(input);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(&output[1..], ["get dd3 = 2147483647 16777217", "get dd3 = 41dfffffffc00000 4170000010000000", "glerr 0"]);
}

#[test]
fn evaluator_control_points_match_windows_order_and_defaults() {
    let input = "case map
glctx 32 choose 0x38 0 32 0 0 32 8
glq glGetMapfv ii 3472 0xa00 f 4
glq glGetMapfv ii 3473 0xa00 f 4
glq glGetMapfv ii 3474 0xa00 f 4
glq glGetMapfv ii 3475 0xa00 f 4
glq glGetMapfv ii 3476 0xa00 f 4
glq glGetMapfv ii 3477 0xa00 f 4
glq glGetMapfv ii 3478 0xa00 f 4
glq glGetMapfv ii 3479 0xa00 f 4
glq glGetMapfv ii 3480 0xa00 f 4
glp glMap2f iffiiffii 0xdb3 -2 2 2 2 1 3 4 2 f -1.5 99 2.5 99 3.5 99 -0.5 99
glq glGetMapfv ii 0xdb3 0xa00 f 4
glq glGetMapiv ii 0xdb3 0xa00 i 4
glq glGetMapdv ii 0xdb3 0xa02 d 4
glq glGetMapiv ii 0xdb3 0xa01 i 2
glerr
end
";
    let cases = kikizake::case::parse_cases(input);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(&output[1..], ["q 1 1 1 1", "q 1 -12345 -12345 -12345", "q 0 0 1 -12345", "q 0 -12345 -12345 -12345",
        "q 0 0 -12345 -12345", "q 0 0 0 -12345", "q 0 0 0 1", "q 0 0 0 -12345", "q 0 0 0 1",
        "q -1.5 3.5 2.5 -0.5", "q -2 4 3 -1", "q -2 2 1 3", "q 2 2", "glerr 0"]);
}

#[test]
fn evaluator_maps_survive_attrib_pop_and_store_single_precision() {
    let input = "case mapd
glctx 32 choose 0x38 0 32 0 0 32 8
glp glMap1d iddii 0xd93 0.1000000000001 1 1 2 d 0.2000000000001 0.3000000000001
glq glGetMapdv ii 0xd93 0xa00 d 2
glq glGetMapdv ii 0xd93 0xa02 d 2
glp glMap1f iffii 0xdb3 0 1 1 1 f 2
glerr
glp glMap1f iffii 0xd93 0 0 1 1 f 2
glerr
gl glPushAttrib 0x10000
glp glMap1f iffii 0xd93 2 3 1 1 f 8
gl glPopAttrib
glq glGetMapfv ii 0xd93 0xa00 f 2
glerr
end
";
    let cases = kikizake::case::parse_cases(input);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(&output[1..], ["q 0.200000003 0.300000012", "q 0.100000001 1", "glerr 500", "glerr 501", "q 8 -12345", "glerr 0"]);
}

#[test]
fn evaluator_curve_vertices_use_mapped_color_without_changing_current_color() {
    let input = "case curve
glctx 32 choose 0x38 0 32 8 0 32 8
gl glDisable 0xbd0
gl glColor4f 1 1 1 1
glp glMap1f iffii 0xd97 -1 1 3 3 f -0.5 0 0 0 0.5 0 0.5 0 0
glp glMap1f iffii 0xd90 -1 1 4 2 f 1 0 0 1 0 0 1 1
gl glEnable 0xd97
gl glEnable 0xd90
gl glMapGrid1f 4 -1 1
gl glBegin 0
gl glEvalCoord1f -1
gl glEvalPoint1 2
gl glEvalCoord1d 1
gl glEnd
glget f 0xb00 4
glread 4 7 1 1 0x1908 0x1401 4
glread 8 9 1 1 0x1908 0x1401 4
glread 12 7 1 1 0x1908 0x1401 4
gl glEvalPoint1 3
glerr
end
";
    let vector = input.replace("gl glEvalCoord1f -1", "glp glEvalCoord1fv - f -1")
        .replace("gl glEvalCoord1d 1", "glp glEvalCoord1dv - d 1");
    let mesh = input.replace(
        "gl glBegin 0\ngl glEvalCoord1f -1\ngl glEvalPoint1 2\ngl glEvalCoord1d 1\ngl glEnd",
        "gl glEvalMesh1 0x1b00 0 4",
    );
    for commands in [input, vector.as_str(), mesh.as_str()] {
        let cases = kikizake::case::parse_cases(commands);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        assert_eq!(&output[1..], ["get b00 = 3f800000 3f800000 3f800000 3f800000",
            "read ff0000ff", "read 7f007fff", "read 0000ffff", "glerr 0"]);
    }
}

#[test]
fn evaluator_line_mesh_matches_grid_points_and_rejects_fill() {
    let input = "case mesh
glctx 32 choose 0x38 0 32 8 0 32 8
glp glMap1f iffii 0xd97 0 1 3 2 f -0.5 0 0 0.5 0 0
gl glEnable 0xd97
gl glMapGrid1f 2 0 1
gl glEvalMesh1 0x1b01 0 2
glread 4 7 8 1 0x1908 0x1401 32
gl glEvalMesh1 0x1b02 0 2
glerr
end
";
    let reference = input.replace("gl glEvalMesh1 0x1b01 0 2",
        "gl glBegin 3\ngl glEvalPoint1 0\ngl glEvalPoint1 1\ngl glEvalPoint1 2\ngl glEnd");
    let run = |commands| {
        let cases = kikizake::case::parse_cases(commands);
        kikizake::model::run_case(&cases[0]).unwrap()
    };
    let output = run(input);
    assert_eq!(output, run(&reference));
    // The Windows x86 and x64 runners return opaque white for all eight pixels.
    assert_eq!(output[1], format!("read {}", "ffffffff".repeat(8)));
    assert_eq!(output[2], "glerr 500");
}

#[test]
fn evaluator_surface_respects_each_axis_domain_and_stride() {
    let input = "case surface
glctx 32 choose 0x38 0 32 0 0 32 8
gl glClearColor 0 0 0 0
gl glClear 0x4000
gl glDisable 0xbd0
glp glMap2f iffiiffii 0xdb7 0 2 6 2 -1 1 3 2 f -0.5 -0.5 0 -0.5 0.5 0 0.5 -0.5 0 0.5 0.5 0
gl glEnable 0xdb7
gl glBegin 0
gl glEvalCoord2f 0.5 0.5
gl glEnd
glread 6 9 1 1 0x1908 0x1401 4
glread 10 5 1 1 0x1908 0x1401 4
glerr
end
";
    let vector = |ty| input.replace("gl glEvalCoord2f 0.5 0.5", &format!("glp glEvalCoord2{ty}v - {ty} 0.5 -0.5"))
        .replace("glread 6 9", "glread 6 5");
    let grid = input.replace("gl glBegin 0", "gl glMapGrid2f 4 0 2 4 -1 1\ngl glBegin 0")
        .replace("gl glEvalCoord2f 0.5 0.5", "gl glEvalPoint2 1 3");
    for commands in [input.to_owned(), input.replace("glEvalCoord2f", "glEvalCoord2d"), vector("f"), vector("d"), grid] {
        let cases = kikizake::case::parse_cases(&commands);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        assert_eq!(&output[1..], ["read ffffffff", "read 000000ff", "glerr 0"]);
    }
}

#[test]
fn evaluator_mesh2_modes_match_windows() {
    let input = "case surface
glctx 32 choose 0x38 0 32 8 0 32 8
gl glClearColor 0 0 0 0
gl glClear 0x4000
gl glDisable 0xbd0
glp glMap2f iffiiffii 0xdb7 0 2 6 2 -1 1 3 2 f -0.5 -0.5 0 -0.5 0.5 0 0.5 -0.5 0 0.5 0.5 0
gl glEnable 0xdb7
gl glMapGrid2f 2 0 2 2 -1 1
gl glEvalMesh2 MODE 0 2 0 2
glread 4 7 8 1 0x1908 0x1401 32
glread 10 5 1 1 0x1908 0x1401 4
glerr
end
";
    let white = "ffffffff".repeat(8);
    let dots = "ffffffff000000000000000000000000".repeat(2);
    for (mode, row, interior) in [("0x1b00", &dots, "00000000"), ("0x1b01", &white, "00000000"), ("0x1b02", &white, "ffffffff")] {
        let cases = kikizake::case::parse_cases(&input.replace("MODE", mode));
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        assert_eq!(&output[1..], [format!("read {row}"), format!("read {interior}"), "glerr 0".to_owned()]);
    }
}

#[test]
fn evaluator_cubic_quadratic_surface_matches_windows() {
    // Raising only control point (1, 1) gives the two samples different heights.
    let input = "case surface
glctx 32 choose 0x38 0 32 8 0 32 8
gl glClearColor 0 0 0 0
gl glClear 0x4000
gl glDisable 0xbd0
glp glMap2f iffiiffii 0xdb7 0 1 9 4 0 1 3 3 f -0.75 -0.5 0 -0.75 0 0 -0.75 0.5 0 -0.25 -0.5 0 -0.25 1 0 -0.25 0.5 0 0.25 -0.5 0 0.25 0 0 0.25 0.5 0 0.75 -0.5 0 0.75 0 0 0.75 0.5 0
gl glEnable 0xdb7
gl glBegin 0
gl glEvalCoord2f 0.25 0.5
gl glEvalCoord2f 0.75 0.5
gl glEnd
glread 4 8 2 2 0x1908 0x1401 16
glread 10 7 2 2 0x1908 0x1401 16
glerr
end
";
    let double = input.replace("glMap2f iffiiffii", "glMap2d iddiiddii")
        .replace("3 3 f ", "3 3 d ").replace("glEvalCoord2f", "glEvalCoord2d");
    for commands in [input, double.as_str()] {
        let cases = kikizake::case::parse_cases(commands);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        assert_eq!(&output[1..], ["read 000000000000000000000000ffffffff",
            "read 000000000000000000000000ffffffff", "glerr 0"]);
    }
}

#[test]
fn evaluator_auto_normal_lights_surface_and_preserves_current_normal() {
    let input = "case surface
glctx 32 choose 0x38 0 32 8 0 32 8
gl glClearColor 0 0 0 0
gl glClear 0x4000
gl glDisable 0xbd0
glp glMap2f iffiiffii 0xdb7 0 2 6 2 -1 1 3 2 f -0.5 -0.5 0 -0.5 0.5 0 0.5 -0.5 0 0.5 0.5 0
gl glEnable 0xdb7
gl glEnable 0xb50
gl glEnable 0x4000
gl glEnable 0xd80
gl glNormal3f 0 0 -1
gl glBegin 0
gl glEvalCoord2f 0.5 0.5
gl glEnd
glread 6 9 1 1 0x1908 0x1401 4
glread 10 5 1 1 0x1908 0x1401 4
glget f 0xb02 3
glerr
end
";
    let off = input.replace("gl glEnable 0xd80", "gl glDisable 0xd80");
    let reversed = input.replace("0xdb7 0 2", "0xdb7 2 0").replace("2f 0.5 0.5", "2f 1.5 0.5");
    let rational = input.replace("0xdb7 0 2 6 2 -1 1 3 2 f -0.5 -0.5 0 -0.5 0.5 0 0.5 -0.5 0 0.5 0.5 0",
        "0xdb8 0 2 8 2 -1 1 4 2 f -0.5 -0.5 -0.5 1 -0.5 0.5 -0.5 1 1 -1 1 2 1 1 1 2")
        .replace("glEnable 0xdb7", "glEnable 0xdb8").replace("glread 6 9", "glread 7 9");
    for (program, pixel) in [(input, "read d6d6d6ff"), (&rational, "read 9a9a9aff"), (&reversed, "read d6d6d6ff"), (&off, "read 0a0a0aff")] {
        let cases = kikizake::case::parse_cases(program);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        assert_eq!(&output[1..], [pixel, "read 00000000", "get b02 = 00000000 00000000 bf800000", "glerr 0"]);
    }
}

#[test]
fn evaluator_map_orders_round_trip_for_every_target() {
    use std::fmt::Write;
    for (dimension, base) in [(1, 0xd90), (2, 0xdb0)] {
        for (offset, width) in [4, 1, 3, 1, 2, 3, 4, 3, 4].into_iter().enumerate() {
            let target = base + offset;
            for ty in ["f", "d"] {
                let signature = format!("i{}", format!("{ty}{ty}ii").repeat(dimension));
                let mut input = String::from("case orders\nglctx 32 choose 0x38 0 32 0 0 32 8\n");
                let mut expected = Vec::new();
                for u in 1..=30 {
                    let last_v = if dimension == 2 { 30 } else { 1 };
                    for v in 1..=last_v {
                        // Equal axis strides keep even the largest map inside the runner's input buffer.
                        let axis = if dimension == 2 { format!(" 0 1 {width} {v}") } else { String::new() };
                        writeln!(input, "glp glMap{dimension}{ty} {signature} {target} 0 1 {width} {u}{axis} {ty} 1").unwrap();
                        writeln!(input, "glq glGetMapiv ii {target} 0xa01 i {dimension}\nglerr").unwrap();
                        expected.push(if dimension == 2 { format!("q {u} {v}") } else { format!("q {u}") });
                        expected.push("glerr 0".to_owned());
                    }
                }
                input.push_str("end\n");
                let cases = kikizake::case::parse_cases(&input);
                let output = kikizake::model::run_case(&cases[0]).unwrap();
                assert_eq!(&output[1..], expected, "glMap{dimension}{ty} target {target:#x}");
            }
        }
    }
}

#[test]
fn evaluator_map_copies_points_while_vertex_array_retains_pointer() {
    // Slots 1 and 2 hold the vertex pointer and the original control point.
    // After 14 more allocations, the next two commands overwrite both slots.
    let input = format!("case slot
glctx 32 choose 0x38 0 32 8 0 32 8
gl glClearColor 0 0 0 0
gl glClear 0x4000
glp glVertexPointer iii 2 0x1406 0 f -0.5 -0.5
gl glEnableClientState 0x8074
glp glMap1f iffii 0xd97 0 1 3 1 f 0.5 0.5 0
{}{post}", "glp glEvalCoord1fv - f 0\n".repeat(14), post = "glp glEvalCoord2fv - f -0.5 0.5
glp glEvalCoord2fv - f 0 0
gl glDrawArrays 0 0 1
gl glEnable 0xd97
gl glBegin 0
gl glEvalCoord1f 0
gl glEnd
glread 4 3 1 1 0x1908 0x1401 4
glread 4 11 1 1 0x1908 0x1401 4
glread 12 11 1 1 0x1908 0x1401 4
glerr
end
");
    let cases = kikizake::case::parse_cases(&input);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(&output[1..], ["read 00000000", "read ffffffff", "read ffffffff", "glerr 0"]);
}

#[test]
fn evaluator_integer_query_rounds_bias_in_single_precision() {
    // Windows rounds the signed half-unit addition to float32 before truncation.
    for (input, expected) in [
        ("case integer
glctx 32 choose 0x38 0 32 0 0 32 8
glp glMap1f iffii 0xd93 0 1 1 12 f -2.5 -1.5 -0.5 0.5 1.5 2.5 2147483520 2147483648 -2147483648 -2147483904 0.49999997 -0.49999997
glq glGetMapiv ii 0xd93 0xa00 i 12
glerr
end
", "q -3 -2 -1 1 2 3 2147483520 -2147483648 -2147483648 -2147483648 1 -1"),
        ("case integer
glctx 32 choose 0x38 0 32 0 0 32 8
glp glMap1f iffii 0xd93 0 1 1 10 f 0.49999994 -0.49999994 8388607 8388608 8388609 8388611 -8388609 -8388611 16777215 -16777215
glq glGetMapiv ii 0xd93 0xa00 i 10
glerr
end
", "q 0 0 8388607 8388608 8388610 8388612 -8388610 -8388612 16777216 -16777216"),
        ("case exceptional
glctx 32 choose 0x38 0 32 0 0 32 8
glp glMap1f iffii 0xd93 0 1 1 8 ui 0 0x80000000 1 0x80000001 0x7f800000 0xff800000 0x7fc12345 0xffc12345
glq glGetMapiv ii 0xd93 0xa00 i 8
glerr
end
", "q 0 0 0 0 -2147483648 -2147483648 -2147483648 -2147483648"),
    ] {
        let cases = kikizake::case::parse_cases(input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        assert_eq!(&output[1..], [expected, "glerr 0"]);
    }
}

#[test]
fn rejected_surface_definition_preserves_the_complete_map() {
    let setup = "case invalid
glctx 32 choose 0x38 0 32 0 0 32 8
glp glMap2f iffiiffii 0xdb3 -2 3 2 2 5 8 1 2 f 1 2 3 4
";
    let queries = "glerr
glq glGetMapiv ii 0xdb3 0xa00 i 4
glq glGetMapiv ii 0xdb3 0xa01 i 2
glq glGetMapiv ii 0xdb3 0xa02 i 4
end\n";
    let invalid = [
        ("glp glMap2f iffiiffii 0xdb3 2 2 2 2 5 8 1 2 f 9 8 7 6", "glerr 501"),
        ("glp glMap2f iffiiffii 0xdb3 -2 3 2 2 5 5 1 2 f 9 8 7 6", "glerr 501"),
        ("glp glMap2f iffiiffii 0xdb3 -2 3 0 2 5 8 1 2 f 9 8 7 6", "glerr 501"),
        ("glp glMap2f iffiiffii 0xdb3 -2 3 2 2 5 8 0 2 f 9 8 7 6", "glerr 501"),
        ("glp glMap2f iffiiffii 0xdb3 -2 3 2 0 5 8 1 2 f 9 8 7 6", "glerr 501"),
        ("glp glMap2f iffiiffii 0xdb3 -2 3 2 2 5 8 1 31 f 9 8 7 6", "glerr 501"),
        ("glp glMap2f iffiiffii 0xd93 2 2 0 0 5 5 0 0 f 9 8 7 6", "glerr 500"),
        // Distinct double endpoints can still describe an empty float32 domain.
        ("glp glMap2d iddiiddii 0xdb3 1 1.0000000001 2 2 5 8 1 2 d 9 8 7 6", "glerr 501"),
    ];
    for (definition, error) in invalid {
        let input = format!("{setup}{definition}\n{queries}");
        let cases = kikizake::case::parse_cases(&input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        assert_eq!(&output[1..], [error, "q 1 2 3 4", "q 2 2", "q -2 3 5 8"], "{definition}");
    }
}

#[test]
fn evaluator_input_must_fit_the_executor_slot() {
    for (ty, capacity) in [("f", 1024), ("d", 512)] {
        for (stride, fits) in [(capacity - 1, true), (capacity, false)] {
            let input = format!("case extent\nglctx 32 choose 0x38 0 32 0 0 32 8\nglp glMap1{ty} i{ty}{ty}ii 0xd93 0 1 {stride} 2 {ty} 1\nglq glGetMapiv ii 0xd93 0xa00 i 2\nend\n");
            let cases = kikizake::case::parse_cases(&input);
            let result = kikizake::model::run_case(&cases[0]);
            if fits {
                assert_eq!(&result.unwrap()[1..], ["q 1 0"]);
            } else {
                assert!(matches!(result, Err(kikizake::model::Fail::Bad)));
            }
        }
    }
}

#[test]
fn render_mode_ignores_name_stack_and_pass_through_commands() {
    let input = "case names
glctx 32 choose 0x38 0 32 0 0 32 8
gl glPopName
glerr
gl glLoadName 7
glerr
gl glPushName 42
gl glInitNames
gl glPassThrough 1.5
glget i 0xd70 1
glerr
gl glBegin 0
gl glPopName
gl glEnd
glerr
end
";
    let cases = kikizake::case::parse_cases(input);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(&output[1..], ["glerr 0", "glerr 0", "get d70 = 0", "glerr 0", "glerr 502"]);
}

#[test]
fn render_mode_requires_a_buffer_before_leaving_rendering() {
    let input = "case mode
glctx 32 choose 0x38 0 32 0 0 32 8
glr glRenderMode i i 0x1c00
glerr
glr glRenderMode i i 99
glerr
glr glRenderMode i i 0x1c02
glget i 0xc40 1
glerr
glr glRenderMode i i 0x1c01
glget i 0xc40 1
glerr
glr glRenderMode i i 0x1c00
glerr
gl glBegin 0
glr glRenderMode i i 99
gl glEnd
glerr
end
";
    let cases = kikizake::case::parse_cases(input);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(&output[1..], ["ret 0", "glerr 0", "ret 0", "glerr 500", "ret 0",
        "get c40 = 7168", "glerr 502", "ret 0", "get c40 = 7168", "glerr 502",
        "ret 0", "glerr 0", "ret 0", "glerr 502"]);
}

#[test]
fn feedback_and_selection_registration_match_windows() {
    for (input, expected) in [
        ("case buffer-errors
glctx 32 choose 0x38 0 32 0 0 32 8
glp glFeedbackBuffer ii -1 99 obuf
glerr
glp glFeedbackBuffer ii 1 99 obuf
glerr
glp glFeedbackBuffer ii -1 1536 obuf
glerr
glp glSelectBuffer i -1 obuf
glerr
glget i 0xdf1 1
glget i 0xdf2 1
glget i 0xdf4 1
gl glBegin 0
glp glFeedbackBuffer ii -1 99 obuf
gl glEnd
glerr
end
", &["glerr 500", "glerr 500", "glerr 501", "glerr 501", "get df1 = 0", "get df2 = 0", "get df4 = 0", "glerr 502"][..]),
        ("case buffers
glctx 32 choose 0x38 0 32 0 0 32 8
glp glSelectBuffer i 8 ui 0
glp glFeedbackBuffer ii 16 1538 obuf
glget i 0xdf1 1
glget i 0xdf2 1
glget i 0xdf4 1
glq glGetPointerv i 0xdf0 p 1
glq glGetPointerv i 0xdf3 p 1
glerr
glp glFeedbackBuffer ii 0 1539 f 0
glp glSelectBuffer i 0 obuf
glget i 0xdf1 1
glget i 0xdf2 1
glget i 0xdf4 1
glq glGetPointerv i 0xdf0 p 1
glq glGetPointerv i 0xdf3 p 1
glerr
end
", &["get df1 = 16", "get df2 = 1538", "get df4 = 8", "q -1", "q 1", "glerr 0",
            "get df1 = 0", "get df2 = 1539", "get df4 = 0", "q 2", "q -1", "glerr 0"][..]),
    ] {
        let cases = kikizake::case::parse_cases(input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        assert_eq!(&output[1..], expected);
    }
}

/// All 2 * 3^3 choices. A new name before each image flushes any
/// previous hit, so a spurious hit cannot hide under the raster name.
#[test]
fn selection_raster_command_grid() {
    let pos = "gl glRasterPos3f 4 4 0.5";
    let draw = "gldraw 2 2 0x1908 0x1401 5 16";
    let copy = "gl glCopyPixels 0 0 2 2 0x1800";
    let bitmap = "glp glBitmap iiffff 8 4 0 0 1 2 ub 255 255 255 255 255 255 255 255 255 255 255 255 255 255 255 255";
    let mut tested = 0;
    for inside in [false, true] {
        let (before, during) = if inside { ("", pos) } else { (pos, "") };
        for a in ["", draw, "gl glCallList 11"] {
            for b in ["", copy, "gl glCallList 12"] {
                for c in ["", bitmap, "gl glCallList 13"] {
                    let body = format!("gl glMatrixMode 0x1701
gl glLoadIdentity
gl glOrtho 0 16 0 16 -1 1
gl glMatrixMode 0x1700
gl glDisable 0xbd0
gl glNewList 11 0x1300
{draw}
gl glEndList
gl glNewList 12 0x1300
{copy}
gl glEndList
gl glNewList 13 0x1300
{bitmap}
gl glEndList
{before}
glp glSelectBuffer i 32 obuf
glr glRenderMode i i 0x1c02
gl glInitNames
gl glPushName 1
{during}
gl glLoadName 2
{a}
gl glLoadName 3
{b}
gl glLoadName 4
{c}
glr glRenderMode i i 0x1c00
globuf u 5
glget f 0xb07 4
glerr");
                    kikizake::spec::take();
                    let out = gl_law_run(&body);
                    let reached = kikizake::spec::take();
                    assert_eq!(reached.contains(kikizake::spec::clause::GL_SELECT_RASTER.as_str()),
                        inside || !a.is_empty() || !b.is_empty() || !c.is_empty(), "{body}");
                    let (hits, record) = if inside {
                        ("ret 1", "obuf 1 1073741248 1073741248 1 3435973836")
                    } else {
                        ("ret 0", "obuf 3435973836 3435973836 3435973836 3435973836 3435973836")
                    };
                    let raster = if c.is_empty() {
                        "get b07 = 40800000 407fc000 3e800000 3f800000"
                    } else {
                        "get b07 = 40a00000 40bfe000 3e800000 3f800000"
                    };
                    assert_eq!(&out[1..], ["ret 0", hits, record, raster, "glerr 0"], "{body}");
                    tested += 1;
                }
            }
        }
    }
    assert_eq!(tested, 54);
}

/// GL.SELECT.RASTER. In gap-select-11 and 12 the raster position and
/// image share a name. Split them to distinguish the source of each hit.
/// x86 GDI Generic, 16 by 16 DIB, 32-bit color and depth.
#[test]
fn selection_records_the_raster_position_and_skips_pixel_commands() {
    let draw = "gldraw 2 2 0x1908 0x1401 5 16";
    let copy = "gl glCopyPixels 0 0 2 2 0x1800";
    let bitmap = "glp glBitmap iiffff 8 4 0 0 1 2 ub 255 255 255 255 255 255 255 255 255 255 255 255 255 255 255 255";
    let mut lists = String::new();
    for (id, command) in [(11, draw), (12, copy), (13, bitmap)] {
        lists.push_str(&format!("gl glNewList {id} 0x1300\n{command}\ngl glEndList\n"));
    }
    for (setup, image, pixels, bits) in [
        ("", draw, copy, bitmap),
        (lists.as_str(), "gl glCallList 11", "gl glCallList 12", "gl glCallList 13"),
    ] {
        let out = gl_law_run(&format!("gl glMatrixMode 0x1701
gl glLoadIdentity
gl glOrtho 0 16 0 16 -1 1
gl glMatrixMode 0x1700
gl glDisable 0xbd0
{setup}glp glSelectBuffer i 32 obuf
glr glRenderMode i i 0x1c02
gl glInitNames
gl glPushName 1
gl glRasterPos3f 4 4 0.5
gl glLoadName 2
{image}
gl glLoadName 3
{pixels}
gl glLoadName 4
{bits}
gl glLoadName 5
gl glBegin 0
gl glVertex3f 4 4 -0.5
gl glEnd
glr glRenderMode i i 0x1c00
globuf u 12
glget f 0xb07 4
glerr"));
        assert_eq!(&out[1..], [
            "ret 0", "ret 2",
            "obuf 1 1073741248 1073741248 1 1 3221223680 3221223680 5 3435973836 3435973836 3435973836 3435973836",
            "get b07 = 40a00000 40bfe000 3e800000 3f800000", "glerr 0",
        ]);
    }
}

#[test]
fn selection_does_not_replay_a_raster_position_set_before_entry() {
    for command in [
        "gldraw 2 2 0x1908 0x1401 5 16",
        "gl glCopyPixels 0 0 2 2 0x1800",
        "glp glBitmap iiffff 2 2 0 0 0 0 ub 255 255 255 255 255 255 255 255",
    ] {
        let out = gl_law_run(&format!("gl glMatrixMode 0x1701
gl glLoadIdentity
gl glOrtho 0 16 0 16 -1 1
gl glMatrixMode 0x1700
gl glDisable 0xbd0
gl glRasterPos3f 8 8 0.5
glp glSelectBuffer i 32 obuf
glr glRenderMode i i 0x1c02
gl glInitNames
gl glPushName 1
gl glLoadName 2
gl glPixelZoom 1 1
{command}
glr glRenderMode i i 0x1c00
glerr"));
        assert_eq!(&out[1..], ["ret 0", "ret 0", "glerr 0"], "{command}");
    }
}

#[test]
fn selection_reentry_clears_names_and_exit_preserves_depth() {
    let input = "case stack
glctx 32 choose 0x38 0 32 0 0 32 8
glp glSelectBuffer i 8 obuf
glr glRenderMode i i 0x1c02
glget i 0xc40 1
gl glLoadName 7
glerr
gl glPopName
glerr
gl glPushName 9
gl glLoadName 8
glget i 0xd70 1
glr glRenderMode i i 0x1c02
glget i 0xd70 1
gl glPushName 5
glr glRenderMode i i 0x1c00
glget i 0xd70 1
glerr
end
";
    for program in [input.to_owned(), input.replace("Buffer i 8", "Buffer i 0")] {
        let cases = kikizake::case::parse_cases(&program);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        assert_eq!(&output[1..], ["ret 0", "get c40 = 7170", "glerr 502", "glerr 504",
            "get d70 = 1", "ret 0", "get d70 = 0", "ret 0", "get d70 = 1", "glerr 0"]);
    }
}

#[test]
fn selection_name_stack_overflows_only_after_128_pushes() {
    let pushes = "gl glPushName 7\n".repeat(128);
    let input = format!("case bound\nglctx 32 choose 0x38 0 32 0 0 32 8\nglp glSelectBuffer i 8 obuf\nglr glRenderMode i i 0x1c02\n{pushes}glerr\ngl glPushName 9\nglerr\nglget i 0xd70 1\ngl glInitNames\nglget i 0xd70 1\nglr glRenderMode i i 0x1c00\nend\n");
    let cases = kikizake::case::parse_cases(&input);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(&output[1..], ["ret 0", "glerr 0", "glerr 503", "get d70 = 128", "get d70 = 0", "ret 0"]);
}

#[test]
fn executor_output_buffer_survives_context_and_case_reset() {
    let input = "case shared
globuf u 2
glctx 32 choose 0x38 0 32 0 0 32 8
glp glSelectBuffer i 8 obuf
globuf u 2
globuf f 2
glr glRenderMode i i 0x1c02
globuf u 1
glr glRenderMode i i 0x1c00
glrelease
globuf u 1
end
case next
globuf u 1
end
";
    let cases = kikizake::case::parse_cases(input);
    let rows: Vec<_> = kikizake::model::evaluate_cases(&cases).map(|(_, result, _)| result.unwrap()).collect();
    assert_eq!(rows[0][0], "obuf 0 0");
    assert_eq!(&rows[0][2..], ["obuf 3435973836 3435973836", "obuf -107374176 -107374176",
        "ret 0", "obuf 3435973836", "ret 0", "glrelease 1 1", "obuf 3435973836"]);
    assert_eq!(rows[1], ["obuf 3435973836"]);
}

#[test]
fn feedback_pass_through_writes_the_prefix_that_fits() {
    let input = "case pass
glctx 32 choose 0x38 0 32 0 0 32 8
glp glFeedbackBuffer ii SIZE 1536 obuf
glr glRenderMode i i 0x1c01
gl glPassThrough 3.5
globuf f 4
gl glPassThrough -2
glr glRenderMode i i 0x1c00
globuf f 4
glerr
end
";
    let sync = input.replace("SIZE", "4").replacen("globuf f 4", "glerr\nglobuf f 4", 1);
    let cases = kikizake::case::parse_cases(&sync);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(&output[2..], ["glerr 0", "obuf 1792 3.5 -107374176 -107374176", "ret 4", "obuf 1792 3.5 1792 -2", "glerr 0"]);
    for size in 0..=4 {
        let cases = kikizake::case::parse_cases(&input.replace("SIZE", &size.to_string()));
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        let mut words = ["-107374176"; 4];
        let tokens = ["1792", "3.5", "1792", "-2"];
        words[..size].copy_from_slice(&tokens[..size]);
        assert_eq!(output[2], "obuf -107374176 -107374176 -107374176 -107374176");
        assert_eq!(output[3], if size == 4 { "ret 4" } else { "ret -1" });
        assert_eq!(output[4], format!("obuf {}", words.join(" ")));
        assert_eq!(output[5], "glerr 0");
    }
}

#[test]
fn feedback_points_match_all_five_windows_formats() {
    let input = "case point
glctx 32 choose 0x38 0 32 0 0 32 8
glp glFeedbackBuffer ii 64 TYPE obuf
glr glRenderMode i i 0x1c01
gl glBegin 0
gl glColor4f 0.25 0.5 0.75 1
gl glTexCoord4f 0.125 0.25 0.5 2
gl glVertex4f -0.5 0.5 0.25 2
gl glVertex3f 2 0 0
gl glEnd
glr glRenderMode i i 0x1c00
globuf f COUNT
glerr
end
";
    let expected = ["1793 6 10", "1793 6 10 0.5625", "1793 6 10 0.5625 0.25 0.5 0.75000006 1",
        "1793 6 10 0.5625 0.25 0.5 0.75000006 1 0.125 0.25 0.5 2",
        "1793 6 10 0.5625 2 0.25 0.5 0.75000006 1 0.125 0.25 0.5 2"];
    for (vertex, words) in [("-0.031 0.042 0.55 1", "obuf 1793 7.75390625 8.3359375"), ("1 -1 0 1", "obuf 1793 15.9960938 0.00390625")] {
        let program = input.replace("TYPE", "1536").replace("COUNT", "3").replace("-0.5 0.5 0.25 2", vertex);
        let cases = kikizake::case::parse_cases(&program);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        assert_eq!(output[3], words);
    }
    for (index, words) in expected.into_iter().enumerate() {
        let ty = 1536 + index;
        let count = words.split_whitespace().count();
        let program = input.replace("TYPE", &ty.to_string()).replace("COUNT", &count.to_string());
        let cases = kikizake::case::parse_cases(&program);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        assert_eq!(&output[1..], ["ret 0".into(), format!("ret {count}"), format!("obuf {words}"), "glerr 0".into()]);
    }
}

#[test]
fn line_feedback_clips_segments_and_marks_resets() {
    let input = "case line
glctx 32 choose 0x38 0 32 0 0 32 8
glp glFeedbackBuffer ii 64 1536 obuf
glr glRenderMode i i 0x1c01
gl glBegin MODE
gl glVertex2f -2 0
gl glVertex2f 0 0
gl glVertex2f 0 0.5
gl glVertex2f 0.5 0.5
gl glEnd
glr glRenderMode i i 0x1c00
globuf f COUNT
end
";
    let flat = input.replace("64 1536", "64 1538").replace("COUNT", "15")
        .replace("gl glBegin MODE", "gl glShadeModel 0x1d00\ngl glBegin 1")
        .replace("gl glVertex2f -2 0", "gl glColor4f 1 0 0 1\ngl glVertex2f -2 0")
        .replace("gl glVertex2f 0 0\n", "gl glColor4f 0 1 0 1\ngl glVertex2f 0 0\n")
        .replace("gl glVertex2f 0 0.5\ngl glVertex2f 0.5 0.5\n", "");
    let cases = kikizake::case::parse_cases(&flat);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(output[3], "obuf 1799 0.00390625 8 0.5 0 1 0 1 8 8 0.5 0 1 0 1");
    for (mode, count, words) in [
        (1, 10, "1799 0.00390625 8 8 8 1799 8 12 12 12"),
        (3, 15, "1799 0.00390625 8 8 8 1794 8 8 8 12 1794 8 12 12 12"),
        (2, 20, "1799 0.00390625 8 8 8 1794 8 8 8 12 1794 8 12 12 12 1794 12 12 0.00390625 9.59765625"),
    ] {
        let program = input.replace("MODE", &mode.to_string()).replace("COUNT", &count.to_string());
        let cases = kikizake::case::parse_cases(&program);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        assert_eq!(&output[1..], ["ret 0".into(), format!("ret {count}"), format!("obuf {words}")]);
    }
}

#[test]
fn raster_feedback_records_position_before_bitmap_motion() {
    let input = "case rasterfb
glctx 32 choose 0x38 0 32 0 0 32 8
gl glColor4f 0.25 0.5 0.75 1
gl glTexCoord4f 0.125 0.25 0.5 2
gl glRasterPos4f -0.5 0.5 0.25 2
glget f 0xb07 4
glp glFeedbackBuffer ii 64 1536 obuf
glr glRenderMode i i 0x1c01
glp glBitmap iiffff 0 0 0 0 1 2 null
gl glCopyPixels 0 0 0 0 0x1800
glp glBitmap iiffff 1 1 2 3 -1 -2 ub 255
gldraw 1 1 0x1908 0x1401 1 4
glr glRenderMode i i 0x1c00
globuf f 12
glerr
end
";
    let cases = kikizake::case::parse_cases(input);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(&output[2..], ["ret 0", "ret 12", "obuf 1796 6 10 1798 7 12 1796 7 12 1797 6 10", "glerr 0"]);
    let full = input.replace("64 1536", "64 1540").replace("globuf f 12", "globuf f 13");
    let cases = kikizake::case::parse_cases(&full);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(output[3], "ret 52");
    assert_eq!(output[4], "obuf 1796 6 10 0.5625 2 0.25 0.5 0.75000006 1 0.125 0.25 0.5 2");
}

#[test]
fn polygon_feedback_follows_visible_boundary_edges() {
    for (primitive, mode, edge, count, words) in [
        (7, 0x1b00, 1, 12, "1793 4 4 1793 12 4 1793 12 12 1793 4 12"),
        (7, 0x1b01, 1, 20, "1799 4 4 12 4 1794 12 4 12 12 1794 12 12 4 12 1794 4 12 4 4"),
        (4, 0x1b00, 0, 6, "1793 12 4 1793 12 12"),
        (4, 0x1b01, 0, 10, "1799 12 4 12 12 1794 12 12 4 4"),
    ] {
        let input = format!("case boundary
glctx 32 choose 0x38 0 32 0 0 32 8
glp glFeedbackBuffer ii 64 1536 obuf
glr glRenderMode i i 0x1c01
gl glPolygonMode 0x0408 {mode}
gl glBegin {primitive}
gl glEdgeFlag {edge}
gl glVertex2f -0.5 -0.5
gl glEdgeFlag 1
gl glVertex2f 0.5 -0.5
gl glVertex2f 0.5 0.5
gl glVertex2f -0.5 0.5
gl glEnd
glr glRenderMode i i 0x1c00
globuf f {count}
end
");
        let cases = kikizake::case::parse_cases(&input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        assert_eq!(&output[1..], ["ret 0".into(), format!("ret {count}"), format!("obuf {words}")]);
    }
}

#[test]
fn light_position_and_spot_direction_follow_the_modelview() {
    for (scale_y, w, expected) in [
        (4, 1, ["q -9 1.99999952 3 1", "q -0.75000006 0.99999994 8", "q -9 2 3 1", "q -1 1 8"]),
        (4, 0, ["q -9 1.99999952 2 0", "q -0.75000006 0.99999994 8", "q -9 2 2 0", "q -1 1 8"]),
        (0, 1, ["q 2.99999976 2 3 1", "q 2 3 4", "q 3 2 3 1", "q 2 3 4"]),
    ] {
        let input = format!("case lights
glctx 32 choose 0x38 0 32 0 0 32 8
gl glTranslatef 3 -2 1
gl glRotatef 90 0 0 1
gl glScalef 2 {scale_y} 0.5
glp glLightfv ii 0x4002 0x1203 f 2 3 4 {w}
glp glLightfv ii 0x4002 0x1204 f 2 3 4
glq glGetLightfv ii 0x4002 0x1203 f 4
glq glGetLightfv ii 0x4002 0x1204 f 3
glq glGetLightiv ii 0x4002 0x1203 i 4
glq glGetLightiv ii 0x4002 0x1204 i 3
glerr
end
");
        let cases = kikizake::case::parse_cases(&input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        let [position, direction, integer_position, integer_direction] = expected;
        assert_eq!(&output[1..], [position, direction, integer_position, integer_direction, "glerr 0"]);
    }
}

#[test]
fn selection_array_and_list_native_cases() {
    use kikizake::spec::{clause, take};
    let cases = include_str!("../cases/opengl.txt");
    let golden = include_str!("../golden/opengl-32/stdout.txt").replace("\r\n", "\n");
    for (name, array, list) in [
        ("gap-select-6", true, false),
        ("gap-select-7", true, true),
        ("gap-select-8", true, false),
        ("gap-select-20", false, true),
        ("gap-select-0", false, false),
        ("gap-list-0", false, false),
    ] {
        let parsed = kikizake::case::parse_cases(input_case(cases, name));
        take();
        let got = kikizake::model::run_case(&parsed[0]).unwrap();
        let hits = take();
        assert_eq!(got, golden_case(&golden, name), "{name}");
        assert_eq!(hits.contains(clause::GL_SELECT_ARRAY.as_str()), array, "{name}");
        assert_eq!(hits.contains(clause::GL_SELECT_LIST.as_str()), list, "{name}");
    }
}

/// Every permutation of one visible triangle through each array path in both modes.
/// The identity matrices map the three coordinates to integer points of the 16x16 viewport.
#[test]
fn selection_array_orders() {
    let vertices = ["-0.5 -0.5", "0.5 -0.5", "-0.5 0.5"];
    let window = ["4 4", "12 4", "4 12"];
    for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        let [i, j, k] = order;
        let expected = order.map(|n| window[n]).join(" ");
        for (array, draw) in [
            (order.map(|n| vertices[n]), "gl glDrawArrays 4 0 3".to_string()),
            (vertices, format!("glp glDrawElements iii 4 3 0x1401 ub {i} {j} {k}")),
            (vertices, format!("gl glBegin 4\ngl glArrayElement {i}\ngl glArrayElement {j}\ngl glArrayElement {k}\ngl glEnd")),
        ] {
            let coords = array.join(" ");
            let input = format!("case array-order
glctx 32 choose 0x38 0 32 0 0 32 8
glp glVertexPointer iii 2 0x1406 0 f {coords}
gl glEnableClientState 0x8074
glp glSelectBuffer i 4 obuf
glr glRenderMode i i 0x1c02
gl glInitNames
gl glPushName 7
{draw}
glr glRenderMode i i 0x1c00
globuf u 4
glp glFeedbackBuffer ii 8 1536 obuf
glr glRenderMode i i 0x1c01
{draw}
glr glRenderMode i i 0x1c00
globuf f 8
glerr
end
");
            let cases = kikizake::case::parse_cases(&input);
            let got = kikizake::model::run_case(&cases[0]).unwrap();
            let polygon = format!("obuf 1795 3 {expected}");
            assert_eq!(&got[1..], ["ret 0", "ret 1", "obuf 1 2147482496 2147482496 7",
                "ret 0", "ret 8", &polygon, "glerr 0"], "{order:?} {draw}");
        }
    }
}

/// Each of the three calls uses either one list or one unsigned byte in glCallLists.
/// Try both values of the pushed and replacement names, including equal names.
#[test]
fn selection_nested_list_names() {
    for outer in ["gl glCallList 2", "glp glCallLists ii 1 0x1401 ub 2"] {
        let calls = ["gl glCallList 1", "glp glCallLists ii 1 0x1401 ub 1"];
        for nested in calls {
            for last in calls {
                for (a, b) in [(0, 0), (0, 9), (9, 0), (9, 9)] {
                    let input = format!("case select-lists
glctx 32 choose 0x38 0 32 0 0 32 8
glp glVertexPointer iii 2 0x1406 0 f -0.5 -0.5 0.5 -0.5 -0.5 0.5
gl glEnableClientState 0x8074
gl glNewList 1 0x1300
gl glDrawArrays 4 0 3
gl glEndList
gl glNewList 2 0x1300
gl glPushName {a}
{nested}
gl glEndList
glp glVertexPointer iii 2 0x1406 0 f 2 2 3 2 2 3
glp glSelectBuffer i 10 obuf
glr glRenderMode i i 0x1c02
gl glInitNames
gl glPushName 7
{outer}
gl glLoadName {b}
{last}
glr glRenderMode i i 0x1c00
globuf u 10
glerr
end
");
                    let cases = kikizake::case::parse_cases(&input);
                    let got = kikizake::model::run_case(&cases[0]).unwrap();
                    let words = format!("obuf 2 2147482496 2147482496 7 {a} 2 2147482496 2147482496 7 {b}");
                    assert_eq!(&got[1..], ["ret 0", "ret 2", &words, "glerr 0"], "{input}");
                }
            }
        }
    }
}

#[test]
fn feedback_rectangles_follow_polygon_mode() {
    for (mode, count, words) in [
        (0x1b02, 16, "1795 3 4 4 12 4 12 12 1795 3 12 12 4 12 4 4"),
        (0x1b01, 20, "1799 4 4 12 4 1794 12 4 12 12 1794 12 12 4 12 1794 4 12 4 4"),
    ] {
        let input = format!("case rectangle
glctx 32 choose 0x38 0 32 0 0 32 8
glp glFeedbackBuffer ii 64 1536 obuf
glr glRenderMode i i 0x1c01
gl glPolygonMode 0x408 {mode}
gl glRectf -0.5 -0.5 0.5 0.5
glr glRenderMode i i 0x1c00
globuf f {count}
end
");
        let cases = kikizake::case::parse_cases(&input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        assert_eq!(&output[1..], ["ret 0".into(), format!("ret {count}"), format!("obuf {words}")]);
    }
}

proptest! {
    #[test]
    fn selection_writes_only_the_prefix_that_fits(
        capacity in 0usize..=10, first_name in any::<u32>(), next_name in any::<u32>(), descending in any::<bool>(),
    ) {
        let (first_z, second_z) = if descending { (0.5, -0.5) } else { (-0.5, 0.5) };
        let input = format!("case hits
glctx 32 choose 0x38 0 32 0 0 32 8
glp glSelectBuffer i {capacity} obuf
glr glRenderMode i i 0x1c02
gl glInitNames
gl glPushName {first_name}
gl glBegin 0
gl glVertex3f 0 0 {first_z}
gl glVertex3f 0 0 {second_z}
gl glEnd
gl glLoadName {next_name}
gl glBegin 0
gl glVertex3f 0 0 0
gl glEnd
glr glRenderMode i i 0x1c00
globuf u 10
end
");
        let cases = kikizake::case::parse_cases(&input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        let (near, far) = (1_073_741_248u32, 3_221_223_680u32);
        let center = 2_147_482_496u32;
        let first_depth = if descending { far } else { near };
        let depths = if capacity >= 4 { [near, far] } else { [first_depth; 2] };
        let [lo, hi] = depths;
        let words = [1, lo, hi, first_name, 1, center, center, next_name];
        let mut expected = String::from("obuf");
        for i in 0..10 {
            let word = words.get(i).filter(|_| i < capacity).copied().unwrap_or(0xcccc_cccc);
            use std::fmt::Write;
            write!(&mut expected, " {word}").unwrap();
        }
        let count = if capacity >= words.len() { "ret 2" } else { "ret -1" };
        prop_assert_eq!(&output[1..], ["ret 0".into(), count.into(), expected]);
    }
}

/// Face culling is the complete front/back/front-and-back by clockwise/counter-clockwise table.
/// Two opposite vertex orders of the same center-covering triangle are drawn for every cull mode
/// and front-face orientation; only the selected facingness reaches the framebuffer.
#[test]
fn cull_face_orientation_table_is_exact_on_pixels() {
    let ccw_ndc = "gl glVertex3f -0.8 -0.8 0\ngl glVertex3f 0.8 -0.8 0\ngl glVertex3f 0 0.8 0\n";
    let cw_ndc = "gl glVertex3f 0 0.8 0\ngl glVertex3f 0.8 -0.8 0\ngl glVertex3f -0.8 -0.8 0\n";
    for frontface in [0x900u32, 0x901] {
        for cull in [0x404u32, 0x405, 0x408] {
            for reverse in [false, true] {
                let vertices = if reverse { cw_ndc } else { ccw_ndc };
                let body = format!(
                    "gl glClearColor 0 0 0 1\ngl glClear 0x4000\ngl glEnable 0xb44\ngl glCullFace {cull:#x}\ngl glFrontFace {frontface:#x}\ngl glBegin 4\ngl glColor3f 1 0 0\n{vertices}gl glEnd\nglread 8 8 1 1 0x1908 0x1401 4\nglerr"
                );
                let out = gl_law_run(&body);
                // The first order is clockwise in window coordinates because the viewport turns
                // device y downward; reversing it makes the other facingness.
                let window_cw = reverse;
                let front = (window_cw && frontface == 0x900) || (!window_cw && frontface == 0x901);
                let culled = cull == 0x408 || (cull == 0x404 && front) || (cull == 0x405 && !front);
                let want = if culled { "read 000000ff" } else { "read ff0000ff" };
                assert_eq!(&out[1..], [want, "glerr 0"], "frontface {frontface:#x} cull {cull:#x} reverse {reverse}");
            }
        }
    }
}

proptest! {
    #[test]
    fn light_translation_scales_with_the_homogeneous_component(
        light in 0x4000..=0x4007u32, x in -16..=16i32, y in -16..=16i32, z in -16..=16i32,
        tx in -16..=16i32, ty in -16..=16i32, tz in -16..=16i32, w in -1..=1i32,
    ) {
        let input = format!("case light-translation
glctx 32 choose 0x38 0 32 0 0 32 8
gl glTranslatef {tx} {ty} {tz}
glp glLightfv ii {light} 0x1203 f {x} {y} {z} {w}
gl glLoadIdentity
glq glGetLightfv ii {light} 0x1203 f 4
glerr
end
");
        let cases = kikizake::case::parse_cases(&input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        let position = format!("q {} {} {} {w}", x + tx * w, y + ty * w, z + tz * w);
        prop_assert_eq!(&output[1..], [position, "glerr 0".into()]);
    }
}

#[test]
fn light_powers_use_the_measured_table_entries() {
    let head = "case power
glctx 32 choose 0x38 0 32 0 0 32 8
gl glEnable 0xb50
gl glEnable 0x4000
glp glLightModelfv i 0xb53 f 0 0 0 1
";
    let start = "glp glFeedbackBuffer ii 64 0x602 obuf
glr glRenderMode i i 0x1c01
gl glBegin 0
";
    let end = "gl glEnd
glr glRenderMode i i 0x1c00
";
    for (exponent, inputs, expected) in [
        (1, [0.00049, 0.0005, 0.002459804], ["0", "0.000500000082", "0.00441960851"]),
        (3, [0.125, 0.25, 0.5], ["0.0020148959", "0.0154484417", "0.12633729"]),
        (16, [0.5, 0.9238795, 1.02], ["0", "0.284140676", "1"]),
    ] {
        let mut input = format!("{head}glp glMaterialfv ii 0x408 0x1201 f 0 0 0 1\n\
glp glMaterialfv ii 0x408 0x1202 f 1 1 1 1\ngl glMaterialf 0x408 0x1601 {exponent}\n{start}");
        use std::fmt::Write;
        for normal in inputs {
            writeln!(&mut input, "gl glNormal3f 0 0 {normal}\ngl glVertex3f 0 0 0").unwrap();
        }
        write!(&mut input, "{end}globuf f 24\nend\n").unwrap();
        let mut words = String::from("obuf");
        for color in expected {
            write!(&mut words, " 1793 8 8 0.5 {color} {color} {color} 1").unwrap();
        }
        let cases = kikizake::case::parse_cases(&input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        assert_eq!(&output[1..], ["ret 0".into(), "ret 24".into(), words]);
    }
    let spotlight = format!("{head}glp glMaterialfv ii 0x408 0x1201 f 1 1 1 1\n\
glp glLightfv ii 0x4000 0x1203 f 0 0 1 1\nglp glLightfv ii 0x4000 0x1204 f 1 0 -1\n\
gl glLightf 0x4000 0x1206 80\ngl glLightf 0x4000 0x1205 8\n\
gl glNormal3f 0 0 1\n{start}gl glVertex3f 0 0 0\n{end}globuf f 8\nend\n");
    let cases = kikizake::case::parse_cases(&spotlight);
    let output = kikizake::model::run_case(&cases[0]).unwrap();
    assert_eq!(&output[1..], ["ret 0", "ret 8", "obuf 1793 8 8 0.5 0.0621262342 0.0621262342 0.0621262342 1"]);
}

#[test]
fn color_index_lighting_uses_material_indices() {
    let cases = kikizake::case::parse_cases("case light-index
glctx 8 choose 0x38 1 8 0 0 0 0
glget i 0xc30 1
gl glEnable 0xb50
glp glMaterialfv ii 0x408 0x1603 f 12 100 200
glp glLightfv ii 0x4000 0x1201 f 0.5 0 0 1
glp glLightfv ii 0x4000 0x1202 f 0 0 0.5 1
gl glMaterialf 0x408 0x1601 1
glp glFeedbackBuffer ii 64 0x602 obuf
glr glRenderMode i i 0x1c01
gl glBegin 0
gl glNormal3f 0 0 1
gl glVertex3f 0 0 0
gl glEnd
glr glRenderMode i i 0x1c00
globuf f 5
gl glEnable 0x4000
glr glRenderMode i i 0x1c01
gl glBegin 0
gl glNormal3f 0 0 1
gl glVertex3f 0 0 0
gl glNormal3f 0 0 0.5
gl glVertex3f 0 0 0
gl glNormal3f 0 0 -1
gl glVertex3f 0 0 0
gl glEnd
glr glRenderMode i i 0x1c00
globuf f 15
glerr
end
");
    let expected: &[&[&str]] = &[
        &["get c30 = 1", "ret 0", "ret 5", "obuf 1793 8 8 0.5 12", "ret 0", "ret 15", "obuf 1793 8 8 0.5 34.814003 1793 8 8 0.5 23.5714417 1793 8 8 0.5 12", "glerr 0"],
    ];
    for (case, &expected) in zip_eq(&cases, expected) {
        let output = kikizake::model::run_case(case).unwrap();
        assert_eq!(&output[1..], expected, "{}", case.name);
    }
}

#[test]
fn integer_lighting_vectors_and_rejected_scalar_updates_match_windows() {
    let cases = kikizake::case::parse_cases("case light-integer-vectors
glctx 32 choose 0x38 0 32 0 0 32 8
glp glLightiv ii 0x4005 0x1201 i -2147483648 -1 0 2147483647
glq glGetLightfv ii 0x4005 0x1201 f 4
glq glGetLightiv ii 0x4005 0x1201 i 4
glp glLightiv ii 0x4005 0x1204 i 2 -3 1
glq glGetLightfv ii 0x4005 0x1204 f 3
glp glLightModeliv i 0xb53 i -2147483648 -1 0 2147483647
glget f 0xb53 4
glget i 0xb53 4
glp glLightModeliv i 0xb51 i -2
glget i 0xb51 1
glp glLightModeliv i 0xb52 i 0
glget i 0xb52 1
glp glMaterialiv ii 0x408 0x1602 i -2147483648 -1 0 2147483647
glq glGetMaterialfv ii 0x405 0x1200 f 4
glq glGetMaterialfv ii 0x404 0x1201 f 4
glq glGetMaterialiv ii 0x405 0x1201 i 4
glerr
end
case light-vector-bounds
glctx 32 choose 0x38 0 32 0 0 32 8
glp glLightfv ii 0x4000 0x1203 obuf
glq glGetLightfv ii 0x4000 0x1203 f 4
glp glLightfv ii 0x4001 0x1205 f 64
glp glLightfv ii 0x4001 0x1205 f 129
glerr
glq glGetLightfv ii 0x4001 0x1205 f 1
glp glLightfv ii 0x4001 0x1209 f 0.5
glp glLightfv ii 0x4001 0x1209 f -1
glerr
glq glGetLightfv ii 0x4001 0x1209 f 1
glp glLightfv ii 0x4001 0x1206 f 90
glp glLightfv ii 0x4001 0x1206 f 179
glerr
glq glGetLightfv ii 0x4001 0x1206 f 1
glerr
end
");
    let expected: &[&[&str]] = &[
        &["q -1.0000006 -2.32830782e-10 2.32830782e-10 1.0000006", "q -2147483648 -1 0 -2147483648", "q 2 -3 1", "get b53 = bf800005 af800005 2f800005 3f800005", "get b53 = -2147483648 -1 0 -2147483648", "get b51 = 1", "get b52 = 0", "q -1.00000048 -2.32830755e-10 2.32830755e-10 1.00000048", "q -1.00000048 -2.32830755e-10 2.32830755e-10 1.00000048", "q -2147483520 -1 0 2147483520", "glerr 0"],
        &["q -107374176 -107374176 -107374176 -107374176", "glerr 501", "q 64", "glerr 501", "q 0.5", "glerr 501", "q 90", "glerr 0"],
    ];
    for (case, &expected) in zip_eq(&cases, expected) {
        let output = kikizake::model::run_case(case).unwrap();
        assert_eq!(&output[1..], expected, "{}", case.name);
    }
}

#[test]
fn lighting_normalizes_after_transform_and_retains_normals_for_singular_matrices() {
    for (scale_y, normalize, color) in [
        (0, "glDisable", "0.75000006"),
        (0, "glEnable", "1"),
        (1, "glDisable", "0.37500003"),
        (1, "glEnable", "1"),
    ] {
        let input = format!("case normal
glctx 32 choose 0x38 0 32 0 0 32 8
gl glEnable 0xb50
gl glEnable 0x4000
glp glLightModelfv i 0xb53 f 0 0 0 1
glp glMaterialfv ii 0x408 0x1201 f 1 1 1 1
gl glScalef 1 {scale_y} 2
gl {normalize} 0xba1
gl glNormal3f 0 0 0.75
glp glFeedbackBuffer ii 64 0x602 obuf
glr glRenderMode i i 0x1c01
gl glBegin 0
gl glVertex3f 0 0 0
gl glEnd
glr glRenderMode i i 0x1c00
globuf f 8
end
");
        let cases = kikizake::case::parse_cases(&input);
        let output = kikizake::model::run_case(&cases[0]).unwrap();
        assert_eq!(&output[1..], ["ret 0".into(), "ret 8".into(), format!("obuf 1793 8 8 0.5 {color} {color} {color} 1")]);
    }
}

fn gl_law_run(body: &str) -> Vec<String> {
    let text = format!("case law\nglctx 32 choose 0x38 0 32 0 0 32 8\n{body}\nend\n");
    let case = kikizake::case::parse_cases(&text);
    kikizake::model::run_case(&case[0]).unwrap()
}

/// the default viewport transform of a w-1 clip position to raster coordinates, replicated
/// from the measured rule in float32 (half sizes less 1/256, the raster bias): the antialiased
/// polygon oracle tests share it
fn aa_raster(x: f32, y: f32) -> kikizake::model::opengl::tri::Raster {
    use kikizake::model::opengl::tri;
    let eps = 1.0f32 / 256.0;
    let (sx, sy) = (8.0f32 - eps, -(8.0f32 - eps));
    let (ox, oy) = ((0.0f32 + 8.0) + tri::RASTER_BIAS, (16.0f32 - (0.0 + 8.0)) + tri::RASTER_BIAS);
    let inv = 1.0f32 / 1.0f32;
    tri::Raster([(x * sx) * inv + ox, (y * sy) * inv + oy])
}

/// every server-side capability accepted by glEnable/glDisable flips its glIsEnabled answer;
/// client-array selectors and other names are invalid for both entry points.
#[test]
fn capability_enable_disable_and_query_table_is_exhaustive() {
    for &cap in kikizake::model::opengl::CAPS {
        if (0x8074..=0x8079).contains(&cap) {
            continue;
        }
        let out = gl_law_run(&format!("gl glEnable {cap:#x}\nglisen {cap:#x}\nglerr\ngl glDisable {cap:#x}\nglisen {cap:#x}\nglerr"));
        assert_eq!(&out[1..], [
            format!("isen {cap:x} = 1"), "glerr 0".to_string(),
            format!("isen {cap:x} = 0"), "glerr 0".to_string(),
        ], "cap {cap:#x}");
    }
    for bad in [0u32, 0xffff, 0x8074, 0x8079] {
        for name in ["glEnable", "glDisable"] {
            let out = gl_law_run(&format!("gl {name} {bad:#x}\nglerr\nglisen {bad:#x}\nglerr"));
            let query_error = if (0x8074..=0x8079).contains(&bad) { "glerr 0" } else { "glerr 500" };
            assert_eq!(&out[1..], ["glerr 500", &format!("isen {bad:x} = 0"), query_error], "{name} {bad:#x}");
        }
    }
}


fn reference_blend_bytes(f: (u32, u32), s: [u32; 4], d: [u32; 4], dst_alpha: Option<u32>) -> [u32; 4] {
    let n = if dst_alpha.is_some() { 4 } else { 3 };
    let mut out = [0u32; 4];
    if f == (SRC_ALPHA, ONE_MINUS_SRC_ALPHA) && dst_alpha.is_none() {
        let a = s[3] as i64;
        for k in 0..n {
            let v = (((s[k] as i64 - 1).max(0) * (a - 1)) >> 8) + ((d[k] as i64 * (256 - a)) >> 8);
            out[k] = v.clamp(0, 255) as u32;
        }
        return out;
    }
    let da = dst_alpha.unwrap_or(255);
    let inv = 1f32 / 255f32;
    let factor = |which: u32, v: u32, k: usize| {
        let v = v as f32;
        let x = match which {
            ZERO => return 0.0,
            ONE => return v,
            ONE_MINUS_DST_ALPHA if dst_alpha.is_none() => return 0.0,
            DST_ALPHA if dst_alpha.is_none() => return v,
            DST_ALPHA | ONE_MINUS_DST_ALPHA => da,
            SRC_ALPHA_SATURATE if k == 3 => return v,
            SRC_COLOR | ONE_MINUS_SRC_COLOR => s[k],
            SRC_ALPHA | ONE_MINUS_SRC_ALPHA => s[3],
            DST_COLOR | ONE_MINUS_DST_COLOR => d[k],
            _ => return v * (s[3] as f32 * inv).min(1.0 - da as f32 * inv),
        };
        match which {
            ONE_MINUS_SRC_COLOR | ONE_MINUS_SRC_ALPHA | ONE_MINUS_DST_COLOR | ONE_MINUS_DST_ALPHA => v * (1.0 - x as f32 * inv),
            SRC_ALPHA | DST_ALPHA => v * (x as f32 * inv),
            _ => (v * x as f32) * inv,
        }
    };
    for k in 0..n {
        out[k] = (factor(f.1, d[k], k) + factor(f.0, s[k], k)).floor().clamp(0.0, 255.0) as u32;
    }
    out
}

/// Byte-domain blending is exact over a boundary lattice for every valid source/destination
/// factor pair, both with and without destination alpha. The lattice hits zero, one, midpoint,
/// just past midpoint, almost full and full bytes; the reference above is written directly in
/// channel/factor terms rather than calling the model's blend routine.
#[test]
fn blend_byte_tables_match_independent_reference_exhaustively() {
    let srcs = [0u32, 1, 0x302, 0x303, 0x304, 0x305, 0x306, 0x307, 0x308];
    let dsts = [0u32, 1, 0x302, 0x303, 0x304, 0x305];
    let bytes = [0u32, 1, 127, 128, 254, 255];
    for &sf in &srcs {
        for &df in &dsts {
            for &sc in &bytes {
                for &sa in &bytes {
                    for &dc in &bytes {
                        for &da in &bytes {
                            let s = [sc, 255 - sc, sc.rotate_left(1), sa];
                            let d = [dc, 255 - dc, dc.rotate_left(1), da];
                            for has_alpha in [false, true] {
                                let alpha = has_alpha.then_some(da);
                                assert_eq!(
                                    blend_bytes((sf, df), s, d, alpha),
                                    reference_blend_bytes((sf, df), s, d, alpha),
                                    "factor {sf:#x}/{df:#x} s {s:?} d {d:?} alpha {alpha:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}


/// Ctx::blend first rounds the floating source into bytes, delegates to the byte-domain factor
/// table proven above, and supplies destination alpha exactly when the pixel format has alpha
/// bits. This checks the full dispatcher boundary lattice for both format shapes.
#[test]
fn blend_apply_source_rounding_and_destination_alpha_are_exact() {
    use kikizake::model::opengl::{Ctx, Pfd};
    let srcs = [0u32, 1, 0x302, 0x303, 0x304, 0x305, 0x306, 0x307, 0x308];
    let dsts = [0u32, 1, 0x302, 0x303, 0x304, 0x305];
    let components = [0.0f32, 1.0 / 255.0, 0.25, 0.5, 0.5019608, 0.75, 1.0];
    let bytes = [0u32, 1, 127, 128, 254, 255];
    for alpha_bits in [0u32, 8] {
        let pf = Pfd {
            flags: 0, ty: 0, color: 32,
            rgba: [(8, 16), (8, 8), (8, 0), (alpha_bits, 0)],
            accum: 0, accum_rgba: [0; 4], depth: 32, stencil: 8,
        };
        let mut ctx = Ctx::new(pf, 32);
        for &sf in &srcs {
            for &df in &dsts {
                ctx.blend = (sf, df);
                for &sc in &components {
                    for &sa in &components {
                        for &dc in &bytes {
                            for &da in &bytes {
                                let c = [sc, 1.0 - sc, sc, sa];
                                let d = [dc, 255 - dc, dc.rotate_left(1), da];
                                let s = c.map(|v| (v * 255.0 + 0.5).floor() as u32);
                                let alpha = (alpha_bits != 0).then_some(d[3]);
                                let want = reference_blend_bytes((sf, df), s, d, alpha);
                                assert_eq!(ctx.blend(c, d, None).unwrap(), want,
                                    "alpha_bits {alpha_bits} factor {sf:#x}/{df:#x} c {c:?} d {d:?}");
                            }
                        }
                    }
                }
            }
        }
    }
}


fn reference_small_blend_factor(f: u32, s: f64, sa: f64, d: f64, da: f64) -> f64 {
    match f {
        ZERO => 0.0,
        ONE => 1.0,
        SRC_COLOR => s,
        ONE_MINUS_SRC_COLOR => 1.0 - s,
        SRC_ALPHA => sa,
        ONE_MINUS_SRC_ALPHA => 1.0 - sa,
        DST_ALPHA => da,
        ONE_MINUS_DST_ALPHA => 1.0 - da,
        DST_COLOR => d,
        ONE_MINUS_DST_COLOR => 1.0 - d,
        _ => sa.min(1.0 - da),
    }
}

/// On 5-bit channels, blending normalizes the byte-rounded source and the raw small-channel
/// destination, applies the floating factor pair, then truncates after either one half or the
/// ordered-dither threshold. The finite lattice crosses all factor kinds, source rounding points,
/// destination levels, and both dither biases.
#[test]
fn small_channel_blend_tables_match_independent_reference() {
    use kikizake::model::opengl::{Ctx, Pfd};
    let pf = Pfd {
        flags: 0, ty: 0, color: 16,
        rgba: [(5, 10), (5, 5), (5, 0), (0, 0)],
        accum: 0, accum_rgba: [0; 4], depth: 16, stencil: 8,
    };
    let mut ctx = Ctx::new(pf, 16);
    let srcs = [0u32, 1, 0x302, 0x303, 0x304, 0x305, 0x306, 0x307, 0x308];
    let dsts = [0u32, 1, 0x302, 0x303, 0x304, 0x305];
    let cs = [0.0f32, 1.0 / 255.0, 0.25, 0.5, 0.75, 1.0];
    let ds = [0u32, 1, 15, 16, 30, 31];
    for &sf in &srcs {
        for &df in &dsts {
            ctx.blend = (sf, df);
            for &cv in &cs {
                for &av in &cs {
                    for &dv in &ds {
                        for bias in [None, Some(0.03125f32), Some(0.96875)] {
                            let c = [cv, 1.0 - cv, cv, av];
                            let d = [dv, 31 - dv, dv, 0];
                            let got = ctx.blend(c, d, bias).unwrap();
                            let dc = [(d[0] as f64) / 31.0, (d[1] as f64) / 31.0, (d[2] as f64) / 31.0, 1.0];
                            let mut want = [0u32; 4];
                            for k in 0..3 {
                                let sv = ((c[k] * 255.0 + 0.5).floor() as f64) / 255.0;
                                let sa = ((c[3] * 255.0 + 0.5).floor() as f64) / 255.0;
                                let x = sv * reference_small_blend_factor(sf, sv, sa, dc[k], dc[3])
                                    + dc[k] * reference_small_blend_factor(df, sv, sa, dc[k], dc[3]);
                                want[k] = (x.clamp(0.0, 1.0) * 31.0 + f64::from(bias.unwrap_or(0.5))).floor() as u32;
                            }
                            assert_eq!(got, want, "factor {sf:#x}/{df:#x} c {c:?} d {d:?} bias {bias:?}");
                        }
                    }
                }
            }
        }
    }
}


fn raster_ndc(i: usize) -> String {
    format!("{}", -1.0f64 + i as f64 / 8.0)
}

/// The stencil comparison masks both sides before applying the comparison. A failing fragment
/// applies the fail operation (REPLACE here), while a passing one leaves the pixel through the
/// KEEP z-pass operation. Every comparison function is checked over reference, mask, and stored
/// value boundary lattices, batching the independent pixels of the 16x16 test window.
#[test]
fn stencil_test_comparison_table_is_exact() {
    let funcs = [0x200u32, 0x201, 0x202, 0x203, 0x204, 0x205, 0x206, 0x207];
    let refs = [0u32, 1, 15, 16, 0x5a, 127, 128, 255];
    let masks = [0xffu32, 0x0f, 0x80, 0x55];
    let initials = [0u32, 1, 15, 16, 127, 128, 255];
    let cmp = |f: u32, a: u32, b: u32| match f {
        0x200 => false,
        0x201 => a < b,
        0x202 => a == b,
        0x203 => a <= b,
        0x204 => a > b,
        0x205 => a != b,
        0x206 => a >= b,
        _ => true,
    };
    for &initial in &initials {
        let mut body = format!(
            "gl glEnable 0xb90\ngl glClearStencil {initial}\ngl glClear 0x400\n"
        );
        let mut cases = Vec::new();
        for &func in &funcs {
            for &rf in &refs {
                for &mask in &masks {
                    if cases.len() == 256 { break; }
                    let n = cases.len();
                    let (x, y) = (n % 16, n / 16);
                    cases.push((x, y, func, rf, mask));
                }
            }
        }
        for &(x, y, func, rf, mask) in &cases {
            body.push_str(&format!(
                "gl glStencilFunc {func:#x} {rf} {mask:#x}\ngl glStencilOp 0x1e01 0x1e00 0x1e00\ngl glRasterPos2f {} {}\ngldraw 1 1 0x1907 0x1401 19 3\n",
                raster_ndc(x), raster_ndc(y)
            ));
        }
        body.push_str("glread 0 0 16 16 0x1901 0x1401 256\nglerr");
        let out = gl_law_run(&body);
        assert_eq!(out.last().unwrap(), "glerr 0");
        let gothex = out[out.len() - 2].strip_prefix("read ").unwrap().to_string();
        let mut want = vec![initial; 256];
        for &(x, y, func, rf, mask) in &cases {
            let pass = cmp(func, rf & mask, initial & mask);
            want[y * 16 + x] = if pass { initial } else { rf };
        }
        let wanthex: String = want.iter().map(|v| format!("{v:02x}")).collect();
        assert_eq!(gothex, wanthex, "initial {initial}");
    }
}

/// Each stencil operation computes its replacement independently of the comparison machinery:
/// KEEP, ZERO, REPLACE with the clamped reference, saturating INCR/DECR, and bit inversion, all
/// merged through glStencilMask. The lattice covers zero, one, middle, high-bit, almost-full,
/// full values and write masks including zero.
#[test]
fn stencil_operation_results_and_write_masks_are_exact() {
    let ops = [0x1e00u32, 0, 0x1e01, 0x1e02, 0x1e03, 0x150a];
    let refs = [0u32, 1, 0x5a, 255];
    let initials = [0u32, 1, 127, 128, 254, 255];
    let masks = [0xffu32, 0x0f, 0x80, 0x55, 0];
    for &initial in &initials {
        for &write_mask in &masks {
            let mut body = format!(
                "gl glEnable 0xb90\ngl glClearStencil {initial}\ngl glClear 0x400\n"
            );
            let mut cases = Vec::new();
            for &op in &ops {
                for &rf in &refs {
                    let n = cases.len();
                    cases.push((n % 16, n / 16, op, rf));
                }
            }
            for &(x, y, op, rf) in &cases {
                body.push_str(&format!(
                    "gl glStencilFunc 0x207 {rf} 0xff\ngl glStencilMask {write_mask:#x}\ngl glStencilOp 0x1e00 0x1e00 {op:#x}\ngl glRasterPos2f {} {}\ngldraw 1 1 0x1907 0x1401 19 3\n",
                    raster_ndc(x), raster_ndc(y)
                ));
            }
            body.push_str("glread 0 0 16 16 0x1901 0x1401 256\nglerr");
            let out = gl_law_run(&body);
            assert_eq!(out.last().unwrap(), "glerr 0");
            let gothex = out[out.len() - 2].strip_prefix("read ").unwrap().to_string();
            let mut want = vec![initial; 256];
            for &(x, y, op, rf) in &cases {
                let replacement = match op {
                    0x1e00 => initial,
                    0 => 0,
                    0x1e01 => rf,
                    0x1e02 => (initial + 1).min(255),
                    0x1e03 => initial.saturating_sub(1),
                    _ => !initial & 0xff,
                };
                want[y * 16 + x] = (initial & !write_mask) | (replacement & write_mask);
            }
            let wanthex: String = want.iter().map(|v| format!("{v:02x}")).collect();
            assert_eq!(gothex, wanthex, "initial {initial} write_mask {write_mask:#x}");
        }
    }
}


fn reference_read_from_float(c: f32, t: u32) -> Vec<u8> {
    match t {
        UNSIGNED_BYTE => vec![(c * 255.0 + 0.5).floor() as u8],
        BYTE => vec![(c * 127.5).floor() as i8 as u8],
        UNSIGNED_SHORT => ((c * 65535.0).floor() as u16).to_le_bytes().to_vec(),
        SHORT => ((c * 32767.5).floor() as i16).to_le_bytes().to_vec(),
        UNSIGNED_INT => ((c * 4_294_964_992.0) as u32).to_le_bytes().to_vec(),
        INT => ((c * 2_147_482_496.0) as i32).to_le_bytes().to_vec(),
        _ => c.to_le_bytes().to_vec(),
    }
}

/// ReadPixels element conversion is byte-exact for every type over exact representable grid
/// points, half-grid rounding boundaries, values outside 0..1, and non-finite inputs. The
/// reference performs the arithmetic independently in type units rather than calling the model.
#[test]
fn read_float_type_conversion_table_is_exact() {
    use kikizake::model::opengl::from_float;
    let types = [0x1400u32, 0x1401, 0x1402, 0x1403, 0x1404, 0x1405, 0x1406];
    let mut values = vec![-1.0f32, -0.5, 0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY];
    for n in 0..=255u32 {
        values.push(n as f32 / 255.0);
        if n < 255 {
            values.push((n as f32 + 0.5) / 255.0);
        }
    }
    for n in [0u32, 1, 127, 128, 255, 256, 32767, 32768, 65534, 65535] {
        values.push(n as f32 / 65535.0);
    }
    values.sort_by(f32::total_cmp);
    values.dedup_by(|a, b| a.to_bits() == b.to_bits());
    for &t in &types {
        for &c in &values {
            assert_eq!(from_float(c, t), reference_read_from_float(c, t), "type {t:#x} c {c}");
        }
    }
}


fn reference_clear_depth_bits(z: f64, bits: u32) -> u32 {
    if bits == 16 {
        ((z.clamp(0.0, 1.0) * 32767.0) as u32) << 1
    } else {
        ((z.clamp(0.0, 1.0) * 2_147_483_647.0) as u32) << 1
    }
}

/// Depth reads expose the raw stored words for UNSIGNED_INT/SHORT where those types fit, and
/// otherwise normalize the stored value by the depth format's exact divisor before the ordinary
/// read-element conversion. This checks both depth widths, every accepted scalar type, and a
/// lattice hitting zero, quarter, half, three-quarter and full depth.
#[test]
fn depth_read_type_tables_are_exact() {
    let types = [
        (0x1400u32, 1usize), (0x1401, 1), (0x1402, 2), (0x1403, 2),
        (0x1404, 4), (0x1405, 4), (0x1406, 4),
    ];
    for &(z, name) in &[(0.0f64, "0"), (0.25, "0.25"), (0.5, "0.5"), (0.75, "0.75"), (1.0, "1")] {
        for bits in [16u32, 32] {
            let d = reference_clear_depth_bits(z, bits);
            let mut body = format!("gl glClearDepth {name}\ngl glClear 0x100\n");
            for &(t, size) in &types {
                body.push_str(&format!("glread 0 0 1 1 0x1902 {t:#x} {size}\n"));
            }
            body.push_str("glerr");
            let out = if bits == 16 { gl16_law_run(&body) } else { gl_law_run(&body) };
            assert_eq!(out.last().unwrap(), "glerr 0");
            let mut want = Vec::new();
            for &(t, _) in &types {
                let bytes = match (bits, t) {
                    (32, 0x1405) => d.to_le_bytes().to_vec(),
                    (16, 0x1405) => (d << 16).to_le_bytes().to_vec(),
                    (16, 0x1403) => (d as u16).to_le_bytes().to_vec(),
                    (32, 0x1403) => ((d >> 16) as u16).to_le_bytes().to_vec(),
                    (16, _) => reference_read_from_float(d as f32 / 65534.0, t),
                    (32, _) => reference_read_from_float((d as f64 / 4_294_967_296.0) as f32, t),
                    _ => unreachable!(),
                };
                want.push(format!("read {}", bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()));
            }
            assert_eq!(&out[1..out.len() - 1], want.as_slice(), "z {z} bits {bits}");
        }
    }
}


/// GL_LUMINANCE reads sum the three stored color channels as floats, clamp the sum at one, and
/// then use the ordinary element conversion. The source bytes are themselves read back first so
/// the lattice is exact even where command-line floats do not land on byte boundaries.
#[test]
fn luminance_read_sums_stored_channels_exactly() {
    let types = [
        (0x1400u32, 1usize), (0x1401, 1), (0x1402, 2), (0x1403, 2),
        (0x1404, 4), (0x1405, 4), (0x1406, 4),
    ];
    for &(r, g, b) in &[(0.0f64, 0.0, 0.0), (0.2, 0.2, 0.2), (0.5, 0.4, 0.3), (0.8, 0.7, 0.6), (1.0, 1.0, 1.0)] {
        let mut body = format!("gl glClearColor {r} {g} {b} 1\ngl glClear 0x4000\nglread 0 0 1 1 0x1908 0x1401 4\n");
        for &(t, size) in &types {
            body.push_str(&format!("glread 0 0 1 1 0x1909 {t:#x} {size}\n"));
        }
        body.push_str("glerr");
        let out = gl_law_run(&body);
        assert_eq!(out.last().unwrap(), "glerr 0");
        let rgba = out[1].strip_prefix("read ").unwrap();
        let rb = u8::from_str_radix(&rgba[0..2], 16).unwrap();
        let gb = u8::from_str_radix(&rgba[2..4], 16).unwrap();
        let bb = u8::from_str_radix(&rgba[4..6], 16).unwrap();
        let inv = 1.0f32 / 255.0;
        let lum = (rb as f32 * inv + gb as f32 * inv + bb as f32 * inv).min(1.0);
        let mut want = Vec::new();
        for &(t, _) in &types {
            want.push(format!("read {}", hex(&reference_read_from_float(lum, t))));
        }
        assert_eq!(&out[2..out.len() - 1], want.as_slice(), "rgb {r},{g},{b} bytes {rb},{gb},{bb}");
    }
}

/// Reads outside the 16x16 window leave the caller's bytes untouched, per pixel, wherever the
/// rectangle straddles. The enumeration crosses every window edge: positions in -2..16 around
/// both bounds x sizes 1..3, each rectangle checked against an independent row-major oracle —
/// the runner primes the buffer with cc, inside pixels carry the clear color, outside bytes
/// stay cc.
#[test]
fn reads_outside_window_leave_output_bytes_untouched() {
    let pos = [-2i32, -1, 0, 8, 15, 16];
    let sizes = [1i32, 2, 3];
    let mut body = String::from("gl glClearColor 1 0 0 1\ngl glClear 0x4000\n");
    let mut rects = Vec::new();
    for &x in &pos {
        for &y in &pos {
            for &w in &sizes {
                for &h in &sizes {
                    rects.push((x, y, w, h));
                    body += &format!("glread {x} {y} {w} {h} 0x1908 0x1401 {}\n", w * h * 4);
                }
            }
        }
    }
    body += "glerr";
    let out = gl_law_run(&body);
    let reads: Vec<&str> = out.iter().filter_map(|l| l.strip_prefix("read ")).collect();
    assert_eq!(reads.len(), rects.len(), "{out:?}");
    for (&(x, y, w, h), got) in zip_eq(rects.iter(), &reads) {
        let mut want = String::new();
        for py in y..y + h {
            for px in x..x + w {
                want += if (0..16).contains(&px) && (0..16).contains(&py) { "ff0000ff" } else { "cccccccc" };
            }
        }
        assert_eq!(&want, got, "rect {x} {y} {w} {h}");
    }
}

/// When pixel-pack layout places a row outside the executor buffer, elements outside it are
/// skipped but elements inside it are still written normally. The enumeration covers the pack
/// row lengths 0 (the width), exact, one wider and far beyond the answer buffer, each checked
/// against an independent element-position oracle.
#[test]
fn read_buffer_bounds_skip_only_out_of_bounds_elements() {
    let mut out = Vec::new();
    for rowlen in [0i32, 2, 3, 4096] {
        let body = format!(
            "gl glPixelStorei 0xd02 {rowlen}\ngl glClearColor 1 0 0 1\ngl glClear 0x4000\nglread 0 0 2 2 0x1908 0x1401 16\nglerr"
        );
        out.push((rowlen, gl_law_run(&body)));
    }
    for (rowlen, lines) in &out {
        let got = lines[1].strip_prefix("read ").unwrap();
        let stride = if *rowlen == 0 { 2 } else { *rowlen };
        let mut buffer = ["cccccccc"; 4];
        for e in 0..4i32 {
            let (px, py) = (e % 2, e / 2);
            let pos = py * stride + px;
            if pos < 4 {
                buffer[pos as usize] = "ff0000ff";
            }
        }
        let want = buffer.concat();
        assert_eq!(&want, got, "rowlen {rowlen}");
    }
}

/// Stencil reads expose the stored integer index in every scalar type. Signed types keep only
/// the low 7/15/31 bits; unsigned types keep the full low machine word; FLOAT is the integer
/// exactly converted to f32.
#[test]
fn stencil_read_type_table_is_exact() {
    let types = [
        (0x1400u32, 1usize), (0x1401, 1), (0x1402, 2), (0x1403, 2),
        (0x1404, 4), (0x1405, 4), (0x1406, 4),
    ];
    for value in [0u32, 1, 0x7f, 0x80, 0xff] {
        let mut body = format!("gl glClearStencil {value}\ngl glClear 0x400\n");
        for &(t, size) in &types {
            body.push_str(&format!("glread 0 0 1 1 0x1901 {t:#x} {size}\n"));
        }
        body.push_str("glerr");
        let out = gl_law_run(&body);
        assert_eq!(out.last().unwrap(), "glerr 0");
        let mut want = Vec::new();
        for &(t, _) in &types {
            let masked = match t {
                0x1400 => value & 0x7f,
                0x1402 => value & 0x7fff,
                0x1404 => value & 0x7fff_ffff,
                _ => value,
            };
            let bytes = match t {
                0x1400 | 0x1401 => vec![masked as u8],
                0x1402 | 0x1403 => (masked as u16).to_le_bytes().to_vec(),
                0x1406 => (masked as f32).to_le_bytes().to_vec(),
                _ => (masked as u32).to_le_bytes().to_vec(),
            };
            want.push(format!("read {}", hex(&bytes)));
        }
        assert_eq!(&out[1..out.len() - 1], want.as_slice(), "stencil {value}");
    }
}

/// GL_BITMAP is not a scalar color-image read type: for color, luminance and depth formats the
/// call is GL_INVALID_OPERATION and leaves the output buffer untouched.
#[test]
fn bitmap_type_is_rejected_for_non_index_reads() {
    for format in [0x1903u32, 0x1907, 0x1908, 0x1909, 0x190a, 0x1902] {
        let out = gl_law_run(&format!("glread 0 0 1 1 {format:#x} 0x1a00 1\nglerr"));
        assert_eq!(&out[1..], ["read cc", "glerr 502"], "format {format:#x}");
    }
}


/// The pixel-format dispatch of glReadPixels selects channels in exactly the table order:
/// single color channels, RGB/RGBA, luminance and luminance-alpha, and the reversed BGR/BGRA
/// extension orders. Quarter-step clear colors give exact byte boundaries.
#[test]
fn read_format_component_order_table_is_exact() {
    let formats = [
        (0x1903u32, "40"),
        (0x1904, "80"),
        (0x1905, "c0"),
        (0x1906, "ff"),
        (0x1907, "4080c0"),
        (0x1908, "4080c0ff"),
        (0x80e0, "c08040"),
        (0x80e1, "c08040ff"),
    ];
    let mut body = String::from("gl glClearColor 0.2509804 0.5019608 0.7529412 1\ngl glClear 0x4000\n");
    for &(f, _) in &formats {
        let comps = match f { 0x1903 | 0x1904 | 0x1905 | 0x1906 => 1, 0x1907 | 0x80e0 => 3, _ => 4 };
        body.push_str(&format!("glread 0 0 1 1 {f:#x} 0x1401 {comps}\n"));
    }
    body.push_str("glerr");
    let out = gl_law_run(&body);
    assert_eq!(out.last().unwrap(), "glerr 0");
    let want: Vec<String> = formats.iter().map(|(_, h)| format!("read {h}")).collect();
    assert_eq!(&out[1..out.len() - 1], want.as_slice());
}


/// glDrawPixels' color-image formats place their input components in exactly the table order:
/// single channels, RGB/RGBA, reversed BGR/BGRA, and luminance expansion. UNSIGNED_BYTE input
/// avoids conversion ambiguity, so the readback is the byte-exact component dispatch.
#[test]
fn draw_format_component_order_table_is_exact() {
    let seed = 87i64;
    let bytes = generated_bytes(seed, 4);
    let formats = [
        0x1903u32, 0x1904, 0x1905, 0x1906, 0x1907, 0x1908, 0x1909, 0x190a, 0x80e0, 0x80e1,
    ];
    let mut body = String::new();
    for &f in &formats {
        body.push_str(&format!("gl glRasterPos2f -1 -1\ngldraw 1 1 {f:#x} 0x1401 {seed} 4\nglread 0 0 1 1 0x1908 0x1401 4\n"));
    }
    body.push_str("glerr");
    let out = gl_law_run(&body);
    assert_eq!(out.last().unwrap(), "glerr 0");
    let mut want = Vec::new();
    for &f in &formats {
        let px = match f {
            0x1903 => [bytes[0], 0, 0],
            0x1904 => [0, bytes[0], 0],
            0x1905 => [0, 0, bytes[0]],
            0x1906 => [0, 0, 0],
            0x1907 => [bytes[0], bytes[1], bytes[2]],
            0x1908 => [bytes[0], bytes[1], bytes[2]],
            0x1909 => [bytes[0], bytes[0], bytes[0]],
            0x190a => [bytes[0], bytes[0], bytes[0]],
            0x80e0 => [bytes[2], bytes[1], bytes[0]],
            0x80e1 => [bytes[2], bytes[1], bytes[0]],
            _ => unreachable!(),
        };
        want.push(format!("read {:02x}{:02x}{:02x}ff", px[0], px[1], px[2]));
    }
    assert_eq!(&out[1..out.len() - 1], want.as_slice(), "input {bytes:02x?}");
}


/// Stencil images write the integer element through the stencil write mask, leaving masked-out
/// bits of the previous value intact. The lattice crosses several initial values, masks, and
/// deterministic input byte patterns over independent window pixels.
#[test]
fn stencil_image_draw_write_mask_table_is_exact() {
    let seeds = [1i64, 2, 3, 77];
    let masks = [0xffu32, 0x0f, 0x80, 0x55, 0];
    for initial in [0u32, 0x55, 0xaa, 0xff] {
        let mut body = format!("gl glClearStencil {initial}\ngl glClear 0x400\n");
        let mut cases = Vec::new();
        for &seed in &seeds {
            for &mask in &masks {
                let n = cases.len();
                cases.push((n % 16, n / 16, seed, mask));
            }
        }
        for &(x, y, seed, mask) in &cases {
            body.push_str(&format!(
                "gl glStencilMask {mask:#x}\ngl glRasterPos2f {} {}\ngldraw 1 1 0x1901 0x1401 {seed} 1\n",
                raster_ndc(x), raster_ndc(y)
            ));
        }
        body.push_str("glread 0 0 16 16 0x1901 0x1401 256\nglerr");
        let out = gl_law_run(&body);
        assert_eq!(out.last().unwrap(), "glerr 0");
        let gothex = out[out.len() - 2].strip_prefix("read ").unwrap().to_string();
        let mut want = vec![initial; 256];
        for &(x, y, seed, mask) in &cases {
            let v = u32::from(generated_bytes(seed, 1)[0]);
            want[y * 16 + x] = (initial & !mask) | (v & mask);
        }
        let wanthex: String = want.iter().map(|v| format!("{v:02x}")).collect();
        assert_eq!(gothex, wanthex, "initial {initial}");
    }
}

fn reference_depth_element(b: &[u8], t: u32) -> u64 {
    let w = |n: usize| -> [u8; 4] {
        let mut x = [0u8; 4];
        x[..n].copy_from_slice(&b[..n]);
        x
    };
    let z: f32 = match t {
        0x1400 => (2.0 * f32::from(b[0] as i8) + 1.0) / 255.0,
        0x1401 => f32::from(b[0]) / 255.0,
        0x1402 => (2.0 * f32::from(i16::from_le_bytes([b[0], b[1]])) + 1.0) * (1.0 / 65535.0),
        0x1403 => f32::from(u16::from_le_bytes([b[0], b[1]])) / 65535.0,
        0x1404 => i32::from_le_bytes(w(4)) as f32 * (1.0 / 2_147_482_624.0),
        0x1405 => return u64::from(u32::from_le_bytes(w(4)) & !1),
        _ => f32::from_le_bytes(w(4)),
    };
    let z = if z.is_nan() { 0.0 } else { z.clamp(0.0, 1.0) };
    ((z * 2_147_483_648.0) as u64) << 1
}

/// Depth images convert every scalar element type by the depth-element table and write the
/// resulting fixed-point depth through the ordinary fragment depth path. UNSIGNED_INT is the raw
/// even-bit-cleared word; the other types normalize or convert to float before fixed conversion.
#[test]
fn depth_image_element_type_table_is_exact() {
    let types = [
        (0x1400u32, 1usize), (0x1401, 1), (0x1402, 2), (0x1403, 2),
        (0x1404, 4), (0x1405, 4), (0x1406, 4),
    ];
    for &(ty, size) in &types {
        for seed in [3i64, 77, 266] {
            let input = generated_bytes(seed, size);
            let body = format!(
                "gl glEnable 0xb71\ngl glDepthFunc 0x207\ngl glRasterPos2f -1 -1\ngldraw 1 1 0x1902 {ty:#x} {seed} {size}\nglread 0 0 1 1 0x1902 0x1405 4\nglerr"
            );
            let out = gl_law_run(&body);
            assert_eq!(out.last().unwrap(), "glerr 0");
            let want = (reference_depth_element(&input, ty) & 0xffff_ffff) as u32;
            let wanthex: String = want.to_le_bytes().iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(out[1], format!("read {wanthex}"), "type {ty:#x} seed {seed} input {input:02x?}");
        }
    }
}


/// GL_BITMAP index images expand each source bit to index zero or one in the selected bit order.
/// In color-index mode the fragments are visible as color indices; as stencil indices the same
/// bits write stencil zero or one. Byte-aligned rows isolate the bit ordering from row padding.
#[test]
fn bitmap_index_bit_order_and_target_tables_are_exact() {
    for lsb in [0, 1] {
        for seed in [5i64, 77] {
            let bytes = generated_bytes(seed, 2);
            let body = format!(
                "gl glPixelStorei 0xcf5 1\ngl glPixelStorei 0xcf1 {lsb}\ngl glRasterPos2f -1 -1\ngldraw 8 2 0x1900 0x1a00 {seed} 2\nglread 0 0 8 2 0x1900 0x1401 16\nglerr"
            );
            let out = gl_ci_law_run(&body);
            assert_eq!(out.last().unwrap(), "glerr 0");
            let mut want = String::new();
            for row in 0..2 {
                for bit in 0..8 {
                    let mask = if lsb != 0 { 1u8 << bit } else { 0x80u8 >> bit };
                    want += if bytes[row] & mask != 0 { "01" } else { "00" };
                }
            }
            assert_eq!(out[1], format!("read {want}"), "lsb {lsb} seed {seed} bytes {bytes:02x?}");

            let body = format!(
                "gl glPixelStorei 0xcf5 1\ngl glPixelStorei 0xcf1 {lsb}\ngl glRasterPos2f -1 -1\ngldraw 8 2 0x1901 0x1a00 {seed} 2\nglread 0 0 8 2 0x1901 0x1401 16\nglerr"
            );
            let out = gl_law_run(&body);
            assert_eq!(out.last().unwrap(), "glerr 0");
            assert_eq!(out[1], format!("read {want}"), "stencil lsb {lsb} seed {seed}");
        }
    }
}


/// Fogged pixel images blend each RGB channel toward the fog color at the raster position's
/// eye-space |z| and keep alpha unfogged. The exact table covers linear, EXP and EXP2 factors,
/// positive and negative eye z, and byte input whose readback is truncated after the float blend.
#[test]
fn fog_applies_to_drawn_pixels_at_raster_eye_depth_exactly() {
    let seed = 91i64;
    let bytes = generated_bytes(seed, 4);
    let fog_color = [0.25f32, 0.5, 0.75];
    for (mode, density, start, end) in [(0x2601u32, 0.5f32, 0.0, 1.0), (0x800, 0.5, 0.0, 1.0), (0x801, 0.75, 0.0, 1.0)] {
        for z in [-0.75f32, -0.25, 0.25, 0.75] {
            let body = format!(
                "gl glEnable 0xb60\ngl glFogi 0xb65 {mode}\ngl glFogf 0xb62 {density}\ngl glFogf 0xb63 {start}\ngl glFogf 0xb64 {end}\nglfogv 0xb66 {} {} {} 1\ngl glRasterPos3f -1 -1 {z}\ngldraw 1 1 0x1908 0x1401 {seed} 4\nglread 0 0 1 1 0x1908 0x1401 4\nglerr",
                fog_color[0], fog_color[1], fog_color[2]
            );
            let out = gl_law_run(&body);
            assert_eq!(out.last().unwrap(), "glerr 0");
            let c_dist = z.abs();
            let factor = match mode {
                0x2601 => (end - c_dist) / (end - start),
                0x800 => (-(density * c_dist)).exp(),
                _ => (-(density * c_dist) * (density * c_dist)).exp(),
            };
            let factor = if factor.is_nan() { 0.0 } else { factor.clamp(0.0, 1.0) };
            let mut wanthex = String::new();
            for k in 0..3 {
                let input = (f64::from(bytes[k]) / 255.0) as f32;
                let blended = factor * input + (1.0 - factor) * fog_color[k];
                wanthex += &format!("{:02x}", (blended * 255.0).floor() as u8);
            }
            wanthex += "ff";
            assert_eq!(out[1], format!("read {wanthex}"), "mode {mode:#x} z {z} input {bytes:02x?}");
        }
    }
}


fn dib_reference(ctx: &kikizake::model::opengl::Ctx) -> Vec<String> {
    let mut rows = Vec::new();
    for y in 0..16 {
        let mut bytes = Vec::new();
        let mut acc = 0u32;
        for x in 0..16 {
            let pixel = ctx.fb[y * 16 + x];
            let mut v = 0u32;
            for k in 0..4 {
                v |= pixel[k] << ctx.pf.rgba[k].1;
            }
            if ctx.bpp >= 8 {
                bytes.extend_from_slice(&v.to_le_bytes()[..ctx.bpp as usize / 8]);
            } else {
                if ctx.pf.ty == 0 && v != 0 {
                    v |= 8;
                }
                acc = acc << 4 | (v & 15);
                if x % 2 == 1 {
                    bytes.push(acc as u8);
                    acc = 0;
                }
            }
        }
        rows.push(hex(&bytes));
    }
    rows
}

/// The exported DIB packs the framebuffer channels at their pixel-format shifts, emits rows
/// bottom-first in little-endian byte order, exposes indexed pixels as their raw indices at 8bpp,
/// packs two 4bpp pixels high-nibble-first, and ORs the bright palette bit into nonzero RGB
/// 4bpp pixels. The test fills the framebuffer with a complete deterministic channel lattice and
/// compares every row against the independent packing recurrence.
#[test]
fn dib_channel_index_and_nibble_packing_are_exact() {
    use kikizake::model::opengl::{Ctx, Pfd};
    let make = |ty: u32, color: u32, rgba: [(u32, u32); 4], bpp: u32| Ctx::new(Pfd {
        flags: 0, ty, color, rgba, accum: 0, accum_rgba: [0; 4], depth: 32, stencil: 8,
    }, bpp);

    let mut ctx = make(0, 32, [(8, 16), (8, 8), (8, 0), (8, 24)], 32);
    for i in 0..256 {
        ctx.fb[i] = [i as u32, 255 - i as u32, (i * 37) as u32 & 0xff, (i * 73) as u32 & 0xff];
    }
    assert_eq!(ctx.dib().unwrap(), dib_reference(&ctx));

    let mut ctx = make(0, 16, [(5, 10), (5, 5), (5, 0), (0, 0)], 16);
    for i in 0..256 {
        let red = i as u32 & 31;
        ctx.fb[i] = [red, (i * 7) as u32 & 31, 31 - red, 0];
    }
    let rows = ctx.dib().unwrap();
    assert_eq!(rows, dib_reference(&ctx));
    // GDI Generic x86, RGB555: pixels 31 and 32 straddle the first five-bit wrap.
    assert!(rows[1].ends_with("207f"));
    assert!(rows[2].starts_with("1f00"));

    let mut ctx = make(1, 8, [(8, 0), (0, 0), (0, 0), (0, 0)], 8);
    for i in 0..256 {
        ctx.fb[i] = [i as u32, 0, 0, 0];
    }
    assert_eq!(ctx.dib().unwrap(), dib_reference(&ctx));

    for ty in [0u32, 1] {
        let mut ctx = make(ty, 4, if ty == 0 { [(1, 0), (1, 1), (1, 2), (0, 0)] } else { [(4, 0), (0, 0), (0, 0), (0, 0)] }, 4);
        for i in 0..256 {
            ctx.fb[i] = if ty == 0 {
                [(i & 1) as u32, ((i / 2) & 1) as u32, ((i / 4) & 1) as u32, 0]
            } else {
                [i as u32 & 15, 0, 0, 0]
            };
        }
        assert_eq!(ctx.dib().unwrap(), dib_reference(&ctx), "4bpp ty {ty}");
    }
}


/// Fogged primitive fragments use the measured fixed-point conversion: polygon spans add the
/// small 1/32 bias before truncation, while points truncate directly. At linear-fog factor one
/// the fog blend is exactly the input color, isolating the conversion rule.
#[test]
fn fogged_span_and_point_fixed_point_conversions_are_exact() {
    for text in ["0.25094901960784314", "0.5019294117647059", "0.7529098039215686", "0.9999"] {
        let c: f32 = text.parse().unwrap();
        let setup = format!(
            "gl glEnable 0xb60\ngl glFogi 0xb65 0x2601\ngl glFogf 0xb63 0\ngl glFogf 0xb64 1\nglfogv 0xb66 0 0 0 1\ngl glColor3f {text} {text} {text}\n"
        );

        let out = gl_law_run(&format!("{setup}gl glRectf -1 -1 1 1\nglread 8 8 1 1 0x1908 0x1401 4\nglerr"));
        let byte = (c * 255.0 + 1.0 / 32.0).floor() as u8;
        assert_eq!(&out[1..], [format!("read {byte:02x}{byte:02x}{byte:02x}ff"), "glerr 0".to_string()], "span {text}");

        let out = gl_law_run(&format!("{setup}gl glBegin 0\ngl glVertex2f 0 0\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr"));
        assert_eq!(out.last().unwrap(), "glerr 0");
        let byte = (c * 255.0).floor() as u8;
        if byte == 0 {
            continue;
        }
        let lit = format!("{byte:02x}{byte:02x}{byte:02x}ff");
        let pixels = out[1].strip_prefix("read ").unwrap();
        let count = (0..256).filter(|i| &pixels[i * 8..i * 8 + 8] == lit).count();
        assert_eq!(count, 1, "point {text}: {}", out[1]);
    }
    let matrix = [[15u8, 7, 13, 5], [3, 11, 1, 9], [12, 4, 14, 6], [0, 8, 2, 10]];
    let out = gl_ci_law_run(concat!(
        "gl glEnable 0xbd0
",
        "gl glEnable 0xb60
gl glFogi 0xb65 0x2601
gl glFogf 0xb63 0
gl glFogf 0xb64 1
",
        "gl glIndexf 1.5
gl glRectf -1 -1 1 1
",
        "glread 0 0 4 4 0x1900 0x1401 16
glerr"
    ));
    let mut pixels = String::new();
    for y in 0..4 {
        for x in 0..4 {
            let threshold = (matrix[y][x] as f32 + 0.5) / 16.0;
            pixels.push_str(&format!("{:02x}", (1.5f32 + threshold).trunc() as u8));
        }
    }
    assert_eq!(&out[1..], [format!("read {pixels}"), "glerr 0".to_string()]);

}


/// With polygon stippling enabled, each fragment is masked by the 32x32 pattern bit at its
/// window coordinates. A repeated 0xaa byte is MSB-first under the initial unpack state, so the
/// stipple selects exactly the even columns; the full 8x8 raster is compared byte-for-byte.
#[test]
fn polygon_stipple_masks_window_coordinates_exactly() {
    let stipple = " 170".repeat(128);
    let out = gl_law_run(&format!(
        "glp glPolygonStipple - ub{stipple}\ngl glEnable 0xb42\ngl glColor3f 1 0 0\ngl glRectf -1 -1 1 1\nglread 0 0 8 8 0x1908 0x1401 256\nglerr"
    ));
    let mut pixels = String::new();
    for _y in 0..8 {
        for x in 0..8 {
            pixels.push_str(if x % 2 == 0 { "ff0000ff" } else { "000000ff" });
        }
    }
    assert_eq!(&out[1..], [format!("read {pixels}"), "glerr 0".to_string()]);

    let out = gl_law_run(&format!(
        "glp glPolygonStipple - ub{stipple}\ngl glColor3f 1 0 0\ngl glRectf -1 -1 1 1\nglread 0 0 2 1 0x1908 0x1401 8\nglerr"
    ));
    assert_eq!(&out[1..], ["read ff0000ffff0000ff", "glerr 0"]);
}










/// Near/far view-volume clipping rejects points, lines, and quads whose vertices are all past
/// the same z plane. A z-crossing quad is not rejected wholesale: after clipping, its visible
/// depth still varies across the drawn part, observed as distinct raw depth words at two x
/// positions. The exact interpolation recurrence is the separate depth-interpolation law.
#[test]
fn z_view_volume_clipping_rejection_and_depth_variation_are_exact() {
    for primitive in [
        "gl glBegin 0\ngl glVertex3f 0 0 -2\ngl glEnd\n",
        "gl glBegin 0\ngl glVertex3f 0 0 2\ngl glEnd\n",
        "gl glBegin 1\ngl glVertex3f -0.5 -0.5 -2\ngl glVertex3f 0.5 0.5 -2\ngl glEnd\n",
        "gl glBegin 1\ngl glVertex3f -0.5 -0.5 2\ngl glVertex3f 0.5 0.5 2\ngl glEnd\n",
        "gl glBegin 7\ngl glVertex3f -0.5 -0.5 -2\ngl glVertex3f 0.5 -0.5 -2\ngl glVertex3f 0.5 0.5 -2\ngl glVertex3f -0.5 0.5 -2\ngl glEnd\n",
        "gl glBegin 7\ngl glVertex3f -0.5 -0.5 2\ngl glVertex3f 0.5 -0.5 2\ngl glVertex3f 0.5 0.5 2\ngl glVertex3f -0.5 0.5 2\ngl glEnd\n",
    ] {
        let out = gl_law_run(&format!("gl glColor3f 1 0 0\n{primitive}glread 0 0 16 16 0x1908 0x1401 1024\nglerr"));
        assert_eq!(out[1], format!("read {}", "000000ff".repeat(256)), "{primitive}");
        assert_eq!(out.last().unwrap(), "glerr 0");
    }

    let body = concat!(
        "gl glEnable 0xb71\ngl glClear 0x100\ngl glColor3f 1 0 0\n",
        "gl glBegin 7\n",
        "gl glVertex3f -2 -0.5 -2\ngl glVertex3f 0.5 -0.5 0\ngl glVertex3f 0.5 0.5 0\ngl glVertex3f -2 0.5 -2\n",
        "gl glEnd\n",
        "glread 7 8 1 1 0x1902 0x1405 4\n",
        "glread 12 8 1 1 0x1902 0x1405 4\n",
        "glerr"
    );
    let out = gl_law_run(body);
    assert_eq!(out.last().unwrap(), "glerr 0");
    let parse = |line: &str| u32::from_le_bytes(line.strip_prefix("read ").unwrap().as_bytes().chunks(2).map(|b| u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap()).collect::<Vec<_>>().try_into().unwrap());
    let (near, far) = (parse(&out[1]), parse(&out[2]));
    assert_ne!(near, far, "depths must vary across the z-crossing quad");
    assert!(near != 0 && far != 0, "both sample pixels must have been written: {near:#x} {far:#x}");
}




/// Wide aliased lines use the same stepped major-axis walk as one-pixel lines, with the width
/// rounded half-up and clamped to 1..10, a diagonal becoming x-major, and a full run of width
/// pixels across each step. The independent integer reference also reproduces the measured
/// entering rule for wide lines cut across their runs: at the left edge for y-major lines and
/// at the top edge for x-major lines, the first run starts (width-1)/2 inside the edge.
#[test]
fn wide_aliased_line_runs_and_entering_are_exact() {
    let div_even = |num: i128, den: i128| {
        let q = num.div_euclid(den);
        let r = num.rem_euclid(den);
        match (2 * r).cmp(&den) {
            std::cmp::Ordering::Less => q,
            std::cmp::Ordering::Greater => q + 1,
            std::cmp::Ordering::Equal => q + (q & 1),
        }
    };
    let center = |v: i64| v * 256 + 128;
    let snap_window = |v: f64, size: i64, viewport_center: i64| {
        let ndc = v * 2.0 / size as f64 - 1.0;
        let scaled = ndc * (size as f64 * 128.0 - 1.0);
        let rounded = (scaled * 65536.0).round() / 65536.0;
        viewport_center + rounded.round_ties_even() as i64
    };
    let diamond = |p: [i64; 2]| {
        let (fx, fy) = (p[0].div_euclid(256), p[1].div_euclid(256));
        let corner = p[0].rem_euclid(256) == 128 || p[1].rem_euclid(256) == 128;
        let mut found = None;
        'outer: for x in fx - 1..=fx + 1 {
            for y in fy - 1..=fy + 1 {
                let d = (p[0] - center(x)).abs() + (p[1] - center(y)).abs();
                let holds = d < 128 || (d == 128 && (!corner || [x, y] == [fx, (p[1] + 255).div_euclid(256) - 1]));
                if holds { found = Some([x, y]); break 'outer; }
            }
        }
        found
    };
    let width_of = |w: f32| (f64::from(w.clamp(1.0, 10.0)) + 0.5).floor() as i64;
    let reference = |a: [f64; 2], b: [f64; 2], width: i64, entering: bool| {
        let a = [snap_window(a[0], 16, 16 * 128), snap_window(a[1], 16, 16 * 128)];
        let b = [snap_window(b[0], 16, 16 * 128), snap_window(b[1], 16, 16 * 128)];
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let mut out = Vec::new();
        if dx == 0 && dy == 0 { return out; }
        let ymajor = dy.abs() > dx.abs() || (dy.abs() == dx.abs() && width == 1);
        let (major, minor) = if ymajor { (1usize, 0usize) } else { (0, 1) };
        let (dmaj, dmin) = if ymajor { (dy, dx) } else { (dx, dy) };
        let step = dmaj.signum();
        let index = |p: [i64; 2]| match diamond(p) {
            Some(px) => px[major],
            None if step > 0 => (p[major] - 128 + 255).div_euclid(256),
            None => (p[major] - 128).div_euclid(256),
        };
        let (j0, j1) = (index(a), index(b));
        let span = i128::from(dmaj.abs());
        let along = div_even((i128::from(a[minor]) * i128::from(dmaj) + i128::from(center(j0) - a[major]) * i128::from(dmin)) * i128::from(step), span) * span;
        let first = if entering {
            let inside = i128::from(width - 1) * 128 * span;
            if ymajor {
                along.max(i128::from(snap_window(0.0, 16, 16 * 128)) * span + inside)
            } else {
                along.min(i128::from(snap_window(16.0, 16, 16 * 128)) * span - inside)
            }
        } else { along };
        let mut j = j0;
        let mut n = 0i128;
        while j != j1 && (j - j1).signum() == -step {
            let den = 256 * span;
            let num = first + n * 256 * i128::from(dmin) - i128::from(width + 1) * den / 2;
            let (q, exact) = (num.div_euclid(den) as i64, num.rem_euclid(den) == 0);
            let k0 = if exact && !ymajor { q } else { q + 1 };
            for k in k0..k0 + width {
                let (x, y) = if ymajor { (k, j) } else { (j, k) };
                if (0..16).contains(&x) && (0..16).contains(&y) { out.push((x, y)); }
            }
            j += step;
            n += 1;
        }
        out
    };
    let pixels_of = |out: &[String]| {
        let hex = out[1].strip_prefix("read ").unwrap();
        (0..256).map(|p| {
            let at = p * 8;
            std::array::from_fn(|k| u8::from_str_radix(&hex[at + 2 * k..at + 2 * k + 2], 16).unwrap())
        }).collect::<Vec<[u8; 4]>>()
    };
    let assert_line = |a: [f64; 2], b: [f64; 2], width: f32, entering: bool| {
        let va = [a[0] / 8.0 - 1.0, a[1] / 8.0 - 1.0];
        let vb = [b[0] / 8.0 - 1.0, b[1] / 8.0 - 1.0];
        let body = format!("gl glLineWidth {width}\ngl glColor3f 1 0 0\ngl glBegin 1\ngl glVertex3f {} {} 0\ngl glVertex3f {} {} 0\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr", va[0], va[1], vb[0], vb[1]);
        let out = gl_law_run(&body);
        assert_eq!(out.last().unwrap(), "glerr 0");
        let got = pixels_of(&out);
        let mut want = vec![[0u8, 0, 0, 255]; 256];
        let pixels = reference(a, b, width_of(width), entering);
        for (x, y) in &pixels { want[*y as usize * 16 + *x as usize] = [255, 0, 0, 255]; }
        assert_eq!(got, want, "line {a:?}->{b:?} width {width} entering {entering} pixels {pixels:?}");
    };

    // Width quantization and clamping boundaries on horizontal lines.
    for width in [0.25f32, 1.0, 1.49, 1.5, 2.49, 2.5, 4.0, 9.5, 10.4] {
        assert_line([2.5, 8.5], [13.5, 8.5], width, false);
    }
    // Vertical, shallow, steep, diagonal, reversed, and fractional cases. The diagonal is
    // x-major whenever the rounded width exceeds one.
    for (a, b, width) in [
        ([8.5, 2.5], [8.5, 13.5], 3.0f32),
        ([8.5, 13.5], [8.5, 2.5], 3.0),
        ([2.5, 3.5], [13.5, 8.5], 4.0),
        ([13.5, 8.5], [2.5, 3.5], 4.0),
        ([3.25, 2.75], [7.25, 13.75], 2.0),
        ([2.5, 2.5], [13.5, 13.5], 2.0),
        ([2.5, 2.5], [13.5, 13.5], 1.0),
    ] {
        assert_line(a, b, width, false);
    }

    // Wide lines entering across their runs. The exact clipped window ends are computed in
    // float32 clip coordinates first, as the implementation does; the raster reference then
    // applies the entering adjustment independently.
    let clip_and_assert = |a: [f32; 4], b: [f32; 4], width: f32| {
        let mut ca = a;
        let mut cb = b;
        for (axis, sign) in [(0usize, -1.0f32), (0, 1.0), (1, -1.0), (1, 1.0), (2, -1.0), (2, 1.0)] {
            let (da, db) = (ca[3] - sign * ca[axis], cb[3] - sign * cb[axis]);
            match (da >= 0.0, db >= 0.0) {
                (false, false) => return,
                (true, true) => {}
                (true, false) => {
                    let t = da / (da - db);
                    cb = std::array::from_fn(|k| ca[k] + t * (cb[k] - ca[k]));
                }
                (false, true) => {
                    let t = db / (db - da);
                    ca = std::array::from_fn(|k| cb[k] + t * (ca[k] - cb[k]));
                }
            }
        }
        let wa = [(f64::from(ca[0]) + 1.0) * 8.0, (f64::from(ca[1]) + 1.0) * 8.0];
        let wb = [(f64::from(cb[0]) + 1.0) * 8.0, (f64::from(cb[1]) + 1.0) * 8.0];
        let ymajor = (wb[1] - wa[1]).abs() > (wb[0] - wa[0]).abs();
        let entering = (ymajor && a[0] <= -a[3]) || (!ymajor && a[1] >= a[3]);
        assert!(entering, "test line does not enter across its runs");
        let body = format!("gl glLineWidth {width}\ngl glColor3f 1 0 0\ngl glBegin 1\ngl glVertex3f {} {} {}\ngl glVertex3f {} {} {}\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr", a[0], a[1], a[2], b[0], b[1], b[2]);
        let out = gl_law_run(&body);
        let got = pixels_of(&out);
        let mut want = vec![[0u8, 0, 0, 255]; 256];
        let pixels = reference(wa, wb, width_of(width), entering);
        assert_ne!(pixels, reference(wa, wb, width_of(width), false), "entering adjustment is vacuous");
        for (x, y) in &pixels { want[*y as usize * 16 + *x as usize] = [255, 0, 0, 255]; }
        assert_eq!(got, want, "cut line {a:?}->{b:?} width {width} entering {entering}");
    };
    // A steep line entering through the left edge and a shallow one entering through the top.
    clip_and_assert([-1.5f32, -0.75, 0.0, 1.0], [0.0, 0.9, 0.0, 1.0], 4.0);
    clip_and_assert([-0.5f32, 1.5, 0.0, 1.0], [0.75, 0.25, 0.0, 1.0], 4.0);
}

/// One-pixel aliased lines use Windows' stepped rasterizer rather than the diamond-exit rule:
/// endpoints snap to 1/256 pixel, the major-axis run includes the first end's diamond pixel and
/// excludes the last end's, the minor coordinate at the first center is rounded to 1/256 with
/// ties to even, and then the exact minor increment is floored at each step. An independent
/// integer reference is compared with the whole framebuffer over horizontal, vertical, steep,
/// shallow, diagonal, reversed, fractional, and diamond-border cases.
#[test]
fn aliased_line_stepped_rasterizer_is_exact() {
    let div_even = |num: i128, den: i128| {
        let q = num.div_euclid(den);
        let r = num.rem_euclid(den);
        match (2 * r).cmp(&den) {
            std::cmp::Ordering::Less => q,
            std::cmp::Ordering::Greater => q + 1,
            std::cmp::Ordering::Equal => q + (q & 1),
        }
    };
    let center = |v: i64| v * 256 + 128;
    let snap_window = |v: f64, size: i64, viewport_center: i64| {
        let ndc = v * 2.0 / size as f64 - 1.0;
        let scaled = ndc * (size as f64 * 128.0 - 1.0);
        let rounded = (scaled * 65536.0).round() / 65536.0;
        viewport_center + rounded.round_ties_even() as i64
    };
    let diamond = |p: [i64; 2]| {
        let (fx, fy) = (p[0].div_euclid(256), p[1].div_euclid(256));
        let corner = p[0].rem_euclid(256) == 128 || p[1].rem_euclid(256) == 128;
        let mut found = None;
        'outer: for x in fx - 1..=fx + 1 {
            for y in fy - 1..=fy + 1 {
                let d = (p[0] - center(x)).abs() + (p[1] - center(y)).abs();
                let holds = d < 128 || (d == 128 && (!corner || [x, y] == [fx, (p[1] + 255).div_euclid(256) - 1]));
                if holds {
                    found = Some([x, y]);
                    break 'outer;
                }
            }
        }
        found
    };
    let reference = |a: [f64; 2], b: [f64; 2]| {
        let a = [snap_window(a[0], 16, 16 * 128), snap_window(a[1], 16, 16 * 128)];
        let b = [snap_window(b[0], 16, 16 * 128), snap_window(b[1], 16, 16 * 128)];
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let mut out = Vec::new();
        if dx == 0 && dy == 0 { return out; }
        let ymajor = dy.abs() >= dx.abs();
        let (major, minor) = if ymajor { (1usize, 0usize) } else { (0, 1) };
        let (dmaj, dmin) = if ymajor { (dy, dx) } else { (dx, dy) };
        let step = dmaj.signum();
        let index = |p: [i64; 2]| match diamond(p) {
            Some(px) => px[major],
            None if step > 0 => (p[major] - 128 + 255).div_euclid(256),
            None => (p[major] - 128).div_euclid(256),
        };
        let (j0, j1) = (index(a), index(b));
        let span = i128::from(dmaj.abs());
        let along = div_even((i128::from(a[minor]) * i128::from(dmaj) + i128::from(center(j0) - a[major]) * i128::from(dmin)) * i128::from(step), span) * span;
        let mut j = j0;
        let mut n = 0i128;
        while j != j1 && (j - j1).signum() == -step {
            let den = 256 * span;
            let num = along + n * 256 * i128::from(dmin) - den;
            let (q, exact) = (num.div_euclid(den) as i64, num.rem_euclid(den) == 0);
            let k = if exact && !ymajor { q } else { q + 1 };
            let (x, y) = if ymajor { (k, j) } else { (j, k) };
            if (0..16).contains(&x) && (0..16).contains(&y) { out.push((x, y)); }
            j += step;
            n += 1;
        }
        out
    };
    let cases = [
        ([1.5, 8.5], [14.5, 8.5]),
        ([14.5, 8.5], [1.5, 8.5]),
        ([8.5, 1.5], [8.5, 14.5]),
        ([8.5, 14.5], [8.5, 1.5]),
        ([2.5, 2.5], [13.5, 8.5]),
        ([13.5, 8.5], [2.5, 2.5]),
        ([2.5, 13.5], [13.5, 8.5]),
        ([3.25, 2.75], [7.25, 13.75]),
        ([7.25, 13.75], [3.25, 2.75]),
        ([2.5, 2.5], [13.5, 13.5]),
        ([8.0, 8.5], [13.5, 11.5]),
        ([8.5, 8.0], [11.5, 13.5]),
        ([0.25, 15.75], [15.75, 0.25]),
        // Pixel-boundary and diamond-border ties: a horizontal boundary goes below when
        // x-major, a vertical boundary goes right when y-major, and border starts use the
        // measured corner tie pivot.
        ([2.5, 8.0], [13.5, 8.0]),
        ([13.5, 8.0], [2.5, 8.0]),
        ([8.0, 2.5], [8.0, 13.5]),
        ([8.0, 13.5], [8.0, 2.5]),
        ([8.0, 8.5], [11.5, 8.5]),
        ([9.0, 8.5], [5.5, 8.5]),
        ([8.5, 8.0], [8.5, 4.5]),
        ([8.5, 9.0], [8.5, 12.5]),
        ([8.25, 8.25], [12.5, 12.5]),
        ([8.75, 8.25], [12.5, 4.5]),
        ([8.25, 8.75], [4.5, 12.5]),
        ([8.75, 8.75], [4.5, 4.5]),
    ];
    for (a, b) in cases {
        let vertex = |p: [f64; 2]| [p[0] / 8.0 - 1.0, p[1] / 8.0 - 1.0];
        let (va, vb) = (vertex(a), vertex(b));
        let body = format!("gl glColor3f 1 0 0\ngl glBegin 1\ngl glVertex3f {} {} 0\ngl glVertex3f {} {} 0\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr", va[0], va[1], vb[0], vb[1]);
        let out = gl_law_run(&body);
        assert_eq!(out.last().unwrap(), "glerr 0");
        let hex = out[1].strip_prefix("read ").unwrap();
        let mut want = vec![[0u8, 0, 0, 255]; 256];
        for (x, y) in reference(a, b) { want[y as usize * 16 + x as usize] = [255, 0, 0, 255]; }
        let got: Vec<[u8; 4]> = (0..256).map(|p| {
            let at = p * 8;
            std::array::from_fn(|k| u8::from_str_radix(&hex[at + 2 * k..at + 2 * k + 2], 16).unwrap())
        }).collect();
        assert_eq!(got, want, "line {a:?} -> {b:?} reference {:?}", reference(a, b));
    }
}

/// Line stipples use the measured counters exactly. The aliased bit walk is checked against an
/// independent up-counter for every repeat factor, two full pattern cycles and every pattern bit
/// combination; primitive/framebuffer cases pin the resets of GL_LINES, the carry through a
/// strip and loop, one count for a whole wide run, the flat line's second-end color, clipped
/// lines' cut-end walks, and a polygon outline's carry from edge to edge with a reset at each
/// polygon. The smooth stipple's float32
/// coverage share and strip carry are checked directly over every valid repeat/position/count
/// state, including exact repeat boundaries and the wrap of bit 15 to bit 0, and a blended
/// horizontal line pins the interpolated coverage bytes.
#[test]
fn line_stipple_counters_and_coverage_are_exact() {
    // The bit walk itself: count `factor` steps at each bit, then advance modulo 16. The
    // independent reference advances one step at a time rather than dividing by the factor.
    for factor in 1i64..=255 {
        for pattern in [0u16, 1, 0x8000, 0x5a5a, 0xffff] {
            let (mut bit, mut within) = (0u32, 0i64);
            for count in 0..32 * factor + 1 {
                assert_eq!(tri::line_stipple_bit(pattern, factor, count), (pattern >> bit) & 1 != 0, "factor {factor} pattern {pattern:#x} count {count}");
                within += 1;
                if within == factor {
                    within = 0;
                    bit = (bit + 1) & 15;
                }
            }
        }
    }
    // Every 16-bit pattern at factor 1, over two full cycles.
    for pattern in 0u32..=0xffff {
        let pattern = u16::try_from(pattern).unwrap_or(0);
        for count in 0i64..32 {
            assert_eq!(tri::line_stipple_bit(pattern, 1, count), (pattern >> (count as u32 & 15)) & 1 != 0, "pattern {pattern:#x} count {count}");
        }
    }

    const ORTHO: &str = "gl glMatrixMode 0x1701\ngl glLoadIdentity\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\n";
    let frame = |body: &str| {
        let out = gl_law_run(body);
        assert_eq!(out.last().map(String::as_str), Some("glerr 0"));
        let hex = out.iter().find_map(|line| line.strip_prefix("read ")).unwrap();
        assert_eq!(hex.len(), 16 * 16 * 8);
        (0..256).map(|p| {
            let at = p * 8;
            std::array::from_fn(|k| u8::from_str_radix(&hex[at + 2 * k..at + 2 * k + 2], 16).unwrap())
        }).collect::<Vec<[u8; 4]>>()
    };
    let black = [0u8, 0, 0, 255];
    let white = [255u8, 255, 255, 255];

    // A strip or loop carries its counter across shared vertices, including the loop's closing
    // edge. GL_LINES starts every independent segment at zero. Pattern 0x0007 lights exactly the
    // first three counts of a fresh counter; each broken line is shorter than one 16-bit cycle,
    // so its continuation is dark.
    let body = format!(concat!(
        "{setup}",
        "gl glDisable 0xbd0\n",
        "gl glEnable 0xb24\n",
        "gl glLineStipple 1 0x0007\n",
        "gl glClear 0x4000\n",
        "gl glColor4ub 255 255 255 255\n",
        "gl glBegin 3\n",
        "gl glVertex2f 2.5 8.5\n",
        "gl glVertex2f 6.5 8.5\n",
        "gl glVertex2f 13.5 8.5\n",
        "gl glEnd\n",
        "gl glBegin 1\n",
        "gl glVertex2f 2.5 10.5\n",
        "gl glVertex2f 6.5 10.5\n",
        "gl glVertex2f 6.5 12.5\n",
        "gl glVertex2f 13.5 12.5\n",
        "gl glEnd\n",
        "gl glBegin 2\n",
        "gl glVertex2f 2.5 13.5\n",
        "gl glVertex2f 6.5 13.5\n",
        "gl glVertex2f 2.5 15.5\n",
        "gl glEnd\n",
        "glread 0 0 16 16 0x1908 0x1401 1024\n",
        "glerr"), setup = ORTHO);
    let got = frame(&body);
    let mut want = vec![black; 256];
    for (row, first) in [(8usize, 2usize), (10, 2), (12, 6), (13, 2)] {
        for x in first..first + 3 {
            want[row * 16 + x] = white;
        }
    }
    assert_eq!(got, want, "strip/loop carry and GL_LINES resets");

    // A wide line consumes one stipple count for the whole run across each major-axis step.
    let body = format!(concat!(
        "{setup}",
        "gl glDisable 0xbd0\n",
        "gl glEnable 0xb24\n",
        "gl glLineWidth 3\n",
        "gl glLineStipple 1 0x0007\n",
        "gl glClear 0x4000\n",
        "gl glColor4ub 255 255 255 255\n",
        "gl glBegin 1\n",
        "gl glVertex2f 2.5 8.5\n",
        "gl glVertex2f 13.5 8.5\n",
        "gl glEnd\n",
        "glread 0 0 16 16 0x1908 0x1401 1024\n",
        "glerr"), setup = ORTHO);
    let got = frame(&body);
    let mut want = vec![black; 256];
    for row in 7usize..=9 {
        for x in 2usize..=4 {
            want[row * 16 + x] = white;
        }
    }
    assert_eq!(got, want, "wide runs take one stipple count");

    // A flat-shaded stippled line uses the second end's color.
    let body = format!(concat!(
        "{setup}",
        "gl glDisable 0xbd0\n",
        "gl glShadeModel 0x1d00\n",
        "gl glEnable 0xb24\n",
        "gl glLineStipple 1 0x0001\n",
        "gl glClear 0x4000\n",
        "gl glBegin 1\n",
        "gl glColor4ub 255 0 0 255\n",
        "gl glVertex2f 2.5 8.5\n",
        "gl glColor4ub 0 255 0 255\n",
        "gl glVertex2f 13.5 8.5\n",
        "gl glEnd\n",
        "glread 0 0 16 16 0x1908 0x1401 1024\n",
        "glerr"), setup = ORTHO);
    let got = frame(&body);
    let mut want = vec![black; 256];
    want[8 * 16 + 2] = [0, 255, 0, 255];
    assert_eq!(got, want, "flat stippled line color");

    // In a polygon outline the counter runs from edge to edge. Each small triangle's perimeter
    // is below one 16-count cycle, and pattern 0x0007 has no later bits: any per-edge reset
    // would light the starts of the diagonal and closing edges. The second triangle starts a
    // new polygon, so its first edge starts from zero again.
    let body = format!(concat!(
        "{setup}",
        "gl glDisable 0xbd0\n",
        "gl glPolygonMode 0x408 0x1b01\n",
        "gl glEnable 0xb24\n",
        "gl glLineStipple 1 0x0007\n",
        "gl glClear 0x4000\n",
        "gl glColor4ub 255 255 255 255\n",
        "gl glBegin 4\n",
        "gl glVertex2f 2.5 5.5\n",
        "gl glVertex2f 6.5 5.5\n",
        "gl glVertex2f 2.5 8.5\n",
        "gl glVertex2f 8.5 5.5\n",
        "gl glVertex2f 12.5 5.5\n",
        "gl glVertex2f 8.5 8.5\n",
        "gl glEnd\n",
        "glread 0 0 16 16 0x1908 0x1401 1024\n",
        "glerr"), setup = ORTHO);
    let got = frame(&body);
    let mut want = vec![black; 256];
    for first in [2usize, 8] {
        for x in first..first + 3 {
            want[5 * 16 + x] = white;
        }
    }
    assert_eq!(got, want, "polygon outline stipple counters");

    // A clipped aliased line counts its visible steps from the clipped end. This independent
    // GL_LINES segment starts with counter zero; its unclipped start is three major-axis steps
    // outside the window, so counting those steps too would leave only x=0 inside pattern
    // 0x0007's three set bits.
    let body = format!(concat!(
        "{setup}",
        "gl glDisable 0xbd0\n",
        "gl glEnable 0xb24\n",
        "gl glLineStipple 1 0x0007\n",
        "gl glClear 0x4000\n",
        "gl glColor4ub 255 255 255 255\n",
        "gl glBegin 1\n",
        "gl glVertex2f -2.5 8.5\n",
        "gl glVertex2f 13.5 8.5\n",
        "gl glEnd\n",
        "glread 0 0 16 16 0x1908 0x1401 1024\n",
        "glerr"), setup = ORTHO);
    let got = frame(&body);
    let mut want = vec![black; 256];
    for x in 0usize..=2 {
        want[8 * 16 + x] = white;
    }
    assert_eq!(got, want, "clipped aliased stipple counter");

    // The smooth clipped path also counts distance from the cut end. Its first pixel's
    // geometric coverage is just below one after clipping, which the truncating blend leaves at 254.
    let body = format!(concat!(
        "{setup}",
        "gl glDisable 0xbd0\n",
        "gl glEnable 0xb20\n",
        "gl glEnable 0xb24\n",
        "gl glEnable 0xbe2\n",
        "gl glBlendFunc 0x302 0x303\n",
        "gl glLineStipple 1 0x0007\n",
        "gl glClear 0x4000\n",
        "gl glColor4ub 255 255 255 255\n",
        "gl glBegin 1\n",
        "gl glVertex2f -2.5 8.5\n",
        "gl glVertex2f 13.5 8.5\n",
        "gl glEnd\n",
        "glread 0 0 16 16 0x1908 0x1401 1024\n",
        "glerr"), setup = ORTHO);
    let got = frame(&body);
    let mut want = vec![black; 256];
    want[8 * 16] = [254, 254, 254, 255];
    want[8 * 16 + 1] = white;
    want[8 * 16 + 2] = white;
    assert_eq!(got, want, "clipped smooth stipple counter");

    // Smooth polygon outlines carry one counter from edge to edge and restart it for the next
    // polygon. Pattern 0x0001 has only the initial bit. The first triangle's rounded edge
    // lengths total 12, so bit 0 cannot reappear on its later edges or at the second triangle
    // unless the implementation resets at an edge; conversely, lighting the second triangle's
    // first edge shows the per-polygon reset.
    let body = format!(concat!(
        "{setup}",
        "gl glDisable 0xbd0\n",
        "gl glEnable 0xb20\n",
        "gl glEnable 0xbe2\n",
        "gl glBlendFunc 0x302 0x303\n",
        "gl glPolygonMode 0x408 0x1b01\n",
        "gl glEnable 0xb24\n",
        "gl glLineStipple 1 0x0001\n",
        "gl glClear 0x4000\n",
        "gl glColor4ub 255 255 255 255\n",
        "gl glBegin 4\n",
        "gl glVertex2f 2.5 5.5\n",
        "gl glVertex2f 6.5 5.5\n",
        "gl glVertex2f 2.5 8.5\n",
        "gl glVertex2f 8.5 5.5\n",
        "gl glVertex2f 12.5 5.5\n",
        "gl glVertex2f 8.5 8.5\n",
        "gl glEnd\n",
        "glread 0 0 16 16 0x1908 0x1401 1024\n",
        "glerr"), setup = ORTHO);
    let got = frame(&body);
    let mut want = vec![black; 256];
    want[5 * 16 + 2] = [126, 126, 126, 255];
    want[5 * 16 + 3] = [128, 128, 128, 255];
    want[5 * 16 + 8] = [127, 127, 127, 255];
    want[5 * 16 + 9] = [127, 127, 127, 255];
    assert_eq!(got, want, "smooth polygon outline stipple counters");

    // The smooth stipple share. The reference computes the bit quotient without calling the
    // model's helper: the product of two float32 inputs is exact in float64, so narrowing that
    // product is exactly the float32 multiplication whose truncated quotient the measured
    // rasterizer uses. All tested lengths are binary fractions, making the interpolation exact.
    let quotient = |n: i64, repeat: u8| {
        let inv = 1.0f32 / f32::from(repeat);
        let product = f64::from(tri::float(n)) * f64::from(inv);
        tri::trunc(product as f32)
    };
    let reference = |st: tri::AaStipple, length: f32| {
        let base = f32::from(st.at.0) * f32::from(st.repeat) + f32::from(st.at.1);
        let o = (base - 0.5) + if length > 0.5 { length } else { 0.5 };
        let lo = tri::trunc(o.floor());
        let pct = o - tri::float(lo);
        let bit = |n: i64| f32::from(st.pattern >> (quotient(n, st.repeat) & 15) & 1);
        bit(lo) * (1.0 - pct) + bit(lo.wrapping_add(1)) * pct
    };
    let (mut shares, mut reciprocal_edges) = (0usize, 0usize);
    for repeat in 1u8..=255 {
        let r = i64::from(repeat);
        for position in 0u8..16 {
            for count in 0..repeat {
                let st = tri::AaStipple { pattern: 0x5a5a, repeat, at: (position, count) };
                let boundary = f32::from(repeat - count) + 0.5;
                let wrap = (16.0 * f32::from(repeat) - f32::from(count)) + 0.5;
                let lengths = [-0.25, 0.0, 0.25, 0.5, 0.75, 1.25, boundary - 0.25, boundary, boundary + 0.25, boundary + 0.5, wrap];
                for length in lengths {
                    let base = i64::from(position) * r + i64::from(count);
                    let lo = if length > 0.5 { base + tri::trunc(length - 0.5) } else { base };
                    if quotient(lo, repeat) != lo / r {
                        reciprocal_edges += 1;
                    }
                    let (got, want) = (st.keeps(length), reference(st, length));
                    assert_eq!(got.to_bits(), want.to_bits(), "repeat {repeat} at {position}/{count} length {length}: got {got} want {want}");
                    shares += 1;
                }
            }
        }
    }
    assert!(shares > 5_000_000, "smooth stipple state space too small: {shares}");
    assert!(reciprocal_edges > 100, "smooth stipple barely reaches float reciprocal boundaries: {reciprocal_edges}");

    // The strip carry after a smooth line is the measured pair of independent divisions: the
    // position advances by n / repeat modulo 16, while the count advances by n modulo repeat
    // (without an extra carry into the position). A 3-4-5 line exercises both divisions.
    let origin = tri::Raster([tri::RASTER_BIAS, tri::RASTER_BIAS]);
    let five = tri::Raster([tri::RASTER_BIAS + 3.0, tri::RASTER_BIAS + 4.0]);
    let (mut carries, mut count_wraps) = (0usize, 0usize);
    for repeat in 1u8..=255 {
        let r = i64::from(repeat);
        for position in 0u8..16 {
            for count in 0..repeat {
                let st = tri::AaStipple { pattern: 0xffff, repeat, at: (position, count) };
                let want = (
                    u8::try_from((i64::from(position) + 5 / r) & 15).unwrap_or(0),
                    u8::try_from((i64::from(count) + 5) % r).unwrap_or(0),
                );
                assert_eq!(st.after(origin, five), want, "repeat {repeat} at {position}/{count}");
                carries += usize::from(5 / r != 0);
                count_wraps += usize::from(i64::from(count) + 5 >= r);
            }
        }
    }
    assert!(carries > 100 && count_wraps > 1000, "strip carry coverage {carries}/{count_wraps}");

    // Integer lengths, non-integer lengths and zero-length lines on a lattice. The reference
    // ceiling is taken after narrowing the exact square root to float32, the order the model
    // documents and the ordering-sensitive cases in the lattice exercise.
    let mut perfect = 0usize;
    let mut fractional = 0usize;
    for dx in -12i32..=12 {
        for dy in -12i32..=12 {
            let end = tri::Raster([tri::RASTER_BIAS + dx as f32, tri::RASTER_BIAS + dy as f32]);
            let length = (f64::from(dx * dx + dy * dy).sqrt()) as f32;
            let n = tri::trunc(length.ceil());
            if length.fract() == 0.0 { perfect += 1 } else { fractional += 1 }
            for repeat in [1u8, 2, 3, 16, 41, 255] {
                let r = i64::from(repeat);
                for (position, count) in [(0, 0), (3, repeat - 1), (15, repeat / 2)] {
                    let st = tri::AaStipple { pattern: 0xffff, repeat, at: (position, count) };
                    let want = (
                        u8::try_from((i64::from(position) + n / r) & 15).unwrap_or(0),
                        u8::try_from((i64::from(count) + n) % r).unwrap_or(0),
                    );
                    assert_eq!(st.after(origin, end), want, "delta {dx},{dy} repeat {repeat} at {position}/{count}");
                }
            }
        }
    }
    assert!(perfect > 20 && fractional > 400, "length lattice coverage {perfect}/{fractional}");

    // All set is exactly the unstippled line and zero is empty for a fixed nontrivial line.
    let a = tri::Raster([tri::RASTER_BIAS + 2.25, tri::RASTER_BIAS + 3.5]);
    let b = tri::Raster([tri::RASTER_BIAS + 13.75, tri::RASTER_BIAS + 11.25]);
    let colors = [[255.0; 4]; 2];
    let width = tri::AaWidth::of(1.0);
    let plain = tri::aa_line(a, b, colors, width, None);
    assert!(!plain.is_empty());
    assert_eq!(tri::aa_line(a, b, colors, width, Some(tri::AaStipple { pattern: 0xffff, repeat: 41, at: (0, 0) })), plain);
    assert!(tri::aa_line(a, b, colors, width, Some(tri::AaStipple { pattern: 0, repeat: 41, at: (0, 0) })).is_empty());

    // A blended horizontal smooth line pins the coverage interpolation itself. Repeat 4 makes
    // bit 1 cover counts 4..7. Away from the endpoints the geometric coverage is one, so the
    // rising and falling one-count cross-fades are the source alpha bytes 126 and 128 after
    // the measured truncating blend, with full white in the three interior counts.
    let body = format!(concat!(
        "{setup}",
        "gl glDisable 0xbd0\n",
        "gl glEnable 0xb20\n",
        "gl glEnable 0xb24\n",
        "gl glEnable 0xbe2\n",
        "gl glBlendFunc 0x302 0x303\n",
        "gl glLineStipple 4 0x0002\n",
        "gl glClear 0x4000\n",
        "gl glColor4ub 255 255 255 255\n",
        "gl glBegin 1\n",
        "gl glVertex2f 2.5 8.5\n",
        "gl glVertex2f 13.5 8.5\n",
        "gl glEnd\n",
        "glread 0 0 16 16 0x1908 0x1401 1024\n",
        "glerr"), setup = ORTHO);
    let got = frame(&body);
    let mut want = vec![black; 256];
    want[8 * 16 + 6] = [126, 126, 126, 255];
    for x in 7usize..=9 {
        want[8 * 16 + x] = white;
    }
    want[8 * 16 + 10] = [128, 128, 128, 255];
    assert_eq!(got, want, "smooth stipple coverage bytes");
}

/// Fast smooth-line blending is exact. The byte product, its nested alpha weight and both
/// special blend modes are checked over every byte triple. The fast line walk itself is compared
/// with an independent fixed-point reference over an eighth-pixel lattice of more than a million
/// endpoint pairs, additional 1/256-pixel boundary lattices, color/alpha scales and row clipping
/// boxes; the comparison includes every fragment's position, channel bytes, 16.16 channels,
/// alpha byte and Wu weight.
#[test]
fn fast_smooth_line_blend_is_exact() {
    // The nested byte products first. Notably 255*255>>8 is 254, so even full weight and alpha
    // do not make the measured composite weight 255.
    for weight in 0u32..=255 {
        for alpha in 0u32..=255 {
            let want = (weight * alpha) >> 8;
            assert_eq!(wu_product(weight, alpha), want, "product {weight} {alpha}");
            assert_eq!(u32::from(smooth_line_wu_weight(weight as u8, alpha as u8)), want, "nested weight {weight} {alpha}");
        }
    }
    let mut additive_saturation = 0usize;
    for w in 0u32..=255 {
        for d in 0u32..=255 {
            for c in 0u32..=255 {
                let cw = (w * c) >> 8;
                let over = (((255 - w) * d) >> 8) + cw;
                assert_eq!(smooth_line_wu_blend(false, w, d, c), over, "over w{w} d{d} c{c}");
                assert_eq!(smooth_line_wu_blend(true, w, d, c), (d + cw).min(255), "add w{w} d{d} c{c}");
                additive_saturation += usize::from(d + cw > 255);
            }
        }
    }
    assert!(additive_saturation > 1000, "additive saturation barely reached: {additive_saturation}");

    fn whole_and_frac(v: f32) -> (i64, i64) {
        let bits = v.to_bits();
        (i64::from(((bits & 0x7f_ff00) | 0x80_0000) >> 8), i64::from(bits & 0xff))
    }
    let low = |v: i64| (v & 0xff) as u8;
    let fixed = |v: f32| v as i32;

    // An independent reconstruction of the measured fast walk. It works in the raster float's
    // raw-bit ordering and integer 1/256/2^31 recurrences; it does not call tri::aa_line_fast.
    let reference_fast = |a: tri::Raster, b: tri::Raster, colors: [[f32; 4]; 2], alpha_scale: f32, bounds: [[i64; 2]; 2]| {
        let raw = |v: f32| i64::from(v.to_bits());
        let (db, dyb) = (raw(b.0[0]).wrapping_sub(raw(a.0[0])), raw(b.0[1]).wrapping_sub(raw(a.0[1])));
        let xmajor = db.abs() > dyb.abs();
        let ([m0, n0], [m1, n1]) = if xmajor { (a.0, b.0) } else { ([a.0[1], a.0[0]], [b.0[1], b.0[0]]) };
        let ((im0, fm0), (_, fn0), (im1, fm1), (_, fn1)) = (whole_and_frac(m0), whole_and_frac(n0), whole_and_frac(m1), whole_and_frac(n1));
        let dmb = if xmajor { db } else { dyb };
        let across = |f: i64| f.wrapping_sub(128).abs();
        let (start, end, step) = if dmb > 0 {
            let past = |whole: i64, m: i64, n: i64| whole.wrapping_add(i64::from(m.wrapping_add(across(n)) > 256));
            (past(im0, fm0, fn0), past(im1, fm1, fn1), 1i64)
        } else if dmb < 0 {
            let past = |whole: i64, m: i64, n: i64| whole.wrapping_sub(i64::from(across(n) > m));
            (past(im0, fm0, fn0), past(im1, fm1, fn1), -1i64)
        } else {
            return Vec::new();
        };
        let count = end.wrapping_sub(start).wrapping_mul(step);
        if count <= 0 {
            return Vec::new();
        }

        let (dm, dn) = (m1 - m0, n1 - n0);
        let slope = (1.0 / dm) * dn;
        let first_minor = (((tri::float(start) + 0.5) - m0) * slope) + n0;
        let rows = if xmajor { bounds[1] } else { bounds[0] };
        let (mut minor, first_fraction) = whole_and_frac(first_minor);
        let mut fraction = first_fraction << 23;
        if minor < rows[0] {
            minor = rows[0];
            fraction = 0;
        } else if minor > rows[1].wrapping_sub(1) {
            minor = rows[1].wrapping_sub(1);
            fraction = 0xff << 23;
        }
        let dfraction = i64::from(fixed(slope.abs() * 2f32.powi(31)));
        let down = dn < 0.0;
        let inverse_major = 1.0 / dm.abs();
        let mut color16 = [colors[0][0], colors[0][1], colors[0][2]].map(|v| fixed(v * 65536.0));
        let delta = |lo: f32, hi: f32| if hi - lo == 0.0 { 0 } else { fixed((hi - lo) * inverse_major * 65536.0) };
        let color_delta = [delta(colors[0][0], colors[1][0]), delta(colors[0][1], colors[1][1]), delta(colors[0][2], colors[1][2])];
        let alpha_unit = 16_711_680.0 / alpha_scale;
        let mut alpha16 = fixed(colors[0][3] * alpha_unit);
        let alpha_delta = if colors[1][3] - colors[0][3] == 0.0 { 0 } else { fixed((colors[1][3] - colors[0][3]) * inverse_major * alpha_unit) };
        let bias = tri::RASTER_BIAS_INT;
        let mut out = Vec::new();
        let mut major = start;
        for _ in 0..count {
            let f8 = low(fraction >> 23);
            let bytes = color16.map(|v| low(i64::from(v >> 16)));
            let alpha = low(i64::from(alpha16 >> 16));
            for (at, weight) in [(minor, !f8), (minor.wrapping_add(1), f8)] {
                if at != minor && at >= rows[1] {
                    continue;
                }
                let (x, row) = if xmajor { (major, at) } else { (at, major) };
                out.push(tri::FastFrag { x: x.wrapping_sub(bias), row: row.wrapping_sub(bias), c: bytes, c16: color16, alpha, weight });
            }
            color16 = [color16[0].wrapping_add(color_delta[0]), color16[1].wrapping_add(color_delta[1]), color16[2].wrapping_add(color_delta[2])];
            alpha16 = alpha16.wrapping_add(alpha_delta);
            major = major.wrapping_add(step);
            if down {
                fraction = fraction.wrapping_sub(dfraction);
                if fraction < 0 {
                    fraction = fraction.wrapping_add(1 << 31);
                    minor = minor.wrapping_sub(1);
                }
            } else {
                fraction = fraction.wrapping_add(dfraction);
                if fraction >= 1 << 31 {
                    fraction = fraction.wrapping_sub(1 << 31);
                    minor = minor.wrapping_add(1);
                }
            }
        }
        out
    };

    let bias = tri::RASTER_BIAS;
    let ibias = tri::RASTER_BIAS_INT;
    let bounds = [[ibias, ibias + 16], [ibias, ibias + 16]];
    let colors = [[37.0, 251.0, 3.0, 255.0], [229.0, 17.0, 97.0, 32.0]];
    let coords: Vec<f32> = (0..32).map(|k| bias + 0.5 + k as f32 / 8.0).collect();
    let (mut pairs, mut fragments, mut xmajor, mut ymajor, mut empty) = (0usize, 0usize, 0usize, 0usize, 0usize);
    for &x0 in &coords {
        for &y0 in &coords {
            for &x1 in &coords {
                for &y1 in &coords {
                    let (a, b) = (tri::Raster([x0, y0]), tri::Raster([x1, y1]));
                    let got = tri::aa_line_fast(a, b, colors, 255.0, bounds);
                    let want = reference_fast(a, b, colors, 255.0, bounds);
                    assert_eq!(got, want, "line {a:?} -> {b:?}");
                    let raw = |v: f32| i64::from(v.to_bits());
                    if (raw(x1) - raw(x0)).abs() > (raw(y1) - raw(y0)).abs() { xmajor += 1 } else { ymajor += 1 }
                    empty += usize::from(got.is_empty());
                    fragments += got.len();
                    pairs += 1;
                }
            }
        }
    }
    assert_eq!(pairs, 32usize.pow(4));
    assert!(xmajor > 400_000 && ymajor > 400_000, "axis coverage {xmajor}/{ymajor}");
    assert!(fragments > 1_000_000 && empty > 1000, "fragment coverage {fragments}, empty {empty}");

    // Long lines and exact 1/256-boundary positions. The swapped pair turns the same lattice
    // y-major; three alpha scales exercise the measured 16711680/scale alpha walk.
    let fine = [0.0, 1.0 / 256.0, 127.0 / 256.0, 0.5, 129.0 / 256.0, 255.0 / 256.0, 0.5 + 1.0 / 256.0];
    let mut fine_cases = 0usize;
    for scale in [31.0, 63.0, 255.0] {
        for &fx0 in &fine {
            for &fy0 in &fine {
                for &fx1 in &fine {
                    for &fy1 in &fine {
                        for swap in [false, true] {
                            let (a, b) = if swap {
                                (tri::Raster([bias + 2.0 + fy0, bias + 1.0 + fx0]), tri::Raster([bias + 13.0 + fy1, bias + 14.0 + fx1]))
                            } else {
                                (tri::Raster([bias + 1.0 + fx0, bias + 2.0 + fy0]), tri::Raster([bias + 14.0 + fx1, bias + 13.0 + fy1]))
                            };
                            let got = tri::aa_line_fast(a, b, colors, scale, bounds);
                            assert_eq!(got, reference_fast(a, b, colors, scale, bounds), "fine scale {scale} swap {swap} {a:?} -> {b:?}");
                            fine_cases += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(fine_cases, 3 * 7usize.pow(4) * 2);

    // Row clipping boxes: below the line, at one row, at the top and at the bottom. The minor
    // coordinate is held inside the box and its fraction reset at the nearest edge.
    let a = tri::Raster([bias + 1.25, bias + 3.75]);
    let b = tri::Raster([bias + 14.75, bias + 12.25]);
    for rows in [[ibias, ibias + 1], [ibias + 2, ibias + 8], [ibias + 15, ibias + 16], [ibias + 20, ibias + 24]] {
        for xmajor_case in [false, true] {
            let (pa, pb) = if xmajor_case { (a, b) } else { (tri::Raster([a.0[1], a.0[0]]), tri::Raster([b.0[1], b.0[0]])) };
            let boxx = if xmajor_case { [[ibias, ibias + 16], rows] } else { [rows, [ibias, ibias + 16]] };
            let got = tri::aa_line_fast(pa, pb, colors, 255.0, boxx);
            assert_eq!(got, reference_fast(pa, pb, colors, 255.0, boxx), "rows {rows:?} xmajor {xmajor_case}");
        }
    }

    // End to end through gl: both special blends composite every fast fragment with the byte
    // formula over a gray destination. The vertex colors go through glColor4ub's measured
    // divide-then-scale round trip, including the values just below their nominal bytes.
    let frame = |body: &str| {
        let out = gl_law_run(body);
        assert_eq!(out.last().map(String::as_str), Some("glerr 0"));
        let hex = out.iter().find_map(|line| line.strip_prefix("read ")).unwrap();
        (0..256).map(|p| {
            let at = p * 8;
            std::array::from_fn(|k| u8::from_str_radix(&hex[at + 2 * k..at + 2 * k + 2], 16).unwrap())
        }).collect::<Vec<[u8; 4]>>()
    };
    let raster = |x: f32, y: f32| tri::Raster::of([x * 0.125 - 1.0, y * 0.125 - 1.0, 0.0, 1.0], [0, 0, 16, 16], 16);
    let (ra, rb) = (raster(1.5, 2.25), raster(14.5, 11.75));
    let channel = |v: u8| (f32::from(v) / 255.0) * 255.0;
    let line_colors = [
        [channel(200), channel(40), channel(10), channel(255)],
        [channel(20), channel(240), channel(100), channel(64)],
    ];
    let vertices = "gl glBegin 1\ngl glColor4ub 200 40 10 255\ngl glVertex2f 1.5 2.25\ngl glColor4ub 20 240 100 64\ngl glVertex2f 14.5 11.75\ngl glEnd\n";
    for (add, factors) in [(false, "0x302 0x303"), (true, "0x302 0x1")] {
        let body = format!(concat!(
            "gl glMatrixMode 0x1701\ngl glLoadIdentity\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\n",
            "gl glDisable 0xbd0\ngl glEnable 0xb20\ngl glEnable 0xbe2\ngl glBlendFunc {factors}\n",
            "gl glClearColor 0.5 0.5 0.5 1\ngl glClear 0x4000\n",
            "{vertices}",
            "glread 0 0 16 16 0x1908 0x1401 1024\nglerr"), factors = factors, vertices = vertices);
        let got = frame(&body);
        let mut want = vec![[128u8, 128, 128, 255]; 256];
        for p in tri::aa_line_fast(ra, rb, line_colors, 255.0, bounds) {
            assert!((0..16).contains(&p.x) && (0..16).contains(&p.row), "fast fragment outside: {p:?}");
            let w = (u32::from(p.weight) * u32::from(p.alpha)) >> 8;
            let at = ((15 - p.row) * 16 + p.x) as usize;
            let old = want[at];
            let mut px = [0u8; 4];
            for k in 0..3 {
                let (d, c) = (u32::from(old[k]), u32::from(p.c[k]));
                let cw = (w * c) >> 8;
                let v = if add { (d + cw).min(255) } else { (((255 - w) * d) >> 8) + cw };
                px[k] = u8::try_from(v).unwrap_or(0);
            }
            px[3] = 255;
            want[at] = px;
        }
        assert_eq!(got, want, "fast blend add {add}");
    }

    // (SRC_ALPHA, ZERO) is outside the two fast-path blends, so the same line takes the general
    // antialiased path. Composite that path independently as channel-unit color times its
    // coverage-scaled alpha factor over black; this pins the path selection rather than only
    // the arithmetic shared by the two special blends.
    let body = format!(concat!(
        "gl glMatrixMode 0x1701\ngl glLoadIdentity\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\n",
        "gl glDisable 0xbd0\ngl glEnable 0xb20\ngl glEnable 0xbe2\ngl glBlendFunc 0x302 0x0\n",
        "gl glClear 0x4000\n",
        "{vertices}",
        "glread 0 0 16 16 0x1908 0x1401 1024\nglerr"), vertices = vertices);
    let got = frame(&body);
    let mut want = vec![[0u8, 0, 0, 255]; 256];
    for p in tri::aa_line(ra, rb, line_colors, tri::AaWidth::of(1.0), None) {
        if !(0..16).contains(&p.x) || !(0..16).contains(&p.row) {
            continue;
        }
        let at = ((15 - p.row) * 16 + p.x) as usize;
        let alpha = p.c[3] / 255.0;
        let mut px = [0u8, 0, 0, 255];
        for k in 0..3 {
            px[k] = u8::try_from(tri::trunc(p.c[k] * alpha)).unwrap_or(0);
        }
        want[at] = px;
    }
    assert_eq!(got, want, "other blends take the general path");
}

/// Wide and general-path smooth lines are exact. Width quantization is checked through every
/// eighth-width boundary and clamp. The general octant-walk rasterizer is compared with an
/// independent float32/fixed-point reconstruction over tens of thousands of endpoint and width
/// combinations, including long 1/256-boundary lines, exact fragment colors, coverages and row
/// positions. End-to-end framebuffer cases then pin the wide-blend float formula and the three
/// conditions that select the general path: width, GL_NICEST and destination alpha bits.
#[test]
fn wide_smooth_line_general_path_is_exact() {
    // Widths below 1/2 clamp there, widths at or above 10 clamp there, and the interior is the
    // nearest multiple of 1/8. Probe both sides of every rounding boundary in the interior.
    let reference_width = |w: f32| {
        if w <= 0.5 { 0.5 } else if w >= 10.0 { 10.0 } else { 0.5 + ((w - 0.5) * 8.0 + 0.5).trunc() / 8.0 }
    };
    for w in [-1.0f32, 0.0, 0.49, 0.5, 0.5 + f32::EPSILON, 9.99, 10.0, 20.0] {
        assert_eq!(tri::AaWidth::of(w).get().to_bits(), reference_width(w).to_bits(), "clamp width {w}");
    }
    for k in 0..76 {
        let boundary = 0.5 + (k as f32 + 0.5) * 0.125;
        for delta in [-1.0 / 1024.0, 0.0, 1.0 / 1024.0] {
            let w = boundary + delta;
            assert_eq!(tri::AaWidth::of(w).get().to_bits(), reference_width(w).to_bits(), "width boundary k{k} delta {delta}");
        }
    }

    fn step_walk(
        fraction: &mut i32,
        l: &mut f32,
        d: &mut f32,
        x: &mut i64,
        y: &mut i64,
        sign: i32,
        dfraction: i32,
        big: [i64; 2],
        little: [i64; 2],
        dl: [f32; 2],
        dd: [f32; 2],
    ) {
        *fraction = if sign > 0 { fraction.wrapping_add(dfraction) } else { fraction.wrapping_sub(dfraction) };
        let use_big = if *fraction < 0 {
            *fraction &= i32::MAX;
            true
        } else {
            false
        };
        let (m, dl, dd) = if use_big { (big, dl[0], dd[0]) } else { (little, dl[1], dd[1]) };
        if sign > 0 {
            *l += dl;
            *d += dd;
            *x = x.wrapping_add(m[0]);
            *y = y.wrapping_add(m[1]);
        } else {
            *l -= dl;
            *d -= dd;
            *x = x.wrapping_sub(m[0]);
            *y = y.wrapping_sub(m[1]);
        }
    }

    // An independent reconstruction of the measured octant walk. It keeps the geometric walk in
    // float32, the minor-axis Bresenham fraction in wrapping 2^31 fixed point, restarts the
    // color walk at the first end for every row, attenuates coverage along both ends, and drops
    // exactly nonpositive coverage. It does not call tri::aa_line.
    let reference_line = |a: tri::Raster, b: tri::Raster, colors: [[f32; 4]; 2], width: tri::AaWidth| {
        let ([x0, y0], [x1, y1]) = (a.0, b.0);
        let (dx, dy) = (x1 - x0, y1 - y0);
        let real = ((dx * dx + dy * dy) as f64).sqrt() as f32;
        let inv = if real == 0.0 { 0.0 } else { 1.0 / real };
        let (dldx, dldy) = (dx * inv, dy * inv);
        let (dddx, dddy) = (-dldy, dldx);
        let sw = width.get();
        let (xmajor, sx, sy) = if dx > 0.0 {
            if dy > 0.0 { (dx > dy, 1, 1) } else { (dx > -dy, 1, -1) }
        } else if dy > 0.0 {
            (-dx > dy, -1, 1)
        } else {
            (dx < dy, -1, -1)
        };
        let (fx, fy) = (sx as f32, sy as f32);
        let dl_big = fx * dldx + fy * dldy;
        let dd_big = fx * dddx + fy * dddy;
        let big = [i64::from(sx), i64::from(sy)];
        let (little, dl_little, dd_little) = if xmajor { ([i64::from(sx), 0], fx * dldx, fx * dddx) } else { ([0, i64::from(sy)], fy * dldy, fy * dddy) };
        let (m0, m1, n0, dm, dn, sign) = if xmajor { (x0, x1, y0, dx, dy, fx) } else { (y0, y1, x0, dy, dx, fy) };
        let start = tri::trunc(m0);
        let offset = if sign > 0.0 { (tri::float(start) + 0.5) - m0 } else { m0 - (tri::float(start) + 0.5) };
        let slope = dn / (sign * dm);
        let length = sign * dm;
        if length == 0.0 {
            return Vec::new();
        }
        let pixels = tri::trunc((sign * (m1 - m0)).ceil()).wrapping_add(1);
        let row_width = (sign * sw * real / dm).ceil();
        let rows = tri::trunc(row_width).wrapping_add(1);
        let minor = n0 + offset * slope - row_width * 0.5;
        let minor_int = tri::trunc(minor);
        let mut fraction = ((minor - tri::float(minor_int)) * 2f32.powi(31)) as i32;
        let dfraction = (slope * 2f32.powi(31)) as i32;
        let (mut x, mut y) = if xmajor { (start, minor_int) } else { (minor_int, start) };
        let walk_big = big;
        let walk_little = little;
        let walk_dl = [dl_big, dl_little];
        let walk_dd = [dd_big, dd_little];
        let inverse_delta = 1.0 / length;
        let dc = tri::zip4(colors[1], colors[0], |hi, lo| (hi - lo) * inverse_delta);
        let (ex, ey) = ((tri::float(x) + 0.5) - x0, (tri::float(y) + 0.5) - y0);
        let (mut l, mut d) = (ey * dldy + ex * dldx, ex * dddx + ey * dddy);
        let across_width = 0.5 * sw - 0.5;
        let line_length = real - 0.5;
        let bias = tri::RASTER_BIAS_INT;
        let mut out = Vec::new();
        for _ in 0..rows {
            while l > -0.5 {
                step_walk(&mut fraction, &mut l, &mut d, &mut x, &mut y, -1, dfraction, walk_big, walk_little, walk_dl, walk_dd);
            }
            while l <= -0.5 {
                step_walk(&mut fraction, &mut l, &mut d, &mut x, &mut y, 1, dfraction, walk_big, walk_little, walk_dl, walk_dd);
            }
            let (mut sl, mut sd, mut sf, mut px, mut py) = (l, d, fraction, x, y);
            let mut color = colors[0];
            for k in 0..pixels {
                let mut cover = if sd > across_width { (across_width - sd) + 1.0 } else if sd < -across_width { (sd + across_width) + 1.0 } else { 1.0 };
                if cover >= 0.0 {
                    if sl < 0.5 {
                        cover *= sl + 0.5;
                    } else if sl > line_length {
                        cover *= (line_length - sl) + 1.0;
                    }
                }
                if cover > 0.0 {
                    let mut c = color;
                    c[3] *= cover;
                    out.push(tri::AaLineFrag { x: px.wrapping_sub(bias), row: py.wrapping_sub(bias), c, cover, k });
                }
                color = tri::zip4(color, dc, |c, d| c + d);
                step_walk(&mut sf, &mut sl, &mut sd, &mut px, &mut py, 1, dfraction, walk_big, walk_little, walk_dl, walk_dd);
            }
            if xmajor {
                y = y.wrapping_add(1);
                l += dldy;
                d += dddy;
            } else {
                x = x.wrapping_add(1);
                l += dldx;
                d += dddx;
            }
        }
        out
    };

    let bias = tri::RASTER_BIAS;
    let colors = [[23.0, 240.0, 128.0, 200.0], [250.0, 31.0, 64.0, 40.0]];
    let coords: Vec<f32> = (0..12).map(|k| bias + 1.0 + k as f32 * 0.5).collect();
    let widths = [0.5, 1.5, 2.5, 4.0, 10.0].map(tri::AaWidth::of);
    let (mut cases, mut fragments, mut xmajor, mut ymajor, mut empty) = (0usize, 0usize, 0usize, 0usize, 0usize);
    for width in widths {
        for &x0 in &coords {
            for &y0 in &coords {
                for &x1 in &coords {
                    for &y1 in &coords {
                        let (a, b) = (tri::Raster([x0, y0]), tri::Raster([x1, y1]));
                        let got = tri::aa_line(a, b, colors, width, None);
                        let want = reference_line(a, b, colors, width);
                        assert_eq!(got, want, "width {} line {a:?} -> {b:?}", width.get());
                        if (x1 - x0).abs() > (y1 - y0).abs() { xmajor += 1 } else { ymajor += 1 }
                        empty += usize::from(got.is_empty());
                        fragments += got.len();
                        cases += 1;
                    }
                }
            }
        }
    }
    assert_eq!(cases, 5 * 12usize.pow(4));
    assert!(xmajor > 30_000 && ymajor > 30_000, "axis coverage {xmajor}/{ymajor}");
    assert!(fragments > 1_000_000 && empty > 500, "fragment coverage {fragments}, empty {empty}");

    // Long lines at exact 1/256 boundaries, in both major orientations and in both width-special
    // regimes. These exercise the sign/borrow recurrence and endpoint attenuation far from the
    // first end.
    let fine = [0.0, 1.0 / 256.0, 127.0 / 256.0, 0.5, 129.0 / 256.0, 255.0 / 256.0, 0.5 + 1.0 / 256.0];
    let mut fine_cases = 0usize;
    for width in [1.5, 3.5].map(tri::AaWidth::of) {
        for &fx0 in &fine {
            for &fy0 in &fine {
                for &fx1 in &fine {
                    for &fy1 in &fine {
                        for swap in [false, true] {
                            let (a, b) = if swap {
                                (tri::Raster([bias + 2.0 + fy0, bias + 1.0 + fx0]), tri::Raster([bias + 13.0 + fy1, bias + 14.0 + fx1]))
                            } else {
                                (tri::Raster([bias + 1.0 + fx0, bias + 2.0 + fy0]), tri::Raster([bias + 14.0 + fx1, bias + 13.0 + fy1]))
                            };
                            let got = tri::aa_line(a, b, colors, width, None);
                            assert_eq!(got, reference_line(a, b, colors, width), "fine width {} swap {swap} {a:?} -> {b:?}", width.get());
                            fine_cases += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(fine_cases, 2 * 7usize.pow(4) * 2);

    // End to end, the general path blends in float32 as d(1-a)+c*a in channel units. Check the
    // three independent reasons for taking it: a width rounding past one, GL_NICEST even at width
    // one, and destination alpha bits even at width one. The alpha-buffer case also checks the
    // alpha channel's analogous blend and its readback.
    let run = |ctx: &str, body: &str| {
        let text = format!("case law\n{ctx}{body}\nend\n");
        let cases = kikizake::case::parse_cases(&text);
        kikizake::model::run_case(&cases[0]).unwrap()
    };
    let frame = |out: &[String]| {
        assert_eq!(out.last().map(String::as_str), Some("glerr 0"));
        let hex = out.iter().find_map(|line| line.strip_prefix("read ")).unwrap();
        (0..256).map(|p| {
            let at = p * 8;
            std::array::from_fn(|k| u8::from_str_radix(&hex[at + 2 * k..at + 2 * k + 2], 16).unwrap())
        }).collect::<Vec<[u8; 4]>>()
    };
    let raster = |x: f32, y: f32| tri::Raster::of([x * 0.125 - 1.0, y * 0.125 - 1.0, 0.0, 1.0], [0, 0, 16, 16], 16);
    let (ra, rb) = (raster(1.5, 2.25), raster(14.5, 11.75));
    let channel = |v: u8| (f32::from(v) / 255.0) * 255.0;
    let line_colors = [
        [channel(200), channel(40), channel(10), channel(255)],
        [channel(20), channel(240), channel(100), channel(64)],
    ];
    let vertices = "gl glBegin 1\ngl glColor4ub 200 40 10 255\ngl glVertex2f 1.5 2.25\ngl glColor4ub 20 240 100 64\ngl glVertex2f 14.5 11.75\ngl glEnd\n";
    let ordinary_ctx = "glctx 32 choose 0x38 0 32 0 0 32 8\n";
    let alpha_ctx = "glctx 32 choose 0x38 0 32 8 0 32 8\n";
    for (label, ctx, setup, width, alpha_buffer) in [
        ("wide", ordinary_ctx, "gl glLineWidth 2.5\n", 2.5, false),
        ("wide15", ordinary_ctx, "gl glLineWidth 1.5\n", 1.5, false),
        ("nicest", ordinary_ctx, "gl glHint 0xc52 0x1102\n", 1.0, false),
        ("alpha", alpha_ctx, "", 1.0, true),
    ] {
        let body = format!(concat!(
            "gl glMatrixMode 0x1701\ngl glLoadIdentity\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\n",
            "gl glDisable 0xbd0\ngl glEnable 0xb20\ngl glEnable 0xbe2\ngl glBlendFunc 0x302 0x303\n",
            "{setup}gl glClearColor 0.5 0.5 0.5 0.5\ngl glClear 0x4000\n",
            "{vertices}",
            "glread 0 0 16 16 0x1908 0x1401 1024\nglerr"), setup = setup, vertices = vertices);
        let got = frame(&run(ctx, &body));
        let mut want = vec![[128u8, 128, 128, if alpha_buffer { 127 } else { 255 }]; 256];
        for p in tri::aa_line(ra, rb, line_colors, tri::AaWidth::of(width), None) {
            if !(0..16).contains(&p.x) || !(0..16).contains(&p.row) {
                continue;
            }
            let at = ((15 - p.row) * 16 + p.x) as usize;
            let old = want[at];
            let inv_scale = 1.0f32 / 255.0;
            let a = p.c[3] * inv_scale;
            let mut px = [0u8; 4];
            for k in 0..3 {
                let v = tri::float(i64::from(old[k])) * (1.0 - a) + p.c[k] * a;
                px[k] = u8::try_from(tri::trunc(v.trunc())).unwrap_or(0);
            }
            if alpha_buffer {
                let v = p.c[3] * a + tri::float(i64::from(old[3])) * (1.0 - a);
                px[3] = u8::try_from(tri::trunc(v.trunc())).unwrap_or(0);
            } else {
                px[3] = 255;
            }
            want[at] = px;
        }
        assert_eq!(got, want, "general path selection {label}");
    }

    // On a 16-bit target without alpha the alpha scale is red's 31. Colors are still interpolated
    // in those channel units, the blend adds the narrow-channel half before truncation, and the
    // stored five-bit channels read back to the nearest byte.
    let narrow_ctx = "glctx 16 choose 0x38 0 16 0 0 32 8\n";
    let body = format!(concat!(
        "gl glMatrixMode 0x1701\ngl glLoadIdentity\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\n",
        "gl glDisable 0xbd0\ngl glEnable 0xb20\ngl glEnable 0xbe2\ngl glBlendFunc 0x302 0x303\n",
        "gl glLineWidth 2.5\ngl glClearColor 1 1 1 1\ngl glClear 0x4000\n",
        "{vertices}",
        "glread 0 0 16 16 0x1908 0x1401 1024\nglerr"), vertices = vertices);
    let got = frame(&run(narrow_ctx, &body));
    let scale = 31.0f32;
    let narrow_channel = |v: u8| (f32::from(v) / 255.0) * scale;
    let narrow_colors = [
        [narrow_channel(200), narrow_channel(40), narrow_channel(10), narrow_channel(255)],
        [narrow_channel(20), narrow_channel(240), narrow_channel(100), narrow_channel(64)],
    ];
    let mut units = vec![[31u32, 31, 31, 0]; 256];
    for p in tri::aa_line(ra, rb, narrow_colors, tri::AaWidth::of(2.5), None) {
        if !(0..16).contains(&p.x) || !(0..16).contains(&p.row) {
            continue;
        }
        let at = ((15 - p.row) * 16 + p.x) as usize;
        let a = p.c[3] * (1.0 / scale);
        let mut px = units[at];
        for k in 0..3 {
            let v = tri::float(i64::from(px[k] as u8)) * (1.0 - a) + p.c[k] * a + 0.5;
            px[k] = u32::try_from(tri::trunc(v.trunc())).unwrap_or(0) & 31;
        }
        units[at] = px;
    }
    let want = units.iter().map(|px| {
        std::array::from_fn(|k| if k == 3 { 255 } else {
            let c = px[k] as f32 * (1.0 / scale);
            ((c * 255.0) + 0.5).floor() as u8
        })
    }).collect::<Vec<[u8; 4]>>();
    assert_eq!(got, want, "narrow-channel general blend");
}

/// Line depth interpolation uses the snapped major-axis length, not the exact geometric length:
/// the per-pixel change is (z1-z0)*(1/major_length) in float32, the first drawn pixel is the
/// depth at its own center, and later pixels add the fixed-point step with wrapping 32-bit
/// arithmetic. The test checks horizontal and vertical lines in both directions, plus a line
/// first clipped in clip coordinates, against every raw word of the 32-bit depth buffer.
#[test]
fn line_depth_fixed_point_walk_is_exact() {
    let snap = |ndc: f64, size: i64, center: i64| {
        let scaled = ndc * (size as f64 * 128.0 - 1.0);
        let rounded = (scaled * 65536.0).round() / 65536.0;
        center + rounded.round_ties_even() as i64
    };
    let center = 16 * 128;
    let ndc = |pixel_center: f64| pixel_center / 8.0 - 1.0;
    let fixed = |v: f32| (f64::from(v) * f64::from(1u32 << 31)).trunc() as i32;
    let stored = |v: i32| (v as u32) << 1;
    let depth_walk = |a: [f32; 4], b: [f32; 4]| {
        let pa = [snap(f64::from(a[0]), 16, center), snap(f64::from(a[1]), 16, center)];
        let pb = [snap(f64::from(b[0]), 16, center), snap(f64::from(b[1]), 16, center)];
        let major = usize::from((pb[1] - pa[1]).abs() >= (pb[0] - pa[0]).abs());
        let run = pb[major] - pa[major];
        let za = a[2] * 0.5 + 0.5;
        let zb = b[2] * 0.5 + 0.5;
        let dz = (zb - za) * (1.0 / (run as f32 / 256.0));
        let step = run.signum();
        move |first: i64, j: i64| {
            let at = za + ((first * 256 + 128 - pa[major]) as f32 / 256.0) * dz;
            let n = i32::try_from((j - first) * step).unwrap_or(i32::MAX);
            fixed(at).wrapping_add(fixed(dz * step as f32).wrapping_mul(n))
        }
    };
    let parse_depths = |out: &[String]| {
        let hex = out[1].strip_prefix("read ").unwrap();
        assert_eq!(hex.len(), 2048);
        (0..256).map(|p| u32::from_le_bytes((0..4).map(|k| u8::from_str_radix(&hex[p * 8 + 2 * k..p * 8 + 2 * k + 2], 16).unwrap()).collect::<Vec<_>>().try_into().unwrap())).collect::<Vec<_>>()
    };
    let clear_word = stored(fixed(1.0));
    for horizontal in [true, false] {
        for reverse in [false, true] {
            let (p0, p1) = if reverse { (14.5f64, 1.5f64) } else { (1.5, 14.5) };
            let (a, b) = if horizontal {
                ([ndc(p0) as f32, ndc(8.5) as f32, -0.5, 1.0], [ndc(p1) as f32, ndc(8.5) as f32, 0.5, 1.0])
            } else {
                ([ndc(8.5) as f32, ndc(p0) as f32, -0.5, 1.0], [ndc(8.5) as f32, ndc(p1) as f32, 0.5, 1.0])
            };
            let body = format!("gl glEnable 0xb71\ngl glClear 0x100\ngl glColor3f 1 0 0\ngl glBegin 1\ngl glVertex3f {} {} {}\ngl glVertex3f {} {} {}\ngl glEnd\nglread 0 0 16 16 0x1902 0x1405 1024\nglerr", a[0], a[1], a[2], b[0], b[1], b[2]);
            let out = gl_law_run(&body);
            assert_eq!(out.last().unwrap(), "glerr 0");
            let got = parse_depths(&out);
            let mut want = vec![clear_word; 256];
            let walk = depth_walk(a, b);
            let first = p0 as i64;
            let (lo, hi) = if reverse { (p1 as i64 + 1, p0 as i64) } else { (p0 as i64, p1 as i64 - 1) };
            for j in lo..=hi {
                let (x, y) = if horizontal { (j, 8) } else { (8, j) };
                want[y as usize * 16 + x as usize] = stored(walk(first, j));
            }
            assert_eq!(got, want, "horizontal {horizontal} reverse {reverse}");
        }
    }

    // Clipping interpolates the z coordinate in clip space before the same fixed-point walk.
    let y = ndc(8.5) as f32;
    let a0 = [-1.5f32, y, -1.0, 1.0];
    let b0 = [ndc(12.5) as f32, y, 0.5, 1.0];
    let db = b0[3] + b0[0];
    let da = a0[3] + a0[0];
    let t = db / (db - da);
    let cut: [f32; 4] = std::array::from_fn(|k| b0[k] + t * (a0[k] - b0[k]));
    let body = format!("gl glEnable 0xb71\ngl glClear 0x100\ngl glColor3f 1 0 0\ngl glBegin 1\ngl glVertex3f {} {} {}\ngl glVertex3f {} {} {}\ngl glEnd\nglread 0 0 16 16 0x1902 0x1405 1024\nglerr", a0[0], a0[1], a0[2], b0[0], b0[1], b0[2]);
    let out = gl_law_run(&body);
    let got = parse_depths(&out);
    let mut want = vec![clear_word; 256];
    let walk = depth_walk(cut, b0);
    for x in 0..12i64 {
        want[8 * 16 + x as usize] = stored(walk(0, x));
    }
    assert_eq!(got, want, "clipped horizontal");

    // A polygon outline with vertex depths that differ is exactly the explicit GL_LINE_LOOP
    // of the same vertices, in both the color and depth buffers.
    let vertices = [[-0.75f32, -0.5, -0.5], [0.75, -0.5, 0.0], [0.0, 0.75, 0.5]];
    let emit = |mode: u32, polygon_mode: Option<u32>| {
        let mut body = String::from("gl glEnable 0xb71
gl glClear 0x500
");
        if let Some(m) = polygon_mode { body.push_str(&format!("gl glPolygonMode 0x408 {m}
")); }
        body.push_str(&format!("gl glColor3f 1 0 0
gl glBegin {mode}
"));
        for v in vertices { body.push_str(&format!("gl glVertex3f {} {} {}
", v[0], v[1], v[2])); }
        body.push_str("gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glread 0 0 16 16 0x1902 0x1405 1024
glerr");
        gl_law_run(&body)
    };
    assert_eq!(emit(4, Some(0x1b01)), emit(2, None));
}

/// A smooth-polygon sample exactly on an edge line in float32 is inside exactly when the third
/// corner is not strictly on the line's positive side. The domain is both orientations of every
/// nondegenerate triangle whose vertices are a finite 5x5 lattice of eighth-pixel raster points
/// mixing sample and non-sample rows and columns, on both the 4x4 and 8x8 sample grids. Coverage
/// is compared with an independent edge-line scan of every pixel, and exact samples on rectangle
/// diagonals are checked to belong to exactly one of the two fan triangles.
#[test]
fn smooth_polygon_edge_ties_are_exact() {
    use std::collections::BTreeMap;

    #[derive(Clone, Copy)]
    struct TieEdge {
        a: f32,
        b: f32,
        c: f32,
        positive: bool,
    }

    fn edge(p: tri::Raster, q: tri::Raster, r: tri::Raster) -> TieEdge {
        let (p, q) = if (p.0[1], p.0[0]) <= (q.0[1], q.0[0]) { (p, q) } else { (q, p) };
        let (dy, dx) = (q.0[1] - p.0[1], q.0[0] - p.0[0]);
        let (a, b, c) = (-dy, dx, dy * p.0[0] - dx * p.0[1]);
        TieEdge { a, b, c, positive: (a * r.0[0] + b * r.0[1]) + c > 0.0 }
    }

    fn passes(e: TieEdge, x: f32, y: f32) -> (bool, bool, bool) {
        let v = (e.a * x + e.b * y) + e.c;
        ((v > 0.0) == e.positive, v == 0.0, e.positive)
    }

    fn coverage(v: [tri::Raster; 3], grid: tri::AaGrid) -> (BTreeMap<(i64, i64), u16>, usize, usize, usize, usize, usize) {
        let side = grid.side();
        let step = 1.0 / f32::from(side);
        let edges = [edge(v[0], v[1], v[2]), edge(v[1], v[2], v[0]), edge(v[2], v[0], v[1])];
        let range = |axis: usize| {
            let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
            for p in v {
                lo = lo.min(p.0[axis]);
                hi = hi.max(p.0[axis]);
            }
            tri::trunc(lo) - 1..=tri::trunc(hi) + 1
        };
        let mut out = BTreeMap::new();
        let (mut ties, mut positive_ties, mut negative_ties, mut decisive_positive, mut decisive_negative) = (0, 0, 0, 0, 0);
        for y in range(1) {
            for x in range(0) {
                let mut hits = 0u16;
                for ix in 0..side {
                    for iy in 0..side {
                        let px = x as f32 + (2 * ix + 1) as f32 * step * 0.5;
                        let py = y as f32 + (2 * iy + 1) as f32 * step * 0.5;
                        let results = edges.map(|e| passes(e, px, py));
                        for k in 0..results.len() {
                            let (_, tie, positive) = results[k];
                            if tie {
                                ties += 1;
                                if positive { positive_ties += 1 } else { negative_ties += 1 }
                                let decisive = results.iter().enumerate().all(|(j, &(inside, _, _))| j == k || inside);
                                if decisive && positive { decisive_positive += 1 }
                                if decisive && !positive { decisive_negative += 1 }
                            }
                        }
                        if results.iter().all(|&(inside, _, _)| inside) {
                            hits += 1;
                        }
                    }
                }
                if hits != 0 {
                    out.insert((x - tri::RASTER_BIAS_INT, y - tri::RASTER_BIAS_INT), hits);
                }
            }
        }
        (out, ties, positive_ties, negative_ties, decisive_positive, decisive_negative)
    }

    fn actual(v: [tri::Raster; 3], grid: tri::AaGrid) -> BTreeMap<(i64, i64), u16> {
        tri::aa_triangle(v, grid).into_iter().map(|p| ((p.x, p.row), p.cover.hits())).collect()
    }

    let point = |x: i64, y: i64| tri::Raster([
        tri::RASTER_BIAS + x as f32 * 0.125,
        tri::RASTER_BIAS + y as f32 * 0.125,
    ]);
    let lattice: Vec<_> = [2, 5, 8, 11, 14].into_iter().flat_map(|x| [2, 5, 8, 11, 14].into_iter().map(move |y| point(x, y))).collect();
    let mut triangles = 0usize;
    let (mut ties, mut positive_ties, mut negative_ties, mut decisive_positive, mut decisive_negative) = (0, 0, 0, 0, 0);
    for a in 0..lattice.len() {
        for b in a + 1..lattice.len() {
            for c in b + 1..lattice.len() {
                for order in [[a, b, c], [a, c, b]] {
                    let v = order.map(|i| lattice[i]);
                    let twice_area = (v[1].0[0] - v[0].0[0]) * (v[2].0[1] - v[0].0[1]) - (v[1].0[1] - v[0].0[1]) * (v[2].0[0] - v[0].0[0]);
                    if twice_area == 0.0 {
                        continue;
                    }
                    triangles += 1;
                    for grid in [tri::AaGrid::Four, tri::AaGrid::Eight] {
                        let (want, t, pos, neg, dp, dn) = coverage(v, grid);
                        assert_eq!(actual(v, grid), want, "triangle {v:?} grid {grid:?}");
                        ties += t;
                        positive_ties += pos;
                        negative_ties += neg;
                        decisive_positive += dp;
                        decisive_negative += dn;
                    }
                }
            }
        }
    }
    assert!(triangles > 1_000, "triangle lattice is too small: {triangles}");
    assert!(ties > 500, "the lattice does not exercise exact edge ties enough: {ties}");
    assert!(positive_ties > 100 && negative_ties > 100, "tie sides {positive_ties}/{negative_ties}");
    assert!(decisive_positive > 20 && decisive_negative > 20, "decisive tie sides {decisive_positive}/{decisive_negative}");

    let mut diagonal_ties = 0usize;
    for (ax, ay, bx, by) in [(2, 2, 14, 14), (5, 2, 17, 14), (2, 5, 14, 17)] {
        for reverse in [false, true] {
            let (a, b) = (point(ax, ay), point(bx, by));
            let quad = if reverse {
                [a, point(bx, ay), b, point(ax, by)]
            } else {
                [a, point(ax, by), b, point(bx, ay)]
            };
            for grid in [tri::AaGrid::Four, tri::AaGrid::Eight] {
                let first = [quad[0], quad[1], quad[2]];
                let second = [quad[2], quad[3], quad[0]];
                let (c1, ..) = coverage(first, grid);
                let (c2, ..) = coverage(second, grid);
                assert_eq!(actual(first, grid), c1, "first quad half {quad:?} {grid:?}");
                assert_eq!(actual(second, grid), c2, "second quad half {quad:?} {grid:?}");
                let d = edge(quad[0], quad[2], quad[1]);
                let side = grid.side();
                let step = 1.0 / f32::from(side);
                for y in tri::trunc(a.0[1]) - 1..=tri::trunc(b.0[1]) + 1 {
                    for x in tri::trunc(a.0[0]) - 1..=tri::trunc(b.0[0]) + 1 {
                        for ix in 0..side {
                            for iy in 0..side {
                                let px = x as f32 + (2 * ix + 1) as f32 * step * 0.5;
                                let py = y as f32 + (2 * iy + 1) as f32 * step * 0.5;
                                let on_segment = a.0[0].min(b.0[0]) <= px && px <= a.0[0].max(b.0[0]) && a.0[1].min(b.0[1]) <= py && py <= a.0[1].max(b.0[1]);
                                if passes(d, px, py).1 && on_segment {
                                    diagonal_ties += 1;
                                    let inside = |v: [tri::Raster; 3]| [edge(v[0], v[1], v[2]), edge(v[1], v[2], v[0]), edge(v[2], v[0], v[1])].into_iter().all(|e| passes(e, px, py).0);
                                    assert_ne!(inside(first), inside(second), "quad diagonal sample ({px},{py}) {quad:?}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(diagonal_ties > 20, "quad lattice does not exercise diagonal ties: {diagonal_ties}");
}


/// Smooth line colors follow the measured float32 walk exactly: clipping carries the endpoint
/// colors through the same clip interpolation, the first drawn major-axis pixel has the first
/// cut end's color, and each later step adds (c1-c0)*(1/major_length). Horizontal and vertical
/// lines in both directions are compared over the whole framebuffer, including lines clipped
/// by the window planes. Polygon line mode is also checked against the equivalent explicit

/// GL_LINE_LOOP for the same smooth vertices.
#[test]
fn smooth_line_color_walk_and_polygon_outline_are_exact() {
    let snap = |ndc: f64, size: i64, center: i64| {
        let scaled = ndc * (size as f64 * 128.0 - 1.0);
        let rounded = (scaled * 65536.0).round() / 65536.0;
        center + rounded.round_ties_even() as i64
    };
    let center_x = 0 * 256 + 16 * 128;
    let center_y = center_x;
    let ndc = |pixel_center: f64| pixel_center / 8.0 - 1.0;
    let color_walk = |a: [f32; 4], b: [f32; 4], ca: [f32; 4], cb: [f32; 4]| {
        let pa = [snap(f64::from(a[0]), 16, center_x), snap(f64::from(a[1]), 16, center_y)];
        let pb = [snap(f64::from(b[0]), 16, center_x), snap(f64::from(b[1]), 16, center_y)];
        let major = usize::from((pb[1] - pa[1]).abs() >= (pb[0] - pa[0]).abs());
        (pa[major], pb[major], major, move |first: i64, j: i64| {
            let run = pb[major] - pa[major];
            let n = ((j - first) * run.signum()) as f32;
            let per = 1.0 / (run.abs() as f32 / 256.0);
            { let out: [f32; 4] = std::array::from_fn(|k| ca[k] + n * ((cb[k] - ca[k]) * per)); out }
        })
    };
    let byte = |v: f32| (v * 255.0).floor() as u8;
    let read_pixels = |out: &[String]| {
        let hex = out[1].strip_prefix("read ").unwrap();
        (0..hex.len() / 8).map(|p| {
            let at = p * 8;
            (0..4).map(|k| u8::from_str_radix(&hex[at + 2 * k..at + 2 * k + 2], 16).unwrap()).collect::<Vec<_>>().try_into().unwrap()
        }).collect::<Vec<[u8; 4]>>()
    };
    let ca = [0.25f32, 0.5, 0.75, 1.0];
    let cb = [1.0f32, 0.25, 0.0, 1.0];
    let y = ndc(8.5);
    for (x0, x1, forward) in [(1.5f64, 14.5, true), (14.5, 1.5, false)] {
        let (a, b) = (vec![ndc(x0) as f32, y as f32, 0.0, 1.0], vec![ndc(x1) as f32, y as f32, 0.0, 1.0]);
        let body = format!("gl glBegin 1\ngl glColor3f {} {} {}\ngl glVertex3f {} {} 0\ngl glColor3f {} {} {}\ngl glVertex3f {} {} 0\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr", ca[0], ca[1], ca[2], a[0], a[1], cb[0], cb[1], cb[2], b[0], b[1]);
        let out = gl_law_run(&body);
        let got = read_pixels(&out);
        let av = [a[0], a[1], a[2], a[3]];
        let bv = [b[0], b[1], b[2], b[3]];
        let (_, _, _, color_at) = color_walk(av, bv, ca, cb);
        let first = x0 as i64;
        let (lo, hi) = if forward { (x0 as i64, x1 as i64 - 1) } else { (x1 as i64 + 1, x0 as i64) };
        let mut want = vec![[0u8, 0, 0, 255]; 256];
        for x in lo..=hi {
            let c = color_at(first, x);
            want[8 * 16 + x as usize] = [byte(c[0]), byte(c[1]), byte(c[2]), 255];
        }
        assert_eq!(got, want, "horizontal forward {forward}");
    }

    let x = ndc(8.5);
    for (y0, y1, forward) in [(1.5f64, 14.5, true), (14.5, 1.5, false)] {
        let a = [x as f32, ndc(y0) as f32, 0.0, 1.0];
        let b = [x as f32, ndc(y1) as f32, 0.0, 1.0];
        let body = format!("gl glBegin 1
gl glColor3f {} {} {}
gl glVertex3f {} {} 0
gl glColor3f {} {} {}
gl glVertex3f {} {} 0
gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr", ca[0], ca[1], ca[2], a[0], a[1], cb[0], cb[1], cb[2], b[0], b[1]);
        let out = gl_law_run(&body);
        let got = read_pixels(&out);
        let (_, _, _, color_at) = color_walk(a, b, ca, cb);
        let first = y0 as i64;
        let (lo, hi) = if forward { (y0 as i64, y1 as i64 - 1) } else { (y1 as i64 + 1, y0 as i64) };
        let mut want = vec![[0u8, 0, 0, 255]; 256];
        for yy in lo..=hi {
            let c = color_at(first, yy);
            want[yy as usize * 16 + 8] = [byte(c[0]), byte(c[1]), byte(c[2]), 255];
        }
        assert_eq!(got, want, "vertical forward {forward}");
    }

    // The same walk truncates directly into a 5-bit channel when dithering is off. Readback
    // then normalizes that stored quantum times the reciprocal and applies the independently
    // known unsigned-byte read conversion.
    {
        let a = [ndc(1.5) as f32, y as f32, 0.0, 1.0];
        let b = [ndc(14.5) as f32, y as f32, 0.0, 1.0];
        let body = format!("gl glDisable 0xbd0
gl glBegin 1
gl glColor3f {} {} {}
gl glVertex3f {} {} 0
gl glColor3f {} {} {}
gl glVertex3f {} {} 0
gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr", ca[0], ca[1], ca[2], a[0], a[1], cb[0], cb[1], cb[2], b[0], b[1]);
        let out = gl16_law_run(&body);
        let got = read_pixels(&out);
        let (_, _, _, color_at) = color_walk(a, b, ca, cb);
        let mut want = vec![[0u8, 0, 0, 255]; 256];
        for x in 1..=13i64 {
            let c = color_at(1, x);
            let px: [u8; 4] = std::array::from_fn(|k| if k == 3 { 255 } else {
                let stored = (c[k] * 31.0).floor() as u32;
                let normalized = stored as f32 * (1.0 / 31.0);
                reference_read_from_float(normalized, 0x1401)[0]
            });
            want[8 * 16 + x as usize] = px;
        }
        assert_eq!(got, want, "horizontal 16 bit");
    }

    // A line entering from outside the left plane: clip x=-w in float32, carry the colors
    // through the same interpolation, then begin the color walk with that cut color at x=0.
    {
        let xoutside = -1.5f32;
        let xinside = ndc(12.5) as f32;
        let a = [xoutside, y as f32, 0.0, 1.0];
        let b = [xinside, y as f32, 0.0, 1.0];
        let db = b[3] + b[0];
        let da = a[3] + a[0];
        let t = db / (db - da);
        let cut: [f32; 4] = std::array::from_fn(|k| b[k] + t * (a[k] - b[k]));
        let ccut: [f32; 4] = std::array::from_fn(|k| cb[k] + t * (ca[k] - cb[k]));
        let body = format!("gl glBegin 1\ngl glColor3f {} {} {}\ngl glVertex3f {} {} 0\ngl glColor3f {} {} {}\ngl glVertex3f {} {} 0\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr", ca[0], ca[1], ca[2], a[0], a[1], cb[0], cb[1], cb[2], b[0], b[1]);
        let out = gl_law_run(&body);
        let got = read_pixels(&out);
        let (_, _, _, color_at) = color_walk(cut, b, ccut, cb);
        let mut want = vec![[0u8, 0, 0, 255]; 256];
        for x in 0..12 {
            let c = color_at(0, x);
            want[8 * 16 + x as usize] = [byte(c[0]), byte(c[1]), byte(c[2]), 255];
        }
        assert_eq!(got, want, "cut horizontal");
    }

    // GL_LINE polygon mode of this smooth triangle is exactly the explicit GL_LINE_LOOP of the
    // same vertices and colors over the whole framebuffer.
    let vertices = [[-0.75f32, -0.5, 0.0], [0.75, -0.5, 0.0], [0.0, 0.75, 0.0]];
    let colors = [[1.0f32, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let emit = |mode: u32, polygon_mode: Option<u32>| {
        let mut body = String::new();
        if let Some(m) = polygon_mode { body.push_str(&format!("gl glPolygonMode 0x408 {m}\n")); }
        body.push_str(&format!("gl glBegin {mode}\n"));
        for (v, c) in zip_eq(vertices.iter(), colors) {
            body.push_str(&format!("gl glColor3f {} {} {}\ngl glVertex3f {} {} {}\n", c[0], c[1], c[2], v[0], v[1], v[2]));
        }
        body.push_str("gl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr");
        gl_law_run(&body)
    };
    assert_eq!(emit(4, Some(0x1b01)), emit(2, None));
}

/// Undefined memory is represented honestly as "any byte": in a pixel format with alpha, a
/// fresh context's undefined alpha and depth read back as wildcards, and an accumulation buffer
/// never loaded or cleared returns wildcards into every channel. The comparator's wildcard
/// semantics are checked for every byte value at every channel position; a defined position
/// matches only its own byte.
#[test]
fn undefined_reads_are_any_bytes_exhaustively() {
    let text = concat!(
        "case law\nglctx 32 choose 0x38 0 32 1 0 32 8\n",
        "glread 0 0 1 1 0x1908 0x1401 4\n",
        "glread 0 0 1 1 0x1902 0x1405 4\n",
        "gl glAccum 0x102 1\nglread 0 0 1 1 0x1908 0x1401 4\nglerr\nend\n"
    );
    let case = kikizake::case::parse_cases(text);
    let out = kikizake::model::run_case(&case[0]).unwrap();
    assert_eq!(&out[1..], [
        "read 000000??",
        "read ????????",
        "read ????????",
        "glerr 0",
    ]);
    for pos in 0..4 {
        for defined in 0u8..=255 {
            for wildcard in [false, true] {
                let mut want: Vec<String> = (0..4).map(|_| "00".to_string()).collect();
                want[pos] = if wildcard { "??".to_string() } else { format!("{defined:02x}") };
                let want = format!("read {}", want.concat());
                for got in 0u8..=255 {
                    let mut bytes = [0u8; 4];
                    bytes[pos] = got;
                    let line = format!("read {}", bytes.map(|b| format!("{b:02x}")).concat());
                    assert_eq!(line_matches(Some(&want), Some(&line)), wildcard || got == defined, "pos {pos} defined {defined} wildcard {wildcard} got {got}");
                }
            }
        }
    }
}

/// Perspective division uses the measured float32 matrix pipeline: projection times modelview,
/// every clip row summed from its w term in the measured order, then x/y/z multiplied by 1/w.
/// Smooth triangles drawn with glVertex4f are framebuffer-identical to independently computed
/// divided corners replayed at w=1; negative/zero-w points vanish while positive-w points land
/// at the same divided position. A flat-depth case also checks the float32 window-depth center
/// against the raw 32-bit depth word.
#[test]
fn perspective_matrix_divide_and_window_depth_are_exact() {
    let mat_mul = |a: [f32; 16], b: [f32; 16]| {
        let mut r = [0f32; 16];
        for c in 0..4 {
            for row in 0..4 {
                r[c * 4 + row] = a[row] * b[c * 4] + a[4 + row] * b[c * 4 + 1] + a[8 + row] * b[c * 4 + 2] + a[12 + row] * b[c * 4 + 3];
            }
        }
        r
    };
    let frustum = |l: f64, r: f64, b: f64, t: f64, n: f64, f: f64| {
        let mut m = [0f32; 16];
        m[0] = (2.0 * n / (r - l)) as f32;
        m[5] = (2.0 * n / (t - b)) as f32;
        m[8] = ((r + l) / (r - l)) as f32;
        m[9] = ((t + b) / (t - b)) as f32;
        m[10] = (-(f + n) / (f - n)) as f32;
        m[11] = -1.0;
        m[14] = (-2.0 * f * n / (f - n)) as f32;
        m
    };
    let setup = |mv: [f32; 6], fr: [f64; 6]| {
        let mut model = [0f32; 16];
        model[0] = 1.0; model[5] = 1.0; model[10] = 1.0; model[15] = 1.0;
        model[12] = mv[0]; model[13] = mv[1]; model[14] = mv[2];
        for c in 0..3 {
            for row in 0..4 { model[c * 4 + row] *= mv[3 + c]; }
        }
        let projection = frustum(fr[0], fr[1], fr[2], fr[3], fr[4], fr[5]);
        let combined = mat_mul(projection, model);
        let text = format!("gl glMatrixMode 0x1700\ngl glTranslatef {} {} {}\ngl glScalef {} {} {}\ngl glMatrixMode 0x1701\ngl glFrustum {} {} {} {} {} {}\n", mv[0], mv[1], mv[2], mv[3], mv[4], mv[5], fr[0], fr[1], fr[2], fr[3], fr[4], fr[5]);
        (combined, text)
    };
    let clip = |m: [f32; 16], v: [f32; 4]| {
        let (x, y, z, w) = (v[0], v[1], v[2], v[3]);
        { let out: [f32; 4] = std::array::from_fn(|row| ((m[12 + row] * w + m[row] * x) + m[4 + row] * y) + m[8 + row] * z); out }
    };
    let mv = [0.25f32, -0.125, -2.0, 1.5, 0.75, 1.0];
    let fr = [-1.25f64, 0.75, -0.5, 1.5, 0.75, 4.5];
    let (matrix, matrices) = setup(mv, fr);
    let colors = [[1.0f32, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0], [0.0, 0.0, 1.0, 1.0]];
    for vertices in [
        [[-0.35f32, -0.2, 0.0, 1.0], [0.55, -0.3, 0.0, 1.5], [-0.1, 0.55, 0.0, 0.75]],
        [[-0.5f32, 0.1, -0.25, 1.25], [0.45, 0.2, 0.25, 1.0], [0.0, -0.45, 0.5, 1.5]],
    ] {
        let clipped = vertices.map(|v| clip(matrix, v));
        let divided = clipped.map(|c| [c[0] * (1.0 / c[3]), c[1] * (1.0 / c[3]), c[2] * (1.0 / c[3])]);
        assert!(divided.iter().all(|v| v.iter().all(|x| x.abs() < 0.95)), "test vertex outside: {divided:?}");
        let mut actual = matrices.clone();
        actual.push_str("gl glBegin 4\n");
        for (v, c) in zip_eq(vertices.iter(), colors) {
            actual.push_str(&format!("gl glColor4f {} {} {} {}\ngl glVertex4f {} {} {} {}\n", c[0], c[1], c[2], c[3], v[0], v[1], v[2], v[3]));
        }
        actual.push_str("gl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr");
        let mut expect = String::from("gl glBegin 4\n");
        for (v, c) in zip_eq(divided.iter(), colors) {
            expect.push_str(&format!("gl glColor4f {} {} {} {}\ngl glVertex3f {} {} {}\n", c[0], c[1], c[2], c[3], v[0], v[1], v[2]));
        }
        expect.push_str("gl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr");
        assert_eq!(gl_law_run(&actual), gl_law_run(&expect), "vertices {vertices:?} divided {divided:?}");
    }

    for w in [-1.0f32, 0.0, 0.5] {
        let vertex = [0.25f32, -0.2, 0.0, w];
        let c = clip(matrix, vertex);
        let mut actual = matrices.clone();
        actual.push_str(&format!("gl glColor3f 1 0 0\ngl glBegin 0\ngl glVertex4f {} {} {} {}\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr", vertex[0], vertex[1], vertex[2], vertex[3]));
        let expected = if w > 0.0 {
            let d = [c[0] * (1.0 / c[3]), c[1] * (1.0 / c[3])];
            format!("gl glColor3f 1 0 0\ngl glBegin 0\ngl glVertex2f {} {}\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr", d[0], d[1])
        } else {
            "glread 0 0 16 16 0x1908 0x1401 1024\nglerr".to_string()
        };
        assert_eq!(gl_law_run(&actual), gl_law_run(&expected), "point w {w}");
    }

    let flat = [[-1.5f32, -1.0, 0.0, 1.0], [1.5, -1.0, 0.0, 1.0], [0.0, 4.0, 0.0, 1.0]];
    let zclip = clip(matrix, flat[0]);
    let zndc = zclip[2] * (1.0 / zclip[3]);
    let window = zndc * 0.5 + 0.5;
    let fixed = (f64::from(window) * f64::from(1u32 << 31)).trunc() as i32;
    let stored = (fixed as u32) << 1;
    let mut body = matrices.clone();
    body.push_str("gl glEnable 0xb71\ngl glClear 0x100\ngl glColor3f 1 0 0\ngl glBegin 4\n");
    for v in flat { body.push_str(&format!("gl glVertex4f {} {} {} {}\n", v[0], v[1], v[2], v[3])); }
    body.push_str("gl glEnd\nglread 8 8 1 1 0x1902 0x1405 4\nglerr");
    let out = gl_law_run(&body);
    let want = stored.to_le_bytes().map(|b| format!("{b:02x}")).concat();
    assert_eq!(out[1], format!("read {want}"), "zndc {zndc} window {window}");
}

/// Smooth triangle colors are the exact double-precision planes through the snapped corners,
/// narrowed to float32 for the fragment and stored by floor(c*255+1/32). The independent plane
/// uses the measured barycentric operation order and is checked at every covered pixel of acute,
/// obtuse, reversed, tie-snapped and subpixel triangles; coverage itself is the separately proved
/// triangle edge walk. Flat shading is the provoking (last) vertex's color at every pixel.
#[test]
fn smooth_triangle_color_planes_are_exact() {
    let snap = |ndc: f32| {
        let scaled = f64::from(ndc) * 2047.0;
        let d = (scaled * 65536.0).round() / 65536.0;
        2048 + d.round_ties_even() as i64
    };
    let ndc = |scaled: f64| (scaled / 2047.0) as f32;
    let plane = |v: [[i64; 2]; 3], value: [[f32; 4]; 3], x: i64, y: i64| {
        let (cx, cy) = ((x * 256 + 128) as f64, (y * 256 + 128) as f64);
        let [a, b, c] = v.map(|p| (p[0] as f64, p[1] as f64));
        let area = (b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1);
        let l1 = ((cx - a.0) * (c.1 - a.1) - (c.0 - a.0) * (cy - a.1)) / area;
        let l2 = ((b.0 - a.0) * (cy - a.1) - (cx - a.0) * (b.1 - a.1)) / area;
        { let out: [f32; 4] = std::array::from_fn(|k| (f64::from(value[0][k]) + (f64::from(value[1][k]) - f64::from(value[0][k])) * l1 + (f64::from(value[2][k]) - f64::from(value[0][k])) * l2) as f32); out }
    };
    let colors = [
        [1.0f32, 0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0, 1.0],
        [0.0, 0.0, 1.0, 1.0],
    ];
    let triangles: Vec<[[f64; 2]; 3]> = vec![
        [[-1024.0, -1024.0], [1024.0, -1024.0], [0.0, 1024.0]],
        [[0.0, 1024.0], [1024.0, -1024.0], [-1024.0, -1024.0]],
        [[-1536.0, -768.5], [511.5, -256.0], [1024.0, 1536.0]],
        [[-2000.0, -2000.0], [2000.0, -1024.0], [-256.0, 2000.0]],
        [[-768.5, -768.5], [768.5, -768.5], [-768.5, 768.5]],
        [[-1000.0, -1000.0], [1000.0, -999.5], [-999.5, 1000.0]],
    ];
    for tri in triangles {
        let p: Vec<f32> = tri.iter().flatten().map(|v| ndc(*v)).collect();
        let verts: [[i64; 2]; 3] = std::array::from_fn(|i| [snap(p[2 * i]), snap(p[2 * i + 1])]);
        let mut body = String::from("gl glBegin 4\n");
        for i in 0..3 {
            let c = colors[i];
            body += &format!("gl glColor4f {} {} {} {}\ngl glVertex2f {} {}\n", c[0], c[1], c[2], c[3], p[2 * i], p[2 * i + 1]);
        }
        body += "gl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr";
        let out = gl_law_run(&body);
        let hex = out[1].strip_prefix("read ").unwrap();
        let chunks: Vec<_> = hex.as_bytes().chunks(8).map(|c| std::str::from_utf8(c).unwrap()).collect();
        let mut covered = 0;
        for i in 0..256 {
            if chunks[i] == "000000ff" { continue; }
            covered += 1;
            let (x, y) = ((i % 16) as i64, (i / 16) as i64);
            let color = plane(verts, colors, x, y);
            let bytes: Vec<String> = color.iter().map(|v| format!("{:02x}", (v.clamp(0.0, 1.0) * 255.0 + 1.0 / 32.0).floor() as u32)).collect();
            assert_eq!(chunks[i], bytes.concat(), "tri {tri:?} verts {verts:?} pixel ({x},{y}) color {:x?}", color.map(|v| v.to_bits()));
        }
        assert!(covered > 20, "tri {tri:?} covered {covered}");

        let flat = gl_law_run(&body.replacen("gl glBegin", "gl glShadeModel 0x1d00\ngl glBegin", 1));
        let flat_hex = flat[1].strip_prefix("read ").unwrap();
        let flat_chunks: Vec<_> = flat_hex.as_bytes().chunks(8).map(|c| std::str::from_utf8(c).unwrap()).collect();
        for i in 0..256 {
            if chunks[i] != "000000ff" {
                assert_eq!(flat_chunks[i], "0000ffff", "flat tri {tri:?} pixel {i}");
            }
        }
    }
}


/// View-volume cuts interpolate smooth colors linearly in clip coordinates. Each triangle here
/// is clipped independently through the six measured half-spaces, expanded as the fan the fill
/// uses, and compared with explicitly replaying those clipped fan triangles over the complete
/// framebuffer.
#[test]
fn clipped_triangle_color_interpolation_matches_independent_fan() {
    fn cut_halfspace(poly: &[[f32; 8]], distance: impl Fn([f32; 8]) -> f32) -> Vec<[f32; 8]> {
        let mut out = Vec::new();
        for (&a, b) in zip_eq(poly.iter().cycle().skip(poly.len().saturating_sub(1)).take(poly.len()), poly.iter()) {
            let (da, db) = (distance(a), distance(*b));
            if (da >= 0.0) != (db >= 0.0) {
                let (inside, outside, di, dout) = if da >= 0.0 { (a, *b, da, db) } else { (*b, a, db, da) };
                let t = di / (di - dout);
                out.push(std::array::from_fn(|k| inside[k] + t * (outside[k] - inside[k])));
            }
            if db >= 0.0 { out.push(*b); }
        }
        out
    }
    let emit = |vertices: &[[f32; 8]], mode: u32| {
        let mut body = String::from("gl glBegin ");
        body += &mode.to_string();
        for v in vertices {
            body += &format!("\ngl glColor4f {} {} {} {}\ngl glVertex3f {} {} {}", v[4], v[5], v[6], v[7], v[0], v[1], v[2]);
        }
        body += "\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr";
        gl_law_run(&body)
    };
    for original in [
        [[-1.2f32, -0.5, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0], [0.8, -0.5, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0], [0.0, 0.9, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0]],
        [[-0.8f32, -1.2, 0.0, 1.0, 1.0, 0.25, 0.0, 1.0], [0.8, -0.4, 0.0, 1.0, 0.0, 1.0, 0.25, 1.0], [1.2, 0.8, 0.0, 1.0, 0.25, 0.0, 1.0, 1.0]],
    ] {
        let mut cut = original.to_vec();
        for (axis, sign) in [(0usize, -1.0f32), (0, 1.0), (1, -1.0), (1, 1.0), (2, -1.0), (2, 1.0)] {
            cut = cut_halfspace(&cut, |v| v[3] - sign * v[axis]);
        }
        let mut fan = Vec::new();
        for k in 1..cut.len().saturating_sub(1) { fan.extend([cut[0], cut[k], cut[k + 1]]); }
        assert!(!fan.is_empty());
        assert_eq!(emit(&original, 4), emit(&fan, 4), "cut {cut:?}");
    }
}


/// Fog is applied to each smooth polygon corner before color-plane interpolation: a fogged
/// triangle is bit-identical to replaying the same triangle with the independently computed
/// fogged corner colors and fog disabled. Covers linear, exp and exp2 factors, including clamped
/// negative eye depth, with the default black fog color.
#[test]
fn smooth_polygon_fog_happens_at_corners_before_interpolation() {
    let tri = [
        [-0.75f32, -0.75, -0.25, 1.0, 0.0, 0.0, 1.0],
        [0.8, -0.65, 0.35, 0.0, 1.0, 0.0, 1.0],
        [-0.1, 0.85, 0.75, 0.0, 0.0, 1.0, 1.0],
    ];
    let emit = |fog: Option<(u32, f32, f32, f32)>, values: [[f32; 7]; 3]| {
        let mut body = String::new();
        if let Some((mode, density, start, end)) = fog {
            body += &format!("gl glEnable 0xb60\ngl glFogf 0xb65 {mode}\ngl glFogf 0xb62 {density}\ngl glFogf 0xb63 {start}\ngl glFogf 0xb64 {end}\n");
        }
        body += "gl glBegin 4\n";
        for v in values {
            body += &format!("gl glColor4f {} {} {} {}\ngl glVertex3f {} {} {}\n", v[3], v[4], v[5], v[6], v[0], v[1], v[2]);
        }
        body += "gl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr";
        gl_law_run(&body)
    };
    for fog in [(0x2601, 1.0, 0.0, 1.0), (0x800, 0.75, 0.0, 1.0), (0x801, 1.25, 0.0, 1.0)] {
        let (mode, density, start, end) = fog;
        let fogged = tri.map(|v| {
            let c = f64::from(v[2]).abs() as f32;
            let f = match mode {
                0x2601 => (end - c) / (end - start),
                0x800 => (-(density * c)).exp(),
                _ => (-(density * c) * (density * c)).exp(),
            };
            let f = if f.is_nan() { 0.0 } else { f.clamp(0.0, 1.0) };
            [v[0], v[1], v[2], f * v[3] + (1.0 - f) * 0.0, f * v[4] + (1.0 - f) * 0.0, f * v[5] + (1.0 - f) * 0.0, v[6]]
        });
        assert_eq!(emit(Some(fog), tri), emit(None, fogged), "fog {fog:?}");
    }
}

/// A one-pixel antialiased line through the general path (forced by GL_NICEST) is exact end
/// to end: the oracle replays the measured pipeline - the proven octant walk of tri::aa_line
/// at width 1 with its coverage caps at both ends, the alpha times the coverage, and the
/// float32 blend d (1 - a) + c a truncated - over varied slopes, directions and lengths,
/// comparing every byte of the framebuffer.
#[test]
fn thin_smooth_line_general_path_is_exact() {
    let scaled = |v: f32, bits: u32| {
        let low = (v.trunc() as i64) & 0xFFFF_FFFF;
        u32::try_from(low).unwrap_or(0) & ((1u32 << bits) - 1)
    };
    let cases: [([f32; 2], [f32; 2], [f32; 3], [f32; 3]); 6] = [
        ([-0.8, -0.7], [0.85, 0.6], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ([0.85, 0.6], [-0.8, -0.7], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ([-0.9, 0.1], [0.9, 0.15], [0.0, 1.0, 0.5], [1.0, 0.5, 0.0]),
        ([0.0, -0.9], [0.05, 0.9], [0.7, 0.2, 0.9], [0.1, 0.8, 0.3]),
        ([-0.6, -0.85], [0.65, 0.8], [0.4, 0.9, 0.2], [0.9, 0.1, 0.6]),
        ([0.7, -0.8], [-0.65, 0.75], [0.2, 0.4, 0.8], [0.8, 0.6, 0.2]),
    ];
    for (a, b, ca, cb) in cases {
        let mut body = String::from("gl glClearColor 0.2 0.4 0.6 0.8
gl glClear 0x4000
gl glEnable 0xb20
gl glHint 0xc52 0x1102
gl glEnable 0xbe2
gl glBlendFunc 0x302 0x303
gl glBegin 1
");
        body += &format!("gl glColor3f {} {} {}
gl glVertex3f {} {} 0
", ca[0], ca[1], ca[2], a[0], a[1]);
        body += &format!("gl glColor3f {} {} {}
gl glVertex3f {} {} 0
", cb[0], cb[1], cb[2], b[0], b[1]);
        body += "gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr";
        let out = gl_law_run(&body);
        let hex = out[1].strip_prefix("read ").unwrap();
        let got: Vec<[u32; 4]> = (0..hex.len() / 8).map(|p| {
            let at = p * 8;
            std::array::from_fn(|k| u32::from_str_radix(&hex[at + 2 * k..at + 2 * k + 2], 16).unwrap())
        }).collect();
        let clear = [51u32, 102, 153, 255];
        let mut want = vec![clear; 256];
        let (ra, rb) = (aa_raster(a[0], a[1]), aa_raster(b[0], b[1]));
        let colors = [
            [ca[0] * 255.0, ca[1] * 255.0, ca[2] * 255.0, 255.0],
            [cb[0] * 255.0, cb[1] * 255.0, cb[2] * 255.0, 255.0],
        ];
        let frags = tri::aa_line(ra, rb, colors, tri::AaWidth::of(1.0), None);
        assert!(frags.len() > 10, "case {a:?}-{b:?} too few fragments {}", frags.len());
        let partial = frags.iter().filter(|f| f.cover < 1.0).count();
        assert!(partial > 3, "case {a:?}-{b:?} no partial coverage {partial}");
        for f in frags {
            let row_from_bottom = 15 - f.row;
            if !(0..16).contains(&row_from_bottom) || !(0..16).contains(&f.x) {
                continue;
            }
            let i = (row_from_bottom * 16 + f.x) as usize;
            let c = f.c;
            let d = want[i].map(|v| v as f32);
            let alpha = c[3] * (1.0f32 / 255.0);
            let mut px = [0u32; 4];
            for k in 0..3 {
                px[k] = scaled(d[k] * (1.0 - alpha) + c[k] * alpha, 8);
            }
            px[3] = 255;
            want[i] = px;
        }
        assert_eq!(got, want, "case {a:?}-{b:?}");
    }
}

/// The fast/general antialiased line routing is exact: a thin unblended line into a
/// no-alpha buffer takes the fast path, and visually neutral setups of GL_SCISSOR_TEST (a
/// full-window box), GL_STENCIL_TEST (always passing, keeping) and GL_COLOR_LOGIC_OP (GL_COPY)
/// each force the general path. Every frame is compared bit-exactly against the oracle of the
/// expected path, and the two oracles are asserted to differ so each comparison is decisive.
#[test]
fn smooth_line_fast_general_routing_is_exact() {
    let a = [-0.8f32, -0.7];
    let b = [0.85f32, 0.6];
    let ca = [1.0f32, 0.0, 0.0];
    let cb = [0.0f32, 0.0, 1.0];
    let draw = "gl glColor3f 1 0 0
gl glVertex3f -0.8 -0.7 0
gl glColor3f 0 0 1
gl glVertex3f 0.85 0.6 0
";
    let body_tail = format!("gl glBegin 1
{draw}gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr");
    let run = |prefix: &str| {
        let out = gl_law_run(&format!("{prefix}{body_tail}"));
        out[1].strip_prefix("read ").unwrap().to_string()
    };
    let (ra, rb) = (aa_raster(a[0], a[1]), aa_raster(b[0], b[1]));
    let colors = [
        [ca[0] * 255.0, ca[1] * 255.0, ca[2] * 255.0, 255.0],
        [cb[0] * 255.0, cb[1] * 255.0, cb[2] * 255.0, 255.0],
    ];
    let bias = tri::RASTER_BIAS_INT;
    let bounds = [[bias, bias + 16], [bias, bias + 16]];
    // oracle frames: fast path bytes unblended, general path coverage-scaled alpha only
    // visible through no blending: the unweighted channels truncated, alpha invisible - hmm,
    // unblended writes the full color regardless of coverage in both paths, so distinguish by
    // the pixel sets and channel values
    let mut fast_frame = vec!["000000ff".to_string(); 256];
    for f in tri::aa_line_fast(ra, rb, colors, 255.0, bounds) {
        let row_from_bottom = 15 - f.row;
        if (0..16).contains(&row_from_bottom) && (0..16).contains(&f.x) {
            fast_frame[(row_from_bottom * 16 + f.x) as usize] = format!("{:02x}{:02x}{:02x}ff", f.c[0], f.c[1], f.c[2]);
        }
    }
    let scaled = |v: f32, bits: u32| {
        let low = (v.trunc() as i64) & 0xFFFF_FFFF;
        u32::try_from(low).unwrap_or(0) & ((1u32 << bits) - 1)
    };
    let mut general_frame = vec!["000000ff".to_string(); 256];
    for f in tri::aa_line(ra, rb, colors, tri::AaWidth::of(1.0), None) {
        let row_from_bottom = 15 - f.row;
        if (0..16).contains(&row_from_bottom) && (0..16).contains(&f.x) {
            general_frame[(row_from_bottom * 16 + f.x) as usize] = format!("{:02x}{:02x}{:02x}ff", scaled(f.c[0], 8), scaled(f.c[1], 8), scaled(f.c[2], 8));
        }
    }
    assert_ne!(fast_frame, general_frame, "the two paths are not distinguishable for this line");
    let fast_joined = fast_frame.concat();
    let general_joined = general_frame.concat();
    let plain = run("gl glEnable 0xb20
");
    assert_eq!(plain, fast_joined, "plain thin line must be the fast path");
    for (name, prefix) in [
        ("scissor", "gl glEnable 0xb20
gl glEnable 0xc11
gl glScissor 0 0 16 16
"),
        ("stencil", "gl glEnable 0xb20
gl glEnable 0xb90
gl glStencilFunc 0x207 0 0xff
gl glStencilOp 0x1e00 0x1e00 0x1e00
"),
        ("logicop", "gl glEnable 0xb20
gl glEnable 0xbf2
gl glLogicOp 0x1503
"),
    ] {
        let got = run(prefix);
        assert_eq!(got, general_joined, "{name} must force the general path");
        assert_ne!(got, fast_joined, "{name} decisive against fast");
    }
}

/// Flat-shaded, fogged or depth-tested GL_LINE_SMOOTH lines are not antialiased: they are
/// drawn through the pipeline in the first end's (fogged) color without any coverage or
/// blend, but at the smooth stroke's positions - the very pixels the antialiased line would
/// cover. Each routing is pinned by the exact positions of the smooth-shaded antialiased
/// twin and the uniform first-end color of every pixel, decisive against the second end's
/// color and against the thin aliased line's positions.
#[test]
fn smooth_line_flat_fog_depth_route_to_aliased() {
    let frame = |prefix: &str, ca: [f32; 3], cb: [f32; 3]| {
        let mut body = String::from(prefix);
        body += "gl glBegin 1
";
        body += &format!("gl glColor3f {} {} {}
gl glVertex3f -0.8 -0.7 0
", ca[0], ca[1], ca[2]);
        body += &format!("gl glColor3f {} {} {}
gl glVertex3f 0.85 0.6 0
", cb[0], cb[1], cb[2]);
        body += "gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr";
        gl_law_run(&body)[1].clone()
    };
    let pixels = |hex: &str| {
        let h = hex.strip_prefix("read ").unwrap();
        (0..h.len() / 8).filter(|k| h[k * 8..k * 8 + 8] != *"000000ff").map(|k| (k % 16, k / 16, h[k * 8..k * 8 + 8].to_string())).collect::<Vec<_>>()
    };
    let red = [1.0f32, 0.0, 0.0];
    let blue = [0.0f32, 0.0, 1.0];
    // the antialiased smooth-shaded twin's positions
    let smooth_smooth = frame("gl glEnable 0xb20
", red, blue);
    let smooth_pos: Vec<_> = pixels(&smooth_smooth).iter().map(|(x, y, _)| (*x, *y)).collect();
    assert!(smooth_pos.len() > 20, "the antialiased line covers pairs of pixels");

    // flat: the same positions, every pixel the first end's red exactly
    let smooth_flat = frame("gl glEnable 0xb20
gl glShadeModel 0x1d00
", red, blue);
    let flat_px = pixels(&smooth_flat);
    let flat_pos: Vec<_> = flat_px.iter().map(|(x, y, _)| (*x, *y)).collect();
    assert_eq!(flat_pos, smooth_pos, "flat smooth line at the antialiased positions");
    assert!(flat_px.iter().all(|(_, _, c)| c == "ff0000ff"), "uniform first-end red, no antialiasing: {flat_px:?}");
    // decisive against the second end's color: swapped ends redraw blue
    let smooth_flat_swapped = frame("gl glEnable 0xb20
gl glShadeModel 0x1d00
", blue, red);
    assert!(pixels(&smooth_flat_swapped).iter().all(|(_, _, c)| c == "0000ffff"), "swapped: uniform first-end blue");
    assert_ne!(smooth_flat, smooth_flat_swapped, "the end whose color wins is decisive");
    // and against the thin aliased stroke's positions
    let aliased = frame("gl glShadeModel 0x1d00
gl glEnable 0xb71
gl glDepthFunc 0x207
", red, blue);
    assert_ne!(pixels(&aliased).len(), flat_px.len(), "the aliased stroke is thinner");

    // fogged: same positions, every pixel the first end's fogged color exactly
    let fog = "gl glEnable 0xb60
gl glFogi 0xb65 0x2601
gl glFogf 0xb63 -1.0
gl glFogf 0xb64 1.0
";
    let smooth_fogged = frame(&format!("gl glEnable 0xb20
{fog}"), red, blue);
    let fog_px = pixels(&smooth_fogged);
    let fog_pos: Vec<_> = fog_px.iter().map(|(x, y, _)| (*x, *y)).collect();
    assert_eq!(fog_pos, smooth_pos, "fogged smooth line at the antialiased positions");
    // linear fog -1..1 at eye z 0: factor 1/2 toward black, the red halved and truncated
    let fogged_red = format!("{:02x}0000ff", (255.0f32 * 0.5) as u32);
    assert!(fog_px.iter().all(|(_, _, c)| *c == fogged_red), "uniform fogged red {fogged_red}: {fog_px:?}");
    assert_ne!(smooth_fogged, smooth_flat, "the fog must be decisive");

    // depth tested: same positions, uniform first-end red
    let smooth_depth = frame("gl glEnable 0xb20
gl glEnable 0xb71
gl glDepthFunc 0x207
", red, blue);
    let depth_px = pixels(&smooth_depth);
    let depth_pos: Vec<_> = depth_px.iter().map(|(x, y, _)| (*x, *y)).collect();
    assert_eq!(depth_pos, smooth_pos, "depth-tested smooth line at the antialiased positions");
    assert!(depth_px.iter().all(|(_, _, c)| c == "ff0000ff"), "uniform first-end red");
    assert_ne!(smooth_depth, smooth_smooth, "no color interpolation without shading");

    // the full routing lattice: every combination of flat shading, fog and the depth test —
    // the line routes to the aliased pipeline exactly when any of the three holds, drawn at
    // the antialiased positions in the first end's (fogged) color either way
    for flat in [false, true] {
        for fogged in [false, true] {
            for depth in [false, true] {
                let mut prefix = String::from("gl glEnable 0xb20\n");
                if flat {
                    prefix += "gl glShadeModel 0x1d00\n";
                }
                if fogged {
                    prefix += fog;
                }
                if depth {
                    prefix += "gl glEnable 0xb71\ngl glDepthFunc 0x207\n";
                }
                let px = pixels(&frame(&prefix, red, blue));
                let pos: Vec<_> = px.iter().map(|(x, y, _)| (*x, *y)).collect();
                assert_eq!(pos, smooth_pos, "flat {flat} fog {fogged} depth {depth}: positions");
                if flat || fogged || depth {
                    let want = if fogged { fogged_red.clone() } else { "ff0000ff".to_string() };
                    assert!(px.iter().all(|(_, _, c)| *c == want), "flat {flat} fog {fogged} depth {depth}: uniform {want}: {px:?}");
                } else {
                    assert!(px.iter().any(|(_, _, c)| c != "ff0000ff"), "the unrouted line is coverage-blended");
                }
            }
        }
    }
}

/// An antialiased line in color-index mode takes the general path and its coverage lands in
/// the index's low four bits exactly as a smooth polygon's: the integer index masked off the
/// low bits, the coverage times 15 rounded in. End to end over varied slopes and varying
/// indices, every pixel of the index readback is the oracle's.
#[test]
fn smooth_line_color_index_coverage_bits_are_exact() {
    let cases: [([f32; 2], [f32; 2], i32, i32); 3] = [
        ([-0.8, -0.7], [0.85, 0.6], 80, 80),
        ([-0.9, 0.1], [0.9, 0.15], 48, 59),
        ([-0.6, -0.85], [0.65, 0.8], 64, 37),
    ];
    for (a, b, ia, ib) in cases {
        let body = format!("glctx 8 choose 0x38 1 8 0 0 32 8
gl glEnable 0xb20
gl glClearIndex 3
gl glClear 0x4000
gl glBegin 1
gl glIndexi {ia}
gl glVertex3f {} {} 0
gl glIndexi {ib}
gl glVertex3f {} {} 0
gl glEnd
glread 0 0 16 16 0x1900 0x1405 1024
glerr", a[0], a[1], b[0], b[1]);
        let text = format!("case law
{body}
end
");
        let case = kikizake::case::parse_cases(&text);
        let out = kikizake::model::run_case(&case[0]).unwrap();
        let hex = out.iter().find_map(|line| line.strip_prefix("read ")).unwrap();
        let got: Vec<u32> = (0..hex.len() / 8).map(|p| {
            let at = p * 8;
            u32::from_le_bytes((0..4).map(|k| u8::from_str_radix(&hex[at + 2 * k..at + 2 * k + 2], 16).unwrap()).collect::<Vec<_>>().try_into().unwrap())
        }).collect();
        let mut want = vec![3u32; 256];
        let (ra, rb) = (aa_raster(a[0], a[1]), aa_raster(b[0], b[1]));
        let colors = [[ia as f32, 0.0, 0.0, 1.0], [ib as f32, 0.0, 0.0, 1.0]];
        let frags = tri::aa_line(ra, rb, colors, tri::AaWidth::of(1.0), None);
        assert!(frags.len() > 10, "case {a:?}-{b:?} too few fragments");
        let partial = frags.iter().filter(|f| f.cover < 1.0).count();
        assert!(partial > 3, "case {a:?}-{b:?} no partial coverage {partial}");
        for f in frags {
            let row_from_bottom = 15 - f.row;
            if !(0..16).contains(&row_from_bottom) || !(0..16).contains(&f.x) {
                continue;
            }
            want[(row_from_bottom * 16 + f.x) as usize] = tri::index_coverage(f.c[0], f.c[3]).trunc() as u32;
        }
        if ia != ib {
            let varied = want.iter().copied().collect::<std::collections::BTreeSet<_>>().len();
            assert!(varied > 4, "case {a:?}-{b:?} barely varies: {varied}");
        }
        assert_eq!(got, want, "case {a:?}-{b:?}");
    }
}

/// A fast antialiased line into channels under 8 bits is exact: both pixels of a step written
/// unweighted in the step's channel-unit color (dither off), rounded into the narrow channels.
/// The oracle replays the proven 16.16 walk of tri::aa_line_fast in the 16-bit format's
/// channel units (31/31/31 in the 5/5/5 format), the byte extraction and the rounded narrow conversion, over
/// varied slopes and colors exact in float32, comparing every pixel of the readback.
#[test]
fn narrow_smooth_line_fast_path_is_exact() {
    let cases: [([f32; 2], [f32; 2], [f32; 3], [f32; 3]); 4] = [
        ([-0.8, -0.7], [0.85, 0.6], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ([0.85, 0.6], [-0.8, -0.7], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ([-0.9, 0.1], [0.9, 0.15], [0.0, 1.0, 0.5], [1.0, 0.5, 0.0]),
        ([-0.6, -0.85], [0.65, 0.8], [0.75, 0.375, 0.25], [0.125, 0.875, 0.625]),
    ];
    let scales = [31.0f32, 31.0, 31.0];
    for (a, b, ca, cb) in cases {
        let mut body = String::from("gl glDisable 0xbd0
gl glEnable 0xb20
gl glBegin 1
");
        body += &format!("gl glColor3f {} {} {}
gl glVertex3f {} {} 0
", ca[0], ca[1], ca[2], a[0], a[1]);
        body += &format!("gl glColor3f {} {} {}
gl glVertex3f {} {} 0
", cb[0], cb[1], cb[2], b[0], b[1]);
        body += "gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr";
        let out = gl16_law_run(&body);
        let hex = out[1].strip_prefix("read ").unwrap();
        let (ra, rb) = (aa_raster(a[0], a[1]), aa_raster(b[0], b[1]));
        let units = |c: [f32; 3]| [c[0] * scales[0], c[1] * scales[1], c[2] * scales[2], 31.0];
        let colors = [units(ca), units(cb)];
        let bias = tri::RASTER_BIAS_INT;
        let bounds = [[bias, bias + 16], [bias, bias + 16]];
        let frags = tri::aa_line_fast(ra, rb, colors, 31.0, bounds);
        assert!(frags.len() > 10, "case {a:?}-{b:?} too few fragments {}", frags.len());
        let scaled = |v: f32, bits: u32| {
            let low = (v.trunc() as i64) & 0xFFFF_FFFF;
            u32::try_from(low).unwrap_or(0) & ((1u32 << bits) - 1)
        };
        let mut want = vec![[0u8, 0, 0, 255]; 256];
        for f in frags {
            let row_from_bottom = 15 - f.row;
            if !(0..16).contains(&row_from_bottom) || !(0..16).contains(&f.x) {
                continue;
            }
            // unweighted narrow writes: the channel-unit byte rounded into the channel
            let ch = [
                scaled(f32::from(f.c[0]) + 0.5, 5),
                scaled(f32::from(f.c[1]) + 0.5, 5),
                scaled(f32::from(f.c[2]) + 0.5, 5),
            ];
            // readback: channel value times the reciprocal of its max, rounded into 8 bits
            let read = |v: u32, bits: u32| {
                let max = ((1u32 << bits) - 1) as f32;
                (v as f32 * (1.0 / max) * 255.0 + 0.5).floor() as u8
            };
            want[(row_from_bottom * 16 + f.x) as usize] = [read(ch[0], 5), read(ch[1], 5), read(ch[2], 5), 255];
        }
        let mut checked = 0;
        for k in 0..256 {
            let at = k * 8;
            let got = std::array::from_fn(|i| u8::from_str_radix(&hex[at + 2 * i..at + 2 * i + 2], 16).unwrap());
            assert_eq!(got, want[k], "case {a:?}-{b:?} pixel ({},{})", k % 16, k / 16);
            if want[k] != [0, 0, 0, 255] {
                checked += 1;
            }
        }
        assert!(checked > 10, "case {a:?}-{b:?} barely drawn {checked}");
        // decisive rounding: some channel-unit byte with fraction rounding both ways
    }
}

/// A fast antialiased line into narrow channels with dithering on is exact: the 16.16 color
/// plus the ordered-dither threshold of the pixel's own cell, truncated into the channel.
/// The oracle replays the walk's 16.16 colors and the 4x4 threshold matrix over varied
/// slopes, comparing every pixel.
#[test]
fn narrow_smooth_line_dither_is_exact() {
    let matrix = [[15u32, 7, 13, 5], [3, 11, 1, 9], [12, 4, 14, 6], [0, 8, 2, 10]];
    let cases: [([f32; 2], [f32; 2], [f32; 3], [f32; 3]); 3] = [
        ([-0.8, -0.7], [0.85, 0.6], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ([-0.9, 0.1], [0.9, 0.15], [0.0, 1.0, 0.5], [1.0, 0.5, 0.0]),
        ([-0.6, -0.85], [0.65, 0.8], [0.75, 0.375, 0.25], [0.125, 0.875, 0.625]),
    ];
    let scales = [31.0f32, 31.0, 31.0];
    for (a, b, ca, cb) in cases {
        let mut body = String::from("gl glEnable 0xbd0
gl glEnable 0xb20
gl glBegin 1
");
        body += &format!("gl glColor3f {} {} {}
gl glVertex3f {} {} 0
", ca[0], ca[1], ca[2], a[0], a[1]);
        body += &format!("gl glColor3f {} {} {}
gl glVertex3f {} {} 0
", cb[0], cb[1], cb[2], b[0], b[1]);
        body += "gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr";
        let out = gl16_law_run(&body);
        let hex = out[1].strip_prefix("read ").unwrap();
        let (ra, rb) = (aa_raster(a[0], a[1]), aa_raster(b[0], b[1]));
        let units = |c: [f32; 3]| [c[0] * scales[0], c[1] * scales[1], c[2] * scales[2], 31.0];
        let colors = [units(ca), units(cb)];
        let bias = tri::RASTER_BIAS_INT;
        let bounds = [[bias, bias + 16], [bias, bias + 16]];
        let frags = tri::aa_line_fast(ra, rb, colors, 31.0, bounds);
        assert!(frags.len() > 10, "case {a:?}-{b:?} too few fragments {}", frags.len());
        let scaled = |v: f32, bits: u32| {
            let low = (v.trunc() as i64) & 0xFFFF_FFFF;
            u32::try_from(low).unwrap_or(0) & ((1u32 << bits) - 1)
        };
        let mut want = vec![[0u8, 0, 0, 255]; 256];
        for f in frags {
            let row_from_bottom = 15 - f.row;
            if !(0..16).contains(&row_from_bottom) || !(0..16).contains(&f.x) {
                continue;
            }
            let x = f.x;
            let yb = row_from_bottom;
            let m = matrix[(yb.rem_euclid(4)) as usize][(x.rem_euclid(4)) as usize];
            let threshold = (m as f32 + 0.5) / 16.0;
            // the 16.16 color as channel units plus the pixel's threshold, truncated
            let unit = |v: i32| (v as f32) * (1.0 / 65536.0);
            let ch = [
                scaled(unit(f.c16[0]) + threshold, 5),
                scaled(unit(f.c16[1]) + threshold, 5),
                scaled(unit(f.c16[2]) + threshold, 5),
            ];
            let read = |v: u32, bits: u32| {
                let max = ((1u32 << bits) - 1) as f32;
                (v as f32 * (1.0 / max) * 255.0 + 0.5).floor() as u8
            };
            want[(row_from_bottom * 16 + f.x) as usize] = [read(ch[0], 5), read(ch[1], 5), read(ch[2], 5), 255];
        }
        for k in 0..256 {
            let at = k * 8;
            let got = std::array::from_fn(|i| u8::from_str_radix(&hex[at + 2 * i..at + 2 * i + 2], 16).unwrap());
            assert_eq!(got, want[k], "case {a:?}-{b:?} pixel ({},{})", k % 16, k / 16);
        }
    }
}

/// Smooth polygon colors are evaluated at the center of each pixel's covered samples' box
/// (the pixel's center when fully covered), not at a fixed point: the oracle replays the
/// measured pipeline with the row-sorted corners and distinct corner colors, and every pixel
/// of the framebuffer is compared bit-exactly. The cases make the box-center evaluation
/// decisive: a fully covered pixel's color differs measurably from its neighbors' partial-coverage
/// box centers, and the oracle would mismatch hundreds of bytes were the evaluation point the
/// pixel center throughout.
#[test]
fn smooth_polygon_colors_come_from_the_covered_box_center() {
    let raster: fn(f32, f32) -> tri::Raster = aa_raster;
    let scaled = |v: f32, bits: u32| {
        let low = (v.trunc() as i64) & 0xFFFF_FFFF;
        u32::try_from(low).unwrap_or(0) & ((1u32 << bits) - 1)
    };
    let cases: [([[f32; 2]; 3], [[f32; 3]; 3]); 3] = [
        ([[-0.7, -0.7], [0.8, -0.6], [-0.2, 0.8]], [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
        ([[0.1, 0.2], [0.9, 0.1], [0.45, 0.9]], [[0.9, 0.1, 0.4], [0.2, 0.8, 0.6], [0.5, 0.3, 0.7]]),
        ([[-0.9, 0.0], [0.9, 0.04], [0.0, 0.1]], [[1.0, 0.5, 0.0], [0.0, 0.5, 1.0], [0.7, 0.2, 0.9]]),
    ];
    let mut total_full = 0usize;
    for (corners, colors) in cases {
        let mut body = String::from("gl glClear 0x4000
gl glEnable 0xb41
gl glBegin 4
");
        for (v, c) in zip_eq(corners.iter(), colors.iter()) {
            body += &format!("gl glColor3f {} {} {}
gl glVertex3f {} {} 0
", c[0], c[1], c[2], v[0], v[1]);
        }
        body += "gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr";
        let out = gl_law_run(&body);
        let hex = out[1].strip_prefix("read ").unwrap();
        let got: Vec<[u32; 4]> = (0..hex.len() / 8).map(|p| {
            let at = p * 8;
            std::array::from_fn(|k| u32::from_str_radix(&hex[at + 2 * k..at + 2 * k + 2], 16).unwrap())
        }).collect();
        let mut want = vec![[0u32, 0, 0, 255]; 256];
        let v = corners.map(|c| raster(c[0], c[1]));
        let order = tri::Raster::up_the_rows([0, 1, 2], &v);
        let r = order.map(|i| v[i]);
        let cs = order.map(|i| colors[i]);
        let (mut partial, mut full) = (0usize, 0usize);
        for p in tri::aa_triangle(v, tri::AaGrid::Four) {
            let row_from_bottom = 15 - p.row;
            if !(0..16).contains(&row_from_bottom) || !(0..16).contains(&p.x) {
                continue;
            }
            let plane = |ch: usize| tri::aa_plane(r, [cs[0][ch] * 255.0, cs[1][ch] * 255.0, cs[2][ch] * 255.0], p.at);
            let c = [plane(0), plane(1), plane(2)];
            let px = [scaled(c[0], 8), scaled(c[1], 8), scaled(c[2], 8), 255];
            want[(row_from_bottom * 16 + p.x) as usize] = px;
            if p.cover.fraction() < 1.0 { partial += 1 } else { full += 1 }
        }
        total_full += full;
        assert!(partial > 3, "case {corners:?} coverage mix {partial}/{full}");
        // Decisiveness: evaluation at the pixel center throughout would mismatch at least one
        // partially covered pixel's bytes.
        let mut center_mismatches = 0usize;
        for p in tri::aa_triangle(v, tri::AaGrid::Four) {
            if p.cover.fraction() == 1.0 {
                continue;
            }
            let row_from_bottom = 15 - p.row;
            if !(0..16).contains(&row_from_bottom) || !(0..16).contains(&p.x) {
                continue;
            }
            let center = [tri::float(p.x) + 0.5 + tri::RASTER_BIAS, tri::float(p.row) + 0.5 + tri::RASTER_BIAS];
            let plane = |ch: usize| tri::aa_plane(r, [cs[0][ch] * 255.0, cs[1][ch] * 255.0, cs[2][ch] * 255.0], center);
            let wrong = [scaled(plane(0), 8), scaled(plane(1), 8), scaled(plane(2), 8)];
            if wrong != got[(row_from_bottom * 16 + p.x) as usize][..3] {
                center_mismatches += 1;
            }
        }
        assert!(center_mismatches > 3, "case {corners:?} box-center is not decisive: {center_mismatches}");
        assert_eq!(got, want, "case {corners:?}");
    }
    assert!(total_full > 5, "no fully covered pixels across cases: {total_full}");
}

/// Smooth polygon depths are the plane of the corners' window z in 2^32 fixed point,
/// evaluated at the covered samples' box center and truncated to the low 32 bits: the oracle
/// replays the measured corner transform (z (f - n) / 2 2^32 + (n + f) / 2 2^32 in float32)
/// and compares the whole depth frame bit-exactly, interior and edge pixels alike.
#[test]
fn smooth_polygon_depth_plane_truncates_exactly() {
    let raster: fn(f32, f32) -> tri::Raster = aa_raster;
    let cases: [[[f32; 3]; 3]; 3] = [
        [[-0.7, -0.7, -0.3], [0.8, -0.6, 0.6], [-0.2, 0.8, 0.1]],
        [[0.1, 0.2, 0.7], [0.9, 0.1, -0.4], [0.45, 0.9, 0.2]],
        [[-0.9, -0.5, 0.05], [0.9, -0.4, 0.55], [0.0, 0.85, -0.65]],
    ];
    for corners in cases {
        let mut body = String::from("gl glEnable 0xb71
gl glDepthFunc 0x207
gl glClear 0x100
gl glEnable 0xb41
gl glBegin 4
");
        for v in corners {
            body += &format!("gl glColor3f 1 0 0
gl glVertex3f {} {} {}
", v[0], v[1], v[2]);
        }
        body += "gl glEnd
glread 0 0 16 16 0x1902 0x1405 1024
glerr";
        let out = gl_law_run(&body);
        let hex = out[1].strip_prefix("read ").unwrap();
        let got: Vec<u32> = (0..hex.len() / 8).map(|p| {
            let at = p * 8;
            u32::from_le_bytes((0..4).map(|k| u8::from_str_radix(&hex[at + 2 * k..at + 2 * k + 2], 16).unwrap()).collect::<Vec<_>>().try_into().unwrap())
        }).collect();
        let v = corners.map(|c| raster(c[0], c[1]));
        let order = tri::Raster::up_the_rows([0, 1, 2], &v);
        let r = order.map(|i| v[i]);
        let range = 4_294_967_296.0f32;
        let (zscale, zcenter) = ((1.0f32 - 0.0) / 2.0 * range, (0.0f32 + 1.0) / 2.0 * range);
        let zr = order.map(|i| corners[i][2] * zscale + zcenter);
        let mut want = vec![0xffff_fffeu32; 256];
        let (mut written, mut edge) = (0usize, 0usize);
        for p in tri::aa_triangle(v, tri::AaGrid::Four) {
            let row_from_bottom = 15 - p.row;
            if !(0..16).contains(&row_from_bottom) || !(0..16).contains(&p.x) {
                continue;
            }
            let z = tri::aa_plane(r, zr, p.at).trunc() as i64;
            let value = u32::try_from(z & 0xFFFF_FFFF).unwrap_or(0);
            want[(row_from_bottom * 16 + p.x) as usize] = value;
            written += 1;
            if p.cover.fraction() < 1.0 { edge += 1 }
        }
        assert!(written > 10 && edge > 2, "case {corners:?} coverage {written}/{edge}");
        let varied = want.iter().copied().filter(|z| *z != 0xffff_fffe).collect::<std::collections::BTreeSet<_>>().len();
        assert!(varied > 20, "case {corners:?} depth barely varies: {varied}");
        assert_eq!(got, want, "case {corners:?}");
    }
}

/// Antialiased color index polygons keep the index's plane truncated in the high bits and
/// replace the low 4 bits by the coverage times 15 rounded: the oracle replays index_coverage
/// over the proven sample grid for constant and interpolated indices and compares the whole
/// index frame exactly.
#[test]
fn smooth_polygon_color_index_coverage_bits_are_exact() {
    let raster: fn(f32, f32) -> tri::Raster = aa_raster;
    let cases: [([[f32; 2]; 3], [i32; 3]); 3] = [
        ([[-0.7, -0.7], [0.8, -0.6], [-0.2, 0.8]], [80, 80, 80]),
        ([[0.1, 0.2], [0.9, 0.1], [0.45, 0.9]], [48, 59, 37]),
        ([[-0.9, -0.5], [0.9, -0.4], [0.0, 0.85]], [64, 64, 64]),
    ];
    for (corners, indices) in cases {
        let mut body = String::from("glctx 8 choose 0x38 1 8 0 0 32 8
gl glEnable 0xb41
gl glClearIndex 3
gl glClear 0x4000
gl glBegin 4
");
        for (v, idx) in zip_eq(corners.iter(), indices.iter()) {
            body += &format!("gl glIndexi {idx}
gl glVertex3f {} {} 0
", v[0], v[1]);
        }
        body += "gl glEnd
glread 0 0 16 16 0x1900 0x1405 1024
glerr";
        // the context line replaces the default one: run a full case text
        let text = format!("case law
{body}
end
");
        let case = kikizake::case::parse_cases(&text);
        let out = kikizake::model::run_case(&case[0]).unwrap();
        let hex = out.iter().find_map(|line| line.strip_prefix("read ")).unwrap();
        let got: Vec<u32> = (0..hex.len() / 8).map(|p| {
            let at = p * 8;
            u32::from_le_bytes((0..4).map(|k| u8::from_str_radix(&hex[at + 2 * k..at + 2 * k + 2], 16).unwrap()).collect::<Vec<_>>().try_into().unwrap())
        }).collect();
        let mut want = vec![3u32; 256];
        let v = corners.map(|c| raster(c[0], c[1]));
        let order = tri::Raster::up_the_rows([0, 1, 2], &v);
        let r = order.map(|i| v[i]);
        let zidx = order.map(|i| indices[i] as f32);
        let (mut partial, mut full) = (0usize, 0usize);
        for p in tri::aa_triangle(v, tri::AaGrid::Four) {
            let row_from_bottom = 15 - p.row;
            if !(0..16).contains(&row_from_bottom) || !(0..16).contains(&p.x) {
                continue;
            }
            let index = tri::aa_plane(r, zidx, p.at);
            let whole = (index.trunc() as i64) & !15;
            let low = (p.cover.fraction() * 15.0 + 0.5).trunc() as i64;
            want[(row_from_bottom * 16 + p.x) as usize] = (whole | low) as u32;
            if p.cover.fraction() < 1.0 { partial += 1 } else { full += 1 }
        }
        assert!(partial > 3 && full > 3, "case {corners:?} mix {partial}/{full}");
        let varied = want.iter().copied().collect::<std::collections::BTreeSet<_>>().len();
        assert!(varied > 4, "case {corners:?} coverage barely varies: {varied}");
        assert_eq!(got, want, "case {corners:?}");
    }
}

/// An antialiased triangle is dropped when its corners truncated to 1/8 of a pixel make no
/// area in float32, however much area the untruncated corners have: the oracle computes the
/// snapped cross product, and tiny triangles on a lattice of sub-eighth placements match the
/// measured drop exactly, degenerate ones drawing nothing and the rest drawing.
#[test]
fn smooth_polygon_degenerate_snap_dropping_is_exact() {
    // tiny triangles scanned over placements inside a pixel: the oracle's snapped cross
    // product decides degeneracy, and the scan keeps the first few of each kind
    let mut cases: Vec<[[f32; 2]; 3]> = Vec::new();
    let px = |x: f32, y: f32| [(x / 8.0) - 1.0 + 1.0 / 16.0, (y / 8.0) - 1.0 + 1.0 / 16.0];
    let snapd = |c: [[f32; 2]; 3]| {
        let raster: fn(f32, f32) -> tri::Raster = aa_raster;
        let v = c.map(|p| raster(p[0], p[1]));
        let snap = |a: f32| (a * 8.0).trunc() / 8.0;
        let [(ax, ay), (bx, by), (cx, cy)] = v.map(|p| (snap(p.0[0]), snap(p.0[1])));
        (ax - cx) * (by - cy) - (bx - cx) * (ay - cy) == 0.0
    };
    for size in [0.02f32, 0.05, 0.1, 0.2, 0.4] {
        for ox in [0.0f32, 0.03, 0.06, 0.09, 0.12] {
            for oy in [0.0f32, 0.03, 0.06, 0.09, 0.12] {
                let c = [px(4.0 + ox, 4.0 + oy), px(4.0 + ox + size, 4.0 + oy), px(4.0 + ox, 4.0 + oy + size)];
                cases.push(c);
            }
        }
    }
    // needles along the raster diagonal, snapped exactly collinear but covering samples of
    // the diagonal if drawn: decisive against dropping the snap from the degenerate test
    let needles: Vec<[[f32; 2]; 3]> = vec![
        [[-0.497744f32, 0.498994], [0.007504, -0.006253], [0.503996, -0.505247]],
        [[-0.497743f32, -0.501495], [0.007504, -0.006253], [0.503996, 0.495242]],
    ];
    for corners in needles {
        let mut body = String::from("gl glEnable 0xb41
gl glColor3f 1 0 0
gl glBegin 4
");
        for v in corners {
            body += &format!("gl glVertex3f {} {} 0
", v[0], v[1]);
        }
        body += "gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr";
        let out = gl_law_run(&body);
        let hex = out[1].strip_prefix("read ").unwrap();
        let red = (0..hex.len() / 8).filter(|p| hex[p * 8..p * 8 + 2] != *"00").count();
        assert_eq!(red, 0, "snapped-collinear needle {corners:?} drew {red} pixels");
    }
    let (mut dropped, mut drawn) = (0usize, 0usize);
    for corners in cases {
        let degenerate = snapd(corners);
        if degenerate && dropped >= 3 || !degenerate && drawn >= 3 {
            continue;
        }
        let mut body = String::from("gl glEnable 0xb41
gl glColor3f 1 0 0
gl glBegin 4
");
        for v in corners {
            body += &format!("gl glVertex3f {} {} 0
", v[0], v[1]);
        }
        body += "gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr";
        let out = gl_law_run(&body);
        let hex = out[1].strip_prefix("read ").unwrap();
        let red = (0..hex.len() / 8).filter(|p| hex[p * 8..p * 8 + 2] != *"00").count();
        let raster: fn(f32, f32) -> tri::Raster = aa_raster;
        let v = corners.map(|c| raster(c[0], c[1]));
        if degenerate {
            dropped += 1;
            assert_eq!(red, 0, "degenerate case {corners:?} drew {red} pixels");
        } else {
            drawn += 1;
            assert_eq!(red, tri::aa_triangle(v, tri::AaGrid::Four).len(), "case {corners:?}");
        }
    }
    assert!(dropped >= 2 && drawn >= 2, "lattice not decisive: {dropped}/{drawn}");
}

/// A smooth quad is exactly its two fan triangles v0 v1 v2 and v2 v3 v0, and a smooth polygon
/// the fan from v0: each is bit-identical to drawing the independent antialiased triangles
/// with the same corners and colors, the diagonal samples landing in exactly one half.
#[test]
fn smooth_polygon_quad_and_fan_triangulation_is_exact() {
    let quad = |mode: u32, verts: &[[f32; 2]], colors: &[[f32; 3]]| {
        let mut body = String::from("gl glEnable 0xb41
gl glBegin ");
        body += &format!("{mode}
");
        for (v, c) in zip_eq(verts.iter(), colors.iter()) {
            body += &format!("gl glColor3f {} {} {}
gl glVertex3f {} {} 0
", c[0], c[1], c[2], v[0], v[1]);
        }
        body += "gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr";
        gl_law_run(&body)[1].clone()
    };
    let verts: Vec<[f32; 2]> = vec![[-0.7, -0.6], [0.75, -0.65], [0.7, 0.7], [-0.65, 0.75]];
    let colors: Vec<[f32; 3]> = vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 1.0, 0.0]];
    // GL_QUADS is 7: triangles v0 v1 v2 and v2 v3 v0
    let whole = quad(7, &verts, &colors);
    let first = quad(4, &verts[0..3], &colors[0..3]);
    let second_verts = [verts[2], verts[3], verts[0]];
    let second_colors = [colors[2], colors[3], colors[0]];
    let second = quad(4, &second_verts, &second_colors);
    assert_ne!(first, second, "the two halves must differ");
    // combine the two independent triangle frames as the fan draws them: the later triangle
    // wins where both cover a sample of the shared diagonal (measured: the diagonal pixels of
    // the quad are the second triangle's)
    let combine = |a: &str, b: &str| {
        let pa = a.strip_prefix("read ").unwrap();
        let pb = b.strip_prefix("read ").unwrap();
        let mut out = String::new();
        for k in 0..256 {
            let (ca, cb) = (&pa[k * 8..k * 8 + 8], &pb[k * 8..k * 8 + 8]);
            out.push_str(if cb != "000000ff" { cb } else { ca });
        }
        format!("read {out}")
    };
    assert_eq!(whole, combine(&first, &second), "quad is not its two fan triangles");
    // GL_POLYGON is 6: the same four vertices fan into v0 v1 v2 and v0 v2 v3
    let poly = quad(6, &verts, &colors);
    let fan_second = quad(4, &[verts[0], verts[2], verts[3]], &[colors[0], colors[2], colors[3]]);
    assert_eq!(poly, combine(&first, &fan_second), "polygon is not its fan");
    // a five-vertex polygon fans v0 v1 v2, v0 v2 v3, v0 v3 v4 in order: decisive against any
    // other triangulation, since the v0 fan diagonals differ from a strip or a shifted fan
    let verts5: Vec<[f32; 2]> = vec![[-0.8, -0.3], [-0.3, -0.8], [0.5, -0.6], [0.8, 0.3], [-0.2, 0.85]];
    let colors5: Vec<[f32; 3]> = vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 1.0, 0.0], [1.0, 0.0, 1.0]];
    let poly5 = quad(6, &verts5, &colors5);
    let f1 = quad(4, &verts5[0..3], &colors5[0..3]);
    let f2 = quad(4, &[verts5[0], verts5[2], verts5[3]], &[colors5[0], colors5[2], colors5[3]]);
    let f3 = quad(4, &[verts5[0], verts5[3], verts5[4]], &[colors5[0], colors5[3], colors5[4]]);
    assert_eq!(poly5, combine(&combine(&f1, &f2), &f3), "5-polygon is not its v0 fan");
}

/// Antialiased polygons are culled by their turn exactly as any polygon, and the alpha test
/// compares the coverage-scaled alpha truncated in 8-bit units: culled triangles draw nothing,
/// and across a flat-alpha triangle the pixels pass or fail by the independently computed
/// truncated coverage alpha, the boundary decisive at several coverage levels.
#[test]
fn smooth_polygon_culling_and_coverage_alpha_test_are_exact() {
    // culling: a clockwise triangle under GL_CULL_FACE GL_BACK draws nothing, antialiased or not
    for (verts, culled) in [
        ([[-0.7, -0.7], [0.8, -0.6], [-0.2, 0.8]], false),
        ([[-0.7, -0.7], [-0.2, 0.8], [0.8, -0.6]], true),
    ] {
        let mut body = String::from("gl glEnable 0xb41
gl glEnable 0xb44
gl glCullFace 0x405
gl glColor3f 1 0 0
gl glBegin 4
");
        for v in verts {
            body += &format!("gl glVertex3f {} {} 0
", v[0], v[1]);
        }
        body += "gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr";
        let out = gl_law_run(&body);
        let hex = out[1].strip_prefix("read ").unwrap();
        let red = (0..hex.len() / 8).filter(|p| hex[p * 8..p * 8 + 2] != *"00").count();
        assert_eq!(red == 0, culled, "verts {verts:?} culled {culled} red {red}");
    }

    // alpha test GL_GREATER 0x204 with reference 0.3: the reference byte is trunc(0.3*255)=76;
    // a flat alpha-0.5 triangle's pixels pass when trunc(cover*0.5*255) > 76
    let mut body = String::from("gl glEnable 0xb41
gl glEnable 0xbc0
gl glAlphaFunc 0x204 0.3
gl glColor4f 1 0 0 0.5
gl glBegin 4
");
    for v in [[-0.7f32, -0.7], [0.8, -0.6], [-0.2, 0.8]] {
        body += &format!("gl glVertex3f {} {} 0
", v[0], v[1]);
    }
    body += "gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr";
    let out = gl_law_run(&body);
    let hex = out[1].strip_prefix("read ").unwrap();
    let v = [[-0.7f32, -0.7], [0.8, -0.6], [-0.2, 0.8]].map(|c| aa_raster(c[0], c[1]));
    let reference_byte = (0.3f32 * 255.0).floor() as i64;
    let (mut pass, mut fail) = (0usize, 0usize);
    for p in tri::aa_triangle(v, tri::AaGrid::Four) {
        let row_from_bottom = 15 - p.row;
        if !(0..16).contains(&row_from_bottom) || !(0..16).contains(&p.x) {
            continue;
        }
        let scaled = (0.5f32 * 255.0) * p.cover.fraction();
        let a = (scaled * (255.0f32 / 255.0)).trunc() as i64;
        let drawn = hex[(row_from_bottom * 16 + p.x) as usize * 8..][..2] != *"00";
        assert_eq!(drawn, a > reference_byte, "pixel ({},{}) cover {} alpha {}", p.x, p.row, p.cover.hits(), a);
        if drawn { pass += 1 } else { fail += 1 }
    }
    assert!(pass > 3 && fail > 3, "alpha boundary not decisive: {pass}/{fail}");
}

/// Antialiased polygon coverage, coverage-scaled alpha and (SRC_ALPHA, ONE_MINUS_SRC_ALPHA)
/// blending are exact end to end: the window pipeline is replicated independently from the
/// measured rules - the viewport transform in float32 (half sizes less 1/256, the raster
/// bias), the proven sample grid of tri::aa_triangle for coverage, the alpha in channel units
/// times the covered fraction, and the float32 blend d (1 - a) + c a truncated into the
/// channels, the alpha channel blending alike. Every byte of the framebuffer is compared over
/// varied triangles, including a needle-thin one with heavy partial coverage and both hint
/// grid sizes.
#[test]
fn smooth_polygon_coverage_alpha_and_blend_are_exact() {
    let raster: fn(f32, f32) -> tri::Raster = aa_raster;
    let scaled = |v: f32, bits: u32| {
        let low = (v.trunc() as i64) & 0xFFFF_FFFF;
        u32::try_from(low).unwrap_or(0) & ((1u32 << bits) - 1)
    };
    let clear_bytes = |c: [f32; 4]| c.map(|v| ((v.clamp(0.0, 1.0) * 255.0) + 0.5).floor() as u32);
    let oracle = |corners: [[f32; 2]; 3], color: [f32; 4], clear: [u32; 4], grid: tri::AaGrid| {
        let mut fb = vec![[clear[0], clear[1], clear[2], 255]; 256];
        let r = corners.map(|c| raster(c[0], c[1]));
        for p in tri::aa_triangle(r, grid) {
            let row_from_bottom = 15 - p.row;
            if !(0..16).contains(&row_from_bottom) || !(0..16).contains(&p.x) {
                continue;
            }
            let i = (row_from_bottom * 16 + p.x) as usize;
            let mut c = [color[0] * 255.0, color[1] * 255.0, color[2] * 255.0, color[3] * 255.0];
            c[3] *= p.cover.fraction();
            let d = fb[i].map(|v| v as f32);
            let a = c[3] * (1.0f32 / 255.0);
            let mut out = [0u32; 4];
            for k in 0..3 {
                out[k] = scaled(d[k] * (1.0 - a) + c[k] * a, 8);
            }
            fb[i] = [out[0], out[1], out[2], 255];
        }
        fb
    };
    let cases: [([[f32; 2]; 3], [f32; 4]); 5] = [
        ([[-0.7, -0.7], [0.8, -0.6], [-0.2, 0.8]], [1.0, 0.0, 0.0, 0.75]),
        ([[0.1, 0.2], [0.9, 0.1], [0.45, 0.9]], [0.0, 1.0, 0.5, 1.0]),
        ([[-0.9, 0.0], [0.9, 0.04], [0.0, 0.1]], [0.5, 0.25, 1.0, 0.5]),
        ([[-0.85, -0.85], [0.15, -0.35], [-0.35, 0.65]], [1.0, 1.0, 0.0, 0.3]),
        ([[0.0, 0.0], [0.5, 0.0], [0.0, 0.5]], [0.1, 0.9, 0.4, 0.9]),
    ];
    let clear_color = [0.2f32, 0.4, 0.6, 0.8];
    let clear = clear_bytes(clear_color);
    for (nicest, grid) in [(false, tri::AaGrid::Four), (true, tri::AaGrid::Eight)] {
        for (corners, color) in cases {
            let mut body = String::from("gl glClearColor 0.2 0.4 0.6 0.8
gl glClear 0x4000
gl glEnable 0xb41
gl glEnable 0xbe2
gl glBlendFunc 0x302 0x303
");
            if nicest {
                body += "gl glHint 0xc53 0x1102
";
            }
            body += "gl glBegin 4
";
            for v in corners {
                body += &format!("gl glColor4f {} {} {} {}
gl glVertex3f {} {} 0
", color[0], color[1], color[2], color[3], v[0], v[1]);
            }
            body += "gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr";
            let out = gl_law_run(&body);
            let hex = out[1].strip_prefix("read ").unwrap();
            let got: Vec<[u32; 4]> = (0..hex.len() / 8).map(|p| {
                let at = p * 8;
                std::array::from_fn(|k| u32::from_str_radix(&hex[at + 2 * k..at + 2 * k + 2], 16).unwrap())
            }).collect();
            let want = oracle(corners, color, clear, grid);
            let covered = tri::aa_triangle(corners.map(|c| raster(c[0], c[1])), grid).len();
            assert!(covered > 5, "case {corners:?} barely covers: {covered}");
            let partial = tri::aa_triangle(corners.map(|c| raster(c[0], c[1])), grid).iter().filter(|p| p.cover.fraction() < 1.0).count();
            assert!(partial > 3, "case {corners:?} has no partial coverage: {partial}");
            assert_eq!(got, want, "nicest {nicest} case {corners:?}");
        }
    }
}

/// Initial RGBA lighting is recomputed independently in the measured operation order: the
/// object normal is multiplied by the modelview upper 3x3 inverse in float64 and rounded to
/// float32, GL_LIGHT0 is the directional light (0,0,1), the initial scene ambient is multiplied
/// by the initial or color-tracked material ambient, diffuse adds 0.8 times max(n.L,0), every
/// channel clamps at the vertex, and alpha is diffuse alpha. Feedback raw bits expose the exact
/// vertex color without raster interpolation. The cases cover inverse scaling, singular-matrix
/// retention, GL_NORMALIZE, clamping, color material, alpha, and disabled lighting/light0.
#[test]
fn initial_rgba_lighting_bits_are_exact() {
    let inverse_normal = |n: [f32; 3], scale: [f32; 3]| {
        let a = |r: usize, c: usize| f64::from(if r == c { scale[r] } else { 0.0 });
        let det = a(0, 0) * (a(1, 1) * a(2, 2) - a(1, 2) * a(2, 1)) - a(0, 1) * (a(1, 0) * a(2, 2) - a(1, 2) * a(2, 0)) + a(0, 2) * (a(1, 0) * a(2, 1) - a(1, 1) * a(2, 0));
        if det == 0.0 { return n; }
        let inv = |r: usize, c: usize| {
            let (r1, r2) = ((c + 1) % 3, (c + 2) % 3);
            let (c1, c2) = ((r + 1) % 3, (r + 2) % 3);
            (a(r1, c1) * a(r2, c2) - a(r1, c2) * a(r2, c1)) / det
        };
        let nf = n.map(f64::from);
        std::array::from_fn(|k| (0..3).map(|i| nf[i] * inv(i, k)).sum::<f64>() as f32)
    };
    let reference = |normal: [f32; 3], scale: [f32; 3], normalize: bool, color_mat: bool, color: [f32; 4], light0: bool, lighting: bool| {
        if !lighting { return color; }
        let mut n = inverse_normal(normal, scale);
        if normalize {
            let len = n.iter().map(|v| v * v).sum::<f32>().sqrt();
            if len > 0.0 { n = n.map(|v| v / len); }
        }
        let (ambient, diffuse) = if color_mat { (color, color) } else { ([0.2, 0.2, 0.2, 1.0], [0.8, 0.8, 0.8, 1.0]) };
        let scene_ambient = f32::from_bits(0x3e4c_cccf);
        let mut lit = ambient.map(|v| scene_ambient * v);
        if light0 {
            let cosine = ((n[0] * 0.0 + n[1] * 0.0) + n[2] * 1.0).max(0.0);
            for k in 0..3 { lit[k] += (cosine * 1.0) * diffuse[k]; }
        }
        lit = lit.map(|v| v.clamp(0.0, 1.0));
        lit[3] = diffuse[3].clamp(0.0, 1.0);
        lit
    };
    for (normal, scale, normalize, color_mat, color, light0, lighting) in [
        ([0.0, 0.0, 1.0], [1.0, 1.0, 1.0], false, false, [1.0; 4], true, true),
        ([0.0, 0.0, -1.0], [1.0, 1.0, 1.0], false, false, [1.0; 4], true, true),
        ([0.0, 0.0, 0.5], [1.0, 1.0, 1.0], false, false, [1.0; 4], true, true),
        ([0.0, 0.0, 1.0], [2.0, 4.0, 2.0], false, false, [1.0; 4], true, true),
        ([0.0, 0.0, 0.75], [1.0, 1.0, 0.0], false, false, [1.0; 4], true, true),
        ([0.0, 0.0, 1.0], [2.0, 4.0, 2.0], true, false, [1.0; 4], true, true),
        ([0.0, 0.0, 1.0], [1.0, 1.0, 1.0], false, true, [0.5, 0.25, 1.0, 0.75], true, true),
        ([0.0, 0.0, 1.0], [1.0, 1.0, 1.0], false, true, [0.5, 0.25, 1.0, 0.75], false, true),
        ([0.0, 0.0, 2.0], [1.0, 1.0, 1.0], false, false, [1.0; 4], true, true),
        ([0.0, 0.0, 1.0], [1.0, 1.0, 1.0], false, false, [0.25, 0.5, 0.75, 0.5], true, false),
    ] {
        let mut body = String::from("gl glColor4f ");
        body += &color.map(|v| v.to_string()).join(" ");
        if lighting { body += "\ngl glEnable 0xb50"; }
        if light0 { body += "\ngl glEnable 0x4000"; }
        if color_mat { body += "\ngl glEnable 0xb57"; }
        if normalize { body += "\ngl glEnable 0xba1"; }
        body += &format!("\ngl glScalef {} {} {}\ngl glNormal3f {} {} {}", scale[0], scale[1], scale[2], normal[0], normal[1], normal[2]);
        body += "\nglp glFeedbackBuffer ii 64 0x602 obuf\nglr glRenderMode i i 0x1c01\ngl glBegin 0\ngl glVertex3f 0 0 0\ngl glEnd\nglr glRenderMode i i 0x1c00\nglobuf u 8\nglerr";
        let out = gl_law_run(&body);
        let want_color = reference(normal, scale, normalize, color_mat, color, light0, lighting).map(|v| (v.clamp(0.0, 1.0) * 255.0) * (1.0 / 255.0));
        let want = format!("obuf 1155538944 1090519040 1090519040 1056964608 {}", want_color.map(|v| v.to_bits().to_string()).join(" "));
        assert_eq!(out[1], "ret 0");
        assert_eq!(out[2], "ret 8");
        assert_eq!(out[3], want, "normal {normal:?} scale {scale:?}");
        assert_eq!(out[4], "glerr 0");
    }

    // At 0.0032 the lit red channel is just below 1/255: the lit polygon's measured
    // floor(c*255+1/32) stores 1 where plain truncation would store 0.
    let color = [0.0032f32, 0.0, 0.0, 1.0];
    let lit = reference([0.0, 0.0, 1.0], [1.0; 3], false, true, color, true, true);
    let body = format!("gl glColor4f {} {} {} {}
gl glEnable 0xb50
gl glEnable 0x4000
gl glEnable 0xb57
gl glNormal3f 0 0 1
gl glRectf -0.5 -0.5 0.5 0.5
glread 8 8 1 1 0x1908 0x1401 4
glerr", color[0], color[1], color[2], color[3]);
    let out = gl_law_run(&body);
    let red = (lit[0].clamp(0.0, 1.0) * 255.0 + 1.0 / 32.0).floor() as u32;
    assert_eq!(red, 1);
    assert_eq!(&out[1], &format!("read {red:02x}0000ff"));
    assert_eq!(out[2], "glerr 0");
}

/// Initial color-index lighting has material indices ambient 0, diffuse 1 and specular 1: with
/// no enabled light or a back-facing normal the feedback index is exactly 0; full alignment with
/// GL_LIGHT0 reaches exactly the specular index 1.
#[test]
fn initial_color_index_lighting_indices_are_exact() {
    for (light0, z, want) in [(false, 1.0, 0.0f32), (true, -1.0, 0.0), (true, 1.0, 1.0)] {
        let mut body = String::from("case index\nglctx 8 choose 0x38 1 8 0 0 0 0\ngl glEnable 0xb50\n");
        if light0 { body += "gl glEnable 0x4000\n"; }
        body += &format!("gl glNormal3f 0 0 {z}\nglp glFeedbackBuffer ii 64 0x602 obuf\nglr glRenderMode i i 0x1c01\ngl glBegin 0\ngl glVertex3f 0 0 0\ngl glEnd\nglr glRenderMode i i 0x1c00\nglobuf u 8\nglerr\nend\n");
        let cases = kikizake::case::parse_cases(&body);
        let out = kikizake::model::run_case(&cases[0]).unwrap();
        let bits = out[3].strip_prefix("obuf ").unwrap().split_whitespace().nth(4).unwrap().parse::<u32>().unwrap();
        assert_eq!(f32::from_bits(bits), want, "light0 {light0} z {z}");
    }
}

/// Independent oracle for the measured ordered homogeneous half-space cuts (x-, x+, y-, y+,
/// z-, z+): the crossing fraction runs from the inside endpoint in float32, every coordinate
/// interpolates, and the plane boundary is inside. Shared by the clipping law proofs, each of
/// which is checked against the model by its own mutation matrix.
fn clip_halfspace(poly: &[[f32; 4]], distance: impl Fn([f32; 4]) -> f32) -> Vec<[f32; 4]> {
    let mut out = Vec::new();
    for (&a, b) in zip_eq(poly.iter().cycle().skip(poly.len().saturating_sub(1)).take(poly.len()), poly.iter()) {
        let (da, db) = (distance(a), distance(*b));
        if (da >= 0.0) != (db >= 0.0) {
            let (inside, outside, di, dout) = if da >= 0.0 { (a, *b, da, db) } else { (*b, a, db, da) };
            let t = di / (di - dout);
            out.push(std::array::from_fn(|k| inside[k] + t * (outside[k] - inside[k])));
        }
        if db >= 0.0 { out.push(*b); }
    }
    out
}

fn clip_homogeneous(poly: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let mut out = poly.to_vec();
    for (axis, sign) in [(0usize, -1.0f32), (0, 1.0), (1, -1.0), (1, 1.0), (2, -1.0), (2, 1.0)] {
        out = clip_halfspace(&out, |v| v[3] - sign * v[axis]);
    }
    out
}

/// Polygon-family primitives are exactly their clipped triangle fans. This independently
/// performs the measured ordered half-space cuts (x-, x+, y-, y+, z-, z+), interpolating every
/// coordinate from the inside endpoint in float32, expands GL_POLYGON/GL_QUADS fans and the
/// measured 2i,2i+1,2i+3,2i+2 GL_QUAD_STRIP ordering, and compares complete framebuffers with
/// the explicitly emitted triangles. Shapes include convex, concave, bow-tie, pentagram,
/// all-outside, side-cutting, and near/far-cutting examples.
#[test]
fn polygon_quads_and_strips_are_exactly_clipped_triangle_fans() {
    fn clip(poly: &[[f32; 4]]) -> (Vec<[f32; 4]>, usize) {
        let mut out = poly.to_vec();
        let mut most = 0;
        for (axis, sign) in [(0usize, -1.0f32), (0, 1.0), (1, -1.0), (1, 1.0), (2, -1.0), (2, 1.0)] {
            let before = out.clone();
            out = clip_halfspace(&out, |v| v[3] - sign * v[axis]);
            let crossings = zip_eq(before.iter(), before.iter().cycle().skip(1).take(before.len())).filter(|(a, b)| ((a[3] - sign * a[axis]) >= 0.0) != ((b[3] - sign * b[axis]) >= 0.0)).count();
            most = most.max(crossings);
        }
        (out, most)
    }
    fn fan(poly: &[[f32; 4]], tris: &mut Vec<[f32; 4]>) {
        let (cut, crossed) = clip(poly);
        if crossed <= 2 {
            for k in 1..cut.len().saturating_sub(1) {
                tris.extend([cut[0], cut[k], cut[k + 1]]);
            }
        }
    }
    fn reference(mode: u32, input: &[[f32; 4]]) -> Vec<[f32; 4]> {
        let mut tris = Vec::new();
        match mode {
            9 => fan(input, &mut tris),
            7 => for q in input.chunks_exact(4) { fan(q, &mut tris); },
            8 => for i in 0..input.len() / 2 - 1 {
                fan(&[input[2 * i], input[2 * i + 1], input[2 * i + 3], input[2 * i + 2]], &mut tris);
            },
            _ => unreachable!(),
        }
        tris
    }
    let emit = |mode: u32, vertices: &[[f32; 4]]| {
        let mut body = String::from("gl glColor3f 1 0 0\ngl glBegin ");
        body += &mode.to_string();
        for v in vertices { body += &format!("\ngl glVertex3f {} {} {}", v[0], v[1], v[2]); }
        body += "\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr";
        gl_law_run(&body)
    };
    let v = |x: f32, y: f32, z: f32| [x, y, z, 1.0];
    let shapes: Vec<Vec<[f32; 4]>> = vec![
        vec![v(-1.4, -0.5, 0.0), v(-0.2, -0.5, 0.0), v(-0.2, -0.9, 0.0), v(0.8, 0.0, 0.0), v(-0.2, 0.9, 0.0), v(-0.2, 0.5, 0.0), v(-1.4, 0.5, 0.0)],
        vec![v(-0.8, -0.8, 0.0), v(0.8, 0.8, 0.0), v(-0.8, 0.8, 0.0), v(0.8, -0.8, 0.0)],
        vec![v(-1.3, -0.2, 0.0), v(-0.4, -0.2, 0.0), v(-0.4, -1.2, 0.0), v(0.0, -0.6, 0.0), v(0.4, -1.2, 0.0), v(0.4, -0.2, 0.0), v(1.3, -0.2, 0.0), v(0.0, 0.9, 0.0)],
        vec![v(0.0, 1.0, 0.0), v(0.22, 0.31, 0.0), v(0.95, 0.31, 0.0), v(0.36, -0.12, 0.0), v(0.59, -0.81, 0.0), v(0.0, -0.38, 0.0), v(-0.59, -0.81, 0.0), v(-0.36, -0.12, 0.0), v(-0.95, 0.31, 0.0), v(-0.22, 0.31, 0.0)],
        vec![v(-0.7, -0.7, -1.4), v(0.8, -0.7, -0.4), v(0.8, 0.8, 0.8), v(-0.7, 0.8, 1.4)],
        vec![v(-2.0, -2.0, 0.0), v(-1.5, -2.0, 0.0), v(-1.5, -1.5, 0.0)],
    ];
    for shape in shapes {
        for mode in [9u32, 7, 8] {
            if mode != 9 && shape.len() < 4 { continue; }
            let actual = emit(mode, &shape);
            let expansion = reference(mode, &shape);
            let expected = emit(4, &expansion);
            assert_eq!(actual, expected, "mode {mode} shape {shape:?} expansion {expansion:?}");
        }
    }

    // Triangles use the same six-plane float32 crossing-edge recurrence, including
    // x/y as well as z clipping.
    for triangle in [
        vec![v(-1.6, -0.4, 0.0), v(0.6, -0.4, 0.0), v(-0.2, 1.4, 0.0)],
        vec![v(1.4, -0.9, 0.0), v(1.4, 0.9, 0.0), v(-0.2, 0.0, 0.0)],
        vec![[-0.8, -0.8, -1.3, 1.0], [0.8, -0.7, -0.2, 1.0], [0.0, 0.8, 0.8, 1.0]],
    ] {
        let actual = emit(4, &triangle);
        let mut expansion = Vec::new();
        fan(&triangle, &mut expansion);
        let expected = emit(4, &expansion);
        assert_eq!(actual, expected, "triangle {triangle:?} expansion {expansion:?}");
    }

    // glRect is its four-corner quad, clipped rather than rejected when only part of it is
    // inside the viewport. Compare it directly with the independently clipped fan expansion.
    for (x0, y0, x1, y1) in [(-2.0f32, -2.0, 0.5, 0.5), (-0.5, -0.5, 2.0, 2.0), (-2.0, -0.25, 2.0, 0.25)] {
        let actual = gl_law_run(&format!("gl glColor3f 1 0 0
gl glRectf {x0} {y0} {x1} {y1}
glread 0 0 16 16 0x1908 0x1401 1024
glerr"));
        let quad = [v(x0, y0, 0.0), v(x1, y0, 0.0), v(x1, y1, 0.0), v(x0, y1, 0.0)];
        let mut expansion = Vec::new();
        fan(&quad, &mut expansion);
        let expected = emit(4, &expansion);
        assert_eq!(actual, expected, "rect {x0} {y0} {x1} {y1} expansion {expansion:?}");
    }
}

/// glVertex4f corners of every w — positive, negative or zero (a point at infinity) — are cut
/// in homogeneous clip coordinates and divided exactly as the six-plane float32 crossing-edge
/// recurrence cuts any primitive. The independent oracle is the recurrence written out from the
/// clause: a mixed-w triangle, line segment or point set through the pipeline must produce the
/// identical frame, color and depth, as the oracle's expansion re-submitted as explicit
/// glVertex4f vertices. The lattice covers mixed positive w, corners behind the eye, corners of
/// w = 0, and positions straddling every plane of the view volume.
#[test]
fn perspective_w_vertex_clipping_is_exhaustive() {
    fn fan(poly: &[[f32; 4]]) -> Vec<[f32; 4]> {
        let cut = clip_homogeneous(poly);
        let mut tris = Vec::new();
        for k in 1..cut.len().saturating_sub(1) {
            tris.extend([cut[0], cut[k], cut[k + 1]]);
        }
        tris
    }
    fn clip_segment(mut a: [f32; 4], mut b: [f32; 4]) -> Option<([f32; 4], [f32; 4])> {
        for (axis, sign) in [(0usize, -1.0f32), (0, 1.0), (1, -1.0), (1, 1.0), (2, -1.0), (2, 1.0)] {
            let (da, db) = (a[3] - sign * a[axis], b[3] - sign * b[axis]);
            match (da >= 0.0, db >= 0.0) {
                (false, false) => return None,
                (true, true) => {}
                (true, false) => {
                    let t = da / (da - db);
                    b = std::array::from_fn(|k| a[k] + t * (b[k] - a[k]));
                }
                (false, true) => {
                    let t = db / (db - da);
                    a = std::array::from_fn(|k| b[k] + t * (a[k] - b[k]));
                }
            }
        }
        Some((a, b))
    }
    // A clipped fan or segment is re-clipped by the pipeline when re-submitted. The re-clip is
    // exact identity only when the recurrence is bit-idempotent on it; otherwise the re-cut moves
    // vertices by epsilon and the fixed-point depth plane amplifies that into visible differences.
    // Depth readback is therefore compared only for bit-stable expansions (coverage is robust to
    // the epsilon and is compared for all of them).
    let bit_stable = |poly: &[[f32; 4]]| {
        let re = clip_homogeneous(poly);
        re.len() == poly.len() && zip_eq(re.iter(), poly.iter()).all(|(a, b)| zip_eq(a.iter(), b.iter()).all(|(x, y)| x.to_bits() == y.to_bits()))
    };
    let segment_stable = |ends: ([f32; 4], [f32; 4])| {
        match clip_segment(ends.0, ends.1) {
            Some((a, b)) => zip_eq(a.iter(), ends.0.iter()).chain(zip_eq(b.iter(), ends.1.iter())).all(|(x, y)| x.to_bits() == y.to_bits()),
            None => false,
        }
    };
    let f32text = |v: f32| format!("{v:?}");
    let emit = |mode: u32, vertices: &[[f32; 4]], depth: bool| {
        let mut body = String::from("gl glEnable 0xb71\ngl glDepthFunc 0x207\ngl glClear 0x4100\ngl glColor3f 1 0 0\ngl glBegin ");
        body += &mode.to_string();
        for v in vertices {
            body += &format!("\ngl glVertex4f {} {} {} {}", f32text(v[0]), f32text(v[1]), f32text(v[2]), f32text(v[3]));
        }
        body += "\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024";
        if depth {
            body += "\nglread 0 0 16 16 0x1902 0x1405 1024";
        }
        body += "\nglerr";
        gl_law_run(&body)
    };

    // A deterministic lattice of mixed-w triangles: coordinates in [-1.5, 1.5), w in {0.5, 1, 2}.
    let mut state = 0x1d35_7a21u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as f32 / 16_777_216.0
    };
    let ws = [0.5f32, 1.0, 2.0];
    let mut triangles: Vec<Vec<[f32; 4]>> = Vec::new();
    for _ in 0..24 {
        let mut tri = Vec::new();
        for _ in 0..3 {
            let (x, y, z) = (next() * 3.0 - 1.5, next() * 3.0 - 1.5, next() * 3.0 - 1.5);
            let w = ws[(next() * 3.0) as usize % 3];
            tri.push([x, y, z, w]);
        }
        triangles.push(tri);
    }
    // Corners behind the eye (negative w) and points at infinity (w = 0), curated to straddle
    // the planes in both directions, with z inside and past the near and far planes.
    let curated: Vec<Vec<[f32; 4]>> = vec![
        vec![[-1.5, -1.0, 0.0, -1.0], [1.5, -1.0, 0.0, 2.0], [0.0, 1.5, 0.0, 1.0]],
        vec![[0.5, 0.5, 0.0, -1.0], [-1.0, 0.5, 0.0, 1.0], [0.5, -1.0, 0.0, 1.0]],
        vec![[1.0, 0.5, 0.0, 0.0], [-0.5, -0.5, 0.0, 1.0], [0.5, -0.8, 0.0, 2.0]],
        vec![[-1.0, 2.0, 0.0, 0.0], [1.0, -1.0, 0.0, 1.0], [-1.0, -1.0, 0.0, 0.5]],
        vec![[0.0, 0.0, 3.0, 0.0], [0.9, -0.9, 0.0, 1.0], [-0.9, 0.9, 0.0, 1.0]],
        vec![[-1.5, -1.0, -2.0, -1.0], [1.5, -1.0, 0.0, 2.0], [0.0, 1.5, 0.5, 1.0]],
        vec![[1.0, 0.5, 0.0, 0.0], [-1.0, 0.5, 0.0, 0.0], [0.0, -1.0, 0.0, 1.0]],
        vec![[0.5, 0.5, 0.0, 0.5], [1.8, -1.2, 0.0, 2.0], [-0.9, 1.5, 0.0, 1.0]],
        vec![[2.6, 1.4, 0.0, 2.0], [-1.2, 2.4, -0.6, 2.0], [0.9, -0.9, 0.9, 1.0]],
        vec![[-0.5, -0.5, -0.5, 0.5], [0.5, -0.5, 0.5, 0.5], [0.0, 0.5, 0.0, 0.5]],
    ];
    triangles.extend(curated);
    let (mut drawn, mut clipped_away, mut depth_checked) = (0, 0, 0);
    for tri in &triangles {
        let expansion = fan(tri);
        let depth = expansion.chunks(3).all(bit_stable);
        if depth && !expansion.is_empty() {
            depth_checked += 1;
        }
        let actual = emit(4, tri, depth);
        let expected = emit(4, &expansion, depth);
        assert_eq!(actual, expected, "triangle {tri:?} expansion {expansion:?}");
        if expansion.is_empty() { clipped_away += 1; } else { drawn += 1; }
    }
    assert!(drawn >= 15 && clipped_away >= 2, "lattice too weak: drawn {drawn} clipped {clipped_away}");
    assert!(depth_checked >= 8, "bit-stable depth lattice too weak: {depth_checked}");

    // Line segments of mixed w over the same lattice, cut end by end from the inside.
    let mut segments: Vec<[[f32; 4]; 2]> = Vec::new();
    for _ in 0..16 {
        let mut seg = [[0.0f32; 4]; 2];
        for v in &mut seg {
            let (x, y, z) = (next() * 3.0 - 1.5, next() * 3.0 - 1.5, next() * 3.0 - 1.5);
            let w = ws[(next() * 3.0) as usize % 3];
            *v = [x, y, z, w];
        }
        segments.push(seg);
    }
    segments.extend([
        [[-2.0f32, 0.25, 0.0, -1.0], [1.5, -0.75, 0.0, 2.0]],
        [[1.0, 0.5, 0.0, 0.0], [-0.5, -0.5, 0.0, 1.0]],
        [[0.0, 0.0, 0.0, 0.0], [0.5, 0.5, 0.0, 1.0]],
        [[-1.0, 2.0, 0.5, 0.0], [0.5, -0.5, -0.5, -1.0]],
    ]);
    let (mut lines_drawn, mut lines_depth) = (0, 0);
    for seg in &segments {
        let cut = clip_segment(seg[0], seg[1]);
        let depth = cut.map(segment_stable).unwrap_or(true);
        let actual = emit(1, &[seg[0], seg[1]], depth);
        let expected = match cut {
            Some((a, b)) => {
                lines_drawn += 1;
                if depth {
                    lines_depth += 1;
                }
                emit(1, &[a, b], depth)
            }
            None => emit(1, &[], depth),
        };
        assert_eq!(actual, expected, "segment {seg:?}");
    }
    assert!(lines_drawn >= 8, "line lattice too weak: {lines_drawn}");
    assert!(lines_depth >= 5, "bit-stable line depth lattice too weak: {lines_depth}");

    // Points: drawn exactly when inside every plane with w nonzero, the boundary inclusive.
    let mut points: Vec<[f32; 4]> = vec![
        [0.0, 0.0, 0.0, 1.0], [0.5, -0.5, 0.5, 1.0], [1.0, 0.0, 0.0, 1.0], [-1.0, 0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0, 1.0], [0.0, -1.0, 0.0, 1.0], [0.0, 0.0, 1.0, 1.0], [0.0, 0.0, -1.0, 1.0],
        [1.5, 0.0, 0.0, 1.0], [0.0, 0.0, 0.0, 0.0], [1.0, 1.0, 0.0, 0.0], [0.5, 0.5, 0.0, 0.5],
        [1.0, 0.0, 0.0, 0.5], [0.5, 0.0, 0.0, 0.5], [-0.5, 0.0, 0.0, -1.0], [0.0, 0.0, 0.0, -1.0],
        [2.0, 2.0, 0.0, 2.0], [-2.0, 2.0, 0.0, 2.0], [2.5, 0.0, 0.0, 2.0], [0.0, 0.0, 2.5, 2.0],
    ];
    for _ in 0..12 {
        let (x, y, z) = (next() * 3.0 - 1.5, next() * 3.0 - 1.5, next() * 3.0 - 1.5);
        let w = ws[(next() * 3.0) as usize % 3];
        points.push([x, y, z, w]);
    }
    let inside = |v: &[f32; 4]| {
        v[3] != 0.0 && [(0usize, -1.0f32), (0, 1.0), (1, -1.0), (1, 1.0), (2, -1.0), (2, 1.0)].iter().all(|(axis, sign)| v[3] - sign * v[*axis] >= 0.0)
    };
    // No interpolation is involved in dropping or keeping a point, so the depth comparison is
    // exact for all of them — this pins the per-point z/w division and the w <= 0 rejection.
    let actual = emit(0, &points, true);
    let kept: Vec<[f32; 4]> = points.iter().copied().filter(inside).collect();
    assert!(kept.len() >= 8 && kept.len() < points.len() - 4, "point lattice too weak: {} of {}", kept.len(), points.len());
    let expected = emit(0, &kept, true);
    assert_eq!(actual, expected, "points filtered to {} of {}", kept.len(), points.len());

    // Depth is divided by w per corner before interpolation, pinned against a mutation-invariant
    // reference: scaling every clip coordinate of a corner by a power of two is exact in float32
    // (the reciprocal of a power of two is exact), so the mixed-w submission lands exactly on the
    // reference's positions and divided depths. The reference corners have w = 1, where dividing
    // or not dividing is the same computation — any depth difference is the pipeline's own doing.
    let scaled = |corners: &[[f32; 3]], ws: &[f32; 3]| -> Vec<[f32; 4]> {
        zip_eq(corners.iter(), ws.iter()).map(|(c, w)| [c[0] * w, c[1] * w, c[2] * w, *w]).collect()
    };
    let reference = |corners: &[[f32; 3]]| -> Vec<[f32; 4]> { corners.iter().map(|c| [c[0], c[1], c[2], 1.0]).collect() };
    let flat_tri: [[f32; 3]; 3] = [[-0.5, -0.5, 0.5], [0.5, -0.5, 0.5], [0.0, 0.5, 0.5]];
    let tilted_tri: [[f32; 3]; 3] = [[-0.5, -0.5, -0.5], [0.5, -0.5, 0.5], [0.0, 0.5, 0.25]];
    let deep_tri: [[f32; 3]; 3] = [[-0.75, -0.5, 0.75], [0.75, -0.5, -0.25], [0.0, 0.75, 0.5]];
    let mut depth_pairs = 0;
    for corners in [&flat_tri, &tilted_tri, &deep_tri] {
        for ws in [[0.5f32, 1.0, 2.0], [2.0, 0.5, 1.0], [1.0, 2.0, 0.5], [2.0, 2.0, 2.0], [0.5, 0.5, 0.5]] {
            let mixed = emit(4, &scaled(corners, &ws), true);
            let plain = emit(4, &reference(corners), true);
            assert_eq!(mixed, plain, "scaled {ws:?} of {corners:?}");
            depth_pairs += 1;
        }
    }
    assert_eq!(depth_pairs, 15);
    // The depth readback is sensitive across these triangles: a flat and a tilted reference of
    // the same outline differ only in their corner depths.
    assert_ne!(
        emit(4, &reference(&flat_tri), true),
        emit(4, &reference(&[[-0.5, -0.5, -0.5], [0.5, -0.5, 0.5], [0.0, 0.5, 0.25]]), true),
        "depth readback insensitive"
    );

    // glVertex4f with w other than 1 outside glBegin is ignored without an error, as any other
    // vertex is (MEASURED, golden opengl-32 persp-more-11).
    let stray = gl_law_run("gl glVertex4f 0.5 0.5 0.5 0.5
gl glVertex4f -0.5 -0.5 0.0 -1.0
gl glClear 0x4000
gl glBegin 0
gl glVertex2f 0 0
gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr");
    let bare = gl_law_run("gl glClear 0x4000
gl glBegin 0
gl glVertex2f 0 0
gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr");
    assert_eq!(stray, bare, "outside-begin w");
}

/// A polygon in GL_LINE or GL_POINT mode is the polygon cut to the view volume first, its
/// corners then drawn as a GL_LINE_LOOP or GL_POINTS of the cut corners, colors interpolated
/// through the cut in clip coordinates. The oracle independently performs the six-plane cut
/// carrying the corners' colors, then replays the cut corners as the plain primitive; the
/// lattice straddles every plane in both directions, with whole triangles inside, outside and
/// on the plane boundaries.
#[test]
fn polygon_mode_draws_the_cut_polygon_as_lines_and_points() {
    let f32text = |v: f32| format!("{v:?}");
    // The independent clip oracle, carrying three color channels with the four clip coordinates.
    let clip_colored = |tri: &[[f32; 4]], colors: &[[f32; 3]]| -> (Vec<[f32; 4]>, Vec<[f32; 3]>) {
        let mut all: Vec<[f32; 7]> = zip_eq(tri.iter(), colors.iter()).map(|(v, c)| [v[0], v[1], v[2], v[3], c[0], c[1], c[2]]).collect();
        for (axis, sign) in [(0usize, -1.0f32), (0, 1.0), (1, -1.0), (1, 1.0), (2, -1.0), (2, 1.0)] {
            let mut out = Vec::new();
            let n = all.len();
            for i in 0..n {
                let a = all[(i + n - 1) % n];
                let b = all[i];
                let (da, db) = (a[3] - sign * a[axis], b[3] - sign * b[axis]);
                if (da >= 0.0) != (db >= 0.0) {
                    let (inside, outside, di, dout) = if da >= 0.0 { (a, b, da, db) } else { (b, a, db, da) };
                    let t = di / (di - dout);
                    out.push(std::array::from_fn(|k| inside[k] + t * (outside[k] - inside[k])));
                }
                if db >= 0.0 { out.push(b); }
            }
            all = out;
        }
        (all.iter().map(|p| [p[0], p[1], p[2], p[3]]).collect(), all.iter().map(|p| [p[4], p[5], p[6]]).collect())
    };
    let emit = |mode: u32, vertices: &[[f32; 4]], colors: &[[f32; 3]], poly_mode: Option<u32>| {
        let mut body = String::from("gl glMatrixMode 0x1701
gl glLoadIdentity
gl glMatrixMode 0x1700
gl glClear 0x4000
");
        if let Some(m) = poly_mode { body += &format!("gl glPolygonMode 0x408 {m}
"); }
        body += &format!("gl glBegin {mode}");
        for (v, c) in zip_eq(vertices.iter(), colors.iter()) {
            body += &format!("
gl glColor3f {} {} {}", f32text(c[0]), f32text(c[1]), f32text(c[2]));
            body += &format!("
gl glVertex4f {} {} {} {}", f32text(v[0]), f32text(v[1]), f32text(v[2]), f32text(v[3]));
        }
        body += "
gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr";
        gl_law_run(&body)
    };
    // A deterministic lattice of w = 1 triangles with coordinates quantized to multiples of
    // 0.25 in [-1.75, 1.75]: some inside, some straddling, some fully outside the volume. The
    // quantization makes most plane crossings exact in float32, so their cut corners land on
    // the plane bitwise and the replayed primitive is not cut again; the inexact rest is
    // filtered out by the bit-stability check below (a cut corner a rounding step past the
    // plane is outside the measured semantics: replaying it through the pipeline clips again,
    // on the z planes dropping whole edges the polygon path draws in window coordinates).
    let mut state = 0x39af_7712u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as f32 / 16_777_216.0
    };
    let mut triangles: Vec<Vec<[f32; 4]>> = Vec::new();
    for _ in 0..28 {
        let mut tri = Vec::new();
        for _ in 0..3 {
            let q = |v: f32| (v * 15.0 - 7.0).round() * 0.25;
            let (x, y, z) = (q(next()), q(next()), q(next()));
            tri.push([x, y, z, 1.0]);
        }
        triangles.push(tri);
    }
    triangles.extend([
        // fully inside
        vec![[-0.5, -0.5, 0.0, 1.0], [0.5, -0.5, 0.0, 1.0], [0.0, 0.5, 0.0, 1.0]],
        // fully outside, left
        vec![[-1.5, -0.5, 0.0, 1.0], [-1.2, 0.5, 0.0, 1.0], [-1.4, 0.2, 0.0, 1.0]],
        // fully outside, far z
        vec![[-0.5, -0.5, 1.5, 1.0], [0.5, -0.5, 1.5, 1.0], [0.0, 0.5, 1.5, 1.0]],
        // corners exactly on the planes
        vec![[-1.0, -0.5, 0.0, 1.0], [1.0, -0.5, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0]],
        vec![[-1.0, 0.0, -1.0, 1.0], [1.0, 0.0, 1.0, 1.0], [0.0, 1.0, 0.0, 1.0]],
        // one corner past each plane in turn
        vec![[-1.5, 0.0, 0.0, 1.0], [0.5, -0.5, 0.0, 1.0], [0.0, 0.5, 0.0, 1.0]],
        vec![[1.5, 0.0, 0.0, 1.0], [-0.5, -0.5, 0.0, 1.0], [0.0, 0.5, 0.0, 1.0]],
        vec![[0.0, -1.5, 0.0, 1.0], [0.5, 0.5, 0.0, 1.0], [-0.5, 0.5, 0.0, 1.0]],
        vec![[0.0, 1.5, 0.0, 1.0], [0.5, -0.5, 0.0, 1.0], [-0.5, -0.5, 0.0, 1.0]],
        vec![[0.0, 0.0, -1.5, 1.0], [0.5, -0.5, 0.0, 1.0], [0.0, 0.5, 0.0, 1.0]],
        vec![[0.0, 0.0, 1.5, 1.0], [0.5, -0.5, 0.0, 1.0], [0.0, 0.5, 0.0, 1.0]],
        // two corners out, cutting two edges and adding a corner on the plane
        vec![[-1.5, -0.5, 0.0, 1.0], [-1.3, 0.5, 0.0, 1.0], [0.2, 0.0, 0.0, 1.0]],
    ]);
    let colors: Vec<[f32; 3]> = vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let stable = |cutv: &[[f32; 4]], cutc: &[[f32; 3]]| {
        let (re, _) = clip_colored(cutv, cutc);
        re.len() == cutv.len() && zip_eq(re.iter(), cutv.iter()).all(|(a, b)| zip_eq(a.iter(), b.iter()).all(|(x, y)| x.to_bits() == y.to_bits()))
    };
    let (mut inside, mut outside, mut cut_through, mut skipped) = (0, 0, 0, 0);
    for tri in &triangles {
        let (cutv, cutc) = clip_colored(tri, &colors);
        if !stable(&cutv, &cutc) {
            skipped += 1;
            continue;
        }
        if cutv.len() == 3 { inside += 1; }
        if cutv.is_empty() { outside += 1; }
        if cutv.len() > 3 { cut_through += 1; }
        for (poly_mode, plain) in [(0x1b01u32, 2u32), (0x1b00, 0)] {
            let actual = emit(4, tri, &colors, Some(poly_mode));
            let expected = emit(plain, &cutv, &cutc, None);
            assert_eq!(actual, expected, "mode {poly_mode:#x} triangle {tri:?} cut {cutv:?}");
        }
    }
    assert!(inside >= 3 && outside >= 1 && cut_through >= 3, "lattice too weak: inside {inside} outside {outside} cut {cut_through} skipped {skipped}");
}

/// The way a polygon faces decides which of the two polygon modes draws it, and culling by
/// that facing runs first: front and back modes set independently, triangles of both turns,
/// with culling off, on the back and on the front. The oracle is the signed area of the
/// corners' divided positions, positive exactly when the turn is counter-clockwise.
/// The way a polygon faces decides which of the two polygon modes draws it, and culling by
/// that facing runs first: the front and back modes set independently through glPolygonMode's
/// face, triangles of both turns, with culling off, on the back and on the front. The oracle
/// is the signed area of the corners' divided positions, positive exactly when the turn is
/// counter-clockwise.
#[test]
fn polygon_mode_dispatch_follows_facing_after_culling() {
    let f32text = |v: f32| format!("{v:?}");
    let emit = |setup: &str, mode: u32, vertices: &[[f32; 4]]| {
        let mut body = String::from("gl glMatrixMode 0x1701
gl glLoadIdentity
gl glMatrixMode 0x1700
gl glClear 0x4000
");
        body += setup;
        body += &format!("gl glColor3f 1 0 0
gl glBegin {mode}");
        for v in vertices {
            body += &format!("
gl glVertex4f {} {} {} {}", f32text(v[0]), f32text(v[1]), f32text(v[2]), f32text(v[3]));
        }
        body += "
gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr";
        gl_law_run(&body)
    };
    let area = |tri: &[[f32; 4]]| {
        let w: Vec<[f64; 2]> = tri.iter().map(|c| [f64::from(c[0] * (1.0 / c[3])), f64::from(c[1] * (1.0 / c[3]))]).collect();
        zip_eq(w.iter(), w.iter().cycle().skip(1).take(w.len())).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>()
    };
    // Counter-clockwise and clockwise triangles inside the volume (identity matrices: the
    // divided positions are the submitted coordinates).
    let ccw: Vec<[f32; 4]> = vec![[-0.6, -0.6, 0.0, 1.0], [0.6, -0.6, 0.0, 1.0], [0.0, 0.6, 0.0, 1.0]];
    let cw: Vec<[f32; 4]> = vec![[-0.6, 0.6, 0.0, 1.0], [0.6, 0.6, 0.0, 1.0], [0.0, -0.6, 0.0, 1.0]];
    assert!(area(&ccw) > 0.0 && area(&cw) < 0.0, "fixture orientation");
    let mut checked = 0;
    for cull in [None, Some(0x405u32), Some(0x404)] {
        // The faces set apart: front GL_LINE back GL_POINT, and the reverse.
        for (front_mode, back_mode) in [(0x1b01u32, 0x1b00u32), (0x1b00, 0x1b01)] {
            for tri in [&ccw, &cw] {
                let front = area(tri) > 0.0;
                let culled = match cull {
                    None => false,
                    Some(0x405) => !front, // GL_BACK culls the back-facing
                    _ => front,            // GL_FRONT culls the front-facing
                };
                let mode = if front { front_mode } else { back_mode };
                let mut setup = String::new();
                if let Some(c) = cull {
                    setup += &format!("gl glEnable 0xb44
gl glCullFace {c}
");
                }
                setup += &format!("gl glPolygonMode 0x404 {front_mode}
gl glPolygonMode 0x405 {back_mode}
");
                let actual = emit(&setup, 4, tri);
                let expected = if culled {
                    emit(&setup, 4, &[])
                } else {
                    let plain = if mode == 0x1b01 { 2 } else { 0 };
                    emit("", plain, tri)
                };
                assert_eq!(actual, expected, "cull {cull:?} front {front} mode {mode:#x} tri {tri:?}");
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 12);
}

/// Flat-shaded polygon outlines and corners are every one in the provoking vertex's color
/// (the last corner of a triangle), not the per-edge colors a flat GL_LINE_LOOP would use;
/// smooth-shaded ones keep their corners' own colors through the same draw.
#[test]
fn polygon_mode_flat_corners_are_the_provoking_color() {
    let f32text = |v: f32| format!("{v:?}");
    let emit = |setup: &str, mode: u32, vertices: &[[f32; 4]], colors: &[[f32; 3]]| {
        let mut body = String::from("gl glMatrixMode 0x1701
gl glLoadIdentity
gl glMatrixMode 0x1700
gl glClear 0x4000
");
        body += setup;
        body += &format!("gl glBegin {mode}");
        for (v, c) in zip_eq(vertices.iter(), colors.iter()) {
            body += &format!("
gl glColor3f {} {} {}", f32text(c[0]), f32text(c[1]), f32text(c[2]));
            body += &format!("
gl glVertex4f {} {} {} {}", f32text(v[0]), f32text(v[1]), f32text(v[2]), f32text(v[3]));
        }
        body += "
gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr";
        gl_law_run(&body)
    };
    let tri: Vec<[f32; 4]> = vec![[-0.7, -0.6, 0.0, 1.0], [0.7, -0.5, 0.0, 1.0], [0.1, 0.75, 0.0, 1.0]];
    let colors: Vec<[f32; 3]> = vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for (poly_mode, plain) in [(0x1b01u32, 2u32), (0x1b00, 0)] {
        // flat: the provoking corner is the last one — blue; the oracle recolors every corner.
        let flat_setup = format!("gl glShadeModel 0x1d00
gl glPolygonMode 0x408 {poly_mode}
");
        let actual = emit(&flat_setup, 4, &tri, &colors);
        let provoking: Vec<[f32; 3]> = vec![colors[2]; 3];
        let expected = emit("", plain, &tri, &provoking);
        assert_eq!(actual, expected, "flat mode {poly_mode:#x}");
        // the first or middle corner's color instead: must differ, proving the choice decisive
        let wrong: Vec<[f32; 3]> = vec![colors[0]; 3];
        assert_ne!(actual, emit("", plain, &tri, &wrong), "provoking not decisive {poly_mode:#x}");
        // smooth: the corners' own colors, as the plain primitive's
        let smooth_setup = format!("gl glShadeModel 0x1d01
gl glPolygonMode 0x408 {poly_mode}
");
        let actual = emit(&smooth_setup, 4, &tri, &colors);
        let expected = emit("", plain, &tri, &colors);
        assert_eq!(actual, expected, "smooth mode {poly_mode:#x}");
    }
}

/// Under GL_POLYGON_OFFSET_LINE and a depth test, each edge of a polygon's outline is drawn
/// with the offset of its own fan triangle: v0 v1 and v1 v2 the first triangle's, vk vk+1 the
/// one of (v0, vk, vk+1). The oracle is compositional: a triangle alone in line mode offsets
/// every edge by its own fan triangle, so the quad's outline must equal the two fan triangles'
/// outer edges drawn apart, each closing diagonal suppressed by its edge flag.
#[test]
fn polygon_mode_offsets_follow_the_fan_triangles() {
    let f32text = |v: f32| format!("{v:?}");
    let v4 = |v: &[[f32; 4]], flags: Option<&[bool]>| -> String {
        let mut out = String::new();
        for (k, c) in v.iter().enumerate() {
            if let Some(f) = flags {
                out += &format!("gl glEdgeFlag {}
", if f[k] { 1 } else { 0 });
            }
            out += &format!("gl glVertex4f {} {} {} {}
", f32text(c[0]), f32text(c[1]), f32text(c[2]), f32text(c[3]));
        }
        out
    };
    let head = "gl glMatrixMode 0x1701
gl glLoadIdentity
gl glMatrixMode 0x1700
gl glEnable 0xb71
gl glDepthFunc 0x207
gl glEnable 0x2a02
gl glPolygonOffset 5 3
gl glPolygonMode 0x408 0x1b01
gl glClear 0x4100
gl glColor3f 1 0 0
";
    let v0 = [-0.7f32, -0.7, 0.0, 1.0];
    let v1 = [0.7, -0.5, 0.0, 1.0];
    let v2 = [0.5, 0.7, 0.8, 1.0];
    let v3 = [-0.6, 0.6, 0.3, 1.0];
    // The quad outline, every edge its fan triangle's offset.
    let quad = gl_law_run(&format!("{head}gl glBegin 7
{}gl glEnd
glread 0 0 16 16 0x1902 0x1405 1024
glerr", v4(&[v0, v1, v2, v3], None)));
    // The composite oracle: fan triangle one (v0, v1, v2) without its closing edge v2 v0, then
    // fan triangle two (v0, v2, v3) without its closing edge v0 v2, into the one buffer.
    let fan1 = format!("gl glBegin 4
{}gl glEnd
", v4(&[v0, v1, v2], Some(&[true, true, false])));
    let fan2 = format!("gl glBegin 4
{}gl glEnd
", v4(&[v0, v2, v3], Some(&[false, true, true])));
    let composite = gl_law_run(&format!("{head}{fan1}{fan2}glread 0 0 16 16 0x1902 0x1405 1024
glerr"));
    assert_eq!(quad, composite, "fan offsets composite");
    // Decisive control: both fan triangles' full outlines differ from the quad's — the closing
    // diagonals and the fan assignment matter.
    let full = gl_law_run(&format!("{head}gl glBegin 4
{}gl glEnd
gl glBegin 4
{}gl glEnd
glread 0 0 16 16 0x1902 0x1405 1024
glerr", v4(&[v0, v1, v2], None), v4(&[v0, v2, v3], None)));
    assert_ne!(quad, full, "control insensitive");
    // And the offsets themselves are in effect: the same draws without them differ.
    let plain_head = head.replace("gl glEnable 0x2a02
", "");
    let unoffset = gl_law_run(&format!("{plain_head}gl glBegin 7
{}gl glEnd
glread 0 0 16 16 0x1902 0x1405 1024
glerr", v4(&[v0, v1, v2, v3], None)));
    assert_ne!(quad, unoffset, "offsets invisible");
}

/// Fogging a textured fragment happens after the environment, with the fog factor
/// interpolated across the polygon. The oracle samples the texel, applies the channel-unit
/// modulation and only then mixes toward the fog color; the order is decisive (modulating
/// the fog color would give different bytes), and the factor's interpolation is checked at
/// every interior pixel.
#[test]
fn textured_fog_follows_the_environment_exactly() {
    let pixel = |out: &[String], p: usize| {
        let hex = out.iter().find_map(|line| line.strip_prefix("read ")).unwrap();
        hex[p * 8..p * 8 + 8].to_string()
    };
    let mut word = 75u32;
    let mut bytes = Vec::new();
    for _ in 0..64 {
        word ^= word << 13;
        word ^= word >> 17;
        word ^= word << 5;
        bytes.push(word as u8);
    }
    // vertices at eye z -0.5, 0.0, 0.5 under a linear fog from 0 to 1: factors 1, 1/2, 0
    // with fog coordinate z / far in linear mode measured per vertex — here glOrtho -1 1
    // eye z is the negated object z: object z +0.5 is eye -0.5, factor interpolation is
    // validated against the exact bytes either way below.
    let xy: [[i64; 2]; 3] = [[2, 2], [13, 3], [4, 13]];
    let zs = [0.5f64, 0.0, -0.5];
    let mut text = String::from("gl glBegin 4
");
    for k in 0..3 {
        text.push_str(&format!("gl glTexCoord2f {} {}
", 0.25 + 0.1 * k as f64, 0.25).as_str());
        text.push_str(&format!("gl glVertex3f {} {} {}
", xy[k][0], xy[k][1], zs[k]).as_str());
    }
    text.push_str("gl glEnd
");
    let out = gl_law_run(&format!(concat!(
        "gl glMatrixMode 0x1701
gl glLoadIdentity
gl glOrtho 0 16 0 16 -1 1
gl glMatrixMode 0x1700
",
        "gltex 3553 0 4 4 4 0 6408 5121 75 64
gl glTexParameteri 3553 10241 9728
gl glTexParameteri 3553 10240 9728
gl glTexParameteri 3553 10242 10496
gl glTexParameteri 3553 10243 10496
gl glEnable 3553
",
        "gl glDisable 0xbd0
gl glTexEnvi 8960 8704 0x2100
gl glShadeModel 0x1d00
gl glEnable 0xb60
gl glFogi 0xb65 9729
gl glFogf 0xb63 0
gl glFogf 0xb64 1
glfogv 0xb66 0.5 0.25 0.75 1
",
        "gl glColor4ub 200 100 50 255
gl glClear 0x4000
",
        "{body}glread 0 0 16 16 0x1908 0x1401 1024
glerr"
    ), body = text));
    // oracle: eye z is the negated object z; linear fog factor clamped to [0, 1]; the
    // factors interpolate as colors in screen space. eye z +0.5, 0, -0.5 -> factor
    // (far - z) / (far - near) = 1 - z for z in [0, 1], clamped.
    let pxy = xy.map(|[x, y]| [x as f64, y as f64]);
    let denom = ((pxy[1][1] - pxy[2][1]) * (pxy[0][0] - pxy[2][0]) + (pxy[2][0] - pxy[1][0]) * (pxy[0][1] - pxy[2][1])) as f64;
    let factor = zs.map(|z| (1.0 - z.abs()).clamp(0.0, 1.0));
    let mut compared = 0usize;
    let mut foggy = 0usize;
    let mut decisive = 0usize;
    for y in 0..16usize {
        for x in 0..16usize {
            let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
            let w0 = ((pxy[1][1] - pxy[2][1]) * (px - pxy[2][0]) + (pxy[2][0] - pxy[1][0]) * (py - pxy[2][1])) / denom;
            let w1 = ((pxy[2][1] - pxy[0][1]) * (px - pxy[2][0]) + (pxy[0][0] - pxy[2][0]) * (py - pxy[2][1])) / denom;
            let w2 = 1.0 - w0 - w1;
            let w = [w0, w1, w2];
            if w.iter().any(|v| *v < 0.02) {
                continue;
            }
            let f: f64 = zip_eq(w.iter(), factor).map(|(a, b)| a * b).sum();
            let s: f64 = w.iter().enumerate().map(|(k, a)| a * (0.25 + 0.1 * k as f64)).sum();
            let t: f64 = 0.25;
            let i = ((s * 4.0) as usize).min(3);
            let j = ((t * 4.0) as usize).min(3);
            let n = (j * 4 + i) * 4;
            let color = [200f64, 100.0, 50.0];
            let env: Vec<f64> = (0..3).map(|k| color[k] * f64::from(bytes[n + k]) / 255.0).collect();
            let fogc = [127.5f64, 63.75, 191.25];
            let mixed: Vec<i64> = (0..3).map(|k| (f * env[k] + (1.0 - f) * fogc[k]) as i64).collect();
            // (one byte either way: the implementation walks and mixes in float32, so a value
            // within rounding of a truncation boundary can land on either side of it)
            let got = pixel(&out, y * 16 + x);
            let gb: Vec<i64> = (0..3).map(|k| i64::from_str_radix(&got[k * 2..k * 2 + 2], 16).unwrap_or(-100)).collect();
            for k in 0..3 {
                assert!((gb[k] - mixed[k]).abs() <= 1, "pixel {x},{y} channel {k}: got {got} want {mixed:?} f {f}");
            }
            // the order is decisive: fog before the environment would modulate the fog color
            // by the texel as well, landing further than one byte away here
            let wrong: Vec<i64> = (0..3).map(|k| ((f * color[k] + (1.0 - f) * fogc[k]) * f64::from(bytes[n + k]) / 255.0) as i64).collect();
            if (0..3).any(|k| (wrong[k] - mixed[k]).abs() > 2) {
                for k in 0..3 {
                    assert!((gb[k] - wrong[k]).abs() > 1 || (gb[k] - mixed[k]).abs() <= 1, "pixel {x},{y} order undecidable");
                }
                decisive += 1;
            }
            compared += 1;
            if (f - 0.5).abs() > 0.2 {
                foggy += 1;
            }
        }
    }
    assert!(compared >= 20, "too weak: {compared}");
    assert!(foggy >= 8, "fog barely varies: {foggy}");
    assert!(decisive >= 8, "order never decisive: {decisive}");
}

/// The texture matrix transforms the coordinates of each vertex before the planes are
/// walked. A scaling and translation by exact binary fractions moves the sampled texels by
/// the same transform in the oracle, checked at interior pixels of a lattice of triangles.
#[test]
fn texture_matrix_transforms_coordinates_exactly() {
    let pixel = |out: &[String], p: usize| {
        let hex = out.iter().find_map(|line| line.strip_prefix("read ")).unwrap();
        hex[p * 8..p * 8 + 8].to_string()
    };
    let mut word = 75u32;
    let mut bytes = Vec::new();
    for _ in 0..64 {
        word ^= word << 13;
        word ^= word >> 17;
        word ^= word << 5;
        bytes.push(word as u8);
    }
    // the matrix scale 1/2 in s and 2 in t, translate 1/8 in s: s' = s / 2 + 1/8, t' = 2 t
    let xy: [[i64; 2]; 3] = [[2, 2], [13, 3], [4, 13]];
    let st: [[f64; 2]; 3] = [[0.5, 0.125], [0.75, 0.0625], [0.375, 0.1875]];
    let mut text = String::from("gl glBegin 4
");
    for k in 0..3 {
        text.push_str(&format!("gl glTexCoord2f {} {}
", st[k][0], st[k][1]).as_str());
        text.push_str(&format!("gl glVertex2f {} {}
", xy[k][0], xy[k][1]).as_str());
    }
    text.push_str("gl glEnd
");
    let out = gl_law_run(&format!(concat!(
        "gl glMatrixMode 0x1701
gl glLoadIdentity
gl glOrtho 0 16 0 16 -1 1
gl glMatrixMode 0x1700
",
        "gltex 3553 0 4 4 4 0 6408 5121 75 64
gl glTexParameteri 3553 10241 9728
gl glTexParameteri 3553 10240 9728
gl glTexParameteri 3553 10242 10496
gl glTexParameteri 3553 10243 10496
gl glEnable 3553
",
        "gl glDisable 0xbd0
gl glTexEnvi 8960 8704 0x1e01
gl glClear 0x4000
",
        "gl glMatrixMode 0x1702
gl glLoadIdentity
gl glTranslatef 0.125 0 0
gl glScalef 0.5 2 1
gl glMatrixMode 0x1700
",
        "{body}glread 0 0 16 16 0x1908 0x1401 1024
glerr"
    ), body = text));
    let pxy = xy.map(|[x, y]| [x as f64, y as f64]);
    let denom = ((pxy[1][1] - pxy[2][1]) * (pxy[0][0] - pxy[2][0]) + (pxy[2][0] - pxy[1][0]) * (pxy[0][1] - pxy[2][1])) as f64;
    let mut compared = 0usize;
    let mut moved = 0usize;
    for y in 0..16usize {
        for x in 0..16usize {
            let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
            let w0 = ((pxy[1][1] - pxy[2][1]) * (px - pxy[2][0]) + (pxy[2][0] - pxy[1][0]) * (py - pxy[2][1])) / denom;
            let w1 = ((pxy[2][1] - pxy[0][1]) * (px - pxy[2][0]) + (pxy[0][0] - pxy[2][0]) * (py - pxy[2][1])) / denom;
            let w2 = 1.0 - w0 - w1;
            let w = [w0, w1, w2];
            if w.iter().any(|v| *v < 0.05) {
                continue;
            }
            let sv: f64 = w.iter().enumerate().map(|(k, a)| a * st[k][0]).sum();
            let tv: f64 = w.iter().enumerate().map(|(k, a)| a * st[k][1]).sum();
            // (the matrix product: translation first in the multiplication order of the
            // pipeline, s' = s / 2 + 1/8 either way here since they commute on one axis)
            let sm = sv * 0.5 + 0.125;
            let tm = tv * 2.0;
            if (sm * 4.0).fract().abs().min(1.0 - (sm * 4.0).fract().abs()) < 0.03
                || (tm * 4.0).fract().abs().min(1.0 - (tm * 4.0).fract().abs()) < 0.03
            {
                continue;
            }
            let idx = |u: f64| if u >= 1.0 { 3usize } else if u <= 0.0 { 0 } else { (u * 4.0) as usize };
            let (i, j) = (idx(sm), idx(tm));
            let n = (j * 4 + i) * 4;
            let hex = format!("{:02x}{:02x}{:02x}ff", bytes[n], bytes[n + 1], bytes[n + 2]);
            assert_eq!(pixel(&out, y * 16 + x), hex, "pixel {x},{y} sm {sm} tm {tm}");
            compared += 1;
            if idx(sv) != i || idx(tv) != j {
                moved += 1;
            }
        }
    }
    assert!(compared >= 30, "too weak: {compared}");
    assert!(moved >= 10, "the matrix never matters: {moved}");
}

/// Generated coordinates replace the given ones per vertex: OBJECT_LINEAR dots the object
/// plane with the object coordinates, EYE_LINEAR the eye plane with the eye coordinates,
/// SPHERE_MAP reflects the eye vector in the normal. The oracle computes each from the
/// measured formulas and the sampled texels must match exactly.
#[test]
fn generated_texture_coordinates_are_exact() {
    let pixel = |out: &[String], p: usize| {
        let hex = out.iter().find_map(|line| line.strip_prefix("read ")).unwrap();
        hex[p * 8..p * 8 + 8].to_string()
    };
    let mut word = 14u32;
    let mut bytes = Vec::new();
    for _ in 0..64 {
        word ^= word << 13;
        word ^= word >> 17;
        word ^= word << 5;
        bytes.push(word as u8);
    }
    let scene = |gensetup: &str, extra: &str| {
        gl_law_run(&format!(concat!(
            "gl glMatrixMode 0x1701
gl glLoadIdentity
gl glOrtho 0 16 0 16 -1 1
gl glMatrixMode 0x1700
",
            "gl glDisable 0xbd0
gltex 3553 0 4 4 4 0 0x1908 0x1401 14 64
gl glTexParameteri 3553 10241 9728
gl glTexParameteri 3553 10240 9728
gl glTexParameteri 3553 10242 10496
gl glTexParameteri 3553 10243 10496
gl glTexEnvi 8960 8704 7681
gl glEnable 3553
",
            "{gensetup}gl glEnable 0xc60
gl glEnable 0xc61
gl glClear 0x4000
gl glNormal3f 0.3 0.4 0.866
gl glColor4ub 255 255 255 255
",
            "{extra}",
            "gl glBegin 7
gl glTexCoord2f 0 0
gl glVertex2f 0 0
gl glTexCoord2f 1 0
gl glVertex2f 16 0
gl glTexCoord2f 1 1
gl glVertex2f 16 16
gl glTexCoord2f 0 1
gl glVertex2f 0 16
gl glEnd
",
            "glread 0 0 16 16 0x1908 0x1401 1024
glerr"
        ), gensetup = gensetup, extra = extra))
    };
    let texel = |su: f64, tu: f64| -> String {
        let idx = |u: f64| if u >= 1.0 { 3usize } else if u <= 0.0 { 0 } else { (u * 4.0) as usize };
        let n = (idx(tu) * 4 + idx(su)) * 4;
        format!("{:02x}{:02x}{:02x}ff", bytes[n], bytes[n + 1], bytes[n + 2])
    };
    // OBJECT_LINEAR s = x / 16 + 1/16, t = y / 16: at pixel centers the sampled texels are a
    // shifted screen map (margined away from texel boundaries)
    let obj = scene(concat!(
        "gl glTexGeni 8192 9472 9217
gl glTexGeni 8193 9472 9217
",
        "gltexv gen 8192 9473 f 0.0625 0 0 0.0625
gltexv gen 8193 9473 f 0 0.0625 0 0
"
    ), "");
    let mut compared = 0usize;
    for y in 0..16usize {
        for x in 0..16usize {
            let (sx, ty) = ((x as f64 + 0.5) / 16.0 + 0.0625, (y as f64 + 0.5) / 16.0);
            if (sx * 4.0).fract().abs().min(1.0 - (sx * 4.0).fract().abs()) < 0.03
                || (ty * 4.0).fract().abs().min(1.0 - (ty * 4.0).fract().abs()) < 0.03
            {
                continue;
            }
            assert_eq!(pixel(&obj, y * 16 + x), texel(sx, ty), "object pixel {x},{y}");
            compared += 1;
        }
    }
    assert!(compared >= 100, "object weak: {compared}");
    // EYE_LINEAR under a modelview translation by 1/4 in x: the eye coordinates are the
    // object coordinates plus the translation, so s shifts by a quarter
    let eye = scene(concat!(
        "gl glTexGeni 8192 9472 9216
gl glTexGeni 8193 9472 9216
",
        "gltexv gen 8192 9474 f 0.0625 0 0 0
gltexv gen 8193 9474 f 0 0.0625 0 0
"
    ), "gl glMatrixMode 0x1700
gl glTranslatef 1 0 0
");
    let mut shifted = 0usize;
    let mut checked = 0usize;
    for y in 0..16usize {
        for x in 1..16usize {
            // (the quad is translated one unit in x: at screen x the object x is one less, so
            // the eye x is exactly the screen position; an implementation generating from the
            // object coordinates would sample a texel one sixteenth over)
            let (sx, ty) = ((x as f64 + 0.5) / 16.0, (y as f64 + 0.5) / 16.0);
            if (sx * 4.0).fract().abs().min(1.0 - (sx * 4.0).fract().abs()) < 0.03
                || (ty * 4.0).fract().abs().min(1.0 - (ty * 4.0).fract().abs()) < 0.03
            {
                continue;
            }
            assert_eq!(pixel(&eye, y * 16 + x), texel(sx, ty), "eye pixel {x},{y}");
            checked += 1;
            // decisive against object-coordinate generation, which would use the object x
            // one unit less: a sixteenth of s over, one texel boundary at least in places
            let obj_s = (x as f64 + 0.5 - 1.0) / 16.0;
            if texel(obj_s, ty) != texel(sx, ty) {
                shifted += 1;
            }
        }
    }
    assert!(checked >= 80, "eye weak: {checked}");
    assert!(shifted >= 40, "object generation never differs: {shifted}");
    // SPHERE_MAP with the normal (0.3, 0.4, 0.866): the eye vector at each vertex is its eye
    // position normalized; the reflection formula of GL 1.1 2.10.4 gives s and t. The eye
    // positions of the quad corners are their object coordinates under the identity
    // modelview.
    let sph = scene(concat!(
        "gl glTexGeni 8192 9472 9218
gl glTexGeni 8193 9472 9218
"
    ), "");
    // oracle: the corners' generated coordinates fan-interpolated across the quad (fan
    // triangles (0, 1, 2) and (0, 2, 3)), the nearest texel of the result. Pixels near the
    // fan diagonal or a texel boundary are out of the comparison.
    let sphere = |x: f64, y: f64| -> (f64, f64) {
        let len = (x * x + y * y).sqrt();
        let (ux, uy, uz) = if len > 0.0 { (x / len, y / len, 0.0) } else { (0.0, 0.0, 0.0) };
        let (nx, ny, nz) = (0.3f64, 0.4, 0.866);
        let d = nx * ux + ny * uy + nz * uz;
        let (rx, ry, rz) = (ux - 2.0 * nx * d, uy - 2.0 * ny * d, uz - 2.0 * nz * d);
        let m = 2.0 * ((rx * rx + ry * ry) + (rz + 1.0) * (rz + 1.0)).sqrt();
        (rx / m + 0.5, ry / m + 0.5)
    };
    let corners = [[0.0f64, 0.0], [16.0, 0.0], [16.0, 16.0], [0.0, 16.0]];
    let cst = corners.map(|[x, y]| sphere(x, y));
    let mut sphere_checked = 0usize;
    for y in 1..15usize {
        for x in 1..15usize {
            let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
            let tri = |(a, b, c): (usize, usize, usize)| -> Option<[f64; 3]> {
                let pa = corners[a];
                let pb = corners[b];
                let pc = corners[c];
                let denom = (pb[1] - pc[1]) * (pa[0] - pc[0]) + (pc[0] - pb[0]) * (pa[1] - pc[1]);
                let w0 = ((pb[1] - pc[1]) * (px - pc[0]) + (pc[0] - pb[0]) * (py - pc[1])) / denom;
                let w1 = ((pc[1] - pa[1]) * (px - pc[0]) + (pa[0] - pc[0]) * (py - pc[1])) / denom;
                let w2 = 1.0 - w0 - w1;
                (w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0).then_some([w0, w1, w2])
            };
            let (w, abc) = match (tri((0, 1, 2)), tri((0, 2, 3))) {
                (Some(w), _) => (w, [0, 1, 2]),
                (None, Some(w)) => (w, [0, 2, 3]),
                _ => continue,
            };
            if w.iter().any(|v| v.abs() < 0.08) {
                continue;
            }
            let mut sv = 0.0f64;
            let mut tv = 0.0f64;
            for k in 0..3 {
                sv += w[k] * cst[abc[k]].0;
                tv += w[k] * cst[abc[k]].1;
            }
            if (sv * 4.0).fract().abs().min(1.0 - (sv * 4.0).fract().abs()) < 0.05
                || (tv * 4.0).fract().abs().min(1.0 - (tv * 4.0).fract().abs()) < 0.05
            {
                continue;
            }
            assert_eq!(pixel(&sph, y * 16 + x), texel(sv, tv), "sphere pixel {x},{y} s {sv} t {tv}");
            sphere_checked += 1;
        }
    }
    assert!(sphere_checked >= 30, "sphere weakly checked: {sphere_checked}");
}

/// A textured point samples at its vertex's coordinates in every pixel it covers (GL 1.1
/// 3.8 as Windows measures it): the texel is the same across the point, and points with
/// different coordinates sample their own texels exactly.
#[test]
fn textured_points_sample_the_vertex_coordinates() {
    let pixel = |out: &[String], p: usize| {
        let hex = out.iter().find_map(|line| line.strip_prefix("read ")).unwrap();
        hex[p * 8..p * 8 + 8].to_string()
    };
    let mut word = 15u32;
    let mut bytes = Vec::new();
    for _ in 0..64 {
        word ^= word << 13;
        word ^= word >> 17;
        word ^= word << 5;
        bytes.push(word as u8);
    }
    let texel = |su: f64, tu: f64| -> String {
        let idx = |u: f64| if u >= 1.0 { 3usize } else if u <= 0.0 { 0 } else { (u * 4.0) as usize };
        let n = (idx(tu) * 4 + idx(su)) * 4;
        format!("{:02x}{:02x}{:02x}ff", bytes[n], bytes[n + 1], bytes[n + 2])
    };
    // a lattice of points away from texel boundaries, size 1 and 3
    let mut compared = 0usize;
    let mut uniform = 0usize;
    for size in [1, 3] {
        for k in 0..6 {
            let (sx, ty) = (0.09 + 0.15 * k as f64, 0.13 + 0.13 * k as f64);
            let (px, py) = (2.5 + 2.0 * k as f64, 2.5 + 2.0 * k as f64);
            if (sx * 4.0).fract().abs().min(1.0 - (sx * 4.0).fract().abs()) < 0.04
                || (ty * 4.0).fract().abs().min(1.0 - (ty * 4.0).fract().abs()) < 0.04
                || px >= 15.0 || py >= 15.0
            {
                continue;
            }
            let out = gl_law_run(&format!(concat!(
                "gl glMatrixMode 0x1701
gl glLoadIdentity
gl glOrtho 0 16 0 16 -1 1
gl glMatrixMode 0x1700
",
                "gl glDisable 0xbd0
gltex 3553 0 4 4 4 0 0x1908 0x1401 15 64
gl glTexParameteri 3553 10241 9728
gl glTexParameteri 3553 10240 9728
gl glTexParameteri 3553 10242 10496
gl glTexParameteri 3553 10243 10496
gl glTexEnvi 8960 8704 7681
gl glEnable 3553
",
                "gl glClear 0x4000
gl glColor4ub 200 150 100 255
gl glPointSize {size}
",
                "gl glBegin 0
gl glTexCoord2f {sx} {ty}
gl glVertex2f {px} {py}
gl glEnd
",
                "glread 0 0 16 16 0x1908 0x1401 1024
glerr"
            ), size = size, sx = sx, ty = ty, px = px, py = py));
            let want = texel(sx, ty);
            // the center pixel and its neighbours inside the point all show the same texel
            let (cx, cy) = (px.floor() as usize, py.floor() as usize);
            assert_eq!(pixel(&out, cy * 16 + cx), want, "point {k} size {size} center");
            compared += 1;
            if size == 3 {
                for (dx, dy) in [(1usize, 0usize), (0, 1), (1, 1)] {
                    let at = pixel(&out, (cy + dy) * 16 + cx + dx);
                    if at != "000000ff" {
                        assert_eq!(at, want, "point {k} size 3 neighbour {dx},{dy} not the vertex texel");
                        uniform += 1;
                    }
                }
            }
        }
    }
    assert!(compared >= 8, "weak: {compared}");
    assert!(uniform >= 8, "uniformity unchecked: {uniform}");
}

/// A textured image (glDrawPixels) samples at the raster position's coordinates in every
/// pixel: the whole image is the one texel the raster position names.
#[test]
fn textured_images_sample_the_raster_position_coordinates() {
    let pixel = |out: &[String], p: usize| {
        let hex = out.iter().find_map(|line| line.strip_prefix("read ")).unwrap();
        hex[p * 8..p * 8 + 8].to_string()
    };
    let mut word = 15u32;
    let mut bytes = Vec::new();
    for _ in 0..64 {
        word ^= word << 13;
        word ^= word >> 17;
        word ^= word << 5;
        bytes.push(word as u8);
    }
    let texel = |su: f64, tu: f64| -> String {
        let idx = |u: f64| if u >= 1.0 { 3usize } else if u <= 0.0 { 0 } else { (u * 4.0) as usize };
        let n = (idx(tu) * 4 + idx(su)) * 4;
        format!("{:02x}{:02x}{:02x}ff", bytes[n], bytes[n + 1], bytes[n + 2])
    };
    // the raster position's texture coordinates come from the current ones at glRasterPos;
    // the image is 2x2 white pixels, all of them the raster position's texel
    let out = gl_law_run(concat!(
        "gl glMatrixMode 0x1701
gl glLoadIdentity
gl glOrtho 0 16 0 16 -1 1
gl glMatrixMode 0x1700
",
        "gl glDisable 0xbd0
gltex 3553 0 4 4 4 0 0x1908 0x1401 15 64
gl glTexParameteri 3553 10241 9728
gl glTexParameteri 3553 10240 9728
gl glTexParameteri 3553 10242 10496
gl glTexParameteri 3553 10243 10496
gl glTexEnvi 8960 8704 7681
gl glEnable 3553
",
        "gl glClear 0x4000
gl glColor4ub 200 150 100 255
",
        "gl glTexCoord2f 0.3 0.6
gl glRasterPos2f 4 4
",
        "gldraw 2 2 0x1908 0x1401 255 16
",
        "glread 0 0 16 16 0x1908 0x1401 1024
glerr"
    ));
    let want = texel(0.3, 0.6);
    let mut matched = 0usize;
    for y in 4..6usize {
        for x in 4..6usize {
            if pixel(&out, y * 16 + x) == want {
                matched += 1;
            }
        }
    }
    assert!(matched >= 3, "image texels not the raster position's: {matched}/4");
    // a second image at coordinates of another texel differs
    let out2 = gl_law_run(concat!(
        "gl glMatrixMode 0x1701
gl glLoadIdentity
gl glOrtho 0 16 0 16 -1 1
gl glMatrixMode 0x1700
",
        "gl glDisable 0xbd0
gltex 3553 0 4 4 4 0 0x1908 0x1401 15 64
gl glTexParameteri 3553 10241 9728
gl glTexParameteri 3553 10240 9728
gl glTexParameteri 3553 10242 10496
gl glTexParameteri 3553 10243 10496
gl glTexEnvi 8960 8704 7681
gl glEnable 3553
",
        "gl glClear 0x4000
gl glColor4ub 200 150 100 255
",
        "gl glTexCoord2f 0.85 0.15
gl glRasterPos2f 4 4
",
        "gldraw 2 2 0x1908 0x1401 255 16
",
        "glread 0 0 16 16 0x1908 0x1401 1024
glerr"
    ));
    let want2 = texel(0.85, 0.15);
    assert_ne!(want, want2, "the two texels must differ for the comparison to decide");
    assert_eq!(pixel(&out2, 4 * 16 + 4), want2, "second image texel");
}

/// An aliased textured line's coordinates step along its major axis: the change over the
/// whole run per pixel, from the first pixel's center. The oracle is exact for these lines
/// (integer endpoints, power-of-two runs, steps exact in float32), so the texels must match
/// bit for bit — including the direction the line is submitted in.
#[test]
fn textured_aliased_lines_step_along_the_major_axis() {
    let pixel = |out: &[String], p: usize| {
        let hex = out.iter().find_map(|line| line.strip_prefix("read ")).unwrap();
        hex[p * 8..p * 8 + 8].to_string()
    };
    let mut word = 15u32;
    let mut bytes = Vec::new();
    for _ in 0..64 {
        word ^= word << 13;
        word ^= word >> 17;
        word ^= word << 5;
        bytes.push(word as u8);
    }
    let texel = |su: f64, tu: f64| -> String {
        let idx = |u: f64| if u >= 1.0 { 3usize } else if u <= 0.0 { 0 } else { (u * 4.0) as usize };
        let n = (idx(tu) * 4 + idx(su)) * 4;
        format!("{:02x}{:02x}{:02x}ff", bytes[n], bytes[n + 1], bytes[n + 2])
    };
    // (x0, y0, x1, y1, s0, s1, t) — horizontal, vertical, diagonal and reversed lines, the
    // texture coordinate stepping over the run in screen space
    let cases: [[f64; 7]; 6] = [
        [2.0, 4.0, 10.0, 4.0, 0.0, 1.0, 0.3],
        [10.0, 4.0, 2.0, 4.0, 0.0, 1.0, 0.3],
        [3.0, 2.0, 3.0, 10.0, 0.0, 1.0, 0.3],
        [2.0, 2.0, 10.0, 10.0, 0.0, 1.0, 0.3],
        [2.0, 4.0, 10.0, 4.0, 1.0, 0.0, 0.3],
        [4.0, 12.0, 12.0, 4.0, 0.25, 0.75, 0.6],
    ];
    let mut compared = 0usize;
    for [x0, y0, x1, y1, s0, s1, ty] in cases {
        let out = gl_law_run(&format!(concat!(
            "gl glMatrixMode 0x1701
gl glLoadIdentity
gl glOrtho 0 16 0 16 -1 1
gl glMatrixMode 0x1700
",
            "gl glDisable 0xbd0
gltex 3553 0 4 4 4 0 0x1908 0x1401 15 64
gl glTexParameteri 3553 10241 9728
gl glTexParameteri 3553 10240 9728
gl glTexParameteri 3553 10242 10496
gl glTexParameteri 3553 10243 10496
gl glTexEnvi 8960 8704 7681
gl glEnable 3553
",
            "gl glClear 0x4000
gl glColor4ub 200 150 100 255
",
            "gl glBegin 1
gl glTexCoord2f {s0} {ty}
gl glVertex2f {x0} {y0}
gl glTexCoord2f {s1} {ty}
gl glVertex2f {x1} {y1}
gl glEnd
",
            "glread 0 0 16 16 0x1908 0x1401 1024
glerr"
        ), s0 = s0, s1 = s1, ty = ty, x0 = x0, y0 = y0, x1 = x1, y1 = y1));
        // oracle: the major axis, the coordinate at each drawn pixel's center by the screen
        // fraction along the run
        let (dx, dy) = (x1 - x0, y1 - y0);
        let y_major = dy.abs() >= dx.abs();
        let run = if y_major { dy } else { dx };
        for y in 0..16usize {
            for x in 0..16usize {
                let got = pixel(&out, y * 16 + x);
                if got == "000000ff" {
                    continue;
                }
                let along = if y_major { y as f64 + 0.5 - y0 } else { x as f64 + 0.5 - x0 };
                let frac = along / run;
                let sv = s0 + frac * (s1 - s0);
                assert_eq!(got, texel(sv, ty), "line ({x0},{y0})-({x1},{y1}) pixel {x},{y} frac {frac}");
                compared += 1;
            }
        }
    }
    assert!(compared >= 30, "weak: {compared}");
}

/// In color index mode nothing is textured (GL 1.1 3.8: textures apply to RGBA fragments):
/// a frame with the texture enabled and bound is pixel for pixel the frame without it.
#[test]
fn color_index_primitives_are_never_textured() {
    // the primitive lattice: a point, a line, a triangle, a quad and a polygon, each framed
    // with the texture enabled and without — in color index mode the frames are identical
    let prims: [(u32, &[[f32; 2]], &[[f32; 2]]); 5] = [
        (0, &[[8.0, 8.0]], &[[0.5, 0.5]]),
        (1, &[[2.0, 3.0], [13.0, 12.0]], &[[0.0, 0.0], [1.0, 1.0]]),
        (4, &[[2.0, 2.0], [13.0, 4.0], [6.0, 13.0]], &[[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]]),
        (7, &[[3.0, 3.0], [12.0, 3.0], [12.0, 12.0], [3.0, 12.0]], &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
        (9, &[[4.0, 2.0], [12.0, 4.0], [13.0, 10.0], [7.0, 13.0], [3.0, 9.0]], &[[0.0, 0.0], [1.0, 0.0], [1.0, 0.6], [0.5, 1.0], [0.0, 0.7]]),
    ];
    let frame = |texture: &str, prim: u32, verts: &[[f32; 2]], texs: &[[f32; 2]]| {
        let mut batch = format!("gl glBegin {prim}\n");
        for (v, t) in zip_eq(verts.iter(), texs) {
            batch += &format!("gl glTexCoord2f {} {}\ngl glVertex2f {} {}\n", t[0], t[1], v[0], v[1]);
        }
        batch += "gl glEnd\n";
        let out = gl_law_run(&format!(concat!(
            "glctx 8 choose 0x38 1 8 0 0 32 8
",
            "gl glMatrixMode 0x1701
gl glLoadIdentity
gl glOrtho 0 16 0 16 -1 1
gl glMatrixMode 0x1700
",
            "gl glDisable 0xbd0
{texture}gl glClearIndex 3
gl glClear 0x4000
gl glIndexi 9
",
            "{batch}",
            "glread 0 0 16 16 0x1900 0x1405 1024
glerr"
        ), texture = texture, batch = batch));
        out.iter().find_map(|line| line.strip_prefix("read ")).unwrap().to_string()
    };
    let texture_on = concat!(
        "gltex 3553 0 4 4 4 0 0x1908 0x1401 23 64
gl glTexParameteri 3553 10241 9728
gl glTexParameteri 3553 10240 9728
gl glEnable 3553
"
    );
    for (prim, verts, texs) in &prims {
        let textured = frame(texture_on, *prim, verts, texs);
        let plain = frame("", *prim, verts, texs);
        assert_eq!(textured, plain, "prim {prim}: color index output must not depend on the texture");
        assert!(textured.chars().any(|c| c == '9'), "prim {prim}: the index 9 must be drawn");
    }
    // the same triangle in RGBA mode IS textured: the frames differ, so the comparison above
    // is decisive
    let rgba = gl_law_run(concat!(
        "glctx 32 choose 0x38 0 32 0 0 32 8
",
        "gl glMatrixMode 0x1701
gl glLoadIdentity
gl glOrtho 0 16 0 16 -1 1
gl glMatrixMode 0x1700
",
        "gl glDisable 0xbd0
gltex 3553 0 4 4 4 0 0x1908 0x1401 23 64
gl glTexParameteri 3553 10241 9728
gl glTexParameteri 3553 10240 9728
gl glTexParameteri 3553 10242 10496
gl glTexParameteri 3553 10243 10496
gl glTexEnvi 8960 8704 7681
gl glEnable 3553
",
        "gl glClear 0x4000
gl glColor4ub 200 150 100 255
",
        "gl glBegin 4
gl glTexCoord2f 0 0
gl glVertex2f 2 2
gl glTexCoord2f 1 0
gl glVertex2f 13 4
gl glTexCoord2f 0.5 1
gl glVertex2f 6 13
gl glEnd
",
        "glread 0 0 16 16 0x1908 0x1401 1024
glerr"
    ));
    let hex = rgba.iter().find_map(|line| line.strip_prefix("read ")).unwrap();
    let interior = &hex[(6 * 16 + 6) * 8..(6 * 16 + 6) * 8 + 8];
    assert_ne!(interior[..6], "c89664"[..], "the RGBA frame must be textured, not the flat color");
}

/// Texturing needs an enabled target with a complete texture: GL_TEXTURE_2D wins over
/// GL_TEXTURE_1D, an empty or incomplete texture draws as no texture at all (GL 1.1 3.8).
/// Each case compares a fully textured frame against the untextured reference and the
/// one-target reference: the precedence and the fallback must be exact.
#[test]
fn texture_target_precedence_and_completeness_are_exact() {
    let pixel = |out: &[String], p: usize| {
        let hex = out.iter().find_map(|line| line.strip_prefix("read ")).unwrap();
        hex[p * 8..p * 8 + 8].to_string()
    };
    // (1D target 0x0de0, 2D 0x0de1 = 3553; texel bytes differ so the targets are told apart:
    //  the 2D texture seed 75 byte 0 is af, the 1D seed 1 byte 0 is 21)
    let quad = concat!(
        "gl glBegin 7
",
        "gl glTexCoord2f 0 0
gl glVertex2f 0 0
",
        "gl glTexCoord2f 1 0
gl glVertex2f 16 0
",
        "gl glTexCoord2f 1 1
gl glVertex2f 16 16
",
        "gl glTexCoord2f 0 1
gl glVertex2f 0 16
",
        "gl glEnd
"
    );
    let frame = |setup: &str| {
        gl_law_run(&format!(concat!(
            "gl glMatrixMode 0x1701
gl glLoadIdentity
gl glOrtho 0 16 0 16 -1 1
gl glMatrixMode 0x1700
",
            "gl glDisable 0xbd0
gl glTexEnvi 8960 8704 0x1e01
gl glColor4ub 200 100 50 255
",
            "{setup}{quad}glread 0 0 16 16 0x1908 0x1401 1024
glerr"
        ), setup = setup, quad = quad))
    };
    let tex2d = "gltex 3553 0 4 4 4 0 6408 5121 75 64
gl glTexParameteri 3553 10241 9728
gl glTexParameteri 3553 10240 9728
gl glTexParameteri 3553 10242 10496
gl glTexParameteri 3553 10243 10496
";
    let tex1d = "gltex 3552 0 4 4 1 0 6408 5121 1 16
gl glTexParameteri 3552 10241 9728
gl glTexParameteri 3552 10240 9728
";
    // untextured reference: flat color everywhere
    let out = frame("");
    assert_eq!(pixel(&out, 20), "c86432ff", "untextured reference");
    // 2D alone: texel bytes; 1D alone: different bytes
    let out2 = frame(&format!("{tex2d}gl glEnable 3553
"));
    let out1 = frame(&format!("{tex1d}gl glEnable 3552
"));
    assert_ne!(pixel(&out2, 20), "c86432ff", "2D textured");
    assert_ne!(pixel(&out1, 20), "c86432ff", "1D textured");
    assert_ne!(pixel(&out2, 20), pixel(&out1, 20), "targets differ");
    // both enabled: the 2D texture wins, exactly the 2D-only frame
    let both = frame(&format!("{tex2d}{tex1d}gl glEnable 3553
gl glEnable 3552
"));
    for ppos in [20usize, 5, 100, 200] {
        assert_eq!(pixel(&both, ppos), pixel(&out2, ppos), "2D precedence pixel {ppos}");
    }
    // no level zero: incomplete draws untextured
    let empty = frame("gl glEnable 3553
");
    assert_eq!(pixel(&empty, 20), "c86432ff", "no levels untextured");
    // a mip filter without the mip chain is incomplete: untextured
    let mipless = frame(&format!("gltex 3553 0 4 4 4 0 6408 5121 75 64
gl glTexParameteri 3553 10241 9987
gl glEnable 3553
"));
    assert_eq!(pixel(&mipless, 20), "c86432ff", "incomplete mip chain untextured");
    // with the full chain it textures again
    let chained = frame(&format!(
        "gltex 3553 0 4 4 4 0 6408 5121 75 64
gltex 3553 1 4 2 2 0 6408 5121 75 16
gltex 3553 2 4 1 1 0 6408 5121 75 4
gl glTexParameteri 3553 10241 9987
gl glTexParameteri 3553 10240 9728
gl glTexParameteri 3553 10242 10496
gl glTexParameteri 3553 10243 10496
gl glEnable 3553
"
    ));
    assert_ne!(pixel(&chained, 20), "c86432ff", "complete mip chain textured");
}

/// A textured polygon's coordinates are the corners' (s, t, q) planes walked across the
/// spans and divided at each pixel (s / q, t / q). The oracle fits the planes in double
/// precision and derives the nearest texel; pixels within a margin of a texel boundary or a
/// triangle edge are out of the comparison, and what remains must match exactly. The
/// division is decisive: the no-division oracle would give different texels on these cases.
#[test]
fn textured_polygon_coordinates_walk_and_divide_exactly() {
    let pixel = |out: &[String], p: usize| {
        let hex = out.iter().find_map(|line| line.strip_prefix("read ")).unwrap();
        hex[p * 8..p * 8 + 8].to_string()
    };
    // (the texture generator's bytes, as the COPY proof regenerates them)
    let mut word = 75u32;
    let mut bytes = Vec::new();
    for _ in 0..64 {
        word ^= word << 13;
        word ^= word >> 17;
        word ^= word << 5;
        bytes.push(word as u8);
    }
    let texel = |i: usize, j: usize| -> [u8; 3] {
        let n = (j * 4 + i) * 4;
        [bytes[n], bytes[n + 1], bytes[n + 2]]
    };
    // A deterministic lattice of triangles: integer vertices in the frame, texture
    // coordinates in eighths with q in steps of a quarter from 1 to 2.
    let mut rng = 0x1234_5678u32;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    let mut cases = 0usize;
    let mut divided = 0usize;
    let mut compared = 0usize;
    for _ in 0..600 {
        let xy: [[i64; 2]; 3] = std::array::from_fn(|_| [next() as i64 % 16, next() as i64 % 16]);
        let stq: [[f64; 3]; 3] = std::array::from_fn(|_| {
            [
                (next() % 32) as f64 / 16.0 - 0.5,
                (next() % 32) as f64 / 16.0 - 0.5,
                1.0 + (next() % 5) as f64 / 4.0,
            ]
        });
        // enough area that margined interior pixels exist
        let area2 = (xy[1][0] - xy[0][0]) * (xy[2][1] - xy[0][1]) - (xy[2][0] - xy[0][0]) * (xy[1][1] - xy[0][1]);
        if area2.abs() < 40 {
            continue;
        }
        cases += 1;
        let mut text = String::from("gl glBegin 4
");
        for k in 0..3 {
            text.push_str(&format!("gl glTexCoord4f {} {} 0 {}
", stq[k][0], stq[k][1], stq[k][2]).as_str());
            text.push_str(&format!("gl glVertex2f {} {}
", xy[k][0], xy[k][1]).as_str());
        }
        text.push_str("gl glEnd
");
        let out = gl_law_run(&format!(concat!(
            "gl glMatrixMode 0x1701
gl glLoadIdentity
gl glOrtho 0 16 0 16 -1 1
gl glMatrixMode 0x1700
",
            "gltex 3553 0 4 4 4 0 6408 5121 75 64
gl glTexParameteri 3553 10241 9728
gl glTexParameteri 3553 10240 9728
gl glTexParameteri 3553 10242 10496
gl glTexParameteri 3553 10243 10496
gl glEnable 3553
",
            "gl glDisable 0xbd0
gl glTexEnvi 8960 8704 0x1e01
gl glClear 0x4000
",
            "{body}glread 0 0 16 16 0x1908 0x1401 1024
glerr"
        ), body = text));
        // oracle: screen-space linear interpolation of (s, t, q), the nearest texel of s/q, t/q
        let pxy = xy.map(|[x, y]| [x as f64, y as f64]);
        let denom = ((pxy[1][1] - pxy[2][1]) * (pxy[0][0] - pxy[2][0]) + (pxy[2][0] - pxy[1][0]) * (pxy[0][1] - pxy[2][1])) as f64;
        let edge_len = |a: usize, b: usize| ((pxy[a][0] - pxy[b][0]).powi(2) + (pxy[a][1] - pxy[b][1]).powi(2)).sqrt();
        for y in 0..16 {
            for x in 0..16 {
                let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                let w0 = ((pxy[1][1] - pxy[2][1]) * (px - pxy[2][0]) + (pxy[2][0] - pxy[1][0]) * (py - pxy[2][1])) / denom;
                let w1 = ((pxy[2][1] - pxy[0][1]) * (px - pxy[2][0]) + (pxy[0][0] - pxy[2][0]) * (py - pxy[2][1])) / denom;
                let w2 = 1.0 - w0 - w1;
                let w = [w0, w1, w2];
                // interior margin: distance to every edge over 0.6 pixels
                let mut inside = true;
                for e in 0..3 {
                    let dist = w[e].abs() * denom.abs() / (2.0 * edge_len((e + 1) % 3, (e + 2) % 3));
                    if w[e] < 0.0 || dist < 0.6 {
                        inside = false;
                    }
                }
                if !inside {
                    continue;
                }
                let (mut sv, mut tv, mut qv) = (0.0, 0.0, 0.0);
                for k in 0..3 {
                    sv += w[k] * stq[k][0];
                    tv += w[k] * stq[k][1];
                    qv += w[k] * stq[k][2];
                }
                let sq = sv / qv;
                let tq = tv / qv;
                // margin from texel boundaries
                if (sq * 4.0).fract().abs().min(1.0 - (sq * 4.0).fract().abs()) < 0.02
                    || (tq * 4.0).fract().abs().min(1.0 - (tq * 4.0).fract().abs()) < 0.02
                {
                    continue;
                }
                let idx = |u: f64| if u >= 1.0 { 3usize } else if u <= 0.0 { 0 } else { (u * 4.0) as usize };
                let (i, j) = (idx(sq), idx(tq));
                let want = texel(i, j);
                let hex = format!("{:02x}{:02x}{:02x}ff", want[0], want[1], want[2]);
                assert_eq!(pixel(&out, y * 16 + x), hex, "case {cases} pixel {x},{y} stq {stq:?} xy {xy:?}");
                compared += 1;
                // the division is decisive here when skipping it would give another texel
                let (iw, jw) = (idx(sv), idx(tv));
                if (iw, jw) != (i, j) && texel(iw, jw) != want {
                    divided += 1;
                }
            }
        }
    }
    assert!(cases >= 100, "lattice too weak: {cases} triangles");
    assert!(compared >= 1200, "comparison too weak: {compared} pixels");
    assert!(divided >= 100, "division never decisive: {divided}");
}

/// The texture environment combines the fragment's channel-unit color, the texel and the
/// environment color per base format in float32 (GL 1.1 table 3.16 as Windows measures it).
/// The oracle is written independently and compared bit for bit over every mode and base and
/// a lattice of values with the operation-order-sensitive cases: halves, thirds, rounding
/// edges and the channel scales of the 16-bit formats.
#[test]
fn texture_environment_arithmetic_is_exhaustive() {
    use kikizake::model::opengl::tex::Base;
    use kikizake::model::opengl::texdraw::{env, Env};

    fn env_ref(mode: Env, base: Base, c: [f32; 4], t: [f32; 4], cc: [f32; 4], scale: [f32; 4]) -> [f32; 4] {
        let [sr, sg, sb, sa] = scale;
        let [r, g, b, a] = c;
        let [tr, tg, tb, ta] = t;
        let [cr, cg, cb, ca] = cc;
        let mix = |x: f32, k: f32, xc: f32| (1.0 - k) * x + k * xc;
        match (mode, base) {
            (Env::Modulate | Env::Blend, Base::Alpha) => [r, g, b, a * ta],
            (Env::Modulate, Base::Luminance) => [r * tr, g * tr, b * tr, a],
            (Env::Modulate, Base::LuminanceAlpha) => [r * tr, g * tr, b * tr, a * ta],
            (Env::Modulate, Base::Intensity) => [r * tr, g * tr, b * tr, a * tr],
            (Env::Modulate, Base::Rgb) => [r * tr, g * tg, b * tb, a],
            (Env::Modulate, Base::Rgba | Base::Index) => [r * tr, g * tg, b * tb, a * ta],
            (Env::Replace, Base::Alpha) => [r, g, b, sa * ta],
            (Env::Replace, Base::Luminance) => [sr * tr, sg * tr, sb * tr, a],
            (Env::Replace, Base::LuminanceAlpha) => [sr * tr, sg * tr, sb * tr, sa * ta],
            (Env::Replace, Base::Intensity) => [sr * tr, sg * tr, sb * tr, sa * tr],
            (Env::Replace | Env::Decal, Base::Rgb) => [sr * tr, sg * tg, sb * tb, a],
            (Env::Replace, Base::Rgba | Base::Index) => [sr * tr, sg * tg, sb * tb, sa * ta],
            (Env::Decal, Base::Alpha | Base::Luminance | Base::LuminanceAlpha | Base::Intensity) => c,
            (Env::Decal, Base::Rgba | Base::Index) => {
                let d = |tc: f32, x: f32, sc: f32| (ta * tc) * sc + (1.0 - ta) * x;
                [d(tr, r, sr), d(tg, g, sg), d(tb, b, sb), a]
            }
            (Env::Blend, Base::Luminance) => [mix(r, tr, cr), mix(g, tr, cg), mix(b, tr, cb), a],
            (Env::Blend, Base::LuminanceAlpha) => [mix(r, tr, cr), mix(g, tr, cg), mix(b, tr, cb), a * ta],
            (Env::Blend, Base::Intensity) => [mix(r, tr, cr), mix(g, tr, cg), mix(b, tr, cb), mix(a, tr, ca)],
            (Env::Blend, Base::Rgb) => [mix(r, tr, cr), mix(g, tg, cg), mix(b, tb, cb), a],
            (Env::Blend, Base::Rgba | Base::Index) => [mix(r, tr, cr), mix(g, tg, cg), mix(b, tb, cb), a * ta],
        }
    }
    let modes = [Env::Modulate, Env::Decal, Env::Blend, Env::Replace];
    let bases = [Base::Alpha, Base::Luminance, Base::LuminanceAlpha, Base::Intensity, Base::Rgb, Base::Rgba, Base::Index];
    // Channel-unit colors and texels with operation-order-sensitive values: 1/3-style binary
    // fractions, halves, exact integers, just under the top.
    let vals = [0.0f32, 0.5, 1.0, 0.25, 0.1, 0.33333334, 100.5, 254.996, 255.0, 31.0, 63.0, 200.25];
    let texels = [0.0f32, 1.0, 0.5, 0.25, 0.33333334, 0.99999994, 0.1];
    let scales = [[255.0f32; 4], [31.0, 63.0, 31.0, 0.0], [31.0, 63.0, 31.0, 255.0]];
    let mut checked = 0usize;
    for mode in modes {
        for base in bases {
            for scale in scales {
                for &cv in &vals[..6] {
                    for &tv in &texels {
                        for &ev in &texels[..4] {
                            let c = [cv, cv * 0.5, 255.0 - cv, cv.min(1.0)];
                            let t = [tv, 1.0 - tv, tv * 0.5, tv.max(0.25)];
                            let cc = [ev, ev * 0.5, 1.0 - ev, ev];
                            let got = env(mode, base, c, t, cc, scale);
                            let want = env_ref(mode, base, c, t, cc, scale);
                            assert_eq!(got.map(f32::to_bits), want.map(f32::to_bits), "{mode:?} {base:?} scale {scale:?} c {c:?} t {t:?} cc {cc:?}");
                            checked += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(checked > 2000, "lattice too weak: {checked}");
}

/// A stippled polygon outline runs one counter from 0 at each polygon, on from edge to edge:
/// two triangles of one glBegin each restart the pattern where two separate line loops would,
/// while the edges within one polygon carry the count across.
#[test]
fn polygon_mode_stipple_restarts_at_each_polygon() {
    let f32text = |v: f32| format!("{v:?}");
    let head = "gl glMatrixMode 0x1701
gl glLoadIdentity
gl glMatrixMode 0x1700
gl glEnable 0xb24
gl glLineStipple 1 0x1f1f
gl glPolygonMode 0x408 0x1b01
gl glClear 0x4000
gl glColor3f 1 0 0
";
    let verts = |tri: &[[f32; 3]]| -> String {
        tri.iter().map(|c| format!("gl glVertex2f {} {}
", f32text(c[0]), f32text(c[1]))).collect()
    };
    let t1: [[f32; 3]; 3] = [[-0.8, -0.7, 0.0], [0.75, -0.7, 0.0], [0.0, -0.1, 0.0]];
    let t2: [[f32; 3]; 3] = [[-0.8, 0.15, 0.0], [0.75, 0.15, 0.0], [0.0, 0.8, 0.0]];
    // the stipple lattice: patterns of different periods, each over the batched pair against
    // the separate loops — the restart must hold whatever the counter's period is
    for pattern in ["0x1f1f", "0xaaaa", "0x00ff"] {
        let head = head.replace("0x1f1f", pattern);
        let pair = gl_law_run(&format!("{head}gl glBegin 4
{}{}gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr", verts(&t1), verts(&t2)));
        // The oracle: each triangle as its own line loop, the stipple counter restarting with the
        // begin — as the polygon-mode pair must.
        let loops = gl_law_run(&format!("{head}gl glBegin 2
{}gl glEnd
gl glBegin 2
{}gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr", verts(&t1), verts(&t2)));
        assert_eq!(pair, loops, "stipple {pattern} restarts per polygon");
    }
}

/// GL_POLYGON_OFFSET_POINT offsets the corners alike, each corner the offset of the edge from
/// it — the same fan grouping as the outline edges.
#[test]
fn polygon_mode_point_offsets_follow_the_fan_triangles() {
    let f32text = |v: f32| format!("{v:?}");
    let v4 = |v: &[[f32; 4]], flags: Option<&[bool]>| -> String {
        let mut out = String::new();
        for (k, c) in v.iter().enumerate() {
            if let Some(f) = flags {
                out += &format!("gl glEdgeFlag {}
", if f[k] { 1 } else { 0 });
            }
            out += &format!("gl glVertex4f {} {} {} {}
", f32text(c[0]), f32text(c[1]), f32text(c[2]), f32text(c[3]));
        }
        out
    };
    let head = "gl glMatrixMode 0x1701
gl glLoadIdentity
gl glMatrixMode 0x1700
gl glEnable 0xb71
gl glDepthFunc 0x207
gl glEnable 0x2a01
gl glPolygonOffset 5 3
gl glPolygonMode 0x408 0x1b00
gl glClear 0x4100
gl glColor3f 1 0 0
";
    let v0 = [-0.7f32, -0.7, 0.0, 1.0];
    let v1 = [0.7, -0.5, 0.0, 1.0];
    let v2 = [0.5, 0.7, 0.8, 1.0];
    let v3 = [-0.6, 0.6, 0.3, 1.0];
    let quad = gl_law_run(&format!("{head}gl glBegin 7
{}gl glEnd
glread 0 0 16 16 0x1902 0x1405 1024
glerr", v4(&[v0, v1, v2, v3], None)));
    // Every corner of a triangle alone in point mode is offset by the triangle's own fan — so
    // the quad's corners are exactly the two fan triangles' corners together.
    let fan1 = format!("gl glBegin 4
{}gl glEnd
", v4(&[v0, v1, v2], Some(&[true, true, false])));
    let fan2 = format!("gl glBegin 4
{}gl glEnd
", v4(&[v0, v2, v3], Some(&[false, true, true])));
    let composite = gl_law_run(&format!("{head}{fan1}{fan2}glread 0 0 16 16 0x1902 0x1405 1024
glerr"));
    assert_eq!(quad, composite, "point fan offsets composite");
    // Decisive control: without offsets the corners sit at other depths.
    let plain_head = head.replace("gl glEnable 0x2a01
", "");
    let unoffset = gl_law_run(&format!("{plain_head}gl glBegin 7
{}gl glEnd
glread 0 0 16 16 0x1902 0x1405 1024
glerr", v4(&[v0, v1, v2, v3], None)));
    assert_ne!(quad, unoffset, "offsets invisible");
}

/// Wide and antialiased polygon outlines are drawn as a GL_LINE_LOOP of the cut polygon is:
/// the same frames come out of replaying the corners as a plain line loop under the same line
/// state, widths of 1.5 and 4 and the smooth hint each.
#[test]
fn polygon_mode_wide_and_smooth_edges_draw_as_a_line_loop() {
    let f32text = |v: f32| format!("{v:?}");
    let emit = |setup: &str, mode: u32, vertices: &[[f32; 4]]| {
        let mut body = String::from("gl glMatrixMode 0x1701
gl glLoadIdentity
gl glMatrixMode 0x1700
gl glClear 0x4000
");
        body += setup;
        body += &format!("gl glColor3f 1 0 0
gl glBegin {mode}");
        for v in vertices {
            body += &format!("
gl glVertex4f {} {} {} {}", f32text(v[0]), f32text(v[1]), f32text(v[2]), f32text(v[3]));
        }
        body += "
gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr";
        gl_law_run(&body)
    };
    let tri: Vec<[f32; 4]> = vec![[-0.7, -0.6, 0.0, 1.0], [0.7, -0.5, 0.0, 1.0], [0.1, 0.75, 0.0, 1.0]];
    // one corner past the left plane: the cut polygon's edges, wide or smooth alike
    let straddling: Vec<[f32; 4]> = vec![[-1.5, -0.6, 0.0, 1.0], [0.7, -0.5, 0.0, 1.0], [0.1, 0.75, 0.0, 1.0]];
    let mut checked = 0;
    for line_setup in ["gl glLineWidth 1.5
", "gl glLineWidth 4
", "gl glEnable 0xb20
", "gl glEnable 0xb20
gl glLineWidth 2.5
"] {
        for tri in [&tri, &straddling] {
            let cut = clip_homogeneous(tri);
            let poly_setup = format!("{line_setup}gl glPolygonMode 0x408 0x1b01
");
            let actual = emit(&poly_setup, 4, tri);
            let expected = emit(line_setup, 2, &cut);
            assert_eq!(actual, expected, "setup {line_setup:?} tri {tri:?}");
            checked += 1;
        }
    }
    assert_eq!(checked, 8);
}

/// With a corner at or behind the eye (clip w <= 0), face culling is decided by the facing of
/// the polygon AFTER it is cut to the view volume; otherwise by the facing of the uncut corners,
/// each position divided by its own w in float32 and the area summed in float64. The oracle is
/// written independently and checked over a lattice straddling the eye plane in both directions,
/// including decisive cases where the cut and uncut facings differ.
#[test]
fn perspective_culling_follows_the_cut_facing() {
    let area_of = |poly: &[[f32; 4]]| {
        let w: Vec<[f64; 2]> = poly.iter().map(|c| [f64::from(c[0] * (1.0 / c[3])), f64::from(c[1] * (1.0 / c[3]))]).collect();
        zip_eq(w.iter(), w.iter().cycle().skip(1).take(w.len())).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>()
    };
    // cull BACK with front face CCW: culled exactly when the deciding area is not positive.
    let culled = |tri: &[[f32; 4]]| {
        let behind = tri.iter().any(|c| c[3] <= 0.0);
        let deciding = if behind { clip_homogeneous(tri) } else { tri.to_vec() };
        !(area_of(&deciding) > 0.0)
    };
    let f32text = |v: f32| format!("{v:?}");
    let emit = |cull: bool, tri: &[[f32; 4]]| {
        let mut body = String::from("gl glClear 0x4000
gl glColor3f 1 0 0
");
        if cull {
            body += "gl glEnable 0xb44
gl glCullFace 0x405
gl glFrontFace 0x901
";
        }
        body += "gl glBegin 4";
        for v in tri {
            body += &format!("
gl glVertex4f {} {} {} {}", f32text(v[0]), f32text(v[1]), f32text(v[2]), f32text(v[3]));
        }
        body += "
gl glEnd
glread 0 0 16 16 0x1908 0x1401 1024
glerr";
        gl_law_run(&body)
    };
    let empty = emit(false, &[]);

    let mut state = 0x51c7_a91fu32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as f32 / 16_777_216.0
    };
    let ws = [-1.0f32, -0.5, 0.5, 1.0, 2.0];
    let mut triangles: Vec<Vec<[f32; 4]>> = Vec::new();
    for _ in 0..40 {
        let mut tri = Vec::new();
        for _ in 0..3 {
            let (x, y, z) = (next() * 3.0 - 1.5, next() * 3.0 - 1.5, next() * 3.0 - 1.5);
            let w = ws[(next() * 5.0) as usize % 5];
            tri.push([x, y, z, w]);
        }
        triangles.push(tri);
    }
    // Curated decisive cases: a corner behind the eye turns the cut polygon the other way than
    // the uncut corners, in both directions, plus exact-zero w and fully-in-front controls.
    triangles.extend([
        vec![[0.2, -0.8, 0.0, -0.5], [0.8, -0.8, 0.0, 1.0], [0.0, 0.8, 0.0, 1.0]],
        vec![[-0.2, -0.8, 0.0, -0.5], [-0.8, -0.8, 0.0, 1.0], [0.0, 0.8, 0.0, 1.0]],
        vec![[0.0, 0.8, 0.0, 1.0], [0.8, -0.8, 0.0, 1.0], [0.2, -0.8, 0.0, -0.5]],
        vec![[0.1, 0.1, 0.0, 0.0], [-0.8, -0.8, 0.0, 1.0], [0.8, -0.8, 0.0, 1.0]],
        vec![[-0.8, -0.8, 0.0, 1.0], [0.8, -0.8, 0.0, 1.0], [0.0, 0.8, 0.0, 1.0]],
        vec![[0.0, 0.8, 0.0, 1.0], [0.8, -0.8, 0.0, 1.0], [-0.8, -0.8, 0.0, 1.0]],
    ]);
    let (mut nculled, mut nkept, mut behind, mut flips) = (0, 0, 0, 0);
    for tri in &triangles {
        let has_behind = tri.iter().any(|c| c[3] <= 0.0);
        if has_behind {
            behind += 1;
            let post = area_of(&clip_homogeneous(tri)) > 0.0;
            let pre = area_of(tri) > 0.0;
            if post != pre && !clip_homogeneous(tri).is_empty() {
                flips += 1;
            }
        }
        let actual = emit(true, tri);
        let expected = if culled(tri) {
            nculled += 1;
            empty.clone()
        } else {
            nkept += 1;
            emit(false, tri)
        };
        assert_eq!(actual, expected, "triangle {tri:?}");
    }
    assert!(nculled >= 10 && nkept >= 10, "lattice too weak: culled {nculled} kept {nkept}");
    assert!(behind >= 10, "eye-straddling lattice too weak: {behind}");
    assert!(flips >= 3, "decisive facing flips too weak: {flips}");
}

/// A raster position set with w != 1 goes through the matrices in float32 like a vertex: valid
/// strictly inside its w's view volume (the boundary inclusive, w itself strictly positive),
/// then multiplied by 1/w with the depth mapped as a vertex's, all in the measured float32
/// operation order. The readback hex bits are compared against an independent oracle over a
/// lattice straddling the volume boundary in both directions, and images confirm that only a
/// valid position draws.
#[test]
fn perspective_raster_position_division_and_validity_are_exact() {
    let rb = 40960.0f32;
    let eps = 1.0f32 / 256.0;
    let scale = 8.0f32 - eps;
    let center = 8.0f32 + rb;
    let readback = |x: f32, y: f32, z: f32, w: f32| {
        let inv = 1.0f32 / w;
        let rx = (x * scale) * inv + center;
        let ry = (y * -scale) * inv + center;
        let z = (z * inv) * 0.5 + 0.5;
        [rx - rb, ((rb + 16.0) - ry) - eps, z, w]
    };
    let hexes = |v: [f32; 4]| v.map(|x| format!("{:08x}", x.to_bits())).join(" ");
    let valid = |v: [f32; 4]| v[3] > 0.0 && v[..3].iter().all(|x| (-v[3]..=v[3]).contains(x));
    let f32text = |v: f32| format!("{v:?}");
    let home = [0.25f32, -0.5, 0.5, 1.0];

    let mut positions: Vec<[f32; 4]> = Vec::new();
    let mut state = 0x77aa_3301u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as f32 / 16_777_216.0
    };
    let ws = [0.25f32, 0.5, 1.0, 2.0, -0.5, 0.0];
    for _ in 0..36 {
        let (x, y, z) = (next() * 3.0 - 1.5, next() * 3.0 - 1.5, next() * 3.0 - 1.5);
        positions.push([x, y, z, ws[(next() * 6.0) as usize % 6]]);
    }
    // The boundary inclusive: x or z exactly +/-w is valid; w of 0 is not, even with all-zero
    // coordinates; negative w never is.
    positions.extend([
        [0.5, 0.0, 0.0, 0.5], [-0.5, 0.0, 0.0, 0.5], [0.0, 0.5, 0.0, 0.5], [0.0, 0.0, 0.5, 0.5],
        [0.0, 0.0, -0.5, 0.5], [0.5000001, 0.0, 0.0, 0.5], [0.0, 0.0, 0.0, 0.0], [1.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, -1.0], [-0.5, 0.0, 0.0, -0.5], [2.0, 0.0, 0.0, 2.0], [1.5, 1.5, 1.5, 2.0],
    ]);
    let (mut nvalid, mut ninvalid) = (0, 0);
    for v in &positions {
        let ok = valid(*v);
        if ok { nvalid += 1; } else { ninvalid += 1; }
        let text = format!(
            "gl glRasterPos4f 0.25 -0.5 0.5 1
gl glRasterPos4f {} {} {} {}
glget f 0xb07 4
glget i 0xb08 1
glerr",
            f32text(v[0]), f32text(v[1]), f32text(v[2]), f32text(v[3])
        );
        let out = gl_law_run(&text);
        let want_pos = if ok { hexes(readback(v[0], v[1], v[2], v[3])) } else { hexes(readback(home[0], home[1], home[2], home[3])) };
        assert_eq!(&out[1..], [
            format!("get b07 = {want_pos}"),
            format!("get b08 = {}", i32::from(ok)),
            "glerr 0".to_string(),
        ], "pos {v:?}");
    }
    assert!(nvalid >= 10 && ninvalid >= 10, "lattice too weak: valid {nvalid} invalid {ninvalid}");

    // An image draws exactly at a valid divided position and not at all at an invalid one,
    // with the w != 1 division landing it where the same x/w, y/w with w of 1 does.
    for (v, draws) in [([1.0f32, -1.0, 0.0, 2.0], true), ([0.5, -0.5, 0.0, 0.5], true), ([2.5, 0.0, 0.0, 2.0], false), ([0.0, 0.0, 0.0, 0.0], false)] {
        let body = |pos: [f32; 4]| format!(
            "gl glRasterPos4f {} {} {} {}
gldraw 1 1 0x1908 0x1401 1 4
glread 0 0 16 16 0x1908 0x1401 1024
glerr",
            f32text(pos[0]), f32text(pos[1]), f32text(pos[2]), f32text(pos[3])
        );
        let actual = gl_law_run(&body(v));
        let expected = if draws { gl_law_run(&body([v[0] / v[3], v[1] / v[3], v[2] / v[3], 1.0])) } else { gl_law_run(&body([2.0, 0.0, 0.0, 1.0])) };
        assert_eq!(actual, expected, "image at {v:?}");
    }
}

/// Fog at a glVertex4f corner uses the eye-space z of the vertex — with its homogeneous w
/// through the modelview matrix — never z divided by w. A flat-shaded triangle is its provoking
/// corner's fogged color uniformly, so when every corner shares one exact eye z the whole
/// triangle is one color: the factor at |z| in float32, the channels mixed in float32, and one
/// 32nd added and truncated into 8-bit channels, all evaluated by an independent oracle. Every
/// lit pixel of the frame is compared against it over a mixed-w lattice inside and straddling
/// the volume, under identity and translated modelviews, in linear and exponential fog; the eye-z
/// arithmetic is exact in float64 so the oracle pins down bit-exact values, and a z/w-fogged
/// implementation separates because z/w differs from z wherever w isn't 1.
#[test]
fn perspective_fog_uses_eye_z_not_divided_z() {
    let f32text = |v: f32| format!("{v:?}");
    // independent oracle: the fog factor at eye z, linear and exp, then the fogged channels and
    // their 8-bit conversions with one 32nd added and truncated.
    let factor = |mode: u32, z: f64| {
        let c = z.abs() as f32;
        let (start, end, density) = (-0.5f32, 0.5f32, 1.0f32);
        let f = match mode {
            9729 => (end - c) / (end - start),
            2048 => (-(density * c)).exp(),
            _ => unreachable!(),
        };
        if f.is_nan() { 0.0 } else { f.clamp(0.0, 1.0) }
    };
    let fogged_bytes = |mode: u32, z: f64| {
        let f = factor(mode, z);
        let k = [0.25f32, 0.5, 0.75];
        (0..3).map(|ch| f * 1.0 + (1.0 - f) * k[ch]).map(|c: f32| (c * 255.0 + 1.0 / 32.0).floor() as u32).collect::<Vec<u32>>()
    };
    let emit = |mode: u32, tz: f64, tri: &[[f32; 4]]| {
        let mut body = format!("gl glDisable 0xbd0\ngl glEnable 0xb60\ngl glFogf 0xb65 {mode}\ngl glFogf 0xb63 -0.5\ngl glFogf 0xb64 0.5\nglfogv 0xb66 0.25 0.5 0.75 1\ngl glShadeModel 0x1d00\ngl glClear 0x4000\ngl glColor3f 1 1 1\n");
        if tz != 0.0 {
            body += &format!("gl glTranslatef 0 0 {}\n", f32text(tz as f32));
        }
        body += "gl glBegin 4";
        for v in tri {
            body += &format!("\ngl glVertex4f {} {} {} {}", f32text(v[0]), f32text(v[1]), f32text(v[2]), f32text(v[3]));
        }
        body += "\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr";
        gl_law_run(&body)
    };
    let mut state = 0x39f2_88b5u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as f32 / 16_777_216.0
    };
    let ws = [0.5f32, 1.0, 2.0];
    let sixteenth = |v: f32| (v * 16.0).round() / 16.0;
    let hexbyte = |b: u32| format!("{b:02x}");
    let (mut compared, mut transitional, mut mixed_w, mut total_lit, mut dark) = (0, 0, 0, 0, 0);
    for mode in [9729u32, 2048] {
        for tz in [0.0f64, 0.5] {
            for _ in 0..14 {
                // one exact eye z for every corner: z_i = Z - tz*w_i with Z, tz, w dyadic and
                // small, so each corner's eye z is exactly Z in float64 whatever the provoking
                // corner, while the clip z/w differ wherever w isn't 1.
                let big = next() < 0.5;
                let span = if big { 6.0 } else { 1.6 };
                let zval = sixteenth(next() * 1.6 - 0.8) as f64;
                let mut tri = Vec::new();
                for _ in 0..3 {
                    let (x, y) = (next() * span - span / 2.0, next() * span - span / 2.0);
                    let w = ws[(next() * 3.0) as usize % 3];
                    let z = (zval - tz * f64::from(w)) as f32;
                    tri.push([x, y, z, w]);
                }
                if tri.iter().any(|v| v[3] != 1.0) {
                    mixed_w += 1;
                }
                let want = fogged_bytes(mode, zval);
                if want.iter().any(|&b| b > 0 && b < 200) {
                    transitional += 1;
                }
                let out = emit(mode, tz, &tri);
                let hexline = out[1].strip_prefix("read ").unwrap();
                let want_hex = format!("{}{}{}", hexbyte(want[0]), hexbyte(want[1]), hexbyte(want[2]));
                let mut lit = 0;
                for px in hexline.as_bytes().chunks(8) {
                    let px = std::str::from_utf8(px).unwrap();
                    if px != "000000ff" {
                        lit += 1;
                        assert_eq!(&px[..6], want_hex, "mode {mode} tz {tz} z {zval} tri {tri:?}");
                    }
                }
                if lit == 0 {
                    dark += 1;
                }
                total_lit += lit;
                compared += 1;
            }
        }
    }
    assert!(compared >= 50, "lattice too weak: {compared}");
    assert!(total_lit >= 1500, "lit coverage too weak: {total_lit}");
    assert!(dark <= 20, "too many fully clipped or tiny triangles: {dark}");
    assert!(mixed_w >= 30, "mixed-w lattice too weak: {mixed_w}");
    assert!(transitional >= 20, "fog transition coverage too weak: {transitional}");

    // glVertex4f outside glBegin is ignored entirely, whatever its w.
    for w in [0.0f32, 0.5, 2.0] {
        let base = "gl glClear 0x4000\ngl glColor3f 1 0 0\n";
        let draw = "gl glBegin 4\ngl glVertex2f -0.5 -0.5\ngl glVertex2f 0.5 -0.5\ngl glVertex2f 0 0.5\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr";
        let ignored = gl_law_run(&format!("{base}gl glVertex4f 8 8 0 {}\n{draw}", f32text(w)));
        let clean = gl_law_run(&format!("{base}{draw}"));
        assert_eq!(ignored, clean, "outside-begin w {w}");
    }
}


/// Filled-triangle coverage follows the measured fixed-point edge walk exactly: vertices snap
/// to 1/256 pixel with ties to even; edge steps are float32 dx/dy rounded to 2^-22 pixel; the
/// first row is computed by the measured ceiling/rounding sequence; and each row takes centers
/// strictly right of the left edge and at or left of the right edge. The reference is written
/// independently in integer fixed point and checked over orientations, ties, slopes, hairlines,
/// degenerate triangles, and vertex permutations across the whole framebuffer.
#[test]
fn triangle_fixed_point_edge_walk_is_exact() {
    const FINE: i64 = 1 << 14;
    fn div_even(num: i128, den: i128) -> i128 {
        let q = num.div_euclid(den);
        let r = num.rem_euclid(den);
        match (2 * r).cmp(&den) {
            std::cmp::Ordering::Less => q,
            std::cmp::Ordering::Greater => q + 1,
            std::cmp::Ordering::Equal => q + (q & 1),
        }
    }
    #[derive(Clone, Copy)]
    struct Edge { lo: [i64; 2], hi: [i64; 2], step: i64, first: i64, start: i64 }
    let snap = |ndc: f32| {
        let scaled = f64::from(ndc) * 2047.0;
        let d = (scaled * 65536.0).round() / 65536.0;
        2048 + d.round_ties_even() as i64
    };
    let edge = |a: [i64; 2], b: [i64; 2]| {
        let (lo, hi) = match a[1].cmp(&b[1]) {
            std::cmp::Ordering::Less => (a, b),
            std::cmp::Ordering::Greater => (b, a),
            std::cmp::Ordering::Equal => return None,
        };
        let dx = lo[0] - hi[0];
        let dy = hi[1] - lo[1];
        let slope = dx as f32 / dy as f32;
        let step = (f64::from(slope) * f64::from(1u32 << 22)).round_ties_even() as i64;
        let first = (hi[1] - 129).div_euclid(256) * 256 + 128;
        let moved = i128::from(hi[1] - first) * i128::from(step);
        let fine = i128::from(hi[0] * FINE) - (-moved).div_euclid(256);
        let start = div_even(fine, i128::from(FINE)) as i64 * FINE;
        Some(Edge { lo, hi, step, first, start })
    };
    let pixels_ref = |v: [[i64; 2]; 3]| {
        let n = 3usize;
        let twice_area: i128 = (0..n).map(|k| i128::from(v[k][0]) * i128::from(v[(k + 1) % n][1]) - i128::from(v[(k + 1) % n][0]) * i128::from(v[k][1])).sum();
        let mut out = std::collections::BTreeSet::new();
        if twice_area == 0 { return out; }
        let top = (0..n).max_by_key(|k| (v[*k][1], std::cmp::Reverse(*k))).unwrap();
        let bottom = (0..n).min_by_key(|k| (v[*k][1], *k)).unwrap();
        let chain = |step: usize| {
            let mut edges = Vec::new();
            let mut k = top;
            while k != bottom {
                let next = (k + step) % n;
                if let Some(e) = edge(v[k], v[next]) { edges.push(e); }
                k = next;
            }
            edges
        };
        let (fwd, back) = (chain(1), chain(n - 1));
        let (left, right) = if twice_area > 0 { (fwd, back) } else { (back, fwd) };
        let mut y = (v[top][1] - 129).div_euclid(256) * 256 + 128;
        while y >= v[bottom][1] {
            let walk = |e: &Edge| (e.lo[1] <= y && y < e.hi[1]).then(|| e.start + ((e.first - y) / 256) * e.step);
            if let (Some(l), Some(r)) = (left.iter().find_map(walk), right.iter().find_map(walk)) {
                let row = (y - 128).div_euclid(256);
                if (0..16).contains(&row) {
                    for col in 0..16 {
                        let x = (col * 256 + 128) * FINE;
                        if l < x && x <= r { out.insert((col, row)); }
                    }
                }
            }
            y -= 256;
        }
        out
    };
    let ndc = |scaled: f64| (scaled / 2047.0) as f32;
    let base: Vec<[[f64; 2]; 3]> = vec![
        [[-1024.0, -1024.0], [1024.0, -1024.0], [0.0, 1024.0]],
        [[0.0, 1024.0], [1024.0, -1024.0], [-1024.0, -1024.0]],
        [[-1024.0, 1024.0], [1024.0, 1024.0], [0.0, -1024.0]],
        [[-1536.0, -768.5], [511.5, -256.0], [1024.0, 1536.0]],
        [[-2000.0, -2000.0], [2000.0, -1024.0], [-256.0, 2000.0]],
        [[-512.0, -512.0], [-511.5, -512.0], [-512.0, -511.5]],
        [[-1024.0, 0.0], [1024.0, 0.0], [0.0, 0.0]],
        [[0.0, -1024.0], [0.0, 1024.0], [0.0, 0.0]],
        [[-768.5, -768.5], [768.5, -768.5], [-768.5, 768.5]],
        [[-1000.0, -1000.0], [1000.0, -999.5], [-999.5, 1000.0]],
    ];
    for tri in base {
        let p: Vec<f32> = tri.iter().flatten().map(|v| ndc(*v)).collect();
        let verts: [[i64; 2]; 3] = std::array::from_fn(|i| [snap(p[2 * i]), snap(p[2 * i + 1])]);
        let covered = pixels_ref(verts);
        let body = format!(
            "gl glColor3f 1 0 0\ngl glBegin 4\ngl glVertex2f {} {}\ngl glVertex2f {} {}\ngl glVertex2f {} {}\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr",
            p[0], p[1], p[2], p[3], p[4], p[5]
        );
        let out = gl_law_run(&body);
        let hex = out[1].strip_prefix("read ").unwrap();
        let chunks: Vec<_> = hex.as_bytes().chunks(8).map(|c| std::str::from_utf8(c).unwrap()).collect();
        for i in 0..256 {
            let want = if covered.contains(&((i % 16) as i64, (i / 16) as i64)) { "ff0000ff" } else { "000000ff" };
            assert_eq!(chunks[i], want, "tri {tri:?} verts {verts:?} pixel {i}");
        }
    }
}

/// Axis-aligned rectangles follow the triangle rule's fixed-point boundary decisions: snap each
/// normalized coordinate to 1/256 pixel as GL.RASTER.TRIANGLE does, then take centers strictly
/// right of the left edge, at or left of the right edge, and from the lower edge up to but not
/// at the upper edge. The lattice includes exact pixel centers/edges, tie-to-even inputs,
/// inversion, degeneracy, and asymmetry; every framebuffer byte is checked.
#[test]
fn rectangle_triangle_scan_conversion_and_ties_are_exact() {
    let snap = |ndc: f32| {
        let scaled = f64::from(ndc) * 2047.0;
        let d = (scaled * 65536.0).round() / 65536.0;
        2048 + d.round_ties_even() as i64
    };
    let input = |scaled: f64| (scaled / 2047.0) as f32;
    let scaled = [-2048.0, -1536.0, -1025.5, -1024.0, -768.5, -256.0, 0.0, 511.5, 1024.0, 1536.0, 2048.0];
    let mut rectangles = vec![
        (-1024.0, -1024.0, 1024.0, 1024.0),
        (-2048.0, -2048.0, 2048.0, 2048.0),
        (1024.0, 1024.0, -1024.0, -1024.0),
        (-768.5, -256.0, 511.5, 1024.0),
        (-256.0, -768.5, 1024.0, 511.5),
        (0.0, 0.0, 0.0, 1024.0),
        (0.0, 0.0, 1024.0, 0.0),
    ];
    for &x in &scaled[..5] { rectangles.push((x, -768.5, 511.5, 1024.0)); }
    for &y in &scaled[5..] { rectangles.push((-768.5, y, 511.5, 1024.0)); }
    for r in rectangles {
        let [x0, y0, x1, y1] = [r.0, r.1, r.2, r.3].map(input);
        let (xa, xb) = (snap(x0), snap(x1));
        let (ya, yb) = (snap(y0), snap(y1));
        let (left, right) = (xa.min(xb), xa.max(xb));
        let (lower, upper) = (ya.min(yb), ya.max(yb));
        let out = gl_law_run(&format!("gl glColor3f 1 0 0\ngl glRectf {x0} {y0} {x1} {y1}\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr"));
        let hex = out[1].strip_prefix("read ").unwrap();
        let chunks: Vec<_> = hex.as_bytes().chunks(8).map(|c| std::str::from_utf8(c).unwrap()).collect();
        for i in 0..256 {
            let (x, y) = ((i % 16) as i64, (i / 16) as i64);
            let (cx, cy) = (x * 256 + 128, y * 256 + 128);
            let inside = left < cx && cx <= right && lower <= cy && cy < upper;
            let want = if inside { "ff0000ff" } else { "000000ff" };
            assert_eq!(chunks[i], want, "rect {r:?} pixel ({x},{y}) snapped {xa},{xb},{ya},{yb}");
        }
    }
}


/// The same rectangle scan rules track moved, reduced, enlarged, and negative-origin viewports:
/// each axis is scaled by half that viewport size less 1/256 about its center before snapping.
#[test]
fn rectangle_scan_conversion_tracks_viewports_exactly() {
    let snap = |ndc: f32, size: i64, origin: i64| {
        let scaled = f64::from(ndc) * (size * 128 - 1) as f64;
        let d = (scaled * 65536.0).round() / 65536.0;
        origin * 256 + size * 128 + d.round_ties_even() as i64
    };
    for vp in [[0i64, 0, 16, 16], [2, 3, 8, 8], [4, 1, 5, 11], [-2, -1, 10, 10], [1, 0, 15, 16]] {
        for r in [(-0.75f32, -0.5, 0.5, 0.75), (0.5, 0.75, -0.75, -0.5), (-1.0, -1.0, 1.0, 1.0), (-0.25, 0.125, 0.75, 0.5)] {
            let [x0, y0, x1, y1] = [r.0, r.1, r.2, r.3];
            let (xa, xb) = (snap(x0, vp[2], vp[0]), snap(x1, vp[2], vp[0]));
            let (ya, yb) = (snap(y0, vp[3], vp[1]), snap(y1, vp[3], vp[1]));
            let (left, right) = (xa.min(xb), xa.max(xb));
            let (lower, upper) = (ya.min(yb), ya.max(yb));
            let body = format!("gl glViewport {} {} {} {}\ngl glColor3f 1 0 0\ngl glRectf {x0} {y0} {x1} {y1}\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr", vp[0], vp[1], vp[2], vp[3]);
            let out = gl_law_run(&body);
            let hex = out[1].strip_prefix("read ").unwrap();
            let chunks: Vec<_> = hex.as_bytes().chunks(8).map(|c| std::str::from_utf8(c).unwrap()).collect();
            for i in 0..256 {
                let (x, y) = ((i % 16) as i64, (i / 16) as i64);
                let (cx, cy) = (x * 256 + 128, y * 256 + 128);
                let inside = left < cx && cx <= right && lower <= cy && cy < upper;
                assert_eq!(chunks[i], if inside { "ff0000ff" } else { "000000ff" }, "vp {vp:?} rect {r:?} pixel ({x},{y})");
            }
        }
    }
}

/// glRect is exactly the four-corner GL_QUADS sequence (x0,y0), (x1,y0), (x1,y1), (x0,y1)
/// at z=0. Across a finite lattice of normal, inverted, degenerate, fractional, and offscreen
/// rectangles, the complete 16x16 RGBA framebuffer and error stream are byte-identical to the
/// explicitly emitted quad.
#[test]
fn rectangles_are_exactly_their_quad_expansion() {
    for coords in [
        (-1.0, -1.0, 1.0, 1.0),
        (-0.75, -0.5, 0.25, 0.75),
        (0.8, 0.7, -0.6, -0.9),
        (-0.25, -0.25, -0.25, 0.5),
        (-2.0, -2.0, 2.0, 2.0),
        (0.1, -0.2, 0.9, 0.2),
    ] {
        let (x0, y0, x1, y1) = coords;
        let rect = gl_law_run(&format!(
            "gl glColor3f 1 0 0\ngl glRectf {x0} {y0} {x1} {y1}\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr"
        ));
        let quad = gl_law_run(&format!(
            "gl glColor3f 1 0 0\ngl glBegin 7\ngl glVertex2f {x0} {y0}\ngl glVertex2f {x1} {y0}\ngl glVertex2f {x1} {y1}\ngl glVertex2f {x0} {y1}\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr"
        ));
        assert_eq!(rect, quad, "rect {coords:?}");
        assert_eq!(rect.last().unwrap(), "glerr 0");
    }
    let full = gl_law_run("gl glColor3f 1 0 0\ngl glRectf -1 -1 1 1\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr");
    assert!(full[1].contains("ff0000ff"));
}



/// The GL 1.1 variant-form grammar is finite: seven families, their allowed arities, eight
/// type suffixes, and optional vector `v`. Enumerate that Cartesian product independently and
/// compare both parsing and routing, including invalid counts/types and the native forms that
/// must not be routed.
#[test]
fn variant_form_parse_and_route_table_is_exhaustive() {
    use kikizake::model::opengl::forms::{self, Family};
    use kikizake::model::opengl::e::{BYTE, UNSIGNED_BYTE, SHORT, UNSIGNED_SHORT, INT, UNSIGNED_INT, FLOAT};
    use kikizake::model::opengl::array::DOUBLE;
    let types = [
        ("b", BYTE), ("ub", UNSIGNED_BYTE), ("s", SHORT), ("us", UNSIGNED_SHORT),
        ("i", INT), ("ui", UNSIGNED_INT), ("f", FLOAT), ("d", DOUBLE), ("x", 0),
    ];
    let families = [
        ("glColor", Family::Color, vec![3usize, 4]),
        ("glNormal", Family::Normal, vec![3]),
        ("glTexCoord", Family::TexCoord, vec![1, 2, 3, 4]),
        ("glVertex", Family::Vertex, vec![2, 3, 4]),
        ("glRasterPos", Family::RasterPos, vec![2, 3, 4]),
    ];
    let signed = |ty: u32| matches!(ty, SHORT | INT | FLOAT | DOUBLE);
    for (prefix, family, valid_counts) in families {
        for n in 0..=5 {
            for (ts, ty) in types {
                for vector in [false, true] {
                    let name = format!("{prefix}{n}{ts}{}", if vector { "v" } else { "" });
                    let type_ok = match family {
                        Family::Color => ty != 0,
                        Family::Normal => signed(ty) || ty == BYTE,
                        _ => signed(ty),
                    };
                    let expect = valid_counts.contains(&n) && type_ok;
                    let got = forms::parse(&name);
                    assert_eq!(got.is_some(), expect, "parse {name}");
                    if expect {
                        let f = got.unwrap();
                        assert_eq!((f.family, f.n, f.ty, f.vector), (family, n, ty, vector), "fields {name}");
                    }
                }
            }
        }
    }
    for (prefix, family) in [("glIndex", Family::Index), ("glRect", Family::Rect)] {
        for (ts, ty) in types {
            for vector in [false, true] {
                let name = format!("{prefix}{ts}{}", if vector { "v" } else { "" });
                let expect = if family == Family::Index { signed(ty) || ty == UNSIGNED_BYTE } else { signed(ty) };
                let got = forms::parse(&name);
                assert_eq!(got.is_some(), expect, "parse {name}");
                if expect {
                    let f = got.unwrap();
                    assert_eq!((f.family, f.n, f.ty, f.vector), (family, if family == Family::Index { 1 } else { 4 }, ty, vector), "fields {name}");
                }
            }
        }
    }
    let native = [
        "glRasterPos4f", "glIndexf", "glRectf", "glColor4ub", "glColor3ub", "glColor3f", "glColor4f",
        "glVertex2f", "glVertex3f", "glVertex4f", "glVertex2i", "glVertex3i", "glNormal3f",
        "glTexCoord1f", "glTexCoord2f", "glTexCoord3f", "glTexCoord4f", "glRasterPos2i", "glRasterPos2f", "glIndexi",
    ];
    for name in native {
        assert!(forms::parse(name).is_some(), "native parse {name}");
        assert!(!forms::routed(name), "native routed {name}");
    }
    assert!(forms::routed("glColor3s"));
    assert!(!forms::routed("glColor3sv"));
    assert!(!forms::routed("glColor9f"));
    assert!(!forms::routed("glVertex2ub"));
}


/// Scalar and vector color, normal, texture-coordinate and index forms are behaviorally equal
/// to the independently computed float call. The integer color and normal mappings use the
/// measured reciprocal multiplication; all positional state values are merely rounded to f32.
#[test]
fn variant_state_form_dispatch_matches_independent_float_forms() {
    fn input_values(ts: &str) -> [f64; 4] {
        match ts {
            "b" => [-128.0, 0.0, 1.0, 127.0],
            "ub" => [0.0, 1.0, 128.0, 255.0],
            "s" => [-32768.0, 0.0, 1.0, 32767.0],
            "us" => [0.0, 1.0, 32768.0, 65535.0],
            "i" => [-2147483648.0, 0.0, 1.0, 2147483647.0],
            "ui" => [0.0, 1.0, 2147483648.0, 4294967295.0],
            _ => [-1.25, 0.0, 0.5, 1.75],
        }
    }
    let normalized = |ts: &str, v: f64| -> f32 {
        match ts {
            "ub" => (v / 255.0) as f32,
            "b" => ((2.0 * v + 1.0) / 255.0) as f32,
            "us" => (v / 65535.0) as f32,
            "s" => ((2.0 * v + 1.0) / 65535.0) as f32,
            "ui" => (v / 4_294_967_295.0) as f32,
            "i" => ((2.0 * v + 1.0) / 4_294_967_295.0) as f32,
            _ => v as f32,
        }
    };
    let color_component = |ts: &str, v: f64| -> f32 {
        let short = (1.0f64 / 65535.0) as f32;
        let int_scale = f32::from_bits(0x2f80_0004);
        match ts {
            "s" => ((2.0 * v + 1.0) as f32) * short,
            "us" => (v as f32) * short,
            "i" => ((2.0 * v + 1.0) as f32) * int_scale,
            "ui" => (v as f32) * int_scale,
            _ => normalized(ts, v),
        }
    };
    let normal_component = |ts: &str, v: f64| -> f32 {
        if ts == "i" { ((2.0 * v + 1.0) as f32) * f32::from_bits(0x2f80_0004) } else { normalized(ts, v) }
    };
    let ff = |v: f32| format!("{v:?}");
    let fi = |ts: &str, v: f64| if matches!(ts, "f" | "d") { format!("{v:?}") } else { format!("{}", v as i64) };
    for ts in ["b", "ub", "s", "us", "i", "ui", "f", "d"] {
        for n in [3usize, 4] {
            let name = format!("glColor{n}{ts}");
            let v = input_values(ts);
            let args: Vec<String> = (0..n).map(|k| fi(ts, v[k])).collect();
            let c: Vec<f32> = (0..3).map(|k| color_component(ts, v[k])).collect();
            let a = if n == 4 { color_component(ts, v[3]) } else { 1.0 };
            let canonical = format!("gl glColor4f {} {} {} {}\n", ff(c[0]), ff(c[1]), ff(c[2]), ff(a));
            let query = "glget f 0xb00 4\nglget i 0xb00 4\nglerr";
            let want = gl_lines(&format!("{canonical}{query}"));
            let scalar = format!("gl {name} {}\n", args.join(" "));
            assert_eq!(gl_lines(&format!("{scalar}{query}")), want, "scalar {name}");
            let vector = format!("glp {name}v - {ts} {}\n", args.join(" "));
            assert_eq!(gl_lines(&format!("{vector}{query}")), want, "vector {name}v");
        }
        if matches!(ts, "b" | "s" | "i" | "f" | "d") {
            let name = format!("glNormal3{ts}");
            let v = input_values(ts);
            let args: Vec<String> = (0..3).map(|k| fi(ts, v[k])).collect();
            let c: Vec<f32> = (0..3).map(|k| normal_component(ts, v[k])).collect();
            let canonical = format!("gl glNormal3f {} {} {}\n", ff(c[0]), ff(c[1]), ff(c[2]));
            let query = "glget f 0xb02 3\nglerr";
            let want = gl_lines(&format!("{canonical}{query}"));
            assert_eq!(gl_lines(&format!("gl {name} {}\n{query}", args.join(" "))), want, "scalar {name}");
            assert_eq!(gl_lines(&format!("glp {name}v - {ts} {}\n{query}", args.join(" "))), want, "vector {name}v");
        }
        if matches!(ts, "s" | "i" | "f" | "d") {
            for n in 1..=4 {
                let name = format!("glTexCoord{n}{ts}");
                let v = input_values(ts);
                let args: Vec<String> = (0..n).map(|k| fi(ts, v[k])).collect();
                let canonical = format!("gl glTexCoord{n}f {}\n", (0..n).map(|k| ff(v[k] as f32)).collect::<Vec<_>>().join(" "));
                let query = "glget f 0xb03 4\nglerr";
                let want = gl_lines(&format!("{canonical}{query}"));
                assert_eq!(gl_lines(&format!("gl {name} {}\n{query}", args.join(" "))), want, "scalar {name}");
                assert_eq!(gl_lines(&format!("glp {name}v - {ts} {}\n{query}", args.join(" "))), want, "vector {name}v");
            }
        }
        if matches!(ts, "ub" | "s" | "i" | "f" | "d") {
            let name = format!("glIndex{ts}");
            let v = input_values(ts)[0];
            let arg = fi(ts, v);
            let canonical = format!("gl glIndexf {}\n", ff(v as f32));
            let query = "glget f 0xb01 1\nglerr";
            let want = gl_lines(&format!("{canonical}{query}"));
            assert_eq!(gl_lines(&format!("gl {name} {arg}\n{query}")), want, "scalar {name}");
            assert_eq!(gl_lines(&format!("glp {name}v - {ts} {arg}\n{query}")), want, "vector {name}v");
        }
    }
}


/// Vertex, raster-position and rectangle variants narrow every value independently to f32;
/// vertex and rectangle forms then draw exactly the same primitive as their native float form,
/// while raster positions read back the same quantized position, depth, w and validity. Scalar
/// and pointer notation are both checked over the complete finite family of valid types/arities.
#[test]
fn variant_positional_form_dispatch_matches_independent_float_forms() {
    let positional = |ts: &str| if matches!(ts, "f" | "d") { [2.25f64, 4.5, 0.0, 1.0] } else { [2.0, 4.0, 0.0, 1.0] };
    let ff = |v: f32| format!("{v:?}");
    let fi = |ts: &str, v: f64| if matches!(ts, "f" | "d") { format!("{v:?}") } else { format!("{}", v as i64) };
    for ts in ["s", "i", "f", "d"] {
        let v = positional(ts);
        for n in 2..=4 {
            let name = format!("glVertex{n}{ts}");
            let args: Vec<String> = (0..n).map(|k| fi(ts, v[k])).collect();
            let canonical = format!("gl glVertex{n}f {}\n", (0..n).map(|k| ff(v[k] as f32)).collect::<Vec<_>>().join(" "));
            let body = |call: String| format!("gl glColor3f 1 0 0\ngl glBegin 0\n{call}gl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr");
            let want = gl_lines(&body(canonical));
            assert_eq!(gl_lines(&body(format!("gl {name} {}\n", args.join(" ")))), want, "scalar {name}");
            assert_eq!(gl_lines(&body(format!("glp {name}v - {ts} {}\n", args.join(" ")))), want, "vector {name}v");

            let name = format!("glRasterPos{n}{ts}");
            let z = if n > 2 { v[2] } else { 0.0 };
            let w = if n > 3 { v[3] } else { 1.0 };
            let canonical = format!("gl glRasterPos4f {} {} {} {}\n", ff(v[0] as f32), ff(v[1] as f32), ff(z as f32), ff(w as f32));
            let query = "glget f 0xb07 4\nglget i 0xb08 1\nglerr";
            let want = gl_lines(&format!("{canonical}{query}"));
            assert_eq!(gl_lines(&format!("gl {name} {}\n{query}", args.join(" "))), want, "scalar {name}");
            assert_eq!(gl_lines(&format!("glp {name}v - {ts} {}\n{query}", args.join(" "))), want, "vector {name}v");
        }

        let name = format!("glRect{ts}");
        let r = if matches!(ts, "f" | "d") { [2.25f64, 3.5, 5.75, 6.25] } else { [2.0, 3.0, 5.0, 6.0] };
        let args: Vec<String> = r.map(|x| fi(ts, x)).to_vec();
        let canonical = format!("gl glRectf {}\n", r.map(|x| ff(x as f32)).join(" "));
        let body = |call: String| format!("gl glColor3f 1 0 0\n{call}glread 0 0 16 16 0x1908 0x1401 1024\nglerr");
        let want = gl_lines(&body(canonical));
        assert_eq!(gl_lines(&body(format!("gl {name} {}\n", args.join(" ")))), want, "scalar {name}");
        assert_eq!(gl_lines(&body(format!("glp {name}v - {ts} {}\n", args.join(" ")))), want, "vector {name}v");
    }
}


/// Double matrix-entry points and integer fog forms are exactly their float forms after the
/// measured narrowing. Matrix bytes are compared after load and multiply; fog density, mode
/// and color are compared through their queries, including the special integer color mapping
/// held to [0, 1].
#[test]
fn variant_matrix_and_fog_forms_match_independent_float_forms() {
    let ff = |v: f32| format!("{v:?}");
    let query = "glget f 0xba6 16\nglerr";
    for (double, single, args) in [
        ("glRotated", "glRotatef", vec![30.125f64, 1.0, -2.0, 3.5]),
        ("glScaled", "glScalef", vec![1.25f64, -2.5, 3.75]),
        ("glTranslated", "glTranslatef", vec![1.25f64, -2.5, 3.75]),
    ] {
        let canon = format!("gl {} {}\n", single, args.iter().map(|v| ff(*v as f32)).collect::<Vec<_>>().join(" "));
        let want = gl_lines(&format!("{canon}{query}"));
        let got = gl_lines(&format!("gl {} {}\n{query}", double, args.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(" ")));
        assert_eq!(got, want, "{double}");
    }

    let m: [f64; 16] = [1.25, -0.5, 0.75, 2.0, 3.5, -4.25, 5.75, -6.0, 0.125, 0.25, 0.5, 1.0, -1.5, 2.5, -3.75, 4.75];
    let mf = m.map(|v| ff(v as f32)).join(" ");
    let md = m.map(|v| format!("{v:?}")).join(" ");
    for (double, single) in [("glLoadMatrixd", "load"), ("glMultMatrixd", "mult")] {
        let want = gl_lines(&format!("glmat {single} {mf}\n{query}"));
        let got = gl_lines(&format!("glp {double} - d {md}\n{query}"));
        assert_eq!(got, want, "{double}");
    }

    for (pname, value) in [("0xb62", 2), ("0xb63", -3), ("0xb64", 4)] {
        let want = gl_lines(&format!("gl glFogf {pname} {}\nglget f {pname} 1\nglerr", ff(value as f32)));
        let got = gl_lines(&format!("gl glFogi {pname} {value}\nglget f {pname} 1\nglerr"));
        assert_eq!(got, want, "glFogi {pname}");
        let wantv = gl_lines(&format!("glfogv {pname} {}\nglget f {pname} 1\nglerr", ff(value as f32)));
        let gotv = gl_lines(&format!("glp glFogiv i {pname} i {value}\nglget f {pname} 1\nglerr"));
        assert_eq!(gotv, wantv, "glFogiv {pname}");
    }
    for mode in [0x2600u32, 0x2601, 0x2602] {
        let want = gl_lines(&format!("gl glFogi 0xb65 {mode}\nglget i 0xb65 1\nglerr"));
        let got = gl_lines(&format!("glp glFogiv i 0xb65 i {mode}\nglget i 0xb65 1\nglerr"));
        assert_eq!(got, want, "glFogiv mode {mode}");
    }

    let ivals = [i32::MIN as f64, 0.0, 1.0, i32::MAX as f64];
    let scale = f32::from_bits(0x2f80_0004);
    let fc: Vec<f32> = ivals.map(|v| (((2.0 * v + 1.0) as f32) * scale).clamp(0.0, 1.0)).to_vec();
    let canonical = format!("glfogv 0xb66 {}\nglget f 0xb66 4\nglerr", fc.iter().map(|v| ff(*v)).collect::<Vec<_>>().join(" "));
    let want = gl_lines(&canonical);
    let ints = ivals.map(|v| format!("{}", v as i64)).join(" ");
    let got = gl_lines(&format!("glp glFogiv i 0xb66 i {ints}\nglget f 0xb66 4\nglerr"));
    assert_eq!(got, want, "glFogiv color");
}



/// Raster positions take the measured float32 matrix path; valid unzoomed images start at the
/// window position rounded halves upward, invalid positions draw nothing, and a bitmap uses the
/// color captured when the position was set. Matrix products and the raster readback transform
/// are evaluated independently in their measured operation order.
#[test]
fn raster_position_matrix_image_and_capture_rules_are_exact() {
    let mat_mul = |a: [f32; 16], b: [f32; 16]| {
        let mut r = [0.0f32; 16];
        for c in 0..4 {
            for row in 0..4 {
                let p = |k: usize| a[k * 4 + row] * b[c * 4 + k];
                r[c * 4 + row] = p(0) + p(1) + p(2) + p(3);
            }
        }
        r
    };
    let apply = |m: [f32; 16], v: [f32; 4]| {
        std::array::from_fn(|row| ((m[12 + row] * v[3] + m[row] * v[0]) + m[4 + row] * v[1]) + m[8 + row] * v[2])
    };
    let rb = 40960.0f32;
    let eps = 1.0f32 / 256.0;
    let scale = 8.0f32 - eps;
    let center = 8.0f32 + rb;
    let readback = |clip: [f32; 4]| {
        let inv = 1.0f32 / clip[3];
        let rx = (clip[0] * scale) * inv + center;
        let ry = (clip[1] * -scale) * inv + center;
        let z = (clip[2] * inv) * 0.5 + 0.5;
        [rx - rb, ((rb + 16.0) - ry) - eps, z, clip[3]]
    };
    let hexes = |v: [f32; 4]| v.map(|x| format!("{:08x}", x.to_bits())).join(" ");
    let nums = |m: [f32; 16]| m.map(|v| v.to_string()).join(" ");
    let ident = [1.0,0.0,0.0,0.0, 0.0,1.0,0.0,0.0, 0.0,0.0,1.0,0.0, 0.0,0.0,0.0,1.0];
    let scale_proj = [0.5,0.0,0.0,0.0, 0.0,0.25,0.0,0.0, 0.0,0.0,1.0,0.0, 0.0,0.0,0.0,1.0];
    let translate = [1.0,0.0,0.0,0.0, 0.0,1.0,0.0,0.0, 0.0,0.0,1.0,0.0, 0.25,-0.5,0.0,1.0];
    let persp = [1.0,0.0,0.0,0.0, 0.0,1.0,0.0,0.0, 0.0,0.0,-1.0,-1.0, 0.0,0.0,-0.5,0.0];
    for (proj, model, v) in [
        (scale_proj, translate, [0.5f32, 0.5, 0.25, 1.0]),
        (persp, ident, [0.5, -0.25, -2.0, 1.0]),
    ] {
        let clip = apply(mat_mul(proj, model), v);
        let text = format!(
            "gl glMatrixMode 0x1701\nglmat load {}\ngl glMatrixMode 0x1700\nglmat load {}\ngl glRasterPos4f {} {} {} {}\nglget f 0xb07 4\nglget i 0xb08 1\nglerr",
            nums(proj), nums(model), v[0], v[1], v[2], v[3]
        );
        let out = gl_law_run(&text);
        let valid = clip[3] > 0.0 && clip[..3].iter().all(|x| (-clip[3]..=clip[3]).contains(x));
        assert_eq!(&out[1..], [
            format!("get b07 = {}", hexes(readback(clip))),
            format!("get b08 = {}", i32::from(valid)),
            "glerr 0".to_string(),
        ], "clip {clip:?}");
    }
    let chunks = |hex: &str| hex.as_bytes().chunks(8).map(|c| std::str::from_utf8(c).unwrap().to_string()).collect::<Vec<String>>();
    let boundary_x = -0.9375f32;
    for x in [-1.0f32, f32::from_bits(boundary_x.to_bits() + 1), boundary_x, -0.75, 0.9375] {
        let rx = ((f64::from(x) + 1.0) * 8.0) as f32;
        let out = gl_law_run(&format!("gl glRasterPos2f {x} -0.9375
gldraw 1 1 0x1908 0x1401 1 4
glread 0 0 16 16 0x1908 0x1401 1024
glerr"));
        let px = chunks(out[1].strip_prefix("read ").unwrap());
        let lit: Vec<_> = px.iter().enumerate().filter(|(_, c)| c.as_str() != "000000ff").map(|(i, _)| i).collect();
        let expect_x = (f64::from(rx) + 0.5).floor() as i64;
        let expect = if (0..16).contains(&expect_x) { vec![16 + expect_x as usize] } else { vec![] };
        assert_eq!(lit, expect, "x {x} rx {rx}");
    }
    let out = gl_law_run("gl glRasterPos2f 2 0\ngldraw 1 1 0x1908 0x1401 1 4\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr");
    assert!(chunks(out[1].strip_prefix("read ").unwrap()).into_iter().all(|c| c == "000000ff"));
    let out = gl_law_run("gl glColor4ub 255 0 0 255\ngl glRasterPos2f -1 -1\ngl glColor4ub 0 255 0 255\nglp glBitmap iiffff 1 1 0 0 0 0 ub 128\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr");
    let px = chunks(out[1].strip_prefix("read ").unwrap());
    assert_eq!(px[0], "ff0000ff");
    assert!(px[1..].iter().all(|c| *c == "000000ff"));
}

/// Raster-position readback is the rasterizer's biased window coordinate with the bias removed,
/// y turned back upward less 1/256, the float32 depth-range mapping, and clip w. Evaluate the
/// measured float32 operation order independently on a boundary/fractional lattice, and verify
/// that an invalid position leaves the last position untouched while clearing validity.
#[test]
fn raster_position_readback_quantization_and_validity_are_exact() {
    let rb = 40960.0f32;
    let eps = 1.0f32 / 256.0;
    let scale = 8.0f32 - eps;
    let center = 8.0f32 + rb;
    let readback = |x: f32, y: f32, z: f32, w: f32| {
        let inv = 1.0f32 / w;
        let rx = (x * scale) * inv + center;
        let ry = (y * -scale) * inv + center;
        let z = z * ((1.0f32 - 0.0) / 2.0) + ((0.0f32 + 1.0) / 2.0);
        [rx - rb, ((rb + 16.0) - ry) - eps, z, w]
    };
    let hexes = |v: [f32; 4]| v.map(|x| format!("{:08x}", x.to_bits())).join(" ");
    for x in [-1.0f32, -0.5, -0.25, 0.0, 0.25, 0.5, 1.0] {
        for y in [-1.0f32, -0.5, 0.0, 0.5, 1.0] {
            for z in [-1.0f32, 0.0, 0.5, 1.0] {
                let out = gl_law_run(&format!("gl glRasterPos4f {x:?} {y:?} {z:?} 1\nglget f 0xb07 4\nglget i 0xb08 1\nglerr"));
                assert_eq!(&out[1..], [
                    format!("get b07 = {}", hexes(readback(x, y, z, 1.0))),
                    "get b08 = 1".to_string(),
                    "glerr 0".to_string(),
                ], "pos {x} {y} {z}");
            }
        }
    }
    let home = readback(0.25, -0.5, 0.5, 1.0);
    for bad in [[2.0f32, 0.0, 0.0, 1.0], [-2.0, 0.0, 0.0, 1.0], [0.0, 2.0, 0.0, 1.0], [0.0, 0.0, 2.0, 1.0], [0.0, 0.0, -2.0, 1.0], [0.0, 0.0, 0.0, -1.0]] {
        let out = gl_law_run(&format!(
            "gl glRasterPos4f 0.25 -0.5 0.5 1\ngl glRasterPos4f {:?} {:?} {:?} {:?}\nglget f 0xb07 4\nglget i 0xb08 1\nglerr",
            bad[0], bad[1], bad[2], bad[3]
        ));
        assert_eq!(&out[1..], [
            format!("get b07 = {}", hexes(home)),
            "get b08 = 0".to_string(),
            "glerr 0".to_string(),
        ], "bad {bad:?}");
    }
}

/// The window transform maps normalized device coordinates through the viewport by
/// (x+1)*w/2+x0, (y+1)*h/2+y0, while depth is evaluated in float32 as
/// z*(f-n)/2+(n+f)/2 and then widened. A finite lattice of coordinates, viewports and depth
/// ranges is compared against independent f64/f32 arithmetic.
#[test]
fn window_transform_viewport_and_depth_arithmetic_are_exact() {
    use kikizake::model::opengl::{Ctx, Obj, Pfd};
    for viewport in [[0i64, 0, 16, 16], [2, 3, 9, 5], [-4, 7, 21, 3]] {
        for depth in [[0.0f32, 1.0], [0.25, 0.75], [-1.0, 2.0]] {
            let mut ctx = Ctx::new(Pfd { flags: 0, ty: 0, color: 32, rgba: [(8, 16), (8, 8), (8, 0), (8, 24)], accum: 0, accum_rgba: [0; 4], depth: 32, stencil: 8 }, 32);
            ctx.viewport = viewport;
            ctx.depth_range = depth;
            for xyz in [[-1.0, -1.0, -1.0], [0.0, 0.0, 0.0], [0.25, -0.5, 0.75], [1.0, 1.0, 1.0]] {
                let got = ctx.window(Obj::at(xyz)).unwrap();
                let [vx, vy, vw, vh] = viewport.map(|v| v as f64);
                let wantx = (xyz[0] + 1.0) * vw / 2.0 + vx;
                let wanty = (xyz[1] + 1.0) * vh / 2.0 + vy;
                let (n, f) = (depth[0], depth[1]);
                let wantz = f64::from(xyz[2] as f32 * ((f - n) / 2.0) as f32 + ((n + f) / 2.0) as f32);
                assert_eq!(got, [wantx, wanty, wantz], "{viewport:?} {depth:?} {xyz:?}");
            }
        }
    }
}

/// every comparison enum is recorded by alpha, depth and stencil functions; values outside
/// GL_NEVER..GL_ALWAYS are invalid and preserve the previous value.
#[test]
fn comparison_function_tables_are_exhaustive() {
    for (name, query) in [("glAlphaFunc", 0xbc1u32), ("glDepthFunc", 0xb74), ("glStencilFunc", 0xb92)] {
        for f in 0x200..=0x207u32 {
            let extra = if name == "glStencilFunc" { " 0 255" } else if name == "glAlphaFunc" { " 0.5" } else { "" };
            let out = gl_law_run(&format!("gl {name} {f:#x}{extra}\nglget i {query:#x} 1\nglerr"));
            assert_eq!(&out[1..], [format!("get {query:x} = {f}"), "glerr 0".to_string()], "{name} {f:#x}");
        }
        for bad in [0x1ffu32, 0x208] {
            let extra = if name == "glStencilFunc" { " 0 255" } else if name == "glAlphaFunc" { " 0.5" } else { "" };
            let out = gl_law_run(&format!("gl {name} 0x207{extra}\ngl {name} {bad:#x}{extra}\nglget i {query:#x} 1\nglerr"));
            assert_eq!(&out[1..], [format!("get {query:x} = 519"), "glerr 500".to_string()], "{name} bad {bad:#x}");
        }
    }
}

/// the source and destination blend-factor tables are exact, including the asymmetric
/// color-factor and SRC_ALPHA_SATURATE rules; invalid pairs preserve both factors.
#[test]
fn blend_function_tables_are_exhaustive() {
    let valid_src = [0u32, 1, 0x302, 0x303, 0x304, 0x305, 0x306, 0x307, 0x308];
    let valid_dst = [0u32, 1, 0x302, 0x303, 0x304, 0x305];
    for &s in &valid_src {
        for &d in &valid_dst {
            let out = gl_law_run(&format!("gl glBlendFunc {s:#x} {d:#x}\nglget i 0xbe1 1\nglget i 0xbe0 1\nglerr"));
            assert_eq!(&out[1..], [format!("get be1 = {s}"), format!("get be0 = {d}"), "glerr 0".to_string()], "{s:#x}/{d:#x}");
        }
    }
    for (s, d) in [(0x300u32, 0u32), (0x301, 0), (0, 0x306), (0, 0x307), (0, 0x308), (2, 0), (0xffff, 0), (0, 0xffff)] {
        let out = gl_law_run(&format!("gl glBlendFunc 1 0\ngl glBlendFunc {s:#x} {d:#x}\nglget i 0xbe1 1\nglget i 0xbe0 1\nglerr"));
        assert_eq!(&out[1..], ["get be1 = 1", "get be0 = 0", "glerr 500"], "bad {s:#x}/{d:#x}");
    }
}

/// mode-selection enumerations are exact: logic operations, shade models, face selectors,
/// polygon modes and hint target/mode pairs are recorded only inside their tables.
#[test]
fn mode_and_operation_state_tables_are_exhaustive() {
    for op in 0x1500..=0x150fu32 {
        let out = gl_law_run(&format!("gl glLogicOp {op:#x}\nglget i 0xbf0 1\nglerr"));
        assert_eq!(&out[1..], [format!("get bf0 = {op}"), "glerr 0".to_string()], "logic {op:#x}");
    }
    for bad in [0x14ffu32, 0x1510] {
        let out = gl_law_run(&format!("gl glLogicOp {bad:#x}\nglget i 0xbf0 1\nglerr"));
        assert_eq!(&out[1..], ["get bf0 = 5379", "glerr 500"], "bad logic {bad:#x}");
    }
    for mode in [0x1d00u32, 0x1d01] {
        let out = gl_law_run(&format!("gl glShadeModel {mode:#x}\nglget i 0xb54 1\nglerr"));
        assert_eq!(&out[1..], [format!("get b54 = {mode}"), "glerr 0".to_string()], "shade {mode:#x}");
    }
    let out = gl_law_run("gl glShadeModel 0x1d02\nglget i 0xb54 1\nglerr");
    assert_eq!(&out[1..], ["get b54 = 7425", "glerr 500"]);
    for face in [0x404u32, 0x405, 0x408] {
        let out = gl_law_run(&format!("gl glCullFace {face:#x}\nglget i 0xb45 1\nglerr"));
        assert_eq!(&out[1..], [format!("get b45 = {face}"), "glerr 0".to_string()], "cull {face:#x}");
    }
    for orientation in [0x900u32, 0x901] {
        let out = gl_law_run(&format!("gl glFrontFace {orientation:#x}\nglget i 0xb46 1\nglerr"));
        assert_eq!(&out[1..], [format!("get b46 = {orientation}"), "glerr 0".to_string()], "front {orientation:#x}");
    }
    for bad_face in [0x406u32, 0x902] {
        let out = gl_law_run(&format!("gl glCullFace {bad_face:#x}\ngl glFrontFace {bad_face:#x}\nglget i 0xb45 1\nglget i 0xb46 1\nglerr"));
        assert_eq!(&out[1..], ["get b45 = 1029", "get b46 = 2305", "glerr 500"], "bad face {bad_face:#x}");
    }
    for face in [0x404u32, 0x405, 0x408] {
        for mode in 0x1b00..=0x1b02u32 {
            let out = gl_law_run(&format!("gl glPolygonMode {face:#x} {mode:#x}\nglget i 0xb40 2\nglerr"));
            let front = if face != 0x405 { mode } else { 0x1b02 };
            let back = if face != 0x404 { mode } else { 0x1b02 };
            assert_eq!(&out[1..], [format!("get b40 = {front} {back}"), "glerr 0".to_string()], "poly {face:#x}/{mode:#x}");
        }
    }
    for (face, mode) in [(0x406u32, 0x1b02), (0x404, 0x1b03)] {
        let out = gl_law_run(&format!("gl glPolygonMode {face:#x} {mode:#x}\nglget i 0xb40 2\nglerr"));
        assert_eq!(&out[1..], ["get b40 = 6914 6914", "glerr 500"], "bad poly {face:#x}/{mode:#x}");
    }
    for target in 0xc50..=0xc54u32 {
        for mode in 0x1100..=0x1102u32 {
            let out = gl_law_run(&format!("gl glHint {target:#x} {mode:#x}\nglget i {target:#x} 1\nglerr"));
            assert_eq!(&out[1..], [format!("get {target:x} = {mode}"), "glerr 0".to_string()], "hint {target:#x}/{mode:#x}");
        }
    }
    for (target, mode) in [(0xc50u32, 0x1103), (0xc55, 0x1101)] {
        let out = gl_law_run(&format!("gl glHint {target:#x} {mode:#x}\nglerr"));
        assert_eq!(&out[1..], ["glerr 500"], "bad hint {target:#x}/{mode:#x}");
    }
}

/// the six stencil operations are recorded in all three positions; other operations are invalid
/// and preserve the KEEP defaults.
#[test]
fn stencil_operation_tables_are_exhaustive() {
    let ops = [0u32, 0x1e00, 0x1e01, 0x1e02, 0x1e03, 0x150a];
    for pos in 0..3 {
        for &op in &ops {
            let mut triple = [0x1e00u32; 3];
            triple[pos] = op;
            let out = gl_law_run(&format!("gl glStencilOp {:#x} {:#x} {:#x}\nglget i 0xb94 1\nglget i 0xb95 1\nglget i 0xb96 1\nglerr", triple[0], triple[1], triple[2]));
            assert_eq!(&out[1..], [
                format!("get b94 = {}", triple[0]), format!("get b95 = {}", triple[1]), format!("get b96 = {}", triple[2]), "glerr 0".to_string()
            ], "stencil pos {pos} op {op:#x}");
        }
    }
    for (pos, bad) in [(0usize, 0x1e04u32), (1, 0x1e05), (2, 0x150b)] {
        let mut triple = [0x1e00u32; 3];
        triple[pos] = bad;
        let out = gl_law_run(&format!("gl glStencilOp {:#x} {:#x} {:#x}
glget i 0xb94 1
glget i 0xb95 1
glget i 0xb96 1
glerr", triple[0], triple[1], triple[2]));
        assert_eq!(&out[1..], ["get b94 = 7680", "get b95 = 7680", "get b96 = 7680", "glerr 500"], "bad pos {pos}");
    }
}

/// state values stored through masks and line stipple follow the measured cut/clamp tables.
#[test]
fn masks_and_line_stipple_state_follow_the_tables() {
    for mask in [0u32, 1, 0x7f, 0x80, 0xff, 0x100, 0xffff_ffff] {
        let stored = mask & 0xff;
        let printed = stored as i32;
        let out = gl_law_run(&format!("gl glStencilMask {mask}\nglget i 0xb98 1\nglerr"));
        assert_eq!(&out[1..], [format!("get b98 = {printed}"), "glerr 0".to_string()], "stencil mask {mask:#x}");
    }
    for mask in [0u32, 1, 2, 255, 256, 0xffff_ffff] {
        let stored = i32::from(mask & 0xff != 0);
        let out = gl_law_run(&format!("gl glDepthMask {mask}\nglget i 0xb72 1\nglerr"));
        assert_eq!(&out[1..], [format!("get b72 = {stored}"), "glerr 0".to_string()], "depth mask {mask:#x}");
    }
    for factor in [-1i32, 0, 1, 2, 255, 256, 65535] {
        for pattern in [0u32, 1, 0x8000, 0xffff, 0x1_0000, 0xffff_ffff] {
            let out = gl_law_run(&format!("gl glLineStipple {factor} {pattern}\nglget i 0xb26 1\nglget i 0xb25 1\nglerr"));
            let repeat = factor.clamp(1, 255);
            let bits = pattern & 0xffff;
            assert_eq!(&out[1..], [format!("get b26 = {repeat}"), format!("get b25 = {bits}"), "glerr 0".to_string()], "stipple {factor}/{pattern:#x}");
        }
    }
}

/// clear-value setters clamp or mask exactly as specified and read back bit-for-bit.
#[test]
fn clear_value_state_tables_are_exhaustive_on_edge_lattices() {
    let bits = |v: f32| format!("{:08x}", v.to_bits());
    for v in [-2.0f64, -0.5, 0.0, 0.25, 0.5, 1.0, 1.5, 2.0] {
        let out = gl_law_run(&format!("gl glClearColor {v} {v} {v} {v}\nglget f 0xc22 4\nglerr"));
        let c = v.clamp(0.0, 1.0) as f32;
        assert_eq!(&out[1..], [format!("get c22 = {} {} {} {}", bits(c), bits(c), bits(c), bits(c)), "glerr 0".to_string()], "clear color {v}");
        let out = gl_law_run(&format!("gl glClearDepth {v}\nglget f 0xb73 1\nglerr"));
        assert_eq!(&out[1..], [format!("get b73 = {}", bits(c)), "glerr 0".to_string()], "clear depth {v}");
        let out = gl_law_run(&format!("gl glDepthRange {v} {v}\nglget f 0xb70 2\nglerr"));
        assert_eq!(&out[1..], [format!("get b70 = {} {}", bits(c), bits(c)), "glerr 0".to_string()], "depth range {v}");
    }
    for v in [-2.0f64, -1.0, -0.5, 0.0, 0.25, 1.0, 1.5, 2.0] {
        let out = gl_law_run(&format!("gl glClearAccum {v} {v} {v} {v}\nglget f 0xb80 4\nglerr"));
        let c = (v as f32).clamp(-1.0, 1.0);
        assert_eq!(&out[1..], [format!("get b80 = {} {} {} {}", bits(c), bits(c), bits(c), bits(c)), "glerr 0".to_string()], "clear accum {v}");
    }
    for v in [-1i64, 0, 1, 127, 255, 256, 511] {
        let out = gl_law_run(&format!("gl glClearStencil {v}\nglget i 0xb91 1\nglerr"));
        let stored = v & 0xff;
        assert_eq!(&out[1..], [format!("get b91 = {stored}"), "glerr 0".to_string()], "clear stencil {v}");
    }
}

fn matrix_bits(m: &[f32; 16]) -> String {
    m.iter().map(|v| format!("{:08x}", v.to_bits())).collect::<Vec<_>>().join(" ")
}

fn matrix_product(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut r = [0f32; 16];
    for c in 0..4 {
        for row in 0..4 {
            let p = |k: usize| a[k * 4 + row] * b[c * 4 + k];
            r[c * 4 + row] = p(0) + p(1) + p(2) + p(3);
        }
    }
    r
}

/// matrix mode selection, explicit loads and right-multiplies, identity, copying push/pop, and
/// the finite stack depths follow the state tables exactly.
#[test]
fn matrix_modes_loading_and_stack_tables_are_exhaustive() {
    for (mode, query, depth) in [(0x1700u32, 0xba6u32, 32usize), (0x1701, 0xba7, 10), (0x1702, 0xba8, 10)] {
        let out = gl_law_run(&format!("gl glMatrixMode {mode:#x}\nglget i 0xba0 1\nglerr"));
        assert_eq!(&out[1..], [format!("get ba0 = {mode}"), "glerr 0".to_string()], "mode {mode:#x}");
        let a: [f32; 16] = std::array::from_fn(|i| (i as f32) * 0.5 - 3.0);
        let b: [f32; 16] = std::array::from_fn(|i| if i % 5 == 0 { 1.0 + i as f32 * 0.25 } else { -0.5 * i as f32 });
        let nums = |m: &[f32; 16]| m.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" ");
        let out = gl_law_run(&format!("gl glMatrixMode {mode:#x}\nglmat load {}\nglget f {query:#x} 16\nglmat mult {}\nglget f {query:#x} 16\ngl glLoadIdentity\nglget f {query:#x} 16\nglerr", nums(&a), nums(&b)));
        let product = matrix_product(&a, &b);
        let ident = matrix_bits(&kikizake::model::opengl::IDENTITY);
        assert_eq!(&out[1..], [
            format!("get {query:x} = {}", matrix_bits(&a)),
            format!("get {query:x} = {}", matrix_bits(&product)),
            format!("get {query:x} = {ident}"),
            "glerr 0".to_string(),
        ], "load/mult {mode:#x}");
        let mut body = format!("gl glMatrixMode {mode:#x}\nglmat load {}\ngl glPushMatrix\ngl glLoadIdentity\n", nums(&a));
        body.push_str("gl glPopMatrix\n");
        body.push_str(&format!("glget f {query:#x} 16\nglerr"));
        let out = gl_law_run(&body);
        assert_eq!(&out[1..], [format!("get {query:x} = {}", matrix_bits(&a)), "glerr 0".to_string()], "push/pop {mode:#x}");
        let mut body = format!("gl glMatrixMode {mode:#x}\n");
        for _ in 1..depth {
            body.push_str("gl glPushMatrix\nglerr\n");
        }
        body.push_str("gl glPushMatrix\nglerr\nglPopMatrix\nglerr");
        // Fix the executor spelling of the final two calls.
        body = body.replace("glPopMatrix", "gl glPopMatrix");
        let out = gl_law_run(&body);
        let mut want = vec!["glerr 0".to_string(); depth - 1];
        want.push("glerr 503".to_string());
        // The successful pop after the failed push has no error.
        want.push("glerr 0".to_string());
        assert_eq!(&out[1..], want, "overflow {mode:#x}");
        let out = gl_law_run(&format!("gl glMatrixMode {mode:#x}\ngl glPopMatrix\nglerr"));
        assert_eq!(&out[1..], ["glerr 504"], "underflow {mode:#x}");
    }
    for bad in [0u32, 0x16ff, 0x1703] {
        let out = gl_law_run(&format!("gl glMatrixMode {bad:#x}\nglget i 0xba0 1\nglerr"));
        assert_eq!(&out[1..], ["get ba0 = 5888", "glerr 500"], "bad mode {bad:#x}");
    }
}

/// translation, in-place scaling, orthographic/frustum generation, validation, and rotation use
/// the documented f32 arithmetic table.
#[test]
fn matrix_generation_functions_follow_the_float_tables() {
    let identity = kikizake::model::opengl::IDENTITY;
    let out = gl_law_run("gl glTranslatef 1.5 -2 3.5\nglget f 0xba6 16\nglerr");
    let mut want = identity;
    want[12..15].copy_from_slice(&[1.5, -2.0, 3.5]);
    assert_eq!(&out[1..], [format!("get ba6 = {}", matrix_bits(&want)), "glerr 0".to_string()]);
    let out = gl_law_run("gl glScalef -2 3 -0.5\nglget f 0xba6 16\nglerr");
    let mut want = identity;
    for c in 0..3 {
        for r in 0..4 {
            want[c * 4 + r] *= [-2.0f32, 3.0, -0.5][c];
        }
    }
    assert_eq!(&out[1..], [format!("get ba6 = {}", matrix_bits(&want)), "glerr 0".to_string()]);
    for (l, r, b, t, n, f) in [(0.0f64, 16.0, 0.0, 8.0, -1.0, 1.0), (-2.0, 2.0, -4.0, 4.0, 0.5, 8.0)] {
        let out = gl_law_run(&format!("gl glOrtho {l} {r} {b} {t} {n} {f}\nglget f 0xba6 16\nglerr"));
        let mut want = identity;
        want[0] = (2.0 / (r - l)) as f32;
        want[5] = (2.0 / (t - b)) as f32;
        want[10] = (-2.0 / (f - n)) as f32;
        want[12] = (-(r + l) / (r - l)) as f32;
        want[13] = (-(t + b) / (t - b)) as f32;
        want[14] = (-(f + n) / (f - n)) as f32;
        assert_eq!(&out[1..], [format!("get ba6 = {}", matrix_bits(&matrix_product(&identity, &want))), "glerr 0".to_string()], "ortho");
    }
    for args in ["0 0 0 8 -1 1", "0 16 0 0 -1 1", "0 16 0 8 1 1"] {
        let out = gl_law_run(&format!("gl glOrtho {args}\nglget f 0xba6 16\nglerr"));
        assert_eq!(&out[1..], [format!("get ba6 = {}", matrix_bits(&identity)), "glerr 501".to_string()], "bad ortho {args}");
    }
    for (l, r, b, t, n, f) in [(-1.0f64, 1.0, -1.0, 1.0, 1.0, 10.0), (-2.0, 4.0, -3.0, 5.0, 0.5, 8.0)] {
        let out = gl_law_run(&format!("gl glFrustum {l} {r} {b} {t} {n} {f}\nglget f 0xba6 16\nglerr"));
        let mut want = [0f32; 16];
        want[0] = (2.0 * n / (r - l)) as f32;
        want[5] = (2.0 * n / (t - b)) as f32;
        want[8] = ((r + l) / (r - l)) as f32;
        want[9] = ((t + b) / (t - b)) as f32;
        want[10] = (-(f + n) / (f - n)) as f32;
        want[11] = -1.0;
        want[14] = (-2.0 * f * n / (f - n)) as f32;
        assert_eq!(&out[1..], [format!("get ba6 = {}", matrix_bits(&matrix_product(&identity, &want))), "glerr 0".to_string()], "frustum");
    }
    for args in ["-1 1 -1 1 0 10", "-1 1 -1 1 1 0", "0 0 -1 1 1 10", "-1 1 0 0 1 10", "-1 1 -1 1 1 1"] {
        let out = gl_law_run(&format!("gl glFrustum {args}\nglget f 0xba6 16\nglerr"));
        assert_eq!(&out[1..], [format!("get ba6 = {}", matrix_bits(&identity)), "glerr 501".to_string()], "bad frustum {args}");
    }
    for (angle, x0, y0, z0) in [(0.0f32, 0.0f32, 0.0f32, 1.0f32), (90.0f32, 0.0f32, 0.0f32, 1.0f32), (180.0f32, 1.0f32, 2.0f32, 3.0f32)] {
        let out = gl_law_run(&format!("gl glRotatef {angle} {x0} {y0} {z0}\nglget f 0xba6 16\nglerr"));
        let len = (x0 * x0 + y0 * y0 + z0 * z0).sqrt();
        let mut want = identity;
        if len > 0.0 {
            let r = 1.0 / len;
            let (x, y, z) = (x0 * r, y0 * r, z0 * r);
            let (s, c) = f64::from(angle * (std::f32::consts::PI / 180.0)).sin_cos();
            let (s, c) = (s as f32, c as f32);
            let k = 1.0 - c;
            let (xx, yy, zz, xy, yz, zx) = (x * x, y * y, z * z, x * y, y * z, z * x);
            let v = [xx + (1.0 - xx) * c, xy * k + z * s, zx * k - y * s, 0.0, xy * k - z * s, yy + (1.0 - yy) * c, yz * k + x * s, 0.0, zx * k + y * s, yz * k - x * s, zz + (1.0 - zz) * c, 0.0];
            want[..12].copy_from_slice(&v);
        }
        assert_eq!(&out[1..], [format!("get ba6 = {}", matrix_bits(&matrix_product(&identity, &want))), "glerr 0".to_string()], "rotate {angle}");
    }
}

/// glPixelStore's twelve pack/unpack state slots, validation rules, boolean normalization, and
/// glPixelStoref's half-up integer conversion follow one exact table.
#[test]
fn pixelstore_state_validation_and_float_conversion_follow_the_tables() {
    for base in [0xcf0u32, 0xd00] {
        for k in 0..6u32 {
            let p = base + k;
            for v in [-2i64, -1, 0, 1, 2, 3, 4, 8, 16] {
                let invalid = (k == 5 && ![1, 2, 4, 8].contains(&v)) || ((2..=4).contains(&k) && v < 0);
                let out = gl_law_run(&format!("gl glPixelStorei {p:#x} {v}\nglget i {p:#x} 1\nglerr"));
                if invalid {
                    let default = if k == 5 { 4 } else { 0 };
                    assert_eq!(&out[1..], [format!("get {p:x} = {default}"), "glerr 501".to_string()], "store {p:#x} {v}");
                } else {
                    let stored = if k < 2 { i64::from(v != 0) } else { v };
                    assert_eq!(&out[1..], [format!("get {p:x} = {stored}"), "glerr 0".to_string()], "store {p:#x} {v}");
                }
            }
        }
    }
    for bad in [0u32, 0xcef, 0xcf6, 0xcff, 0xd06] {
        let out = gl_law_run(&format!("gl glPixelStorei {bad:#x} 1\nglerr"));
        assert_eq!(&out[1..], ["glerr 500"], "bad store {bad:#x}");
    }
    for (input, rounded) in [(-1.5f64, -1i64), (-0.5, 0), (-0.25, 0), (0.25, 0), (0.5, 1), (1.5, 2), (2.5, 3)] {
        for p in [0xcf1u32, 0xcf2, 0xcf5] {
            let k = p - 0xcf0;
            let out = gl_law_run(&format!("gl glPixelStoref {p:#x} {input}\nglget i {p:#x} 1\nglerr"));
            let invalid = (k == 5 && ![1, 2, 4, 8].contains(&rounded)) || ((2..=4).contains(&k) && rounded < 0);
            let stored = if k == 0 || k == 1 { i64::from(rounded != 0) } else { rounded };
            if invalid {
                let default = if k == 5 { 4 } else { 0 };
                assert_eq!(&out[1..], [format!("get {p:x} = {default}"), "glerr 501".to_string()], "storef {p:#x} {input}");
            } else {
                assert_eq!(&out[1..], [format!("get {p:x} = {stored}"), "glerr 0".to_string()], "storef {p:#x} {input}");
            }
        }
    }
}

/// viewport/scissor rectangles and primitive widths follow their state validation tables; the
/// scissor box cuts clears to exactly the pixels inside it.
#[test]
fn viewport_scissor_and_width_rules_follow_the_tables() {
    let bits = |v: f32| format!("{:08x}", v.to_bits());
    for (x, y, w, h) in [(-2i64, -3, 1, 2), (0, 0, 16, 16), (3, 4, 16384, 16384), (5, 6, 20000, 20001)] {
        let out = gl_law_run(&format!("gl glViewport {x} {y} {w} {h}\nglget i 0xba2 4\nglerr"));
        let (cw, ch) = (w.min(16384), h.min(16384));
        assert_eq!(&out[1..], [format!("get ba2 = {x} {y} {cw} {ch}"), "glerr 0".to_string()], "viewport {w}x{h}");
        let out = gl_law_run(&format!("gl glScissor {x} {y} {w} {h}\nglget i 0xc10 4\nglerr"));
        assert_eq!(&out[1..], [format!("get c10 = {x} {y} {w} {h}"), "glerr 0".to_string()], "scissor {w}x{h}");
    }
    for name in ["glViewport", "glScissor"] {
        for (w, h) in [(-1i64, 1), (1, -1)] {
            let query = if name == "glViewport" { "0xba2" } else { "0xc10" };
            let prefix = if name == "glViewport" { "ba2" } else { "c10" };
            let out = gl_law_run(&format!("gl {name} 0 0 {w} {h}\nglget i {query} 4\nglerr"));
            assert_eq!(&out[1..], [format!("get {prefix} = 0 0 16 16"), "glerr 501".to_string()], "{name} negative");
        }
    }
    let out = gl_law_run("gl glEnable 0xc11\ngl glScissor 1 1 2 2\ngl glClearColor 1 0 0 1\ngl glClear 0x4000\nglread 0 0 4 4 0x1908 0x1401 64\nglerr");
    let mut pixels = String::from("read ");
    for y in 0..4 {
        for x in 0..4 {
            pixels.push_str(if (1..3).contains(&x) && (1..3).contains(&y) { "ff0000ff" } else { "000000ff" });
        }
    }
    assert_eq!(&out[1..], [pixels, "glerr 0".to_string()]);
    for (name, query) in [("glLineWidth", 0xb21u32), ("glPointSize", 0xb11)] {
        for v in [-1.0f32, -0.0, 0.0, 0.5, 1.0, 10.0] {
            let out = gl_law_run(&format!("gl {name} {v}\nglget f {query:#x} 1\nglerr"));
            if v <= 0.0 {
                assert_eq!(&out[1..], [format!("get {query:x} = {}", bits(1.0)), "glerr 501".to_string()], "{name} {v}");
            } else {
                assert_eq!(&out[1..], [format!("get {query:x} = {}", bits(v)), "glerr 0".to_string()], "{name} {v}");
            }
        }
    }
}

/// glGet's value-kind conversion table: capabilities as booleans, color-like values through the
/// measured 2147482496 map, other floats rounded nearest, invalid names writing no data.
#[test]
fn get_kind_conversion_and_error_table_is_exhaustive_on_edge_lattices() {
    for enabled in [false, true] {
        let op = if enabled { "glEnable" } else { "glDisable" };
        let out = gl_law_run(&format!("gl {op} 0xbc0\nglget i 0xbc0 1\nglerr"));
        assert_eq!(&out[1..], [format!("get bc0 = {}", i32::from(enabled)), "glerr 0".to_string()]);
    }
    fn mapped(c: f32) -> i64 {
        let v = (c * 2_147_482_496.0f32).floor();
        if v >= -2_147_483_648.0 && v < 2_147_483_648.0 { v.trunc() as i64 } else { i32::MIN as i64 }
    }
    for c in [-0.25f32, 0.0, 0.25, 0.5, 1.0, 1.5] {
        let out = gl_law_run(&format!("gl glColor4f {c} 0 0.5 1\nglget i 0xb00 4\nglget f 0xb00 4\nglget b 0xb00 4\nglerr"));
        let int_values = [mapped(c), mapped(0.0), mapped(0.5), mapped(1.0)];
        let bits = |v: f32| format!("{:08x}", v.to_bits());
        assert_eq!(&out[1..], [
            format!("get b00 = {} {} {} {}", int_values[0], int_values[1], int_values[2], int_values[3]),
            format!("get b00 = {} 00000000 3f000000 3f800000", bits(c)),
            format!("get b00 = {} 0 1 1", i32::from(c != 0.0)),
            "glerr 0".to_string(),
        ], "color {c}");
    }
    for v in [0.49f32, 0.5, 1.5, 2.5, 10.25] {
        let out = gl_law_run(&format!("gl glLineWidth {v}\nglget i 0xb21 1\nglget f 0xb21 1\nglget d 0xb21 1\nglerr"));
        let rounded = (v as f64).round() as i32;
        assert_eq!(&out[1..], [
            format!("get b21 = {rounded}"),
            format!("get b21 = {:08x}", v.to_bits()),
            format!("get b21 = {:016x}", f64::from(v).to_bits()),
            "glerr 0".to_string(),
        ], "round {v}");
    }
    for p in [0u32, 0x9999, 0xffff] {
        let out = gl_law_run(&format!("glget i {p:#x} 2\nglerr"));
        assert_eq!(&out[1..], [format!("get {p:x} = - -"), "glerr 500".to_string()], "bad get {p:#x}");
    }
    // A state-bearing integer, float and boolean are each preserved in all requested output kinds.
    let out = gl_law_run("gl glMatrixMode 0x1701\nglget i 0xba0 1\nglget f 0xba0 1\nglget b 0xba0 1\nglerr");
    assert_eq!(&out[1..], ["get ba0 = 5889", "get ba0 = 45b80800", "get ba0 = 1", "glerr 0"]);
}

/// GL's fixed strings, single-slot error recording, and state-neutral flush/finish calls follow
/// the measured tables exactly.
#[test]
fn strings_error_slot_and_flush_tables_are_exhaustive() {
    for (p, s) in [
        (0x1f00u32, "Microsoft Corporation"),
        (0x1f01u32, "GDI Generic"),
        (0x1f02u32, "1.1.0"),
        (0x1f03u32, "GL_WIN_swap_hint GL_EXT_bgra GL_EXT_paletted_texture"),
    ] {
        let out = gl_law_run(&format!("glstr {p:#x}\nglerr"));
        assert_eq!(&out[1..], [format!("str {p:x} = {s}"), "glerr 0".to_string()]);
    }
    for bad in [0u32, 0x1eff, 0x1f04] {
        let out = gl_law_run(&format!("glstr {bad:#x}\nglerr\nglerr"));
        assert_eq!(&out[1..], [format!("str {bad:x} = (null)"), "glerr 500".to_string(), "glerr 0".to_string()], "bad string {bad:#x}");
    }
    let out = gl_law_run("glerr\ngl glLogicOp 0x9999\ngl glShadeModel 0x9999\nglerr\nglerr");
    assert_eq!(&out[1..], ["glerr 0", "glerr 500", "glerr 0"]);
    let out = gl_law_run("gl glLineWidth 2\ngl glFlush\ngl glFinish\nglget f 0xb21 1\nglerr");
    assert_eq!(&out[1..], ["get b21 = 40000000", "glerr 0"]);
}

/// glColorMask stores the low byte of each argument and glClear writes exactly the channels
/// whose stored byte is nonzero.
#[test]
fn color_mask_channel_table_is_exhaustive() {
    for bits in 0..16u32 {
        let mask = [(bits & 1) as u32, ((bits >> 1) & 1) as u32, ((bits >> 2) & 1) as u32, ((bits >> 3) & 1) as u32];
        let out = gl_law_run(&format!(
            "gl glColorMask {} {} {} {}\nglget i 0xc23 4\ngl glClearColor 1 1 1 1\ngl glClear 0x4000\nglread 0 0 1 1 0x1908 0x1401 4\nglerr",
            mask[0], mask[1], mask[2], mask[3]
        ));
        let initial = [0, 0, 0, 0xff];
        let mut px = String::new();
        for k in 0..4 {
            px.push_str(&format!("{:02x}", if mask[k] != 0 { 0xff } else { initial[k] }));
        }
        assert_eq!(&out[1..], [
            format!("get c23 = {} {} {} {}", mask[0], mask[1], mask[2], mask[3]),
            format!("read {px}"),
            "glerr 0".to_string(),
        ], "mask {bits}");
    }
    for v in [0u32, 1, 2, 255, 256, 0xffff_ffff] {
        let stored = v & 0xff;
        let out = gl_law_run(&format!("gl glColorMask {v} {v} {v} {v}\nglget i 0xc23 4\nglerr"));
        assert_eq!(&out[1..], [format!("get c23 = {stored} {stored} {stored} {stored}"), "glerr 0".to_string()], "raw mask {v:#x}");
    }
}

/// single-buffered DIB draw/read buffer selection accepts only the front/left names, reports
/// missing right/back/auxiliary buffers as INVALID_OPERATION, other names as INVALID_ENUM, and
/// GL_NONE suppresses color writes.
#[test]
fn draw_read_buffer_tables_and_none_are_exhaustive() {
    for (name, query) in [("glDrawBuffer", 0xc01u32), ("glReadBuffer", 0xc02)] {
        let draw = name == "glDrawBuffer";
        let mut valid = vec![0x404u32, 0x400, 0x406];
        if draw { valid.extend([0x408, 0]); }
        for b in valid {
            let out = gl_law_run(&format!("gl {name} {b:#x}\nglget i {query:#x} 1\nglerr"));
            assert_eq!(&out[1..], [format!("get {query:x} = {b}"), "glerr 0".to_string()], "{name} valid {b:#x}");
        }
        for b in [0x401u32, 0x402, 0x403, 0x405, 0x407, 0x409, 0x40a, 0x40b, 0x40c] {
            let out = gl_law_run(&format!("gl {name} {b:#x}\nglget i {query:#x} 1\nglerr"));
            assert_eq!(&out[1..], [format!("get {query:x} = 1028"), "glerr 502".to_string()], "{name} missing {b:#x}");
        }
        let mut invalid = vec![0x40du32, 0x9999];
        if !draw { invalid.extend([0x408, 0]); }
        for b in invalid {
            let out = gl_law_run(&format!("gl {name} {b:#x}\nglget i {query:#x} 1\nglerr"));
            assert_eq!(&out[1..], [format!("get {query:x} = 1028"), "glerr 500".to_string()], "{name} invalid {b:#x}");
        }
    }
    let out = gl_law_run("gl glDrawBuffer 0\ngl glClearColor 1 0 0 1\ngl glClear 0x4000\nglread 0 0 1 1 0x1908 0x1401 4\ngl glDrawBuffer 0x404\ngl glClear 0x4000\nglread 0 0 1 1 0x1908 0x1401 4\nglerr");
    assert_eq!(&out[1..], ["read 000000ff", "read ff0000ff", "glerr 0"]);
}

/// the begin/end error state machine and the attribute stack's depth limits follow the measured
/// finite tables: queries inside a primitive fail without ending it, glGetError repeats the same
/// error eight times, and sixteen attribute pushes are the maximum.
#[test]
fn begin_error_and_attrib_stack_tables_are_exhaustive() {
    for mode in 0..=9u32 {
        let out = gl_law_run(&format!("gl glBegin {mode}\ngl glVertex2f 0 0\ngl glEnd\nglerr"));
        assert_eq!(&out[1..], ["glerr 0"], "mode {mode}");
    }
    for bad in [10u32, 0xffff_ffff] {
        let out = gl_law_run(&format!("gl glBegin {bad}\nglerr"));
        assert_eq!(&out[1..], ["glerr 500"], "bad mode {bad}");
    }
    let out = gl_law_run("gl glBegin 0\nglget i 0xba0 1\nglerr\ngl glEnd\nglerr");
    assert_eq!(&out[1..], [
        "get ba0 = -",
        "glerr 502 502 502 502 502 502 502 502",
        "glerr 502",
    ]);
    let out = gl_law_run("gl glBegin 0\nglisen 0xbc0\nglerr\ngl glEnd\nglerr");
    assert_eq!(&out[1..], [
        "isen bc0 = 0",
        "glerr 502 502 502 502 502 502 502 502",
        "glerr 502",
    ]);
    let out = gl_law_run("gl glBegin 0
glstr 0x1f02
gl glEnd
glerr");
    assert_eq!(&out[1..], ["str 1f02 = 1.1.0", "glerr 0"]);
    let out = gl_law_run("gl glBegin 0\ngl glEnable 0xbc0\ngl glEnd\nglget i 0xbc0 1\nglerr");
    assert_eq!(&out[1..], ["get bc0 = 0", "glerr 502"]);
    let out = gl_law_run("gl glEnd\nglerr\nglerr");
    assert_eq!(&out[1..], ["glerr 502", "glerr 0"]);

    let out = gl_law_run("gl glPopAttrib\nglerr");
    assert_eq!(&out[1..], ["glerr 504"]);
    let mut text = String::new();
    let mut want = Vec::new();
    for depth in 1..=16 {
        text.push_str("gl glPushAttrib 0\nglget i 0xbb0 1\nglerr\n");
        want.extend([format!("get bb0 = {depth}"), "glerr 0".to_string()]);
    }
    text.push_str("gl glPushAttrib 0\nglget i 0xbb0 1\nglerr\n");
    want.extend(["get bb0 = 16".to_string(), "glerr 503".to_string()]);
    let out = gl_law_run(&text);
    assert_eq!(&out[1..], want);
}

/// the implementation-dependent limit and channel-count queries are the measured fixed table.
#[test]
fn implementation_limits_are_the_measured_table() {
    let mut text = String::new();
    let mut want = Vec::new();
    for (p, n, v) in [
        (0xb12u32, 2, "3f000000 41200000"), (0xb13, 1, "3e000000"),
        (0xb22, 2, "3f000000 41200000"), (0xb23, 1, "3e000000"),
    ] {
        text.push_str(&format!("glget f {p:#x} {n}\n"));
        want.push(format!("get {p:x} = {v}"));
    }
    for (p, v) in [
        (0xb31u32, 64), (0xd30, 30), (0xd31, 8), (0xd32, 6), (0xd33, 1024), (0xd34, 65536),
        (0xd35, 16), (0xd36, 32), (0xd37, 128), (0xd38, 10), (0xd39, 10), (0xd3b, 16),
        (0xd50, 3), (0xd51, 8), (0xdf1, 0), (0xb93, 255), (0xb98, 255), (0xc21, 0),
    ] {
        text.push_str(&format!("glget i {p:#x} 1\n"));
        want.push(format!("get {p:x} = {v}"));
    }
    text.push_str("glget i 0xd3a 2\nglget f 0xb53 4\nglerr");
    want.push("get d3a = 16384 16384".to_string());
    want.push("get b53 = 3e4ccccf 3e4ccccf 3e4ccccf 3f800000".to_string());
    want.push("glerr 0".to_string());
    let out = gl_law_run(&text);
    assert_eq!(&out[1..], want);
}

fn generated_bytes(seed: i64, n: usize) -> Vec<u8> {
    let mut r = kikizake::rng::XorShift32::new(seed as u32);
    (0..n).map(|_| r.next() as u8).collect()
}

fn logic_table(op: u32, s: u32, d: u32) -> u32 {
    match op {
        0x1500 => 0,
        0x1501 => s & d,
        0x1502 => s & !d,
        0x1503 => s,
        0x1504 => !s & d,
        0x1505 => d,
        0x1506 => s ^ d,
        0x1507 => s | d,
        0x1508 => !(s | d),
        0x1509 => !(s ^ d),
        0x150a => !d,
        0x150b => s | !d,
        0x150c => !s,
        0x150d => !s | d,
        0x150e => !(s & d),
        _ => !0,
    }
}

/// with GL_COLOR_LOGIC_OP enabled every one of the sixteen operations is applied bitwise to the
/// source and destination channel bytes before the fragment is stored.
#[test]
fn color_logic_operations_apply_the_bitwise_table() {
    for op in 0x1500..=0x150fu32 {
        for seeds in [(11i64, 23i64), (0x1234, -7)] {
            let text = format!(
                "gldraw 1 1 0x1908 0x1401 {} 4\ngl glEnable 0xbf2\ngl glLogicOp {op:#x}\ngldraw 1 1 0x1908 0x1401 {} 4\nglread 0 0 1 1 0x1908 0x1401 4\nglerr",
                seeds.0, seeds.1
            );
            let out = gl_law_run(&text);
            let d = generated_bytes(seeds.0, 4);
            let s = generated_bytes(seeds.1, 4);
            let px: String = (0..3).map(|k| format!("{:02x}", logic_table(op, u32::from(s[k]), u32::from(d[k])) & 0xff)).chain(["ff".to_string()]).collect();
            assert_eq!(&out[1..], [format!("read {px}"), "glerr 0".to_string()], "op {op:#x} seeds {seeds:?}");
        }
    }
}

/// glAccum's opcode validation, pixel-transfer state validation, and fog state validation follow
/// the measured finite enum tables without changing rejected state.
#[test]
fn accum_pixeltransfer_and_fog_validation_tables_are_exhaustive() {
    for op in 0x100..=0x104u32 {
        let out = gl_law_run(&format!("gl glAccum {op:#x} 1\nglerr"));
        assert_eq!(&out[1..], ["glerr 0"], "accum op {op:#x}");
    }
    for op in [0xffu32, 0x105, 0xffff_ffff] {
        let out = gl_law_run(&format!("gl glAccum {op:#x} 1\nglerr"));
        assert_eq!(&out[1..], ["glerr 500"], "bad accum op {op:#x}");
    }

    let out = gl_law_run(concat!(
        "gl glPixelTransferf 0xd14 0.5\n",
        "gl glPixelTransferf 0xd15 -0.25\n",
        "gl glPixelTransferi 0xd18 2\n",
        "gl glPixelTransferi 0xd19 -1\n",
        "gl glPixelTransferf 0xd1a 0.25\n",
        "gl glPixelTransferf 0xd1b 0.75\n",
        "gl glPixelTransferi 0xd1c 3\n",
        "gl glPixelTransferi 0xd1d -2\n",
        "glget f 0xd14 1\nglget f 0xd15 1\nglget f 0xd18 1\nglget f 0xd19 1\n",
        "glget f 0xd1a 1\nglget f 0xd1b 1\nglget f 0xd1c 1\nglget f 0xd1d 1\n",
        "gl glPixelTransferf 0xd10 2\nglget i 0xd10 1\n",
        "gl glPixelTransferi 0xd10 0\nglget i 0xd10 1\n",
        "gl glPixelTransferf 0xd11 1\nglget i 0xd11 1\n",
        "gl glPixelTransferi 0xd12 -3\nglget i 0xd12 1\n",
        "gl glPixelTransferi 0xd13 7\nglget i 0xd13 1\n",
        "gl glPixelTransferf 0xd1e 0.25\nglget f 0xd1e 1\n",
        "gl glPixelTransferf 0xd1f -0.5\nglget f 0xd1f 1\n",
        "gl glPixelTransferi 0xd16 2\nglget f 0xd16 1\nglerr"
    ));
    assert_eq!(&out[1..], [
        "get d14 = 3f000000", "get d15 = be800000", "get d18 = 40000000", "get d19 = bf800000",
        "get d1a = 3e800000", "get d1b = 3f400000", "get d1c = 40400000", "get d1d = c0000000",
        "get d10 = 1", "get d10 = 0", "get d11 = 1", "get d12 = -3", "get d13 = 7",
        "get d1e = 3e800000", "get d1f = bf000000", "get d16 = 3f800000", "glerr 500",
    ]);
    for bad in [0xd16u32, 0xd17, 0xd00, 0xffff_ffff] {
        let out = gl_law_run(&format!("gl glPixelTransferi {bad:#x} 1\nglerr"));
        assert_eq!(&out[1..], ["glerr 500"], "bad transfer {bad:#x}");
    }

    let out = gl_law_run(concat!(
        "gl glFogf 0xb62 0.5\nglget f 0xb62 1\n",
        "gl glFogf 0xb63 -2\nglget f 0xb63 1\n",
        "gl glFogf 0xb64 3\nglget f 0xb64 1\n",
        "gl glFogf 0xb61 4\nglget f 0xb61 1\n",
        "glfogv 0xb66 -1 0.25 2 0.75\nglget f 0xb66 4\n",
        "glerr"
    ));
    assert_eq!(&out[1..], [
        "get b62 = 3f000000", "get b63 = c0000000", "get b64 = 40400000", "get b61 = 40800000",
        "get b66 = 00000000 3e800000 3f800000 3f400001", "glerr 0",
    ]);
    for mode in [0x800u32, 0x801, 0x2601] {
        let out = gl_law_run(&format!("gl glFogi 0xb65 {mode}\nglget i 0xb65 1\nglerr"));
        assert_eq!(&out[1..], [format!("get b65 = {mode}"), "glerr 0".to_string()], "fog mode {mode:#x}");
    }
    for mode in [0u32, 0x802, 0xffff_ffff] {
        let out = gl_law_run(&format!("gl glFogi 0xb65 {mode}\nglget i 0xb65 1\nglerr"));
        assert_eq!(&out[1..], ["get b65 = 2048".to_string(), "glerr 500".to_string()], "bad fog mode {mode:#x}");
    }
    let out = gl_law_run("gl glFogf 0xb62 -0.5\nglget f 0xb62 1\nglerr");
    assert_eq!(&out[1..], ["get b62 = 3f800000", "glerr 501"]);
    for p in [0xb60u32, 0xb67, 0x1234] {
        let out = gl_law_run(&format!("gl glFogf {p:#x} 1\nglerr"));
        assert_eq!(&out[1..], ["glerr 500"], "bad fog pname {p:#x}");
    }
}

/// glClear accepts exactly the four buffer mask bits, writes the color clear value only inside
/// the scissor box, rounds color channels to nearest for eight-bit channels while truncating
/// alpha into alpha bits, and reads alpha as one when the framebuffer has no alpha bits.
#[test]
fn clear_mask_scissor_and_channel_conversion_tables_are_exhaustive() {
    for mask in 0..32u32 {
        let out = gl_law_run(&format!("gl glClear {mask:#x}\nglerr"));
        let valid = mask & !0x4700 == 0;
        assert_eq!(&out[1..], [if valid { "glerr 0" } else { "glerr 501" }], "clear mask {mask:#x}");
    }
    for bad in [0x800u32, 0x1000, 0x2000, 0xffff_ffff] {
        let out = gl_law_run(&format!("gl glClear {bad:#x}\nglerr"));
        assert_eq!(&out[1..], ["glerr 501"], "bad clear mask {bad:#x}");
    }

    let out = gl_law_run(concat!(
        "gl glEnable 0xc11\n",
        "gl glScissor 0 0 1 1\n",
        "gl glClearColor 1 1 1 1\n",
        "gl glClear 0x4000\n",
        "glread 0 0 1 1 0x1908 0x1401 4\n",
        "glread 1 0 1 1 0x1908 0x1401 4\n",
        "glread 0 1 1 1 0x1908 0x1401 4\n",
        "glerr"
    ));
    assert_eq!(&out[1..], ["read ffffffff", "read 000000ff", "read 000000ff", "glerr 0"]);

    for (v, color, alpha) in [
        ("0.25", 0x40u8, 0x3fu8), ("0.3", 0x4d, 0x4c), ("0.5", 0x80, 0x7f),
        ("0.75", 0xbf, 0xbf), ("1", 0xff, 0xff),
    ] {
        let text = format!("case alpha\nglctx 32 choose 0x38 0 32 8 0 32 8\ngl glClearColor {v} {v} {v} {v}\ngl glClear 0x4000\nglread 0 0 1 1 0x1908 0x1401 4\nglerr\nend\n");
        let case = kikizake::case::parse_cases(&text);
        let out = kikizake::model::run_case(&case[0]).unwrap();
        assert_eq!(&out[1..], [format!("read {color:02x}{color:02x}{color:02x}{alpha:02x}"), "glerr 0".to_string()], "alpha clear {v}");
    }
}

/// float colors are stored as given, while every unsigned-byte color component is converted by
/// the finite byte-to-float table; glColor3ub keeps alpha at one.
#[test]
fn color_float_and_unsigned_byte_conversion_tables_are_exhaustive() {
    let mut text = String::new();
    let mut want = Vec::new();
    for x in 0..=255u32 {
        text.push_str(&format!("gl glColor4ub {x} {x} {x} {x}\nglget f 0xb00 4\n"));
        let bits = format!("{:08x}", (x as f32 / 255.0).to_bits());
        want.push(format!("get b00 = {bits} {bits} {bits} {bits}"));
    }
    let out = gl_law_run(&text);
    assert_eq!(&out[1..], want);

    let out = gl_law_run("gl glColor3ub 0 128 255\nglget f 0xb00 4\nglerr");
    let half = format!("{:08x}", (128f32 / 255.0).to_bits());
    assert_eq!(&out[1..], [format!("get b00 = 00000000 {half} 3f800000 3f800000"), "glerr 0".to_string()]);

    let out = gl_law_run("gl glColor4f -1 0.25 0.5 2\nglget f 0xb00 4\nglerr");
    assert_eq!(&out[1..], ["get b00 = bf800000 3e800000 3f000000 40000000", "glerr 0"]);
}

/// glNormal3f stores the three floats as the current normal, and vertex calls outside glBegin
/// are ignored without an error or any drawn fragment.
#[test]
fn normal_state_and_vertex_outside_begin_are_exact() {
    for (x, y, z, bits) in [
        ("0", "0", "0", "00000000 00000000 00000000"),
        ("0.5", "-2", "3", "3f000000 c0000000 40400000"),
        ("-0", "1", "-0.25", "80000000 3f800000 be800000"),
    ] {
        let out = gl_law_run(&format!("gl glNormal3f {x} {y} {z}\nglget f 0xb02 3\nglerr"));
        assert_eq!(&out[1..], [format!("get b02 = {bits}"), "glerr 0".to_string()], "normal {x} {y} {z}");
    }
    let out = gl_law_run(concat!(
        "gl glVertex2f -1 -1\n",
        "gl glVertex3f 0 0 0\n",
        "gl glVertex4f 1 1 1 1\n",
        "gl glVertex2i 3 4\n",
        "gl glVertex3i 5 6 7\n",
        "glread 0 0 1 1 0x1908 0x1401 4\n",
        "glerr"
    ));
    assert_eq!(&out[1..], ["read 000000ff", "glerr 0"]);
}

/// alpha testing converts the fragment alpha to eight bits rounded and the reference truncated,
/// then applies the eight-way comparison table.
#[test]
fn alpha_test_fixed_point_comparison_table_is_exhaustive() {
    fn cmp(f: u32, a: u64, b: u64) -> bool {
        match f {
            0x200 => false,
            0x201 => a < b,
            0x202 => a == b,
            0x203 => a <= b,
            0x204 => a > b,
            0x205 => a != b,
            0x206 => a >= b,
            _ => true,
        }
    }
    for func in 0x200..=0x207u32 {
        for (av, rv) in [(0.0f32, 0.0f32), (0.25, 0.25), (0.5, 0.5), (0.25, 0.5), (0.5, 0.25), (1.0, 1.0)] {
            let text = format!(
                "gl glEnable 0xbc0\ngl glAlphaFunc {func:#x} {rv}\ngl glColor4f 1 0 0 {av}\ngl glRectf -1 -1 1 1\nglread 8 8 1 1 0x1908 0x1401 4\nglerr"
            );
            let out = gl_law_run(&text);
            let a = (av * 255.0 + 0.5).floor() as u64;
            let r = (rv * 255.0).floor() as u64;
            let px = if cmp(func, a, r) { "read ff0000ff" } else { "read 000000ff" };
            assert_eq!(&out[1..], [px, "glerr 0"], "alpha func {func:#x} a {av} r {rv}");
        }
    }
}

/// glStencilFunc stores the comparison function, clamps the reference into the eight stencil
/// bits, and keeps only the low eight mask bits.
#[test]
fn stencil_func_store_table_is_exact() {
    for func in 0x200..=0x207u32 {
        let out = gl_law_run(&format!("gl glStencilFunc {func:#x} 0 0\nglget i 0xbc1 1\nglget i 0xbc2 1\nglerr"));
        assert_eq!(&out[1..], [format!("get bc1 = 519"), "get bc2 = 0".to_string(), "glerr 0".to_string()]);
        let out = gl_law_run(&format!("gl glStencilFunc {func:#x} 0 0\nglget i 0xb92 1\nglerr"));
        assert_eq!(&out[1..], [format!("get b92 = {func}"), "glerr 0".to_string()]);
    }
    for (input, stored) in [("-1", 0), ("0", 0), ("17", 17), ("255", 255), ("256", 255), ("2147483647", 255)] {
        let out = gl_law_run(&format!("gl glStencilFunc 0x207 {input} 0\nglget i 0xb97 1\nglerr"));
        assert_eq!(&out[1..], [format!("get b97 = {stored}"), "glerr 0".to_string()], "stencil ref {input}");
    }
    for (input, stored) in [(0u32, 0), (1, 1), (0x80, 0x80), (0xff, 0xff), (0x100, 0), (0xffff_ff80, 0x80), (0xffff_ffff, 0xff)] {
        let out = gl_law_run(&format!("gl glStencilFunc 0x207 0 {input}\nglget i 0xb93 1\nglerr"));
        assert_eq!(&out[1..], [format!("get b93 = {stored}"), "glerr 0".to_string()], "stencil mask {input:#x}");
    }
}

/// glPolygonOffset records factor and units exactly as float32 state, and GL_POLYGON_BIT restores
/// them through the attribute stack.
#[test]
fn polygon_offset_state_is_exact_and_restored() {
    for (factor, units, fb, ub) in [
        ("0", "0", "00000000", "00000000"),
        ("0.5", "-2", "3f000000", "c0000000"),
        ("-0.25", "3.5", "be800000", "40600000"),
    ] {
        let out = gl_law_run(&format!("gl glPolygonOffset {factor} {units}\nglget f 0x8038 1\nglget f 0x2a00 1\nglerr"));
        assert_eq!(&out[1..], [format!("get 8038 = {fb}"), format!("get 2a00 = {ub}"), "glerr 0".to_string()]);
    }
    let out = gl_law_run(concat!(
        "gl glPolygonOffset 0.5 -2\n",
        "gl glPushAttrib 0x8\n",
        "gl glPolygonOffset -0.25 3.5\n",
        "gl glPopAttrib\n",
        "glget f 0x8038 1\nglget f 0x2a00 1\nglerr"
    ));
    assert_eq!(&out[1..], ["get 8038 = 3f000000", "get 2a00 = c0000000", "glerr 0"]);
}

/// generated texture names are the lowest contiguous free run, are not textures until bound,
/// and deletion frees names while unbinding a deleted bound texture.
#[test]
fn texture_name_lifecycle_is_exact() {
    let out = gl_law_run(concat!(
        "glgentex 3\n",
        "glistex 1\n",
        "gl glBindTexture 0xde1 1\n",
        "glistex 1\n",
        "glget i 0x8069 1\n",
        "gldeltex 1 7\n",
        "glistex 1\n",
        "glistex 2\n",
        "glget i 0x8069 1\n",
        "glgentex 2\n",
        "gldeltex 2 3\n",
        "glgentex 2\n",
        "glerr"
    ));
    assert_eq!(&out[1..], [
        "tex 1 2 3", "istex 0", "istex 1", "get 8069 = 1",
        "istex 0", "istex 0", "get 8069 = 0", "tex 4 5", "tex 1 2", "glerr 0",
    ]);
}

/// glBindTexture creates an unknown nonzero name with the target's defaults, rejects the same
/// name at the other target, and binds name zero as the target's default texture.
#[test]
fn texture_binding_target_table_is_exact() {
    for (target, query) in [(0xde0u32, 0x8068u32), (0xde1, 0x8069)] {
        let out = gl_law_run(&format!("gl glBindTexture {target:#x} 7\nglistex 7\nglget i {query:#x} 1\nglerr"));
        assert_eq!(&out[1..], vec!["istex 1".to_string(), format!("get {query:x} = 7"), "glerr 0".to_string()]);
        let out = gl_law_run(&format!("gl glBindTexture {target:#x} 7\ngl glBindTexture {target:#x} 0\nglget i {query:#x} 1\nglerr"));
        assert_eq!(&out[1..], vec![format!("get {query:x} = 0"), "glerr 0".to_string()]);
    }
    let out = gl_law_run(concat!(
        "gl glBindTexture 0xde1 7\n",
        "gl glBindTexture 0xde0 7\n",
        "glget i 0x8068 1\nglget i 0x8069 1\nglerr\n",
        "glistex 7\nglerr"
    ));
    assert_eq!(&out[1..], ["get 8068 = 0", "get 8069 = 7", "glerr 502", "istex 1", "glerr 0"]);
}

/// Texture filtering is exact on the finite coordinate, size, wrap, border, rho², and mipmap
/// lattice. NEAREST and LINEAR index selection, linear weights in their measured association
/// order, rho² from neighboring homogeneous coordinates, the piecewise-linear half log2, the
/// magnification constants, nearest-mipmap transition bits, level clamping, and between-level
/// interpolation are checked bit-for-bit. The whole mantissa domain is exhaustively checked at
/// exponent zero of the piecewise-linear log, and the raster filter lattice includes 1D and 2D
/// levels with and without borders.
#[test]
fn texture_filtering_and_mipmap_selection_are_exact() {
    use kikizake::model::opengl::tex::{Base, Level, Store};
    use kikizake::model::opengl::texdraw::{index, log2_half, pair, rho2, sample_texture_filter, Stq, Wrap};
    use kikizake::model::opengl::tri;

    const NEAREST: u32 = 0x2600;
    const LINEAR: u32 = 0x2601;
    const MIP_NN: u32 = 0x2700;
    const MIP_LN: u32 = 0x2701;
    const MIP_NL: u32 = 0x2702;
    const MIP_LL: u32 = 0x2703;
    const CLAMP: u32 = 0x2900;
    const REPEAT: u32 = 0x2901;

    fn mask(n: u32) -> i64 { i64::from(n.saturating_sub(1)) }
    fn index_ref(s: f32, n: u32, wrap: Wrap) -> i64 {
        let nf = tri::float(i64::from(n));
        match wrap {
            Wrap::Repeat if s >= 0.0 => tri::trunc(s * nf) & mask(n),
            Wrap::Repeat => mask(n).saturating_sub(tri::trunc(-s * nf) & mask(n)),
            Wrap::Clamp if s >= 1.0 => mask(n),
            Wrap::Clamp if s <= 0.0 => 0,
            Wrap::Clamp => tri::trunc(s * nf),
        }
    }
    fn pair_ref(s: f32, n: u32, wrap: Wrap) -> (i64, i64, f32) {
        let nf = tri::float(i64::from(n));
        let s = match wrap { Wrap::Clamp => s.clamp(0.0, 1.0), Wrap::Repeat => s };
        let u = s * nf - 0.5;
        let i0 = tri::trunc(u.floor());
        let a = u - tri::float(i0);
        match wrap {
            Wrap::Repeat => (i0 & mask(n), i0.saturating_add(1) & mask(n), a),
            Wrap::Clamp => (i0, i0.saturating_add(1), a),
        }
    }
    fn level(inner_w: u32, inner_h: u32, border: u32, one_d: bool, seed: u32) -> Level {
        let width = inner_w + border * 2;
        let height = if one_d { 1 } else { inner_h + border * 2 };
        let mut texels = Vec::new();
        for j in 0..height {
            for i in 0..width {
                let u = |a: u32, b: u32, m: u32| ((a * i + b * j + seed) % m) as f32 / m as f32;
                texels.push([u(1, 3, 17), u(3, 5, 19), u(5, 7, 23), u(7, 11, 29)]);
            }
        }
        Level { width, height, border, ifmt: 4, base: Base::Rgba, store: Store::Bytes, texels }
    }
    fn inner_ref(l: &Level, one_d: bool) -> (u32, u32) {
        let b2 = l.border.saturating_mul(2);
        (l.width.saturating_sub(b2), if one_d { 1 } else { l.height.saturating_sub(b2) })
    }
    fn fetch_ref(level: &Level, border: [f32; 4], one_d: bool, i: i64, j: i64) -> [f32; 4] {
        let b = i64::from(level.border);
        let (ci, cj) = (i.saturating_add(b), if one_d { 0 } else { j.saturating_add(b) });
        (match (u32::try_from(ci).ok(), u32::try_from(cj).ok()) {
            (Some(x), Some(y)) if x < level.width && y < level.height => level.texel(x, y),
            _ => None,
        }).unwrap_or(border)
    }
    fn nearest_ref(levels: &[Level], leveli: usize, border: [f32; 4], one_d: bool, wrap: [Wrap; 2], s: f32, t: f32) -> [f32; 4] {
        let l = levels.get(leveli).or(levels.last()).unwrap();
        let (w, h) = inner_ref(l, one_d);
        let i = index_ref(s, w, wrap[0]);
        let j = if one_d { 0 } else { index_ref(t, h, wrap[1]) };
        fetch_ref(l, border, one_d, i, j)
    }
    fn linear_ref(levels: &[Level], leveli: usize, border: [f32; 4], one_d: bool, wrap: [Wrap; 2], s: f32, t: f32) -> [f32; 4] {
        let l = levels.get(leveli).or(levels.last()).unwrap();
        let (w, h) = inner_ref(l, one_d);
        let (i0, i1, a) = pair_ref(s, w, wrap[0]);
        let (j0, j1, b) = if one_d { (0, 0, 0.0) } else { pair_ref(t, h, wrap[1]) };
        let t00 = fetch_ref(l, border, one_d, i0, j0);
        let t10 = fetch_ref(l, border, one_d, i1, j0);
        let t01 = fetch_ref(l, border, one_d, i0, j1);
        let t11 = fetch_ref(l, border, one_d, i1, j1);
        let (w00, w10, w01, w11) = ((1.0 - b) * (1.0 - a), (1.0 - b) * a, (1.0 - a) * b, b * a);
        std::array::from_fn(|k| {
            let at = |v: [f32; 4]| v.get(k).copied().unwrap_or(0.0);
            ((w10 * at(t10) + w00 * at(t00)) + w01 * at(t01)) + w11 * at(t11)
        })
    }
    fn in_level_ref(levels: &[Level], leveli: usize, linear: bool, border: [f32; 4], one_d: bool, wrap: [Wrap; 2], s: f32, t: f32) -> [f32; 4] {
        if linear { linear_ref(levels, leveli, border, one_d, wrap, s, t) } else { nearest_ref(levels, leveli, border, one_d, wrap, s, t) }
    }
    fn log2_ref(v: f32) -> f32 {
        if v.to_bits() == 0 { return 0.0; }
        let bits = v.to_bits();
        let e = tri::float(i64::from((bits >> 23) & 0xff)) - 127.0;
        let m = f32::from_bits((bits & 0x007f_ffff) | 0x3f80_0000);
        0.5 * (e + (m - 1.0))
    }
    fn sample_ref(levels: &[Level], min: u32, mag: u32, wrap: [Wrap; 2], border: [f32; 4], one_d: bool, s: f32, t: f32, rho: Option<f32>) -> [f32; 4] {
        let mag_linear = mag == LINEAR;
        let Some(rho) = rho else { return in_level_ref(levels, 0, mag_linear, border, one_d, wrap, s, t); };
        let mip = matches!(min, MIP_NN | MIP_LN | MIP_NL | MIP_LL);
        let between = matches!(min, MIP_NL | MIP_LL);
        let linear = matches!(min, MIP_LN | MIP_LL);
        let c = if mag_linear && matches!(min, MIP_NN | MIP_LN) { 2.0 } else { 1.0 };
        if rho <= c { return in_level_ref(levels, 0, mag_linear, border, one_d, wrap, s, t); }
        if !mip { return in_level_ref(levels, 0, min == LINEAR, border, one_d, wrap, s, t); }
        let lambda = log2_ref(rho);
        let p = levels.len().saturating_sub(1);
        if !between {
            let d = if lambda <= 0.5 { 0 } else { usize::try_from(tri::trunc(lambda + f32::from_bits(0x3eff_f972))).unwrap_or(0).min(p) };
            return in_level_ref(levels, d, linear, border, one_d, wrap, s, t);
        }
        let hi = tri::trunc(lambda).saturating_add(1);
        match usize::try_from(hi).ok().filter(|h| *h <= p) {
            None => in_level_ref(levels, p, linear, border, one_d, wrap, s, t),
            Some(hi) => {
                let f = lambda - lambda.floor();
                let a = in_level_ref(levels, hi.saturating_sub(1), linear, border, one_d, wrap, s, t);
                let b = in_level_ref(levels, hi, linear, border, one_d, wrap, s, t);
                std::array::from_fn(|k| a.get(k).copied().unwrap_or(0.0) * (1.0 - f) + b.get(k).copied().unwrap_or(0.0) * f)
            }
        }
    }
    fn rho_ref(c: &Stq, w0: f32, h0: f32) -> f32 {
        let [s, t, q] = c.at;
        if q.to_bits() & 0x7fff_ffff == 0 { return 0.0; }
        let ([dsdx, dtdx, dqdx], [dsdy, dtdy, dqdy]) = (c.dx, c.dy);
        let (a, b) = (1.0 / (q - dqdx), 1.0 / (q + dqdx));
        let dsx = ((s + dsdx) * b - (s - dsdx) * a) * w0;
        let dtx = ((t + dtdx) * b - (t - dtdx) * a) * h0;
        let rx = dtx * dtx + dsx * dsx;
        let (c1, d) = (1.0 / (q + dqdy), 1.0 / (q - dqdy));
        let dsy = ((s + dsdy) * c1 - (s - dsdy) * d) * w0;
        let dty = ((t + dtdy) * c1 - (t - dtdy) * d) * h0;
        let ry = dty * dty + dsy * dsy;
        rx.max(ry) * 0.25
    }
    fn bits(v: [f32; 4]) -> [u32; 4] { v.map(f32::to_bits) }
    fn next_up(v: f32) -> f32 { f32::from_bits(v.to_bits() + 1) }
    fn next_down(v: f32) -> f32 { f32::from_bits(v.to_bits() - 1) }

        let coords = [-2.25f32, -1.0, -0.375, 0.0, 0.125, 0.5, 0.875, 1.0, 1.375, 3.25];
        for n in [1u32, 2, 4, 8, 16, 1024] {
            for wrap in [Wrap::Repeat, Wrap::Clamp] {
                for &s in &coords {
                    assert_eq!(index(s, n, wrap), index_ref(s, n, wrap), "index {s} {n} {wrap:?}");
                    let (a, b, f) = pair(s, n, wrap);
                    let (ar, br, fr) = pair_ref(s, n, wrap);
                    assert_eq!((a, b, f.to_bits()), (ar, br, fr.to_bits()), "pair {s} {n} {wrap:?}");
                }
            }
        }

        assert_eq!(log2_half(0.0).to_bits(), 0);
        for e in [0u32, 1, 64, 126, 127, 128, 192, 254] {
            for m in [0u32, 1, 2, 0x3f_ffff, 0x40_0000, 0x7f_fffe, 0x7f_ffff] {
                let v = f32::from_bits((e << 23) | m);
                assert_eq!(log2_half(v).to_bits(), log2_ref(v).to_bits(), "log {e} {m}");
            }
        }
        for m in 0..0x80_0000u32 {
            let v = f32::from_bits((127 << 23) | m);
            assert_eq!(log2_half(v).to_bits(), log2_ref(v).to_bits(), "log exhaustive mantissa {m}");
        }

        let vals = [-0.75f32, 0.125, 1.25];
        let ds = [-0.25f32, 0.0, 0.375];
        let qs = [0.5f32, 1.0, -2.0];
        let mut cases = 0;
        for &q in &qs {
            for n in 0..6561usize {
                let digit = |shift: usize, vals: &[f32; 3]| vals[(n / 3usize.pow(shift as u32)) % 3];
                let stq = Stq {
                    at: [digit(0, &vals), digit(1, &vals), q],
                    dx: [digit(2, &ds), digit(3, &ds), digit(4, &ds)],
                    dy: [digit(5, &ds), digit(6, &ds), digit(7, &ds)],
                };
                for &(w, h) in &[(4.0, 4.0), (8.0, 1.0), (16.0, 8.0)] {
                    assert_eq!(rho2(&stq, w, h).to_bits(), rho_ref(&stq, w, h).to_bits(), "rho {stq:?} {w}/{h}");
                    cases += 1;
                }
            }
        }
        assert_eq!(cases, 59049);
        for q in [0.0f32, -0.0] {
            let stq = Stq { at: [1.0, 1.0, q], dx: [0.25; 3], dy: [0.5; 3] };
            assert_eq!(rho2(&stq, 8.0, 8.0).to_bits(), 0);
        }

        let border_color = [0.125, 0.5, 0.75, 0.875];
        let mut rhos = vec![0.0f32, 0.5, next_down(1.0), 1.0, next_up(1.0), next_down(2.0), 2.0, next_up(2.0), 3.0, 4.0, next_up(4.0), 8.0, next_up(8.0), 16.0, 64.0, 1024.0];
        rhos.push(f32::from_bits((127 << 23) | 0x400000));
        for bits in [0x4000_0346u32, 0x4000_0347, 0x4100_0345, 0x4100_0346, 0x4200_0345, 0x4200_0346, 0x4300_0345, 0x4300_0346] {
            rhos.push(f32::from_bits(bits));
        }
        let mut sampled = 0;
        for one_d in [false, true] {
            for border in [0u32, 1] {
                let levels: Vec<Level> = [8u32, 4, 2, 1].iter().enumerate().map(|(k, &w)| {
                    level(w, if one_d { 1 } else { w }, border, one_d, (k as u32) * 7 + border * 3 + u32::from(one_d))
                }).collect();
                for ws in [Wrap::Repeat, Wrap::Clamp] {
                    for wt in [Wrap::Repeat, Wrap::Clamp] {
                        let wu = [ws, wt];
                        let wu_num = [match ws { Wrap::Repeat => REPEAT, Wrap::Clamp => CLAMP }, match wt { Wrap::Repeat => REPEAT, Wrap::Clamp => CLAMP }];
                        for min in [NEAREST, LINEAR, MIP_NN, MIP_LN, MIP_NL, MIP_LL] {
                            for mag in [NEAREST, LINEAR] {
                                for &s in &coords {
                                    for &t in &coords {
                                        for rho in rhos.iter().copied().map(Some).chain([None]) {
                                            let got = sample_texture_filter(&levels, min, mag, wu_num, border_color, one_d, s, t, rho).unwrap();
                                            let want = sample_ref(&levels, min, mag, wu, border_color, one_d, s, t, rho);
                                            assert_eq!(bits(got), bits(want), "sample {one_d}/{border}/{ws:?}/{wt:?}/{min}/{mag}/{s}/{t}/{rho:?}");
                                            sampled += 1;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(sampled, 499200);
    }

/// Fast textured spans are exact as a fixed-point routine and as a finite dispatch table. The
/// byte-product lattice is exhaustive; the smooth 16.16 carry threshold is exhaustive; controlled
/// end-to-end frames check the texture, environment, and blend wiring; and every fast-path
/// rejection in GL.RASTER.TEXTURE.FAST is checked against an independently written table.
#[test]
fn fast_textured_spans_are_exact() {
    use kikizake::model::opengl::tex::{Base, Level, Store, Target};
    use kikizake::model::opengl::texdraw::FastRoutine;
    use kikizake::model::opengl::{Ctx, Pfd};

    const MODULATE: u32 = 0x2100;
    const DECAL: u32 = 0x2101;
    const ENV_BLEND: u32 = 0x0be2;
    const REPLACE: u32 = 0x1e01;
    const NEAREST: u32 = 0x2600;
    const LINEAR: u32 = 0x2601;
    const CLAMP: u32 = 0x2900;
    const FLAT: u32 = 0x1d00;
    const SMOOTH: u32 = 0x1d01;
    const DITHER: u32 = 0xbd0;
    const DEPTH_TEST: u32 = 0xb71;
    const LESS: u32 = 0x201;
    const LEQUAL: u32 = 0x203;
    const NICEST: u32 = 0x1102;

    // The byte products are exhaustive. Flat colors use their exact 16.16 byte; smooth colors
    // add 0x80 before that byte is taken. REPLACE with dither is modulation by flat 255.
    let product = |h: i64, l: i64| h * l >> 8;
    for c in 0i64..256 {
        for t in 0i64..256 {
            assert_eq!(FastRoutine::Modulate { smooth: false }.channel(c << 16, t), product(c, t), "flat {c}/{t}");
            assert_eq!(FastRoutine::Replace255.channel(0, t), product(255, t), "replace {t}");
            assert_eq!(FastRoutine::Copy.channel(0, t), t, "copy {t}");
        }
    }
    // In 16.16 arithmetic the smooth bias carries into the color byte exactly when the low
    // sixteen bits reach 0xff80. The byte extractor keeps only bits 16..23, so this 2^24-point
    // lattice is the whole smooth input domain up to the bits the extractor discards.
    let mut smooth_cases = 0usize;
    for c in 0i64..256 {
        for low in 0i64..0x1_0000 {
            let biased = FastRoutine::Modulate { smooth: true }.channel((c << 16) + low, 200);
            let byte = c.wrapping_add(i64::from(low >= 0xff80)) & 0xff;
            assert_eq!(biased, product(byte, 200), "smooth byte c{c} low{low:04x}");
            smooth_cases += 1;
        }
    }
    assert_eq!(smooth_cases, 0x100_0000);
    assert_eq!(FastRoutine::Modulate { smooth: false }.channel(0x1234_5678, 200), product(0x34, 200));

    // End to end, texture seed 1 is the controlled RGBA texel 21 01 c5 4f. A flat triangle's
    // interior must be exactly the independent byte-product result. Pixel 20 is inside it.
    let pixel = |out: &[String], p: usize| {
        let hex = out.iter().find_map(|line| line.strip_prefix("read ")).unwrap();
        hex[p * 8..p * 8 + 8].to_string()
    };
    let frame = |mode: u32, extra: &str| {
        gl_law_run(&format!(concat!(
            "gl glMatrixMode 0x1701\ngl glLoadIdentity\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\n",
            "gltex 3553 0 4 1 1 0 6408 5121 1 16\ngl glTexParameteri 3553 10241 9728\ngl glTexParameteri 3553 10240 9728\ngl glEnable 3553\n",
            "gl glShadeModel 0x1d00\n",
            "{extra}gl glTexEnvi 8960 8704 {mode}\n",
            "gl glBegin 4\ngl glColor4ub 200 100 50 200\ngl glTexCoord2f 0 0\ngl glVertex2f 0 0\n",
            "gl glColor4ub 200 100 50 200\ngl glTexCoord2f 0 0\ngl glVertex2f 15 0\n",
            "gl glColor4ub 200 100 50 200\ngl glTexCoord2f 0 0\ngl glVertex2f 0 15\ngl glEnd\n",
            "glread 0 0 16 16 0x1908 0x1401 1024\nglerr"
        ), extra = extra, mode = mode))
    };
    let tex = [33i64, 1, 197, 79];
    let color = [200i64, 100, 50, 200];
    let source: Vec<i64> = (0..3).map(|k| product(color[k], tex[k])).collect();
    let hex8 = |rgb: [i64; 3]| format!("{:02x}{:02x}{:02x}ff", rgb[0], rgb[1], rgb[2]);
    let out = frame(MODULATE, "");
    assert_eq!(pixel(&out, 20), hex8([source[0], source[1], source[2]]), "flat modulate frame");
    let out = frame(REPLACE, "");
    assert_eq!(pixel(&out, 20), hex8([product(255, tex[0]), product(255, tex[1]), product(255, tex[2])]), "dithered replace frame");
    let out = frame(REPLACE, "gl glDisable 0xbd0\n");
    assert_eq!(pixel(&out, 20), hex8([tex[0], tex[1], tex[2]]), "undithered replace frame");

    // COPY of a 16 by 16 byte texture checks the stored-byte extraction on 1024 generated
    // texture bytes end to end. Seed 75 reaches all 256 byte values in those bytes. The case
    // generator's byte sequence is regenerated here rather than trusting the texture query path;
    // screen pixel (x, y) is texel (x, y) in this frame.
    let mut word = 75u32;
    let mut bytes = Vec::new();
    let mut seen = [false; 256];
    for _ in 0..1024 {
        word ^= word << 13;
        word ^= word >> 17;
        word ^= word << 5;
        let byte = word as u8;
        seen[usize::from(byte)] = true;
        bytes.push(i64::from(byte));
    }
    assert!(seen.iter().all(|v| *v));
    let out = gl_law_run(concat!(
        "gl glMatrixMode 0x1701\ngl glLoadIdentity\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\n",
        "gltex 3553 0 4 16 16 0 6408 5121 75 1024\ngl glTexParameteri 3553 10241 9728\ngl glTexParameteri 3553 10240 9728\ngl glEnable 3553\n",
        "gl glDisable 0xbd0\ngl glTexEnvi 8960 8704 0x1e01\n",
        "gl glBegin 7\n",
        "gl glTexCoord2f 0 0\ngl glVertex2f 0 0\n",
        "gl glTexCoord2f 1 0\ngl glVertex2f 16 0\n",
        "gl glTexCoord2f 1 1\ngl glVertex2f 16 16\n",
        "gl glTexCoord2f 0 1\ngl glVertex2f 0 16\n",
        "gl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr"
    ));
    for y in 0..16 {
        for x in 0..16 {
            let p = y * 16 + x;
            let want = hex8([bytes[p * 4], bytes[p * 4 + 1], bytes[p * 4 + 2]]);
            assert_eq!(pixel(&out, p), want, "copy texture byte x{x} y{y}");
        }
    }

    // In the blend path the alpha byte is the fast output alpha, here (200*79)>>8 = 61. The
    // measured clear color is 40 80 bf; the blend itself is byte products, not float interpolation.
    let blend_setup = "gl glEnable 0xbe2\ngl glBlendFunc 0x302 0x303\ngl glClearColor 0.25 0.5 0.75 1\ngl glClear 0x4000\n";
    let out = frame(MODULATE, blend_setup);
    let alpha = product(color[3], tex[3]);
    let dst = [64i64, 128, 191];
    let blended: [i64; 3] = std::array::from_fn(|k| product(255 - alpha, dst[k]) + product(alpha, source[k]));
    assert_eq!(alpha, 61);
    assert_eq!(pixel(&out, 20), hex8(blended), "fast span blend frame");

    // Fog excludes the fast routine. At eye z = 1/2 in a linear 0..1 fog the factor is 1/2;
    // the general environment is the channel-unit color times the normalized texel, then fog.
    let out = gl_law_run(concat!(
        "gl glMatrixMode 0x1701\ngl glLoadIdentity\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\n",
        "gltex 3553 0 4 1 1 0 6408 5121 1 16\ngl glTexParameteri 3553 10241 9728\ngl glTexParameteri 3553 10240 9728\ngl glEnable 3553\n",
        "gl glShadeModel 0x1d00\ngl glEnable 0xb60\ngl glFogf 0xb65 9729\ngl glFogf 0xb63 0\ngl glFogf 0xb64 1\n",
        "gl glTexEnvi 8960 8704 0x2100\n",
        "gl glBegin 4\ngl glColor4ub 200 100 50 200\ngl glTexCoord2f 0 0\ngl glVertex3f 0 0 0.5\n",
        "gl glColor4ub 200 100 50 200\ngl glTexCoord2f 0 0\ngl glVertex3f 15 0 0.5\n",
        "gl glColor4ub 200 100 50 200\ngl glTexCoord2f 0 0\ngl glVertex3f 0 15 0.5\ngl glEnd\n",
        "glread 0 0 16 16 0x1908 0x1401 1024\nglerr"
    ));
    let fogged: [i64; 3] = std::array::from_fn(|k| (color[k] as f32 * (tex[k] as f32 / 255.0) * 0.5) as i64);
    assert_eq!(fogged, [12, 0, 19]);
    assert_ne!(fogged, [source[0], source[1], source[2]]);
    assert_eq!(pixel(&out, 20), hex8(fogged), "fogged texture uses the general path");

    // A fast fragment keeps its walked depth. The two triangles have opposite depth slopes:
    // the red one wins at pixel 20 and the dark one at pixel 28, although the red one's first
    // vertex is nearer at both pixels. Using only that first depth instead of each fragment's
    // fixed-point depth is visible at pixel 28.
    let depth_tri = |red: i64, zs: [&str; 3]| {
        let xy = [(0, 0), (15, 0), (0, 15)];
        let mut text = String::from("gl glBegin 4\n");
        for k in 0..3 {
            text.push_str(&format!("gl glColor4ub {red} 100 50 200\ngl glTexCoord2f 0 0\ngl glVertex3f {} {} {}\n", xy[k].0, xy[k].1, zs[k]));
        }
        text.push_str("gl glEnd\n");
        text
    };
    let red = depth_tri(200, ["0.5", "-0.5", "0.5"]);
    let dark = depth_tri(50, ["-0.5", "0.5", "-0.5"]);
    for (first, second, order) in [(&red, &dark, "red then dark"), (&dark, &red, "dark then red")] {
        let out = gl_law_run(&format!(concat!(
            "gl glMatrixMode 0x1701\ngl glLoadIdentity\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\n",
            "gltex 3553 0 4 1 1 0 6408 5121 1 16\ngl glTexParameteri 3553 10241 9728\ngl glTexParameteri 3553 10240 9728\ngl glEnable 3553\n",
            "gl glShadeModel 0x1d00\ngl glTexEnvi 8960 8704 0x2100\ngl glClear 0x4100\ngl glEnable 0xb71\n",
            "{first}{second}glread 0 0 16 16 0x1908 0x1401 1024\nglerr"
        ), first = first, second = second));
        let depth_color = |red| [product(red, tex[0]), product(100, tex[1]), product(50, tex[2])];
        assert_eq!(pixel(&out, 20), hex8(depth_color(200)), "fast span depth red pixel {order}");
        assert_eq!(pixel(&out, 28), hex8(depth_color(50)), "fast span depth dark pixel {order}");
    }

    // Construct a minimal valid fast-path state: a complete byte RGBA texture, NEAREST/REPEAT,
    // no border, no alpha bits, 8-bit colors, full masks, and no fragment tests.
    let make = |depth: u32, alpha_bits: u32| {
        let pf = Pfd {
            flags: 0,
            ty: 0,
            color: 32,
            rgba: [(8, 16), (8, 8), (8, 0), (alpha_bits, 24)],
            accum: 0,
            accum_rgba: [0; 4],
            depth,
            stencil: 8,
        };
        let mut ctx = Ctx::new(pf, 32);
        ctx.caps.insert(0xde1, true);
        let object = ctx.tex.defaults.get_mut(Target::Two);
        object.params.min = NEAREST;
        object.params.mag = NEAREST;
        object.levels[0] = Some(Level {
            width: 4,
            height: 4,
            border: 0,
            ifmt: 4,
            base: Base::Rgba,
            store: Store::Bytes,
            texels: vec![[0.25, 0.5, 0.75, 1.0]; 16],
        });
        ctx
    };
    let choice = |ctx: &Ctx| ctx.fast_texture_routine().unwrap();

    // Every environment mode is finite. MODULATE depends only on the shade model; REPLACE and
    // DECAL-on-RGB are the dithered 255 product or an undithered copy; DECAL-on-RGBA and BLEND
    // leave the fast path.
    for base in [Base::Rgb, Base::Rgba] {
        for mode in [MODULATE, DECAL, ENV_BLEND, REPLACE] {
            for shade in [FLAT, SMOOTH] {
                for dither in [false, true] {
                    let mut ctx = make(32, 0);
                    let level = ctx.tex.defaults.get_mut(Target::Two).levels[0].as_mut().unwrap();
                    level.base = base;
                    level.ifmt = if base == Base::Rgb { 3 } else { 4 };
                    ctx.tex.env_mode = mode;
                    ctx.shade = shade;
                    ctx.caps.insert(DITHER, dither);
                    let want = match mode {
                        MODULATE => Some(FastRoutine::Modulate { smooth: shade != FLAT }),
                        REPLACE => Some(if dither { FastRoutine::Replace255 } else { FastRoutine::Copy }),
                        DECAL if base == Base::Rgb => Some(if dither { FastRoutine::Replace255 } else { FastRoutine::Copy }),
                        _ => None,
                    };
                    assert_eq!(choice(&ctx), want, "mode {mode:x} base {base:?} shade {shade:x} dither {dither}");
                }
            }
        }
    }

    // Each general-path condition is independently sufficient. Capability blockers first.
    for (name, cap) in [
        ("alpha test", 0xbc0),
        ("stencil test", 0xb90),
        ("color logic op", 0xbf2),
        ("polygon stipple", 0xb42),
    ] {
        let mut ctx = make(32, 0);
        ctx.caps.insert(cap, true);
        assert_eq!(choice(&ctx), None, "{name}");
    }
    for channel in 0..4 {
        let mut ctx = make(32, 0);
        ctx.color_mask[channel] = false;
        assert_eq!(choice(&ctx), None, "color mask channel {channel}");
    }
    for channel in 0..3 {
        let mut ctx = make(32, 0);
        ctx.pf.rgba[channel].0 = 7;
        assert_eq!(choice(&ctx), None, "color channel {channel} under 8 bits");
    }
    let ctx = make(32, 8);
    assert_eq!(choice(&ctx), None, "destination alpha bits");

    // Texture-state blockers: filtering, wrapping, border, byte storage, and defined texels.
    for min in [LINEAR, 0x2700, 0x2701, 0x2702, 0x2703] {
        let mut ctx = make(32, 0);
        ctx.tex.defaults.get_mut(Target::Two).params.min = min;
        assert_eq!(choice(&ctx), None, "min filter {min:x}");
    }
    for mag in [LINEAR, 0x2700] {
        let mut ctx = make(32, 0);
        ctx.tex.defaults.get_mut(Target::Two).params.mag = mag;
        assert_eq!(choice(&ctx), None, "mag filter {mag:x}");
    }
    for slot in 0..2 {
        let mut ctx = make(32, 0);
        let params = &mut ctx.tex.defaults.get_mut(Target::Two).params;
        if slot == 0 { params.wrap_s = CLAMP } else { params.wrap_t = CLAMP }
        assert_eq!(choice(&ctx), None, "wrap slot {slot}");
    }
    let mut ctx = make(32, 0);
    ctx.tex.defaults.get_mut(Target::Two).levels[0].as_mut().unwrap().border = 1;
    assert_eq!(choice(&ctx), None, "bordered texture");
    let mut ctx = make(32, 0);
    ctx.tex.defaults.get_mut(Target::Two).levels[0].as_mut().unwrap().store = Store::Floats;
    assert_eq!(choice(&ctx), None, "float texture storage");
    let mut ctx = make(32, 0);
    ctx.tex.defaults.get_mut(Target::Two).levels[0].as_mut().unwrap().texels[0][0] = f32::NAN;
    assert_eq!(choice(&ctx), None, "undefined texel");

    // Blending is fast only for SRC_ALPHA / ONE_MINUS_SRC_ALPHA. FRONT_AND_BACK also leaves it.
    let mut ctx = make(32, 0);
    ctx.caps.insert(ENV_BLEND, true);
    assert_eq!(choice(&ctx), None, "default blend factors");
    ctx.blend = (0x302, 0x303);
    assert_eq!(choice(&ctx), Some(FastRoutine::Modulate { smooth: true }), "fast blend factors");
    ctx.blend = (0x302, 1);
    assert_eq!(choice(&ctx), None, "additive blend factors");
    let mut ctx = make(32, 0);
    ctx.buffers[0] = 0x408;
    assert_eq!(choice(&ctx), None, "front-and-back buffer");

    // Depth is finite over the formats (0/16/32 bits), the eight comparison functions, and the
    // first hint's three values. Without GL_NICEST the fast span carries depth as any fragment
    // does; with it, only LESS/LEQUAL into at most 16 bits remain fast. A false depth mask is
    // always generic.
    for depth in [0u32, 16, 32] {
        for enabled in [false, true] {
            for func in 0x200..=0x207 {
                for hint in [0x1100, 0x1101, NICEST] {
                    let mut ctx = make(depth, 0);
                    ctx.caps.insert(DEPTH_TEST, enabled);
                    ctx.depth_func = func;
                    ctx.hints[0] = hint;
                    let shallow = matches!(func, LESS | LEQUAL) && depth <= 16;
                    let reject = depth > 0 && enabled && !shallow && hint == NICEST;
                    let want = (!reject).then_some(FastRoutine::Modulate { smooth: true });
                    assert_eq!(choice(&ctx), want, "depth {depth} enabled {enabled} func {func:x} hint {hint:x}");
                }
            }
        }
    }
    let mut ctx = make(16, 0);
    ctx.caps.insert(DEPTH_TEST, true);
    ctx.depth_mask = false;
    assert_eq!(choice(&ctx), None, "depth test without depth writes");
}

/// texture parameters have the measured defaults, accept exactly their finite filter/wrap enum
/// sets, leave rejected values unchanged, and clamp priority.
#[test]
fn texture_parameter_defaults_and_enum_tables_are_exact() {
    let out = gl_law_run(concat!(
        "gltexq param 0xde1 0x2801 i 1\n",
        "gltexq param 0xde1 0x2800 i 1\n",
        "gltexq param 0xde1 0x2802 i 1\n",
        "gltexq param 0xde1 0x2803 i 1\n",
        "gltexq param 0xde1 0x1004 f 4\n",
        "gltexq param 0xde1 0x8066 f 1\n",
        "glerr"
    ));
    assert_eq!(&out[1..], ["texq 9986", "texq 9729", "texq 10497", "texq 10497", "texq 0 0 0 0", "texq 1", "glerr 0"]);

    for mag in [0x2600u32, 0x2601] {
        let out = gl_law_run(&format!("gl glTexParameteri 0xde1 0x2800 {mag}\ngltexq param 0xde1 0x2800 i 1\nglerr"));
        assert_eq!(&out[1..], [format!("texq {mag}"), "glerr 0".to_string()]);
    }
    for min in [0x2600u32, 0x2601, 0x2700, 0x2701, 0x2702, 0x2703] {
        let out = gl_law_run(&format!("gl glTexParameteri 0xde1 0x2801 {min}\ngltexq param 0xde1 0x2801 i 1\nglerr"));
        assert_eq!(&out[1..], [format!("texq {min}"), "glerr 0".to_string()]);
    }
    for wrap in [0x2900u32, 0x2901] {
        for p in [0x2802u32, 0x2803] {
            let out = gl_law_run(&format!("gl glTexParameteri 0xde1 {p:#x} {wrap}\ngltexq param 0xde1 {p:#x} i 1\nglerr"));
            assert_eq!(&out[1..], [format!("texq {wrap}"), "glerr 0".to_string()]);
        }
    }
    for (p, initial) in [(0x2800u32, 9729), (0x2801, 9986), (0x2802, 10497), (0x2803, 10497)] {
        let out = gl_law_run(&format!("gl glTexParameteri 0xde1 {p:#x} 0x9999\ngltexq param 0xde1 {p:#x} i 1\nglerr"));
        assert_eq!(&out[1..], [format!("texq {initial}"), "glerr 500".to_string()]);
    }
    let out = gl_law_run("gl glTexParameterf 0xde1 0x8066 2\ngltexq param 0xde1 0x8066 f 1\nglerr");
    assert_eq!(&out[1..], ["texq 1", "glerr 0"]);
    let out = gl_law_run("gl glTexParameterf 0xde1 0x8066 -1\ngltexq param 0xde1 0x8066 f 1\nglerr");
    assert_eq!(&out[1..], ["texq 0", "glerr 0"]);
}

/// texture environment accepts exactly the four mode enums, defaults to GL_MODULATE, and keeps
/// the color in byte units so readback shows the measured multiply-by-1/255 rounding.
#[test]
fn texture_environment_tables_are_exact() {
    let out = gl_law_run("gltexq env 0x2300 0x2200 i 1\ngltexq env 0x2300 0x2201 f 4\nglerr");
    assert_eq!(&out[1..], ["texq 8448", "texq 0 0 0 0", "glerr 0"]);
    for mode in [8448u32, 8449, 3042, 7681] {
        let out = gl_law_run(&format!("gl glTexEnvi 0x2300 0x2200 {mode}\ngltexq env 0x2300 0x2200 i 1\nglerr"));
        assert_eq!(&out[1..], [format!("texq {mode}"), "glerr 0".to_string()], "mode {mode}");
    }
    for bad in [0u32, 7, 7680, 7682, 0xffff_ffff] {
        let out = gl_law_run(&format!("gl glTexEnvi 0x2300 0x2200 {bad}\ngltexq env 0x2300 0x2200 i 1\nglerr"));
        assert_eq!(&out[1..], ["texq 8448".to_string(), "glerr 500".to_string()], "bad mode {bad}");
    }
    let out = gl_law_run("gltexv env 0x2300 0x2201 f 0.25 0.5 0.75 0.5\ngltexq env 0x2300 0x2201 f 4\nglerr");
    assert_eq!(&out[1..], ["texq 0.25 0.5 0.75000006 0.5", "glerr 0"]);
    let out = gl_law_run("gltexv env 0x2300 0x2201 f -1 0.25 2 1\ngltexq env 0x2300 0x2201 f 4\nglerr");
    assert_eq!(&out[1..], ["texq 0 0.25 1 1", "glerr 0"]);
}

/// texture coordinate generation defaults, mode validation, sphere-map coordinate restriction,
/// and object-plane storage follow the finite measured tables.
#[test]
fn texture_generation_tables_are_exact() {
    let out = gl_law_run(concat!(
        "gltexq gen 0x2000 0x2500 i 1\n",
        "gltexq gen 0x2000 0x2501 f 4\n",
        "gltexq gen 0x2001 0x2501 f 4\n",
        "gltexq gen 0x2002 0x2501 f 4\n",
        "glerr"
    ));
    assert_eq!(&out[1..], ["texq 9216", "texq 1 0 0 0", "texq 0 1 0 0", "texq 0 0 0 0", "glerr 0"]);

    for coord in 0x2000..=0x2003u32 {
        for mode in [0x2400u32, 0x2401] {
            let out = gl_law_run(&format!("gl glTexGeni {coord:#x} 0x2500 {mode}\ngltexq gen {coord:#x} 0x2500 i 1\nglerr"));
            assert_eq!(&out[1..], [format!("texq {mode}"), "glerr 0".to_string()]);
        }
    }
    for coord in [0x2000u32, 0x2001] {
        let out = gl_law_run(&format!("gl glTexGeni {coord:#x} 0x2500 0x2402\ngltexq gen {coord:#x} 0x2500 i 1\nglerr"));
        assert_eq!(&out[1..], ["texq 9218".to_string(), "glerr 0".to_string()]);
    }
    for coord in [0x2002u32, 0x2003] {
        let out = gl_law_run(&format!("gl glTexGeni {coord:#x} 0x2500 0x2402\ngltexq gen {coord:#x} 0x2500 i 1\nglerr"));
        assert_eq!(&out[1..], ["texq 9216".to_string(), "glerr 500".to_string()]);
    }
    for bad in [0u32, 0x2403, 0xffff_ffff] {
        let out = gl_law_run(&format!("gl glTexGeni 0x2000 0x2500 {bad}\ngltexq gen 0x2000 0x2500 i 1\nglerr"));
        assert_eq!(&out[1..], ["texq 9216".to_string(), "glerr 500".to_string()]);
    }
    let out = gl_law_run("gltexv gen 0x2000 0x2501 f 0.125 -0.5 2 -0\ngltexq gen 0x2000 0x2501 f 4\nglerr");
    assert_eq!(&out[1..], ["texq 0.125 -0.5 2 -0", "glerr 0"]);
}

/// empty texture levels answer the measured width/height/internal-format/border/component-size
/// table for every valid mip level.
#[test]
fn empty_texture_level_query_table_is_exhaustive() {
    for target in [0xde0u32, 0xde1] {
        for level in 0..11 {
            let mut text = String::new();
            let mut want = Vec::new();
            for p in [0x1000u32, 0x1001, 0x1003, 0x1005, 0x805c, 0x805d, 0x805e, 0x805f, 0x8060, 0x8061] {
                text.push_str(&format!("gltexq level {target:#x} {level} {p:#x} i 1\n"));
                let v = if p == 0x1003 { 1 } else { 0 };
                want.push(format!("texq {v}"));
            }
            text.push_str("glerr");
            want.push("glerr 0".to_string());
            let out = gl_law_run(&text);
            assert_eq!(&out[1..], want, "target {target:#x} level {level}");
        }
    }
}

/// texture image/subimage/parameter/environment/generation errors are reported in the measured
/// validation order, including level bounds, size rules, refused formats/types, and begin/end.
#[test]
fn texture_error_table_is_exact() {
    let out = gl_law_run(concat!(
        "gltex 3553 0 4 3 2 0 6408 5121 1 128\nglerr\n",
        "gltex 3553 0 4 4 2 2 6408 5121 1 128\nglerr\n",
        "gltex 3553 -1 4 4 2 0 6408 5121 1 128\nglerr\n",
        "gltex 3553 11 4 4 2 0 6408 5121 1 128\nglerr\n",
        "gltex 3554 0 4 4 2 0 6408 5121 1 128\nglerr\n",
        "gltex 3553 0 5 4 2 0 6408 5121 1 128\nglerr\n",
        "gltex 3553 0 4 4 2 0 6402 5121 1 128\nglerr\n",
        "gltex 3553 0 4 4 2 0 6408 6656 1 128\nglerr\n",
        "gltex 3553 0 4 2048 1 0 6408 5121 1 128\nglerr\n",
        "gltex 3553 0 4 6 6 1 6408 5121 1 128\nglerr\n",
        "gltex 3553 0 4 0 0 0 6408 5121 1 128\nglerr\n",
        "gltex 3553 0 4 4 4 0 0x1908 0x1401 1 64\n",
        "gltexsub 3553 0 2 2 4 4 0x1908 0x1401 2 64\nglerr\n",
        "gltexsub 3553 0 -1 0 1 1 0x1908 0x1401 2 4\nglerr\n",
        "gltexsub 3553 1 0 0 1 1 0x1908 0x1401 2 4\nglerr\n",
        "gl glTexParameteri 3553 10241 7\nglerr\n",
        "gl glTexEnvi 8960 8704 7\nglerr\n",
        "gl glTexGeni 8192 9472 7\nglerr\n",
        "gl glBegin 7\n",
        "gltex 3553 0 4 4 4 0 0x1908 0x1401 1 64\n",
        "glerr\n",
        "gl glEnd\n",
        "glerr"
    ));
    assert_eq!(&out[1..], [
        "glerr 501", "glerr 501", "glerr 501", "glerr 501", "glerr 500", "glerr 500", "glerr 500", "glerr 500",
        "glerr 501", "glerr 0", "glerr 0", "glerr 501", "glerr 501", "glerr 501", "glerr 500", "glerr 500", "glerr 500",
        "glerr 502 502 502 502 502 502 502 502", "glerr 502",
    ]);
}

/// every non-paletted internal texture format has the measured base storage and component-size
/// table: byte RGB/RGBA8 forms, float wide RGB/RGBA forms, and float luminance/alpha/intensity.
#[test]
fn texture_internal_format_component_table_is_exhaustive() {
    let mut formats = vec![];
    formats.extend([1, 0x1909].into_iter().chain(0x803f..=0x8042).map(|x| (x, [0, 0, 0, 0, 24, 0])));
    formats.extend([2, 0x190a].into_iter().chain(0x8043..=0x8048).map(|x| (x, [0, 0, 0, 24, 24, 0])));
    formats.extend([0x1906].into_iter().chain(0x803b..=0x803e).map(|x| (x, [0, 0, 0, 24, 0, 0])));
    formats.extend((0x8049..=0x804d).map(|x| (x, [0, 0, 0, 0, 0, 24])));
    formats.extend([3, 0x1907, 0x2a10].into_iter().chain(0x804f..=0x8051).map(|x| (x, [8, 8, 8, 0, 0, 0])));
    formats.extend((0x8052..=0x8054).map(|x| (x, [24, 24, 24, 0, 0, 0])));
    formats.extend([4, 0x1908].into_iter().chain(0x8055..=0x8058).map(|x| (x, [8, 8, 8, 8, 0, 0])));
    formats.extend((0x8059..=0x805b).map(|x| (x, [24, 24, 24, 24, 0, 0])));
    for (ifmt, sizes) in formats {
        let mut text = format!("gltex 3553 0 {ifmt} 1 1 0 6408 5121 1 128\ngltexq level 3553 0 0x1003 i 1\n");
        let mut want = vec![format!("texq {ifmt}")];
        for (p, v) in zip_eq([0x805c, 0x805d, 0x805e, 0x805f, 0x8060, 0x8061], sizes) {
            text.push_str(&format!("gltexq level 3553 0 {p:#x} i 1\n"));
            want.push(format!("texq {v}"));
        }
        text.push_str("glerr");
        want.push("glerr 0".to_string());
        let out = gl_law_run(&text);
        assert_eq!(&out[1..], want, "internal format {ifmt:#x}");
    }
}

/// texture residence starts false, becomes true once an image is given, unknown names truncate
/// the output flags and raise INVALID_VALUE, and priorities are clamped while unknown names skip.
#[test]
fn texture_residency_and_priority_tables_are_exact() {
    let out = gl_law_run(concat!(
        "gl glBindTexture 0xde1 1\n",
        "glresident 1\n",
        "gltex 3553 0 4 1 1 0 6408 5121 1 16\n",
        "glresident 1\n",
        "glresident 1 99 2\nglerr\nglerr"
    ));
    assert_eq!(&out[1..], ["resident 0 0", "resident 1 1", "resident 0 1 90 90", "glerr 501", "glerr 0"]);

    for (priority, want) in [("2", "texq 1"), ("-1", "texq 0"), ("0.25", "texq 0.25")] {
        let out = gl_law_run(&format!(
            "gl glBindTexture 0xde1 1\nglprio {priority} 1 99\ngl glBindTexture 0xde1 1\ngltexq param 0xde1 0x8066 f 1\nglerr"
        ));
        assert_eq!(&out[1..], [want, "glerr 0"], "priority {priority}");
    }
}

/// proxy texture images perform the normal validation and record queryable level metadata, but
/// oversize images only leave the proxy empty and real texture targets stay untouched.
#[test]
fn texture_proxy_level_table_is_exact() {
    let out = gl_law_run(concat!(
        "gltex 0x8064 0 4 8 8 0 0x1908 0x1401 21 256\nglerr\n",
        "gltexq level 0x8064 0 4096 i 1\n",
        "gltexq level 0x8064 0 4097 i 1\n",
        "gltexq level 0x8064 0 4099 i 1\n",
        "gltexq level 0x8064 0 4101 i 1\n",
        "gltexq level 0x8064 0 32860 i 1\n",
        "gltexq level 0x8064 0 32861 i 1\n",
        "gltexq level 0x8064 0 32862 i 1\n",
        "gltexq level 0x8064 0 32863 i 1\n",
        "gltexq level 0x8064 0 32864 i 1\n",
        "gltexq level 0x8064 0 32865 i 1\n",
        "gltex 0x8064 0 4 2048 8 0 0x1908 0x1401 21 256\nglerr\n",
        "gltexq level 0x8064 0 4096 i 1\n",
        "gltex 0x8063 0 4 8 1 0 0x1908 0x1401 21 32\nglerr\n",
        "gltexq level 0x8063 0 4096 i 1\n",
        "gltexq level 3553 0 4096 i 1\n",
        "glerr"
    ));
    assert_eq!(&out[1..], [
        "glerr 0",
        "texq 8", "texq 8", "texq 4", "texq 0", "texq 8", "texq 8", "texq 8", "texq 8", "texq 0", "texq 0",
        "glerr 0", "texq 0", "glerr 500", "texq 0", "texq 0", "glerr 0",
    ]);
}

/// glGetTexImage reads each base texture format back as RGBA with luminance in red, alpha in
/// alpha, intensity as red, and byte channels preserved through the round trip.
#[test]
fn texture_getimage_base_format_table_is_exact() {
    for (ifmt, format, bpp, kind) in [
        (0x1909u32, 0x1909u32, 1usize, "luminance"),
        (0x8042, 0x1909, 1, "luminance16"),
        (0x190a, 0x190a, 2, "luminance-alpha"),
        (0x1906, 0x1906, 1, "alpha"),
        (0x8049, 0x1909, 1, "intensity"),
        (0x1907, 0x1907, 3, "rgb"),
        (0x1908, 0x1908, 4, "rgba"),
    ] {
        let seed = 31i64;
        let n = 4 * bpp;
        let input = generated_bytes(seed, n);
        let mut px = String::new();
        for i in 0..4 {
            let at = i * bpp;
            let (r, g, b, a) = match kind {
                "luminance" | "luminance16" | "intensity" => (input[at], 0, 0, 255),
                "luminance-alpha" => (input[at], 0, 0, input[at + 1]),
                "alpha" => (0, 0, 0, input[at]),
                "rgb" => (input[at], input[at + 1], input[at + 2], 255),
                _ => (input[at], input[at + 1], input[at + 2], input[at + 3]),
            };
            px.push_str(&format!("{r:02x}{g:02x}{b:02x}{a:02x}"));
        }
        let text = format!(
            "gl glPixelStorei 0xcf5 1
gltex 3553 0 {ifmt} 2 2 0 {format} 5121 {seed} 64
glteximg 3553 0 0x1908 0x1401 16
glerr"
        );
        let out = gl_law_run(&text);
        assert_eq!(&out[1..], [format!("read {px}"), "glerr 0".to_string()], "format {kind}");
    }
}

/// glPopAttrib restores the state saved under each attribute group and leaves groups outside the
/// pushed mask changed.
#[test]
fn attribute_pop_restores_group_state() {
    let out = gl_law_run(concat!(
        "gl glColor4f 0.25 0.5 0.75 1\n",
        "gl glPointSize 2\ngl glLineWidth 2\ngl glPolygonOffset 0.5 -2\n",
        "gl glPixelTransferf 0xd14 0.5\n",
        "gl glShadeModel 0x1d00\n",
        "gl glFogf 0xb62 0.5\ngl glClearDepth 0.25\ngl glClearAccum 0.25 0.5 0.75 1\ngl glClearStencil 7\n",
        "gl glViewport 1 2 8 8\ngl glMatrixMode 0x1701\n",
        "gl glClearColor 0.25 0.5 0.75 1\ngl glHint 0xc50 0x1102\ngl glScissor 1 1 2 2\n",
        "gl glTexEnvi 0x2300 0x2200 0x1e01\ngl glListBase 5\ngl glEnable 0xbc0\n",
        "gl glPushAttrib 0xfffff\n",
        "gl glColor4f 1 1 1 1\ngl glPointSize 5\ngl glLineWidth 5\ngl glPolygonOffset 2 2\n",
        "gl glPixelTransferf 0xd14 2\ngl glShadeModel 0x1d01\ngl glFogf 0xb62 1\ngl glClearDepth 1\n",
        "gl glClearAccum 1 1 1 1\ngl glClearStencil 9\ngl glViewport 0 0 16 16\ngl glMatrixMode 0x1700\n",
        "gl glClearColor 1 1 1 1\ngl glHint 0xc50 0x1100\ngl glScissor 0 0 16 16\n",
        "gl glTexEnvi 0x2300 0x2200 0x2100\ngl glListBase 9\ngl glDisable 0xbc0\n",
        "gl glPopAttrib\n",
        "glget f 0xb00 4\nglget f 0xb11 1\nglget f 0xb21 1\nglget f 0x8038 1\nglget f 0x2a00 1\n",
        "glget f 0xd14 1\nglget i 0xb54 1\nglget f 0xb62 1\nglget f 0xb73 1\nglget f 0xb80 4\n",
        "glget i 0xb91 1\nglget i 0xba2 4\nglget i 0xba0 1\nglget f 0xc22 4\nglget i 0xc50 1\n",
        "glget i 0xc10 4\ngltexq env 0x2300 0x2200 i 1\nglget i 0xb32 1\nglget i 0xbc0 1\nglerr"
    ));
    assert_eq!(&out[1..], [
        "get b00 = 3e800000 3f000000 3f400000 3f800000",
        "get b11 = 40000000", "get b21 = 40000000", "get 8038 = 3f000000", "get 2a00 = c0000000",
        "get d14 = 3f000000", "get b54 = 7424", "get b62 = 3f000000", "get b73 = 3e800000",
        "get b80 = 3e800000 3f000000 3f400000 3f800000", "get b91 = 7", "get ba2 = 1 2 8 8", "get ba0 = 5889",
        "get c22 = 3e800000 3f000000 3f400000 3f800000", "get c50 = 4354", "get c10 = 1 1 2 2",
        "texq 7681", "get b32 = 5", "get bc0 = 1", "glerr 0",
    ]);

    let out = gl_law_run(concat!(
        "gl glPointSize 2\ngl glPolygonOffset 0.5 -2\ngl glPushAttrib 0x8\n",
        "gl glPointSize 5\ngl glPolygonOffset 2 2\ngl glPopAttrib\n",
        "glget f 0xb11 1\nglget f 0x8038 1\nglerr"
    ));
    assert_eq!(&out[1..], ["get b11 = 40a00000", "get 8038 = 3f000000", "glerr 0"]);
}

/// glTexSubImage2D replaces exactly the requested rectangle in row order and rejects rectangles
/// past the level without changing it.
#[test]
fn texture_subimage_replacement_table_is_exact() {
    let base = generated_bytes(10, 64);
    let sub = generated_bytes(20, 16);
    let mut texel = base.clone();
    for row in 0..2 {
        for col in 0..2 {
            let dst = ((row + 1) * 4 + col + 1) * 4;
            let src = (row * 2 + col) * 4;
            texel[dst..dst + 4].copy_from_slice(&sub[src..src + 4]);
        }
    }
    let hex: String = texel.iter().map(|x| format!("{x:02x}")).collect();
    let out = gl_law_run(concat!(
        "gl glPixelStorei 0xcf5 1\n",
        "gltex 3553 0 4 4 4 0 6408 5121 10 64\n",
        "gltexsub 3553 0 1 1 2 2 6408 5121 20 16\n",
        "glteximg 3553 0 0x1908 0x1401 64\nglerr"
    ));
    assert_eq!(&out[1..], [format!("read {hex}"), "glerr 0".to_string()]);

    let out = gl_law_run(concat!(
        "gl glPixelStorei 0xcf5 1\n",
        "gltex 3553 0 4 4 4 0 6408 5121 10 64\n",
        "gltexsub 3553 0 3 0 2 1 6408 5121 20 8\n",
        "glteximg 3553 0 0x1908 0x1401 64\nglerr"
    ));
    let unchanged: String = base.iter().map(|x| format!("{x:02x}")).collect();
    assert_eq!(&out[1..], [format!("read {unchanged}"), "glerr 501".to_string()]);
}

/// glTexImage2D expands every color image format to RGBA in the measured channel table while
/// keeping unsigned-byte channels through the byte-level round trip.
#[test]
fn texture_image_format_expansion_table_is_exhaustive() {
    for (format, bpp, map) in [
        (0x1903u32, 1usize, [0usize, 99, 99, 255]), // red
        (0x1904, 1, [99, 0, 99, 255]),              // green
        (0x1905, 1, [99, 99, 0, 255]),              // blue
        (0x1906, 1, [99, 99, 99, 0]),               // alpha
        (0x1907, 3, [0, 1, 2, 255]),                // rgb
        (0x1908, 4, [0, 1, 2, 3]),                  // rgba
        (0x1909, 1, [0, 0, 0, 255]),                // luminance
        (0x190a, 2, [0, 0, 0, 1]),                  // luminance alpha
        (0x80e0, 3, [2, 1, 0, 255]),                // bgr
        (0x80e1, 4, [2, 1, 0, 3]),                  // bgra
    ] {
        let seed = 41i64;
        let input = generated_bytes(seed, 2 * bpp);
        let mut px = String::new();
        for i in 0..2 {
            let at = i * bpp;
            let mut out = [0u8; 4];
            for k in 0..4 {
                out[k] = match map[k] {
                    99 => 0,
                    255 => 255,
                    n => input[at + n],
                };
            }
            px.push_str(&format!("{:02x}{:02x}{:02x}{:02x}", out[0], out[1], out[2], out[3]));
        }
        let text = format!(
            "gl glPixelStorei 0xcf5 1\ngltex 3553 0 4 2 1 0 {format} 5121 {seed} 32\nglteximg 3553 0 0x1908 0x1401 8\nglerr"
        );
        let out = gl_law_run(&text);
        assert_eq!(&out[1..], [format!("read {px}"), "glerr 0".to_string()], "format {format:#x}");
    }
}

/// glCopyTexImage2D copies the framebuffer through the normal read/image path, with alpha one on
/// a framebuffer without alpha bits, and glCopyTexSubImage2D replaces exactly its rectangle.
#[test]
fn texture_copy_image_and_subimage_are_exact_on_controlled_pixels() {
    let out = gl_law_run(concat!(
        "gl glClearColor 0.2509804 0.5019608 0.7529412 1\ngl glClear 0x4000\n",
        "gl glCopyTexImage2D 3553 0 4 2 3 4 2 0\nglerr\n",
        "gltexq level 3553 0 4096 i 1\ngltexq level 3553 0 4097 i 1\n",
        "glteximg 3553 0 0x1908 0x1401 32\nglerr"
    ));
    let px = "4080c0ff".repeat(8);
    assert_eq!(&out[1..], vec!["glerr 0".to_string(), "texq 4".to_string(), "texq 2".to_string(), format!("read {px}"), "glerr 0".to_string()]);

    let out = gl_law_run(concat!(
        "gl glPixelStorei 0xcf5 1\n",
        "gltex 3553 0 4 4 4 0 6408 5121 10 64\n",
        "gl glClearColor 1 1 1 1\ngl glClear 0x4000\n",
        "gl glCopyTexSubImage2D 3553 0 1 1 0 0 2 2\nglerr\n",
        "glteximg 3553 0 0x1908 0x1401 64\nglerr"
    ));
    let mut texel = generated_bytes(10, 64);
    for row in 1..=2 {
        for col in 1..=2 {
            let at = (row * 4 + col) * 4;
            texel[at..at + 4].copy_from_slice(&[0xff, 0xff, 0xff, 0xff]);
        }
    }
    let hex: String = texel.iter().map(|x| format!("{x:02x}")).collect();
    assert_eq!(&out[1..], vec!["glerr 0".to_string(), format!("read {hex}"), "glerr 0".to_string()]);
}

/// pixel-transfer scale and bias are applied clamped on reads and draws, and the initial
/// one-entry color maps send every component to zero when GL_MAP_COLOR is enabled.
#[test]
fn pixel_transfer_apply_and_color_map_are_exact() {
    let out = gl_law_run(concat!(
        "gl glClearColor 0.5 0.25 0.75 1\ngl glClear 0x4000\n",
        "gl glPixelTransferf 0xd14 0.5\ngl glPixelTransferf 0xd18 0.5\ngl glPixelTransferf 0xd1a 0.5\ngl glPixelTransferf 0xd1c 0.5\n",
        "glread 0 0 1 1 0x1908 0x1401 4\nglerr"
    ));
    assert_eq!(&out[1..], ["read 40206080", "glerr 0"]);

    let out = gl_law_run(concat!(
        "gl glClearColor 0.5 0.25 0.75 1\ngl glClear 0x4000\n",
        "gl glPixelTransferf 0xd14 2\ngl glPixelTransferf 0xd15 -0.25\n",
        "gl glPixelTransferf 0xd18 2\ngl glPixelTransferf 0xd19 -0.25\n",
        "gl glPixelTransferf 0xd1a 2\ngl glPixelTransferf 0xd1b -0.25\n",
        "gl glPixelTransferf 0xd1c 2\ngl glPixelTransferf 0xd1d -0.25\n",
        "glread 0 0 1 1 0x1908 0x1401 4\nglerr"
    ));
    assert_eq!(&out[1..], ["read c040ffff", "glerr 0"]);

    for seed in [3i64, 44] {
        let input = generated_bytes(seed, 4);
        let mut px = String::new();
        for k in 0..3 {
            let c = f64::from(input[k]) / 255.0;
            px.push_str(&format!("{:02x}", (c * 0.5 * 255.0).floor() as u8));
        }
        px.push_str("ff");
        let text = format!(
            "gl glPixelTransferf 0xd14 0.5\ngl glPixelTransferf 0xd18 0.5\ngl glPixelTransferf 0xd1a 0.5\ngl glPixelTransferf 0xd1c 0.5\n",
        );
        let text = format!(
            "{}gldraw 1 1 0x1908 0x1401 {seed} 4\ngl glPixelTransferf 0xd14 1\ngl glPixelTransferf 0xd18 1\ngl glPixelTransferf 0xd1a 1\ngl glPixelTransferf 0xd1c 1\nglread 0 0 1 1 0x1908 0x1401 4\nglerr",
            text
        );
        let out = gl_law_run(&text);
        assert_eq!(&out[1..], [format!("read {px}"), "glerr 0".to_string()], "draw transfer seed {seed}");
    }

    let out = gl_law_run(concat!(
        "gl glClearColor 0.5 0.25 0.75 1\ngl glClear 0x4000\n",
        "gl glPixelTransferi 0xd10 1\n",
        "glread 0 0 1 1 0x1908 0x1401 4\nglerr"
    ));
    assert_eq!(&out[1..], ["read 00000000", "glerr 0"]);
}

fn gl_ci_law_run(body: &str) -> Vec<String> {
    let text = format!("case law\nglctx 8 choose 0x38 1 8 0 0 0 0\n{body}\nend\n");
    let case = kikizake::case::parse_cases(&text);
    kikizake::model::run_case(&case[0]).unwrap_or_else(|e| panic!("{e:?}: {body}"))
}

/// indexed color contexts clear, draw, mask, xor, and read eight-bit indices without color-channel
/// translation; RGBA reads go through the initial one-entry zero maps and accumulation is absent.
#[test]
fn color_index_clear_draw_mask_logic_and_readback_are_exact() {
    let out = gl_ci_law_run(concat!(
        "glget i 0xc21 1\n",
        "gl glClearIndex 5\ngl glClear 0x4000\n",
        "glread 0 0 2 1 0x1900 0x1401 2\n",
        "glread 0 0 1 1 0x1908 0x1401 4\nglerr"
    ));
    assert_eq!(&out[1..], ["get c21 = 255", "read 0505", "read 00000000", "glerr 0"]);

    let seed = 31i64;
    let bytes = generated_bytes(seed, 2);
    let hex: String = bytes.iter().map(|x| format!("{x:02x}")).collect();
    let text = format!("gldraw 2 1 0x1900 0x1401 {seed} 2\nglread 0 0 2 1 0x1900 0x1401 2\nglerr");
    let out = gl_ci_law_run(&text);
    assert_eq!(&out[1..], [format!("read {hex}"), "glerr 0".to_string()]);

    // the write-mask lattice: every initial index x mask x clear-index combination, each an
    // independent clear-clear-read sequence, against the bitwise oracle
    let mut body = String::new();
    let mut combos = Vec::new();
    for initial in [0u32, 0xff] {
        for mask in [0u32, 0xf, 0xf0, 0xff, 0x55] {
            for index in [0u32, 5, 171, 255] {
                combos.push((initial, mask, index));
                body += &format!(
                    "gl glIndexMask 255\ngl glClearIndex {initial}\ngl glClear 0x4000\ngl glIndexMask {mask}\ngl glClearIndex {index}\ngl glClear 0x4000\nglread 0 0 1 1 0x1900 0x1401 1\n"
                );
            }
        }
    }
    body += "gl glIndexMask 255\ngl glClearIndex 5\ngl glClear 0x4000\n";
    body += "gl glEnable 0xbf1\ngl glLogicOp 0x1506\n";
    body += "gldraw 1 1 0x1900 0x1401 30 1\n";
    body += "glread 0 0 1 1 0x1900 0x1401 1\n";
    body += "gl glAccum 0x100 1\nglerr";
    let out = gl_ci_law_run(&body);
    let reads: Vec<&str> = out.iter().filter_map(|l| l.strip_prefix("read ")).collect();
    assert_eq!(reads.len(), combos.len() + 1, "{out:?}");
    for (&(initial, mask, index), got) in zip_eq(combos.iter(), &reads[..combos.len()]) {
        let want = format!("{:02x}", (initial & !mask) | (index & mask));
        assert_eq!(&want, got, "initial {initial} mask {mask} index {index}");
    }
    let drawn = generated_bytes(30, 1)[0];
    assert_eq!(reads[combos.len()], format!("{:02x}", 5 ^ drawn).as_str());
    assert_eq!(out.last().unwrap(), "glerr 502");
}

/// enabling GL_DITHER on a target whose color channels already have eight bits changes neither
/// clear conversion nor image drawing.
#[test]
fn dither_is_a_noop_for_eight_bit_channels() {
    let mut outs = Vec::new();
    for enabled in [false, true] {
        let toggle = if enabled { "gl glEnable 0xbd0\n" } else { "gl glDisable 0xbd0\n" };
        let text = format!(
            "{toggle}gl glClearColor 0.123 0.456 0.789 1\ngl glClear 0x4000\nglread 0 0 2 2 0x1908 0x1401 16\ngldraw 2 2 0x1908 0x1401 57 16\nglread 0 0 2 2 0x1908 0x1401 16\nglerr"
        );
        outs.push(gl_law_run(&text));
    }
    assert_eq!(outs[0], outs[1]);
    assert_eq!(outs[0].last().unwrap(), "glerr 0");
}

/// clearing a 32-bit depth buffer stores z*0x7fffffff truncated and then shifts left one bit;
/// UNSIGNED_INT reads expose the raw little-endian stored word.
#[test]
fn depth_clear_conversion_is_exact() {
    for (z, hex) in [
        (0.0, "00000000"),
        (0.5, "feffff7f"),
        (0.25, "feffff3f"),
        (1.0, "feffffff"),
    ] {
        let out = gl_law_run(&format!(
            "gl glClearDepth {z}\ngl glClear 0x100\nglread 0 0 1 1 0x1902 0x1405 4\nglerr"
        ));
        assert_eq!(&out[1..], [format!("read {hex}"), "glerr 0".to_string()], "z {z}");
    }
}

/// glReadPixels/glDrawPixels reject unknown formats and types with INVALID_ENUM, negative sizes
/// with INVALID_VALUE, and RGBA-mode color-index reads with INVALID_OPERATION before type lookup.
#[test]
fn pixel_read_draw_validation_table_is_exact() {
    for (body, err) in [
        ("glread 0 0 1 1 0x9999 0x1401 4\nglerr", 500),
        ("glread 0 0 1 1 0x1908 0x9999 4\nglerr", 500),
        ("gldraw 1 1 0x9999 0x1401 1 4\nglerr", 500),
        ("gldraw 1 1 0x1908 0x9999 1 4\nglerr", 500),
        ("glread 0 0 -1 1 0x1908 0x1401 4\nglerr", 501),
        ("glread 0 0 1 -1 0x1908 0x1401 4\nglerr", 501),
        ("gldraw -1 1 0x1908 0x1401 1 4\nglerr", 501),
        ("gldraw 1 -1 0x1908 0x1401 1 4\nglerr", 501),
        ("glread 0 0 1 1 0x1900 0x1401 4\nglerr", 502),
    ] {
        let out = gl_law_run(body);
        assert_eq!(out.last().unwrap(), &format!("glerr {err}"), "{body}: {out:?}");
    }
}

/// GL_PACK_SWAP_BYTES reverses the bytes inside every two- or four-byte read element without
/// changing the element conversion itself.
#[test]
fn pack_swap_bytes_reverses_two_and_four_byte_elements() {
    for (ty, size) in [(0x1403u32, 2usize), (0x1406, 4)] {
        let mut outs = Vec::new();
        for swap in [0, 1] {
            let text = format!(
                "gl glPixelStorei 0xd00 {swap}\ngl glClearColor 0.5 0 0 1\ngl glClear 0x4000\nglread 0 0 1 1 0x1903 {ty:#x} {size}\nglerr"
            );
            outs.push(gl_law_run(&text));
        }
        let line = |v: &[String]| v[1].strip_prefix("read ").unwrap().to_string();
        let normal = line(&outs[0]);
        let swapped = line(&outs[1]);
        assert_eq!(normal.len(), size * 2);
        let normal_bytes: Vec<u8> = (0..size).map(|i| u8::from_str_radix(&normal[2 * i..2 * i + 2], 16).unwrap()).collect();
        let mut reversed = normal_bytes.clone();
        reversed.reverse();
        let want: String = reversed.iter().map(|x| format!("{x:02x}")).collect();
        assert_eq!(swapped, want, "type {ty:#x}: {outs:?}");
        assert_eq!(outs[0].last().unwrap(), "glerr 0");
        assert_eq!(outs[1].last().unwrap(), "glerr 0");
    }
}

/// pack row length, skipped rows/pixels, and alignment place each read row at the measured byte
/// positions while leaving bytes outside the image untouched.
#[test]
fn pixel_pack_layout_positions_are_exact() {
    let mut body = String::from("gl glClearColor 0.5 0 0 1\ngl glClear 0x4000\n");
    let mut combos = Vec::new();
    for rl in [0i64, 2, 3, 4] {
        for sr in 0..3i64 {
            for sp in 0..3i64 {
                for a in [1i64, 2, 4, 8] {
                    combos.push((rl, sr, sp, a));
                    body += &format!(
                        "gl glPixelStorei 0xd02 {rl}\ngl glPixelStorei 0xd03 {sr}\ngl glPixelStorei 0xd04 {sp}\ngl glPixelStorei 0xd05 {a}\nglread 0 0 2 2 0x1903 0x1401 32\n"
                    );
                }
            }
        }
    }
    body += "glerr";
    let out = gl_law_run(&body);
    let reads: Vec<&str> = out.iter().filter_map(|l| l.strip_prefix("read ")).collect();
    assert_eq!(reads.len(), combos.len(), "{out:?}");
    for (&(rl, sr, sp, a), got) in zip_eq(combos.iter(), &reads) {
        // one-component elements: a row of l elements padded so each row starts a multiple
        // of the alignment; the image starts after the skipped rows and pixels
        let l = if rl > 0 { rl as usize } else { 2 };
        let k = if a == 1 { l } else { a as usize * l.div_ceil(a as usize) };
        let start = sp as usize + sr as usize * k;
        let mut want = [b'c'; 64];
        for j in 0..2usize {
            for i in 0..2usize {
                let at = start + j * k + i;
                want[at * 2] = b'8';
                want[at * 2 + 1] = b'0';
            }
        }
        assert_eq!(String::from_utf8_lossy(&want), *got, "rl {rl} sr {sr} sp {sp} a {a}");
    }
}

/// GL_ACCUM_BUFFER_BIT fills every accumulation channel with the clear-accum value, which
/// glAccum(GL_RETURN, 1) copies back into the color buffer.
#[test]
fn clear_accum_fills_accumulation_channels() {
    let out = gl_law_run(concat!(
        "gl glClearAccum 0.25 0.5 0.75 1\ngl glClear 0x200\n",
        "gl glClearColor 0 0 0 1\ngl glClear 0x4000\n",
        "gl glAccum 0x102 1\nglread 0 0 1 1 0x1908 0x1401 4\nglerr"
    ));
    assert_eq!(&out[1..], ["read 3f7fbfff", "glerr 0"]);
}

/// glAccum LOAD, MULT, ADD, ACCUM, and RETURN follow the measured channel recurrence on a
/// controlled framebuffer, with RETURN truncating into eight-bit channels.
#[test]
fn accumulation_operation_recurrence_is_exact() {
    let init = "gl glClearAccum 0 0 0 0\ngl glClear 0x200\ngl glClearColor 0.5 0.25 0 1\ngl glClear 0x4000\ngl glAccum 0x101 1\ngl glClearColor 0 0 0 1\ngl glClear 0x4000\n";
    for (ops, px) in [
        ("gl glAccum 0x102 1\n", "read 7f3f00ff"),
        ("gl glAccum 0x103 0.5\ngl glAccum 0x102 1\n", "read 3f1f00ff"),
        ("gl glAccum 0x104 0.25\ngl glAccum 0x102 1\n", "read bf7f3fff"),
        ("gl glAccum 0x100 1\ngl glAccum 0x102 1\n", "read 7f3f00ff"),
    ] {
        let out = gl_law_run(&format!("{init}{ops}glread 0 0 1 1 0x1908 0x1401 4\nglerr"));
        assert_eq!(&out[1..], [px, "glerr 0"], "{ops}");
    }
}

/// 32-bit accumulation channels use signed 16-bit steps: a clear value of one stops at K-1,
/// ADD wraps past the signed range instead of saturating, and RETURN truncates on this format.
/// The enumeration is the clear-value lattice (negative wrap included) times the ADD lattice,
/// and the LOAD-then-op sequences over the value lattice on a white framebuffer; the oracle
/// rebuilds the measured channel recurrence — acc_max 32767, signed 16-bit wrapping, truncating
/// float conversions in their exact operation order — and the truncating RETURN of this format.
#[test]
fn accumulation_fixed_point_steps_and_wrapping_are_exact() {
    let max = 32767.0f32;
    let cm = 255.0f32;
    let wrap = |v: i64| (v + 32768).rem_euclid(65536) - 32768;
    let clear_fixed = |c: f32| wrap((c * max).trunc().min(max - 1.0) as i64);
    let scaled = |v: f32, fb: u32| v * (fb as f32 * (max / cm));
    let ret_byte = |a: i64, v: f32| {
        let x = a as f32 * (v / max) * cm;
        x.trunc().clamp(0.0, cm) as u8
    };
    let mut body = String::new();
    let mut cases: Vec<(String, [u8; 3])> = Vec::new();
    // group A: the clear lattice times ADD — signed wrapping past both ends
    for c in [-1.0f32, -0.75, -0.5, -0.0001, 0.0, 0.5, 0.9999, 1.0] {
        for v in [-1.5f32, -1.0, -0.5, 0.25, 0.5, 1.0, 2.0] {
            let a0 = clear_fixed(c);
            let a = wrap(a0 + (v * max + 0.5).trunc() as i64);
            let px = [ret_byte(a, 1.0); 3];
            cases.push((format!("add {c} {v}"), px));
            body += &format!(
                "gl glClearAccum {c} {c} {c} 1\ngl glClear 0x200\ngl glAccum 0x104 {v}\ngl glAccum 0x102 1\nglread 0 0 1 1 0x1908 0x1401 4\n"
            );
        }
    }
    // group B: white framebuffer, LOAD then ACCUM/MULT/ADD over the value lattice
    for v1 in [0.25f32, 0.5, 1.0, 1.5] {
        for (op, name) in [(0x100u32, "accum"), (0x103, "mult"), (0x104, "addop")] {
            for v2 in [-1.0f32, -0.5, 0.5, 1.0, 2.0] {
                let a0 = wrap(scaled(v1, 255).trunc() as i64);
                let a = match op {
                    0x100 => wrap(a0 + scaled(v2, 255).trunc() as i64),
                    0x103 => wrap((a0 as f32 * v2).trunc() as i64),
                    _ => wrap(a0 + (v2 * max + 0.5).trunc() as i64),
                };
                let px = [ret_byte(a, 1.0); 3];
                cases.push((format!("{name} {v1} {v2}"), px));
                body += &format!(
                    "gl glClearAccum 0 0 0 1\ngl glClear 0x200\ngl glClearColor 1 1 1 1\ngl glClear 0x4000\ngl glAccum 0x101 {v1}\ngl glAccum 0x{op:x} {v2}\ngl glAccum 0x102 1\nglread 0 0 1 1 0x1908 0x1401 4\n"
                );
            }
        }
    }
    body += "glerr";
    let out = gl_law_run(&body);
    let reads: Vec<&str> = out.iter().filter_map(|l| l.strip_prefix("read ")).collect();
    assert_eq!(reads.len(), cases.len(), "{out:?}");
    for ((name, px), got) in zip_eq(cases.iter(), &reads) {
        assert_eq!(&format!("{:02x}{:02x}{:02x}ff", px[0], px[1], px[2]), got, "{name}");
    }
    assert_eq!(out.last().unwrap(), "glerr 0");
}

fn float_seed_in(lo: f32, hi: f32) -> i64 {
    (1..100000).find(|&seed| {
        let f = f32::from_le_bytes(generated_bytes(seed, 4).try_into().unwrap());
        f > lo && f < hi
    }).unwrap()
}

/// depth fragments are compared with the existing buffer under GL_LESS and written only while the
/// depth mask is enabled; equal depth fails LESS and a smaller depth passes. The enumeration is
/// every ordered pair of the low/middle/high depth ranges, equal pairs included: the second draw
/// passes exactly when its depth is the smaller.
#[test]
fn depth_less_and_write_mask_control_framebuffer_writes() {
    let ranges = [(0.1, 0.3), (0.4, 0.6), (0.7, 0.9)];
    let depths: Vec<i64> = ranges.iter().map(|&(a, b)| float_seed_in(a, b)).collect();
    let mut body = String::from("gl glEnable 0xb71\ngl glDepthFunc 0x201\n");
    let mut combos = Vec::new();
    for first in 0..3 {
        for second in 0..3 {
            combos.push((first, second));
            body += "gl glClearDepth 1\ngl glClear 0x100\n";
            body += &format!("gl glColor3f 1 0 0\ngl glRasterPos2f -1 -1\ngldraw 1 1 0x1902 0x1406 {} 4\n", depths[first]);
            body += &format!("gl glColor3f 0 1 0\ngl glRasterPos2f -1 -1\ngldraw 1 1 0x1902 0x1406 {} 4\n", depths[second]);
            body += "glread 0 0 1 1 0x1908 0x1401 4\n";
        }
    }
    body += "gl glDepthMask 0\ngl glColor3f 1 1 0\ngl glClearDepth 0.9\ngl glClear 0x100\n";
    body += "glread 0 0 1 1 0x1908 0x1401 4\nglerr";
    let out = gl_law_run(&body);
    let reads: Vec<&str> = out.iter().filter_map(|l| l.strip_prefix("read ")).collect();
    assert_eq!(reads.len(), combos.len() + 1, "{out:?}");
    for (&(first, second), got) in zip_eq(combos.iter(), &reads[..combos.len()]) {
        // GL_LESS: the second (green) draw passes exactly when its depth is the smaller,
        // otherwise the first draw's red stays
        let want = if second < first { "00ff00ff" } else { "ff0000ff" };
        assert_eq!(&want, got, "first {first} second {second}");
    }
    // the depth mask probe: with the mask off the depth clear cannot reset the buffer; the
    // color the last comparison left is untouched either way
    assert_eq!(reads[combos.len()], "ff0000ff");
    assert_eq!(out.last().unwrap(), "glerr 0");
}

/// non-finite floating-point image components draw as zero for NaN and clamp infinity to one.
#[test]
fn draw_float_nan_and_infinity_conversion_is_exact() {
    let out = gl_law_run(concat!(
        "gl glRasterPos2f -1 -1\ngldraw 1 1 0x1903 0x1406 266 4\n",
        "glread 0 0 1 1 0x1908 0x1401 4\nglerr"
    ));
    assert_eq!(&out[1..], ["read 000000ff", "glerr 0"]);

    let finite = float_seed_in(0.4, 0.6);
    for (scale, px) in [("1e999", "read ff0000ff"), ("-1e999", "read 000000ff")] {
        let text = format!(
            "gl glPixelTransferf 0xd14 {scale}\ngl glRasterPos2f -1 -1\ngldraw 1 1 0x1903 0x1406 {finite} 4\ngl glPixelTransferf 0xd14 1\nglread 0 0 1 1 0x1908 0x1401 4\nglerr"
        );
        let out = gl_law_run(&text);
        assert_eq!(&out[1..], [px, "glerr 0"], "scale {scale}");
    }
}

/// glDrawPixels converts unsigned elements over their maximum, signed elements as (2v+1)/(2^n-1),
/// and float elements as themselves before the framebuffer conversion.
#[test]
fn draw_element_type_conversion_table_is_exact() {
    for (ty, size) in [(0x1401u32,1usize),(0x1400,1),(0x1403,2),(0x1402,2),(0x1405,4),(0x1404,4),(0x1406,4)] {
        let seed = if ty == 0x1406 { float_seed_in(0.2, 0.8) } else { 77 };
        let b = generated_bytes(seed, 4);
        let c = match ty {
            0x1401 => f64::from(b[0]) / 255.0,
            0x1400 => (2.0 * f64::from(b[0] as i8) + 1.0) / 255.0,
            0x1403 => f64::from(u16::from_le_bytes([b[0], b[1]])) / 65535.0,
            0x1402 => (2.0 * f64::from(i16::from_le_bytes([b[0], b[1]])) + 1.0) / 65535.0,
            0x1405 => f64::from(u32::from_le_bytes(b.try_into().unwrap())) / 4_294_967_295.0,
            0x1404 => (2.0 * f64::from(i32::from_le_bytes(b.try_into().unwrap())) + 1.0) / 4_294_967_295.0,
            _ => f64::from(f32::from_le_bytes(b.try_into().unwrap())),
        }.clamp(0.0, 1.0);
        let px = format!("read {:02x}0000ff", (c * 255.0).floor() as u8);
        let text = format!("gl glRasterPos2f -1 -1\ngldraw 1 1 0x1903 {ty:#x} {seed} {size}\nglread 0 0 1 1 0x1908 0x1401 4\nglerr");
        let out = gl_law_run(&text);
        assert_eq!(&out[1..], [px, "glerr 0".to_string()], "type {ty:#x}");
    }
}

/// GL_LUMINANCE image data expands one component into red, green, and blue with alpha one.
#[test]
fn draw_luminance_expands_to_all_color_channels() {
    let seed = 91i64;
    let v = generated_bytes(seed, 1)[0];
    let px = format!("read {v:02x}{v:02x}{v:02x}ff");
    let text = format!("gl glRasterPos2f -1 -1\ngldraw 1 1 0x1909 0x1401 {seed} 1\nglread 0 0 1 1 0x1908 0x1401 4\nglerr");
    let out = gl_law_run(&text);
    assert_eq!(&out[1..], [px, "glerr 0".to_string()]);
}

/// GL_BITMAP is valid only for index-like formats; using it with color image formats is
/// GL_INVALID_ENUM and draws nothing.
#[test]
fn draw_bitmap_color_formats_are_rejected() {
    for format in [0x1903u32, 0x1907, 0x1908, 0x1909, 0x190a] {
        let text = format!("gldraw 1 1 {format:#x} 0x1a00 1 1\nglerr");
        let out = gl_law_run(&text);
        assert_eq!(&out[1..], ["glerr 500"], "format {format:#x}");
    }
}

/// in RGBA mode a color-index image goes through the initial one-entry zero index-to-RGBA maps,
/// independently of the index value, element type, shift, or offset.
#[test]
fn draw_color_index_uses_initial_zero_maps() {
    for (ty, size) in [(0x1401u32, 1usize), (0x1400, 1), (0x1403, 2), (0x1406, 4)] {
        let text = format!(
            "gl glPixelTransferi 0xd12 3\ngl glPixelTransferi 0xd13 7\ngl glRasterPos2f -1 -1\ngldraw 1 1 0x1900 {ty:#x} 41 {size}\nglread 0 0 1 1 0x1908 0x1401 4\nglerr"
        );
        let out = gl_law_run(&text);
        assert_eq!(&out[1..], ["read 000000ff", "glerr 0"], "type {ty:#x}");
    }
}



/// On a 16-bit (5-bit channel) framebuffer, undithered rectangle colors use Windows' small
/// 1/32 bias before truncation, not nearest rounding with 1/2. The probe values sit between the
/// two formulas' transition points, so each readback byte distinguishes them.
#[test]
fn color_fixed_point_sixteen_bit_bias_is_exact() {
    for (v, byte) in [("0.25", "3a"), ("0.5", "7b"), ("0.75", "bd")] {
        let out = gl16_law_run(&format!(
            "gl glDisable 0xbd0\ngl glColor3f {v} {v} {v}\ngl glRectf -1 -1 1 1\nglread 0 0 1 1 0x1908 0x1401 4\nglerr"
        ));
        assert_eq!(&out[1..], [format!("read {byte}{byte}{byte}ff"), "glerr 0".to_string()], "v {v}");
    }
}


/// The 16-bit ordered dither applies the 4x4 threshold matrix before truncating to 5-bit
/// channels. These full 4x4 byte-exact rasters distinguish the alternating matrix phase at
/// three input levels from the undithered uniform conversion.
#[test]
fn ordered_dither_matrix_is_exact_on_pixels() {
    let cases = [
        ("0.25", "424242ff424242ff424242ff424242ff3a3a3aff424242ff3a3a3aff424242ff424242ff424242ff424242ff424242ff3a3a3aff424242ff3a3a3aff424242ff"),
        ("0.5", "848484ff7b7b7bff848484ff7b7b7bff7b7b7bff848484ff7b7b7bff848484ff848484ff7b7b7bff848484ff7b7b7bff7b7b7bff848484ff7b7b7bff848484ff"),
        ("0.75", "c5c5c5ffbdbdbdffc5c5c5ffbdbdbdffbdbdbdffbdbdbdffbdbdbdffbdbdbdffc5c5c5ffbdbdbdffc5c5c5ffbdbdbdffbdbdbdffbdbdbdffbdbdbdffbdbdbdff"),
    ];
    for (v, pixels) in cases {
        let body = format!(
            "gl glEnable 0xbd0\ngl glPixelTransferf 0xd14 0\ngl glPixelTransferf 0xd18 0\ngl glPixelTransferf 0xd1a 0\ngl glPixelTransferf 0xd15 {v}\ngl glPixelTransferf 0xd19 {v}\ngl glPixelTransferf 0xd1b {v}\ngl glRasterPos2f -1 -1\ngldraw 4 4 0x1907 0x1406 1 192\ngl glPixelTransferf 0xd14 1\ngl glPixelTransferf 0xd18 1\ngl glPixelTransferf 0xd1a 1\ngl glPixelTransferf 0xd15 0\ngl glPixelTransferf 0xd19 0\ngl glPixelTransferf 0xd1b 0\nglread 0 0 4 4 0x1908 0x1401 64\nglerr"
        );
        let out = gl16_law_run(&body);
        assert_eq!(&out[1..], [format!("read {pixels}"), "glerr 0".to_string()], "v {v}");
    }
}


/// glDrawPixels truncates floating color components into 8-bit framebuffer channels. Half-step
/// inputs therefore go down, unlike the rounded vertex-color conversion; exact representable
/// channel levels are unchanged.
#[test]
fn draw_pixels_fixed_point_truncation_is_exact() {
    for (v, byte) in [("0.25", "3f"), ("0.5", "7f"), ("0.5019608", "80"), ("0.75", "bf"), ("1", "ff")] {
        let body = format!(
            "gl glPixelTransferf 0xd14 0\ngl glPixelTransferf 0xd18 0\ngl glPixelTransferf 0xd1a 0\ngl glPixelTransferf 0xd15 {v}\ngl glPixelTransferf 0xd19 {v}\ngl glPixelTransferf 0xd1b {v}\ngl glRasterPos2f -1 -1\ngldraw 1 1 0x1907 0x1406 1 12\ngl glPixelTransferf 0xd14 1\ngl glPixelTransferf 0xd18 1\ngl glPixelTransferf 0xd1a 1\ngl glPixelTransferf 0xd15 0\ngl glPixelTransferf 0xd19 0\ngl glPixelTransferf 0xd1b 0\nglread 0 0 1 1 0x1908 0x1401 4\nglerr"
        );
        let out = gl_law_run(&body);
        assert_eq!(&out[1..], [format!("read {byte}{byte}{byte}ff"), "glerr 0".to_string()], "v {v}");
    }
}

fn gl24_law_run(body: &str) -> Vec<String> {
    let text = format!("case law\nglctx 24 choose 0x38 0 24 0 0 0 8\n{body}\nend\n");
    let case = kikizake::case::parse_cases(&text);
    kikizake::model::run_case(&case[0]).unwrap()
}

/// A 24-bit framebuffer truncates color components to their 8-bit channels instead of rounding:
/// exact half steps go down, while exact integer levels are kept.
#[test]
fn color_fixed_point_twenty_four_bit_truncation_is_exact() {
    for (v, byte) in [("0.25", 63u8), ("0.5", 127), ("0.5019608", 128), ("0.75", 191), ("1", 255)] {
        let out = gl24_law_run(&format!("gl glClearColor {v} {v} {v} 1\ngl glClear 0x4000\nglread 0 0 1 1 0x1908 0x1401 4\nglerr"));
        assert_eq!(&out[1..], [format!("read {byte:02x}{byte:02x}{byte:02x}ff"), "glerr 0".to_string()], "v {v}");
    }
}

fn gl16_law_run(body: &str) -> Vec<String> {
    let text = format!("case law\nglctx 16 choose 0x38 0 16 0 0 16 8\n{body}\nend\n");
    let case = kikizake::case::parse_cases(&text);
    kikizake::model::run_case(&case[0]).unwrap()
}

/// a 16-bit depth buffer stores z*0x7fff truncated and then shifts left one bit; UNSIGNED_SHORT
/// reads expose the raw little-endian stored word.
#[test]
fn depth_bits_sixteen_conversion_is_exact() {
    for (z, hex) in [(0.0, "0000"), (0.5, "fe7f"), (0.25, "fe3f"), (1.0, "feff")] {
        let out = gl16_law_run(&format!(
            "gl glClearDepth {z}\ngl glClear 0x100\nglread 0 0 1 1 0x1902 0x1403 2\nglerr"
        ));
        assert_eq!(&out[1..], [format!("read {hex}"), "glerr 0".to_string()], "z {z}");
    }
}

/// a draw image whose row layout extends past the supplied byte count reads zeroes for the missing
/// elements, exactly as the runner's zero-filled input buffer exposes them. The enumeration covers
/// widths 1..3 against byte counts from empty through a partial pixel to exact, each checked
/// against an independent zero-fill oracle (the framebuffer has no alpha bits, so readback alpha
/// is always ff).
#[test]
fn draw_pixels_past_input_buffer_reads_zeroes() {
    let seed = 19i64;
    let bytes = generated_bytes(seed, 12);
    for w in [1i64, 2, 3] {
        let full = w * 4;
        for count in [1, 3, 4, full - 1, full] {
            let out = gl_law_run(&format!(
                "gl glPixelStorei 0xcf5 1\ngl glRasterPos2f -1 -1\ngldraw {w} 1 0x1908 0x1401 {seed} {count}\nglread 0 0 {w} 1 0x1908 0x1401 {}\nglerr",
                full
            ));
            let mut want = String::new();
            for b in 0..full {
                let channel = b % 4;
                let value = if b < count { bytes[b as usize] } else { 0 };
                want += &format!("{:02x}", if channel == 3 { 0xff } else { value });
            }
            assert_eq!(&out[1..], [format!("read {want}"), "glerr 0".to_string()], "w {w} count {count}");
        }
    }
}

/// depth reads apply depth scale and bias before ordinary type conversion, and color-index reads
/// apply the integer shift and offset with truncation of the shifted fraction.
#[test]
fn pixel_transfer_depth_and_index_shift_are_exact() {
    let out = gl_law_run(concat!(
        "gl glClearDepth 0.5\ngl glClear 0x100\n",
        "gl glPixelTransferf 0xd1e 0.5\nglread 0 0 1 1 0x1902 0x1401 1\n",
        "gl glPixelTransferf 0xd1e 1\ngl glPixelTransferf 0xd1f 0.25\nglread 0 0 1 1 0x1902 0x1401 1\nglerr"
    ));
    assert_eq!(&out[1..], ["read 40", "read bf", "glerr 0"]);

    let out = gl_ci_law_run(concat!(
        "gl glClearIndex 3\ngl glClear 0x4000\n",
        "gl glPixelTransferi 0xd12 1\ngl glPixelTransferi 0xd13 2\nglread 0 0 1 1 0x1900 0x1401 1\n",
        "gl glPixelTransferi 0xd12 -1\ngl glPixelTransferi 0xd13 0\nglread 0 0 1 1 0x1900 0x1401 1\nglerr"
    ));
    assert_eq!(&out[1..], ["read 08", "read 01", "glerr 0"]);
}



/// One-pixel points use floor(window x), floor(window y) away from integer boundaries. The
/// finite lattice covers every quarter-pixel position in the 16 by 16 default viewport except
/// the integer-boundary tie cases, comparing the complete framebuffer byte for byte.
#[test]
fn one_pixel_point_floor_rule_is_exact_on_fractional_lattice() {
    let clear = "000000ff";
    let red = "ff0000ff";
    for xq in 1..64 {
        for yq in 1..64 {
            if xq % 4 == 0 || yq % 4 == 0 { continue; }
            let (wx, wy) = (xq as f64 / 4.0, yq as f64 / 4.0);
            let (nx, ny) = (wx / 8.0 - 1.0, wy / 8.0 - 1.0);
            let out = gl_law_run(&format!(
                "gl glClearColor 0 0 0 1\ngl glClear 0x4000\ngl glColor3f 1 0 0\ngl glBegin 0\ngl glVertex2f {nx} {ny}\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr"
            ));
            let mut want = vec![clear; 256];
            want[wy.floor() as usize * 16 + wx.floor() as usize] = red;
            assert_eq!(out[1], format!("read {}", want.concat()), "point {wx},{wy}");
            assert_eq!(out.last().unwrap(), "glerr 0");
        }
    }
}

/// Integer-boundary points move toward the measured tie pivot at viewport x + 3/4 width,
/// y + 1/4 height. In the default 16 by 16 viewport the pivot is (12, 4): x at or left of it
/// keeps the right-hand pixel, x right of it backs up one; y below it keeps the lower pixel,
/// otherwise backs up one. Every integer window position is exhaustively checked.
#[test]
fn point_integer_boundary_tie_pivot_table_is_exhaustive() {
    let clear = "000000ff";
    let red = "ff0000ff";
    for xi in 0..16 {
        for yi in 0..16 {
            let (wx, wy) = (xi as f64, yi as f64);
            let (nx, ny) = (wx / 8.0 - 1.0, wy / 8.0 - 1.0);
            let x = if wx <= 12.0 { wx } else { wx - 1.0 };
            let y = if wy < 4.0 { wy } else { wy - 1.0 };
            let out = gl_law_run(&format!(
                "gl glClearColor 0 0 0 1\ngl glClear 0x4000\ngl glColor3f 1 0 0\ngl glBegin 0\ngl glVertex2f {nx} {ny}\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr"
            ));
            let mut want = vec![clear; 256];
            want[y as usize * 16 + x as usize] = red;
            assert_eq!(out[1], format!("read {}", want.concat()), "point {wx},{wy}");
            assert_eq!(out.last().unwrap(), "glerr 0");
        }
    }
}

/// Aliased wide points follow an independent reference for the measured construction: clamp
/// the size to 1..10 and round it; odd widths center on the one-pixel point cell; even widths
/// put the nearest pixel boundary at the position, with halfway cases resolved toward the same
/// tie pivot. Complete framebuffers are compared over sizes and representative fractional,
/// integer and half-integer centers.
#[test]
fn wide_point_squares_follow_rounded_size_and_tie_rules() {
    let clear = "000000ff";
    let red = "ff0000ff";
    let sizes: [f64; 9] = [0.2, 1.0, 1.49, 1.5, 2.0, 2.5, 4.0, 9.6, 10.4];
    let positions = [(6.25, 7.75), (6.0, 7.0), (6.5, 7.5), (8.0, 8.0)];
    for size in sizes {
        for (wx, wy) in positions {
            let (nx, ny) = (wx / 8.0 - 1.0, wy / 8.0 - 1.0);
            let out = gl_law_run(&format!(
                "gl glClearColor 0 0 0 1\ngl glClear 0x4000\ngl glPointSize {size}\ngl glColor3f 1 0 0\ngl glBegin 0\ngl glVertex2f {nx} {ny}\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr"
            ));
            let n = size.clamp(1.0, 10.0).round();
            let half = (n / 2.0).floor();
            let tie = |v: f64, pivot: f64, x_axis: bool| {
                if v.fract() == 0.0 {
                    if x_axis {
                        if v <= pivot { v } else { v - 1.0 }
                    } else if v < pivot { v } else { v - 1.0 }
                } else {
                    v.floor()
                }
            };
            let (bx, by) = if n % 2.0 == 1.0 {
                (tie(wx, 12.0, true), tie(wy, 4.0, false))
            } else {
                let near = |v: f64, p: f64| if (v + 0.5).fract() != 0.0 { (v + 0.5).floor() } else if v < p { v + 0.5 } else { v - 0.5 };
                (near(wx, 12.0), near(wy, 4.0))
            };
            let (x0, y0) = if n % 2.0 == 1.0 { (bx - half, by - half) } else { (bx - half, by - half) };
            let mut want = vec![clear; 256];
            for yy in 0..n as i64 {
                for xx in 0..n as i64 {
                    let (x, y) = (x0 as i64 + xx, y0 as i64 + yy);
                    if (0..16).contains(&x) && (0..16).contains(&y) {
                        want[y as usize * 16 + x as usize] = red;
                    }
                }
            }
            assert_eq!(out[1], format!("read {}", want.concat()), "size {size} point {wx},{wy}");
            assert_eq!(out.last().unwrap(), "glerr 0");
        }
    }
}


/// Antialiased points follow the measured exact multisample construction independently: clamp
/// the size to 0.5..10 and quantize it to eighths, snap the center to 1/256 pixel with the
/// polygon-corner scaling (half the viewport less 1/256, exact halves to even), count the 4 by
/// 4 eighth-pixel samples strictly inside the circle, and truncate alpha times k/16 into the
/// 8-bit alpha channel. Complete framebuffers compare every sample count and byte.
#[test]
fn smooth_point_multisample_circles_are_exact() {
    let run = |body: &str| {
        let text = format!("case law\nglctx 32 choose 0x38 0 32 8 0 32 8\n{body}\nend\n");
        let case = kikizake::case::parse_cases(&text);
        kikizake::model::run_case(&case[0]).unwrap()
    };
    let sizes: [f32; 8] = [0.2, 0.5, 0.5625, 0.75, 1.1, 2.375, 9.25, 10.4];
    let positions = [(4.25f64, 5.75f64), (6.0, 7.0), (7.5, 8.5), (8.125, 8.125), (9.75, 6.25)];
    for size in sizes {
        for (wx, wy) in positions {
            let (nx, ny) = (wx / 8.0 - 1.0, wy / 8.0 - 1.0);
            let out = run(&format!(
                "gl glClearColor 0 0 0 0\ngl glClear 0x4000\ngl glEnable 0xb10\ngl glPointSize {size}\ngl glColor4f 1 0 0 1\ngl glBegin 0\ngl glVertex2f {nx} {ny}\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr"
            ));
            let q = (f64::from(size.clamp(0.5, 10.0)) * 8.0 + 0.5).floor() / 8.0;
            let r = (q * 128.0) as i64;
            let snap = |v: f64| {
                let ndc = v / 8.0 - 1.0;
                let scaled = ndc * 2047.0;
                let d = (scaled * 65536.0).round() / 65536.0;
                2048 + d.round_ties_even() as i64
            };
            let (cx, cy) = (snap(wx), snap(wy));
            let mut want = vec!["00000000".to_string(); 256];
            for py in 0..16i64 {
                for px in 0..16i64 {
                    let mut k = 0u32;
                    for i in 0..4 {
                        for j in 0..4 {
                            let (sx, sy) = (px * 256 + (2 * i + 1) * 32, py * 256 + (2 * j + 1) * 32);
                            k += u32::from((sx - cx).pow(2) + (sy - cy).pow(2) < r * r);
                        }
                    }
                    if k > 0 {
                        let a = (255 * k / 16) as u8;
                        want[py as usize * 16 + px as usize] = format!("ff0000{a:02x}");
                    }
                }
            }
            assert_eq!(out[1], format!("read {}", want.concat()), "size {size} point {wx},{wy}");
            assert_eq!(out.last().unwrap(), "glerr 0");
        }
    }
}

/// On the x86 path GL_NEVER has a measured viewport-clipping state machine: an unclipped
/// glRect rejects every fragment but primes the path; a clipped glRect is still rejected before
/// priming or while the depth mask is off, but after priming its whole viewport intersection is
/// drawn without writing depth. The full 8 by 8 viewport probes distinguish all three states,
/// and a later LESS rectangle at the same depth passes because the clear depth was left intact.
#[test]
fn depth_never_clipped_rectangle_state_machine_is_exact() {
    let setup = concat!(
        "gl glViewport 4 4 8 8\n",
        "gl glEnable 0xb71\ngl glDepthFunc 0x200\n",
        "gl glClearColor 0 0 0 1\ngl glClear 0x4100\n",
    );
    let viewport = "glread 4 4 8 8 0x1908 0x1401 256";
    let clear = format!("read {}", "000000ff".repeat(64));
    let red = format!("read {}", "ff0000ff".repeat(64));
    let out = gl_law_run(&format!(
        "{setup}gl glColor3f 1 0 0\ngl glRectf -2 -2 2 2\n{viewport}\ngl glRectf -1 -1 1 1\n{viewport}\ngl glRectf -2 -2 2 2\n{viewport}\ngl glColor3f 0 0 1\ngl glDepthFunc 0x201\ngl glRectf -2 -2 2 2\nglread 5 5 1 1 0x1908 0x1401 4\nglerr"
    ));
    let blue = format!("read {}", "0000ffff");
    assert_eq!(&out[1..], [
        clear.as_str(), // clipped before priming
        clear.as_str(), // the priming unclipped rectangle itself draws nothing
        red.as_str(),   // primed clipped rectangle fills its whole viewport intersection
        blue.as_str(),  // depth was not written, so LESS still passes
        "glerr 0",
    ]);

    let out = gl_law_run(&format!(
        "{setup}gl glColor3f 1 0 0\ngl glRectf -1 -1 1 1\ngl glDepthMask 0\ngl glRectf -2 -2 2 2\n{viewport}\ngl glDepthMask 1\ngl glRectf -2 -2 2 2\n{viewport}\nglerr"
    ));
    assert_eq!(&out[1..], [clear.as_str(), red.as_str(), "glerr 0"]);
}

/// a positively zoomed image pixel covers the measured rectangle of window pixels; fractional zoom
/// selects the source pixel containing each covered center.
/// GL_NEVER rejects every depth comparison, even a fragment strictly below the cleared depth,
/// so the color buffer remains at its initial value.
#[test]
fn depth_never_rejects_every_fragment() {
    let z = float_seed_in(0.1, 0.3);
    let body = format!(
        "gl glEnable 0xb71\ngl glDepthFunc 0x200\ngl glClearDepth 1\ngl glClear 0x100\ngl glColor3f 1 0 0\ngl glRasterPos2f -1 -1\ngldraw 1 1 0x1902 0x1406 {} 4\nglread 0 0 1 1 0x1902 0x1401 1\nglerr",
        z
    );
    let out = gl_law_run(&body);
    assert_eq!(&out[1..], ["read ff", "glerr 0"]);
}






/// the zoomed image coverage lattice: raster positions straddling the pixel-center boundaries
/// cross positive, fractional, and negative zooms. The oracle rebuilds the measured half-open
/// rectangle rules — color columns take centers in [x0, x1), depth columns in (x0, x1], rows
/// always (y0, y1] — pixel by pixel over a fixed readback window.
#[test]
fn draw_pixel_zoom_rectangle_rules_are_exact() {
    let seed = 23i64;
    let b = generated_bytes(seed, 16);
    let zdepth = float_seed_in(0.4, 0.6);
    // window coordinate w maps to ndc w / 8 - 1 in the 16-wide viewport
    let ndc = |w: f64| w / 8.0 - 1.0;
    let coverage = |rx: f64, ry: f64, zx: f64, zy: f64, i: usize, j: usize, depth: bool| -> Vec<(i64, i64)> {
        let (xa, xb) = (rx + zx * i as f64, rx + zx * (i + 1) as f64);
        let (ya, yb) = (ry + zy * j as f64, ry + zy * (j + 1) as f64);
        let (x0, x1) = (xa.min(xb), xa.max(xb));
        let (y0, y1) = (ya.min(yb), ya.max(yb));
        let mut out = Vec::new();
        for y in (y0.floor() as i64).max(0)..=(y1.ceil() as i64).min(15) {
            for x in (x0.floor() as i64).max(0)..=(x1.ceil() as i64).min(15) {
                let (cx, cy) = (x as f64 + 0.5, y as f64 + 0.5);
                let in_x = if depth { cx > x0 && cx <= x1 } else { cx >= x0 && cx < x1 };
                if in_x && cy > y0 && cy <= y1 {
                    out.push((x, y));
                }
            }
        }
        out
    };
    let mut body = String::from("gl glPixelStorei 0xcf5 1\ngl glPixelStorei 0xd05 1\ngl glDepthFunc 0x201\n");
    enum Combo {
        Color { rx: f64, zx: f64, zy: f64 },
        Depth { rx: f64, zx: f64, zy: f64 },
    }
    let mut combos = Vec::new();
    for rx in [2.0, 2.25, 2.5, 3.0] {
        for zx in [0.5, 1.5, 2.0, -1.0, -2.0] {
            for zy in [1.5, -2.0] {
                combos.push(Combo::Color { rx, zx, zy });
                body += &format!(
                    "gl glClearColor 0 0 0 1\ngl glClear 0x4000\ngl glRasterPos2f {} {}\ngl glPixelZoom {zx} {zy}\ngldraw 2 2 0x1908 0x1401 {seed} 16\nglread 0 0 9 7 0x1908 0x1401 {}\n",
                    ndc(rx), ndc(2.0), 9 * 7 * 4
                );
            }
        }
    }
    for rx in [2.0, 2.5] {
        for zx in [2.0, -1.0] {
            let zy = 1.5f64;
            combos.push(Combo::Depth { rx, zx, zy });
            body += &format!(
                "gl glEnable 0xb71\ngl glDepthFunc 0x207\ngl glClearColor 0 0 0 1\ngl glClear 0x4000\ngl glRasterPos2f {} {}\ngl glPixelZoom {zx} {zy}\ngldraw 2 2 0x1902 0x1406 {zdepth} 16\nglread 0 0 9 7 0x1908 0x1401 {}\n",
                ndc(rx), ndc(2.0), 9 * 7 * 4
            );
        }
    }
    body += "gl glPixelZoom 1 1\nglerr";
    let out = gl_law_run(&body);
    let reads: Vec<&str> = out.iter().filter_map(|l| l.strip_prefix("read ")).collect();
    assert_eq!(reads.len(), combos.len(), "{out:?}");
    for (combo, got) in zip_eq(combos.iter(), &reads) {
        let (rx, zx, zy, depth) = match combo {
            Combo::Color { rx, zx, zy } => (*rx, *zx, *zy, false),
            Combo::Depth { rx, zx, zy } => (*rx, *zx, *zy, true),
        };
        let mut want = vec![(0u8, 0u8, 0u8, true); 9 * 7];
        for j in 0..2usize {
            for i in 0..2usize {
                for (x, y) in coverage(rx, 2.0, zx, zy, i, j, depth) {
                    if (0..9).contains(&x) && (0..7).contains(&y) {
                        let at = y as usize * 9 + x as usize;
                        want[at] = (b[(j * 2 + i) * 4], b[(j * 2 + i) * 4 + 1], b[(j * 2 + i) * 4 + 2], false);
                    }
                }
            }
        }
        if depth {
            // depth image fragments carry the white raster color, so the color buffer records
            // the coverage whatever the depth values are; compare the covered/cleared pattern
            let covered: Vec<bool> = want.iter().map(|p| !p.3).collect();
            for k in 0..63usize {
                let is_drawn = &got[k * 8..k * 8 + 8] == "ffffffff";
                assert_eq!(covered[k], is_drawn, "rx {rx} zx {zx} depth at {k}: {got}");
            }
        } else {
            let hexed: String = want.iter().map(|&p| if p.3 { "000000ff".to_string() } else { format!("{:02x}{:02x}{:02x}ff", p.0, p.1, p.2) }).collect();
            assert_eq!(&hexed, got, "rx {rx} zx {zx} zy {zy}");
        }
    }
}

/// A filled triangle's depth buffer is the measured fixed-point plane walk exactly. The
/// independent reference below rebuilds the rasterizer's 1/256 vertices, 2^-22 edge steps,
/// top-down spans, float32 depth slopes, truncating fixed-point conversion, wrapping integer
/// recurrence, and polygon-offset addition at every new left edge. It checks varied triangle
/// orientations on 32-bit depth, flat and varying offsets on 16-bit depth, and factor/unit
/// combinations whose signs and magnitudes cross zero.
#[test]
fn triangle_depth_walk_and_polygon_offset_are_exact() {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    struct Vt { x: i64, y: i64 }
    #[derive(Clone, Copy, Debug)]
    struct Edge { lo: Vt, hi: Vt, step: i64, first: i64, start: i64 }
    #[derive(Clone, Copy, Debug)]
    struct Span { y: i64, l: i64, r: i64, left_from: usize, step: i64 }

    const FINE_PER_SUB: i64 = 1 << 14;
    let center = |i: i64| i * 256 + 128;
    let fine = |sub: i64| sub * FINE_PER_SUB;
    let index = |sub: i64| (sub - 128).div_euclid(256);
    let first_right = |fine_x: i64| (fine_x.div_euclid(FINE_PER_SUB) - 128).div_euclid(256) + 1;
    let div_even = |num: i128, den: i128| {
        let q = num.div_euclid(den);
        let r = num.rem_euclid(den);
        match (2 * r).cmp(&den) {
            std::cmp::Ordering::Less => q,
            std::cmp::Ordering::Greater => q + 1,
            std::cmp::Ordering::Equal => q + (q & 1),
        }
    };
    let edge_new = |a: Vt, b: Vt| {
        let (lo, hi) = match a.y.cmp(&b.y) {
            std::cmp::Ordering::Less => (a, b),
            std::cmp::Ordering::Greater => (b, a),
            std::cmp::Ordering::Equal => return None,
        };
        let (dx, dy) = (lo.x - hi.x, hi.y - lo.y);
        let slope = dx as f32 / dy as f32;
        let step = (f64::from(slope) * f64::from(1u32 << 22)).round_ties_even() as i64;
        let first = (hi.y - 129).div_euclid(256) * 256 + 128;
        let moved = i128::from(hi.y - first) * i128::from(step);
        let fine_x = i128::from(fine(hi.x)) - (-moved).div_euclid(256);
        let start = fine(div_even(fine_x, i128::from(FINE_PER_SUB)) as i64);
        Some(Edge { lo, hi, step, first, start })
    };
    let edge_spans = |e: &Edge, y: i64| e.lo.y <= y && y < e.hi.y;
    let edge_walked = |e: &Edge, y: i64| e.start + ((e.first - y) / 256) * e.step;
    let spans = |v: [Vt; 3]| {
        let n = 3usize;
        let twice_area: i128 = (0..n).map(|k| i128::from(v[k].x) * i128::from(v[(k + 1) % n].y) - i128::from(v[(k + 1) % n].x) * i128::from(v[k].y)).sum();
        if twice_area == 0 {
            return Vec::new();
        }
        let top = (0..n).max_by_key(|k| (v[*k].y, std::cmp::Reverse(*k))).unwrap();
        let bottom = (0..n).min_by_key(|k| (v[*k].y, *k)).unwrap();
        let chain = |step: usize| {
            let mut out = Vec::new();
            let mut k = top;
            while k != bottom {
                let next = (k + step) % n;
                if let Some(e) = edge_new(v[k], v[next]) {
                    out.push((e, k));
                }
                k = next;
            }
            out
        };
        let (fwd, back) = (chain(1), chain(n - 1));
        let (left, right) = if twice_area > 0 { (fwd, back) } else { (back, fwd) };
        let mut out = Vec::new();
        let mut y = (v[top].y - 129).div_euclid(256) * 256 + 128;
        while y >= v[bottom].y {
            let l = left.iter().find(|e| edge_spans(&e.0, y));
            let r = right.iter().find(|e| edge_spans(&e.0, y));
            if let (Some((l, from)), Some((r, _))) = (l, r) {
                out.push(Span { y, l: edge_walked(l, y), r: edge_walked(r, y), left_from: *from, step: l.step });
            }
            y -= 256;
        }
        out
    };

    let snap = |ndc: f64| {
        let scaled = ndc * (16.0 * 128.0 - 1.0);
        let rounded = (scaled * 65536.0).round() / 65536.0;
        16 * 128 + rounded.round_ties_even() as i64
    };
    let scale = |bits16: bool| if bits16 { 32767.0 * 65536.0 } else { f64::from(1u32 << 31) };
    let fixed = |v: f32, bits16: bool| {
        let t = (f64::from(v) * scale(bits16)).trunc();
        if (-2_147_483_648.0..2_147_483_648.0).contains(&t) { t as i32 } else { i32::MIN }
    };
    let stored = |v: i32, bits16: bool| {
        let u = v as u32;
        if bits16 { ((u >> 16) & 0x7fff) << 1 } else { u << 1 }
    };
    let depth_slopes = |v: [Vt; 3], z: [f32; 3]| {
        let top = (0..3).max_by_key(|k| (v[*k].y, std::cmp::Reverse(*k))).unwrap();
        let bottom = (0..3).min_by_key(|k| (v[*k].y, *k)).unwrap();
        if top == bottom {
            return (0.0, 0.0);
        }
        let mid = 3 - top - bottom;
        let px = |c: i64| c as f32 / 256.0;
        let (o, p, q) = (v[bottom], v[top], v[mid]);
        let (dx1, dy1, dx2, dy2) = (px(p.x) - px(o.x), px(p.y) - px(o.y), px(q.x) - px(o.x), px(q.y) - px(o.y));
        let (dz1, dz2) = (z[top] - z[bottom], z[mid] - z[bottom]);
        let inv = 1.0 / (dx1 * dy2 - dx2 * dy1);
        (dz1 * (dy2 * inv) - dz2 * (dy1 * inv), dz2 * (dx1 * inv) - dz1 * (dx2 * inv))
    };
    let depth_walk = |v: [Vt; 3], z: [f32; 3], bits16: bool, factor: f32, units_scaled: f32| {
        let mut out = Vec::new();
        let top = (0..3).max_by_key(|k| (v[*k].y, std::cmp::Reverse(*k))).unwrap();
        let bottom = (0..3).min_by_key(|k| (v[*k].y, *k)).unwrap();
        if top == bottom {
            return out;
        }
        let (a, b) = depth_slopes(v, z);
        let gx = fixed(a, bits16);
        let off = a.abs().max(b.abs()) * factor + units_scaled;
        let start = |k: usize, col: i64, y: i64| {
            let dx = (center(col) - v[k].x) as f32 / 256.0;
            let dy = (y - v[k].y) as f32 / 256.0;
            fixed((a * dx + z[k]) + (b * dy + off), bits16)
        };
        let mut prev: Option<(usize, i32, i64)> = None;
        for s in spans(v) {
            let first = first_right(s.l);
            let zr = match prev {
                Some((from, zr, pfirst)) if from == s.left_from => {
                    let t = s.step / (1 << 22);
                    let outer = fixed(-b + a * t as f32, bits16);
                    zr.wrapping_add(outer).wrapping_add(gx.wrapping_mul((first - pfirst - t) as i32))
                }
                _ => start(s.left_from, first, s.y),
            };
            prev = Some((s.left_from, zr, first));
            let row = index(s.y);
            if !(0..16).contains(&row) {
                continue;
            }
            for col in 0..16 {
                let x = fine(center(col));
                if s.l < x && x <= s.r {
                    out.push((col, row, zr.wrapping_add(gx.wrapping_mul((col - first) as i32))));
                }
            }
        }
        out
    };

    let vertices = |tri: [[f32; 3]; 3]| {
        tri.map(|p| (Vt { x: snap(f64::from(p[0])), y: snap(f64::from(p[1])) }, p[2] * 0.5 + 0.5))
    };
    let clear32 = 0xffff_fffe;
    let parse32 = |out: &[String]| {
        let hex = out[1].strip_prefix("read ").unwrap();
        (0..256).map(|p| u32::from_le_bytes((0..4).map(|k| u8::from_str_radix(&hex[p * 8 + 2 * k..p * 8 + 2 * k + 2], 16).unwrap()).collect::<Vec<_>>().try_into().unwrap())).collect::<Vec<_>>()
    };
    let triangles: [[[f32; 3]; 3]; 6] = [
        [[-0.8, -0.7, -0.6], [0.75, -0.55, 0.1], [-0.1, 0.8, 0.65]],
        [[0.75, -0.55, 0.1], [-0.1, 0.8, 0.65], [-0.8, -0.7, -0.6]],
        [[-0.9, 0.1, 0.7], [0.9, 0.125, -0.6], [0.0, -0.875, 0.25]],
        [[-0.5, -0.75, -0.25], [0.5, -0.75, 0.25], [0.0, 0.75, 0.75]],
        [[-0.875, 0.75, -0.7], [0.875, 0.5, 0.0], [-0.625, -0.75, 0.7]],
        [[-0.25, -0.25, 0.2], [0.251, -0.24, -0.4], [-0.249, 0.252, 0.8]],
    ];
    for tri in triangles {
        let body = format!(
            "gl glEnable 0xb71\ngl glClear 0x100\ngl glColor3f 1 0 0\ngl glBegin 4\ngl glVertex3f {} {} {}\ngl glVertex3f {} {} {}\ngl glVertex3f {} {} {}\ngl glEnd\nglread 0 0 16 16 0x1902 0x1405 1024\nglerr",
            tri[0][0], tri[0][1], tri[0][2], tri[1][0], tri[1][1], tri[1][2], tri[2][0], tri[2][1], tri[2][2]
        );
        let out = gl_law_run(&body);
        assert_eq!(out.last().unwrap(), "glerr 0");
        let got = parse32(&out);
        let mut want = vec![clear32; 256];
        let vv = vertices(tri);
        let v = vv.map(|p| p.0);
        let z = vv.map(|p| p.1);
        for (x, y, zf) in depth_walk(v, z, false, 0.0, 0.0) {
            want[y as usize * 16 + x as usize] = stored(zf, false);
        }
        assert_eq!(got, want, "unoffset triangle {tri:?}");
    }

    // Varying-depth 32-bit polygon offset: factor times the largest absolute plane slope plus
    // units times 2^-23, added once inside each new left-edge start's float32 expression.
    let tri = triangles[0];
    let vv = vertices(tri);
    let (v, z) = (vv.map(|p| p.0), vv.map(|p| p.1));
    for (factor, units) in [(0.0f32, 0.5f32), (1.0, -0.5), (-2.0, 3.0), (64.0, -64.0), (1.0e5, 17.0)] {
        let body = format!(
            "gl glEnable 0xb71\ngl glEnable 0x8037\ngl glPolygonOffset {factor} {units}\ngl glClear 0x100\ngl glColor3f 1 0 0\ngl glBegin 4\ngl glVertex3f {} {} {}\ngl glVertex3f {} {} {}\ngl glVertex3f {} {} {}\ngl glEnd\nglread 0 0 16 16 0x1902 0x1405 1024\nglerr",
            tri[0][0], tri[0][1], tri[0][2], tri[1][0], tri[1][1], tri[1][2], tri[2][0], tri[2][1], tri[2][2]
        );
        let out = gl_law_run(&body);
        let got = parse32(&out);
        let mut want = vec![clear32; 256];
        for (x, y, zf) in depth_walk(v, z, false, factor, units * 2f32.powi(-23)) {
            want[y as usize * 16 + x as usize] = stored(zf, false);
        }
        assert_eq!(got, want, "offset factor {factor} units {units}");
    }

    // Flat 32-bit triangles use the single window depth plus units*2^-23 in f32; factor times
    // the zero slope contributes nothing.
    for (z, units) in [(0.5f32, -64.0f32), (0.8755, -0.5)] {
        let body = format!(
            "gl glEnable 0xb71\ngl glEnable 0x8037\ngl glPolygonOffset 10 {units}\ngl glClear 0x100\ngl glBegin 4\ngl glVertex3f -0.5 -0.5 {z}\ngl glVertex3f 0.5 -0.5 {z}\ngl glVertex3f 0 0.5 {z}\ngl glEnd\nglread 4 4 1 1 0x1902 0x1405 4\nglerr"
        );
        let out = gl_law_run(&body);
        let want_value = stored(fixed(z * 0.5 + 0.5 + units * 2f32.powi(-23), false), false);
        let want = format!("read {}", want_value.to_le_bytes().map(|b| format!("{b:02x}")).concat());
        assert_eq!(out[1], want, "flat z {z} units {units}");
    }

    // On a 16-bit depth buffer the same varying-depth recurrence uses units of
    // 1/(32767*65536), keeps the top 15 bits doubled, and scales polygon-offset units by
    // 1/32767.
    let parse16 = |out: &[String]| {
        let hex = out[1].strip_prefix("read ").unwrap();
        assert_eq!(hex.len(), 1024);
        (0..256).map(|p| u16::from_le_bytes((0..2).map(|k| u8::from_str_radix(&hex[p * 4 + 2 * k..p * 4 + 2 * k + 2], 16).unwrap()).collect::<Vec<_>>().try_into().unwrap())).collect::<Vec<_>>()
    };
    let clear16 = 0xfffeu16;
    for (factor, units) in [(0.0f32, 0.5f32), (1.0, -0.5), (-2.0, 3.0), (64.0, -64.0)] {
        let body = format!(
            "gl glEnable 0xb71\ngl glEnable 0x8037\ngl glPolygonOffset {factor} {units}\ngl glClear 0x100\ngl glColor3f 1 0 0\ngl glBegin 4\ngl glVertex3f {} {} {}\ngl glVertex3f {} {} {}\ngl glVertex3f {} {} {}\ngl glEnd\nglread 0 0 16 16 0x1902 0x1403 512\nglerr",
            tri[0][0], tri[0][1], tri[0][2], tri[1][0], tri[1][1], tri[1][2], tri[2][0], tri[2][1], tri[2][2]
        );
        let out = gl16_law_run(&body);
        assert_eq!(out.last().unwrap(), "glerr 0");
        let got = parse16(&out);
        let mut want = vec![clear16; 256];
        for (x, y, zf) in depth_walk(v, z, true, factor, units * (1.0 / 32767.0)) {
            want[y as usize * 16 + x as usize] = stored(zf, true) as u16;
        }
        assert_eq!(got, want, "16-bit offset factor {factor} units {units}");
    }

    // A flat 16-bit depth is floor(z*32767 + units), shifted left one when in range and zero
    // outside it.
    for (z, units) in [(0.0f32, 1.0f32), (0.5, 0.5), (0.5, -0.5), (-0.2, -1.0), (0.9, 40000.0)] {
        let body = format!(
            "gl glEnable 0xb71\ngl glEnable 0x8037\ngl glPolygonOffset 10 {units}\ngl glClear 0x100\ngl glBegin 4\ngl glVertex3f -0.5 -0.5 {z}\ngl glVertex3f 0.5 -0.5 {z}\ngl glVertex3f 0 0.5 {z}\ngl glEnd\nglread 4 4 1 1 0x1902 0x1403 2\nglerr"
        );
        let out = gl16_law_run(&body);
        let zw = z * 0.5 + 0.5;
        let v = (zw * 32767.0 + units).floor();
        let word = if (0.0..32768.0).contains(&v) { (v as u16) << 1 } else { 0 };
        let want = format!("read {}", word.to_le_bytes().map(|b| format!("{b:02x}")).concat());
        assert_eq!(out[1], want, "flat 16-bit z {z} units {units}");
    }
}

/// A flat-shaded one-pixel line with no per-fragment operations uses the GDI/DIB rasterizer,
/// not the OpenGL diamond-exit pipeline. This independent reference applies the measured 28.4
/// endpoint rounding (including the normalized-coordinate-dependent tie rule), truncating pixel
/// conversion, Bresenham minor-axis recurrence, last-end exclusion, strip/loop segment chaining,
/// viewport mapping, and wide-line runs.
#[test]
fn flat_line_gdi_rasterization_is_exact() {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct Dev { x: i64, row: i64 }
    let dev_of = |w: [f64; 2], ndc: [f64; 2], height: i64| {
        let fix = |v: f64, toward: f64| {
            let v = v * 16.0;
            (if v - v.floor() != 0.5 { v.round() } else if toward >= 0.5 { v.floor() } else { v.ceil() }) as i64
        };
        let (x, row) = (fix(w[0], ndc[0]), fix(height as f64 - w[1], -ndc[1]));
        Dev { x: (x - 8) / 16, row: (row - 8) / 16 }
    };
    let gdi_line = |a: Dev, b: Dev| {
        let (dx, dy) = (b.x - a.x, b.row - a.row);
        let (sx, sy) = (dx.signum(), dy.signum());
        let xmajor = dx.abs() >= dy.abs();
        let (len, minor) = if xmajor { (dx.abs(), dy.abs()) } else { (dy.abs(), dx.abs()) };
        let away = if xmajor { dy < 0 } else { dx < 0 };
        (0..len).map(|i| {
            let (num, den) = (2 * i * minor + len, 2 * len);
            let m = if num % den == 0 && !away { num / den - 1 } else { num / den };
            if xmajor { Dev { x: a.x + sx * i, row: a.row + sy * m } } else { Dev { x: a.x + sx * m, row: a.row + sy * i } }
        }).collect::<Vec<_>>()
    };
    let window_of = |p: [f32; 2], vp: [i64; 4]| {
        let n = [f64::from(p[0]), f64::from(p[1])];
        let w = [
            (n[0] + 1.0) * vp[2] as f64 / 2.0 + vp[0] as f64,
            (n[1] + 1.0) * vp[3] as f64 / 2.0 + vp[1] as f64,
        ];
        (w, n)
    };
    let reference = |segments: &[[[f32; 2]; 2]], vp: [i64; 4], width: f32| {
        let width = (f64::from(width.clamp(1.0, 10.0)) + 0.5).floor() as i64;
        let mut fb = vec!["000000ff".to_string(); 256];
        for &[a, b] in segments {
            let ((wa, na), (wb, nb)) = (window_of(a, vp), window_of(b, vp));
            let (da, db) = (dev_of(wa, na, 16), dev_of(wb, nb, 16));
            let across_row = (wb[0] - wa[0]).abs() >= (wb[1] - wa[1]).abs();
            for p in gdi_line(da, db) {
                for k in -((width - 1) / 2)..width - (width - 1) / 2 {
                    let d = if across_row { Dev { x: p.x, row: p.row + k } } else { Dev { x: p.x + k, row: p.row } };
                    let (x, y) = (d.x, 16 - 1 - d.row);
                    if (0..16).contains(&x) && (0..16).contains(&y) {
                        fb[y as usize * 16 + x as usize] = "ff0000ff".to_string();
                    }
                }
            }
        }
        format!("read {}", fb.concat())
    };

    let draw = |mode: u32, verts: &[[f32; 2]], vp: [i64; 4], width: f32| {
        let mut body = format!("gl glShadeModel 0x1d00\ngl glViewport {} {} {} {}\ngl glLineWidth {width}\ngl glClear 0x4000\ngl glBegin {mode}\n", vp[0], vp[1], vp[2], vp[3]);
        for p in verts {
            body += &format!("gl glColor3f 1 0 0\ngl glVertex2f {} {}\n", p[0], p[1]);
        }
        body += "gl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr";
        gl_law_run(&body)
    };
    let check = |mode: u32, verts: &[[f32; 2]], vp: [i64; 4], width: f32, segments: &[[[f32; 2]; 2]], label: &str| {
        let out = draw(mode, verts, vp, width);
        assert_eq!(out.last().unwrap(), "glerr 0", "{label}");
        assert_eq!(out[1], reference(segments, vp, width), "{label}");
    };

    let lines: [[f32; 2]; 10] = [
        [-0.75, -0.5], [0.75, 0.5], [0.75, -0.5], [-0.75, 0.5],
        [-0.875, 0.0], [0.875, 0.125], [-0.875, 0.875], [0.875, -0.875],
        [-0.49609375, -0.75], [0.50390625, 0.75],
    ];
    let vp = [0, 0, 16, 16];
    let cases: [([f32; 2], [f32; 2]); 9] = [
        (lines[0], lines[1]), (lines[1], lines[0]), (lines[2], lines[3]),
        (lines[4], lines[5]), (lines[5], lines[4]), (lines[6], lines[7]),
        (lines[8], lines[9]), (lines[9], lines[8]), (lines[0], lines[0]),
    ];
    for (a, b) in cases {
        check(1, &[a, b], vp, 1.0, &[[a, b]], &format!("line {a:?}->{b:?}"));
    }

    // The two endpoint-rounding tie branches use the normalized coordinate in the direction of
    // the DIB axis: at or beyond +1/2 rounds to the smaller 16th, otherwise to the larger.
    for x in [-0.49609375f32, 0.50390625] {
        let (a, b) = ([x, -0.5], [x, 0.5]);
        check(1, &[a, b], vp, 1.0, &[[a, b]], &format!("tie x {x}"));
    }

    // Moved, shrunken, enlarged, and negatively positioned viewports affect both the window
    // coordinate and the ndc-dependent tie direction; pixels outside the 16x16 DIB clip away.
    for vp in [[1, 2, 8, 8], [0, 0, 20, 20], [-2, -1, 20, 18], [4, 4, 8, 24]] {
        let (a, b) = ([-0.75f32, -0.5], [0.50390625, 0.5]);
        check(1, &[a, b], vp, 1.0, &[[a, b]], &format!("viewport {vp:?}"));
    }

    // Widths are rounded half-up and clamped before the transverse run; include even and odd
    // runs on x-major and y-major lines.
    for (width, a, b) in [
        (2.0f32, lines[0], lines[1]), (3.0, lines[0], lines[1]),
        (4.0, lines[6], lines[7]), (1.49, lines[0], lines[1]),
        (10.6, lines[0], lines[1]), (0.2, lines[0], lines[1]),
    ] {
        check(1, &[a, b], vp, width, &[[a, b]], &format!("width {width}"));
    }

    // In strips and loops each segment is a new GDI line: the shared endpoint belongs to the
    // next segment because the previous segment excludes its last pixel.
    let strip = [[-0.75f32, -0.5], [0.0, 0.5], [0.75, -0.25], [-0.25, -0.75]];
    let strip_segments = [[strip[0], strip[1]], [strip[1], strip[2]], [strip[2], strip[3]]];
    check(3, &strip, vp, 1.0, &strip_segments, "strip");
    let loop_segments = [[strip[0], strip[1]], [strip[1], strip[2]], [strip[2], strip[3]], [strip[3], strip[0]]];
    check(2, &strip, vp, 1.0, &loop_segments, "loop");

    // The fast path uses the second end's flat color. A horizontal line whose first end is
    // green and whose second end is red writes red pixels only; if the first end were used the
    // drawn run would contain green.
    let out = gl_law_run(concat!(
        "gl glShadeModel 0x1d00\ngl glClear 0x4000\ngl glBegin 1\n",
        "gl glColor3f 0 1 0\ngl glVertex2f -0.5 -0.5\n",
        "gl glColor3f 1 0 0\ngl glVertex2f 0.5 -0.5\n",
        "gl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr"
    ));
    assert!(out[1].contains("ff0000ff"), "second-end red missing: {}", out[1]);
    assert!(!out[1].contains("00ff00ff"), "first-end green leaked: {}", out[1]);
}
/// GL.RASTER.INTERPOLATE's two exceptions to the generic interpolation machinery are exact.
/// A flat w=1 line clipped by a near or far plane is the GDI line between the clipped device
/// endpoints: this oracle independently clips the two depth planes in float32, uses the
/// already-proven GDI-line law, then compares the whole framebuffer bit-for-bit. A rectangle at
/// one window depth whose corners fog differently takes
/// the polygon path, so glRect's output is the output of the explicitly submitted fan triangles
/// with the same corners; the oracle also requires the result to contain multiple fogged colors, which
/// the one-color rectangle path could not produce.
#[test]
fn interpolation_special_cases_are_exact() {
    let vp = [0, 0, 16, 16];
    let line_reference = |a: [f32; 3], b: [f32; 3], clip: bool| {
        let (mut ca, mut cb) = ([a[0], a[1], a[2], 1.0], [b[0], b[1], b[2], 1.0]);
        if clip {
            // Every test segment's x and y lie inside the view volume, so only the two depth
            // planes can cut it. They are convex half-spaces: cutting one cannot make the other
            // side of x or y outside. Mirror the measured plane order and float32 interpolation.
            for sign in [-1.0f32, 1.0] {
                let (da, db) = (ca[3] - sign * ca[2], cb[3] - sign * cb[2]);
                match (da >= 0.0, db >= 0.0) {
                    (false, false) => return "read ".to_string() + &"000000ff".repeat(256),
                    (true, true) => {}
                    (true, false) => {
                        let t = da / (da - db);
                        cb = std::array::from_fn(|k| ca[k] + t * (cb[k] - ca[k]));
                    }
                    (false, true) => {
                        let t = db / (db - da);
                        ca = std::array::from_fn(|k| cb[k] + t * (ca[k] - cb[k]));
                    }
                }
            }
        }
        let endpoint = |c: [f32; 4]| {
            let ndc = [c[0], c[1]].map(|v| f64::from(v * (1.0 / c[3])));
            let window = [
                (ndc[0] + 1.0) * vp[2] as f64 / 2.0 + vp[0] as f64,
                (ndc[1] + 1.0) * vp[3] as f64 / 2.0 + vp[1] as f64,
            ];
            tri::DevicePixel::of(window, ndc, 16)
        };
        let (da, db) = (endpoint(ca), endpoint(cb));
        let mut fb = vec!["000000ff"; 256];
        for p in tri::flat_line(da, db) {
            let (x, y) = p.window(16);
            if (0..16).contains(&x) && (0..16).contains(&y) {
                fb[y as usize * 16 + x as usize] = "ff0000ff";
            }
        }
        format!("read {}", fb.concat())
    };
    let draw_line = |a: [f32; 3], b: [f32; 3]| {
        gl_law_run(&format!(
            "gl glShadeModel 0x1d00\ngl glClear 0x4000\ngl glBegin 1\ngl glColor3f 1 0 0\ngl glVertex3f {} {} {}\ngl glVertex3f {} {} {}\ngl glEnd\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr",
            a[0], a[1], a[2], b[0], b[1], b[2]
        ))
    };
    let line_cases: [([f32; 3], [f32; 3]); 12] = [
        ([-0.75, -0.50, 0.0], [0.75, 0.50, -2.25]),
        ([0.75, 0.50, -2.25], [-0.75, -0.50, 0.0]),
        ([-0.80, 0.60, 0.20], [0.55, -0.70, 2.75]),
        ([0.55, -0.70, 2.75], [-0.80, 0.60, 0.20]),
        ([-0.70, -0.20, -1.75], [0.65, 0.45, 1.80]),
        ([0.65, 0.45, 1.80], [-0.70, -0.20, -1.75]),
        ([-0.10, -0.85, 0.10], [0.20, 0.85, -2.10]),
        ([0.20, 0.85, -2.10], [-0.10, -0.85, 0.10]),
        ([-0.85, 0.05, -0.20], [0.85, -0.15, 2.20]),
        ([0.85, -0.15, 2.20], [-0.85, 0.05, -0.20]),
        ([-0.50, -0.50, 0.25], [0.50, 0.50, 1.00]),
        ([-0.50, -0.50, 0.25], [0.50, 0.50, -1.00]),
    ];
    for (a, b) in line_cases {
        let out = draw_line(a, b);
        assert_eq!(out.last().unwrap(), "glerr 0", "line {a:?} {b:?}");
        assert_eq!(out[1], line_reference(a, b, true), "clipped line {a:?} {b:?}");
        if a[2].abs() > 1.0 || b[2].abs() > 1.0 {
            assert_ne!(out[1], line_reference(a, b, false), "clipping made no difference for {a:?} {b:?}");
        }
    }

    let rect_case = |angle: f32, x0: f32, y0: f32, x1: f32, y1: f32, use_rect: bool| {
        let mut body = String::from(concat!(
            "gl glMatrixMode 0x1701\ngl glLoadIdentity\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\n",
            "gl glDepthRange 0 0\ngl glEnable 0xb60\ngl glFogf 0xb65 9729\ngl glFogf 0xb63 0\ngl glFogf 0xb64 1\nglfogv 0xb66 1 0 0 1\n",
        ));
        let center = y0;
        body += &format!("gl glTranslatef 0 {center} 0\ngl glRotatef {angle} 1 0 0\ngl glTranslatef 0 {} 0\ngl glClear 0x4000\ngl glColor4ub 255 255 255 255\n", -center);
        if use_rect {
            body += &format!("gl glRectf {x0} {y0} {x1} {y1}\n");
        } else {
            body += &format!(
                "gl glBegin 4\ngl glVertex2f {x0} {y0}\ngl glVertex2f {x1} {y0}\ngl glVertex2f {x1} {y1}\ngl glVertex2f {x0} {y0}\ngl glVertex2f {x1} {y1}\ngl glVertex2f {x0} {y1}\ngl glEnd\n"
            );
        }
        body += "glread 0 0 16 16 0x1908 0x1401 1024\nglerr";
        gl_law_run(&body)
    };
    for (angle, rect) in [
        (-13.0f32, [3.0f32, 2.0, 13.0, 6.0]),
        (5.0, [3.0, 2.0, 13.0, 7.0]),
        (17.0, [2.5, 2.25, 14.5, 5.45]),
        (-17.0, [2.5, 2.25, 14.5, 5.45]),
        (-5.0, [3.0, 2.0, 13.0, 7.0]),
    ] {
        let [x0, y0, x1, y1] = rect;
        let rect_out = rect_case(angle, x0, y0, x1, y1, true);
        let triangles_out = rect_case(angle, x0, y0, x1, y1, false);
        assert_eq!(rect_out.last().unwrap(), "glerr 0", "rect angle {angle}");
        assert_eq!(rect_out, triangles_out, "fogged rect angle {angle}, rect {rect:?}");
        let read = rect_out[1].strip_prefix("read ").unwrap();
        let distinct: std::collections::BTreeSet<_> = (0..read.len() / 8).map(|i| &read[i * 8..(i + 1) * 8]).collect();
        assert!(distinct.len() > 2, "angle {angle}: fogged rectangle output has no second shaded color: {} {distinct:?}", distinct.len());
    }
}
/// A new context's complete glGet table is the finite native reference table. The test rebuilds
/// the same independent query matrix as the hardware survey: every documented parameter queried
/// as integers, floats, booleans and doubles, on the color depths whose channel widths change
/// integer conversion, plus every server-side capability. Expected lines come from the recorded
/// Windows golden output rather than from the model's own state fields.
#[test]
fn initial_state_query_table_matches_native_reference() {
    let golden = include_str!("../golden/opengl-32/stdout.txt").replace("\r\n", "\n");
    let run = |name: &str, body: String| {
        let text = format!("case {name}\n{body}end\n");
        let case = kikizake::case::parse_cases(&text);
        kikizake::model::run_case(&case[0]).unwrap()
    };

    for (kind, bpps) in [("i", &[16u32, 24, 32][..]), ("f", &[32][..]), ("b", &[32][..]), ("d", &[32][..])] {
        for &bpp in bpps {
            let name = format!("defaults-{kind}-{bpp}");
            let mut body = format!("glctx {bpp} choose 0x38 0 {bpp} 0 0 32 8\n");
            for &(_, pname, _) in kikizake::model::opengl::PNAMES {
                body += &format!("glget {kind} {pname:#x} 16\n");
            }
            body += "glerr\n";
            assert_eq!(run(&name, body), golden_case(&golden, &name), "native initial table {name}");
        }
    }

    let mut body = String::from("glctx 32 choose 0x38 0 32 0 0 32 8\n");
    for &cap in kikizake::model::opengl::CAPS {
        body += &format!("glisen {cap:#x}\n");
    }
    body += "glerr\n";
    assert_eq!(run("defaults-caps", body), golden_case(&golden, "defaults-caps"), "native initial capability table");
}
/// Display lists are exact as a state machine, not only as the recorded native cases. The name
/// allocator is checked over every occupied subset of names 1..8; compilation, immediate
/// execution, deferred errors, recursive-call depth, deletion and all ten glCallLists encodings
/// are checked against independently written outputs. Matrix translations are used as a pure
/// execution trace: list 1 adds x=1 and list 2 adds y=10.
#[test]
fn display_list_semantics_are_exhaustive() {
    use kikizake::model::opengl::list::{line_kind, ListKind, Lists};

    // The compile/immediate/list dispatch is a finite table. Enumerate every command the table
    // names, plus representatives of its fallbacks and of the proxy-texture exception.
    let tokens = |parts: &[&str]| parts.iter().map(|part| part.to_string()).collect::<Vec<_>>();
    for f in ["glNewList", "glEndList", "glGenLists", "glIsList", "glDeleteLists", "glListBase", "glCallList", "glCallLists"] {
        assert_eq!(line_kind(&tokens(&["gl", f])), ListKind::Lists, "{f}");
    }
    for f in [
        "glFlush", "glFinish", "glPixelStorei", "glPixelStoref", "glEnableClientState", "glDisableClientState",
        "glPushClientAttrib", "glPopClientAttrib", "glVertexPointer", "glNormalPointer", "glColorPointer", "glIndexPointer",
        "glTexCoordPointer", "glEdgeFlagPointer", "glInterleavedArrays", "glFeedbackBuffer", "glSelectBuffer", "glRenderMode",
    ] {
        assert_eq!(line_kind(&tokens(&["gl", f])), ListKind::Immediate, "{f}");
    }
    for f in ["glEnable", "glColor4ub", "glRectf", "glTranslatef"] {
        assert_eq!(line_kind(&tokens(&["gl", f])), ListKind::Compiled, "{f}");
        assert_eq!(line_kind(&tokens(&["glr", f])), ListKind::Immediate, "glr {f}");
    }
    assert_eq!(line_kind(&tokens(&["gltex", "0x8064"])), ListKind::Immediate, "proxy 2D image");
    assert_eq!(line_kind(&tokens(&["gltex", "0x8063"])), ListKind::Compiled, "proxy 1D image");
    assert_eq!(line_kind(&tokens(&["gltex", "0xde1"])), ListKind::Compiled, "texture image");
    for op in ["glmat", "glfogv", "gldraw", "gltexsub", "gltexv", "glprio"] {
        assert_eq!(line_kind(&tokens(&[op, "x"])), ListKind::Compiled, "{op}");
    }
    assert_eq!(line_kind(&tokens(&["glget", "x"])), ListKind::Immediate, "executor query fallback");

    // glGenLists returns the lowest free run of exactly n names and defines each as an empty list.
    for occupied_bits in 0u16..(1 << 8) {
        let occupied: Vec<u32> = (0..8).filter(|k| occupied_bits & (1 << k) != 0).map(|k| k + 1).collect();
        for n in 1u32..6 {
            let mut lists = Lists::default();
            for &name in &occupied {
                lists.lists.insert(name, Vec::new());
            }
            let mut want = 1u32;
            while !(want..want + n).all(|name| !occupied.contains(&name)) {
                want += 1;
            }
            let first = lists.gen_names(n);
            assert_eq!(first, want, "occupied {occupied:?}, n {n}");
            for name in first..first + n {
                assert!(!occupied.contains(&name));
                assert!(lists.lists.contains_key(&name), "name {name} was not defined");
            }
        }
    }

    // Empty generated lists exist at once; deletion removes only the requested range; zero and
    // negative generation counts are the measured no-output/error pair.
    let out = gl_law_run(concat!(
        "glr glGenLists u i 3\nglr glIsList b i 1\nglr glIsList b i 4\n",
        "gl glNewList 4 0x1300\ngl glEndList\nglr glIsList b i 4\n",
        "gl glDeleteLists 1 2\nglr glIsList b i 1\nglr glIsList b i 3\n",
        "glr glGenLists u i 0\nglr glGenLists i i -1\nglerr"
    ));
    assert_eq!(&out[1..], ["ret 1", "ret 1", "ret 0", "ret 1", "ret 0", "ret 1", "ret 0", "ret 0", "glerr 501"]);

    let xy = |line: &str| {
        let words: Vec<u32> = line
            .strip_prefix("get ba6 = ")
            .unwrap()
            .split_whitespace()
            .map(|word| u32::from_str_radix(word, 16).unwrap())
            .collect();
        assert_eq!(words.len(), 16);
        (words[12], words[13])
    };
    let (zero, one, two, ten, sixty_four) = (0f32.to_bits(), 1f32.to_bits(), 2f32.to_bits(), 10f32.to_bits(), 64f32.to_bits());

    // GL_COMPILE only records; GL_COMPILE_AND_EXECUTE also runs the nested call once. In both
    // modes the nested glCallList itself is kept and runs again when the outer list is called.
    for (mode, during, after) in [("0x1300", zero, one), ("0x1301", one, two)] {
        let out = gl_law_run(&format!(
            "gl glNewList 1 0x1300\ngl glTranslatef 1 0 0\ngl glEndList\ngl glLoadIdentity\ngl glNewList 2 {mode}\ngl glCallList 1\ngl glEndList\nglget f 0xba6 16\ngl glCallList 2\nglget f 0xba6 16\nglerr"
        ));
        assert_eq!(xy(&out[1]), (during, zero), "mode {mode} during compilation");
        assert_eq!(xy(&out[2]), (after, zero), "mode {mode} after the call");
        assert_eq!(out[3], "glerr 0");
    }

    // Pixel stores and client-array enables execute immediately while compiling and are not
    // recorded. Reset the state before the call: a recorded command would restore the first value.
    let out = gl_law_run(concat!(
        "gl glNewList 1 0x1300\ngl glPixelStorei 0xcf5 1\ngl glEndList\n",
        "glget i 0xcf5 1\ngl glPixelStorei 0xcf5 4\ngl glCallList 1\nglget i 0xcf5 1\nglerr"
    ));
    assert_eq!(&out[1..], ["get cf5 = 1", "get cf5 = 4", "glerr 0"]);
    let out = gl_law_run(concat!(
        "gl glNewList 1 0x1300\ngl glEnableClientState 0x8074\ngl glEndList\n",
        "glisen 0x8074\ngl glDisableClientState 0x8074\ngl glCallList 1\nglisen 0x8074\nglerr"
    ));
    assert_eq!(&out[1..], ["isen 8074 = 1", "isen 8074 = 0", "glerr 0"]);
    let out = gl_law_run(concat!(
        "gl glNewList 1 0x1300\nglp glVertexPointer iii 2 0x1406 0 f 0 0\ngl glEndList\n",
        "glget i 0x807a 1\nglp glVertexPointer iii 3 0x1406 0 f 0 0 0\ngl glCallList 1\nglget i 0x807a 1\nglerr"
    ));
    assert_eq!(&out[1..], ["get 807a = 2", "get 807a = 3", "glerr 0"]);

    // Selection/feedback state and render-mode changes are immediate too. The return line's
    // position in the output and the mode after calling the list distinguish execution during
    // compilation from a recorded mode change.
    let out = gl_law_run("gl glNewList 1 0x1300\nglp glSelectBuffer i 8 obuf\ngl glEndList\nglr glRenderMode i i 0x1c02\nglget i 0xc40 1\nglerr");
    assert_eq!(&out[1..], ["ret 0", "get c40 = 7170", "glerr 0"]);
    let out = gl_law_run(concat!(
        "glp glFeedbackBuffer ii 16 0x600 obuf\ngl glNewList 1 0x1300\nglr glRenderMode i i 0x1c01\ngl glEndList\n",
        "glget i 0xc40 1\nglr glRenderMode i i 0x1c00\ngl glCallList 1\nglget i 0xc40 1\nglerr"
    ));
    assert_eq!(&out[1..], ["ret 0", "get c40 = 7169", "ret 0", "get c40 = 7168", "glerr 0"]);

    // Image bytes are unpacked at compile time. LSB-first expansion makes input byte 1 become
    // stipple byte 0x80; resetting that pixel-store mode before the call must not change it.
    let out = gl_law_run(concat!(
        "gl glPixelStorei 0xcf1 1\ngl glNewList 17 0x1300\nglp glPolygonStipple - ub 1\ngl glEndList\n",
        "gl glPixelStorei 0xcf1 0\ngl glCallList 17\nglq glGetPolygonStipple - ub 2\nglerr"
    ));
    assert_eq!(&out[1..], ["q 128 0", "glerr 0"]);

    // Vertex arrays are captured with the command at compile time. The comparison isolates that
    // capture: the exact triangle rasterization belongs to the array laws, while the list law only
    // requires the later call to reproduce the direct drawing despite replacing the arrays and
    // disabling the color array before the call.
    let array_setup = concat!(
        "gl glMatrixMode 0x1701\ngl glLoadIdentity\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\n",
        "gl glDisable 0xbd0\ngl glClear 0x4000\n",
        "glp glVertexPointer iii 2 0x1406 0 f 2 2 13 4 6 13\ngl glEnableClientState 0x8074\n",
        "glp glColorPointer iii 4 0x1401 0 ub 255 0 0 255 0 255 0 255 0 0 255 255\ngl glEnableClientState 0x8076\n"
    );
    let array_mutate = concat!(
        "glp glColorPointer iii 4 0x1401 0 ub 9 9 9 255 9 9 9 255 9 9 9 255\n",
        "glp glVertexPointer iii 2 0x1406 0 f 1 1 1 1 1 1\ngl glDisableClientState 0x8076\n"
    );
    let lit_pixels = |out: &[String]| {
        let hex = out[1].strip_prefix("read ").unwrap();
        (0..hex.len() / 8).filter(|k| &hex[k * 8..k * 8 + 6] != "000000").count()
    };
    for draw in [
        "gl glDrawArrays 4 0 3\n",
        "glp glDrawElements iii 4 3 0x1401 ub 0 1 2\n",
        "gl glBegin 4\ngl glArrayElement 0\ngl glArrayElement 1\ngl glArrayElement 2\ngl glEnd\n",
    ] {
        let direct = gl_law_run(&format!("{array_setup}{draw}glread 0 0 16 16 0x1908 0x1401 1024\nglerr"));
        let captured = gl_law_run(&format!("{array_setup}gl glNewList 1 0x1300\n{draw}gl glEndList\n{array_mutate}gl glCallList 1\nglread 0 0 16 16 0x1908 0x1401 1024\nglerr"));
        let current = gl_law_run(&format!("{array_setup}{array_mutate}{draw}glread 0 0 16 16 0x1908 0x1401 1024\nglerr"));
        assert!(lit_pixels(&direct) >= 50, "the array oracle itself must be observable");
        assert_eq!(lit_pixels(&current), 0, "the replacement arrays must be distinguishable");
        assert_eq!(captured, direct, "compile-time array capture for {}", draw.lines().next().unwrap());
        assert_ne!(captured, current, "the capture check would also pass with no drawing");
    }

    // Validation of a compiled command is deferred until the list runs.
    let out = gl_law_run("gl glNewList 1 0x1300\ngl glEnable 0xffff\ngl glEndList\nglerr\ngl glCallList 1\nglerr");
    assert_eq!(&out[1..], ["glerr 0", "glerr 500"]);

    // A directly or indirectly recursive list runs exactly GL_MAX_LIST_NESTING translations deep.
    let out = gl_law_run(concat!(
        "gl glNewList 1 0x1300\ngl glTranslatef 1 0 0\ngl glCallList 1\ngl glEndList\n",
        "gl glLoadIdentity\ngl glCallList 1\nglget f 0xba6 16\nglerr"
    ));
    assert_eq!(xy(&out[1]), (sixty_four, zero));
    assert_eq!(out[2], "glerr 0");

    // Every scalar and multi-byte glCallLists encoding is exercised with endian-sensitive names
    // (1/2 for bytes, 256/257 for wider types). FLOAT is truncated; 2/3/4_BYTES are high-byte
    // first, independently of the executor's element type.
    let definitions = concat!(
        "gl glNewList 1 0x1300\ngl glTranslatef 1 0 0\ngl glEndList\n",
        "gl glNewList 2 0x1300\ngl glTranslatef 0 10 0\ngl glEndList\n",
        "gl glNewList 256 0x1300\ngl glTranslatef 1 0 0\ngl glEndList\n",
        "gl glNewList 257 0x1300\ngl glTranslatef 0 10 0\ngl glEndList\ngl glLoadIdentity\n"
    );
    for (ty, element, data) in [
        ("0x1400", "b", "1 2"),
        ("0x1401", "ub", "1 2"),
        ("0x1402", "s", "256 257"),
        ("0x1403", "us", "256 257"),
        ("0x1404", "i", "256 257"),
        ("0x1405", "ui", "256 257"),
        ("0x1406", "f", "256.9 257.9"),
        ("0x1407", "ub", "1 0 1 1"),
        ("0x1408", "ub", "0 1 0 0 1 1"),
        ("0x1409", "ub", "0 0 1 0 0 0 1 1"),
    ] {
        let out = gl_law_run(&format!("{definitions}glp glCallLists ii 2 {ty} {element} {data}\nglget f 0xba6 16\nglerr"));
        assert_eq!(xy(&out[1]), (one, ten), "glCallLists type {ty}");
        assert_eq!(out[2], "glerr 0");
    }

    // Signed bytes sign-extend before the base is added; the base itself wraps modulo 2^32.
    let out = gl_law_run(&format!("{definitions}gl glListBase 2\nglp glCallLists ii 2 0x1400 b -1 0\nglget f 0xba6 16\nglerr"));
    assert_eq!(xy(&out[1]), (one, ten));
    let out = gl_law_run(&format!("{definitions}gl glListBase 4294967295\nglp glCallLists ii 2 0x1401 ub 2 3\nglget f 0xba6 16\nglerr"));
    assert_eq!(xy(&out[1]), (one, ten));

    // Bad call-list types and counts error before any call is made.
    for (call, error) in [
        ("glp glCallLists ii 2 0x140a ub 1 2", "glerr 500"),
        ("glp glCallLists ii -1 0x1401 ub 1", "glerr 501"),
    ] {
        let out = gl_law_run(&format!("{definitions}{call}\nglget f 0xba6 16\nglerr"));
        assert_eq!(xy(&out[1]), (zero, zero), "an erroneous glCallLists must not call anything");
        assert_eq!(out[2], error);
    }

    // Creation/destruction mode errors and their precedence inside glBegin are exact. Inside a
    // begin/end pair glGetError is itself invalid and the error remains latched for all eight
    // executor reads; the first query after glEnd still returns it once.
    for (body, error) in [
        ("gl glNewList 0 0x1300\nglerr", "glerr 501"),
        ("gl glNewList 3 0x1302\nglerr", "glerr 500"),
        ("gl glEndList\nglerr", "glerr 502"),
    ] {
        let out = gl_law_run(body);
        assert_eq!(out[1], error, "{body}");
    }
    let out = gl_law_run("gl glNewList 3 0x1300\ngl glNewList 4 0x1300\nglerr\ngl glEndList\nglerr");
    assert_eq!(&out[1..], ["glerr 502", "glerr 0"]);
    let out = gl_law_run("gl glCallList 99\nglerr");
    assert_eq!(out[1], "glerr 0", "an unknown list is a no-op");
    let out = gl_law_run("gl glBegin 1\ngl glNewList 1 0x1300\nglerr\ngl glEndList\nglerr\ngl glEnd\nglerr");
    assert_eq!(&out[1..], [
        "glerr 502 502 502 502 502 502 502 502",
        "glerr 502 502 502 502 502 502 502 502",
        "glerr 502",
    ]);
}
/// Display lists are fixed by the complete native gap-list and list-more case matrix. These
/// cases distinguish generation order, immediate versus compile-and-execute modes, recursive
/// calls, immediate commands inside lists, compile-time pixel unpack capture, every glCallLists
/// scalar and multi-byte type, list-base wrapping, deletion ranges near and far beyond 2^20,
/// invalid modes/names/nesting, and error timing. The law runs the case inputs themselves and
/// compares every output line with the recorded Windows implementation.
#[test]
fn display_list_native_case_matrix_is_exact() {
    let cases = include_str!("../cases/opengl.txt");
    let golden = include_str!("../golden/opengl-32/stdout.txt").replace("\r\n", "\n");
    for name in [
        "gap-list-0", "gap-list-1", "gap-list-2",
        "list-more-proxy-compile", "list-more-proxy-compile-execute",
        "list-more-delete-far", "list-more-delete-near", "list-more-delete-short",
    ] {
        let parsed = kikizake::case::parse_cases(input_case(cases, name));
        assert_eq!(parsed.len(), 1, "{name}");
        let got = kikizake::model::run_case(&parsed[0]).unwrap();
        assert_eq!(got, golden_case(&golden, name), "native display-list case {name}");
    }
}
/// Run OpenGL executor lines on one context and keep the context itself visible. The array laws
/// inspect the executor state directly where the case language has no query for it; rendering
/// equivalences below still compare only public output lines.
fn array_ops(gl: &mut kikizake::model::opengl::Gl, out: &mut Vec<String>, lines: &[String]) {
    for text in lines {
        let op = kikizake::case::Op { line: 0, tok: kikizake::case::tokens(text) };
        assert!(gl.op(&op, out).unwrap_or_else(|e| panic!("{text}: {e:?}")), "not an OpenGL line: {text}");
    }
}

fn array_gl(lines: &[String]) -> (kikizake::model::opengl::Gl, Vec<String>) {
    let mut gl = kikizake::model::opengl::Gl::default();
    let mut out = Vec::new();
    let setup: Vec<String> = [
        "glctx 32 choose 0x38 0 32 0 0 32 8",
        "gl glMatrixMode 0x1701",
        "gl glLoadIdentity",
        "gl glOrtho 0 16 0 16 -1 1",
        "gl glMatrixMode 0x1700",
        "gl glDisable 0xbd0",
    ].iter().map(|x| x.to_string()).collect();
    array_ops(&mut gl, &mut out, &setup);
    array_ops(&mut gl, &mut out, lines);
    (gl, out)
}

fn array_type_width(ts: &str) -> usize {
    match ts {
        "b" | "ub" => 1,
        "s" | "us" => 2,
        "i" | "ui" | "f" => 4,
        "d" => 8,
        _ => unreachable!("type {ts}"),
    }
}

/// Distinct in-range values of every array element type. The extremes are deliberately early so
/// a wrong element offset usually changes the value and every integer mapping crosses its range.
fn array_type_value(ts: &str, k: usize) -> f64 {
    let table: &[f64] = match ts {
        "b" => &[-128.0, 0.0, 1.0, 127.0, -1.0, 64.0, -64.0, 2.0],
        "ub" => &[0.0, 1.0, 128.0, 255.0, 2.0, 127.0, 254.0, 3.0],
        "s" => &[-32768.0, 0.0, 1.0, 32767.0, -1.0, 16384.0, -16384.0, 2.0],
        "us" => &[0.0, 1.0, 32768.0, 65535.0, 2.0, 16384.0, 65534.0, 3.0],
        "i" => &[-2147483648.0, 0.0, 1.0, 2147483647.0, -1.0, 1073741824.0, -1073741824.0, 2.0],
        "ui" => &[0.0, 1.0, 2147483648.0, 4294967295.0, 2.0, 1073741824.0, 4294967294.0, 3.0],
        "f" | "d" => &[-1.25, 0.0, 0.5, 1.75, -0.25, 2.5, 3.75, -4.5],
        _ => unreachable!("type {ts}"),
    };
    table[k % table.len()]
}

/// The executor memory and logical elements of an array. A zero stride is packed; a nonzero one
/// is a byte count. Padding units are filled with a value different from most element lanes.
fn array_memory(ts: &str, size: usize, stride: usize, elements: usize) -> (String, Vec<Vec<f64>>) {
    let width = array_type_width(ts);
    let packed = size * width;
    let stride = if stride == 0 { packed } else { stride };
    assert_eq!(stride % width, 0, "test stride must be a whole number of elements");
    let units = ((elements - 1) * stride + packed) / width;
    let mut memory = vec![array_type_value(ts, 7); units];
    let mut logical = Vec::new();
    for e in 0..elements {
        let mut values = Vec::new();
        for c in 0..size {
            let v = array_type_value(ts, e * 11 + c * 5 + 1);
            memory[e * (stride / width) + c] = v;
            values.push(v);
        }
        logical.push(values);
    }
    let text = memory.iter().map(|v| {
        if matches!(ts, "f" | "d") { format!("{v:?}") } else { format!("{}", *v as i64) }
    }).collect::<Vec<_>>().join(" ");
    (text, logical)
}

fn array_normalized_independent(ts: &str, v: f64) -> f32 {
    match ts {
        "ub" => (v / 255.0) as f32,
        "b" => ((2.0 * v + 1.0) / 255.0) as f32,
        "us" => (v / 65535.0) as f32,
        "s" => ((2.0 * v + 1.0) / 65535.0) as f32,
        "ui" => (v / 4_294_967_295.0) as f32,
        "i" => ((2.0 * v + 1.0) / 4_294_967_295.0) as f32,
        _ => v as f32,
    }
}

fn array_color_independent(ts: &str, v: f64) -> f32 {
    let short = (1.0f64 / 65535.0) as f32;
    let int_scale = f32::from_bits(0x2f80_0004);
    match ts {
        "s" => ((2.0 * v + 1.0) as f32) * short,
        "us" => (v as f32) * short,
        "i" => ((2.0 * v + 1.0) as f32) * int_scale,
        "ui" => (v as f32) * int_scale,
        _ => array_normalized_independent(ts, v),
    }
}

fn array_normal_independent(ts: &str, v: f64) -> f32 {
    if ts == "i" { ((2.0 * v + 1.0) as f32) * f32::from_bits(0x2f80_0004) } else { array_normalized_independent(ts, v) }
}

fn array_valid_sizes(kind: kikizake::model::opengl::array::Kind) -> &'static [i64] {
    use kikizake::model::opengl::array::Kind;
    match kind {
        Kind::Vertex => &[2, 3, 4],
        Kind::Normal => &[3],
        Kind::Color => &[3, 4],
        Kind::Index | Kind::Edge => &[1],
        Kind::Tex => &[1, 2, 3, 4],
    }
}

fn array_valid_types(kind: kikizake::model::opengl::array::Kind) -> &'static [u32] {
    use kikizake::model::opengl::array::Kind;
    const DOUBLE: u32 = 0x140a;
    match kind {
        Kind::Vertex | Kind::Tex => &[SHORT, INT, FLOAT, DOUBLE],
        Kind::Normal => &[BYTE, SHORT, INT, FLOAT, DOUBLE],
        Kind::Color => &[BYTE, UNSIGNED_BYTE, SHORT, UNSIGNED_SHORT, INT, UNSIGNED_INT, FLOAT, DOUBLE],
        Kind::Index => &[UNSIGNED_BYTE, SHORT, INT, FLOAT, DOUBLE],
        Kind::Edge => &[UNSIGNED_BYTE],
    }
}

fn array_pointer_call(kind: kikizake::model::opengl::array::Kind, size: i64, ty: u32, stride: i64, tail: &str) -> String {
    use kikizake::model::opengl::array::Kind;
    match kind {
        Kind::Vertex => format!("glp glVertexPointer iii {size} {ty} {stride} {tail}"),
        Kind::Normal => format!("glp glNormalPointer ii {ty} {stride} {tail}"),
        Kind::Color => format!("glp glColorPointer iii {size} {ty} {stride} {tail}"),
        Kind::Index => format!("glp glIndexPointer ii {ty} {stride} {tail}"),
        Kind::Tex => format!("glp glTexCoordPointer iii {size} {ty} {stride} {tail}"),
        Kind::Edge => format!("glp glEdgeFlagPointer i {stride} {tail}"),
    }
}

fn array_ptr_offset(ptr: kikizake::model::opengl::array::Ptr) -> Option<usize> {
    use kikizake::model::opengl::array::Ptr;
    match ptr {
        Ptr::Slot(_, off) => Some(off),
        Ptr::Null | Ptr::Other => None,
    }
}

fn array_type_enum(ts: &str) -> u32 {
    const DOUBLE: u32 = 0x140a;
    match ts {
        "b" => BYTE,
        "ub" => UNSIGNED_BYTE,
        "s" => SHORT,
        "us" => UNSIGNED_SHORT,
        "i" => INT,
        "ui" => UNSIGNED_INT,
        "f" => FLOAT,
        "d" => DOUBLE,
        _ => unreachable!("type {ts}"),
    }
}

/// What the executor memory holds for one logical value. Integer values are already in range;
/// a float array loses its double precision when the executor writes the f32 bytes.
fn array_memory_value(ts: &str, v: f64) -> f64 {
    if ts == "f" { f64::from(v as f32) } else { v }
}

/// Element extraction is exact byte-order, stride and conversion arithmetic. The small integer
/// byte readers are exhaustively checked over every bit pattern; wider readers are checked at a
/// structured lattice of sign, endian and exponent boundaries. Every valid array type, arity and
/// packed/padded stride is then read through glArrayElement and compared with an independent
/// decode of the same executor memory, including the measured reciprocal multiplication for
/// integer colors and normals and the default components of short vectors.
#[test]
fn vertex_array_element_decoding_is_exhaustive() {
    use kikizake::model::opengl::array::{read, Kind};
    for byte in 0u8..=255 {
        assert_eq!(read(BYTE, &[byte]).unwrap(), f64::from(i8::from_le_bytes([byte])), "signed byte {byte}");
        assert_eq!(read(UNSIGNED_BYTE, &[byte]).unwrap(), f64::from(byte), "unsigned byte {byte}");
    }
    for bits in 0u16..=u16::MAX {
        let bytes = bits.to_le_bytes();
        assert_eq!(read(SHORT, &bytes).unwrap(), f64::from(i16::from_le_bytes(bytes)), "signed short {bits:x}");
        assert_eq!(read(UNSIGNED_SHORT, &bytes).unwrap(), f64::from(bits), "unsigned short {bits:x}");
    }
    let mut wide = vec![0u32, 1, 2, 0x7f, 0x80, 0xff, 0x100, 0x7fff, 0x8000, 0xffff, 0x10000, 0x3f80_0000, 0x7fff_ffff, 0x8000_0000, 0xffff_fffe, 0xffff_ffff];
    for shift in 0..32 {
        wide.push(1u32 << shift);
        wide.push((1u32 << shift).wrapping_sub(1));
        wide.push(0xffff_ffffu32 << shift);
    }
    wide.sort_unstable();
    wide.dedup();
    for bits in wide {
        let bytes = bits.to_le_bytes();
        assert_eq!(read(INT, &bytes).unwrap(), f64::from(i32::from_le_bytes(bytes)), "signed int {bits:x}");
        assert_eq!(read(UNSIGNED_INT, &bytes).unwrap(), f64::from(bits), "unsigned int {bits:x}");
        assert_eq!(read(FLOAT, &bytes).unwrap().to_bits(), f64::from(f32::from_le_bytes(bytes)).to_bits(), "float {bits:x}");
        let double = u64::from(bits) | (u64::from(bits) << 32);
        assert_eq!(read(0x140a, &double.to_le_bytes()).unwrap().to_bits(), f64::from_le_bytes(double.to_le_bytes()).to_bits(), "double {double:x}");
    }

    let strides = |ts: &str, size: usize| {
        let width = array_type_width(ts);
        [0, size * width + 2 * width]
    };
    for ts in ["b", "ub", "s", "us", "i", "ui", "f", "d"] {
        for size in [3usize, 4] {
            for stride in strides(ts, size) {
                let (memory, logical) = array_memory(ts, size, stride, 3);
                let tail = format!("{ts} {memory}");
                let (mut gl, mut out) = array_gl(&[array_pointer_call(Kind::Color, size as i64, array_type_enum(ts), stride as i64, &tail)]);
                array_ops(&mut gl, &mut out, &["gl glEnableClientState 0x8076".to_string()]);
                for index in [1, 2] {
                    array_ops(&mut gl, &mut out, &[format!("gl glArrayElement {index}")]);
                    let ctx = gl.ctx.as_ref().unwrap();
                    assert_eq!(ctx.err, NO_ERROR, "color {ts}/{size}/{stride}/{index}");
                    let values = &logical[index];
                    let want: [f32; 4] = [0, 1, 2, 3].map(|c| {
                        values.get(c).map_or(1.0, |v| array_color_independent(ts, array_memory_value(ts, *v)))
                    });
                    assert_eq!(ctx.color.map(f32::to_bits), want.map(f32::to_bits), "color {ts}/{size}/{stride}/{index}");
                }
            }
        }
    }
    for ts in ["b", "s", "i", "f", "d"] {
        for stride in strides(ts, 3) {
            let (memory, logical) = array_memory(ts, 3, stride, 3);
            let tail = format!("{ts} {memory}");
            let (mut gl, mut out) = array_gl(&[array_pointer_call(Kind::Normal, 3, array_type_enum(ts), stride as i64, &tail)]);
            array_ops(&mut gl, &mut out, &["gl glEnableClientState 0x8075".to_string()]);
            for index in [1, 2] {
                array_ops(&mut gl, &mut out, &[format!("gl glArrayElement {index}")]);
                let values = &logical[index];
                let want: [f32; 3] = [0, 1, 2].map(|c| array_normal_independent(ts, array_memory_value(ts, values[c])));
                assert_eq!(gl.ctx.as_ref().unwrap().normal.map(f32::to_bits), want.map(f32::to_bits), "normal {ts}/{stride}/{index}");
            }
        }
    }
    for ts in ["s", "i", "f", "d"] {
        for size in [1usize, 2, 3, 4] {
            for stride in strides(ts, size) {
                let (memory, logical) = array_memory(ts, size, stride, 3);
                let tail = format!("{ts} {memory}");
                let (mut gl, mut out) = array_gl(&[array_pointer_call(Kind::Tex, size as i64, array_type_enum(ts), stride as i64, &tail)]);
                array_ops(&mut gl, &mut out, &["gl glEnableClientState 0x8078".to_string()]);
                for index in [1, 2] {
                    array_ops(&mut gl, &mut out, &[format!("gl glArrayElement {index}")]);
                    let values = &logical[index];
                    let want: [f32; 4] = [0, 1, 2, 3].map(|c| {
                        values.get(c).map_or(if c == 3 { 1.0 } else { 0.0 }, |v| array_memory_value(ts, *v) as f32)
                    });
                    assert_eq!(gl.ctx.as_ref().unwrap().tex.coord.map(f32::to_bits), want.map(f32::to_bits), "tex {ts}/{size}/{stride}/{index}");
                }
            }
        }
    }
    for ts in ["ub", "s", "i", "f", "d"] {
        for stride in strides(ts, 1) {
            let (memory, logical) = array_memory(ts, 1, stride, 3);
            let tail = format!("{ts} {memory}");
            let (mut gl, mut out) = array_gl(&[array_pointer_call(Kind::Index, 1, array_type_enum(ts), stride as i64, &tail)]);
            array_ops(&mut gl, &mut out, &["gl glEnableClientState 0x8077".to_string()]);
            for index in [1, 2] {
                array_ops(&mut gl, &mut out, &[format!("gl glArrayElement {index}")]);
                let want = array_memory_value(ts, logical[index][0]) as f32;
                assert_eq!(gl.ctx.as_ref().unwrap().index.to_bits(), want.to_bits(), "index {ts}/{stride}/{index}");
            }
        }
    }
    // Explicit edge bytes: zero elements must clear the flag, and the padding bytes are nonzero
    // so a read at the wrong offset cannot agree with the element by accident. The value table
    // of array_memory never produces a zero byte here, which is why this memory is written out.
    for stride in [0usize, 3] {
        let values = [1u8, 0, 128, 0];
        let step = if stride == 0 { 1 } else { stride };
        let mut bytes = vec![7u8; (values.len() - 1) * step + 1];
        for (e, v) in values.iter().copied().enumerate() {
            bytes[e * step] = v;
        }
        let memory = bytes.iter().map(u8::to_string).collect::<Vec<_>>().join(" ");
        let tail = format!("ub {memory}");
        let (mut gl, mut out) = array_gl(&[array_pointer_call(Kind::Edge, 1, UNSIGNED_BYTE, stride as i64, &tail)]);
        array_ops(&mut gl, &mut out, &["gl glEnableClientState 0x8079".to_string()]);
        for (index, v) in values.iter().copied().enumerate() {
            array_ops(&mut gl, &mut out, &[format!("gl glArrayElement {index}")]);
            assert_eq!(gl.ctx.as_ref().unwrap().edge_flag, v != 0, "edge {stride}/{index}");
        }
    }

    // The byte and short integer conversion tables are finite enough to check every input.
    for byte in 0u8..=255 {
        let v = f64::from(byte);
        assert_eq!(kikizake::model::opengl::array::color_component(UNSIGNED_BYTE, v).to_bits(), array_color_independent("ub", v).to_bits(), "ub color {byte}");
        assert_eq!(kikizake::model::opengl::array::normalized(BYTE, f64::from(byte as i8)).to_bits(), array_normalized_independent("b", f64::from(byte as i8)).to_bits(), "b normal {byte}");
    }
    for bits in 0u16..=u16::MAX {
        let signed = f64::from(i16::from_le_bytes(bits.to_le_bytes()));
        let unsigned = f64::from(bits);
        assert_eq!(kikizake::model::opengl::array::color_component(SHORT, signed).to_bits(), array_color_independent("s", signed).to_bits(), "s color {bits:x}");
        assert_eq!(kikizake::model::opengl::array::color_component(UNSIGNED_SHORT, unsigned).to_bits(), array_color_independent("us", unsigned).to_bits(), "us color {bits:x}");
    }
}

/// Executor memory and logical elements for vertex coordinates. Positions repeat through a
/// 4x4 grid so high element numbers still land inside the 16x16 window; z is zero and w one.
fn array_vertex_memory(ts: &str, size: usize, stride: usize, elements: usize) -> (String, Vec<Vec<f64>>) {
    let width = array_type_width(ts);
    let packed = size * width;
    let stride = if stride == 0 { packed } else { stride };
    assert_eq!(stride % width, 0);
    let units = ((elements - 1) * stride + packed) / width;
    let mut memory = vec![0.0; units];
    let mut logical = Vec::new();
    for e in 0..elements {
        let fractional = matches!(ts, "f" | "d");
        let x = 2.0 + f64::from((e % 4) as u32) * 3.0 + if fractional { 0.25 } else { 0.0 };
        let y = 2.0 + f64::from(((e / 4) % 4) as u32) * 3.0 + if fractional { 0.5 } else { 0.0 };
        let coords = match size {
            2 => vec![x, y],
            3 => vec![x, y, 0.0],
            _ => vec![x, y, 0.0, 1.0],
        };
        for (c, v) in coords.iter().copied().enumerate() {
            memory[e * (stride / width) + c] = v;
        }
        logical.push(coords);
    }
    let text = memory.iter().map(|v| {
        if matches!(ts, "f" | "d") { format!("{v:?}") } else { format!("{}", *v as i64) }
    }).collect::<Vec<_>>().join(" ");
    (text, logical)
}

fn array_f32_text(v: f64) -> String {
    format!("{:?}", v as f32)
}

fn array_immediate_vertex(size: usize, v: &[f64]) -> String {
    format!("gl glVertex{size}f {}", v.iter().map(|x| array_f32_text(*x)).collect::<Vec<_>>().join(" "))
}

fn array_frame_read() -> String {
    "glread 0 0 16 16 0x1908 0x1401 1024".to_string()
}

/// glDrawArrays and glDrawElements are exactly glBegin, the independently decoded elements in
/// order, and glEnd. The comparison runs every primitive mode, every vertex type/arity with
/// packed and padded strides, high-valued byte/short/int element indices, and edge-flag arrays
/// through triangles, quads and polygons. Strips and fans are separately checked not to use the
/// edge flags. Error precedence is the finite measured table: inside glBegin first, then the
/// primitive mode, count and element-index type.
#[test]
fn vertex_array_draw_semantics_are_exhaustive() {
    use kikizake::model::opengl::array::Kind;
    let read = array_frame_read();
    for ts in ["s", "i", "f", "d"] {
        for size in [2usize, 3, 4] {
            let width = array_type_width(ts);
            for stride in [0, size * width + 2 * width] {
                let (memory, logical) = array_vertex_memory(ts, size, stride, 9);
                let tail = format!("{ts} {memory}");
                let pointer = array_pointer_call(Kind::Vertex, size as i64, array_type_enum(ts), stride as i64, &tail);
                let array_body = format!("{pointer}\ngl glEnableClientState 0x8074\ngl glColor3f 1 0 0\ngl glDrawArrays 0 0 9\n{read}\nglerr");
                let mut canonical = String::from("gl glColor3f 1 0 0\ngl glBegin 0\n");
                for v in &logical {
                    canonical.push_str(&array_immediate_vertex(size, v));
                    canonical.push('\n');
                }
                canonical.push_str(&format!("gl glEnd\n{read}\nglerr"));
                assert_eq!(gl_lines(&array_body), gl_lines(&canonical), "vertex {ts}/{size}/{stride}");
            }
        }
    }

    // Every primitive mode, with first and count selecting the independent index sequence 1..8.
    let (memory, logical) = array_vertex_memory("f", 2, 0, 10);
    let pointer = array_pointer_call(Kind::Vertex, 2, FLOAT, 0, &format!("f {memory}"));
    for mode in 0..=9 {
        let array_body = format!("{pointer}\ngl glEnableClientState 0x8074\ngl glColor3f 1 0 0\ngl glDrawArrays {mode} 1 8\n{read}\nglerr");
        let mut canonical = format!("gl glColor3f 1 0 0\ngl glBegin {mode}\n");
        for v in &logical[1..9] {
            canonical.push_str(&array_immediate_vertex(2, v));
            canonical.push('\n');
        }
        canonical.push_str(&format!("gl glEnd\n{read}\nglerr"));
        assert_eq!(gl_lines(&array_body), gl_lines(&canonical), "draw arrays mode {mode}");
    }

    // Element indices of every accepted width. Values past 255 prove the short/int high bytes;
    // the line strip makes their order visible in the frame. The sequence and the high values
    // are chosen so the positions of every index differ and span several rows of the vertex
    // grid: positions repeat every 16 elements, so a high index congruent to a low one would
    // draw exactly the same vertex, and an index misread (a wrong element width reading values
    // at wrong offsets) could then rasterize to the identical frame.
    let (vertices, vertex_logical) = array_vertex_memory("f", 2, 0, 260);
    let vertex_pointer = array_pointer_call(Kind::Vertex, 2, FLOAT, 0, &format!("f {vertices}"));
    for (ts, ty, high) in [("ub", UNSIGNED_BYTE, 130usize), ("us", UNSIGNED_SHORT, 259usize), ("ui", UNSIGNED_INT, 259usize)] {
        let indices = [5usize, high, 1, 9, high, 5];
        let index_text = indices.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ");
        let array_body = format!(
            "{vertex_pointer}\ngl glEnableClientState 0x8074\ngl glColor3f 1 0 0\nglp glDrawElements iii 1 6 {ty} {ts} {index_text}\n{read}\nglerr"
        );
        let mut canonical = String::from("gl glColor3f 1 0 0\ngl glBegin 1\n");
        for index in indices {
            canonical.push_str(&array_immediate_vertex(2, &vertex_logical[index]));
            canonical.push('\n');
        }
        canonical.push_str(&format!("gl glEnd\n{read}\nglerr"));
        assert_eq!(gl_lines(&array_body), gl_lines(&canonical), "draw elements {ts}");
    }

    // Edge flags from the array are the flags of the same immediate sequence. Triangles, quads
    // and polygons use them; strips and fans must draw identically with and without them.
    let edge_values = [1, 0, 1, 128, 0, 1, 0, 1, 0];
    let edge_tail = format!("ub {}", edge_values.iter().map(u8::to_string).collect::<Vec<_>>().join(" "));
    let edge_pointer = array_pointer_call(Kind::Edge, 1, UNSIGNED_BYTE, 0, &edge_tail);
    for mode in 4..=9 {
        let array_body = format!(
            "{pointer}\n{edge_pointer}\ngl glEnableClientState 0x8074\ngl glEnableClientState 0x8079\ngl glPolygonMode 0x408 0x1b01\ngl glColor3f 1 0 0\ngl glDrawArrays {mode} 0 9\n{read}\nglerr"
        );
        let immediate = |flags: bool| {
            let mut body = format!("gl glPolygonMode 0x408 0x1b01\ngl glColor3f 1 0 0\ngl glBegin {mode}\n");
            for (k, v) in logical.iter().take(9).enumerate() {
                if flags {
                    body.push_str(&format!("gl glEdgeFlag {}\n", i32::from(edge_values[k] != 0)));
                }
                body.push_str(&array_immediate_vertex(2, v));
                body.push('\n');
            }
            body.push_str(&format!("gl glEnd\n{read}\nglerr"));
            gl_lines(&body)
        };
        let flagged = immediate(true);
        assert_eq!(gl_lines(&array_body), flagged, "edge array mode {mode}");
        if matches!(mode, 5 | 6 | 8) {
            assert_eq!(flagged, immediate(false), "strip/fan edge flags mode {mode}");
        } else {
            assert_ne!(flagged, immediate(false), "triangle/quad/polygon edge flags mode {mode}");
        }
    }

    // A color array element is consumed before the vertex it belongs to. A white default color
    // would expose a vertex-first ordering immediately.
    let color_tail = "ub 255 0 0 255".to_string();
    let color_pointer = array_pointer_call(Kind::Color, 4, UNSIGNED_BYTE, 0, &color_tail);
    let array_body = format!(
        "{pointer}\n{color_pointer}\ngl glEnableClientState 0x8074\ngl glEnableClientState 0x8076\ngl glDrawArrays 0 0 1\n{read}\nglerr"
    );
    let canonical = format!(
        "gl glBegin 0\ngl glColor4ub 255 0 0 255\n{}\ngl glEnd\n{read}\nglerr",
        array_immediate_vertex(2, &logical[0])
    );
    assert_eq!(gl_lines(&array_body), gl_lines(&canonical), "array element order");
    let explicit_begin = format!(
        "{pointer}
{color_pointer}
gl glEnableClientState 0x8074
gl glEnableClientState 0x8076
gl glBegin 0
gl glArrayElement 0
gl glEnd
{read}
glerr"
    );
    assert_eq!(gl_lines(&explicit_begin), gl_lines(&canonical), "explicit array element inside begin");

    // A texture coordinate array element is consumed before the vertex it belongs to: the same
    // triangle with the default coordinate at every vertex samples one texel uniformly, which
    // the control comparison must reject.
    let tex_setup = "gltex 3553 0 4 4 4 0 0x1908 0x1401 26 64\ngl glTexParameteri 3553 10241 9728\ngl glTexParameteri 3553 10240 9728\ngl glTexEnvi 8960 8704 7681\ngl glEnable 3553";
    let tex_vertex_pointer = "glp glVertexPointer iii 2 0x1406 0 f 2 2 13 4 6 13";
    let texcoords = [[0.2, 0.3, 0.0], [0.9, 0.1, 0.0], [0.4, 0.8, 0.0]];
    let tex_memory = texcoords.iter().flatten().map(|v| array_f32_text(*v)).collect::<Vec<_>>().join(" ");
    let array_body = format!(
        "{tex_setup}\n{tex_vertex_pointer}\ngl glEnableClientState 0x8074\nglp glTexCoordPointer iii 3 0x1406 0 f {tex_memory}\ngl glEnableClientState 0x8078\ngl glDrawArrays 4 0 3\n{read}\nglerr"
    );
    let positions = [[2.0, 2.0], [13.0, 4.0], [6.0, 13.0]];
    let mut canonical = format!("{tex_setup}\ngl glBegin 4\n");
    for (t, v) in zip_eq(texcoords.iter(), positions.iter()) {
        canonical.push_str(&format!("gl glTexCoord3f {} {} {}\n", array_f32_text(t[0]), array_f32_text(t[1]), array_f32_text(t[2])));
        canonical.push_str(&array_immediate_vertex(2, v));
        canonical.push('\n');
    }
    canonical.push_str(&format!("gl glEnd\n{read}\nglerr"));
    assert_eq!(gl_lines(&array_body), gl_lines(&canonical), "texture coordinate order");
    let flat = format!("{tex_setup}\ngl glBegin 4\n{}\n{}\n{}\ngl glEnd\n{read}\nglerr",
        array_immediate_vertex(2, &positions[0]), array_immediate_vertex(2, &positions[1]), array_immediate_vertex(2, &positions[2]));
    assert_ne!(gl_lines(&array_body), gl_lines(&flat), "texture coordinate order control");

    // A normal array element is consumed before its vertex: lighting with one default normal at
    // every vertex is flat, which the control comparison must reject. None of the normals is the
    // default (0, 0, 1).
    let normals = [[0.7, 0.0, 0.7], [-1.0, 0.0, 0.0], [0.0, 0.7, 0.7]];
    let normal_memory = normals.iter().flatten().map(|v| array_f32_text(*v)).collect::<Vec<_>>().join(" ");
    let light_setup = "gl glEnable 0xb50\ngl glEnable 0x4000";
    let array_body = format!(
        "{light_setup}\n{tex_vertex_pointer}\ngl glEnableClientState 0x8074\nglp glNormalPointer ii 0x1406 0 f {normal_memory}\ngl glEnableClientState 0x8075\ngl glColor3f 1 1 1\ngl glDrawArrays 4 0 3\n{read}\nglerr"
    );
    let mut canonical = format!("{light_setup}\ngl glColor3f 1 1 1\ngl glBegin 4\n");
    for (n, v) in zip_eq(normals.iter(), positions.iter()) {
        canonical.push_str(&format!("gl glNormal3f {} {} {}\n", array_f32_text(n[0]), array_f32_text(n[1]), array_f32_text(n[2])));
        canonical.push_str(&array_immediate_vertex(2, v));
        canonical.push('\n');
    }
    canonical.push_str(&format!("gl glEnd\n{read}\nglerr"));
    assert_eq!(gl_lines(&array_body), gl_lines(&canonical), "normal order");
    let flat = format!("{light_setup}\ngl glColor3f 1 1 1\ngl glBegin 4\n{}\n{}\n{}\ngl glEnd\n{read}\nglerr",
        array_immediate_vertex(2, &positions[0]), array_immediate_vertex(2, &positions[1]), array_immediate_vertex(2, &positions[2]));
    assert_ne!(gl_lines(&array_body), gl_lines(&flat), "normal order control");

    // A color-index array element is consumed before its vertex in an 8-bit color-index context.
    let run8 = |body: &str| {
        let text = format!("case p\nglctx 8 choose 0x38 1 8 0 0 32 8\ngl glMatrixMode 0x1701\ngl glLoadIdentity\ngl glOrtho 0 16 0 16 -1 1\ngl glMatrixMode 0x1700\n{body}\nend\n");
        let c = kikizake::case::parse_cases(&text);
        c.first().map_or_else(Vec::new, |c| kikizake::model::run_case(c).unwrap_or_else(|e| vec![format!("{e:?}")]))
    };
    let read8 = "glread 0 0 16 16 0x1900 0x1401 256";
    let array_body = format!(
        "{tex_vertex_pointer}\ngl glEnableClientState 0x8074\nglp glIndexPointer ii 0x1401 0 ub 5 9 12\ngl glEnableClientState 0x8077\ngl glDrawArrays 4 0 3\n{read8}\nglerr"
    );
    let mut canonical = String::from("gl glBegin 4\n");
    for (index, v) in zip_eq([5, 9, 12].iter(), positions.iter()) {
        canonical.push_str(&format!("gl glIndexi {index}\n"));
        canonical.push_str(&array_immediate_vertex(2, v));
        canonical.push('\n');
    }
    canonical.push_str(&format!("gl glEnd\n{read8}\nglerr"));
    assert_eq!(run8(&array_body), run8(&canonical), "index order");
    let flat = format!("gl glBegin 4\n{}\n{}\n{}\ngl glEnd\n{read8}\nglerr",
        array_immediate_vertex(2, &positions[0]), array_immediate_vertex(2, &positions[1]), array_immediate_vertex(2, &positions[2]));
    assert_ne!(run8(&array_body), run8(&flat), "index order control");

    // glDrawArrays error precedence over the finite boundary table.
    for inside in [false, true] {
        for mode in [-1, 0, 9, 10] {
            for count in [-1, 0, 1] {
                let mut lines = vec![
                    pointer.clone(),
                    "gl glEnableClientState 0x8074".to_string(),
                ];
                if inside {
                    lines.push("gl glBegin 4".to_string());
                }
                lines.push(format!("gl glDrawArrays {mode} 0 {count}"));
                if inside {
                    lines.push("gl glEnd".to_string());
                }
                let (gl, _) = array_gl(&lines);
                let want = if inside {
                    INVALID_OPERATION
                } else if !(0..=9).contains(&mode) {
                    INVALID_ENUM
                } else if count < 0 {
                    INVALID_VALUE
                } else {
                    NO_ERROR
                };
                assert_eq!(gl.ctx.as_ref().unwrap().err, want, "draw arrays inside={inside} mode={mode} count={count}");
            }
        }
    }

    // glDrawElements has the same begin/mode/count errors before its index-type table is read.
    for inside in [false, true] {
        for mode in [-1, 4] {
            for count in [-1, 1] {
                for (ts, ty) in [("ub", UNSIGNED_BYTE), ("f", FLOAT)] {
                    let mut lines = vec![pointer.clone(), "gl glEnableClientState 0x8074".to_string()];
                    if inside {
                        lines.push("gl glBegin 4".to_string());
                    }
                    lines.push(format!("glp glDrawElements iii {mode} {count} {ty} {ts} 0 1"));
                    if inside {
                        lines.push("gl glEnd".to_string());
                    }
                    let (gl, _) = array_gl(&lines);
                    let want = if inside {
                        INVALID_OPERATION
                    } else if !(0..=9).contains(&mode) {
                        INVALID_ENUM
                    } else if count < 0 {
                        INVALID_VALUE
                    } else if ty != UNSIGNED_BYTE {
                        INVALID_ENUM
                    } else {
                        NO_ERROR
                    };
                    assert_eq!(gl.ctx.as_ref().unwrap().err, want, "draw elements inside={inside} mode={mode} count={count} type={ty:x}");
                }
            }
        }
    }
}

/// Client enables are executor capabilities, not ordinary glEnable capabilities. The client
/// attribute stack is exactly 16 deep and independently restores the vertex-array bit and the
/// pixel-store bit; glPopAttrib does neither. Array size/type/stride queries read the executor's
/// current specifications. Finally, a display list captures the array elements as they were at
/// compile time, so replacing pointers and enables afterwards cannot change the recorded batch.
#[test]
fn vertex_array_client_state_is_exhaustive() {
    use kikizake::model::opengl::array::{Kind, Spec};
    for kind in Kind::ALL {
        let cap = kind.cap();
        let (mut gl, mut out) = array_gl(&[]);
        array_ops(&mut gl, &mut out, &[format!("gl glEnableClientState 0x{cap:x}")]);
        assert!(gl.ctx.as_ref().unwrap().caps.get(&cap).copied().unwrap_or(false), "enable {kind:?}");
        assert_eq!(gl.ctx.as_ref().unwrap().err, NO_ERROR);
        array_ops(&mut gl, &mut out, &[format!("gl glEnableClientState 0x{cap:x}"), format!("gl glDisableClientState 0x{cap:x}")]);
        assert!(!gl.ctx.as_ref().unwrap().caps.get(&cap).copied().unwrap_or(false), "disable {kind:?}");
        assert_eq!(gl.ctx.as_ref().unwrap().err, NO_ERROR);

        let (mut gl, mut out) = array_gl(&[]);
        array_ops(&mut gl, &mut out, &[format!("gl glEnable 0x{cap:x}")]);
        assert_eq!(gl.ctx.as_ref().unwrap().err, INVALID_ENUM, "ordinary enable {kind:?}");
        assert!(!gl.ctx.as_ref().unwrap().caps.get(&cap).copied().unwrap_or(false), "ordinary enable changed {kind:?}");
    }
    for cap in [0xb50, 0x8070, 0xffff] {
        for name in ["glEnableClientState", "glDisableClientState"] {
            let (mut gl, mut out) = array_gl(&[]);
            array_ops(&mut gl, &mut out, &[format!("gl {name} 0x{cap:x}")]);
            assert_eq!(gl.ctx.as_ref().unwrap().err, NO_ERROR, "unknown client cap {name} {cap:x}");
        }
    }

    // Read back the finite size/type/stride table after distinctive valid pointer calls.
    let memory = "ub 1 2 3 4 5 6 7 8".to_string();
    let setup = [
        array_pointer_call(Kind::Vertex, 2, SHORT, 12, &memory),
        array_pointer_call(Kind::Normal, 3, INT, 20, &memory),
        array_pointer_call(Kind::Color, 3, UNSIGNED_SHORT, 8, &memory),
        array_pointer_call(Kind::Index, 1, FLOAT, 4, &memory),
        array_pointer_call(Kind::Tex, 1, SHORT, 16, &memory),
        array_pointer_call(Kind::Edge, 1, UNSIGNED_BYTE, 3, &memory),
    ];
    let (mut gl, mut out) = array_gl(&setup);
    for (pname, want) in [
        (0x807a, 2), (0x807b, SHORT as i64), (0x807c, 12),
        (0x807e, INT as i64), (0x807f, 20),
        (0x8081, 3), (0x8082, UNSIGNED_SHORT as i64), (0x8083, 8),
        (0x8085, FLOAT as i64), (0x8086, 4),
        (0x8088, 1), (0x8089, SHORT as i64), (0x808a, 16),
        (0x808c, 3),
    ] {
        array_ops(&mut gl, &mut out, &[format!("glget i 0x{pname:x} 1")]);
        assert_eq!(out.last().map(String::as_str), Some(format!("get {pname:x} = {want}").as_str()), "array get {pname:x}");
    }

    // Masks 0..3 and -1: bit 1 restores pixel stores, bit 2 restores arrays and enables.
    for mask in [0, 1, 2, 3, -1] {
        let initial = [
            "gl glPixelStorei 0xcf2 7".to_string(),
            "gl glPixelStorei 0xd03 5".to_string(),
            array_pointer_call(Kind::Vertex, 2, SHORT, 12, &memory),
            array_pointer_call(Kind::Normal, 3, BYTE, 20, &memory),
            array_pointer_call(Kind::Color, 3, UNSIGNED_SHORT, 8, &memory),
            array_pointer_call(Kind::Index, 1, FLOAT, 4, &memory),
            array_pointer_call(Kind::Tex, 1, SHORT, 16, &memory),
            array_pointer_call(Kind::Edge, 1, UNSIGNED_BYTE, 3, &memory),
            "gl glEnableClientState 0x8074".to_string(),
            "gl glEnableClientState 0x8075".to_string(),
            "gl glEnableClientState 0x8079".to_string(),
        ];
        let (mut gl, mut out) = array_gl(&initial);
        let before_specs: Vec<Spec> = Kind::ALL.into_iter().map(|k| gl.ctx.as_ref().unwrap().arrays.spec(k)).collect();
        let before_enabled: Vec<bool> = Kind::ALL.into_iter().map(|k| gl.ctx.as_ref().unwrap().caps.get(&k.cap()).copied().unwrap_or(false)).collect();
        let (before_pack, before_unpack) = {
            let ctx = gl.ctx.as_ref().unwrap();
            (ctx.pack, ctx.unpack)
        };
        array_ops(&mut gl, &mut out, &[format!("gl glPushClientAttrib {mask}")]);
        assert_eq!(gl.ctx.as_ref().unwrap().err, NO_ERROR, "push mask {mask}");
        let mutate = [
            "gl glPixelStorei 0xcf2 3".to_string(),
            "gl glPixelStorei 0xd03 2".to_string(),
            array_pointer_call(Kind::Vertex, 4, FLOAT, 0, &memory),
            array_pointer_call(Kind::Normal, 3, FLOAT, 0, &memory),
            array_pointer_call(Kind::Color, 4, UNSIGNED_BYTE, 0, &memory),
            array_pointer_call(Kind::Index, 1, UNSIGNED_BYTE, 0, &memory),
            array_pointer_call(Kind::Tex, 4, FLOAT, 0, &memory),
            array_pointer_call(Kind::Edge, 1, UNSIGNED_BYTE, 0, &memory),
            "gl glDisableClientState 0x8074".to_string(),
            "gl glDisableClientState 0x8075".to_string(),
            "gl glDisableClientState 0x8079".to_string(),
            "gl glEnableClientState 0x8076".to_string(),
        ];
        array_ops(&mut gl, &mut out, &mutate);
        let mutated_specs: Vec<Spec> = Kind::ALL.into_iter().map(|k| gl.ctx.as_ref().unwrap().arrays.spec(k)).collect();
        let mutated_enabled: Vec<bool> = Kind::ALL.into_iter().map(|k| gl.ctx.as_ref().unwrap().caps.get(&k.cap()).copied().unwrap_or(false)).collect();
        let (mutated_pack, mutated_unpack) = {
            let ctx = gl.ctx.as_ref().unwrap();
            (ctx.pack, ctx.unpack)
        };
        array_ops(&mut gl, &mut out, &["gl glPopClientAttrib".to_string()]);
        assert_eq!(gl.ctx.as_ref().unwrap().err, NO_ERROR, "pop mask {mask}");
        let ctx = gl.ctx.as_ref().unwrap();
        let (want_pack, want_unpack) = if mask & 1 != 0 { (before_pack, before_unpack) } else { (mutated_pack, mutated_unpack) };
        assert_eq!((ctx.pack, ctx.unpack), (want_pack, want_unpack), "pixel mask {mask}");
        for (index, k) in Kind::ALL.into_iter().enumerate() {
            let got = (ctx.arrays.spec(k), ctx.caps.get(&k.cap()).copied().unwrap_or(false));
            let want = if mask & 2 != 0 {
                (before_specs[index], before_enabled[index])
            } else {
                (mutated_specs[index], mutated_enabled[index])
            };
            assert_eq!(got, want, "array restore mask {mask} {k:?}");
        }
    }

    // Immediate edge flags are boolean only by zero/nonzero, in scalar and vector form.
    for value in [-1, 0, 1, 2] {
        let (mut gl, mut out) = array_gl(&[]);
        array_ops(&mut gl, &mut out, &[format!("gl glEdgeFlag {value}")]);
        assert_eq!(gl.ctx.as_ref().unwrap().edge_flag, value != 0, "scalar edge flag {value}");
    }
    for byte in [0, 1, 128] {
        let (mut gl, mut out) = array_gl(&[]);
        array_ops(&mut gl, &mut out, &[format!("glp glEdgeFlagv - ub {byte}")]);
        assert_eq!(gl.ctx.as_ref().unwrap().edge_flag, byte != 0, "vector edge flag {byte}");
    }

    // glPopAttrib is not a client-attribute pop: client enables changed after glPushAttrib remain changed.
    let (mut gl, mut out) = array_gl(&[]);
    array_ops(&mut gl, &mut out, &[
        "gl glPushAttrib 0xfffff".to_string(),
        "gl glEnableClientState 0x8074".to_string(),
        "gl glPopAttrib".to_string(),
    ]);
    assert!(gl.ctx.as_ref().unwrap().caps.get(&Kind::Vertex.cap()).copied().unwrap_or(false), "glPopAttrib restored a client enable");

    // The client stack holds 16 entries; the 17th push overflows without pushing, and a 17th
    // pop after them underflows.
    let (mut gl, mut out) = array_gl(&[]);
    for _ in 0..16 {
        array_ops(&mut gl, &mut out, &["gl glPushClientAttrib 3".to_string()]);
        assert_eq!(gl.ctx.as_ref().unwrap().err, NO_ERROR);
    }
    array_ops(&mut gl, &mut out, &["glget i 0xbb1 1".to_string()]);
    assert_eq!(out.last().map(String::as_str), Some("get bb1 = 16"));
    array_ops(&mut gl, &mut out, &["gl glPushClientAttrib 3".to_string()]);
    assert_eq!(gl.ctx.as_ref().unwrap().err, STACK_OVERFLOW);
    array_ops(&mut gl, &mut out, &["glerr".to_string()]);
    for _ in 0..16 {
        array_ops(&mut gl, &mut out, &["gl glPopClientAttrib".to_string()]);
    }
    assert_eq!(gl.ctx.as_ref().unwrap().err, NO_ERROR);
    array_ops(&mut gl, &mut out, &["gl glPopClientAttrib".to_string()]);
    assert_eq!(gl.ctx.as_ref().unwrap().err, STACK_UNDERFLOW);

    // Inside glBegin, array state commands are invalid-operation errors, while glArrayElement,
    // glDrawArrays' own checked error and glEdgeFlagv keep their measured immediate behavior.
    for command in [
        "glp glVertexPointer iii 2 0x1406 0 f 0 0",
        "glp glInterleavedArrays ii 0x2a20 0 f 0 0 0 0",
        "gl glEnableClientState 0x8074",
        "gl glPushClientAttrib 2",
        "gl glPopClientAttrib",
    ] {
        let lines = ["gl glBegin 4".to_string(), command.to_string(), "gl glEnd".to_string()];
        let (gl, _) = array_gl(&lines);
        assert_eq!(gl.ctx.as_ref().unwrap().err, INVALID_OPERATION, "inside begin {command}");
    }
    let lines = ["gl glBegin 4".to_string(), "glp glEdgeFlagv - ub 0".to_string(), "gl glEnd".to_string()];
    let (gl, _) = array_gl(&lines);
    assert_eq!(gl.ctx.as_ref().unwrap().err, NO_ERROR, "edge flag vector inside begin");
    assert!(!gl.ctx.as_ref().unwrap().edge_flag);

    // A compiled list has independent copies of the array memory, specifications and enables.
    let read = array_frame_read();
    let compile = concat!(
        "glp glVertexPointer iii 2 0x1406 0 f 2 2 6 2 10 2\n",
        "glp glColorPointer iii 4 0x1401 0 ub 255 0 0 255 0 255 0 255 0 0 255 255\n",
        "gl glEnableClientState 0x8074\n",
        "gl glEnableClientState 0x8076\n",
        "gl glNewList 1 0x1300\n",
        "gl glDrawArrays 0 0 3\n",
        "gl glEndList\n",
        "glp glVertexPointer iii 2 0x1406 0 f 1 1 1 1 1 1\n",
        "glp glColorPointer iii 4 0x1401 0 ub 9 9 9 255 9 9 9 255 9 9 9 255\n",
        "gl glDisableClientState 0x8076\n",
        "gl glCallList 1\n",
    );
    let array_body = format!("{compile}{read}\nglerr");
    let canonical = format!(
        "gl glBegin 0\ngl glColor4ub 255 0 0 255\ngl glVertex2f 2.0 2.0\ngl glColor4ub 0 255 0 255\ngl glVertex2f 6.0 2.0\ngl glColor4ub 0 0 255 255\ngl glVertex2f 10.0 2.0\ngl glEnd\n{read}\nglerr"
    );
    assert_eq!(gl_lines(&array_body), gl_lines(&canonical), "compile-time array capture");
}

/// Pointer calls are a finite validation table: the array's type set is checked first, then its
/// size set and a negative stride, and an invalid call leaves the complete previous specification
/// untouched. Interleaved layouts are the whole finite GL 1.1 table; they enable exactly their
/// member arrays, use the independently computed member offsets and packed strides, leave other
/// pointers intact, and reject an unknown format before looking at the stride. Pointer queries
/// distinguish the executor's slot memory, null and its output buffer.
#[test]
fn vertex_array_pointer_layouts_are_exhaustive() {
    use kikizake::model::opengl::array::{Kind, Ptr, Spec};
    const DOUBLE: u32 = 0x140a;
    static TYPE_CANDIDATES: [u32; 12] = [BYTE, UNSIGNED_BYTE, SHORT, UNSIGNED_SHORT, INT, UNSIGNED_INT, FLOAT, 0x1407, 0x1408, 0x1409, DOUBLE, 0x9999];
    let memory = format!("ub {}", (0..64).map(|k| ((k * 37 + 11) % 256).to_string()).collect::<Vec<_>>().join(" "));
    for kind in Kind::ALL {
        let (mut gl, mut out) = array_gl(&[]);
        let first_ty = array_valid_types(kind)[0];
        let first_size = array_valid_sizes(kind)[0];
        array_ops(&mut gl, &mut out, &[array_pointer_call(kind, first_size, first_ty, 0, &memory)]);
        assert_eq!(gl.ctx.as_ref().unwrap().err, NO_ERROR, "baseline {kind:?}");
        let type_candidates: &[u32] = if kind == Kind::Edge { &[UNSIGNED_BYTE] } else { &TYPE_CANDIDATES };
        let variable_size = matches!(kind, Kind::Vertex | Kind::Color | Kind::Tex);
        let size_candidates: &[i64] = if variable_size { &[-1, 0, 1, 2, 3, 4, 5] } else { array_valid_sizes(kind) };
        for &ty in type_candidates {
            for &size in size_candidates {
                for stride in [-1, 0, 1, 7] {
                    let before = gl.ctx.as_ref().unwrap().arrays.spec(kind);
                    array_ops(&mut gl, &mut out, &[array_pointer_call(kind, size, ty, stride, &memory)]);
                    let ctx = gl.ctx.as_ref().unwrap();
                    let want_error = if !array_valid_types(kind).contains(&ty) {
                        INVALID_ENUM
                    } else if !array_valid_sizes(kind).contains(&size) || stride < 0 {
                        INVALID_VALUE
                    } else {
                        NO_ERROR
                    };
                    assert_eq!(ctx.err, want_error, "{kind:?} type {ty:x} size {size} stride {stride}");
                    let got = ctx.arrays.spec(kind);
                    if want_error == NO_ERROR {
                        assert_eq!((got.size, got.ty, got.stride), (size, ty, stride), "valid spec {kind:?}");
                        assert!(matches!(got.ptr, Ptr::Slot(..)), "valid pointer {kind:?}");
                    } else {
                        assert_eq!(got, before, "invalid call must be atomic {kind:?}");
                    }
                    array_ops(&mut gl, &mut out, &["glerr".to_string()]);
                    assert_eq!(gl.ctx.as_ref().unwrap().err, NO_ERROR);
                }
            }
        }
    }

    // The initial table of GL 1.1 table 6.6, including each array's fixed type and null pointer.
    let (gl, _) = array_gl(&[]);
    let ctx = gl.ctx.as_ref().unwrap();
    for (kind, size, ty) in [
        (Kind::Vertex, 4, FLOAT),
        (Kind::Normal, 3, FLOAT),
        (Kind::Color, 4, FLOAT),
        (Kind::Index, 1, FLOAT),
        (Kind::Tex, 4, FLOAT),
        (Kind::Edge, 1, UNSIGNED_BYTE),
    ] {
        assert_eq!(ctx.arrays.spec(kind), Spec { size, ty, stride: 0, ptr: Ptr::Null }, "initial {kind:?}");
        assert!(!ctx.caps.get(&kind.cap()).copied().unwrap_or(false), "initially enabled {kind:?}");
    }

    // The complete interleaved layout table: (texture size, color size/byte flag, normal, vertex size).
    let layouts: [(u32, Option<i64>, Option<(i64, bool)>, bool, i64); 14] = [
        (0x2a20, None, None, false, 2),
        (0x2a21, None, None, false, 3),
        (0x2a22, None, Some((4, true)), false, 2),
        (0x2a23, None, Some((4, true)), false, 3),
        (0x2a24, None, Some((3, false)), false, 3),
        (0x2a25, None, None, true, 3),
        (0x2a26, None, Some((4, false)), true, 3),
        (0x2a27, Some(2), None, false, 3),
        (0x2a28, Some(4), None, false, 4),
        (0x2a29, Some(2), Some((4, true)), false, 3),
        (0x2a2a, Some(2), Some((3, false)), false, 3),
        (0x2a2b, Some(2), None, true, 3),
        (0x2a2c, Some(2), Some((4, false)), true, 3),
        (0x2a2d, Some(4), Some((4, false)), true, 4),
    ];
    let interleaved_memory = format!("f {}", vec!["0"; 160].join(" "));
    for (format, tex, color, normal, vertex) in layouts {
        for stride in [-1, 0, 20, 64] {
            let mut initial = Vec::new();
            for (kind, size, ty) in [
                (Kind::Vertex, 2, SHORT),
                (Kind::Normal, 3, BYTE),
                (Kind::Color, 3, UNSIGNED_SHORT),
                (Kind::Index, 1, INT),
                (Kind::Tex, 1, DOUBLE),
                (Kind::Edge, 1, UNSIGNED_BYTE),
            ] {
                initial.push(array_pointer_call(kind, size, ty, 4, &memory));
            }
            let (mut gl, mut out) = array_gl(&initial);
            // Every kind starts disabled; interleaved layout membership alone determines enables.
            let before: Vec<Spec> = Kind::ALL.into_iter().map(|k| gl.ctx.as_ref().unwrap().arrays.spec(k)).collect();
            array_ops(&mut gl, &mut out, &[format!("glp glInterleavedArrays ii 0x{format:x} {stride} {interleaved_memory}")]);
            let ctx = gl.ctx.as_ref().unwrap();
            if stride < 0 {
                assert_eq!(ctx.err, INVALID_VALUE, "negative interleaved stride {format:x}");
                for (k, before) in zip_eq(Kind::ALL, &before) {
                    assert_eq!(ctx.arrays.spec(k), *before, "negative stride changed {k:?}");
                }
                continue;
            }
            assert_eq!(ctx.err, NO_ERROR, "interleaved {format:x} stride {stride}");
            let f = 4i64;
            let pc = tex.unwrap_or(0) * f;
            let pn = pc + match color {
                Some((_, true)) => f,
                Some((n, false)) => n * f,
                None => 0,
            };
            let pv = pn + if normal { 3 * f } else { 0 };
            let packed = pv + vertex * f;
            let want_stride = if stride == 0 { packed } else { stride };
            let expect = [
                (Kind::Edge, false, before[5], None),
                (Kind::Index, false, before[3], None),
                (Kind::Tex, tex.is_some(), if let Some(n) = tex { Spec { size: n, ty: FLOAT, stride: want_stride, ptr: before[4].ptr } } else { before[4] }, tex.is_some().then_some(0)),
                (Kind::Color, color.is_some(), if let Some((n, bytes)) = color { Spec { size: n, ty: if bytes { UNSIGNED_BYTE } else { FLOAT }, stride: want_stride, ptr: before[2].ptr } } else { before[2] }, color.is_some().then_some(pc)),
                (Kind::Normal, normal, if normal { Spec { size: 3, ty: FLOAT, stride: want_stride, ptr: before[1].ptr } } else { before[1] }, normal.then_some(pn)),
                (Kind::Vertex, true, Spec { size: vertex, ty: FLOAT, stride: want_stride, ptr: before[0].ptr }, Some(pv)),
            ];
            for (kind, enabled, spec, offset) in expect {
                assert_eq!(ctx.caps.get(&kind.cap()).copied().unwrap_or(false), enabled, "enable {format:x} {kind:?}");
                let got = ctx.arrays.spec(kind);
                assert_eq!((got.size, got.ty, got.stride), (spec.size, spec.ty, spec.stride), "spec {format:x} {kind:?}");
                if let Some(offset) = offset {
                    assert_eq!(array_ptr_offset(got.ptr), Some(usize::try_from(offset).unwrap()), "offset {format:x} {kind:?}");
                } else {
                    assert_eq!(got, spec, "non-member spec {format:x} {kind:?}");
                }
            }
        }
    }
    for format in [0u32, 0x2a1f, 0x2a2e, 0xffff_ffff] {
        let (mut gl, mut out) = array_gl(&[]);
        array_ops(&mut gl, &mut out, &[format!("glp glInterleavedArrays ii 0x{format:x} -1 {interleaved_memory}")]);
        assert_eq!(gl.ctx.as_ref().unwrap().err, INVALID_ENUM, "format error before stride {format:x}");
    }

    // glGetPointerv: executor slots count from one, null is zero, the output buffer is -1.
    for kind in Kind::ALL {
        let query = match kind {
            Kind::Vertex => 0x808e,
            Kind::Normal => 0x808f,
            Kind::Color => 0x8090,
            Kind::Index => 0x8091,
            Kind::Tex => 0x8092,
            Kind::Edge => 0x8093,
        };
        for (tail, want) in [(memory.as_str(), "q 1"), ("null", "q 0"), ("obuf", "q -1")] {
            let size = array_valid_sizes(kind)[0];
            let ty = array_valid_types(kind)[0];
            let (mut gl, mut out) = array_gl(&[array_pointer_call(kind, size, ty, 0, tail)]);
            array_ops(&mut gl, &mut out, &[format!("glq glGetPointerv i 0x{query:x} p 1")]);
            assert_eq!(out.last().map(String::as_str), Some(want), "pointer query {kind:?} {tail}");
        }
    }
    // The executor uses its 16 slots in turn and then wraps to the first.
    let (mut gl, mut out) = array_gl(&[]);
    for n in 1..=17 {
        array_ops(&mut gl, &mut out, &[array_pointer_call(Kind::Tex, 1, FLOAT, 0, &memory)]);
        array_ops(&mut gl, &mut out, &["glq glGetPointerv i 0x8092 p 1".to_string()]);
        let want = ((n - 1) % 16) + 1;
        assert_eq!(out.last().map(String::as_str), Some(format!("q {want}").as_str()), "slot rotation {n}");
    }

    let (mut gl, mut out) = array_gl(&[]);
    array_ops(&mut gl, &mut out, &["glq glGetPointerv i 0x8094 p 1".to_string(), "glerr".to_string()]);
    assert_eq!(out.last().map(String::as_str), Some("glerr 500"), "unknown pointer query");
}

/// Vertex arrays are fixed by the complete native gap-array and array-more matrix. The matrix
/// covers every array type and arity, integer color/normal scaling, byte/short/int indices,
/// strides and interleaved layouts, element ordering, edge flags, client enables and stacks,
/// pointer queries, compile-time capture in display lists, malformed types/sizes/strides/counts,
/// and drawing without a vertex array. The law runs each case input itself and compares every
/// output line with the recorded Windows implementation.
#[test]
fn vertex_array_native_case_matrix_is_exact() {
    let cases = include_str!("../cases/opengl.txt");
    let golden = include_str!("../golden/opengl-32/stdout.txt").replace("\r\n", "\n");
    let mut names = vec!["gap-array-0".to_string(), "gap-array-1".to_string()];
    names.extend(cases.lines().filter_map(|line| {
        line.strip_prefix("case array-more").map(|_| line[5..].to_string())
    }));
    assert!(names.len() > 80, "the array matrix itself is incomplete: {}", names.len());
    for name in names {
        let parsed = kikizake::case::parse_cases(input_case(cases, &name));
        assert_eq!(parsed.len(), 1, "{name}");
        let got = kikizake::model::run_case(&parsed[0]).unwrap();
        assert_eq!(got, golden_case(&golden, &name), "native vertex-array case {name}");
    }
}
/// Textured rasterization is fixed by the complete native tex-open matrix: image formats and
/// sources, completeness and copying, all environment modes, filters and wraps, mipmaps, 1D and
/// perspective coordinates, generated coordinates, fast-span dispatch, primitive-specific point,
/// line, polygon and image coordinate walking, color-index behavior, cut outlines, offsets, fog
/// and depth interaction. The law runs every `tex-open*` case input itself and compares every
/// output line with the recorded Windows implementation.
#[test]
fn texture_native_case_matrix_is_exact() {
    let cases = include_str!("../cases/opengl.txt");
    let golden = include_str!("../golden/opengl-32/stdout.txt").replace("\r\n", "\n");
    let names: Vec<String> = cases.lines().filter_map(|line| {
        line.strip_prefix("case tex-open").map(|_| line[5..].to_string())
    }).collect();
    assert!(names.len() >= 150, "the texture matrix itself is incomplete: {}", names.len());
    for name in names {
        let parsed = kikizake::case::parse_cases(input_case(cases, &name));
        assert_eq!(parsed.len(), 1, "{name}");
        let got = kikizake::model::run_case(&parsed[0]).unwrap();
        let want = golden_case(&golden, &name);
        let matches = |got: &str, want: &str| {
            if let (Some(g), Some(w)) = (got.strip_prefix("read "), want.strip_prefix("read ")) {
                g.len() == w.len() && zip_eq(g.as_bytes().chunks_exact(2), w.as_bytes().chunks_exact(2)).all(|(g, w)| g == b"??" || g == w)
            } else {
                got == want
            }
        };
        assert!(got.len() == want.len() && zip_eq(got.iter(), &want).all(|(g, w)| matches(g, w)), "native texture case {name}
got {got:?}
want {want:?}");
    }
}
/// Smooth and polygon-mode rasterization is fixed by the complete native raster matrix. The
/// matrix covers antialiased triangle sample grids and edge ties, color/depth planes, fast and
/// general antialiased lines in every width and blend path, stipple counters through strips,
/// loops and polygon outlines, point/line/fill polygon modes, offsets on outlines and points,
/// clipping, fog, texture interaction, color-index coverage, small-channel and dithered paths.
/// Undefined bytes in the model output use the separately proved wildcard semantics.
#[test]
fn smooth_and_polygon_mode_native_case_matrix_is_exact() {
    let cases = include_str!("../cases/opengl.txt");
    let golden = include_str!("../golden/opengl-32/stdout.txt").replace("\r\n", "\n");
    let matches = |got: &str, want: &str| {
        if let (Some(g), Some(w)) = (got.strip_prefix("read "), want.strip_prefix("read ")) {
            g.len() == w.len() && zip_eq(g.as_bytes().chunks_exact(2), w.as_bytes().chunks_exact(2)).all(|(g, w)| g == b"??" || g == w)
        } else {
            got == want
        }
    };
    let names: Vec<String> = cases.lines().filter_map(|line| {
        let name = line.strip_prefix("case ")?;
        (name.starts_with("raster-open")
            || name.starts_with("raster-mode")
            || name.starts_with("raster-more-aa-line")
            || name.starts_with("line-smooth-blend")
            || name.starts_with("line-aa-wide")
            || name.starts_with("line-stipple")
            || name.starts_with("polymode")).then(|| name.to_string())
    }).collect();
    assert!(names.len() >= 100, "the raster matrix itself is incomplete: {}", names.len());
    for name in names {
        let parsed = kikizake::case::parse_cases(input_case(cases, &name));
        assert_eq!(parsed.len(), 1, "{name}");
        let got = kikizake::model::run_case(&parsed[0]).unwrap();
        let want = golden_case(&golden, &name);
        assert!(got.len() == want.len() && zip_eq(got.iter(), &want).all(|(g, w)| matches(g, w)), "native raster case {name}\ngot {got:?}\nwant {want:?}");
    }
}
/// Projection interpolation and w != 1 rasterization are fixed by the native interp-open and
/// persp-more matrices: view-volume-cut lines and polygons, flat and smooth endpoint attributes,
/// fogged corners, triangles with clip w positive, negative or zero, culling at the eye, points
/// and raster positions through projection matrices, and vertex4 calls outside glBegin. Undefined
/// bytes use the separately proved wildcard semantics.
#[test]
fn interpolation_and_perspective_native_case_matrix_is_exact() {
    let cases = include_str!("../cases/opengl.txt");
    let golden = include_str!("../golden/opengl-32/stdout.txt").replace("\r\n", "\n");
    let matches = |got: &str, want: &str| {
        if let (Some(g), Some(w)) = (got.strip_prefix("read "), want.strip_prefix("read ")) {
            g.len() == w.len() && zip_eq(g.as_bytes().chunks_exact(2), w.as_bytes().chunks_exact(2)).all(|(g, w)| g == b"??" || g == w)
        } else {
            got == want
        }
    };
    let names: Vec<String> = cases.lines().filter_map(|line| {
        let name = line.strip_prefix("case ")?;
        (name.starts_with("interp-open") || name.starts_with("persp-more")).then(|| name.to_string())
    }).collect();
    assert!(names.len() >= 20, "the interpolation/perspective matrix itself is incomplete: {}", names.len());
    for name in names {
        let parsed = kikizake::case::parse_cases(input_case(cases, &name));
        assert_eq!(parsed.len(), 1, "{name}");
        let got = kikizake::model::run_case(&parsed[0]).unwrap();
        let want = golden_case(&golden, &name);
        assert!(got.len() == want.len() && zip_eq(got.iter(), &want).all(|(g, w)| matches(g, w)), "native interpolation/perspective case {name}\ngot {got:?}\nwant {want:?}");
    }
}

/// a texture of color indices that was given no color table draws each texel as white RGBA,
/// whatever its format and indices: GL_MODULATE leaves the fragment color, GL_REPLACE and
/// GL_DECAL give white, GL_BLEND the environment color. Where a fast routine applies (nearest,
/// GL_MODULATE or GL_REPLACE) the colors are undefined.
#[test]
fn index_texture_without_a_table_draws_white_under_every_environment() {
    let (nearest, linear) = (9728, 9729);
    let envs = [
        (0x2100, linear, "c89664ff"),
        (0x1e01, linear, "ffffffff"),
        (0x2101, nearest, "ffffffff"),
        (0x0be2, nearest, "3f7fbfff"),
        (0x2100, nearest, "??????ff"),
        (0x1e01, nearest, "??????ff"),
    ];
    for ifmt in 0x80e2..=0x80e7 {
        for (env, mag, want) in envs {
            for seed in [1, 19, 255] {
                let out = gl_law_run(&format!(
                    "gl glDisable 0xbd0\ngltex 3553 0 {ifmt} 4 4 0 6400 5121 {seed} 16\ngl glTexParameteri 3553 10241 9728\ngl glTexParameteri 3553 10240 {mag}\ngl glTexEnvi 8960 8704 {env}\ngltexv env 8960 8705 f 0.25 0.5 0.75 1\ngl glEnable 3553\ngl glColor4ub 200 150 100 180\ngl glBegin 7\ngl glTexCoord2f 0 0\ngl glVertex2f -1 -1\ngl glTexCoord2f 1 0\ngl glVertex2f 1 -1\ngl glTexCoord2f 1 1\ngl glVertex2f 1 1\ngl glTexCoord2f 0 1\ngl glVertex2f -1 1\ngl glEnd\nglread 0 0 1 1 6408 5121 4\nglerr"
                ));
                assert_eq!(&out[1..], [format!("read {want}"), "glerr 0".into()], "format {ifmt:#x} env {env:#x} mag {mag} seed {seed}");
            }
        }
    }
}
