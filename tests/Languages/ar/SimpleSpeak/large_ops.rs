//! Arabic (ar): SimpleSpeak large operators and limits.
//! AI-generated (Claude) for the initial Arabic seed -- see tests/Languages/ar.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A limit is 'النهاية عندما إكس يقترب من 0'.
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
    return test("ar", "SimpleSpeak", expr, "النهاية عندما إكس يقترب من 0; إف إكس");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A definite integral is 'التكامل من … إلى …'.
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
    return test("ar", "SimpleSpeak", expr, "التكامل من 0, إلى 1; إكس تربيع دي إكس");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A sum is 'المجموع من … إلى …'.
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
    return test("ar", "SimpleSpeak", expr, "المجموع من آي يساوي 1, إلى إن; إيه دليل آي");
}
