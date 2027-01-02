use crate::common::*;
use anyhow::Result;

#[test]
fn addition_operator_left() -> Result<()> {
    let expr = "<math><mstack><mn>424</mn><msrow><mo>+</mo><none/><mn>33</mn></msrow><msline/></mstack></math>";
    test("hu", "ClearSpeak", expr, "összeadási feladat; 424, plusz, 33; egyenlő; a feladat vége")?;
    return Ok(());
}

#[test]
fn addition_operator_right() -> Result<()> {
    let expr = "<math><mstack><mn>123</mn><msrow><mn>456</mn><mo>+</mo></msrow><msline/><mn>579</mn></mstack></math>";
    test("hu", "ClearSpeak", expr, "összeadási feladat; 123, plusz, 456, egyenlő; 579; a feladat vége")?;
    return Ok(());
}

#[test]
fn subtraction_borrow_above() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mscarries crossout='updiagonalstrike'><mn>2</mn><mn>12</mn><mscarry crossout='none'><none/></mscarry></mscarries>
                        <mn>2,327</mn>
                        <msrow><mo>-</mo><mn>1,156</mn></msrow>
                        <msline/>
                        <mn>1,171</mn>
                        </mstack>
                        </math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        r#"kivonási feladat; áthúzás és továbbvitel 2 a százasok oszlopában, áthúzás és továbbvitel 12 a tízesek
         oszlopában; 2327, mínusz, 1156, egyenlő; 1171; a feladat vége"#,
    )?;
    return Ok(());
}

#[test]
fn subtraction_borrow_aboveleft() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mscarries location='nw'><none/><mscarry crossout='updiagonalstrike' location='n'><mn>2</mn></mscarry><mn>1</mn><none/></mscarries>
                        <mn>2,327</mn>
                        <msrow><mo>-</mo><mn>1,156</mn></msrow>
                        <msline/>
                        <mn>1,171</mn>
                        </mstack></math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        r#"kivonási feladat; áthúzás és továbbvitel 2 a százasok oszlopában, továbbvitel 1 a tízesek oszlopában;
         2327, mínusz, 1156, egyenlő; 1171; a feladat vége"#,
    )?;
    return Ok(());
}
#[test]
fn repeating_decimal() -> Result<()> {
    test("hu", "ClearSpeak", r#"<math><mstack decimalcharacter=',' stackalign='right'><msline length='1'/><mn>0,3333</mn></mstack></math>"#,

         "szakaszos tizedestört, 0 egész 3 3 3, ezt követően ismétlődő számjegy, 3")?;
    return Ok(());
}

#[test]
fn subtraction_borrow_swedish() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries>
                        <mn>52</mn>
                        <msrow><mo>-</mo><mn>7</mn></msrow>
                        <msline/>
                        <mn>45</mn>
                        </mstack></math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        r#"kivonási feladat; áthúzás a tízesek oszlopában, továbbvíve 10 az egyesek oszlopában, 52, mínusz, 7,
         egyenlő; 45; a feladat vége"#,
    )?;
    return Ok(());
}

#[test]
fn multiplication_simple() -> Result<()> {
    let expr = r#"<math><mstack>
                        <msgroup>
                          <mn>123</mn>
                          <msrow><mo>&#xD7;</mo><mn>321</mn></msrow>
                        </msgroup><msline/>
                        <msgroup shift='1'>
                            <mn>123</mn>
                            <mn>246</mn>
                            <mn>369</mn>
                        </msgroup>
                        <msline/>
                        </mstack></math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        r#"szorzási feladat; 123, szorozva, 321, egyenlő; 123, plusz, 246 a tízesek oszlopában, plusz, 369 a
         százasok oszlopában; egyenlő; a feladat vége"#,
    )?;
    return Ok(());
}

