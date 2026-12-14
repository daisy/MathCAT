//! Telugu (te): SimpleSpeak functions.
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed -- see tests/Languages/te.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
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
    return test("te", "SimpleSpeak", expr, "సైన్ ఎక్స్");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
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
    return test("te", "SimpleSpeak", expr, "కొసైన్ వర్గం, ఎక్స్");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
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
    return test("te", "SimpleSpeak", expr, "టాంజెంట్; కుండలీకరణం ప్రారంభం; ఎక్స్ కూడిక వై; కుండలీకరణం ముగింపు");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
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
    return test("te", "SimpleSpeak", expr, "సహజ సంవర్గమానం, ఎక్స్");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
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
    return test("te", "SimpleSpeak", expr, "సంవర్గమానం ఆధారం 2; 8");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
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
    return test("te", "SimpleSpeak", expr, "ఎఫ్ ఎక్స్");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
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
    return test("te", "SimpleSpeak", expr, "ఎఫ్ ఎక్స్, సమానం, ఎక్స్ వర్గం, కూడిక 1");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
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
    return test("te", "SimpleSpeak", expr, "విలోమ సైన్, ఎక్స్");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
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
    return test("te", "SimpleSpeak", expr, "పరమ విలువ ఎక్స్");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
/// Purpose: The factorial sign.
#[test]
fn factorial() -> Result<()> {
    let expr = r#"
        <math>
            <mi>n</mi>
            <mo>!</mo>
        </math>
    "#;
    return test("te", "SimpleSpeak", expr, "ఎన్, క్రమగుణితం");
}
