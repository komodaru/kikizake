//! Guard clipping checked through submitted TL vertices and complete RGB dumps.
//! The oracle uses the original straight line and rational distances, with no
//! calls into the clipper, the line walk, or the color interpolator.

use kikizake::{case::checked_cases, model::run_case, spec};

/// Each endpoint extends one quarter guard span past a plane, so the
/// low cut is 1/6 of the way across the line. The high cut is then 4/5
/// of the remaining distance. Truncating the opposing 1..251 ramps after
/// each cut gives (42, 209) and (209, 42) in either submission order.
/// In the central 12 pixels the channels are 125.5 +/- 0.25, with less
/// than 0.04 additional drift from 4108 single precision steps. An uncut
/// or once-rounded ramp instead passes through 126.
///
/// For these quarter-pixel slopes and intercepts both crossings land on
/// integral subpixels. Truncation at a negative coordinate moves it one
/// subpixel up. At the center the minor ordinate moves by less than 1/16
/// pixel, so exact halves still go down with the walk's 7/16 bias.
#[test]
fn guard_lines_cover_the_expected_subpixel_lattice() {
    for device in ["rgb", "mmx"] {
        for vertical in [false, true] {
            for reverse in [false, true] {
                for slope in [-2, -1, 1, 2] {
                    for intercept in 8..=23 {
                        let point = |u: i32| {
                            let v = u * slope / 4 + 4 * intercept;
                            if vertical { (v, u) } else { (u, v) }
                        };
                        let ends = [point(-98_300), point(98_284)];
                        let [(ax, ay), (bx, by)] = if reverse { [ends[1], ends[0]] } else { ends };
                        for (l, t, w, h) in [(0, 0, 12, 12), (0, 0, 8, 8), (1, 2, 9, 7), (3, 1, 7, 9)] {
                            let text = format!("case guard
d3d 7
d3ddev {device} 32 12 12
d3drs set 22 1
d3drs set 9 2
d3dclear 0xff020509
d3dviewport {l} {t} {w} {h}
d3dline 0xff01fb4a/0xfffb014a {ax} {ay} {bx} {by}
d3ddump
end
");
                            let cases = checked_cases(&text).unwrap();
                            spec::take();
                            let out = run_case(&cases[0]).unwrap_or_else(|e| panic!("{text}{e:?}"));
                            let hits = spec::take();
                            for id in ["D3D7.TRI.CLIP", "D3D7.LINE", "D3D7.GOURAUD"] {
                                assert!(hits.contains(id), "{text}{id}");
                            }
                            let mut rows = out.iter().skip_while(|row| row.as_str() != "dd rt 12 12 32");
                            assert!(rows.next().is_some(), "{text}{out:?}");
                            for y in 0..12 {
                                let mut expected = String::new();
                                for x in 0..12 {
                                    let (u, v) = if vertical { (y, x) } else { (x, y) };
                                    let on_line = v == (slope * u + intercept + 1_i32).div_euclid(4);
                                    let visible = (l..l + w).contains(&x) && (t..t + h).contains(&y);
                                    expected.push_str(if on_line && visible { "4a7d7d00" } else { "09050200" });
                                }
                                assert_eq!(rows.next(), Some(&expected), "{text}row {y}");
                            }
                            assert!(rows.next().is_none(), "{text}{out:?}");
                        }
                    }
                }
            }
        }
    }
}
