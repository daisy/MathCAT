//! Elementary math (mstack and mlongdiv) speech and navigation in Chinese (Simplified).
//!
//! The expected speech comes from the translations in zh/cn/definitions.yaml and zh/cn/SharedRules/elem-math.yaml,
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
    test("zh-cn", "ClearSpeak", ADDITION,
         // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
         "加法竖式; 424, 加, 33, 等于; 457; 竖式结束")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("zh-cn", "ClearSpeak", SUBTRACTION,
         // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
         "减法竖式; 百位上划去并进位 2, 十位上划去并进位 12; 2327, 减, 1156, 等于; 1171; 竖式结束")?;
    return Ok(());
}

/// A crossout with no carry in its column, and a carry that is underlined.
#[test]
fn subtraction_crossout_without_carry() -> Result<()> {
    test("zh-cn", "ClearSpeak", r#"<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
         "减法竖式; 十位上划去, 个位上进位 10, 52, 减, 7, 等于; 45; 竖式结束")?;
    return Ok(());
}

/// A line over the last digit of a number marks a repeating decimal.
#[test]
fn repeating_decimal() -> Result<()> {
    test("zh-cn", "ClearSpeak", r#"<math><mstack stackalign='right'><msline length='1'/><mn>0.3333</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
         "循环小数, 0 点 3 3 3, 循环节是, 3")?;
    return Ok(());
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("zh-cn", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
         "除法竖式 1306 除以 3 等于 435, 除法竖式结束")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("zh-cn", "ClearSpeak", LONG_DIVISION,
         // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
         "1305, 除以 3, 等于, 435; 计算步骤; 3 乘以, 百位上的 4 等于 百位上的 12; 个位上的 1305, 减, 百位上的 12 等于 百位上的 1; 下一步: 3 乘以, 十位上的 3 等于 十位上的 9; 十位上的 10, 减, 十位上的 9 等于 十位上的 1; 下一步: 3 乘以, 个位上的 5 等于 15; 个位上的 15, 减, 个位上的 15 等于 个位上的 0, 除法竖式结束")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("zh-cn", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
         "数字行 123, 横线向左移 2 位, 45; 数字行结束")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("zh-cn", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
         "数字行 1234567, 横线向左移 5 位, 45; 数字行结束")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("zh-cn", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "进入下一层; 第 1 行, 424",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "进入下一层; 百位上的 4",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "移到后一项; 十位上的 2",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "移到下一行; 第 2 行; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "移到下一行; 第 3 行; 等于",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "移到下一行; 第 4 行; 十位上的 5",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "移到上一行; 第 3 行; 等于",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("zh-cn", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "进入下一层; 第 1 行, 百位上划去并进位 2, 十位上划去并进位 12",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "进入下一层; 百位上划去并进位 2",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "移到后一项; 十位上划去并进位 12",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "移到后一项; 个位上没有划去也没有进位",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "移到下一行; 第 2 行; 个位; 7",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "移到前一项; 十位上划去的 2",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("zh-cn", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "进入下一层; 商, 435",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "移到 后一项; 除数; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "移到 后一项; 被除数; 1305",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "移到前一项; 除数; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "移到后一项; 被除数; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "移到上一行; 商; 千位上为空",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "移到下一行; 被除数; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Chinese (Simplified) speaker
            "移到下一行; 第 2 行; 1",
        ]);
}
