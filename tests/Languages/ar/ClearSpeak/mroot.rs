//! Arabic (ar): ClearSpeak roots and the Roots preference.
//! AI-generated (Claude) for the initial Arabic seed -- see tests/Languages/ar.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: In ClearSpeak a negative square root puts the adjective after the noun: 'الجذر التربيعي السالب'.
#[test]
fn clearspeak_negative_square_root() -> Result<()> {
    let expr = r#"
        <math>
            <mo>-</mo>
            <msqrt>
                <mi>x</mi>
            </msqrt>
        </math>
    "#;
    return test_prefs("ar", "ClearSpeak", vec![("ClearSpeak_Roots", "PosNegSqRoot")], expr, "الجذر التربيعي السالب إكس");
}