#[test]
fn multiplication_carries() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mscarries><mn>1</mn><mn>1</mn><none/></mscarries>
                        <mscarries><mn>1</mn><mn>1</mn><none/></mscarries>
                        <mn>1,234</mn>
                        <msrow><mo>&#xD7;</mo><mn>4,321</mn></msrow>
                        <msline/>
                        <mscarries position='2'><mn>1</mn><none/><mn>1</mn><mn>1</mn><mn>1</mn><none/><mn>1</mn></mscarries>
                        <msgroup shift='1'>
                          <mn>1,234</mn>
                          <mn>24,68</mn>
                          <mn>370,2</mn>
                          <msrow position='1'><mn>4,936</mn></msrow>
                        </msgroup>
                        <msline/>
                        <mn>5,332,114</mn>
                        </mstack></math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        r#"szorzási feladat; továbbvitel 1 a százasok oszlopában, továbbvitel 1 a tízesek oszlopában, következő sor;
         továbbvitel 1 a százasok oszlopában, továbbvitel 1 a tízesek oszlopában; 1234, szorozva, 4321, egyenlő,
         továbbvitel 1 a milliósok oszlopában, továbbvitel 1 a százezresek oszlopában, továbbvitel 1 a tízezresek
         oszlopában, továbbvitel 1 az ezresek oszlopában, továbbvitel 1 a százasok oszlopában; 1234, plusz, 24 68
         a tízesek oszlopában, plusz, 370 2 a százasok oszlopában, plusz, 4 936 az ezresek oszlopában, egyenlő;
         5332114; a feladat vége"#,
    )?;
    return Ok(());
}

#[test]
fn repeating_decimal_line_over_3() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'><msline length='1'/><mn>0.3333</mn></mstack></math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        r#"szakaszos tizedestört, 0 pont 3 3 3, ezt követően ismétlődő számjegy, 3"#,
    )?;
    return Ok(());
}

#[test]
fn repeating_decimal_line_over_fraction() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'><msline length='6'/><mn>0.142857</mn></mstack></math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        r#"szakaszos tizedestört, 0 pont, ezt követően ismétlődő számjegyek, 1 4 2 8 5 7"#,
    )?;
    return Ok(());
}

#[test]
fn repeating_decimal_line_under_fraction() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'><mn>0.142857</mn><msline length='6'/></mstack></math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        r#"szakaszos tizedestört, 0 pont, ezt követően ismétlődő számjegyek, 1 4 2 8 5 7"#,
    )?;
    return Ok(());
}

#[test]
fn repeating_decimal_dots_over_fraction() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'><msrow><mo>.</mo><none/><none/><none/><none/><mo>.</mo></msrow><mn>
0.142857</mn></mstack></math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        r#"a szakaszos tizedestört, 0 pont, amit ismétlődő számjegyek követnek, 1 4 2 8 5 7"#,
    )?;
    return Ok(());
}

#[test]
fn longdiv_lefttop() -> Result<()> {
    let expr = r#"<math><mlongdiv longdivstyle='lefttop'>
                        <mn>3</mn>
                        <mn>435.3</mn>
                        <mn>1306</mn>
                        <msgroup position='2' shift='-1'>
                          <msgroup>
                            <mn>12</mn>
                            <msline length='2'/>
                            </msgroup>
                            <msgroup>
                            <mn>10</mn>
                            <mn>9</mn>
                            <msline length='2'/>
                            </msgroup>
                            <msgroup>
                            <mn>16</mn>
                            <mn>15</mn>
                            <msline length='2'/>
                            <mn>1.0</mn>
                            </msgroup>
                            <msgroup position='-1'>
                            <mn>9</mn>
                            <msline length='3'/>
                            <mn>1</mn>
                            </msgroup>
                        </msgroup>
                        </mlongdiv></math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        r#"1306, osztva 3, egyenlő, 435,3; Íme az oka; 3 szorozva, 4 a százasok oszlopában egyenlő 12 a százasok
         oszlopában; 1306 az egyesek oszlopában, mínusz, 12 a százasok oszlopában egyenlő 1 a százasok oszlopában;
         következő lépés: 3 szorozva, 3 a tízesek oszlopában egyenlő 9 a tízesek oszlopában; 10 a tízesek
         oszlopában, mínusz, 9 a tízesek oszlopában egyenlő 1 a tízesek oszlopában; következő lépés: 3 szorozva, 5
         az egyesek oszlopában egyenlő 15; 16 az egyesek oszlopában, mínusz, 15 az egyesek oszlopában egyenlő 1 az
         egyesek oszlopában; következő lépés: 3 szorozva, 3 a tizedek oszlopában egyenlő 9 a tizedek oszlopában;
         1,0 az egyesek oszlopában, mínusz, 9 a tizedek oszlopában egyenlő 1 a tizedek oszlopában, hosszú osztás
         vége"#,
    )?;
    return Ok(());
}

