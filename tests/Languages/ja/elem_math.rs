//! Elementary math (mstack and mlongdiv) speech and navigation in Japanese.
//!
//! The words are in ja/definitions.yaml and ja/SharedRules/elem-math.yaml (checked: !T and T:).
//! The column is said before the digits (百の位 の 4), and the small digits written above a column are 補助数字
//! (the same word for the carries of an addition and the borrows of a subtraction, as navigation can't tell them apart).
//! After the tests written for Japanese come the expressions of tests/Languages/en/elem_math.rs, in Japanese.

use crate::common::*;
use anyhow::Result;

const ADDITION: &str = "<math><mstack><mn>424</mn><msrow><mo>+</mo><none/><mn>33</mn></msrow><msline/><mn>457</mn></mstack></math>";
const SUBTRACTION: &str = r#"<math><mstack>
    <mscarries crossout='updiagonalstrike'><mn>2</mn><mn>12</mn><mscarry crossout='none'><none/></mscarry></mscarries>
    <mn>2,327</mn>
    <msrow><mo>-</mo><mn>1,156</mn></msrow>
    <msline/>
    <mn>1,171</mn>
  </mstack></math>"#;
const LONG_DIVISION: &str = "<math><mlongdiv longdivstyle='lefttop'><mn>3</mn><mn>435</mn><mn>1305</mn>
    <msgroup position='2' shift='-1'><msgroup><mn>12</mn><msline length='2'/></msgroup>
    <msgroup><mn>10</mn><mn>9</mn><msline length='2'/></msgroup><msgroup><mn>15</mn><mn>15</mn><msline length='2'/><mn>0</mn></msgroup>
    </msgroup></mlongdiv></math>";
const CROSSOUTS_WITHOUT_PLACE_VALUES: &str = r#"<math><mstack stackalign='right'>
    <mscarries crossout='updiagonalstrike'><mn>1</mn><none/><mscarry crossout='updiagonalstrike'><none/></mscarry></mscarries>
    <mn>1204.5</mn>
    <msrow><mo>-</mo><mn>3.125</mn></msrow>
    <msline/>
  </mstack></math>"#;

