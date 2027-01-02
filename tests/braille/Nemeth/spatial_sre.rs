// Spatial Nemeth tests taken from speech-rule-engine (SRE):
//   https://github.com/Speech-Rule-Engine/speech-rule-engine/tree/main/testsuite/expected/nemeth/twod
// The expected braille is SRE's output (only the spec-numbered ones come from a braille book), so it is not authoritative.
// SRE tests that contradict the Nemeth Code (the braille books) are not included.
// A test is ignored if MathCAT's output differs (the reason is given in #[ignore]).
use crate::common::*;
use anyhow::Result;

/// SRE testsuite/expected/nemeth/twod/matrices.json, "aata-8.3.2"
#[test]
fn sre_matrices_aata_8_3_2() -> Result<()> {
    let expr = r#"<math><mi>H</mi><mrow><mrow><mi mathvariant="bold">x</mi></mrow></mrow><mo>=</mo><mrow><mo>(</mo><mtable><mtr><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd></mtr></mtable><mo>)</mo></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠓⠸⠰⠭⠀⠨⠅⠀⠠⠷⠼⠴⠠⠾",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠷⠼⠴⠠⠾",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠷⠼⠴⠠⠾",
    ])?;
    return Ok(());
}

/// SRE testsuite/expected/nemeth/twod/matrices.json, "aata-8.3.3"
#[test]
fn sre_matrices_aata_8_3_3() -> Result<()> {
    let expr = r#"<math><mi>H</mi><mrow><mrow><mi mathvariant="bold">y</mi></mrow></mrow><mo>=</mo><mrow><mo>(</mo><mtable><mtr><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>1</mn></mtd></mtr></mtable><mo>)</mo></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠓⠸⠰⠽⠀⠨⠅⠀⠠⠷⠼⠂⠠⠾",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠷⠼⠴⠠⠾",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠷⠼⠂⠠⠾",
    ])?;
    return Ok(());
}

/// SRE testsuite/expected/nemeth/twod/matrices.json, "aata-8.4.1"
#[test]
fn sre_matrices_aata_8_4_1() -> Result<()> {
    let expr = r#"<math><mi>H</mi><mo>=</mo><mrow><mo>(</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr></mtable><mo>)</mo></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠓⠀⠨⠅⠀⠠⠷⠼⠂⠀⠼⠂⠀⠼⠂⠀⠼⠴⠀⠼⠴⠠⠾",
        "⠀⠀⠀⠀⠀⠀⠠⠷⠼⠴⠀⠼⠂⠀⠼⠴⠀⠼⠂⠀⠼⠴⠠⠾",
        "⠀⠀⠀⠀⠀⠀⠠⠷⠼⠂⠀⠼⠴⠀⠼⠴⠀⠼⠴⠀⠼⠂⠠⠾",
    ])?;
    return Ok(());
}

/// SRE testsuite/expected/nemeth/twod/matrices.json, "ex16.11-1"
#[test]
fn sre_matrices_ex16_11_1() -> Result<()> {
    let expr = r#"<math><mrow><mo>&#x27E8;</mo><mtable><mtr><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>2</mn></mtd></mtr><mtr><mtd><mn>3</mn></mtd></mtr><mtr><mtd><mn>4</mn></mtd></mtr><mtr><mtd><mn>5</mn></mtd></mtr><mtr><mtd><mn>6</mn></mtd></mtr><mtr><mtd><mn>7</mn></mtd></mtr><mtr><mtd><mn>8</mn></mtd></mtr><mtr><mtd><mn>9</mn></mtd></mtr><mtr><mtd><mn>10</mn></mtd></mtr></mtable><mo>&#x27E9;</mo></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠨⠨⠠⠷⠼⠂⠀⠨⠨⠠⠾",
        "⠨⠨⠠⠷⠼⠆⠀⠨⠨⠠⠾",
        "⠨⠨⠠⠷⠼⠒⠀⠨⠨⠠⠾",
        "⠨⠨⠠⠷⠼⠲⠀⠨⠨⠠⠾",
        "⠨⠨⠠⠷⠼⠢⠀⠨⠨⠠⠾",
        "⠨⠨⠠⠷⠼⠖⠀⠨⠨⠠⠾",
        "⠨⠨⠠⠷⠼⠶⠀⠨⠨⠠⠾",
        "⠨⠨⠠⠷⠼⠦⠀⠨⠨⠠⠾",
        "⠨⠨⠠⠷⠼⠔⠀⠨⠨⠠⠾",
        "⠨⠨⠠⠷⠼⠂⠴⠨⠨⠠⠾",
    ])?;
    return Ok(());
}

