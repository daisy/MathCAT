//! Telugu (te): ClearSpeak roots.
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed -- see tests/Languages/te.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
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
    return test("te", "ClearSpeak", expr, "వర్గమూలం ఎక్స్");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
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
    return test("te", "ClearSpeak", expr, "ఘనమూలం ఎక్స్");
}
