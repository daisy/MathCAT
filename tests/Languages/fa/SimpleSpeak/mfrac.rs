//! Persian (fa): SimpleSpeak fractions.
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: Small numeric fractions use an ordinal denominator, not pluralized: 3/4 -> '3 چهارم' ("three fourths").
#[test]
fn common_fraction() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mn>3</mn>
                <mn>4</mn>
            </mfrac>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "3 چهارم");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: A mixed number joins whole part and fraction with 'و'.
#[test]
fn mixed_number() -> Result<()> {
    let expr = r#"
        <math>
            <mn>2</mn>
            <mfrac>
                <mn>1</mn>
                <mn>3</mn>
            </mfrac>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "2 و 1 سوم");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: A fraction of two leaves is read 'x بر y'.
#[test]
fn simple_fraction_over() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mi>x</mi>
                <mi>y</mi>
            </mfrac>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "ایکس بر وای");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: A non-simple fraction is bracketed with 'کسر' ... 'پایان کسر'.
#[test]
fn general_fraction() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mrow>
                    <mi>a</mi>
                    <mo>+</mo>
                    <mi>b</mi>
                </mrow>
                <mrow>
                    <mi>c</mi>
                    <mo>-</mo>
                    <mn>1</mn>
                </mrow>
            </mfrac>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "کسر, اِی به علاوه بی, بر, سی منها 1, پایان کسر");
}
