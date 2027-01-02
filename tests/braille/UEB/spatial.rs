// Spatial (two-dimensional) UEB braille: https://github.com/daisy/MathCAT/issues/317
// Sources:
//   ICEB Guidelines for Technical Material 2014 (GTM):
//     https://iceb.org/wp-content/uploads/2025/02/guidelines_for_technical_material_2014.pdf
//     The braille is taken from the examples; the MathML was written by hand to match the print.
//   APH UEB Math Tutorial: https://uebmath.aphtech.org/
//     The MathML and braille are taken from the tutorial (fixes: the remainder 'r' is an mi, not an mo;
//     a missing </mstyle> is added; named entities are replaced by their characters).
//   CNIB UEB Technical, a self-directed course (2015, updated 2016), answers to Practices C, D and L:
//     https://cnib.ca/sites/default/files/2018-10/UEB%20TECHNICAL%20160703.pdf
//     The braille is taken from the answers (without the question numbers); the MathML was written by hand.
//     The course says to follow print for the layout and for the length and position of lines.
//   BANA Guidance on Transcribing Mathematics and Science in UEB (approved May 2026), sections 4-7:
//     https://www.brailleauthority.org/sites/default/files/2026-07/Guidance%20on%20Transcribing%20Math%20and%20Science%20in%20UEB%202026.pdf
//     The braille is taken from the examples; the MathML was written by hand. The line breaking examples assume
//     40 cell lines (the longest line in the document).
// The sources don't always agree (e.g., numeric passage vs. numeric indicators, where the operation sign
// goes): MathCAT will need a default and possibly preferences for the other styles.
// A test is ignored until the step of the plan that implements it, or if something other than the layout
// differs (the reason is given in #[ignore]).
use crate::common::*;
use anyhow::Result;

/// ICEB Guidelines for Technical Material 2014, §4.1.1 (first version) -- numeric indicators are used instead of a numeric passage: an alternative style that would need a preference
#[test]
#[ignore = "question: this source starts the separation line at the numbers; for now, it is under the sign too (CNIB, BANA 6-1)"]
fn gtm_4_1_1_addition_numeric_indicators() -> Result<()> {
    let expr = r#"<math><mstack><mn>456</mn><msrow><mo>+</mo><mn>34</mn></msrow><msline/><mn>490</mn></mstack></math>"#;
    test_braille_spatial_prefs("UEB", 40, vec![("UEB_UseSpatialNumericPassage", "false")], expr, &[
        "⠀⠀⠼⠙⠑⠋",
        "⠐⠖⠼⠀⠉⠙",
        "⠀⠀⠐⠒⠒⠒",
        "⠀⠀⠼⠙⠊⠚",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §4.1.1 (second version) -- the operation sign is placed to the right; GTM says its placement can follow local teaching practice
#[test]
#[ignore = "not planned: GTM moves the print operation sign from the left to the right (local teaching practice)"]
fn gtm_4_1_1_addition_numeric_passage() -> Result<()> {
    let expr = r#"<math><mstack><mn>456</mn><msrow><mo>+</mo><mn>34</mn></msrow><msline/><mn>490</mn></mstack></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠙⠑⠋⠀⠐⠖",
        "⠀⠀⠀⠉⠙",
        "⠀⠀⠐⠒⠒",
        "⠀⠀⠙⠊⠚",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §4.1.2 -- the multiplication sign is placed to the right of the first row
#[test]
#[ignore = "not planned: GTM moves the print multiplication sign from the left of the multiplier to the right of the first row"]
fn gtm_4_1_2_long_multiplication() -> Result<()> {
    let expr = r#"<math><mstack>
        <mn>123</mn>
        <msrow><mo>×</mo><mn>12</mn></msrow>
        <msline/>
        <mn>246</mn>
        <msrow position="1"><mn>123</mn></msrow>
        <msline/>
        <mn>1476</mn>
      </mstack></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠁⠃⠉⠀⠐⠦",
        "⠀⠀⠀⠀⠁⠃",
        "⠀⠀⠐⠒⠒⠒",
        "⠀⠀⠀⠃⠙⠋",
        "⠀⠀⠁⠃⠉",
        "⠀⠀⠐⠒⠒⠒",
        "⠀⠀⠁⠙⠛⠋",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §4.1.3 (left version) -- the vertical line segment (dots 456) represents the division symbol
#[test]
#[ignore = "step 4: long division (lefttop)"]
fn gtm_4_1_3_division_print_layout() -> Result<()> {
    let expr = r#"<math><mlongdiv>
        <mn>5</mn><mn>93</mn><mn>465</mn>
        <msrow position="1"><mn>45</mn></msrow>
        <msline length="2" position="1"/>
        <mn>15</mn><mn>15</mn>
        <msline length="2"/>
      </mlongdiv></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠀⠀⠀⠊⠉",
        "⠀⠀⠀⠀⠐⠒⠒⠒⠒",
        "⠀⠀⠑⠀⠸⠀⠙⠋⠑",
        "⠀⠀⠀⠀⠀⠀⠙⠑",
        "⠀⠀⠀⠀⠀⠀⠐⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠁⠑",
        "⠀⠀⠀⠀⠀⠀⠀⠁⠑",
        "⠀⠀⠀⠀⠀⠀⠐⠒⠒",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §4.1.5 -- spaces are inserted between the digits to make room for the carries; for now, south carries are treated as north carries
#[test]
#[ignore = "step 3: carries, borrows, crossouts"]
fn gtm_4_1_5_carryovers() -> Result<()> {
    let expr = r#"<math><mstack charspacing="loose">
        <mscarries location="nw"><none/><mn>1</mn></mscarries>
        <mn>32</mn>
        <mscarries location="se"><mn>1</mn><none/></mscarries>
        <msrow><mo>-</mo><mn>14</mn></msrow>
        <msline/>
        <mn>18</mn>
      </mstack></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠁",
        "⠀⠀⠉⠀⠀⠃⠀⠐⠤",
        "⠀⠀⠁⠀⠀⠙",
        "⠀⠀⠀⠁",
        "⠀⠀⠐⠒⠒⠒",
        "⠀⠀⠁⠀⠀⠓",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §4.1.4 (first example) -- needs a way to ask for spatial fractions (preference TBD)
#[test]
#[ignore = "step 8: spatial fractions"]
fn gtm_4_1_4_spatial_fraction_numeric_indicators() -> Result<()> {
    let expr = r#"<math><mfrac><mn>2</mn><mn>3</mn></mfrac></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠃",
        "⠐⠒",
        "⠼⠉",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §4.1.4 (second example) -- needs a way to ask for spatial fractions (preference TBD)
#[test]
#[ignore = "step 8: spatial fractions"]
fn gtm_4_1_4_spatial_fractions_numeric_passage() -> Result<()> {
    let expr = r#"<math>
        <mfrac><mn>1</mn><mn>3</mn></mfrac><mo>+</mo><mfrac><mn>1</mn><mn>2</mn></mfrac><mo>=</mo>
        <mfrac><mn>2</mn><mn>6</mn></mfrac><mo>+</mo><mfrac><mn>3</mn><mn>6</mn></mfrac><mo>=</mo>
        <mfrac><mn>5</mn><mn>6</mn></mfrac>
      </math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠁⠀⠀⠀⠀⠀⠁⠀⠀⠀⠀⠀⠃⠀⠀⠀⠀⠀⠉⠀⠀⠀⠀⠀⠑",
        "⠀⠀⠐⠒⠀⠐⠖⠀⠐⠒⠀⠐⠶⠀⠐⠒⠀⠐⠖⠀⠐⠒⠀⠐⠶⠀⠐⠒",
        "⠀⠀⠀⠉⠀⠀⠀⠀⠀⠃⠀⠀⠀⠀⠀⠋⠀⠀⠀⠀⠀⠋⠀⠀⠀⠀⠀⠋",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §4.1.6 (spatial arrangement) -- needs a way to ask for spatial fractions (preference TBD); "@:" is the line through the previous item
#[test]
#[ignore = "step 8: spatial fractions"]
fn gtm_4_1_6_cancellation() -> Result<()> {
    let expr = r#"<math><mfrac>
        <mover><menclose notation="updiagonalstrike"><mn>3</mn></menclose><mn>1</mn></mover><mn>5</mn>
      </mfrac>
      <mo>×</mo>
      <mfrac>
        <mn>8</mn><munder><menclose notation="updiagonalstrike"><mn>9</mn></menclose><mn>3</mn></munder>
      </mfrac>
      <mo>=</mo><mfrac><mn>8</mn><mn>15</mn></mfrac>
    </math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠁",
        "⠀⠀⠀⠉⠈⠱⠀⠀⠀⠀⠀⠀⠓⠀⠀⠀⠀⠀⠀⠓",
        "⠀⠀⠐⠒⠒⠒⠀⠐⠦⠀⠐⠒⠒⠒⠀⠐⠶⠀⠐⠒⠒",
        "⠀⠀⠀⠀⠑⠀⠀⠀⠀⠀⠀⠊⠈⠱⠀⠀⠀⠀⠀⠁⠑",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠉",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §4.3 -- the first row is the column headings, which are underlined. In print, there are lines around
/// every entry; the first row is known to be the headings because the other rows only have numbers.
/// A line above and below the table is optional.
#[test]
fn gtm_4_3_table_of_values() -> Result<()> {
    let expr = r#"<math><mtable frame="solid" rowlines="solid" columnlines="solid" columnalign="left">
        <mtr><mtd><mi>x</mi></mtd><mtd><mi>y</mi></mtd></mtr>
        <mtr><mtd><mrow><mo>−</mo><mn>1</mn></mrow></mtd><mtd><mrow><mo>−</mo><mn>2</mn></mrow></mtd></mtr>
        <mtr><mtd><mn>0</mn></mtd><mtd><mrow><mo>−</mo><mn>3</mn></mrow></mtd></mtr>
        <mtr><mtd><mn>1</mn></mtd><mtd><mrow><mo>−</mo><mn>2</mn></mrow></mtd></mtr>
        <mtr><mtd><mn>2</mn></mtd><mtd><mn>1</mn></mtd></mtr>
        <mtr><mtd><mn>3</mn></mtd><mtd><mn>6</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠭⠀⠀⠀⠀⠰⠽",
        "⠐⠒⠒⠒⠀⠀⠐⠒⠒⠒",
        "⠐⠤⠼⠁⠀⠀⠐⠤⠼⠃",
        "⠼⠚⠀⠀⠀⠀⠐⠤⠼⠉",
        "⠼⠁⠀⠀⠀⠀⠐⠤⠼⠃",
        "⠼⠃⠀⠀⠀⠀⠼⠁",
        "⠼⠉⠀⠀⠀⠀⠼⠋",
    ])?;
    return Ok(());
}

/// BANA Braille Formats 2016, 11.6 (compare with Sample 11-8) -- the line above the last row shows that it has the totals. The line is
/// only under the numbers, which are lined up by place value (GTM 4.3). Guide dots lead from short entries to the next column.
#[test]
fn formats_11_6_table_with_totals() -> Result<()> {
    let expr = r#"<math><mtable rowlines="none none solid">
        <mtr><mtd><mtext>repair</mtext></mtd><mtd><mn>4.59</mn></mtd></mtr>
        <mtr><mtd><mtext>labor</mtext></mtd><mtd><mn>19.1</mn></mtd></mtr>
        <mtr><mtd><mtext>tax</mtext></mtd><mtd><mn>102</mn></mtd></mtr>
        <mtr><mtd><mtext>total</mtext></mtd><mtd><mn>125.69</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠗⠑⠏⠁⠊⠗⠀⠀⠀⠀⠼⠙⠲⠑⠊",
        "⠇⠁⠃⠕⠗⠀⠀⠀⠀⠼⠁⠊⠲⠁",
        "⠞⠁⠭⠀⠐⠐⠀⠀⠼⠁⠚⠃",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠐⠒⠒⠒⠒⠒⠒",
        "⠞⠕⠞⠁⠇⠀⠀⠀⠼⠁⠃⠑⠲⠋⠊",
    ])?;
    return Ok(());
}

/// BANA Braille Formats 2016, 11.4.3, Sample 11-2 (without the box lines) -- "In Millions of Dollars" is over three columns, so its separation line is
/// as wide as they are. The sample's first heading is "Fiscal Year" on two lines; it is "Year" here because headings aren't wrapped yet.
#[test]
fn formats_11_2_table_with_sub_headings() -> Result<()> {
    let expr = r#"<math><mtable rowlines="none solid none" columnalign="right">
        <mtr><mtd rowspan="2"><mtext>Year</mtext></mtd><mtd columnspan="3"><mtext>In Millions of Dollars</mtext></mtd></mtr>
        <mtr><mtd><mtext>Total</mtext></mtd><mtd><mtext>Direct</mtext></mtd><mtd><mtext>Grants</mtext></mtd></mtr>
        <mtr><mtd><mn>1998</mn></mtd><mtd><mn>981,712</mn></mtd><mtd><mn>817,770</mn></mtd><mtd><mn>163,942</mn></mtd></mtr>
        <mtr><mtd><mn>1999</mn></mtd><mtd><mn>1,001,676</mn></mtd><mtd><mn>825,833</mn></mtd><mtd><mn>175,843</mn></mtd></mtr>
        <mtr><mtd><mn>2000</mn></mtd><mtd><mn>1,054,503</mn></mtd><mtd><mn>867,713</mn></mtd><mtd><mn>186,790</mn></mtd></mtr>
        <mtr><mtd><mn>2001</mn></mtd><mtd><mn>1,128,432</mn></mtd><mtd><mn>920,394</mn></mtd><mtd><mn>208,038</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠀⠀⠀⠀⠀⠀⠀⠠⠔⠀⠠⠍⠊⠇⠇⠊⠕⠝⠎⠀⠷⠀⠠⠙⠕⠇⠇⠜⠎",
        "⠀⠀⠀⠀⠀⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠠⠽⠑⠜⠀⠀⠀⠠⠞⠕⠞⠁⠇⠀⠀⠀⠀⠀⠀⠠⠙⠊⠗⠑⠉⠞⠀⠀⠀⠠⠛⠗⠁⠝⠞⠎",
        "⠐⠒⠒⠒⠒⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠒⠒⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒",
        "⠼⠁⠊⠊⠓⠀⠀⠀⠀⠼⠊⠓⠁⠂⠛⠁⠃⠀⠀⠼⠓⠁⠛⠂⠛⠛⠚⠀⠀⠼⠁⠋⠉⠂⠊⠙⠃",
        "⠼⠁⠊⠊⠊⠀⠀⠼⠁⠂⠚⠚⠁⠂⠋⠛⠋⠀⠀⠼⠓⠃⠑⠂⠓⠉⠉⠀⠀⠼⠁⠛⠑⠂⠓⠙⠉",
        "⠼⠃⠚⠚⠚⠀⠀⠼⠁⠂⠚⠑⠙⠂⠑⠚⠉⠀⠀⠼⠓⠋⠛⠂⠛⠁⠉⠀⠀⠼⠁⠓⠋⠂⠛⠊⠚",
        "⠼⠃⠚⠚⠁⠀⠀⠼⠁⠂⠁⠃⠓⠂⠙⠉⠃⠀⠀⠼⠊⠃⠚⠂⠉⠊⠙⠀⠀⠼⠃⠚⠓⠂⠚⠉⠓",
    ])?;
    return Ok(());
}

/// BANA Braille Formats 2016, 11.5.3, Sample 11-5 (the first part) -- a row heading that is for several rows isn't repeated: its area is blank
/// in the rows below. The sample has three blanks after the first column, but 11.2.5b has two.
#[test]
fn formats_11_5_implied_row_headings() -> Result<()> {
    let expr = r#"<math><mtable columnalign="left">
        <mtr><mtd rowspan="2"><mtext>Gender</mtext></mtd><mtd><mtext>Male</mtext></mtd><mtd><mn>22</mn><mo>%</mo></mtd></mtr>
        <mtr><mtd><mtext>Female</mtext></mtd><mtd><mn>78</mn><mo>%</mo></mtd></mtr>
        <mtr><mtd rowspan="4"><mtext>Ethnicity</mtext></mtd><mtd><mtext>White</mtext></mtd><mtd><mn>89</mn><mo>%</mo></mtd></mtr>
        <mtr><mtd><mtext>Asian</mtext></mtd><mtd><mn>5</mn><mo>%</mo></mtd></mtr>
        <mtr><mtd><mtext>Black</mtext></mtd><mtd><mn>3</mn><mo>%</mo></mtd></mtr>
        <mtr><mtd><mtext>Mixed/other</mtext></mtd><mtd><mn>3</mn><mo>%</mo></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠛⠢⠙⠻⠀⠐⠐⠀⠀⠠⠍⠁⠇⠑⠀⠐⠐⠐⠐⠀⠀⠼⠃⠃⠨⠴",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠋⠑⠍⠁⠇⠑⠀⠐⠐⠀⠀⠼⠛⠓⠨⠴",
        "⠠⠑⠹⠝⠊⠉⠰⠽⠀⠀⠠⠱⠊⠞⠑⠀⠐⠐⠐⠐⠀⠀⠼⠓⠊⠨⠴",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠁⠎⠊⠁⠝⠀⠐⠐⠐⠀⠀⠼⠑⠨⠴",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠃⠇⠁⠉⠅⠀⠐⠐⠐⠀⠀⠼⠉⠨⠴",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠍⠊⠭⠫⠸⠌⠕⠮⠗⠀⠀⠼⠉⠨⠴",
    ])?;
    return Ok(());
}

/// BANA Braille Formats 2016, 11.4.1-11.4.2 (not an example from the book) -- headings are left justified even if they are numbers, which are
/// otherwise lined up as in print (11.6.1d). There are no guide dots between headings (11.4.1b), so a blank heading stays blank, and it
/// doesn't have a separation line (11.4.2c). A number that is right justified leads to the next column without guide dots.
#[test]
fn table_with_years_as_headings() -> Result<()> {
    let expr = r#"<math><mtable rowlines="solid none" columnalign="right">
        <mtr><mtd></mtd><mtd><mn>1999</mn></mtd><mtd></mtd><mtd><mn>2000</mn></mtd></mtr>
        <mtr><mtd><mtext>rent</mtext></mtd><mtd><mn>12,500</mn></mtd><mtd><mtext>yes</mtext></mtd><mtd><mn>13,000</mn></mtd></mtr>
        <mtr><mtd><mtext>food</mtext></mtd><mtd><mn>900</mn></mtd><mtd><mtext>no</mtext></mtd><mtd><mn>8,700</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠀⠀⠀⠀⠀⠀⠼⠁⠊⠊⠊⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠃⠚⠚⠚",
        "⠀⠀⠀⠀⠀⠀⠐⠒⠒⠒⠒⠒⠒⠀⠀⠀⠀⠀⠀⠀⠐⠒⠒⠒⠒⠒⠒",
        "⠗⠢⠞⠀⠀⠀⠼⠁⠃⠂⠑⠚⠚⠀⠀⠽⠑⠎⠀⠀⠼⠁⠉⠂⠚⠚⠚",
        "⠋⠕⠕⠙⠀⠀⠀⠀⠀⠼⠊⠚⠚⠀⠀⠝⠕⠀⠀⠀⠀⠼⠓⠂⠛⠚⠚",
    ])?;
    return Ok(());
}

