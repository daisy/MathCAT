//! Telugu (te): Latin, Greek and double-struck letters.
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed -- see tests/Languages/te.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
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
    return test("te", "SimpleSpeak", expr, "ఏ కామా, బీ కామా, సీ");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
/// Purpose: A capital Latin letter is marked as capital.
#[test]
fn latin_capital() -> Result<()> {
    let expr = r#"
        <math>
            <mi>A</mi>
        </math>
    "#;
    return test("te", "SimpleSpeak", expr, "పెద్ద ఏ");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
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
    return test("te", "SimpleSpeak", expr, "ఆల్ఫా కూడిక బీటా");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
/// Purpose: A capital Greek letter (Delta) is marked as capital.
#[test]
fn greek_capital() -> Result<()> {
    let expr = r#"
        <math>
            <mi>Δ</mi>
            <mi>x</mi>
        </math>
    "#;
    return test("te", "SimpleSpeak", expr, "పెద్ద డెల్టా, ఎక్స్");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
/// Purpose: The Greek letter theta.
#[test]
fn greek_theta() -> Result<()> {
    let expr = r#"
        <math>
            <mi>θ</mi>
        </math>
    "#;
    return test("te", "SimpleSpeak", expr, "థీటా");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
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
    return test("te", "SimpleSpeak", expr, "2 పై ఆర్");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
/// Purpose: The double-struck R is the set of real numbers.
#[test]
fn real_numbers() -> Result<()> {
    let expr = r#"
        <math>
            <mi>ℝ</mi>
        </math>
    "#;
    return test("te", "SimpleSpeak", expr, "వాస్తవ సంఖ్యలు");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
/// Purpose: The double-struck N is the set of natural numbers.
#[test]
fn natural_numbers() -> Result<()> {
    let expr = r#"
        <math>
            <mi>ℕ</mi>
        </math>
    "#;
    return test("te", "SimpleSpeak", expr, "సహజ సంఖ్యలు");
}
