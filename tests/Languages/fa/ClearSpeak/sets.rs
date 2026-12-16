//! Persian (fa): ClearSpeak sets and the AbsoluteValue preference.
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: With ClearSpeak_AbsoluteValue=Cardinality |A| is 'تعداد اعضای'.
#[test]
fn clearspeak_abs_cardinality() -> Result<()> {
    let expr = r#"
        <math>
            <mo>|</mo>
            <mi>A</mi>
            <mo>|</mo>
        </math>
    "#;
    return test_prefs("fa", "ClearSpeak", vec![("ClearSpeak_AbsoluteValue", "Cardinality")], expr, "تعداد اعضای اِی بزرگ");
}