/// An addition problem: the operator is said before the row it is in, and the line is said as 'equals'.
#[test]
fn addition() -> Result<()> {
    test("ja", "ClearSpeak", ADDITION,
         "たし算の筆算; 424, プラス, 33, イコール; 457; 筆算 終わり")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("ja", "ClearSpeak", SUBTRACTION,
         "ひき算の筆算; 百の位 を 消して 補助数字 2, 十の位 を 消して 補助数字 12; 2327, マイナス, 1156, イコール; 1171; 筆算 終わり")?;
    return Ok(());
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("ja", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         "わり算の筆算 1306 わる 3 イコール 435, わり算の筆算 終わり")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("ja", "ClearSpeak", LONG_DIVISION,
         "1305, わる 3, イコール, 435; 計算の手順; 3 かける, 百の位 の 4 イコール 百の位 の 12; 一の位 の 1305, ひく, 百の位 の 12 イコール 百の位 の 1; 次の手順: 3 かける, 十の位 の 3 イコール 十の位 の 9; 十の位 の 10, ひく, 十の位 の 9 イコール 十の位 の 1; 次の手順: 3 かける, 一の位 の 5 イコール 15; 一の位 の 15, ひく, 一の位 の 15 イコール 一の位 の 0, わり算の筆算 終わり")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("ja", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         "数の並び 123, 線 が 左に 2 桁 ずれている, 45; 数の並び 終わり")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("ja", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         "数の並び 1234567, 線 が 左に 5 桁 ずれている, 45; 数の並び 終わり")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("ja", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            "ズーム イン; ぎょう 1, 424",
            "ズーム イン; 百の位 の 4",
            "右に移動; 十の位 の 2",
            "下に移動; ぎょう 2; 3",
            "下に移動; ぎょう 3; イコール",
            "下に移動; ぎょう 4; 十の位 の 5",
            "上に移動; ぎょう 3; イコール",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("ja", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            "ズーム イン; ぎょう 1, 百の位 を 消して 補助数字 2, 十の位 を 消して 補助数字 12",
            "ズーム イン; 百の位 を 消して 補助数字 2",
            "右に移動; 十の位 を 消して 補助数字 12",
            "右に移動; 一の位 は 消し線も補助数字もなし",
            "下に移動; ぎょう 2; 一の位; 7",
            "左に移動; 十の位 の 消された 2",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("ja", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            "ズーム イン; 商, 435",
            "右 に 移動; わるかず; 3",
            "右 に 移動; わられる数; 1305",
            "左に移動; わるかず; 3",
            "右に移動; わられる数; 1",
            "上に移動; 商; 千の位 は 空白",
            "下に移動; わられる数; 1",
            "下に移動; ぎょう 2; 1",
        ]);
}

/// stackalign is said before the kind of problem (中央ぞろえ, 左ぞろえ: written in kana so that ぞろえ is voiced).
#[test]
fn stackalign_center_and_left() -> Result<()> {
    test("ja", "ClearSpeak", "<math><mstack stackalign='center'><mn>424</mn><msrow><mo>+</mo><mn>33</mn></msrow><msline/><mn>457</mn></mstack></math>",
         "中央ぞろえ たし算の筆算; 424, プラス, 33, イコール; 457; 筆算 終わり")?;
    test("ja", "ClearSpeak", "<math><mstack stackalign='left'><mn>424</mn><msrow><mo>+</mo><mn>33</mn></msrow><msline/><mn>457</mn></mstack></math>",
         "左ぞろえ たし算の筆算; 424, プラス, 33, イコール; 457; 筆算 終わり")?;
    return Ok(());
}

/// A borrow written on the mscarry itself (crossout on mscarry, not on mscarries), next to a carry that isn't crossed out.
#[test]
fn borrow_crossout_on_mscarry() -> Result<()> {
    test("ja", "ClearSpeak", "<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><mn>4</mn></mscarry><mscarry><mn>12</mn></mscarry></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>",
         "ひき算の筆算; 十の位 を 消して 補助数字 4, 一の位 の 補助数字 12, 52, マイナス, 7, イコール; 45; 筆算 終わり")?;
    return Ok(());
}

/// When the columns aren't place values, a crossed out carry and crossouts without a carry are in numbered columns.
#[test]
fn crossouts_without_place_values() -> Result<()> {
    test("ja", "ClearSpeak", CROSSOUTS_WITHOUT_PLACE_VALUES,
         "ひき算の筆算; 列 4 を 消して 補助数字 1, 列 5 の 消し線, 列 6 の 消し線, 1204.5, マイナス, 3.125, イコール; 筆算 終わり")?;
    return Ok(());
}

/// A carry over a column that has no name (the eleventh digit) is said without its column.
#[test]
fn carry_in_column_without_a_name() -> Result<()> {
    test("ja", "ClearSpeak", "<math><mstack><mscarries><mn>1</mn><none/><none/><none/><none/><none/><none/><none/><none/><none/><none/></mscarries><mn>12345678901</mn><msrow><mo>+</mo><mn>98765432109</mn></msrow><msline/><mn>111111111010</mn></mstack></math>",
         "たし算の筆算; 補助数字 1; 12345678901, プラス, 98765432109, イコール; 111111111010; 筆算 終わり")?;
    return Ok(());
}

/// A line that is shifted to the right.
#[test]
fn line_shifted_right() -> Result<()> {
    test("ja", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='-2'/><mn>45</mn></mstack></math>",
         "数の並び 123, 線 が 右に 2 桁 ずれている, 45; 数の並び 終わり")?;
    return Ok(());
}

/// Moving to the operator, and reading the cell says it is in the operator column.
#[test]
fn navigate_to_operator() -> Result<()> {
    return assert_nav_sequence("ja", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellDown", "MoveCellPrevious", "MoveCellPrevious", "ReadCellCurrent"],
        &[
            "ズーム イン; ぎょう 1, 424",
            "ズーム イン; 百の位 の 4",
            "下に移動; ぎょう 2; 百の位 は 空白",
            "左に移動; プラス",
            "左に移動できません; 前の列はありません",
            "現在のセルを読む; ぎょう 2, 演算記号の列, プラス",
        ]);
}

/// Moving through carries and crossouts in columns that aren't place values.
#[test]
fn navigate_crossouts_without_place_values() -> Result<()> {
    return assert_nav_sequence("ja", CROSSOUTS_WITHOUT_PLACE_VALUES,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellNext"],
        &[
            "ズーム イン; ぎょう 1, 列 4 を 消して 補助数字 1, 列 5 の 消し線, 列 6 の 消し線",
            "ズーム イン; 列 4 を 消して 補助数字 1",
            "右に移動; 列 5 の 消し線",
            "右に移動; 列 6 の 消し線",
            "右に移動できません; 次の列はありません",
        ]);
}

// ---- The expressions of tests/Languages/en/elem_math.rs, in Japanese ----

#[test]
fn addition_operator_left() -> Result<()> {
    let expr = "<math><mstack><mn>424</mn><msrow><mo>+</mo><none/><mn>33</mn></msrow><msline/></mstack></math>";
    test("ja", "ClearSpeak", expr, "たし算の筆算; 424, プラス, 33; イコール; 筆算 終わり")?;
    return Ok(());
}

#[test]
fn addition_operator_right() -> Result<()> {
    let expr = "<math><mstack><mn>123</mn><msrow><mn>456</mn><mo>+</mo></msrow><msline/><mn>579</mn></mstack></math>";
    test("ja", "ClearSpeak", expr, "たし算の筆算; 123, プラス, 456, イコール; 579; 筆算 終わり")?;
    return Ok(());
}

#[test]
fn subtraction_borrow_above() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mscarries crossout='updiagonalstrike'><mn>2</mn><mn>12</mn><mscarry crossout='none'><none/></mscarry></mscarries>
                        <mn>2,327</mn>
                        <msrow><mo>-</mo><mn>1,156</mn></msrow>
                        <msline/>
                        <mn>1,171</mn>
                        </mstack>
                        </math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "ひき算の筆算; 百の位 を 消して 補助数字 2, 十の位 を 消して 補助数字 12; 2327, マイナス, 1156, イコール; 1171; 筆算 終わり",
    )?;
    return Ok(());
}

