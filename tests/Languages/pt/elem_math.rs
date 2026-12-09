//! Elementary math (mstack and mlongdiv) speech and navigation in Portuguese.
//!
//! The expected speech comes from the translations in pt/definitions.yaml and pt/SharedRules/elem-math.yaml,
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
    test("pt", "ClearSpeak", ADDITION,
         // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
         "conta de adição; 424, mais, 33, igual a; 457; fim da conta")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("pt", "ClearSpeak", SUBTRACTION,
         // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
         "conta de subtração; nenhum nenhum nenhum riscado e transporte 2 na coluna das centenas, riscado e transporte 12 na coluna das dezenas; 2327, menos, 1156, igual a; 1171; fim da conta")?;
    return Ok(());
}

/// A crossout with no carry in its column, and a carry that is underlined.
#[test]
fn subtraction_crossout_without_carry() -> Result<()> {
    test("pt", "ClearSpeak", r#"<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
         "conta de subtração; riscado na coluna das dezenas, transporte 10 na coluna das unidades, 52, menos, 7, igual a; 45; fim da conta")?;
    return Ok(());
}

/// A line over the last digit of a number marks a repeating decimal.
#[test]
fn repeating_decimal() -> Result<()> {
    test("pt", "ClearSpeak", r#"<math><mstack decimalcharacter=',' stackalign='right'><msline length='1'/><mn>0,3333</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
         "a dízima periódica, 0 vírgula 3 3 3, seguida do período, 3")?;
    return Ok(());
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("pt", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
         "conta de divisão 1306 dividido por 3 igual a 435, fim da conta de divisão")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("pt", "ClearSpeak", LONG_DIVISION,
         // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
         "1305, dividido por 3, igual a, 435; estes são os passos; 3 vezes, 4 na coluna das centenas igual a 12 na coluna das centenas; 1305 na coluna das unidades, menos, 12 na coluna das centenas igual a 1 na coluna das centenas; próximo passo: 3 vezes, 3 na coluna das dezenas igual a 9 na coluna das dezenas; 10 na coluna das dezenas, menos, 9 na coluna das dezenas igual a 1 na coluna das dezenas; próximo passo: 3 vezes, 5 na coluna das unidades igual a 15; 15 na coluna das unidades, menos, 15 na coluna das unidades igual a 0 na coluna das unidades, fim da conta de divisão")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("pt", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
         "linhas de números 123, linha deslocada para a esquerda 2 algarismos, 45; fim dos números")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("pt", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
         "linhas de números 1234567, linha deslocada para a esquerda 5 algarismos, 45; fim dos números")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("pt", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "aproximado; linha 1, 424",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "aproximado; 4 na coluna das centenas",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "mover para a direita; 2 na coluna das dezenas",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "descer; linha 2; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "descer; linha 3; igual a",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "descer; linha 4; 5 na coluna das dezenas",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "mover para cima; linha 3; igual a",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("pt", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "aproximado; linha 1, nenhum nenhum nenhum riscado e transporte 2 na coluna das centenas, riscado e transporte 12 na coluna das dezenas",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "aproximado; riscado e transporte 2 na coluna das centenas",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "mover para a direita; riscado e transporte 12 na coluna das dezenas",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "mover para a direita; nem riscado nem transporte na coluna das unidades",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "descer; linha 2; coluna das unidades; 7",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "mover para a esquerda; 2 riscado na coluna das dezenas",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("pt", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "aproximado; quociente, 435",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "mover direita; divisor; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "mover direita; dividendo; 1305",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "mover para a esquerda; divisor; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "mover para a direita; dividendo; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "mover para cima; quociente; nada na coluna das unidades de milhar",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "descer; dividendo; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Portuguese speaker
            "descer; linha 2; 1",
        ]);
}
