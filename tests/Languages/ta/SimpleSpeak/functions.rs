//! Tamil (ta): SimpleSpeak functions.
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

/// Purpose: The sine of x.
#[test]
fn sine() -> Result<()> {
    let expr = r#"
        <math>
            <mi>sin</mi>
            <mo>&#x2061;</mo>
            <mi>x</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "சைன் எக்ஸ்");
}

/// Purpose: cos squared x.
#[test]
fn cosine_squared() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>cos</mi>
                <mn>2</mn>
            </msup>
            <mo>&#x2061;</mo>
            <mi>x</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "கொசைன் வர்க்கம், எக்ஸ்");
}

/// Purpose: tan of a parenthesised sum.
#[test]
fn tangent_of_sum() -> Result<()> {
    let expr = r#"
        <math>
            <mi>tan</mi>
            <mo>&#x2061;</mo>
            <mrow>
                <mo>(</mo>
                <mrow>
                    <mi>x</mi>
                    <mo>+</mo>
                    <mi>y</mi>
                </mrow>
                <mo>)</mo>
            </mrow>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "டேன்ஜென்ட்; அடைப்புக்குறி தொடக்கம்; எக்ஸ், கூட்டல், வை; அடைப்புக்குறி முடிவு");
}

/// Purpose: The natural logarithm.
#[test]
fn natural_log() -> Result<()> {
    let expr = r#"
        <math>
            <mi>ln</mi>
            <mo>&#x2061;</mo>
            <mi>x</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "இயல் மடக்கை, எக்ஸ்");
}

/// Purpose: A logarithm with a base.
#[test]
fn log_base() -> Result<()> {
    let expr = r#"
        <math>
            <msub>
                <mi>log</mi>
                <mn>2</mn>
            </msub>
            <mo>&#x2061;</mo>
            <mn>8</mn>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "மடக்கை அடிமானம் 2; 8");
}

/// Purpose: A named function applied to x.
#[test]
fn f_of_x() -> Result<()> {
    let expr = r#"
        <math>
            <mi>f</mi>
            <mo>&#x2061;</mo>
            <mrow>
                <mo>(</mo>
                <mi>x</mi>
                <mo>)</mo>
            </mrow>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "எஃப் எக்ஸ்");
}

/// Purpose: A function defined by a formula.
#[test]
fn function_definition() -> Result<()> {
    let expr = r#"
        <math>
            <mi>f</mi>
            <mo>&#x2061;</mo>
            <mrow>
                <mo>(</mo>
                <mi>x</mi>
                <mo>)</mo>
            </mrow>
            <mo>=</mo>
            <msup>
                <mi>x</mi>
                <mn>2</mn>
            </msup>
            <mo>+</mo>
            <mn>1</mn>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "எஃப் எக்ஸ்; சமம்; எக்ஸ் வர்க்கம்; கூட்டல் 1");
}

/// Purpose: The inverse sine.
#[test]
fn inverse_sine() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>sin</mi>
                <mrow>
                    <mo>-</mo>
                    <mn>1</mn>
                </mrow>
            </msup>
            <mo>&#x2061;</mo>
            <mi>x</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "நேர்மாறு சைன், எக்ஸ்");
}

/// Purpose: The absolute value.
#[test]
fn absolute_value() -> Result<()> {
    let expr = r#"
        <math>
            <mrow>
                <mo>|</mo>
                <mi>x</mi>
                <mo>|</mo>
            </mrow>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "தனி மதிப்பு எக்ஸ்");
}

/// Purpose: The factorial sign.
#[test]
fn factorial() -> Result<()> {
    let expr = r#"
        <math>
            <mi>n</mi>
            <mo>!</mo>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "என், தொடர்பெருக்கம்");
}
