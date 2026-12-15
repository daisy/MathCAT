//! Tamil (ta): ClearSpeak roots.
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

/// Purpose: ClearSpeak: the square root of x.
#[test]
fn square_root() -> Result<()> {
    let expr = r#"
        <math>
            <msqrt>
                <mi>x</mi>
            </msqrt>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "ClearSpeak", expr, "வர்க்கமூலம் எக்ஸ்");
}

/// Purpose: ClearSpeak: the cube root of x.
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
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "ClearSpeak", expr, "கனமூலம் எக்ஸ்");
}
