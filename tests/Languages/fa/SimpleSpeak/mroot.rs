//! Persian (fa): SimpleSpeak roots.
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: A square root is 'رادیکال'.
#[test]
fn square_root() -> Result<()> {
    let expr = r#"
        <math>
            <msqrt>
                <mi>x</mi>
            </msqrt>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "رادیکال ایکس");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: Index 3 is 'ریشه سوم'.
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
    return test("fa", "SimpleSpeak", expr, "ریشه سوم ایکس");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: 'ریشه' comes before the ordinal: 'ریشه پنجم' (fifth root).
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
    return test("fa", "SimpleSpeak", expr, "ریشه پنجم ایکس");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: A letter index takes the ordinal suffix 'اُم' after it.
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
    return test("fa", "SimpleSpeak", expr, "ریشه اِن اُم ایکس");
}
