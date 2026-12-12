// These tests have the braille and MathML of the tests with the same names in tests/braille/Nemeth/SRE_NemethBase.rs.
// `tests/from_braille_expected.rs` checks that they stay the same.
// Never change the MathML to what the parser gives. If braille can't show a difference, put an
// `// equivalent:` comment with the reason before the MathML.
#![allow(non_snake_case)]

use crate::common::*;
use anyhow::Result;

#[test]
fn test_00() -> Result<()> {
    let expr = "<math><mo>∗<!-- ∗ --></mo></math>";
    test_from_braille("Nemeth", expr, "⠈⠼")?;
    return Ok(());
}

#[test]
fn test_01() -> Result<()> {
    let expr = "<math><mo>†<!-- † --></mo></math>";
    test_from_braille("Nemeth", expr, "⠸⠻")?;
    return Ok(());
}

#[test]
fn test_02() -> Result<()> {
    let expr = "<math><mo>‡<!-- ‡ --></mo></math>";
    test_from_braille("Nemeth", expr, "⠸⠸⠻")?;
    return Ok(());
}

#[test]
fn test_03() -> Result<()> {
    let expr = "<math><mi mathvariant=\"normal\">§<!-- § --></mi></math>";
    test_from_braille("Nemeth", expr, "⠈⠠⠎")?;
    return Ok(());
}

#[test]
fn test_05() -> Result<()> {
    // equivalent: the output test has ☆. The star operator ⋆ has the same cells.
    let expr = "<math><mo>⋆</mo></math>";
    test_from_braille("Nemeth", expr, "⠫⠎")?;
    return Ok(());
}

#[test]
fn test_07() -> Result<()> {
    let expr = "<math><mi>f</mi><mo>∗<!-- ∗ --></mo><mi>g</mi></math>";
    test_from_braille("Nemeth", expr, "⠋⠈⠼⠛")?;
    return Ok(());
}

#[test]
fn test_19() -> Result<()> {
    let expr = "<math><mn>0</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠴")?;
    return Ok(());
}

#[test]
fn test_20() -> Result<()> {
    let expr = "<math><mn>1</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂")?;
    return Ok(());
}

#[test]
fn test_22() -> Result<()> {
    let expr = "<math><mn>3</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠒")?;
    return Ok(());
}

#[test]
fn test_23() -> Result<()> {
    let expr = "<math><mn>4</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠲")?;
    return Ok(());
}

#[test]
fn test_24() -> Result<()> {
    let expr = "<math><mn>5</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠢")?;
    return Ok(());
}

#[test]
fn test_25() -> Result<()> {
    let expr = "<math><mn>6</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠖")?;
    return Ok(());
}

#[test]
fn test_26() -> Result<()> {
    let expr = "<math><mn>7</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠶")?;
    return Ok(());
}

#[test]
fn test_27() -> Result<()> {
    let expr = "<math><mn>8</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠦")?;
    return Ok(());
}

#[test]
fn test_28() -> Result<()> {
    let expr = "<math><mn>9</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠔")?;
    return Ok(());
}

#[test]
fn test_29() -> Result<()> {
    let expr = "<math><mo>,</mo></math>";
    test_from_braille("Nemeth", expr, "⠠")?;
    return Ok(());
}

#[test]
fn test_32() -> Result<()> {
    let expr = "<math><mo>,</mo></math>";
    test_from_braille("Nemeth", expr, "⠠")?;
    return Ok(());
}

#[test]
fn test_33() -> Result<()> {
    // 8_a_1
    let expr = "<math><mn>1</mn><mo>,</mo><mn>378</mn></math>";
    // corrected
    test_from_braille("Nemeth", expr, "⠼⠂⠠⠒⠶⠦")?;
    return Ok(());
}

#[test]
fn test_34() -> Result<()> {
    // 8_a_2
    let expr = "<math><mn>1.378</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠨⠒⠶⠦")?;
    return Ok(());
}

#[test]
fn test_35() -> Result<()> {
    // 8_a_3
    let expr = "<math><mn>3.76</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠒⠨⠶⠖")?;
    return Ok(());
}

#[test]
fn test_36() -> Result<()> {
    // 8_a_4
    let expr = "<math><mn>3</mn><mo>,</mo><mn>76</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠒⠠⠀⠼⠶⠖")?;
    return Ok(());
}

#[test]
fn test_37() -> Result<()> {
    // 8_b_1
    let expr = "<math><mn>1</mn><mo>,</mo><mn>478</mn></math>";
    // corrected
    test_from_braille("Nemeth", expr, "⠼⠂⠠⠲⠶⠦")?;
    return Ok(());
}

