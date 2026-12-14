//! Tamil (ta): arithmetic, numbers and relations.
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: '+' and '=' between letters and a number.
#[test]
fn addition_and_equals() -> Result<()> {
    let expr = r#"
        <math>
            <mi>x</mi>
            <mo>+</mo>
            <mi>y</mi>
            <mo>=</mo>
            <mn>5</mn>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "எக்ஸ், கூட்டல், வை; சமம் 5");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: '-' between two numbers.
#[test]
fn subtraction() -> Result<()> {
    let expr = r#"
        <math>
            <mn>7</mn>
            <mo>-</mo>
            <mn>3</mn>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "7 கழித்தல் 3");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: An explicit multiplication sign.
#[test]
fn explicit_times() -> Result<()> {
    let expr = r#"
        <math>
            <mn>3</mn>
            <mo>×</mo>
            <mn>4</mn>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "3 பெருக்கல் 4");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: The division sign '÷'.
#[test]
fn division_sign() -> Result<()> {
    let expr = r#"
        <math>
            <mn>8</mn>
            <mo>÷</mo>
            <mn>2</mn>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "8 வகுத்தல் 2");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: Implicit multiplication of a number and a letter is not spoken.
#[test]
fn implicit_times() -> Result<()> {
    let expr = r#"
        <math>
            <mn>2</mn>
            <mo>&#x2062;</mo>
            <mi>x</mi>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "2 எக்ஸ்");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A leading minus sign is spoken as 'negative'.
#[test]
fn negative_number() -> Result<()> {
    let expr = r#"
        <math>
            <mo>-</mo>
            <mn>5</mn>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "குறை 5");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A number times a parenthesised sum: the parentheses are spoken.
#[test]
fn parenthesized_sum() -> Result<()> {
    let expr = r#"
        <math>
            <mn>2</mn>
            <mo>&#x2062;</mo>
            <mrow>
                <mo>(</mo>
                <mrow>
                    <mi>x</mi>
                    <mo>+</mo>
                    <mn>1</mn>
                </mrow>
                <mo>)</mo>
            </mrow>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "2 பெருக்கல்; அடைப்புக்குறி தொடக்கம்; எக்ஸ், கூட்டல் 1; அடைப்புக்குறி முடிவு");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A decimal number is spoken as written.
#[test]
fn decimal_number() -> Result<()> {
    let expr = r#"
        <math>
            <mn>3.14</mn>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "3.14");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: The relation '<'.
#[test]
fn less_than() -> Result<()> {
    let expr = r#"
        <math>
            <mi>x</mi>
            <mo>&lt;</mo>
            <mn>3</mn>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "எக்ஸ், சிறியது 3");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: The relation '≥'.
#[test]
fn greater_or_equal() -> Result<()> {
    let expr = r#"
        <math>
            <mi>y</mi>
            <mo>≥</mo>
            <mn>0</mn>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "வை, பெரியது அல்லது சமம் 0");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: The relation '≠'.
#[test]
fn not_equal() -> Result<()> {
    let expr = r#"
        <math>
            <mi>a</mi>
            <mo>≠</mo>
            <mi>b</mi>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "ஏ சமமில்லை, பீ");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: The relation '≈' with pi.
#[test]
fn approximately() -> Result<()> {
    let expr = r#"
        <math>
            <mi>π</mi>
            <mo>≈</mo>
            <mn>3.14</mn>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "பை ஏறத்தாழ சமம், 3.14");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: The sign '±'.
#[test]
fn plus_or_minus() -> Result<()> {
    let expr = r#"
        <math>
            <mi>x</mi>
            <mo>=</mo>
            <mo>±</mo>
            <mn>2</mn>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "எக்ஸ் சமம், கூட்டல் அல்லது கழித்தல் 2");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A percentage.
#[test]
fn percent() -> Result<()> {
    let expr = r#"
        <math>
            <mn>50</mn>
            <mo>%</mo>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "50 சதவீதம்");
}
