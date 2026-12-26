//! One-dimensional evaluator geometry in selection and two-dimensional feedback.
mod casefile;

use casefile::{golden_case, input_case};
use kikizake::{case::parse_cases, model::run_case, spec::{clause, take}};

#[test]
fn native_evaluator_hits_and_point_tokens() {
    let cases = include_str!("../cases/opengl.txt");
    let golden = include_str!("../golden/opengl-32/stdout.txt").replace("\r\n", "\n");
    for (name, expected) in [("gap-select-9", true), ("gap-select-10", true), ("gap-select-0", false)] {
        let input = parse_cases(input_case(cases, name));
        take();
        let output = run_case(&input[0]).unwrap();
        assert_eq!(take().contains(clause::GL_EVAL_SELECT.as_str()), expected, "{name}");
        assert_eq!(output, golden_case(&golden, name), "{name}");
    }
}

/// A straight curve maps grid index i to (4+2i,8) in this 16x16 viewport.
/// The line and mesh are separate selection records, even for a single point.
#[test]
fn every_point_mesh_interval() {
    for first in 0..=4 {
        for last in first..=4 {
            for outside in ["", "gl glEvalPoint1 2\n"] {
                let input = format!("case interval
glctx 32 choose 0x38 0 32 0 0 32 8
glp glMap1f iffii 0xd97 0 1 3 2 f -0.5 0 0 0.5 0 0
gl glEnable 0xd97
gl glMapGrid1f 4 0 1
glp glSelectBuffer i 8 obuf
glr glRenderMode i i 0x1c02
gl glInitNames
gl glPushName 7
gl glBegin 1
gl glEvalCoord1f 0
gl glEvalCoord1f 1
gl glEnd
gl glLoadName 8
gl glEvalMesh1 0x1b00 {first} {last}
{outside}glr glRenderMode i i 0x1c00
globuf u 8
glerr
glp glFeedbackBuffer ii 18 1536 obuf
glr glRenderMode i i 0x1c01
gl glEvalMesh1 0x1b00 {first} {last}
{outside}gl glBegin 0
gl glEvalCoord1f 0.5
gl glEnd
glr glRenderMode i i 0x1c00
globuf f {count}
glerr
end
", count = 3 * (last - first + 2));
                let cases = parse_cases(&input);
                let output = run_case(&cases[0]).unwrap();
                let points = (first..=last).chain([2]).map(|i| format!("1793 {} 8", 4 + 2 * i)).collect::<Vec<_>>();
                let count = format!("ret {}", 3 * points.len());
                let tokens = format!("obuf {}", points.join(" "));
                assert_eq!(&output[1..], ["ret 0", "ret 2",
                    "obuf 1 2147482496 2147482496 7 1 2147482496 2147482496 8", "glerr 0",
                    "ret 0", &count, &tokens, "glerr 0"], "{input}");
            }
        }
    }
}
