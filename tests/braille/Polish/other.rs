// Tests for Polish braille that don't come from the examples in the spec (those are in spec.rs).
// Page numbers are the ones printed in the spec.
use crate::common::*;
use anyhow::Result;
use libmathcat::interface::{get_braille, set_mathml, set_preference, set_rules_dir};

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

/// Dots in the middle of the line ("⋯", U+22EF) are the same as "…" (U+2026). They used to be written as a character code.
#[test]
fn dots_in_middle_of_line() -> Result<()> {
    for dots in ["…", "⋯"] {
        let expr = format!("<math><mi>a</mi><mo>+</mo><mo>{dots}</mo><mo>+</mo><mi>b</mi></math>");
        test_braille("Polish", &expr, "⠠⠁⠀⠖⠄⠄⠄⠀⠖⠃")?;
    }
    return Ok(());
}

/// Get the braille with the element 'id' highlighted
fn highlighted_braille(mathml: &str, level: &str, style: &str, id: &str) -> Result<String> {
    set_rules_dir(abs_rules_dir_path())?;
    set_preference("Language", "pl")?;
    set_preference("BrailleCode", "Polish")?;
    set_preference("Polish_BrailleLevel", level)?;
    set_preference("BrailleNavHighlight", style)?;
    set_mathml(mathml)?;
    return get_braille(id);
}

/// The signs for the start and end of a fraction are highlighted with the fraction. This used to crash.
#[test]
fn highlight_fraction() -> Result<()> {
    let expr = r#"<math id="math"><mfrac id="frac"><mn id="n3">3</mn><mn id="n4">4</mn></mfrac><mo id="period">.</mo></math>"#;
    assert_eq!("⣆⠼⠉⠀⠳⠀⠼⠙⣰⠄", highlighted_braille(expr, "Beginner", "EndPoints", "frac")?);
    return Ok(());
}

/// The short form of a fraction doesn't have signs for the start and end, so the highlight moves to what is next to them.
/// They used to be left in the braille.
#[test]
fn highlight_fraction_without_signs() -> Result<()> {
    let expr = r#"<math id="math"><mi id="x">x</mi><mo id="eq">=</mo><mfrac id="frac"><mi id="a">a</mi><mi id="b">b</mi></mfrac></math>"#;
    let braille = highlighted_braille(expr, "Advanced", "Off", "")?;
    assert_eq!("⠠⠭⠀⠶⠁⠳⠃", braille);
    assert_eq!("⠠⠭⠀⠶⣁⠳⣃", highlighted_braille(expr, "Advanced", "EndPoints", "frac")?);
    assert_eq!("⠠⠭⠀⠶⣁⣳⣃", highlighted_braille(expr, "Advanced", "All", "frac")?);
    return Ok(());
}

/// The sign for the end of a superscript is dropped at the end of the braille, so the highlight ends at the "2".
#[test]
fn highlight_without_end_of_script() -> Result<()> {
    let expr = r#"<math id="math"><mi id="y">y</mi><mo id="eq">=</mo><msup id="square"><mi id="x">x</mi><mn id="n2">2</mn></msup></math>"#;
    assert_eq!("⠠⠽⠀⠶⣭⠬⣆", highlighted_braille(expr, "Beginner", "EndPoints", "square")?);
    return Ok(());
}

/// Whatever is highlighted, only dots 7 & 8 are different: the braille is the same as without a highlight.
#[test]
fn highlight_does_not_change_braille() -> Result<()> {
    let exprs = [
        // quadratic formula
        r#"<math id="1"><mi id="2">x</mi><mo id="3">=</mo><mfrac id="4"><mrow id="5"><mo id="6">-</mo><mi id="7">b</mi><mo id="8">±</mo>
            <msqrt id="9"><msup id="10"><mi id="11">b</mi><mn id="12">2</mn></msup><mo id="13">-</mo><mn id="14">4</mn><mi id="15">a</mi><mi id="16">c</mi></msqrt></mrow>
            <mrow id="17"><mn id="18">2</mn><mi id="19">a</mi></mrow></mfrac></math>"#,
        // nested fractions and a script with a fraction
        r#"<math id="1"><mfrac id="2"><mrow id="3"><mfrac id="4"><mi id="5">a</mi><mi id="6">b</mi></mfrac><mo id="7">+</mo><mn id="8">1</mn></mrow><mi id="9">c</mi></mfrac>
            <mo id="10">+</mo><msup id="11"><mi id="12">e</mi><mfrac id="13"><mi id="14">x</mi><mn id="15">2</mn></mfrac></msup></math>"#,
        // chemistry, units, and a limit
        r#"<math id="1"><msub id="2"><mi id="3">H</mi><mn id="4">2</mn></msub><msub id="5"><mi id="6">SO</mi><mn id="7">4</mn></msub></math>"#,
        r#"<math id="1"><mn id="2">5</mn><mfrac id="3"><mi id="4" intent=":unit">m</mi><msup id="5"><mi id="6" intent=":unit">s</mi><mn id="7">2</mn></msup></mfrac></math>"#,
        r#"<math id="1"><munder id="2"><mi id="3">lim</mi><mrow id="4"><mi id="5">x</mi><mo id="6">→</mo><mn id="7">0</mn></mrow></munder><mfrac id="8"><mrow id="9"><mi id="10">sin</mi><mi id="11">x</mi></mrow><mi id="12">x</mi></mfrac></math>"#,
    ];
    for expr in exprs {
        for level in ["Beginner", "Intermediate", "Advanced"] {
            let normal = highlighted_braille(expr, level, "Off", "")?;
            for style in ["FirstChar", "EndPoints", "All"] {
                for id in 1..=19 {
                    let braille = highlighted_braille(expr, level, style, &id.to_string())?;
                    let without_highlight = braille.chars()
                        .map(|ch| char::from_u32(ch as u32 & 0x283F).unwrap())       // remove dots 7 & 8
                        .collect::<String>();
                    assert_eq!(normal, without_highlight, "level={level}, style={style}, id={id}, mathml={expr}");
                }
            }
        }
    }
    return Ok(());
}
