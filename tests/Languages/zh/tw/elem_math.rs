//! Elementary math (mstack and mlongdiv) speech and navigation in Chinese (Traditional).
//!
//! The expected speech comes from the translations in zh/tw/definitions.yaml and zh/tw/SharedRules/elem-math.yaml,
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
    test("zh-tw", "ClearSpeak", ADDITION,
         // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
         "加法直式; 424, 加, 33, 等於; 457; 直式結束")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("zh-tw", "ClearSpeak", SUBTRACTION,
         // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
         "減法直式; 劃掉並進位 2 在百位, 劃掉並進位 12 在十位; 2327, 減, 1156, 等於; 1171; 直式結束")?;
    return Ok(());
}

/// A crossout with no carry in its column, and a carry that is underlined.
#[test]
fn subtraction_crossout_without_carry() -> Result<()> {
    test("zh-tw", "ClearSpeak", r#"<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
         "減法直式; 劃掉 在十位, 進位 10 在個位, 52, 減, 7, 等於; 45; 直式結束")?;
    return Ok(());
}

/// A line over the last digit of a number marks a repeating decimal.
#[test]
fn repeating_decimal() -> Result<()> {
    test("zh-tw", "ClearSpeak", r#"<math><mstack stackalign='right'><msline length='1'/><mn>0.3333</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
         "循環小數, 0 點 3 3 3, 循環節是, 3")?;
    return Ok(());
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("zh-tw", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
         "除法直式 1306 除以 3 等於 435, 除法直式結束")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("zh-tw", "ClearSpeak", LONG_DIVISION,
         // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
         "1305, 除以 3, 等於, 435; 計算步驟; 3 乘以, 4 在百位 等於 12 在百位; 1305 在個位, 減, 12 在百位 等於 1 在百位; 下一步: 3 乘以, 3 在十位 等於 9 在十位; 10 在十位, 減, 9 在十位 等於 1 在十位; 下一步: 3 乘以, 5 在個位 等於 15; 15 在個位, 減, 15 在個位 等於 0 在個位, 除法直式結束")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("zh-tw", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
         "數字列 123, 橫線向左移 2 位, 45; 數字列結束")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("zh-tw", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
         "數字列 1234567, 橫線向左移 5 位, 45; 數字列結束")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("zh-tw", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "放大; 列 1, 424",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "放大; 百位的 4",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "移到下一項; 十位的 2",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "往下一格; 列 2; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "往下一格; 列 3; 等於",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "往下一格; 列 4; 十位的 5",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "往上一格; 列 3; 等於",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("zh-tw", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "放大; 列 1, 劃掉並進位 2 在百位, 劃掉並進位 12 在十位",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "放大; 百位劃掉並進位 2",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "移到下一項; 劃掉並進位 12 在十位",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "移到下一項; 個位沒有劃掉也沒有進位",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "往下一格; 列 2; 個位; 7",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "移到上一項; 十位劃掉的 2",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("zh-tw", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "放大; 商, 435",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "移到 下一項; 除數; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "移到 下一項; 被除數; 1305",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "移到上一項; 除數; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "移到下一項; 被除數; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "往上一格; 商; 千位是空的",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "往下一格; 被除數; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Traditional) speaker
            "往下一格; 列 2; 1",
        ]);
}
