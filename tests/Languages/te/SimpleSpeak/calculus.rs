//! Telugu (te): SimpleSpeak derivatives.
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed -- see tests/Languages/te.rs.

use crate::common::*;
use anyhow::Result;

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
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "డీ వై బై డీ ఎక్స్");
}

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
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "ఎఫ్ డాష్; ఎక్స్");
}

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
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "ఎక్స్, కుడి బాణం, అనంతం");
}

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
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "భిన్నం, డెల్ ఎక్స్ లో, డెల్ ఎఫ్, భిన్నం ముగింపు");
}
