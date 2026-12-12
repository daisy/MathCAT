//! FromBraille: incomplete / mid-typing Nemeth input (soft recovery).
#![allow(non_snake_case)]

use crate::common::*;
use anyhow::Result;
use libmathcat::parser::Braille_to_MathML;
use std::panic::{AssertUnwindSafe, catch_unwind};

fn parse_partial(braille: &str) -> Result<String> {
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        set_rules_dir(abs_rules_dir_path()).unwrap();
        set_preference("DecimalSeparator", "Auto").unwrap();
        set_preference("BrailleNavHighlight", "Off").unwrap();
        set_preference("BrailleCode", "Nemeth").unwrap();
        set_preference("Language", "en").unwrap();
        set_preference("LaTeX_UseShortName", "false").unwrap();

        Braille_to_MathML(braille, "Nemeth").unwrap_or_else(|e| {
            panic!("Nemeth partial parse failed: {e}\nbraille={braille}")
        })
    }));
    match result {
        Ok(mml) => Ok(mml),
        Err(payload) => {
            report_any_panic(Err(payload))?;
            unreachable!()
        }
    }
}

fn assert_contains(braille: &str, frags: &[&str]) -> Result<()> {
    let mml = parse_partial(braille)?;
    for frag in frags {
        assert!(
            mml.contains(frag),
            "expected {frag:?} in MathML\nbraille: {braille}\ngot: {mml}"
        );
    }
    Ok(())
}

#[test]
fn empty_input() -> Result<()> {
    let mml = parse_partial("")?;
    assert_eq!(mml, "<math><mrow></mrow></math>");
    Ok(())
}

#[test]
fn frac_open_only() -> Result<()> {
    assert_contains("⠹", &["<mfrac>"])
}

#[test]
fn frac_num_no_line() -> Result<()> {
    assert_contains("⠹⠁", &["<mfrac>", "<mi>a</mi>"])
}

#[test]
fn frac_line_empty_den() -> Result<()> {
    assert_contains("⠹⠁⠌", &["<mfrac>", "<mi>a</mi>"])
}

#[test]
fn frac_den_no_close() -> Result<()> {
    assert_contains("⠹⠁⠌⠃", &["<mfrac>", "<mi>a</mi>", "<mi>b</mi>"])
}

#[test]
fn superscript_missing_item() -> Result<()> {
    assert_contains("⠭⠘", &["<msup>", "<mi>x</mi>"])
}

#[test]
fn paren_open_only() -> Result<()> {
    let mml = parse_partial("⠷")?;
    assert!(mml.contains("<mo>(</mo>"), "{mml}");
    Ok(())
}

#[test]
fn paren_content_no_close() -> Result<()> {
    let mml = parse_partial("⠷⠼⠂")?;
    assert!(mml.contains("<mo>(</mo>"), "{mml}");
    assert!(mml.contains("<mn>1</mn>"), "{mml}");
    assert!(!mml.contains("<mo>)</mo>"), "{mml}");
    Ok(())
}

#[test]
fn radical_open_only() -> Result<()> {
    assert_contains("⠜", &["<msqrt>"])
}

#[test]
fn radical_content_no_close() -> Result<()> {
    assert_contains("⠜⠭", &["<msqrt>", "<mi>x</mi>"])
}

#[test]
fn trailing_baseline() -> Result<()> {
    let mml = parse_partial("⠭⠐")?;
    assert!(mml.contains("<mi>x</mi>"), "{mml}");
    Ok(())
}

/// Parse `braille` and require exactly `mathml`, with � where something is missing.
fn assert_mathml(braille: &str, mathml: &str) -> Result<()> {
    let expected = format!("<math>{}</math>", mathml.replace('�', "<mtext>&#xFFFD;</mtext>"));
    assert_eq!(parse_partial(braille)?, expected, "braille: {braille}");
    return Ok(());
}

// What is typed so far must already have the right structure.

