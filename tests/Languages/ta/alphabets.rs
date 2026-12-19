//! Tamil (ta): Latin, Greek and double-struck letters.
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

/// Purpose: Latin letters are said by their native-script names.
#[test]
fn latin_lowercase() -> Result<()> {
    let expr = r#"
        <math>
            <mi>a</mi>
            <mo>,</mo>
            <mi>b</mi>
            <mo>,</mo>
            <mi>c</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "ஏ காற்புள்ளி; பீ காற்புள்ளி; சீ");
}

/// Purpose: A capital Latin letter is marked as capital.
#[test]
fn latin_capital() -> Result<()> {
    let expr = r#"
        <math>
            <mi>A</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "பெரிய ஏ");
}

/// Purpose: Greek letters alpha and beta.
#[test]
fn greek_lowercase() -> Result<()> {
    let expr = r#"
        <math>
            <mi>α</mi>
            <mo>+</mo>
            <mi>β</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "ஆல்ஃபா, கூட்டல், பீட்டா");
}

/// Purpose: A capital Greek letter (Delta) is marked as capital.
#[test]
fn greek_capital() -> Result<()> {
    let expr = r#"
        <math>
            <mi>Δ</mi>
            <mi>x</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "பெரிய டெல்டா, எக்ஸ்");
}

/// Purpose: The Greek letter theta.
#[test]
fn greek_theta() -> Result<()> {
    let expr = r#"
        <math>
            <mi>θ</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "தீட்டா");
}

/// Purpose: The Greek letter pi times r.
#[test]
fn greek_pi() -> Result<()> {
    let expr = r#"
        <math>
            <mn>2</mn>
            <mo>&#x2062;</mo>
            <mi>π</mi>
            <mo>&#x2062;</mo>
            <mi>r</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "2 பை ஆர்");
}

/// Purpose: The double-struck R is the set of real numbers.
#[test]
fn real_numbers() -> Result<()> {
    let expr = r#"
        <math>
            <mi>ℝ</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "மெய்யெண்கள்");
}

/// Purpose: The double-struck N is the set of natural numbers.
#[test]
fn natural_numbers() -> Result<()> {
    let expr = r#"
        <math>
            <mi>ℕ</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
    return test("ta", "SimpleSpeak", expr, "இயல் எண்கள்");
}