#[test]
fn subtraction_borrow_aboveleft() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mscarries location='nw'><none/><mscarry crossout='updiagonalstrike' location='n'><mn>2</mn></mscarry><mn>1</mn><none/></mscarries>
                        <mn>2,327</mn>
                        <msrow><mo>-</mo><mn>1,156</mn></msrow>
                        <msline/>
                        <mn>1,171</mn>
                        </mstack></math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "ひき算の筆算; 百の位 を 消して 補助数字 2, 十の位 の 補助数字 1; 2327, マイナス, 1156, イコール; 1171; 筆算 終わり",
    )?;
    return Ok(());
}

#[test]
fn subtraction_borrow_swedish() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries>
                        <mn>52</mn>
                        <msrow><mo>-</mo><mn>7</mn></msrow>
                        <msline/>
                        <mn>45</mn>
                        </mstack></math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "ひき算の筆算; 十の位 の 消し線, 一の位 の 補助数字 10, 52, マイナス, 7, イコール; 45; 筆算 終わり",
    )?;
    return Ok(());
}

#[test]
fn multiplication_simple() -> Result<()> {
    let expr = r#"<math><mstack>
                        <msgroup>
                          <mn>123</mn>
                          <msrow><mo>&#xD7;</mo><mn>321</mn></msrow>
                        </msgroup><msline/>
                        <msgroup shift='1'>
                            <mn>123</mn>
                            <mn>246</mn>
                            <mn>369</mn>
                        </msgroup>
                        <msline/>
                        </mstack></math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "かけ算の筆算; 123, 掛ける, 321, イコール; 123, プラス, 十の位 の 246, プラス, 百の位 の 369; イコール; 筆算 終わり",
    )?;
    return Ok(());
}

#[test]
fn multiplication_carries() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mscarries><mn>1</mn><mn>1</mn><none/></mscarries>
                        <mscarries><mn>1</mn><mn>1</mn><none/></mscarries>
                        <mn>1,234</mn>
                        <msrow><mo>&#xD7;</mo><mn>4,321</mn></msrow>
                        <msline/>
                        <mscarries position='2'><mn>1</mn><none/><mn>1</mn><mn>1</mn><mn>1</mn><none/><mn>1</mn></mscarries>
                        <msgroup shift='1'>
                          <mn>1,234</mn>
                          <mn>24,68</mn>
                          <mn>370,2</mn>
                          <msrow position='1'><mn>4,936</mn></msrow>
                        </msgroup>
                        <msline/>
                        <mn>5,332,114</mn>
                        </mstack></math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "かけ算の筆算; 百の位 の 補助数字 1, 十の位 の 補助数字 1, 次のぎょう; 百の位 の 補助数字 1, 十の位 の 補助数字 1; 1234, 掛ける, 4321, イコール, 百万の位 の 補助数字 1, 十万の位 の 補助数字 1, 一万の位 の 補助数字 1, 千の位 の 補助数字 1, 百の位 の 補助数字 1; 1234, プラス, 十の位 の 24 68, プラス, 百の位 の 370 2, プラス, 千の位 の 4 936, イコール; 5332114; 筆算 終わり",
    )?;
    return Ok(());
}

