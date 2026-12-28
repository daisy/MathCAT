// Japanese braille tests for chemistry.
// The official spec is 日本点字委員会『理科点字表記解説 2019年版』第2部 化学の記号.
// That book is not freely available, so these tests follow the Ministry of Education
// overview in 『点字学習指導の手引（令和5年改訂版）』第8章第4節:
//   https://www.mext.go.jp/content/20231116-mxt_tokubetu01-000032539_36.pdf
// 2019 changes that affect chemistry are in:
//   https://braille.jp/_files/00006279/mathsci.pdf
// Isolated formulas include the chemical-formula indicator ⠰ unless they start with the number sign.
// Surrounding sentence spacing from the books is omitted.
use crate::common::*;
use anyhow::Result;

/// The rows of a spatial example are written in the source the way they line up in the overview.
/// The leading newline and the shared indent are not part of the braille.
/// Blank cells are U+2800, not ASCII spaces.
fn book_braille(text: &str) -> String {
    let mut lines: Vec<&str> = text.split('\n').map(|line| line.trim_end_matches('\r')).collect();
    if lines.first().is_some_and(|line| line.is_empty()) {
        lines.remove(0);
    }
    let indent = lines.iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.chars().take_while(|ch| *ch == ' ').count())
        .min()
        .unwrap_or(0);
    let mut stripped: Vec<&str> = lines.iter().map(|line| {
        let spaces = line.chars().take_while(|ch| *ch == ' ').count();
        let cut = spaces.min(indent);
        return &line[cut..];
    }).collect();
    while stripped.last().is_some_and(|line| line.is_empty()) {
        stripped.pop();
    }
    return stripped.join("\n");
}

// --- Chemical formulas, from the science overview §1(2) ---

#[test]
fn formula_h2o() -> Result<()> {
    // Science overview: H₂O is 外大Ｈ二Ｏ. Only the first element takes the capital sign; atom counts are lowered digits.
    let expr = r#"<math intent=':chemical-formula'><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi></math>"#;
    test_braille("Japan", expr, "⠰⠠⠓⠆⠕")?;
    return Ok(());
}

#[test]
fn formula_co2() -> Result<()> {
    // Science overview: CO₂ in running text is 外大ＣＯ下げ2. The sentence around it is omitted.
    let expr = r#"<math intent=':chemical-formula'><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub></math>"#;
    test_braille("Japan", expr, "⠰⠠⠉⠕⠆")?;
    return Ok(());
}

#[test]
fn formula_ca_oh_2() -> Result<()> {
    // Science overview: Ca(OH)₂ is 外大ＣａきＯＨよ下げ2. Chemistry parentheses are き…よ, not the math parentheses.
    let expr = r#"<math intent=':chemical-formula'><mi mathvariant="normal">Ca</mi><msub><mrow><mo>(</mo><mi mathvariant="normal">OH</mi><mo>)</mo></mrow><mn>2</mn></msub></math>"#;
    test_braille("Japan", expr, "⠰⠠⠉⠁⠣⠕⠓⠜⠆")?;
    return Ok(());
}

#[test]
fn element_h() -> Result<()> {
    // A formula that starts with an element takes the formula indicator and a capital sign on that first element.
    let expr = r#"<math intent=':chemical-formula'><mi mathvariant="normal">H</mi></math>"#;
    test_braille("Japan", expr, "⠰⠠⠓")?;
    return Ok(());
}

#[test]
fn element_al() -> Result<()> {
    // A two-letter element: capital on the first letter only, and the second letter is lowercase with no extra indicator.
    let expr = r#"<math intent=':chemical-formula'><mi mathvariant="normal">Al</mi></math>"#;
    test_braille("Japan", expr, "⠰⠠⠁⠇")?;
    return Ok(());
}

// --- Reaction equations ---

#[test]
fn reaction_c_o2_co2() -> Result<()> {
    // Science overview: C＋O₂→CO₂ is 外大C □＋□ O下げ2 □→□ CO下げ2.
    // Plus and the arrow are spaced so they are not read as lowered digits.
    let expr = r#"<math intent=':chemical-equation'><mi mathvariant="normal">C</mi><mo>+</mo><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>→</mo><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub></math>"#;
    test_braille("Japan", expr, "⠰⠠⠉⠀⠢⠀⠕⠆⠀⠒⠕⠀⠉⠕⠆")?;
    return Ok(());
}

#[test]
fn reaction_with_coefficient() -> Result<()> {
    // Science overview: 2H₂＋O₂→2H₂O starts with the number sign, so there is no formula indicator.
    // The element after a coefficient takes the capital sign.
    let expr = r#"<math intent=':chemical-equation'><mn>2</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mo>+</mo><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>→</mo><mn>2</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi></math>"#;
    test_braille("Japan", expr, "⠼⠃⠠⠓⠆⠀⠢⠀⠕⠆⠀⠒⠕⠀⠼⠃⠠⠓⠆⠕")?;
    return Ok(());
}

