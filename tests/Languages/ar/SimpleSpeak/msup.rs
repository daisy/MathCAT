//! Arabic (ar): SimpleSpeak powers.
//! AI-generated (Claude) for the initial Arabic seed -- see tests/Languages/ar.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A power of 2 is 'تربيع'.
#[test]
fn squared() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>x</mi>
                <mn>2</mn>
            </msup>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "إكس تربيع");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: Other integer powers use 'أس' and the cardinal number: 'إكس أس 5'.
#[test]
fn integer_power_is_cardinal() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>x</mi>
                <mn>5</mn>
            </msup>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "إكس أس 5");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A letter exponent is also 'أس': 'إكس أس إن'.
#[test]
fn variable_power() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>x</mi>
                <mi>n</mi>
            </msup>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "إكس أس إن");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A longer exponent is closed with 'نهاية الأس'.
#[test]
fn complex_exponent() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>e</mi>
                <mrow>
                    <mi>x</mi>
                    <mo>+</mo>
                    <mn>1</mn>
                </mrow>
            </msup>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "إي أس إكس زائد 1 نهاية الأس");
}