/// SRE testsuite/expected/nemeth/twod/matrices.json, "ex16.13-1"
#[test]
fn sre_matrices_ex16_13_1() -> Result<()> {
    let expr = r#"<math><mrow><mo>[</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>9</mn></mtd><mtd><mo>-</mo><mn>13</mn></mtd></mtr><mtr><mtd><mn>20</mn></mtd><mtd><mn>5</mn></mtd><mtd><mo>-</mo><mn>6</mn></mtd></mtr></mtable><mo>]</mo></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠈⠠⠷⠼⠂⠀⠀⠼⠔⠀⠤⠼⠂⠒⠈⠠⠾",
        "⠈⠠⠷⠼⠆⠴⠀⠼⠢⠀⠤⠼⠖⠀⠈⠠⠾",
    ])?;
    return Ok(());
}

/// SRE testsuite/expected/nemeth/twod/matrices.json, "ex16.13-2"
#[test]
fn sre_matrices_ex16_13_2() -> Result<()> {
    let expr = r#"<math><mrow><mo>|</mo><mtable><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr><mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr></mtable><mo>|</mo></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠳⠁⠀⠃⠠⠳",
        "⠠⠳⠉⠀⠙⠠⠳",
    ])?;
    return Ok(());
}

/// SRE testsuite/expected/nemeth/twod/matrices.json, "matrix1"
#[test]
fn sre_matrices_matrix1() -> Result<()> {
    let expr = r#"<math><mi>A</mi><mo>=</mo><mrow><mo>(</mo><mtable><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr><mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr></mtable><mo>)</mo></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠁⠀⠨⠅⠀⠠⠷⠁⠀⠃⠠⠾",
        "⠀⠀⠀⠀⠀⠀⠠⠷⠉⠀⠙⠠⠾",
    ])?;
    return Ok(());
}

/// SRE testsuite/expected/nemeth/twod/matrices.json, "pmatrix"
#[test]
fn sre_matrices_pmatrix() -> Result<()> {
    let expr = r#"<math><mrow><mo>(</mo><mtable><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr><mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr></mtable><mo>)</mo></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠷⠁⠀⠃⠠⠾",
        "⠠⠷⠉⠀⠙⠠⠾",
    ])?;
    return Ok(());
}

/// SRE testsuite/expected/nemeth/twod/matrices.json, "bmatrix"
#[test]
fn sre_matrices_bmatrix() -> Result<()> {
    let expr = r#"<math><mrow><mo>[</mo><mtable><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr><mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr></mtable><mo>]</mo></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠈⠠⠷⠁⠀⠃⠈⠠⠾",
        "⠈⠠⠷⠉⠀⠙⠈⠠⠾",
    ])?;
    return Ok(());
}

/// SRE testsuite/expected/nemeth/twod/matrices.json, "vmatrix"
#[test]
fn sre_matrices_vmatrix() -> Result<()> {
    let expr = r#"<math><mrow><mo>|</mo><mtable><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr><mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr></mtable><mo>|</mo></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠳⠁⠀⠃⠠⠳",
        "⠠⠳⠉⠀⠙⠠⠳",
    ])?;
    return Ok(());
}

