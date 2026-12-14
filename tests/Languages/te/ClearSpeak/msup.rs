//! Telugu (te): ClearSpeak powers.
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed -- see tests/Languages/te.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
/// Purpose: ClearSpeak: x squared.
#[test]
fn squared() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>x</mi>
                <mn>2</mn>
            </msup>
        </math>
    "#;
    return test("te", "ClearSpeak", expr, "ఎక్స్ వర్గం");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
/// Purpose: ClearSpeak: a number as exponent.
#[test]
fn number_power() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mn>2</mn>
                <mn>5</mn>
            </msup>
        </math>
    "#;
    return test("te", "ClearSpeak", expr, "2 యొక్క ఐదవ ఘాతం");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
/// Purpose: ClearSpeak: an exponent that is a sum.
#[test]
fn sum_power() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>e</mi>
                <mrow>
                    <mi>x</mi>
                    <mo>+</mo>
                    <mn>1</mn>
                </mrow>
            </msup>
        </math>
    "#;
    return test("te", "ClearSpeak", expr, "ఈ యొక్క ఘాతం, ఎక్స్ కూడిక 1, ఘాతం ముగింపు");
}
