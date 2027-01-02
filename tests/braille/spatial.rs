// Spatial (two-dimensional) braille: the preference, the output format, highlighting, and braille positions.
// https://github.com/daisy/MathCAT/issues/317
// The tests of the layouts themselves are in Nemeth/spatial.rs and UEB/spatial.rs.
use crate::common::*;
use anyhow::Result;

/// A 2x2 matrix with ids so that nodes can be highlighted and found. The braille entries in the second column have
/// different widths, so the first row is padded.
const MATRIX: &str = "<math id='math'><mrow id='mrow'><mo id='open'>[</mo><mtable id='table'>
    <mtr id='r1'><mtd id='c11'><mn id='n11'>1</mn></mtd><mtd id='c12'><mn id='n12'>2</mn></mtd></mtr>
    <mtr id='r2'><mtd id='c21'><mn id='n21'>3</mn></mtd><mtd id='c22'><mn id='n22'>40</mn></mtd></mtr>
  </mtable><mo id='close'>]</mo></mrow></math>";

/// The Nemeth spatial braille for MATRIX: line 1 is 12 cells, so line 2 starts at position 13 (after the '\n').
const MATRIX_LINE_1: &str = "⠈⠠⠷⠼⠂⠀⠼⠆⠀⠈⠠⠾";
const MATRIX_LINE_2: &str = "⠈⠠⠷⠼⠒⠀⠼⠲⠴⠈⠠⠾";

fn set_up(line_length: &str, highlight: &str) -> Result<()> {
    set_rules_dir(abs_rules_dir_path())?;
    set_preference("DecimalSeparator", "Auto")?;
    set_preference("BrailleCode", "Nemeth")?;
    set_preference("BrailleNavHighlight", highlight)?;
    set_preference("BrailleLineLength", line_length)?;
    set_mathml(MATRIX)?;
    return Ok(());
}

#[test]
fn line_length_zero_is_linear() -> Result<()> {
    // Purpose: with the default line length (0), the braille is one line (the existing linear Nemeth matrix braille).
    set_up("0", "Off")?;
    let braille = get_braille("")?;
    assert!(!braille.contains('\n'), "linear braille has a line break: {braille}");
    assert_eq!(braille, "⠠⠈⠷⠼⠂⠀⠼⠆⠀⣍⠒⠀⠼⠲⠴⠠⠈⠾");
    return Ok(());
}

#[test]
fn line_length_must_be_a_number() -> Result<()> {
    // Purpose: BrailleLineLength only accepts a non-negative integer.
    set_rules_dir(abs_rules_dir_path())?;
    assert!(set_preference("BrailleLineLength", "wide").is_err());
    assert!(set_preference("BrailleLineLength", "-3").is_err());
    set_preference("BrailleLineLength", "32")?;
    assert_eq!(get_preference("BrailleLineLength")?, "32");
    set_preference("BrailleLineLength", "0")?;
    return Ok(());
}

#[test]
fn lines_are_separated_by_newlines() -> Result<()> {
    // Purpose: with a line length, the matrix is laid out on two lines separated by '\n'.
    set_up("40", "Off")?;
    assert_eq!(get_braille("")?, format!("{MATRIX_LINE_1}\n{MATRIX_LINE_2}"));
    return Ok(());
}

#[test]
fn highlight_entry_on_second_line() -> Result<()> {
    // Purpose: highlighting an entry in the second row adds dots 7 and 8 to just that entry (including its numeric
    // indicator), and nothing on the first line.
    set_up("40", "All")?;
    assert_eq!(get_braille("n21")?, format!("{MATRIX_LINE_1}\n⠈⠠⠷⣼⣒⠀⠼⠲⠴⠈⠠⠾"));
    return Ok(());
}

#[test]
fn braille_position_counts_newline() -> Result<()> {
    // Purpose: the braille position of an entry on the second line counts the '\n' as one character.
    set_up("40", "EndPoints")?;
    set_navigation_node("n21", 0)?;
    assert_eq!(get_braille_position()?, (16, 18));
    return Ok(());
}

