//! Elementary math (mstack and mlongdiv) speech and navigation in French.
//!
//! The expected speech comes from the translations in fr/definitions.yaml and fr/SharedRules/elem-math.yaml,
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
    test("fr", "ClearSpeak", ADDITION,
         // NOT VERIFIED: the expected speech below has not been checked by a French speaker
         "addition posée; 424, plus, 33, égale; 457; fin de l'opération")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("fr", "ClearSpeak", SUBTRACTION,
         // NOT VERIFIED: the expected speech below has not been checked by a French speaker
         "soustraction posée; barré et retenue 2 dans la colonne des centaines, barré et retenue 12 dans la colonne des dizaines; 2327, moins, 1156, égale; 1171; fin de l'opération")?;
    return Ok(());
}

/// A crossout with no carry in its column, and a carry that is underlined.
#[test]
fn subtraction_crossout_without_carry() -> Result<()> {
    test("fr", "ClearSpeak", r#"<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a French speaker
         "soustraction posée; barré dans la colonne des dizaines, retenue 10 dans la colonne des unités, 52, moins, 7, égale; 45; fin de l'opération")?;
    return Ok(());
}

/// A line over the last digit of a number marks a repeating decimal.
#[test]
fn repeating_decimal() -> Result<()> {
    test("fr", "ClearSpeak", r#"<math><mstack decimalcharacter=',' stackalign='right'><msline length='1'/><mn>0,3333</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a French speaker
         "le nombre décimal périodique, 0 virgule 3 3 3, suivi de la période, 3")?;
    return Ok(());
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("fr", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a French speaker
         "division posée 1306 divisé par 3 égale 435, fin de la division posée")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("fr", "ClearSpeak", LONG_DIVISION,
         // NOT VERIFIED: the expected speech below has not been checked by a French speaker
         "1305, divisé par 3, égale, 435; voici les étapes; 3 fois, 4 dans la colonne des centaines égale 12 dans la colonne des centaines; 1305 dans la colonne des unités, moins, 12 dans la colonne des centaines égale 1 dans la colonne des centaines; étape suivante : 3 fois, 3 dans la colonne des dizaines égale 9 dans la colonne des dizaines; 10 dans la colonne des dizaines, moins, 9 dans la colonne des dizaines égale 1 dans la colonne des dizaines; étape suivante : 3 fois, 5 dans la colonne des unités égale 15; 15 dans la colonne des unités, moins, 15 dans la colonne des unités égale 0 dans la colonne des unités, fin de la division posée")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("fr", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a French speaker
         "lignes de nombres 123, ligne décalée vers la gauche de 2 chiffres, 45; fin des nombres")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("fr", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a French speaker
         "lignes de nombres 1234567, ligne décalée vers la gauche de 5 chiffres, 45; fin des nombres")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("fr", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "zoom avant; ligne 1, 424",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "zoom avant; 4 dans la colonne des centaines",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "aller à droite; 2 dans la colonne des dizaines",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "aller en bas; ligne 2; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "aller en bas; ligne 3; égale",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "aller en bas; ligne 4; 5 dans la colonne des dizaines",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "aller en haut; ligne 3; égale",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("fr", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "zoom avant; ligne 1, barré et retenue 2 dans la colonne des centaines, barré et retenue 12 dans la colonne des dizaines",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "zoom avant; barré et retenue 2 dans la colonne des centaines",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "aller à droite; barré et retenue 12 dans la colonne des dizaines",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "aller à droite; ni barré ni retenue dans la colonne des unités",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "aller en bas; ligne 2; colonne des unités; 7",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "aller à gauche; 2 barré dans la colonne des dizaines",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("fr", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "zoom avant; quotient, 435",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "aller à droite; diviseur; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "aller à droite; dividende; 1305",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "aller à gauche; diviseur; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "aller à droite; dividende; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "aller en haut; quotient; rien dans la colonne des unités de mille",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "aller en bas; dividende; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a French speaker
            "aller en bas; ligne 2; 1",
        ]);
}