/// SRE testsuite/expected/nemeth/twod/matrices.json, "nested"
#[test]
#[ignore = "step 8: nested matrices"]
fn sre_matrices_nested() -> Result<()> {
    let expr = r#"<math><mrow><mo>(</mo><mtable><mtr><mtd><mrow><mo>(</mo><mtable><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr><mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr></mtable><mo>)</mo></mrow></mtd><mtd><mi>r</mi></mtd><mtd><mi>s</mi></mtd></mtr><mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr></mtable><mo>)</mo></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠷⠠⠷⠁⠀⠃⠠⠾⠀⠗⠀⠀⠎⠀⠠⠾",
        "⠠⠷⠠⠷⠉⠀⠙⠠⠾⠀⠀⠀⠀⠀⠀⠠⠾",
        "⠠⠷⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠾",
        "⠠⠷⠼⠂⠀⠀⠀⠀⠀⠀⠼⠆⠀⠼⠒⠠⠾",
    ])?;
    return Ok(());
}

/// SRE testsuite/expected/nemeth/twod/matrices.json, "aata_9.4.10"
#[test]
#[ignore = "step 5/8: a table of matrices"]
fn sre_matrices_aata_9_4_10() -> Result<()> {
    let expr = r#"<math><mtable displaystyle="true" columnalign="right" columnspacing="" rowspacing="3pt" minlabelspacing=".8em"><mtr><mtd><mrow data-mjx-texclass="INNER"><mo data-mjx-texclass="OPEN">(</mo><mtable columnalign="center" columnspacing="1em" rowspacing="4pt"><mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr></mtable><mo data-mjx-texclass="CLOSE">)</mo></mrow><mstyle scriptlevel="0"><mspace width="1em"></mspace></mstyle><mrow data-mjx-texclass="INNER"><mo data-mjx-texclass="OPEN">(</mo><mtable columnalign="center" columnspacing="1em" rowspacing="4pt"><mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr></mtable><mo data-mjx-texclass="CLOSE">)</mo></mrow><mstyle scriptlevel="0"><mspace width="1em"></mspace></mstyle><mrow data-mjx-texclass="INNER"><mo data-mjx-texclass="OPEN">(</mo><mtable columnalign="center" columnspacing="1em" rowspacing="4pt"><mtr><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr></mtable><mo data-mjx-texclass="CLOSE">)</mo></mrow></mtd></mtr><mtr><mtd><mrow data-mjx-texclass="INNER"><mo data-mjx-texclass="OPEN">(</mo><mtable columnalign="center" columnspacing="1em" rowspacing="4pt"><mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr></mtable><mo data-mjx-texclass="CLOSE">)</mo></mrow><mstyle scriptlevel="0"><mspace width="1em"></mspace></mstyle><mrow data-mjx-texclass="INNER"><mo data-mjx-texclass="OPEN">(</mo><mtable columnalign="center" columnspacing="1em" rowspacing="4pt"><mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd></mtr></mtable><mo data-mjx-texclass="CLOSE">)</mo></mrow><mstyle scriptlevel="0"><mspace width="1em"></mspace></mstyle><mrow data-mjx-texclass="INNER"><mo data-mjx-texclass="OPEN">(</mo><mtable columnalign="center" columnspacing="1em" rowspacing="4pt"><mtr><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd></mtr></mtable><mo data-mjx-texclass="CLOSE">)</mo></mrow></mtd></mtr></mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠷⠼⠂⠀⠼⠴⠀⠼⠴⠠⠾⠠⠷⠼⠂⠀⠼⠴⠀⠼⠴⠠⠾⠠⠷⠼⠴⠀⠼⠂⠀⠼⠴⠠⠾",
        "⠠⠷⠼⠴⠀⠼⠂⠀⠼⠴⠠⠾⠠⠷⠼⠴⠀⠼⠴⠀⠼⠂⠠⠾⠠⠷⠼⠂⠀⠼⠴⠀⠼⠴⠠⠾",
        "⠠⠷⠼⠴⠀⠼⠴⠀⠼⠂⠠⠾⠠⠷⠼⠴⠀⠼⠂⠀⠼⠴⠠⠾⠠⠷⠼⠴⠀⠼⠴⠀⠼⠂⠠⠾",
        "",
        "⠠⠷⠼⠴⠀⠼⠴⠀⠼⠂⠠⠾⠠⠷⠼⠴⠀⠼⠴⠀⠼⠂⠠⠾⠠⠷⠼⠴⠀⠼⠂⠀⠼⠴⠠⠾",
        "⠠⠷⠼⠂⠀⠼⠴⠀⠼⠴⠠⠾⠠⠷⠼⠴⠀⠼⠂⠀⠼⠴⠠⠾⠠⠷⠼⠴⠀⠼⠴⠀⠼⠂⠠⠾",
        "⠠⠷⠼⠴⠀⠼⠂⠀⠼⠴⠠⠾⠠⠷⠼⠂⠀⠼⠴⠀⠼⠴⠠⠾⠠⠷⠼⠂⠀⠼⠴⠀⠼⠴⠠⠾",
    ])?;
    return Ok(());
}

