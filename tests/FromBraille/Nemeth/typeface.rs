//! FromBraille: Nemeth typeform indicators (bold, script, sans-serif, double-struck, italic)
//! on Latin letters, Greek letters, and digits.
//!
//! input only: most of this braille is not in a MathML→braille test. The MathML is from the rules of the code.
#![allow(non_snake_case)]

use crate::common::*;
use anyhow::Result;

#[test]
fn bold_a_issue_1208() -> Result<()> {
    // ⠸⠰⠁ is a bold a, not ª (U+00AA), which has the same cells in unicode-full.yaml.
    // Reading it as ª also crashed in canonicalize.
    let expr = "<math><mi>𝒂</mi></math>";
    test_from_braille("Nemeth", expr, "⠸⠰⠁")?;
    Ok(())
}

#[test]
fn bold_a_after_letter_issue_1208() -> Result<()> {
    // The bold a stays a bold a after another letter.
    let expr = "<math><mrow><mi>x</mi><mo>&#x2062;</mo><mi>𝒂</mi></mrow></math>";
    test_from_braille("Nemeth", expr, "⠭⠸⠰⠁")?;
    Ok(())
}

#[test]
fn bold_a_before_letter_issue_1208() -> Result<()> {
    // With a letter after it, the bold a was dropped from the result.
    let expr = "<math><mrow><mi>𝒂</mi><mo>&#x2062;</mo><mi>b</mi></mrow></math>";
    test_from_braille("Nemeth", expr, "⠸⠰⠁⠃")?;
    Ok(())
}

#[test]
fn bold_equals_sign_between_blanks() -> Result<()> {
    // Dots 456 before ⠨⠅ is the bold equals sign (Nemeth Rule 7.5). It has the cells of a bold kappa,
    // so a blank on each side decides, as it does for the plain ⠨⠅.
    let expr = "<math><mrow><mi>x</mi><mo mathvariant='bold'>=</mo><mi>y</mi></mrow></math>";
    test_from_braille("Nemeth", expr, "⠭⠀⠸⠨⠅⠀⠽")?;
    Ok(())
}

#[test]
fn fraktur_l_after_relation() -> Result<()> {
    // After a relation and a blank, ⠸⠇ is the fraktur l, not ≡: no blank separates two relations in a row.
    let expr = "<math><mrow><mi>x</mi><mo>=</mo><mi>𝔩</mi></mrow></math>";
    test_from_braille("Nemeth", expr, "⠭⠀⠨⠅⠀⠸⠇")?;
    Ok(())
}

#[test]
fn kappa_between_relations() -> Result<()> {
    // The second ⠨⠅ has a blank on each side, but it follows a relation, so it is the letter.
    let expr = "<math><mrow><mi>x</mi><mo>&lt;</mo><mi>κ</mi><mo>=</mo><mi>y</mi></mrow></math>";
    test_from_braille("Nemeth", expr, "⠭⠀⠐⠅⠀⠨⠅⠀⠨⠅⠀⠽")?;
    Ok(())
}

#[test]
fn bold_greek_alpha() -> Result<()> {
    // Bold Greek: the boldface indicator, then the Greek letter.
    let expr = "<math><mi>𝜶</mi></math>";
    test_from_braille("Nemeth", expr, "⠸⠨⠁")?;
    Ok(())
}

#[test]
fn bold_greek_capital_omega() -> Result<()> {
    // Bold capital Greek letter.
    let expr = "<math><mi>𝜴</mi></math>";
    test_from_braille("Nemeth", expr, "⠸⠨⠠⠺")?;
    Ok(())
}

#[test]
fn sans_serif_bold_greek_alpha() -> Result<()> {
    // Sans-serif bold Greek has Unicode letters.
    let expr = "<math><mi>𝞪</mi></math>";
    test_from_braille("Nemeth", expr, "⠠⠨⠸⠨⠁")?;
    Ok(())
}

#[test]
fn script_greek_alpha_after_letter() -> Result<()> {
    // Script Greek has no Unicode letters, so it is a mathvariant. After a letter,
    // ⠈ is not a grave accent.
    let expr = "<math><mrow><mi>x</mi><mo>&#x2062;</mo><mi mathvariant='script'>α</mi></mrow></math>";
    test_from_braille("Nemeth", expr, "⠭⠈⠨⠁")?;
    Ok(())
}

#[test]
fn sans_serif_greek_alpha() -> Result<()> {
    // Sans-serif (not bold) Greek has no Unicode letters, so it is a mathvariant.
    let expr = "<math><mi mathvariant='sans-serif'>α</mi></math>";
    test_from_braille("Nemeth", expr, "⠠⠨⠨⠁")?;
    Ok(())
}

#[test]
fn double_struck_greek_alpha() -> Result<()> {
    // Double-struck α has no Unicode letter, so it is a mathvariant.
    let expr = "<math><mi mathvariant='double-struck'>α</mi></math>";
    test_from_braille("Nemeth", expr, "⠠⠸⠨⠁")?;
    Ok(())
}

#[test]
fn double_struck_greek_gamma() -> Result<()> {
    // Double-struck γ is a Unicode letter (U+213D).
    let expr = "<math><mi>ℽ</mi></math>";
    test_from_braille("Nemeth", expr, "⠠⠸⠨⠛")?;
    Ok(())
}

#[test]
fn fraktur_l() -> Result<()> {
    // ⠸⠇ without blanks around it is the German (fraktur) l, not ≡.
    let expr = "<math><mrow><mi>x</mi><mo>&#x2062;</mo><mi>𝔩</mi></mrow></math>";
    test_from_braille("Nemeth", expr, "⠭⠸⠇")?;
    Ok(())
}