#[test]
fn test_38() -> Result<()> {
    // improper markup changed to include spaces -- MathJax markup using \; for the extra space
    // let expr = "<math><mn>100</mn><mo>,</mo><mn>200</mn><mo>,</mo><mn>300</mn></math>";
    // equivalent: the output test has a space after each comma. In braille a comma always has a blank after it (Rule 8.6).
    let expr = "<math><mn>100</mn><mo>,</mo><mn>200</mn><mo>,</mo><mn>300</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠴⠴⠠⠀⠼⠆⠴⠴⠠⠀⠼⠒⠴⠴")?;
    return Ok(());
}

#[test]
fn test_38_wiris() -> Result<()> {
    // improper markup changed to include spaces -- WIRIS output with space
    // equivalent: the output test has a space after each comma. In braille a comma always has a blank after it (Rule 8.6).
    let expr = "<math><mn>100</mn><mo>,</mo><mn>200</mn><mo>,</mo><mn>300</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠴⠴⠠⠀⠼⠆⠴⠴⠠⠀⠼⠒⠴⠴")?;
    return Ok(());
}

#[test]
fn test_39() -> Result<()> {
    // 8_c_1
    let expr = "<math><mn>.35</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠨⠒⠢")?;
    return Ok(());
}

#[test]
fn test_40() -> Result<()> {
    // 8_c_2
    let expr = "<math><mn>3.14</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠒⠨⠂⠲")?;
    return Ok(());
}

#[test]
fn test_41() -> Result<()> {
    // 8_c_3
    let expr = "<math><mn>.2</mn><msub><mi>a</mi><mn>1</mn></msub><msub><mi>a</mi><mn>2</mn></msub><msub><mi>a</mi><mn>3</mn></msub></math>";
    test_from_braille("Nemeth", expr, "⠼⠨⠆⠁⠂⠁⠆⠁⠒")?;
    return Ok(());
}

#[test]
fn test_42() -> Result<()> {
    // 8_c_4
    let expr = "<math><mo>.</mo><msub><mi>a</mi><mn>1</mn></msub><msub><mi>a</mi><mn>2</mn></msub><msub><mi>a</mi><mn>3</mn></msub></math>";
    test_from_braille("Nemeth", expr, "⠨⠐⠁⠂⠁⠆⠁⠒")?;
    return Ok(());
}

#[test]
fn test_46() -> Result<()> {
    // 9_a_3
    let expr = "<math><mn>1</mn><mo>+</mo><mi>x</mi><mo>+</mo><mi>y</mi><mo>=</mo><mn>0</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠬⠭⠬⠽⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn test_50() -> Result<()> {
    // 9_a_6
    let expr = "<math><msup><mi>sin</mi><mn>2</mn></msup><mo>⁡<!-- ⁡ --></mo><mn>2</mn><mi>x</mi></math>";
    test_from_braille("Nemeth", expr, "⠎⠊⠝⠘⠆⠀⠼⠆⠭")?;
    return Ok(());
}

#[test]
fn test_51() -> Result<()> {
    // 9_a_7
    let expr = "<math><mn>0.333</mn><mo>…<!-- … --></mo><mn>3</mn><mo>…<!-- … --></mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠴⠨⠒⠒⠒⠀⠄⠄⠄⠀⠼⠒⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn test_53() -> Result<()> {
    // 9_a_10
    let expr = "<math><mo stretchy=\"false\">(</mo><mi>x</mi><mo>=</mo><mn>0</mn><mo stretchy=\"false\">)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠭⠀⠨⠅⠀⠼⠴⠾")?;
    return Ok(());
}

#[test]
fn test_54() -> Result<()> {
    // 9_a_11
    let expr = "<math><mfrac><mn>11</mn><mn>5</mn></mfrac></math>";
    // this is the linear form, but the book does 2D
    test_from_braille("Nemeth", expr, "⠹⠂⠂⠌⠢⠼")?;
    return Ok(());
}

#[test]
fn test_55() -> Result<()> {
    // 9_a_12
    let expr = "<math>
        <mfrac>
        <mfrac>
        <mrow><mn>1</mn><mo>+</mo><mn>3</mn></mrow>
        <mrow><mn>4</mn><mo>+</mo><mn>5</mn></mrow></mfrac>
        <mfrac>
        <mrow><mn>3</mn><mo>+</mo><mn>4</mn></mrow>
        <mrow><mn>5</mn><mo>+</mo><mn>6</mn></mrow></mfrac></mfrac></math>";
    // this is the linear form, but the book does 2D
    test_from_braille("Nemeth", expr, "⠠⠹⠹⠂⠬⠒⠌⠲⠬⠢⠼⠠⠌⠹⠒⠬⠲⠌⠢⠬⠖⠼⠠⠼")?;
    return Ok(());
}

