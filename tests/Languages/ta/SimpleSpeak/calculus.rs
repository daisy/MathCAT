//! Tamil (ta): SimpleSpeak derivatives.
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: dy/dx written as a fraction.
#[test]
fn derivative_fraction() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mrow>
                    <mi>d</mi>
                    <mi>y</mi>
                </mrow>
                <mrow>
                    <mi>d</mi>
                    <mi>x</mi>
                </mrow>
            </mfrac>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "டீ வை பை டீ எக்ஸ்");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: f prime of x.
#[test]
fn prime() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>f</mi>
                <mo>′</mo>
            </msup>
            <mo>&#x2061;</mo>
            <mrow>
                <mo>(</mo>
                <mi>x</mi>
                <mo>)</mo>
            </mrow>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "எஃப் டாஷ்; எக்ஸ்");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: x tends to infinity.
#[test]
fn infinity() -> Result<()> {
    let expr = r#"
        <math>
            <mi>x</mi>
            <mo>→</mo>
            <mi>∞</mi>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "எக்ஸ், வலது அம்பு, முடிவிலி");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A partial derivative.
#[test]
fn partial_derivative() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mrow>
                    <mo>∂</mo>
                    <mi>f</mi>
                </mrow>
                <mrow>
                    <mo>∂</mo>
                    <mi>x</mi>
                </mrow>
            </mfrac>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "பின்னம், டெல் எக்ஸ் இல், டெல் எஃப், பின்னம் முடிவு");
}
