//! Arabic (ar): SimpleSpeak subscripts.
//! AI-generated (Claude) for the initial Arabic seed -- see tests/Languages/ar.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A subscript is 'دليل' (index): 'إكس دليل آي'.
#[test]
fn simple_subscript() -> Result<()> {
    let expr = r#"
        <math>
            <msub>
                <mi>x</mi>
                <mi>i</mi>
            </msub>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "إكس دليل آي");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A longer subscript is closed with 'نهاية الدليل'.
#[test]
fn complex_subscript() -> Result<()> {
    let expr = r#"
        <math>
            <msub>
                <mi>x</mi>
                <mrow>
                    <mi>i</mi>
                    <mo>+</mo>
                    <mn>1</mn>
                </mrow>
            </msub>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "إكس دليل آي زائد 1 نهاية الدليل");
}
