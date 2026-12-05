//! Elementary math (mstack and mlongdiv) speech and navigation in Arabic.
//!
//! The expected speech comes from the translations in ar/definitions.yaml and ar/SharedRules/elem-math.yaml,
//! most of which are marked as needing to be checked (!t and t:). When they are checked, these tests need to be too.
//! AI-generated (Claude) for the initial Arabic seed, ported from the French tests -- see tests/Languages/ar.rs.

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
    test("ar", "ClearSpeak", ADDITION,
         // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
         "عملية جمع; 424, زائد, 33, يساوي; 457; نهاية العملية")?;
    return Ok(());
}

/// A subtraction problem with crossed out digits and carries (borrows) above it. Each carry is said with its column.
#[test]
fn subtraction_with_borrows() -> Result<()> {
    test("ar", "ClearSpeak", SUBTRACTION,
         // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
         "عملية طرح; شطب وحمل 2 في خانة المئات, شطب وحمل 12 في خانة العشرات; 2327, ناقص, 1156, يساوي; 1171; نهاية العملية")?;
    return Ok(());
}

/// A crossout with no carry in its column, and a carry that is underlined.
#[test]
fn subtraction_crossout_without_carry() -> Result<()> {
    test("ar", "ClearSpeak", r#"<math><mstack><mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries><mn>52</mn><msrow><mo>-</mo><mn>7</mn></msrow><msline/><mn>45</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
         "عملية طرح; شطب في خانة العشرات, حمل 10 في خانة الآحاد, 52, ناقص, 7, يساوي; 45; نهاية العملية")?;
    return Ok(());
}

/// A line over the last digit of a number marks a repeating decimal.
#[test]
fn repeating_decimal() -> Result<()> {
    test("ar", "ClearSpeak", r#"<math><mstack stackalign='right'><msline length='1'/><mn>0.3333</mn></mstack></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
         "العدد العشري الدوري, 0 فاصلة عشرية 3 3 3, يليه الرقم المتكرر, 3")?;
    return Ok(());
}

/// A long division with no steps is said as a division.
#[test]
fn simple_long_division() -> Result<()> {
    test("ar", "ClearSpeak", r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#,
         // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
         "عملية قسمة مطولة 1306 مقسوما على 3 يساوي 435, نهاية القسمة المطولة")?;
    return Ok(());
}

/// The steps of a long division are explained when the whole long division is read.
#[test]
fn long_division_steps() -> Result<()> {
    test("ar", "ClearSpeak", LONG_DIVISION,
         // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
         "1305, مقسوما على 3, يساوي, 435; وإليك الخطوات; 3 ضرب, 4 في خانة المئات يساوي 12 في خانة المئات; 1305 في خانة الآحاد, ناقص, 12 في خانة المئات يساوي 1 في خانة المئات; الخطوة التالية: 3 ضرب, 3 في خانة العشرات يساوي 9 في خانة العشرات; 10 في خانة العشرات, ناقص, 9 في خانة العشرات يساوي 1 في خانة العشرات; الخطوة التالية: 3 ضرب, 5 في خانة الآحاد يساوي 15; 15 في خانة الآحاد, ناقص, 15 في خانة الآحاد يساوي 0 في خانة الآحاد, نهاية القسمة المطولة")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by.
#[test]
fn line_shifted_2() -> Result<()> {
    test("ar", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='2'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
         "صفوف من الأعداد 123, خط مزاح إلى اليسار 2 أرقام, 45; نهاية الأعداد")?;
    return Ok(());
}

/// A line that is shifted says how many digits it is shifted by (the word for digit can depend upon the number).
#[test]
fn line_shifted_5() -> Result<()> {
    test("ar", "ClearSpeak", "<math><mstack><mn>1234567</mn><msline position='5'/><mn>45</mn></mstack></math>",
         // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
         "صفوف من الأعداد 1234567, خط مزاح إلى اليسار 5 أرقام, 45; نهاية الأعداد")?;
    return Ok(());
}

/// Moving by cells in an addition problem says the row and the column of what is moved to. The line is said as 'equals'.
#[test]
fn navigate_addition() -> Result<()> {
    return assert_nav_sequence("ar", ADDITION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellDown", "MoveCellDown", "MoveCellDown", "MoveCellUp"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "تكبير; الصف 1, 424",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "تكبير; 4 في خانة المئات",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "انتقال إلى الخلية التالية; 2 في خانة العشرات",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "انتقال للأسفل; الصف 2; 3",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "انتقال للأسفل; الصف 3; يساوي",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "انتقال للأسفل; الصف 4; 5 في خانة العشرات",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "انتقال للأعلى; الصف 3; يساوي",
        ]);
}

/// Moving through a row of carries says each carry (or that there isn't one) with its column, and a crossed out digit is said as crossed out.
#[test]
fn navigate_borrows() -> Result<()> {
    return assert_nav_sequence("ar", SUBTRACTION,
        &["ZoomIn", "ZoomIn", "MoveCellNext", "MoveCellNext", "MoveCellDown", "MoveCellPrevious"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "تكبير; الصف 1, شطب وحمل 2 في خانة المئات, شطب وحمل 12 في خانة العشرات",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "تكبير; شطب وحمل 2 في خانة المئات",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "انتقال إلى الخلية التالية; شطب وحمل 12 في خانة العشرات",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "انتقال إلى الخلية التالية; لا شطب ولا حمل في خانة الآحاد",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "انتقال للأسفل; الصف 2; خانة الآحاد; 7",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "انتقال إلى الخلية السابقة; 2 مشطوب في خانة العشرات",
        ]);
}

/// Moving in a long division follows how it is drawn (here, the US style). The divisor, the dividend, and the result are named.
#[test]
fn navigate_long_division() -> Result<()> {
    return assert_nav_sequence("ar", LONG_DIVISION,
        &["ZoomIn", "MoveNext", "MoveNext", "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveCellDown"],
        &[
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "تكبير; الناتج, 435",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "انتقال إلى التالي; المقسوم عليه; 3",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "انتقال إلى التالي; المقسوم; 1305",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "انتقال إلى الخلية السابقة; المقسوم عليه; 3",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "انتقال إلى الخلية التالية; المقسوم; 1",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "انتقال للأعلى; الناتج; لا شيء في خانة الآلاف",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "انتقال للأسفل; المقسوم; 1",
            // NOT VERIFIED: the expected speech below has not been checked by an Arabic speaker
            "انتقال للأسفل; الصف 2; 1",
        ]);
}
