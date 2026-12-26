//! Selection of triangles with clipped depths and back/front culling.
mod casefile;

use casefile::{golden_case, input_case};
use kikizake::{case::parse_cases, model::run_case, spec::{clause, take}};

#[test]
fn selection_triangle_native_depths_and_names() {
    let inputs = include_str!("../cases/opengl.txt");
    let golden = include_str!("../golden/opengl-32/stdout.txt").replace("\r\n", "\n");
    for (name, reached) in [("gap-select-19", true), ("gap-select-21", true), ("gap-select-12", false)] {
        let cases = parse_cases(input_case(inputs, name));
        take();
        let got = run_case(&cases[0]).unwrap();
        assert_eq!(take().contains(clause::GL_SELECT_TRIANGLE.as_str()), reached, "{name}");
        assert_eq!(got, golden_case(&golden, name), "{name}");
    }
}

/// The three fixed XY points stay inside the view. The range of the affine
/// depth over the triangle is the interval between its vertex extrema.
/// Intersect that interval with the clip slab independently of edge cutting.
/// The rows are ordered by increasing window depth for glOrtho(..., -1, 1).
#[test]
fn selection_triangle_depth_slab_and_facing() {
    let z = ["2", "0.5", "0", "-0.5", "-2"];
    let words = [0_u32, 1073741248, 2147482496, 3221223680, 4294964992];
    for a in 0..5 {
        for b in 0..5 {
            for c in 0..5 {
                let lo = a.min(b).min(c);
                let hi = a.max(b).max(c);
                let outside = hi == 0 || lo == 4;
                for (cw, second, third) in [(false, "8 4", "4 8"), (true, "4 8", "8 4")] {
                    for (back, mode) in [(false, 1028), (true, 1029)] {
                        let input = format!("case depth-slab
glctx 32 choose 0x38 0 32 0 0 32 8
gl glMatrixMode 0x1701
gl glLoadIdentity
gl glOrtho 0 16 0 16 -1 1
gl glMatrixMode 0x1700
glp glSelectBuffer i 4 obuf
glr glRenderMode i i 0x1c02
gl glInitNames
gl glPushName 7
gl glEnable 2884
gl glCullFace {mode}
gl glBegin 4
gl glVertex3f 4 4 {}
gl glVertex3f {second} {}
gl glVertex3f {third} {}
gl glEnd
glr glRenderMode i i 0x1c00
globuf u 4
glerr
end
", z[a], z[b], z[c]);
                        let cases = parse_cases(&input);
                        let got = run_case(&cases[0]).unwrap();
                        let (count, record) = if outside || back == cw {
                            ("ret 0", "obuf 3435973836 3435973836 3435973836 3435973836".to_string())
                        } else {
                            ("ret 1", format!("obuf 1 {} {} 7", words[lo], words[hi]))
                        };
                        assert_eq!(&got[..], ["glctx ok 1", "ret 0", count, &record, "glerr 0"], "{input}");
                    }
                }
            }
        }
    }
}
