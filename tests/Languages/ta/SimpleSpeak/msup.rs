//! Tamil (ta): SimpleSpeak powers.
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: x squared.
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
    return test("ta", "SimpleSpeak", expr, "எக்ஸ் வர்க்கம்");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: x cubed.
#[test]
fn cubed() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>x</mi>
                <mn>3</mn>
            </msup>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "எக்ஸ் கனம்");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A number as exponent: 2 to the 5th.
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
    return test("ta", "SimpleSpeak", expr, "2 இன் ஐந்தாம் அடுக்கு");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A letter as exponent: x to the n.
#[test]
fn letter_power() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>x</mi>
                <mi>n</mi>
            </msup>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "எக்ஸ் இன் என் ஆம் அடுக்கு");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A negative exponent.
#[test]
fn negative_power() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>x</mi>
                <mrow>
                    <mo>-</mo>
                    <mn>1</mn>
                </mrow>
            </msup>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "எக்ஸ் இன் குறை 1 அடுக்கு");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: An exponent that is a sum needs an end word.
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
    return test("ta", "SimpleSpeak", expr, "ஈ இன் அடுக்கு எக்ஸ், கூட்டல் 1, அடுக்கு முடிவு");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: Two squares added (Pythagoras).
#[test]
fn sum_of_squares() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>a</mi>
                <mn>2</mn>
            </msup>
            <mo>+</mo>
            <msup>
                <mi>b</mi>
                <mn>2</mn>
            </msup>
            <mo>=</mo>
            <msup>
                <mi>c</mi>
                <mn>2</mn>
            </msup>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "ஏ வர்க்கம், கூட்டல், பீ வர்க்கம்; சமம், சீ வர்க்கம்");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A parenthesised sum squared.
#[test]
fn parenthesized_base() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mrow>
                    <mo>(</mo>
                    <mrow>
                        <mi>a</mi>
                        <mo>+</mo>
                        <mi>b</mi>
                    </mrow>
                    <mo>)</mo>
                </mrow>
                <mn>2</mn>
            </msup>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "அடைப்புக்குறி தொடக்கம்; ஏ கூட்டல், பீ; அடைப்புக்குறி முடிவு வர்க்கம்");
}