#[test]
fn longdiv_stackedrightright() -> Result<()> {
    let expr = r#"<math><mstyle decimalpoint=','><mlongdiv longdivstyle='stackedrightright'>
                        <mn>3</mn>
                        <mn>435.3</mn>
                        <mn>1306</mn>
                        <msgroup position='2' shift='-1'>
                          <msgroup>
                            <mn>12</mn>
                            <msline length='2'/>
                            </msgroup>
                            <msgroup>
                            <mn>10</mn>
                            <mn>9</mn>
                            <msline length='2'/>
                            </msgroup>
                            <msgroup>
                            <mn>16</mn>
                            <mn>15</mn>
                            <msline length='2'/>
                            <mn>1.0</mn>
                            </msgroup>
                            <msgroup position='-1'>
                            <mn>9</mn>
                            <msline length='3'/>
                            <mn>1</mn>
                            </msgroup>
                        </msgroup>
                        </mlongdiv></mstyle></math>"#;
    test_prefs(
        "hu",
        "ClearSpeak",
        vec![("DecimalSeparators", "."), ("BlockSeparators", " ,")],
        expr,
        r#"1306, osztva 3, egyenlő, 435.3; Íme az oka; 3 szorozva, 4 a százasok oszlopában egyenlő 12 a százasok
         oszlopában; 1306 az egyesek oszlopában, mínusz, 12 a százasok oszlopában egyenlő 1 a százasok oszlopában;
         következő lépés: 3 szorozva, 3 a tízesek oszlopában egyenlő 9 a tízesek oszlopában; 10 a tízesek
         oszlopában, mínusz, 9 a tízesek oszlopában egyenlő 1 a tízesek oszlopában; következő lépés: 3 szorozva, 5
         az egyesek oszlopában egyenlő 15; 16 az egyesek oszlopában, mínusz, 15 az egyesek oszlopában egyenlő 1 az
         egyesek oszlopában; következő lépés: 3 szorozva, 3 a tizedek oszlopában egyenlő 9 a tizedek oszlopában;
         1.0 az egyesek oszlopában, mínusz, 9 a tizedek oszlopában egyenlő 1 a tizedek oszlopában, hosszú osztás
         vége"#,
    )?;
    return Ok(());
}

#[test]
fn addition_mn_rows() -> Result<()> {
    let expr = r#"<math><mstack>
                            <mn>123</mn>
                            <mn>98</mn>
                            <msrow><mo>+</mo><mn>456</mn></msrow>
                            <msline></msline>
                            <mn>677</mn>
                        </mstack></math>"#;
    test("hu", "ClearSpeak", expr,
        r#"összeadási feladat; 123, plusz, 98, plusz, 456, egyenlő; 677; a feladat vége"#)?;
    return Ok(());
}

#[test]
fn decimal_subtraction_stack() -> Result<()> {
    let expr = r#"<math><mstack><mn>1.23</mn><msrow><mo>-</mo><mn>.98</mn></msrow><msline></msline><mn>0.25</mn></mstack></math>"#;
    test("hu", "ClearSpeak", expr,
        r#"kivonási feladat; 1,23, mínusz;98, egyenlő; 0,25; a feladat vége"#)?;
    return Ok(());
}

#[test]
fn formatted_subtraction_stack() -> Result<()> {
    let expr =
        r#"<math><mstack><mn>1,234,567.23</mn><msrow><mo>-</mo><mn>6 543.98</mn></msrow><msline></msline></mstack></math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        r#"kivonási feladat; 1234567,23, mínusz, 6543,98; egyenlő; a feladat vége"#,
    )?;
    return Ok(());
}

#[test]
fn carry_formatted_subtraction() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mscarries crossout='updiagonalstrike'><mn>2</mn><mn>12</mn><none/></mscarries>
                        <mn>2,327</mn>
                        <msrow><mo>-</mo><mn>1,156</mn></msrow>
                        <msline/>
                        <mn>1,171</mn>
                        </mstack></math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        r#"kivonási feladat; áthúzás és továbbvitel 2 a százasok oszlopában, áthúzás és továbbvitel 12 a tízesek
         oszlopában; 2327, mínusz, 1156, egyenlő; 1171; a feladat vége"#,
    )?;
    return Ok(());
}

