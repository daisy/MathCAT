// Japanese braille tests for mathematics.
// The official spec is 日本点字委員会『数学・情報処理点字表記解説 2019年版』.
// That book is not freely available, so these tests follow the Ministry of Education
// overview in 『点字学習指導の手引（令和5年改訂版）』第8章第3節:
//   https://www.mext.go.jp/content/20231116-mxt_tokubetu01-000032539_35.pdf
// Physics formulas in the science overview use the same math notation:
//   https://www.mext.go.jp/content/20231116-mxt_tokubetu01-000032539_36.pdf
// 2019 changes that affect these tests are in the Braille Authority of Japan note
//   https://braille.jp/_files/00006279/mathsci.pdf
// Isolated formulas include the formula indicator ⠰ unless they start with the number sign.
// A unit by itself has only the ⠰ that is part of the unit, as in the overview's list of units.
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

// --- Numbers, from the math overview ---

#[test]
fn number_12() -> Result<()> {
    // Math overview §1(1): 12 is written 数あい. A formula that starts with the number sign needs no formula indicator.
    let expr = r#"<math><mn>12</mn></math>"#;
    test_braille("Japan", expr, "⠼⠁⠃")?;
    return Ok(());
}

#[test]
fn number_102() -> Result<()> {
    // Math overview §1(1): 102 is 数あろい. 0 is the ろ cell ⠚ (the digits are the letters a to j, not the kana in order).
    let expr = r#"<math><mn>102</mn></math>"#;
    test_braille("Japan", expr, "⠼⠁⠚⠃")?;
    return Ok(());
}

#[test]
fn decimal_3_14() -> Result<()> {
    // The decimal point is っ (dot 2). The overview does not print this number; the cells follow the current rule.
    let expr = r#"<math><mn>3.14</mn></math>"#;
    test_braille("Japan", expr, "⠼⠉⠂⠁⠙")?;
    return Ok(());
}

#[test]
fn number_after_equals_needs_number_sign() -> Result<()> {
    // Each number takes its own number sign, also in the middle of a formula.
    let expr = r#"<math><mi>x</mi><mo>=</mo><mn>3</mn></math>"#;
    test_braille("Japan", expr, "⠰⠭⠒⠒⠼⠉")?;
    return Ok(());
}

// --- Arithmetic and letters, from the math overview ---

#[test]
fn equals_product_3_30_0_1() -> Result<()> {
    // Science overview §1(1): 3＝30×0.1 is 数うーー数う０か＃０っ１.
    // The same arithmetic notation is used in mathematics. Operators are unspaced.
    let expr = r#"<math><mn>3</mn><mo>=</mo><mn>30</mn><mo>×</mo><mn>0.1</mn></math>"#;
    test_braille("Japan", expr, "⠼⠉⠒⠒⠼⠉⠚⠡⠼⠚⠂⠁")?;
    return Ok(());
}

#[test]
fn plus_and_equals_unspaced() -> Result<()> {
    // Math overview §1(2): digits, operators, and equals are written without spaces.
    // Plus is ⠢ and equals is ⠒⠒.
    let expr = r#"<math><mn>1</mn><mo>+</mo><mn>2</mn><mo>=</mo><mn>3</mn></math>"#;
    test_braille("Japan", expr, "⠼⠁⠢⠼⠃⠒⠒⠼⠉")?;
    return Ok(());
}

#[test]
fn minus_unspaced() -> Result<()> {
    // Math overview §1(2): minus is the を cell ⠔, written unspaced so it is not read as kana.
    let expr = r#"<math><mn>5</mn><mo>−</mo><mn>2</mn></math>"#;
    test_braille("Japan", expr, "⠼⠑⠔⠼⠃")?;
    return Ok(());
}

#[test]
fn times_unspaced() -> Result<()> {
    // Math overview §1(2): times is the か cell ⠡, written unspaced.
    let expr = r#"<math><mn>3</mn><mo>×</mo><mn>4</mn></math>"#;
    test_braille("Japan", expr, "⠼⠉⠡⠼⠙")?;
    return Ok(());
}