#[test]
fn repeating_decimal_line_over_3() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'><msline length='1'/><mn>0.3333</mn></mstack></math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "循環小数, 0 点 3 3 3, 循環せつ, 3",
    )?;
    return Ok(());
}

#[test]
fn repeating_decimal_line_over_fraction() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'><msline length='6'/><mn>0.142857</mn></mstack></math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "循環小数, 0 点, 循環せつ, 1 4 2 8 5 7",
    )?;
    return Ok(());
}

#[test]
fn repeating_decimal_line_under_fraction() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'><mn>0.142857</mn><msline length='6'/></mstack></math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "循環小数, 0 点, 循環せつ, 1 4 2 8 5 7",
    )?;
    return Ok(());
}

#[test]
fn repeating_decimal_dots_over_fraction() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'><msrow><mo>.</mo><none/><none/><none/><none/><mo>.</mo></msrow><mn>
0.142857</mn></mstack></math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "循環小数, 0 点, 循環せつ, 1 4 2 8 5 7",
    )?;
    return Ok(());
}

#[test]
fn longdiv_lefttop() -> Result<()> {
    let expr = r#"<math><mlongdiv longdivstyle='lefttop'>
                        <mn>3</mn>
                        <mn>435.3</mn>
                        <mn>1306</mn>
                        <msgroup position='2' shift='-1'>
                          <msgroup>
                            <mn>12</mn>
                            <msline length='2'/>
                            </msgroup>
                            <msgroup>
                            <mn>10</mn>
                            <mn>9</mn>
                            <msline length='2'/>
                            </msgroup>
                            <msgroup>
                            <mn>16</mn>
                            <mn>15</mn>
                            <msline length='2'/>
                            <mn>1.0</mn>
                            </msgroup>
                            <msgroup position='-1'>
                            <mn>9</mn>
                            <msline length='3'/>
                            <mn>1</mn>
                            </msgroup>
                        </msgroup>
                        </mlongdiv></math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "1306, わる 3, イコール, 435.3; 計算の手順; 3 かける, 百の位 の 4 イコール 百の位 の 12; 一の位 の 1306, ひく, 百の位 の 12 イコール 百の位 の 1; 次の手順: 3 かける, 十の位 の 3 イコール 十の位 の 9; 十の位 の 10, ひく, 十の位 の 9 イコール 十の位 の 1; 次の手順: 3 かける, 一の位 の 5 イコール 15; 一の位 の 16, ひく, 一の位 の 15 イコール 一の位 の 1; 次の手順: 3 かける, 小数第一位 の 3 イコール 小数第一位 の 9; 一の位 の 1.0, ひく, 小数第一位 の 9 イコール 小数第一位 の 1, わり算の筆算 終わり",
    )?;
    return Ok(());
}

#[test]
fn longdiv_stackedrightright() -> Result<()> {
    let expr = r#"<math><mstyle decimalpoint=','><mlongdiv longdivstyle='stackedrightright'>
                        <mn>3</mn>
                        <mn>435,3</mn>
                        <mn>1306</mn>
                        <msgroup position='2' shift='-1'>
                          <msgroup>
                            <mn>12</mn>
                            <msline length='2'/>
                            </msgroup>
                            <msgroup>
                            <mn>10</mn>
                            <mn>9</mn>
                            <msline length='2'/>
                            </msgroup>
                            <msgroup>
                            <mn>16</mn>
                            <mn>15</mn>
                            <msline length='2'/>
                            <mn>1,0</mn>
                            </msgroup>
                            <msgroup position='-1'>
                            <mn>9</mn>
                            <msline length='3'/>
                            <mn>1</mn>
                            </msgroup>
                        </msgroup>
                        </mlongdiv></mstyle></math>"#;
    test_prefs(
        "ja",
        "ClearSpeak",
        vec![("DecimalSeparators", "."), ("BlockSeparators", " ,")],
        expr,
        "1306, わる 3, イコール, 435.3; 計算の手順; 3 かける, 百の位 の 4 イコール 百の位 の 12; 一の位 の 1306, ひく, 百の位 の 12 イコール 百の位 の 1; 次の手順: 3 かける, 十の位 の 3 イコール 十の位 の 9; 十の位 の 10, ひく, 十の位 の 9 イコール 十の位 の 1; 次の手順: 3 かける, 一の位 の 5 イコール 15; 一の位 の 16, ひく, 一の位 の 15 イコール 一の位 の 1; 次の手順: 3 かける, 小数第一位 の 3 イコール 小数第一位 の 9; 一の位 の 1.0, ひく, 小数第一位 の 9 イコール 小数第一位 の 1, わり算の筆算 終わり",
    )?;
    return Ok(());
}