#[test]
fn longdiv_msgroup() -> Result<()> {
    let expr =
        r#"<math><mlongdiv longdivstyle='lefttop'><mn>3</mn><mn>435.3</mn><mn>1306</mn><msgroup position='2' 
         shift='-1'><msgroup><mn>12</mn><msline length='2'/></msgroup><msgroup><mn>10</mn><mn>9</mn><msline 
         length='2'/></msgroup></msgroup></mlongdiv></math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        r#"hosszú osztási feladat, 1306, osztva 3, egyenlő, 435,3; Íme az oka; 3 szorozva, 4 a százasok oszlopában
         egyenlő 12 a százasok oszlopában; 1306 az egyesek oszlopában, mínusz, 12 a százasok oszlopában egyenlő 1
         a százasok oszlopában; következő lépés: 3 szorozva, 3 a tízesek oszlopában egyenlő 9 a tízesek
         oszlopában; 10 a tízesek oszlopában, mínusz, 9 a tízesek oszlopában egyenlő, hosszú osztás vége"#,
    )?;
    return Ok(());
}

#[test]
fn addition_stack() -> Result<()> {
    let expr = r#"<math><mstack>
                        <msrow><mo>+</mo><mn>2</mn><mn>7</mn></msrow>
                        <msrow><mn>1</mn><mn>4</mn></msrow>
                        <msline/>
                        <msrow><mn>4</mn><mn>1</mn></msrow>
                        </mstack></math>"#;
    test("hu", "ClearSpeak", expr,
        r#"összeadási feladat; 27, plusz, 14, egyenlő; 41; a feladat vége"#)?;
    return Ok(());
}

#[test]
fn subtraction_stack() -> Result<()> {
    let expr = r#"<math><mstack><msrow><mo>−</mo><mn>5</mn><mn>0</mn><mn>5</mn></msrow><msrow><mn>2</mn><mn>2</mn>
<mn>5</mn></msrow><msline/><msrow><mn>2</mn><mn>8</mn><mn>0</mn></msrow></mstack></math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        "kivonási feladat; 505, mínusz, 225, egyenlő; 280; a feladat vége",
    )?;
    return Ok(());
}

#[test]
fn simple_longdiv() -> Result<()> {
    let expr = r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        "hosszú osztási feladat 1306 osztva 3 egyenlő 435, hosszú osztás vége",
    )?;
    return Ok(());
}

#[test]
fn carry_row() -> Result<()> {
    let expr = r#"<math display="block"><mstack stackalign="right">
      <mscarries><mn>1</mn><none/><none/></mscarries>
      <msrow><mn>8</mn><mn>3</mn></msrow>
      <msrow><mo>+</mo><mrow/><mn>4</mn><mn>5</mn></msrow>
      <msline/>
      <msrow><mn>1</mn><mn>2</mn><mn>8</mn></msrow>
      </mstack></math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        "összeadási feladat; továbbvitel 1 a százasok oszlopában; 83, plusz, 45, egyenlő; 128; a feladat vége",
    )?;
    return Ok(());
}

/// If a number isn't in the ones column because the row is shifted, the column is spoken.
#[test]
fn multiplication_shifted_partial_product() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mn>123</mn>
                        <msrow><mo>&#xD7;</mo><mn>21</mn></msrow>
                        <msline/>
                        <mn>123</mn>
                        <msrow position='1'><mn>246</mn></msrow>
                        <msline/>
                        <mn>2583</mn>
                        </mstack></math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        "szorzási feladat; 123, szorozva, 21, egyenlő; 123, plusz, 246 a tízesek oszlopában, egyenlő; 2583; a
         feladat vége",
    )?;
    return Ok(());
}