#[test]
fn test_56() -> Result<()> {
    // 9_a_13
    let expr = "<math>
        <mfrac>
        <mfrac>
        <mrow><mo stretchy=\"false\">(</mo><mn>1</mn><mo>−<!-- − --></mo><mi>x</mi><mo stretchy=\"false\">)</mo>
        <mfrac><mi>d</mi>
        <mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mo stretchy=\"false\">(</mo><mn>2</mn><mi>x</mi><mo stretchy=\"false\">)</mo><mo>−<!-- − --></mo><mn>2</mn><mi>x</mi>
        <mfrac><mi>d</mi>
        <mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mo stretchy=\"false\">(</mo><mn>1</mn><mo>−<!-- − --></mo><mi>x</mi><mo stretchy=\"false\">)</mo></mrow>
        <mrow><mo stretchy=\"false\">(</mo><mn>1</mn><mo>−<!-- − --></mo><mi>x</mi>
        <msup><mo stretchy=\"false\">)</mo><mn>2</mn></msup></mrow></mfrac>
        <mrow><mn>1</mn><mo>+</mo><mo stretchy=\"false\">(</mo>
        <mfrac>
        <mrow><mn>2</mn><mi>x</mi></mrow>
        <mrow><mn>1</mn><mo>−<!-- − --></mo><mi>x</mi></mrow></mfrac>
        <msup><mo stretchy=\"false\">)</mo><mn>2</mn></msup></mrow></mfrac></math>";
    // this is the linear form, but the book does 2D
    test_from_braille("Nemeth", expr, "⠠⠠⠹⠠⠹⠷⠂⠤⠭⠾⠹⠙⠌⠙⠭⠼⠷⠆⠭⠾⠤⠆⠭⠹⠙⠌⠙⠭⠼⠷⠂⠤⠭⠾⠠⠌⠷⠂⠤⠭⠾⠘⠆⠐⠠⠼⠠⠠⠌⠂⠬⠷⠹⠆⠭⠌⠂⠤⠭⠼⠾⠘⠆⠐⠠⠠⠼")?;
    return Ok(());
}

#[test]
fn test_61() -> Result<()> {
    // 9_b_3
    // corrected input to use open quote
    let expr = "<math><mo>“</mo><mn>.5</mn></math>";
    // corrected
    test_from_braille("Nemeth", expr, "⠦⠼⠨⠢")?;
    return Ok(());
}

#[test]
fn test_65() -> Result<()> {
    // 9_d_1
    let expr = "<math><mn>3</mn><mi mathvariant=\"normal\">§<!-- § --></mi><mn>4</mn></math>";
    // corrected
    test_from_braille("Nemeth", expr, "⠼⠒⠈⠠⠎⠼⠲")?;
    return Ok(());
}

#[test]
fn test_70() -> Result<()> {
    // 9_e_1
    let expr = "<math><mn mathvariant=\"italic\">3</mn></math>";
    test_from_braille("Nemeth", expr, "⠨⠼⠒")?;
    return Ok(());
}

#[test]
fn test_72() -> Result<()> {
    // 9_e_3
    let expr = "<math><mn mathvariant=\"italic\">.3</mn></math>";
    // corrected -- added '.' after numeric indicator
    test_from_braille("Nemeth", expr, "⠨⠼⠨⠒")?;
    return Ok(());
}

#[test]
fn test_74() -> Result<()> {
    // 9_e_5
    let expr = "<math><mn mathvariant=\"bold\">43</mn><mn mathvariant=\"bold\">56</mn></math>";
    test_from_braille("Nemeth", expr, "⠸⠼⠲⠒⠸⠼⠢⠖")?;
    return Ok(());
}

#[test]
fn test_77() -> Result<()> {
    // 9_f_1
    // equivalent: the words are mtext in the output test. Braille does not show if they are an mtext or an mi.
    let expr = "<math><mn>1</mn><mo>-</mo><mi>to</mi><mo>-</mo><mn>1</mn><mo>&#xA0;</mo><mi>correspondence</mi></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠤⠞⠕⠤⠼⠂⠀⠉⠕⠗⠗⠑⠎⠏⠕⠝⠙⠑⠝⠉⠑")?;
    return Ok(());
}
