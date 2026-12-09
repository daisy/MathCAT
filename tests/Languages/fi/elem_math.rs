//! Elementary math (mstack and mlongdiv) speech and navigation in Finnish.
//!
//! The expected speech comes from the translations in fi/definitions.yaml and fi/SharedRules/elem-math.yaml,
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
    test("fi", "ClearSpeak", ADDITION,
         // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
         "allekkainlasku, yhteenlasku; 424, plus, 33, on yhtä suuri kuin; 457; laskun loppu")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("fi", "ClearSpeak", SUBTRACTION,
         // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
         "allekkainlasku, vähennyslasku; yliviivaus ja muistinumero 2 satojen sarakkeessa, yliviivaus ja muistinumero 12 kymmenten sarakkeessa; 2327, miinus, 1156, on yhtä suuri kuin; 1171; laskun loppu")?;
    return Ok(());
}

/// A crossout with no carry in its column, and a carry that is underlined.
#[test]
fn subtraction_crossout_without_carry() -> Result<()> {
    test("fi", "ClearSpeak", r#"<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
         "allekkainlasku, vähennyslasku; yliviivaus kymmenten sarakkeessa, muistinumero 10 ykkösten sarakkeessa, 52, miinus, 7, on yhtä suuri kuin; 45; laskun loppu")?;
    return Ok(());
}

/// A line over the last digit of a number marks a repeating decimal.
#[test]
fn repeating_decimal() -> Result<()> {
    test("fi", "ClearSpeak", r#"<math><mstack decimalcharacter=',' stackalign='right'><msline length='1'/><mn>0,3333</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
         "jaksollinen desimaaliluku, 0 pilkku 3 3 3, jakso, 3")?;
    return Ok(());
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("fi", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
         "jakokulma 1306 jaettuna 3 on yhtä suuri kuin 435, jakokulman loppu")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("fi", "ClearSpeak", LONG_DIVISION,
         // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
         "1305, jaettuna 3, on yhtä suuri kuin, 435; laskun vaiheet; 3 kertaa, 4 satojen sarakkeessa on yhtä suuri kuin 12 satojen sarakkeessa; 1305 ykkösten sarakkeessa, miinus, 12 satojen sarakkeessa on yhtä suuri kuin 1 satojen sarakkeessa; seuraava vaihe: 3 kertaa, 3 kymmenten sarakkeessa on yhtä suuri kuin 9 kymmenten sarakkeessa; 10 kymmenten sarakkeessa, miinus, 9 kymmenten sarakkeessa on yhtä suuri kuin 1 kymmenten sarakkeessa; seuraava vaihe: 3 kertaa, 5 ykkösten sarakkeessa on yhtä suuri kuin 15; 15 ykkösten sarakkeessa, miinus, 15 ykkösten sarakkeessa on yhtä suuri kuin 0 ykkösten sarakkeessa, jakokulman loppu")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("fi", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
         "lukurivit 123, viiva siirretty vasemmalle 2 numeroa, 45; lukujen loppu")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("fi", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
         "lukurivit 1234567, viiva siirretty vasemmalle 5 numeroa, 45; lukujen loppu")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("fi", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry sisemmäs; rivi 1, 424",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry sisemmäs; 4 satojen sarakkeessa",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry oikealle; 2 kymmenten sarakkeessa",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry alas; rivi 2; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry alas; rivi 3; on yhtä suuri kuin",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry alas; rivi 4; 5 kymmenten sarakkeessa",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry ylös; rivi 3; on yhtä suuri kuin",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("fi", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry sisemmäs; rivi 1, yliviivaus ja muistinumero 2 satojen sarakkeessa, yliviivaus ja muistinumero 12 kymmenten sarakkeessa",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry sisemmäs; yliviivaus ja muistinumero 2 satojen sarakkeessa",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry oikealle; yliviivaus ja muistinumero 12 kymmenten sarakkeessa",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry oikealle; ei yliviivausta eikä muistinumeroa ykkösten sarakkeessa",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry alas; rivi 2; ykkösten sarake; 7",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry vasemmalle; yliviivattu 2 kymmenten sarakkeessa",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("fi", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry sisemmäs; osamäärä, 435",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry oikealle; jakaja; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry oikealle; jaettava; 1305",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry vasemmalle; jakaja; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry oikealle; jaettava; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry ylös; osamäärä; ei mitään tuhansien sarakkeessa",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry alas; jaettava; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Finnish speaker
            "siirry alas; rivi 2; 1",
        ]);
}
