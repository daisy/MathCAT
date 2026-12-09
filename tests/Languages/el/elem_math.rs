//! Elementary math (mstack and mlongdiv) speech and navigation in Greek.
//!
//! The expected speech comes from the translations in el/definitions.yaml and el/SharedRules/elem-math.yaml,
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
    test("el", "ClearSpeak", ADDITION,
         // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
         "κάθετη πρόσθεση; 424, συν, 33, ίσον; 457; τέλος πράξης")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("el", "ClearSpeak", SUBTRACTION,
         // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
         "κάθετη αφαίρεση; διαγραφή και κρατούμενο 2 στη στήλη των εκατοντάδων, διαγραφή και κρατούμενο 12 στη στήλη των δεκάδων; 2327, μείον, 1156, ίσον; 1171; τέλος πράξης")?;
    return Ok(());
}

/// A crossout with no carry in its column, and a carry that is underlined.
#[test]
fn subtraction_crossout_without_carry() -> Result<()> {
    test("el", "ClearSpeak", r#"<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
         "κάθετη αφαίρεση; διαγραφή στη στήλη των δεκάδων, κρατούμενο 10 στη στήλη των μονάδων, 52, μείον, 7, ίσον; 45; τέλος πράξης")?;
    return Ok(());
}

/// A line over the last digit of a number marks a repeating decimal.
#[test]
fn repeating_decimal() -> Result<()> {
    test("el", "ClearSpeak", r#"<math><mstack decimalcharacter=',' stackalign='right'><msline length='1'/><mn>0,3333</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
         "ο περιοδικός δεκαδικός αριθμός, 0 κόμμα 3 3 3, με περίοδο, 3")?;
    return Ok(());
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("el", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
         "κάθετη διαίρεση 1306 διά 3 ίσον 435, τέλος κάθετης διαίρεσης")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("el", "ClearSpeak", LONG_DIVISION,
         // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
         "1305, διά 3, ίσον, 435; τα βήματα; 3 επί, 4 στη στήλη των εκατοντάδων ίσον 12 στη στήλη των εκατοντάδων; 1305 στη στήλη των μονάδων, πλην, 12 στη στήλη των εκατοντάδων ίσον 1 στη στήλη των εκατοντάδων; επόμενο βήμα: 3 επί, 3 στη στήλη των δεκάδων ίσον 9 στη στήλη των δεκάδων; 10 στη στήλη των δεκάδων, πλην, 9 στη στήλη των δεκάδων ίσον 1 στη στήλη των δεκάδων; επόμενο βήμα: 3 επί, 5 στη στήλη των μονάδων ίσον 15; 15 στη στήλη των μονάδων, πλην, 15 στη στήλη των μονάδων ίσον 0 στη στήλη των μονάδων, τέλος κάθετης διαίρεσης")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("el", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
         "γραμμές αριθμών 123, γραμμή μετατοπισμένη αριστερά κατά 2 ψηφία, 45; τέλος αριθμών")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("el", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
         "γραμμές αριθμών 1234567, γραμμή μετατοπισμένη αριστερά κατά 5 ψηφία, 45; τέλος αριθμών")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("el", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μεγέθυνση; γραμμή 1, 424",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μεγέθυνση; 4 στη στήλη των εκατοντάδων",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μετακίνηση δεξιά; 2 στη στήλη των δεκάδων",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μετακίνηση προς τα κάτω; γραμμή 2; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μετακίνηση προς τα κάτω; γραμμή 3; ίσον",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μετακίνηση προς τα κάτω; γραμμή 4; 5 στη στήλη των δεκάδων",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μετακίνηση επάνω; γραμμή 3; ίσον",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("el", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μεγέθυνση; γραμμή 1, διαγραφή και κρατούμενο 2 στη στήλη των εκατοντάδων, διαγραφή και κρατούμενο 12 στη στήλη των δεκάδων",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μεγέθυνση; διαγραφή και κρατούμενο 2 στη στήλη των εκατοντάδων",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μετακίνηση δεξιά; διαγραφή και κρατούμενο 12 στη στήλη των δεκάδων",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μετακίνηση δεξιά; καμία διαγραφή ή κρατούμενο στη στήλη των μονάδων",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μετακίνηση προς τα κάτω; γραμμή 2; στήλη των μονάδων; 7",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μετακίνηση αριστερά; διαγραμμένο 2 στη στήλη των δεκάδων",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("el", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μεγέθυνση; πηλίκο, 435",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μετακίνηση δεξιά; διαιρέτης; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μετακίνηση δεξιά; διαιρετέος; 1305",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μετακίνηση αριστερά; διαιρέτης; 3",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μετακίνηση δεξιά; διαιρετέος; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μετακίνηση επάνω; πηλίκο; τίποτα στη στήλη των χιλιάδων",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μετακίνηση προς τα κάτω; διαιρετέος; 1",
            // NOT VERIFIED: the expected speech below has not been checked by a Greek speaker
            "μετακίνηση προς τα κάτω; γραμμή 2; 1",
        ]);
}
