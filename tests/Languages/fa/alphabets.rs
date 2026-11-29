//! Persian (fa): Letter names: Latin and Greek letters, capitals, and styled (bold) letters.
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: Persian adjectives follow the noun, so 'بزرگ' (capital) comes after the letter.
#[test]
fn capital_letter_word_after() -> Result<()> {
    let expr = r#"
        <math>
            <mi>A</mi>
            <mo>+</mo>
            <mi>B</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "اِی بزرگ به علاوه بی بزرگ");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: Greek letters have Persian names.
#[test]
fn greek_letters() -> Result<()> {
    let expr = r#"
        <math>
            <mi>α</mi>
            <mo>+</mo>
            <mi>β</mi>
            <mo>=</mo>
            <mi>π</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "آلفا به علاوه بتا; مساوی پی");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: Greek capitals also say 'بزرگ' after the letter name.
#[test]
fn greek_capital() -> Result<()> {
    let expr = r#"
        <math>
            <mi>Ω</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "امگا بزرگ");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: Styled letters say the style word and then the Persian letter name.
#[test]
fn bold_letter() -> Result<()> {
    let expr = r#"
        <math>
            <mi>𝐯</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "پررنگ وی");
}
