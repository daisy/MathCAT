//! FromBraille: incomplete / mid-typing UEB input (soft recovery).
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
        set_preference("BrailleCode", "UEB").unwrap();
        set_preference("Language", "en").unwrap();
        set_preference("LaTeX_UseShortName", "false").unwrap();

        Braille_to_MathML(braille, "UEB").unwrap_or_else(|e| {
            panic!("UEB partial parse failed: {e}\nbraille={braille}")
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
    assert_contains(
        "⠰⠷",
        &["<mfrac><mtext>&#xFFFD;</mtext><mrow></mrow></mfrac>"],
    )
}

#[test]
fn frac_num_no_line() -> Result<()> {
    assert_contains("⠰⠷⠁", &["<mfrac><mi>a</mi><mrow></mrow></mfrac>"])
}

#[test]
fn frac_line_empty_den() -> Result<()> {
    assert_contains("⠰⠰⠷⠁⠨⠌", &["<mfrac><mi>a</mi><mrow></mrow></mfrac>"])
}

#[test]
fn frac_den_no_close() -> Result<()> {
    assert_contains("⠰⠰⠷⠁⠨⠌⠃", &["<mfrac><mi>a</mi><mi>b</mi></mfrac>"])
}

#[test]
fn frac_empty_num_with_den() -> Result<()> {
    assert_contains("⠰⠰⠷⠨⠌⠃", &["<mfrac><mrow></mrow><mi>b</mi></mfrac>"])
}

#[test]
fn superscript_missing_item() -> Result<()> {
    assert_contains(
        "⠭⠰⠔",
        &["<msup><mi>x</mi><mtext>&#xFFFD;</mtext></msup>"],
    )
}

#[test]
fn subscript_missing_item() -> Result<()> {
    assert_contains(
        "⠭⠰⠢",
        &["<msub><mi>x</mi><mtext>&#xFFFD;</mtext></msub>"],
    )
}

#[test]
fn above_missing_item() -> Result<()> {
    assert_contains(
        "⠭⠰⠨⠔",
        &["<mover><mi>x</mi><mtext>&#xFFFD;</mtext></mover>"],
    )
}

#[test]
fn paren_open_only() -> Result<()> {
    assert_contains("⠐⠣", &["<math><mo>(</mo></math>"])
}

#[test]
fn paren_content_no_close() -> Result<()> {
    let mml = parse_partial("⠐⠣⠼⠁")?;
    assert!(mml.contains("<mo>(</mo>"), "{mml}");
    assert!(mml.contains("<mn>1</mn>"), "{mml}");
    assert!(!mml.contains("&#xFFFD;"), "{mml}");
    assert!(!mml.contains("<mo>)</mo>"), "{mml}");
    Ok(())
}

#[test]
fn radical_open_only() -> Result<()> {
    assert_contains("⠰⠩", &["<msqrt><mrow></mrow></msqrt>"])
}

#[test]
fn radical_content_no_close() -> Result<()> {
    assert_contains("⠰⠩⠭", &["<msqrt><mi>x</mi></msqrt>"])
}

#[test]
fn expr_then_open_frac() -> Result<()> {
    assert_contains(
        "⠭⠐⠖⠽⠰⠷",
        &[
            "<mi>x</mi>",
            "<mi>y</mi>",
            "<mfrac><mtext>&#xFFFD;</mtext><mrow></mrow></mfrac>",
        ],
    )
}

#[test]
fn trailing_stray_close() -> Result<()> {
    let mml = parse_partial("⠭⠐⠜")?;
    assert!(mml.contains("<mi>x</mi>"), "{mml}");
    assert!(mml.contains("<mo>)</mo>"), "{mml}");
    assert!(!mml.contains("&#xFFFD;"), "{mml}");
    Ok(())
}

#[test]
fn trailing_stray_close_after_sum() -> Result<()> {
    // 2a+b)  — unmatched close paren after an expression
    let mml = parse_partial("⠼⠃⠰⠁⠐⠖⠃⠐⠜")?;
    assert!(mml.contains("<mn>2</mn>"), "{mml}");
    assert!(mml.contains("<mi>a</mi>"), "{mml}");
    assert!(mml.contains("<mo>+</mo>") || mml.contains("+"), "{mml}");
    assert!(mml.contains("<mi>b</mi>"), "{mml}");
    assert!(mml.contains("<mo>)</mo>"), "{mml}");
    assert!(!mml.contains("<mtext>"), "{mml}");
    Ok(())
}

#[test]
fn enlarged_close_for_normal_open() -> Result<()> {
    // An enlarged closer closes a normal opener, and what follows it isn't lost.
    assert_contains("⠐⠣⠠⠐⠜", &["<mo>(</mo>", "<mo>)</mo>"])?;
    assert_contains("⠐⠣⠭⠐⠖⠽⠠⠐⠜⠐⠖⠵", &["<mi>y</mi></mrow><mo>)</mo></mrow><mo>+</mo><mi>z</mi>"])?;
    assert_contains("⠨⠣⠭⠠⠨⠜", &["<mo>[</mo><mi>x</mi><mo>]</mo>"])?;
    // In a fraction, the denominator is kept
    assert_contains("⠰⠷⠐⠣⠭⠠⠐⠜⠨⠌⠽⠰⠾", &["<mo>(</mo><mi>x</mi><mo>)</mo></mrow><mi>y</mi></mfrac>"])?;
    return Ok(());
}

#[test]
fn stray_close_inside_structure() -> Result<()> {
    // A closer with no opener is kept, along with what follows it, inside a fence, fraction, or root.
    assert_contains("⠨⠣⠭⠐⠜⠐⠖⠽⠨⠜", &["<mo>[</mo>", "<mi>x</mi><mo>)</mo><mo>+</mo><mi>y</mi>", "<mo>]</mo>"])?;
    for close in ["⠐⠜", "⠠⠐⠜"] {
        assert_contains(
            &format!("⠰⠷⠭{close}⠨⠌⠽⠰⠾"),
            &["<mfrac><mrow><mi>x</mi><mo>)</mo></mrow><mi>y</mi></mfrac>"],
        )?;
        assert_contains(&format!("⠰⠩⠭{close}⠰⠬"), &["<msqrt><mrow><mi>x</mi><mo>)</mo></mrow></msqrt>"])?;
    }
    return Ok(());
}

#[test]
fn assigned_shapes_gtm_14() -> Result<()> {
    // ICEB 3.19 / GTM 14. Side count is the regular polygon. The terminator is optional.
    assert_contains("⠰⠫⠼⠉", &["&#x25B3;"])?; // triangle
    assert_contains("⠫⠼⠉", &["&#x25B3;"])?; // triangle without grade 1
    assert_contains("⠨⠫⠼⠉", &["&#x25B3;"])?; // shaded triangle
    assert_contains("⠰⠫⠼⠙", &["&#x25A1;"])?; // square
    assert_contains("⠫⠿", &["&#x25CB;"])?; // white circle
    assert_contains("⠰⠫⠿", &["&#x25CB;"])?; // white circle after grade 1
    assert_contains("⠸⠫⠿", &["&#x25CF;"])?; // black circle
    assert_contains("⠰⠫⠼⠑", &["&#x2B20;"])?; // pentagon
    assert_contains("⠰⠫⠼⠋⠱", &["&#x2B21;"])?; // hexagon, shape terminator
    assert_contains("⠸⠫⠼⠑", &["&#x2B1F;"])?; // black pentagon
    assert_contains("⠸⠫⠼⠋", &["&#x2B22;"])?; // black hexagon
    assert_contains("⠸⠫⠈⠼⠋", &["&#x2B23;"])?; // horizontal black hexagon
    assert_contains("⠰⠫⠼⠓", &["&#x2BC4;"])?; // white octagon
    assert_contains("⠸⠫⠼⠓", &["&#x2BC3;"])?; // black octagon
    assert_contains("⠸⠫⠼⠉", &["&#x25B2;"])?; // filled triangle
    assert_contains("⠨⠫⠿", &["&#x25CD;"])?; // shaded circle
    assert_contains("⠰⠫⠈⠼⠙", &["&#x25B1;"])?; // parallelogram
    // Heptagon is an assigned shape with no Unicode character: keep the whole shape.
    let heptagon = parse_partial("⠰⠫⠼⠛")?;
    assert!(
        heptagon.contains("<mtext>&#x2830;&#x282B;&#x283C;&#x281B;</mtext>"),
        "{heptagon}"
    );
    assert!(!heptagon.contains("<mn>7</mn>"), "{heptagon}");
    Ok(())
}

#[test]
fn unmatched_shape_prefixes_stay_braille() -> Result<()> {
    // ⠰⠫, ⠸⠫, and ⠨⠫ are shape indicators. With no defined shape after them
    // they stay as those cells. U+25C7 is not a UEB shape.
    for braille in ["⠰⠫", "⠸⠫", "⠨⠫"] {
        let mml = parse_partial(braille)?;
        let cells: String = braille
            .chars()
            .map(|c| format!("&#x{:X};", c as u32))
            .collect();
        assert!(
            mml.contains(&format!("<mtext>{cells}</mtext>")),
            "expected braille cells {cells} in MathML\nbraille: {braille}\ngot: {mml}"
        );
        assert!(!mml.contains("25C7"), "{mml}");
    }
    // A defined shape is still the print character (△), not the indicator cells.
    let triangle = parse_partial("⠰⠫⠼⠉")?;
    assert!(
        triangle.contains("&#x25B3;") || triangle.contains("△"),
        "{triangle}"
    );
    assert!(!triangle.contains("25C7"), "{triangle}");
    Ok(())
}

#[test]
fn greek_capital_with_no_letter() -> Result<()> {
    // ⠨⠠ is a capital Greek letter only when a letter cell follows it.
    // With no letter cell after ⠨⠠, the parser must not panic, and ⠨ stays as that cell.
    for braille in ["⠨⠠", "⠭⠨⠠", "⠨⠠⠼⠁", "⠨⠠⠀⠭"] {
        let mml = parse_partial(braille)?;
        assert!(
            mml.contains("<mtext>&#x2828;</mtext>"),
            "expected the cell ⠨ in MathML\nbraille: {braille}\ngot: {mml}"
        );
    }
    // A capital Greek letter is still one letter: capital alpha and capital theta.
    assert_contains("⠨⠠⠁", &["<mi>&#x391;</mi>"])?;
    assert_contains("⠨⠠⠹", &["<mi>&#x398;</mi>"])?;
    return Ok(());
}

/// Braille cells as they are written in MathML
fn mtext(cells: &str) -> String {
    let entities: String = cells.chars().map(|ch| format!("&#x{:X};", ch as u32)).collect();
    return format!("<mtext>{entities}</mtext>");
}

#[test]
fn unused_indicator_at_end() -> Result<()> {
    // An indicator with nothing after it has nothing to apply to. It stays as braille text.
    for indicator in ["⠠", "⠠⠠", "⠠⠠⠠", "⠰", "⠰⠰", "⠰⠰⠰", "⠼", "⠘⠆", "⠘⠂", "⠘⠶", "⠈⠆", "⠰⠠"] {
        assert_contains(indicator, &[&mtext(indicator)])?;
        assert_contains(&format!("⠭{indicator}"), &["<mi>x</mi>", &mtext(indicator)])?;
    }
    // It is the item of an unfinished script
    assert_contains("⠭⠰⠔⠠", &["<msup>", &mtext("⠠")])?;
    return Ok(());
}

#[test]
fn unused_indicator_before_space() -> Result<()> {
    // A space ends these indicators, so they stay as braille text and the y is a plain y.
    for indicator in ["⠠⠠", "⠰", "⠼", "⠘⠆", "⠘⠂"] {
        assert_contains(&format!("⠭{indicator}⠀⠽"), &["<mi>x</mi>", &mtext(indicator), "<mi>y</mi>"])?;
    }
    return Ok(());
}

#[test]
fn unused_indicator_before_wrong_item() -> Result<()> {
    // A capital indicator doesn't skip over a number or an operator to reach a later letter.
    assert_contains("⠠⠼⠁⠐⠖⠭", &[&mtext("⠠"), "<mn>1</mn>", "<mi>x</mi>"])?;
    assert_contains("⠠⠠⠐⠖⠭", &[&mtext("⠠⠠"), "<mo>+</mo>", "<mi>x</mi>"])?;
    // A numeric indicator needs a digit after it.
    assert_contains("⠼⠭", &[&mtext("⠼"), "<mi>x</mi>"])?;
    return Ok(());
}

#[test]
fn used_or_redundant_indicators_leave_no_text() -> Result<()> {
    // Indicators that apply to the next item, or that are just not needed, aren't shown as text.
    for braille in ["⠠⠭", "⠠⠘⠆⠭", "⠭⠰⠐⠖⠽", "⠰⠰⠰⠭⠰⠄", "⠠⠠⠠⠭⠽⠠⠄", "⠘⠶⠀⠭⠘⠄"] {
        let mml = parse_partial(braille)?;
        assert!(!mml.contains("<mtext>"), "braille: {braille}\ngot: {mml}");
    }
    return Ok(());
}

#[test]
fn symbols_that_start_with_dot_6() -> Result<()> {
    // In these symbols, ⠠ is part of the symbol. It isn't a capital indicator.
    assert_contains("⠰⠠⠡⠀⠭", &["<mo>&#x2234;</mo>", "<mi>x</mi>"])?;
    assert_contains("⠭⠠⠤⠽", &["<mo>&#x2013;</mo>", "<mi>y</mi>"])?;
    assert_contains("⠠⠘⠌⠑", &["<mi>&#xC9;</mi>"])?;
    // Without grade 1, ⠠⠡ is "Ch".
    assert_contains("⠠⠡", &["<mi>C</mi>", "<mi>h</mi>"])?;
    return Ok(());
}

#[test]
fn trailing_incomplete_prefix() -> Result<()> {
    // a+b⠐
    let mml = parse_partial("⠁⠐⠖⠃⠐")?;
    assert!(mml.contains("<mi>a</mi>"), "{mml}");
    assert!(mml.contains("<mi>b</mi>"), "{mml}");
    assert!(
        mml.contains("<mtext>&#x2810;</mtext>") || mml.contains("<mtext>⠐</mtext>"),
        "{mml}"
    );
    Ok(())
}
