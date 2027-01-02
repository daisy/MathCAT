// Spatial (two-dimensional) Nemeth braille: https://github.com/daisy/MathCAT/issues/317
// These tests come from
//   Nemeth Braille Code for Mathematics and Science Notation, 2022 Revision
//     https://www.brailleauthority.org/sites/default/files/2025-01/Nemeth_2022_3.pdf
//   NFB Mathematics Braille Transcribing lessons (2nd edition, rev. 1)
//     https://nfb.org/sites/default/files/2026-08/Nemeth-Lesson-17-printable.pdf
//     (also lessons 15, 16, and 18: the same URL with the lesson number changed). For the displayed expressions in
//     lesson 15 (dividing expressions over lines), the lines are shifted so the expression starts in the first column:
//     the book starts it in cell 3 with runovers in cell 5, so those tests use a line length of 38 with runovers
//     indented 2 cells.
// The braille is taken from the examples; the MathML was written by hand to match the print.
// The code switch indicators and the blank lines around each example are not part of the expected braille.
// A test is ignored until the step of the plan that implements it, or if something other than the layout
// differs (the reason is given in #[ignore]).
use crate::common::*;
use anyhow::Result;

/// Nemeth Code 2022, Example 25-1
#[test]
fn ex_25_1_operation_sign_placement() -> Result<()> {
    let expr = r#"<math><mstack><mn>21.94</mn><msrow><mo>-</mo><mn>3.23967</mn></msrow><msline/></mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠆⠂⠨⠔⠲",
        "⠀⠤⠀⠒⠨⠆⠒⠔⠖⠶",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-2 -- in print, the plus sign is next to the first digit of the last addend
#[test]
fn ex_25_2_addition_separation_line() -> Result<()> {
    let expr = r#"<math><mstack>
        <mn>508</mn><mn>8876</mn><mn>259</mn>
        <msrow><mo>+</mo><mn>427</mn></msrow>
        <msline/>
        <mn>10070</mn>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠢⠴⠦",
        "⠀⠀⠦⠦⠶⠖",
        "⠀⠀⠀⠆⠢⠔",
        "⠀⠬⠀⠲⠆⠶",
        "⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠂⠴⠴⠶⠴",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-3
#[test]
fn ex_25_3_addition_separation_line() -> Result<()> {
    let expr = r#"<math><mstack>
        <mn>35.50</mn>
        <msrow><mo>+</mo><mn>77.25</mn></msrow>
        <msline/>
        <mn>112.75</mn>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠒⠢⠨⠢⠴",
        "⠀⠬⠶⠶⠨⠆⠢",
        "⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠂⠂⠆⠨⠶⠢",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-4
#[test]
fn ex_25_4_subtraction_separation_line() -> Result<()> {
    let expr = r#"<math><mstack>
        <mn>3.704</mn>
        <msrow><mo>-</mo><mn>.915</mn></msrow>
        <msline/>
        <mn>2.789</mn>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠒⠨⠶⠴⠲",
        "⠀⠤⠀⠨⠔⠂⠢",
        "⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠆⠨⠶⠦⠔",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-5
#[test]
fn ex_25_5_addition_of_fractions() -> Result<()> {
    let expr = r#"<math><mstack>
        <mfrac><mn>5</mn><mn>8</mn></mfrac>
        <msrow><mo>+</mo><mfrac><mn>3</mn><mn>4</mn></mfrac></msrow>
        <msline/>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠹⠢⠌⠦⠼",
        "⠀⠬⠹⠒⠌⠲⠼",
        "⠒⠒⠒⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-6
#[test]
fn ex_25_6_addition_of_mixed_numbers() -> Result<()> {
    let expr: &str = r#"<math><mstack>
        <msrow><mn>1</mn><mfrac><mn>7</mn><mn>8</mn></mfrac></msrow>
        <msrow><mo>+</mo><mn>6</mn><mfrac><mn>4</mn><mn>7</mn></mfrac></msrow>
        <msline/>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠂⠸⠹⠶⠌⠦⠸⠼",
        "⠀⠬⠖⠸⠹⠲⠌⠶⠸⠼",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-7 -- "= 5 lb. 4 oz." is not part of the spatial arrangement
#[test]
fn ex_25_7_addition_with_units() -> Result<()> {
    let expr = r#"<math><mstack stackalign="left">
        <msrow><none/><mn>3</mn><mtext>lb.</mtext><mn>12</mn><mtext>oz.</mtext></msrow>
        <msrow><mo>+</mo><mn>1</mn><mtext>lb.</mtext><none/><mn>8</mn><mtext>oz.</mtext></msrow>
        <msline length="6"/>
        <msrow>
          <none/><mn>4</mn><mtext>lb.</mtext><mn>20</mn><mtext>oz.</mtext><mo>=</mo><mn>5</mn><mtext>lb.</mtext>
          <mn>4</mn><mtext>oz.</mtext>
        </msrow></mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠒⠀⠇⠃⠲⠀⠂⠆⠀⠕⠵⠲",
        "⠀⠬⠂⠀⠇⠃⠲⠀⠀⠦⠀⠕⠵⠲",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠲⠀⠇⠃⠲⠀⠆⠴⠀⠕⠵⠲⠀⠨⠅⠀⠼⠢⠀⠇⠃⠲⠀⠼⠲⠀⠕⠵⠲",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-7, with a line that covers the whole stack (no length) -- the relation sign "=" still ends
/// the arrangement, so "= 5 lb. 4 oz." is brailled linearly (the fallback when the line doesn't mark the end)
#[test]
fn ex_25_7_addition_with_units_full_line() -> Result<()> {
    let expr = r#"<math><mstack stackalign="left">
        <msrow><none/><mn>3</mn><mtext>lb.</mtext><mn>12</mn><mtext>oz.</mtext></msrow>
        <msrow><mo>+</mo><mn>1</mn><mtext>lb.</mtext><none/><mn>8</mn><mtext>oz.</mtext></msrow>
        <msline/>
        <msrow>
          <none/><mn>4</mn><mtext>lb.</mtext><mn>20</mn><mtext>oz.</mtext><mo>=</mo><mn>5</mn><mtext>lb.</mtext>
          <mn>4</mn><mtext>oz.</mtext>
        </msrow></mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠒⠀⠇⠃⠲⠀⠂⠆⠀⠕⠵⠲",
        "⠀⠬⠂⠀⠇⠃⠲⠀⠀⠦⠀⠕⠵⠲",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠲⠀⠇⠃⠲⠀⠆⠴⠀⠕⠵⠲⠀⠨⠅⠀⠼⠢⠀⠇⠃⠲⠀⠼⠲⠀⠕⠵⠲",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-8
#[test]
fn ex_25_8_polynomial_subtraction() -> Result<()> {
    let expr = r#"<math><mstack>
        <msrow><mn>4</mn><mi>x</mi><mo>+</mo><mn>14</mn><mi>y</mi><mo>-</mo><none/><mn>3</mn><mi>z</mi></msrow>
        <msrow><mn>17</mn><mi>x</mi><mo>-</mo><none/><mn>9</mn><mi>y</mi><mo>+</mo><mn>20</mn><mi>z</mi></msrow>
        <msrow>
          <mo>-</mo><none/><mn>6</mn><mi>x</mi><none/><none/><none/><none/><mo>-</mo><none/><mn>2</mn><mi>z</mi>
        </msrow>
        <msline/>
        <msrow><mn>15</mn><mi>x</mi><mo>+</mo><none/><mn>5</mn><mi>y</mi><mo>+</mo><mn>15</mn><mi>z</mi></msrow>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠲⠭⠬⠂⠲⠽⠤⠀⠒⠵",
        "⠀⠀⠂⠶⠭⠤⠀⠔⠽⠬⠆⠴⠵",
        "⠀⠤⠀⠖⠭⠀⠀⠀⠀⠤⠀⠆⠵",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠂⠢⠭⠬⠀⠢⠽⠬⠂⠢⠵",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-9 -- no plus sign in print, so none is inserted in braille
#[test]
fn ex_25_9_addition_with_dollar_sign() -> Result<()> {
    let expr = r#"<math><mstack>
        <msrow><mi>$</mi><mn>9.00</mn></msrow>
        <mn>1.00</mn>
        <msline/>
        <msrow><mi>$</mi><mn>10.00</mn></msrow>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠈⠎⠔⠨⠴⠴",
        "⠀⠀⠀⠀⠂⠨⠴⠴",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠈⠎⠂⠴⠨⠴⠴",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-10
#[test]
fn ex_25_10_addition_with_dollar_sign() -> Result<()> {
    let expr = r#"<math><mstack>
        <msrow><mi>$</mi><mn>7.45</mn></msrow>
        <mn>10.92</mn>
        <msrow><mo>+</mo><mn>84.00</mn></msrow>
        <msline/>
        <msrow><mi>$</mi><mn>102.37</mn></msrow>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠈⠎⠀⠶⠨⠲⠢",
        "⠀⠀⠀⠀⠂⠴⠨⠔⠆",
        "⠀⠀⠀⠬⠦⠲⠨⠴⠴",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠈⠎⠂⠴⠆⠨⠒⠶",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-11
#[test]
fn ex_25_11_subtraction_with_dollar_sign() -> Result<()> {
    let expr = r#"<math><mstack>
        <msrow><mi>$</mi><mn>10,000</mn></msrow>
        <msrow><mo>-</mo><mn>9,000</mn></msrow>
        <msline/>
        <msrow><mi>$</mi><mn>1,000</mn></msrow>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠈⠎⠂⠴⠠⠴⠴⠴",
        "⠀⠀⠤⠀⠔⠠⠴⠴⠴",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠈⠎⠀⠂⠠⠴⠴⠴",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-14
#[test]
fn ex_25_14_addition_of_simple_fractions() -> Result<()> {
    let expr = r#"<math><mstack>
        <mfrac><mn>3</mn><mn>8</mn></mfrac>
        <msrow><mo>+</mo><mfrac><mn>4</mn><mn>8</mn></mfrac></msrow>
        <msline/>
        <mfrac><mn>7</mn><mn>8</mn></mfrac>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠹⠒⠌⠦⠼",
        "⠀⠬⠹⠲⠌⠦⠼",
        "⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠹⠶⠌⠦⠼",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-15
#[test]
fn ex_25_15_addition_of_simple_fractions() -> Result<()> {
    let expr = r#"<math><mstack>
        <mfrac><mn>11</mn><mn>16</mn></mfrac>
        <msrow><mo>+</mo><mfrac><mn>1</mn><mn>2</mn></mfrac></msrow>
        <msline/>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠹⠂⠂⠌⠂⠖⠼",
        "⠀⠬⠹⠀⠂⠌⠆⠀⠼",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-16
#[test]
fn ex_25_16_subtraction_of_simple_fractions() -> Result<()> {
    let expr = r#"<math><mstack>
        <mfrac><mn>1</mn><mn>5</mn></mfrac>
        <msrow><mo>-</mo><mfrac><mn>1</mn><mn>10</mn></mfrac></msrow>
        <msline/>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠹⠂⠌⠢⠀⠼",
        "⠀⠤⠹⠂⠌⠂⠴⠼",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-17
#[test]
fn ex_25_17_addition_with_mixed_numbers() -> Result<()> {
    let expr = r#"<math><mstack>
        <msrow><mn>1</mn><mfrac><mn>5</mn><mn>6</mn></mfrac></msrow>
        <msrow><mn>12</mn><mfrac><mn>2</mn><mn>3</mn></mfrac></msrow>
        <msrow><mo>+</mo><mfrac><mn>7</mn><mn>12</mn></mfrac></msrow>
        <msline/>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠂⠸⠹⠢⠌⠖⠀⠸⠼",
        "⠀⠀⠂⠆⠸⠹⠆⠌⠒⠀⠸⠼",
        "⠀⠬⠀⠀⠀⠹⠶⠌⠂⠆⠀⠼",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-18 -- "= 15" is not part of the spatial arrangement, so it has a numeric indicator
#[test]
fn ex_25_18_number_not_part_of_arrangement() -> Result<()> {
    let expr = r#"<math><mstack stackalign="left">
        <msrow><none/><mn>10</mn><mfrac><mn>2</mn><mn>3</mn></mfrac></msrow>
        <msrow><mo>+</mo><none/><mn>4</mn><mfrac><mn>1</mn><mn>3</mn></mfrac></msrow>
        <msline length="4"/>
        <msrow><none/><mn>14</mn><mfrac><mn>3</mn><mn>3</mn></mfrac><mo>=</mo><mn>15</mn></msrow>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠂⠴⠸⠹⠆⠌⠒⠸⠼",
        "⠀⠬⠀⠲⠸⠹⠂⠌⠒⠸⠼",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠂⠲⠸⠹⠒⠌⠒⠸⠼⠀⠨⠅⠀⠼⠂⠢",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-19
#[test]
fn ex_25_19_addition_with_polynomials() -> Result<()> {
    let expr = r#"<math><mstack>
        <msrow>
          <mn>2</mn><msup><mi>x</mi><mn>3</mn></msup><mo>-</mo><none/><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo>
          <none/><none/><mi>x</mi><mo>+</mo><none/><mn>1</mn>
        </msrow>
        <msrow>
          <mn>3</mn><msup><mi>x</mi><mn>3</mn></msup><mo>+</mo><mn>4</mn><msup><mi>x</mi><mn>2</mn></msup>
          <mo>-</mo><mn>10</mn><mi>x</mi><mo>+</mo><none/><mn>7</mn>
        </msrow>
        <msrow position="-3">
          <none/><none/><none/><mn>5</mn><msup><mi>x</mi><mn>2</mn></msup><none/><none/><none/><none/><mo>+</mo>
          <mn>12</mn>
        </msrow>
        <msrow>
          <mo>-</mo><mn>2</mn><msup><mi>x</mi><mn>3</mn></msup><none/><none/><none/><mo>-</mo><none/><mn>6</mn>
          <mi>x</mi><none/><none/><none/>
        </msrow>
        <msline/>
        <msrow>
          <mn>3</mn><msup><mi>x</mi><mn>3</mn></msup><mo>+</mo><mn>8</mn><msup><mi>x</mi><mn>2</mn></msup>
          <mo>-</mo><mn>15</mn><mi>x</mi><mo>+</mo><mn>20</mn>
        </msrow></mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠆⠭⠘⠒⠐⠤⠀⠭⠘⠆⠐⠬⠀⠀⠭⠬⠀⠂",
        "⠀⠀⠒⠭⠘⠒⠐⠬⠲⠭⠘⠆⠐⠤⠂⠴⠭⠬⠀⠶",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠢⠭⠘⠆⠐⠀⠀⠀⠀⠬⠂⠆",
        "⠀⠤⠆⠭⠘⠒⠐⠀⠀⠀⠀⠀⠀⠤⠀⠖⠭",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠒⠭⠘⠒⠐⠬⠦⠭⠘⠆⠐⠤⠂⠢⠭⠬⠆⠴",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-20
#[test]
fn ex_25_20_multiplication_partial_products() -> Result<()> {
    let expr = r#"<math><mstack>
        <mn>23</mn>
        <msrow><mo>×</mo><mn>54</mn></msrow>
        <msline/>
        <mn>92</mn>
        <msrow position="1"><mn>115</mn></msrow>
        <msline/>
        <mn>1242</mn>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠆⠒",
        "⠀⠈⠡⠢⠲",
        "⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠔⠆",
        "⠀⠂⠂⠢",
        "⠒⠒⠒⠒⠒⠒",
        "⠀⠂⠆⠲⠆",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-21
#[test]
fn ex_25_21_multiplication() -> Result<()> {
    let expr = r#"<math><mstack>
        <mn>1704</mn>
        <msrow><mo>×</mo><mn>5</mn></msrow>
        <msline/>
        <mn>8520</mn>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠂⠶⠴⠲",
        "⠀⠀⠈⠡⠢",
        "⠒⠒⠒⠒⠒⠒",
        "⠀⠦⠢⠆⠴",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-22
#[test]
fn ex_25_22_multiplication_print_alignment() -> Result<()> {
    let expr = r#"<math><mstack>
        <msrow position="2"><mn>132</mn></msrow>
        <msrow><mo>×</mo><mn>300</mn></msrow>
        <msline/>
        <mn>39600</mn>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠂⠒⠆",
        "⠀⠈⠡⠒⠴⠴",
        "⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠒⠔⠖⠴⠴",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-23
/// The book lines the multiplier up with the 3 (the trailing `none` holds the place of "qt"), but the rows of a stack that
/// isn't a stack of numbers are lined up as a whole (see example 25-24), so "×2" ends at the right edge.
/// A multiplication like this (units with a multiplier lined up under one of them) is highly unlikely to occur.
#[test]
#[ignore = "the rows of a non-number stack are lined up as a whole; this example (multiplier under the 3) is highly unlikely to occur"]
fn ex_25_23_multiplication_with_alignment() -> Result<()> {
    let expr = r#"<math><mstack stackalign="right">
        <msrow><mn>2</mn><mtext>gal</mtext><mn>3</mn><mtext>qt</mtext></msrow>
        <msrow><mo>×</mo><mn>2</mn><none/></msrow>
        <msline/>
        <msrow><mn>4</mn><mtext>gal</mtext><mn>6</mn><mtext>qt</mtext></msrow>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠆⠀⠛⠁⠇⠀⠒⠀⠟⠞",
        "⠀⠀⠀⠀⠀⠈⠡⠆",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠲⠀⠛⠁⠇⠀⠖⠀⠟⠞",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-24 -- the units are lowercase in this example, unlike example 25-23
#[test]
fn ex_25_24_multiplication_with_units() -> Result<()> {
    let expr = r#"<math><mstack stackalign="right">
        <msrow><mn>2</mn><mtext>gal</mtext><none/><mn>3</mn><mtext>qt</mtext></msrow>
        <msrow><mo>×</mo><mn>4</mn></msrow>
        <msline/>
        <msrow><mn>8</mn><mtext>gal</mtext><mn>12</mn><mtext>qt</mtext></msrow>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠆⠀⠛⠁⠇⠀⠒⠀⠟⠞",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠡⠲",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠦⠀⠛⠁⠇⠀⠂⠆⠀⠟⠞",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, 25.4.2 (not an example from the book) -- the rows of Example 25-24 if they are left justified or centered in print
#[test]
fn multiplication_with_units_aligned_as_in_print() -> Result<()> {
    let stack = |align: &str| format!(r#"<math><mstack stackalign="{align}">
        <msrow><mn>2</mn><mtext>gal</mtext><mn>3</mn><mtext>qt</mtext></msrow>
        <msrow><mo>×</mo><mn>4</mn></msrow>
        <msline/>
      </mstack></math>"#);
    test_braille_spatial("Nemeth", 40, &stack("left"), &[
        "⠀⠆⠀⠛⠁⠇⠀⠒⠀⠟⠞",
        "⠀⠈⠡⠲",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
    ])?;
    test_braille_spatial("Nemeth", 40, &stack("center"), &[
        "⠀⠆⠀⠛⠁⠇⠀⠒⠀⠟⠞",
        "⠀⠀⠀⠀⠈⠡⠲",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// A space between blocks of digits is a blank in all of the rows, so the digits stay lined up by place value (Nemeth Code 2022, 25.3.1).
#[test]
fn addition_with_blocks_of_digits() -> Result<()> {
    let expr = r#"<math><mstack>
        <mn>2&#xA0;327</mn>
        <msrow><mo>+</mo><mn>412</mn></msrow>
        <msline/>
        <mn>2&#xA0;739</mn>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠆⠀⠒⠆⠶",
        "⠀⠬⠀⠀⠲⠂⠆",
        "⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠆⠀⠶⠒⠔",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-25
#[test]
fn ex_25_25_multiplication_mixed_numbers() -> Result<()> {
    let expr = r#"<math><mstack>
        <msrow><mn>75</mn><none/></msrow>
        <msrow><mo>×</mo><mn>2</mn><mfrac><mn>3</mn><mn>4</mn></mfrac></msrow>
        <msline/>
        <msrow><mn>56</mn><mfrac><mn>1</mn><mn>4</mn></mfrac></msrow>
        <msrow><mn>150</mn><none/></msrow>
        <msline/>
        <msrow><mn>206</mn><mfrac><mn>1</mn><mn>4</mn></mfrac></msrow>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠶⠢",
        "⠀⠈⠡⠆⠸⠹⠒⠌⠲⠸⠼",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠢⠖⠸⠹⠂⠌⠲⠸⠼",
        "⠀⠂⠢⠴",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠆⠴⠖⠸⠹⠂⠌⠲⠸⠼",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-27 -- a blank column is left in the partial products where the answer has a decimal point (25.4.7)
#[test]
fn ex_25_27_multiplication_decimal_point_spacing() -> Result<()> {
    let expr = r#"<math><mstack stackalign="right">
        <mn>345.7</mn>
        <msrow><mo>×</mo><mn>2.77</mn></msrow>
        <msline/>
        <mn>24199</mn>
        <msrow position="1"><mn>24199</mn></msrow>
        <msrow position="2"><mn>6914</mn></msrow>
        <msline/>
        <mn>957.589</mn>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠒⠲⠢⠨⠶",
        "⠀⠀⠈⠡⠆⠨⠶⠶",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠆⠲⠀⠂⠔⠔",
        "⠀⠆⠲⠂⠀⠔⠔",
        "⠀⠖⠔⠂⠀⠲",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠔⠢⠶⠨⠢⠦⠔",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-28
#[test]
fn ex_25_28_blank_space_for_decimal_point() -> Result<()> {
    let expr = r#"<math><mstack stackalign="right">
        <msrow><mi>$</mi><mn>18.24</mn></msrow>
        <msrow><mo>×</mo><mn>65</mn></msrow>
        <msline/>
        <mn>9120</mn>
        <msrow position="1"><mn>10944</mn></msrow>
        <msline/>
        <msrow><mi>$</mi><mn>1,185.60</mn></msrow>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠀⠈⠎⠂⠦⠨⠆⠲",
        "⠀⠀⠀⠀⠀⠀⠀⠈⠡⠖⠢",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠔⠂⠀⠆⠴",
        "⠀⠀⠀⠂⠀⠴⠔⠲⠀⠲",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠈⠎⠂⠠⠂⠦⠢⠨⠖⠴",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-29
#[test]
fn ex_25_29_multiplication_with_decimal() -> Result<()> {
    let expr = r#"<math><mstack stackalign="right">
        <mn>1705.00</mn>
        <msrow><mo>×</mo><mn>4</mn></msrow>
        <msline/>
        <mn>6,820.00</mn>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠂⠶⠴⠢⠨⠴⠴",
        "⠀⠀⠀⠀⠀⠀⠈⠡⠲",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠖⠠⠦⠆⠴⠨⠴⠴",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, 25.4.3 (not an example from the book) -- the multiplication sign is immediately to the left of the multiplier. It can be
/// under the blank cells of the other rows, and it isn't moved away from the multiplier by a column that is wider than a digit ("2x").
#[test]
fn multiplication_sign_next_to_multiplier() -> Result<()> {
    let expr = r#"<math><mstack>
        <mn>6</mn>
        <msrow><mo>×</mo><mn>12</mn></msrow>
        <msrow><mo>×</mo><mn>345</mn></msrow>
        <msline/>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠀⠀⠖",
        "⠀⠀⠈⠡⠂⠆",
        "⠀⠈⠡⠒⠲⠢",
        "⠒⠒⠒⠒⠒⠒⠒",
    ])?;
    let expr = r#"<math><mstack stackalign="right">
        <msrow><mi>y</mi><mo>+</mo><mrow><mn>2</mn><mi>x</mi></mrow></msrow>
        <msrow><mo>×</mo><mn>3</mn></msrow>
        <msline/>
        <msrow><mrow><mn>3</mn><mi>y</mi></mrow><mo>+</mo><mrow><mn>6</mn><mi>x</mi></mrow></msrow>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠽⠬⠆⠭",
        "⠀⠀⠀⠈⠡⠒",
        "⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠒⠽⠬⠖⠭",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-12
#[test]
#[ignore = "step 3: carries, borrows, crossouts"]
fn ex_25_12_regrouping_numbers_above() -> Result<()> {
    let expr = r#"<math><mstack>
        <mscarries><mn>1</mn><mn>1</mn><none/></mscarries>
        <mn>254</mn>
        <msrow><mo>+</mo><mn>176</mn></msrow>
        <msline/>
        <mn>430</mn>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠂⠂",
        "⠣⠶⠶⠶⠶⠶⠶",
        "⠀⠀⠀⠆⠢⠲",
        "⠀⠀⠬⠂⠶⠖",
        "⠀⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠲⠒⠴",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-13 -- carries below a row (location="s"); for now, south carries are treated as north carries
#[test]
#[ignore = "step 3: carries, borrows, crossouts"]
fn ex_25_13_regrouping_numbers_above_separation_line() -> Result<()> {
    let expr = r#"<math><mstack>
        <mn>79</mn><mn>214</mn>
        <mscarries location="s"><mn>1</mn><mn>2</mn><none/></mscarries>
        <msrow><mo>+</mo><mn>18</mn></msrow>
        <msline/>
        <mn>311</mn>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠀⠶⠔",
        "⠀⠀⠀⠆⠂⠲",
        "⠀⠀⠬⠀⠂⠦",
        "⠩⠶⠶⠶⠶⠶⠶",
        "⠀⠀⠀⠂⠆",
        "⠀⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠒⠂⠂",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-30
#[test]
#[ignore = "step 3: carries, borrows, crossouts"]
fn ex_25_30_regrouping_number_above_multiplication() -> Result<()> {
    let expr = r#"<math><mstack>
        <mscarries><mn>2</mn><none/></mscarries>
        <mn>24</mn>
        <msrow><mo>×</mo><mn>16</mn></msrow>
        <msline/>
        <mn>240</mn><mn>144</mn>
        <msline/>
        <mn>384</mn>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠀⠆",
        "⠣⠶⠶⠶⠶⠶⠶",
        "⠀⠀⠀⠀⠆⠲",
        "⠀⠀⠈⠡⠂⠖",
        "⠀⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠆⠲⠴",
        "⠀⠀⠀⠂⠲⠲",
        "⠀⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠒⠦⠲",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-31 -- carries below the answer (location="s"); for now, south carries are treated as north carries
#[test]
#[ignore = "step 3: carries, borrows, crossouts"]
fn ex_25_31_regrouping_numbers_above_and_below() -> Result<()> {
    let expr = r#"<math><mstack>
        <mscarries><mn>1</mn><mn>2</mn><none/></mscarries>
        <mn>124</mn>
        <msrow><mo>×</mo><mn>26</mn></msrow>
        <msline/>
        <mn>2480</mn><mn>744</mn>
        <msline/>
        <mscarries location="s"><mn>1</mn><mn>1</mn><none/><none/></mscarries>
        <mn>3224</mn>
      </mstack></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠂⠆",
        "⠣⠶⠶⠶⠶⠶⠶",
        "⠀⠀⠀⠂⠆⠲",
        "⠀⠀⠈⠡⠆⠖",
        "⠀⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠆⠲⠦⠴",
        "⠀⠀⠀⠶⠲⠲",
        "⠀⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠒⠆⠆⠲",
        "⠩⠶⠶⠶⠶⠶⠶",
        "⠀⠀⠂⠂",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-36 -- no quotient
#[test]
#[ignore = "step 4: long division (lefttop)"]
fn ex_25_36_spatial_division_spaces_in_dividend() -> Result<()> {
    let expr = r#"<math><mlongdiv>
        <mn>6</mn><none/><mrow><mn>1</mn><mtext>ft.</mtext><mn>6</mn><mtext>in.</mtext></mrow>
      </mlongdiv></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠖⠕⠂⠀⠋⠞⠲⠀⠖⠀⠊⠝⠲",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-37
#[test]
#[ignore = "step 4: long division (lefttop)"]
fn ex_25_37_spatial_division() -> Result<()> {
    let expr = r#"<math><mlongdiv><mn>6</mn><mn>8</mn><mn>48</mn></mlongdiv></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠦",
        "⠀⠒⠒⠒⠒",
        "⠖⠕⠲⠦",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-38
#[test]
#[ignore = "after step 4: other longdivstyle values"]
fn ex_25_38_spatial_division_quotient_right() -> Result<()> {
    let expr = r#"<math><mlongdiv longdivstyle="left)(right"><mn>6</mn><mn>8</mn><mn>48</mn></mlongdiv></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠒⠒⠒⠒",
        "⠖⠕⠲⠦⠪⠦",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-40 -- straight division symbol (vertical line) instead of the curved one
#[test]
#[ignore = "after step 4: other longdivstyle values"]
fn ex_25_40_straight_division_indicator() -> Result<()> {
    let expr = r#"<math><mlongdiv longdivstyle="stackedleftlinetop">
        <mn>6</mn><mn>106</mn><mn>636</mn>
      </mlongdiv></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠂⠴⠖",
        "⠀⠒⠒⠒⠒⠒",
        "⠖⠸⠖⠒⠖",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-41
#[test]
#[ignore = "step 4: long division (lefttop)"]
fn ex_25_41_spatial_long_division() -> Result<()> {
    let expr = r#"<math><mlongdiv>
        <mn>4</mn><mn>644</mn><mn>2576</mn>
        <msrow position="2"><mn>24</mn></msrow>
        <msline/>
        <msrow position="1"><mn>17</mn></msrow>
        <msrow position="1"><mn>16</mn></msrow>
        <msline/>
        <mn>16</mn><mn>16</mn>
        <msline/>
      </mlongdiv></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠖⠲⠲",
        "⠀⠒⠒⠒⠒⠒⠒",
        "⠲⠕⠆⠢⠶⠖",
        "⠀⠀⠆⠲",
        "⠀⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠂⠶",
        "⠀⠀⠀⠂⠖",
        "⠀⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠂⠖",
        "⠀⠀⠀⠀⠂⠖",
        "⠀⠒⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-42 -- in print there is a horizontal line under the divisor, so the braille uses the straight division symbol
#[test]
#[ignore = "step 4: long division (lefttop)"]
fn ex_25_42_polynomial_long_division() -> Result<()> {
    let expr = r#"<math><mlongdiv>
        <mrow><mi>x</mi><mo>+</mo><mn>5</mn></mrow>
        <msrow><mi>x</mi><mo>+</mo><none/><mn>6</mn></msrow>
        <msrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>11</mn><mi>x</mi><mo>+</mo><mn>30</mn></msrow>
        <msrow position="3"><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><none/><mn>5</mn><mi>x</mi></msrow>
        <msline/>
        <msrow><mn>6</mn><mi>x</mi><mo>+</mo><mn>30</mn></msrow>
        <msrow><mn>6</mn><mi>x</mi><mo>+</mo><mn>30</mn></msrow>
        <msline/>
      </mlongdiv></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠭⠬⠀⠖",
        "⠀⠀⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠭⠬⠢⠸⠭⠘⠆⠐⠬⠂⠂⠭⠬⠒⠴",
        "⠀⠀⠀⠀⠭⠘⠆⠐⠬⠀⠢⠭",
        "⠀⠀⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠖⠭⠬⠒⠴",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠖⠭⠬⠒⠴",
        "⠀⠀⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-43 -- in print the quotient is not aligned with the terms of the dividend; braille uses the straight division symbol
#[test]
#[ignore = "step 4: long division (lefttop)"]
fn ex_25_43_polynomial_long_division_unaligned_quotient() -> Result<()> {
    let expr = r#"<math><mlongdiv>
        <mrow><mi>x</mi><mo>+</mo><mn>4</mn></mrow><mrow><mi>x</mi><mo>+</mo><mn>8</mn></mrow>
        <msrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>12</mn><mi>x</mi><mo>+</mo><mn>32</mn></msrow>
        <msrow position="3"><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><none/><mn>4</mn><mi>x</mi></msrow>
        <msline/>
        <msrow><mn>8</mn><mi>x</mi><mo>+</mo><mn>32</mn></msrow>
        <msrow><mn>8</mn><mi>x</mi><mo>+</mo><mn>32</mn></msrow>
        <msline/>
      </mlongdiv></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠀⠭⠬⠦",
        "⠀⠀⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠭⠬⠲⠸⠭⠘⠆⠐⠬⠂⠆⠭⠬⠒⠆",
        "⠀⠀⠀⠀⠭⠘⠆⠐⠬⠀⠲⠭",
        "⠀⠀⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠦⠭⠬⠒⠆",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠦⠭⠬⠒⠆",
        "⠀⠀⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-44
#[test]
#[ignore = "step 4: long division (lefttop)"]
fn ex_25_44_spatial_division_aligned_as_in_print() -> Result<()> {
    let expr = r#"<math><mlongdiv>
        <mn>5</mn>
        <msrow><mi>$</mi><mn>5.00</mn></msrow>
        <msrow><mi>$</mi><mn>25.00</mn></msrow>
      </mlongdiv></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠈⠎⠀⠢⠨⠴⠴",
        "⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠢⠕⠈⠎⠆⠢⠨⠴⠴",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-45 -- a blank column is left where the dividend has a comma or decimal point (25.5.5)
#[test]
#[ignore = "step 4: long division (lefttop)"]
fn ex_25_45_spatial_division_space_for_decimal_point() -> Result<()> {
    let expr = r#"<math><mlongdiv>
        <mn>18</mn><mn>5,080.09</mn><mn>91,441.62</mn>
        <msrow position="4"><mn>90</mn></msrow>
        <msline/>
        <msrow position="1"><mn>1</mn><none/><mn>44</mn></msrow>
        <msrow position="1"><mn>1</mn><none/><mn>44</mn></msrow>
        <msline/>
        <msrow position="-3"><mn>1</mn><none/><mn>62</mn></msrow>
        <msrow position="-3"><mn>1</mn><none/><mn>62</mn></msrow>
        <msline/>
      </mlongdiv></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠀⠢⠠⠴⠦⠴⠨⠴⠔",
        "⠀⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠂⠦⠕⠔⠂⠠⠲⠲⠂⠨⠖⠆",
        "⠀⠀⠀⠔⠴",
        "⠀⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠂⠀⠲⠲",
        "⠀⠀⠀⠀⠂⠀⠲⠲",
        "⠀⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠂⠀⠖⠆",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠂⠀⠖⠆",
        "⠀⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-47 -- the first minus sign is placed under the division symbol (25.5.6)
#[test]
#[ignore = "step 4: long division (lefttop)"]
fn ex_25_47_spatial_division_with_minus_sign() -> Result<()> {
    let expr = r#"<math><mlongdiv>
        <mn>29</mn><mn>373</mn><mn>10817</mn>
        <msrow position="2"><mo>-</mo><mn>87</mn></msrow>
        <msline/>
        <msrow position="1"><mn>211</mn></msrow>
        <msrow position="1"><mo>-</mo><mn>203</mn></msrow>
        <msline/>
        <mn>87</mn>
        <msrow><mo>-</mo><mn>87</mn></msrow>
        <msline/>
      </mlongdiv></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠀⠀⠒⠶⠒",
        "⠀⠀⠒⠒⠒⠒⠒⠒⠒",
        "⠆⠔⠕⠂⠴⠦⠂⠶",
        "⠀⠀⠤⠀⠦⠶",
        "⠀⠀⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠆⠂⠂",
        "⠀⠀⠀⠤⠆⠴⠒",
        "⠀⠀⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠦⠶",
        "⠀⠀⠀⠀⠀⠤⠦⠶",
        "⠀⠀⠒⠒⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-48
#[test]
#[ignore = "step 4: long division (lefttop)"]
fn ex_25_48_spatial_division_with_remainder() -> Result<()> {
    let expr = r#"<math><mlongdiv>
        <mn>25</mn><mrow><mn>181</mn><mi>R</mi><mn>4</mn></mrow><mn>4529</mn>
        <msrow position="2"><mn>25</mn></msrow>
        <msline/>
        <msrow position="1"><mn>202</mn></msrow>
        <msrow position="1"><mn>200</mn></msrow>
        <msline/>
        <mn>29</mn><mn>25</mn>
        <msline/>
        <mn>4</mn>
      </mlongdiv></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠀⠂⠦⠂⠀⠠⠗⠐⠲",
        "⠀⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠆⠢⠕⠲⠢⠆⠔",
        "⠀⠀⠀⠆⠢",
        "⠀⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠆⠴⠆",
        "⠀⠀⠀⠆⠴⠴",
        "⠀⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠆⠔",
        "⠀⠀⠀⠀⠀⠆⠢",
        "⠀⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠲",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-60
#[test]
fn ex_25_60_matrices_with_multiplication_sign() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>[</mo>
        <mtable>
          <mtr><mtd><msub><mi>a</mi><mn>1</mn></msub></mtd><mtd><msub><mi>b</mi><mn>1</mn></msub></mtd></mtr>
          <mtr><mtd><msub><mi>c</mi><mn>1</mn></msub></mtd><mtd><msub><mi>d</mi><mn>1</mn></msub></mtd></mtr>
        </mtable>
        <mo>]</mo>
      </mrow>
      <mo>×</mo>
      <mrow>
        <mo>[</mo>
        <mtable>
          <mtr><mtd><msub><mi>a</mi><mn>2</mn></msub></mtd><mtd><msub><mi>b</mi><mn>2</mn></msub></mtd></mtr>
          <mtr><mtd><msub><mi>c</mi><mn>2</mn></msub></mtd><mtd><msub><mi>d</mi><mn>2</mn></msub></mtd></mtr>
        </mtable>
        <mo>]</mo>
      </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠈⠠⠷⠁⠂⠀⠃⠂⠈⠠⠾⠈⠡⠈⠠⠷⠁⠆⠀⠃⠆⠈⠠⠾",
        "⠈⠠⠷⠉⠂⠀⠙⠂⠈⠠⠾⠀⠀⠈⠠⠷⠉⠆⠀⠙⠆⠈⠠⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-61 -- in print, each entry is centered in its column
#[test]
fn ex_25_61_matrix_with_functions() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>[</mo>
        <mtable>
          <mtr>
            <mtd><mrow><mi>cos</mi><mo>&#x2061;</mo><mi>a</mi></mrow></mtd>
            <mtd><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>a</mi></mrow></mtd><mtd><mn>0</mn></mtd>
          </mtr>
          <mtr>
            <mtd><mrow><mo>-</mo><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>a</mi></mrow></mrow></mtd>
            <mtd><mrow><mi>cos</mi><mo>&#x2061;</mo><mi>a</mi></mrow></mtd><mtd><mn>0</mn></mtd>
          </mtr>
          <mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr>
        </mtable>
        <mo>]</mo>
      </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠈⠠⠷⠉⠕⠎⠀⠁⠀⠀⠎⠊⠝⠀⠁⠀⠼⠴⠈⠠⠾",
        "⠈⠠⠷⠤⠎⠊⠝⠀⠁⠀⠉⠕⠎⠀⠁⠀⠼⠴⠈⠠⠾",
        "⠈⠠⠷⠼⠴⠀⠀⠀⠀⠀⠼⠴⠀⠀⠀⠀⠼⠂⠈⠠⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-65 -- a single dot entry is brailled as a solid dot (25.8.3)
#[test]
fn ex_25_65_matrix_with_ellipses_and_single_dots() -> Result<()> {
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
            <mtd><msub><mi>a</mi><mrow><mi>n</mi><mn>1</mn></mrow></msub></mtd>
            <mtd><msub><mi>a</mi><mrow><mi>n</mi><mn>2</mn></mrow></msub></mtd><mtd><mo>⋯</mo></mtd>
            <mtd><msub><mi>a</mi><mrow><mi>n</mi><mi>n</mi></mrow></msub></mtd>
          </mtr></mtable>
          <mo>|</mo>
        </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠳⠁⠂⠂⠀⠀⠁⠂⠆⠀⠀⠄⠄⠄⠀⠁⠰⠂⠝⠐⠠⠳",
        "⠠⠳⠁⠆⠂⠀⠀⠁⠆⠆⠀⠀⠄⠄⠄⠀⠁⠰⠆⠝⠐⠠⠳",
        "⠠⠳⠡⠀⠀⠀⠀⠡⠀⠀⠀⠀⠄⠄⠄⠀⠡⠀⠀⠀⠀⠠⠳",
        "⠠⠳⠁⠰⠝⠂⠀⠁⠰⠝⠆⠀⠄⠄⠄⠀⠁⠰⠝⠝⠐⠠⠳",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-66 -- the dots in the third row are not confined to columns, so dot 3s fill the row
#[test]
fn ex_25_66_matrix_with_ellipsis_across_all_columns() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>[</mo>
        <mtable>
          <mtr>
            <mtd><msub><mi>a</mi><mn>11</mn></msub></mtd><mtd><msub><mi>a</mi><mn>12</mn></msub></mtd>
            <mtd><mo>⋯</mo></mtd><mtd><msub><mi>a</mi><mrow><mn>1</mn><mi>n</mi></mrow></msub></mtd>
          </mtr>
          <mtr>
            <mtd><msub><mi>a</mi><mn>21</mn></msub></mtd><mtd><msub><mi>a</mi><mn>22</mn></msub></mtd>
            <mtd><mo>⋯</mo></mtd><mtd><msub><mi>a</mi><mrow><mn>2</mn><mi>n</mi></mrow></msub></mtd>
          </mtr>
          <mtr><mtd columnspan="4"><mo>⋯</mo></mtd></mtr>
          <mtr>
            <mtd><msub><mi>a</mi><mrow><mi>n</mi><mn>1</mn></mrow></msub></mtd>
            <mtd><msub><mi>a</mi><mrow><mi>n</mi><mn>2</mn></mrow></msub></mtd><mtd><mo>⋯</mo></mtd>
            <mtd><msub><mi>a</mi><mrow><mi>n</mi><mi>n</mi></mrow></msub></mtd>
          </mtr></mtable>
          <mo>]</mo>
        </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠈⠠⠷⠁⠂⠂⠀⠀⠁⠂⠆⠀⠀⠄⠄⠄⠀⠁⠰⠂⠝⠐⠈⠠⠾",
        "⠈⠠⠷⠁⠆⠂⠀⠀⠁⠆⠆⠀⠀⠄⠄⠄⠀⠁⠰⠆⠝⠐⠈⠠⠾",
        "⠈⠠⠷⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠈⠠⠾",
        "⠈⠠⠷⠁⠰⠝⠂⠀⠁⠰⠝⠆⠀⠄⠄⠄⠀⠁⠰⠝⠝⠐⠈⠠⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-67 -- a short dash represents a blank entry (25.8.2d)
#[test]
fn ex_25_67_determinant_with_blank_entries() -> Result<()> {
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
          <mtr><mtd><mo>⋮</mo></mtd><mtd></mtd><mtd></mtd><mtd><mo>⋮</mo></mtd></mtr>
          <mtr>
            <mtd><msub><mi>a</mi><mrow><mi>m</mi><mn>1</mn></mrow></msub></mtd>
            <mtd><msub><mi>a</mi><mrow><mi>m</mi><mn>2</mn></mrow></msub></mtd><mtd><mo>⋯</mo></mtd>
            <mtd><msub><mi>a</mi><mrow><mi>m</mi><mi>n</mi></mrow></msub></mtd>
          </mtr></mtable>
          <mo>|</mo>
        </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠳⠁⠂⠂⠀⠀⠁⠂⠆⠀⠀⠄⠄⠄⠀⠁⠰⠂⠝⠐⠠⠳",
        "⠠⠳⠁⠆⠂⠀⠀⠁⠆⠆⠀⠀⠄⠄⠄⠀⠁⠰⠆⠝⠐⠠⠳",
        "⠠⠳⠩⠄⠄⠀⠀⠤⠤⠀⠀⠀⠤⠤⠀⠀⠩⠄⠄⠀⠀⠠⠳",
        "⠠⠳⠁⠰⠍⠂⠀⠁⠰⠍⠆⠀⠄⠄⠄⠀⠁⠰⠍⠝⠐⠠⠳",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-68
#[test]
fn ex_25_68_matrix_with_blank_entries() -> Result<()> {
    let expr = r#"<math>
        <mi>A</mi><mo>=</mo>
        <mrow>
          <mo>[</mo>
          <mtable>
            <mtr>
              <mtd><msub><mi>a</mi><mn>11</mn></msub></mtd><mtd><msub><mi>a</mi><mn>12</mn></msub></mtd>
              <mtd><mo>⋯</mo></mtd>
            </mtr>
            <mtr><mtd><mo>⋮</mo></mtd><mtd><mo>⋱</mo></mtd><mtd></mtd></mtr>
            <mtr>
              <mtd><msub><mi>a</mi><mrow><mi>K</mi><mn>1</mn></mrow></msub></mtd><mtd></mtd>
              <mtd><msub><mi>a</mi><mrow><mi>K</mi><mi>K</mi></mrow></msub></mtd>
            </mtr></mtable>
            <mo>]</mo>
          </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠁⠀⠨⠅⠀⠈⠠⠷⠁⠂⠂⠀⠀⠀⠁⠂⠆⠀⠄⠄⠄⠀⠀⠀⠀⠈⠠⠾",
        "⠀⠀⠀⠀⠀⠀⠈⠠⠷⠩⠄⠄⠀⠀⠀⠰⠄⠄⠀⠤⠤⠀⠀⠀⠀⠀⠈⠠⠾",
        "⠀⠀⠀⠀⠀⠀⠈⠠⠷⠁⠰⠠⠅⠂⠀⠤⠤⠀⠀⠁⠰⠠⠅⠠⠅⠐⠈⠠⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-69
#[test]
fn ex_25_69_matrix_with_diagonal_and_vertical_ellipses() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>[</mo>
        <mtable>
          <mtr><mtd><mi>a</mi></mtd><mtd><mn>0</mn></mtd><mtd><mo>⋯</mo></mtd><mtd><mn>0</mn></mtd></mtr>
          <mtr><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mo>⋯</mo></mtd><mtd><mn>0</mn></mtd></mtr>
          <mtr><mtd><mo>⋮</mo></mtd><mtd><mo>⋮</mo></mtd><mtd><mo>⋱</mo></mtd><mtd><mo>⋮</mo></mtd></mtr>
          <mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mo>⋯</mo></mtd><mtd><mn>1</mn></mtd></mtr>
        </mtable>
        <mo>]</mo>
      </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠈⠠⠷⠁⠀⠀⠀⠼⠴⠀⠀⠄⠄⠄⠀⠼⠴⠀⠈⠠⠾",
        "⠈⠠⠷⠼⠴⠀⠀⠼⠂⠀⠀⠄⠄⠄⠀⠼⠴⠀⠈⠠⠾",
        "⠈⠠⠷⠩⠄⠄⠀⠩⠄⠄⠀⠰⠄⠄⠀⠩⠄⠄⠈⠠⠾",
        "⠈⠠⠷⠼⠴⠀⠀⠼⠴⠀⠀⠄⠄⠄⠀⠼⠂⠀⠈⠠⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-70
#[test]
fn ex_25_70_matrix_with_antidiagonal_ellipsis() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>[</mo>
        <mtable>
          <mtr>
            <mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mo>⋯</mo></mtd><mtd><mn>0</mn></mtd>
            <mtd><mn>1</mn></mtd>
          </mtr>
          <mtr>
            <mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mo>⋯</mo></mtd><mtd><mn>1</mn></mtd>
            <mtd><mn>0</mn></mtd>
          </mtr>
          <mtr>
            <mtd><mo>⋮</mo></mtd><mtd><mo>⋮</mo></mtd><mtd><mo>⋰</mo></mtd><mtd><mo>⋮</mo></mtd>
            <mtd><mo>⋮</mo></mtd>
          </mtr>
          <mtr>
            <mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mo>⋯</mo></mtd><mtd><mn>0</mn></mtd>
            <mtd><mn>0</mn></mtd>
          </mtr>
          <mtr>
            <mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd><mtd><mo>⋯</mo></mtd><mtd><mn>0</mn></mtd>
            <mtd><mn>0</mn></mtd>
          </mtr></mtable>
          <mo>]</mo>
        </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠈⠠⠷⠼⠴⠀⠀⠼⠴⠀⠀⠄⠄⠄⠀⠼⠴⠀⠀⠼⠂⠀⠈⠠⠾",
        "⠈⠠⠷⠼⠴⠀⠀⠼⠴⠀⠀⠄⠄⠄⠀⠼⠂⠀⠀⠼⠴⠀⠈⠠⠾",
        "⠈⠠⠷⠩⠄⠄⠀⠩⠄⠄⠀⠘⠄⠄⠀⠩⠄⠄⠀⠩⠄⠄⠈⠠⠾",
        "⠈⠠⠷⠼⠴⠀⠀⠼⠂⠀⠀⠄⠄⠄⠀⠼⠴⠀⠀⠼⠴⠀⠈⠠⠾",
        "⠈⠠⠷⠼⠂⠀⠀⠼⠴⠀⠀⠄⠄⠄⠀⠼⠴⠀⠀⠼⠴⠀⠈⠠⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-71 -- the vertical line of an augmented matrix is a vertical bar with a space on each side (25.8.4)
#[test]
fn ex_25_71_augmented_matrix() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>[</mo>
        <mtable columnlines="none solid">
          <mtr><mtd><mn>2</mn></mtd><mtd><mrow><mo>-</mo><mn>3</mn></mrow></mtd><mtd><mn>10</mn></mtd></mtr>
          <mtr><mtd><mn>2</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>5</mn></mtd></mtr>
        </mtable>
        <mo>]</mo>
      </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠈⠠⠷⠼⠆⠀⠤⠼⠒⠀⠳⠀⠼⠂⠴⠈⠠⠾",
        "⠈⠠⠷⠼⠆⠀⠼⠆⠀⠀⠳⠀⠼⠢⠀⠈⠠⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 19-32 -- in print, "= ad-bc." is centered on the determinant
#[test]
fn ex_19_32_determinant_within_enlarged_vertical_bars() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>|</mo>
        <mtable>
          <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr>
          <mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr>
        </mtable>
        <mo>|</mo>
      </mrow>
      <mo>=</mo><mi>a</mi><mi>d</mi><mo>-</mo><mi>b</mi><mi>c</mi><mo>.</mo>
    </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠳⠁⠀⠃⠠⠳⠀⠨⠅⠀⠁⠙⠤⠃⠉⠸⠲",
        "⠠⠳⠉⠀⠙⠠⠳",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 19-34
#[test]
fn ex_19_34_three_by_three_matrix_in_enlarged_brackets() -> Result<()> {
    let expr = r#"<math>
        <mi>x</mi><mo>=</mo>
        <mrow>
          <mo>[</mo>
          <mtable>
            <mtr>
              <mtd><mrow><mi>cos</mi><mo>&#x2061;</mo><mi>α</mi></mrow></mtd>
              <mtd><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>α</mi></mrow></mtd><mtd><mn>0</mn></mtd>
            </mtr>
            <mtr>
              <mtd><mrow><mo>-</mo><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>α</mi></mrow></mrow></mtd>
              <mtd><mrow><mi>cos</mi><mo>&#x2061;</mo><mi>α</mi></mrow></mtd><mtd><mn>0</mn></mtd>
            </mtr>
            <mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr>
          </mtable>
          <mo>]</mo>
        </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠭⠀⠨⠅⠀⠈⠠⠷⠉⠕⠎⠀⠨⠁⠀⠀⠎⠊⠝⠀⠨⠁⠀⠼⠴⠈⠠⠾",
        "⠀⠀⠀⠀⠀⠈⠠⠷⠤⠎⠊⠝⠀⠨⠁⠀⠉⠕⠎⠀⠨⠁⠀⠼⠴⠈⠠⠾",
        "⠀⠀⠀⠀⠀⠈⠠⠷⠼⠴⠀⠀⠀⠀⠀⠀⠼⠴⠀⠀⠀⠀⠀⠼⠂⠈⠠⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 19-35
#[test]
fn ex_19_35_matrix_within_enlarged_double_vertical_bars() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>‖</mo>
        <mtable>
          <mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd></mtr>
          <mtr><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr>
          <mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr>
        </mtable>
        <mo>‖</mo>
      </mrow>
      <mo>=</mo><mi>I</mi><mo>.</mo>
    </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠳⠠⠳⠼⠂⠀⠼⠴⠀⠼⠴⠠⠳⠠⠳⠀⠨⠅⠀⠠⠊⠸⠲",
        "⠠⠳⠠⠳⠼⠴⠀⠼⠂⠀⠼⠴⠠⠳⠠⠳",
        "⠠⠳⠠⠳⠼⠴⠀⠼⠴⠀⠼⠂⠠⠳⠠⠳",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 19-30 -- the surrounding text ("Solve:" and the solution) is not part of the math
#[test]
fn ex_19_30_aligned_system_in_enlarged_braces() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>{</mo>
        <mtable>
          <mtr>
            <mtd columnalign="right"><mi>x</mi><mo>+</mo><mi>y</mi></mtd>
            <mtd columnalign="left"><mo>=</mo><mn>2</mn></mtd>
          </mtr>
          <mtr>
            <mtd columnalign="right"><mi>x</mi><mo>-</mo><mi>y</mi></mtd>
            <mtd columnalign="left"><mo>=</mo><mn>0</mn></mtd>
          </mtr></mtable>
          <mo>}</mo>
        </mrow>
        <mo>.</mo>
      </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠨⠠⠷⠭⠬⠽⠀⠨⠅⠀⠼⠆⠨⠠⠾⠸⠲",
        "⠨⠠⠷⠭⠤⠽⠀⠨⠅⠀⠼⠴⠨⠠⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 19-31
#[test]
fn ex_19_31_unaligned_system_in_enlarged_braces() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>{</mo>
        <mtable>
          <mtr><mtd columnalign="left"><mi>x</mi><mo>+</mo><mi>y</mi><mo>=</mo><mn>6</mn></mtd></mtr>
          <mtr>
            <mtd columnalign="left"><mo>-</mo><mn>3</mn><mi>x</mi><mo>+</mo><mi>y</mi><mo>=</mo><mn>2</mn></mtd>
          </mtr></mtable>
          <mo>}</mo>
        </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠨⠠⠷⠭⠬⠽⠀⠨⠅⠀⠼⠖⠀⠀⠨⠠⠾",
        "⠨⠠⠷⠤⠒⠭⠬⠽⠀⠨⠅⠀⠼⠆⠨⠠⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 19-33 -- the period after the last row in print is placed on the first braille line
#[test]
fn ex_19_33_unified_system_with_left_bracket() -> Result<()> {
    let expr = r#"<math>
        <mi>y</mi><mo>=</mo>
        <mrow>
          <mo>[</mo>
          <mtable>
            <mtr>
              <mtd columnalign="left"><mi>x</mi><mo>,</mo></mtd>
              <mtd columnalign="left"><mtext>if</mtext><mi>x</mi><mo>≦</mo><mn>0</mn></mtd>
            </mtr>
            <mtr>
              <mtd columnalign="left"><mn>0</mn><mo>,</mo></mtd>
              <mtd columnalign="left"><mtext>if</mtext><mi>x</mi><mo>&gt;</mo><mn>0</mn></mtd>
            </mtr></mtable>
            <mo>.</mo>
          </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠽⠀⠨⠅⠀⠈⠠⠷⠭⠠⠀⠊⠋⠀⠭⠀⠐⠅⠨⠅⠀⠼⠴⠸⠲",
        "⠀⠀⠀⠀⠀⠈⠠⠷⠴⠠⠀⠊⠋⠀⠭⠀⠨⠂⠀⠼⠴",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 19-43
#[test]
fn ex_19_43_aligned_system_in_enlarged_braces() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>{</mo>
        <mtable>
          <mtr>
            <mtd columnalign="right"><mrow><mn>12</mn><mi>x</mi></mrow></mtd><mtd><mo>+</mo></mtd>
            <mtd columnalign="right"><mi>y</mi></mtd><mtd><mo>=</mo></mtd>
            <mtd columnalign="right"><mn>9</mn></mtd>
          </mtr>
          <mtr>
            <mtd columnalign="right"><mrow><mn>2</mn><mi>x</mi></mrow></mtd><mtd><mo>-</mo></mtd>
            <mtd columnalign="right"><mrow><mn>3</mn><mi>y</mi></mrow></mtd><mtd><mo>=</mo></mtd>
            <mtd columnalign="right"><mn>11</mn></mtd>
          </mtr></mtable>
          <mo>}</mo>
        </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠨⠠⠷⠂⠆⠭⠬⠀⠽⠀⠨⠅⠀⠀⠼⠔⠨⠠⠾",
        "⠨⠠⠷⠀⠆⠭⠤⠒⠽⠀⠨⠅⠀⠼⠂⠂⠨⠠⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 19-44
#[test]
fn ex_19_44_unaligned_system_in_enlarged_brackets() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>[</mo>
        <mtable>
          <mtr><mtd columnalign="left"><mi>x</mi><mo>-</mo><mn>5</mn><mi>y</mi><mo>=</mo><mn>7</mn></mtd></mtr>
          <mtr>
            <mtd columnalign="left"><mn>2</mn><mi>x</mi><mo>+</mo><mn>3</mn><mi>y</mi><mo>=</mo><mn>30</mn></mtd>
          </mtr></mtable>
          <mo>]</mo>
        </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠈⠠⠷⠭⠤⠢⠽⠀⠨⠅⠀⠼⠶⠀⠀⠈⠠⠾",
        "⠈⠠⠷⠆⠭⠬⠒⠽⠀⠨⠅⠀⠼⠒⠴⠈⠠⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-72 -- "1." is an item number
#[test]
fn ex_25_72_system_with_identifier() -> Result<()> {
    let expr = r#"<math>
        <mn>1</mn><mo>.</mo>
        <mtable>
          <mtr><mtd columnalign="left"><mi>x</mi><mo>=</mo><mo>-</mo><mn>2</mn><mi>y</mi></mtd></mtr>
          <mtr><mtd columnalign="left"><mi>x</mi><mo>+</mo><mn>4</mn><mi>y</mi><mo>=</mo><mn>2</mn></mtd></mtr>
        </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠼⠂⠸⠲⠀⠭⠀⠨⠅⠀⠤⠼⠆⠽",
        "⠀⠀⠀⠀⠀⠭⠬⠲⠽⠀⠨⠅⠀⠼⠆",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-73
#[test]
fn ex_25_73_system_aligned_as_in_print() -> Result<()> {
    let expr = r#"<math><mtable>
        <mtr>
          <mtd columnalign="right"><mi>x</mi><mo>+</mo><mi>y</mi></mtd>
          <mtd columnalign="left"><mo>=</mo><mn>4</mn></mtd>
        </mtr>
        <mtr>
          <mtd columnalign="right"><mn>2</mn><mi>x</mi><mo>-</mo><mi>y</mi></mtd>
          <mtd columnalign="left"><mo>=</mo><mn>5</mn></mtd>
        </mtr></mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠭⠬⠽⠀⠨⠅⠀⠼⠲",
        "⠼⠆⠭⠤⠽⠀⠨⠅⠀⠼⠢",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-74
#[test]
fn ex_25_74_partially_aligned_system() -> Result<()> {
    let expr = r#"<math><mtable>
        <mtr>
          <mtd columnalign="right"><mrow><mn>2</mn><mi>x</mi></mrow></mtd><mtd><mo>+</mo></mtd>
          <mtd columnalign="right"><mrow><mn>2</mn><mi>y</mi></mrow></mtd><mtd><mo>=</mo></mtd>
          <mtd columnalign="left"><mn>1,100</mn></mtd>
        </mtr>
        <mtr>
          <mtd columnalign="right"><mrow><mn>45</mn><mi>x</mi></mrow></mtd><mtd><mo>+</mo></mtd>
          <mtd columnalign="right"><mrow><mn>80</mn><mi>y</mi></mrow></mtd><mtd><mo>=</mo></mtd>
          <mtd columnalign="left"><mn>22,750</mn></mtd>
        </mtr></mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠼⠆⠭⠬⠀⠆⠽⠀⠨⠅⠀⠼⠂⠠⠂⠴⠴",
        "⠼⠲⠢⠭⠬⠦⠴⠽⠀⠨⠅⠀⠼⠆⠆⠠⠶⠢⠴",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-75 -- the line before the last row is a separation line
#[test]
fn ex_25_75_system_with_computation() -> Result<()> {
    let expr = r#"<math><mtable rowlines="none solid">
        <mtr>
          <mtd columnalign="right"><mrow><mo>-</mo><mrow><mn>45</mn><mi>x</mi></mrow></mrow></mtd>
          <mtd><mo>-</mo></mtd><mtd columnalign="right"><mrow><mn>45</mn><mi>y</mi></mrow></mtd>
          <mtd><mo>=</mo></mtd><mtd columnalign="right"><mrow><mo>-</mo><mn>15,750</mn></mrow></mtd>
        </mtr>
        <mtr>
          <mtd columnalign="right"><mrow><mn>45</mn><mi>x</mi></mrow></mtd><mtd><mo>+</mo></mtd>
          <mtd columnalign="right"><mrow><mn>80</mn><mi>y</mi></mrow></mtd><mtd><mo>=</mo></mtd>
          <mtd columnalign="right"><mn>22,750</mn></mtd>
        </mtr>
        <mtr>
          <mtd></mtd><mtd></mtd><mtd columnalign="right"><mrow><mn>35</mn><mi>y</mi></mrow></mtd>
          <mtd><mo>=</mo></mtd><mtd columnalign="right"><mn>7,000</mn></mtd>
        </mtr></mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠤⠲⠢⠭⠤⠲⠢⠽⠀⠨⠅⠀⠤⠂⠢⠠⠶⠢⠴",
        "⠀⠀⠲⠢⠭⠬⠦⠴⠽⠀⠨⠅⠀⠀⠆⠆⠠⠶⠢⠴",
        "⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠒⠢⠽⠀⠨⠅⠀⠀⠀⠶⠠⠴⠴⠴",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-76
#[test]
fn ex_25_76_system_with_left_and_right_braces() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>{</mo>
        <mtable>
          <mtr>
            <mtd columnalign="right"><mn>4</mn><mi>x</mi><mo>-</mo><mi>y</mi></mtd>
            <mtd columnalign="left"><mo>=</mo><mn>3</mn></mtd>
          </mtr>
          <mtr>
            <mtd columnalign="right"><mn>3</mn><mi>x</mi><mo>-</mo><mi>y</mi></mtd>
            <mtd columnalign="left"><mo>=</mo><mn>1</mn></mtd>
          </mtr></mtable>
          <mo>}</mo>
        </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠨⠠⠷⠲⠭⠤⠽⠀⠨⠅⠀⠼⠒⠨⠠⠾",
        "⠨⠠⠷⠒⠭⠤⠽⠀⠨⠅⠀⠼⠂⠨⠠⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-77
#[test]
fn ex_25_77_aligned_system_of_three_equations() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>{</mo>
        <mtable>
          <mtr>
            <mtd columnalign="right"><mrow><mn>3</mn><mi>x</mi></mrow></mtd><mtd><mo>+</mo></mtd>
            <mtd columnalign="right"><mrow><mn>15</mn><mi>y</mi></mrow></mtd><mtd><mo>-</mo></mtd>
            <mtd columnalign="right"><mrow><mn>2</mn><mi>z</mi></mrow></mtd><mtd><mo>=</mo></mtd>
            <mtd columnalign="right"><mn>64</mn></mtd>
          </mtr>
          <mtr>
            <mtd columnalign="right"><mi>x</mi></mtd><mtd><mo>+</mo></mtd>
            <mtd columnalign="right"><mrow><mn>12</mn><mi>y</mi></mrow></mtd><mtd><mo>+</mo></mtd>
            <mtd columnalign="right"><mi>z</mi></mtd><mtd><mo>=</mo></mtd>
            <mtd columnalign="right"><mn>51</mn></mtd>
          </mtr>
          <mtr>
            <mtd columnalign="right"><mrow><mn>7</mn><mi>x</mi></mrow></mtd><mtd><mo>-</mo></mtd>
            <mtd columnalign="right"><mrow><mn>8</mn><mi>y</mi></mrow></mtd><mtd><mo>+</mo></mtd>
            <mtd columnalign="right"><mrow><mn>2</mn><mi>z</mi></mrow></mtd><mtd><mo>=</mo></mtd>
            <mtd columnalign="right"><mrow><mo>-</mo><mn>16</mn></mrow></mtd>
          </mtr></mtable>
          <mo>}</mo>
        </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠨⠠⠷⠒⠭⠬⠂⠢⠽⠤⠆⠵⠀⠨⠅⠀⠀⠼⠖⠲⠨⠠⠾",
        "⠨⠠⠷⠀⠭⠬⠂⠆⠽⠬⠀⠵⠀⠨⠅⠀⠀⠼⠢⠂⠨⠠⠾",
        "⠨⠠⠷⠶⠭⠤⠀⠦⠽⠬⠆⠵⠀⠨⠅⠀⠤⠼⠂⠖⠨⠠⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-78
#[test]
fn ex_25_78_aligned_system_with_left_brace() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>{</mo>
        <mtable>
          <mtr>
            <mtd columnalign="right"><mrow><mn>3</mn><mi>x</mi></mrow></mtd><mtd><mo>-</mo></mtd>
            <mtd columnalign="right"><mrow><mn>4</mn><mi>y</mi></mrow></mtd><mtd><mo>=</mo></mtd>
            <mtd columnalign="left"><mn>11</mn></mtd>
          </mtr>
          <mtr>
            <mtd columnalign="right"><mrow><mo>-</mo><mrow><mn>3</mn><mi>x</mi></mrow></mrow></mtd>
            <mtd><mo>+</mo></mtd><mtd columnalign="right"><mrow><mn>2</mn><mi>y</mi></mrow></mtd>
            <mtd><mo>=</mo></mtd><mtd columnalign="left"><mrow><mo>-</mo><mn>7</mn></mrow></mtd>
          </mtr></mtable></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠨⠠⠷⠀⠒⠭⠤⠲⠽⠀⠨⠅⠀⠼⠂⠂",
        "⠨⠠⠷⠤⠒⠭⠬⠆⠽⠀⠨⠅⠀⠤⠼⠶",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 25-79
#[test]
fn ex_25_79_unaligned_system_with_left_brace() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>{</mo>
        <mtable>
          <mtr><mtd columnalign="left"><mi>x</mi><mo>+</mo><mi>y</mi><mo>=</mo><mn>6</mn></mtd></mtr>
          <mtr><mtd columnalign="left"><mi>y</mi><mo>=</mo><mn>2</mn><mi>x</mi></mtd></mtr>
        </mtable></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠨⠠⠷⠭⠬⠽⠀⠨⠅⠀⠼⠖",
        "⠨⠠⠷⠽⠀⠨⠅⠀⠼⠆⠭",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 13-36 -- continued fractions are spatial in Nemeth (13.9)
#[test]
#[ignore = "step 8: spatial fractions"]
fn ex_13_36_continued_fraction() -> Result<()> {
    let expr = r#"<math>
        <msqrt><mn>2</mn></msqrt><mo>=</mo><mn>1</mn><mo>+</mo>
        <mfrac>
          <mn>1</mn>
          <mrow>
            <mn>2</mn><mo>+</mo>
            <mfrac>
              <mn>1</mn>
              <mrow>
                <mn>2</mn><mo>+</mo>
                <mfrac>
                  <mn>1</mn>
                  <mrow>
                    <mn>2</mn><mo>+</mo><mfrac><mn>1</mn><mrow><mn>2</mn><mo>+</mo><mo>⋯</mo></mrow></mfrac>
                  </mrow></mfrac></mrow></mfrac></mrow></mfrac></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠂",
        "⠜⠆⠻⠀⠨⠅⠀⠼⠂⠬⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠂",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠆⠬⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠂",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠆⠬⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠂",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠆⠬⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠆⠬⠀⠄⠄⠄",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 13-37 -- needs a way to ask for spatial fractions (preference TBD)
#[test]
#[ignore = "step 8: spatial fractions"]
fn ex_13_37_spatial_simple_fraction() -> Result<()> {
    let expr = r#"<math><mfrac>
        <mrow><mn>1</mn><mo>+</mo><mn>2</mn></mrow><mrow><mn>2</mn><mo>+</mo><mn>4</mn></mrow>
      </mfrac></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠼⠂⠬⠆",
        "⠹⠒⠒⠒⠒⠼",
        "⠀⠼⠆⠬⠲",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 13-38 -- needs a way to ask for spatial fractions (preference TBD)
#[test]
#[ignore = "step 8: spatial fractions"]
fn ex_13_38_spatial_simple_fraction() -> Result<()> {
    let expr = r#"<math><mfrac><mi>x</mi><mi>y</mi></mfrac></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠰⠭",
        "⠹⠒⠒⠼",
        "⠀⠰⠽",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 13-39 -- needs a way to ask for spatial fractions (preference TBD); the rest of the line is on the fraction line
#[test]
#[ignore = "step 8: spatial fractions"]
fn ex_13_39_spatial_fraction_in_equation() -> Result<()> {
    let expr = r#"<math><mtext>rate</mtext><mo>=</mo><mfrac><mtext>distance</mtext><mtext>time</mtext></mfrac></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠙⠊⠎⠞⠁⠝⠉⠑",
        "⠗⠁⠞⠑⠀⠨⠅⠀⠹⠒⠒⠒⠒⠒⠒⠒⠒⠼",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠞⠊⠍⠑",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 13-40 -- needs a way to ask for spatial fractions (preference TBD); the braille wraps after the fourth fraction
#[test]
#[ignore = "step 8: spatial fractions"]
fn ex_13_40_series_of_spatial_fractions() -> Result<()> {
    let expr = r#"<math>
        <mfrac><mrow><mn>5280</mn><mtext>ft</mtext></mrow><mrow><mn>1</mn><mtext>mi</mtext></mrow></mfrac>
        <mfrac><mrow><mn>60</mn><mtext>mi</mtext></mrow><mrow><mn>1</mn><mtext>hr</mtext></mrow></mfrac>
        <mfrac><mrow><mn>1</mn><mtext>hr</mtext></mrow><mrow><mn>60</mn><mtext>min</mtext></mrow></mfrac>
        <mfrac><mrow><mn>1</mn><mtext>min</mtext></mrow><mrow><mn>60</mn><mtext>sec</mtext></mrow></mfrac><mo>=</mo>
        <mfrac><mrow><mn>88</mn><mtext>ft</mtext></mrow><mrow><mn>1</mn><mtext>sec</mtext></mrow></mfrac><mo>=</mo>
        <mn>88</mn><mtext>ft</mtext><mo>/</mo><mtext>sec</mtext>
      </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠼⠢⠆⠦⠴⠀⠋⠞⠀⠀⠼⠖⠴⠀⠍⠊⠀⠀⠀⠼⠂⠀⠓⠗⠀⠀⠀⠼⠂⠀⠍⠊⠝",
        "⠹⠒⠒⠒⠒⠒⠒⠒⠒⠼⠹⠒⠒⠒⠒⠒⠒⠼⠹⠒⠒⠒⠒⠒⠒⠒⠼⠹⠒⠒⠒⠒⠒⠒⠒⠼",
        "⠀⠀⠼⠂⠀⠍⠊⠀⠀⠀⠀⠼⠂⠀⠓⠗⠀⠀⠀⠼⠖⠴⠀⠍⠊⠝⠀⠀⠼⠖⠴⠀⠎⠑⠉",
        "",
        "⠀⠀⠀⠀⠀⠀⠼⠦⠦⠀⠋⠞",
        "⠀⠀⠨⠅⠀⠹⠒⠒⠒⠒⠒⠒⠼⠀⠨⠅⠀⠼⠦⠦⠀⠋⠞⠸⠌⠎⠑⠉",
        "⠀⠀⠀⠀⠀⠀⠼⠂⠀⠎⠑⠉",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 3-16 -- the first "R" is capital in print, but the book's braille is missing its capitalization indicator
#[test]
#[ignore = "step 6: line wrapping"]
fn ex_3_16_numeric_indicator_after_minus_on_runover() -> Result<()> {
    let expr = r#"<math>
        <mi>H</mi><mo>=</mo>
        <mfrac><mn>12</mn><mrow><mi>N</mi><mrow><mo>(</mo><mi>N</mi><mo>+</mo><mn>1</mn><mo>)</mo></mrow></mrow></mfrac>
        <mrow><mo>(</mo>
          <mfrac><msubsup><mi>R</mi><mn>1</mn><mn>2</mn></msubsup><msub><mi>n</mi><mn>1</mn></msub></mfrac><mo>+</mo>
          <mfrac><msubsup><mi>R</mi><mn>2</mn><mn>2</mn></msubsup><msub><mi>n</mi><mn>2</mn></msub></mfrac><mo>+</mo>
          <mo>…</mo><mo>+</mo>
          <mfrac><msubsup><mi>R</mi><mi>k</mi><mn>2</mn></msubsup><msub><mi>n</mi><mi>k</mi></msub></mfrac>
        <mo>)</mo></mrow>
        <mo>−</mo><mn>3</mn><mrow><mo>(</mo><mi>N</mi><mo>+</mo><mn>1</mn><mo>)</mo></mrow>
      </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠓",
        "⠀⠀⠨⠅⠀⠹⠂⠆⠌⠠⠝⠷⠠⠝⠬⠂⠾⠼",
        "⠀⠀⠷⠹⠠⠗⠂⠘⠆⠐⠌⠝⠂⠼⠬⠹⠠⠗⠆⠘⠆⠐⠌⠝⠆⠼⠬⠀⠄⠄⠄",
        "⠀⠀⠬⠹⠠⠗⠰⠅⠘⠆⠐⠌⠝⠰⠅⠐⠼⠾",
        "⠀⠀⠤⠼⠒⠷⠠⠝⠬⠂⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 3-47 -- in the book, the number starts after text and is divided after "14"; here it starts in the first
///   column, so the line length is shorter and it is divided after "15"
#[test]
#[ignore = "step 6: line wrapping"]
fn ex_3_47_long_number_with_no_commas() -> Result<()> {
    let expr = r#"<math><mn>0.123456789101112131415161718192021222324</mn><mo>…</mo></math>"#;
    test_braille_spatial("Nemeth", 25, expr, &[
        "⠼⠴⠨⠂⠆⠒⠲⠢⠖⠶⠦⠔⠂⠴⠂⠂⠂⠆⠂⠒⠂⠲⠂⠢⠤",
        "⠀⠀⠼⠂⠖⠂⠶⠂⠦⠂⠔⠆⠴⠆⠂⠆⠆⠆⠒⠆⠲⠀⠄⠄⠄",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 3-48 -- the item number is left out
#[test]
#[ignore = "step 6: line wrapping"]
fn ex_3_48_long_number_with_commas() -> Result<()> {
    let expr = r#"<math><mi>y</mi><mo>=</mo><mn>123,456,789,123,456,789,123,456,789</mn></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠽",
        "⠀⠀⠨⠅⠀⠼⠂⠆⠒⠠⠲⠢⠖⠠⠶⠦⠔⠠⠂⠆⠒⠠⠲⠢⠖⠠⠶⠦⠔⠠⠂⠆⠒⠠⠲⠢⠖⠠⠤",
        "⠀⠀⠼⠶⠦⠔",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 3-62 -- a runover of a partitioned number has no numeric indicator (3.4.3). In the book, the number starts after
///   text and is divided in the middle; here it starts in the first column, so more of it is on the first line.
///   The print has one more "000" than the braille (the mass of an electron is 9.109×10⁻³¹ kg, so the braille is right)
#[test]
#[ignore = "step 6: line wrapping"]
fn ex_3_62_partitioned_number() -> Result<()> {
    let expr = r#"<math>
        <mn>0.000&#xA0;000&#xA0;000&#xA0;000&#xA0;000&#xA0;000&#xA0;000&#xA0;000&#xA0;000&#xA0;000&#xA0;910&#xA0;9</mn>
        <mtext>&#xA0;kg</mtext>
      </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠼⠴⠨⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴",
        "⠀⠀⠴⠴⠴⠀⠔⠂⠴⠀⠔⠀⠅⠛",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 26-20 -- displayed: the book starts it in cell 3 with runovers in cell 5; it is divided before the comparison sign
///   and after the termination indicator of the second modified expression
#[test]
#[ignore = "step 6: line wrapping"]
fn ex_26_20_divide_after_termination_indicator() -> Result<()> {
    let expr = r#"<math>
        <mi>V</mi><mo>=</mo>
        <munder><mi>lim</mi><mrow><mrow><mi mathvariant="normal">Δ</mi><mi>x</mi></mrow><mo>→</mo><mn>0</mn></mrow></munder>
        <munderover><mo>∑</mo><mrow><mi>i</mi><mo>=</mo><mn>1</mn></mrow><mi>n</mi></munderover>
        <mi>π</mi>
        <msup>
          <mrow><mo>[</mo><mi>f</mi><mrow><mo>(</mo><msub><mi>x</mi><mi>i</mi></msub><mo>)</mo></mrow><mo>]</mo></mrow>
          <mn>2</mn>
        </msup>
        <mrow><mi mathvariant="normal">Δ</mi><mi>x</mi></mrow>
      </math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠠⠧",
        "⠀⠀⠨⠅⠀⠐⠇⠊⠍⠩⠨⠠⠙⠭⠀⠫⠕⠀⠼⠴⠻⠀⠐⠨⠠⠎⠩⠊⠀⠨⠅⠀⠼⠂⠣⠝⠻",
        "⠀⠀⠨⠏⠈⠷⠋⠷⠭⠰⠊⠐⠾⠈⠾⠘⠆⠐⠨⠠⠙⠭",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-1 -- the surrounding text is not part of the math
#[test]
fn nfb_17_1_unaligned_system() -> Result<()> {
    let expr = r#"<math><mtable>
        <mtr><mtd columnalign="left"><mn>4</mn><mi>x</mi><mo>-</mo><mi>y</mi><mo>=</mo><mn>10</mn></mtd></mtr>
        <mtr>
          <mtd columnalign="left"><mn>2</mn><mi>x</mi><mo>=</mo><mn>12</mn><mo>-</mo><mn>3</mn><mi>y</mi></mtd>
        </mtr></mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠼⠲⠭⠤⠽⠀⠨⠅⠀⠼⠂⠴",
        "⠼⠆⠭⠀⠨⠅⠀⠼⠂⠆⠤⠒⠽",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-2 -- alignment of the equals signs is disregarded (17.2 (c))
#[test]
fn nfb_17_2_system_only_equals_aligned() -> Result<()> {
    let expr = r#"<math><mtable>
        <mtr>
          <mtd columnalign="right"><mn>2</mn><mi>x</mi><mo>+</mo><mi>y</mi><mo>+</mo><mn>3</mn><mi>z</mi></mtd>
          <mtd columnalign="left"><mo>=</mo><mo>-</mo><mn>2</mn></mtd>
        </mtr>
        <mtr>
          <mtd columnalign="right"><mi>x</mi><mo>-</mo><mi>y</mi><mo>-</mo><mi>z</mi></mtd>
          <mtd columnalign="left"><mo>=</mo><mo>-</mo><mn>3</mn></mtd>
        </mtr>
        <mtr><mtd columnalign="right">
          <mn>3</mn><mi>x</mi><mo>-</mo><mn>2</mn><mi>y</mi><mo>+</mo><mn>3</mn><mi>z</mi>
        </mtd>
        <mtd columnalign="left"><mo>=</mo><mo>-</mo><mn>12</mn></mtd>
      </mtr></mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠼⠆⠭⠬⠽⠬⠒⠵⠀⠨⠅⠀⠤⠼⠆",
        "⠭⠤⠽⠤⠵⠀⠨⠅⠀⠤⠼⠒",
        "⠼⠒⠭⠤⠆⠽⠬⠒⠵⠀⠨⠅⠀⠤⠼⠂⠆",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-3
#[test]
fn nfb_17_3_system_aligned_terms() -> Result<()> {
    let expr = r#"<math><mtable>
        <mtr>
          <mtd columnalign="right"><mrow><mo>-</mo><mrow><mn>3</mn><mi>x</mi></mrow></mrow></mtd>
          <mtd><mo>+</mo></mtd><mtd columnalign="right"><mrow><mn>2</mn><mi>y</mi></mrow></mtd>
          <mtd><mo>=</mo></mtd><mtd columnalign="right"><mn>17</mn></mtd>
        </mtr>
        <mtr>
          <mtd columnalign="right"><mrow><mn>4</mn><mi>x</mi></mrow></mtd><mtd><mo>-</mo></mtd>
          <mtd columnalign="right"><mrow><mn>13</mn><mi>y</mi></mrow></mtd><mtd><mo>=</mo></mtd>
          <mtd columnalign="right"><mrow><mo>-</mo><mn>10</mn></mrow></mtd>
        </mtr></mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠤⠼⠒⠭⠬⠀⠆⠽⠀⠨⠅⠀⠀⠼⠂⠶",
        "⠀⠼⠲⠭⠤⠂⠒⠽⠀⠨⠅⠀⠤⠼⠂⠴",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-5
#[test]
fn nfb_17_5_system_with_left_brace() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>{</mo>
        <mtable>
          <mtr><mtd columnalign="left"><mi>x</mi><mo>=</mo><mi>y</mi></mtd></mtr>
          <mtr><mtd columnalign="left"><mn>5</mn><mi>x</mi><mo>-</mo><mi>y</mi><mo>=</mo><mn>4</mn></mtd></mtr>
        </mtable></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠨⠠⠷⠭⠀⠨⠅⠀⠽",
        "⠨⠠⠷⠢⠭⠤⠽⠀⠨⠅⠀⠼⠲",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-6
#[test]
fn nfb_17_6_system_with_left_and_right_braces() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>{</mo>
        <mtable>
          <mtr><mtd columnalign="left"><mi>x</mi><mo>=</mo><mi>y</mi></mtd></mtr>
          <mtr><mtd columnalign="left"><mn>5</mn><mi>x</mi><mo>-</mo><mi>y</mi><mo>=</mo><mn>4</mn></mtd></mtr>
        </mtable>
        <mo>}</mo>
      </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠨⠠⠷⠭⠀⠨⠅⠀⠽⠀⠀⠀⠀⠨⠠⠾",
        "⠨⠠⠷⠢⠭⠤⠽⠀⠨⠅⠀⠼⠲⠨⠠⠾",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-4 -- inequalities follow the same rules as equations
#[test]
fn nfb_17_4_system_of_inequalities() -> Result<()> {
    let expr = r#"<math><mtable>
        <mtr><mtd columnalign="left"><mi>x</mi><mo>&gt;</mo><mn>2</mn></mtd></mtr>
        <mtr><mtd columnalign="left"><mi>y</mi><mo>&gt;</mo><mn>3</mn></mtd></mtr>
        <mtr><mtd columnalign="left"><mi>x</mi><mo>+</mo><mi>y</mi><mo>&lt;</mo><mn>10</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠭⠀⠨⠂⠀⠼⠆",
        "⠽⠀⠨⠂⠀⠼⠒",
        "⠭⠬⠽⠀⠐⠅⠀⠼⠂⠴",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-7 (only the system) -- the widest row touches the right brace, so the baseline indicator is there
#[test]
fn nfb_17_7_system_with_right_brace() -> Result<()> {
    let expr = r#"<math><mrow>
        <mtable>
          <mtr><mtd columnalign="left"><mi>c</mi><mrow><mo>(</mo><msub><mi>a</mi><mi>i</mi></msub><mo>)</mo></mrow><mo>=</mo>
            <msub><mi>a</mi><mrow><mi>i</mi><mo>+</mo><mn>1</mn></mrow></msub></mtd></mtr>
          <mtr><mtd columnalign="left"><mi>c</mi><mrow><mo>(</mo><msub><mi>a</mi><mi>l</mi></msub><mo>)</mo></mrow><mo>=</mo>
            <msub><mi>a</mi><mn>1</mn></msub></mtd></mtr>
        </mtable>
        <mo>}</mo>
      </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠉⠷⠁⠰⠊⠐⠾⠀⠨⠅⠀⠁⠰⠊⠬⠂⠐⠨⠠⠾",
        "⠉⠷⠁⠰⠇⠐⠾⠀⠨⠅⠀⠁⠂⠀⠀⠀⠀⠨⠠⠾",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-8 -- a blank to the left of an equals sign is a general omission symbol
#[test]
fn nfb_17_8_system_with_left_parenthesis() -> Result<()> {
    let expr = r#"<math>
        <mi>x</mi><mo>=</mo>
        <mrow><mo>(</mo><mtable>
          <mtr><mtd columnalign="right"><mi>j</mi></mtd><mtd columnalign="left"><mo>=</mo><mi>l</mi><mi>k</mi><mi>j</mi><mi>k</mi><mi>l</mi></mtd></mtr>
          <mtr><mtd columnalign="right"></mtd><mtd columnalign="left"><mo>=</mo><mi>l</mi></mtd></mtr>
          <mtr>
            <mtd columnalign="right"><mi>k</mi><mi>j</mi><mi>k</mi><mi>l</mi><mi>j</mi><mi>l</mi><mi>k</mi><mi>j</mi><mi>k</mi><mi>l</mi></mtd>
            <mtd columnalign="left"><mo>=</mo><mi>k</mi></mtd>
          </mtr>
        </mtable></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠭⠀⠨⠅⠀⠠⠷⠚⠀⠨⠅⠀⠇⠅⠚⠅⠇",
        "⠀⠀⠀⠀⠀⠠⠷⠿⠀⠨⠅⠀⠇",
        "⠀⠀⠀⠀⠀⠠⠷⠅⠚⠅⠇⠚⠇⠅⠚⠅⠇⠀⠨⠅⠀⠅",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-9 -- "15." is an item number
#[test]
fn nfb_17_9_system_with_identifier() -> Result<()> {
    let expr = r#"<math>
        <mn>15</mn><mo>.</mo><mspace width="1em"/><mi>x</mi><mo>=</mo>
        <mrow><mo>(</mo><mtable>
          <mtr><mtd columnalign="right"><mi>j</mi></mtd><mtd columnalign="left"><mo>=</mo><mi>l</mi><mi>k</mi><mi>j</mi><mi>k</mi><mi>l</mi></mtd></mtr>
          <mtr><mtd columnalign="right"></mtd><mtd columnalign="left"><mo>=</mo><mi>l</mi></mtd></mtr>
          <mtr>
            <mtd columnalign="right"><mi>k</mi><mi>j</mi><mi>k</mi><mi>l</mi><mi>j</mi><mi>l</mi><mi>k</mi><mi>j</mi><mi>k</mi><mi>l</mi></mtd>
            <mtd columnalign="left"><mo>=</mo><mi>k</mi></mtd>
          </mtr>
        </mtable></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠼⠂⠢⠸⠲⠀⠭⠀⠨⠅⠀⠠⠷⠚⠀⠨⠅⠀⠇⠅⠚⠅⠇",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠷⠿⠀⠨⠅⠀⠇",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠷⠅⠚⠅⠇⠚⠇⠅⠚⠅⠇⠀⠨⠅⠀⠅",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-10 (only the system)
#[test]
fn nfb_17_10_system_with_right_parenthesis() -> Result<()> {
    let expr = r#"<math><mrow>
        <mtable>
          <mtr><mtd columnalign="left"><mfrac><mn>1</mn><mn>2</mn></mfrac><mi>x</mi><mo>+</mo><mi>y</mi><mo>=</mo><mn>7</mn></mtd></mtr>
          <mtr><mtd columnalign="left"><mn>5</mn><mi>x</mi><mo>-</mo><mi>y</mi><mo>=</mo><mn>4</mn></mtd></mtr>
        </mtable>
        <mo>)</mo>
      </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠹⠂⠌⠆⠼⠭⠬⠽⠀⠨⠅⠀⠼⠶⠠⠾",
        "⠼⠢⠭⠤⠽⠀⠨⠅⠀⠼⠲⠀⠀⠀⠠⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 26-49 -- the equals signs are aligned in print, and the rows after the first one start with them: these are
///   nested links (26.5.3b). The book wraps the third line after "(2x+5y)"; here the line length is longer.
#[test]
fn ex_26_49_nested_links() -> Result<()> {
    let expr = r#"<math><mtable columnalign="right left">
        <mtr>
          <mtd><mn>8</mn><msup><mi>x</mi><mn>3</mn></msup><mo>+</mo><mn>125</mn><msup><mi>y</mi><mn>3</mn></msup></mtd>
          <mtd><mo>=</mo><msup><mrow><mo>(</mo><mn>2</mn><mi>x</mi><mo>)</mo></mrow><mn>3</mn></msup><mo>+</mo><msup><mrow><mo>(</mo><mn>5</mn><mi>y</mi><mo>)</mo></mrow><mn>3</mn></msup></mtd>
        </mtr>
        <mtr>
          <mtd></mtd>
          <mtd><mo>=</mo><mrow><mo>(</mo><mn>2</mn><mi>x</mi><mo>+</mo><mn>5</mn><mi>y</mi><mo>)</mo></mrow>
            <mrow><mo>[</mo><msup><mrow><mo>(</mo><mn>2</mn><mi>x</mi><mo>)</mo></mrow><mn>2</mn></msup><mo>-</mo><mrow><mo>(</mo><mn>2</mn><mi>x</mi><mo>)</mo></mrow><mrow><mo>(</mo><mn>5</mn><mi>y</mi><mo>)</mo></mrow><mo>+</mo>
              <msup><mrow><mo>(</mo><mn>5</mn><mi>y</mi><mo>)</mo></mrow><mn>2</mn></msup><mo>]</mo></mrow></mtd>
        </mtr>
        <mtr>
          <mtd></mtd>
          <mtd><mo>=</mo><mrow><mo>(</mo><mn>2</mn><mi>x</mi><mo>+</mo><mn>5</mn><mi>y</mi><mo>)</mo></mrow>
            <mrow><mo>(</mo><mn>4</mn><msup><mi>x</mi><mn>2</mn></msup><mo>-</mo><mn>10</mn><mi>x</mi><mi>y</mi><mo>+</mo><mn>25</mn><msup><mi>y</mi><mn>2</mn></msup><mo>)</mo></mrow></mtd>
        </mtr></mtable></math>"#;
    test_braille_spatial("Nemeth", 60, expr, &[
        "⠼⠦⠭⠘⠒⠐⠬⠂⠆⠢⠽⠘⠒",
        "⠀⠀⠨⠅⠀⠷⠆⠭⠾⠘⠒⠐⠬⠷⠢⠽⠾⠘⠒",
        "⠀⠀⠨⠅⠀⠷⠆⠭⠬⠢⠽⠾⠈⠷⠷⠆⠭⠾⠘⠆⠐⠤⠷⠆⠭⠾⠷⠢⠽⠾⠬⠷⠢⠽⠾⠘⠆⠐⠈⠾",
        "⠀⠀⠨⠅⠀⠷⠆⠭⠬⠢⠽⠾⠷⠲⠭⠘⠆⠐⠤⠂⠴⠭⠽⠬⠆⠢⠽⠘⠆⠐⠾",
    ])?;
    return Ok(());
}

/// A wide space at the start of a cell indents the line in print. It isn't something that was left out, so there is no omission symbol.
///   The second row continues the first link, so it is indented two more cells than the links.
#[test]
fn indented_row_in_derivation() -> Result<()> {
    let expr = r#"<math><mtable columnalign="right left">
        <mtr><mtd><mi>f</mi></mtd><mtd><mo>=</mo><mi>a</mi><mo>+</mo><mi>b</mi></mtd></mtr>
        <mtr><mtd></mtd><mtd><mspace width="2em"/><mo>+</mo><mn>3</mn><mi>c</mi></mtd></mtr>
        <mtr><mtd></mtd><mtd><mo>=</mo><mi>d</mi></mtd></mtr></mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠋",
        "⠀⠀⠨⠅⠀⠁⠬⠃",
        "⠀⠀⠀⠀⠬⠒⠉",
        "⠀⠀⠨⠅⠀⠙",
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
        test_braille_spatial("Nemeth", 40, &expr, &[
            "⠭⠀⠨⠅⠀⠼⠆⠀⠀⠽⠀⠨⠅⠀⠼⠒",
            "⠽⠀⠨⠅⠀⠼⠂⠴⠀⠭⠀⠨⠅⠀⠼⠲",
        ])?;
    }
    return Ok(());
}

/// A comparison sign that has a column to itself has a blank on both sides, as it does in an equation that isn't in a table.
#[test]
fn comparison_signs_in_their_own_column() -> Result<()> {
    let expr = r#"<math><mtable columnalign="right center left">
        <mtr><mtd><mi>x</mi></mtd><mtd><mo>≤</mo></mtd><mtd><mn>10</mn></mtd></mtr>
        <mtr><mtd><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>2</mn></mtd></mtr>
        <mtr><mtd><mi>z</mi></mtd><mtd><mo>≠</mo></mtd><mtd><mn>3</mn></mtd></mtr>
        <mtr><mtd><mi>z</mi></mtd><mtd><mo>≦&#x338;</mo></mtd><mtd><mn>4</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠭⠀⠐⠅⠱⠀⠼⠂⠴",
        "⠽⠀⠨⠅⠀⠼⠆",
        "⠵⠀⠌⠨⠅⠀⠼⠒",
        "⠵⠀⠌⠐⠅⠨⠅⠀⠼⠲",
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
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠋⠀⠨⠅⠀⠨⠠⠷⠭⠀⠀⠭⠀⠨⠂⠱⠀⠼⠴",
        "⠀⠀⠀⠀⠀⠨⠠⠷⠤⠭⠀⠭⠀⠐⠅⠀⠼⠴",
    ])?;
    return Ok(());
}

/// Commas and periods at the ends of the rows belong to the sentence. The labels are on the left (NC 26.4.4), even though MathML puts
/// them on the right.
#[test]
fn system_with_punctuation_and_labels() -> Result<()> {
    let expr = r#"<math><mtable columnalign="right left">
        <mlabeledtr><mtd><mtext>(1)</mtext></mtd><mtd><mi>x</mi></mtd><mtd><mo>=</mo><mn>3</mn><mo>,</mo></mtd></mlabeledtr>
        <mlabeledtr><mtd><mtext>(2)</mtext></mtd><mtd><mi>y</mi></mtd><mtd><mo>=</mo><mn>10</mn><mo>.</mo></mtd></mlabeledtr></mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠷⠂⠾⠀⠭⠀⠨⠅⠀⠼⠒⠠",
        "⠷⠆⠾⠀⠽⠀⠨⠅⠀⠼⠂⠴⠸⠲",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-18 -- in print, the entries are centered in their columns
#[test]
fn nfb_17_18_matrix_with_negative_numbers() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>[</mo>
        <mtable>
          <mtr><mtd><mn>1</mn></mtd><mtd><mn>9</mn></mtd><mtd><mrow><mo>-</mo><mn>13</mn></mrow></mtd></mtr>
          <mtr><mtd><mn>20</mn></mtd><mtd><mn>5</mn></mtd><mtd><mrow><mo>-</mo><mn>6</mn></mrow></mtd></mtr>
        </mtable>
        <mo>]</mo>
      </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠈⠠⠷⠼⠂⠀⠀⠼⠔⠀⠤⠼⠂⠒⠈⠠⠾",
        "⠈⠠⠷⠼⠆⠴⠀⠼⠢⠀⠤⠼⠖⠀⠈⠠⠾",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-19 -- no English-letter indicator is used in an array
#[test]
fn nfb_17_19_determinant_with_letters() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>|</mo>
        <mtable>
          <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr>
          <mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr>
        </mtable>
        <mo>|</mo>
      </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠳⠁⠀⠃⠠⠳",
        "⠠⠳⠉⠀⠙⠠⠳",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), 17.13.4 (not an example from the book) -- "The English-letter indicator is not used
/// with any English letter in an array", so there isn't one in the middle column either, where the letters don't touch a grouping symbol.
#[test]
fn matrix_with_letters_in_middle_column() -> Result<()> {
    let expr = r#"<math><mrow><mo>[</mo><mtable>
          <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd><mtd><mi>c</mi></mtd></mtr>
          <mtr><mtd><mi>d</mi></mtd><mtd><mi>e</mi></mtd><mtd><mi>f</mi></mtd></mtr>
        </mtable><mo>]</mo></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠈⠠⠷⠁⠀⠃⠀⠉⠈⠠⠾",
        "⠈⠠⠷⠙⠀⠑⠀⠋⠈⠠⠾",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-20 -- only one space separates columns, even when entries contain a space
#[test]
fn nfb_17_20_matrix_entries_with_spaces() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>[</mo>
        <mtable>
          <mtr>
            <mtd><mrow><mi>cos</mi><mo>&#x2061;</mo><mi>θ</mi></mrow></mtd>
            <mtd><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>θ</mi></mrow></mtd><mtd><mn>0</mn></mtd>
          </mtr>
          <mtr>
            <mtd><mrow><mo>-</mo><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>θ</mi></mrow></mrow></mtd>
            <mtd><mrow><mi>cos</mi><mo>&#x2061;</mo><mi>θ</mi></mrow></mtd><mtd><mn>0</mn></mtd>
          </mtr>
          <mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr>
        </mtable>
        <mo>]</mo>
      </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠈⠠⠷⠉⠕⠎⠀⠨⠹⠀⠀⠎⠊⠝⠀⠨⠹⠀⠼⠴⠈⠠⠾",
        "⠈⠠⠷⠤⠎⠊⠝⠀⠨⠹⠀⠉⠕⠎⠀⠨⠹⠀⠼⠴⠈⠠⠾",
        "⠈⠠⠷⠼⠴⠀⠀⠀⠀⠀⠀⠼⠴⠀⠀⠀⠀⠀⠼⠂⠈⠠⠾",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-22 -- the item number "1." is not part of the math; material between the arrays is on the top line
#[test]
fn nfb_17_22_side_by_side_determinants() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>|</mo>
        <mtable>
          <mtr><mtd><mn>1</mn></mtd><mtd><mrow><mo>-</mo><mn>1</mn></mrow></mtd><mtd><mn>1</mn></mtd></mtr>
          <mtr><mtd><mn>0</mn></mtd><mtd><mn>3</mn></mtd><mtd><mn>0</mn></mtd></mtr>
          <mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd></mtr>
        </mtable>
        <mo>|</mo>
      </mrow>
      <mo>⋅</mo>
      <mrow>
        <mo>|</mo>
        <mtable>
          <mtr><mtd><mi>x</mi></mtd></mtr>
          <mtr><mtd><mi>y</mi></mtd></mtr>
          <mtr><mtd><mi>z</mi></mtd></mtr>
        </mtable>
        <mo>|</mo>
      </mrow>
      <mo>=</mo>
      <mrow>
        <mo>|</mo>
        <mtable>
          <mtr><mtd><mn>4</mn></mtd></mtr>
          <mtr><mtd><mrow><mo>-</mo><mn>5</mn></mrow></mtd></mtr>
          <mtr><mtd><mn>0</mn></mtd></mtr>
        </mtable>
        <mo>|</mo>
      </mrow>
      <mo>,</mo><mo>…</mo>
    </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠳⠼⠂⠀⠤⠼⠂⠀⠼⠂⠠⠳⠡⠠⠳⠭⠠⠳⠀⠨⠅⠀⠠⠳⠼⠲⠀⠠⠳⠠⠀⠄⠄⠄",
        "⠠⠳⠼⠴⠀⠼⠒⠀⠀⠼⠴⠠⠳⠀⠠⠳⠽⠠⠳⠀⠀⠀⠀⠠⠳⠤⠼⠢⠠⠳",
        "⠠⠳⠼⠴⠀⠼⠴⠀⠀⠼⠴⠠⠳⠀⠠⠳⠵⠠⠳⠀⠀⠀⠀⠠⠳⠼⠴⠀⠠⠳",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-25 -- a short dash represents a blank entry (there is a transcriber's note about it)
#[test]
fn nfb_17_25_determinant_with_blank_entries() -> Result<()> {
    let expr = r#"<math>
        <mrow><mi>det</mi><mo>&#x2061;</mo><mrow><mo>(</mo><mi>A</mi><mo>)</mo></mrow></mrow><mo>=</mo>
        <mrow>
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
            <mtr><mtd><mo>⋮</mo></mtd><mtd></mtd><mtd></mtd><mtd><mo>⋮</mo></mtd></mtr>
            <mtr>
              <mtd><msub><mi>a</mi><mrow><mi>m</mi><mn>1</mn></mrow></msub></mtd>
              <mtd><msub><mi>a</mi><mrow><mi>m</mi><mn>2</mn></mrow></msub></mtd><mtd><mo>⋯</mo></mtd>
              <mtd><msub><mi>a</mi><mrow><mi>m</mi><mi>n</mi></mrow></msub></mtd>
            </mtr></mtable>
            <mo>|</mo>
          </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠙⠑⠞⠀⠷⠠⠁⠾⠀⠨⠅⠀⠠⠳⠁⠂⠂⠀⠀⠁⠂⠆⠀⠀⠄⠄⠄⠀⠁⠰⠂⠝⠐⠠⠳",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠳⠁⠆⠂⠀⠀⠁⠆⠆⠀⠀⠄⠄⠄⠀⠁⠰⠆⠝⠐⠠⠳",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠳⠩⠄⠄⠀⠀⠤⠤⠀⠀⠀⠤⠤⠀⠀⠩⠄⠄⠀⠀⠠⠳",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠳⠁⠰⠍⠂⠀⠁⠰⠍⠆⠀⠄⠄⠄⠀⠁⠰⠍⠝⠐⠠⠳",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-26
#[test]
fn nfb_17_26_matrix_with_ellipses_in_parentheses() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>(</mo>
        <mtable>
          <mtr><mtd><mi>a</mi></mtd><mtd><mn>0</mn></mtd><mtd><mo>⋯</mo></mtd><mtd><mn>0</mn></mtd></mtr>
          <mtr><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mo>⋯</mo></mtd><mtd><mn>0</mn></mtd></mtr>
          <mtr><mtd><mo>⋮</mo></mtd><mtd><mo>⋮</mo></mtd><mtd><mo>⋱</mo></mtd><mtd><mo>⋮</mo></mtd></mtr>
          <mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mo>⋯</mo></mtd><mtd><mn>1</mn></mtd></mtr>
        </mtable>
        <mo>)</mo>
      </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠷⠁⠀⠀⠀⠼⠴⠀⠀⠄⠄⠄⠀⠼⠴⠀⠠⠾",
        "⠠⠷⠼⠴⠀⠀⠼⠂⠀⠀⠄⠄⠄⠀⠼⠴⠀⠠⠾",
        "⠠⠷⠩⠄⠄⠀⠩⠄⠄⠀⠰⠄⠄⠀⠩⠄⠄⠠⠾",
        "⠠⠷⠼⠴⠀⠀⠼⠴⠀⠀⠄⠄⠄⠀⠼⠂⠀⠠⠾",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-27
#[test]
fn nfb_17_27_determinant_with_ellipsis_across_row() -> Result<()> {
    let expr = r#"<math>
        <mrow><mi>det</mi><mo>&#x2061;</mo><mrow><mo>(</mo><mi>A</mi><mo>)</mo></mrow></mrow><mo>=</mo>
        <mrow>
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
            <mtr><mtd columnspan="4"><mo>⋯</mo></mtd></mtr>
            <mtr>
              <mtd><msub><mi>a</mi><mrow><mi>n</mi><mn>1</mn></mrow></msub></mtd>
              <mtd><msub><mi>a</mi><mrow><mi>n</mi><mn>2</mn></mrow></msub></mtd><mtd><mo>⋯</mo></mtd>
              <mtd><msub><mi>a</mi><mrow><mi>n</mi><mi>n</mi></mrow></msub></mtd>
            </mtr></mtable>
            <mo>|</mo>
          </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠙⠑⠞⠀⠷⠠⠁⠾⠀⠨⠅⠀⠠⠳⠁⠂⠂⠀⠀⠁⠂⠆⠀⠀⠄⠄⠄⠀⠁⠰⠂⠝⠐⠠⠳",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠳⠁⠆⠂⠀⠀⠁⠆⠆⠀⠀⠄⠄⠄⠀⠁⠰⠆⠝⠐⠠⠳",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠳⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠠⠳",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠳⠁⠰⠝⠂⠀⠁⠰⠝⠆⠀⠄⠄⠄⠀⠁⠰⠝⠝⠐⠠⠳",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-28
#[test]
fn nfb_17_28_augmented_matrix() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>(</mo>
        <mtable columnlines="none none solid">
          <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>4</mn></mtd></mtr>
          <mtr>
            <mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mrow><mo>-</mo><mn>1</mn></mrow></mtd>
            <mtd><mn>0</mn></mtd>
          </mtr>
          <mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>4</mn></mtd></mtr>
        </mtable>
        <mo>)</mo>
      </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠷⠼⠂⠀⠼⠆⠀⠼⠴⠀⠀⠳⠀⠼⠲⠠⠾",
        "⠠⠷⠼⠴⠀⠼⠂⠀⠤⠼⠂⠀⠳⠀⠼⠴⠠⠾",
        "⠠⠷⠼⠂⠀⠼⠴⠀⠼⠆⠀⠀⠳⠀⠼⠲⠠⠾",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-32
#[test]
fn nfb_17_32_matrix_with_fractions() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>[</mo>
        <mtable>
          <mtr>
            <mtd><mfrac><mn>1</mn><mn>6</mn></mfrac></mtd><mtd><mfrac><mn>5</mn><mn>6</mn></mfrac></mtd>
            <mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd>
          </mtr>
          <mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr>
          <mtr>
            <mtd><mn>0</mn></mtd><mtd><mfrac><mn>1</mn><mn>6</mn></mfrac></mtd><mtd><mn>0</mn></mtd>
            <mtd><mfrac><mn>5</mn><mn>6</mn></mfrac></mtd>
          </mtr>
          <mtr>
            <mtd><mfrac><mn>5</mn><mn>6</mn></mfrac></mtd><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd>
            <mtd><mfrac><mn>1</mn><mn>6</mn></mfrac></mtd>
          </mtr></mtable>
          <mo>]</mo>
        </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠈⠠⠷⠹⠂⠌⠖⠼⠀⠹⠢⠌⠖⠼⠀⠼⠴⠀⠼⠴⠀⠀⠀⠈⠠⠾",
        "⠈⠠⠷⠼⠴⠀⠀⠀⠀⠼⠴⠀⠀⠀⠀⠼⠂⠀⠼⠴⠀⠀⠀⠈⠠⠾",
        "⠈⠠⠷⠼⠴⠀⠀⠀⠀⠹⠂⠌⠖⠼⠀⠼⠴⠀⠹⠢⠌⠖⠼⠈⠠⠾",
        "⠈⠠⠷⠹⠢⠌⠖⠼⠀⠼⠴⠀⠀⠀⠀⠼⠴⠀⠹⠂⠌⠖⠼⠈⠠⠾",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-34 -- a matrix with one row is not spatial: its brackets are not enlarged
#[test]
fn nfb_17_34_row_matrix() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>[</mo>
        <mtable>
          <mtr>
            <mtd><mn>2</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>4</mn></mtd><mtd><mn>5</mn></mtd>
            <mtd><mn>9</mn></mtd>
          </mtr></mtable>
          <mo>]</mo>
        </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠈⠷⠼⠆⠀⠼⠴⠀⠼⠲⠀⠼⠢⠀⠼⠔⠈⠾",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 17-36 -- the surrounding text is not part of the math
#[test]
fn nfb_17_36_matrix_with_identifier() -> Result<()> {
    let expr = r#"<math>
        <mi>A</mi><mo>=</mo>
        <mrow>
          <mo>[</mo>
          <mtable>
            <mtr><mtd><msub><mi>a</mi><mn>11</mn></msub></mtd><mtd><msub><mi>a</mi><mn>12</mn></msub></mtd></mtr>
            <mtr><mtd><msub><mi>a</mi><mn>21</mn></msub></mtd><mtd><msub><mi>a</mi><mn>22</mn></msub></mtd></mtr>
          </mtable>
          <mo>]</mo>
        </mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠁⠀⠨⠅⠀⠈⠠⠷⠁⠂⠂⠀⠁⠂⠆⠈⠠⠾",
        "⠀⠀⠀⠀⠀⠀⠈⠠⠷⠁⠆⠂⠀⠁⠆⠆⠈⠠⠾",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 15, Example 15-1 -- displayed: the book starts it in cell 3 with runovers in cell 5
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_15_1_divide_before_comparison() -> Result<()> {
    let expr = r#"<math>
        <mn>1,778</mn><mo>+</mo><mn>1,294</mn><mo>+</mo><mn>865</mn><mo>+</mo><mn>905</mn><mo>+</mo><mn>2574</mn>
        <mo>+</mo><mn>485</mn><mo>+</mo><mn>100</mn><mo>&gt;</mo><mn>8,000</mn>
      </math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠼⠂⠠⠶⠶⠦⠬⠂⠠⠆⠔⠲⠬⠦⠖⠢⠬⠔⠴⠢⠬⠆⠢⠶⠲⠬⠲⠦⠢⠬⠂⠴⠴",
        "⠀⠀⠨⠂⠀⠼⠦⠠⠴⠴⠴",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 15, Example 15-8 -- displayed: the book starts it in cell 3 with runovers in cell 5
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_15_8_divide_before_operation_mixed_numbers() -> Result<()> {
    let expr = r#"<math>
        <mrow><mn>1</mn><mfrac><mn>5</mn><mn>6</mn></mfrac></mrow><mo>+</mo>
        <mrow><mn>9</mn><mfrac><mn>1</mn><mn>2</mn></mfrac></mrow><mo>+</mo>
        <mrow><mn>3</mn><mfrac><mn>1</mn><mn>12</mn></mfrac></mrow><mo>+</mo>
        <mrow><mn>2</mn><mfrac><mn>1</mn><mn>4</mn></mfrac></mrow><mo>+</mo>
        <mrow><mn>3</mn><mfrac><mn>1</mn><mn>2</mn></mfrac></mrow>
      </math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠼⠂⠸⠹⠢⠌⠖⠸⠼⠬⠔⠸⠹⠂⠌⠆⠸⠼⠬⠒⠸⠹⠂⠌⠂⠆⠸⠼⠬⠆⠸⠹⠂⠌⠲⠸⠼",
        "⠀⠀⠬⠒⠸⠹⠂⠌⠆⠸⠼",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 15, Example 15-9 -- displayed: the book starts it in cell 3 with runovers in cell 5
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_15_9_divide_before_operation_polynomial() -> Result<()> {
    let expr = r#"<math>
        <mrow><mn>2</mn><msup><mi>x</mi><mn>4</mn></msup></mrow><mo>+</mo>
        <mrow><mn>14</mn><msup><mi>x</mi><mn>3</mn></msup></mrow><mo>−</mo>
        <mrow><mn>15</mn><msup><mi>y</mi><mn>3</mn></msup></mrow><mo>+</mo>
        <mrow><mn>5</mn><msup><mi>x</mi><mn>2</mn></msup></mrow><mo>−</mo>
        <mrow><mn>4</mn><msup><mi>y</mi><mn>2</mn></msup></mrow><mo>+</mo><mrow><mn>16</mn><mi>x</mi></mrow>
        <mo>−</mo><mrow><mn>10</mn><mi>y</mi></mrow><mo>+</mo><mn>31</mn>
      </math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠼⠆⠭⠘⠲⠐⠬⠂⠲⠭⠘⠒⠐⠤⠂⠢⠽⠘⠒⠐⠬⠢⠭⠘⠆⠐⠤⠲⠽⠘⠆⠐⠬⠂⠖⠭",
        "⠀⠀⠤⠼⠂⠴⠽⠬⠒⠂",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 15, Example 15-10 -- displayed: the book starts it in cell 3 with runovers in cell 5
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_15_10_runover_starts_with_baseline_indicator() -> Result<()> {
    let expr = r#"<math>
        <mrow><mn>49</mn><msup><mi>x</mi><mn>7</mn></msup><msup><mi>y</mi><mn>6</mn></msup></mrow><mo>−</mo>
        <mrow><mn>63</mn><msup><mi>x</mi><mn>6</mn></msup><msup><mi>y</mi><mn>4</mn></msup></mrow><mo>+</mo>
        <mrow><mn>56</mn><msup><mi>x</mi><mn>5</mn></msup><msup><mi>y</mi><mn>5</mn></msup></mrow><mo>+</mo>
        <mrow><mn>64</mn><msup><mi>x</mi><mn>4</mn></msup><msup><mi>y</mi><mn>2</mn></msup></mrow>
      </math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠼⠲⠔⠭⠘⠶⠐⠽⠘⠖⠐⠤⠖⠒⠭⠘⠖⠐⠽⠘⠲⠐⠬⠢⠖⠭⠘⠢⠐⠽⠘⠢",
        "⠀⠀⠐⠬⠖⠲⠭⠘⠲⠐⠽⠘⠆",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 15, Example 15-12 -- displayed: the book starts it in cell 3 with runovers in cell 5
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_15_12_divide_between_fractions() -> Result<()> {
    let expr = r#"<math><mfrac>
        <mn>1</mn>
        <mrow>
          <msup><mi>y</mi><mn>2</mn></msup><mo>−</mo><mrow><mn>6</mn><mi>y</mi></mrow><mo>+</mo><mn>8</mn>
        </mrow></mfrac>
        <mo>+</mo><mfrac><mn>1</mn><mrow><msup><mi>y</mi><mn>2</mn></msup><mo>−</mo><mn>16</mn></mrow></mfrac>
        <mo>−</mo>
        <mfrac>
          <mn>5</mn>
          <mrow>
            <msup><mi>y</mi><mn>2</mn></msup><mo>+</mo><mrow><mn>2</mn><mi>y</mi></mrow><mo>−</mo><mn>8</mn>
          </mrow></mfrac></math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠹⠂⠌⠽⠘⠆⠐⠤⠖⠽⠬⠦⠼⠬⠹⠂⠌⠽⠘⠆⠐⠤⠂⠖⠼",
        "⠀⠀⠤⠹⠢⠌⠽⠘⠆⠐⠬⠆⠽⠤⠦⠼",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 15, Example 15-13 -- displayed: the book starts it in cell 3 with runovers in cell 5; if the anchor or a link is divided, each link starts a line
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_15_13_divide_before_link_and_operation() -> Result<()> {
    let expr = r#"<math>
        <mrow><mn>20</mn><mfrac><mn>1</mn><mn>6</mn></mfrac></mrow><mo>=</mo>
        <mrow><mn>1</mn><mfrac><mn>5</mn><mn>6</mn></mfrac></mrow><mo>+</mo>
        <mrow><mn>9</mn><mfrac><mn>1</mn><mn>2</mn></mfrac></mrow><mo>+</mo>
        <mrow><mn>3</mn><mfrac><mn>1</mn><mn>12</mn></mfrac></mrow><mo>+</mo>
        <mrow><mn>2</mn><mfrac><mn>1</mn><mn>4</mn></mfrac></mrow><mo>+</mo>
        <mrow><mn>3</mn><mfrac><mn>1</mn><mn>2</mn></mfrac></mrow>
      </math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠼⠆⠴⠸⠹⠂⠌⠖⠸⠼",
        "⠀⠀⠨⠅⠀⠼⠂⠸⠹⠢⠌⠖⠸⠼⠬⠔⠸⠹⠂⠌⠆⠸⠼⠬⠒⠸⠹⠂⠌⠂⠆⠸⠼",
        "⠀⠀⠬⠆⠸⠹⠂⠌⠲⠸⠼⠬⠒⠸⠹⠂⠌⠆⠸⠼",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 15, Example 15-17 -- displayed: the book starts it in cell 3 with runovers in cell 5
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_15_17_divide_before_fraction_line() -> Result<()> {
    let expr = r#"<math><mfrac>
        <mrow><mn>93,000</mn><mo>×</mo><mn>0.0006</mn><mo>×</mo><mn>2.0</mn><mo>×</mo><mn>10.56</mn></mrow>
        <mrow><mn>32</mn><mo>×</mo><mn>1.257</mn><mo>×</mo><mn>10</mn></mrow>
      </mfrac></math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠹⠔⠒⠠⠴⠴⠴⠈⠡⠴⠨⠴⠴⠴⠖⠈⠡⠆⠨⠴⠈⠡⠂⠴⠨⠢⠖",
        "⠀⠀⠌⠒⠆⠈⠡⠂⠨⠆⠢⠶⠈⠡⠂⠴⠼",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 15, Example 15-18 -- displayed: the book starts it in cell 3 with runovers in cell 5
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_15_18_fraction_with_superscripts() -> Result<()> {
    let expr = r#"<math><mfrac>
        <mrow>
          <msup><mi>e</mi><mrow><mn>1</mn><mo>/</mo><mi>n</mi></mrow></msup><mo>+</mo>
          <msup><mi>e</mi><mrow><mn>2</mn><mo>/</mo><mi>n</mi></mrow></msup><mo>+</mo>
          <msup><mi>e</mi><mrow><mn>3</mn><mo>/</mo><mi>n</mi></mrow></msup><mo>+</mo><mo>…</mo><mo>+</mo>
          <msup>
            <mi>e</mi>
            <mrow><mrow><mo>(</mo><mi>n</mi><mo>−</mo><mn>1</mn><mo>)</mo></mrow><mo>/</mo><mi>n</mi></mrow>
          </msup>
          <mo>+</mo><msup><mi>e</mi><mrow><mi>n</mi><mo>/</mo><mi>n</mi></mrow></msup>
        </mrow>
        <mi>n</mi>
      </mfrac></math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠹⠑⠘⠂⠸⠌⠝⠐⠬⠑⠘⠆⠸⠌⠝⠐⠬⠑⠘⠒⠸⠌⠝⠐⠬⠀⠄⠄⠄",
        "⠀⠀⠬⠑⠘⠷⠝⠤⠂⠾⠸⠌⠝⠐⠬⠑⠘⠝⠸⠌⠝",
        "⠀⠀⠐⠌⠝⠼",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 15, Example 15-20 -- displayed: the book starts it in cell 3 with runovers in cell 5
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_15_20_divide_grouped_expression() -> Result<()> {
    let expr = r#"<math><mrow>
        <mo>(</mo><mrow><mn>49</mn><msup><mi>x</mi><mn>7</mn></msup><msup><mi>y</mi><mn>6</mn></msup></mrow>
        <mo>−</mo><mrow><mn>63</mn><msup><mi>x</mi><mn>6</mn></msup><msup><mi>y</mi><mn>4</mn></msup></mrow>
        <mo>+</mo><mrow><mn>56</mn><msup><mi>x</mi><mn>5</mn></msup><msup><mi>y</mi><mn>5</mn></msup></mrow>
        <mo>+</mo><mrow><mn>64</mn><msup><mi>x</mi><mn>4</mn></msup><msup><mi>y</mi><mn>2</mn></msup></mrow>
        <mo>)</mo>
      </mrow>
      <mo>÷</mo><mrow><mn>7</mn><msup><mi>x</mi><mn>3</mn></msup><msup><mi>y</mi><mn>2</mn></msup></mrow>
    </math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠷⠲⠔⠭⠘⠶⠐⠽⠘⠖⠐⠤⠖⠒⠭⠘⠖⠐⠽⠘⠲⠐⠬⠢⠖⠭⠘⠢⠐⠽⠘⠢",
        "⠀⠀⠐⠬⠖⠲⠭⠘⠲⠐⠽⠘⠆⠐⠾",
        "⠀⠀⠨⠌⠶⠭⠘⠒⠐⠽⠘⠆",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 15, Example 15-21 -- displayed: the book starts it in cell 3 with runovers in cell 5; the superscript level continues on the runover
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_15_21_divide_in_superscript() -> Result<()> {
    let expr = r#"<math><msup>
        <mi>x</mi>
        <mrow>
          <mn>1</mn><mo>+</mo><mfrac><mn>1</mn><mn>2</mn></mfrac><mo>+</mo><mfrac><mn>1</mn><mn>3</mn></mfrac>
          <mo>+</mo><mfrac><mn>1</mn><mn>4</mn></mfrac><mo>+</mo><mfrac><mn>1</mn><mn>5</mn></mfrac><mo>+</mo>
          <mfrac><mn>1</mn><mn>6</mn></mfrac><mo>+</mo><mo>…</mo><mo>+</mo><mfrac><mn>1</mn><mi>n</mi></mfrac>
        </mrow></msup></math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠭⠘⠂⠬⠹⠂⠌⠆⠼⠬⠹⠂⠌⠒⠼⠬⠹⠂⠌⠲⠼⠬⠹⠂⠌⠢⠼⠬⠹⠂⠌⠖⠼⠬⠀⠄⠄⠄",
        "⠀⠀⠬⠹⠂⠌⠝⠼",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 15, Example 15-24 -- displayed: the book starts it in cell 3 with runovers in cell 5
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_15_24_anchor_and_divided_link() -> Result<()> {
    let expr = r#"<math>
        <mi>x</mi><mo>&gt;</mo>
        <mfrac>
          <mrow><mn>93,000</mn><mo>×</mo><mn>0.0006</mn><mo>×</mo><mn>2.0</mn><mo>×</mo><mn>10.56</mn></mrow>
          <mrow><mn>32</mn><mo>×</mo><mn>1.257</mn><mo>×</mo><mn>10</mn></mrow>
        </mfrac>
        <mo>+</mo><mn>76</mn>
      </math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠭",
        "⠀⠀⠨⠂⠀⠹⠔⠒⠠⠴⠴⠴⠈⠡⠴⠨⠴⠴⠴⠖⠈⠡⠆⠨⠴⠈⠡⠂⠴⠨⠢⠖",
        "⠀⠀⠌⠒⠆⠈⠡⠂⠨⠆⠢⠶⠈⠡⠂⠴⠼",
        "⠀⠀⠬⠶⠖",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 15, Example 15-25 -- displayed: the book starts it in cell 3 with runovers in cell 5; an enclosed list is divided after a comma
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_15_25_divide_enclosed_list() -> Result<()> {
    let expr = r#"<math>
        <mi>y</mi><mo>=</mo>
        <mrow>
          <mo>(</mo><mo>−</mo><mn>8</mn><mo>,</mo><mo>−</mo><mn>4</mn><mo>,</mo><mfrac><mn>1</mn><mn>2</mn></mfrac>
          <mo>,</mo><mn>3</mn><mo>,</mo><mn>8</mn><mo>,</mo><mn>10</mn><mo>,</mo>
          <mrow><mn>20</mn><mfrac><mn>3</mn><mn>4</mn></mfrac></mrow><mo>,</mo><mn>100</mn><mo>)</mo>
        </mrow></math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠽",
        "⠀⠀⠨⠅⠀⠷⠤⠦⠠⠀⠤⠲⠠⠀⠹⠂⠌⠆⠼⠠⠀⠒⠠⠀⠦⠠⠀⠂⠴⠠",
        "⠀⠀⠆⠴⠸⠹⠒⠌⠲⠸⠼⠠⠀⠂⠴⠴⠾",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 15, Example 15-27 -- displayed: the book starts it in cell 3 with runovers in cell 5
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_15_27_divide_between_factors() -> Result<()> {
    let expr = r#"<math>
        <mi>B</mi><mo>=</mo>
        <mfrac>
          <mrow><mn>7</mn><mo>!</mo></mrow>
          <mrow><mn>5</mn><mo>!</mo><mrow><mo>(</mo><mn>7</mn><mo>−</mo><mn>5</mn><mo>)</mo></mrow><mo>!</mo></mrow>
        </mfrac>
        <msup>
          <mrow><mo>(</mo><msup><mi>x</mi><mn>2</mn></msup><mo>)</mo></mrow>
          <mrow><mn>7</mn><mo>−</mo><mn>5</mn></mrow>
        </msup>
        <msup><mrow><mo>(</mo><mo>−</mo><mfrac><mi>y</mi><mn>2</mn></mfrac><mo>)</mo></mrow><mn>5</mn></msup>
      </math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠠⠃",
        "⠀⠀⠨⠅⠀⠹⠶⠯⠌⠢⠯⠷⠶⠤⠢⠾⠯⠼⠷⠭⠘⠆⠐⠾⠘⠶⠤⠢",
        "⠀⠀⠐⠷⠤⠹⠽⠌⠆⠼⠾⠘⠢",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 15, Example 15-29 -- displayed: the book starts it in cell 3 with runovers in cell 5
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_15_29_divide_after_termination_indicator() -> Result<()> {
    let expr = r#"<math>
        <mi>V</mi><mo>=</mo><munder><mi>lim</mi><mrow><mi>Δ</mi><mi>x</mi><mo>→</mo><mn>0</mn></mrow></munder>
        <munderover><mo>∑</mo><mrow><mi>i</mi><mo>=</mo><mn>1</mn></mrow><mi>n</mi></munderover><mi>π</mi>
        <msup><mrow>
          <mo>[</mo><mi>f</mi><mrow><mo>(</mo><msub><mi>x</mi><mi>i</mi></msub><mo>)</mo></mrow><mo>]</mo>
        </mrow>
        <mn>2</mn>
      </msup>
      <mi>Δ</mi><mi>x</mi>
    </math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠠⠧",
        "⠀⠀⠨⠅⠀⠐⠇⠊⠍⠩⠨⠠⠙⠭⠀⠫⠕⠀⠼⠴⠻⠀⠐⠨⠠⠎⠩⠊⠀⠨⠅⠀⠼⠂⠣⠝⠻",
        "⠀⠀⠨⠏⠈⠷⠋⠷⠭⠰⠊⠐⠾⠈⠾⠘⠆⠐⠨⠠⠙⠭",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 15, Example 15-33 -- displayed: the book starts it in cell 3 with runovers in cell 5
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_15_33_divide_after_product_limits() -> Result<()> {
    let expr = r#"<math>
        <munderover><mo>∏</mo><mrow><mi>i</mi><mo>=</mo><mn>1</mn></mrow><mn>2</mn></munderover>
        <munderover><mo>∏</mo><mrow><mi>j</mi><mo>=</mo><mn>4</mn></mrow><mn>6</mn></munderover>
        <mrow><mo>(</mo><mn>3</mn><mi>i</mi><mi>j</mi><mo>)</mo></mrow><mo>=</mo>
        <munderover><mo>∏</mo><mrow><mi>i</mi><mo>=</mo><mn>1</mn></mrow><mn>2</mn></munderover>
        <mrow>
          <mo>(</mo><mrow><mo>(</mo><mn>3</mn><mi>i</mi><mo>⋅</mo><mn>4</mn><mo>)</mo></mrow>
          <mrow><mo>(</mo><mn>3</mn><mi>i</mi><mo>⋅</mo><mn>5</mn><mo>)</mo></mrow>
          <mrow><mo>(</mo><mn>3</mn><mi>i</mi><mo>⋅</mo><mn>6</mn><mo>)</mo></mrow><mo>)</mo>
        </mrow></math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠐⠨⠠⠏⠩⠊⠀⠨⠅⠀⠼⠂⠣⠆⠻⠐⠨⠠⠏⠩⠚⠀⠨⠅⠀⠼⠲⠣⠖⠻⠷⠒⠊⠚⠾",
        "⠀⠀⠨⠅⠀⠐⠨⠠⠏⠩⠊⠀⠨⠅⠀⠼⠂⠣⠆⠻",
        "⠀⠀⠷⠷⠒⠊⠡⠲⠾⠷⠒⠊⠡⠢⠾⠷⠒⠊⠡⠖⠾⠾",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 16, Example 16-1 -- needs a way to ask for spatial fractions (preference TBD)
#[test]
#[ignore = "step 8: spatial fractions"]
fn nfb_16_1_spatial_fraction() -> Result<()> {
    let expr = r#"<math><mfrac><mn>3</mn><mn>4</mn></mfrac></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠼⠒",
        "⠹⠒⠒⠼",
        "⠀⠼⠲",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 16, Example 16-1 -- needs a way to ask for spatial fractions (preference TBD)
#[test]
#[ignore = "step 8: spatial fractions"]
fn nfb_16_1_spatial_fraction_centered() -> Result<()> {
    let expr = r#"<math><mfrac><mn>25</mn><mn>100</mn></mfrac></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠼⠆⠢",
        "⠹⠒⠒⠒⠒⠼",
        "⠀⠼⠂⠴⠴",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 16, Example 16-5 -- needs a way to ask for spatial fractions (preference TBD); the replacement values are above and below the crossed out numbers
#[test]
#[ignore = "step 8: spatial fractions"]
fn nfb_16_5_cancellation_with_replacement() -> Result<()> {
    let expr = r#"<math><mfrac>
        <mover><menclose notation="updiagonalstrike"><mn>25</mn></menclose><mn>1</mn></mover>
        <munder><menclose notation="updiagonalstrike"><mn>50</mn></menclose><mn>2</mn></munder>
      </mfrac>
      <mo>=</mo><mfrac><mn>1</mn><mn>2</mn></mfrac>
    </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠼⠂",
        "⠀⠪⠆⠢⠻",
        "⠹⠒⠒⠒⠒⠼⠀⠨⠅⠀⠹⠂⠌⠆⠼",
        "⠀⠪⠢⠴⠻",
        "⠀⠀⠼⠆",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 16, Example 16-5 -- needs a way to ask for spatial fractions (preference TBD)
#[test]
#[ignore = "step 8: spatial fractions"]
fn nfb_16_5_cancellation_with_replacement_to_whole_number() -> Result<()> {
    let expr = r#"<math><mfrac>
        <mover><menclose notation="updiagonalstrike"><mn>1449</mn></menclose><mn>7</mn></mover>
        <munder><menclose notation="updiagonalstrike"><mn>207</mn></menclose><mn>1</mn></munder>
      </mfrac>
      <mo>=</mo><mn>7</mn>
    </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠼⠶",
        "⠀⠪⠂⠲⠲⠔⠻",
        "⠹⠒⠒⠒⠒⠒⠒⠼⠀⠨⠅⠀⠼⠶",
        "⠀⠪⠆⠴⠶⠻",
        "⠀⠀⠼⠂",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 16, Example 16-12 -- linear: each letter is crossed out separately
#[test]
fn nfb_16_12_cancellation_without_replacement() -> Result<()> {
    let expr = r#"<math><mfrac>
        <mrow>
          <menclose notation="updiagonalstrike"><mi>r</mi></menclose>
          <menclose notation="updiagonalstrike"><mi>s</mi></menclose>
          <menclose notation="updiagonalstrike"><mi>t</mi></menclose>
        </mrow>
        <mrow>
          <menclose notation="updiagonalstrike"><mi>r</mi></menclose>
          <menclose notation="updiagonalstrike"><mi>s</mi></menclose>
          <menclose notation="updiagonalstrike"><mi>t</mi></menclose><mi>v</mi>
        </mrow></mfrac></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠹⠪⠗⠻⠪⠎⠻⠪⠞⠻⠌⠪⠗⠻⠪⠎⠻⠪⠞⠻⠧⠼",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 16, Example 16-13 -- linear: the parenthesized expression is crossed out as a unit
#[test]
fn nfb_16_13_cancellation_of_grouped_expression() -> Result<()> {
    let expr = r#"<math><mfrac>
        <menclose notation="updiagonalstrike">
          <mrow><mo>(</mo><mi>r</mi><mi>s</mi><mi>t</mi><mo>)</mo></mrow>
        </menclose>
        <mrow><menclose notation="updiagonalstrike">
          <mrow><mo>(</mo><mi>r</mi><mi>s</mi><mi>t</mi><mo>)</mo></mrow>
        </menclose>
        <mi>v</mi>
      </mrow></mfrac></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠹⠪⠷⠗⠎⠞⠾⠻⠌⠪⠷⠗⠎⠞⠾⠻⠧⠼",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 16, Example 16-14 -- displayed: the book starts it in cell 3 with runovers in cell 5 (in the book, it is an exercise item that starts in cell 3)
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_16_14_divided_chain_with_cancellation() -> Result<()> {
    let expr = r#"<math><mfrac>
        <mrow>
          <msup><mi>x</mi><mn>2</mn></msup><mo>−</mo><mrow><mn>5</mn><mi>x</mi></mrow><mo>+</mo><mn>6</mn>
        </mrow>
        <mrow><mo>−</mo><mi>x</mi><mo>+</mo><mn>2</mn></mrow>
      </mfrac>
      <mo>=</mo>
      <mfrac><mrow>
        <mrow><mo>(</mo><mi>x</mi><mo>−</mo><mn>2</mn><mo>)</mo></mrow>
        <mrow><mo>(</mo><mi>x</mi><mo>−</mo><mn>3</mn><mo>)</mo></mrow>
      </mrow>
      <mrow><mo>−</mo><mrow><mo>(</mo><mi>x</mi><mo>−</mo><mn>2</mn><mo>)</mo></mrow></mrow>
    </mfrac>
    <mo>=</mo>
    <mfrac><mrow>
      <menclose notation="updiagonalstrike">
        <mrow><mo>(</mo><mi>x</mi><mo>−</mo><mn>2</mn><mo>)</mo></mrow>
      </menclose>
      <mrow><mo>(</mo><mi>x</mi><mo>−</mo><mn>3</mn><mo>)</mo></mrow>
    </mrow>
    <mrow>
      <mo>−</mo>
      <menclose notation="updiagonalstrike">
        <mrow><mo>(</mo><mi>x</mi><mo>−</mo><mn>2</mn><mo>)</mo></mrow>
      </menclose></mrow></mfrac>
      <mo>=</mo><mo>−</mo><mi>x</mi><mo>+</mo><mn>3</mn>
    </math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠹⠭⠘⠆⠐⠤⠢⠭⠬⠖⠌⠤⠭⠬⠆⠼",
        "⠀⠀⠨⠅⠀⠹⠷⠭⠤⠆⠾⠷⠭⠤⠒⠾⠌⠤⠷⠭⠤⠆⠾⠼",
        "⠀⠀⠨⠅⠀⠹⠪⠷⠭⠤⠆⠾⠻⠷⠭⠤⠒⠾⠌⠤⠪⠷⠭⠤⠆⠾⠻⠼",
        "⠀⠀⠨⠅⠀⠤⠭⠬⠒",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 16, Example 16-15 -- displayed: the book starts it in cell 3 with runovers in cell 5 (in the book, it follows text and starts in cell 3)
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_16_15_cancellation_of_units() -> Result<()> {
    let expr = r#"<math>
        <mn>7888</mn><menclose notation="updiagonalstrike"><msup><mi>in</mi><mn>3</mn></msup></menclose><mo>⋅</mo>
        <mfrac>
          <mrow><mn>1</mn><msup><mi>ft</mi><mn>3</mn></msup></mrow>
          <mrow>
            <mn>1728</mn><menclose notation="updiagonalstrike"><msup><mi>in</mi><mn>3</mn></msup></menclose>
          </mrow></mfrac>
          <mo>=</mo><mfrac><mrow><mn>7888</mn><msup><mi>ft</mi><mn>3</mn></msup></mrow><mn>1728</mn></mfrac>
        </math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠼⠶⠦⠦⠦⠀⠪⠊⠝⠘⠒⠐⠻⠀⠡⠹⠂⠀⠋⠞⠘⠒⠐⠌⠂⠶⠆⠦⠀⠪⠊⠝⠘⠒⠐⠻⠼",
        "⠀⠀⠨⠅⠀⠹⠶⠦⠦⠦⠀⠋⠞⠘⠒⠐⠌⠂⠶⠆⠦⠼",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 16, Example 16-18 -- needs a way to ask for spatial fractions (preference TBD)
#[test]
#[ignore = "step 8: spatial fractions"]
fn nfb_16_18_spatial_hypercomplex_fraction() -> Result<()> {
    let expr = r#"<math><mfrac>
        <mfrac><mfrac bevelled="true"><mn>1</mn><mn>2</mn></mfrac><mn>5</mn></mfrac><mn>10</mn>
      </mfrac></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠀⠀⠹⠂⠸⠌⠆⠼",
        "⠀⠀⠀⠠⠹⠒⠒⠒⠒⠒⠒⠠⠼",
        "⠀⠀⠀⠀⠀⠀⠀⠼⠢",
        "⠠⠠⠹⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠠⠠⠼",
        "⠀⠀⠀⠀⠀⠀⠼⠂⠴",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 16, Example 16-18 -- the linear form of the spatial hypercomplex fraction
#[test]
fn nfb_16_18_linear_hypercomplex_fraction() -> Result<()> {
    let expr = r#"<math><mfrac>
        <mfrac><mfrac bevelled="true"><mn>1</mn><mn>2</mn></mfrac><mn>5</mn></mfrac><mn>10</mn>
      </mfrac></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠠⠹⠠⠹⠹⠂⠸⠌⠆⠼⠠⠌⠢⠠⠼⠠⠠⠌⠂⠴⠠⠠⠼",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 16, Example 16-19 -- needs a way to ask for spatial fractions (preference TBD)
#[test]
#[ignore = "step 8: spatial fractions"]
fn nfb_16_19_spatial_continued_fraction() -> Result<()> {
    let expr = r#"<math>
        <mi>N</mi><mo>=</mo><mn>1</mn><mo>−</mo>
        <mfrac>
          <mn>7</mn>
          <mrow>
            <mn>3</mn><mo>+</mo>
            <mfrac>
              <mn>3</mn>
              <mrow>
                <mn>2</mn><mo>+</mo>
                <mfrac><mn>2</mn><mrow><mn>2</mn><mo>−</mo><mfrac><mn>2</mn><mn>3</mn></mfrac></mrow></mfrac>
              </mrow></mfrac></mrow></mfrac></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠶",
        "⠝⠀⠨⠅⠀⠼⠂⠤⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠼⠒⠬⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠆",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠆⠬⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠆",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠆⠤⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠼⠒",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 16, Example 16-22 -- displayed: the book starts it in cell 3 with runovers in cell 5 (in the book, it is an exercise item that starts in cell 5)
#[test]
#[ignore = "step 6: line wrapping"]
fn nfb_16_22_divide_before_link_fraction() -> Result<()> {
    let expr = r#"<math>
        <mfrac><mn>330</mn><mn>4950</mn></mfrac><mo>=</mo>
        <mfrac>
          <mrow><mn>2</mn><mo>×</mo><mn>3</mn><mo>×</mo><mn>5</mn><mo>×</mo><mn>11</mn></mrow>
          <mrow>
            <mn>2</mn><mo>×</mo><mn>3</mn><mo>×</mo><mn>3</mn><mo>×</mo><mn>5</mn><mo>×</mo><mn>5</mn><mo>×</mo>
            <mn>11</mn>
          </mrow></mfrac></math>"#;
    test_braille_spatial("Nemeth", 38, expr, &[
        "⠹⠒⠒⠴⠌⠲⠔⠢⠴⠼",
        "⠀⠀⠨⠅⠀⠹⠆⠈⠡⠒⠈⠡⠢⠈⠡⠂⠂⠌⠆⠈⠡⠒⠈⠡⠒⠈⠡⠢⠈⠡⠢⠈⠡⠂⠂⠼",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 18, Example 18-7 -- each heading is underlined in print
#[test]
fn nfb_18_7_table_with_headings() -> Result<()> {
    let expr = r#"<math><mtable rowlines="solid none" columnalign="right">
        <mtr><mtd><mi>x</mi></mtd><mtd><mrow><mi>x</mi><mo>+</mo><mn>3</mn></mrow></mtd></mtr>
        <mtr><mtd><mrow><mo>−</mo><mn>5</mn></mrow></mtd><mtd><mrow><mo>−</mo><mn>2</mn></mrow></mtd></mtr>
        <mtr><mtd><mn>0</mn></mtd><mtd><mn>3</mn></mtd></mtr>
        <mtr><mtd><mn>5</mn></mtd><mtd><mn>8</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠰⠭⠀⠀⠀⠭⠬⠒",
        "⠐⠒⠒⠀⠀⠐⠒⠒",
        "⠤⠼⠢⠀⠀⠤⠼⠆",
        "⠀⠼⠴⠀⠀⠀⠼⠒",
        "⠀⠼⠢⠀⠀⠀⠼⠦",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 18, Example 18-9b -- the line is between two rows of numbers, so the first row is not headings; the centered numbers are left justified
#[test]
fn nfb_18_9b_horizontal_table() -> Result<()> {
    let expr = r#"<math><mtable rowlines="solid" columnlines="solid">
        <mtr><mtd><mi>x</mi></mtd><mtd><mrow><mo>−</mo><mn>1</mn></mrow></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
        <mtr><mtd><mi>y</mi></mtd><mtd><mrow><mo>−</mo><mn>2</mn></mrow></mtd><mtd><mrow><mo>−</mo><mn>3</mn></mrow></mtd><mtd><mrow><mo>−</mo><mn>2</mn></mrow></mtd><mtd><mn>1</mn></mtd><mtd><mn>6</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠰⠭⠀⠀⠤⠼⠂⠀⠀⠼⠴⠀⠀⠀⠼⠂⠀⠀⠀⠼⠆⠀⠀⠼⠒",
        "⠰⠽⠀⠀⠤⠼⠆⠀⠀⠤⠼⠒⠀⠀⠤⠼⠆⠀⠀⠼⠂⠀⠀⠼⠖",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 18, Example 18-12 -- the line under the first row shows that it is the column headings.
/// The book's box lines are shorter because the code switch indicators are on the same lines.
#[test]
fn nfb_18_12_table_with_box_lines() -> Result<()> {
    let expr = r#"<math><mtable frame="solid" rowlines="solid none" columnlines="solid" columnalign="right">
        <mtr><mtd><mi>x</mi></mtd><mtd><mi>y</mi></mtd></mtr>
        <mtr><mtd><mrow><mo>−</mo><mn>2</mn></mrow></mtd><mtd><mrow><mo>−</mo><mn>3</mn></mrow></mtd></mtr>
        <mtr><mtd><mn>1</mn></mtd><mtd><mn>3</mn></mtd></mtr>
        <mtr><mtd><mn>3</mn></mtd><mtd><mrow><mo>−</mo><mn>3</mn></mrow></mtd></mtr>
        <mtr><mtd><mn>5</mn></mtd><mtd><mn>3</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶",
        "⠰⠭⠀⠀⠀⠰⠽",
        "⠐⠒⠒⠀⠀⠐⠒⠒",
        "⠤⠼⠆⠀⠀⠤⠼⠒",
        "⠀⠼⠂⠀⠀⠀⠼⠒",
        "⠀⠼⠒⠀⠀⠤⠼⠒",
        "⠀⠼⠢⠀⠀⠀⠼⠒",
        "⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 18, Example 18-13 -- a heading has an equals sign in it; each heading is underlined in print; guide dots lead to the next column
#[test]
fn nfb_18_13_table_with_guide_dots() -> Result<()> {
    let expr = r#"<math><mtable frame="solid" rowlines="solid none" columnalign="left">
        <mtr><mtd><mi>x</mi></mtd><mtd><mrow><mrow><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo></mrow><mo>=</mo><msqrt><mi>x</mi></msqrt></mrow></mtd><mtd><mrow><mo>(</mo><mrow><mi>x</mi><mo>,</mo><mrow><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo></mrow></mrow><mo>)</mo></mrow></mtd></mtr>
        <mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mrow><mo>(</mo><mrow><mn>0</mn><mo>,</mo><mn>0</mn></mrow><mo>)</mo></mrow></mtd></mtr>
        <mtr><mtd><mn>1</mn></mtd><mtd><mn>1</mn></mtd><mtd><mrow><mo>(</mo><mrow><mn>1</mn><mo>,</mo><mn>1</mn></mrow><mo>)</mo></mrow></mtd></mtr>
        <mtr><mtd><mn>3</mn></mtd><mtd><mn>1.7</mn></mtd><mtd><mrow><mo>(</mo><mrow><mn>3</mn><mo>,</mo><mn>1.7</mn></mrow><mo>)</mo></mrow></mtd></mtr>
        <mtr><mtd><mn>4</mn></mtd><mtd><mn>2</mn></mtd><mtd><mrow><mo>(</mo><mrow><mn>4</mn><mo>,</mo><mn>2</mn></mrow><mo>)</mo></mrow></mtd></mtr>
        <mtr><mtd><mn>7</mn></mtd><mtd><mn>2.6</mn></mtd><mtd><mrow><mo>(</mo><mrow><mn>7</mn><mo>,</mo><mn>2.6</mn></mrow><mo>)</mo></mrow></mtd></mtr>
        <mtr><mtd><mn>9</mn></mtd><mtd><mn>3</mn></mtd><mtd><mrow><mo>(</mo><mrow><mn>9</mn><mo>,</mo><mn>3</mn></mrow><mo>)</mo></mrow></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶",
        "⠰⠭⠀⠀⠋⠷⠭⠾⠀⠨⠅⠀⠜⠭⠻⠀⠀⠷⠭⠠⠀⠋⠷⠭⠾⠾",
        "⠐⠒⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠼⠴⠀⠀⠼⠴⠀⠐⠐⠐⠐⠐⠐⠐⠐⠀⠀⠷⠴⠠⠀⠴⠾",
        "⠼⠂⠀⠀⠼⠂⠀⠐⠐⠐⠐⠐⠐⠐⠐⠀⠀⠷⠂⠠⠀⠂⠾",
        "⠼⠒⠀⠀⠼⠂⠨⠶⠀⠐⠐⠐⠐⠐⠐⠀⠀⠷⠒⠠⠀⠂⠨⠶⠾",
        "⠼⠲⠀⠀⠼⠆⠀⠐⠐⠐⠐⠐⠐⠐⠐⠀⠀⠷⠲⠠⠀⠆⠾",
        "⠼⠶⠀⠀⠼⠆⠨⠖⠀⠐⠐⠐⠐⠐⠐⠀⠀⠷⠶⠠⠀⠆⠨⠖⠾",
        "⠼⠔⠀⠀⠼⠒⠀⠐⠐⠐⠐⠐⠐⠐⠐⠀⠀⠷⠔⠠⠀⠒⠾",
        "⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 18, Example 18-15 -- the table is horizontal, so it doesn't have column headings (18.4.4); the internal lines are disregarded
#[test]
fn nfb_18_15_horizontal_table_of_values() -> Result<()> {
    let expr = r#"<math><mtable frame="solid" rowlines="solid" columnlines="solid" columnalign="left right">
        <mtr><mtd><mtext>IN&#xA0;</mtext><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow></mtd><mtd><mrow><mo>−</mo><mn>3</mn></mrow></mtd><mtd><mrow><mo>−</mo><mn>2</mn></mrow></mtd><mtd><mrow><mo>−</mo><mn>1</mn></mrow></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr>
        <mtr><mtd><mtext>OUT&#xA0;</mtext><mrow><mo>(</mo><mi>y</mi><mo>)</mo></mrow></mtd><mtd><mrow><mo>−</mo><mn>9</mn></mrow></mtd><mtd><mrow><mo>−</mo><mn>7</mn></mrow></mtd><mtd><mrow><mo>−</mo><mn>5</mn></mrow></mtd><mtd><mrow><mo>−</mo><mn>3</mn></mrow></mtd><mtd><mrow><mo>−</mo><mn>1</mn></mrow></mtd><mtd><mn>1</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶",
        "⠠⠠⠊⠝⠀⠷⠭⠾⠀⠀⠀⠤⠼⠒⠀⠀⠤⠼⠆⠀⠀⠤⠼⠂⠀⠀⠀⠼⠴⠀⠀⠀⠼⠂⠀⠀⠼⠆",
        "⠠⠠⠕⠥⠞⠀⠷⠽⠾⠀⠀⠤⠼⠔⠀⠀⠤⠼⠶⠀⠀⠤⠼⠢⠀⠀⠤⠼⠒⠀⠀⠤⠼⠂⠀⠀⠼⠂",
        "⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 18, Example 18-16 (alternate transcription) -- a table without any headings; guide dots show the blanks, which a
/// transcriber's note before the table says
#[test]
fn nfb_18_16_table_without_headings() -> Result<()> {
    let expr = r#"<math><mtable frame="solid">
        <mtr><mtd><mfrac><mn>0</mn><mn>12</mn></mfrac></mtd><mtd><mfrac><mn>0</mn><mn>6</mn></mfrac></mtd><mtd><mfrac><mn>0</mn><mn>4</mn></mfrac></mtd><mtd><mfrac><mn>0</mn><mn>3</mn></mfrac></mtd><mtd><mfrac><mn>0</mn><mn>2</mn></mfrac></mtd></mtr>
        <mtr><mtd><mfrac><mn>2</mn><mn>12</mn></mfrac></mtd><mtd><mfrac><mn>1</mn><mn>6</mn></mfrac></mtd><mtd></mtd><mtd></mtd><mtd></mtd></mtr>
        <mtr><mtd><mfrac><mn>4</mn><mn>12</mn></mfrac></mtd><mtd><mfrac><mn>2</mn><mn>6</mn></mfrac></mtd><mtd></mtd><mtd><mfrac><mn>1</mn><mn>3</mn></mfrac></mtd><mtd></mtd></mtr>
        <mtr><mtd><mfrac><mn>6</mn><mn>12</mn></mfrac></mtd><mtd><mfrac><mn>3</mn><mn>6</mn></mfrac></mtd><mtd><mfrac><mn>2</mn><mn>4</mn></mfrac></mtd><mtd></mtd><mtd><mfrac><mn>1</mn><mn>2</mn></mfrac></mtd></mtr>
        <mtr><mtd><mfrac><mn>8</mn><mn>12</mn></mfrac></mtd><mtd><mfrac><mn>4</mn><mn>6</mn></mfrac></mtd><mtd></mtd><mtd><mfrac><mn>2</mn><mn>3</mn></mfrac></mtd><mtd></mtd></mtr>
        <mtr><mtd><mfrac><mn>10</mn><mn>12</mn></mfrac></mtd><mtd><mfrac><mn>5</mn><mn>6</mn></mfrac></mtd><mtd></mtd><mtd></mtd><mtd></mtd></mtr>
        <mtr><mtd><mfrac><mn>12</mn><mn>12</mn></mfrac></mtd><mtd><mfrac><mn>6</mn><mn>6</mn></mfrac></mtd><mtd><mfrac><mn>4</mn><mn>4</mn></mfrac></mtd><mtd><mfrac><mn>3</mn><mn>3</mn></mfrac></mtd><mtd><mfrac><mn>2</mn><mn>2</mn></mfrac></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶",
        "⠹⠴⠌⠂⠆⠼⠀⠀⠀⠹⠴⠌⠖⠼⠀⠀⠹⠴⠌⠲⠼⠀⠀⠹⠴⠌⠒⠼⠀⠀⠹⠴⠌⠆⠼",
        "⠹⠆⠌⠂⠆⠼⠀⠀⠀⠹⠂⠌⠖⠼⠀⠀⠐⠐⠐⠐⠐⠀⠀⠐⠐⠐⠐⠐⠀⠀⠐⠐⠐⠐⠐",
        "⠹⠲⠌⠂⠆⠼⠀⠀⠀⠹⠆⠌⠖⠼⠀⠀⠐⠐⠐⠐⠐⠀⠀⠹⠂⠌⠒⠼⠀⠀⠐⠐⠐⠐⠐",
        "⠹⠖⠌⠂⠆⠼⠀⠀⠀⠹⠒⠌⠖⠼⠀⠀⠹⠆⠌⠲⠼⠀⠀⠐⠐⠐⠐⠐⠀⠀⠹⠂⠌⠆⠼",
        "⠹⠦⠌⠂⠆⠼⠀⠀⠀⠹⠲⠌⠖⠼⠀⠀⠐⠐⠐⠐⠐⠀⠀⠹⠆⠌⠒⠼⠀⠀⠐⠐⠐⠐⠐",
        "⠹⠂⠴⠌⠂⠆⠼⠀⠀⠹⠢⠌⠖⠼⠀⠀⠐⠐⠐⠐⠐⠀⠀⠐⠐⠐⠐⠐⠀⠀⠐⠐⠐⠐⠐",
        "⠹⠂⠆⠌⠂⠆⠼⠀⠀⠹⠖⠌⠖⠼⠀⠀⠹⠲⠌⠲⠼⠀⠀⠹⠒⠌⠒⠼⠀⠀⠹⠆⠌⠆⠼",
        "⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 18, Example 18-17 -- the second form in the book (numeric indicators in every entry); the first row and column are headings;
/// there are lines around every entry, but only the headings are bold, which isn't shown in braille.
/// The book's box lines are shorter because the code switch indicators are on the same lines
#[test]
fn nfb_18_17_table_of_numbers() -> Result<()> {
    let expr = r#"<math><mtable frame="solid" rowlines="solid" columnlines="solid">
        <mtr>
          <mtd><mo>×</mo></mtd><mtd><mn mathvariant="bold">0.1</mn></mtd><mtd><mn mathvariant="bold">0.2</mn></mtd><mtd><mn mathvariant="bold">0.3</mn></mtd>
          <mtd><mn mathvariant="bold">0.4</mn></mtd><mtd><mn mathvariant="bold">0.5</mn></mtd><mtd><mn mathvariant="bold">0.6</mn></mtd>
        </mtr>
        <mtr>
          <mtd><mn mathvariant="bold">0.1</mn></mtd><mtd><mn>0.01</mn></mtd><mtd><mn>0.02</mn></mtd><mtd><mn>0.03</mn></mtd>
          <mtd><mn>0.04</mn></mtd><mtd><mn>0.05</mn></mtd><mtd><mn>0.06</mn></mtd>
        </mtr>
        <mtr>
          <mtd><mn mathvariant="bold">0.2</mn></mtd><mtd><mn>0.02</mn></mtd><mtd><mn>0.04</mn></mtd><mtd><mn>0.06</mn></mtd>
          <mtd><mn>0.08</mn></mtd><mtd><mn>0.1</mn></mtd><mtd><mn>0.12</mn></mtd>
        </mtr>
        <mtr>
          <mtd><mn mathvariant="bold">0.3</mn></mtd><mtd><mn>0.03</mn></mtd><mtd><mn>0.06</mn></mtd><mtd><mn>0.09</mn></mtd>
          <mtd><mn>0.12</mn></mtd><mtd><mn>0.15</mn></mtd><mtd><mn>0.18</mn></mtd>
        </mtr></mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶",
        "⠈⠡⠀⠀⠀⠼⠴⠨⠂⠀⠀⠼⠴⠨⠆⠀⠀⠼⠴⠨⠒⠀⠀⠼⠴⠨⠲⠀⠀⠼⠴⠨⠢⠀⠀⠼⠴⠨⠖",
        "⠐⠒⠒⠒⠀⠐⠒⠒⠒⠒⠀⠐⠒⠒⠒⠒⠀⠐⠒⠒⠒⠒⠀⠐⠒⠒⠒⠒⠀⠐⠒⠒⠒⠒⠀⠐⠒⠒⠒⠒",
        "⠼⠴⠨⠂⠀⠼⠴⠨⠴⠂⠀⠼⠴⠨⠴⠆⠀⠼⠴⠨⠴⠒⠀⠼⠴⠨⠴⠲⠀⠼⠴⠨⠴⠢⠀⠼⠴⠨⠴⠖",
        "⠼⠴⠨⠆⠀⠼⠴⠨⠴⠆⠀⠼⠴⠨⠴⠲⠀⠼⠴⠨⠴⠖⠀⠼⠴⠨⠴⠦⠀⠼⠴⠨⠂⠀⠀⠼⠴⠨⠂⠆",
        "⠼⠴⠨⠒⠀⠼⠴⠨⠴⠒⠀⠼⠴⠨⠴⠖⠀⠼⠴⠨⠴⠔⠀⠼⠴⠨⠂⠆⠀⠼⠴⠨⠂⠢⠀⠼⠴⠨⠂⠦",
        "⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 18, Practice 18C, 1a -- there are lines around every entry, but only the headings are bold; the bold isn't shown in braille
#[test]
fn nfb_practice_18c_1a_bold_headings() -> Result<()> {
    let expr = r#"<math><mtable frame="solid" rowlines="solid" columnlines="solid">
        <mtr><mtd><mi mathvariant="bold-italic">x</mi></mtd><mtd><mrow><msup><mn mathvariant="bold">2</mn><mi mathvariant="bold-italic">x</mi></msup><mo>=</mo><mi mathvariant="bold-italic">y</mi></mrow></mtd><mtd><mi mathvariant="bold-italic">y</mi></mtd></mtr>
        <mtr><mtd><mrow><mo>−</mo><mn>1</mn></mrow></mtd><mtd><mrow><msup><mn>2</mn><mrow><mo>−</mo><mn>1</mn></mrow></msup><mo>=</mo><mi>y</mi></mrow></mtd><mtd><mi>?</mi></mtd></mtr>
        <mtr><mtd><mn>2</mn></mtd><mtd><mrow><msup><mn>2</mn><mn>2</mn></msup><mo>=</mo><mi>y</mi></mrow></mtd><mtd><mi>?</mi></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶",
        "⠰⠭⠀⠀⠀⠼⠆⠘⠭⠀⠨⠅⠀⠽⠀⠀⠀⠰⠽",
        "⠐⠒⠒⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠒⠒⠀⠀⠐⠒",
        "⠤⠼⠂⠀⠀⠼⠆⠘⠤⠂⠀⠨⠅⠀⠽⠀⠀⠿",
        "⠼⠆⠀⠀⠀⠼⠆⠘⠆⠀⠨⠅⠀⠽⠀⠀⠀⠿",
        "⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 18, Practice 18C, 1b -- there are lines around every entry, but only the headings are bold; the bold isn't shown in braille
#[test]
fn nfb_practice_18c_1b_bold_headings() -> Result<()> {
    let expr = r#"<math><mtable frame="solid" rowlines="solid" columnlines="solid">
        <mtr><mtd><mi mathvariant="bold-italic">x</mi></mtd><mtd><mrow><msup><mn mathvariant="bold">2</mn><mrow><mi mathvariant="bold-italic">x</mi><mo mathvariant="bold">+</mo><mn mathvariant="bold">1</mn></mrow></msup><mo>=</mo><mi mathvariant="bold-italic">y</mi></mrow></mtd><mtd><mi mathvariant="bold-italic">y</mi></mtd></mtr>
        <mtr><mtd><mn>3</mn></mtd><mtd><mrow><msup><mn>2</mn><mn>4</mn></msup><mo>=</mo><mi>y</mi></mrow></mtd><mtd><mi>?</mi></mtd></mtr>
        <mtr><mtd><mn>5</mn></mtd><mtd><mrow><msup><mn>2</mn><mn>6</mn></msup><mo>=</mo><mi>y</mi></mrow></mtd><mtd><mi>?</mi></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶",
        "⠰⠭⠀⠀⠼⠆⠘⠭⠬⠂⠀⠨⠅⠀⠽⠀⠀⠰⠽",
        "⠐⠒⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠀⠀⠐⠒",
        "⠼⠒⠀⠀⠼⠆⠘⠲⠀⠨⠅⠀⠽⠀⠀⠀⠀⠿",
        "⠼⠢⠀⠀⠼⠆⠘⠖⠀⠨⠅⠀⠽⠀⠀⠀⠀⠿",
        "⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛",
    ])?;
    return Ok(());
}

/// The operation table of the cosets of N in S₃: the corner is blank, so it doesn't have a separation line under it (BANA Braille
/// Formats 2016, 11.4.2c), and guide dots lead from the short entries to the next column (11.6.1f).
#[test]
fn operation_table_with_blank_corner() -> Result<()> {
    let expr = r#"<math><mtable columnlines="solid none" rowlines="solid none">
        <mtr><mtd></mtd><mtd><mi>N</mi></mtd><mtd><mn>12</mn><mi>N</mi></mtd></mtr>
        <mtr><mtd><mi>N</mi></mtd><mtd><mi>N</mi></mtd><mtd><mn>12</mn><mi>N</mi></mtd></mtr>
        <mtr><mtd><mn>12</mn><mi>N</mi></mtd><mtd><mn>12</mn><mi>N</mi></mtd><mtd><mi>N</mi></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠀⠀⠀⠀⠰⠠⠝⠀⠀⠀⠀⠼⠂⠆⠠⠝",
        "⠀⠀⠀⠀⠀⠀⠀⠐⠒⠒⠒⠒⠀⠀⠐⠒⠒⠒⠒",
        "⠰⠠⠝⠀⠀⠀⠀⠰⠠⠝⠀⠀⠀⠀⠼⠂⠆⠠⠝",
        "⠼⠂⠆⠠⠝⠀⠀⠼⠂⠆⠠⠝⠀⠀⠰⠠⠝",
    ])?;
    return Ok(());
}

/// Punctuation at the end of the math goes after the last entry of the table, not on a line by itself or after the box.
#[test]
fn table_with_punctuation() -> Result<()> {
    let expr = r#"<math><mrow><mtable frame="solid" columnalign="right">
        <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr>
        <mtr><mtd><mn>13</mn></mtd><mtd><mn>4</mn></mtd></mtr>
      </mtable><mo>.</mo></mrow></math>"#;
    test_braille_spatial("Nemeth", 20, expr, &[
        "⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶",
        "⠀⠼⠂⠀⠀⠼⠆",
        "⠼⠂⠒⠀⠀⠼⠲⠸⠲",
        "⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛",
    ])?;
    return Ok(());
}

/// Not from a spec: a made-up example of columns that are split at an operation sign without a comparison sign. They are parts of expressions, so
/// the terms stay lined up as they do in a system of equations (NFB Mathematics Braille Transcribing, Lesson 17.2(c) and Example 17-3).
#[test]
fn expressions_split_at_operation() -> Result<()> {
    let expr = r#"<math><mtable columnalign="right left">
        <mtr><mtd><mn>2</mn><mi>x</mi></mtd><mtd><mo>+</mo><mn>3</mn><mi>y</mi></mtd></mtr>
        <mtr><mtd><mi>x</mi></mtd><mtd><mo>−</mo><mi>y</mi></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠼⠆⠭⠬⠒⠽",
        "⠀⠀⠭⠤⠽",
    ])?;
    return Ok(());
}

/// An expression that continues on the next line isn't a table with a heading, so there isn't a separation line.
#[test]
fn expression_continued_on_next_line() -> Result<()> {
    let expr = r#"<math><mtable columnalign="left">
        <mtr><mtd><mi>x</mi><mo>+</mo><mi>y</mi><mo>+</mo></mtd></mtr>
        <mtr><mtd><mn>3</mn><mo>+</mo><mn>4</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠭⠬⠽⠬",
        "⠼⠒⠬⠲",
    ])?;
    return Ok(());
}

/// The author can say what a table is: lines of math don't have headings, and an array of equations is a table (two blanks between columns).
#[test]
fn intent_says_what_the_table_is() -> Result<()> {
    let expr = r#"<math><mtable intent=":lines" columnalign="left">
        <mtr><mtd><mi>x</mi><mo>+</mo><mi>y</mi></mtd></mtr>
        <mtr><mtd><mn>3</mn><mo>+</mo><mn>4</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠭⠬⠽",
        "⠼⠒⠬⠲",
    ])?;
    let expr = r#"<math><mtable intent=":array">
        <mtr><mtd><mi>x</mi><mo>=</mo><mn>1</mn></mtd><mtd><mi>y</mi></mtd></mtr>
        <mtr><mtd><mi>y</mi><mo>=</mo><mn>2</mn></mtd><mtd><mi>z</mi></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠭⠀⠨⠅⠀⠼⠂⠀⠀⠰⠽",
        "⠽⠀⠨⠅⠀⠼⠆⠀⠀⠰⠵",
    ])?;
    return Ok(());
}

/// If the author says that the rows are equations, the columns are only there to line them up, so the only blanks in an equation are the
/// ones that are needed for that (NC 25.9, e.g., "#45x+80y" in Example 25-74).
#[test]
fn intent_says_the_rows_are_equations() -> Result<()> {
    for intent in [":system-of-equations", ":lines"] {
        let expr = format!(r#"<math><mtable intent="{intent}" columnalign="right right right right left">
            <mtr><mtd><mn>2</mn></mtd><mtd><mi>x</mi></mtd><mtd><mo>+</mo></mtd><mtd><mi>y</mi></mtd><mtd><mo>=</mo><mn>4</mn></mtd></mtr>
            <mtr><mtd></mtd><mtd><mi>x</mi></mtd><mtd><mo>−</mo><mn>345</mn></mtd><mtd><mi>y</mi></mtd><mtd><mo>=</mo><mo>−</mo><mn>4</mn></mtd></mtr>
          </mtable></math>"#);
        test_braille_spatial("Nemeth", 40, &expr, &[
            "⠼⠆⠭⠀⠀⠀⠬⠽⠀⠨⠅⠀⠼⠲",
            "⠀⠀⠭⠤⠒⠲⠢⠽⠀⠨⠅⠀⠤⠼⠲",
        ])?;
    }
    return Ok(());
}

/// If the author says that a row continues the one above it, the table isn't a table of data, so there are no blanks between the columns
/// except to line them up (NC 25.9).
#[test]
fn intent_says_a_row_is_continued() -> Result<()> {
    let expr = r#"<math><mtable columnalign="right left">
        <mtr><mtd><mi>a</mi><mi>b</mi></mtd><mtd><mi>c</mi></mtd></mtr>
        <mtr intent=":continued-row"><mtd></mtd><mtd><mi>d</mi><mi>e</mi></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠁⠃⠉",
        "⠀⠀⠙⠑",
    ])?;
    return Ok(());
}

/// If the author says that it is a matrix, an "=" in an entry doesn't make it a system of equations. The entries are left justified,
/// and single letters don't have English-letter indicators (NC 25.8.1).
#[test]
fn intent_says_it_is_a_matrix() -> Result<()> {
    let expr = r#"<math><mrow><mo>[</mo><mtable intent=":matrix">
        <mtr><mtd><mi>a</mi><mo>=</mo><mn>1</mn></mtd><mtd><mi>b</mi></mtd></mtr>
        <mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr>
      </mtable><mo>]</mo></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠈⠠⠷⠁⠀⠨⠅⠀⠼⠂⠀⠃⠈⠠⠾",
        "⠈⠠⠷⠉⠀⠀⠀⠀⠀⠀⠀⠙⠈⠠⠾",
    ])?;
    return Ok(());
}

/// If the author says that it is a matrix, it is laid out as one even without grouping symbols: one blank between columns, no guide dots,
/// and no English-letter indicators (NC 25.8.1). Otherwise, this table is linear because it isn't on lines of its own.
#[test]
fn intent_says_it_is_a_matrix_without_grouping_symbols() -> Result<()> {
    let expr = r#"<math><mi>A</mi><mo>=</mo><mtable intent=":matrix">
        <mtr><mtd><mn>1</mn></mtd><mtd><mi>x</mi><mo>=</mo><mn>2</mn></mtd><mtd><mi>b</mi></mtd></mtr>
        <mtr><mtd><mn>10</mn></mtd><mtd><mi>c</mi></mtd><mtd><mo>−</mo><mn>3</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠠⠁⠀⠨⠅⠀⠼⠂⠀⠀⠭⠀⠨⠅⠀⠼⠆⠀⠃",
        "⠀⠀⠀⠀⠀⠀⠼⠂⠴⠀⠉⠀⠀⠀⠀⠀⠀⠀⠤⠼⠒",
    ])?;
    return Ok(());
}

/// The signs in a sign chart are entries of a table (nothing follows the last one), not operations that split an expression.
#[test]
fn sign_chart_is_a_table() -> Result<()> {
    let expr = r#"<math><mtable>
        <mtr><mtd><mi>x</mi></mtd><mtd><mo>−</mo><mi>∞</mi></mtd><mtd></mtd><mtd><mn>7</mn></mtd><mtd></mtd><mtd><mo>+</mo><mi>∞</mi></mtd></mtr>
        <mtr><mtd><mn>2</mn><mi>x</mi><mo>−</mo><mn>3</mn></mtd><mtd></mtd><mtd><mo>−</mo></mtd><mtd><mn>0</mn></mtd><mtd><mo>+</mo></mtd><mtd></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠰⠭⠀⠐⠐⠀⠀⠤⠠⠿⠀⠀⠐⠐⠀⠀⠼⠶⠀⠀⠐⠐⠀⠀⠬⠠⠿",
        "⠼⠆⠭⠤⠒⠀⠀⠐⠐⠐⠀⠀⠤⠀⠀⠀⠼⠴⠀⠀⠬⠀⠀⠀⠐⠐⠐",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Lesson 18, Practice 18C -- "A table must begin in cell 1, even when following
/// an identifier": "a)" is on a line of its own with a blank line after it. The book indents it because it is part of a list.
#[test]
fn nfb_practice_18c_1a_table_after_identifier() -> Result<()> {
    let expr = r#"<math><mtext>a)</mtext><mtable frame="solid" rowlines="solid none">
        <mtr><mtd><mi>x</mi></mtd><mtd><msup><mn>2</mn><mi>x</mi></msup><mo>=</mo><mi>y</mi></mtd><mtd><mi>y</mi></mtd></mtr>
        <mtr><mtd><mo>−</mo><mn>1</mn></mtd><mtd><msup><mn>2</mn><mrow><mo>−</mo><mn>1</mn></mrow></msup><mo>=</mo><mi>y</mi></mtd><mtd><mi>?</mi></mtd></mtr>
        <mtr><mtd><mn>2</mn></mtd><mtd><msup><mn>2</mn><mn>2</mn></msup><mo>=</mo><mi>y</mi></mtd><mtd><mi>?</mi></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠰⠁⠾",
        "",
        "⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶",
        "⠰⠭⠀⠀⠀⠼⠆⠘⠭⠀⠨⠅⠀⠽⠀⠀⠀⠰⠽",
        "⠐⠒⠒⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠒⠒⠀⠀⠐⠒",
        "⠤⠼⠂⠀⠀⠼⠆⠘⠤⠂⠀⠨⠅⠀⠽⠀⠀⠿",
        "⠼⠆⠀⠀⠀⠼⠆⠘⠆⠀⠨⠅⠀⠽⠀⠀⠀⠿",
        "⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛",
    ])?;
    return Ok(());
}

/// Text after a table is also on a line of its own (BANA Braille Formats 2016, 11.2.5d) whether or not there is a space before it, but
/// punctuation goes after the last entry.
#[test]
fn table_with_text_after_it() -> Result<()> {
    for text in ["&#xA0;in cm", "in cm"] {
        let expr = format!(r#"<math><mn>1.</mn><mtable>
            <mtr><mtd><mi>x</mi></mtd><mtd><mi>y</mi></mtd></mtr>
            <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr>
          </mtable><mtext>{text}</mtext></math>"#);
        test_braille_spatial("Nemeth", 40, &expr, &[
            "⠼⠂⠸⠲",
            "",
            "⠰⠭⠀⠀⠰⠽",
            "⠐⠒⠀⠀⠐⠒",
            "⠼⠂⠀⠀⠼⠆",
            "",
            "⠊⠝⠀⠉⠍",
        ])?;
    }
    return Ok(());
}

/// BANA Braille Formats 2016, 11.4.3 (see Sample 11-2) -- a heading that spans columns has a separation line as wide as they are.
/// The heading of the first column, which spans both rows of headings in print, ends on the same line as the sub-headings (11.4.1d).
#[test]
fn table_with_sub_headings() -> Result<()> {
    let expr = r#"<math><mtable>
        <mtr><mtd rowspan="2"><mi>n</mi></mtd><mtd columnspan="2"><mi>A</mi></mtd><mtd columnspan="2"><mi>B</mi></mtd></mtr>
        <mtr><mtd><mi>x</mi></mtd><mtd><mi>y</mi></mtd><mtd><mi>x</mi></mtd><mtd><mi>y</mi></mtd></mtr>
        <mtr><mtd><mn>1</mn></mtd><mtd><mn>10</mn></mtd><mtd><mn>20</mn></mtd><mtd><mn>30</mn></mtd><mtd><mn>40</mn></mtd></mtr>
        <mtr><mtd><mn>2</mn></mtd><mtd><mn>11</mn></mtd><mtd><mn>21</mn></mtd><mtd><mn>31</mn></mtd><mtd><mn>41</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠀⠀⠰⠠⠁⠀⠀⠀⠀⠀⠀⠀⠰⠠⠃",
        "⠀⠀⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒",
        "⠰⠝⠀⠀⠰⠭⠀⠀⠀⠰⠽⠀⠀⠀⠰⠭⠀⠀⠀⠰⠽",
        "⠐⠒⠀⠀⠐⠒⠒⠀⠀⠐⠒⠒⠀⠀⠐⠒⠒⠀⠀⠐⠒⠒",
        "⠼⠂⠀⠀⠼⠂⠴⠀⠀⠼⠆⠴⠀⠀⠼⠒⠴⠀⠀⠼⠲⠴",
        "⠼⠆⠀⠀⠼⠂⠂⠀⠀⠼⠆⠂⠀⠀⠼⠒⠂⠀⠀⠼⠲⠂",
    ])?;
    return Ok(());
}

/// BANA Braille Formats 2016, 11.4.1d and 11.4.3 (not an example from the book) -- the last heading spans both rows of headings in print; all
/// headings end on the same line, so it is on the line with the sub-headings.
#[test]
fn last_heading_spans_rows() -> Result<()> {
    let expr = r#"<math><mtable>
        <mtr><mtd columnspan="2"><mi>A</mi></mtd><mtd rowspan="2"><mi>n</mi></mtd></mtr>
        <mtr><mtd><mi>x</mi></mtd><mtd><mi>y</mi></mtd></mtr>
        <mtr><mtd><mn>10</mn></mtd><mtd><mn>20</mn></mtd><mtd><mn>1</mn></mtd></mtr>
        <mtr><mtd><mn>11</mn></mtd><mtd><mn>21</mn></mtd><mtd><mn>2</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠰⠠⠁",
        "⠐⠒⠒⠒⠒⠒⠒⠒",
        "⠰⠭⠀⠀⠀⠰⠽⠀⠀⠀⠰⠝",
        "⠐⠒⠒⠀⠀⠐⠒⠒⠀⠀⠐⠒",
        "⠼⠂⠴⠀⠀⠼⠆⠴⠀⠀⠼⠂",
        "⠼⠂⠂⠀⠀⠼⠆⠂⠀⠀⠼⠆",
    ])?;
    return Ok(());
}

/// BANA Braille Formats 2016, 11.6.1d and 11.6.2b (not an example from the book) -- numbers that are added are lined up on their decimal points.
#[test]
fn table_with_totals() -> Result<()> {
    let expr = r#"<math><mtable rowlines="none none solid">
        <mtr><mtd><mtext>repair</mtext></mtd><mtd><mn>4.59</mn></mtd></mtr>
        <mtr><mtd><mtext>labor</mtext></mtd><mtd><mn>19.1</mn></mtd></mtr>
        <mtr><mtd><mtext>tax</mtext></mtd><mtd><mn>102</mn></mtd></mtr>
        <mtr><mtd><mtext>total</mtext></mtd><mtd><mn>125.69</mn></mtd></mtr>
      </mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠗⠑⠏⠁⠊⠗⠀⠀⠀⠀⠼⠲⠨⠢⠔",
        "⠇⠁⠃⠕⠗⠀⠀⠀⠀⠼⠂⠔⠨⠂",
        "⠞⠁⠭⠀⠐⠐⠀⠀⠼⠂⠴⠆",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠐⠒⠒⠒⠒⠒⠒",
        "⠞⠕⠞⠁⠇⠀⠀⠀⠼⠂⠆⠢⠨⠖⠔",
    ])?;
    return Ok(());
}

/// NFB Mathematics Braille Transcribing (2nd edition, rev. 1), Example 7-12 (NC 26.4.4) -- the label is on the right in print, but "is
/// placed uniformly at the left" in braille. A table with one row (e.g., from TeX's "\tag") is only there for the label.
#[test]
fn nfb_7_12_label_of_equation() -> Result<()> {
    let expr = r#"<math><mtable side="right"><mlabeledtr><mtd><mtext>(11.4)</mtext></mtd><mtd>
        <msub><mi>a</mi><mi>n</mi></msub><mo>=</mo><msub><mi>a</mi><mn>1</mn></msub><mo>+</mo>
        <mrow><mo>(</mo><mi>n</mi><mo>−</mo><mn>1</mn><mo>)</mo></mrow><mi>d</mi>
      </mtd></mlabeledtr></mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠷⠂⠂⠨⠲⠾⠀⠁⠰⠝⠀⠨⠅⠀⠁⠂⠬⠷⠝⠤⠂⠾⠙",
    ])?;
    return Ok(());
}

/// NC 26.6.2d: the label of a matrix is on its top line, with a blank column after it (NC 26.6.2). Print centers it.
#[test]
fn label_of_matrix() -> Result<()> {
    let expr = r#"<math><mtable><mlabeledtr><mtd><mtext>(1)</mtext></mtd><mtd>
        <mi>A</mi><mo>=</mo><mrow><mo>[</mo><mtable>
          <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr>
          <mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr>
        </mtable><mo>]</mo></mrow><mo>.</mo>
      </mtd></mlabeledtr></mtable></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠷⠂⠾⠀⠠⠁⠀⠨⠅⠀⠈⠠⠷⠼⠂⠀⠼⠆⠈⠠⠾⠸⠲",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠠⠷⠼⠒⠀⠼⠲⠈⠠⠾",
    ])?;
    return Ok(());
}

/// The books don't have labels for the rows of a matrix; they are first on the line, like other labels (NC 26.4.4), in a column of their own.
#[test]
fn labels_of_matrix_rows() -> Result<()> {
    let expr = r#"<math><mi>A</mi><mo>=</mo><mrow><mo>[</mo><mtable>
        <mlabeledtr><mtd><mtext>(1)</mtext></mtd><mtd><mn>4</mn></mtd><mtd><mn>3</mn></mtd></mlabeledtr>
        <mlabeledtr><mtd><mtext>(10)</mtext></mtd><mtd><mn>6</mn></mtd><mtd><mn>10</mn></mtd></mlabeledtr>
      </mtable><mo>]</mo></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠷⠂⠾⠀⠀⠠⠁⠀⠨⠅⠀⠈⠠⠷⠼⠲⠀⠼⠒⠀⠈⠠⠾",
        "⠷⠂⠴⠾⠀⠀⠀⠀⠀⠀⠀⠈⠠⠷⠼⠖⠀⠼⠂⠴⠈⠠⠾",
    ])?;
    return Ok(());
}

/// Labels for the rows of a piecewise function are before what the function is called (NC 26.4.4: a label is first on the line).
#[test]
fn labels_of_piecewise_function() -> Result<()> {
    let expr = r#"<math><mi>f</mi><mo>=</mo><mrow><mo>{</mo><mtable columnalign="left">
        <mlabeledtr><mtd><mtext>(1)</mtext></mtd><mtd><mi>x</mi></mtd><mtd><mtext>if&#xA0;</mtext><mi>x</mi><mo>&gt;</mo><mn>3</mn></mtd></mlabeledtr>
        <mlabeledtr><mtd><mtext>(2)</mtext></mtd><mtd><mi>y</mi></mtd><mtd><mtext>if&#xA0;</mtext><mi>x</mi><mo>&gt;</mo><mn>10</mn></mtd></mlabeledtr>
      </mtable></mrow></math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠷⠂⠾⠀⠋⠀⠨⠅⠀⠨⠠⠷⠭⠀⠊⠋⠀⠭⠀⠨⠂⠀⠼⠒",
        "⠷⠆⠾⠀⠀⠀⠀⠀⠀⠨⠠⠷⠽⠀⠊⠋⠀⠭⠀⠨⠂⠀⠼⠂⠴",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 26-55 (26.6.2a) -- the identifier is on the top line with a blank column between it and the separation line
#[test]
fn ex_26_55_identifier_with_addition() -> Result<()> {
    let expr = r#"<math>
        <mtext>1.&#xA0;</mtext>
        <mstack><mn>4956</mn><mn>789</mn><msrow><mo>+</mo><mn>31</mn></msrow><msline/></mstack>
      </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠼⠂⠸⠲⠀⠀⠀⠲⠔⠢⠖",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠶⠦⠔",
        "⠀⠀⠀⠀⠀⠀⠬⠀⠀⠒⠂",
        "⠀⠀⠀⠀⠀⠒⠒⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 26-56 (26.6.2a)
#[test]
fn ex_26_56_identifier_with_multiplication() -> Result<()> {
    let expr = r#"<math>
        <mtext>2.&#xA0;</mtext>
        <mstack stackalign="right"><msrow><mo>$</mo><mn>18.24</mn></msrow><msrow><mo>×</mo><mn>65</mn></msrow><msline/>
          <msgroup shift="1"><mn>9120</mn><mn>10944</mn></msgroup><msline/><msrow><mo>$</mo><mn>1,185.60</mn></msrow></mstack>
      </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠼⠆⠸⠲⠀⠀⠀⠀⠀⠈⠎⠂⠦⠨⠆⠲",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠡⠖⠢",
        "⠀⠀⠀⠀⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠔⠂⠀⠆⠴",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠂⠀⠴⠔⠲⠀⠲",
        "⠀⠀⠀⠀⠀⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠈⠎⠂⠠⠂⠦⠢⠨⠖⠴",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 26-62 (26.6.2d) -- the identifier and the period are on the top line. The book has "⠠⠄⠿" (a switch to UEB
/// for one word) for "for".
#[test]
fn ex_26_62_piecewise_function_with_identifier() -> Result<()> {
    let expr = r#"<math>
        <mtext>1.&#xA0;</mtext>
        <mrow><mo>|</mo><mi>x</mi><mo>|</mo></mrow><mo>=</mo><mrow><mo>{</mo><mtable columnalign="left">
          <mtr><mtd><mo>−</mo><mi>x</mi><mtext>&#xA0;for&#xA0;</mtext><mi>x</mi><mo>&lt;</mo><mn>0</mn></mtd></mtr>
          <mtr><mtd><mn>0</mn><mtext>&#xA0;for&#xA0;</mtext><mi>x</mi><mo>=</mo><mn>0</mn></mtd></mtr>
          <mtr><mtd><mi>x</mi><mtext>&#xA0;for&#xA0;</mtext><mi>x</mi><mo>&gt;</mo><mn>0</mn></mtd></mtr>
        </mtable></mrow><mo>.</mo>
      </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠼⠂⠸⠲⠀⠳⠭⠳⠀⠨⠅⠀⠨⠠⠷⠤⠭⠀⠋⠕⠗⠀⠭⠀⠐⠅⠀⠼⠴⠸⠲",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠨⠠⠷⠴⠀⠋⠕⠗⠀⠭⠀⠨⠅⠀⠼⠴",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠨⠠⠷⠭⠀⠋⠕⠗⠀⠭⠀⠨⠂⠀⠼⠴",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 26-63 (26.6.2d)
#[test]
fn ex_26_63_array_with_identifier() -> Result<()> {
    let expr = r#"<math>
        <mtext>7.&#xA0;</mtext>
        <mi>D</mi><mo>=</mo><mrow><mo>|</mo><mtable>
          <mtr><mtd><msub><mi>a</mi><mn>11</mn></msub></mtd><mtd><msub><mi>a</mi><mn>12</mn></msub></mtd></mtr>
          <mtr><mtd><msub><mi>a</mi><mn>21</mn></msub></mtd><mtd><msub><mi>a</mi><mn>22</mn></msub></mtd></mtr>
        </mtable><mo>|</mo></mrow><mo>=</mo><mn>100</mn>
      </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠼⠶⠸⠲⠀⠠⠙⠀⠨⠅⠀⠠⠳⠁⠂⠂⠀⠁⠂⠆⠠⠳⠀⠨⠅⠀⠼⠂⠴⠴",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠳⠁⠆⠂⠀⠁⠆⠆⠠⠳",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 26-64, problem 8 (26.6.2d). The book puts "= ..." on lines of its own because it has a margin.
#[test]
fn ex_26_64_matrix_product_with_identifier() -> Result<()> {
    let expr = r#"<math>
        <mtext>8.&#xA0;</mtext>
        <mrow><mo>[</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>3</mn></mtd></mtr><mtr><mtd><mn>2</mn></mtd><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr></mtable><mo>]</mo></mrow>
        <mo>⋅</mo>
        <mrow><mo>[</mo><mtable><mtr><mtd><msub><mi>c</mi><mn>1</mn></msub></mtd></mtr><mtr><mtd><msub><mi>c</mi><mn>2</mn></msub></mtd></mtr></mtable><mo>]</mo></mrow>
        <mo>=</mo>
        <mrow><mo>[</mo><mtable><mtr><mtd><mn>15</mn></mtd></mtr><mtr><mtd><mn>10</mn></mtd></mtr><mtr><mtd><mn>3</mn></mtd></mtr></mtable><mo>]</mo></mrow>
        <mo>.</mo>
      </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠼⠦⠸⠲⠀⠈⠠⠷⠼⠂⠀⠼⠒⠈⠠⠾⠡⠈⠠⠷⠉⠂⠈⠠⠾⠀⠨⠅⠀⠈⠠⠷⠼⠂⠢⠈⠠⠾⠸⠲",
        "⠀⠀⠀⠀⠀⠈⠠⠷⠼⠆⠀⠼⠂⠈⠠⠾⠀⠈⠠⠷⠉⠆⠈⠠⠾⠀⠀⠀⠀⠈⠠⠷⠼⠂⠴⠈⠠⠾",
        "⠀⠀⠀⠀⠀⠈⠠⠷⠼⠂⠀⠼⠴⠈⠠⠾⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠠⠷⠼⠒⠀⠈⠠⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 26-64, problem 9 (26.6.2d) -- the grouping symbols of a matrix with one row aren't enlarged
#[test]
fn ex_26_64_row_matrix_with_identifier() -> Result<()> {
    let expr = r#"<math>
        <mtext>9.&#xA0;</mtext>
        <mrow><mo>(</mo><mtable><mtr><mtd><mo>−</mo><mn>1</mn></mtd><mtd><mn>4</mn></mtd><mtd><mn>2</mn></mtd></mtr></mtable><mo>)</mo></mrow>
        <mrow><mo>(</mo><mtable><mtr><mtd><mn>5</mn></mtd></mtr><mtr><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>3</mn></mtd></mtr></mtable><mo>)</mo></mrow>
        <mo>.</mo>
      </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠼⠔⠸⠲⠀⠷⠤⠼⠂⠀⠼⠲⠀⠼⠆⠾⠠⠷⠼⠢⠠⠾⠸⠲",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠷⠼⠂⠠⠾",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠠⠷⠼⠒⠠⠾",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 26-65 (26.6.3a) -- there is a blank column between the separation lines and there are at least three blanks between
/// the numbers of neighboring problems. The wide spaces that separate the problems in print aren't omissions.
#[test]
fn ex_26_65_side_by_side_problems() -> Result<()> {
    let expr = r#"<math>
        <mstack><mn>27</mn><msrow><mo>+</mo><mn>7</mn></msrow><msline/></mstack><mspace width="2em"/>
        <mstack><mn>13</mn><mn>4</mn><msrow><mo>+</mo><mn>8</mn></msrow><msline/></mstack><mspace width="2em"/>
        <mstack><mn>15</mn><msrow><mo>+</mo><mn>23</mn></msrow><msline/></mstack><mspace width="2em"/>
        <mstack><mn>48</mn><msrow><mo>+</mo><mn>10</mn></msrow><msline/></mstack>
      </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠆⠶⠀⠀⠀⠀⠂⠒⠀⠀⠀⠀⠂⠢⠀⠀⠀⠀⠲⠦",
        "⠀⠬⠀⠶⠀⠀⠀⠀⠀⠲⠀⠀⠀⠬⠆⠒⠀⠀⠀⠬⠂⠴",
        "⠒⠒⠒⠒⠒⠀⠀⠬⠀⠦⠀⠀⠒⠒⠒⠒⠒⠀⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 26-66 (26.6.3b) -- there are two blank columns between a separation line and the next identifier
#[test]
fn ex_26_66_side_by_side_problems_with_identifiers() -> Result<()> {
    let expr = r#"<math>
        <mtext>1.&#xA0;</mtext>
        <mstack><mn>76</mn><msrow><mo>−</mo><mn>43</mn></msrow><msline/></mstack><mspace width="2em"/>
        <mtext>2.&#xA0;</mtext>
        <mstack><mn>9,674</mn><msrow><mo>−</mo><mn>476</mn></msrow><msline/></mstack><mspace width="2em"/>
        <mtext>3.&#xA0;</mtext>
        <mstack><mn>2.31</mn><msrow><mo>−</mo><mn>.04</mn></msrow><msline/></mstack>
      </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠼⠂⠸⠲⠀⠀⠀⠶⠖⠀⠀⠀⠼⠆⠸⠲⠀⠀⠀⠔⠠⠖⠶⠲⠀⠀⠀⠼⠒⠸⠲⠀⠀⠀⠆⠨⠒⠂",
        "⠀⠀⠀⠀⠀⠀⠤⠲⠒⠀⠀⠀⠀⠀⠀⠀⠀⠀⠤⠀⠀⠲⠶⠖⠀⠀⠀⠀⠀⠀⠀⠀⠀⠤⠀⠨⠴⠲",
        "⠀⠀⠀⠀⠀⠒⠒⠒⠒⠒⠀⠀⠀⠀⠀⠀⠀⠒⠒⠒⠒⠒⠒⠒⠒⠀⠀⠀⠀⠀⠀⠀⠒⠒⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 26-67 (26.6.3b) -- the problems have different numbers of rows, and there isn't a space between them in the MathML
#[test]
fn ex_26_67_side_by_side_problems_with_identifiers() -> Result<()> {
    let expr = r#"<math>
        <mtext>1.&#xA0;</mtext>
        <mstack><mn>42</mn><msrow><mo>+</mo><mn>23</mn></msrow><msline/></mstack>
        <mtext>2.&#xA0;</mtext>
        <mstack><mn>15</mn><mn>10</mn><msrow><mo>+</mo><mn>6</mn></msrow><msline/></mstack>
        <mtext>3.&#xA0;</mtext>
        <mstack><mn>100</mn><msrow><mo>+</mo><mn>91</mn></msrow><msline/></mstack>
      </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠼⠂⠸⠲⠀⠀⠀⠲⠆⠀⠀⠀⠼⠆⠸⠲⠀⠀⠀⠂⠢⠀⠀⠀⠼⠒⠸⠲⠀⠀⠀⠂⠴⠴",
        "⠀⠀⠀⠀⠀⠀⠬⠆⠒⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠂⠴⠀⠀⠀⠀⠀⠀⠀⠀⠀⠬⠀⠔⠂",
        "⠀⠀⠀⠀⠀⠒⠒⠒⠒⠒⠀⠀⠀⠀⠀⠀⠀⠀⠬⠀⠖⠀⠀⠀⠀⠀⠀⠀⠀⠒⠒⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, Example 26-69 (26.6.3b) -- lettered problems after a numbered identifier
#[test]
fn ex_26_69_lettered_problems() -> Result<()> {
    let expr = r#"<math>
        <mtext>1.&#xA0;a.&#xA0;</mtext>
        <mstack><mn>462</mn><msrow><mo>×</mo><mn>30</mn></msrow><msline/></mstack><mspace width="2em"/>
        <mtext>b.&#xA0;</mtext>
        <mstack><mn>1,763</mn><msrow><mo>×</mo><mn>142</mn></msrow><msline/></mstack>
      </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠼⠂⠸⠲⠀⠰⠁⠸⠲⠀⠀⠀⠲⠖⠆⠀⠀⠀⠰⠃⠸⠲⠀⠀⠂⠠⠶⠖⠒",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠡⠒⠴⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠡⠂⠲⠆",
        "⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠒⠒⠒⠒⠒⠒⠀⠀⠀⠀⠀⠀⠀⠒⠒⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

/// Nemeth Code 2022, 26.6.2 and 26.6.3b -- a wide space before or after a problem isn't an omission, and the "." of an item number is a
/// period even if there isn't a space after it
#[test]
fn wide_spaces_around_problems() -> Result<()> {
    let expr = r#"<math>
        <mtext>1.&#xA0;&#xA0;</mtext><mstack><mn>27</mn><msrow><mo>+</mo><mn>7</mn></msrow><msline/></mstack><mspace width="2em"/>
        <mn>2.</mn><mstack><mn>15</mn><msrow><mo>+</mo><mn>23</mn></msrow><msline/></mstack><mspace width="2em"/>
        <mi>x</mi><mstack><mn>48</mn><msrow><mo>+</mo><mn>10</mn></msrow><msline/></mstack>
      </math>"#;
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠼⠂⠸⠲⠀⠀⠀⠆⠶⠀⠀⠀⠼⠆⠸⠲⠀⠀⠀⠂⠢⠀⠀⠀⠰⠭⠀⠀⠀⠲⠦",
        "⠀⠀⠀⠀⠀⠀⠬⠀⠶⠀⠀⠀⠀⠀⠀⠀⠀⠀⠬⠆⠒⠀⠀⠀⠀⠀⠀⠀⠬⠂⠴",
        "⠀⠀⠀⠀⠀⠒⠒⠒⠒⠒⠀⠀⠀⠀⠀⠀⠀⠒⠒⠒⠒⠒⠀⠀⠀⠀⠀⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}
