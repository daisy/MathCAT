//! Tamil (ta): SimpleSpeak subscripts.
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A number as subscript.
#[test]
fn numeric_subscript() -> Result<()> {
    let expr = r#"
        <math>
            <msub>
                <mi>x</mi>
                <mn>1</mn>
            </msub>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "எக்ஸ் கீழ் 1");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A letter as subscript.
#[test]
fn letter_subscript() -> Result<()> {
    let expr = r#"
        <math>
            <msub>
                <mi>a</mi>
                <mi>n</mi>
            </msub>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "ஏ கீழ் என்");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A subscript that is a sum.
#[test]
fn subscript_sum() -> Result<()> {
    let expr = r#"
        <math>
            <msub>
                <mi>a</mi>
                <mrow>
                    <mi>n</mi>
                    <mo>+</mo>
                    <mn>1</mn>
                </mrow>
            </msub>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "ஏ கீழ், என் கூட்டல் 1 கீழ் முடிவு");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A letter with both subscript and exponent.
#[test]
fn subscript_and_power() -> Result<()> {
    let expr = r#"
        <math>
            <msubsup>
                <mi>x</mi>
                <mn>1</mn>
                <mn>2</mn>
            </msubsup>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "எக்ஸ் கீழ் 1, வர்க்கம்");
}
