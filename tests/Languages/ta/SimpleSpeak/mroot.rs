//! Tamil (ta): SimpleSpeak roots.
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: The square root of a number.
#[test]
fn square_root_number() -> Result<()> {
    let expr = r#"
        <math>
            <msqrt>
                <mn>2</mn>
            </msqrt>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "வர்க்கமூலம் 2");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: The square root of a letter.
#[test]
fn square_root_letter() -> Result<()> {
    let expr = r#"
        <math>
            <msqrt>
                <mi>x</mi>
            </msqrt>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "வர்க்கமூலம் எக்ஸ்");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: The square root of a sum needs an end word.
#[test]
fn square_root_sum() -> Result<()> {
    let expr = r#"
        <math>
            <msqrt>
                <mrow>
                    <msup>
                        <mi>x</mi>
                        <mn>2</mn>
                    </msup>
                    <mo>+</mo>
                    <mn>1</mn>
                </mrow>
            </msqrt>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "வர்க்கமூலம் எக்ஸ் வர்க்கம்; கூட்டல் 1, மூலம் முடிவு");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: The cube root.
#[test]
fn cube_root() -> Result<()> {
    let expr = r#"
        <math>
            <mroot>
                <mn>8</mn>
                <mn>3</mn>
            </mroot>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "கனமூலம் 8");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A root with index 4.
#[test]
fn fourth_root() -> Result<()> {
    let expr = r#"
        <math>
            <mroot>
                <mi>x</mi>
                <mn>4</mn>
            </mroot>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "நான்காம் மூலம் எக்ஸ்");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A root with a letter as index.
#[test]
fn nth_root() -> Result<()> {
    let expr = r#"
        <math>
            <mroot>
                <mi>x</mi>
                <mi>n</mi>
            </mroot>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "என் ஆம் மூலம் எக்ஸ்");
}
