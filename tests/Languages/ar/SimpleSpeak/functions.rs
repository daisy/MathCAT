//! Arabic (ar): SimpleSpeak functions (trig, logs, function application).
//! AI-generated (Claude) for the initial Arabic seed -- see tests/Languages/ar.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: Function application has no word in Arabic (idafa): 'جيب إكس'.
#[test]
fn sine() -> Result<()> {
    let expr = r#"
        <math>
            <mi>sin</mi>
            <mo>&#x2061;</mo>
            <mi>x</mi>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "جيب إكس");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A squared trig function puts 'تربيع' after the function name: 'جيب التمام تربيع'.
#[test]
fn cosine_squared() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>cos</mi>
                <mn>2</mn>
            </msup>
            <mo>&#x2061;</mo>
            <mi>x</mi>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "جيب التمام تربيع, إكس");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: Other powers of a function are the function, 'أس' and the number: 'ظل أس 4' (English says 'the fourth power of').
#[test]
fn function_power_word_order() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>tan</mi>
                <mn>4</mn>
            </msup>
            <mo>&#x2061;</mo>
            <mi>x</mi>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "ظل أس 4, إكس");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: ln is 'اللوغاريتم الطبيعي'.
#[test]
fn natural_log() -> Result<()> {
    let expr = r#"
        <math>
            <mi>ln</mi>
            <mo>&#x2061;</mo>
            <mi>x</mi>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "اللوغاريتم الطبيعي, إكس");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A log base is 'للأساس': 'اللوغاريتم للأساس 2'.
#[test]
fn log_with_base() -> Result<()> {
    let expr = r#"
        <math>
            <msub>
                <mi>log</mi>
                <mn>2</mn>
            </msub>
            <mo>&#x2061;</mo>
            <mi>x</mi>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "اللوغاريتم للأساس 2; إكس");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: f(x) is spoken with no word between the function and its argument.
#[test]
fn function_notation() -> Result<()> {
    let expr = r#"
        <math>
            <mi>f</mi>
            <mo>&#x2061;</mo>
            <mo>(</mo>
            <mi>x</mi>
            <mo>)</mo>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "إف إكس");
}
