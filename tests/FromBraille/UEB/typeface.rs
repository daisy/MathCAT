//! FromBraille: UEB typeform indicators (RUEB 9, GTM 1.5, 2.7 and 11.6) on letters and digits.
//!
//! input only: most of this braille is not in a MathML→braille test. The MathML is from the rules of the code.
#![allow(non_snake_case)]

use crate::common::*;
use anyhow::Result;

#[test]
fn bold_letter() -> Result<()> {
    // ⠘⠆ before a letter is bold. A one-letter variable is italic in print, so it is bold italic.
    let expr = "<math><mi>𝒗</mi></math>";
    test_from_braille("UEB", expr, "⠘⠆⠰⠧")?;
    return Ok(());
}

#[test]
fn bold_capital_letter() -> Result<()> {
    // Bold, grade 1 and capital indicators on one letter.
    let expr = "<math><mi>𝑽</mi></math>";
    test_from_braille("UEB", expr, "⠘⠆⠰⠠⠧")?;
    return Ok(());
}

#[test]
fn bold_symbol_only_next_letter() -> Result<()> {
    // RUEB 9.1.3: ⠘⠆ is only for the next letter: the P and the d are not bold.
    let expr = "<math><mi>𝒗</mi><mo>(</mo><mi>P</mi><mo>)</mo><mo>.</mo><mi>d</mi><mi>𝒔</mi></math>";
    test_from_braille("UEB", expr, "⠘⠆⠧⠐⠣⠠⠏⠐⠜⠲⠙⠘⠆⠎")?;
    return Ok(());
}

#[test]
fn bold_symbol_not_on_subscript() -> Result<()> {
    // ⠘⠆ is used up by the e, so the subscript is not bold.
    let expr = "<math><msub><mi>𝒆</mi><mn>1</mn></msub></math>";
    test_from_braille("UEB", expr, "⠘⠆⠑⠰⠢⠼⠁")?;
    return Ok(());
}

#[test]
fn bold_word() -> Result<()> {
    // ⠘⠂ is bold up to the next space.
    let expr = "<math><mi>𝑨</mi><mi>𝒙</mi><mo>=</mo><mi>b</mi></math>";
    test_from_braille("UEB", expr, "⠘⠂⠠⠁⠭⠀⠐⠶⠀⠰⠃")?;
    return Ok(());
}

#[test]
fn bold_word_terminator() -> Result<()> {
    // ⠘⠄ ends the bold word and also the capitalized word (RUEB 8.4.2).
    let expr = "<math><mi>𝑨</mi><mi>𝑩</mi><mi>c</mi></math>";
    test_from_braille("UEB", expr, "⠘⠂⠠⠠⠁⠃⠘⠄⠉")?;
    return Ok(());
}

#[test]
fn bold_passage() -> Result<()> {
    // ⠘⠶ is bold across spaces, up to ⠘⠄.
    let expr = "<math><mi>𝑨</mi><mo>=</mo><mi>𝑩</mi><mo>=</mo><mi>c</mi></math>";
    test_from_braille("UEB", expr, "⠘⠶⠠⠁⠀⠐⠶⠀⠠⠃⠘⠄⠀⠐⠶⠀⠰⠉")?;
    return Ok(());
}

#[test]
fn bold_greek() -> Result<()> {
    // Bold Greek letter.
    let expr = "<math><mi>𝜶</mi></math>";
    test_from_braille("UEB", expr, "⠘⠆⠨⠁")?;
    return Ok(());
}

#[test]
fn bold_capital_greek() -> Result<()> {
    // Bold capital Greek letter.
    let expr = "<math><mi>𝜴</mi></math>";
    test_from_braille("UEB", expr, "⠘⠆⠠⠨⠺")?;
    return Ok(());
}

#[test]
fn bold_nabla() -> Result<()> {
    // Bold ∇ (⠘⠙).
    let expr = "<math><mi>𝛁</mi></math>";
    test_from_braille("UEB", expr, "⠘⠆⠘⠙")?;
    return Ok(());
}