#[test]
fn letter_after_number_a_to_j_needs_foreign_indicator() -> Result<()> {
    // Math overview §2(1): 3x＝a＋2b is 数うふ ：： あ＋数い外い.
    // x and a do not need 外字符, but b after a number does, because a–j share cells with digits.
    let expr = r#"<math><mn>3</mn><mi>x</mi><mo>=</mo><mi>a</mi><mo>+</mo><mn>2</mn><mi>b</mi></math>"#;
    test_braille("Japan", expr, "⠼⠉⠭⠒⠒⠁⠢⠼⠃⠰⠃")?;
    return Ok(());
}

#[test]
fn formula_indicator_before_letter() -> Result<()> {
    // Math overview §3(1): a formula that does not start with the number sign takes the formula indicator 外.
    let expr = r#"<math><mi>y</mi><mo>=</mo><mi>a</mi><mi>x</mi><mo>+</mo><mi>b</mi></math>"#;
    test_braille("Japan", expr, "⠰⠽⠒⠒⠁⠭⠢⠃")?;
    return Ok(());
}

#[test]
fn capital_letter() -> Result<()> {
    // Science overview §1(1): V＝RI is 外大ひーー大ち大お. Capitals take 大, and a letter-initial formula takes 外.
    let expr = r#"<math><mi>V</mi><mo>=</mo><mi>R</mi><mi>I</mi></math>"#;
    test_braille("Japan", expr, "⠰⠠⠧⠒⠒⠠⠗⠠⠊")?;
    return Ok(());
}

// --- Fractions, from the math overview and the 2019 revision note ---

#[test]
fn fraction_one_half() -> Result<()> {
    // Math overview §1(3) and 2019 revision §2(2)ウ: even elementary fractions use the fraction brackets み…も.
    // The overview prints the mixed-number form; this is the same fraction without the integer part.
    let expr = r#"<math><mfrac><mn>1</mn><mn>2</mn></mfrac></math>"#;
    test_braille("Japan", expr, "⠰⠷⠼⠁⠌⠼⠃⠾")?;
    return Ok(());
}

#[test]
fn mixed_number_3_1_2() -> Result<()> {
    // Math overview §1(3): 3 1/2 is 数うみ数あや数いも, with no space after the integer.
    let expr = r#"<math><mn>3</mn><mfrac><mn>1</mn><mn>2</mn></mfrac></math>"#;
    test_braille("Japan", expr, "⠼⠉⠷⠼⠁⠌⠼⠃⠾")?;
    return Ok(());
}

#[test]
fn fraction_with_letters() -> Result<()> {
    // A letter fraction still uses the fraction brackets and the fraction line や.
    let expr = r#"<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>"#;
    test_braille("Japan", expr, "⠰⠷⠁⠌⠃⠾")?;
    return Ok(());
}

#[test]
#[ignore = "the sign is only in sources older than the 2019 rules: check it in the 2019 book"]
fn slash_in_formula() -> Result<()> {
    // 2019 revision §2(5)イ: the sign for a slash in a formula is kept from the older rules, but the note doesn't show it.
    // ⠸⠌ is from a guide to the older rules. The slash in a unit (m/s) is ⠌, like the fraction line.
    let expr = r#"<math><mn>3</mn><mo>/</mo><mn>4</mn></math>"#;
    test_braille("Japan", expr, "⠼⠉⠸⠌⠼⠙")?;
    return Ok(());
}

// --- Roots and scripts, from the math overview ---

#[test]
fn square_root_of_one_element() -> Result<()> {
    // Math overview §2(3): the radical is よ, and it covers only the following element.
    let expr = r#"<math><msqrt><mn>2</mn></msqrt></math>"#;
    test_braille("Japan", expr, "⠰⠜⠼⠃")?;
    return Ok(());
}

#[test]
fn square_root_of_letter() -> Result<()> {
    // Math overview §2(3): √x is one element, so no block parentheses are needed.
    let expr = r#"<math><msqrt><mi>x</mi></msqrt></math>"#;
    test_braille("Japan", expr, "⠰⠜⠭")?;
    return Ok(());
}

#[test]
fn square_root_of_sum_needs_block_parens() -> Result<()> {
    // Math overview §2(3): a radicand of more than one element is enclosed in block parentheses （ ）.
    let expr = r#"<math><msqrt><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow></msqrt></math>"#;
    test_braille("Japan", expr, "⠰⠜⠦⠭⠢⠼⠁⠴")?;
    return Ok(());
}

