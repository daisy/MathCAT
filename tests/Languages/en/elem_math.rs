use crate::common::*;
use anyhow::Result;

#[test]
fn addition_operator_left() -> Result<()> {
    let expr = "<math><mstack><mn>424</mn><msrow><mo>+</mo><none/><mn>33</mn></msrow><msline/></mstack></math>";
    test("en", "ClearSpeak", expr, "addition problem; 424, plus, 33; equals; end of problem")?;
    return Ok(());
}

#[test]
fn addition_operator_right() -> Result<()> {
    let expr = "<math><mstack><mn>123</mn><msrow><mn>456</mn><mo>+</mo></msrow><msline/><mn>579</mn></mstack></math>";
    test("en", "ClearSpeak", expr, "addition problem; 123, plus, 456, equals; 579; end of problem")?;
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
        "en",
        "ClearSpeak",
        expr,
        r#"subtraction problem; crossout and carry 2 in the hundreds column, crossout and carry 12 in the tens column;
                 2327, minus, 1156, equals; 1171; end of problem"#,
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
        "en",
        "ClearSpeak",
        expr,
        r#"subtraction problem; crossout and carry 2 in the hundreds column, 
         carry 1 in the tens column; 2327, minus, 1156, equals; 1171;
         end of problem"#,
    )?;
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
        "en",
        "ClearSpeak",
        expr,
        r#"subtraction problem; crossout in the tens column, carry 10 in the ones column, 
                52, minus, 7, equals; 45; end of problem"#,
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
        "en",
        "ClearSpeak",
        expr,
        r#"multiplication problem; 123, times, 321, equals;
                                            123, plus,
                                            246 in the tens column, plus,
                                            369 in the hundreds column; equals; end of problem"#,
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
        "en",
        "ClearSpeak",
        expr,
        r#"multiplication problem; carry 1 in the hundreds column, carry 1 in the tens column,
         next row;
         carry 1 in the hundreds column, carry 1 in the tens column;
         1234, times, 4321, equals,
         carry 1 in the millions column, carry 1 in the hundred thousands column, carry 1 in the ten thousands column,
         carry 1 in the thousands column,
         carry 1 in the hundreds column;
         1234,
         plus, 24 68 in the tens column,
         plus, 370 2 in the hundreds column,
         plus, 4 936 in the thousands column,
         equals; 5332114; end of problem"#,
    )?;
    return Ok(());
}

#[test]
fn repeating_decimal_line_over_3() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'><msline length='1'/><mn>0.3333</mn></mstack></math>"#;
    test(
        "en",
        "ClearSpeak",
        expr,
        r#"the repeating decimal, 0 point 3 3 3, followed by repeating digit, 3"#,
    )?;
    return Ok(());
}

#[test]
fn repeating_decimal_line_over_fraction() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'><msline length='6'/><mn>0.142857</mn></mstack></math>"#;
    test(
        "en",
        "ClearSpeak",
        expr,
        r#"the repeating decimal, 0 point, followed by repeating digits, 1 4 2 8 5 7"#,
    )?;
    return Ok(());
}

#[test]
fn repeating_decimal_line_under_fraction() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'><mn>0.142857</mn><msline length='6'/></mstack></math>"#;
    test(
        "en",
        "ClearSpeak",
        expr,
        r#"the repeating decimal, 0 point, followed by repeating digits, 1 4 2 8 5 7"#,
    )?;
    return Ok(());
}

#[test]
fn repeating_decimal_dots_over_fraction() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'><msrow><mo>.</mo><none/><none/><none/><none/><mo>.</mo></msrow><mn>
0.142857</mn></mstack></math>"#;
    test(
        "en",
        "ClearSpeak",
        expr,
        r#"the repeating decimal, 0 point, followed by repeating digits, 1 4 2 8 5 7"#,
    )?;
    return Ok(());
}

/// A single dot over the repeating digit (it isn't in an msrow) is a repeating decimal too, and one digit repeats.
#[test]
fn repeating_decimal_one_dot() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'><mo>.</mo><mn>0.13</mn></mstack></math>"#;
    test("en", "ClearSpeak", expr, "the repeating decimal, 0 point 1, followed by repeating digit, 3")?;
    return Ok(());
}

