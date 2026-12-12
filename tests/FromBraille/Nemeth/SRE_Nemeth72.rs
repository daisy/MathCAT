// These tests have the braille and MathML of the tests with the same names in tests/braille/Nemeth/SRE_Nemeth72.rs.
// `tests/from_braille_expected.rs` checks that they stay the same.
// Never change the MathML to what the parser gives. If braille can't show a difference, put an
// `// equivalent:` comment with the reason before the MathML.
#![allow(non_snake_case)]

use crate::common::*;
use anyhow::Result;

#[test]
fn test_002() -> Result<()> {
    let expr = "<math><mi>n</mi><mo>!</mo></math>";
    test_from_braille("Nemeth", expr, "⠝⠯")?;
    return Ok(());
}

#[test]
fn test_003() -> Result<()> {
    let expr = "<math><mn>1,378</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠠⠒⠶⠦")?;
    return Ok(());
}

#[test]
fn test_004() -> Result<()> {
    let expr = "<math><mn>3.76</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠒⠨⠶⠖")?;
    return Ok(());
}

#[test]
fn test_005() -> Result<()> {
    let expr = "<math><mn>1,478</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠠⠲⠶⠦")?;
    return Ok(());
}

#[test]
fn test_006() -> Result<()> {
    // modified to add space as in number_list_8_b_2
    // equivalent: the output test has a space after each comma. In braille a comma always has a blank after it (Rule 8.6).
    let expr = "<math><mn>100</mn><mo>,</mo><mn>200</mn><mo>,</mo><mn>300</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠴⠴⠠⠀⠼⠆⠴⠴⠠⠀⠼⠒⠴⠴")?;
    return Ok(());
}

#[test]
fn test_007() -> Result<()> {
    // number_8_c_5
    let expr = "<math><mn>.35</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠨⠒⠢")?;
    return Ok(());
}

#[test]
fn test_008() -> Result<()> {
    let expr = "<math><mn>3.14</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠒⠨⠂⠲")?;
    return Ok(());
}

#[test]
fn test_009() -> Result<()> {
    let expr = "<math><mn>.2</mn><msub><mi>a</mi><mn>1</mn></msub><msub><mi>a</mi><mn>2</mn></msub><msub><mi>a</mi><mn>3</mn></msub></math>";
    test_from_braille("Nemeth", expr, "⠼⠨⠆⠁⠂⠁⠆⠁⠒")?;
    return Ok(());
}

#[test]
fn test_010() -> Result<()> {
    // equivalent: the output test has the decimal point in an mn. Braille does not show if it is an mn or an mo.
    let expr = "<math><mo>.</mo><msub><mi>a</mi><mn>1</mn></msub><msub><mi>a</mi><mn>2</mn></msub><msub><mi>a</mi><mn>3</mn></msub></math>";
    test_from_braille("Nemeth", expr, "⠨⠐⠁⠂⠁⠆⠁⠒")?;
    return Ok(());
}

#[test]
fn test_011() -> Result<()> {
    // equivalent: the output test has four hyphens for the long dash. The character for a long dash has the same cells.
    let expr = "<math><mn>.1</mn><mo>+</mo><mn>.2</mn><mo>=</mo><mo>.</mo><mo>―</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠨⠂⠬⠨⠆⠀⠨⠅⠀⠨⠐⠤⠤⠤⠤")?;
    return Ok(());
}

#[test]
fn test_013() -> Result<()> {
    let expr = "<math><mn>1</mn><mo>+</mo><mi>x</mi><mo>+</mo><mi>y</mi><mo>=</mo><mn>0</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠬⠭⠬⠽⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn test_016() -> Result<()> {
    let expr = "<math><msup><mi>sin</mi><mn>2</mn></msup><mo>⁡</mo><mn>2</mn><mi>x</mi></math>";
    test_from_braille("Nemeth", expr, "⠎⠊⠝⠘⠆⠀⠼⠆⠭")?;
    return Ok(());
}

