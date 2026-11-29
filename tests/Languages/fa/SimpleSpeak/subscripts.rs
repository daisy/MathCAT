//! Persian (fa): SimpleSpeak subscripts.
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: A simple subscript is 'اندیس'.
#[test]
fn simple_subscript() -> Result<()> {
    let expr = r#"
        <math>
            <msub>
                <mi>x</mi>
                <mi>i</mi>
            </msub>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "ایکس اندیس آی");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: A non-simple subscript ends with 'پایان اندیس'.
#[test]
fn complex_subscript() -> Result<()> {
    let expr = r#"
        <math>
            <msub>
                <mi>x</mi>
                <mrow>
                    <mi>i</mi>
                    <mo>+</mo>
                    <mn>1</mn>
                </mrow>
            </msub>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "ایکس اندیس, آی به علاوه 1 پایان اندیس");
}
