//! Persian (fa): SimpleSpeak powers.
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: Exponent 2 is 'به توان دو'.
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
    return test("fa", "SimpleSpeak", expr, "ایکس به توان دو");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: Persian uses the cardinal exponent ('به توان 5'), not the English ordinal ('fifth').
#[test]
fn integer_power_is_cardinal() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>x</mi>
                <mn>5</mn>
            </msup>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "ایکس به توان 5");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: A single-letter exponent: 'ایکس به توان اِن', with no English '-th'.
#[test]
fn variable_power() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>x</mi>
                <mi>n</mi>
            </msup>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "ایکس به توان اِن");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: A non-leaf (mrow) exponent is read in full after 'به توان'.
#[test]
fn complex_exponent() -> Result<()> {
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
    return test("fa", "SimpleSpeak", expr, "ای به توان ایکس به علاوه 1");
}