/// SRE testsuite/expected/nemeth/twod/tables.json, "simple_cayley"
#[test]
fn sre_tables_simple_cayley() -> Result<()> {
    let expr = r#"<math><mtable columnalign="left left left" columnspacing="1em" rowspacing="4pt" columnlines="solid none" rowlines="solid none"><mtr><mtd><mo>&#x22C5;</mo></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr></mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠡⠀⠀⠀⠼⠴⠀⠀⠼⠂",
        "⠐⠒⠀⠀⠐⠒⠀⠀⠐⠒",
        "⠼⠴⠀⠀⠼⠴⠀⠀⠼⠴",
        "⠼⠂⠀⠀⠼⠴⠀⠀⠼⠂",
    ])?;
    return Ok(());
}

/// SRE testsuite/expected/nemeth/twod/tables.json, "aata_9.11"
#[test]
fn sre_tables_aata_9_11() -> Result<()> {
    let expr = r#"<math><mtable columnalign="center center center center" columnspacing="1em" rowspacing="4pt" columnlines="solid none none" rowlines="solid none"><mtr><mtd><mo>+</mo></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr><mtr><mtd><mn>1</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mn>2</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr></mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠬⠀⠀⠀⠼⠴⠀⠀⠼⠂⠀⠀⠼⠆",
        "⠐⠒⠀⠀⠐⠒⠀⠀⠐⠒⠀⠀⠐⠒",
        "⠼⠴⠀⠀⠼⠴⠀⠀⠼⠂⠀⠀⠼⠆",
        "⠼⠂⠀⠀⠼⠂⠀⠀⠼⠆⠀⠀⠼⠴",
        "⠼⠆⠀⠀⠼⠆⠀⠀⠼⠴⠀⠀⠼⠂",
    ])?;
    return Ok(());
}

