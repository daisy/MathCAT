//! Persian (fa): SimpleSpeak functions (trig, logs, function application).
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: Function application adds no 'of' (ezafe is unwritten): 'سینوس ایکس'.
#[test]
fn sine() -> Result<()> {
    let expr = r#"
        <math>
            <mi>sin</mi>
            <mo>&#x2061;</mo>
            <mi>x</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "سینوس ایکس");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: A squared trig function: name, then 'به توان دو', then the argument.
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
    return test("fa", "SimpleSpeak", expr, "کسینوس به توان دو, ایکس");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: tan^4 x: function name first, then a cardinal exponent, then the argument.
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
    return test("fa", "SimpleSpeak", expr, "تانژانْت به توان 4; ایکس");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: ln is spoken with Persian letter names.
#[test]
fn natural_log() -> Result<()> {
    let expr = r#"
        <math>
            <mi>ln</mi>
            <mo>&#x2061;</mo>
            <mi>x</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "لگاریتم طبیعی, ایکس");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: log_2 x is 'لگاریتم در مبنای 2'.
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
    return test("fa", "SimpleSpeak", expr, "لگاریتم در مبنای 2; ایکس");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: f(x) is read without English 'of'.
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
    return test("fa", "SimpleSpeak", expr, "اف ایکس");
}

#[test]
fn terse_gcd_and_lcm() -> Result<()> {
    for (name, expected) in [("gcd", "بِ میم میم ایکس"), ("lcm", "کِ میم میم ایکس")] {
        let expr = format!("<math><mi>{name}</mi><mo>&#x2061;</mo><mi>x</mi></math>");
        test_prefs("fa", "SimpleSpeak", vec![("Verbosity", "Terse")], &expr, expected)?;
    }
    return Ok(());
}
