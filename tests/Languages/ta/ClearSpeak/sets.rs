//! Tamil (ta): ClearSpeak sets.
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: ClearSpeak: membership in a set.
#[test]
fn element_of() -> Result<()> {
    let expr = r#"
        <math>
            <mi>x</mi>
            <mo>∈</mo>
            <mi>A</mi>
        </math>
    "#;
    return test("ta", "ClearSpeak", expr, "எக்ஸ், உறுப்பு, பெரிய ஏ");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: ClearSpeak: a set written with a condition.
#[test]
fn set_builder() -> Result<()> {
    let expr = r#"
        <math>
            <mrow>
                <mo>{</mo>
                <mrow>
                    <mi>x</mi>
                    <mo>|</mo>
                    <mi>x</mi>
                    <mo>&gt;</mo>
                    <mn>0</mn>
                </mrow>
                <mo>}</mo>
            </mrow>
        </math>
    "#;
    return test("ta", "ClearSpeak", expr, "கணம் அனைத்து எக்ஸ் இங்கு எக்ஸ், பெரியது 0");
}