/// A line that covers all of the digits doesn't mark repeating digits, so it isn't read as a repeating decimal.
#[test]
fn repeating_decimal_line_over_all_digits() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'><msline length='3'/><mn>123</mn></mstack></math>"#;
    test("en", "ClearSpeak", expr, "rows of numbers, equals; 123; end of numbers")?;
    return Ok(());
}

/// A stack whose first row starts and ends with a "." but that has more than a row of dots and a number
/// isn't a repeating decimal.
#[test]
fn not_repeating_decimal_dots() -> Result<()> {
    let expr = r#"<math><mstack><msrow><mo>.</mo><mn>5</mn><mo>.</mo></msrow><mn>12</mn><mn>34</mn></mstack></math>"#;
    test("en", "ClearSpeak", expr, "rows of numbers 5 in the tenths column 12 34; end of numbers")?;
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
        "en",
        "ClearSpeak",
        expr,
        r#"1306, divided by 3, equals, 435.3; here's why; 3 times, 4 in the hundreds column equals 12 in the 
         hundreds column; 1306 in the ones column, minus, 12 in the hundreds column equals 1 in the hundreds column; 
         next step: 3 times, 3 in the tens column equals 9 in the tens column; 10 in the tens column, minus, 9 in the 
         tens column equals 1 in the tens column; next step: 3 times, 5 in the ones column equals 15; 16 in the ones 
         column, minus, 15 in the ones column equals 1 in the ones column; next step: 3 times, 3 in the tenths column 
         equals 9 in the tenths column; 1.0 in the ones column, minus, 9 in the tenths column equals 1 in the tenths 
         column, end long division"#,
    )?;
    return Ok(());
}

#[test]
fn longdiv_shortstackedrightright() -> Result<()> {
    // Purpose: in "shortstackedrightright", the rows under the dividend are padded with blank cells (e.g., "12" is followed by
    // two blanks), and the blanks between columns don't join numbers: each row is read as one number with its column.
    let expr = r#"<math><mlongdiv longdivstyle='shortstackedrightright'>
                        <mn>3</mn>
                        <mn>435</mn>
                        <mn>1305</mn>
                        <msgroup position='2' shift='-1'>
                          <msgroup><mn>12</mn><msline length='2'/></msgroup>
                          <msgroup><mn>10</mn><mn>9</mn><msline length='2'/></msgroup>
                          <msgroup><mn>15</mn><mn>15</mn><msline length='2'/><mn>0</mn></msgroup>
                        </msgroup>
                      </mlongdiv></math>"#;
    test(
        "en",
        "ClearSpeak",
        expr,
        r#"1305, divided by 3, equals, 435; here's why; 3 times, 4 in the hundreds column equals 12 in the hundreds column;
         1305 in the ones column, minus, 12 in the hundreds column equals 1 in the hundreds column; next step: 3 times, 3 in
         the tens column equals 9 in the tens column; 10 in the tens column, minus, 9 in the tens column equals 1 in the tens
         column; next step: 3 times, 5 in the ones column equals 15; 15 in the ones column, minus, 15 in the ones column
         equals 0 in the ones column, end long division"#,
    )?;
    return Ok(());
}

