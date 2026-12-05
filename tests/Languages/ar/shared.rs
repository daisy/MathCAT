//! Arabic (ar): General notation: arithmetic operators, relations, numbers and decimal/block separators.
//! AI-generated (Claude) for the initial Arabic seed -- see tests/Languages/ar.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: Latin letters use Arabic-script names (x is 'إكس'); '+' is 'زائد' and '=' is 'يساوي'.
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
    return test("ar", "SimpleSpeak", expr, "إكس زائد واي, يساوي 2");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: '-' is 'ناقص' and an explicit '×' is 'ضرب'.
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
    return test("ar", "SimpleSpeak", expr, "إيه ناقص بي ضرب سي");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: '≤' and '<' drop the English copula 'is': 'أصغر من أو يساوي', 'أصغر من'.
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
    return test("ar", "SimpleSpeak", expr, "إيه أصغر من أو يساوي; بي أصغر من سي");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: '≠' is 'لا يساوي'.
#[test]
fn not_equal() -> Result<()> {
    let expr = r#"
        <math>
            <mi>a</mi>
            <mo>≠</mo>
            <mi>b</mi>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "إيه لا يساوي بي");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: '∈' and '∉' are 'ينتمي إلى' and 'لا ينتمي إلى'; a capital letter is followed by 'كبير'.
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
    return test("ar", "SimpleSpeak", expr, "إكس ينتمي إلى, إيه كبير; فاصلة; واي لا ينتمي إلى, بي كبير");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: |x| is 'القيمة المطلقة'.
#[test]
fn absolute_value() -> Result<()> {
    let expr = r#"
        <math>
            <mo>|</mo>
            <mi>x</mi>
            <mo>|</mo>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "القيمة المطلقة إكس");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: '!' after a number is 'مضروب' and '%' is 'بالمئة'.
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
    return test("ar", "SimpleSpeak", expr, "5 مضروب زائد 12 بالمئة");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A decimal number in an mn is spoken as written, with digits.
#[test]
fn decimal_point() -> Result<()> {
    let expr = r#"
        <math>
            <mn>2.5</mn>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "2.5");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A thousands separator ',' is dropped, so 1,000 is spoken as 1000.
#[test]
fn thousands_separator() -> Result<()> {
    let expr = r#"
        <math>
            <mn>1,000</mn>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "1000");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A full expression: the quadratic formula with 'سالب', 'زائد أو ناقص', a square root and its end words.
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
    return test("ar", "SimpleSpeak", expr, "كسر, سالب بي, زائد أو ناقص; الجذر التربيعي بي تربيع ناقص, 4 إيه سي, نهاية الجذر; على, 2 إيه, نهاية الكسر");
}
