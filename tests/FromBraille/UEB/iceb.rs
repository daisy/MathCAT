// These tests have the braille and MathML of the tests with the same names in tests/braille/UEB/iceb.rs.
// `tests/from_braille_expected.rs` checks that they stay the same.
// Never change the MathML to what the parser gives. If braille can't show a difference, put an
// `// equivalent:` comment with the reason before the MathML.
#![allow(non_snake_case)]

use crate::common::*;
use anyhow::Result;

#[test]
fn bana_2_1() -> Result<()> {
    let expr = "<math><mn>6</mn><mo>=</mo><mn>1</mn><mo>×</mo><mn>2</mn><mo>×</mo><mn>3</mn>
                <mo>=</mo><mn>1</mn><mo>+</mo><mn>2</mn><mo>+</mo><mn>3</mn></math>";
    test_from_braille("UEB", expr, "⠼⠋⠀⠐⠶⠀⠼⠁⠐⠦⠼⠃⠐⠦⠼⠉⠀⠐⠶⠀⠼⠁⠐⠖⠼⠃⠐⠖⠼⠉")?;
    return Ok(());
}

#[test]
fn bana_5_1() -> Result<()> {
    let expr = "<math><mi>x</mi><mo>+</mo><mi>y</mi><mo>=</mo><mn>6</mn></math>";
    test_from_braille("UEB", expr, "⠭⠐⠖⠽⠀⠐⠶⠀⠼⠋")?;
    Ok(())
}

#[test]
fn bana_5_2() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup><mo>=</mo><mi>C</mi></math>";
    test_from_braille("UEB", expr, "⠭⠰⠔⠼⠃⠐⠖⠽⠔⠼⠃⠀⠐⠶⠀⠰⠠⠉")?;
    Ok(())
}

#[test]
fn bana_5_3() -> Result<()> {
    let expr = "<math><mfrac><mi>a</mi><mi>b</mi></mfrac><mo>+</mo><mfrac><mi>c</mi><mi>d</mi></mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠰⠷⠁⠨⠌⠃⠾⠐⠖⠷⠉⠨⠌⠙⠾")?;
    Ok(())
}

#[test]
fn bana_5_4() -> Result<()> {
    let expr = "<math><msup><mi>a</mi><mi>n</mi></msup><mo>×</mo><msup><mi>a</mi><mi>m</mi></msup><mo>=</mo>
                    <msup><mi>a</mi><mrow><mi>n</mi><mo>+</mo><mi>m</mi></mrow></msup></math>";
    test_from_braille("UEB", expr, "⠰⠰⠁⠔⠝⠐⠦⠁⠔⠍⠀⠐⠶⠀⠰⠰⠁⠔⠣⠝⠐⠖⠍⠜")?;
    // other braille: in a grade 1 passage, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠰⠁⠔⠝⠐⠦⠁⠔⠍⠀⠐⠶⠀⠁⠔⠣⠝⠐⠖⠍⠜⠰⠄")?;
    return Ok(());
}

#[test]
fn bana_5_5() -> Result<()> {
    let expr = "<math><msub><mi>log</mi><mn>2</mn></msub><mi>x</mi><mo>+</mo><mi>log</mi><mi>x</mi></math>";
    test_from_braille("UEB", expr, "⠇⠕⠛⠰⠢⠼⠃⠭⠐⠖⠇⠕⠛⠀⠰⠭")?;
    // input only: the example in the 2019 BANA guidance
    let expr = "<math><msub><mi>log</mi><mi>x</mi></msub><mi>y</mi></math>";
    test_from_braille("UEB", expr, "⠰⠰⠇⠕⠛⠢⠭⠽")?;
    return Ok(());
}

#[test]
fn bana_5a_1() -> Result<()> {
    let expr = "<math><msup><mn>100</mn><mo>°</mo></msup><mi>F</mi></math>";
    test_from_braille("UEB", expr, "⠼⠁⠚⠚⠘⠚⠠⠋")?;
    return Ok(());
}

#[test]
fn bana_5a_1_baseline() -> Result<()> {
    // equivalent: the degree sign is on the baseline in the output test. The braille is the same as for bana_5a_1.
    let expr = "<math><msup><mn>100</mn><mo>°</mo></msup><mi>F</mi></math>";
    test_from_braille("UEB", expr, "⠼⠁⠚⠚⠘⠚⠠⠋")?;
    return Ok(());
}

#[test]
fn bana_5a_2() -> Result<()> {
    let expr = "<math><mn>25</mn><mo>&#xA0;</mo><msup><mi class='MathML-unit'>km</mi><mn>2</mn></msup></math>";
    test_from_braille("UEB", expr, "⠼⠃⠑⠀⠅⠍⠰⠔⠼⠃")?;
    Ok(())
}

#[test]
fn bana_5a_2_mtext() -> Result<()> {
    let expr = "<math><mn>25</mn><mo>&#xA0;</mo><msup><mtext class='MathML-unit'>km</mtext><mn>2</mn></msup></math>";
    test_from_braille("UEB", expr, "⠼⠃⠑⠀⠅⠍⠰⠔⠼⠃")?;
    Ok(())
}

#[test]
fn bana_5a_3() -> Result<()> {
    let expr = "<math><mn>6</mn><mo>&#xA0;</mo><mi class='MathML-unit'>m</mi><mo>&#xA0;</mo> <msup><mi class='MathML-unit'>s</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup></math>";
    test_from_braille("UEB", expr, "⠼⠋⠀⠰⠍⠀⠰⠰⠎⠔⠣⠐⠤⠼⠁⠜")?;
    Ok(())
}

#[test]
fn bana_6_1() -> Result<()> {
    let expr = "<math><mi>x</mi><mo>+</mo><mi>y</mi><mo>=</mo><mi>z</mi>
                        <mo>=</mo><msup><mi>t</mi><mn>2</mn></msup><mo>.</mo></math>";
    test_from_braille("UEB", expr, "⠭⠐⠖⠽⠀⠐⠶⠀⠰⠵⠀⠐⠶⠀⠞⠰⠔⠼⠃⠲")?;
    // other braille: in a grade 1 passage, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠰⠭⠐⠖⠽⠀⠐⠶⠀⠵⠀⠐⠶⠀⠞⠔⠼⠃⠲⠰⠄")?;
    return Ok(());
}

#[test]
fn bana2026_2_2() -> Result<()> {
    // BANA 2026 Ex 2-2: spaced operation signs for beginning readers
    // equivalent: the _ is an mo in the output test. Braille has the same cells for an mi, as in omission_3_6_2.
    let expr = "<math><mn>6</mn><mo>-</mo><mn>3</mn><mo>=</mo><mi>_</mi></math>";
    test_from_braille_prefs("UEB", vec![("UseSpacesAroundAllOperators", "true")], expr, "⠼⠋⠀⠐⠤⠀⠼⠉⠀⠐⠶⠀⠨⠤")?;
    return Ok(());
}

#[test]
fn bana2026_5_2() -> Result<()> {
    // BANA 2026 Ex 5-2: words with contractions in a technical expression
    let expr = "<math><mtext>Surface area</mtext><mo>=</mo><mn>2</mn><mi>l</mi><mi>h</mi><mo>+</mo><mn>2</mn><mi>l</mi><mi>w</mi><mo>+</mo><mn>2</mn><mi>w</mi><mi>h</mi></math>";
    test_from_braille("UEB", expr, "⠠⠎⠥⠗⠋⠁⠉⠑⠀⠜⠑⠁⠀⠐⠶⠀⠼⠃⠇⠓⠐⠖⠼⠃⠇⠺⠐⠖⠼⠃⠺⠓")?;
    return Ok(());
}

#[test]
fn bana2026_5_3() -> Result<()> {
    // BANA 2026 Ex 5-3
    let expr = "<math><mi>NaCl</mi><mo>+</mo><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi></math>";
    test_from_braille("UEB", expr, "⠠⠝⠁⠠⠉⠇⠐⠖⠠⠓⠰⠢⠼⠃⠠⠕")?;
    return Ok(());
}

#[test]
fn bana2026_5_4() -> Result<()> {
    // BANA 2026 Ex 5-4
    let expr = "<math><mfrac><mrow><mn>5</mn><msup><mi>x</mi><mn>2</mn></msup></mrow><mrow><msup><mi>y</mi><mn>3</mn></msup><mi>z</mi></mrow></mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠷⠼⠑⠭⠔⠼⠃⠨⠌⠽⠔⠼⠉⠵⠾")?;
    return Ok(());
}

#[test]
fn bana2026_5_5() -> Result<()> {
    // BANA 2026 Ex 5-5: 1×3 matrix and column (linearized like other matrix_* tests)
    let expr = r#"<math>
      <mrow><mo>(</mo><mtable><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd><mtd><mi>c</mi></mtd></mtr></mtable><mo>)</mo></mrow>
      <mrow><mo>(</mo><mtable>
        <mtr><mtd><mo>-</mo><mn>1</mn></mtd></mtr>
        <mtr><mtd><mn>2</mn></mtd></mtr>
        <mtr><mtd><mo>-</mo><mn>3</mn></mtd></mtr>
      </mtable><mo>)</mo></mrow>
    </math>"#;
    test_from_braille("UEB", expr, "⠠⠐⠣⠁⠀⠰⠃⠀⠉⠠⠐⠜⠠⠐⠣⠐⠤⠼⠁⠠⠐⠜⠸⠀⠠⠐⠣⠼⠃⠠⠐⠜⠸⠀⠠⠐⠣⠐⠤⠼⠉⠠⠐⠜")?;
    return Ok(());
}

#[test]
fn bana2026_5_6() -> Result<()> {
    // BANA 2026 Ex 5-6: a 2×2 matrix in square brackets
    let expr = r#"<math>
      <mrow><mo>[</mo><mtable>
        <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr>
        <mtr><mtd><mo>-</mo><mi>x</mi></mtd><mtd><mn>2</mn><mi>y</mi></mtd></mtr>
      </mtable><mo>]</mo></mrow>
    </math>"#;
    test_from_braille("UEB", expr, "⠠⠨⠣⠁⠀⠃⠠⠨⠜⠸⠀⠠⠨⠣⠐⠤⠭⠀⠼⠃⠽⠠⠨⠜")?;
    return Ok(());
}

#[test]
fn bana2026_5_9_slope() -> Result<()> {
    // BANA 2026 Ex 5-9 (math fragments): slope 3/5 and parallel lines l₁ ∥ l₂
    let expr = "<math><msub><mi>l</mi><mn>1</mn></msub><mo>∥</mo><msub><mi>l</mi><mn>2</mn></msub></math>";
    test_from_braille("UEB", expr, "⠇⠰⠢⠼⠁⠀⠼⠇⠀⠇⠰⠢⠼⠃")?;
    return Ok(());
}

#[test]
fn bana2026_5_11() -> Result<()> {
    // BANA 2026 Ex 5-11
    let expr = "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠰⠷⠁⠨⠌⠃⠾")?;
    return Ok(());
}

#[test]
fn bana2026_5_12() -> Result<()> {
    // BANA 2026 Ex 5-12: vector AB with arrow
    let expr = "<math><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo>→</mo></mover></math>";
    test_from_braille("UEB", expr, "⠰⠰⠣⠠⠠⠁⠃⠜⠘⠱")?;
    return Ok(());
}

#[test]
fn bana2026_5_13() -> Result<()> {
    // BANA 2026 Ex 5-13
    let expr = "<math><msup><mi>x</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup><mo>=</mo><mfrac><mn>1</mn><mi>x</mi></mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠰⠭⠔⠣⠐⠤⠼⠁⠜⠀⠐⠶⠀⠰⠷⠼⠁⠨⠌⠭⠾")?;
    return Ok(());
}

#[test]
fn bana2026_5_15() -> Result<()> {
    // BANA 2026 Ex 5-15: all-caps print uses capital passage (⠠⠠⠠ … ⠠⠄) inside G1 passage
    let expr = "<math><mi>P</mi><mo>=</mo><mi>V</mi><mi>I</mi><mo>=</mo><msup><mi>I</mi><mn>2</mn></msup><mi>R</mi><mo>=</mo><mfrac><msup><mi>V</mi><mn>2</mn></msup><mi>R</mi></mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠠⠠⠠⠏⠀⠐⠶⠀⠧⠊⠀⠐⠶⠀⠊⠔⠼⠃⠗⠀⠐⠶⠀⠷⠧⠔⠼⠃⠨⠌⠗⠾⠠⠄⠰⠄")?;
    return Ok(());
}

#[test]
fn bana2026_5_16() -> Result<()> {
    // BANA 2026 Ex 5-16: CaCO₃ ⇄ CaO + CO₂
    let expr = "<math><mi mathvariant='normal'>Ca</mi><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>O</mi><mn>3</mn></msub>
            <mo>⇄</mo>
            <mi mathvariant='normal'>Ca</mi><mi mathvariant='normal'>O</mi><mo>+</mo>
            <mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>O</mi><mn>2</mn></msub></math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠠⠉⠁⠠⠉⠠⠕⠢⠼⠉⠀⠳⠕⠻⠳⠪⠀⠠⠉⠁⠠⠕⠐⠖⠠⠉⠠⠕⠢⠼⠃⠰⠄")?;
    return Ok(());
}

#[test]
fn bana2026_7_1() -> Result<()> {
    // BANA 2026 Ex 7-1: V = lim Δx→0 Σ f(xᵢ)Δx (single-line)
    let expr = r#"<math><mi>V</mi><mo>=</mo>
      <munder><mi>lim</mi><mrow><mi>Δ</mi><mi>x</mi><mo>→</mo><mn>0</mn></mrow></munder>
      <munder><mo>∑</mo><mi>i</mi></munder>
      <mi>f</mi><mo>(</mo><msub><mi>x</mi><mi>i</mi></msub><mo>)</mo><mi>Δ</mi><mi>x</mi>
    </math>"#;
    test_from_braille("UEB", expr, "⠰⠠⠧⠀⠐⠶⠀⠰⠰⠇⠊⠍⠨⠢⠣⠠⠨⠙⠭⠳⠕⠼⠚⠜⠠⠨⠎⠨⠢⠊⠋⠐⠣⠭⠢⠊⠐⠜⠠⠨⠙⠭")?;
    return Ok(());
}

#[test]
fn bana2026_7_2() -> Result<()> {
    // BANA 2026 Ex 7-2: first step of radical simplification chain
    let expr = r#"<math><mi>x</mi><mo>=</mo>
      <mfrac><mrow><msqrt><mrow><mn>36</mn><mo>-</mo><mn>4</mn><mo>(</mo><mn>9</mn><mo>)</mo><mo>+</mo><mn>3</mn><mo>(</mo><mn>12</mn><mo>)</mo></mrow></msqrt></mrow><mn>18</mn></mfrac>
    </math>"#;
    test_from_braille("UEB", expr, "⠰⠭⠀⠐⠶⠀⠰⠰⠷⠩⠼⠉⠋⠐⠤⠼⠙⠐⠣⠼⠊⠐⠜⠐⠖⠼⠉⠐⠣⠼⠁⠃⠐⠜⠬⠨⠌⠼⠁⠓⠾")?;
    return Ok(());
}

#[test]
fn bana2026_7_3() -> Result<()> {
    // BANA 2026 Ex 7-3: x = 54+7−111×2+8,000+1,000−42
    let expr = r#"<math><mi>x</mi><mo>=</mo>
      <mn>54</mn><mo>+</mo><mn>7</mn><mo>−</mo><mn>111</mn><mo>×</mo><mn>2</mn><mo>+</mo><mn>8,000</mn><mo>+</mo><mn>1,000</mn><mo>−</mo><mn>42</mn>
    </math>"#;
    test_from_braille("UEB", expr, "⠰⠭⠀⠐⠶⠀⠼⠑⠙⠐⠖⠼⠛⠐⠤⠼⠁⠁⠁⠐⠦⠼⠃⠐⠖⠼⠓⠂⠚⠚⠚⠐⠖⠼⠁⠂⠚⠚⠚⠐⠤⠼⠙⠃")?;
    return Ok(());
}

#[test]
fn cap_1_6_1() -> Result<()> {
    let expr = "<math>
        <mi mathvariant='normal'>A</mi>
        <mi mathvariant='normal'>B</mi>
        <mi mathvariant='normal'>C</mi>
        <mi mathvariant='normal'>D</mi></math>";
    test_from_braille("UEB", expr, "⠠⠠⠁⠃⠉⠙")?;
    return Ok(());
}

#[test]
fn cap_1_6_1_separate() -> Result<()> {
    let expr = "<math> <mi mathvariant='normal'>A</mi> <mi mathvariant='normal'>B</mi> <mi mathvariant='normal'>C</mi> <mi mathvariant='normal'>D</mi></math>";
    test_from_braille("UEB", expr, "⠠⠠⠁⠃⠉⠙")?;
    Ok(())
}

#[test]
fn cap_1_6_2() -> Result<()> {
    let expr = "<math><mi>V</mi><mo>=</mo><mi>I</mi><mi>R</mi></math>";
    test_from_braille("UEB", expr, "⠰⠠⠧⠀⠐⠶⠀⠠⠠⠊⠗")?;
    Ok(())
}

#[test]
fn cap_1_6_4() -> Result<()> {
    let expr = "<math><mi>A</mi><msup><mi>B</mi><mn>2</mn></msup></math>";
    test_from_braille("UEB", expr, "⠠⠠⠁⠃⠰⠔⠼⠃")?;
    Ok(())
}

#[test]
fn grade1_1_7_1() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>-</mo><mn>2</mn> <mfrac bevelled='true'><mn>1</mn><mn>2</mn></mfrac ><mo>=</mo></math>";
    test_from_braille("UEB", expr, "⠼⠉⠐⠤⠼⠃⠼⠁⠌⠃⠀⠐⠶")?;
    Ok(())
}

#[test]
fn grade1_1_7_2() -> Result<()> {
    let expr = "<math><mi>y</mi><mo>=</mo><mi>x</mi><mo>+</mo><mn>4</mn><mi>c</mi></math>";
    test_from_braille("UEB", expr, "⠰⠽⠀⠐⠶⠀⠭⠐⠖⠼⠙⠰⠉")?;
    Ok(())
}

#[test]
fn grade1_1_7_3_1() -> Result<()> {
    let expr = "<math>
        <mn>3</mn><mi>x</mi><mo>−</mo><mn>4</mn><mi>y</mi><mo>+</mo>
        <msup><mi>y</mi><mn>2</mn></msup>
        <mo>=</mo>
        <msup><mi>x</mi><mn>2</mn></msup>
    </math>";
    test_from_braille("UEB", expr, "⠼⠉⠭⠐⠤⠼⠙⠽⠐⠖⠽⠔⠼⠃⠀⠐⠶⠀⠭⠰⠔⠼⠃")?;
    return Ok(());
}

#[test]
fn grade1_1_7_3_2() -> Result<()> {
    let expr = "<math> <mfrac> <mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>2</mn><mi>x</mi></mrow> <mrow><mn>1</mn><mo>+</mo><msup><mi>x</mi><mn>2</mn></msup></mrow> </mfrac><mo>=</mo><mn>1</mn> </math>";
    test_from_braille("UEB", expr, "⠰⠰⠷⠭⠔⠼⠃⠐⠖⠼⠃⠭⠨⠌⠼⠁⠐⠖⠭⠔⠼⠃⠾⠀⠐⠶⠀⠼⠁")?;
    Ok(())
}