#[test]
fn addition_mn_rows() -> Result<()> {
    let expr = r#"<math><mstack>
                            <mn>123</mn>
                            <mn>98</mn>
                            <msrow><mo>+</mo><mn>456</mn></msrow>
                            <msline></msline>
                            <mn>677</mn>
                        </mstack></math>"#;
    test("ja", "ClearSpeak", expr,
        "たし算の筆算; 123, プラス, 98, プラス, 456, イコール; 677; 筆算 終わり")?;
    return Ok(());
}

#[test]
fn decimal_subtraction_stack() -> Result<()> {
    let expr = r#"<math><mstack><mn>1.23</mn><msrow><mo>-</mo><mn>.98</mn></msrow><msline></msline><mn>0.25</mn></mstack></math>"#;
    test("ja", "ClearSpeak", expr,
        "ひき算の筆算; 1.23, マイナス, .98, イコール; 0.25; 筆算 終わり")?;
    return Ok(());
}

#[test]
fn formatted_subtraction_stack() -> Result<()> {
    let expr =
        r#"<math><mstack><mn>1,234,567.23</mn><msrow><mo>-</mo><mn>6 543.98</mn></msrow><msline></msline></mstack></math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "ひき算の筆算; 1234567.23, マイナス, 6543.98; イコール; 筆算 終わり",
    )?;
    return Ok(());
}

#[test]
fn carry_formatted_subtraction() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mscarries crossout='updiagonalstrike'><mn>2</mn><mn>12</mn><none/></mscarries>
                        <mn>2,327</mn>
                        <msrow><mo>-</mo><mn>1,156</mn></msrow>
                        <msline/>
                        <mn>1,171</mn>
                        </mstack></math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "ひき算の筆算; 百の位 を 消して 補助数字 2, 十の位 を 消して 補助数字 12; 2327, マイナス, 1156, イコール; 1171; 筆算 終わり",
    )?;
    return Ok(());
}

#[test]
fn longdiv_msgroup() -> Result<()> {
    let expr =
        r#"<math><mlongdiv longdivstyle='lefttop'><mn>3</mn><mn>435.3</mn><mn>1306</mn><msgroup position='2' 
         shift='-1'><msgroup><mn>12</mn><msline length='2'/></msgroup><msgroup><mn>10</mn><mn>9</mn><msline 
         length='2'/></msgroup></msgroup></mlongdiv></math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "わり算の筆算, 1306, わる 3, イコール, 435.3; 計算の手順; 3 かける, 百の位 の 4 イコール 百の位 の 12; 一の位 の 1306, ひく, 百の位 の 12 イコール 百の位 の 1; 次の手順: 3 かける, 十の位 の 3 イコール 十の位 の 9; 十の位 の 10, ひく, 十の位 の 9 イコール, わり算の筆算 終わり",
    )?;
    return Ok(());
}

#[test]
fn addition_stack() -> Result<()> {
    let expr = r#"<math><mstack>
                        <msrow><mo>+</mo><mn>2</mn><mn>7</mn></msrow>
                        <msrow><mn>1</mn><mn>4</mn></msrow>
                        <msline/>
                        <msrow><mn>4</mn><mn>1</mn></msrow>
                        </mstack></math>"#;
    test("ja", "ClearSpeak", expr,
        "たし算の筆算; 27, プラス, 14, イコール; 41; 筆算 終わり")?;
    return Ok(());
}

#[test]
fn subtraction_stack() -> Result<()> {
    let expr = r#"<math><mstack><msrow><mo>−</mo><mn>5</mn><mn>0</mn><mn>5</mn></msrow><msrow><mn>2</mn><mn>2</mn>
<mn>5</mn></msrow><msline/><msrow><mn>2</mn><mn>8</mn><mn>0</mn></msrow></mstack></math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "ひき算の筆算; 505, マイナス, 225, イコール; 280; 筆算 終わり",
    )?;
    return Ok(());
}