#[test]
fn braille_position_to_node_on_second_line() -> Result<()> {
    // Purpose: routing a braille position on the second line finds the entry there.
    set_up("40", "EndPoints")?;
    let found = get_navigation_node_from_braille_position(16)?;
    anyhow::ensure!(found == ("n21".to_string(), 0), "position 16: found {found:?}");
    let found = get_navigation_node_from_braille_position(21)?;
    anyhow::ensure!(found.0 == "n22", "position 21: found {found:?}");
    return Ok(());
}

#[test]
fn braille_position_to_node_in_system() -> Result<()> {
    // Purpose: routing works in a system of equations, whose rows are cleaned up as a whole and then split into cells.
    // The braille is "⠨⠠⠷⠭⠬⠽⠀⠨⠅⠀⠼⠆" and "⠨⠠⠷⠵⠀⠨⠅⠀⠼⠒⠴", so line 2 starts at position 13 (after the '\n').
    let expr = "<math><mrow><mo>{</mo><mtable columnalign='right left'>
        <mtr><mtd><mi id='x'>x</mi><mo>+</mo><mi id='y'>y</mi></mtd><mtd><mo>=</mo><mn id='n2'>2</mn></mtd></mtr>
        <mtr><mtd><mi id='z'>z</mi></mtd><mtd><mo>=</mo><mn id='n30'>30</mn></mtd></mtr></mtable></mrow></math>";
    set_up("40", "EndPoints")?;
    set_mathml(expr)?;
    for (position, id) in [(3, "x"), (5, "y"), (11, "n2"), (16, "z"), (22, "n30")] {
        let found = get_navigation_node_from_braille_position(position)?;
        anyhow::ensure!(found.0 == id, "position {position}: found {found:?} instead of {id}");
    }
    return Ok(());
}

#[test]
fn braille_position_to_node_in_table() -> Result<()> {
    // Purpose: routing works in a table, and it doesn't fail on the separation line, which isn't part of the MathML.
    // The lines are "⠰⠭⠀⠀⠀⠰⠽", "⠐⠒⠒⠀⠀⠐⠒" (starts at position 8), and "⠼⠂⠆⠀⠀⠼⠢" (starts at position 16).
    let expr = "<math><mtable rowlines='solid'>
        <mtr><mtd><mi id='x'>x</mi></mtd><mtd><mi id='y'>y</mi></mtd></mtr>
        <mtr><mtd><mn id='n12'>12</mn></mtd><mtd><mn id='n5'>5</mn></mtd></mtr></mtable></math>";
    set_up("40", "EndPoints")?;
    set_mathml(expr)?;
    for (position, id) in [(1, "x"), (6, "y"), (17, "n12"), (22, "n5")] {
        let found = get_navigation_node_from_braille_position(position)?;
        anyhow::ensure!(found.0 == id, "position {position}: found {found:?} instead of {id}");
    }
    get_navigation_node_from_braille_position(9)?;
    return Ok(());
}

#[test]
fn ueb_columns_are_left_adjusted() -> Result<()> {
    // Purpose: the columns of a UEB matrix are left adjusted whatever the MathML columnalign attrs say (GTM 15.2).
    let expr = "<math><mrow><mo>(</mo><mtable columnalign='left right'>
        <mtr><mtd><mn>100</mn></mtd><mtd><mn>100</mn></mtd><mtd><mn>100</mn></mtd></mtr>
        <mtr><mtd><mn>2</mn></mtd><mtd><mn>2</mn></mtd><mtd columnalign='left'><mn>2</mn></mtd></mtr>
        <mtr columnalign='center'><mtd><mn>3</mn></mtd><mtd><mn>3</mn></mtd><mtd><mn>3</mn></mtd></mtr>
      </mtable><mo>)</mo></mrow></math>";
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠐⠣⠼⠁⠚⠚⠀⠼⠁⠚⠚⠀⠼⠁⠚⠚⠠⠐⠜",
        "⠠⠐⠣⠼⠃⠀⠀⠀⠼⠃⠀⠀⠀⠼⠃⠀⠀⠠⠐⠜",
        "⠠⠐⠣⠼⠉⠀⠀⠀⠼⠉⠀⠀⠀⠼⠉⠀⠀⠠⠐⠜",
    ])?;
    return Ok(());
}

