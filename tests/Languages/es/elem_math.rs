//! Elementary math (mstack and mlongdiv) speech and navigation in Spanish.
//!
//! The expected speech comes from the translations in es/definitions.yaml and es/SharedRules/elem-math.yaml,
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
    test("es", "ClearSpeak", ADDITION,
         // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
         "problema de suma; 424, más, 33, es igual a; 457; fin del problema")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("es", "ClearSpeak", SUBTRACTION,
         // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
         "problema de resta; tachado y llevada 2 en la columna de las centenas, tachado y llevada 12 en la columna de las decenas; 2327, menos, 1156, es igual a; 1171; fin del problema")?;
    return Ok(());
}

/// A crossout with no carry in its column, and a carry that is underlined.
#[test]
fn subtraction_crossout_without_carry() -> Result<()> {
    test("es", "ClearSpeak", r#"<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
         "problema de resta; tachado en la columna de las decenas, llevada 10 en la columna de las unidades, 52, menos, 7, es igual a; 45; fin del problema")?;
    return Ok(());
}

/// A line over the last digit of a number marks a repeating decimal.
#[test]
fn repeating_decimal() -> Result<()> {
    test("es", "ClearSpeak", r#"<math><mstack stackalign='right'><msline length='1'/><mn>0.3333</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
         "el decimal periódico, 0 punto 3 3 3, seguido del dígito periódico, 3")?;
    return Ok(());
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("es", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
         "problema de división larga 1306 dividido por 3 es igual a 435, fin de la división larga")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("es", "ClearSpeak", LONG_DIVISION,
         // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
         "1305, dividido por 3, es igual a, 435; estos son los pasos; 3 por, 4 en la columna de las centenas es igual a 12 en la columna de las centenas; 1305 en la columna de las unidades, menos, 12 en la columna de las centenas es igual a 1 en la columna de las centenas; siguiente paso: 3 por, 3 en la columna de las decenas es igual a 9 en la columna de las decenas; 10 en la columna de las decenas, menos, 9 en la columna de las decenas es igual a 1 en la columna de las decenas; siguiente paso: 3 por, 5 en la columna de las unidades es igual a 15; 15 en la columna de las unidades, menos, 15 en la columna de las unidades es igual a 0 en la columna de las unidades, fin de la división larga")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("es", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
         "filas de números 123, línea desplazada a la izquierda 2 dígitos, 45; fin de los números")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("es", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
         "filas de números 1234567, línea desplazada a la izquierda 5 dígitos, 45; fin de los números")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("es", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "acercar; fila 1, 424",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "acercar; 4 en la columna de las centenas",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "mover a la derecha; 2 en la columna de las decenas",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "mover abajo; fila 2; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "mover abajo; fila 3; es igual a",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "mover abajo; fila 4; 5 en la columna de las decenas",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "mover arriba; fila 3; es igual a",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("es", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "acercar; fila 1, tachado y llevada 2 en la columna de las centenas, tachado y llevada 12 en la columna de las decenas",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "acercar; tachado y llevada 2 en la columna de las centenas",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "mover a la derecha; tachado y llevada 12 en la columna de las decenas",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "mover a la derecha; sin tachado ni llevada en la columna de las unidades",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "mover abajo; fila 2; columna de las unidades; 7",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "mover a la izquierda; 2 tachado en la columna de las decenas",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("es", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "acercar; cociente, 435",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "mover a la derecha; divisor; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "mover a la derecha; dividendo; 1305",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "mover a la izquierda; divisor; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "mover a la derecha; dividendo; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "mover arriba; cociente; nada en la columna de las unidades de millar",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "mover abajo; dividendo; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Spanish speaker
            "mover abajo; fila 2; 1",
        ]);
}