/// In long division, the shift of a row is used to find the column and the digit of the quotient.
#[test]
fn longdiv_shifted_row() -> Result<()> {
    let expr = r#"<math><mlongdiv longdivstyle='lefttop'>
                        <mn>3</mn>
                        <mn>43</mn>
                        <mn>130</mn>
                        <msrow position='1'><mn>12</mn></msrow>
                        <msline/>
                        <mn>10</mn>
                        <mn>9</mn>
                        <msline/>
                        <mn>1</mn>
                        </mlongdiv></math>"#;
    test(
        "hu",
        "ClearSpeak",
        expr,
        r#"hosszú osztási feladat, 130, osztva 3, egyenlő, 43; Íme az oka; 3 szorozva, 4 a tízesek oszlopában
         egyenlő 12 a tízesek oszlopában; 130 az egyesek oszlopában, mínusz, 12 a tízesek oszlopában egyenlő 1 a
         tízesek oszlopában; következő lépés: 3 szorozva, 3 az egyesek oszlopában egyenlő 9; 10 az egyesek
         oszlopában, mínusz, 9 az egyesek oszlopában egyenlő 1 az egyesek oszlopában, hosszú osztás vége"#,
    )?;
    return Ok(());
}

/// When the columns aren't place values (here, right-aligned numbers whose decimal points don't line up), a carry is
/// in a column that is numbered from the left, like a table, instead of in a place-value column.
#[test]
fn carries_without_place_values() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'>
                        <mscarries><mn>1</mn><none/><none/></mscarries>
                        <mn>1204.5</mn>
                        <msrow><mo>+</mo><mn>3.125</mn></msrow>
                        <msline/>
                        <mn>1207.625</mn>
                        </mstack></math>"#;
    test("hu", "ClearSpeak", expr,
        r#"összeadási feladat; továbbvitel 1 oszlop 6; 1204,5, plusz, 3,125, egyenlő; 1207,625; a feladat vége"#)?;
    return Ok(());
}

/// A number after a line whose comma doesn't separate thousands ("24,68" is 24,680 without its 0) is part of a bigger number,
/// so it is read by its blocks. This doesn't depend upon how its row is written: a bare number, an msrow, or in an msgroup.
#[test]
fn block_separated_partial_after_line() -> Result<()> {
    let speech = "számsor kezdete 1234, egyenlő; 24 68; számsor vége";
    test("hu", "ClearSpeak", "<math><mstack><mn>1,234</mn><msline/><mn>24,68</mn></mstack></math>", speech)?;
    test("hu", "ClearSpeak", "<math><mstack><mn>1,234</mn><msline/><msrow><mn>24,68</mn></msrow></mstack></math>", speech)?;
    test("hu", "ClearSpeak", "<math><mstack><mn>1,234</mn><msline/><msgroup><mn>24,68</mn></msgroup></mstack></math>", speech)?;
    // thousands are read as one number
    test("hu", "ClearSpeak", "<math><mstack><mn>1,234</mn><msline/><mn>2,468</mn></mstack></math>",
        "számsor kezdete 1234, egyenlő; 2468; számsor vége")?;
    return Ok(());
}

/// A single repeating digit can be marked with one dot (an mo, not a row of dots).
#[test]
fn repeating_decimal_one_dot() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'><mo>.</mo><mn>0.13</mn></mstack></math>"#;
    test("hu", "ClearSpeak", expr, r#"a szakaszos tizedestört, 0 pont 1, amit ismétlődő számjegyek követnek, 3"#)?;
    return Ok(());
}

/// A stack whose first row starts and ends with a "." but that has more than a row of dots and a number
/// isn't a repeating decimal.
#[test]
fn not_repeating_decimal_dots() -> Result<()> {
    let expr = r#"<math><mstack><msrow><mo>.</mo><mn>5</mn><mo>.</mo></msrow><mn>12</mn><mn>34</mn></mstack></math>"#;
    test("hu", "ClearSpeak", expr, "számsor kezdete 5 a tizedek oszlopában 12 34; számsor vége")?;
    return Ok(());
}

#[test]
fn longdiv_without_quotient() -> Result<()> {
    let expr = "<math><mlongdiv><mn>3</mn><none/><mn>15</mn></mlongdiv></math>";
    test("hu", "ClearSpeak", expr, "hosszú osztási feladat 15 osztva 3, hosszú osztás vége")?;
    test("hu", "SimpleSpeak", expr, "hosszú osztási feladat 15 osztva 3, hosszú osztás vége")?;
    return Ok(());
}
