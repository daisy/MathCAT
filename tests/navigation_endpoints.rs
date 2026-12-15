#![allow(clippy::needless_return)]

mod common;
use anyhow::Result;
use common::init_nav;
use libmathcat::interface::{do_navigate_command, get_navigation_mathml_id, set_navigation_node, set_preference};

fn assert_move(command: &str, id: &str, words: &[&str]) -> Result<()> {
    let speech = do_navigate_command(command)?;
    assert_eq!(get_navigation_mathml_id()?.0, id, "{command}: {speech}");
    for word in words {
        assert!(speech.contains(word), "{command}: expected {word:?} in {speech:?}");
    }
    return Ok(());
}

/// Endpoint reads announce their target and leave the navigation cursor in place.
#[test]
fn endpoint_reads_keep_position() -> Result<()> {
    let mathml = "<math id='root'><mn id='first'>7</mn><mo>+</mo><mfrac id='frac'>
        <mrow><mi id='x'>x</mi><mo id='plus'>+</mo><mi id='y'>y</mi></mrow>
        <mn id='den'>5</mn></mfrac><mo>+</mo><mi id='z'>z</mi></math>";
    init_nav("en", mathml)?;
    for mode in ["Enhanced", "Simple", "Character"] {
        set_preference("NavMode", mode)?;
        set_navigation_node("plus", 0)?;
        for (command, expected) in [
            ("ReadLineStart", "x"), ("ReadLineEnd", "y"),
            ("ReadStart", "7"), ("ReadEnd", "z"), ("ReadCurrent", "plus"),
        ] {
            let speech = do_navigate_command(command)?;
            let position = get_navigation_mathml_id()?;
            anyhow::ensure!(speech.contains(expected) && position == ("plus".to_string(), 0),
                "{mode}/{command}: expected {expected:?}, heard {speech:?} at {position:?}");
            assert!(!speech.contains("move to"), "{command}: {speech}");
        }
    }
    return Ok(());
}

/// Move to the top or bottom of a matrix column without switching columns.
#[test]
fn matrix_column_endpoints() -> Result<()> {
    let mathml = "<math><mo>[</mo><mtable>
        <mtr><mtd><mn id='a'>1</mn></mtd><mtd><mn id='b'>2</mn></mtd></mtr>
        <mtr><mtd><mn id='c'>3</mn></mtd><mtd><mn id='d'>4</mn></mtd></mtr>
        </mtable><mo>]</mo></math>";
    init_nav("en", mathml)?;
    for mode in ["Enhanced", "Simple", "Character"] {
        set_preference("NavMode", mode)?;
        set_navigation_node("b", 0)?;
        assert_move("MoveColumnEnd", "d", &["4"])?;
        assert_move("MoveColumnStart", "b", &["2"])?;
    }
    return Ok(());
}

/// A missing cell in the last row must not silently change columns or move the cursor.
#[test]
fn missing_column_endpoint() -> Result<()> {
    let mathml = "<math><mo>[</mo><mtable>
        <mtr><mtd><mn>1</mn></mtd><mtd><mn id='b'>2</mn></mtd></mtr>
        <mtr><mtd><mn>3</mn></mtd></mtr></mtable><mo>]</mo></math>";
    init_nav("en", mathml)?;
    set_navigation_node("b", 0)?;
    assert_move("MoveColumnEnd", "b", &["nothing in column 2"])?;
    return Ok(());
}

/// Ending a session returns navigation to the expression root, including through Escape.
#[test]
fn exit_and_unimplemented_read_to_key_are_safe() -> Result<()> {
    use libmathcat::interface::do_navigate_keypress;

    init_nav("en", "<math id='root'><mi id='child'>x</mi></math>")?;
    set_navigation_node("child", 0)?;
    for key in [0x24, 0x23] {
        let error = do_navigate_keypress(key, true, true, false, false).unwrap_err();
        assert!(error.to_string().contains("ReadTo"), "{error}");
        assert_eq!(get_navigation_mathml_id()?, ("child".to_string(), 0));
    }
    assert_eq!(do_navigate_command("Exit")?, "");
    assert_eq!(get_navigation_mathml_id()?, ("root".to_string(), 0));
    set_navigation_node("child", 0)?;
    assert_eq!(do_navigate_keypress(0x1b, false, false, false, false)?, "");
    assert_eq!(get_navigation_mathml_id()?, ("root".to_string(), 0));
    return Ok(());
}

