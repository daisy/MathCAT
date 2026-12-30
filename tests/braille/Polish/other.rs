// Tests for Polish braille that don't come from the examples in the spec (those are in spec.rs).
// Page numbers are the ones printed in the spec.
use crate::common::*;
use anyhow::Result;

/// Each typeface has a sign that goes before the sign for the alphabet (p. 6). "F" is handwritten.
#[test]
fn typefaces_p6() -> Result<()> {
    // The spec also has an italic "M" (⠸⠨⠍). Italic isn't marked in MathCAT because variables are normally italic.
    let expr = r#"<math><mi mathvariant="bold">P</mi></math>"#;
    test_braille("Polish", expr, "⠨⠨⠏")?;
    let expr = r#"<math><mi mathvariant="bold">Σ</mi></math>"#;
    test_braille("Polish", expr, "⠨⠸⠎")?;
    let expr = r#"<math><mi mathvariant="script">F</mi></math>"#;
    test_braille("Polish", expr, "⠘⠨⠋")?;
    return Ok(());
}

/// The signs for the typeface and the alphabet hold until there is a different one (p. 8, rule 4).
#[test]
fn bold_letters_p8() -> Result<()> {
    let expr = r#"<math><mi>𝐚</mi><mi>𝐛</mi><mi>𝐜</mi><mi>𝐝</mi></math>"#;
    test_braille("Polish", expr, "⠨⠠⠁⠃⠉⠙")?;
    return Ok(());
}

/// A letter that isn't bold gets the sign for its alphabet if it follows a bold letter: that ends the bold.
#[test]
fn end_of_bold() -> Result<()> {
    let expr = r#"<math><mi>𝐚</mi><mo>+</mo><mi>b</mi></math>"#;
    test_braille("Polish", expr, "⠨⠠⠁⠀⠖⠠⠃")?;
    let expr = r#"<math><mi>𝐀</mi><mi>B</mi></math>"#;
    test_braille("Polish", expr, "⠨⠨⠁⠨⠃")?;
    return Ok(());
}

/// The sign for a typeface can only be used with the sign for an alphabet (p. 6), so bold digits aren't marked.
#[test]
fn typeface_signs_need_a_letter() -> Result<()> {
    let expr = r#"<math><mn>𝟏𝟐</mn><mo>+</mo><mi>𝐛</mi></math>"#;
    test_braille("Polish", expr, "⠼⠁⠃⠀⠖⠨⠠⠃")?;
    return Ok(());
}

/// Plain print isn't marked (p. 8).
#[test]
fn sans_serif_is_plain() -> Result<()> {
    let expr = r#"<math><mi>𝖧</mi><mo>=</mo><mi>𝗁</mi></math>"#;
    test_braille("Polish", expr, "⠨⠓⠀⠶⠠⠓")?;
    return Ok(());
}

/// Word uses the math italic characters for ordinary variables; they are the same as the normal letters.
#[test]
fn math_italic_greek() -> Result<()> {
    let expr = r#"<math><mi>𝜎</mi><mo>=</mo><mi>𝜔</mi><mi>𝑡</mi></math>"#;
    test_braille("Polish", expr, "⠰⠎⠀⠶⠰⠺⠠⠞")?;
    return Ok(());
}

/// Names that start with "arc" caused a crash. The spec only has "arctg", so "arctan" is spelled out.
#[test]
fn function_names_not_in_the_spec() -> Result<()> {
    let expr = r#"<math><mi>arctg</mi><mi>x</mi></math>"#;
    test_braille("Polish", expr, "⠫⠂⠞⠠⠭")?;
    let expr = r#"<math><mi>arctan</mi><mi>x</mi></math>"#;
    test_braille("Polish", expr, "⠠⠁⠗⠉⠞⠁⠝⠭")?;
    return Ok(());
}

/// The unit "arcmin" caused a crash.
#[test]
fn unit_arcmin() -> Result<()> {
    let expr = r#"<math><mn>15</mn><mi intent=":unit">arcmin</mi></math>"#;
    test_braille("Polish", expr, "⠼⠁⠑⠻⠁⠗⠉⠍⠊⠝")?;
    return Ok(());
}

/// A "/" at the end, such as in an expression that isn't finished, caused a crash.
#[test]
fn slash_at_end() -> Result<()> {
    let expr = r#"<math><mi>x</mi><mo>/</mo></math>"#;
    test_braille("Polish", expr, "⠠⠭⠳")?;
    return Ok(());
}

