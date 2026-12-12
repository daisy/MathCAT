// These tests have the braille and MathML of the tests with the same names in tests/braille/ASCIIMath/other.rs.
// `tests/from_braille_expected.rs` checks that they stay the same.
// Never change the MathML to what the parser gives. If braille can't show a difference, put an
// `// equivalent:` comment with the reason before the MathML.
#![allow(non_snake_case)]

use crate::common::*;
use anyhow::Result;

#[test]
fn menclose_strikes() -> Result<()> {
    // equivalent: the output test has four kinds of strikes. ASCIIMath has only one.
    let expr = r#"<math><menclose notation="updiagonalstrike"><mi>x</mi></menclose></math>"#;
    test_from_braille("ASCIIMath", expr, r#"\cancel(x)"#)?;
    return Ok(());
}

#[test]
fn menclose_box_and_circle() -> Result<()> {
    // equivalent: the output test has a box and a circle. ASCIIMath makes a box from bars and has no circle.
    let expr = "<math><mrow><mo>|</mo><mover><munder><mi>x</mi><mo>&#xAF;</mo></munder><mo>&#xAF;</mo></mover><mo>|</mo></mrow></math>";
    test_from_braille("ASCIIMath", expr, r#"|overline(underline(x))|"#)?;
    return Ok(());
}

#[test]
fn menclose_sides() -> Result<()> {
    // equivalent: the lines are made with menclose in the output test. ASCIIMath has the same text for bars.
    let expr = "<math><mrow><mo>|</mo><mi>x</mi><mo>|</mo></mrow><mover><munder><mi>x</mi><mo>&#xAF;</mo></munder><mo>&#xAF;</mo></mover></math>";
    test_from_braille("ASCIIMath", expr, r#"|x|overline(underline(x))"#)?;
    return Ok(());
}

#[test]
fn menclose_all_sides() -> Result<()> {
    // equivalent: the output test has a box. ASCIIMath makes it from bars.
    let expr = "<math><mrow><mo>|</mo><mover><munder><mi>x</mi><mo>&#xAF;</mo></munder><mo>&#xAF;</mo></mover><mo>|</mo></mrow></math>";
    test_from_braille("ASCIIMath", expr, r#"|overline(underline(x))|"#)?;
    return Ok(());
}

#[test]
fn menclose_diagonal_arrows() -> Result<()> {
    // equivalent: the output test has arrows through the x. ASCIIMath has no arrows, so just the x is left.
    let expr = "<math><mi>x</mi></math>";
    test_from_braille("ASCIIMath", expr, r#"x"#)?;
    return Ok(());
}

#[test]
fn menclose_double_arrows() -> Result<()> {
    // equivalent: the output test has arrows through the x. ASCIIMath has no arrows, so just the x is left.
    let expr = "<math><mi>x</mi></math>";
    test_from_braille("ASCIIMath", expr, r#"x"#)?;
    return Ok(());
}

#[test]
fn menclose_horiz_and_vert_arrows() -> Result<()> {
    // equivalent: the output test has arrows through the x. ASCIIMath has no arrows, so just the x is left.
    let expr = "<math><mi>x</mi></math>";
    test_from_braille("ASCIIMath", expr, r#"x"#)?;
    return Ok(());
}

#[test]
fn char_test() -> Result<()> {
    let expr = r#"<math> <mstyle displaystyle="true"> <mstyle mathvariant="bold"><mi>A</mi></mstyle><mo>,</mo> <mstyle mathvariant="double-struck"><mi>A</mi></mstyle><mo>,</mo> <mstyle mathvariant="double-struck"><mi>C</mi></mstyle><mo>,</mo> <mstyle mathvariant="script"><mi>l</mi></mstyle><mo>,</mo> <mstyle mathvariant="script"><mi>P</mi></mstyle><mo>,</mo> <mstyle mathvariant="monospace"><mi>X</mi></mstyle><mo>,</mo> <mstyle mathvariant="fraktur"><mi>H</mi></mstyle><mo>,</mo> <mstyle mathvariant="fraktur"><mi>z</mi></mstyle><mo>,</mo> <mstyle mathvariant="sans-serif"><mi>t</mi></mstyle><mo>,</mo> <mi>x</mi><mo>,</mo><mi>h</mi> </mstyle> </math>"#;
    test_from_braille("ASCIIMath", expr, r#"bb A, bbb A, CC, cc l, cc P, tt X, fr H, fr z, sf t, x, h"#)?;
    Ok(())
}

#[test]
fn quadratic_formula() -> Result<()> {
    let expr = r#"<math> <mi>x</mi> <mo>=</mo> <mfrac> <mrow> <mo>-</mo> <mi>b</mi> <mo>&#xB1;</mo> <msqrt><mrow><msup><mi>b</mi><mn>2</mn></msup><mo>-</mo><mn>4</mn><mi>a</mi><mi>c</mi></mrow></msqrt> </mrow> <mrow><mn>2</mn><mi>a</mi></mrow> </mfrac> </math>"#;
    test_from_braille("ASCIIMath", expr, r#"x = (-b+-sqrt(b^2-4ac))/(2a)"#)?;
    Ok(())
}

#[test]
fn porportional() -> Result<()> {
    let expr = r#"<math> <mi>a</mi> <mo>&#x221D;</mo> <mi>b</mi> </math>"#;
    test_from_braille("ASCIIMath", expr, r#"a prop b"#)?;
    Ok(())
}

#[test]
fn bracketing() -> Result<()> {
    let expr = r#"<math> <mi>x</mi> <mo>=</mo> <mrow> <mo>&#x2329;</mo> <mrow> <mo>&#x230A;</mo> <mrow><mo>|</mo><mrow><mi>a</mi><mo>-</mo><mi>b</mi></mrow><mo>|</mo></mrow> <mo>&#x230B;</mo> </mrow> <mo>&#x232A;</mo> </mrow> </math>"#;
    test_from_braille("ASCIIMath", expr, r#"x = <<|__|a-b| __|>>"#)?;
    Ok(())
}

#[test]
fn dydx() -> Result<()> {
    let expr = r#"<math> <mi>f</mi> <mo>&#x2032;</mo> <mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow> <mo>=</mo> <mfrac> <mrow><mi>d</mi><mi>y</mi></mrow> <mrow><mi>d</mi><mi>x</mi></mrow> </mfrac> </math>"#;
    test_from_braille("ASCIIMath", expr, r#"f'(x) = dy/dx"#)?;
    Ok(())
}

#[test]
fn dqdp() -> Result<()> {
    let expr = r#"<math> <mfrac> <mrow><mi>d</mi><mi>q</mi></mrow> <mrow><mi>d</mi><mi>p</mi></mrow> </mfrac> </math>"#;
    test_from_braille("ASCIIMath", expr, r#"(dq)/(dp)"#)?;
    Ok(())
}

#[test]
fn norm() -> Result<()> {
    let expr = r#"<math> <mo>&#x2225;</mo> <mover><mi>x</mi><mo stretchy="false">&#x2192;</mo></mover> <mo>&#x2225;</mo> </math>"#;
    test_from_braille("ASCIIMath", expr, r#"norm(vec x)"#)?;
    Ok(())
}

#[test]
fn above_and_below() -> Result<()> {
    let expr = r#"<math> <munder> <mrow><mn>1</mn><mo>+</mo><mn>2</mn></mrow> <mo>&#x23DF;</mo> </munder> <mo>,</mo> <mover> <mrow><mi>x</mi><mo>-</mo><mi>y</mi></mrow> <mo>&#x23DE;</mo> </mover> <mo>,</mo> <munder> <mrow><mo>&#x2192;</mo></mrow> <mrow><mi>x</mi><mo>&#x2192;</mo><mi>y</mi></mrow> </munder> <mo>,</mo> <mover> <mo>&#x21D0;</mo> <mrow><mi>x</mi><mo>&#x2192;</mo><mi>y</mi></mrow> </mover> </math>"#;
    test_from_braille("ASCIIMath", expr, r#"ubrace(1+2), obrace(x-y), underset(x->y)(->), overset(x->y)(lArr)"#)?;
    Ok(())
}

#[test]
fn dots_and_bars() -> Result<()> {
    let expr = r#"<math> <mover><mi>x</mi><mo>^</mo></mover> <mo>,</mo> <mover><mi>x</mi><mo>&#xAF;</mo></mover> <mo>,</mo> <munder><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>&#x332;</mo></munder> <mo>,</mo> <mover><mstyle mathvariant="bold"><mi>x</mi></mstyle><mo>&#x2192;</mo></mover> <mo>,</mo> <mover><mi>x</mi><mo>.</mo></mover> <mo>,</mo> <mover><mi>y</mi><mo>..</mo></mover> </math>"#;
    test_from_braille("ASCIIMath", expr, r#"hat x, bar x, ul(x+y), vec bb x, dot x, ddot y"#)?;
    Ok(())
}

#[test]
fn backslash() -> Result<()> {
    let expr = r#"<math> <mi>a</mi> <mo>\</mo> <mi>b</mi> </math>"#;
    test_from_braille("ASCIIMath", expr, r#"a\\b"#)?;
    Ok(())
}

#[test]
fn text_and_space() -> Result<()> {
    let expr = r#"<math> <mi>a</mi> <mo>&#xA0;</mo> <mrow> <mtext>some text</mtext> </mrow> <mo>&#xA0;</mo> <mi>b</mi> </math>"#;
    test_from_braille("ASCIIMath", expr, r#"a\ text(some text) \ b"#)?;
    Ok(())
}

#[test]
fn mixed_fraction() -> Result<()> {
    let expr = "<math><mn>2</mn><mfrac><mn>1</mn><mn>2</mn></mfrac></math>";
    test_from_braille("ASCIIMath", expr, r#"2 1/2"#)?;
    return Ok(());
}

#[test]
fn lim_subscript_bug_523() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML"> <mstyle displaystyle="true"> <munder> <mo>lim</mo> <mrow> <mi>N</mi> <mo>&#x2192;</mo> <mo>&#x221E;</mo> </mrow> </munder> <mrow> <munderover> <mo>&#x2211;</mo> <mrow> <mi>i</mi> <mo>=</mo> <mn>0</mn> </mrow> <mi>N</mi> </munderover> </mrow> </mstyle> </math>"#;
    test_from_braille("ASCIIMath", expr, r#"lim_(N->oo) sum_(i=0)^N"#)?;
    Ok(())
}

#[test]
fn dots() -> Result<()> {
    let expr = r#"<math> <mover><mi>x</mi><mo>.</mo></mover><mo>+</mo> <mover><mi>x</mi><mo>..</mo></mover><mo>+</mo> <mover><mi>x</mi><mo>...</mo></mover> </math>"#;
    test_from_braille("ASCIIMath", expr, r#"dot x+ddot x+overset(...)(x)"#)?;
    Ok(())
}

#[test]
fn gather_lines_use_invisible_fences() -> Result<()> {
    // `{:` `:}` is a matrix with no visible fences.
    let expr = r#"<math><mtable intent=":lines">
        <mtr><mtd><mi>a</mi><mo>+</mo><mi>b</mi><mo>=</mo><mi>c</mi></mtd></mtr>
        <mtr><mtd><mi>E</mi><mo>=</mo><mi>m</mi><msup><mi>c</mi><mn>2</mn></msup></mtd></mtr>
    </mtable></math>"#;
    test_from_braille("ASCIIMath", expr, "{:[a+b=c], [E=mc^2]:}")?;
    return Ok(());
}

#[test]
fn invisible_parens_around_fraction() -> Result<()> {
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML">
        <mstyle displaystyle="true">
            <msup>
            <mrow>
                <mfrac>
                <mi>a</mi>
                <mi>b</mi>
                </mfrac>
            </mrow>
            <mn>2</mn>
            </msup>
        </mstyle>
        </math>"#;
    test_from_braille("ASCIIMath", expr, r#"{:a/b:}^2"#)?;
    Ok(())
}

#[test]
fn invisible_parens_mmultiscripts() -> Result<()> {
    let expr = r#"<math display='block'>
        <mmultiscripts displaystyle='true' data-changed='added' data-chem-formula='6'>
            <mtext data-chem-element='1'>U</mtext>
            <mprescripts></mprescripts>
            <mn>92</mn>
            <mn>235</mn>
        </mmultiscripts>
        </math>"#;
    test_from_braille("ASCIIMath", expr, r#"{::}_92^235"U""#)?;
    return Ok(());
}

#[test]
fn nbsp_thousands_in_mn() -> Result<()> {
    let expr = r#"<math><mn>10&#xA0;000</mn></math>"#;
    test_from_braille("ASCIIMath", expr, r#"10\ 000"#)?;
    return Ok(());
}

#[test]
fn nbsp_in_mtext_and_mn() -> Result<()> {
    // NBSP inside mtext is a plain space in text(...); NBSP inside mn stays a forced `\ `.
    let expr = r#"<math>
        <mtext>My&#xA0;answer:&#xA0;</mtext>
        <mn>10&#xA0;000</mn>
    </math>"#;
    test_from_braille("ASCIIMath", expr, r#"text(My answer: ) 10\ 000"#)?;
    return Ok(());
}

#[test]
fn undefined_char_is_written_as_is() -> Result<()> {
    // ASCIIMath has no name for a capital Alpha or for an emoji; they are written as themselves, not spelled in hex.
    let expr = r#"<math><mi>Α</mi><mo>+</mo><mn>1</mn></math>"#;
    test_from_braille("ASCIIMath", expr, r"Α+1")?;
    let expr = r#"<math><mi>x</mi><mo>😀</mo><mi>y</mi></math>"#;
    test_from_braille("ASCIIMath", expr, r"x😀y")?;
    return Ok(());
}
