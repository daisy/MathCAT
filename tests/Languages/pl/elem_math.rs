//! Elementary math (mstack and mlongdiv) speech and navigation in Polish.
//!
//! The expected speech comes from the translations in pl/definitions.yaml and pl/SharedRules/elem-math.yaml,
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
    test("pl", "ClearSpeak", ADDITION,
         // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
         "dodawanie pisemne; 424, plus, 33, równa się; 457; koniec działania")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("pl", "ClearSpeak", SUBTRACTION,
         // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
         "odejmowanie pisemne; skreślenie i przeniesienie 2 w rzędzie setek, skreślenie i przeniesienie 12 w rzędzie dziesiątek; 2327, minus, 1156, równa się; 1171; koniec działania")?;
    return Ok(());
}

/// A crossout with no carry in its column, and a carry that is underlined.
#[test]
fn subtraction_crossout_without_carry() -> Result<()> {
    test("pl", "ClearSpeak", r#"<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
         "odejmowanie pisemne; skreślenie w rzędzie dziesiątek, przeniesienie 10 w rzędzie jedności, 52, minus, 7, równa się; 45; koniec działania")?;
    return Ok(());
}

/// A line over the last digit of a number marks a repeating decimal.
#[test]
fn repeating_decimal() -> Result<()> {
    test("pl", "ClearSpeak", r#"<math><mstack decimalcharacter=',' stackalign='right'><msline length='1'/><mn>0,3333</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
         "ułamek dziesiętny okresowy, 0 przecinek 3 3 3, z okresem, 3")?;
    return Ok(());
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("pl", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
         "dzielenie pisemne 1306 podzielić przez 3 równa się 435, koniec dzielenia pisemnego")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("pl", "ClearSpeak", LONG_DIVISION,
         // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
         "1305, podzielić przez 3, równa się, 435; oto kolejne kroki; 3 razy, 4 w rzędzie setek równa się 12 w rzędzie setek; 1305 w rzędzie jedności, minus, 12 w rzędzie setek równa się 1 w rzędzie setek; następny krok: 3 razy, 3 w rzędzie dziesiątek równa się 9 w rzędzie dziesiątek; 10 w rzędzie dziesiątek, minus, 9 w rzędzie dziesiątek równa się 1 w rzędzie dziesiątek; następny krok: 3 razy, 5 w rzędzie jedności równa się 15; 15 w rzędzie jedności, minus, 15 w rzędzie jedności równa się 0 w rzędzie jedności, koniec dzielenia pisemnego")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("pl", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
         "wiersze liczb 123, kreska przesunięta w lewo o 2 cyfry, 45; koniec liczb")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("pl", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
         "wiersze liczb 1234567, kreska przesunięta w lewo o 5 cyfr, 45; koniec liczb")?;
    return Ok(());
}

/// A line shifted by one digit uses the "one" form of the word for digit ("LineShiftedLeft:one").
#[test]
fn line_shifted_1() -> Result<()> {
    test("pl", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='1'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
         "wiersze liczb 123, kreska przesunięta w lewo o 1 cyfrę, 45; koniec liczb")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("pl", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przybliż; wiersz 1, 424",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przybliż; 4 w rzędzie setek",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przejdź w prawo; 2 w rzędzie dziesiątek",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przejdź w dół; wiersz 2; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przejdź w dół; wiersz 3; równa się",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przejdź w dół; wiersz 4; 5 w rzędzie dziesiątek",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przejdź w górę; wiersz 3; równa się",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("pl", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przybliż; wiersz 1, skreślenie i przeniesienie 2 w rzędzie setek, skreślenie i przeniesienie 12 w rzędzie dziesiątek",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przybliż; skreślenie i przeniesienie 2 w rzędzie setek",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przejdź w prawo; skreślenie i przeniesienie 12 w rzędzie dziesiątek",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przejdź w prawo; bez skreślenia ani przeniesienia w rzędzie jedności",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przejdź w dół; wiersz 2; rząd jedności; 7",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przejdź w lewo; skreślona cyfra 2 w rzędzie dziesiątek",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("pl", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przybliż; iloraz, 435",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przejdź w prawo; dzielnik; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przejdź w prawo; dzielna; 1305",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przejdź w lewo; dzielnik; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przejdź w prawo; dzielna; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przejdź w górę; iloraz; nic w rzędzie tysięcy",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przejdź w dół; dzielna; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Polish speaker
            "przejdź w dół; wiersz 2; 1",
        ]);
}

#[test]
fn decimal_column_navigation() -> Result<()> {
    // Announce the decimal point in its own column, not as ordinary punctuation.
    let expr = r#"<math><mstack decimalcharacter=","><mn>1,23</mn><mn>5</mn><msline/><mn>1,23</mn></mstack></math>"#;
    return assert_nav_sequence("pl", expr, &["ZoomIn", "ZoomIn", "MoveCellNext"], &[
        "przybliż; wiersz 1, 1,23",
        "przybliż; 1 w rzędzie jedności",
        "przejdź w prawo; przecinek dziesiętny",
    ]);
}

#[test]
fn decimal_point_navigation() -> Result<()> {
    let expr = r#"<math><mstack decimalcharacter="."><msrow position="0"><mn>1.23</mn></msrow><mn>5</mn><msline/><mn>1.23</mn></mstack></math>"#;
    return assert_nav_sequence("pl", expr, &["ZoomIn", "ZoomIn", "MoveCellNext"], &[
        "przybliż; wiersz 1, 1,23",
        "przybliż; 1 w rzędzie jedności",
        "przejdź w prawo; kropka dziesiętna",
    ]);
}

#[test]
fn shifted_decimal_navigation() -> Result<()> {
    for (sep, speech) in [(",", "przejdź w prawo; przecinek dziesiętny"), (".", "przejdź w prawo; kropka dziesiętna")] {
        let expr = format!(r#"<math><mstack decimalcharacter="{sep}"><msrow position="1"><mn>1{sep}23</mn></msrow><mn>5</mn><msline/><mn>1{sep}23</mn></mstack></math>"#);
        assert_nav_sequence("pl", &expr, &["ZoomIn", "ZoomIn", "MoveCellNext"], &[
            "przybliż; wiersz 1, 1,23 w rzędzie części dziesiątych",
            "przybliż; 1 w rzędzie dziesiątek",
            speech,
        ])?;
    }
    return Ok(());
}
