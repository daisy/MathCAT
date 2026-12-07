//! Arabic (ar): ClearSpeak fractions.
//! AI-generated (Claude) for the initial Arabic seed -- see tests/Languages/ar.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A ClearSpeak fraction with long parts is 'الكسر الذي بسطه … ومقامه …'.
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
    return test("ar", "ClearSpeak", expr, "الكسر الذي بسطه; إيه زائد بي; ومقامه سي ناقص 1");
}
