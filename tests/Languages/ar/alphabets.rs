//! Arabic (ar): Letter names: Latin and Greek letters, capitals, and styled (bold) letters.
//! AI-generated (Claude) for the initial Arabic seed -- see tests/Languages/ar.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: The word for capital, 'كبير', comes after the letter, as an Arabic adjective does.
#[test]
fn capital_letter_word_after() -> Result<()> {
    let expr = r#"
        <math>
            <mi>A</mi>
            <mo>+</mo>
            <mi>B</mi>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "إيه كبير زائد بي كبير");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: Greek letters have Arabic-script names: 'ألفا', 'بيتا', 'باي'.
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
    return test("ar", "SimpleSpeak", expr, "ألفا زائد بيتا, يساوي باي");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A capital Greek letter is also followed by 'كبير'.
#[test]
fn greek_capital() -> Result<()> {
    let expr = r#"
        <math>
            <mi>Ω</mi>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "أوميغا كبير");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A bold letter is the letter, then 'عريض' (bold); v is 'ڤي' so it is not confused with b.
#[test]
fn bold_letter() -> Result<()> {
    let expr = r#"
        <math>
            <mi>𝐯</mi>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "ڤي عريض");
}
