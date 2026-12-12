// These tests have the braille and MathML of the tests with the same names in tests/braille/ASCIIMath/augenbit.rs.
// `tests/from_braille_expected.rs` checks that they stay the same.
// Never change the MathML to what the parser gives. If braille can't show a difference, put an
// `// equivalent:` comment with the reason before the MathML.
#![allow(non_snake_case)]

use crate::common::*;
use anyhow::Result;

#[test]
fn augenbit1_1_1() -> Result<()> {
    let expr = r#"<math><mo>{</mo><mn>1</mn><mo>,</mo><mn>2</mn><mo>,</mo><mn>3</mn><mo>,</mo><mn>4</mn><mo>}</mo></math>"#;
    test_from_braille("ASCIIMath", expr, r#"{1, 2, 3, 4}"#)?;
    Ok(())
}

#[test]
fn augenbit1_2_3() -> Result<()> {
    let expr = r#"<math><msubsup><mi mathvariant="normal">&#x2124;</mi><mn>0</mn><mo>-</mo></msubsup></math>"#;
    test_from_braille("ASCIIMath", expr, r#"ZZ_0^-"#)?;
    Ok(())
}

#[test]
fn augenbit1_3_2() -> Result<()> {
    let expr = r#"<math><mn>9</mn><mo>&#x2212;</mo><mn>3</mn><mo>&#x2260;</mo><mn>5</mn></math>"#;
    test_from_braille("ASCIIMath", expr, r#"9-3 != 5"#)?;
    Ok(())
}

#[test]
fn augenbit1_3_3() -> Result<()> {
    let expr = r#"<math><mi>x</mi><mo>&#xB1;</mo><mn>3</mn></math>"#;
    test_from_braille("ASCIIMath", expr, r#"x+-3"#)?;
    Ok(())
}

#[test]
fn augenbit1_3_6() -> Result<()> {
    let expr = r#"<math><mi>x</mi><mo>&#x2264;</mo><mn>10</mn></math>"#;
    test_from_braille("ASCIIMath", expr, r#"x <= 10"#)?;
    Ok(())
}

#[test]
fn augenbit1_3_10() -> Result<()> {
    let expr = r#"<math><mi>&#x3C0;</mi><mo>&#x2248;</mo><mn>3</mn><mo>,</mo><mn>14</mn></math>"#;
    test_from_braille_prefs("ASCIIMath", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, r#"pi ~~ 3,14"#)?;
    Ok(())
}

#[test]
fn augenbit1_3_14() -> Result<()> {
    let expr = r#"<math><mi>a</mi><mover><mo>=</mo><mo>^</mo></mover><mi>b</mi></math>"#;
    test_from_braille("ASCIIMath", expr, r#"a hat=b"#)?;
    Ok(())
}

#[test]
fn augenbit1_5_2() -> Result<()> {
    let expr = r#"<math><mfrac><mn>1</mn><mi>x</mi></mfrac></math>"#;
    test_from_braille("ASCIIMath", expr, r#"1/x"#)?;
    Ok(())
}

#[test]
fn augenbit1_5_7() -> Result<()> {
    let expr = r#"<math><mrow>
            <mn>0,1</mn>
            <mover><mn>6</mn><mo accent="true">&#x2015;</mo></mover>
            <mo>=</mo>
            <mn>1</mn><mrow><mo>/</mo></mrow><mn>6</mn>
        </mrow></math>"#;
    test_from_braille_prefs("ASCIIMath", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, r#"0,1 bar 6 = 1//6"#)?;
    return Ok(());
}

#[test]
fn augenbit1_5_8() -> Result<()> {
    let expr = r#"<math><mn>75</mn><mo>%</mo><mo>=</mo><mn>3</mn><mo>/</mo><mn>4</mn></math>"#;
    test_from_braille("ASCIIMath", expr, r#"75% = 3//4"#)?;
    Ok(())
}

#[test]
fn augenbit1_6_8() -> Result<()> {
    let expr = r#"<math> <mroot><msup><mi>a</mi><mn>2</mn></msup><mn>3</mn></mroot><mo>=</mo> <msup><mi>a</mi><mrow><mn>2</mn><mo>/</mo><mn>3</mn></mrow></msup> </math>"#;
    test_from_braille("ASCIIMath", expr, r#"root(3)(a^2) = a^(2//3)"#)?;
    Ok(())
}

#[test]
fn augenbit1_6_11() -> Result<()> {
    let expr = r#" <math> <mrow>
        <msubsup>
            <mrow></mrow>
            <mrow><mn>95</mn></mrow>
            <mrow><mn>238</mn></mrow>
        </msubsup>
        <mrow><mi mathvariant="normal">U</mi></mrow>
        </mrow></math>"#;
    test_from_braille("ASCIIMath", expr, r#"{::}_95^238U"#)?;
    // other braille: another way to write prescripts.
    test_from_braille("ASCIIMath", expr, r#"\ _(95)^(238)U"#)?;
    return Ok(());
}

#[test]
fn augenbit1_7_7() -> Result<()> {
    let expr = r#"<math><msub><mi>log</mi><mi>a</mi></msub><mi>x</mi></math>"#;
    test_from_braille("ASCIIMath", expr, r#"log_a x"#)?;
    Ok(())
}

#[test]
fn augenbit1_7_8() -> Result<()> {
    let expr = r#"<math><mi>lg</mi><mi>a</mi></math>"#;
    test_from_braille("ASCIIMath", expr, r#"lg a"#)?;
    Ok(())
}

#[test]
fn augenbit1_7_10() -> Result<()> {
    let expr = r#"<math><msup><mi>cos</mi><mn>2</mn></msup><mi>&#x3B2;</mi></math>"#;
    test_from_braille("ASCIIMath", expr, r#"cos^2 beta"#)?;
    Ok(())
}

#[test]
fn augenbit1_8_2() -> Result<()> {
    let expr = r#"<math><mi mathvariant="normal">&#x25B3;</mi><mi>A</mi><mi>B</mi><mi>C</mi></math>"#;
    test_from_braille("ASCIIMath", expr, r#"/_\ABC"#)?;
    Ok(())
}

#[test]
fn augenbit1_8_4() -> Result<()> {
    let expr = r#"<math><mi>&#x3B1;</mi><mo>,</mo><mi>&#x3B2;</mi><mo>,</mo><mi>&#x3B3;</mi><mo>,</mo><mi>&#x3B4;</mi><mo>,</mo><mi>&#x3B5;</mi></math>"#;
    test_from_braille("ASCIIMath", expr, r#"alpha, beta, gamma, delta, epsilon"#)?;
    Ok(())
}

#[test]
fn augenbit2_1_3() -> Result<()> {
    let expr = r#"<math> <munder> <mo movablelimits="true">lim</mo> <mrow> <mi>x</mi> <mo accent="false" stretchy="false">&#x2192;</mo> <msub><mi>x</mi><mn>0</mn></msub> </mrow> </munder> </math>"#;
    test_from_braille("ASCIIMath", expr, r#"lim_(x->x_0)"#)?;
    Ok(())
}

#[test]
fn augenbit2_1_4() -> Result<()> {
    let expr = r#"<math> <msup><mi>f</mi><mo>'</mo> </msup><mo>(</mo><mi>x</mi><mo>)</mo><mo>,</mo> <msup><mi>f</mi><mo>''</mo></msup><mo>(</mo><mi>x</mi><mo>)</mo> </math>"#;
    test_from_braille("ASCIIMath", expr, r#"f'(x), f''(x)"#)?;
    Ok(())
}

#[test]
fn augenbit2_2_2() -> Result<()> {
    // equivalent: the output test has a fraction with no line. ASCIIMath has the same text for a table with two rows.
    let expr = "<math><mrow><mo>(</mo><mtable><mtr><mtd><mi>n</mi></mtd></mtr><mtr><mtd><mi>k</mi></mtd></mtr></mtable><mo>)</mo></mrow></math>";
    test_from_braille("ASCIIMath", expr, r#"((n), (k))"#)?;
    return Ok(());
}

#[test]
fn augenbit2_3_2() -> Result<()> {
    let expr = r#"<math> <mover><mi>q</mi><mo stretchy="false">&#x2192;</mo></mover><mo>=</mo> <mfenced> <mtable columnspacing="1em"> <mtr><mtd><mo>&#x2212;</mo><mn>5</mn></mtd></mtr> <mtr><mtd><mn>0</mn><mo>,</mo><mn>5</mn></mtd></mtr> <mtr><mtd><mi>k</mi><mo>+</mo><mn>4</mn></mtd></mtr> </mtable> </mfenced></math>"#;
    test_from_braille_prefs("ASCIIMath", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, r#"vec q = ([-5], [0,5], [k+4])"#)?;
    Ok(())
}

#[test]
fn augenbit2_3_4() -> Result<()> {
    let expr = r#"<math> <mo>(</mo> <mtable columnspacing="1em" rowspacing="4pt"> <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd><mtd><mi>c</mi></mtd></mtr> <mtr><mtd><mi>d</mi></mtd><mtd><mi>e</mi></mtd><mtd><mi>f</mi></mtd></mtr> </mtable> <mo>)</mo> </math>"#;
    test_from_braille_prefs("ASCIIMath", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, r#"([a, b, c], [d, e, f])"#)?;
    Ok(())
}
