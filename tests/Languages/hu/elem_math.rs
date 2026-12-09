//! Elementary math (mstack and mlongdiv) speech and navigation in Hungarian.
//!
//! The expected speech comes from the translations in hu/definitions.yaml and hu/SharedRules/elem-math.yaml,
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
    test("hu", "ClearSpeak", ADDITION,
         // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
         "írásbeli összeadás; 424, plusz, 33, egyenlő; 457; feladat vége")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("hu", "ClearSpeak", SUBTRACTION,
         // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
         "írásbeli kivonás; áthúzás és maradék 2 a százasok oszlopában, áthúzás és maradék 12 a tízesek oszlopában; 2327, mínusz, 1156, egyenlő; 1171; feladat vége")?;
    return Ok(());
}

/// A crossout with no carry in its column, and a carry that is underlined.
#[test]
fn subtraction_crossout_without_carry() -> Result<()> {
    test("hu", "ClearSpeak", r#"<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
         "írásbeli kivonás; áthúzás a tízesek oszlopában, maradék 10 az egyesek oszlopában, 52, mínusz, 7, egyenlő; 45; feladat vége")?;
    return Ok(());
}

/// A line over the last digit of a number marks a repeating decimal.
#[test]
fn repeating_decimal() -> Result<()> {
    test("hu", "ClearSpeak", r#"<math><mstack decimalcharacter=',' stackalign='right'><msline length='1'/><mn>0,3333</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
         "a végtelen szakaszos tizedes tört, 0 vessző 3 3 3, ismétlődő szakasza, 3")?;
    return Ok(());
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("hu", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
         "írásbeli osztás 1306 osztva 3 egyenlő 435, írásbeli osztás vége")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("hu", "ClearSpeak", LONG_DIVISION,
         // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
         "1305, osztva 3, egyenlő, 435; a lépések; 3 szorozva, 4 a százasok oszlopában egyenlő 12 a százasok oszlopában; 1305 az egyesek oszlopában, mínusz, 12 a százasok oszlopában egyenlő 1 a százasok oszlopában; következő lépés: 3 szorozva, 3 a tízesek oszlopában egyenlő 9 a tízesek oszlopában; 10 a tízesek oszlopában, mínusz, 9 a tízesek oszlopában egyenlő 1 a tízesek oszlopában; következő lépés: 3 szorozva, 5 az egyesek oszlopában egyenlő 15; 15 az egyesek oszlopában, mínusz, 15 az egyesek oszlopában egyenlő 0 az egyesek oszlopában, írásbeli osztás vége")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("hu", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
         "számsorok 123, vonal balra eltolva 2 számjeggyel, 45; számok vége")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("hu", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
         "számsorok 1234567, vonal balra eltolva 5 számjeggyel, 45; számok vége")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("hu", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "nagyítás; sor 1, 424",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "nagyítás; 4 a százasok oszlopában",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "Jobbra lépés; 2 a tízesek oszlopában",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "mozgás lefelé; sor 2; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "mozgás lefelé; sor 3; egyenlő",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "mozgás lefelé; sor 4; 5 a tízesek oszlopában",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "mozgás felfelé; sor 3; egyenlő",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("hu", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "nagyítás; sor 1, áthúzás és maradék 2 a százasok oszlopában, áthúzás és maradék 12 a tízesek oszlopában",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "nagyítás; áthúzás és maradék 2 a százasok oszlopában",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "Jobbra lépés; áthúzás és maradék 12 a tízesek oszlopában",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "Jobbra lépés; nincs áthúzás és maradék az egyesek oszlopában",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "mozgás lefelé; sor 2; az egyesek oszlopa; 7",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "balra lépés; áthúzott 2 a tízesek oszlopában",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("hu", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "nagyítás; hányados, 435",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "ugrás jobbra; osztó; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "ugrás jobbra; osztandó; 1305",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "balra lépés; osztó; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "Jobbra lépés; osztandó; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "mozgás felfelé; hányados; semmi az ezresek oszlopában",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "mozgás lefelé; osztandó; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Hungarian speaker
            "mozgás lefelé; sor 2; 1",
        ]);
}
