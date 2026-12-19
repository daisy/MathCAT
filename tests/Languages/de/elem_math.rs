//! Elementary math (mstack and mlongdiv) speech and navigation in German.
//!
//! The expected speech comes from the translations in de/definitions.yaml and de/SharedRules/elem-math.yaml,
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
    test("de", "ClearSpeak", ADDITION,
         // NOT VERIFIED: the expected speech below has not been checked by a German speaker
         "schriftliche Addition; 424, plus, 33, ist gleich; 457; Ende der Aufgabe")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("de", "ClearSpeak", SUBTRACTION,
         // NOT VERIFIED: the expected speech below has not been checked by a German speaker
         "schriftliche Subtraktion; Durchstreichung und Übertrag 2 an der Hunderterstelle, Durchstreichung und Übertrag 12 an der Zehnerstelle; 2327, minus, 1156, ist gleich; 1171; Ende der Aufgabe")?;
    return Ok(());
}

/// A crossout with no carry in its column, and a carry that is underlined.
#[test]
fn subtraction_crossout_without_carry() -> Result<()> {
    test("de", "ClearSpeak", r#"<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a German speaker
         "schriftliche Subtraktion; Durchstreichung an der Zehnerstelle, Übertrag 10 an der Einerstelle, 52, minus, 7, ist gleich; 45; Ende der Aufgabe")?;
    return Ok(());
}

/// A line over the last digit of a number marks a repeating decimal.
#[test]
fn repeating_decimal() -> Result<()> {
    test("de", "ClearSpeak", r#"<math><mstack decimalcharacter=',' stackalign='right'><msline length='1'/><mn>0,3333</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a German speaker
         "die periodische Dezimalzahl, 0 Komma 3 3 3, gefolgt von der Periode, 3")?;
    return Ok(());
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("de", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a German speaker
         "schriftliche Division 1306 geteilt durch 3 ist gleich 435, Ende der schriftlichen Division")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("de", "ClearSpeak", LONG_DIVISION,
         // NOT VERIFIED: the expected speech below has not been checked by a German speaker
         "1305, geteilt durch 3, ist gleich, 435; so wird gerechnet; 3 mal, 4 an der Hunderterstelle ist gleich 12 an der Hunderterstelle; 1305 an der Einerstelle, minus, 12 an der Hunderterstelle ist gleich 1 an der Hunderterstelle; nächster Schritt: 3 mal, 3 an der Zehnerstelle ist gleich 9 an der Zehnerstelle; 10 an der Zehnerstelle, minus, 9 an der Zehnerstelle ist gleich 1 an der Zehnerstelle; nächster Schritt: 3 mal, 5 an der Einerstelle ist gleich 15; 15 an der Einerstelle, minus, 15 an der Einerstelle ist gleich 0 an der Einerstelle, Ende der schriftlichen Division")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("de", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a German speaker
         "Zahlenreihen 123, Linie nach links verschoben um 2 Stellen, 45; Ende der Zahlen")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("de", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a German speaker
         "Zahlenreihen 1234567, Linie nach links verschoben um 5 Stellen, 45; Ende der Zahlen")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("de", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "zoom in; Zeile 1, 424",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "zoom in; 4 an der Hunderterstelle",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "nach rechts; 2 an der Zehnerstelle",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "gehe nach unten; Zeile 2; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "gehe nach unten; Zeile 3; ist gleich",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "gehe nach unten; Zeile 4; 5 an der Zehnerstelle",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "gehe nach oben; Zeile 3; ist gleich",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("de", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "zoom in; Zeile 1, Durchstreichung und Übertrag 2 an der Hunderterstelle, Durchstreichung und Übertrag 12 an der Zehnerstelle",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "zoom in; Durchstreichung und Übertrag 2 an der Hunderterstelle",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "nach rechts; Durchstreichung und Übertrag 12 an der Zehnerstelle",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "nach rechts; keine Durchstreichung und kein Übertrag an der Einerstelle",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "gehe nach unten; Zeile 2; Einerstelle; 7",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "nach links; durchgestrichene 2 an der Zehnerstelle",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("de", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "zoom in; Quotient, 435",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "nach rechts; Divisor; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "nach rechts; Dividend; 1305",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "nach links; Divisor; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "nach rechts; Dividend; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "gehe nach oben; Quotient; nichts an der Tausenderstelle",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "gehe nach unten; Dividend; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a German speaker
            "gehe nach unten; Zeile 2; 1",
        ]);
}
