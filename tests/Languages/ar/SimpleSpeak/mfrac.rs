//! Arabic (ar): SimpleSpeak fractions.
//! AI-generated (Claude) for the initial Arabic seed -- see tests/Languages/ar.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: Numerator 3 or more: the number and the plural fraction word, '3 أرباع'.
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
    return test("ar", "SimpleSpeak", expr, "3 أرباع");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A mixed number joins the parts with 'و'; numerator 1 is just the fraction word: '2 و ثلث'.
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
    return test("ar", "SimpleSpeak", expr, "2 و ثلث");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A fraction of two single letters is 'على' (over): 'إكس على واي'.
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
    return test("ar", "SimpleSpeak", expr, "إكس على واي");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A fraction with longer parts is 'كسر, … على, … نهاية الكسر'.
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
    return test("ar", "SimpleSpeak", expr, "كسر, إيه زائد بي, على, سي ناقص 1, نهاية الكسر");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: Numerator 2 uses the dual fraction word with no number: 2/3 is 'ثلثان' (from FractionDuals in definitions.yaml).
#[test]
fn dual_fraction() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mn>2</mn>
                <mn>3</mn>
            </mfrac>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "ثلثان");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: Numerator 1 is just the singular fraction word: 1/2 is 'نصف'.
#[test]
fn unit_fraction() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mn>1</mn>
                <mn>2</mn>
            </mfrac>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "نصف");
}