#[test]
fn identical_to() -> Result<()> {
    // ⠸⠇ with blanks around it is ≡.
    let expr = "<math><mrow><mi>x</mi><mo>≡</mo><mi>y</mi></mrow></math>";
    test_from_braille("Nemeth", expr, "⠭⠀⠸⠇⠀⠽")?;
    Ok(())
}

#[test]
fn italic_digit() -> Result<()> {
    // ⠨⠼ before a digit is italic, not `#`.
    let expr = "<math><mn mathvariant='italic'>7</mn></math>";
    test_from_braille("Nemeth", expr, "⠨⠼⠶")?;
    Ok(())
}

#[test]
fn bold_nabla() -> Result<()> {
    // ⠸⠨⠫ is a bold nabla; ▼ has the same cells.
    let expr = "<math><mi>𝛁</mi></math>";
    test_from_braille("Nemeth", expr, "⠸⠨⠫")?;
    Ok(())
}

#[test]
fn russian_ell() -> Result<()> {
    // Nemeth Example 6-4: л.
    let expr = "<math><mi>л</mi></math>";
    test_from_braille("Nemeth", expr, "⠈⠈⠇")?;
    Ok(())
}

#[test]
fn russian_capital_ell() -> Result<()> {
    // Nemeth Example 6-4: Л.
    let expr = "<math><mi>Л</mi></math>";
    test_from_braille("Nemeth", expr, "⠈⠈⠠⠇")?;
    Ok(())
}

#[test]
fn russian_sha_shcha() -> Result<()> {
    // ш and щ had no reverse entries.
    let expr = "<math><mrow><mi>ш</mi><mo>+</mo><mi>щ</mi></mrow></math>";
    test_from_braille("Nemeth", expr, "⠈⠈⠱⠬⠈⠈⠭")?;
    Ok(())
}

#[test]
fn bold_script_digit() -> Result<()> {
    // Bold, then script, then the numeric indicator.
    let expr = "<math><mn mathvariant='bold-script'>7</mn></math>";
    test_from_braille("Nemeth", expr, "⠸⠈⠼⠶")?;
    Ok(())
}

#[test]
fn bold_plus() -> Result<()> {
    // Nemeth 20-2: boldface plus.
    let expr = "<math><mrow><mi>a</mi><mo mathvariant='bold'>+</mo><mi>b</mi></mrow></math>";
    test_from_braille("Nemeth", expr, "⠁⠸⠬⠃")?;
    Ok(())
}

#[test]
fn bold_minus() -> Result<()> {
    // Nemeth 20-1: boldface minus.
    let expr = "<math><mrow><mi>a</mi><mo mathvariant='bold'>-</mo><mi>b</mi></mrow></math>";
    test_from_braille("Nemeth", expr, "⠁⠸⠤⠃")?;
    Ok(())
}

#[test]
fn bold_minus_before_number() -> Result<()> {
    // The numeric indicator follows a minus that is first, also when it is boldface.
    let expr = "<math><mrow><mo mathvariant='bold'>-</mo><mn>2</mn></mrow></math>";
    test_from_braille("Nemeth", expr, "⠸⠤⠼⠆")?;
    Ok(())
}

#[test]
fn bold_plus_then_bold_minus() -> Result<()> {
    // Nemeth 20-2: boldface plus followed by boldface minus. The multipurpose indicator is before dots 456.
    let expr = "<math><mrow><mi>a</mi><mo mathvariant='bold'>+</mo><mrow><mo mathvariant='bold'>-</mo><mi>b</mi></mrow></mrow></math>";
    test_from_braille("Nemeth", expr, "⠁⠸⠬⠐⠸⠤⠃")?;
    Ok(())
}

#[test]
fn bold_brackets_19_21() -> Result<()> {
    // Nemeth Example 19-21: boldface brackets.
    let expr = "<math><mrow><mo mathvariant='bold'>[</mo><mi>x</mi><mo mathvariant='bold'>]</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠸⠈⠷⠭⠸⠈⠾")?;
    Ok(())
}

#[test]
fn bold_bars() -> Result<()> {
    // Nemeth 19-1: boldface single vertical bars.
    let expr = "<math><mrow><mo mathvariant='bold'>|</mo><mi>x</mi><mo mathvariant='bold'>|</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠸⠳⠭⠸⠳")?;
    Ok(())
}

#[test]
fn bold_double_bars_19_25() -> Result<()> {
    // Nemeth Example 19-25: boldface double vertical bars. Each bar has dots 456.
    let expr = "<math><mrow><mo mathvariant='bold'>‖</mo><mi>f</mi><mo mathvariant='bold'>‖</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠸⠳⠸⠳⠋⠸⠳⠸⠳")?;
    Ok(())
}

#[test]
fn bold_right_arrow() -> Result<()> {
    // Nemeth 22.1 and 22.3: a boldface right arrow has dots 456 before the shaft, and is not contracted.
    let expr = "<math><mrow><mi>a</mi><mo mathvariant='bold'>→</mo><mi>b</mi></mrow></math>";
    test_from_braille("Nemeth", expr, "⠁⠀⠫⠸⠒⠒⠕⠀⠃")?;
    Ok(())
}

#[test]
fn bold_vertical_arrow_22_1() -> Result<()> {
    // Nemeth Example 22-1: the direction comes before the arrow type. It is spaced as a comparison sign.
    let expr = "<math><mrow><mi>a</mi><mo mathvariant='bold'>↕</mo><mi>b</mi></mrow></math>";
    test_from_braille("Nemeth", expr, "⠁⠀⠫⠣⠸⠪⠒⠒⠕⠀⠃")?;
    Ok(())
}