#[test]
fn grade1_1_7_4() -> Result<()> {
    let expr = "<math><msqrt>
            <mo>(</mo><mi>y</mi><mo>−</mo><msup><mi>x</mi><mn>2</mn></msup><mo>)</mo>
        </msqrt></math>";
    test_from_braille("UEB", expr, "⠰⠰⠩⠐⠣⠽⠐⠤⠭⠔⠼⠃⠐⠜⠬")?;
    return Ok(());
}

#[test]
fn grade1_1_7_3_a_1() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup></math>";
    test_from_braille("UEB", expr, "⠭⠰⠔⠼⠃")?;
    return Ok(());
}

#[test]
fn grade1_1_7_3_a_2() -> Result<()> {
    let expr = "<math><mi>x</mi><mo>→</mo><mi>∞</mi></math>";
    test_from_braille("UEB", expr, "⠰⠭⠀⠰⠳⠕⠀⠼⠿")?;
    return Ok(());
}

#[test]
fn grade1_1_7_3_a_3() -> Result<()> {
    let expr = "<math><mfrac><mi>x</mi><mi>y</mi></mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠰⠷⠭⠨⠌⠽⠾")?;
    return Ok(());
}

#[test]
fn grade1_1_7_3_b_1() -> Result<()> {
    let expr = "<math><msub><mi>x</mi><mi>a</mi></msub><mo>=</mo><msub><mi>x</mi><mi>b</mi></msub>
                <mo>=</mo><msub><mi>x</mi><mi>c</mi></msub></math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠭⠢⠁⠀⠐⠶⠀⠭⠢⠃⠀⠐⠶⠀⠭⠢⠉⠰⠄")?;
    return Ok(());
}

#[test]
fn grade1_1_7_3_b_2() -> Result<()> {
    let expr = "<math><mi>y</mi><mo>=</mo><msup><mi>x</mi><mn>2</mn></msup><mo>-</mo><mn>4</mn><mo>;</mo>
                <mo>&#xA0;</mo><mi>y</mi><mo>=</mo><msup><mi>x</mi><mn>2</mn></msup><mo>-</mo><mn>2</mn><mi>x</mi><mo>;</mo>
                <mo>&#xA0;</mo><mi>y</mi><mo>=</mo><mi>x</mi><mo>-</mo><msup><mi>x</mi><mn>2</mn></msup><mo>.</mo></math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠽⠀⠐⠶⠀⠭⠔⠼⠃⠐⠤⠼⠙⠆⠀⠽⠀⠐⠶⠀⠭⠔⠼⠃⠐⠤⠼⠃⠭⠆⠀⠽⠀⠐⠶⠀⠭⠐⠤⠭⠔⠼⠃⠲⠰⠄")?;
    return Ok(());
}

#[test]
fn grade1_1_7_4_1() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup><mo>-</mo><mi>x</mi><mo>-</mo><mn>2</mn>
                <mo>=</mo><mn>0</mn></math>";
    test_from_braille("UEB", expr, "⠭⠰⠔⠼⠃⠐⠤⠭⠐⠤⠼⠃⠀⠐⠶⠀⠼⠚")?;
    return Ok(());
}

#[test]
fn grade1_1_7_4_2() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup><mo>-</mo><mn>4</mn><mi>x</mi><mo>-</mo><mn>3</mn>
                <mo>=</mo><mn>0</mn></math>";
    test_from_braille("UEB", expr, "⠭⠰⠔⠼⠃⠐⠤⠼⠙⠭⠐⠤⠼⠉⠀⠐⠶⠀⠼⠚")?;
    return Ok(());
}

#[test]
fn grade1_1_7_4_3() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup><mo>-</mo><mn>1</mn><mo>=</mo><mn>0</mn></math>";
    test_from_braille("UEB", expr, "⠭⠰⠔⠼⠃⠐⠤⠼⠁⠀⠐⠶⠀⠼⠚")?;
    return Ok(());
}

#[test]
fn grade1_1_7_5_b() -> Result<()> {
    let expr = "<math><msub><mtext>luminosity</mtext><mtext>sun</mtext></msub></math>";
    test_from_braille("UEB", expr, "⠇⠥⠍⠔⠕⠎⠰⠽⠰⠰⠢⠣⠎⠥⠝⠜")?;
    return Ok(());
}

#[test]
fn grade1_1_7_5_c() -> Result<()> {
    let expr = "<math><mtext>speed</mtext><mo>=</mo>
                <mfrac><mtext>distance</mtext><mtext>time</mtext></mfrac><mo>=</mo>
                <mfrac><mrow><mn>30,000</mn><mo>&#xA0;</mo><mi class='MathML-unit'>m</mi></mrow>
                       <mrow><mn>60</mn><mo>&#xA0;</mo><mi class='MathML-unit'>s</mi></mrow></mfrac><mo>=</mo>
                <mn>500</mn><mo>&#xA0;</mo><mi class='MathML-unit'>m</mi><mo>/</mo><mi class='MathML-unit'>s</mi></math>";
    test_from_braille("UEB", expr, "⠎⠏⠑⠫⠀⠐⠶⠀⠰⠰⠰⠷⠙⠊⠎⠞⠁⠝⠉⠑⠨⠌⠞⠊⠍⠑⠾⠀⠐⠶⠀⠷⠼⠉⠚⠂⠚⠚⠚⠀⠍⠨⠌⠼⠋⠚⠀⠎⠾⠀⠐⠶⠀⠼⠑⠚⠚⠀⠍⠸⠌⠎⠰⠄")?;
    return Ok(());
}

