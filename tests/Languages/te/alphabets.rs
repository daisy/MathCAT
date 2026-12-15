//! Telugu (te): Latin, Greek and double-struck letters.
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed -- see tests/Languages/te.rs.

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
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "ఏ కామా, బీ కామా, సీ");
}

/// Purpose: A capital Latin letter is marked as capital.
#[test]
fn latin_capital() -> Result<()> {
    let expr = r#"
        <math>
            <mi>A</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "పెద్ద ఏ");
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
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "ఆల్ఫా కూడిక బీటా");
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
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "పెద్ద డెల్టా, ఎక్స్");
}

/// Purpose: The Greek letter theta.
#[test]
fn greek_theta() -> Result<()> {
    let expr = r#"
        <math>
            <mi>θ</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "థీటా");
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
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "2 పై ఆర్");
}

/// Purpose: The double-struck R is the set of real numbers.
#[test]
fn real_numbers() -> Result<()> {
    let expr = r#"
        <math>
            <mi>ℝ</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "వాస్తవ సంఖ్యలు");
}

/// Purpose: The double-struck N is the set of natural numbers.
#[test]
fn natural_numbers() -> Result<()> {
    let expr = r#"
        <math>
            <mi>ℕ</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "సహజ సంఖ్యలు");
}
