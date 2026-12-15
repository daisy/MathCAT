//! Elementary math (mstack and mlongdiv) speech and navigation in Norwegian (Bokmål).
//!
//! The expected speech comes from the translations in nb/definitions.yaml and nb/SharedRules/elem-math.yaml,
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
    test("nb", "ClearSpeak", ADDITION,
         // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
         "oppstilt addisjon; 424, pluss, 33, er lik; 457; slutt på oppgaven")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("nb", "ClearSpeak", SUBTRACTION,
         // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
         "oppstilt subtraksjon; overstreking og mente 2 på hundrerplassen, overstreking og mente 12 på tierplassen; 2327, minus, 1156, er lik; 1171; slutt på oppgaven")?;
    return Ok(());
}

/// A crossout with no carry in its column, and a carry that is underlined.
#[test]
fn subtraction_crossout_without_carry() -> Result<()> {
    test("nb", "ClearSpeak", r#"<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
         "oppstilt subtraksjon; overstreking på tierplassen, mente 10 på enerplassen, 52, minus, 7, er lik; 45; slutt på oppgaven")?;
    return Ok(());
}

/// A line over the last digit of a number marks a repeating decimal.
#[test]
fn repeating_decimal() -> Result<()> {
    test("nb", "ClearSpeak", r#"<math><mstack decimalcharacter=',' stackalign='right'><msline length='1'/><mn>0,3333</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
         "det periodiske desimaltallet, 0 komma 3 3 3, med perioden, 3")?;
    return Ok(());
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("nb", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
         "oppstilt divisjon 1306 delt på 3 er lik 435, slutt på oppstilt divisjon")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("nb", "ClearSpeak", LONG_DIVISION,
         // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
         "1305, delt på 3, er lik, 435; slik regnes det ut; 3 ganger, 4 på hundrerplassen er lik 12 på hundrerplassen; 1305 på enerplassen, minus, 12 på hundrerplassen er lik 1 på hundrerplassen; neste steg: 3 ganger, 3 på tierplassen er lik 9 på tierplassen; 10 på tierplassen, minus, 9 på tierplassen er lik 1 på tierplassen; neste steg: 3 ganger, 5 på enerplassen er lik 15; 15 på enerplassen, minus, 15 på enerplassen er lik 0 på enerplassen, slutt på oppstilt divisjon")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("nb", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
         "rader med tall 123, linje forskjøvet mot venstre med 2 sifre, 45; slutt på tallene")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("nb", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
         "rader med tall 1234567, linje forskjøvet mot venstre med 5 sifre, 45; slutt på tallene")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("nb", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "zoom inn; rad 1, 424",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "zoom inn; 4 på hundrerplassen",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "gå høyre; 2 på tierplassen",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "gå ned; rad 2; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "gå ned; rad 3; er lik",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "gå ned; rad 4; 5 på tierplassen",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "gå opp; rad 3; er lik",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("nb", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "zoom inn; rad 1, overstreking og mente 2 på hundrerplassen, overstreking og mente 12 på tierplassen",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "zoom inn; utstryking og 2 i mente på hundrerplassen",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "gå høyre; overstreking og mente 12 på tierplassen",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "gå høyre; ingen utstryking eller tall i mente på enerplassen",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "gå ned; rad 2; enerplassen; 7",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "gå venstre; utstrøket 2 på tierplassen",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("nb", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "zoom inn; kvotient, 435",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "gå høyre; divisor; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "gå høyre; dividend; 1305",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "gå venstre; divisor; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "gå høyre; dividend; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "gå opp; kvotient; ingenting på tusenerplassen",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "gå ned; dividend; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Norwegian (Bokmål) speaker
            "gå ned; rad 2; 1",
        ]);
}
