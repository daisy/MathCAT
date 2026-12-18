//! Persian (fa): ClearSpeak powers and the Exponents preference.
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: With ClearSpeak_Exponents=Ordinal the exponent is an ordinal ('به توان پنجم').
#[test]
fn clearspeak_ordinal_exponent() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>x</mi>
                <mn>5</mn>
            </msup>
        </math>
    "#;
    return test_prefs("fa", "ClearSpeak", vec![("ClearSpeak_Exponents", "Ordinal")], expr, "ایکس به توان پنجم");
}
