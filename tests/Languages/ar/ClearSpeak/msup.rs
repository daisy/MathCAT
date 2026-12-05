//! Arabic (ar): ClearSpeak powers and the Exponents preference.
//! AI-generated (Claude) for the initial Arabic seed -- see tests/Languages/ar.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: With ClearSpeak_Exponents=Ordinal the exponent is a masculine ordinal after 'للأس': 'للأس الخامس'.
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
    return test_prefs("ar", "ClearSpeak", vec![("ClearSpeak_Exponents", "Ordinal")], expr, "إكس للأس الخامس");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: With the default ClearSpeak preferences an integer exponent is 'أس' and the cardinal number.
#[test]
fn clearspeak_default_exponent() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>x</mi>
                <mn>5</mn>
            </msup>
        </math>
    "#;
    return test("ar", "ClearSpeak", expr, "إكس أس 5");
}
