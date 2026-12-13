//! Laws of GDI+ path regions (src/model/gpregion.rs): RegionToPath gives back the same aliased
//! pixels whatever the set, an Inset stroke's outline is the examples the clean-room notes
//! measured in GDI+ itself, and a set's figures come in scan order.
use kikizake::model::gdiplus::{FillMode, PixelOffset, Round};
use kikizake::model::gppath::{fill, Path, Pen};
use kikizake::model::gpregion::{pixels, points, to_path};
use kikizake::model::gpwiden as wd;
use proptest::prelude::*;

const ID: [f32; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// the pixel set of a list of cells, through a path of unit squares
fn cells(r: Round, c: &[(i64, i64)]) -> kikizake::model::gpregion::Pixels {
    let mut p = Path::new(1);
    for &(x, y) in c {
        p.add_rectangle(r, (x as f32, y as f32, 1.0, 1.0)).unwrap();
    }
    pixels(r, &p, &ID, FillMode::Winding).unwrap()
}

fn inset(r: Round, rect: (f32, f32, f32, f32), w: f32) -> Vec<Vec<(f32, f32)>> {
    let mut p = Path::new(0);
    p.add_rectangle(r, rect).unwrap();
    let mut pen = Pen::new(0xff00_0000, w);
    pen.align = 1;
    let o = wd::widen(r, &p, &pen, &ID, 0.25).unwrap().unwrap();
    o.figures().iter().map(|f| f.iter().map(|q| (q.x, q.y)).collect()).collect()
}

#[test]
fn inset_outlines_as_measured() {
    for r in [Round::Down, Round::Nearest] {
        assert_eq!(inset(r, (3.25, 5.0, 7.25, 8.25), 3.0), vec![vec![(4.0, 5.0), (4.0, 14.0), (11.0, 14.0), (11.0, 5.0)], vec![(8.0, 8.0), (7.0, 11.0), (7.0, 8.0)]]);
        assert_eq!(inset(r, (3.0, 3.0, 3.0, 1.0), 3.0), vec![vec![(3.0, 3.0), (4.0, 4.0), (4.0, 3.0)], vec![(5.0, 3.0), (6.0, 4.0), (6.0, 3.0)]]);
        assert_eq!(inset(r, (3.0, 3.0, 9.0, 9.0), 3.0), vec![vec![(3.0, 3.0), (3.0, 12.0), (12.0, 12.0), (12.0, 3.0)], vec![(9.0, 6.0), (9.0, 9.0), (6.0, 9.0), (6.0, 6.0)]]);
    }
}

#[test]
fn holes_diagonalize_as_measured() {
    let r = Round::Down;
    let ring = |hole: &[(i64, i64)]| -> Vec<(i64, i64)> { (2..10).flat_map(|y| (2..10).map(move |x| (x, y))).filter(|c| !hole.contains(c)).collect() };
    let hole = |h: &[(i64, i64)]| to_path(&cells(r, &ring(h)))[1].clone();
    assert_eq!(hole(&[(5, 5)]), vec![(6, 5), (6, 6), (5, 5)]);
    assert_eq!(hole(&[(5, 5), (5, 6)]), vec![(6, 5), (5, 7), (5, 5)]);
    assert_eq!(hole(&[(5, 5), (6, 5)]), vec![(7, 5), (7, 6), (5, 5)]);
    assert_eq!(to_path(&cells(r, &[])), vec![vec![(0, 0); 4]]);
}

/// Every pair of 2×2 masks within two pixels on each axis, using both fill and rounding modes.
#[test]
fn intersected_small_masks_round_trip() {
    let square = |bits: u32, x0: i64, y0: i64| -> Vec<(i64, i64)> {
        (0..4).filter(|&i| bits & (1 << i) != 0).map(|i| (x0 + i % 2, y0 + i / 2)).collect()
    };
    for r in [Round::Down, Round::Nearest] {
        for own_bits in 0..16 {
            let own = square(own_bits, -1, -1);
            let own_mask = cells(r, &own);
            for dy in -2..=2 {
                for dx in -2..=2 {
                    for whole_bits in 0..16 {
                        let whole = square(whole_bits, dx - 1, dy - 1);
                        let region = own_mask.and(&cells(r, &whole));
                        let figs = to_path(&region);
                        let path = Path::of(1, points(&figs));
                        for fill in [FillMode::Alternate, FillMode::Winding] {
                            let back = pixels(r, &path, &ID, fill).unwrap();
                            for y in -4..=3 {
                                for x in -4..=3 {
                                    assert_eq!(back.has(x, y), own.contains(&(x, y)) && whole.contains(&(x, y)),
                                        "{r:?} {fill:?} own {own_bits:#x}, whole {whole_bits:#x}, offset ({dx},{dy}), pixel ({x},{y})");
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn alternate_raster_recovers_intersection_clipped_to_viewport() {
    let own: Vec<_> = (-3..7).flat_map(|y| (-4..8).map(move |x| (x, y)))
        .filter(|p| ![(-1, -1), (0, 0), (1, 1), (4, 3)].contains(p))
        .collect();
    let whole: Vec<_> = (-2..6).flat_map(|y| (-3..7).map(move |x| (x, y)))
        .filter(|&(x, y)| x != 5 || y == -2)
        .collect();
    for r in [Round::Down, Round::Nearest] {
        let clipped = cells(r, &own).and(&cells(r, &whole));
        let path = Path::of(0, points(&to_path(&clipped)));
        for (w, h) in [(1, 1), (2, 5), (5, 2), (8, 7)] {
            let rendered = fill(r, &path, None, FillMode::Alternate, None, PixelOffset::None, w, h).unwrap();
            for y in 0..h {
                for x in 0..w {
                    let p = (i64::from(x), i64::from(y));
                    let expected = u32::from(own.contains(&p) && whole.contains(&p));
                    assert_eq!(rendered.count(x, y), expected, "{r:?} viewport {w}×{h}, pixel ({x},{y})");
                }
            }
        }
    }
}

#[test]
fn alternate_fill_preserves_a_hole_inside_overlapping_bounds() {
    // The C-shaped component encloses the ring's box, but has no pixels in it.
    let c: Vec<_> = (0..7).flat_map(|y| (0..7).map(move |x| (x, y)))
        .filter(|&(x, y)| x == 0 || y == 0 || y == 6
            || ((2..=4).contains(&x) && (2..=4).contains(&y) && (x, y) != (3, 3)))
        .collect();
    for r in [Round::Down, Round::Nearest] {
        let region = cells(r, &c);
        let figs = to_path(&region);
        let path = Path::of(1, points(&figs));
        let alternate = pixels(r, &path, &ID, FillMode::Alternate).unwrap();
        assert_eq!(alternate, region);
        let winding = pixels(r, &path, &ID, FillMode::Winding).unwrap();
        assert!(winding.has(3, 3));
    }
}

#[test]
fn bottom_corner_replacement_preserves_aliased_pixels() {
    for r in [Round::Down, Round::Nearest] {
        for fill in [FillMode::Alternate, FillMode::Winding] {
            for (x, y) in [(-13, -9), (-5, 2), (0, 0), (7, -4), (9, 13)] {
                for height in 1..=12 {
                    for dx in -12..=12 {
                        if dx == 0 || (height != 1 && dx != -1) {
                            continue;
                        }
                        let mut before = vec![(x, y), (x, y + height), (x + dx, y + height),
                            (x + dx, y - 1), (x, y - 1)];
                        let mut after = before.clone();
                        after.remove(1);
                        for reverse in [false, true] {
                            if reverse {
                                before.reverse();
                                after.reverse();
                            }
                            let raster = |contour: &Vec<(i64, i64)>| {
                                pixels(r, &Path::of(1, points(std::slice::from_ref(contour))), &ID, fill).unwrap()
                            };
                            assert_eq!(raster(&before), raster(&after),
                                "{r:?} {fill:?}, origin ({x},{y}), height {height}, dx {dx}, reverse {reverse}");
                        }
                    }
                }
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]
    /// A region's figures recover its aliased pixels in both fill modes and come
    /// in the scan order of their top-left points
    #[test]
    fn region_to_path_keeps_the_pixels(bits in proptest::collection::vec(any::<bool>(), 36), down: bool) {
        let r = if down { Round::Down } else { Round::Nearest };
        let c: Vec<(i64, i64)> = (0..36).filter(|&i| bits[i]).map(|i| (i as i64 % 6 + 1, i as i64 / 6 + 1)).collect();
        let px = cells(r, &c);
        let figs = to_path(&px);
        let path = Path::of(1, points(&figs));
        // RegionToPath nests contours by bounding-box parity (measured on GDI+, Lean's
        // disjoint_island_inside_bounds): a disjoint island inside another figure's bounds is
        // reversed as if enclosed, so its holes fill in Winding on Windows itself — the round
        // trip holds there only in Alternate (orientation-blind), not in Winding.
        let nested_bounds = figs.iter().enumerate().any(|(i, f)| {
            let ((l, t), (r_, b)) = f.iter().fold(((i64::MAX, i64::MAX), (i64::MIN, i64::MIN)), |(lo, hi), &(x, y)| ((lo.0.min(x), lo.1.min(y)), (hi.0.max(x), hi.1.max(y))));
            figs.iter().enumerate().any(|(j, g)| {
                if i == j {
                    return false;
                }
                let ((l2, t2), (r2, b2)) = g.iter().fold(((i64::MAX, i64::MAX), (i64::MIN, i64::MIN)), |(lo, hi), &(x, y)| ((lo.0.min(x), lo.1.min(y)), (hi.0.max(x), hi.1.max(y))));
                l2 <= l && t2 <= t && r_ <= r2 && b <= b2
            })
        });
        let modes = if nested_bounds { vec![FillMode::Alternate] } else { vec![FillMode::Alternate, FillMode::Winding] };
        for fill in modes {
            let back = pixels(r, &path, &ID, fill).unwrap();
            for y in -1..9 {
                for x in -1..9 {
                    prop_assert_eq!(back.has(x, y), c.contains(&(x, y)), "{:?} pixel {} {}", fill, x, y);
                }
            }
        }
        let tl: Vec<(i64, i64)> = figs.iter().map(|f| f.iter().map(|&(x, y)| (y, x)).min().unwrap()).collect();
        prop_assert!(tl.windows(2).all(|w| w[0] <= w[1]));
    }
}
