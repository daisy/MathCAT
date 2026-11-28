//! Persian (fa): SimpleSpeak large operators and limits.
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: A limit uses 'حد وقتی' and the arrow becomes 'میل می‌کند به'.
#[test]
fn limit() -> Result<()> {
    let expr = r#"
        <math>
            <munder>
                <mo>lim</mo>
                <mrow>
                    <mi>x</mi>
                    <mo>→</mo>
                    <mn>0</mn>
                </mrow>
            </munder>
            <mi>f</mi>
            <mo>&#x2061;</mo>
            <mo>(</mo>
            <mi>x</mi>
            <mo>)</mo>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "حد وقتی ایکس میل می‌کند به 0; اف ایکس");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: A definite integral reads 'انتگرال از ... تا ...'.
#[test]
fn definite_integral() -> Result<()> {
    let expr = r#"
        <math>
            <msubsup>
                <mo>∫</mo>
                <mn>0</mn>
                <mn>1</mn>
            </msubsup>
            <msup>
                <mi>x</mi>
                <mn>2</mn>
            </msup>
            <mi>d</mi>
            <mi>x</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "انتگرال از 0, تا 1; ایکس به توان دو, دی ایکس");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: A sum reads 'مجموع از ... تا ...'.
#[test]
fn summation() -> Result<()> {
    let expr = r#"
        <math>
            <munderover>
                <mo>∑</mo>
                <mrow>
                    <mi>i</mi>
                    <mo>=</mo>
                    <mn>1</mn>
                </mrow>
                <mi>n</mi>
            </munderover>
            <msub>
                <mi>a</mi>
                <mi>i</mi>
            </msub>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "مجموع از آی مساوی 1, تا اِن; اِی اندیس آی");
}