/// A blank to fill in at the end caused a crash.
#[test]
fn blank_to_fill_in() -> Result<()> {
    let expr = r#"<math><mi>x</mi><mo>=</mo><mi intent=':blank'>&#xA0;</mi></math>"#;
    test_braille("Polish", expr, "⠠⠭⠀⠶⠰⠤⠆")?;
    return Ok(());
}

/// The spec has no sign for a box or a circle around an expression. The contents must not be lost.
#[test]
fn enclosed_in_box_or_circle() -> Result<()> {
    let expr = r#"<math><menclose notation="box"><mi>x</mi><mo>+</mo><mn>1</mn></menclose></math>"#;
    test_braille("Polish", expr, "⠠⠭⠀⠖⠼⠁")?;
    let expr = r#"<math><menclose notation="circle"><mi>x</mi><mo>+</mo><mn>1</mn></menclose></math>"#;
    test_braille("Polish", expr, "⠠⠭⠀⠖⠼⠁")?;
    return Ok(());
}

/// Scripts after the base are written in order: ⠡ for a lower index and ⠌ for an upper index (p. 34).
#[test]
fn scripts_before_and_after() -> Result<()> {
    let expr = r#"<math><mmultiscripts>
        <mi>He</mi><mn>2</mn><mo>+</mo><mprescripts/><mn>2</mn><mn>4</mn></mmultiscripts></math>"#;
    test_braille("Polish", expr, "⠌⠲⠡⠆⠱⠨⠓⠑⠡⠆⠌⠖")?;
    let expr = r#"<math><mmultiscripts>
        <mi>x</mi><mi>a</mi><mi>b</mi><mprescripts/><mi>c</mi><none/></mmultiscripts></math>"#;
    test_braille("Polish", expr, "⠡⠠⠉⠱⠭⠡⠁⠌⠃")?;
    return Ok(());
}

/// Empty scripts are not written.
#[test]
fn tensor() -> Result<()> {
    let expr = r#"<math><mmultiscripts>
        <mi>R</mi><mi>i</mi><none/><none/><mi>j</mi><mi>k</mi><none/><mi>l</mi><none/></mmultiscripts></math>"#;
    test_braille("Polish", expr, "⠨⠗⠡⠠⠊⠌⠚⠡⠅⠡⠇")?;
    return Ok(());
}

/// Stacked arithmetic isn't supported: the braille says so ("Elementary math encountered but not supported").
#[test]
fn stacked_arithmetic() -> Result<()> {
    let expr = r#"<math><mstack><mn>12</mn><mn>3</mn></mstack></math>"#;
    test_braille("Polish", expr, "⠨⠑⠠⠇⠑⠍⠑⠝⠞⠁⠗⠽⠀⠍⠁⠞⠓⠀⠑⠝⠉⠕⠥⠝⠞⠑⠗⠑⠙⠀⠃⠥⠞⠀⠝⠕⠞⠀⠎⠥⠏⠏⠕⠗⠞⠑⠙")?;
    return Ok(());
}

/// "ℓ" is a script letter, but the typeface isn't marked in a unit. What follows it must not be treated as text.
#[test]
fn script_l() -> Result<()> {
    let expr = r#"<math><mi>ℓ</mi><mo>=</mo><mi>x</mi></math>"#;
    test_braille("Polish", expr, "⠘⠠⠇⠀⠶⠠⠭")?;
    let expr = r#"<math><mn>2</mn><mi intent=":unit">ℓ</mi><mo>=</mo><mi>x</mi></math>"#;
    test_braille("Polish", expr, "⠼⠃⠻⠇⠀⠶⠭")?;
    return Ok(());
}

/// A prime after a subscript with a blank in it: at this level, there was a "+" in the braille.
#[test]
fn prime_after_long_subscript() -> Result<()> {
    let expr = r#"<math><msubsup><mi>x</mi><mrow><mi>i</mi><mo>+</mo><mn>1</mn></mrow><mo>′</mo></msubsup></math>"#;
    test_braille_prefs("Polish", vec![("Polish_BrailleLevel", "Intermediate")], expr, "⠠⠭⠨⠡⠊⠀⠖⠼⠁⠨⠱⠔")?;
    return Ok(());
}