/// Text before a table is on a line of its own (BANA Braille Formats 2016, 11.2.5d). The signs of a sign chart are entries of a table, and so are the
/// arrows that show where the function increases or decreases.
#[test]
fn variation_table_after_text() -> Result<()> {
    let expr = r#"<math><mtext>b)&#xA0;</mtext><mtable>
        <mtr><mtd><mi>x</mi></mtd><mtd><mo>−</mo><mi>∞</mi></mtd><mtd></mtd><mtd><mn>7</mn></mtd><mtd></mtd><mtd><mo>+</mo><mi>∞</mi></mtd></mtr>
        <mtr><mtd><mi>f</mi></mtd><mtd><mo>−</mo><mi>∞</mi></mtd><mtd><mo>↗</mo></mtd><mtd><mo>−</mo><mn>1</mn></mtd><mtd><mo>↘</mo></mtd><mtd><mo>−</mo><mi>∞</mi></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠃⠐⠜",
        "",
        "⠰⠭⠀⠀⠐⠤⠼⠿⠀⠀⠐⠐⠐⠀⠀⠼⠛⠀⠀⠀⠀⠐⠐⠐⠀⠀⠐⠖⠼⠿",
        "⠰⠋⠀⠀⠐⠤⠼⠿⠀⠀⠰⠳⠎⠀⠀⠐⠤⠼⠁⠀⠀⠰⠳⠣⠀⠀⠐⠤⠼⠿",
    ])?;
    return Ok(());
}

