//! Tamil (ta): SimpleSpeak fractions.
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: The fraction 1/2.
#[test]
fn one_half() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mn>1</mn>
                <mn>2</mn>
            </mfrac>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "2 இல் 1");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: The fraction 3/4.
#[test]
fn three_quarters() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mn>3</mn>
                <mn>4</mn>
            </mfrac>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "4 இல் 3");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: The fraction 2/3.
#[test]
fn two_thirds() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mn>2</mn>
                <mn>3</mn>
            </mfrac>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "3 இல் 2");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A fraction with a larger denominator, 7/20.
#[test]
fn large_denominator() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mn>7</mn>
                <mn>20</mn>
            </mfrac>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "20 இல் 7");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A fraction of two letters, x/y.
#[test]
fn letters() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mi>x</mi>
                <mi>y</mi>
            </mfrac>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "வை இல் எக்ஸ்");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A fraction with a sum in the numerator needs start and end words.
#[test]
fn sum_over_letter() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mrow>
                    <mi>a</mi>
                    <mo>+</mo>
                    <mi>b</mi>
                </mrow>
                <mi>c</mi>
            </mfrac>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "பின்னம், சீ இல், ஏ கூட்டல், பீ, பின்னம் முடிவு");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A fraction with sums in numerator and denominator.
#[test]
fn sum_over_sum() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mrow>
                    <mi>x</mi>
                    <mo>+</mo>
                    <mn>1</mn>
                </mrow>
                <mrow>
                    <mi>x</mi>
                    <mo>-</mo>
                    <mn>1</mn>
                </mrow>
            </mfrac>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "பின்னம், எக்ஸ், கழித்தல் 1 இல், எக்ஸ், கூட்டல் 1, பின்னம் முடிவு");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A mixed number, 2 and 1/2.
#[test]
fn mixed_number() -> Result<()> {
    let expr = r#"
        <math>
            <mn>2</mn>
            <mfrac>
                <mn>1</mn>
                <mn>2</mn>
            </mfrac>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "2 மற்றும், 2 இல் 1");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A fraction followed by a letter.
#[test]
fn fraction_times_letter() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mn>1</mn>
                <mn>2</mn>
            </mfrac>
            <mo>&#x2062;</mo>
            <mi>x</mi>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "2 இல் 1, எக்ஸ்");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A fraction inside a fraction.
#[test]
fn nested_fraction() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mn>1</mn>
                <mrow>
                    <mn>1</mn>
                    <mo>+</mo>
                    <mfrac>
                        <mn>1</mn>
                        <mi>x</mi>
                    </mfrac>
                </mrow>
            </mfrac>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "பின்னம், 1 கூட்டல்; பின்னம், எக்ஸ் இல் 1, பின்னம் முடிவு; இல், 1, பின்னம் முடிவு");
}
