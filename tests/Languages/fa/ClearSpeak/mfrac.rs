//! Persian (fa): ClearSpeak fractions.
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: ClearSpeak reads a complex fraction with 'کسری با صورت ... و مخرج ...'.
#[test]
fn clearspeak_fraction() -> Result<()> {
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
    return test("fa", "ClearSpeak", expr, "کسری با صورت; اِی به علاوه بی; و مخرج سی منها 1");
}
