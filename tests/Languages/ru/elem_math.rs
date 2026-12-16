//! Elementary math (mstack and mlongdiv) speech and navigation in Russian.
//!
//! The expected speech comes from the translations in ru/definitions.yaml and ru/SharedRules/elem-math.yaml,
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
    test("ru", "ClearSpeak", ADDITION,
         // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
         "пример на сложение; 424, плюс, 33, равно; 457; конец примера")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("ru", "ClearSpeak", SUBTRACTION,
         // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
         "пример на вычитание; зачёркивание и перенос 2 в разряде сотен, зачёркивание и перенос 12 в разряде десятков; 2327, минус, 1156, равно; 1171; конец примера")?;
    return Ok(());
}

/// A crossout with no carry in its column, and a carry that is underlined.
#[test]
fn subtraction_crossout_without_carry() -> Result<()> {
    test("ru", "ClearSpeak", r#"<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
         "пример на вычитание; зачёркивание в разряде десятков, перенос 10 в разряде единиц, 52, минус, 7, равно; 45; конец примера")?;
    return Ok(());
}

/// A line over the last digit of a number marks a repeating decimal.
#[test]
fn repeating_decimal() -> Result<()> {
    test("ru", "ClearSpeak", r#"<math><mstack stackalign='right'><msline length='1'/><mn>0.3333</mn></mstack></math>"#,
         "0.333 и 3 в периоде")?;
    return Ok(());
}

#[test]
fn repeating_decimal_leading_zero_period() -> Result<()> {
    // Joining grid cells must retain a period's leading zero and the complete decimal prefix.
    let expr = "<math><mstack><msline length='2'/><mn>0.5803</mn></mstack></math>";
    test("ru", "ClearSpeak", expr, "0.58 и 0 3 в периоде")?;
    return test("ru", "SimpleSpeak", expr, "0.58, 0 3 в периоде");
}

#[test]
fn repeating_decimal_line_below_digits() -> Result<()> {
    // A line after the digit row uses the same prefix/period split as a line before it.
    return test("ru", "ClearSpeak",
        "<math><mstack><mn>0.5845</mn><msline length='2'/></mstack></math>",
        "0.58 и 45 в периоде");
}

#[test]
fn repeating_decimal_dots() -> Result<()> {
    // Dots marking the repeating cells must preserve a multi-digit period as one number.
    return test("ru", "ClearSpeak",
        "<math><mstack><msrow><mo>.</mo><mo>.</mo></msrow><mn>0.5845</mn></mstack></math>",
        "0.58 и 45 в периоде");
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("ru", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
         "пример на деление столбиком 1306 разделить на 3 равно 435, конец деления столбиком")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("ru", "ClearSpeak", LONG_DIVISION,
         // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
         "1305, разделить на 3, равно, 435; решение; 3 умножить на, 4 в разряде сотен равно 12 в разряде сотен; 1305 в разряде единиц, минус, 12 в разряде сотен равно 1 в разряде сотен; следующий шаг: 3 умножить на, 3 в разряде десятков равно 9 в разряде десятков; 10 в разряде десятков, минус, 9 в разряде десятков равно 1 в разряде десятков; следующий шаг: 3 умножить на, 5 в разряде единиц равно 15; 15 в разряде единиц, минус, 15 в разряде единиц равно 0 в разряде единиц, конец деления столбиком")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("ru", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
         "строки чисел 123, черта сдвинута влево на 2 цифры, 45; конец чисел")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("ru", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
         "строки чисел 1234567, черта сдвинута влево на 5 цифр, 45; конец чисел")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("ru", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "переход внутрь; строка 1, 424",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "переход внутрь; 4 в разряде сотен",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "перемещение вправо; 2 в разряде десятков",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "перемещение вниз; строка 2; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "перемещение вниз; строка 3; равно",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "перемещение вниз; строка 4; 5 в разряде десятков",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "перемещение вверх; строка 3; равно",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("ru", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "переход внутрь; строка 1, зачёркивание и перенос 2 в разряде сотен, зачёркивание и перенос 12 в разряде десятков",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "переход внутрь; зачёркивание и перенос 2 в разряде сотен",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "перемещение вправо; зачёркивание и перенос 12 в разряде десятков",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "перемещение вправо; нет зачёркивания или переноса в разряде единиц",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "перемещение вниз; строка 2; разряд единиц; 7",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "перемещение влево; зачёркнутая цифра 2 в разряде десятков",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("ru", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "переход внутрь; частное, 435",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "перемещение вправо; делитель; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "перемещение вправо; делимое; 1305",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "перемещение влево; делитель; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "перемещение вправо; делимое; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "перемещение вверх; частное; пусто в разряде тысяч",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "перемещение вниз; делимое; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Russian speaker
            "перемещение вниз; строка 2; 1",
        ]);
}
