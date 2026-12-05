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
fn ueb_entries_follow_columnalign() -> Result<()> {
    // Purpose: UEB entries are placed in their column as the MathML columnalign attrs say (the default is "center").
    // The table's list applies to the columns in order, a row's attr overrides it, and an mtd's attr overrides both.
    let expr = "<math><mrow><mo>(</mo><mtable columnalign='left right'>
        <mtr><mtd><mn>100</mn></mtd><mtd><mn>100</mn></mtd><mtd><mn>100</mn></mtd></mtr>
        <mtr><mtd><mn>2</mn></mtd><mtd><mn>2</mn></mtd><mtd columnalign='left'><mn>2</mn></mtd></mtr>
        <mtr columnalign='center'><mtd><mn>3</mn></mtd><mtd><mn>3</mn></mtd><mtd><mn>3</mn></mtd></mtr>
      </mtable><mo>)</mo></mrow></math>";
    test_braille_spatial("UEB", 40, expr, &[
        "⠠⠐⠣⠼⠁⠚⠚⠀⠼⠁⠚⠚⠀⠼⠁⠚⠚⠠⠐⠜",
        "⠠⠐⠣⠼⠃⠀⠀⠀⠀⠀⠼⠃⠀⠼⠃⠀⠀⠠⠐⠜",
        "⠠⠐⠣⠀⠼⠉⠀⠀⠀⠼⠉⠀⠀⠀⠼⠉⠀⠠⠐⠜",
    ])?;
    return Ok(());
}
