//! Elementary math (mstack and mlongdiv) speech and navigation in Japanese.
//!
//! The expected speech comes from the translations in ja/definitions.yaml and ja/SharedRules/elem-math.yaml,
//! most of which are marked as needing to be checked (!t and t:). When they are checked, these tests need to be too.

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

/// An addition problem: the operator is said before the row it is in, and the line is said as 'equals'.
#[test]
fn addition() -> Result<()> {
    test("ja", "ClearSpeak", ADDITION,
         // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
         "たし算の筆算; 424, プラス, 33, イコール; 457; 筆算 終わり")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("ja", "ClearSpeak", SUBTRACTION,
         // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
         "ひき算の筆算; 消して 繰り上がり 2 百の位 に, 消して 繰り上がり 12 十の位 に; 2327, マイナス, 1156, イコール; 1171; 筆算 終わり")?;
    return Ok(());
}

/// A crossout with no carry in its column, and a carry that is underlined.
#[test]
fn subtraction_crossout_without_carry() -> Result<()> {
    test("ja", "ClearSpeak", r#"<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
         "ひき算の筆算; 消し線 十の位 に, 繰り上がり 10 一の位 に, 52, マイナス, 7, イコール; 45; 筆算 終わり")?;
    return Ok(());
}

/// A line over the last digit of a number marks a repeating decimal.
#[test]
fn repeating_decimal() -> Result<()> {
    test("ja", "ClearSpeak", r#"<math><mstack stackalign='right'><msline length='1'/><mn>0.3333</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
         "循環小数, 0 点 3 3 3, 循環節, 3")?;
    return Ok(());
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("ja", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
         "わり算の筆算 1306 わる 3 イコール 435, わり算の筆算 終わり")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("ja", "ClearSpeak", LONG_DIVISION,
         // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
         "1305, わる 3, イコール, 435; 計算の手順; 3 かける, 4 百の位 に イコール 12 百の位 に; 1305 一の位 に, ひく, 12 百の位 に イコール 1 百の位 に; 次の手順: 3 かける, 3 十の位 に イコール 9 十の位 に; 10 十の位 に, ひく, 9 十の位 に イコール 1 十の位 に; 次の手順: 3 かける, 5 一の位 に イコール 15; 15 一の位 に, ひく, 15 一の位 に イコール 0 一の位 に, わり算の筆算 終わり")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("ja", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
         "数の並び 123, 線を左にずらす 2 桁, 45; 数の並び 終わり")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("ja", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
         "数の並び 1234567, 線を左にずらす 5 桁, 45; 数の並び 終わり")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("ja", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "ズーム イン; ぎょう 1, 424",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "ズーム イン; 百の位 の 4",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "右に移動; 十の位 の 2",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "下に移動; ぎょう 2; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "下に移動; ぎょう 3; イコール",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "下に移動; ぎょう 4; 十の位 の 5",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "上に移動; ぎょう 3; イコール",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("ja", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "ズーム イン; ぎょう 1, 消して 繰り上がり 2 百の位 に, 消して 繰り上がり 12 十の位 に",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "ズーム イン; 百の位 の 消して 繰り上がり 2",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "右に移動; 消して 繰り上がり 12 十の位 に",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "右に移動; 一の位 は 消し線も繰り上がりもなし",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "下に移動; ぎょう 2; 一の位; 7",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "左に移動; 十の位 の 消された 2",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("ja", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "ズーム イン; 商, 435",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "右 に 移動; わる数; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "右 に 移動; わられる数; 1305",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "左に移動; わる数; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "右に移動; わられる数; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "上に移動; 商; 千の位 は 空白",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "下に移動; わられる数; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Japanese speaker
            "下に移動; ぎょう 2; 1",
        ]);
}