#[test]
fn test_017() -> Result<()> {
    let expr = "<math><mn>0.333</mn><mo>…</mo><mn>3</mn><mo>…</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠴⠨⠒⠒⠒⠀⠄⠄⠄⠀⠼⠒⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn test_018() -> Result<()> {
    let expr = "<math><msub><mi>log</mi>
        <mrow><mn>10</mn></mrow></msub><mo>⁡</mo><mn>2</mn></math>";
    test_from_braille("Nemeth", expr, "⠇⠕⠛⠂⠴⠀⠼⠆")?;
    return Ok(());
}

#[test]
fn test_019() -> Result<()> {
    let expr = "<math><mo>(</mo><mi>x</mi><mo>=</mo><mn>0</mn><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠭⠀⠨⠅⠀⠼⠴⠾")?;
    return Ok(());
}

#[test]
fn test_020() -> Result<()> {
    let expr = "<math><mfrac><mn>11</mn><mn>5</mn></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠹⠂⠂⠌⠢⠼")?;
    return Ok(());
}

#[test]
fn test_024() -> Result<()> {
    // 9_b_2 -- changed dash to be char that outputs the appropriate Nemeth
    let expr = "<math><mtext>Probability</mtext><mo>—</mo><mn>0</mn></math>";
    test_from_braille("Nemeth", expr, "⠠⠏⠗⠕⠃⠁⠃⠊⠇⠊⠞⠽⠤⠤⠼⠴")?;
    return Ok(());
}

#[test]
fn test_025() -> Result<()> {
    let expr = "<math><mtext>“</mtext><mn>.5</mn></math>";
    test_from_braille("Nemeth", expr, "⠦⠼⠨⠢")?;
    return Ok(());
}

#[test]
fn test_027() -> Result<()> {
    let expr = "<math><mfrac><mn>1</mn><mn>3</mn></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠹⠂⠌⠒⠼")?;
    return Ok(());
}

#[test]
fn test_028() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mfrac><mn>1</mn><mn>2</mn></mfrac></msup></math>";
    test_from_braille("Nemeth", expr, "⠭⠘⠹⠂⠌⠆⠼")?;
    return Ok(());
}

#[test]
fn test_030() -> Result<()> {
    let expr = "<math>
        <mfrac>
        <msup><mi>x</mi>
        <mfrac><mn>1</mn><mn>2</mn></mfrac></msup><mn>2</mn></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠹⠭⠘⠹⠂⠌⠆⠼⠐⠌⠆⠼")?;
    return Ok(());
}

#[test]
fn test_031() -> Result<()> {
    let expr = "<math><mtext>rate</mtext><mo>=</mo>
        <mfrac><mtext>distance</mtext><mtext>time</mtext></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠗⠁⠞⠑⠀⠨⠅⠀⠹⠙⠊⠎⠞⠁⠝⠉⠑⠌⠞⠊⠍⠑⠼")?;
    return Ok(());
}

#[test]
fn test_034() -> Result<()> {
    let expr = "<math>
        <mfrac>
        <mrow><mn>1</mn>
        <mrow><mo>/</mo></mrow><mn>2</mn></mrow>
        <mrow><mn>2</mn>
        <mfrac><mn>2</mn><mn>3</mn></mfrac></mrow></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠠⠹⠂⠸⠌⠆⠠⠌⠆⠸⠹⠆⠌⠒⠸⠼⠠⠼")?;
    return Ok(());
}

#[test]
fn test_035() -> Result<()> {
    let expr = "<math>
        <mfrac><mn>5</mn>
        <mrow><mn>4</mn>
        <mfrac><mn>3</mn><mn>8</mn></mfrac></mrow></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠠⠹⠢⠠⠌⠲⠸⠹⠒⠌⠦⠸⠼⠠⠼")?;
    return Ok(());
}

#[test]
fn test_036() -> Result<()> {
    let expr = "<math><mfrac bevelled=\"true\">
        <mfrac><mn>1</mn><mn>2</mn></mfrac>
        <mfrac><mn>3</mn><mn>4</mn></mfrac></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠠⠹⠹⠂⠌⠆⠼⠠⠸⠌⠹⠒⠌⠲⠼⠠⠼")?;
    return Ok(());
}

