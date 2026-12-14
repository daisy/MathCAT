//! Telugu (te): arithmetic, numbers and relations.
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed -- see tests/Languages/te.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "ఎక్స్ కూడిక వై; సమానం 5");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "7 తీసివేత 3");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "3 గుణకారం 4");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "8 భాగహారం 2");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "2 ఎక్స్");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "రుణ 5");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "2 గుణకారం; కుండలీకరణం ప్రారంభం; ఎక్స్ కూడిక 1; కుండలీకరణం ముగింపు");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
/// Purpose: A decimal number is spoken as written.
#[test]
fn decimal_number() -> Result<()> {
    let expr = r#"
        <math>
            <mn>3.14</mn>
        </math>
    "#;
    return test("te", "SimpleSpeak", expr, "3.14");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "ఎక్స్, చిన్నది 3");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "వై, పెద్దది లేదా సమానం 0");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "ఏ సమానం కాదు, బీ");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "పై, సుమారుగా సమానం, 3.14");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "ఎక్స్ సమానం, కూడిక లేదా తీసివేత 2");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "50 శాతం");
}
