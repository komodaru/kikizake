//! Direct3D 7 API state at the Clear/viewport boundary.
//!
//! The sequence and expected behavior are recorded in cases/d3d7.txt
//! (`viewport-rgb`, `viewport-mmx`, `viewport-hal`, `viewport-tnl`) and
//! specified by D3D7.CLEAR and D3D7.VIEWPORT.

use kikizake::{case::parse_cases, model::run_case};

fn rows(out: &[String], prefix: &str, occurrence: usize) -> Vec<String> {
    let mut seen = 0;
    for (i, line) in out.iter().enumerate() {
        if !line.starts_with(prefix) {
            continue;
        }
        if seen == occurrence {
            let height: usize = line.split(' ').nth(3).unwrap().parse().unwrap();
            return out[i + 1..i + 1 + height].to_vec();
        }
        seen += 1;
    }
    panic!("missing {prefix} dump {occurrence}: {out:?}");
}

fn painted(
    width: usize,
    height: usize,
    background: &str,
    rect: (usize, usize, usize, usize, &str),
) -> Vec<String> {
    let mut image = vec![background.repeat(width); height];
    let (left, top, right, bottom, color) = rect;
    for row in image.iter_mut().take(bottom).skip(top) {
        for x in left..right {
            row.replace_range(x * 8..(x + 1) * 8, color);
        }
    }
    image
}

#[test]
fn clear_rectangles_intersect_the_viewport_and_device_recreation_resets_it() {
    const WIDTH: usize = 8;
    const HEIGHT: usize = 6;
    for device in ["rgb", "mmx", "hal", "tnl"] {
        // This is the recorded viewport sequence. Its rectangles cross the
        // active viewport edges, and the final device creation follows an
        // inset viewport before clearing without a rectangle.
        let text = format!(
            "case viewport-api-edge\n\
             d3d 7\n\
             d3ddev {device} 32 8 6 z16\n\
             d3dclear 0x00020509 z 1000\n\
             d3dviewport 2 1 4 3\n\
             d3dclear 0x0072c53b z 501 0 2 4 6\n\
             d3ddump\n\
             d3dzdump\n\
             d3dviewport 3 2 4 3\n\
             d3dclear 0x002060a0 4 0 8 3\n\
             d3ddump\n\
             d3dzdump\n\
             d3dviewport 0 0 8 6\n\
             d3dclear 0x00102030\n\
             d3ddump\n\
             d3dzdump\n\
             d3dviewport 2 1 4 3\n\
             d3ddev {device} 32 8 6 z16\n\
             d3dclear 0x00405060 z 750\n\
             d3ddump\n\
             d3dzdump\n\
             end\n"
        );
        let cases = parse_cases(&text);
        let case = &cases[0];
        let out = run_case(case).unwrap();

        let first = painted(WIDTH, HEIGHT, "09050200", (2, 2, 4, 4, "3bc57200"));
        let mut second = first.clone();
        for row in second.iter_mut().take(3).skip(2) {
            for x in 4..7 {
                row.replace_range(x * 8..(x + 1) * 8, "a0602000");
            }
        }
        let mut depth = vec!["ffff".repeat(WIDTH); HEIGHT];
        for row in depth.iter_mut().take(4).skip(2) {
            for x in 2..4 {
                row.replace_range(x * 4..(x + 1) * 4, "4180");
            }
        }
        let full = vec!["30201000".repeat(WIDTH); HEIGHT];
        let recreated = vec!["60504000".repeat(WIDTH); HEIGHT];

        assert_eq!(rows(&out, "dd rt ", 0), first, "{device}: first Clear");
        assert_eq!(rows(&out, "dd z ", 0), depth, "{device}: rectangle z Clear");
        assert_eq!(rows(&out, "dd rt ", 1), second, "{device}: second Clear");
        assert_eq!(
            rows(&out, "dd z ", 1),
            depth,
            "{device}: second Clear leaves z"
        );
        assert_eq!(
            rows(&out, "dd rt ", 2),
            full,
            "{device}: whole-target Clear"
        );
        assert_eq!(
            rows(&out, "dd z ", 2),
            depth,
            "{device}: color-only Clear leaves z untouched"
        );
        assert_eq!(
            rows(&out, "dd rt ", 3),
            recreated,
            "{device}: Clear after device recreation"
        );
        assert_eq!(
            rows(&out, "dd z ", 3),
            vec!["ffbf".repeat(WIDTH); HEIGHT],
            "{device}: recreated z Clear"
        );
    }
}
