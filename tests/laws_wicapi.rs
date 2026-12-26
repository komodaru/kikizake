//! Exhaustive structural law of the fixed WIC API-surface smoke suite. Every operation is a
//! zero-argument canonical invocation sequence, so the complete input domain is the finite table
//! below; the model must reproduce every measured status in order on both executor architectures.

use kikizake::case::checked_cases;
use kikizake::generators::GENERATORS;
use kikizake::model::{run, ModelContext};

const OPS: &[(&str, &str)] = &[
    ("wapifactory", "80070002 00000000 80070057 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 88982f94 8007057a 00000000 88982f81 00000000 00000000 88982f91"),
    ("wapiexports", "00000000 80070006 80070006 88982f40 88982f40 80070057"),
    ("wapibitmap", "00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000"),
    ("wapipalette", "00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000"),
    ("wapistream", "00000000 00000000 80070002 00000000"),
    ("wapicolor", "00000000 00000000 88982f04 88982f04 00000000 00000000 00000000 88982f0c 00000000 00000000"),
    ("wapicomponent", "00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 80004001 00000000 00000000 00000000 00000000"),
    ("wapiformatinfo", "00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000"),
    ("wapimetainfo", "00000000 00000000 00000000 00000000 00000000 00000000 00000000 88982f50 88982f50 00000000 88982f8c 00000000"),
    ("wapimetadata", "00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 88982f40 00000000 00000001 00000001 00000000 00000000 00000000 00000000 80070057 00000000 88982f50 00000000 00000000"),
    ("wapimetablock", "00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000"),
    ("wapimetaquery", "00000000 00000000 88982f40 00000000 00000000 00000000 00000000 00000000"),
    ("wapidecoder", "88982f04 00000000 00000000 88982f45 88982f81 88982f81 88982f81 88982f44 00000000 00000000 00000000 00000000 88982f44 88982f07"),
    ("wapiencoder", "00000000 00000000 00000000 88982f0c 88982f81 88982f81 88982f81 88982f81 00000000 00000000 00000000 00000000 00000000 00000000 00000000 88982f04 88982f81 88982f04 00000000 00000000 00000000"),
    ("wapitransform", "00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000"),
    ("wapidds", "00000000 00000000 00000000 00000000 00000000 88982f61 00000000 00000000"),
    ("wapijpeg", "00000000 80070057 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 00000000 88982f0c 88982f0c 88982f0c 88982f0c 88982f0c 88982f0c"),
    ("wapifastpersist", "00000000 88982f73 00000000 00000000"),
    ("wapitoneplanar", "00000000 88982f80 00000000 88982f80 00000000 88982f80"),
    ("wapidisplay", "00000000 00000000 00000000 00000000"),
];

fn generated() -> String {
    GENERATORS.iter().find(|(name, _)| *name == "wicapi").map(|(_, generate)| generate()).expect("wicapi generator")
}

fn model_output(arch: u32) -> String {
    let cases = kikizake::case::parse_cases(&generated());
    ModelContext::recorded(arch, "").evaluate(|| run("wicapi", &cases))
}

#[test]
fn fixed_operation_status_vectors_are_exhaustive() {
    let input = generated();
    assert_eq!(input, include_str!("../cases/wicapi.txt"));
    let cases = checked_cases(&input).expect("valid generated cases");
    assert_eq!(cases.len(), OPS.len());
    assert_eq!(cases.iter().map(|case| case.name.as_str()).collect::<Vec<_>>(), OPS.iter().map(|(name, _)| *name).collect::<Vec<_>>());
    assert!(cases.iter().all(|case| case.ops.len() == 1 && case.ops[0].tok.len() == 1));
    assert!(!input.contains('\r'));

    let mut expected = String::from("kikizake wicapi\n");
    for (name, statuses) in OPS {
        assert!(statuses.split(' ').all(|status| status.len() == 8 && u32::from_str_radix(status, 16).is_ok()));
        expected.push_str(&format!("case {name}\n{name} {statuses}\n"));
    }
    expected.push_str("done\n");
    let x86 = model_output(32);
    assert_eq!(x86, expected);
    assert_eq!(model_output(64), x86);
}
