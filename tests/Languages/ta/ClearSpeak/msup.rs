//! Tamil (ta): ClearSpeak powers.
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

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
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "ClearSpeak", expr, "எக்ஸ் வர்க்கம்");
}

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
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "ClearSpeak", expr, "2 இன் ஐந்தாம் அடுக்கு");
}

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
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "ClearSpeak", expr, "ஈ இன் அடுக்கு, எக்ஸ், கூட்டல் 1, அடுக்கு முடிவு");
}
