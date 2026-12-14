//! Tamil (ta): ClearSpeak fractions.
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: ClearSpeak: a simple fraction of numbers.
#[test]
fn simple_fraction() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mn>3</mn>
                <mn>4</mn>
            </mfrac>
        </math>
    "#;
    return test("ta", "ClearSpeak", expr, "4 இல் 3");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: ClearSpeak: a fraction of two letters.
#[test]
fn letters() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mi>a</mi>
                <mi>b</mi>
            </mfrac>
        </math>
    "#;
    return test("ta", "ClearSpeak", expr, "பீ இல் ஏ");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: ClearSpeak: a fraction with sums.
#[test]
fn complex_fraction() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mrow>
                    <mi>x</mi>
                    <mo>+</mo>
                    <mn>1</mn>
                </mrow>
                <mrow>
                    <mi>x</mi>
                    <mo>-</mo>
                    <mn>1</mn>
                </mrow>
            </mfrac>
        </math>
    "#;
    return test("ta", "ClearSpeak", expr, "பின்னம், தொகுதி; எக்ஸ், கூட்டல் 1; பகுதி எக்ஸ், கழித்தல் 1");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: ClearSpeak with Fractions = Over.
#[test]
fn over_preference() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mn>3</mn>
                <mn>4</mn>
            </mfrac>
        </math>
    "#;
    return test_prefs("ta", "ClearSpeak", vec![("ClearSpeak_Fractions", "Over")], expr, "4 இல் 3");
}