#[test]
fn simple_longdiv() -> Result<()> {
    let expr = r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "わり算の筆算 1306 わる 3 イコール 435, わり算の筆算 終わり",
    )?;
    return Ok(());
}

#[test]
fn carry_row() -> Result<()> {
    let expr = r#"<math display="block"><mstack stackalign="right">
      <mscarries><mn>1</mn><none/><none/></mscarries>
      <msrow><mn>8</mn><mn>3</mn></msrow>
      <msrow><mo>+</mo><mrow/><mn>4</mn><mn>5</mn></msrow>
      <msline/>
      <msrow><mn>1</mn><mn>2</mn><mn>8</mn></msrow>
      </mstack></math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "たし算の筆算; 百の位 の 補助数字 1; 83, プラス, 45, イコール; 128; 筆算 終わり",
    )?;
    return Ok(());
}

/// If a number isn't in the ones column because the row is shifted, the column is spoken.
#[test]
fn multiplication_shifted_partial_product() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mn>123</mn>
                        <msrow><mo>&#xD7;</mo><mn>21</mn></msrow>
                        <msline/>
                        <mn>123</mn>
                        <msrow position='1'><mn>246</mn></msrow>
                        <msline/>
                        <mn>2583</mn>
                        </mstack></math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "かけ算の筆算; 123, 掛ける, 21, イコール; 123, プラス, 十の位 の 246, イコール; 2583; 筆算 終わり",
    )?;
    return Ok(());
}

/// In long division, the shift of a row is used to find the column and the digit of the quotient.
#[test]
fn longdiv_shifted_row() -> Result<()> {
    let expr = r#"<math><mlongdiv longdivstyle='lefttop'>
                        <mn>3</mn>
                        <mn>43</mn>
                        <mn>130</mn>
                        <msrow position='1'><mn>12</mn></msrow>
                        <msline/>
                        <mn>10</mn>
                        <mn>9</mn>
                        <msline/>
                        <mn>1</mn>
                        </mlongdiv></math>"#;
    test(
        "ja",
        "ClearSpeak",
        expr,
        "わり算の筆算, 130, わる 3, イコール, 43; 計算の手順; 3 かける, 十の位 の 4 イコール 十の位 の 12; 一の位 の 130, ひく, 十の位 の 12 イコール 十の位 の 1; 次の手順: 3 かける, 一の位 の 3 イコール 9; 一の位 の 10, ひく, 一の位 の 9 イコール 一の位 の 1, わり算の筆算 終わり",
    )?;
    return Ok(());
}

/// When the columns aren't place values (here, right-aligned numbers whose decimal points don't line up), a carry is
/// in a column that is numbered from the left, like a table, instead of in a place-value column.
#[test]
fn carries_without_place_values() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'>
                        <mscarries><mn>1</mn><none/><none/></mscarries>
                        <mn>1204.5</mn>
                        <msrow><mo>+</mo><mn>3.125</mn></msrow>
                        <msline/>
                        <mn>1207.625</mn>
                        </mstack></math>"#;
    test("ja", "ClearSpeak", expr,
        "たし算の筆算; 列 6 の 補助数字 1; 1204.5, プラス, 3.125, イコール; 1207.625; 筆算 終わり")?;
    return Ok(());
}

/// A number after a line whose comma doesn't separate thousands ("24,68" is 24,680 without its 0) is part of a bigger number,
/// so it is read by its blocks. This doesn't depend upon how its row is written: a bare number, an msrow, or in an msgroup.
#[test]
fn block_separated_partial_after_line() -> Result<()> {
    let speech = "数の並び 1234, イコール; 24 68; 数の並び 終わり";
    test("ja", "ClearSpeak", "<math><mstack><mn>1,234</mn><msline/><mn>24,68</mn></mstack></math>", speech)?;
    test("ja", "ClearSpeak", "<math><mstack><mn>1,234</mn><msline/><msrow><mn>24,68</mn></msrow></mstack></math>", speech)?;
    test("ja", "ClearSpeak", "<math><mstack><mn>1,234</mn><msline/><msgroup><mn>24,68</mn></msgroup></mstack></math>", speech)?;
    // thousands are read as one number
    test("ja", "ClearSpeak", "<math><mstack><mn>1,234</mn><msline/><mn>2,468</mn></mstack></math>",
        "数の並び 1234, イコール; 2468; 数の並び 終わり")?;
    return Ok(());
}