#[test]
fn ueb_entries_aligned_on_decimal_point() -> Result<()> {
    // Purpose: columnalign="decimalpoint" (not a valid value, but clearly what the author wants) lines up the decimal points
    // of the numbers in the column; a whole number has an implied decimal point after it; a minus sign stays in front.
    let expr = "<math><mrow><mo>(</mo><mtable columnalign='decimalpoint'>
        <mtr><mtd><mn>12.5</mn></mtd></mtr>
        <mtr><mtd><mn>3.25</mn></mtd></mtr>
        <mtr><mtd><mo>-</mo><mn>100</mn></mtd></mtr>
      </mtable><mo>)</mo></mrow></math>";
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠐⠣⠀⠀⠀⠼⠁⠃⠲⠑⠀⠠⠐⠜",
        "⠠⠐⠣⠀⠀⠀⠀⠼⠉⠲⠃⠑⠠⠐⠜",
        "⠠⠐⠣⠐⠤⠼⠁⠚⠚⠀⠀⠀⠠⠐⠜",
    ])?;
    // the minus sign of a short number is right before it, not in a column of its own as it is if the entries are left justified
    let expr = "<math><mrow><mo>(</mo><mtable columnalign='decimalpoint'>
        <mtr><mtd><mo>-</mo><mn>3.25</mn></mtd></mtr>
        <mtr><mtd><mn>1000</mn></mtd></mtr>
      </mtable><mo>)</mo></mrow></math>";
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠐⠣⠀⠐⠤⠼⠉⠲⠃⠑⠠⠐⠜",
        "⠠⠐⠣⠼⠁⠚⠚⠚⠀⠀⠀⠠⠐⠜",
    ])?;
    return Ok(());
}

#[test]
fn mstack_is_spatial_with_linear_line_length() -> Result<()> {
    // Purpose: an mstack has no linear form, so it is laid out spatially even when BrailleLineLength is 0.
    let expr = "<math><mstack><mn>12</mn><msrow><mo>+</mo><mn>3</mn></msrow><msline/><mn>15</mn></mstack></math>";
    test_braille_spatial("Nemeth", 0, expr, &[
        "⠀⠀⠂⠆",
        "⠀⠬⠀⠒",
        "⠒⠒⠒⠒⠒",
        "⠀⠀⠂⠢",
    ])?;
    return Ok(());
}

#[test]
fn nested_mstack_is_not_supported() -> Result<()> {
    // Purpose: an mstack inside other notation (here, a fraction) isn't laid out spatially (yet), so the
    // "not supported" message is used.
    let expr = "<math><mfrac><mstack><mn>12</mn><msrow><mo>+</mo><mn>3</mn></msrow><msline/></mstack><mn>2</mn></mfrac></math>";
    test_braille_spatial("UEB", 40, expr, &[
        "⠰⠷⠠⠑⠇⠑⠰⠞⠜⠽⠀⠍⠁⠹⠀⠢⠉⠨⠞⠻⠫⠀⠃⠥⠞⠀⠝⠕⠞⠀⠎⠥⠏⠏⠕⠗⠞⠫⠨⠌⠼⠃⠾",
    ])?;
    return Ok(());
}

#[test]
fn ueb_mstack_numeric_indicator_columns() -> Result<()> {
    // Purpose: with a numeric indicator for each number (no numeric passage), the indicators are lined up in a column left
    // of the numbers, and the sign is left of that column (GTM 4.1.1); the line is under the sign too (for now -- see
    // layout_stack).
    let expr = "<math><mstack><mn>456</mn><msrow><mo>+</mo><mn>34</mn></msrow><msline/><mn>490</mn></mstack></math>";
    test_braille_spatial_prefs("UEB", 40, vec![("UEB_UseSpatialNumericPassage", "false")], expr, &[
        "⠀⠀⠼⠙⠑⠋",
        "⠐⠖⠼⠀⠉⠙",
        "⠐⠒⠒⠒⠒⠒",
        "⠀⠀⠼⠙⠊⠚",
    ])?;
    return Ok(());
}

