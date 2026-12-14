//! Telugu (te): SimpleSpeak fractions.
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed -- see tests/Languages/te.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "2 లో 1");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "4 లో 3");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "3 లో 2");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "20 లో 7");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "వై లో ఎక్స్");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "భిన్నం, సీ లో, ఏ కూడిక బీ, భిన్నం ముగింపు");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "భిన్నం, ఎక్స్, తీసివేత 1 లో, ఎక్స్ కూడిక 1, భిన్నం ముగింపు");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "2 మరియు 2 లో 1");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "2 లో 1, ఎక్స్");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "భిన్నం, 1 కూడిక; భిన్నం, ఎక్స్ లో 1, భిన్నం ముగింపు; లో, 1, భిన్నం ముగింపు");
}