#[test]
fn longdiv_stackedrightright() -> Result<()> {
    let expr = r#"<math><mstyle decimalpoint=','><mlongdiv longdivstyle='stackedrightright'>
                        <mn>3</mn>
                        <mn>435,3</mn>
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
                            <mn>1,0</mn>
                            </msgroup>
                            <msgroup position='-1'>
                            <mn>9</mn>
                            <msline length='3'/>
                            <mn>1</mn>
                            </msgroup>
                        </msgroup>
                        </mlongdiv></mstyle></math>"#;
    test_prefs(
        "en",
        "ClearSpeak",
        vec![("DecimalSeparators", "."), ("BlockSeparators", " ,")],
        expr,
        r#"1306, divided by 3, equals, 435.3; here's why; 3 times, 4 in the hundreds column equals 12 in the 
         hundreds column; 1306 in the ones column, minus, 12 in the hundreds column equals 1 in the hundreds column; 
         next step: 3 times, 3 in the tens column equals 9 in the tens column; 10 in the tens column, minus, 9 in the 
         tens column equals 1 in the tens column; next step: 3 times, 5 in the ones column equals 15; 16 in the ones 
         column, minus, 15 in the ones column equals 1 in the ones column; next step: 3 times, 3 in the tenths column 
         equals 9 in the tenths column; 1.0 in the ones column, minus, 9 in the tenths column equals 1 in the tenths 
         column, end long division"#,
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
    test("en", "ClearSpeak", expr,
        r#"addition problem; 123, plus, 98, plus, 456, equals; 677; end of problem"#)?;
    return Ok(());
}

#[test]
fn decimal_subtraction_stack() -> Result<()> {
    let expr = r#"<math><mstack><mn>1.23</mn><msrow><mo>-</mo><mn>.98</mn></msrow><msline></msline><mn>0.25</mn></mstack></math>"#;
    test("en", "ClearSpeak", expr,
        r#"subtraction problem; 1.23, minus, .98, equals; 0.25; end of problem"#)?;
    return Ok(());
}

#[test]
fn formatted_subtraction_stack() -> Result<()> {
    let expr =
        r#"<math><mstack><mn>1,234,567.23</mn><msrow><mo>-</mo><mn>6 543.98</mn></msrow><msline></msline></mstack></math>"#;
    test(
        "en",
        "ClearSpeak",
        expr,
        r#"subtraction problem; 1234567.23, minus, 6543.98; equals; end of problem"#,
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
        "en",
        "ClearSpeak",
        expr,
        r#"subtraction problem; crossout and carry 2 in the hundreds column, crossout and carry 12 in the tens 
         column; 2327, minus, 1156, equals; 1171; end of problem"#,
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
        "en",
        "ClearSpeak",
        expr,
        r#"long division problem, 1306, divided by 3, equals, 435.3; here's why; 3 times, 4 in the hundreds 
         column equals 12 in the hundreds column; 1306 in the ones column, minus, 12 in the hundreds column 
         equals 1 in the hundreds column; next step: 3 times, 3 in the tens column equals 9 in the tens 
         column; 10 in the tens column, minus, 9 in the tens column equals, end long division"#,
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
    test("en", "ClearSpeak", expr,
        r#"addition problem; 27, plus, 14, equals; 41; end of problem"#)?;
    return Ok(());
}

#[test]
fn subtraction_stack() -> Result<()> {
    let expr = r#"<math><mstack><msrow><mo>−</mo><mn>5</mn><mn>0</mn><mn>5</mn></msrow><msrow><mn>2</mn><mn>2</mn>
<mn>5</mn></msrow><msline/><msrow><mn>2</mn><mn>8</mn><mn>0</mn></msrow></mstack></math>"#;
    test(
        "en",
        "ClearSpeak",
        expr,
        "subtraction problem; 505, minus, 225, equals; 280; end of problem",
    )?;
    return Ok(());
}

#[test]
fn simple_longdiv() -> Result<()> {
    let expr = r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#;
    test(
        "en",
        "ClearSpeak",
        expr,
        "long division problem 1306 divided by 3 equals 435, end long division",
    )?;
    return Ok(());
}

/// An unworked long division has <none/> for the quotient. Nothing is said for that quotient.
#[test]
fn longdiv_without_quotient() -> Result<()> {
    let expr = "<math><mlongdiv><mn>3</mn><none/><mn>15</mn></mlongdiv></math>";
    test("en", "ClearSpeak", expr, "long division problem 15 divided by 3, end long division")?;
    test("en", "SimpleSpeak", expr, "long division problem 15 divided by 3, end long division")?;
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
        "en",
        "ClearSpeak",
        expr,
        "addition problem; carry 1 in the hundreds column; 83, plus, 45, equals; 128; end of problem",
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
        "en",
        "ClearSpeak",
        expr,
        "multiplication problem; 123, times, 21, equals; 123, plus, 246 in the tens column, equals; 2583; end of problem",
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
        "en",
        "ClearSpeak",
        expr,
        r#"long division problem, 130, divided by 3, equals, 43; here's why; 3 times, 4 in the tens column equals 12 in the tens column; 
         130 in the ones column, minus, 12 in the tens column equals 1 in the tens column; 
         next step: 3 times, 3 in the ones column equals 9; 10 in the ones column, minus, 9 in the ones column equals 1 in the ones column, end long division"#,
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
    test("en", "ClearSpeak", expr,
        r#"addition problem; carry 1 in column 6; 1204.5, plus, 3.125, equals; 1207.625; end of problem"#)?;
    return Ok(());
}

/// A number after a line whose comma doesn't separate thousands ("24,68" is 24,680 without its 0) is part of a bigger number,
/// so it is read by its blocks. This doesn't depend upon how its row is written: a bare number, an msrow, or in an msgroup.
#[test]
fn block_separated_partial_after_line() -> Result<()> {
    let speech = "rows of numbers 1234, equals; 24 68; end of numbers";
    test("en", "ClearSpeak", "<math><mstack><mn>1,234</mn><msline/><mn>24,68</mn></mstack></math>", speech)?;
    test("en", "ClearSpeak", "<math><mstack><mn>1,234</mn><msline/><msrow><mn>24,68</mn></msrow></mstack></math>", speech)?;
    test("en", "ClearSpeak", "<math><mstack><mn>1,234</mn><msline/><msgroup><mn>24,68</mn></msgroup></mstack></math>", speech)?;
    // thousands are read as one number
    test("en", "ClearSpeak", "<math><mstack><mn>1,234</mn><msline/><mn>2,468</mn></mstack></math>",
        "rows of numbers 1234, equals; 2468; end of numbers")?;
    return Ok(());
}

/// A shifted line says how far it is shifted, and in which direction. The word for "digit" is singular for one digit
/// (the phrase "LineShiftedLeft:one" is chosen by PluralCategory).
#[test]
fn line_shifted() -> Result<()> {
    test("en", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='1'/><mn>45</mn></mstack></math>",
        "rows of numbers 123, line shifted to the left 1 digit, 45; end of numbers")?;
    test("en", "ClearSpeak", "<math><mstack><mn>123</mn><msline position='-2'/><mn>45</mn></mstack></math>",
        "rows of numbers 123, line shifted to the right 2 digits, 45; end of numbers")?;
    return Ok(());
}

/// The fractions of mixed numbers in a stack are read with their whole numbers, joined by "and" (Nemeth Code Example 25-6).
#[test]
fn addition_of_mixed_numbers() -> Result<()> {
    let expr = r#"<math><mstack>
        <msrow><mn>1</mn><mfrac><mn>7</mn><mn>8</mn></mfrac></msrow>
        <msrow><mo>+</mo><mn>6</mn><mfrac><mn>4</mn><mn>7</mn></mfrac></msrow>
        <msline/>
      </mstack></math>"#;
    test("en", "ClearSpeak", expr, "addition problem; 1 and 7 eighths, plus, 6 and 4 sevenths, equals; end of problem")?;
    test("en", "SimpleSpeak", expr, "addition problem; 1 and 7 eighths, plus, 6 and 4 sevenths, equals; end of problem")?;
    return Ok(());
}

/// A row can have just a fraction (Nemeth Code Example 25-5).
#[test]
fn addition_of_fractions() -> Result<()> {
    let expr = r#"<math><mstack>
        <mfrac><mn>5</mn><mn>8</mn></mfrac>
        <msrow><mo>+</mo><mfrac><mn>3</mn><mn>4</mn></mfrac></msrow>
        <msline/>
      </mstack></math>"#;
    test("en", "ClearSpeak", expr, "addition problem; 5 eighths, plus, 3 fourths, equals; end of problem")?;
    test("en", "SimpleSpeak", expr, "addition problem; 5 eighths, plus, 3 fourths, equals; end of problem")?;
    return Ok(());
}

/// Words such as units are read with the numbers (Nemeth Code Example 25-7). A word takes a column of its own, so the columns
/// aren't place values and the numbers are read without them. What follows the arrangement ("= 5 lb. 4 oz.") is read too.
#[test]
fn addition_with_units() -> Result<()> {
    let expr = r#"<math><mstack stackalign="left">
        <msrow><none/><mn>3</mn><mtext>lb.</mtext><mn>12</mn><mtext>oz.</mtext></msrow>
        <msrow><mo>+</mo><mn>1</mn><mtext>lb.</mtext><none/><mn>8</mn><mtext>oz.</mtext></msrow>
        <msline length="6"/>
        <msrow><none/><mn>4</mn><mtext>lb.</mtext><mn>20</mn><mtext>oz.</mtext><mo>=</mo><mn>5</mn><mtext>lb.</mtext><mn>4</mn><mtext>oz.</mtext></msrow>
      </mstack></math>"#;
    test("en", "ClearSpeak", expr,
        "left-aligned addition problem; 3 lb. 12 oz., plus, 1 lb. 8 oz., equals; 4 lb. 20 oz. is equal to 5 lb. 4 oz.; end of problem")?;
    return Ok(());
}