/// Character offsets in the current token must not turn endpoint reads into adjacent-character reads.
#[test]
fn endpoint_reads_from_a_digit() -> Result<()> {
    let mathml = "<math><mn>1234</mn><mo>+</mo><mn id='b'>5678</mn><mo>+</mo><mn>9012</mn></math>";
    init_nav("en", mathml)?;
    for mode in ["Enhanced", "Simple", "Character"] {
        set_preference("NavMode", mode)?;
        set_navigation_node("b", 0)?;
        do_navigate_command("ZoomIn")?;
        do_navigate_command("MoveNext")?;
        for (command, expected) in [
            ("ReadStart", "1234"), ("ReadEnd", "9012"), ("ReadLineStart", "1234"), ("ReadLineEnd", "9012"),
        ] {
            assert_eq!(do_navigate_command(command)?, expected, "{mode}/{command}");
            assert_eq!(get_navigation_mathml_id()?, ("b".to_string(), 2));
        }
        assert_move("MoveLastLocation", "b", &["5"])?;
        assert_eq!(get_navigation_mathml_id()?.1, 1);
    }
    return Ok(());
}

/// A local line endpoint in a fraction is relative to that line, not the selected digit.
#[test]
fn fraction_line_reads_from_a_digit() -> Result<()> {
    let mathml = "<math><mfrac><mrow><mn>1234</mn><mo>+</mo><mn id='b'>5678</mn><mo>+</mo><mn>9012</mn></mrow>
                  <mn>3</mn></mfrac></math>";
    init_nav("en", mathml)?;
    set_navigation_node("b", 2)?;
    assert_eq!(do_navigate_command("ReadLineStart")?, "1234");
    assert_eq!(do_navigate_command("ReadLineEnd")?, "9012");
    assert_eq!(get_navigation_mathml_id()?, ("b".to_string(), 2));
    return Ok(());
}

/// Jumping to a shorter cell reads the full cell; undo restores the previous digit and reads it.
#[test]
fn column_jump_does_not_carry_character_offset() -> Result<()> {
    let mathml = "<math><mo>[</mo><mtable>
        <mtr><mtd><mn>11</mn></mtd><mtd><mn id='b'>1234</mn></mtd></mtr>
        <mtr><mtd><mn>55</mn></mtd><mtd><mn id='d'>79</mn></mtd></mtr>
        </mtable><mo>]</mo></math>";
    init_nav("en", mathml)?;
    for mode in ["Enhanced", "Simple", "Character"] {
        set_preference("NavMode", mode)?;
        set_navigation_node("b", 0)?;
        do_navigate_command("ZoomIn")?;
        do_navigate_command("MoveNext")?;
        do_navigate_command("MoveNext")?;
        assert_move("MoveColumnEnd", "d", &["79"])?;
        assert_eq!(get_navigation_mathml_id()?.1, 0);
        assert_move("ReadCurrent", "d", &["79"])?;
        assert_eq!(do_navigate_command("MoveLastLocation")?, "3", "{mode}");
        assert_eq!(get_navigation_mathml_id()?, ("b".to_string(), 3));
    }
    return Ok(());
}

/// A row label does not count as the first data column, even when only one row has a label.
#[test]
fn mixed_labeled_column_endpoints() -> Result<()> {
    let mathml = "<math><mtable>
        <mtr><mtd><mn>11</mn></mtd><mtd><mn id='b'>12</mn></mtd></mtr>
        <mlabeledtr><mtd><mtext id='label'>label</mtext></mtd><mtd><mn>21</mn></mtd><mtd><mn id='d'>22</mn></mtd></mlabeledtr>
        </mtable></math>";
    init_nav("en", mathml)?;
    for mode in ["Enhanced", "Simple", "Character"] {
        set_preference("NavMode", mode)?;
        set_navigation_node("b", 0)?;
        assert_move("MoveColumnEnd", "d", &["column 2", "22"])?;
        assert_move("MoveColumnStart", "b", &["column 2", "12"])?;
        assert_move("MoveCellDown", "d", &["column 2", "22"])?;
        assert_move("MoveCellUp", "b", &["column 2", "12"])?;
        set_navigation_node("label", 0)?;
        let speech = do_navigate_command("MoveColumnStart")?;
        assert!(speech.contains("nothing") && !speech.contains("column 0"), "{mode}: {speech}");
        assert_eq!(get_navigation_mathml_id()?, ("label".to_string(), 0));
    }
    return Ok(());
}
