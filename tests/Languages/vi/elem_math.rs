//! Elementary math (mstack and mlongdiv) speech and navigation in Vietnamese.
//!
//! The expected speech comes from the translations in vi/definitions.yaml and vi/SharedRules/elem-math.yaml,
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
    test("vi", "ClearSpeak", ADDITION,
         // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
         "phép cộng đặt tính; 424, cộng, 33, bằng; 457; hết phép tính")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("vi", "ClearSpeak", SUBTRACTION,
         // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
         "phép trừ đặt tính; gạch bỏ và nhớ 2 ở hàng trăm, gạch bỏ và nhớ 12 ở hàng chục; 2327, trừ, 1156, bằng; 1171; hết phép tính")?;
    return Ok(());
}

/// A crossout with no carry in its column, and a carry that is underlined.
#[test]
fn subtraction_crossout_without_carry() -> Result<()> {
    test("vi", "ClearSpeak", r#"<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
         "phép trừ đặt tính; gạch bỏ ở hàng chục, nhớ 10 ở hàng đơn vị, 52, trừ, 7, bằng; 45; hết phép tính")?;
    return Ok(());
}

/// A line over the last digit of a number marks a repeating decimal.
#[test]
fn repeating_decimal() -> Result<()> {
    test("vi", "ClearSpeak", r#"<math><mstack decimalcharacter=',' stackalign='right'><msline length='1'/><mn>0,3333</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
         "số thập phân vô hạn tuần hoàn, 0 phẩy 3 3 3, với chu kỳ, 3")?;
    return Ok(());
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("vi", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
         "phép chia đặt tính 1306 chia cho 3 bằng 435, hết phép chia")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("vi", "ClearSpeak", LONG_DIVISION,
         // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
         "1305, chia cho 3, bằng, 435; các bước tính; 3 nhân, 4 ở hàng trăm bằng 12 ở hàng trăm; 1305 ở hàng đơn vị, trừ, 12 ở hàng trăm bằng 1 ở hàng trăm; bước tiếp theo: 3 nhân, 3 ở hàng chục bằng 9 ở hàng chục; 10 ở hàng chục, trừ, 9 ở hàng chục bằng 1 ở hàng chục; bước tiếp theo: 3 nhân, 5 ở hàng đơn vị bằng 15; 15 ở hàng đơn vị, trừ, 15 ở hàng đơn vị bằng 0 ở hàng đơn vị, hết phép chia")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("vi", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
         "các dòng số 123, gạch ngang dịch sang trái 2 chữ số, 45; hết các số")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("vi", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
         "các dòng số 1234567, gạch ngang dịch sang trái 5 chữ số, 45; hết các số")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("vi", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "mở rộng; dòng 1, 424",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "mở rộng; 4 ở hàng trăm",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "qua phải; 2 ở hàng chục",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "chuyển xuống; dòng 2; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "chuyển xuống; dòng 3; bằng",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "chuyển xuống; dòng 4; 5 ở hàng chục",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "chuyển lên; dòng 3; bằng",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("vi", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "mở rộng; dòng 1, gạch bỏ và nhớ 2 ở hàng trăm, gạch bỏ và nhớ 12 ở hàng chục",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "mở rộng; gạch bỏ và nhớ 2 ở hàng trăm",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "qua phải; gạch bỏ và nhớ 12 ở hàng chục",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "qua phải; không gạch bỏ hay nhớ ở hàng đơn vị",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "chuyển xuống; dòng 2; hàng đơn vị; 7",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "qua trái; 2 bị gạch bỏ ở hàng chục",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("vi", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "mở rộng; thương, 435",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "chuyển qua phải; số chia; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "chuyển qua phải; số bị chia; 1305",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "qua trái; số chia; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "qua phải; số bị chia; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "chuyển lên; thương; không có gì ở hàng nghìn",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "chuyển xuống; số bị chia; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Vietnamese speaker
            "chuyển xuống; dòng 2; 1",
        ]);
}