/// The radical that isn't closed is in the denominator of the fraction that isn't closed.
#[test]
fn unfinished_fraction_with_radical() -> Result<()> {
    return assert_mathml("⠹⠁⠌⠜⠭⠬⠂", "<mfrac><mi>a</mi><msqrt><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow></msqrt></mfrac>");
}

/// The simple fraction is closed, so it is the numerator of the complex one.
#[test]
fn unfinished_complex_fraction() -> Result<()> {
    return assert_mathml("⠠⠹⠹⠁⠌⠃⠼⠠⠌⠉", "<mfrac><mfrac><mi>a</mi><mi>b</mi></mfrac><mi>c</mi></mfrac>");
}

/// The index is known before the radicand is typed.
#[test]
fn unfinished_root_with_index() -> Result<()> {
    assert_mathml("⠣⠒", "<mroot>�<mn>3</mn></mroot>")?;
    return assert_mathml("⠣⠒⠜⠭", "<mroot><mi>x</mi><mn>3</mn></mroot>");
}

/// What is under the bar is known before the bar is typed.
#[test]
fn unfinished_modifier() -> Result<()> {
    assert_mathml("⠐⠭⠬⠽⠣", "<mover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow>�</mover>")?;
    return assert_mathml("⠐⠭⠬⠽⠣⠱", "<mover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>&#xAF;</mo></mover>");
}

/// A level indicator at the end is a script with nothing in it, at the level that it is for.
#[test]
fn unfinished_script_at_each_level() -> Result<()> {
    assert_mathml("⠭⠰⠊⠘", "<msubsup><mi>x</mi><mi>i</mi>�</msubsup>")?;
    return assert_mathml("⠭⠘⠷⠽⠘⠘⠆", "<msup><mi>x</mi><mrow><mo>(</mo><msup><mi>y</mi><mn>2</mn></msup></mrow></msup>");
}

/// A left bar with no right bar holds all that comes after it.
#[test]
fn unfinished_bar() -> Result<()> {
    return assert_mathml("⠳⠭⠬⠂", "<mrow><mo>|</mo><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow></mrow>");
}

/// The rows that are there are rows of the matrix.
#[test]
fn unfinished_matrix() -> Result<()> {
    return assert_mathml("⠠⠷⠼⠂⠀⠼⠆⠀⣍⠒",
        "<mrow><mo>(</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr><mtr><mtd><mn>3</mn></mtd></mtr></mtable></mrow>");
}

// A cell that can't be read stays as text, and what is around it is read as usual.

/// A closer with nothing to close is text, and doesn't end the expression.
#[test]
fn stray_closer() -> Result<()> {
    assert_mathml("⠁⠾⠬⠃", "<mrow><mi>a</mi><mtext>&#x283E;</mtext><mo>+</mo><mi>b</mi></mrow>")?;
    return assert_mathml("⠭⠬⠻⠬⠽", "<mrow><mi>x</mi><mo>+</mo><mtext>&#x283B;</mtext><mo>+</mo><mi>y</mi></mrow>");
}

/// The fraction is still a fraction when a cell in its numerator can't be read.
#[test]
fn stray_cell_stays_in_its_construct() -> Result<()> {
    return assert_mathml("⠹⠁⠻⠌⠃⠼⠬⠉", "<mrow><mfrac><mrow><mi>a</mi><mtext>&#x283B;</mtext></mrow><mi>b</mi></mfrac><mo>+</mo><mi>c</mi></mrow>");
}

/// The right parenthesis ends the fraction inside it that isn't closed.
#[test]
fn missing_closer_inside_fence() -> Result<()> {
    return assert_mathml("⠷⠹⠁⠌⠃⠾⠬⠉", "<mrow><mrow><mo>(</mo><mfrac><mi>a</mi><mi>b</mi></mfrac><mo>)</mo></mrow><mo>+</mo><mi>c</mi></mrow>");
}

/// The fraction has a missing denominator, and what comes after it is not in it.
#[test]
fn fraction_with_no_line() -> Result<()> {
    return assert_mathml("⠹⠁⠼⠬⠃", "<mrow><mfrac><mi>a</mi>�</mfrac><mo>+</mo><mi>b</mi></mrow>");
}
