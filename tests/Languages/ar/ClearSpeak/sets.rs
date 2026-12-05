//! Arabic (ar): ClearSpeak sets and the AbsoluteValue preference.
//! AI-generated (Claude) for the initial Arabic seed -- see tests/Languages/ar.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: With ClearSpeak_AbsoluteValue=Cardinality, |A| is 'عدد عناصر' (the number of elements).
#[test]
fn clearspeak_abs_cardinality() -> Result<()> {
    let expr = r#"
        <math>
            <mo>|</mo>
            <mi>A</mi>
            <mo>|</mo>
        </math>
    "#;
    return test_prefs("ar", "ClearSpeak", vec![("ClearSpeak_AbsoluteValue", "Cardinality")], expr, "عدد عناصر إيه كبير");
}
