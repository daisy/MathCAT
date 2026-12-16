//! Persian (fa): General notation: arithmetic operators, relations, numbers and decimal/block separators.
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: Latin letters use Persian names; '+' is 'به اضافه' and '=' is 'مساوی'.
#[test]
fn addition_and_equals() -> Result<()> {
    let expr = r#"
        <math>
            <mi>x</mi>
            <mo>+</mo>
            <mi>y</mi>
            <mo>=</mo>
            <mn>2</mn>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "ایکس به اضافه وای; مساوی 2");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: '-' is 'منها' and an explicit '×' is 'ضرب در'.
#[test]
fn subtraction_and_times() -> Result<()> {
    let expr = r#"
        <math>
            <mi>a</mi>
            <mo>-</mo>
            <mi>b</mi>
            <mo>×</mo>
            <mi>c</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "اِی منها, بی ضرب در سی");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: '≤' and '<' drop the English copula 'is' and use 'کوچک‌تر'.
#[test]
fn inequalities() -> Result<()> {
    let expr = r#"
        <math>
            <mi>a</mi>
            <mo>≤</mo>
            <mi>b</mi>
            <mo>&lt;</mo>
            <mi>c</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "اِی کوچک‌تر یا مساوی; بی کوچک‌تر از سی");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: '≠' is 'نامساوی'.
#[test]
fn not_equal() -> Result<()> {
    let expr = r#"
        <math>
            <mi>a</mi>
            <mo>≠</mo>
            <mi>b</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "اِی نامساوی بی");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: '∈' and '∉' are 'عضو' and 'عضو نیست'.
#[test]
fn element_of() -> Result<()> {
    let expr = r#"
        <math>
            <mi>x</mi>
            <mo>∈</mo>
            <mi>A</mi>
            <mo>,</mo>
            <mi>y</mi>
            <mo>∉</mo>
            <mi>B</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "ایکس عضو اِی بزرگ; ویرگول; وای عضو نیست بی بزرگ");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: |x| is 'قدر مطلق'.
#[test]
fn absolute_value() -> Result<()> {
    let expr = r#"
        <math>
            <mo>|</mo>
            <mi>x</mi>
            <mo>|</mo>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "قدر مطلق ایکس");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: '!' after a number is 'فاکتوریل' and '%' is 'درصد'.
#[test]
fn factorial_and_percent() -> Result<()> {
    let expr = r#"
        <math>
            <mn>5</mn>
            <mo>!</mo>
            <mo>+</mo>
            <mn>12</mn>
            <mo>%</mo>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "5 فاکتوریل, به اضافه, 12 درصد");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: 'fa' uses '.' as decimal separator (src/prefs.rs), so 2.5 stays one number.
#[test]
fn decimal_point() -> Result<()> {
    let expr = r#"
        <math>
            <mn>2.5</mn>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "2.5");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: ',' is a block separator for 'fa', so 1,000 is the number 1000.
#[test]
fn thousands_separator() -> Result<()> {
    let expr = r#"
        <math>
            <mn>1,000</mn>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "1000");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: End-to-end check combining fraction, ±, root and powers.
#[test]
fn quadratic_formula() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mrow>
                    <mo>-</mo>
                    <mi>b</mi>
                    <mo>±</mo>
                    <msqrt>
                        <msup>
                            <mi>b</mi>
                            <mn>2</mn>
                        </msup>
                        <mo>-</mo>
                        <mn>4</mn>
                        <mi>a</mi>
                        <mi>c</mi>
                    </msqrt>
                </mrow>
                <mrow>
                    <mn>2</mn>
                    <mi>a</mi>
                </mrow>
            </mfrac>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "کسر, منفی بی, به اضافه یا منها; جذر بی به توان دو, منها, 4 اِی سی, پایان جذر; بر, 2 اِی, پایان کسر");
}

#[test]
fn mmultiscripts_empty_slots() -> Result<()> {
    for (scripts, expected) in [
        ("<mn>1</mn><none/><mprescripts/><none/><mn>2</mn>", "ایکس پیش‌بالانویس 2, اندیس 1"),
        ("<none/><mn>2</mn><mprescripts/><mn>1</mn><none/>", "ایکس پیش‌اندیس 1, بالانویس 2"),
        ("<none/><none/><mprescripts/><none/><none/>", "ایکس"),
        (
            "<none/><none/><mn>1</mn><none/><mprescripts/><none/><none/><none/><mn>2</mn>",
            "ایکس پیش‌بالانویس 2, اندیس 1",
        ),
        (
            "<mn>1</mn><mn>2</mn><mprescripts/><mn>3</mn><mn>4</mn>",
            "ایکس پیش‌اندیس 3 و پیش‌بالانویس 4, اندیس 1 و بالانویس 2",
        ),
    ] {
        let expr = format!("<math><mmultiscripts><mi>x</mi>{scripts}</mmultiscripts></math>");
        for style in ["SimpleSpeak", "ClearSpeak"] {
            test("fa", style, &expr, expected)?;
        }
    }
    return Ok(());
}
