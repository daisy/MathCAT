//! Telugu (te): SimpleSpeak powers.
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed -- see tests/Languages/te.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "ఎక్స్ వర్గం");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "ఎక్స్ ఘనం");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "2 యొక్క ఐదవ ఘాతం");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "ఎక్స్ యొక్క ఎన్ వ ఘాతం");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "ఎక్స్ యొక్క రుణ 1 ఘాతం");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "ఈ యొక్క ఘాతం ఎక్స్ కూడిక 1, ఘాతం ముగింపు");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "ఏ వర్గం, కూడిక, బీ వర్గం; సమానం, సీ వర్గం");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "కుండలీకరణం ప్రారంభం; ఏ కూడిక బీ; కుండలీకరణం ముగింపు వర్గం");
}