/// Not from a spec: a made-up example of columns that are split at an operation sign without a comparison sign. They are parts of expressions, so
/// the alignment in print is followed as it is in a system of equations (GTM 15.7).
#[test]
fn expressions_split_at_operation() -> Result<()> {
    let expr = r#"<math><mtable columnalign="right left">
        <mtr><mtd><mn>2</mn><mi>x</mi></mtd><mtd><mo>+</mo><mn>3</mn><mi>y</mi></mtd></mtr>
        <mtr><mtd><mi>x</mi></mtd><mtd><mo>−</mo><mi>y</mi></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠃⠭⠐⠖⠼⠉⠽",
        "⠀⠀⠭⠐⠤⠽",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §15.2 (first example) -- material outside the matrix goes on the top line
#[test]
fn gtm_15_2_identity_matrix() -> Result<()> {
    let expr = r#"<math>
        <mi>I</mi><mo>=</mo>
        <mrow>
          <mo>(</mo>
          <mtable>
            <mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr>
            <mtr><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr>
          </mtable>
          <mo>)</mo>
        </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠊⠀⠐⠶⠀⠠⠐⠣⠼⠁⠀⠼⠚⠠⠐⠜",
        "⠀⠀⠀⠀⠀⠀⠠⠐⠣⠼⠚⠀⠼⠁⠠⠐⠜",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §15.2 (second example) -- minus signs stand out to the left of the column
#[test]
fn gtm_15_2_matrix_product() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>[</mo>
        <mtable>
          <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
          <mtr><mtd><mn>4</mn></mtd><mtd><mn>5</mn></mtd><mtd><mn>6</mn></mtd></mtr>
        </mtable>
        <mo>]</mo>
      </mrow>
      <mrow>
        <mo>[</mo>
        <mtable>
          <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr>
          <mtr><mtd><mrow><mo>-</mo><mn>3</mn></mrow></mtd><mtd><mn>4</mn></mtd></mtr>
          <mtr><mtd><mn>5</mn></mtd><mtd><mrow><mo>-</mo><mn>6</mn></mrow></mtd></mtr>
        </mtable>
        <mo>]</mo>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠨⠣⠼⠁⠀⠼⠃⠀⠼⠉⠠⠨⠜⠠⠨⠣⠀⠀⠼⠁⠀⠀⠀⠼⠃⠠⠨⠜",
        "⠠⠨⠣⠼⠙⠀⠼⠑⠀⠼⠋⠠⠨⠜⠠⠨⠣⠐⠤⠼⠉⠀⠀⠀⠼⠙⠠⠨⠜",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠨⠣⠀⠀⠼⠑⠀⠐⠤⠼⠋⠠⠨⠜",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §15.2 (third example)
#[test]
fn gtm_15_2_matrix_with_letters() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>(</mo>
        <mtable>
          <mtr><mtd><mi>a</mi></mtd><mtd><mrow><mo>-</mo><mi>b</mi></mrow></mtd></mtr>
          <mtr><mtd><mrow><mo>-</mo><mi>c</mi></mrow></mtd><mtd><mi>d</mi></mtd></mtr>
        </mtable>
        <mo>)</mo>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠐⠣⠀⠀⠁⠀⠐⠤⠃⠠⠐⠜",
        "⠠⠐⠣⠐⠤⠉⠀⠀⠀⠙⠠⠐⠜",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §15.3
/// The expected braille is NOT what GTM shows; GTM's braille is wrong in two ways:
/// * GTM 2014 uses a grade 1 passage (⠰⠰⠰ ... ⠰⠄). Under the current guidance (GTM 1.7.3, approved July 2025), a passage
///   is used only if three or more symbols-sequences need a grade 1 indicator. None do here: b, c, and d are next to
///   the vertical bars, which are not in the list of symbols that a letter "standing alone" can have next to it (RUEB 2.6.2).
/// * GTM's right bars are the normal vertical bar (⠸⠳), but the left ones are enlarged (⠠⠸⠳); both should be enlarged
///   (RUEB 11.8.1; GTM 15.4 uses enlarged bars on both sides).
///
/// GTM's braille: "⠰⠰⠰⠸⠳⠠⠏⠸⠳⠀⠐⠶⠀⠠⠸⠳⠁⠀⠃⠸⠳⠀⠐⠶⠀⠁⠙⠐⠤⠃⠉⠰⠄" / "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠸⠳⠉⠀⠙⠸⠳"
#[test]
fn gtm_15_3_determinant() -> Result<()> {
    let expr = r#"<math>
        <mo>|</mo><mi>P</mi><mo>|</mo><mo>=</mo>
        <mrow>
          <mo>|</mo>
          <mtable>
            <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr>
            <mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr>
          </mtable>
          <mo>|</mo>
        </mrow>
        <mo>=</mo><mi>a</mi><mi>d</mi><mo>-</mo><mi>b</mi><mi>c</mi>
      </math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠸⠳⠠⠏⠸⠳⠀⠐⠶⠀⠠⠸⠳⠁⠀⠃⠠⠸⠳⠀⠐⠶⠀⠁⠙⠐⠤⠃⠉",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠸⠳⠉⠀⠙⠠⠸⠳",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §15.4 -- the placement of the omission dots follows print: they are centered on the
/// entry above them
#[test]
fn gtm_15_4_omission_dots() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>|</mo>
        <mtable>
          <mtr>
            <mtd><msub><mi>a</mi><mn>11</mn></msub></mtd><mtd><msub><mi>a</mi><mn>12</mn></msub></mtd>
            <mtd><mo>⋯</mo></mtd><mtd><msub><mi>a</mi><mrow><mn>1</mn><mi>n</mi></mrow></msub></mtd>
          </mtr>
          <mtr>
            <mtd><msub><mi>a</mi><mn>21</mn></msub></mtd><mtd><msub><mi>a</mi><mn>22</mn></msub></mtd>
            <mtd><mo>⋯</mo></mtd><mtd><msub><mi>a</mi><mrow><mn>2</mn><mi>n</mi></mrow></msub></mtd>
          </mtr>
          <mtr><mtd><mo>.</mo></mtd><mtd><mo>.</mo></mtd><mtd><mo>⋯</mo></mtd><mtd><mo>.</mo></mtd></mtr>
          <mtr>
            <mtd><msub><mi>a</mi><mrow><mi>m</mi><mn>1</mn></mrow></msub></mtd>
            <mtd><msub><mi>a</mi><mrow><mi>m</mi><mn>2</mn></mrow></msub></mtd><mtd><mo>⋯</mo></mtd>
            <mtd><msub><mi>a</mi><mrow><mi>m</mi><mi>n</mi></mrow></msub></mtd>
          </mtr></mtable>
          <mo>|</mo>
        </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠰⠰⠠⠸⠳⠁⠢⠼⠁⠁⠀⠀⠀⠁⠢⠼⠁⠃⠀⠀⠀⠲⠲⠲⠀⠁⠢⠣⠼⠁⠝⠜⠠⠸⠳",
        "⠀⠀⠀⠠⠸⠳⠁⠢⠼⠃⠁⠀⠀⠀⠁⠢⠼⠃⠃⠀⠀⠀⠲⠲⠲⠀⠁⠢⠣⠼⠃⠝⠜⠠⠸⠳",
        "⠀⠀⠀⠠⠸⠳⠀⠀⠲⠀⠀⠀⠀⠀⠀⠀⠲⠀⠀⠀⠀⠀⠲⠲⠲⠀⠀⠀⠀⠲⠀⠀⠀⠠⠸⠳",
        "⠀⠀⠀⠠⠸⠳⠁⠢⠣⠍⠼⠁⠜⠀⠁⠢⠣⠍⠼⠃⠜⠀⠲⠲⠲⠀⠁⠢⠣⠍⠝⠜⠀⠠⠸⠳⠰⠄",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §15.4 (not an example from the book) -- the placement of the omission dots follows print, so they are
/// left justified or centered if they are in print, although the other entries are always left justified (§15.2)
#[test]
fn omission_dots_aligned_as_in_print() -> Result<()> {
    let expr = r#"<math><mrow><mo>(</mo><mtable columnalign="left center">
          <mtr><mtd><mn>1000</mn></mtd><mtd><mn>1000</mn></mtd></mtr>
          <mtr><mtd><mo>⋯</mo></mtd><mtd><mo>⋯</mo></mtd></mtr>
        </mtable><mo>)</mo></mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠐⠣⠼⠁⠚⠚⠚⠀⠼⠁⠚⠚⠚⠠⠐⠜",
        "⠠⠐⠣⠲⠲⠲⠀⠀⠀⠀⠲⠲⠲⠀⠠⠐⠜",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §15.6 (first form)
/// The expected braille is NOT what GTM 2014 shows: GTM has no grade 1 indicator before the bar under p (⠠⠱).
/// Under the current guidance (GTM 1.7, approved July 2025), the bar needs a grade 1 symbol indicator so that it isn't
/// read as a contraction: GTM 1.7.9 has B with a bar over as ⠠⠃⠰⠱. (1.7 has no bar-under example; the same reasoning applies.)
///
/// GTM's braille: "⠏⠠⠱⠀⠐⠶⠀⠠⠐⠣⠀⠀⠼⠃⠠⠐⠜" / "⠀⠀⠀⠀⠀⠀⠀⠠⠐⠣⠐⠤⠼⠁⠠⠐⠜"
#[test]
fn gtm_15_6_column_vector() -> Result<()> {
    let expr = r#"<math>
        <munder accentunder="true"><mi>p</mi><mo>_</mo></munder><mo>=</mo>
        <mrow>
          <mo>(</mo>
          <mtable><mtr><mtd><mn>2</mn></mtd></mtr><mtr><mtd><mrow><mo>-</mo><mn>1</mn></mrow></mtd></mtr></mtable>
          <mo>)</mo>
        </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠏⠰⠠⠱⠀⠐⠶⠀⠠⠐⠣⠀⠀⠼⠃⠠⠐⠜",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠠⠐⠣⠐⠤⠼⠁⠠⠐⠜",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §15.7 (first example) -- the text "Solve:" before the system, and the two-cell
/// indent under it, are not part of the math
#[test]
fn gtm_15_7_system_of_equations() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>{</mo>
        <mtable>
          <mtr>
            <mtd columnalign="right"><mi>x</mi></mtd><mtd><mo>+</mo></mtd>
            <mtd columnalign="right"><mn>2</mn><mi>y</mi></mtd><mtd columnalign="left"><mo>=</mo><mn>7</mn></mtd>
          </mtr>
          <mtr>
            <mtd columnalign="right"><mn>2</mn><mi>x</mi></mtd><mtd><mo>-</mo></mtd>
            <mtd columnalign="right"><mi>y</mi></mtd><mtd columnalign="left"><mo>=</mo><mo>-</mo><mn>4</mn></mtd>
          </mtr></mtable></mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠸⠣⠀⠀⠭⠐⠖⠼⠃⠽⠀⠐⠶⠀⠼⠛",
        "⠠⠸⠣⠼⠃⠭⠐⠤⠀⠰⠽⠀⠐⠶⠀⠐⠤⠼⠙",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §15.7 (second example) -- the conditions are not aligned in the braille; uses a grade 1 passage
#[test]
fn gtm_15_7_piecewise_function() -> Result<()> {
    let expr = r#"<math>
        <mi>f</mi><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow><mo>=</mo>
        <mrow>
          <mo>{</mo>
          <mtable>
            <mtr>
              <mtd columnalign="left"><mn>0</mn><mtext>&#xA0;if&#xA0;</mtext><mi>x</mi><mo>&lt;</mo><mn>0</mn></mtd>
            </mtr>
            <mtr>
              <mtd columnalign="left"><msup><mi>x</mi><mn>2</mn></msup><mtext>&#xA0;if&#xA0;</mtext><mi>x</mi><mo>&gt;</mo><mn>0</mn></mtd>
            </mtr></mtable></mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠰⠰⠋⠐⠣⠭⠐⠜⠀⠐⠶⠀⠠⠸⠣⠼⠚⠀⠊⠋⠀⠭⠀⠈⠣⠀⠼⠚",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠸⠣⠭⠔⠼⠃⠀⠊⠋⠀⠭⠀⠈⠜⠀⠼⠚⠰⠄",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §15.7 (not an example from the book) -- "Alignment should follow print": the equals signs are lined up
/// even if nothing else is, and equations that are centered (the default in MathML) stay centered.
#[test]
fn system_aligned_as_in_print() -> Result<()> {
    let expr = r#"<math><mtable columnalign="right left">
        <mtr><mtd><mn>2</mn><mi>x</mi></mtd><mtd><mo>=</mo><mn>6</mn></mtd></mtr>
        <mtr><mtd><mi>x</mi><mo>+</mo><mi>y</mi></mtd><mtd><mo>=</mo><mn>10</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠀⠼⠃⠭⠀⠐⠶⠀⠼⠋",
        "⠭⠐⠖⠽⠀⠐⠶⠀⠼⠁⠚",
    ])?;
    let expr = r#"<math><mrow><mo>{</mo><mtable>
        <mtr><mtd><mi>x</mi><mo>+</mo><mi>y</mi><mo>+</mo><mi>z</mi><mo>=</mo><mn>6</mn></mtd></mtr>
        <mtr><mtd><mi>x</mi><mo>=</mo><mi>y</mi></mtd></mtr>
      </mtable></mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠸⠣⠭⠐⠖⠽⠐⠖⠵⠀⠐⠶⠀⠼⠋",
        "⠠⠸⠣⠀⠀⠰⠭⠀⠐⠶⠀⠰⠽",
    ])?;
    return Ok(());
}

/// A letter that touches the enlarged grouping symbol of a system isn't standing alone (RUEB 2.6.2), as in a matrix (GTM §15.2), so it
/// doesn't have a grade 1 indicator.
#[test]
fn letter_next_to_fence_of_system() -> Result<()> {
    let expr = r#"<math><mrow><mo>{</mo><mtable columnalign="left">
        <mtr><mtd><mi>x</mi><mo>=</mo><mn>1</mn></mtd></mtr>
        <mtr><mtd><mi>y</mi><mo>=</mo><mn>2</mn></mtd></mtr>
      </mtable></mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠸⠣⠭⠀⠐⠶⠀⠼⠁",
        "⠠⠸⠣⠽⠀⠐⠶⠀⠼⠃",
    ])?;
    return Ok(());
}

/// A wide space between columns separates them in print; it doesn't add to the blank that separates them in braille, whichever entry it is in.
#[test]
fn wide_space_between_equations() -> Result<()> {
    for (space_at_end, space_at_start) in [(r#"<mspace width="2em"/>"#, ""), ("", r#"<mspace width="2em"/>"#)] {
        let expr = format!(r#"<math><mtable columnalign="right left left">
            <mtr><mtd><mi>x</mi></mtd><mtd><mo>=</mo><mn>2</mn>{space_at_end}</mtd><mtd>{space_at_start}<mi>y</mi><mo>=</mo><mn>3</mn></mtd></mtr>
            <mtr><mtd><mi>y</mi></mtd><mtd><mo>=</mo><mn>10</mn>{space_at_end}</mtd><mtd>{space_at_start}<mi>x</mi><mo>=</mo><mn>4</mn></mtd></mtr>
          </mtable></math>"#);
        test_braille_spatial("UEB", 40, &expr, &[
            "⠰⠰⠰⠭⠀⠐⠶⠀⠼⠃⠀⠀⠽⠀⠐⠶⠀⠼⠉",
            "⠀⠀⠀⠽⠀⠐⠶⠀⠼⠁⠚⠀⠭⠀⠐⠶⠀⠼⠙⠰⠄",
        ])?;
    }
    return Ok(());
}

/// A comparison sign that has a column to itself has a blank on both sides, as it does in an equation that isn't in a table. The signs are
/// centered in print.
#[test]
fn comparison_signs_in_their_own_column() -> Result<()> {
    let expr = r#"<math><mtable columnalign="right center left">
        <mtr><mtd><mi>x</mi></mtd><mtd><mo>≤</mo></mtd><mtd><mn>10</mn></mtd></mtr>
        <mtr><mtd><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>2</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠭⠀⠸⠈⠣⠀⠼⠁⠚",
        "⠰⠽⠀⠐⠶⠀⠀⠼⠃",
    ])?;
    return Ok(());
}

/// The values and conditions of a function aren't parts of the same expression, so there is a blank between them even without an "if".
#[test]
fn piecewise_function_without_if() -> Result<()> {
    let expr = r#"<math><mi>f</mi><mo>=</mo><mrow><mo>{</mo><mtable columnalign="left">
        <mtr><mtd><mi>x</mi></mtd><mtd><mi>x</mi><mo>≥</mo><mn>0</mn></mtd></mtr>
        <mtr><mtd><mo>−</mo><mi>x</mi></mtd><mtd><mi>x</mi><mo>&lt;</mo><mn>0</mn></mtd></mtr>
      </mtable></mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠰⠰⠋⠀⠐⠶⠀⠠⠸⠣⠭⠀⠀⠀⠭⠀⠸⠈⠜⠀⠼⠚",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠠⠸⠣⠐⠤⠭⠀⠭⠀⠈⠣⠀⠼⠚⠰⠄",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §1.4.3 -- the line length is assumed to be 40; dot 5 is the continuation indicator
#[test]
#[ignore = "step 6: line wrapping"]
fn gtm_1_4_3_continuation_indicator() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>(</mo>
        <mrow><mi>a</mi><mo>+</mo><mi>b</mi><mo>+</mo><mi>c</mi><mo>+</mo><mi>d</mi><mo>+</mo><mi>e</mi></mrow>
        <mo>)</mo>
      </mrow>
      <mrow>
        <mo>(</mo>
        <mrow><mi>f</mi><mo>+</mo><mi>g</mi><mo>+</mo><mi>h</mi><mo>+</mo><mi>i</mi><mo>+</mo><mi>j</mi></mrow>
        <mo>)</mo>
      </mrow>
      <mo>=</mo>
      <mrow>
        <mo>(</mo>
        <mrow><mn>1</mn><mo>+</mo><mn>2</mn><mo>+</mo><mn>3</mn><mo>+</mo><mn>4</mn><mo>+</mo><mn>5</mn></mrow>
        <mo>)</mo>
      </mrow>
      <mrow>
        <mo>(</mo>
        <mrow><mn>6</mn><mo>+</mo><mn>7</mn><mo>+</mo><mn>8</mn><mo>+</mo><mn>9</mn><mo>+</mo><mn>10</mn></mrow>
        <mo>)</mo>
      </mrow>
      <mo>=</mo><mn>600</mn>
    </math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠐⠣⠁⠐⠖⠃⠐⠖⠉⠐⠖⠙⠐⠖⠑⠐⠜⠐⠣⠋⠐⠖⠛⠐⠖⠓⠐⠖⠊⠐⠖⠚⠐⠜",
        "⠀⠀⠐⠶⠀⠐⠣⠼⠁⠐⠖⠼⠃⠐⠖⠼⠉⠐⠖⠼⠙⠐⠖⠼⠑⠐⠜⠐",
        "⠀⠀⠐⠣⠼⠋⠐⠖⠼⠛⠐⠖⠼⠓⠐⠖⠼⠊⠐⠖⠼⠁⠚⠐⠜⠀⠐⠶⠀⠼⠋⠚⠚",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 3.2 Spatial Arrangments, Example 1 (https://uebmath.aphtech.org/lesson3.2)
#[test]
#[ignore = "question: this source starts the separation line at the numbers; for now, it is under the sign too (CNIB, BANA 6-1)"]
fn aph_3_2_example_1() -> Result<()> {
    let expr = r#"<math><mstack><mn>44</mn><msrow><mo>+</mo><mn>51</mn></msrow><msline/><mn>95</mn></mstack></math>"#;
    test_braille_spatial_prefs("UEB", 40, vec![("UEB_UseSpatialNumericPassage", "false")], expr, &[
        "⠀⠀⠼⠙⠙",
        "⠐⠖⠼⠑⠁",
        "⠀⠀⠐⠒⠒",
        "⠀⠀⠼⠊⠑",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 3.2 Spatial Arrangments, Example 2 (https://uebmath.aphtech.org/lesson3.2)
#[test]
#[ignore = "question: this source starts the separation line at the numbers; for now, it is under the sign too (CNIB, BANA 6-1)"]
fn aph_3_2_example_2() -> Result<()> {
    let expr = r#"<math><mstack><mn>597</mn><msrow><mo>-</mo><mn>12</mn></msrow><msline/><mn>585</mn></mstack></math>"#;
    test_braille_spatial_prefs("UEB", 40, vec![("UEB_UseSpatialNumericPassage", "false")], expr, &[
        "⠀⠀⠼⠑⠊⠛",
        "⠐⠤⠼⠀⠁⠃",
        "⠀⠀⠐⠒⠒⠒",
        "⠀⠀⠼⠑⠓⠑",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 3.2 Spatial Arrangments, Example 3 (https://uebmath.aphtech.org/lesson3.2)
#[test]
#[ignore = "step 4: long division (lefttop)"]
fn aph_3_2_example_3() -> Result<()> {
    let expr = r#"<math><mlongdiv>
        <mn>4</mn><mn>3</mn><mn>12</mn>
        <msgroup><mn> 12</mn><msline length='2'/></msgroup>
      </mlongdiv></math>"#;
    test_braille_spatial_prefs("UEB", 40, vec![("UEB_UseSpatialNumericPassage", "false")], expr, &[
        "⠀⠀⠀⠀⠀⠀⠼⠉",
        "⠀⠀⠀⠐⠒⠒⠒⠒",
        "⠼⠙⠀⠸⠀⠼⠁⠃",
        "⠀⠀⠀⠀⠀⠼⠁⠃",
        "⠀⠀⠀⠀⠀⠐⠒⠒",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 3.2 Spatial Arrangments, Example 4 (https://uebmath.aphtech.org/lesson3.2)
#[test]
#[ignore = "step 4: long division (lefttop)"]
fn aph_3_2_example_4() -> Result<()> {
    let expr = r#"<math><mlongdiv>
        <mn>3</mn><mrow><mn>5</mn><mi>r</mi><mn>2</mn></mrow><mn>17</mn>
        <msgroup><mn> 15</mn><msline length='2'/></msgroup>
        <msgroup><mn>2</mn></msgroup>
      </mlongdiv></math>"#;
    test_braille_spatial_prefs("UEB", 40, vec![("UEB_UseSpatialNumericPassage", "false")], expr, &[
        "⠀⠀⠀⠀⠀⠀⠼⠑⠀⠗⠼⠃",
        "⠀⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠼⠉⠀⠸⠀⠼⠁⠛",
        "⠀⠀⠀⠀⠀⠼⠁⠑",
        "⠀⠀⠀⠀⠀⠐⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠼⠃",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 3.2 Spatial Arrangments, Example 5 (https://uebmath.aphtech.org/lesson3.2)
#[test]
#[ignore = "question: this source starts the separation line at the numbers; for now, it is under the sign too (CNIB, BANA 6-1)"]
fn aph_3_2_example_5() -> Result<()> {
    let expr = r#"<math><mstack><mn>389</mn><msrow><mo>-</mo><mn>62</mn></msrow><msline/><mn>327</mn></mstack></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠉⠓⠊",
        "⠀⠀⠐⠤⠀⠋⠃",
        "⠀⠀⠀⠀⠐⠒⠒",
        "⠀⠀⠀⠀⠉⠃⠛",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 3.2 Spatial Arrangments, Example 6 (https://uebmath.aphtech.org/lesson3.2)
#[test]
#[ignore = "question: this source starts the separation line at the numbers; for now, it is under the sign too (CNIB, BANA 6-1)"]
fn aph_3_2_example_6() -> Result<()> {
    let expr = r#"<math><mstack charspacing="loose">
        <mn>132</mn>
        <msrow><mo>×</mo><none/><mn>15</mn></msrow>
        <msline/>
        <mn>660</mn>
        <msrow position="1"><mn>132</mn></msrow>
        <msline/>
        <mn>1980</mn>
      </mstack></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠁⠉⠃",
        "⠀⠀⠐⠦⠀⠁⠑",
        "⠀⠀⠀⠐⠒⠒⠒",
        "⠀⠀⠀⠀⠋⠋⠚",
        "⠀⠀⠀⠁⠉⠃",
        "⠀⠀⠀⠐⠒⠒⠒",
        "⠀⠀⠀⠁⠊⠓⠚",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 3.2 Spatial Arrangments, Example 7 (https://uebmath.aphtech.org/lesson3.2)
#[test]
#[ignore = "step 4: long division (lefttop)"]
fn aph_3_2_example_7() -> Result<()> {
    let expr = r#"<math><mlongdiv>
        <mn>4</mn><mn>31</mn><mn>124</mn>
        <msgroup position='1' shift='-1'>
          <msgroup><mn> 12</mn><msline length='2'/></msgroup>
          <msgroup><mn>4</mn><mn>4</mn><msline length='2' /></msgroup>
        </msgroup></mlongdiv></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠀⠀⠀⠉⠁",
        "⠀⠀⠀⠀⠐⠒⠒⠒⠒",
        "⠀⠀⠙⠀⠸⠀⠁⠃⠙",
        "⠀⠀⠀⠀⠀⠀⠁⠃",
        "⠀⠀⠀⠀⠀⠀⠐⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠙",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠙",
        "⠀⠀⠀⠀⠀⠀⠐⠒⠒",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 3.2 Spatial Arrangments, Example 8 (https://uebmath.aphtech.org/lesson3.2)
#[test]
#[ignore = "step 4: long division (lefttop)"]
fn aph_3_2_example_8() -> Result<()> {
    let expr = r#"<math><mlongdiv>
        <mn>4</mn><mrow><mn>64</mn><mi>r</mi><mn>1</mn></mrow><mn>257</mn>
        <msgroup position='1' shift='-1'><mn> 24</mn><msline length='2'/></msgroup>
        <msgroup><mn>17</mn><mn>16</mn><msline length='2' /></msgroup>
        <mn>1</mn>
      </mlongdiv></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠀⠀⠀⠋⠙⠀⠗⠼⠁",
        "⠀⠀⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠙⠀⠸⠀⠃⠑⠛",
        "⠀⠀⠀⠀⠀⠀⠃⠙",
        "⠀⠀⠀⠀⠀⠀⠐⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠁⠛",
        "⠀⠀⠀⠀⠀⠀⠀⠁⠋",
        "⠀⠀⠀⠀⠀⠀⠀⠐⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠁",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 7.3: Matrices, Example 1 (https://uebmath.aphtech.org/lesson7.3)
#[test]
fn aph_7_3_example_1() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>[</mo>
        <mtable>
          <mtr><mtd><mn>3</mn></mtd><mtd><mn>8</mn></mtd></mtr>
          <mtr><mtd><mn>4</mn></mtd><mtd><mn>6</mn></mtd></mtr>
        </mtable>
        <mo>]</mo>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠨⠣⠼⠉⠀⠼⠓⠠⠨⠜",
        "⠠⠨⠣⠼⠙⠀⠼⠋⠠⠨⠜",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 7.3: Matrices, Example 2 (https://uebmath.aphtech.org/lesson7.3)
#[test]
fn aph_7_3_example_2() -> Result<()> {
    let expr = r#"<math><mrow>
        <mi>V</mi><mo>=</mo><mn>7</mn><mo>[</mo>
        <mtable>
          <mtr><mtd><mn>7</mn></mtd><mtd><mn>8</mn></mtd></mtr>
          <mtr><mtd><mn>7</mn></mtd><mtd><mn>6</mn></mtd></mtr>
        </mtable>
        <mo>]</mo>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠠⠧⠀⠐⠶⠀⠼⠛⠀⠠⠨⠣⠼⠛⠀⠼⠓⠠⠨⠜",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠨⠣⠼⠛⠀⠼⠋⠠⠨⠜",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 7.3: Matrices, Example 3 (https://uebmath.aphtech.org/lesson7.3)
#[test]
fn aph_7_3_example_3() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>(</mo>
        <mtable>
          <mtr><mtd><mn>8</mn></mtd><mtd><mn>0</mn></mtd></mtr>
          <mtr><mtd><mn>8</mn></mtd><mtd><mn>-4</mn></mtd></mtr>
        </mtable>
        <mo>)</mo>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠐⠣⠼⠓⠀⠀⠀⠼⠚⠠⠐⠜",
        "⠠⠐⠣⠼⠓⠀⠐⠤⠼⠙⠠⠐⠜",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 7.3: Matrices, Example 4 (https://uebmath.aphtech.org/lesson7.3)
#[test]
fn aph_7_3_example_4() -> Result<()> {
    let expr = r#"<math><mrow>
        <mi>B</mi><mo>=</mo><mo>[</mo>
        <mtable>
          <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
          <mtr><mtd><mn>4</mn></mtd><mtd><mn>5</mn></mtd><mtd><mn>6</mn></mtd></mtr>
          <mtr><mtd><mn>7</mn></mtd><mtd><mn>8</mn></mtd><mtd><mn>9</mn></mtd></mtr>
        </mtable>
        <mo>]</mo>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠠⠃⠀⠐⠶⠀⠠⠨⠣⠼⠁⠀⠼⠃⠀⠼⠉⠠⠨⠜",
        "⠀⠀⠀⠀⠀⠀⠀⠠⠨⠣⠼⠙⠀⠼⠑⠀⠼⠋⠠⠨⠜",
        "⠀⠀⠀⠀⠀⠀⠀⠠⠨⠣⠼⠛⠀⠼⠓⠀⠼⠊⠠⠨⠜",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 7.3: Matrices, Example 5 (https://uebmath.aphtech.org/lesson7.3)
#[test]
fn aph_7_3_example_5() -> Result<()> {
    let expr = r#"<math><mrow>
        <mtext>Find</mtext><mspace width='.3em' /><mn>2</mn><mo>[</mo>
        <mtable>
          <mtr><mtd><mn>2</mn></mtd><mtd><mn>-4</mn></mtd><mtd><mn>1</mn></mtd></mtr>
          <mtr><mtd><mn>0</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>-7</mn></mtd></mtr>
        </mtable>
        <mo>]</mo>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠋⠔⠙⠀⠼⠃⠀⠠⠨⠣⠼⠃⠀⠐⠤⠼⠙⠀⠀⠀⠼⠁⠠⠨⠜",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠠⠨⠣⠼⠚⠀⠀⠀⠼⠃⠀⠐⠤⠼⠛⠠⠨⠜",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 7.3: Matrices, Example 6 (https://uebmath.aphtech.org/lesson7.3)
#[test]
fn aph_7_3_example_6() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>|</mo>
        <mtable>
          <mtr><mtd><mn>6</mn></mtd><mtd><mn>-4</mn></mtd></mtr>
          <mtr><mtd><mn>0</mn></mtd><mtd><mn>2</mn></mtd></mtr>
        </mtable>
        <mo>|</mo>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠸⠳⠼⠋⠀⠐⠤⠼⠙⠠⠸⠳",
        "⠠⠸⠳⠼⠚⠀⠀⠀⠼⠃⠠⠸⠳",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 7.3: Matrices, Example 7 (https://uebmath.aphtech.org/lesson7.3)
#[test]
fn aph_7_3_example_7() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>[</mo>
        <mtable>
          <mtr><mtd><mn>1</mn></mtd><mtd><mi>x</mi></mtd><mtd><mn>-4</mn></mtd></mtr>
          <mtr><mtd><mn>2</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>5</mn></mtd></mtr>
        </mtable>
        <mo>]</mo>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠨⠣⠼⠁⠀⠰⠭⠀⠐⠤⠼⠙⠠⠨⠜",
        "⠠⠨⠣⠼⠃⠀⠼⠚⠀⠀⠀⠼⠑⠠⠨⠜",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 9.0: Subscripts, Example 16 (https://uebmath.aphtech.org/lesson9.0)
#[test]
fn aph_9_0_example_16() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>[</mo>
        <mtable>
          <mtr><mtd><msub><mi>a</mi><mn>11</mn></msub></mtd><mtd><msub><mi>a</mi><mn>12</mn></msub></mtd></mtr>
          <mtr><mtd><msub><mi>a</mi><mn>21</mn></msub></mtd><mtd><msub><mi>a</mi><mn>22</mn></msub></mtd></mtr>
        </mtable>
        <mo>]</mo>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠰⠰⠠⠨⠣⠁⠢⠼⠁⠁⠀⠁⠢⠼⠁⠃⠠⠨⠜",
        "⠀⠀⠀⠠⠨⠣⠁⠢⠼⠃⠁⠀⠁⠢⠼⠃⠃⠠⠨⠜⠰⠄",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 9.2: Vectors, Example 7 (https://uebmath.aphtech.org/lesson9.2)
/// The expected braille is NOT what APH shows: APH uses a grade 1 word indicator (⠰⠰) at the start of the vector.
/// Under the current guidance (GTM 1.7.3(a), approved July 2025), a symbols-sequence that needs only one grade 1
/// indicator gets a grade 1 symbol indicator, here before the arrow (⠳ would otherwise be "ou"). GTM 1.7.9 has the same
/// case: M with a left right arrow above is ⠠⠍⠨⠔⠰⠳⠺⠗⠕.
///
/// APH's braille: "⠰⠰⠧⠨⠔⠳⠈⠗⠕⠀⠐⠶⠀⠠⠨⠣⠼⠑⠠⠨⠜" / "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠨⠣⠼⠚⠠⠨⠜"
#[test]
fn aph_9_2_example_7() -> Result<()> {
    let expr = r#"<math><mrow>
        <mover><mi>v</mi><mo>⇀</mo></mover><mo>=</mo><mo>[</mo>
        <mtable><mtr><mtd><mn>5</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd></mtr></mtable><mo>]</mo>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠧⠨⠔⠰⠳⠈⠗⠕⠀⠐⠶⠀⠠⠨⠣⠼⠑⠠⠨⠜",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠨⠣⠼⠚⠠⠨⠜",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 9.2: Vectors, Example 8 (https://uebmath.aphtech.org/lesson9.2)
/// The expected braille is NOT what APH shows: APH uses a grade 1 word indicator (⠰⠰) at the start of the vector.
/// Under the current guidance (GTM 1.7.3(a), approved July 2025), a symbols-sequence that needs only one grade 1
/// indicator gets a grade 1 symbol indicator, here before the arrow (⠳ would otherwise be "ou"). GTM 1.7.9 has the same
/// case: M with a left right arrow above is ⠠⠍⠨⠔⠰⠳⠺⠗⠕.
///
/// APH's braille: "⠰⠰⠁⠨⠔⠳⠈⠗⠕⠀⠐⠶⠀⠠⠨⠣⠀⠀⠼⠋⠠⠨⠜" / "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠨⠣⠐⠤⠼⠃⠠⠨⠜"
#[test]
fn aph_9_2_example_8() -> Result<()> {
    let expr = r#"<math><mrow>
        <mover><mi>a</mi><mo>⇀</mo></mover><mo>=</mo><mo>[</mo>
        <mtable><mtr><mtd><mn>6</mn></mtd></mtr><mtr><mtd><mn>-2</mn></mtd></mtr></mtable><mo>]</mo>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠁⠨⠔⠰⠳⠈⠗⠕⠀⠐⠶⠀⠠⠨⠣⠀⠀⠼⠋⠠⠨⠜",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠨⠣⠐⠤⠼⠃⠠⠨⠜",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, Lesson 10.0: Sigma Notation, Example 7 (https://uebmath.aphtech.org/lesson10.0) -- the line length is assumed to be 40
#[test]
#[ignore = "step 6: line wrapping"]
fn aph_10_0_example_7() -> Result<()> {
    let expr = r#"<math><mstyle displaystyle="true">
        <mrow>
          <munderover><mo>∑</mo><mrow><mi>t</mi><mo>=</mo><mn>1</mn></mrow><mn>3</mn></munderover><mn>2</mn>
          <mo>&#x2062;</mo><mi>t</mi><mo>=</mo><mn>2</mn><mo>(</mo><mn>1</mn><mo>)</mo><mo>+</mo><mn>2</mn>
          <mo>(</mo><mn>2</mn><mo>)</mo><mo>+</mo><mn>2</mn><mo>(</mo><mn>3</mn><mo>)</mo>
        </mrow></mstyle></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠰⠰⠠⠨⠎⠨⠢⠣⠞⠐⠶⠼⠁⠜⠨⠔⠼⠉⠼⠃⠞⠀⠐⠶⠀⠼⠃⠐⠣⠼⠁⠐⠜",
        "⠐⠖⠼⠃⠐⠣⠼⠃⠐⠜⠐⠖⠼⠃⠐⠣⠼⠉⠐⠜⠰⠄",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, 10.7 Chemistry, Example 7 (https://uebmath.aphtech.org/lesson10.7) -- the line length is assumed to be 40
#[test]
#[ignore = "step 6: line wrapping"]
fn aph_10_7_example_7() -> Result<()> {
    let expr = r#"<math><mrow>
        <msub><mi>Fe</mi><mn>2</mn></msub>
        <msub><mrow><mo>(</mo><mi>S</mi><msub><mi>O</mi><mn>4</mn></msub><mo>)</mo></mrow><mn>3</mn></msub>
        <mo>+</mo><mn>6</mn><mi>KOH</mi><mo>&#8652;</mo><mn>3</mn><msub><mi>K</mi><mn>2</mn></msub><mi>S</mi>
        <msub><mi>O</mi><mn>4</mn></msub><mo>+</mo><mn>2</mn><mi>Fe</mi>
        <msub><mrow><mo>(</mo><mi>OH</mi><mo>)</mo></mrow><mn>3</mn></msub>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠋⠑⠰⠢⠼⠃⠐⠣⠠⠎⠠⠕⠢⠼⠙⠐⠜⠢⠼⠉⠐⠖⠼⠋⠠⠅⠠⠕⠠⠓",
        "⠀⠀⠘⠸⠶⠀⠼⠉⠠⠅⠢⠼⠃⠠⠎⠠⠕⠢⠼⠙⠐⠖⠼⠃⠠⠋⠑⠐⠣⠠⠕⠠⠓⠐⠜⠢⠼⠉",
    ])?;
    return Ok(());
}

/// APH UEB Math Tutorial, 10.7 Chemistry, Example 8 (https://uebmath.aphtech.org/lesson10.7) -- the line length is assumed to be 40
#[test]
#[ignore = "step 6: line wrapping"]
fn aph_10_7_example_8() -> Result<()> {
    let expr = r#"<math><mrow>
        <mn>2</mn><msub><mi>C</mi><mn>2</mn></msub><msub><mi>H</mi><mn>2</mn></msub><mo>+</mo><mn>5</mn>
        <msub><mi>O</mi><mn>2</mn></msub><mo>&#8652;</mo><mn>4</mn><mi>C</mi><msub><mi>O</mi><mn>2</mn></msub>
        <mo>+</mo><mn>2</mn><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠃⠠⠉⠢⠼⠃⠠⠓⠢⠼⠃⠐⠖⠼⠑⠠⠕⠢⠼⠃",
        "⠀⠀⠘⠸⠶⠀⠼⠙⠠⠉⠠⠕⠢⠼⠃⠐⠖⠼⠃⠠⠓⠢⠼⠃⠠⠕",
    ])?;
    return Ok(());
}

/// CNIB UEB Technical (2016), Practice C, question 1 -- numeric indicators are used for each number; the space in the numbers is a numeric space
#[test]
fn cnib_c1_addition_numeric_indicators() -> Result<()> {
    let expr = r#"<math><mstack>
        <mn>435&#xA0;639</mn>
        <msrow><mo>+</mo><mn>2&#xA0;345</mn></msrow>
        <msline/>
      </mstack></math>"#;
    test_braille_spatial_prefs("UEB", 40, vec![("UEB_UseSpatialNumericPassage", "false")], expr, &[
        "⠀⠀⠼⠙⠉⠑⠐⠋⠉⠊",
        "⠐⠖⠼⠀⠀⠃⠐⠉⠙⠑",
        "⠐⠒⠒⠒⠒⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// CNIB UEB Technical (2016), Practice C, question 2 -- numeric indicators are used for each number
#[test]
fn cnib_c2_multiplication_numeric_indicators() -> Result<()> {
    let expr = r#"<math><mstack>
        <mn>904</mn>
        <msrow><mo>×</mo><mn>21</mn></msrow>
        <msline/>
        <mn>904</mn>
        <msrow position="1"><mn>1808</mn></msrow>
        <msline/>
        <mn>18984</mn>
      </mstack></math>"#;
    test_braille_spatial_prefs("UEB", 40, vec![("UEB_UseSpatialNumericPassage", "false")], expr, &[
        "⠀⠀⠼⠊⠚⠙",
        "⠐⠦⠼⠀⠃⠁",
        "⠐⠒⠒⠒⠒⠒",
        "⠼⠀⠀⠊⠚⠙",
        "⠼⠁⠓⠚⠓",
        "⠐⠒⠒⠒⠒⠒",
        "⠼⠁⠓⠊⠓⠙",
    ])?;
    return Ok(());
}

/// CNIB UEB Technical (2016), Practice C, question 3 -- the length and position of the lines follow print.
/// Golden changed: in the answer, the problem is placed after the question number ("#c4"); here, without it, the
/// arrangement is indented two cells inside the numeric passage (as in GTM 4.1.1, BANA 2026 Example 6-1, APH 3.2)
#[test]
#[ignore = "step 4: long division (lefttop)"]
fn cnib_c3_long_division_numeric_passage() -> Result<()> {
    let expr = r#"<math><mlongdiv>
        <mn>2</mn><mn>55</mn><mn>110</mn>
        <msrow position="1"><mn>10</mn></msrow>
        <msline length="2" position="1"/>
        <mn>10</mn><mn>10</mn>
        <msline length="1"/>
        <mn>0</mn>
      </mlongdiv></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠀⠀⠀⠑⠑",
        "⠀⠀⠀⠀⠐⠒⠒⠒⠒",
        "⠀⠀⠃⠀⠸⠀⠁⠁⠚",
        "⠀⠀⠀⠀⠀⠀⠁⠚",
        "⠀⠀⠀⠀⠀⠀⠐⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠁⠚",
        "⠀⠀⠀⠀⠀⠀⠀⠁⠚",
        "⠀⠀⠀⠀⠀⠀⠀⠐⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠚",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// CNIB UEB Technical (2016), Practice C, question 4 -- in the answer, questions 4-7 are side by side in one numeric passage,
/// each after its question number ("#d4" etc.); here each has its own passage. Golden changed: the arrangement is indented
/// two cells inside the passage (as in GTM 4.1.1, BANA 2026 Example 6-1, APH 3.2), not placed after a question number
#[test]
fn cnib_c4_addition_numeric_passage() -> Result<()> {
    let expr = r#"<math><mstack><mn>23</mn><msrow><mo>+</mo><mn>15</mn></msrow><msline/></mstack></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠃⠉",
        "⠀⠀⠐⠖⠁⠑",
        "⠀⠀⠐⠒⠒⠒",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// CNIB UEB Technical (2016), Practice C, question 5 -- in the answer, questions 4-7 are side by side in one numeric passage,
/// each after its question number ("#d4" etc.); here each has its own passage. Golden changed: the arrangement is indented
/// two cells inside the passage (as in GTM 4.1.1, BANA 2026 Example 6-1, APH 3.2), not placed after a question number
#[test]
fn cnib_c5_decimal_subtraction_numeric_passage() -> Result<()> {
    let expr = r#"<math><mstack><mn>12.2</mn><msrow><mo>-</mo><mn>11.7</mn></msrow><msline/></mstack></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠁⠃⠲⠃",
        "⠀⠀⠐⠤⠁⠁⠲⠛",
        "⠀⠀⠐⠒⠒⠒⠒⠒",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// CNIB UEB Technical (2016), Practice C, question 6 -- in the answer, questions 4-7 are side by side in one numeric passage,
/// each after its question number ("#d4" etc.); here each has its own passage. Golden changed: the arrangement is indented
/// two cells inside the passage (as in GTM 4.1.1, BANA 2026 Example 6-1, APH 3.2), not placed after a question number
#[test]
fn cnib_c6_decimal_addition_numeric_passage() -> Result<()> {
    let expr = r#"<math><mstack><mn>93.94</mn><msrow><mo>+</mo><mn>3.83</mn></msrow><msline/></mstack></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠊⠉⠲⠊⠙",
        "⠀⠀⠐⠖⠀⠉⠲⠓⠉",
        "⠀⠀⠐⠒⠒⠒⠒⠒⠒",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// CNIB UEB Technical (2016), Practice C, question 7 -- in the answer, questions 4-7 are side by side in one numeric passage,
/// each after its question number ("#d4" etc.); here each has its own passage. Golden changed: the arrangement is indented
/// two cells inside the passage (as in GTM 4.1.1, BANA 2026 Example 6-1, APH 3.2), not placed after a question number
#[test]
fn cnib_c7_money_subtraction_numeric_passage() -> Result<()> {
    let expr = r#"<math><mstack>
        <msrow><mi>$</mi><mn>4.99</mn></msrow>
        <msrow><mo>-</mo><mn>1.02</mn></msrow>
        <msline/>
      </mstack></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠈⠎⠙⠲⠊⠊",
        "⠀⠀⠐⠤⠁⠲⠚⠃",
        "⠀⠀⠐⠒⠒⠒⠒⠒",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// CNIB UEB Technical (2016), Practice D, question 1 -- needs a way to ask for spatial fractions (preference TBD)
#[test]
#[ignore = "step 8: spatial fractions"]
fn cnib_d1_spatial_fractions_numeric_indicators() -> Result<()> {
    let expr = r#"<math>
        <mfrac><mn>2</mn><mn>16</mn></mfrac><mo>+</mo><mfrac><mn>2</mn><mn>16</mn></mfrac><mo>=</mo>
        <mfrac><mn>4</mn><mn>16</mn></mfrac><mo>=</mo><mfrac><mn>1</mn><mn>4</mn></mfrac>
      </math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠃⠀⠀⠀⠀⠀⠼⠃⠀⠀⠀⠀⠀⠼⠙⠀⠀⠀⠀⠀⠼⠁",
        "⠐⠒⠒⠀⠐⠖⠀⠐⠒⠒⠀⠐⠶⠀⠐⠒⠒⠀⠐⠶⠀⠐⠒",
        "⠼⠁⠋⠀⠀⠀⠀⠼⠁⠋⠀⠀⠀⠀⠼⠁⠋⠀⠀⠀⠀⠼⠙",
    ])?;
    return Ok(());
}

/// CNIB UEB Technical (2016), Practice L, question 1
#[test]
fn cnib_l1_matrix_with_negative_numbers() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>(</mo>
        <mtable>
          <mtr><mtd><mn>1</mn></mtd><mtd><mrow><mo>-</mo><mn>2</mn></mrow></mtd></mtr>
          <mtr><mtd><mrow><mo>-</mo><mn>3</mn></mrow></mtd><mtd><mn>4</mn></mtd></mtr>
        </mtable>
        <mo>)</mo>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠐⠣⠀⠀⠼⠁⠀⠐⠤⠼⠃⠠⠐⠜",
        "⠠⠐⠣⠐⠤⠼⠉⠀⠀⠀⠼⠙⠠⠐⠜",
    ])?;
    return Ok(());
}

/// CNIB UEB Technical (2016), Practice L, question 2
#[test]
#[ignore = "CNIB lets ⠰ stick out to the left of the column like a minus sign, but GTM 15.2 has only minus signs as an exception"]
fn cnib_l2_matrix_with_letters() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>[</mo>
        <mtable>
          <mtr><mtd><mrow><mo>-</mo><mi>m</mi></mrow></mtd><mtd><mi>n</mi></mtd></mtr>
          <mtr><mtd><mi>p</mi></mtd><mtd><mrow><mn>3</mn><mi>q</mi></mrow></mtd></mtr>
        </mtable>
        <mo>]</mo>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠨⠣⠐⠤⠍⠀⠰⠝⠀⠠⠨⠜",
        "⠠⠨⠣⠀⠰⠏⠀⠼⠉⠟⠠⠨⠜",
    ])?;
    return Ok(());
}

/// CNIB UEB Technical (2016), Practice L, question 3 -- the grade 1 passage indicator and terminator are on lines of their own, after the dot locator for "use"
#[test]
#[ignore = "the matrix is right, but MathCAT doesn't put the passage indicators on lines of their own with dot locators (CNIB says that they \"may be\")"]
fn cnib_l3_determinant_with_omission_dots() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>|</mo>
        <mtable>
          <mtr>
            <mtd><msub><mi>a</mi><mn>11</mn></msub></mtd><mtd><msub><mi>a</mi><mn>12</mn></msub></mtd>
            <mtd><mo>⋯</mo></mtd><mtd><msub><mi>a</mi><mrow><mn>1</mn><mi>n</mi></mrow></msub></mtd>
          </mtr>
          <mtr>
            <mtd><msub><mi>a</mi><mn>21</mn></msub></mtd><mtd><msub><mi>a</mi><mn>22</mn></msub></mtd>
            <mtd><mo>⋯</mo></mtd><mtd><msub><mi>a</mi><mrow><mn>2</mn><mi>n</mi></mrow></msub></mtd>
          </mtr>
          <mtr><mtd><mo>.</mo></mtd><mtd><mo>.</mo></mtd><mtd><mo>⋯</mo></mtd><mtd><mo>.</mo></mtd></mtr>
          <mtr>
            <mtd><msub><mi>a</mi><mrow><mi>r</mi><mn>1</mn></mrow></msub></mtd>
            <mtd><msub><mi>a</mi><mrow><mi>r</mi><mn>2</mn></mrow></msub></mtd><mtd><mo>⋯</mo></mtd>
            <mtd><msub><mi>a</mi><mrow><mi>r</mi><mi>n</mi></mrow></msub></mtd>
          </mtr></mtable>
          <mo>|</mo>
        </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠐⠐⠿⠰⠰⠰",
        "⠀⠀⠠⠸⠳⠁⠢⠼⠁⠁⠀⠀⠀⠁⠢⠼⠁⠃⠀⠀⠀⠲⠲⠲⠀⠁⠢⠣⠼⠁⠝⠜⠠⠸⠳",
        "⠀⠀⠠⠸⠳⠁⠢⠼⠃⠁⠀⠀⠀⠁⠢⠼⠃⠃⠀⠀⠀⠲⠲⠲⠀⠁⠢⠣⠼⠃⠝⠜⠠⠸⠳",
        "⠀⠀⠠⠸⠳⠀⠀⠲⠀⠀⠀⠀⠀⠀⠀⠲⠀⠀⠀⠀⠀⠲⠲⠲⠀⠀⠀⠀⠲⠀⠀⠀⠠⠸⠳",
        "⠀⠀⠠⠸⠳⠁⠢⠣⠗⠼⠁⠜⠀⠁⠢⠣⠗⠼⠃⠜⠀⠲⠲⠲⠀⠁⠢⠣⠗⠝⠜⠀⠠⠸⠳",
        "⠐⠐⠿⠰⠄",
    ])?;
    return Ok(());
}

/// CNIB UEB Technical (2016), Practice L, question 5 -- r is left adjusted (GTM 15.2), so it touches the enlarged bracket and doesn't
/// stand alone: no grade 1 indicator (see also c in BANA 2026 Example 5-5)
#[test]
fn cnib_l5_vector() -> Result<()> {
    let expr = r#"<math>
        <mi mathvariant="bold">v</mi><mo>=</mo>
        <mrow>
          <mo>[</mo>
          <mtable><mtr><mtd><mi>r</mi></mtd></mtr><mtr><mtd><mrow><mo>∠</mo><mi>θ</mi></mrow></mtd></mtr></mtable>
          <mo>]</mo>
        </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠘⠆⠰⠧⠀⠐⠶⠀⠠⠨⠣⠗⠀⠀⠀⠠⠨⠜",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠠⠨⠣⠸⠪⠨⠹⠠⠨⠜",
    ])?;
    return Ok(());
}

/// CNIB UEB Technical (2016), Practice L, question 6 -- the words in the conditions are contracted
#[test]
fn cnib_l6_piecewise_function() -> Result<()> {
    let expr = r#"<math>
        <mi>f</mi><mrow><mo>(</mo><mi>n</mi><mo>)</mo></mrow><mo>=</mo>
        <mrow>
          <mo>{</mo>
          <mtable>
            <mtr>
              <mtd columnalign="left"><mi>n</mi><mo>+</mo><mn>5</mn></mtd>
              <mtd columnalign="left"><mtext>if</mtext><mi>n</mi><mtext>is even</mtext></mtd>
            </mtr>
            <mtr>
              <mtd columnalign="left"><mi>n</mi><mo>-</mo><mn>5</mn></mtd>
              <mtd columnalign="left"><mtext>if</mtext><mi>n</mi><mtext>is odd</mtext></mtd>
            </mtr></mtable></mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠋⠐⠣⠝⠐⠜⠀⠐⠶⠀⠠⠸⠣⠝⠐⠖⠼⠑⠀⠊⠋⠀⠰⠝⠀⠊⠎⠀⠑⠧⠢",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠸⠣⠝⠐⠤⠼⠑⠀⠊⠋⠀⠰⠝⠀⠊⠎⠀⠕⠙⠙",
    ])?;
    return Ok(());
}


/// BANA Guidance on Transcribing Mathematics and Science in UEB (2026), Example 5-5 -- grade 1 symbol indicator
/// for b, which stands alone (RUEB 2.6.1); c touches the enlarged parenthesis, so it doesn't get one
#[test]
fn bana_5_5_matrix_with_letters() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>(</mo>
        <mtable>
          <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd><mtd><mi>c</mi></mtd></mtr>
          <mtr><mtd><mo>−</mo><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mo>−</mo><mn>3</mn></mtd></mtr>
        </mtable>
        <mo>)</mo>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠐⠣⠀⠀⠁⠀⠀⠰⠃⠀⠀⠀⠀⠉⠠⠐⠜",
        "⠠⠐⠣⠐⠤⠼⠁⠀⠼⠃⠀⠐⠤⠼⠉⠠⠐⠜",
    ])?;
    return Ok(());
}

/// BANA Guidance on Transcribing Mathematics and Science in UEB (2026), Example 5-6 -- b is followed by a space,
/// so it stands alone and gets a grade 1 symbol indicator (RUEB 2.6.3)
#[test]
fn bana_5_6_matrix_with_letters() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>[</mo>
        <mtable>
          <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr>
          <mtr><mtd><mo>−</mo><mi>x</mi></mtd><mtd><mn>2</mn><mi>y</mi></mtd></mtr>
        </mtable>
        <mo>]</mo>
      </mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠨⠣⠀⠀⠁⠀⠰⠃⠀⠠⠨⠜",
        "⠠⠨⠣⠐⠤⠭⠀⠼⠃⠽⠠⠨⠜",
    ])?;
    return Ok(());
}

/// BANA Guidance on Transcribing Mathematics and Science in UEB (2026), Example 6-2 -- subtraction with regrouping:
/// the borrowed digits are above the crossed out digits; a numeric passage is used
#[test]
#[ignore = "step 3: borrows and crossouts"]
fn bana_6_2_subtraction_with_regrouping() -> Result<()> {
    let expr = r#"<math><mstack>
        <mscarries crossout='updiagonalstrike'><mn>2</mn><mn>10</mn><mn>11</mn></mscarries>
        <mn>311</mn>
        <msrow><mo>−</mo><mn>167</mn></msrow>
        <msline/>
        <mn>144</mn>
      </mstack></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠃⠀⠀⠁⠚⠀⠀⠁⠁",
        "⠀⠀⠀⠀⠉⠈⠱⠀⠁⠈⠱⠀⠁⠈⠱",
        "⠀⠀⠐⠤⠁⠀⠀⠀⠋⠀⠀⠀⠛",
        "⠀⠀⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠁⠀⠀⠀⠙⠀⠀⠀⠙",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// BANA Guidance on Transcribing Mathematics and Science in UEB (2026), Example 4-1 -- a fraction that is divided
/// before operation signs in the numerator and before the fraction line (runovers in cell 5), and the whole expression
/// divided before the comparison sign (runover in cell 3)
#[test]
#[ignore = "step 6: line wrapping"]
fn bana_4_1_divided_fraction() -> Result<()> {
    let expr = r#"<math><mfrac>
        <mrow>
          <mo>[</mo><mo>(</mo><mn>2</mn><mi>x</mi><mo>×</mo><mi>x</mi><mo>)</mo><mo>+</mo><mo>(</mo><mn>2</mn>
          <mi>x</mi><mo>×</mo><mn>6</mn><mo>)</mo><mo>]</mo><mo>−</mo><mo>[</mo><mo>(</mo><mo>−</mo><mn>3</mn>
          <mo>×</mo><mi>x</mi><mo>)</mo><mo>+</mo><mo>(</mo><mo>−</mo><mn>3</mn><mo>×</mo><mn>2</mn><mo>)</mo>
          <mo>]</mo>
        </mrow>
        <mrow>
          <mn>2</mn><mi>x</mi><mo>(</mo><mi>x</mi><mo>+</mo><mn>6</mn><mo>)</mo><mo>−</mo><mn>3</mn><mo>(</mo>
          <mi>x</mi><mo>−</mo><mn>2</mn><mo>)</mo>
        </mrow></mfrac>
        <mo>≟</mo><mn>1</mn>
      </math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠷⠨⠣⠐⠣⠼⠃⠭⠐⠦⠭⠐⠜⠐⠖⠐⠣⠼⠃⠭⠐⠦⠼⠋⠐⠜⠨⠜",
        "⠀⠀⠀⠀⠐⠤⠨⠣⠐⠣⠐⠤⠼⠉⠐⠦⠭⠐⠜⠐⠖⠐⠣⠐⠤⠼⠉⠐⠦⠼⠃⠐⠜⠨⠜",
        "⠀⠀⠀⠀⠨⠌⠼⠃⠭⠐⠣⠭⠐⠖⠼⠋⠐⠜⠐⠤⠼⠉⠐⠣⠭⠐⠤⠼⠃⠐⠜⠾",
        "⠀⠀⠰⠰⠦⠻⠐⠶⠀⠼⠁",
    ])?;
    return Ok(());
}

/// BANA Guidance on Transcribing Mathematics and Science in UEB (2026), Example 4-2 -- a chemical equation divided
/// before the arrow and before plus signs
#[test]
#[ignore = "step 6: line wrapping"]
fn bana_4_2_divided_chemical_equation() -> Result<()> {
    let expr = r#"<math>
        <mi>Ca</mi><msub><mrow/><mn>3</mn></msub>
        <msub><mrow>
          <mo>(</mo><mi mathvariant='normal'>P</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub>
          <mo>)</mo>
        </mrow>
        <mn>2</mn>
      </msub>
      <mo>+</mo><mn>2</mn><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>S</mi>
      <msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>→</mo><mi>Ca</mi>
      <msub><mrow>
        <mo>(</mo><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>P</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>)</mo>
      </mrow>
      <mn>2</mn>
    </msub>
    <mo>+</mo><mn>2</mn><mi>Ca</mi><mi mathvariant='normal'>S</mi>
    <msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub>
  </math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠰⠰⠠⠉⠁⠢⠼⠉⠐⠣⠠⠏⠠⠕⠢⠼⠙⠐⠜⠢⠼⠃",
        "⠀⠀⠀⠀⠐⠖⠼⠃⠠⠓⠢⠼⠃⠠⠎⠠⠕⠢⠼⠙",
        "⠀⠀⠳⠕⠀⠠⠉⠁⠐⠣⠠⠓⠢⠼⠃⠠⠏⠠⠕⠢⠼⠙⠐⠜⠢⠼⠃",
        "⠀⠀⠀⠀⠐⠖⠼⠃⠠⠉⠁⠠⠎⠠⠕⠢⠼⠙⠰⠄",
    ])?;
    return Ok(());
}

/// BANA Guidance on Transcribing Mathematics and Science in UEB (2026), Example 4-3 -- divided before comparison
/// signs, an operation sign, and a fraction line. The item label "b)" (⠰⠃⠐⠜⠀ at the start of the first line in the
/// book) is not part of the math and is left out.
#[test]
#[ignore = "step 6: line wrapping"]
fn bana_4_3_divided_logarithms() -> Result<()> {
    let expr = r#"<math>
        <msub><mi>log</mi><mn>5</mn></msub><mo>(</mo><mn>2</mn><mi>x</mi><mo>−</mo><mn>2</mn><mo>)</mo><mo>−</mo>
        <msub><mi>log</mi><mn>5</mn></msub><mo>(</mo><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>2</mn><mi>x</mi>
        <mo>−</mo><mn>3</mn><mo>)</mo><mo>=</mo><msub><mi>log</mi><mn>5</mn></msub>
        <mfrac>
          <mrow><mn>2</mn><mi>x</mi><mo>−</mo><mn>2</mn></mrow>
          <mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>2</mn><mi>x</mi><mo>−</mo><mn>3</mn></mrow>
        </mfrac>
        <mo>=</mo><msub><mi>log</mi><mn>5</mn></msub>
        <mfrac><mrow>
          <mn>2</mn>
          <menclose notation='updiagonalstrike'>
            <mrow><mo>(</mo><mi>x</mi><mo>−</mo><mn>1</mn><mo>)</mo></mrow>
          </menclose>
          <mn>1</mn>
        </mrow>
        <mrow>
          <mo>(</mo><mi>x</mi><mo>+</mo><mn>3</mn><mo>)</mo>
          <menclose notation='updiagonalstrike'>
            <mrow><mo>(</mo><mi>x</mi><mo>−</mo><mn>1</mn><mo>)</mo></mrow>
          </menclose>
          <mn>1</mn>
        </mrow></mfrac>
        <mo>=</mo><msub><mi>log</mi><mn>5</mn></msub>
        <mfrac><mn>2</mn><mrow><mi>x</mi><mo>+</mo><mn>3</mn></mrow></mfrac>
      </math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠰⠰⠇⠕⠛⠢⠼⠑⠐⠣⠼⠃⠭⠐⠤⠼⠃⠐⠜",
        "⠀⠀⠀⠀⠐⠤⠇⠕⠛⠢⠼⠑⠐⠣⠭⠔⠼⠃⠐⠖⠼⠃⠭⠐⠤⠼⠉⠐⠜",
        "⠀⠀⠐⠶⠀⠇⠕⠛⠢⠼⠑⠷⠼⠃⠭⠐⠤⠼⠃⠨⠌⠭⠔⠼⠃⠐⠖⠼⠃⠭⠐⠤⠼⠉⠾",
        "⠀⠀⠐⠶⠀⠇⠕⠛⠢⠼⠑⠷⠼⠃⠐⠣⠭⠐⠤⠼⠁⠐⠜⠈⠱⠼⠁",
        "⠀⠀⠀⠀⠨⠌⠐⠣⠭⠐⠖⠼⠉⠐⠜⠐⠣⠭⠐⠤⠼⠁⠐⠜⠈⠱⠼⠁⠾",
        "⠀⠀⠐⠶⠀⠇⠕⠛⠢⠼⠑⠷⠼⠃⠨⠌⠭⠐⠖⠼⠉⠾⠰⠄",
    ])?;
    return Ok(());
}

/// BANA Guidance on Transcribing Mathematics and Science in UEB (2026), Example 4-4 -- the continuation indicator
/// (dot 5) ends a line when the runover doesn't start with an operation or comparison sign
#[test]
#[ignore = "step 6: line wrapping"]
fn bana_4_4_continuation_indicator() -> Result<()> {
    let expr = r#"<math>
        <mn>8</mn><msup><mi>x</mi><mn>3</mn></msup><mo>+</mo><mn>125</mn><msup><mi>y</mi><mn>3</mn></msup><mo>=</mo>
        <msup><mrow><mo>(</mo><mn>2</mn><mi>x</mi><mo>)</mo></mrow><mn>3</mn></msup><mo>+</mo>
        <msup><mrow><mo>(</mo><mn>5</mn><mi>y</mi><mo>)</mo></mrow><mn>3</mn></msup><mo>=</mo><mo>(</mo><mn>2</mn>
        <mi>x</mi><mo>+</mo><mn>5</mn><mi>y</mi><mo>)</mo><mo>[</mo>
        <msup><mrow><mo>(</mo><mn>2</mn><mi>x</mi><mo>)</mo></mrow><mn>2</mn></msup><mo>−</mo><mo>(</mo><mn>2</mn>
        <mi>x</mi><mo>)</mo><mo>(</mo><mn>5</mn><mi>y</mi><mo>)</mo><mo>+</mo>
        <msup><mrow><mo>(</mo><mn>5</mn><mi>y</mi><mo>)</mo></mrow><mn>2</mn></msup><mo>]</mo><mo>=</mo><mo>(</mo>
        <mn>2</mn><mi>x</mi><mo>+</mo><mn>5</mn><mi>y</mi><mo>)</mo><mo>(</mo><mn>4</mn>
        <msup><mi>x</mi><mn>2</mn></msup><mo>−</mo><mn>10</mn><mi>x</mi><mi>y</mi><mo>+</mo><mn>25</mn>
        <msup><mi>y</mi><mn>2</mn></msup><mo>)</mo>
      </math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠓⠭⠔⠼⠉⠐⠖⠼⠁⠃⠑⠽⠔⠼⠉",
        "⠀⠀⠐⠶⠀⠐⠣⠼⠃⠭⠐⠜⠔⠼⠉⠐⠖⠐⠣⠼⠑⠽⠐⠜⠔⠼⠉",
        "⠀⠀⠐⠶⠀⠐⠣⠼⠃⠭⠐⠖⠼⠑⠽⠐⠜⠐",
        "⠀⠀⠀⠀⠨⠣⠐⠣⠼⠃⠭⠐⠜⠔⠼⠃⠐⠤⠐⠣⠼⠃⠭⠐⠜⠐⠣⠼⠑⠽⠐⠜",
        "⠀⠀⠀⠀⠐⠖⠐⠣⠼⠑⠽⠐⠜⠔⠼⠃⠨⠜",
        "⠀⠀⠐⠶⠀⠐⠣⠼⠃⠭⠐⠖⠼⠑⠽⠐⠜⠐",
        "⠀⠀⠀⠀⠐⠣⠼⠙⠭⠔⠼⠃⠐⠤⠼⠁⠚⠭⠽⠐⠖⠼⠃⠑⠽⠔⠼⠃⠐⠜",
    ])?;
    return Ok(());
}

/// BANA Guidance on Transcribing Mathematics and Science in UEB (2026), Example 7-1 -- the anchor V doesn't fit with
/// the rest, which is divided between factors with a continuation indicator
#[test]
#[ignore = "step 6: line wrapping"]
fn bana_7_1_limit_of_sum() -> Result<()> {
    let expr = r#"<math>
        <mi>V</mi><mo>=</mo><munder><mi>lim</mi><mrow><mi>Δ</mi><mi>x</mi><mo>→</mo><mn>0</mn></mrow></munder>
        <munderover><mo>∑</mo><mrow><mi>i</mi><mo>=</mo><mn>1</mn></mrow><mi>n</mi></munderover><mi>π</mi>
        <msup>
          <mrow><mo>[</mo><mi>f</mi><mo>(</mo><msub><mi>x</mi><mi>i</mi></msub><mo>)</mo><mo>]</mo></mrow><mn>2</mn>
        </msup>
        <mi>Δ</mi><mi>x</mi>
      </math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠠⠧",
        "⠀⠀⠐⠶⠀⠰⠰⠇⠊⠍⠨⠢⠣⠠⠨⠙⠭⠳⠕⠼⠚⠜⠠⠨⠎⠨⠢⠣⠊⠐⠶⠼⠁⠜⠨⠔⠝⠐",
        "⠀⠀⠀⠀⠨⠏⠨⠣⠋⠐⠣⠭⠢⠊⠐⠜⠨⠜⠔⠼⠃⠠⠨⠙⠭",
    ])?;
    return Ok(());
}

/// BANA Guidance on Transcribing Mathematics and Science in UEB (2026), Example 7-2 -- a chain of equalities with each
/// comparison sign starting a line (the last two equalities fit on one line); a grade 1 passage
#[test]
#[ignore = "step 6: line wrapping (the book's line breaks follow the print)"]
fn bana_7_2_chain_of_equalities() -> Result<()> {
    let expr = r#"<math>
        <mi>x</mi><mo>=</mo>
        <mfrac><mrow>
          <mn>6</mn>
          <msqrt>
            <mn>36</mn><mo>−</mo><mn>4</mn><mo>(</mo><mn>9</mn><mo>)</mo><mo>+</mo><mn>3</mn><mo>(</mo><mn>12</mn>
            <mo>)</mo>
          </msqrt></mrow>
          <mn>18</mn>
        </mfrac>
        <mo>=</mo>
        <mfrac>
          <mrow><mn>6</mn><msqrt><mn>36</mn><mo>−</mo><mn>36</mn><mo>+</mo><mn>36</mn></msqrt></mrow><mn>18</mn>
        </mfrac>
        <mo>=</mo><mfrac><mrow><mn>6</mn><mo>(</mo><mn>6</mn><mo>)</mo></mrow><mn>18</mn></mfrac><mo>=</mo>
        <mfrac><mn>36</mn><mn>18</mn></mfrac><mo>=</mo><mfrac><mn>1</mn><mn>2</mn></mfrac><mo>=</mo><mn>0.5</mn>
      </math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠰⠰⠭",
        "⠀⠀⠐⠶⠀⠷⠼⠋⠩⠼⠉⠋⠐⠤⠼⠙⠐⠣⠼⠊⠐⠜⠐⠖⠼⠉⠐⠣⠼⠁⠃⠐⠜⠬⠨⠌⠼⠁⠓⠾",
        "⠀⠀⠐⠶⠀⠷⠼⠋⠩⠼⠉⠋⠐⠤⠼⠉⠋⠐⠖⠼⠉⠋⠬⠨⠌⠼⠁⠓⠾",
        "⠀⠀⠐⠶⠀⠷⠼⠋⠐⠣⠼⠋⠐⠜⠨⠌⠼⠁⠓⠾",
        "⠀⠀⠐⠶⠀⠼⠉⠋⠌⠁⠓",
        "⠀⠀⠐⠶⠀⠼⠁⠌⠃⠀⠐⠶⠀⠼⠚⠲⠑⠰⠄",
    ])?;
    return Ok(());
}

/// BANA Guidance on Transcribing Mathematics and Science in UEB (2026), Example 7-3 -- divided before the comparison
/// sign and then before an operation sign
#[test]
#[ignore = "step 6: line wrapping"]
fn bana_7_3_long_sum() -> Result<()> {
    let expr = r#"<math>
        <mi>x</mi><mo>=</mo><mn>54</mn><mo>+</mo><mn>7</mn><mo>−</mo><mn>111</mn><mo>×</mo><mn>2</mn><mo>+</mo>
        <mn>8,000</mn><mo>+</mo><mn>1,000</mn><mo>−</mo><mn>42</mn>
      </math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠭",
        "⠀⠀⠐⠶⠀⠼⠑⠙⠐⠖⠼⠛⠐⠤⠼⠁⠁⠁⠐⠦⠼⠃⠐⠖⠼⠓⠂⠚⠚⠚⠐⠖⠼⠁⠂⠚⠚⠚",
        "⠀⠀⠀⠀⠐⠤⠼⠙⠃",
    ])?;
    return Ok(());
}

/// ICEB Guidelines for Technical Material 2014, §4.1 (also RUEB 6.9.3): a numeric passage sets numeric mode and grade 1 mode, and
/// "any lowercase letter a to j is preceded by a grade 1 indicator", even if it isn't after a digit. Other letters never have one.
#[test]
fn letters_in_numeric_passage() -> Result<()> {
    let expr = r#"<math><mstack stackalign="right">
        <msrow><mi>a</mi><mi>x</mi></msrow>
        <msrow><mo>+</mo><mn>2</mn><mi>b</mi></msrow>
        <msline/>
        <msrow><mi>x</mi><mi>y</mi></msrow>
      </mstack></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠰⠁⠀⠭",
        "⠀⠀⠐⠖⠀⠃⠰⠃",
        "⠀⠀⠐⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠭⠀⠽",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// GTM 4.1: only lowercase letters need the grade 1 indicator: not capitals (also in a capitals word) or Greek letters.
/// A typeform is before the grade 1 indicator.
#[test]
fn capital_greek_and_bold_letters_in_numeric_passage() -> Result<()> {
    let expr = r#"<math><mstack stackalign="right">
        <msrow><mn>2</mn><mi>D</mi></msrow>
        <msrow><mo>+</mo><mn>3</mn><mi>α</mi></msrow>
        <msrow><mo>+</mo><mn>4</mn><mi mathvariant="bold">a</mi></msrow>
        <msrow><mo>+</mo><mn>5</mn><mtext>ABc</mtext></msrow>
        <msline/>
      </mstack></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠃⠀⠀⠀⠀⠀⠀⠀⠠⠙",
        "⠀⠀⠐⠖⠉⠀⠀⠀⠀⠀⠀⠀⠨⠁",
        "⠀⠀⠐⠖⠙⠀⠀⠀⠀⠀⠘⠆⠰⠁",
        "⠀⠀⠐⠖⠑⠀⠠⠠⠁⠃⠠⠄⠰⠉",
        "⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// GTM 4.1: what is brailled after the arrangement is also in the numeric passage, so it doesn't have numeric indicators
#[test]
fn text_after_answer_in_numeric_passage() -> Result<()> {
    let expr = r#"<math><mstack>
        <mn>12</mn>
        <msrow><mo>+</mo><mn>3</mn></msrow>
        <msline/>
        <msrow><mn>15</mn><mo>=</mo><mn>15</mn><mi>b</mi></msrow>
      </mstack></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠁⠃",
        "⠀⠀⠐⠖⠀⠉",
        "⠀⠀⠐⠒⠒⠒",
        "⠀⠀⠀⠀⠁⠑⠀⠐⠶⠀⠁⠑⠰⠃",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// GTM 4.1: a numeric passage sets grade 1 mode, so a grade 1 passage isn't needed around it, even if there are three or more
/// indicators (fractions and superscripts) that would need one in a linear expression (GTM 1.7.3)
#[test]
fn no_grade1_passage_around_numeric_passage() -> Result<()> {
    let expr = r#"<math><mstack stackalign="right">
        <msrow><mfrac><mi>a</mi><mi>x</mi></mfrac></msrow>
        <msrow><mo>+</mo><msup><mi>x</mi><mn>2</mn></msup></msrow>
        <msline/>
        <msrow><msup><mi>x</mi><mi>b</mi></msup></msrow>
      </mstack></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠷⠰⠁⠨⠌⠭⠾",
        "⠀⠀⠐⠖⠀⠀⠀⠀⠭⠔⠃",
        "⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠭⠔⠰⠃",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// There is no rule for where labels go, so they are on the right, as in print. The label of all of the math is on the top line.
#[test]
fn label_of_matrix() -> Result<()> {
    let expr = r#"<math><mtable><mlabeledtr><mtd><mtext>(1)</mtext></mtd><mtd>
        <mi>A</mi><mo>=</mo><mrow><mo>[</mo><mtable>
          <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr>
          <mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr>
        </mtable><mo>]</mo></mrow><mo>.</mo>
      </mtd></mlabeledtr></mtable></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠁⠀⠐⠶⠀⠠⠨⠣⠼⠁⠀⠼⠃⠠⠨⠜⠲⠀⠐⠣⠼⠁⠐⠜",
        "⠀⠀⠀⠀⠀⠀⠠⠨⠣⠼⠉⠀⠼⠙⠠⠨⠜",
    ])?;
    return Ok(());
}

/// The labels are in a column of their own. The one in the last line is inside of the grade 1 passage.
#[test]
fn labels_of_piecewise_function() -> Result<()> {
    let expr = r#"<math><mi>f</mi><mo>=</mo><mrow><mo>{</mo><mtable columnalign="left">
        <mlabeledtr><mtd><mtext>(1)</mtext></mtd><mtd><mi>x</mi></mtd><mtd><mtext>if&#xA0;</mtext><mi>x</mi><mo>&gt;</mo><mn>3</mn></mtd></mlabeledtr>
        <mlabeledtr><mtd><mtext>(2)</mtext></mtd><mtd><mi>y</mi></mtd><mtd><mtext>if&#xA0;</mtext><mi>x</mi><mo>&gt;</mo><mn>10</mn></mtd></mlabeledtr>
      </mtable></mrow></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠰⠰⠋⠀⠐⠶⠀⠠⠸⠣⠭⠀⠊⠋⠀⠭⠀⠈⠜⠀⠼⠉⠀⠀⠐⠣⠼⠁⠐⠜",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠠⠸⠣⠽⠀⠊⠋⠀⠭⠀⠈⠜⠀⠼⠁⠚⠀⠐⠣⠼⠃⠐⠜⠰⠄",
    ])?;
    return Ok(());
}

/// The "." in the label of an equation is a decimal point, not a period, so there is only one numeric indicator (RUEB 6.2)
#[test]
fn label_with_decimal_point() -> Result<()> {
    let expr = r#"<math><mtable><mlabeledtr><mtd><mtext>(11.4)</mtext></mtd><mtd>
        <mi>x</mi><mo>=</mo><mn>2</mn>
      </mtd></mlabeledtr></mtable></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠭⠀⠐⠶⠀⠼⠃⠀⠐⠣⠼⠁⠁⠲⠙⠐⠜",
    ])?;
    return Ok(());
}

/// BANA Guidance on Transcribing Mathematics and Science in UEB (2026), Example 6-1 -- one numeric passage is used for a series of problems
#[test]
fn bana_6_1_series_of_problems() -> Result<()> {
    let expr = r#"<math>
        <mstack><mn>2</mn><msrow><mo>+</mo><mn>7</mn></msrow><msline/><mn>9</mn></mstack><mspace width="2em"/>
        <mstack><mn>3</mn><msrow><mo>+</mo><mn>5</mn></msrow><msline/></mstack><mspace width="2em"/>
        <mstack><mn>6</mn><msrow><mo>+</mo><mn>2</mn></msrow><msline/></mstack><mspace width="2em"/>
        <mstack><mn>5</mn><msrow><mo>+</mo><mn>1</mn></msrow><msline/></mstack>
      </math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠃⠀⠀⠀⠀⠉⠀⠀⠀⠀⠋⠀⠀⠀⠀⠑",
        "⠀⠀⠐⠖⠛⠀⠀⠐⠖⠑⠀⠀⠐⠖⠃⠀⠀⠐⠖⠁",
        "⠀⠀⠐⠒⠒⠀⠀⠐⠒⠒⠀⠀⠐⠒⠒⠀⠀⠐⠒⠒",
        "⠀⠀⠀⠀⠊",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// GTM 4.1.7 -- the numeric passage also encloses the item numbers, and they have numeric indicators. Print has them on a line above the problems;
/// here, they are next to them, so they are on the top line. A letter from a to j has a grade 1 indicator (GTM 4.1).
#[test]
fn item_numbers_in_numeric_passage() -> Result<()> {
    let expr = r#"<math>
        <mtext>1.&#xA0;</mtext>
        <mstack><mn>12</mn><msrow><mo>+</mo><mn>34</mn></msrow><msline/></mstack><mspace width="2em"/>
        <mtext>(b)</mtext>
        <mstack><mn>36</mn><msrow><mo>+</mo><mn>52</mn></msrow><msline/></mstack>
      </math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠼⠁⠲⠀⠀⠀⠀⠁⠃⠀⠀⠐⠣⠰⠃⠐⠜⠀⠀⠀⠀⠉⠋",
        "⠀⠀⠀⠀⠀⠐⠖⠉⠙⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠐⠖⠑⠃",
        "⠀⠀⠀⠀⠀⠐⠒⠒⠒⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠐⠒⠒⠒",
        "⠼⠄",
    ])?;
    return Ok(());
}

/// The label in the last line is inside of the grade 1 passage even if the passage would otherwise end on the top line (after the period)
#[test]
fn labels_with_punctuation_in_grade1_passage() -> Result<()> {
    let expr = r#"<math><mi>f</mi><mo>=</mo><mrow><mo>{</mo><mtable columnalign="left">
        <mlabeledtr><mtd><mtext>(1)</mtext></mtd><mtd><mi>x</mi></mtd><mtd><mtext>if&#xA0;</mtext><mi>x</mi><mo>&gt;</mo><mn>3</mn></mtd></mlabeledtr>
        <mlabeledtr><mtd><mtext>(2)</mtext></mtd><mtd><mi>y</mi></mtd><mtd><mtext>if&#xA0;</mtext><mi>x</mi><mo>&gt;</mo><mn>10</mn></mtd></mlabeledtr>
      </mtable></mrow><mo>.</mo></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠰⠰⠋⠀⠐⠶⠀⠠⠸⠣⠭⠀⠊⠋⠀⠭⠀⠈⠜⠀⠼⠉⠲⠀⠐⠣⠼⠁⠐⠜",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠠⠸⠣⠽⠀⠊⠋⠀⠭⠀⠈⠜⠀⠼⠁⠚⠀⠐⠣⠼⠃⠐⠜⠰⠄",
    ])?;
    return Ok(());
}

/// If the author says that it is a matrix, it is laid out as one even without grouping symbols: one blank between columns, and a minus
/// sign stands out to the left of its column (GTM 15.2). The three letters that stand alone need a grade 1 passage (GTM 1.7.3b).
#[test]
fn intent_says_it_is_a_matrix_without_grouping_symbols() -> Result<()> {
    let expr = r#"<math><mi>A</mi><mo>=</mo><mtable intent=":matrix">
        <mtr><mtd><mn>1</mn></mtd><mtd><mi>x</mi><mo>=</mo><mn>2</mn></mtd><mtd><mi>b</mi></mtd></mtr>
        <mtr><mtd><mn>10</mn></mtd><mtd><mi>c</mi></mtd><mtd><mo>−</mo><mn>3</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠰⠰⠠⠁⠀⠐⠶⠀⠼⠁⠀⠀⠭⠀⠐⠶⠀⠼⠃⠀⠀⠀⠃",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠁⠚⠀⠉⠀⠀⠀⠀⠀⠀⠀⠐⠤⠼⠉⠰⠄",
    ])?;
    return Ok(());
}

/// If the author says that the rows are equations, the columns are only there to line them up, so the only blanks in an equation are the
/// ones that are needed for that (GTM 15.7).
#[test]
fn intent_says_the_rows_are_equations() -> Result<()> {
    let expr = r#"<math><mtable intent=":system-of-equations" columnalign="right right right right left">
        <mtr><mtd><mn>2</mn></mtd><mtd><mi>x</mi></mtd><mtd><mo>+</mo></mtd><mtd><mi>y</mi></mtd><mtd><mo>=</mo><mn>4</mn></mtd></mtr>
        <mtr><mtd></mtd><mtd><mi>x</mi></mtd><mtd><mo>−</mo><mn>345</mn></mtd><mtd><mi>y</mi></mtd><mtd><mo>=</mo><mo>−</mo><mn>4</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠃⠭⠀⠀⠀⠀⠐⠖⠽⠀⠐⠶⠀⠼⠙",
        "⠀⠀⠭⠐⠤⠼⠉⠙⠑⠽⠀⠐⠶⠀⠐⠤⠼⠙",
    ])?;
    return Ok(());
}