/// SRE testsuite/expected/nemeth/twod/tables.json, "aata_10.6"
/// SRE has the script indicator (⠈) for the double-struck letters; it is changed to the barred type indicator (⠠⠸) of Nemeth 2022, Rule 7.
/// That makes the table 42 cells wide.
#[test]
fn sre_tables_aata_10_6() -> Result<()> {
    let expr = r#"<math><mtable columnalign="center center center center" columnspacing="1em" rowspacing="4pt" columnlines="solid none none" rowlines="solid none"><mtr><mtd><mo>+</mo></mtd><mtd><mn>0</mn><mo>+</mo><mn>3</mn><mrow data-mjx-texclass="ORD"><mrow data-mjx-texclass="ORD"><mi mathvariant="double-struck">Z</mi></mrow></mrow></mtd><mtd><mn>1</mn><mo>+</mo><mn>3</mn><mrow data-mjx-texclass="ORD"><mrow data-mjx-texclass="ORD"><mi mathvariant="double-struck">Z</mi></mrow></mrow></mtd><mtd><mn>2</mn><mo>+</mo><mn>3</mn><mrow data-mjx-texclass="ORD"><mrow data-mjx-texclass="ORD"><mi mathvariant="double-struck">Z</mi></mrow></mrow></mtd></mtr><mtr><mtd><mn>0</mn><mo>+</mo><mn>3</mn><mrow data-mjx-texclass="ORD"><mrow data-mjx-texclass="ORD"><mi mathvariant="double-struck">Z</mi></mrow></mrow></mtd><mtd><mn>0</mn><mo>+</mo><mn>3</mn><mrow data-mjx-texclass="ORD"><mrow data-mjx-texclass="ORD"><mi mathvariant="double-struck">Z</mi></mrow></mrow></mtd><mtd><mn>1</mn><mo>+</mo><mn>3</mn><mrow data-mjx-texclass="ORD"><mrow data-mjx-texclass="ORD"><mi mathvariant="double-struck">Z</mi></mrow></mrow></mtd><mtd><mn>2</mn><mo>+</mo><mn>3</mn><mrow data-mjx-texclass="ORD"><mrow data-mjx-texclass="ORD"><mi mathvariant="double-struck">Z</mi></mrow></mrow></mtd></mtr><mtr><mtd><mn>1</mn><mo>+</mo><mn>3</mn><mrow data-mjx-texclass="ORD"><mrow data-mjx-texclass="ORD"><mi mathvariant="double-struck">Z</mi></mrow></mrow></mtd><mtd><mn>1</mn><mo>+</mo><mn>3</mn><mrow data-mjx-texclass="ORD"><mrow data-mjx-texclass="ORD"><mi mathvariant="double-struck">Z</mi></mrow></mrow></mtd><mtd><mn>2</mn><mo>+</mo><mn>3</mn><mrow data-mjx-texclass="ORD"><mrow data-mjx-texclass="ORD"><mi mathvariant="double-struck">Z</mi></mrow></mrow></mtd><mtd><mn>0</mn><mo>+</mo><mn>3</mn><mrow data-mjx-texclass="ORD"><mrow data-mjx-texclass="ORD"><mi mathvariant="double-struck">Z</mi></mrow></mrow></mtd></mtr><mtr><mtd><mn>2</mn><mo>+</mo><mn>3</mn><mrow data-mjx-texclass="ORD"><mrow data-mjx-texclass="ORD"><mi mathvariant="double-struck">Z</mi></mrow></mrow></mtd><mtd><mn>2</mn><mo>+</mo><mn>3</mn><mrow data-mjx-texclass="ORD"><mrow data-mjx-texclass="ORD"><mi mathvariant="double-struck">Z</mi></mrow></mrow></mtd><mtd><mn>0</mn><mo>+</mo><mn>3</mn><mrow data-mjx-texclass="ORD"><mrow data-mjx-texclass="ORD"><mi mathvariant="double-struck">Z</mi></mrow></mrow></mtd><mtd><mn>1</mn><mo>+</mo><mn>3</mn><mrow data-mjx-texclass="ORD"><mrow data-mjx-texclass="ORD"><mi mathvariant="double-struck">Z</mi></mrow></mrow></mtd></mtr></mtable></math>"#;
    test_braille_spatial("Nemeth", 42, expr, &[
        "⠬⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠴⠬⠒⠠⠸⠰⠠⠵⠀⠀⠼⠂⠬⠒⠠⠸⠰⠠⠵⠀⠀⠼⠆⠬⠒⠠⠸⠰⠠⠵",
        "⠐⠒⠒⠒⠒⠒⠒⠒⠒⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠒⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠒⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠼⠴⠬⠒⠠⠸⠰⠠⠵⠀⠀⠼⠴⠬⠒⠠⠸⠰⠠⠵⠀⠀⠼⠂⠬⠒⠠⠸⠰⠠⠵⠀⠀⠼⠆⠬⠒⠠⠸⠰⠠⠵",
        "⠼⠂⠬⠒⠠⠸⠰⠠⠵⠀⠀⠼⠂⠬⠒⠠⠸⠰⠠⠵⠀⠀⠼⠆⠬⠒⠠⠸⠰⠠⠵⠀⠀⠼⠴⠬⠒⠠⠸⠰⠠⠵",
        "⠼⠆⠬⠒⠠⠸⠰⠠⠵⠀⠀⠼⠆⠬⠒⠠⠸⠰⠠⠵⠀⠀⠼⠴⠬⠒⠠⠸⠰⠠⠵⠀⠀⠼⠂⠬⠒⠠⠸⠰⠠⠵",
    ])?;
    return Ok(());
}
