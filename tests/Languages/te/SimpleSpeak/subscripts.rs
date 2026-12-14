//! Telugu (te): SimpleSpeak subscripts.
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed -- see tests/Languages/te.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "ఎక్స్ అధో 1");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "ఏ అధో ఎన్");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "ఏ అధో, ఎన్ కూడిక 1 అధో ముగింపు");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "ఎక్స్ అధో 1, వర్గం");
}