#[test]
fn ueb_mstack_row_without_number() -> Result<()> {
    // Purpose: only the rows that have a number have a numeric indicator. The rows above and below the line each have their own column for
    // the indicators (see add_number_indicators). "x" is standing alone, so its column is two cells wide.
    let expr = "<math><mstack stackalign='right'><mi>x</mi><msrow><mo>+</mo><mn>3</mn></msrow><msline/><mn>5</mn></mstack></math>";
    test_braille_spatial_prefs("UEB", 40, vec![("UEB_UseSpatialNumericPassage", "false")], expr, &[
        "⠀⠀⠀⠰⠭",
        "⠐⠖⠼⠀⠉",
        "⠐⠒⠒⠒⠒",
        "⠀⠀⠀⠼⠑",
    ])?;
    return Ok(());
}

#[test]
fn ueb_mstack_numeric_passage() -> Result<()> {
    // Purpose: by default (UseSpatialNumericPassage), the numeric passage indicator and terminator are on lines of their
    // own and the arrangement is indented two cells (GTM 4.1.1, BANA 2026 Example 6-1).
    let expr = "<math><mstack><mn>456</mn><msrow><mo>+</mo><mn>34</mn></msrow><msline/><mn>490</mn></mstack></math>";
    test_braille_spatial("UEB", 40, expr, &[
        "⠼⠼",
        "⠀⠀⠀⠀⠙⠑⠋",
        "⠀⠀⠐⠖⠀⠉⠙",
        "⠀⠀⠐⠒⠒⠒⠒",
        "⠀⠀⠀⠀⠙⠊⠚",
        "⠼⠄",
    ])?;
    return Ok(());
}

#[test]
fn mstack_rows_without_digits() -> Result<()> {
    // Purpose: terms without digits are lined up with the like terms in the other rows. Canonicalization doesn't pad these rows with blanks;
    // it says how far from the right edge they are ('position'). The sign is just left of the leftmost column above the line (NC 25.3.3).
    let expr = "<math><mstack stackalign='right'>
        <msrow><mi>x</mi><mo>+</mo><mi>y</mi></msrow>
        <msrow><mo>+</mo><mi>x</mi><mo>−</mo><mi>y</mi></msrow>
        <msline/>
        <msrow><mn>2</mn><mi>x</mi><none/><none/></msrow></mstack></math>";
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠭⠬⠽",
        "⠀⠬⠭⠤⠽",
        "⠒⠒⠒⠒⠒⠒",
        "⠀⠆⠭",
    ])?;
    let expr = "<math><mstack stackalign='right'>
        <msrow><mi>x</mi><mo>+</mo><mn>3</mn></msrow>
        <msrow position='2'><mi>y</mi></msrow>
        <msline/></mstack></math>";
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠭⠬⠒",
        "⠀⠽",
        "⠒⠒⠒⠒⠒",
    ])?;
    return Ok(());
}

#[test]
fn mstack_line_with_position_but_no_length() -> Result<()> {
    // Purpose: a line without a length covers the whole stack, even if it has a position, so the answer's last digit is
    // still part of the arrangement (it isn't moved after the row as if it were outside the line).
    let expr = "<math><mstack><mn>12</mn><msrow><mo>+</mo><mn>3</mn></msrow><msline position='1'/><mn>15</mn></mstack></math>";
    test_braille_spatial("Nemeth", 40, expr, &[
        "⠀⠀⠂⠆",
        "⠀⠬⠀⠒",
        "⠒⠒⠒⠒⠒",
        "⠀⠀⠂⠢",
    ])?;
    return Ok(());
}
