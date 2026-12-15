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