#[test]
#[ignore = "needs kanji readings: MathCAT has no kanji-to-kana dictionary"]
fn reaction_japanese_names() -> Result<()> {
    // Science overview: 水素＋酸素→水 uses the word brackets, and the operators are spaced.
    // 2019 revision: a formula that starts with word brackets takes the formula indicator.
    let expr = r#"<math intent=':chemical-equation'><mtext>水素</mtext><mo>+</mo><mtext>酸素</mtext><mo>→</mo><mtext>水</mtext></math>"#;
    test_braille("Japan", expr, "⠰⠶⠹⠃⠺⠶⠀⠢⠀⠶⠱⠴⠺⠶⠀⠒⠕⠀⠶⠷⠐⠹⠶")?;
    return Ok(());
}

#[test]
fn reaction_japanese_names_kana() -> Result<()> {
    // Same example as reaction_japanese_names, with the words in kana.
    let expr = r#"<math intent=':chemical-equation'><mtext>すいそ</mtext><mo>+</mo><mtext>さんそ</mtext><mo>→</mo><mtext>みず</mtext></math>"#;
    test_braille("Japan", expr, "⠰⠶⠹⠃⠺⠶⠀⠢⠀⠶⠱⠴⠺⠶⠀⠒⠕⠀⠶⠷⠐⠹⠶")?;
    return Ok(());
}

#[test]
fn reaction_ions() -> Result<()> {
    // Science overview: H₂SO₄→2H⁺＋SO₄²⁻ is 外大Ｈ二ＳＯ四 □→□ 数２大Ｈわ＋ □＋□ ＳＯ下げ4わをを.
    // A charge of 1 to 3 is わ followed by that many plus or minus signs.
    let expr = r#"<math intent=':chemical-equation'><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mo>→</mo><mn>2</mn><msup><mi mathvariant="normal">H</mi><mo>+</mo></msup><mo>+</mo><msubsup><mi mathvariant="normal">SO</mi><mn>4</mn><mrow><mn>2</mn><mo>−</mo></mrow></msubsup></math>"#;
    test_braille("Japan", expr, "⠰⠠⠓⠆⠎⠕⠲⠀⠒⠕⠀⠼⠃⠠⠓⠄⠢⠀⠢⠀⠎⠕⠲⠄⠔⠔")?;
    return Ok(());
}

// --- Condensed structural formula ---

#[test]
fn ethylene_condensed() -> Result<()> {
    // Science overview §1(2)イ: CH₂＝CH₂ is 外大ＣＨ下げ2ぎＣＨ下げ2. ぎ (dots 45) is the double-bond sign.
    let expr = r#"<math intent=':chemical-formula'><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mo>=</mo><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub></math>"#;
    test_braille("Japan", expr, "⠰⠠⠉⠓⠆⠘⠉⠓⠆")?;
    return Ok(());
}

// --- Units used with chemical amounts ---

#[test]
fn unit_mol_per_litre() -> Result<()> {
    // 2019 revision §2(1)イ: モル／Ｌ is written 外＝もる＝／ｌ, with one 外 before the Japanese unit.
    // 2019 revision §2(1)エ: litre may be ｌ or Ｌ; this test uses the one-cell ｌ.
    let expr = r#"<math><mtext intent=":unit">モル</mtext><mo>/</mo><mi mathvariant="normal" intent=":unit">l</mi></math>"#;
    test_braille("Japan", expr, "⠰⠶⠾⠙⠶⠌⠇")?;
    return Ok(());
}

// --- Spatial layout, ignored until the spatial-braille work lands ---

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn reaction_line_break() -> Result<()> {
    // Science overview: H₂SO₄＋Ba(OH)₂→BaSO₄＋2H₂O does not fit on one line.
    // The first line ends with the continuation mark 大, and the next line starts with →.
    let expr = r#"<math intent=':chemical-equation'><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mo>+</mo><mi mathvariant="normal">Ba</mi><msub><mrow><mo>(</mo><mi mathvariant="normal">OH</mi><mo>)</mo></mrow><mn>2</mn></msub><mo>→</mo><mi mathvariant="normal">Ba</mi><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mo>+</mo><mn>2</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi></math>"#;
    let braille = book_braille(r#"
        ⠰⠠⠓⠆⠎⠕⠲⠀⠢⠀⠃⠁⠣⠕⠓⠜⠆⠠
        ⠒⠕⠀⠃⠁⠎⠕⠲⠀⠢⠀⠼⠃⠠⠓⠆⠕
    "#);
    test_braille("Japan", expr, &braille)?;
    return Ok(());
}

#[test]
fn reaction_one_line() -> Result<()> {
    // Same reaction as reaction_line_break, written on one line. The continuation mark is omitted.
    // This one-line form is reconstructed from the wrapped overview example.
    let expr = r#"<math intent=':chemical-equation'><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mo>+</mo><mi mathvariant="normal">Ba</mi><msub><mrow><mo>(</mo><mi mathvariant="normal">OH</mi><mo>)</mo></mrow><mn>2</mn></msub><mo>→</mo><mi mathvariant="normal">Ba</mi><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mo>+</mo><mn>2</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi></math>"#;
    test_braille("Japan", expr, "⠰⠠⠓⠆⠎⠕⠲⠀⠢⠀⠃⠁⠣⠕⠓⠜⠆⠀⠒⠕⠀⠃⠁⠎⠕⠲⠀⠢⠀⠼⠃⠠⠓⠆⠕")?;
    return Ok(());
}

