//! Arabic (ar): SimpleSpeak roots.
//! AI-generated (Claude) for the initial Arabic seed -- see tests/Languages/ar.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: √x is 'الجذر التربيعي إكس' (no word for 'of', as Arabic uses idafa).
#[test]
fn square_root() -> Result<()> {
    let expr = r#"
        <math>
            <msqrt>
                <mi>x</mi>
            </msqrt>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "الجذر التربيعي إكس");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A root with index 3 is 'الجذر التكعيبي'.
#[test]
fn cube_root() -> Result<()> {
    let expr = r#"
        <math>
            <mroot>
                <mi>x</mi>
                <mn>3</mn>
            </mroot>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "الجذر التكعيبي إكس");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: Other number indexes put the ordinal after the noun: 'الجذر الخامس' (English says 'fifth root').
#[test]
fn fifth_root_word_order() -> Result<()> {
    let expr = r#"
        <math>
            <mroot>
                <mi>x</mi>
                <mn>5</mn>
            </mroot>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "الجذر الخامس إكس");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A letter index is 'الجذر من الرتبة إن' (the root of order n).
#[test]
fn variable_index_root() -> Result<()> {
    let expr = r#"
        <math>
            <mroot>
                <mi>x</mi>
                <mi>n</mi>
            </mroot>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "الجذر من الرتبة إن إكس");
}