#[test]
fn square_root_does_not_cover_following_factor() -> Result<()> {
    // Math overview §2(3): √2 x is よ followed by 2, and x is outside the radical.
    let expr = r#"<math><msqrt><mn>2</mn></msqrt><mi>x</mi></math>"#;
    test_braille("Japan", expr, "⠰⠜⠼⠃⠭")?;
    return Ok(());
}

#[test]
#[ignore = "the sign is only in sources older than the 2019 rules: check it in the 2019 book"]
fn cube_root() -> Result<()> {
    // The overview does not print an indexed root. In the older rules, the index comes first, then ⠻ instead of ⠜:
    // 斎藤玲子, 数学点字記号の国際対照表 (1997), table 3: https://tsukuba-tech.repo.nii.ac.jp/record/1073/files/Tec04_0_21.pdf
    // The formula starts with the number sign of the index, so it needs no formula indicator.
    let expr = r#"<math><mroot><mn>8</mn><mn>3</mn></mroot></math>"#;
    test_braille("Japan", expr, "⠼⠉⠻⠼⠓")?;
    return Ok(());
}

#[test]
fn superscript_short_square() -> Result<()> {
    // Math overview §2(4): a square may be written with the short sign き.
    let expr = r#"<math><msup><mi>x</mi><mn>2</mn></msup></math>"#;
    test_braille("Japan", expr, "⠰⠭⠣")?;
    return Ok(());
}

#[test]
fn superscript_short_cube() -> Result<()> {
    // Math overview §2(4): a cube may be written with the short sign く.
    let expr = r#"<math><msup><mi>x</mi><mn>3</mn></msup></math>"#;
    test_braille("Japan", expr, "⠰⠭⠩")?;
    return Ok(());
}

#[test]
fn superscript_other_exponent() -> Result<()> {
    // Math overview §2(4): other superscripts use the prefix じ (dots 45) and cover one element.
    let expr = r#"<math><msup><mi>x</mi><mn>4</mn></msup></math>"#;
    test_braille("Japan", expr, "⠰⠭⠘⠼⠙")?;
    return Ok(());
}

#[test]
fn superscript_negative_two_needs_block_parens() -> Result<()> {
    // Math overview §2(4): a signed number is more than one element, so it needs block parentheses.
    // There is no test for the exponent −1: the older rules also allow a short sign (⠱) for it, but the overview has
    // short signs only for 2 and 3. Check it in the 2019 book.
    let expr = r#"<math><msup><mi>x</mi><mrow><mo>−</mo><mn>2</mn></mrow></msup></math>"#;
    test_braille("Japan", expr, "⠰⠭⠘⠦⠔⠼⠃⠴")?;
    return Ok(());
}

#[test]
fn subscript_short_digit() -> Result<()> {
    // Math overview §2(4): a one-digit subscript may be written as 大 plus a lowered digit. a₂ is 外あ大下げ2.
    let expr = r#"<math><msub><mi>a</mi><mn>2</mn></msub></math>"#;
    test_braille("Japan", expr, "⠰⠁⠠⠆")?;
    return Ok(());
}

#[test]
fn subscript_letter() -> Result<()> {
    // Math overview §2(4): a letter subscript uses the prefix 外 and covers one element.
    let expr = r#"<math><msub><mi>a</mi><mi>n</mi></msub></math>"#;
    test_braille("Japan", expr, "⠰⠁⠰⠝")?;
    return Ok(());
}

#[test]
fn subscript_two_digits() -> Result<()> {
    // Math overview §2(4): the short lowered-digit form is only for one digit.
    // Math overview §2(3): a number without a sign is one element, so 12 needs no block parentheses.
    let expr = r#"<math><msub><mi>a</mi><mn>12</mn></msub></math>"#;
    test_braille("Japan", expr, "⠰⠁⠰⠼⠁⠃")?;
    return Ok(());
}

// --- Parentheses, inequalities, and Japanese words ---

#[test]
fn math_parentheses() -> Result<()> {
    // Math parentheses are dots 236 and 356, the same cells as block parentheses.
    let expr = r#"<math><mrow><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo></mrow></math>"#;
    test_braille("Japan", expr, "⠰⠦⠭⠢⠼⠁⠴")?;
    return Ok(());
}

#[test]
fn greater_than() -> Result<()> {
    // Greater-than is ？？ (dots 26 26). 2019 revision §2(2)オ prints it in ａ＞０.
    let expr = r#"<math><mi>a</mi><mo>&gt;</mo><mi>b</mi></math>"#;
    test_braille("Japan", expr, "⠰⠁⠢⠢⠃")?;
    return Ok(());
}