#[test]
fn script_letters() -> Result<()> {
    // ⠈⠆ is script for letters that do not name a set of numbers.
    let expr = "<math><mi>ℒ</mi><mo>+</mo><mi>𝒶</mi></math>";
    test_from_braille("UEB", expr, "⠈⠆⠠⠇⠐⠖⠈⠆⠁")?;
    return Ok(());
}

#[test]
fn bold_script_letter() -> Result<()> {
    // Bold and script indicators on one letter.
    let expr = "<math><mi>𝓐</mi></math>";
    test_from_braille("UEB", expr, "⠘⠆⠈⠆⠠⠁")?;
    return Ok(());
}

#[test]
fn set_of_integers() -> Result<()> {
    // ⠈⠆⠠⠵ is the set of integers.
    let expr = "<math><mi>x</mi><mo>∈</mo><mi>ℤ</mi></math>";
    test_from_braille("UEB", expr, "⠰⠭⠀⠘⠑⠀⠈⠆⠰⠠⠵")?;
    return Ok(());
}

#[test]
fn script_greek() -> Result<()> {
    // Unicode has no script Greek letters, so the letter has a mathvariant.
    let expr = "<math><mi mathvariant='script'>α</mi></math>";
    test_from_braille("UEB", expr, "⠈⠆⠨⠁")?;
    return Ok(());
}

#[test]
fn sans_serif_letter() -> Result<()> {
    // ⠈⠼ is the default prefix for sans-serif.
    let expr = "<math><mi>𝗑</mi></math>";
    test_from_braille("UEB", expr, "⠈⠼⠆⠰⠭")?;
    return Ok(());
}

#[test]
fn italic_number() -> Result<()> {
    // ⠨⠂ before a number is italic, which needs a mathvariant.
    let expr = "<math><mn mathvariant='italic'>12.5</mn></math>";
    test_from_braille("UEB", expr, "⠨⠂⠼⠁⠃⠲⠑")?;
    return Ok(());
}

#[test]
fn bold_decimal_number() -> Result<()> {
    // The mathvariant covers the decimal point too.
    let expr = "<math><mn mathvariant='bold'>12.5</mn></math>";
    test_from_braille("UEB", expr, "⠘⠂⠼⠁⠃⠲⠑")?;
    return Ok(());
}

#[test]
fn last_digit_bold() -> Result<()> {
    // RUEB 9.2.1: 5𝟔, only the last digit is bold.
    let expr = "<math><mn>5𝟔</mn></math>";
    test_from_braille("UEB", expr, "⠼⠑⠘⠆⠼⠋")?;
    return Ok(());
}

#[test]
fn underlined_digits_are_plain() -> Result<()> {
    // GTM 2.7: 678 is underlined in the first, 6 in the second. MathML has no underlined
    // digits, so each is the plain number 67845 and not two numbers.
    let expr = "<math><mn>67845</mn></math>";
    test_from_braille("UEB", expr, "⠸⠂⠼⠋⠛⠓⠸⠄⠼⠙⠑")?;
    test_from_braille("UEB", expr, "⠸⠆⠼⠋⠛⠓⠙⠑")?;
    test_from_braille("UEB", expr, "⠼⠋⠛⠸⠆⠼⠓⠙⠑")?;
    return Ok(());
}

#[test]
fn fraktur_with_its_own_prefix() -> Result<()> {
    // When the preferences give fraktur its own prefix, it is not confused with script.
    let prefs = vec![("UEB_Fraktur", "⠘⠼")];
    test_from_braille_prefs("UEB", prefs.clone(), "<math><mi>ℜ</mi></math>", "⠘⠼⠆⠰⠠⠗")?;
    test_from_braille_prefs("UEB", prefs, "<math><mi>ℒ</mi></math>", "⠈⠆⠰⠠⠇")?;
    return Ok(());
}