#[test]
fn test_039() -> Result<()> {
    let expr = "<math>
        <mfrac>
        <mfrac>
        <mrow><mo stretchy=\"false\">(</mo><mn>1</mn><mo>−</mo><mi>x</mi><mo stretchy=\"false\">)</mo>
        <mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mo stretchy=\"false\">(</mo><mn>2</mn><mi>x</mi><mo stretchy=\"false\">)</mo><mo>−</mo><mn>2</mn><mi>x</mi>
        <mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mo stretchy=\"false\">(</mo><mn>1</mn><mo>−</mo><mi>x</mi><mo stretchy=\"false\">)</mo></mrow>
        <mrow><mo stretchy=\"false\">(</mo><mn>1</mn><mo>−</mo><mi>x</mi>
        <msup><mo stretchy=\"false\">)</mo><mn>2</mn></msup></mrow></mfrac>
        <mrow><mn>1</mn><mo>+</mo>
        <msup>
        <mrow><mo>(</mo>
        <mfrac>
        <mrow><mn>2</mn><mi>x</mi></mrow>
        <mrow><mn>1</mn><mo>−</mo><mi>x</mi></mrow></mfrac><mo>)</mo></mrow><mn>2</mn></msup></mrow></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠠⠠⠹⠠⠹⠷⠂⠤⠭⠾⠹⠙⠌⠙⠭⠼⠷⠆⠭⠾⠤⠆⠭⠹⠙⠌⠙⠭⠼⠷⠂⠤⠭⠾⠠⠌⠷⠂⠤⠭⠾⠘⠆⠐⠠⠼⠠⠠⠌⠂⠬⠷⠹⠆⠭⠌⠂⠤⠭⠼⠾⠘⠆⠐⠠⠠⠼")?;
    return Ok(());
}

#[test]
fn test_040() -> Result<()> {
    let expr = "<math>
        <msqrt><mn>2</mn></msqrt><mo>=</mo>
        <mrow><mn>1</mn><mo>+</mo>
        <mfrac><mn>1</mn>
        <mrow><mn>2</mn><mo>+</mo>
        <mfrac><mn>1</mn>
        <mrow><mn>2</mn><mo>+</mo>
        <mfrac><mn>1</mn>
        <mrow><mn>2</mn><mo>+</mo>
        <mfrac><mn>1</mn>
        <mrow><mn>2</mn><mo>+</mo><mo>…</mo></mrow></mfrac></mrow></mfrac></mrow></mfrac></mrow></mfrac></mrow></math>";
    test_from_braille("Nemeth", expr, "⠜⠆⠻⠀⠨⠅⠀⠼⠂⠬⠠⠠⠠⠹⠂⠠⠠⠠⠌⠆⠬⠠⠠⠹⠂⠠⠠⠌⠆⠬⠠⠹⠂⠠⠌⠆⠬⠹⠂⠌⠆⠬⠀⠄⠄⠄⠼⠠⠼⠠⠠⠼⠠⠠⠠⠼")?;
    return Ok(());
}

#[test]
fn test_041() -> Result<()> {
    let expr = "<math><msqrt><mn>2</mn></msqrt></math>";
    test_from_braille("Nemeth", expr, "⠜⠆⠻")?;
    return Ok(());
}

#[test]
fn test_043() -> Result<()> {
    let expr = "<math>
        <msqrt>
        <msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>1</mn></msqrt></math>";
    test_from_braille("Nemeth", expr, "⠜⠭⠘⠆⠐⠬⠂⠻")?;
    return Ok(());
}

#[test]
fn test_045() -> Result<()> {
    let expr = "<math><msqrt><mfrac><mi>x</mi><mi>y</mi></mfrac></msqrt></math>";
    test_from_braille("Nemeth", expr, "⠜⠹⠭⠌⠽⠼⠻")?;
    return Ok(());
}

#[test]
fn test_046() -> Result<()> {
    let expr = "<math><mn>3</mn><msqrt><mi>a</mi></msqrt></math>";
    test_from_braille("Nemeth", expr, "⠼⠒⠜⠁⠻")?;
    return Ok(());
}

#[test]
fn test_047() -> Result<()> {
    let expr = "<math><msup><msqrt><mi>x</mi></msqrt><mn>3</mn></msup></math>";
    test_from_braille("Nemeth", expr, "⠜⠭⠻⠘⠒")?;
    return Ok(());
}