#[test]
fn less_than() -> Result<()> {
    // Less-than is をを (dots 35 35). It is printed in 2019 revision §2(2)エ.
    let expr = r#"<math><mi>a</mi><mo>&lt;</mo><mi>b</mi></math>"#;
    test_braille("Japan", expr, "⠰⠁⠔⠔⠃")?;
    return Ok(());
}

#[test]
fn japanese_words_in_formula() -> Result<()> {
    // Math overview §1(4): 1メートル＝100センチメートル uses the word brackets ⠶ … ⠶ around Japanese.
    // The formula starts with the number sign, so it needs no formula indicator.
    let expr = r#"<math><mn>1</mn><mtext>メートル</mtext><mo>=</mo><mn>100</mn><mtext>センチメートル</mtext></math>"#;
    test_braille("Japan", expr, "⠼⠁⠶⠿⠒⠞⠙⠶⠒⠒⠼⠁⠚⠚⠶⠻⠴⠗⠿⠒⠞⠙⠶")?;
    return Ok(());
}

#[test]
#[ignore = "needs kanji readings: MathCAT has no kanji-to-kana dictionary"]
fn formula_starting_with_japanese_words() -> Result<()> {
    // Science overview §1(1): 電圧＝抵抗×電流 is 外＝でんあつ＝ーー＝ていこー＝か＝でんりゅー＝. Long vowels are written ー (⠒).
    // 2019 revision §2(2)ア: a formula that starts with word brackets takes the formula indicator.
    let expr = r#"<math><mtext>電圧</mtext><mo>=</mo><mtext>抵抗</mtext><mo>×</mo><mtext>電流</mtext></math>"#;
    test_braille("Japan", expr, "⠰⠶⠐⠟⠴⠁⠝⠶⠒⠒⠶⠟⠃⠪⠒⠶⠡⠶⠐⠟⠴⠈⠙⠒⠶")?;
    return Ok(());
}

#[test]
fn formula_starting_with_japanese_words_kana() -> Result<()> {
    // Same example as formula_starting_with_japanese_words, with the words in kana. Long vowels are written with ー
    // because the spelling doesn't always tell whether う is a long vowel.
    let expr = r#"<math><mtext>でんあつ</mtext><mo>=</mo><mtext>ていこー</mtext><mo>×</mo><mtext>でんりゅー</mtext></math>"#;
    test_braille("Japan", expr, "⠰⠶⠐⠟⠴⠁⠝⠶⠒⠒⠶⠟⠃⠪⠒⠶⠡⠶⠐⠟⠴⠈⠙⠒⠶")?;
    return Ok(());
}

// --- Units, from the math overview, the science overview, and the 2019 revision note ---

#[test]
fn unit_m_after_number() -> Result<()> {
    // 2019 revision §2(1)ア: 3m is 数3外ｍ. Elementary and secondary math do not use unit brackets.
    // It might be a good idea to add a preference for when to use the short form of a unit (⠰, as here) and when to use
    // the long form (unit brackets ⠐⠶ … ⠶⠂, as in unit_brackets_in_calculation).
    let expr = r#"<math><mn>3</mn><mi mathvariant="normal">m</mi></math>"#;
    test_braille("Japan", expr, "⠼⠉⠰⠍")?;
    return Ok(());
}

#[test]
fn unit_in_equation() -> Result<()> {
    // 2019 revision §2(1)ア: v＝3.1m/s is 外ｖーー数3っ１外ｍ／ｓ.
    // It might be a good idea to add a preference for when to use the short form of a unit (⠰, as here) and when to use
    // the long form (unit brackets ⠐⠶ … ⠶⠂, as in unit_brackets_in_calculation).
    let expr = r#"<math><mi>v</mi><mo>=</mo><mn>3.1</mn><mi mathvariant="normal">m</mi><mo>/</mo><mi mathvariant="normal">s</mi></math>"#;
    test_braille("Japan", expr, "⠰⠧⠒⠒⠼⠉⠂⠁⠰⠍⠌⠎")?;
    return Ok(());
}