#[test]
fn grade1_1_7_5_c_unit() -> Result<()> {
    // equivalent: the units have data-intent-property=':unit:' in the output test. Braille does not show that m and s are units.
    let expr = "<math><mtext>speed</mtext><mo>=</mo>
                <mfrac><mtext>distance</mtext><mtext>time</mtext></mfrac><mo>=</mo>
                <mfrac><mrow><mn>30,000</mn><mo>&#xA0;</mo><mi>m</mi></mrow>
                       <mrow><mn>60</mn><mo>&#xA0;</mo><mi>s</mi></mrow></mfrac><mo>=</mo>
                <mn>500</mn><mo>&#xA0;</mo><mi>m</mi><mo>/</mo><mi>s</mi></math>";
    test_from_braille("UEB", expr, "⠎⠏⠑⠫⠀⠐⠶⠀⠰⠰⠰⠷⠙⠊⠎⠞⠁⠝⠉⠑⠨⠌⠞⠊⠍⠑⠾⠀⠐⠶⠀⠷⠼⠉⠚⠂⠚⠚⠚⠀⠍⠨⠌⠼⠋⠚⠀⠎⠾⠀⠐⠶⠀⠼⠑⠚⠚⠀⠍⠸⠌⠎⠰⠄")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_1() -> Result<()> {
    let expr = "<math><mi>y</mi><mo>=</mo><mi>x</mi></math>";
    test_from_braille("UEB", expr, "⠰⠽⠀⠐⠶⠀⠰⠭")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_2() -> Result<()> {
    let expr = "<math><msqrt><mn>25</mn></msqrt><mo>=</mo><mn>5</mn></math>";
    test_from_braille("UEB", expr, "⠰⠩⠼⠃⠑⠬⠀⠐⠶⠀⠼⠑")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_3() -> Result<()> {
    let expr = "<math><msqrt><mi>x</mi></msqrt><mo>=</mo><mn>7</mn></math>";
    test_from_braille("UEB", expr, "⠰⠰⠩⠭⠬⠀⠐⠶⠀⠼⠛")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_4() -> Result<()> {
    let expr = "<math><mi class='MathML-unit'>m</mi><msup><mi class='MathML-unit'>s</mi>
                <mrow><mo>-</mo><mn>1</mn></mrow></msup></math>";
    test_from_braille("UEB", expr, "⠰⠰⠍⠎⠔⠣⠐⠤⠼⠁⠜")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_4_unit() -> Result<()> {
    // equivalent: the units have data-intent-property=':unit:' in the output test. Braille does not show that m and s are units.
    let expr = "<math><mi>m</mi><msup><mi>s</mi>
                <mrow><mo>-</mo><mn>1</mn></mrow></msup></math>";
    test_from_braille("UEB", expr, "⠰⠰⠍⠎⠔⠣⠐⠤⠼⠁⠜")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_5() -> Result<()> {
    let expr = "<math><mi>y</mi><mo>=</mo><mfrac><mi>x</mi><mn>2</mn></mfrac></math>";
    // GTM 1.7.9 (July 2025): one symbol indicator; numeric mode covers the closer.
    test_from_braille("UEB", expr, "⠰⠽⠀⠐⠶⠀⠰⠷⠭⠨⠌⠼⠃⠾")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_6() -> Result<()> {
    let expr = "<math><mi>y</mi><mo>=</mo><mfrac><msup><mi>x</mi><mn>2</mn></msup><mn>2</mn></mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠽⠀⠐⠶⠀⠰⠰⠷⠭⠔⠼⠃⠨⠌⠼⠃⠾")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_7() -> Result<()> {
    let expr = "<math><mfrac><mi>x</mi><mi>y</mi></mfrac><mo>=</mo><mfrac><mi>c</mi><mi>d</mi></mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠰⠷⠭⠨⠌⠽⠾⠀⠐⠶⠀⠰⠰⠷⠉⠨⠌⠙⠾")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_8() -> Result<()> {
    let expr = "<math><mo>(</mo><mi>x</mi><mo>,</mo><mi>y</mi><mo>)</mo></math>";
    test_from_braille("UEB", expr, "⠐⠣⠰⠭⠂⠀⠰⠽⠐⠜")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_9() -> Result<()> {
    let expr = "<math><mo>(</mo><msub><mi>x</mi><mi>i</mi></msub><mo>,</mo><msub><mi>y</mi><mi>i</mi></msub><mo>)</mo></math>";
    test_from_braille("UEB", expr, "⠐⠣⠭⠰⠢⠊⠂⠀⠽⠰⠢⠊⠐⠜")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_10() -> Result<()> {
    let expr = "<math><mo>(</mo><msubsup><mi>x</mi><mi>i</mi><mn>2</mn></msubsup><mo>,</mo>
                <msubsup><mi>y</mi><mi>i</mi><mn>2</mn></msubsup><mo>)</mo></math>";
    test_from_braille("UEB", expr, "⠰⠰⠐⠣⠭⠢⠊⠔⠼⠃⠂⠀⠰⠰⠽⠢⠊⠔⠼⠃⠐⠜")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_11() -> Result<()> {
    let expr = "<math><mover><mi mathvariant='normal'>B</mi><mo>¯</mo></mover></math>";
    test_from_braille("UEB", expr, "⠠⠃⠰⠱")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_12() -> Result<()> {
    let expr = "<math><mover><mi mathvariant='normal'>M</mi><mo>↔</mo></mover></math>";
    test_from_braille("UEB", expr, "⠠⠍⠨⠔⠰⠳⠺⠗⠕")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_13() -> Result<()> {
    let expr = "<math><mover><mrow><mi mathvariant='normal'>A</mi><mi mathvariant='normal'>Z</mi></mrow>
                <mo>↔</mo></mover></math>";
    test_from_braille("UEB", expr, "⠰⠰⠣⠠⠠⠁⠵⠜⠨⠔⠳⠺⠗⠕")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_14() -> Result<()> {
    let expr = "<math><msubsup><mrow/><mn>13</mn><mn>27</mn></msubsup><mi>Al</mi></math>";
    test_from_braille("UEB", expr, "⠰⠢⠼⠁⠉⠔⠼⠃⠛⠠⠁⠇")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_15() -> Result<()> {
    let expr = "<math><msup><mi mathvariant='normal'>O</mi><mrow><mn>2</mn><mo>-</mo></mrow></msup></math>";
    test_from_braille("UEB", expr, "⠰⠰⠠⠕⠔⠣⠼⠃⠐⠤⠜")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_16() -> Result<()> {
    let expr = "<math><mn>2</mn><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
                <mo>(</mo><mi>g</mi><mo>)</mo><mo>+</mo>
                <msub><mi mathvariant='normal'>O</mi><mn>2</mn></msub>
                <mo>(</mo><mi>g</mi><mo>)</mo><mo>→</mo>
                <mn>2</mn><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
                <mi mathvariant='normal'>O</mi><mo>(</mo><mi>l</mi><mo>)</mo></math>";
    test_from_braille("UEB", expr, "⠼⠃⠠⠓⠢⠼⠃⠐⠣⠛⠐⠜⠐⠖⠠⠕⠢⠼⠃⠐⠣⠛⠐⠜⠀⠰⠳⠕⠀⠼⠃⠠⠓⠢⠼⠃⠠⠕⠐⠣⠇⠐⠜")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_17() -> Result<()> {
    let expr = "<math><mi>y</mi><mo>=</mo><mi>m</mi><mi>x</mi><mo>+</mo><mi>c</mi></math>";
    test_from_braille("UEB", expr, "⠰⠽⠀⠐⠶⠀⠍⠭⠐⠖⠉")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_18() -> Result<()> {
    let expr = "<math><mi>A</mi><mo>=</mo><mi>π</mi><msup><mi>r</mi><mn>2</mn></msup></math>";
    test_from_braille("UEB", expr, "⠠⠁⠀⠐⠶⠀⠨⠏⠗⠰⠔⠼⠃")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_19() -> Result<()> {
    let expr = "<math><mi>E</mi><mo>=</mo><mi>m</mi><msup><mi>c</mi><mn>2</mn></msup></math>";
    test_from_braille("UEB", expr, "⠰⠠⠑⠀⠐⠶⠀⠍⠉⠰⠔⠼⠃")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_20() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup><mo>-</mo><mn>2</mn><mi>x</mi><mo>+</mo><mn>1</mn>
                <mo>=</mo><msup><mrow><mo>(</mo><mi>x</mi><mo>-</mo><mn>1</mn><mo>)</mo></mrow><mn>2</mn></msup></math>";
    test_from_braille("UEB", expr, "⠭⠰⠔⠼⠃⠐⠤⠼⠃⠭⠐⠖⠼⠁⠀⠐⠶⠀⠐⠣⠭⠐⠤⠼⠁⠐⠜⠔⠼⠃")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_21() -> Result<()> {
    let expr = "<math><msub><mi>x</mi><mi>n</mi></msub><mo>=</mo><mn>1</mn><mo>+</mo>
                <mfrac><mrow><mo>-</mo><msup><mn>1</mn><mi>n</mi></msup></mrow><mi>n</mi></mfrac></math>";
    test_from_braille("UEB", expr, "⠭⠰⠢⠝⠀⠐⠶⠀⠼⠁⠐⠖⠷⠐⠤⠼⠁⠔⠝⠨⠌⠝⠾")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_22() -> Result<()> {
    let expr = "<math><msub><mi>x</mi><mi>n</mi></msub><mo>=</mo>
                <mfrac><msup><mn>2</mn><mi>n</mi></msup><msup><mi>n</mi><mn>2</mn></msup></mfrac></math>";
    test_from_braille("UEB", expr, "⠭⠰⠢⠝⠀⠐⠶⠀⠰⠷⠼⠃⠔⠝⠨⠌⠝⠔⠼⠃⠾")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_24() -> Result<()> {
    let expr = "<math><mi>x</mi><msqrt><mi>sin</mi><mi>θ</mi></msqrt></math>";
    test_from_braille("UEB", expr, "⠰⠰⠭⠩⠎⠊⠝⠨⠹⠬")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_25() -> Result<()> {
    let expr = "<math><msup><mtext>Version</mtext><mrow><mn>1</mn><mi>b</mi></mrow></msup></math>";
    test_from_braille("UEB", expr, "⠠⠧⠻⠨⠝⠰⠰⠔⠣⠼⠁⠰⠃⠜")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_26() -> Result<()> {
    let expr = "<math><mi>W</mi><mo>=</mo><mi>F</mi><mi>s</mi></math>";
    test_from_braille("UEB", expr, "⠰⠠⠺⠀⠐⠶⠀⠠⠋⠎")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_27() -> Result<()> {
    let expr = "<math><mtext>work</mtext><mo>=</mo><mtext>force</mtext><mo>×</mo><mtext>distance</mtext></math>";
    test_from_braille("UEB", expr, "⠐⠺⠀⠐⠶⠀⠿⠉⠑⠐⠦⠙⠊⠌⠨⠑")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_28() -> Result<()> {
    let expr = "<math><mo>∴</mo><mtext>force</mtext><mo>=</mo>
                <mfrac><mtext>work</mtext><mtext>distance</mtext></mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠠⠡⠀⠿⠉⠑⠀⠐⠶⠀⠰⠷⠐⠺⠨⠌⠙⠊⠌⠨⠑⠰⠾")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_29() -> Result<()> {
    let expr = "<math><mtext>acceleration</mtext><mo>=</mo>
                <mfrac><mrow><mi mathvariant='normal'>Δ</mi><mtext>speed</mtext></mrow>
                       <mrow><mi mathvariant='normal'>Δ</mi><mtext>time</mtext></mrow></mfrac></math>";
    test_from_braille("UEB", expr, "⠁⠒⠑⠇⠻⠁⠰⠝⠀⠐⠶⠀⠰⠷⠠⠨⠙⠎⠏⠑⠫⠨⠌⠠⠨⠙⠐⠞⠰⠾")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_30() -> Result<()> {
    let expr = "<math><mtext>frequency</mtext><mo>=</mo><mfrac><mn>1</mn><mtext>time</mtext></mfrac></math>";
    test_from_braille("UEB", expr, "⠋⠗⠑⠟⠥⠢⠉⠽⠀⠐⠶⠀⠰⠷⠼⠁⠨⠌⠞⠊⠍⠑⠾")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_31() -> Result<()> {
    let expr = "<math><mtext>frequency</mtext><mo>=</mo><mn>1</mn><mo>/</mo><mtext>time</mtext></math>";
    test_from_braille("UEB", expr, "⠋⠗⠑⠟⠥⠢⠉⠽⠀⠐⠶⠀⠼⠁⠸⠌⠞⠊⠍⠑")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_32() -> Result<()> {
    let expr = "<math><msub><mi>V</mi><mtext>cone</mtext></msub><mo>=</mo>
                <mfrac><mn>1</mn><mn>3</mn></mfrac><mi>π</mi>
                <msup><mi>r</mi><mn>2</mn></msup><mi>h</mi></math>";
    test_from_braille("UEB", expr, "⠰⠰⠠⠧⠢⠣⠉⠕⠝⠑⠜⠀⠐⠶⠀⠼⠁⠌⠉⠨⠏⠗⠔⠼⠃⠰⠓")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_33() -> Result<()> {
    let expr = "<math><mi>V</mi><mo>=</mo><mo>∫</mo><mi>π</mi>
                <msup><mi>y</mi><mn>2</mn></msup><mi>d</mi><mi>x</mi></math>";
    test_from_braille("UEB", expr, "⠰⠠⠧⠀⠐⠶⠀⠰⠰⠮⠨⠏⠽⠔⠼⠃⠰⠙⠭")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_34() -> Result<()> {
    let expr = "<math><mtext>period</mtext><mo>=</mo><mn>2</mn><mi>π</mi>
                <msqrt><mfrac>
                    <mrow><mi>l</mi><mi>cos</mi><mi>α</mi></mrow>
                    <mi>g</mi>
                </mfrac></msqrt></math>";
    test_from_braille("UEB", expr, "⠏⠻⠊⠕⠙⠀⠐⠶⠀⠼⠃⠨⠏⠩⠷⠇⠀⠰⠰⠉⠕⠎⠨⠁⠨⠌⠛⠾⠬")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_35() -> Result<()> {
    let expr = "<math><mtext>Assume</mtext><mo>&#xA0;</mo><mi>g</mi><mo>=</mo><mn>9.81</mn><mo>&#xA0;</mo>
                <mi class='MathML-unit'>m</mi><msup><mi class='MathML-unit'>s</mi>
                <mrow><mo>-</mo><mn>2</mn></mrow></msup></math>";
    test_from_braille("UEB", expr, "⠠⠁⠎⠎⠥⠍⠑⠀⠰⠛⠀⠐⠶⠀⠼⠊⠲⠓⠁⠀⠰⠰⠍⠎⠔⠣⠐⠤⠼⠃⠜")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_35_unit() -> Result<()> {
    // equivalent: the units have data-intent-property=':unit:' in the output test. Braille does not show that m and s are units.
    let expr = "<math><mtext>Assume</mtext><mo>&#xA0;</mo><mi>g</mi><mo>=</mo><mn>9.81</mn><mo>&#xA0;</mo>
                <mi>m</mi><msup><mi>s</mi>
                <mrow><mo>-</mo><mn>2</mn></mrow></msup></math>";
    test_from_braille("UEB", expr, "⠠⠁⠎⠎⠥⠍⠑⠀⠰⠛⠀⠐⠶⠀⠼⠊⠲⠓⠁⠀⠰⠰⠍⠎⠔⠣⠐⠤⠼⠃⠜")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_36() -> Result<()> {
    let expr = "<math><msub><mi>v</mi><mn>1</mn></msub><mo>=</mo><mi>x</mi><mo>&#xA0;</mo>
                <mi class='MathML-unit'>m</mi><msup><mi class='MathML-unit'>s</mi>
                <mrow><mo>-</mo><mn>1</mn></mrow></msup></math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠧⠢⠼⠁⠀⠐⠶⠀⠭⠀⠍⠎⠔⠣⠐⠤⠼⠁⠜⠰⠄")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_36_unit() -> Result<()> {
    // equivalent: the units have data-intent-property=':unit:' in the output test. Braille does not show that m and s are units.
    let expr = "<math><msub><mi>v</mi><mn>1</mn></msub><mo>=</mo><mi>x</mi><mo>&#xA0;</mo>
                <mi>m</mi><msup><mi>s</mi>
                <mrow><mo>-</mo><mn>1</mn></mrow></msup></math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠧⠢⠼⠁⠀⠐⠶⠀⠭⠀⠍⠎⠔⠣⠐⠤⠼⠁⠜⠰⠄")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_37() -> Result<()> {
    let expr = "<math><mi>P</mi><mo>=</mo>
                <mfenced open='{' close='}'><mrow><mi>t</mi><mo>,</mo><mi>u</mi><mo>,</mo><mi>v</mi></mrow></mfenced></math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠠⠏⠀⠐⠶⠀⠸⠣⠞⠂⠀⠥⠂⠀⠧⠸⠜⠰⠄")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_38() -> Result<()> {
    let expr = "<math><msub><mi>x</mi><mi>a</mi></msub><mo>=</mo><msub><mi>x</mi><mi>b</mi></msub>
                <mo>=</mo><msub><mi>x</mi><mi>c</mi></msub><mo>=</mo><msub><mi>x</mi><mi>d</mi></msub></math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠭⠢⠁⠀⠐⠶⠀⠭⠢⠃⠀⠐⠶⠀⠭⠢⠉⠀⠐⠶⠀⠭⠢⠙⠰⠄")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_39() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup><mo>×</mo><msup><mi>x</mi><mn>3</mn></msup>
                <mo>=</mo><msup><mi>x</mi><mrow><mn>2</mn><mo>+</mo><mn>3</mn></mrow></msup>
                <mo>=</mo><msup><mi>x</mi><mn>5</mn></msup></math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠭⠔⠼⠃⠐⠦⠭⠔⠼⠉⠀⠐⠶⠀⠭⠔⠣⠼⠃⠐⠖⠼⠉⠜⠀⠐⠶⠀⠭⠔⠼⠑⠰⠄")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_40() -> Result<()> {
    let expr = "<math><msup><mi>a</mi><mi>m</mi></msup><mo>×</mo><msup><mi>a</mi><mi>n</mi></msup>
                <mo>=</mo><msup><mi>a</mi><mrow><mi>m</mi><mo>+</mo><mi>n</mi></mrow></msup></math>";
    test_from_braille("UEB", expr, "⠰⠰⠁⠔⠍⠐⠦⠁⠔⠝⠀⠐⠶⠀⠰⠰⠁⠔⠣⠍⠐⠖⠝⠜")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_41() -> Result<()> {
    let expr = "<math><msup><mrow><mo>(</mo><msup><mi>a</mi><mi>m</mi></msup><mo>)</mo></mrow><mi>n</mi></msup>
                <mo>=</mo><msup><mi>a</mi><mrow><mi>m</mi><mi>n</mi></mrow></msup></math>";
    test_from_braille("UEB", expr, "⠰⠰⠐⠣⠁⠔⠍⠐⠜⠔⠝⠀⠐⠶⠀⠰⠰⠁⠔⠣⠍⠝⠜")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_42() -> Result<()> {
    let expr = "<math><mfrac><msup><mi>a</mi><mi>m</mi></msup><msup><mi>a</mi><mi>n</mi></msup></mfrac>
                <mo>=</mo><msup><mi>a</mi><mrow><mi>m</mi><mo>-</mo><mi>n</mi></mrow></msup></math>";
    test_from_braille("UEB", expr, "⠰⠰⠷⠁⠔⠍⠨⠌⠁⠔⠝⠾⠀⠐⠶⠀⠰⠰⠁⠔⠣⠍⠐⠤⠝⠜")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_43() -> Result<()> {
    let expr = "<math><msup><mi>a</mi><mrow><mo>-</mo><mi>m</mi></mrow></msup>
                <mo>=</mo><mfrac><mn>1</mn><msup><mi>a</mi><mi>m</mi></msup></mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠰⠁⠔⠣⠐⠤⠍⠜⠀⠐⠶⠀⠰⠷⠼⠁⠨⠌⠁⠔⠍⠾")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_44() -> Result<()> {
    let expr = "<math><msup><mi>a</mi><mn>0</mn></msup><mo>=</mo><mn>1</mn></math>";
    test_from_braille("UEB", expr, "⠁⠰⠔⠼⠚⠀⠐⠶⠀⠼⠁")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_45() -> Result<()> {
    let expr = "<math><msup><mi>a</mi><mfrac><mn>1</mn><mi>n</mi></mfrac></msup>
                <mo>=</mo><mroot><mi>a</mi><mi>n</mi></mroot></math>";
    test_from_braille("UEB", expr, "⠰⠰⠁⠔⠷⠼⠁⠨⠌⠝⠾⠀⠐⠶⠀⠰⠰⠩⠔⠝⠁⠬")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_46() -> Result<()> {
    let expr = "<math><mi>B</mi><mo>→</mo><mi>C</mi></math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠠⠃⠀⠳⠕⠀⠠⠉⠰⠄")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_47() -> Result<()> {
    let expr = "<math><mi>x</mi><mo>+</mo><mi>y</mi><mo>=</mo><mn>5</mn></math>";
    test_from_braille("UEB", expr, "⠭⠐⠖⠽⠀⠐⠶⠀⠼⠑")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_48() -> Result<()> {
    let expr = "<math><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>4</mn></msub>
                <mo>+</mo><mn>4</mn><msub><mi>Cl</mi><mn>2</mn></msub>
                <mo>→</mo>
                <mi mathvariant='normal'>C</mi><msub><mi>Cl</mi><mn>4</mn></msub>
                <mo>+</mo><mn>4</mn><mi mathvariant='normal'>H</mi><mi>Cl</mi></math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠠⠉⠠⠓⠢⠼⠙⠐⠖⠼⠙⠠⠉⠇⠢⠼⠃⠀⠳⠕⠀⠠⠉⠠⠉⠇⠢⠼⠙⠐⠖⠼⠙⠠⠓⠠⠉⠇⠰⠄")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_49() -> Result<()> {
    let expr = "<math><msubsup><mrow/><mn>6</mn><mn>14</mn></msubsup><mi mathvariant='normal'>C</mi>
                <mo>→</mo>
                <msubsup><mrow/><mn>7</mn><mn>14</mn></msubsup><mi mathvariant='normal'>N</mi>
                <mo>+</mo>
                <msubsup><mrow/><mrow><mo>-</mo><mn>1</mn></mrow><mn>0</mn></msubsup><mi>β</mi></math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠢⠼⠋⠔⠼⠁⠙⠠⠉⠀⠳⠕⠀⠢⠼⠛⠔⠼⠁⠙⠠⠝⠐⠖⠢⠣⠐⠤⠼⠁⠜⠔⠼⠚⠨⠃⠰⠄")?;
    return Ok(());
}

#[test]
fn grade1_1_7_9_50() -> Result<()> {
    let expr = "<math><mtext>reliability</mtext><mo>=</mo>
                <mfrac><mtext>number of faults</mtext><mtext>total number of items</mtext></mfrac>
                <mo>=</mo><mi>p</mi></math>";
    test_from_braille("UEB", expr, "⠗⠑⠇⠊⠁⠃⠊⠇⠰⠽⠀⠐⠶⠀⠰⠰⠰⠷⠝⠥⠍⠃⠑⠗⠀⠕⠋⠀⠋⠁⠥⠇⠞⠎⠨⠌⠞⠕⠞⠁⠇⠀⠝⠥⠍⠃⠑⠗⠀⠕⠋⠀⠊⠞⠑⠍⠎⠾⠀⠐⠶⠀⠏⠰⠄")?;
    return Ok(());
}

#[test]
fn number_2_1_2() -> Result<()> {
    let expr = "<math><mn>3,000</mn></math>";
    test_from_braille("UEB", expr, "⠼⠉⠂⠚⠚⠚")?;
    Ok(())
}

#[test]
fn number_2_1_3() -> Result<()> {
    let expr = "<math><mn>5 000 000</mn></math>";
    test_from_braille("UEB", expr, "⠼⠑⠐⠚⠚⠚⠐⠚⠚⠚")?;
    Ok(())
}

#[test]
fn number_2_2_1() -> Result<()> {
    let expr = "<math><mn>8.93</mn></math>";
    test_from_braille("UEB", expr, "⠼⠓⠲⠊⠉")?;
    Ok(())
}

#[test]
fn number_2_2_2() -> Result<()> {
    let expr = "<math><mn>0.7</mn></math>";
    test_from_braille("UEB", expr, "⠼⠚⠲⠛")?;
    Ok(())
}

#[test]
fn number_2_2_3() -> Result<()> {
    let expr = "<math><mn>.7</mn></math>";
    test_from_braille("UEB", expr, "⠼⠲⠛")?;
    Ok(())
}

#[test]
fn time_2_4_1() -> Result<()> {
    let expr = "<math><mn>5</mn><mo>:</mo><mn>30</mn><mo>&#xA0;</mo><mtext>pm</mtext></math>";
    test_from_braille("UEB", expr, "⠼⠑⠒⠼⠉⠚⠀⠏⠍")?;
    Ok(())
}

#[test]
fn time_2_4_1_mtext() -> Result<()> {
    // equivalent: all of it is one mtext in the output test. Braille does not show that.
    let expr = "<math><mn>5</mn><mo>:</mo><mn>30</mn></math>";
    test_from_braille("UEB", expr, "⠼⠑⠒⠼⠉⠚")?;
    return Ok(());
}

#[test]
fn roman_numeral_2_6_1() -> Result<()> {
    let expr = "<math><mi mathvariant='normal'>I</mi><mo>,</mo> <mo>&#xA0;</mo><mi>II</mi> <mo>&#xA0;</mo><mtext>and</mtext><mo>&#xA0;</mo><mi mathvariant='normal'>V</mi></math>";
    test_from_braille("UEB", expr, "⠠⠊⠂⠀⠠⠠⠊⠊⠀⠯⠀⠰⠠⠧")?;
    Ok(())
}

#[test]
fn roman_numeral_2_6_2() -> Result<()> {
    let expr = "<math><mi mathvariant='normal'>i</mi><mo>,</mo> <mo>&#xA0;</mo><mi>vi</mi> <mo>&#xA0;</mo><mtext>and</mtext><mo>&#xA0;</mo><mi mathvariant='normal'>x</mi></math>";
    test_from_braille("UEB", expr, "⠊⠂⠀⠧⠊⠀⠯⠀⠰⠭")?;
    Ok(())
}

#[test]
fn roman_numeral_2_6_3() -> Result<()> {
    // equivalent: the Roman numeral is an mn in the output test. Braille has the same cells for the letters.
    let expr = "<math><mi>CD</mi></math>";
    test_from_braille("UEB", expr, "⠰⠠⠠⠉⠙")?;
    return Ok(());
}

#[test]
fn bold_2_7_1() -> Result<()> {
    // The symbol indicator ⠘⠆ makes only the next digit bold.
    let expr = "<math><mn>67𝟖45</mn></math>";
    test_from_braille("UEB", expr, "⠼⠋⠛⠘⠆⠼⠓⠙⠑")?;
    Ok(())
}

#[test]
fn bold_2_7_2() -> Result<()> {
    let expr = "<math><mn>67</mn><mn mathvariant='bold'>845</mn></math>";
    test_from_braille("UEB", expr, "⠼⠋⠛⠘⠂⠼⠓⠙⠑")?;
    Ok(())
}

#[test]
fn bold_2_7_3() -> Result<()> {
    let expr = "<math><mn>67</mn><mn mathvariant='bold'>84</mn><mn>5</mn></math>";
    test_from_braille("UEB", expr, "⠼⠋⠛⠘⠂⠼⠓⠙⠘⠄⠼⠑")?;
    Ok(())
}

#[test]
fn signs_2_10_2() -> Result<()> {
    let expr = "<math><mo>$</mo><mn>0.30</mn><mo>,</mo><mo>&#xA0;</mo>
                <mn>30</mn><mi mathvariant='normal'>c</mi><mo>&#xA0;</mo>
                <mtext>or</mtext><mo>&#xA0;</mo><mn>30</mn><mo>¢</mo></math>";
    test_from_braille("UEB", expr, "⠈⠎⠼⠚⠲⠉⠚⠂⠀⠼⠉⠚⠰⠉⠀⠕⠗⠀⠼⠉⠚⠈⠉")?;
    return Ok(());
}

#[test]
fn signs_2_10_5() -> Result<()> {
    let expr = "<math><mn>1</mn><mo>&#xA0;</mo><mi>ft</mi><mo>&#xA0;</mo><mn>6</mn><mo>&#xA0;</mo><mi>in</mi>
        <mo>&#xA0;</mo><mtext>or</mtext><mo>&#xA0;</mo>
        <mn>1</mn><mo>′</mo><mo>&#xA0;</mo><mn>6</mn><mo>′</mo><mo>′</mo></math>";
    test_from_braille("UEB", expr, "⠼⠁⠀⠋⠞⠀⠼⠋⠀⠔⠀⠕⠗⠀⠼⠁⠶⠀⠼⠋⠶⠶")?;
    return Ok(());
}

#[test]
fn signs_2_10_8() -> Result<()> {
    // equivalent: the degree signs are on the baseline in the output test. The braille is the same when they are superscripts, as in bana_5a_1.
    let expr = "<math><msup><mn>0</mn><mo>°</mo></msup><mi>C</mi><mo>&#xA0;</mo><mtext>or</mtext><mo>&#xA0;</mo><msup><mn>32</mn><mo>°</mo></msup><mi>F</mi></math>";
    test_from_braille("UEB", expr, "⠼⠚⠘⠚⠠⠉⠀⠕⠗⠀⠼⠉⠃⠘⠚⠠⠋")?;
    return Ok(());
}

#[test]
fn signs_2_10_16() -> Result<()> {
    let expr = "<math><mn>1</mn><mo>&#xA0;</mo><mi mathvariant='normal'>Å</mi><mo>=</mo>
        <mfrac><mn>1</mn><mrow><mn>10</mn><mo>,</mo><mn>000</mn></mrow></mfrac><mo>&#xA0;</mo>
        <mi mathvariant='normal'>μ</mi></math>";
    test_from_braille("UEB", expr, "⠼⠁⠀⠠⠘⠫⠁⠀⠐⠶⠀⠼⠁⠌⠁⠚⠂⠚⠚⠚⠀⠨⠍")?;
    return Ok(());
}

#[test]
fn expr_3_1_1_spaces() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>+</mo><mn>5</mn><mo>=</mo><mn>8</mn></math>";
    test_from_braille_prefs("UEB", vec![("UseSpacesAroundAllOperators", "true")], expr, "⠼⠉⠀⠐⠖⠀⠼⠑⠀⠐⠶⠀⠼⠓")?;
    Ok(())
}

#[test]
fn expr_3_1_2_spaces() -> Result<()> {
    let expr = "<math><mn>8</mn><mo>-</mo><mn>5</mn><mo>=</mo><mn>3</mn></math>";
    test_from_braille_prefs("UEB", vec![("UseSpacesAroundAllOperators", "true")], expr, "⠼⠓⠀⠐⠤⠀⠼⠑⠀⠐⠶⠀⠼⠉")?;
    Ok(())
}

#[test]
fn expr_3_1_1() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>+</mo><mn>5</mn><mo>=</mo><mn>8</mn></math>";
    test_from_braille("UEB", expr, "⠼⠉⠐⠖⠼⠑⠀⠐⠶⠀⠼⠓")?;
    Ok(())
}

#[test]
fn expr_3_1_2() -> Result<()> {
    let expr = "<math><mn>8</mn><mo>-</mo><mn>5</mn><mo>=</mo><mn>3</mn></math>";
    test_from_braille("UEB", expr, "⠼⠓⠐⠤⠼⠑⠀⠐⠶⠀⠼⠉")?;
    Ok(())
}

#[test]
fn expr_3_1_3() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>×</mo><mn>5</mn><mo>=</mo><mn>5</mn><mo>×</mo><mn>3</mn><mo>=</mo><mn>15</mn></math>";
    test_from_braille("UEB", expr, "⠼⠉⠐⠦⠼⠑⠀⠐⠶⠀⠼⠑⠐⠦⠼⠉⠀⠐⠶⠀⠼⠁⠑")?;
    return Ok(());
}

#[test]
fn expr_3_1_6() -> Result<()> {
    let expr = "<math><mn>5</mn><mo>.</mo><mn>72</mn><mo>&#xA0;</mo><mtext>m</mtext><mo>÷</mo><mn>10</mn><mo>=</mo>
                    <mn>57</mn><mo>.</mo><mn>2</mn><mo>&#xA0;</mo><mi>cm</mi></math>";
    test_from_braille("UEB", expr, "⠼⠑⠲⠛⠃⠀⠍⠐⠌⠼⠁⠚⠀⠐⠶⠀⠼⠑⠛⠲⠃⠀⠉⠍")?;
    return Ok(());
}

#[test]
fn expr_3_1_7() -> Result<()> {
    let expr = "<math><mn>15</mn><mo>±</mo><mn>0</mn><mo>.</mo><mn>5</mn></math>";
    test_from_braille("UEB", expr, "⠼⠁⠑⠸⠖⠼⠚⠲⠑")?;
    return Ok(());
}

#[test]
fn expr_3_1_8() -> Result<()> {
    let expr = "<math><mi>Area</mi><mo>=</mo><mi>b</mi><mi>h</mi><mo>=</mo>
            <mn>5</mn><mo>·</mo><mn>3</mn><mo>=</mo><mn>15</mn></math>";
    test_from_braille("UEB", expr, "⠠⠜⠑⠁⠀⠐⠶⠀⠃⠓⠀⠐⠶⠀⠼⠑⠐⠲⠼⠉⠀⠐⠶⠀⠼⠁⠑")?;
    return Ok(());
}

#[test]
fn expr_3_1_9_wiris() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>.</mo><mn>9</mn><mo>×</mo><mn>4</mn><mo>.</mo><mn>1</mn><mo>≃</mo><mn>16</mn></math>";
    test_from_braille("UEB", expr, "⠼⠉⠲⠊⠐⠦⠼⠙⠲⠁⠀⠸⠔⠀⠼⠁⠋")?;
    return Ok(());
}

#[test]
fn expr_3_1_9() -> Result<()> {
    let expr = "<math><mn>3.9</mn><mo>×</mo><mn>4.1</mn><mo>≃</mo><mn>16</mn></math>";
    test_from_braille("UEB", expr, "⠼⠉⠲⠊⠐⠦⠼⠙⠲⠁⠀⠸⠔⠀⠼⠁⠋")?;
    return Ok(());
}

#[test]
fn expr_3_1_10() -> Result<()> {
    let expr = "<math><mn>5</mn><mo>-</mo><mn>3</mn><mo>≠</mo><mn>3</mn><mo>-</mo><mn>5</mn></math>";
    test_from_braille("UEB", expr, "⠼⠑⠐⠤⠼⠉⠀⠐⠶⠈⠱⠀⠼⠉⠐⠤⠼⠑")?;
    return Ok(());
}

#[test]
fn ratio_3_1_11() -> Result<()> {
    let expr = "<math><mn>1</mn><mo>:</mo><mn>200</mn></math>";
    test_from_braille("UEB", expr, "⠼⠁⠒⠼⠃⠚⠚")?;
    Ok(())
}

#[test]
fn ratio_3_1_12() -> Result<()> {
    let expr = "<math><mn>2</mn><mo>:</mo><mn>4</mn><mo>=</mo><mn>6</mn><mo>:</mo><mn>12</mn></math>";
    test_from_braille("UEB", expr, "⠼⠃⠒⠼⠙⠀⠐⠶⠀⠼⠋⠒⠼⠁⠃")?;
    Ok(())
}

#[test]
fn alg_3_2_1_1() -> Result<()> {
    let expr = "<math><mi>y</mi><mo>∝</mo><mi>x</mi></math>";
    test_from_braille("UEB", expr, "⠰⠽⠀⠸⠐⠶⠀⠰⠭")?;
    return Ok(());
}

#[test]
fn alg_3_2_1_2() -> Result<()> {
    let expr = "<math><mi>y</mi><mo>=</mo><mi>k</mi><mi>x</mi></math>";
    test_from_braille("UEB", expr, "⠰⠽⠀⠐⠶⠀⠅⠭")?;
    Ok(())
}

#[test]
fn alg_3_2_2() -> Result<()> {
    let expr = "<math><mn>0</mn><mo>≤</mo><mi>θ</mi>
            <mo>≤</mo><mn>2</mn><mi mathvariant='normal'>π</mi></math>";
    test_from_braille("UEB", expr, "⠼⠚⠀⠸⠈⠣⠀⠨⠹⠀⠸⠈⠣⠀⠼⠃⠨⠏")?;
    return Ok(());
}

#[test]
fn alg_3_2_3() -> Result<()> {
    let expr = "<math><mi>y</mi><mo>=</mo><mi>x</mi><mo>+</mo><mn>4</mn></math>";
    test_from_braille("UEB", expr, "⠰⠽⠀⠐⠶⠀⠭⠐⠖⠼⠙")?;
    Ok(())
}

#[test]
fn alg_3_2_4() -> Result<()> {
    let expr = "<math><mn>2</mn><mi>y</mi><mo>=</mo><mn>2</mn><mi>c</mi><mo>-</mo><mn>4</mn></math>";
    test_from_braille("UEB", expr, "⠼⠃⠽⠀⠐⠶⠀⠼⠃⠰⠉⠐⠤⠼⠙")?;
    Ok(())
}

#[test]
fn alg_3_2_5() -> Result<()> {
    let expr = "<math><mi>d</mi><mo>+</mo><mi>a</mi><mi>b</mi><mo>=</mo><mi>a</mi><mi>c</mi></math>";
    test_from_braille("UEB", expr, "⠙⠐⠖⠁⠃⠀⠐⠶⠀⠰⠁⠉")?;
    Ok(())
}

#[test]
fn ratio_3_2_6() -> Result<()> {
    let expr = "<math><mi>x</mi><mo>:</mo><mi>y</mi></math>";
    test_from_braille("UEB", expr, "⠭⠰⠒⠽")?;
    Ok(())
}

#[test]
fn standing_alone_1() -> Result<()> {
    let expr = "<math><mo>(</mo><mi>n</mi><mo>=</mo><mn>7</mn><mo>)</mo></math>";
    test_from_braille("UEB", expr, "⠐⠣⠰⠝⠀⠐⠶⠀⠼⠛⠐⠜")?;
    Ok(())
}

#[test]
fn example_3_4_1() -> Result<()> {
    let expr = "<math><mo>-</mo><mn>4</mn><mtext>&#xA0;to&#xA0;</mtext><mo>+</mo><mn>5</mn></math>";
    test_from_braille("UEB", expr, "⠐⠤⠼⠙⠀⠞⠕⠀⠐⠖⠼⠑")?;
    return Ok(());
}

#[test]
fn example_3_4_2() -> Result<()> {
    let expr = "<math>
        <msup> <mrow/> <mo>−</mo></msup>
        <mn>2</mn>
        <mo>+</mo>
        <msup> <mrow/> <mo>−</mo></msup>
        <mn>3</mn>
    </math>";
    test_from_braille("UEB", expr, "⠰⠔⠐⠤⠼⠃⠐⠖⠔⠐⠤⠼⠉")?;
    return Ok(());
}

#[test]
fn omission_3_6_1() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>+</mo><mn>7</mn><mo>=</mo><mo>―</mo></math>";
    test_from_braille("UEB", expr, "⠼⠉⠐⠖⠼⠛⠀⠐⠶⠀⠐⠠⠤")?;
    Ok(())
}

#[test]
fn omission_3_6_2() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>+</mo><mn>7</mn><mo>=</mo><mi>_</mi></math>";
    test_from_braille("UEB", expr, "⠼⠉⠐⠖⠼⠛⠀⠐⠶⠀⠨⠤")?;
    Ok(())
}

#[test]
fn omission_3_6_3() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>+</mo><mn>7</mn><mo>=</mo><mo>?</mo></math>";
    test_from_braille("UEB", expr, "⠼⠉⠐⠖⠼⠛⠀⠐⠶⠀⠰⠦")?;
    Ok(())
}

#[test]
fn omission_3_6_4() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>□</mo><mn>7</mn><mo>=</mo><mn>10</mn></math>";
    test_from_braille("UEB", expr, "⠼⠉⠫⠼⠙⠱⠼⠛⠀⠐⠶⠀⠼⠁⠚")?;
    return Ok(());
}

#[test]
fn omission_3_6_5() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>&#xA0;</mo><mo>&#xA0;</mo><mn>7</mn><mo>=</mo><mn>10</mn></math>";
    test_from_braille("UEB", expr, "⠼⠉⠬⠼⠛⠀⠐⠶⠀⠼⠁⠚")?;
    Ok(())
}

#[test]
fn omission_3_6_6() -> Result<()> {
    let expr = "<math><mfrac><mn>9</mn><mn>12</mn></mfrac><mo>=</mo><mfrac><mn>3</mn><mrow/></mfrac></math>";
    test_from_braille("UEB", expr, "⠼⠊⠌⠁⠃⠀⠐⠶⠀⠰⠷⠼⠉⠨⠌⠬⠾")?;
    Ok(())
}

#[test]
fn omission_3_6_7() -> Result<()> {
    let expr = "<math><mrow><mn>5</mn><mo>=</mo><msqrt><mrow/></msqrt></mrow></math>";
    test_from_braille("UEB", expr, "⠼⠑⠀⠐⠶⠀⠰⠰⠩⠬⠬")?;
    Ok(())
}

// GTM Section 3, Signs of Operation and Comparison (approved Oct 2018, posted by ICEB in 2025).

#[test]
fn gtm3_1_1_a() -> Result<()> {
    // GTM 3.1.1: 2y = x + 4
    let expr = "<math><mn>2</mn><mi>y</mi><mo>=</mo><mi>x</mi><mo>+</mo><mn>4</mn></math>";
    test_from_braille("UEB", expr, "⠼⠃⠽⠀⠐⠶⠀⠭⠐⠖⠼⠙")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_b() -> Result<()> {
    // GTM 3.1.1: 200g × 5 = 1kg
    // equivalent: kg is one mi in the output test. Braille has the same cells for two letters.
    let expr = "<math><mn>200</mn><mi mathvariant='normal'>g</mi><mo>×</mo><mn>5</mn><mo>=</mo><mn>1</mn><mi>k</mi><mi>g</mi></math>";
    test_from_braille("UEB", expr, "⠼⠃⠚⠚⠰⠛⠐⠦⠼⠑⠀⠐⠶⠀⠼⠁⠅⠛")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_c() -> Result<()> {
    // GTM 3.1.1: 3/15 = 3 ÷ 15 = 0.2
    let expr = "<math><mfrac><mn>3</mn><mn>15</mn></mfrac><mo>=</mo><mn>3</mn><mo>÷</mo><mn>15</mn><mo>=</mo><mn>0.2</mn></math>";
    test_from_braille("UEB", expr, "⠼⠉⠌⠁⠑⠀⠐⠶⠀⠼⠉⠐⠌⠼⠁⠑⠀⠐⠶⠀⠼⠚⠲⠃")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_d() -> Result<()> {
    // GTM 3.1.1: x^2 − y^2 = (x ± y)(x ∓ y)
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup><mo>−</mo><msup><mi>y</mi><mn>2</mn></msup><mo>=</mo><mo>(</mo><mi>x</mi><mo>±</mo><mi>y</mi><mo>)</mo><mo>(</mo><mi>x</mi><mo>∓</mo><mi>y</mi><mo>)</mo></math>";
    test_from_braille("UEB", expr, "⠭⠰⠔⠼⠃⠐⠤⠽⠔⠼⠃⠀⠐⠶⠀⠐⠣⠭⠸⠖⠽⠐⠜⠐⠣⠭⠸⠤⠽⠐⠜")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_e() -> Result<()> {
    // GTM 3.1.1: 1 : 2 ∷ x : 6 (proportion sign is spaced)
    let expr = "<math><mn>1</mn><mo>:</mo><mn>2</mn><mo>∷</mo><mi>x</mi><mo>:</mo><mn>6</mn></math>";
    test_from_braille("UEB", expr, "⠼⠁⠒⠼⠃⠀⠒⠒⠀⠭⠒⠼⠋")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_e_ratio() -> Result<()> {
    // GTM 3.1.1: 1 ∶ 2 ∷ x ∶ 6 with U+2236 RATIO
    let expr = "<math><mn>1</mn><mo>∶</mo><mn>2</mn><mo>∷</mo><mi>x</mi><mo>∶</mo><mn>6</mn></math>";
    test_from_braille("UEB", expr, "⠼⠁⠒⠼⠃⠀⠒⠒⠀⠭⠒⠼⠋")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_f() -> Result<()> {
    // GTM 3.1.1: 3 × 1 < 3 + 1
    let expr = "<math><mn>3</mn><mo>×</mo><mn>1</mn><mo>&lt;</mo><mn>3</mn><mo>+</mo><mn>1</mn></math>";
    test_from_braille("UEB", expr, "⠼⠉⠐⠦⠼⠁⠀⠈⠣⠀⠼⠉⠐⠖⠼⠁")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_g() -> Result<()> {
    // GTM 3.1.1: 4^2 > 4 + 4
    let expr = "<math><msup><mn>4</mn><mn>2</mn></msup><mo>&gt;</mo><mn>4</mn><mo>+</mo><mn>4</mn></math>";
    test_from_braille("UEB", expr, "⠼⠙⠔⠼⠃⠀⠈⠜⠀⠼⠙⠐⠖⠼⠙")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_h() -> Result<()> {
    // GTM 3.1.1: 0 ≤ θ ≤ π (2014 edition used 2π)
    let expr = "<math><mn>0</mn><mo>≤</mo><mi>θ</mi><mo>≤</mo><mi>π</mi></math>";
    test_from_braille("UEB", expr, "⠼⠚⠀⠸⠈⠣⠀⠨⠹⠀⠸⠈⠣⠀⠨⠏")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_i() -> Result<()> {
    // GTM 3.1.1: −a ≥ −b
    let expr = "<math><mo>−</mo><mi>a</mi><mo>≥</mo><mo>−</mo><mi>b</mi></math>";
    test_from_braille("UEB", expr, "⠐⠤⠁⠀⠸⠈⠜⠀⠐⠤⠃")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_j() -> Result<()> {
    // GTM 3.1.1: 1 ≪ 1000000
    let expr = "<math><mn>1</mn><mo>≪</mo><mn>1000000</mn></math>";
    test_from_braille("UEB", expr, "⠼⠁⠀⠨⠈⠣⠀⠼⠁⠚⠚⠚⠚⠚⠚")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_k() -> Result<()> {
    // GTM 3.1.1: 1 ≫ 0.0000001
    let expr = "<math><mn>1</mn><mo>≫</mo><mn>0.0000001</mn></math>";
    test_from_braille("UEB", expr, "⠼⠁⠀⠨⠈⠜⠀⠼⠚⠲⠚⠚⠚⠚⠚⠚⠁")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_l() -> Result<()> {
    // GTM 3.1.1: 1 ≡ 5 (mod 4)
    let expr = "<math><mn>1</mn><mo>≡</mo><mn>5</mn><mo>(</mo><mi>mod</mi><mn>4</mn><mo>)</mo></math>";
    test_from_braille("UEB", expr, "⠼⠁⠀⠸⠿⠀⠼⠑⠐⠣⠍⠕⠙⠀⠼⠙⠐⠜")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_m() -> Result<()> {
    // GTM 3.1.1: ABCD ⦀ EFGH (U+2980). form='infix' because the MathML operator dictionary makes ⦀ a fence.
    // equivalent: ⦀ in the output test. ⦀, ⫴ and ⫼ have the same braille; ⫴ is the one that is a relation.
    let expr = "<math><mi>A</mi><mi>B</mi><mi>C</mi><mi>D</mi><mo>⫴</mo><mi>E</mi><mi>F</mi><mi>G</mi><mi>H</mi></math>";
    test_from_braille("UEB", expr, "⠠⠠⠁⠃⠉⠙⠀⠼⠸⠇⠀⠠⠠⠑⠋⠛⠓")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_m_2af4() -> Result<()> {
    // GTM 3.1.1: ABCD ⫴ EFGH (U+2AF4)
    let expr = "<math><mi>A</mi><mi>B</mi><mi>C</mi><mi>D</mi><mo>⫴</mo><mi>E</mi><mi>F</mi><mi>G</mi><mi>H</mi></math>";
    test_from_braille("UEB", expr, "⠠⠠⠁⠃⠉⠙⠀⠼⠸⠇⠀⠠⠠⠑⠋⠛⠓")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_m_2afc() -> Result<()> {
    // GTM 3.1.1: ABCD ⫼ EFGH (U+2AFC). form='infix' because the MathML operator dictionary makes ⫼ a large prefix operator.
    // equivalent: ⫼ in the output test. ⦀, ⫴ and ⫼ have the same braille; ⫴ is the one that is a relation.
    let expr = "<math><mi>A</mi><mi>B</mi><mi>C</mi><mi>D</mi><mo>⫴</mo><mi>E</mi><mi>F</mi><mi>G</mi><mi>H</mi></math>";
    test_from_braille("UEB", expr, "⠠⠠⠁⠃⠉⠙⠀⠼⠸⠇⠀⠠⠠⠑⠋⠛⠓")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_n() -> Result<()> {
    // GTM 3.1.1: x ∼ y (U+223C)
    let expr = "<math><mi>x</mi><mo>∼</mo><mi>y</mi></math>";
    test_from_braille("UEB", expr, "⠰⠭⠀⠈⠔⠀⠰⠽")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_n_tilde() -> Result<()> {
    // GTM 3.1.1: x ~ y (ASCII tilde)
    let expr = "<math><mi>x</mi><mo>~</mo><mi>y</mi></math>";
    test_from_braille("UEB", expr, "⠰⠭⠀⠈⠔⠀⠰⠽")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_o() -> Result<()> {
    // GTM 3.1.1: △ABC ∼ △DEF
    let expr = "<math><mo>△</mo><mi>A</mi><mi>B</mi><mi>C</mi><mo>∼</mo><mo>△</mo><mi>D</mi><mi>E</mi><mi>F</mi></math>";
    test_from_braille("UEB", expr, "⠰⠫⠼⠉⠱⠠⠠⠁⠃⠉⠀⠈⠔⠀⠰⠫⠼⠉⠱⠠⠠⠙⠑⠋")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_p() -> Result<()> {
    // GTM 3.1.1: 15°C ≈ −9°F
    // equivalent: the degree signs are on the baseline in the output test. The braille is the same when they are superscripts, as in bana_5a_1.
    let expr = "<math><msup><mn>15</mn><mo>°</mo></msup><mi>C</mi><mo>≈</mo><mo>−</mo><msup><mn>9</mn><mo>°</mo></msup><mi>F</mi></math>";
    test_from_braille("UEB", expr, "⠼⠁⠑⠘⠚⠠⠉⠀⠘⠔⠀⠐⠤⠼⠊⠘⠚⠠⠋")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_q() -> Result<()> {
    // GTM 3.1.1: ABC ≅ XYZ
    let expr = "<math><mi>A</mi><mi>B</mi><mi>C</mi><mo>≅</mo><mi>X</mi><mi>Y</mi><mi>Z</mi></math>";
    test_from_braille("UEB", expr, "⠠⠠⠁⠃⠉⠀⠐⠸⠔⠀⠠⠠⠭⠽⠵")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_r() -> Result<()> {
    // GTM 3.1.1: π ≑ 3.142
    let expr = "<math><mi>π</mi><mo>≑</mo><mn>3.142</mn></math>";
    test_from_braille("UEB", expr, "⠨⠏⠀⠨⠐⠶⠀⠼⠉⠲⠁⠙⠃")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_s() -> Result<()> {
    // GTM 3.1.1: (k, l) ≑ (m, n) (the GTM also allows the grade 1 passage form used here)
    let expr = "<math><mo>(</mo><mi>k</mi><mo>,</mo><mi>l</mi><mo>)</mo><mo>≑</mo><mo>(</mo><mi>m</mi><mo>,</mo><mi>n</mi><mo>)</mo></math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠐⠣⠅⠂⠀⠇⠐⠜⠀⠨⠐⠶⠀⠐⠣⠍⠂⠀⠝⠐⠜⠰⠄")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_t() -> Result<()> {
    // GTM 3.1.1: 46 × 32 ≏ 50 × 30
    let expr = "<math><mn>46</mn><mo>×</mo><mn>32</mn><mo>≏</mo><mn>50</mn><mo>×</mo><mn>30</mn></math>";
    test_from_braille("UEB", expr, "⠼⠙⠋⠐⠦⠼⠉⠃⠀⠘⠐⠶⠀⠼⠑⠚⠐⠦⠼⠉⠚")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_u() -> Result<()> {
    // GTM 3.1.1: 2/3 ≏ 0.67
    let expr = "<math><mfrac><mn>2</mn><mn>3</mn></mfrac><mo>≏</mo><mn>0.67</mn></math>";
    test_from_braille("UEB", expr, "⠼⠃⠌⠉⠀⠘⠐⠶⠀⠼⠚⠲⠋⠛")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_v() -> Result<()> {
    // GTM 3.1.1: v_1 ≏ 0
    let expr = "<math><msub><mi>v</mi><mn>1</mn></msub><mo>≏</mo><mn>0</mn></math>";
    test_from_braille("UEB", expr, "⠧⠰⠢⠼⠁⠀⠘⠐⠶⠀⠼⠚")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_w() -> Result<()> {
    // GTM 3.1.1: PQ ∥ KL
    let expr = "<math><mi>P</mi><mi>Q</mi><mo>∥</mo><mi>K</mi><mi>L</mi></math>";
    test_from_braille("UEB", expr, "⠠⠠⠏⠟⠀⠼⠇⠀⠠⠠⠅⠇")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_x() -> Result<()> {
    // GTM 3.1.1: PQ ⟂ XY
    let expr = "<math><mi>P</mi><mi>Q</mi><mo>⟂</mo><mi>X</mi><mi>Y</mi></math>";
    test_from_braille("UEB", expr, "⠠⠠⠏⠟⠀⠼⠤⠀⠠⠠⠭⠽")?;
    return Ok(());
}

#[test]
fn gtm3_1_1_y() -> Result<()> {
    // GTM 3.1.1: 5 ∙ 3 (U+2219 BULLET OPERATOR)
    // equivalent: ∙ (U+2219) in the output test. Braille has the same cells for ·, ⋅ and ∙.
    let expr = "<math><mn>5</mn><mo>·</mo><mn>3</mn></math>";
    test_from_braille("UEB", expr, "⠼⠑⠐⠲⠼⠉")?;
    return Ok(());
}

#[test]
fn gtm3_1_3_1() -> Result<()> {
    // GTM 3.1.3: comparison signs in limits are unspaced
    let expr = "<math><munderover><mo>∑</mo><mrow><mi>n</mi><mo>=</mo><mn>1</mn></mrow><mn>10</mn></munderover><mrow><mn>3</mn><mi>n</mi></mrow></math>";
    test_from_braille("UEB", expr, "⠠⠨⠎⠨⠢⠰⠣⠝⠐⠶⠼⠁⠜⠨⠔⠼⠁⠚⠼⠉⠝")?;
    return Ok(());
}

#[test]
fn gtm3_1_3_2() -> Result<()> {
    // GTM 3.1.3: comparison signs in limits are unspaced
    let expr = "<math><msubsup><mo>∫</mo><mrow><mi>x</mi><mo>=</mo><mn>1</mn></mrow><mrow><mi>x</mi><mo>=</mo><mn>5</mn></mrow></msubsup><msup><mi>x</mi><mn>2</mn></msup><mi>d</mi><mi>x</mi></math>";
    test_from_braille("UEB", expr, "⠰⠰⠮⠢⠣⠭⠐⠶⠼⠁⠜⠔⠣⠭⠐⠶⠼⠑⠜⠭⠔⠼⠃⠰⠙⠭")?;
    return Ok(());
}

#[test]
fn gtm3_1_5_1() -> Result<()> {
    // GTM 3.1.5: spaced units -> spaced operation signs -- the GTM says operation signs 'may' be spaced; that is the UseSpacesAroundAllOperators preference
    let expr = "<math><mn>2</mn><mo>&#xA0;</mo><mi>ft</mi><mo>+</mo><mn>4</mn><mo>&#xA0;</mo><mi>ft</mi><mo>=</mo><mn>6</mn><mo>&#xA0;</mo><mi>ft</mi></math>";
    test_from_braille_prefs("UEB", vec![("UseSpacesAroundAllOperators", "true")], expr, "⠼⠃⠀⠋⠞⠀⠐⠖⠀⠼⠙⠀⠋⠞⠀⠐⠶⠀⠼⠋⠀⠋⠞")?;
    return Ok(());
}

#[test]
fn gtm3_1_5_2() -> Result<()> {
    // GTM 3.1.5: spaced units -> spaced operation signs -- the GTM says operation signs 'may' be spaced; that is the UseSpacesAroundAllOperators preference
    let expr = "<math><mn>57.2</mn><mo>&#xA0;</mo><mi>mm</mi><mo>÷</mo><mn>10</mn><mo>=</mo><mn>.572</mn><mo>&#xA0;</mo><mi>cm</mi></math>";
    test_from_braille_prefs("UEB", vec![("UseSpacesAroundAllOperators", "true")], expr, "⠼⠑⠛⠲⠃⠀⠍⠍⠀⠐⠌⠀⠼⠁⠚⠀⠐⠶⠀⠼⠲⠑⠛⠃⠀⠉⠍")?;
    return Ok(());
}

#[test]
fn gtm3_4_1_1() -> Result<()> {
    // GTM 3.4.1: hollow dot
    let expr = "<math><mo>(</mo><mi>f</mi><mo>+</mo><mi>g</mi><mo>)</mo><mo>∘</mo><mi>h</mi><mo>=</mo><mi>f</mi><mo>∘</mo><mi>h</mi><mo>+</mo><mi>g</mi><mo>∘</mo><mi>h</mi></math>";
    test_from_braille("UEB", expr, "⠐⠣⠋⠐⠖⠛⠐⠜⠐⠴⠓⠀⠐⠶⠀⠋⠐⠴⠓⠐⠖⠛⠐⠴⠓")?;
    return Ok(());
}

#[test]
fn gtm3_4_1_2() -> Result<()> {
    // GTM 3.4.1: hollow dot
    let expr = "<math><mo>(</mo><mi>f</mi><mo>∘</mo><mi>g</mi><mo>)</mo><mo>(</mo><mi>x</mi><mo>)</mo><mo>=</mo><mi>f</mi><mo>(</mo><mi>g</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>)</mo></math>";
    test_from_braille("UEB", expr, "⠐⠣⠋⠐⠴⠛⠐⠜⠐⠣⠭⠐⠜⠀⠐⠶⠀⠋⠐⠣⠛⠐⠣⠭⠐⠜⠐⠜")?;
    return Ok(());
}

#[test]
fn gtm3_5_1_1() -> Result<()> {
    // GTM 3.5.1: asterisk operator
    let expr = "<math><mn>3</mn><mo>∗</mo><mn>2</mn><mo>=</mo><mn>2</mn><mo>∗</mo><mn>3</mn></math>";
    test_from_braille("UEB", expr, "⠼⠉⠐⠔⠼⠃⠀⠐⠶⠀⠼⠃⠐⠔⠼⠉")?;
    return Ok(());
}

#[test]
fn gtm3_5_1_2() -> Result<()> {
    // GTM 3.5.1: asterisk operator
    let expr = "<math><mi>a</mi><mo>∗</mo><mo>(</mo><mi>b</mi><mo>∘</mo><mi>c</mi><mo>)</mo><mo>=</mo><mo>(</mo><mi>a</mi><mo>∗</mo><mi>b</mi><mo>)</mo><mo>∘</mo><mo>(</mo><mi>a</mi><mo>∗</mo><mi>c</mi><mo>)</mo></math>";
    test_from_braille("UEB", expr, "⠁⠐⠔⠐⠣⠃⠐⠴⠉⠐⠜⠀⠐⠶⠀⠐⠣⠁⠐⠔⠃⠐⠜⠐⠴⠐⠣⠁⠐⠔⠉⠐⠜")?;
    return Ok(());
}

#[test]
fn fraction_6_1_1() -> Result<()> {
    let expr = "<math><mfrac><mn>5</mn><mn>8</mn></mfrac></math>";
    test_from_braille("UEB", expr, "⠼⠑⠌⠓")?;
    Ok(())
}

#[test]
fn fraction_6_1_2() -> Result<()> {
    let expr = "<math><mfrac><mrow><mn>5</mn><mo>.</mo><mn>7</mn></mrow><mrow><mn>2</mn><mo>,</mo><mn>000</mn></mrow></mfrac></math>";
    test_from_braille("UEB", expr, "⠼⠑⠲⠛⠌⠃⠂⠚⠚⠚")?;
    Ok(())
}

#[test]
fn fraction_6_2_1() -> Result<()> {
    let expr = "<math><mn>2</mn><mfrac bevelled='true'><mn>1</mn><mn>2</mn></mfrac></math>";
    test_from_braille("UEB", expr, "⠼⠃⠼⠁⠌⠃")?;
    Ok(())
}

#[test]
fn fraction_6_2_2() -> Result<()> {
    let expr = "<math><mn>1750</mn>
                <mo>&#xA0;</mo><mi mathvariant='normal' class='MathML-unit'>cm</mi><mo>=</mo>
                <mn>1</mn><mfrac bevelled='true'><mn>3</mn><mn>4</mn></mfrac>
                <mo>&#xA0;</mo><mi mathvariant='normal' class='MathML-unit'>m</mi></math>";
    test_from_braille("UEB", expr, "⠼⠁⠛⠑⠚⠀⠉⠍⠀⠐⠶⠀⠼⠁⠼⠉⠌⠙⠀⠰⠍")?;
    return Ok(());
}

#[test]
fn fraction_6_2_2_unicode_frac() -> Result<()> {
    // equivalent: the fraction is one character in the output test. The braille is the same as for fraction_6_2_2.
    let expr = "<math><mn>1750</mn>
                <mo>&#xA0;</mo><mi mathvariant='normal' class='MathML-unit'>cm</mi><mo>=</mo>
                <mn>1</mn><mfrac bevelled='true'><mn>3</mn><mn>4</mn></mfrac>
                <mo>&#xA0;</mo><mi mathvariant='normal' class='MathML-unit'>m</mi></math>";
    test_from_braille("UEB", expr, "⠼⠁⠛⠑⠚⠀⠉⠍⠀⠐⠶⠀⠼⠁⠼⠉⠌⠙⠀⠰⠍")?;
    return Ok(());
}

#[test]
fn fraction_6_3_1() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>/</mo><mn>8</mn></math>";
    test_from_braille("UEB", expr, "⠼⠉⠸⠌⠼⠓")?;
    Ok(())
}

#[test]
fn fraction_6_4_1() -> Result<()> {
    // input only: GTM 2014 example 6.4.1, which has no output test
    let expr = "<math><mi>y</mi><mo>=</mo><mfrac><mi>x</mi><mn>2</mn></mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠽⠀⠐⠶⠀⠷⠭⠨⠌⠼⠃⠾⠰⠄")?;
    Ok(())
}

#[test]
fn fraction_6_4_2() -> Result<()> {
    let expr = "<math><mfrac> <mrow><mn>2</mn><mfrac><mn>1</mn><mn>2</mn></mfrac></mrow> <mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow> </mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠷⠼⠃⠼⠁⠌⠃⠨⠌⠭⠐⠖⠽⠾")?;
    Ok(())
}

#[test]
fn fraction_6_4_3() -> Result<()> {
    let expr = "<math><mfrac><mrow><mn>2</mn><mo>/</mo><mn>3</mn></mrow><mn>5</mn></mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠷⠼⠃⠸⠌⠼⠉⠨⠌⠼⠑⠾")?;
    Ok(())
}

#[test]
fn fraction_6_4_4() -> Result<()> {
    let expr = "<math><mfrac> <mrow><mfrac><mi>x</mi><mn>2</mn></mfrac><mo>+</mo><mfrac><mi>y</mi><mn>3</mn></mfrac></mrow> <mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow> </mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠰⠷⠷⠭⠨⠌⠼⠃⠾⠐⠖⠷⠽⠨⠌⠼⠉⠾⠨⠌⠭⠐⠖⠽⠾")?;
    Ok(())
}

#[test]
fn fraction_6_4_5() -> Result<()> {
    let expr = "<math><mfrac> <mrow><mfrac><mi>x</mi><mn>2</mn></mfrac><mo>+</mo><mfrac><mi>y</mi><mn>3</mn></mfrac></mrow> <mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow> </mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠰⠷⠷⠭⠨⠌⠼⠃⠾⠐⠖⠷⠽⠨⠌⠼⠉⠾⠨⠌⠭⠐⠖⠽⠾")?;
    Ok(())
}

#[test]
fn fraction_6_4_6() -> Result<()> {
    let expr = "<math><mtext>speed</mtext><mo>=</mo><mfrac><mtext>distance</mtext><mtext>time</mtext></mfrac></math>";
    test_from_braille("UEB", expr, "⠎⠏⠑⠫⠀⠐⠶⠀⠰⠷⠙⠊⠌⠨⠑⠨⠌⠐⠞⠰⠾")?;
    // other braille: uncontracted words.
    test_from_braille("UEB", expr, "⠎⠏⠑⠫⠀⠐⠶⠀⠰⠰⠷⠙⠊⠎⠞⠁⠝⠉⠑⠨⠌⠞⠊⠍⠑⠾")?;
    return Ok(());
}

#[test]
fn msup_7_3_2() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup><mi>y</mi></math>";
    test_from_braille("UEB", expr, "⠭⠰⠔⠼⠃⠽")?;
    Ok(())
}

#[test]
fn msup_7_3_3() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mrow><mn>2</mn><mi>y</mi></mrow></msup></math>";
    test_from_braille("UEB", expr, "⠰⠰⠭⠔⠣⠼⠃⠽⠜")?;
    Ok(())
}

#[test]
fn msup_7_3_4() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mi>y</mi></msup><mo>+</mo><mn>1</mn></math>";
    test_from_braille("UEB", expr, "⠭⠰⠔⠽⠐⠖⠼⠁")?;
    Ok(())
}

#[test]
fn msup_7_3_6() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mrow><mi>y</mi><mo>+</mo><mn>1</mn></mrow></msup><mo>+</mo><mn>3</mn></math>";
    test_from_braille("UEB", expr, "⠰⠰⠭⠔⠣⠽⠐⠖⠼⠁⠜⠐⠖⠼⠉")?;
    Ok(())
}

#[test]
fn msup_7_3_7() -> Result<()> {
    // equivalent: the fraction is one character in the output test. Braille has the same cells for an mfrac.
    let expr = "<math><msup><mi>x</mi><mfrac><mn>2</mn><mn>3</mn></mfrac></msup></math>";
    test_from_braille("UEB", expr, "⠭⠰⠔⠼⠃⠌⠉")?;
    return Ok(());
}

#[test]
fn msup_7_3_11() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mfrac><mi>a</mi><mi>b</mi></mfrac></msup><mi>y</mi><mo>=</mo><mi>x</mi></math>";
    test_from_braille("UEB", expr, "⠰⠰⠭⠔⠷⠁⠨⠌⠃⠾⠽⠀⠐⠶⠀⠰⠭")?;
    // other braille: in a grade 1 passage, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠰⠭⠔⠷⠁⠨⠌⠃⠾⠽⠀⠐⠶⠀⠭⠰⠄")?;
    return Ok(());
}

#[test]
fn msup_7_4_1() -> Result<()> {
    let expr = "<math><msup><mi>e</mi><msup><mi>x</mi><mn>2</mn></msup></msup></math>";
    test_from_braille("UEB", expr, "⠰⠰⠑⠔⠣⠭⠔⠼⠃⠜")?;
    Ok(())
}

#[test]
fn msup_7_4_2() -> Result<()> {
    let expr = "<math><msup><mi>e</mi><mrow><mo>(</mo><msup><mi>x</mi><mn>2</mn></msup><mo>)</mo></mrow></msup></math>";
    test_from_braille("UEB", expr, "⠰⠰⠑⠔⠐⠣⠭⠔⠼⠃⠐⠜")?;
    Ok(())
}

#[test]
fn msub_7_4_3() -> Result<()> {
    let expr = "<math><msub><mi>P</mi><msub><mi>x</mi><mi>i</mi></msub></msub></math>";
    test_from_braille("UEB", expr, "⠰⠰⠠⠏⠢⠣⠭⠢⠊⠜")?;
    Ok(())
}

#[test]
fn msup_7_5_1() -> Result<()> {
    let expr = "<math><mn>0</mn><mo>.</mo><mn>0045</mn><mo>=</mo>
        <mn>4</mn><mo>.</mo><mn>5</mn><mo>×</mo><msup><mn>10</mn><mrow><mo>-</mo><mn>3</mn></mrow></msup>
        </math>";
    test_from_braille("UEB", expr, "⠼⠚⠲⠚⠚⠙⠑⠀⠐⠶⠀⠼⠙⠲⠑⠐⠦⠼⠁⠚⠔⠣⠐⠤⠼⠉⠜")?;
    return Ok(());
}

#[test]
fn msup_7_5_3() -> Result<()> {
    let expr = "<math><msup><mi>a</mi><mrow><mo>-</mo><mn>2</mn><mi>b</mi></mrow></msup></math>";
    test_from_braille("UEB", expr, "⠰⠰⠁⠔⠣⠐⠤⠼⠃⠰⠃⠜")?;
    Ok(())
}

#[test]
fn msup_7_6_2() -> Result<()> {
    let expr = "<math><msup><mi mathvariant='normal'>H</mi><mo>+</mo></msup></math>";
    test_from_braille("UEB", expr, "⠠⠓⠰⠔⠐⠖")?;
    Ok(())
}

#[test]
fn msubsup_7_7_1() -> Result<()> {
    let expr = "<math><msubsup><mi>x</mi><mn>1</mn><mn>2</mn></msubsup><mo>=</mo><msubsup><mi>y</mi><mn>2</mn><mn>3</mn></msubsup></math>";
    test_from_braille("UEB", expr, "⠭⠰⠢⠼⠁⠔⠼⠃⠀⠐⠶⠀⠽⠰⠢⠼⠃⠔⠼⠉")?;
    // other braille: in a grade 1 passage, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠰⠭⠢⠼⠁⠔⠼⠃⠀⠐⠶⠀⠽⠢⠼⠃⠔⠼⠉⠰⠄")?;
    return Ok(());
}

#[test]
fn msubsup_7_7_2() -> Result<()> {
    let expr = "<math><msub><msup><mi>x</mi><mn>2</mn></msup><mi>k</mi></msub></math>";
    test_from_braille("UEB", expr, "⠭⠰⠔⠼⠃⠢⠅")?;
    Ok(())
}

#[test]
fn pre_msubsup_7_8_1() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>U</mi><mprescripts/><mn>92</mn><mn>238</mn></mmultiscripts></math>";
    test_from_braille("UEB", expr, "⠰⠢⠼⠊⠃⠔⠼⠃⠉⠓⠠⠥")?;
    Ok(())
}

#[test]
fn pre_sup_7_8_2() -> Result<()> {
    let expr = "<math><mmultiscripts><mn>2</mn><mprescripts/><none/><mo>-</mo></mmultiscripts>
            <mo>+</mo><mmultiscripts><mn>3</mn><mprescripts/><none/><mo>-</mo></mmultiscripts>
            <mo>=</mo><mmultiscripts><mn>5</mn><mprescripts/><none/><mo>-</mo></mmultiscripts>
        </math>";
    test_from_braille("UEB", expr, "⠰⠔⠐⠤⠼⠃⠐⠖⠔⠐⠤⠼⠉⠀⠐⠶⠀⠰⠔⠐⠤⠼⠑")?;
    // other braille: in a grade 1 passage, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠰⠔⠐⠤⠼⠃⠐⠖⠔⠐⠤⠼⠉⠀⠐⠶⠀⠔⠐⠤⠼⠑⠰⠄")?;
    return Ok(());
}

#[test]
fn sum_7_9_1() -> Result<()> {
    let expr = "<math><munderover><mo>∑</mo><mrow><mi>x</mi><mo>=</mo><mn>1</mn></mrow><mi>n</mi></munderover>
            <msubsup><mi>x</mi><mi>i</mi><mn>2</mn></msubsup></math>";
    test_from_braille("UEB", expr, "⠠⠨⠎⠨⠢⠰⠣⠭⠐⠶⠼⠁⠜⠨⠔⠝⠭⠢⠊⠔⠼⠃")?;
    // other braille: with a grade 1 word indicator, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠠⠨⠎⠨⠢⠣⠭⠐⠶⠼⠁⠜⠨⠔⠝⠭⠢⠊⠔⠼⠃")?;
    return Ok(());
}

#[test]
fn lim_7_9_2() -> Result<()> {
    let expr = "<math><munder><mi>lim</mi><mrow><mi>x</mi><mo>→</mo><mi>a</mi></mrow></munder>
            <mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>=</mo><mn>1</mn></math>";
    test_from_braille("UEB", expr, "⠰⠰⠇⠊⠍⠨⠢⠣⠭⠳⠕⠁⠜⠋⠐⠣⠭⠐⠜⠀⠐⠶⠀⠼⠁")?;
    return Ok(());
}

#[test]
fn sqrt_8_1_1() -> Result<()> {
    let expr = "<math><msqrt><mn>9</mn></msqrt><mo>=</mo><mn>3</mn></math>";
    test_from_braille("UEB", expr, "⠰⠩⠼⠊⠬⠀⠐⠶⠀⠼⠉")?;
    Ok(())
}

#[test]
fn sqrt_8_1_2() -> Result<()> {
    let expr = "<math><mi>r</mi><mo>=</mo>
        <msqrt><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></msqrt></math>";
    test_from_braille("UEB", expr, "⠰⠗⠀⠐⠶⠀⠰⠰⠩⠭⠔⠼⠃⠐⠖⠽⠔⠼⠃⠬")?;
    // other braille: in a grade 1 passage, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠰⠗⠀⠐⠶⠀⠩⠭⠔⠼⠃⠐⠖⠽⠔⠼⠃⠬⠰⠄")?;
    return Ok(());
}

#[test]
fn sqrt_8_1_3() -> Result<()> {
    let expr = "<math>
    <msqrt>
      <mfrac>
        <mrow><mn>783.2</mn><mo>×</mo><mn>6.547</mn></mrow>
        <mn>0.4628</mn>
      </mfrac>
    </msqrt>
  </math>";
    test_from_braille("UEB", expr, "⠰⠰⠩⠷⠼⠛⠓⠉⠲⠃⠐⠦⠼⠋⠲⠑⠙⠛⠨⠌⠼⠚⠲⠙⠋⠃⠓⠾⠬")?;
    return Ok(());
}

#[test]
fn sqrt_8_1_4() -> Result<()> {
    let expr = "<math>
      <mi>x</mi> <mo>=</mo>
      <mfrac>
       <mrow>
        <mo>−</mo><mi>b</mi><mo>±</mo>
        <msqrt>
          <msup><mi>b</mi> <mn>2</mn></msup>
          <mo>−</mo><mn>4</mn><mi>a</mi><mi>c</mi>
        </msqrt>
        </mrow>
       <mrow><mn>2</mn><mi>a</mi></mrow>
      </mfrac>
      </math>
    ";
    test_from_braille("UEB", expr, "⠰⠭⠀⠐⠶⠀⠰⠰⠷⠐⠤⠃⠸⠖⠩⠃⠔⠼⠃⠐⠤⠼⠙⠰⠁⠉⠬⠨⠌⠼⠃⠰⠁⠾")?;
    // other braille: in a grade 1 passage, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠰⠭⠀⠐⠶⠀⠷⠐⠤⠃⠸⠖⠩⠃⠔⠼⠃⠐⠤⠼⠙⠰⠁⠉⠬⠨⠌⠼⠃⠰⠁⠾⠰⠄")?;
    return Ok(());
}

#[test]
fn root_8_2_1() -> Result<()> {
    let expr = "<math><mroot><mn>8</mn><mn>3</mn></mroot><mo>=</mo><mn>2</mn></math>";
    test_from_braille("UEB", expr, "⠰⠰⠩⠔⠼⠉⠼⠓⠬⠀⠐⠶⠀⠼⠃")?;
    Ok(())
}

#[test]
fn root_8_2_2() -> Result<()> {
    let expr = "<math><mi>q</mi><mo>=</mo>
        <mroot><mrow>
        <msup><mi>x</mi><mn>3</mn></msup><mo>+</mo>
        <msup><mi>y</mi><mn>3</mn></msup><mo>+</mo>
        <msup><mi>z</mi><mn>3</mn></msup>
        </mrow><mn>3</mn></mroot></math>";
    test_from_braille("UEB", expr, "⠰⠟⠀⠐⠶⠀⠰⠰⠩⠔⠼⠉⠭⠔⠼⠉⠐⠖⠽⠔⠼⠉⠐⠖⠵⠔⠼⠉⠬")?;
    // other braille: in a grade 1 passage, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠰⠟⠀⠐⠶⠀⠩⠔⠼⠉⠭⠔⠼⠉⠐⠖⠽⠔⠼⠉⠐⠖⠵⠔⠼⠉⠬⠰⠄")?;
    return Ok(());
}

#[test]
fn root_8_2_3() -> Result<()> {
    let expr = "<math><mroot><mrow><mi>x</mi><mi>y</mi></mrow><mrow><mi>m</mi><mi>n</mi></mrow></mroot></math>";
    test_from_braille("UEB", expr, "⠰⠰⠩⠔⠣⠍⠝⠜⠭⠽⠬")?;
    Ok(())
}

#[test]
fn root_8_2_4() -> Result<()> {
    let expr = "<math> <msup><mn>81</mn><mfrac><mn>3</mn><mn>4</mn></mfrac></msup> <mo>=</mo> <msup><mrow><mo>(</mo><mroot><mn>81</mn><mn>4</mn></mroot><mo>)</mo></mrow><mn>3</mn></msup><mo>=</mo> <msup><mrow><mo>(</mo><msqrt><msqrt><mn>81</mn></msqrt></msqrt><mo>)</mo></mrow><mn>3</mn></msup><mo>=</mo> <msup><mrow><mo>(</mo><msqrt><mn>9</mn></msqrt><mo>)</mo></mrow><mn>3</mn></msup> <mo>=</mo> <msup><mn>3</mn><mn>3</mn></msup> <mo>=</mo> <mn>27</mn> </math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠼⠓⠁⠔⠼⠉⠌⠙⠀⠐⠶⠀⠐⠣⠩⠔⠼⠙⠼⠓⠁⠬⠐⠜⠔⠼⠉⠀⠐⠶⠀⠐⠣⠩⠩⠼⠓⠁⠬⠬⠐⠜⠔⠼⠉⠀⠐⠶⠀⠐⠣⠩⠼⠊⠬⠐⠜⠔⠼⠉⠀⠐⠶⠀⠼⠉⠔⠼⠉⠀⠐⠶⠀⠼⠃⠛⠰⠄")?;
    Ok(())
}

#[test]
fn root_letter_base() -> Result<()> {
    let expr = "<math><mroot><mi>b</mi><mn>3</mn></mroot><mroot><mi>x</mi><mn>3</mn></mroot></math>";
    test_from_braille("UEB", expr, "⠰⠰⠩⠔⠼⠉⠰⠃⠬⠩⠔⠼⠉⠭⠬")?;
    Ok(())
}

#[test]
fn spacing_9_3_1_1() -> Result<()> {
    let expr = "<math> <mi>Sin</mi><mo>&#x2061;</mo> <mn>30</mn> </math>";
    test_from_braille("UEB", expr, "⠠⠎⠊⠝⠼⠉⠚")?;
    return Ok(());
}

#[test]
fn spacing_9_3_1_2() -> Result<()> {
    let expr = "<math><mn>3</mn><mi>tan</mi><mn>45</mn><mo>°</mo></math>";
    test_from_braille("UEB", expr, "⠼⠉⠞⠁⠝⠼⠙⠑⠘⠚")?;
    return Ok(());
}

#[test]
fn spacing_9_3_1_3() -> Result<()> {
    let expr = "<math><mn>4</mn><mi>cos</mi><mn>5</mn><mi>x</mi></math>";
    test_from_braille("UEB", expr, "⠼⠙⠰⠉⠕⠎⠼⠑⠭")?;
    Ok(())
}

#[test]
fn spacing_9_3_2_1() -> Result<()> {
    let expr = "<math><mi>log</mi><mi>y</mi></math>";
    test_from_braille("UEB", expr, "⠇⠕⠛⠀⠰⠽")?;
    Ok(())
}

#[test]
fn spacing_9_3_2_2() -> Result<()> {
    let expr = "<math><mi>sin</mi><mi>θ</mi></math>";
    test_from_braille("UEB", expr, "⠎⠊⠝⠨⠹")?;
    return Ok(());
}

#[test]
fn spacing_9_3_2_3() -> Result<()> {
    let expr = "<math><mi>Sec</mi><mi>A</mi></math>";
    test_from_braille("UEB", expr, "⠠⠎⠑⠉⠠⠁")?;
    Ok(())
}

#[test]
fn spacing_9_3_2_4() -> Result<()> {
    let expr = "<math><mi>log</mi><mo>(</mo><mi>x</mi><mo>+</mo><mi>y</mi><mo>)</mo></math>";
    test_from_braille("UEB", expr, "⠇⠕⠛⠐⠣⠭⠐⠖⠽⠐⠜")?;
    Ok(())
}

#[test]
fn spacing_9_3_2_5() -> Result<()> {
    let expr = "<math><mi>Lim</mi><mfrac><mi>x</mi><mn>2</mn></mfrac></math>";
    test_from_braille("UEB", expr, "⠠⠇⠊⠍⠰⠷⠭⠨⠌⠼⠃⠾")?;
    // other braille: with a grade 1 word indicator, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠠⠇⠊⠍⠷⠭⠨⠌⠼⠃⠾")?;
    return Ok(());
}

#[test]
fn spacing_9_3_3_1() -> Result<()> {
    let expr = "<math><mi>x</mi><mi>sin</mi><mn>60</mn></math>";
    test_from_braille("UEB", expr, "⠰⠭⠀⠎⠊⠝⠼⠋⠚")?;
    return Ok(());
}

#[test]
fn spacing_9_3_3_2() -> Result<()> {
    let expr = "<math><mi>x</mi><mrow><mi>Sin</mi><mo>&#x2061;</mo><mn>60</mn></mrow></math>";
    test_from_braille("UEB", expr, "⠭⠠⠎⠊⠝⠼⠋⠚")?;
    return Ok(());
}

#[test]
fn spacing_9_3_3_3() -> Result<()> {
    let expr = "<math><mi>X</mi><mi>log</mi><mi>y</mi></math>";
    test_from_braille("UEB", expr, "⠰⠠⠭⠀⠇⠕⠛⠀⠰⠽")?;
    Ok(())
}

#[test]
fn spacing_9_3_3_4() -> Result<()> {
    let expr = "<math><mi>x</mi><mi>Log</mi><mi>y</mi></math>";
    test_from_braille("UEB", expr, "⠭⠠⠇⠕⠛⠀⠰⠽")?;
    Ok(())
}

#[test]
fn spacing_9_3_3_5() -> Result<()> {
    let expr = "<math>
        <mi>sin</mi><mo>&#x2061;</mo><mrow><mo>(</mo><mi>A</mi><mo>+</mo><mi>B</mi><mo>)</mo> </mrow>
        <mo>=</mo><mi>sin</mi><mo>&#x2061;</mo><mi>A</mi><mi>cos</mi><mo>&#x2061;</mo>  <mi>B</mi>
        <mo>+</mo><mi>cos</mi><mo>&#x2061;</mo><mi>A</mi><mi>sin</mi><mo>&#x2061;</mo><mi>B</mi></math>";
    test_from_braille("UEB", expr, "⠎⠊⠝⠐⠣⠠⠁⠐⠖⠠⠃⠐⠜⠀⠐⠶⠀⠎⠊⠝⠠⠁⠀⠉⠕⠎⠠⠃⠐⠖⠉⠕⠎⠠⠁⠀⠎⠊⠝⠠⠃")?;
    return Ok(());
}

#[test]
fn spacing_9_3_3_6() -> Result<()> {
    let expr = "<math><mi>sin</mi><mn>2</mn><mi>β</mi><mo>=</mo>
                <mn>2</mn><mi>sin</mi><mi>β</mi><mi>cos</mi><mi>β</mi></math>";
    test_from_braille("UEB", expr, "⠎⠊⠝⠼⠃⠨⠃⠀⠐⠶⠀⠼⠃⠎⠊⠝⠨⠃⠉⠕⠎⠨⠃")?;
    return Ok(());
}

#[test]
fn text_9_7_1_mtext() -> Result<()> {
    let expr = "<math><mtext>Pr</mtext><mo>(</mo><mi>A</mi><mo>&#xA0;</mo><mtext>and</mtext><mo>&#xA0;</mo><mi>B</mi><mo>)</mo><mo>=</mo> <mtext>Pr</mtext><mi>A</mi><mo>+</mo><mtext>Pr</mtext><mi>B</mi></math>";
    test_from_braille("UEB", expr, "⠠⠏⠗⠐⠣⠠⠁⠀⠯⠀⠰⠠⠃⠐⠜⠀⠐⠶⠀⠠⠏⠗⠠⠁⠐⠖⠠⠏⠗⠠⠃")?;
    Ok(())
}

#[test]
fn text_9_7_1() -> Result<()> {
    let expr = "<math><mi>Pr</mi><mo>(</mo><mi>A</mi><mo>&#xA0;</mo><mi>and</mi><mo>&#xA0;</mo><mi>B</mi><mo>)</mo><mo>=</mo> <mi>Pr</mi><mi>A</mi><mo>+</mo><mi>Pr</mi><mi>B</mi></math>";
    test_from_braille("UEB", expr, "⠠⠏⠗⠐⠣⠠⠁⠀⠯⠀⠰⠠⠃⠐⠜⠀⠐⠶⠀⠠⠏⠗⠠⠁⠐⠖⠠⠏⠗⠠⠃")?;
    Ok(())
}

#[test]
fn stat_9_7_2() -> Result<()> {
    let expr = "<math><mi>Exp</mi><mo>(</mo><mi>R</mi><mo>)</mo><mo>=</mo>
                            <mfrac><mi>n</mi><mn>2</mn></mfrac><mo>+</mo><mn>1</mn></math>";
    test_from_braille("UEB", expr, "⠠⠑⠭⠏⠐⠣⠠⠗⠐⠜⠀⠐⠶⠀⠰⠷⠝⠨⠌⠼⠃⠾⠐⠖⠼⠁")?;
    // other braille: with a grade 1 word indicator, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠠⠑⠭⠏⠐⠣⠠⠗⠐⠜⠀⠐⠶⠀⠰⠰⠷⠝⠨⠌⠼⠃⠾⠐⠖⠼⠁")?;
    return Ok(());
}

#[test]
fn set_10_1() -> Result<()> {
    let expr = "<math><mi>A</mi><mo>=</mo> <mfenced open='{' close='}'> <mrow><mn>1</mn><mo>,</mo><mn>2</mn><mo>,</mo><mn>3</mn><mo>,</mo><mn>4</mn></mrow> </mfenced></math>";
    test_from_braille("UEB", expr, "⠠⠁⠀⠐⠶⠀⠸⠣⠼⠁⠂⠀⠼⠃⠂⠀⠼⠉⠂⠀⠼⠙⠸⠜")?;
    Ok(())
}

#[test]
fn set_10_3() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>∈</mo><mi>A</mi><mo>∩</mo><mi>B</mi></math>";
    test_from_braille("UEB", expr, "⠼⠉⠀⠘⠑⠀⠠⠁⠨⠦⠠⠃")?;
    return Ok(());
}

#[test]
fn set_10_4() -> Result<()> {
    let expr = "<math><mi>A</mi><mo>∩</mo><mi>B</mi><mo>⊂</mo><mi>A</mi><mo>∪</mo><mi>B</mi></math>";
    test_from_braille("UEB", expr, "⠠⠁⠨⠦⠠⠃⠀⠘⠣⠀⠠⠁⠨⠖⠠⠃")?;
    return Ok(());
}

#[test]
fn set_10_5() -> Result<()> {
    let expr = "<math><msup><mi>A</mi><mo>'</mo></msup><mo>∪</mo><msup><mi>B</mi><mo>'</mo></msup><mo>=</mo>
                        <msup><mrow><mo>(</mo><mi>A</mi><mo>∩</mo><mi>B</mi><mo>)</mo></mrow><mo>'</mo></msup></math>";
    test_from_braille("UEB", expr, "⠰⠰⠠⠁⠶⠨⠖⠠⠃⠶⠀⠐⠶⠀⠐⠣⠠⠁⠨⠦⠠⠃⠐⠜⠰⠶")?;
    // other braille: in a grade 1 passage, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠰⠠⠁⠶⠨⠖⠠⠃⠶⠀⠐⠶⠀⠐⠣⠠⠁⠨⠦⠠⠃⠐⠜⠶⠰⠄")?;
    return Ok(());
}

#[test]
fn set_10_6() -> Result<()> {
    let expr = "<math><mo>[</mo><mo>(</mo><mi>p</mi><mo>∨</mo><mi>q</mi><mo>)</mo><mo>∧</mo><mo>¬</mo><mi>p</mi><mo>]</mo>
                <mo>⊢</mo><mi>q</mi></math>";
    test_from_braille("UEB", expr, "⠨⠣⠐⠣⠏⠈⠖⠟⠐⠜⠈⠦⠈⠹⠏⠨⠜⠀⠸⠒⠀⠰⠟")?;
    return Ok(());
}

#[test]
fn example_11_5_1_2() -> Result<()> {
    let expr = "<math><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠰⠷⠙⠽⠨⠌⠙⠭⠾")?;
    return Ok(());
}

#[test]
fn example_11_5_1_3() -> Result<()> {
    let expr = "<math><mi>f</mi><mo>'</mo><mo>(</mo><mi>x</mi><mo>)</mo></math>";
    test_from_braille("UEB", expr, "⠋⠰⠶⠐⠣⠭⠐⠜")?;
    Ok(())
}

#[test]
fn example_11_5_1_4() -> Result<()> {
    let expr = "<math><mfrac><mrow><mo>∂</mo><mi>y</mi></mrow><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠰⠷⠈⠙⠽⠨⠌⠈⠙⠭⠾")?;
    return Ok(());
}

#[test]
fn example_11_5_2() -> Result<()> {
    // equivalent: d is an mo in the output test. Braille has the same cells when it is an mi.
    let expr = "<math><msubsup><mo>∫</mo><mn>2</mn><mn>3</mn></msubsup><mrow><mo>(</mo><mn>2</mn><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo></mrow><mi>d</mi><mi>x</mi><mo>=</mo><msubsup><mrow><mo>[</mo><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mi>x</mi><mo>]</mo></mrow><mn>2</mn><mn>3</mn></msubsup><mo>=</mo><mrow><mo>(</mo><msup><mn>3</mn><mn>2</mn></msup><mo>+</mo><mn>3</mn><mo>)</mo></mrow><mo>-</mo><mrow><mo>(</mo><msup><mn>2</mn><mn>2</mn></msup><mo>+</mo><mn>2</mn><mo>)</mo></mrow><mo>=</mo><mn>12</mn><mo>-</mo><mn>6</mn><mo>=</mo><mn>6</mn></math>";
    test_from_braille("UEB", expr, "⠰⠰⠮⠢⠼⠃⠔⠼⠉⠐⠣⠼⠃⠭⠐⠖⠼⠁⠐⠜⠙⠭⠀⠐⠶⠀⠨⠣⠭⠰⠔⠼⠃⠐⠖⠭⠨⠜⠢⠼⠃⠔⠼⠉⠀⠐⠶⠀⠐⠣⠼⠉⠔⠼⠃⠐⠖⠼⠉⠐⠜⠐⠤⠐⠣⠼⠃⠔⠼⠃⠐⠖⠼⠃⠐⠜⠀⠐⠶⠀⠼⠁⠃⠐⠤⠼⠋⠀⠐⠶⠀⠼⠋")?;
    // other braille: in a grade 1 passage, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠰⠮⠢⠼⠃⠔⠼⠉⠐⠣⠼⠃⠭⠐⠖⠼⠁⠐⠜⠙⠭⠀⠐⠶⠀⠨⠣⠭⠔⠼⠃⠐⠖⠭⠨⠜⠢⠼⠃⠔⠼⠉⠀⠐⠶⠀⠐⠣⠼⠉⠔⠼⠃⠐⠖⠼⠉⠐⠜⠐⠤⠐⠣⠼⠃⠔⠼⠃⠐⠖⠼⠃⠐⠜⠀⠐⠶⠀⠼⠁⠃⠐⠤⠼⠋⠀⠐⠶⠀⠼⠋⠰⠄")?;
    return Ok(());
}

#[test]
fn example_11_5_3() -> Result<()> {
    let expr = "<math>
        <msup><mrow/><mi>n</mi></msup>
        <msub><mi>C</mi><mi>r</mi></msub>
        <mo>=</mo>
        <mrow>
            <mo minsize='2.047em' maxsize='2.047em'>(</mo>
            <mfrac linethickness='0'><mi>n</mi><mi>r</mi></mfrac>
            <mo minsize='2.047em' maxsize='2.047em'>)</mo>
        </mrow>
        <mo>=</mo>
        <mfrac>
            <mrow><mi>n</mi><mo>!</mo></mrow>
            <mrow><mi>r</mi><mo>!</mo><mo stretchy='false'>(</mo><mi>n</mi><mo>−</mo><mi>r</mi><mo stretchy='false'>)</mo><mo>!</mo></mrow>
        </mfrac>
    </math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠔⠝⠠⠉⠢⠗⠀⠐⠶⠀⠐⠣⠝⠻⠗⠐⠜⠀⠐⠶⠀⠷⠝⠖⠨⠌⠗⠖⠐⠣⠝⠐⠤⠗⠐⠜⠖⠾⠰⠄")?;
    // other braille: with a grade 1 indicator that is not needed in a grade 1 passage.
    test_from_braille("UEB", expr, "⠰⠰⠰⠔⠝⠠⠉⠢⠗⠀⠐⠶⠀⠐⠣⠝⠰⠻⠗⠐⠜⠀⠐⠶⠀⠷⠝⠖⠨⠌⠗⠖⠐⠣⠝⠐⠤⠗⠐⠜⠖⠾⠰⠄")?;
    return Ok(());
}

#[test]
fn example_11_5_4() -> Result<()> {
    // equivalent: ◦ (U+25E6) in the output test. Braille has the same cells for ∘, which GTM 3 gives for the hollow dot.
    let expr = "<math><mi>a</mi><mo>∗</mo><mo>(</mo><mi>b</mi><mo>∘</mo><mi>c</mi><mo>)</mo><mo>=</mo><mo>(</mo><mi>a</mi><mo>∗</mo><mi>b</mi><mo>)</mo><mo>∘</mo><mo>(</mo><mi>a</mi><mo>∗</mo><mi>c</mi><mo>)</mo></math>";
    test_from_braille("UEB", expr, "⠁⠐⠔⠐⠣⠃⠐⠴⠉⠐⠜⠀⠐⠶⠀⠐⠣⠁⠐⠔⠃⠐⠜⠐⠴⠐⠣⠁⠐⠔⠉⠐⠜")?;
    return Ok(());
}

#[test]
fn example_11_5_5_2() -> Result<()> {
    let expr = "<math>
    <msup>
      <mi>f</mi>
      <mrow> <mo>−</mo> <mn>1</mn> </mrow>
    </msup>
    <mo>:</mo>
    <mi>Y</mi>
    <mo>→</mo>
    <mi>X</mi>
  </math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠋⠔⠣⠐⠤⠼⠁⠜⠒⠀⠠⠽⠀⠳⠕⠀⠠⠭⠰⠄")?;
    return Ok(());
}

#[test]
fn example_11_5_5_3() -> Result<()> {
    let expr = "<math>
        <mi mathvariant='normal'>∀</mi>
        <mi>y</mi>
        <mo>∈</mo>
        <mi>Y</mi>
        <mstyle scriptlevel='0'>  <mspace width='0.278em'></mspace> </mstyle>
        <mi mathvariant='normal'>∃</mi>
        <mi>x</mi>
        <mo>∈</mo>
        <mi>X</mi>
  </math>";
    test_from_braille("UEB", expr, "⠘⠁⠽⠀⠘⠑⠀⠰⠠⠽⠀⠘⠢⠭⠀⠘⠑⠀⠰⠠⠭")?;
    // other braille: in a grade 1 passage, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠰⠘⠁⠽⠀⠘⠑⠀⠠⠽⠀⠘⠢⠭⠀⠘⠑⠀⠠⠭⠰⠄")?;
    return Ok(());
}

#[test]
fn example_11_5_6() -> Result<()> {
    let expr = "<math> <mo>{</mo>
            <mo>(</mo> <mi>x</mi> <mo>,</mo> <mi>y</mi> <mo>)</mo>
            <mo>|</mo>
            <mi>x</mi> <mo>+</mo> <mi>y</mi> <mo>=</mo> <mn>6</mn>
            return Ok(());
        <mo>}</mo> </math>";
    test_from_braille("UEB", expr, "⠸⠣⠐⠣⠰⠭⠂⠀⠰⠽⠐⠜⠀⠸⠳⠀⠭⠐⠖⠽⠀⠐⠶⠀⠼⠋⠸⠜")?;
    // other braille: in a grade 1 passage, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠰⠸⠣⠐⠣⠭⠂⠀⠽⠐⠜⠀⠸⠳⠀⠭⠐⠖⠽⠀⠐⠶⠀⠼⠋⠸⠜⠰⠄")?;
    return Ok(());
}

#[test]
fn example_11_6_math_variant() -> Result<()> {
    // equivalent: the letter is fraktur in the output test. UEB has one indicator for all the letters that name sets (GTM 11.6), and this is the set of real numbers.
    let expr = "<math><mi>ℝ</mi></math>";
    test_from_braille("UEB", expr, "⠈⠆⠰⠠⠗")?;
    return Ok(());
}

#[test]
fn example_11_6() -> Result<()> {
    // equivalent: the letter is fraktur in the output test. UEB has one indicator for all the letters that name sets (GTM 11.6), and this is the set of real numbers.
    let expr = "<math><mi>ℝ</mi></math>";
    test_from_braille("UEB", expr, "⠈⠆⠰⠠⠗")?;
    return Ok(());
}

#[test]
fn bar_over_12_1_1() -> Result<()> {
    let expr = "<math><mover><mi>x</mi><mo>_</mo></mover><mo>=</mo>
        <mfrac><mrow><mn>10</mn><mo>+</mo><mn>11</mn><mo>+</mo><mn>12</mn></mrow><mn>3</mn></mfrac></math>";
    test_from_braille("UEB", expr, "⠭⠰⠱⠀⠐⠶⠀⠰⠷⠼⠁⠚⠐⠖⠼⠁⠁⠐⠖⠼⠁⠃⠨⠌⠼⠉⠾")?;
    // other braille: in a grade 1 passage, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠰⠭⠱⠀⠐⠶⠀⠷⠼⠁⠚⠐⠖⠼⠁⠁⠐⠖⠼⠁⠃⠨⠌⠼⠉⠾⠰⠄")?;
    return Ok(());
}

#[test]
fn bar_under_12_1_2() -> Result<()> {
    let expr = "<math><munder><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>_</mo></munder></math>";
    test_from_braille("UEB", expr, "⠰⠰⠣⠭⠐⠖⠽⠜⠠⠱")?;
    Ok(())
}

#[test]
fn bar_menclose_12_1_2() -> Result<()> {
    let expr = "<math><menclose notation='bottom'><mi>x</mi><mo>+</mo><mi>y</mi></menclose></math>";
    test_from_braille("UEB", expr, "⠰⠰⠣⠭⠐⠖⠽⠜⠠⠱")?;
    return Ok(());
}

#[test]
fn dot_12_1_4() -> Result<()> {
    let expr = "<math><mn>0</mn><mo>.</mo><mover><mn>3</mn><mo>.</mo></mover></math>";
    test_from_braille("UEB", expr, "⠼⠚⠲⠣⠼⠉⠜⠘⠲")?;
    return Ok(());
}

#[test]
fn dot_12_1_5() -> Result<()> {
    let expr = "<math><mn>0</mn><mo>.</mo><mn>56</mn><mover><mn>1</mn><mo>˙</mo></mover>
            <mn>2</mn><mover><mn>3</mn><mo>˙</mo></mover></math>";
    test_from_braille("UEB", expr, "⠼⠚⠲⠑⠋⠣⠼⠁⠜⠘⠲⠼⠃⠣⠼⠉⠜⠘⠲")?;
    return Ok(());
}

#[test]
fn dot_12_1_6_single() -> Result<()> {
    let expr = "<math><mover><mi>x</mi><mo>˙</mo></mover></math>";
    test_from_braille("UEB", expr, "⠭⠘⠲")?;
    return Ok(());
}

#[test]
fn dot_12_1_6_double() -> Result<()> {
    let expr = "<math><mover><mi>x</mi><mo>¨</mo></mover></math>";
    test_from_braille("UEB", expr, "⠰⠰⠭⠨⠔⠣⠲⠲⠜")?;
    return Ok(());
}

#[test]
fn hat_12_1_7() -> Result<()> {
    let expr = "<math><mi>A</mi><mover><mi>B</mi><mo>^</mo></mover><mi>C</mi></math>";
    test_from_braille("UEB", expr, "⠠⠁⠠⠃⠰⠐⠱⠠⠉")?;
    Ok(())
}

#[test]
fn arrow_over_12() -> Result<()> {
    let expr = "<math><mover><mi>x</mi><mo>→</mo></mover></math>";
    test_from_braille("UEB", expr, "⠭⠰⠘⠱")?;
    Ok(())
}

#[test]
fn arrow_under_12() -> Result<()> {
    let expr = "<math><munder><mi>x</mi><mo>→</mo></munder></math>";
    test_from_braille("UEB", expr, "⠭⠰⠠⠘⠱")?;
    Ok(())
}

#[test]
fn bar_12_2_1() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mover><mi>y</mi><mo>¯</mo></mover></msup></math>";
    test_from_braille("UEB", expr, "⠰⠰⠭⠔⠣⠽⠱⠜")?;
    return Ok(());
}

#[test]
fn bar_12_2_2() -> Result<()> {
    let expr = "<math><mover><msup><mi>x</mi><mi>y</mi></msup><mo>¯</mo></mover></math>";
    test_from_braille("UEB", expr, "⠰⠰⠣⠭⠔⠽⠜⠱")?;
    return Ok(());
}

#[test]
fn arrow_13_1_1() -> Result<()> {
    // GTM 13.1: n → 0 (n tends to zero)
    // input only: MathCAT writes ⠰⠝⠀⠰⠳⠕⠀⠼⠚, with grade 1 symbol indicators instead of a grade 1 passage.
    let expr = "<math><mi>n</mi><mo>→</mo><mn>0</mn></math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠝⠀⠳⠕⠀⠼⠚⠰⠄")?;
    return Ok(());
}

#[test]
fn arrow_13_2_1() -> Result<()> {
    // GTM 13.2: a double shafted medium length right pointing arrow
    let expr = "<math><mo>⇒</mo></math>";
    test_from_braille("UEB", expr, "⠰⠳⠶⠶⠕")?;
    return Ok(());
}

#[test]
fn arrow_13_2_2() -> Result<()> {
    // GTM 13.2: a medium arrow pointing up with a sharp turn to the right
    let expr = "<math><mo>↱</mo></math>";
    test_from_braille("UEB", expr, "⠰⠳⠲⠲⠬")?;
    return Ok(());
}

#[test]
fn arrow_13_2_3() -> Result<()> {
    // GTM 13.2: a medium length right pointing arrow bending clockwise
    let expr = "<math><mo>↷</mo></math>";
    test_from_braille("UEB", expr, "⠰⠳⠢⠢⠕")?;
    return Ok(());
}

#[test]
fn arrow_13_3_1() -> Result<()> {
    // GTM 13.3: the common horizontal bidirectional arrow
    let expr = "<math><mo>↔</mo></math>";
    test_from_braille("UEB", expr, "⠰⠳⠺⠗⠕")?;
    return Ok(());
}

#[test]
fn arrow_13_3_2() -> Result<()> {
    // GTM 13.3: a horizontal bidirectional arrow, tilted from lower left to upper right
    let expr = "<math><mo>⤢</mo></math>";
    test_from_braille("UEB", expr, "⠰⠳⠺⠗⠎")?;
    return Ok(());
}

#[test]
fn arrow_13_3_3() -> Result<()> {
    // GTM 13.3: an otherwise ordinary right arrow, with tail and head tips
    let expr = "<math><mo>↣</mo></math>";
    test_from_braille("UEB", expr, "⠰⠳⠗⠗⠕")?;
    return Ok(());
}

#[test]
fn arrow_13_3_4() -> Result<()> {
    // GTM 13.3: an otherwise ordinary right arrow, with two head tips
    let expr = "<math><mo>↠</mo></math>";
    test_from_braille("UEB", expr, "⠰⠳⠒⠒⠗⠗⠕")?;
    return Ok(());
}

#[test]
fn arrow_13_3_5() -> Result<()> {
    // GTM 13.3: an otherwise ordinary left arrow, with tail and head tips
    let expr = "<math><mo>↢</mo></math>";
    test_from_braille("UEB", expr, "⠰⠳⠗⠗⠪")?;
    return Ok(());
}

#[test]
fn arrow_13_3_6() -> Result<()> {
    // GTM 13.3: an otherwise ordinary left arrow, with two head tips
    let expr = "<math><mo>↞</mo></math>";
    test_from_braille("UEB", expr, "⠰⠳⠒⠒⠗⠗⠪")?;
    return Ok(());
}

#[test]
fn arrow_13_3_7() -> Result<()> {
    // GTM 13.3: a right arrow with a straight tail tip and a normal head tip
    let expr = "<math><mo>↦</mo></math>";
    test_from_braille("UEB", expr, "⠰⠳⠳⠗⠕")?;
    return Ok(());
}

#[test]
fn arrow_13_3_8() -> Result<()> {
    // GTM 13.3: a common right arrow over a common left arrow (vertical juxtaposition)
    let expr = "<math><mo>⇄</mo></math>";
    test_from_braille("UEB", expr, "⠰⠳⠕⠻⠳⠪")?;
    return Ok(());
}

#[test]
fn arrow_13_3_9() -> Result<()> {
    // GTM 13.3: a half-barbed left arrow over a half-barbed right arrow (reversible chemical reaction)
    let expr = "<math><mo>⇋</mo></math>";
    test_from_braille("UEB", expr, "⠰⠳⠈⠗⠪⠻⠳⠠⠗⠕")?;
    return Ok(());
}

#[test]
fn arrow_16_1() -> Result<()> {
    // GTM 16: the equilibrium arrow, trend to the right
    let expr = "<math><mo>⥂</mo></math>";
    test_from_braille("UEB", expr, "⠐⠸⠶")?;
    return Ok(());
}

#[test]
fn arrow_16_2() -> Result<()> {
    // GTM 16: the equilibrium arrow, trend to the left
    let expr = "<math><mo>⥄</mo></math>";
    test_from_braille("UEB", expr, "⠈⠸⠶")?;
    return Ok(());
}

#[test]
fn shape_14_1_1_1() -> Result<()> {
    let expr = "<math><mo>△</mo><mo>&#xA0;</mo><mi>A</mi><mi>B</mi><mi>C</mi></math>";
    test_from_braille("UEB", expr, "⠰⠫⠼⠉⠀⠠⠠⠁⠃⠉")?;
    return Ok(());
}

#[test]
fn shape_14_1_2_1() -> Result<()> {
    let expr = "<math><mo>△</mo><mtext>ABC</mtext></math>";
    test_from_braille("UEB", expr, "⠰⠫⠼⠉⠱⠠⠠⠁⠃⠉")?;
    return Ok(());
}

#[test]
fn shape_14_1_2_2() -> Result<()> {
    let expr = "<math><mo>{</mo><mo>□</mo><mo>,</mo>
                            <mo>&#xA0;</mo><mo>◍</mo><mo>,</mo>
                            <mo>&#xA0;</mo><mo>▲</mo><mo>,</mo>
                            return Ok(());
                            <mo>&#xA0;</mo><mo>▧</mo><mo>&#xA0;</mo><mo>…</mo><mo>}</mo></math>";
    test_from_braille("UEB", expr, "⠸⠣⠰⠫⠼⠙⠱⠂⠀⠨⠫⠿⠱⠂⠀⠸⠫⠼⠉⠱⠂⠀⠨⠫⠼⠙⠀⠲⠲⠲⠸⠜")?;
    return Ok(());
}

#[test]
fn binomial_14_3_3_2() -> Result<()> {
    let expr = "<math><mfenced><mfrac linethickness='0'><mi>n</mi><mi>r</mi></mfrac></mfenced></math>";
    test_from_braille("UEB", expr, "⠐⠣⠝⠰⠻⠗⠐⠜")?;
    Ok(())
}

#[test]
fn binomial_14_3_3_2_mtable() -> Result<()> {
    // equivalent: the output test has a table with two rows. The braille is the same as for binomial_14_3_3_2.
    let expr = "<math><mfenced><mfrac linethickness='0'><mi>n</mi><mi>r</mi></mfrac></mfenced></math>";
    test_from_braille("UEB", expr, "⠐⠣⠝⠰⠻⠗⠐⠜")?;
    return Ok(());
}

#[test]
fn matrix_15_2_1() -> Result<()> {
    // Parallel to braille::UEB::iceb::matrix_15_2_1 (I = identity matrix).
    let expr = r#"<math><mi>I</mi><mo>=</mo>
       <mrow><mo>(</mo><mtable>
          <mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr>
          <mtr><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr>
        </mtable><mo>)</mo>
      </mrow></math>"#;
    test_from_braille("UEB", expr, "⠠⠊⠀⠐⠶⠀⠠⠐⠣⠼⠁⠀⠼⠚⠠⠐⠜⠸⠀⠠⠐⠣⠼⠚⠀⠼⠁⠠⠐⠜")?;
    Ok(())
}

#[test]
fn matrix_15_2_2() -> Result<()> {
    // Parallel to braille::UEB::iceb::matrix_15_2_2 (matrix multiplication).
    let expr = r#"<math>
      <mrow><mo>[</mo><mtable>
        <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
        <mtr><mtd><mn>4</mn></mtd><mtd><mn>5</mn></mtd><mtd><mn>6</mn></mtd></mtr>
      </mtable><mo>]</mo></mrow>
      <mrow><mo>[</mo><mtable>
        <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr>
        <mtr><mtd><mo>-</mo><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr>
        <mtr><mtd><mn>5</mn></mtd><mtd><mo>-</mo><mn>6</mn></mtd></mtr>
      </mtable><mo>]</mo></mrow>
    </math>"#;
    test_from_braille(
        "UEB",
        expr,
        "⠠⠨⠣⠼⠁⠀⠼⠃⠀⠼⠉⠠⠨⠜⠸⠀⠠⠨⠣⠼⠙⠀⠼⠑⠀⠼⠋⠠⠨⠜⠠⠨⠣⠼⠁⠀⠼⠃⠠⠨⠜⠸⠀⠠⠨⠣⠐⠤⠼⠉⠀⠼⠙⠠⠨⠜⠸⠀⠠⠨⠣⠼⠑⠀⠐⠤⠼⠋⠠⠨⠜",
    )?;
    Ok(())
}

#[test]
fn matrix_15_2_3() -> Result<()> {
    // Parallel to braille::UEB::iceb::matrix_15_2_3 ((a −b ; −c d)).
    let expr = r#"<math><mrow><mo>(</mo><mtable>
        <mtr><mtd><mi>a</mi></mtd><mtd><mrow><mo>-</mo><mi>b</mi></mrow></mtd></mtr>
        <mtr><mtd><mrow><mo>-</mo><mi>c</mi></mrow></mtd><mtd><mi>d</mi></mtd></mtr>
      </mtable><mo>)</mo></mrow></math>"#;
    test_from_braille("UEB", expr, "⠠⠐⠣⠁⠀⠐⠤⠃⠠⠐⠜⠸⠀⠠⠐⠣⠐⠤⠉⠀⠙⠠⠐⠜")?;
    Ok(())
}

#[test]
fn determinant_15_3_1() -> Result<()> {
    // Parallel to braille::UEB::iceb::determinant_15_3_1 (|P| = |a b; c d| = ad − bc).
    let expr = r#"<math>
      <mrow><mo>|</mo><mi>P</mi><mo>|</mo></mrow>
      <mo>=</mo>
      <mrow><mo>|</mo><mtable>
        <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr>
        <mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr>
      </mtable><mo>|</mo></mrow>
      <mo>=</mo>
      <mrow><mi>a</mi><mi>d</mi><mo>-</mo><mi>b</mi><mi>c</mi></mrow>
    </math>"#;
    test_from_braille(
        "UEB",
        expr,
        "⠸⠳⠠⠏⠸⠳⠀⠐⠶⠀⠠⠸⠳⠁⠀⠃⠠⠸⠳⠸⠀⠠⠸⠳⠉⠀⠙⠠⠸⠳⠀⠐⠶⠀⠁⠙⠐⠤⠃⠉",
    )?;
    Ok(())
}

#[test]
fn omission_15_4_1() -> Result<()> {
    // Parallel to braille::UEB::iceb::omission_15_4_1 (determinant with omission dots).
    let expr = r#"<math><mrow><mo>|</mo><mtable>
      <mtr>
        <mtd><msub><mi>a</mi><mn>11</mn></msub></mtd>
        <mtd><msub><mi>a</mi><mn>12</mn></msub></mtd>
        <mtd><mo>⋯</mo></mtd>
        <mtd><msub><mi>a</mi><mrow><mn>1</mn><mi>n</mi></mrow></msub></mtd>
      </mtr>
      <mtr>
        <mtd><msub><mi>a</mi><mn>21</mn></msub></mtd>
        <mtd><msub><mi>a</mi><mn>22</mn></msub></mtd>
        <mtd><mo>⋯</mo></mtd>
        <mtd><msub><mi>a</mi><mrow><mn>2</mn><mi>n</mi></mrow></msub></mtd>
      </mtr>
      <mtr>
        <mtd><mo>.</mo></mtd>
        <mtd><mo>.</mo></mtd>
        <mtd><mo>⋯</mo></mtd>
        <mtd><mo>.</mo></mtd>
      </mtr>
      <mtr>
        <mtd><msub><mi>a</mi><mrow><mi>m</mi><mn>1</mn></mrow></msub></mtd>
        <mtd><msub><mi>a</mi><mrow><mi>m</mi><mn>2</mn></mrow></msub></mtd>
        <mtd><mo>⋯</mo></mtd>
        <mtd><msub><mi>a</mi><mrow><mi>m</mi><mi>n</mi></mrow></msub></mtd>
      </mtr>
    </mtable><mo>|</mo></mrow></math>"#;
    test_from_braille(
        "UEB",
        expr,
        "⠰⠰⠰⠠⠸⠳⠁⠢⠼⠁⠁⠀⠁⠢⠼⠁⠃⠀⠲⠲⠲⠀⠁⠢⠣⠼⠁⠝⠜⠠⠸⠳⠸⠀⠠⠸⠳⠁⠢⠼⠃⠁⠀⠁⠢⠼⠃⠃⠀⠲⠲⠲⠀⠁⠢⠣⠼⠃⠝⠜⠠⠸⠳⠸⠀⠠⠸⠳⠲⠀⠲⠀⠲⠲⠲⠀⠲⠠⠸⠳⠸⠀⠠⠸⠳⠁⠢⠣⠍⠼⠁⠜⠀⠁⠢⠣⠍⠼⠃⠜⠀⠲⠲⠲⠀⠁⠢⠣⠍⠝⠜⠠⠸⠳⠰⠄",
    )?;
    Ok(())
}

#[test]
fn chem_16_2_8() -> Result<()> {
    let expr = "<math><mi>Ca</mi><msub><mrow><mo>(</mo><mi>OH</mi><mo>)</mo></mrow><mn>2</mn></msub></math>";
    test_from_braille("UEB", expr, "⠠⠉⠁⠐⠣⠠⠕⠠⠓⠐⠜⠰⠢⠼⠃")?;
    // other braille: with a grade 1 word indicator, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠠⠉⠁⠐⠣⠠⠕⠠⠓⠐⠜⠢⠼⠃")?;
    return Ok(());
}

#[test]
fn chem_16_2_9() -> Result<()> {
    let expr = "<math>
        <mrow>
        <mrow>
            <mi data-mjx-auto-op='false'>CuSO</mi>
        </mrow>
        <msub>
            <mrow>
            <mrow>
                <mpadded width='0'>
                <mphantom>
                    <mi>A</mi>
                </mphantom>
                </mpadded>
            </mrow>
            </mrow>
            <mrow>
            <mrow>
                <mpadded height='0'>
                <mn>4</mn>
                </mpadded>
            </mrow>
            </mrow>
        </msub>
        <mstyle scriptlevel='0'>
            <mspace width='0.167em'></mspace>
        </mstyle>
        <mrow>
            <mo>⋅</mo>
        </mrow>
        <mstyle scriptlevel='0'>
            <mspace width='0.167em'></mspace>
        </mstyle>
        <mn>5</mn>
        <mstyle scriptlevel='0'>
            <mspace width='0.167em'></mspace>
        </mstyle>
        <mrow>
            <mi mathvariant='normal'>H</mi>
        </mrow>
        <msub>
            <mrow>
            <mrow>
                <mpadded width='0'>
                <mphantom>
                    <mi>A</mi>
                </mphantom>
                </mpadded>
            </mrow>
            </mrow>
            <mrow>
            <mrow>
                <mpadded height='0'>
                <mn>2</mn>
                </mpadded>
            </mrow>
            </mrow>
        </msub>
        <mrow>
            <mi mathvariant='normal'>O</mi>
        </mrow>
        </mrow>
    </math>";
    test_from_braille("UEB", expr, "⠠⠉⠥⠠⠎⠠⠕⠰⠢⠼⠙⠐⠲⠼⠑⠠⠓⠢⠼⠃⠠⠕")?;
    // other braille: with a grade 1 word indicator, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠠⠉⠥⠠⠎⠠⠕⠢⠼⠙⠐⠲⠼⠑⠠⠓⠢⠼⠃⠠⠕")?;
    return Ok(());
}

#[test]
fn chem_16_2_10() -> Result<()> {
    let expr = "<math><mmultiscripts><mi mathvariant='normal'>H</mi><none/><mo>+</mo></mmultiscripts></math>";
    test_from_braille("UEB", expr, "⠠⠓⠰⠔⠐⠖")?;
    return Ok(());
}

#[test]
fn chem_16_2_11() -> Result<()> {
    let expr = "<math> <mi mathvariant='normal'>S</mi> <mmultiscripts> <mi mathvariant='normal'>O</mi> <mn>4</mn> <mrow><mo>-</mo><mo>-</mo></mrow> </mmultiscripts> </math>";
    test_from_braille("UEB", expr, "⠠⠎⠠⠕⠰⠢⠼⠙⠔⠣⠐⠤⠐⠤⠜")?;
    Ok(())
}

#[test]
fn chem_16_2_12() -> Result<()> {
    // equivalent: the output test has mhchem MathML, with phantoms that put the subscripts on invisible letters.
    let expr = "<math><mi>R</mi><mo>⋅</mo><mi>CH</mi><mrow><mo>(</mo><mi>OH</mi><mo>)</mo></mrow><mo>⋅</mo><msub><mi>CH</mi><mn>2</mn></msub><mo>⋅</mo><msub><mi>CH</mi><mn>2</mn></msub><mo>⋅</mo><msub><mi>CO</mi><mn>2</mn></msub><mi>H</mi></math>";
    test_from_braille("UEB", expr, "⠠⠠⠠⠗⠐⠲⠉⠓⠐⠣⠕⠓⠐⠜⠐⠲⠉⠓⠰⠢⠼⠃⠐⠲⠉⠓⠢⠼⠃⠐⠲⠉⠕⠢⠼⠃⠰⠓⠠⠄")?;
    // other braille: with a grade 1 word indicator, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠠⠠⠠⠗⠐⠲⠉⠓⠐⠣⠕⠓⠐⠜⠐⠲⠉⠓⠢⠼⠃⠐⠲⠉⠓⠢⠼⠃⠐⠲⠉⠕⠢⠼⠃⠰⠓⠠⠄")?;
    return Ok(());
}

#[test]
fn chem_16_2_13() -> Result<()> {
    let expr = "<math>
        <mmultiscripts><mi>Fe</mi><none/><mi>III</mi></mmultiscripts>
        <mmultiscripts><mi>Cl</mi><mn>3</mn><none/></mmultiscripts>
    </math>";
    test_from_braille("UEB", expr, "⠰⠰⠠⠋⠑⠔⠣⠠⠠⠊⠊⠊⠜⠠⠉⠇⠢⠼⠉")?;
    return Ok(());
}

#[test]
fn chem_16_3_1() -> Result<()> {
    let expr = "<math><msubsup><mrow/><mn>92</mn><mn>238</mn></msubsup><mi>U</mi></math>";
    test_from_braille("UEB", expr, "⠰⠢⠼⠊⠃⠔⠼⠃⠉⠓⠠⠥")?;
    Ok(())
}

#[test]
fn chem_16_4_2() -> Result<()> {
    let expr = "<math><msup><mrow/><mn>1</mn></msup><msub><mi mathvariant=\"normal\">S</mi><mn>0</mn></msub></math>";
    test_from_braille("UEB", expr, "⠰⠔⠼⠁⠠⠎⠢⠼⠚")?;
    Ok(())
}

#[test]
fn chem_16_4_3() -> Result<()> {
    let expr = "<math xmlns=\"http://www.w3.org/1998/Math/MathML\" display=\"block\"> <mn>4</mn><msup><mi mathvariant=\"normal\">d</mi><mn>9</mn></msup> <mn>5</mn><msup><mi mathvariant=\"normal\">s</mi><mn>2</mn></msup> <mstyle scriptlevel=\"0\"><mspace width=\"0.278em\"/></mstyle> <msup><mrow/><mn>2</mn></msup> <msub><mi mathvariant=\"normal\">D</mi><mrow><mn>5</mn><mo>/</mo><mn>2</mn></mrow></msub> </math>";
    test_from_braille("UEB", expr, "⠼⠙⠰⠙⠔⠼⠊⠼⠑⠎⠔⠼⠃⠀⠰⠔⠼⠃⠠⠙⠢⠣⠼⠑⠸⠌⠼⠃⠜")?;
    Ok(())
}

#[test]
fn chem_16_5_1() -> Result<()> {
    let expr = r#"
        <math>
        <mrow>
            <mn>2</mn>
            <mstyle scriptlevel="0">
            <mspace width="0.167em"></mspace>
            </mstyle>
            <mi>NaOH</mi>
            <mrow></mrow>
            <mo>+</mo>
            <mrow></mrow>
            <mi mathvariant="normal">H</mi>
            <msub>
            <mpadded width="0">
                <mphantom>
                <mi>A</mi>
                </mphantom>
            </mpadded>
            <mpadded height="0">
                <mn>2</mn>
            </mpadded>
            </msub>
            <mi>SO</mi>
            <msub>
            <mpadded width="0">
                <mphantom>
                <mi>A</mi>
                </mphantom>
            </mpadded>
            <mpadded height="0">
                <mn>4</mn>
            </mpadded>
            </msub>
            <mrow></mrow>
            <mo stretchy="false">→</mo>
            <mrow></mrow>
            <mi>Na</mi>
            <msub>
            <mpadded width="0">
                <mphantom>
                <mi>A</mi>
                </mphantom>
            </mpadded>
            <mpadded height="0">
                <mn>2</mn>
            </mpadded>
            </msub>
            <mi>SO</mi>
            <msub>
            <mpadded width="0">
                <mphantom>
                <mi>A</mi>
                </mphantom>
            </mpadded>
            <mpadded height="0">
                <mn>4</mn>
            </mpadded>
            </msub>
            <mrow></mrow>
            <mo>+</mo>
            <mrow></mrow>
            <mn>2</mn>
            <mstyle scriptlevel="0">
            <mspace width="0.167em"></mspace>
            </mstyle>
            <mi mathvariant="normal">H</mi>
            <msub>
            <mpadded width="0">
                <mphantom>
                <mi>A</mi>
                </mphantom>
            </mpadded>
            <mpadded height="0">
                <mn>2</mn>
            </mpadded>
            </msub>
            <mi mathvariant="normal">O</mi>
        </mrow>
        </math>
        "#;
    test_from_braille("UEB", expr, "⠼⠃⠠⠝⠁⠠⠕⠠⠓⠐⠖⠠⠓⠢⠼⠃⠠⠎⠠⠕⠢⠼⠙⠀⠰⠳⠕⠀⠠⠝⠁⠰⠢⠼⠃⠠⠎⠠⠕⠢⠼⠙⠐⠖⠼⠃⠠⠓⠢⠼⠃⠠⠕")?;
    // other braille: in a grade 1 passage, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠰⠼⠃⠠⠝⠁⠠⠕⠠⠓⠐⠖⠠⠓⠢⠼⠃⠠⠎⠠⠕⠢⠼⠙⠀⠳⠕⠀⠠⠝⠁⠢⠼⠃⠠⠎⠠⠕⠢⠼⠙⠐⠖⠼⠃⠠⠓⠢⠼⠃⠠⠕⠰⠄")?;
    return Ok(());
}

#[test]
fn chem_16_5_2() -> Result<()> {
    let expr = r#"
    <math>
        <msub><mi mathvariant="normal">N</mi><mn>2</mn></msub>
        <munderover><mo>→</mo><mtext>Haber&#xA0;process</mtext><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub></munderover>
        <mi mathvariant="normal">N</mi>
        <msub><mi mathvariant="normal">H</mi><mn>3</mn></msub>
    </math>
        "#;
    test_from_braille("UEB", expr, "⠰⠰⠰⠠⠝⠢⠼⠃⠀⠳⠕⠨⠢⠣⠠⠓⠁⠃⠑⠗⠀⠏⠗⠕⠉⠑⠎⠎⠜⠨⠔⠣⠠⠓⠢⠼⠃⠜⠀⠠⠝⠠⠓⠢⠼⠉⠰⠄")?;
    return Ok(());
}

#[test]
fn chem_16_5_3() -> Result<()> {
    let expr = r#"
        <math>
            <mrow>
            <mi mathvariant="normal">H</mi>
            <msub>
                <mpadded width="0"><mphantom><mi>A</mi></mphantom></mpadded>      <mpadded height="0">
                <mn>2</mn>
                </mpadded>
            </msub>
            <mstyle scriptlevel="0"><mspace width="0.167em"/></mstyle>
            <mspace width="0.111em"></mspace>
            <mo stretchy="false">(</mo>
            <mi mathvariant="normal">g</mi>
            <mo stretchy="false">)</mo>
            <mrow/>
            <mo>+</mo>
            <mrow/>
            <mi mathvariant="normal">I</mi>
            <msub>
                <mpadded width="0"><mphantom><mi>A</mi></mphantom></mpadded>      <mpadded height="0">
                <mn>2</mn>
                </mpadded>
            </msub>
            <mstyle scriptlevel="0"><mspace width="0.167em"/></mstyle>
            <mspace width="0.111em"></mspace>
            <mo stretchy="false">(</mo>
            <mi mathvariant="normal">s</mi>
            <mo stretchy="false">)</mo>
            <mrow/>
            <mo>=</mo>
            <mrow/>
            <mn>2</mn>
            <mstyle scriptlevel="0"><mspace width="0.167em"/></mstyle>
            <mi>HI</mi>
            <mstyle scriptlevel="0"><mspace width="0.167em"/></mstyle>
            <mspace width="0.111em"></mspace>
            <mo stretchy="false">(</mo>
            <mi mathvariant="normal">g</mi>
            <mo stretchy="false">)</mo>
            </mrow>
        </math>
          "#;
    test_from_braille("UEB", expr, "⠰⠰⠰⠠⠓⠢⠼⠃⠀⠐⠣⠛⠐⠜⠐⠖⠠⠊⠢⠼⠃⠀⠐⠣⠎⠐⠜⠀⠐⠶⠀⠼⠃⠠⠓⠠⠊⠀⠐⠣⠛⠐⠜⠰⠄")?;
    return Ok(());
}

#[test]
fn chem_16_5_4() -> Result<()> {
    // equivalent: the output test has mhchem MathML, with phantoms that put the subscripts on invisible letters.
    let expr = "<math><mi>HNCO</mi><mo>+</mo><mi>ROH</mi><mo>→</mo><msub><mi>NH</mi><mn>2</mn></msub><mo>⋅</mo><mi>CO</mi><mo>⋅</mo><mi>OR</mi><mo>→</mo><msub><mi>NH</mi><mn>2</mn></msub><mi>CO</mi><mo>⋅</mo><mi>NH</mi><mo>⋅</mo><msub><mi>CO</mi><mn>2</mn></msub><mi>R</mi></math>";
    test_from_braille("UEB", expr, "⠰⠰⠰⠠⠠⠠⠓⠝⠉⠕⠐⠖⠗⠕⠓⠀⠳⠕⠀⠝⠓⠢⠼⠃⠐⠲⠉⠕⠐⠲⠕⠗⠀⠳⠕⠀⠝⠓⠢⠼⠃⠰⠉⠕⠐⠲⠝⠓⠐⠲⠉⠕⠢⠼⠃⠗⠠⠄⠰⠄")?;
    return Ok(());
}

#[test]
fn chem_16_5_5() -> Result<()> {
    // equivalent: mhchem builds the arrow from four characters in the output test. Braille has one sign for it.
    let expr = "<math><msup><mi>Pb</mi><mrow><mo>+</mo><mo>+</mo></mrow></msup><mo>+</mo><mn>2</mn><mi>e</mi><mo>⇌</mo><mi>Pb</mi></math>";
    test_from_braille("UEB", expr, "⠰⠰⠠⠏⠃⠔⠣⠐⠖⠐⠖⠜⠐⠖⠼⠃⠰⠑⠀⠘⠸⠶⠀⠠⠏⠃")?;
    // other braille: in a grade 1 passage, as the output test was before GTM 1.7.
    test_from_braille("UEB", expr, "⠰⠰⠰⠠⠏⠃⠔⠣⠐⠖⠐⠖⠜⠐⠖⠼⠃⠰⠑⠀⠘⠸⠶⠀⠠⠏⠃⠰⠄")?;
    return Ok(());
}
