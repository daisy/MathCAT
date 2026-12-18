//! Elementary math (mstack and mlongdiv) speech and navigation in Swedish.
//!
//! The expected speech comes from the translations in sv/definitions.yaml and sv/SharedRules/elem-math.yaml,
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
    test("sv", "ClearSpeak", ADDITION,
         // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
         "uppställd addition; 424, plus, 33, är lika med; 457; slut på uppgiften")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("sv", "ClearSpeak", SUBTRACTION,
         // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
         "uppställd subtraktion; överstrykning och minnessiffra 2 på hundratalsplatsen, överstrykning och minnessiffra 12 på tiotalsplatsen; 2327, minus, 1156, är lika med; 1171; slut på uppgiften")?;
    return Ok(());
}

/// A crossout with no carry in its column, and a carry that is underlined.
#[test]
fn subtraction_crossout_without_carry() -> Result<()> {
    test("sv", "ClearSpeak", r#"<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
         "uppställd subtraktion; överstrykning på tiotalsplatsen, minnessiffra 10 på entalsplatsen, 52, minus, 7, är lika med; 45; slut på uppgiften")?;
    return Ok(());
}

/// A line over the last digit of a number marks a repeating decimal.
#[test]
fn repeating_decimal() -> Result<()> {
    test("sv", "ClearSpeak", r#"<math><mstack decimalcharacter=',' stackalign='right'><msline length='1'/><mn>0,3333</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
         "det periodiska decimaltalet, 0 komma 3 3 3, med perioden, 3")?;
    return Ok(());
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("sv", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
         "uppställd division 1306 delat med 3 är lika med 435, slut på uppställd division")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("sv", "ClearSpeak", LONG_DIVISION,
         // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
         "1305, delat med 3, är lika med, 435; så här räknas det ut; 3 gånger, 4 på hundratalsplatsen är lika med 12 på hundratalsplatsen; 1305 på entalsplatsen, minus, 12 på hundratalsplatsen är lika med 1 på hundratalsplatsen; nästa steg: 3 gånger, 3 på tiotalsplatsen är lika med 9 på tiotalsplatsen; 10 på tiotalsplatsen, minus, 9 på tiotalsplatsen är lika med 1 på tiotalsplatsen; nästa steg: 3 gånger, 5 på entalsplatsen är lika med 15; 15 på entalsplatsen, minus, 15 på entalsplatsen är lika med 0 på entalsplatsen, slut på uppställd division")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("sv", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
         "rader med tal 123, linje förskjuten åt vänster med 2 siffror, 45; slut på talen")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("sv", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
         "rader med tal 1234567, linje förskjuten åt vänster med 5 siffror, 45; slut på talen")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("sv", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "zooma in; rad 1, 424",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "zooma in; 4 på hundratalsplatsen",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "gå höger; 2 på tiotalsplatsen",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "gå ned; rad 2; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "gå ned; rad 3; är lika med",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "gå ned; rad 4; 5 på tiotalsplatsen",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "gå upp; rad 3; är lika med",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("sv", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "zooma in; rad 1, överstrykning och minnessiffra 2 på hundratalsplatsen, överstrykning och minnessiffra 12 på tiotalsplatsen",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "zooma in; överstrykning och minnessiffra 2 på hundratalsplatsen",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "gå höger; överstrykning och minnessiffra 12 på tiotalsplatsen",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "gå höger; ingen överstrykning eller minnessiffra på entalsplatsen",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "gå ned; rad 2; entalsplatsen; 7",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "gå vänster; överstruken 2 på tiotalsplatsen",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("sv", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "zooma in; kvot, 435",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "gå höger; nämnare; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "gå höger; täljare; 1305",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "gå vänster; nämnare; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "gå höger; täljare; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "gå upp; kvot; ingenting på tusentalsplatsen",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "gå ned; täljare; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Swedish speaker
            "gå ned; rad 2; 1",
        ]);
}