#[test]
fn unit_in_print_brackets() -> Result<()> {
    // 2019 revision §2(1)ア: v＝3.0［m/s］ uses the word brackets ＝ … ＝ around the unit.
    let expr = r#"<math><mi>v</mi><mo>=</mo><mn>3.0</mn><mo>[</mo><mi mathvariant="normal">m</mi><mo>/</mo><mi mathvariant="normal">s</mi><mo>]</mo></math>"#;
    test_braille("Japan", expr, "⠰⠧⠒⠒⠼⠉⠂⠚⠶⠰⠍⠌⠎⠶")?;
    return Ok(());
}

#[test]
fn unit_cubic_metre() -> Result<()> {
    // Science overview §1(4): m³ is 外ｍく, so a unit power uses the short square/cube signs.
    let expr = r#"<math><msup><mi mathvariant="normal" intent=":unit">m</mi><mn>3</mn></msup></math>"#;
    test_braille("Japan", expr, "⠰⠍⠩")?;
    return Ok(());
}

#[test]
fn unit_celsius() -> Result<()> {
    // Science overview §1(4): ℃ is 外ｄ大ｃ.
    let expr = r#"<math><mi mathvariant="normal" intent=":unit">℃</mi></math>"#;
    test_braille("Japan", expr, "⠰⠙⠠⠉")?;
    return Ok(());
}

#[test]
fn unit_percent() -> Result<()> {
    // Science overview §1(4): ％ is 外ｐ.
    let expr = r#"<math><mn>5</mn><mo>%</mo></math>"#;
    test_braille("Japan", expr, "⠼⠑⠰⠏")?;
    return Ok(());
}

#[test]
fn unit_brackets_in_calculation() -> Result<()> {
    // Science overview §1(4): V＝8cm²×4cm＝32cm³ uses unit brackets around each unit in the calculation.
    // The unit brackets are ⠐⠶ … ⠶⠂. The overview wraps the line before the second equals; this test keeps the same cells on one line.
    // It might be a good idea to add a preference for when to use the long form of a unit (unit brackets ⠐⠶ … ⠶⠂, as here)
    // and when to use the short form (⠰, as in unit_in_equation).
    let expr = r#"<math><mi>V</mi><mo>=</mo><mn>8</mn><msup><mi mathvariant="normal" intent=":unit">cm</mi><mn>2</mn></msup><mo>×</mo><mn>4</mn><mi mathvariant="normal" intent=":unit">cm</mi><mo>=</mo><mn>32</mn><msup><mi mathvariant="normal" intent=":unit">cm</mi><mn>3</mn></msup></math>"#;
    test_braille("Japan", expr, "⠰⠠⠧⠒⠒⠼⠓⠐⠶⠉⠍⠣⠶⠂⠡⠼⠙⠐⠶⠉⠍⠶⠂⠒⠒⠼⠉⠃⠐⠶⠉⠍⠩⠶⠂")?;
    return Ok(());
}

// --- Spatial layout, ignored until the spatial-braille work lands ---

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn unit_brackets_line_break() -> Result<()> {
    // Science overview §1(4): V＝8cm²×4cm＝32cm³ wraps before the second equals.
    // The first line ends with the continuation mark 大, and the next line starts with ＝.
    // It might be a good idea to add a preference for when to use the long form of a unit (unit brackets ⠐⠶ … ⠶⠂, as here)
    // and when to use the short form (⠰, as in unit_in_equation).
    let expr = r#"<math><mi>V</mi><mo>=</mo><mn>8</mn><msup><mi mathvariant="normal" intent=":unit">cm</mi><mn>2</mn></msup><mo>×</mo><mn>4</mn><mi mathvariant="normal" intent=":unit">cm</mi><mo>=</mo><mn>32</mn><msup><mi mathvariant="normal" intent=":unit">cm</mi><mn>3</mn></msup></math>"#;
    let braille = book_braille(r#"
        ⠰⠠⠧⠒⠒⠼⠓⠐⠶⠉⠍⠣⠶⠂⠡⠼⠙⠐⠶⠉⠍⠶⠂⠠
        ⠒⠒⠼⠉⠃⠐⠶⠉⠍⠩⠶⠂
    "#);
    test_braille("Japan", expr, &braille)?;
    return Ok(());
}

// Spatial matrix layout is in the math spec part 2 §8. The free overview does not print an example.
// An erratum for page 47 of the book does, but its parentheses are drawn as tactile lines next to the rows, not written in cells:
//   https://www.braille.jp/_files/00006316/sugaku_joho_seigo_2019_1.pdf
