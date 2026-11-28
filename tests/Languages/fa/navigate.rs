//! Persian (fa): Navigation speech (zoom and move between parts).
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: Zooming into a fraction names the parts: 'داخل صورت', then 'داخل مخرج'.
#[test]
fn navigate_fraction_parts() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mrow>
                    <mi>a</mi>
                    <mo>+</mo>
                    <mi>b</mi>
                </mrow>
                <mrow>
                    <mi>c</mi>
                    <mo>-</mo>
                    <mn>1</mn>
                </mrow>
            </mfrac>
        </math>
    "#;
    return assert_nav_sequence("fa", expr, &["ZoomIn", "MoveNext", "ZoomOut"], &[
        "زوم به داخل; داخل صورت; اِی به علاوه بی",
        "حرکت به راست; داخل مخرج; سی منها 1",
        "زوم به بیرون; خارج از مخرج; کسر, اِی به علاوه بی, بر, سی منها 1, پایان کسر",
    ]);
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: Moving inside a root goes from the radicand ('زیر رادیکال') to the index ('فرجه').
#[test]
fn navigate_root_index() -> Result<()> {
    let expr = r#"
        <math>
            <mroot>
                <mi>y</mi>
                <mn>3</mn>
            </mroot>
        </math>
    "#;
    return assert_nav_sequence("fa", expr, &["ZoomIn", "MoveNext"], &[
        "زوم به داخل; داخل زیر رادیکال; وای",
        "حرکت به راست; داخل فرجه; 3",
    ]);
}
