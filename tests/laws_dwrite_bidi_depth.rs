//! AnalyzeBidi's explicit embedding depth limit and PDF recovery (spec/dwrite.txt DW.BIDI.X).
use kikizake::model::dwrite::bidi::{self, Class::*};

/// DW.BIDI.X says Windows accepts explicit levels through 61. The existing bidiembed cases
/// cover each class under a single opener, but not a rejected opener and its matching PDF.
#[test]
fn an_overflow_embedding_is_ignored_until_its_pdf_then_the_stack_resumes() {
    // In an LTR paragraph, 31 RLEs reach level 61; the 32nd would open level 63 and overflows.
    let mut text = vec![RLE; 32];
    text.extend([PDF, L, PDF, L]);

    let (explicit, resolved) = bidi::analyze(&text, 0);

    let accepted: Vec<u8> = (0..31).map(|n| 2 * n + 1).collect();
    assert_eq!(&explicit[..31], accepted.as_slice());
    // The overflowing opener and its PDF stay at level 61; only the following PDF pops the
    // accepted embedding and the last L is analyzed at level 59.
    assert_eq!(&explicit[31..], [61, 61, 61, 61, 59]);
    assert_eq!(resolved[33], 62);
    assert_eq!(resolved[35], 60);
}
