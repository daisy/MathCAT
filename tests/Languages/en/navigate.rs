//! Navigation ZoomIn speech vs NavigationParts and intent fixity.
//!
//! Uses only real intents / MathML from `definitions.yaml` and `Rules/Intent/*.yaml`
//! (same shapes as other en language tests). Fixities covered are those that actually
//! appear there: prefix, infix, postfix, function, silent, nofix.

use crate::common::*;
use anyhow::Result;

fn assert_zoom_in(command: &str, mathml: &str, expected: &str) -> Result<()> {
    return assert_nav_sequence("en", mathml, &[command], &[expected]);
}

// --- Intents in NavigationParts (prefix, infix, function, silent; no postfix/nofix) ---

#[test]
fn overview_table_size() -> Result<()> {
    // Rows are the children of mtable; columns are the cells of the first row (#961).
    let expr = "<math><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>\
                <mtr><mtd><mn>4</mn></mtd><mtd><mn>5</mn></mtd><mtd><mn>6</mn></mtd></mtr></mtable></math>";
    init_nav("en", expr)?;
    assert_eq!(get_overview_text()?.split_whitespace().collect::<Vec<_>>().join(" "), "the 2 by 3 table");
    // A row label is not a column.
    let expr = "<math><mtable><mlabeledtr><mtd><mtext>(1)</mtext></mtd><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mlabeledtr>\
                <mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr></mtable></math>";
    init_nav("en", expr)?;
    assert_eq!(get_overview_text()?.split_whitespace().collect::<Vec<_>>().join(" "), "the 2 by 2 table");
    Ok(())
}

#[test]
fn parts_prefix_logarithm_with_base() -> Result<()> {
    // Intent/general.yaml log-with-base → logarithm-with-base:prefix; parts "base"
    let expr = r#"
      <math>
        <msub id="log">
          <mi>log</mi>
          <mi id="b">b</mi>
        </msub>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom in; in base; b")
}

#[test]
fn parts_infix_power() -> Result<()> {
    // power:infix; parts "base; exponent"
    let expr = r#"
      <math>
        <msup id="pow">
          <mi id="base">x</mi>
          <mn id="exp">2</mn>
        </msup>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom in; in base; x")
}

#[test]
fn parts_infix_indexed_by() -> Result<()> {
    // indexed-by:infix; parts "base; subscript"
    let expr = r#"
      <math>
        <msub id="sub">
          <mi id="base">x</mi>
          <mn id="i">1</mn>
        </msub>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom in; in base; x")
}

#[test]
fn parts_function_fraction() -> Result<()> {
    // fraction (from mfrac); parts "numerator; denominator"
    let expr = r#"
      <math>
        <mfrac id="frac">
          <mn id="num">1</mn>
          <mn id="den">2</mn>
        </mfrac>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom in; in numerator; 1")
}

#[test]
fn parts_function_square_root() -> Result<()> {
    // square-root:function; parts "root"
    let expr = r#"
      <math>
        <msqrt id="root">
          <mi id="x">x</mi>
        </msqrt>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom in; in root; x")
}

#[test]
fn parts_silent_skip_super() -> Result<()> {
    // skip-super:silent (degree); parts "base; superscript"
    let expr = r#"
      <math>
        <msup id="deg">
          <mi id="base">x</mi>
          <mo id="deg-mark">°</mo>
        </msup>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom in; in base; x")
}

// --- Intents not in NavigationParts ---

#[test]
fn no_parts_prefix_unary_minus() -> Result<()> {
    // minus:prefix (Intent/general.yaml positive-or-negative) drops the "-": zoom in lands on it (issue #997)
    let expr = r#"
      <math>
        <mrow id="neg">
          <mo>-</mo>
          <mi id="b">b</mi>
        </mrow>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom in; negative")
}

#[test]
fn no_parts_prefix_limit() -> Result<()> {
    // limit:prefix — silent "in"
    let expr = r#"
      <math>
        <mrow intent="limit:prefix($x)" id="lim">
          <mi arg="x" id="x">x</mi>
        </mrow>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom in; x")
}

#[test]
fn no_parts_prefix_vector() -> Result<()> {
    // vector:prefix from mover + arrow
    let expr = r#"
      <math>
        <mover id="vec">
          <mi id="v">v</mi>
          <mo>→</mo>
        </mover>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom in; v")
}

#[test]
fn no_parts_infix_binomial() -> Result<()> {
    // binomial:infix (choose); no NavigationParts → "in part 1"
    let expr = r#"
      <math>
        <mrow id="bin">
          <mo>(</mo>
          <mfrac linethickness="0" id="choose">
            <mn id="n">7</mn>
            <mn id="k">3</mn>
          </mfrac>
          <mo>)</mo>
        </mrow>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom in; in part 1; 7")
}

#[test]
fn no_parts_postfix_transpose() -> Result<()> {
    // transpose:postfix — not prefix, so still announces "in …"
    let expr = r#"
      <math>
        <msup id="tr">
          <mi id="m">M</mi>
          <mi>T</mi>
        </msup>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom in; in transpose; cap m")
}

#[test]
fn no_parts_function_absolute_value() -> Result<()> {
    // absolute-value:function
    let expr = r#"
      <math>
        <mrow id="abs">
          <mo>|</mo>
          <mi id="x">x</mi>
          <mo>|</mo>
        </mrow>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom in; in the absolute value; x")
}

#[test]
fn no_parts_silent_modified_variable() -> Result<()> {
    // modified-variable:silent (x-hat) — no NavigationParts → silent "in"
    let expr = r#"
      <math>
        <mover id="hat">
          <mi id="x">x</mi>
          <mo>^</mo>
        </mover>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom in; x")
}

#[test]
fn no_parts_nofix_set_of_reals() -> Result<()> {
    // set-of-reals:nofix — leaf
    let expr = r#"
      <math>
        <mi intent="set-of-reals:nofix" id="r">R</mi>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoomed in all of the way; set of all real numbers")
}

// --- No intent= attribute (native MathML only; may still be inferred) ---

#[test]
fn no_intent_sum_mrow() -> Result<()> {
    let expr = r#"
      <math>
        <mrow id="sum">
          <mi id="x">x</mi>
          <mo>+</mo>
          <mi id="y">y</mi>
        </mrow>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom in; x")
}

#[test]
fn no_intent_times_mrow() -> Result<()> {
    let expr = r#"
      <math>
        <mrow id="prod">
          <mn id="two">2</mn>
          <mo>&#x2062;</mo>
          <mi id="a">a</mi>
        </mrow>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom in; 2")
}

#[test]
fn no_intent_mi() -> Result<()> {
    let expr = r#"
      <math>
        <mi id="x">x</mi>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoomed in all of the way; x")
}

/// In a system of equations, each row is one equation and it is parsed as one (the cells are pieces of the equation):
/// zooming in goes through the structure of the equation (e.g., its left side "x minus 3 y"), the edges say which equation
/// it is, and zooming out goes back to the equation.
#[test]
fn system_of_equations_row() -> Result<()> {
    let expr = r#"<math><mtable columnalign="right left right center right">
      <mtr><mtd><mi>x</mi></mtd><mtd><mo>&#x2212;</mo></mtd><mtd><mn>3</mn><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>5</mn></mtd></mtr>
      <mtr><mtd><mn>2</mn><mi>x</mi></mtd><mtd><mo>+</mo></mtd><mtd><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>1</mn></mtd></mtr>
    </mtable></math>"#;
    return assert_nav_sequence("en", expr,
        &["ZoomIn", "ZoomIn", "ZoomIn", "MoveNext", "MoveNext", "ZoomOut", "MoveNext", "MoveNext", "MoveNext",
          "ZoomOut", "MoveNext", "ZoomIn", "ZoomIn", "MovePrevious"],
        &["zoom in; equation 1; x minus 3 y, is equal to 5", "zoom in; x minus 3 y", "zoom in; x", "move right; minus",
          "move right; 3 y", "zoom out; x minus 3 y", "move right; is equal to", "move right; 5",
          "cannot move right; end of equation 1", "zoom out; equation 1; x minus 3 y, is equal to 5",
          "move right; equation 2; 2 x plus y, is equal to 1", "zoom in; 2 x plus y", "zoom in; 2 x",
          "cannot move left; start of equation 2"]);
}

/// In a system of equations, there are no columns to move along in an equation: moving up or down a cell goes to the
/// equation above or below, moving left or right a cell can't be done, and reading the current cell says which equation it is.
/// Moving to the start or end of the line stays in the equation.
#[test]
fn system_of_equations_cells() -> Result<()> {
    let expr = r#"<math><mtable columnalign="right left right center right">
      <mtr><mtd><mi>x</mi></mtd><mtd><mo>&#x2212;</mo></mtd><mtd><mn>3</mn><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>5</mn></mtd></mtr>
      <mtr><mtd><mn>2</mn><mi>x</mi></mtd><mtd><mo>+</mo></mtd><mtd><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>1</mn></mtd></mtr>
    </mtable></math>"#;
    return assert_nav_sequence("en", expr,
        &["ZoomIn", "ZoomIn", "ZoomIn", "MoveCellNext", "ReadCellCurrent", "MoveLineEnd", "MoveLineStart", "MoveCellDown",
          "MoveCellDown", "MoveCellUp", "MoveStart", "MoveEnd"],
        &["zoom in; equation 1; x minus 3 y, is equal to 5", "zoom in; x minus 3 y", "zoom in; x",
          "cannot move right; no next column", "read current entry; equation 1, x", "move to end of line; 5",
          "move to start of line; x minus 3 y", "move down; equation 2; 2 x plus y, is equal to 1",
          "cannot move down; no next row", "move up; equation 1; x minus 3 y, is equal to 5",
          "move to start of math; x minus 3 y", "move to end of math; 1"]);
}

// A leading or trailing invisible operator (e.g., U+2063 added by a converter) says nothing:
// zooming in or moving to the start/end goes on to what is next to it, and a run of silent nodes
// doesn't stop navigation (it used to say nothing or give "Navigation exceeded limit ...").
fn assert_nav_sequence_mode(mode: &str, mathml: &str, commands: &[&str], expected: &[&str]) -> Result<()> {
    init_nav("en", mathml)?;
    libmathcat::interface::set_preference("NavMode", mode)?;
    for (command, expected) in commands.iter().zip(expected) {
        let speech = libmathcat::interface::do_navigate_command(command)?;
        assert_eq!(*expected, speech.trim_end_matches([' ', ',', ';']), "{mode}: command '{command}'");
    }
    return Ok(());
}

#[test]
fn leading_invisible_separator_navigation() -> anyhow::Result<()> {
    let mathml = r#"<math><mo intent=":silent">&#x2063;</mo><mi>x</mi><mo>+</mo><mn>1</mn></math>"#;
    assert_nav_sequence_mode("Enhanced", mathml,
        &["ZoomIn", "ZoomIn", "MoveNext", "MoveEnd", "MoveStart"],
        &["zoom in; x plus 1", "zoom in; x", "move right; plus", "move to end of math; x plus 1", "move to start of math; x plus 1"])?;
    assert_nav_sequence_mode("Simple", mathml,
        &["ZoomIn", "ZoomIn", "MoveNext", "MoveEnd", "MoveStart"],
        &["zoom in; x", "zoomed in all of the way; x", "move right; plus", "move to end of math; 1", "move to start of math; x"])?;
    assert_nav_sequence_mode("Character", mathml,
        &["ZoomIn", "ZoomIn", "MoveNext", "MoveEnd", "MoveStart"],
        &["zoom in; x", "zoomed in all of the way; x", "move right; plus", "move to end of math; 1", "move to start of math; x"])?;
    return Ok(());
}

#[test]
fn trailing_invisible_separator_navigation() -> anyhow::Result<()> {
    let mathml = r#"<math><mi>x</mi><mo>+</mo><mn>1</mn><mo intent=":silent">&#x2063;</mo></math>"#;
    assert_nav_sequence_mode("Enhanced", mathml,
        &["ZoomInAll", "MoveEnd", "MovePrevious", "MoveStart"],
        &["zoomed in all of the way; x", "move to end of math; x plus 1", "cannot move left; start of math", "move to start of math; x plus 1"])?;
    assert_nav_sequence_mode("Simple", mathml,
        &["ZoomInAll", "MoveEnd", "MovePrevious", "MoveStart"],
        &["zoomed in all of the way; x", "move to end of math; 1", "move left; plus", "move to start of math; x"])?;
    assert_nav_sequence_mode("Character", mathml,
        &["ZoomInAll", "MoveEnd", "MovePrevious", "MoveStart"],
        &["zoomed in all of the way; x", "move to end of math; 1", "move left; plus", "move to start of math; x"])?;
    return Ok(());
}


// From the spanish-mathml-intent test PDFs: many silent nodes in a row (it used to give
// "Navigation exceeded limit of number of times no speech generated" in Simple mode).
// Nothing says anything (intent="_-" drops the 6), so there is nothing to zoom into or move to.
#[test]
fn all_silent_navigation() -> anyhow::Result<()> {
    let mathml = r#"<math><mi intent=":silent">D</mi><mo intent=":silent">(</mo><mrow intent="_-"><mn>6</mn></mrow><mo intent=":silent">)</mo></math>"#;
    for mode in ["Enhanced", "Simple"] {
        assert_nav_sequence_mode(mode, mathml,
            &["ZoomIn", "MoveNext", "MovePrevious", "ZoomInAll", "MoveEnd"],
            &["zoomed in all of the way", "cannot move right; end of math", "cannot move left; start of math",
              "zoomed in all of the way", "move to end of math"])?;
    }
    return Ok(());
}


// --- Start/end reads, column start/end, Exit, ReadTo (from #1280) ---

fn assert_endpoint_move(command: &str, id: &str, words: &[&str]) -> Result<()> {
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
        assert_endpoint_move("MoveColumnEnd", "d", &["4"])?;
        assert_endpoint_move("MoveColumnStart", "b", &["2"])?;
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
    assert_endpoint_move("MoveColumnEnd", "b", &["nothing in column 2"])?;
    return Ok(());
}

/// Ending a session (Exit, or the Escape key) returns navigation to the expression root but keeps the placemarkers.
/// Ctrl+Shift+Home/End (ReadTo) is not implemented: it gives an error and does not move.
#[test]
fn exit_and_unimplemented_read_to_key_are_safe() -> Result<()> {
    init_nav("en", "<math id='root'><mi id='child'>x</mi></math>")?;
    set_navigation_node("child", 0)?;
    for key in [0x24, 0x23] {
        let error = do_navigate_keypress(key, true, true, false, false).unwrap_err();
        assert!(error.to_string().contains("ReadTo"), "{error}");
        assert_eq!(get_navigation_mathml_id()?, ("child".to_string(), 0));
    }
    do_navigate_command("SetPlacemarker1")?;
    assert_eq!(do_navigate_command("Exit")?, "");
    assert_eq!(get_navigation_mathml_id()?, ("root".to_string(), 0));
    do_navigate_command("MoveTo1")?;
    assert_eq!(get_navigation_mathml_id()?, ("child".to_string(), 0));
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
        assert_endpoint_move("MoveLastLocation", "b", &["5"])?;
        assert_eq!(get_navigation_mathml_id()?.1, 1);
    }
    return Ok(());
}

/// Offset zero selects the whole number. Speech and UEB should agree on each one-based digit.
#[test]
fn speech_and_braille_select_the_same_digit() -> Result<()> {
    init_nav("en", "<math><mn id='n'>123</mn></math>")?;
    set_preference("NavVerbosity", "Medium")?;
    set_preference("BrailleCode", "UEB")?;
    for (offset, speech, braille) in [(0, "123", "⠼⠁⠃⠉"), (1, "1", "⠼⠁"), (2, "2", "⠼⠃"), (3, "3", "⠼⠉")] {
        set_navigation_node("n", offset)?;
        assert_eq!(do_navigate_command("ReadCurrent")?, speech, "offset {offset}");
        assert_eq!(get_navigation_braille()?, braille, "offset {offset}");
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
        assert_endpoint_move("MoveColumnEnd", "d", &["79"])?;
        assert_eq!(get_navigation_mathml_id()?.1, 0);
        assert_endpoint_move("ReadCurrent", "d", &["79"])?;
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
        assert_endpoint_move("MoveColumnEnd", "d", &["column 2", "22"])?;
        assert_endpoint_move("MoveColumnStart", "b", &["column 2", "12"])?;
        assert_endpoint_move("MoveCellDown", "d", &["column 2", "22"])?;
        assert_endpoint_move("MoveCellUp", "b", &["column 2", "12"])?;
        set_navigation_node("label", 0)?;
        let speech = do_navigate_command("MoveColumnStart")?;
        assert!(speech.contains("nothing") && !speech.contains("column 0"), "{mode}: {speech}");
        assert_eq!(get_navigation_mathml_id()?, ("label".to_string(), 0));
    }
    return Ok(());
}

#[test]
fn congruence_modulo_parts() -> Result<()> {
    // "a ≡ b (mod n)" has two parts: the relation and "mod n" (the modulus is spoken with "mod", not by itself)
    let expr = "<math><mn>5</mn><mi>x</mi><mo>+</mo><mn>1</mn><mo>≡</mo><mn>13</mn><mo>(</mo><mi>mod</mi><mn>26</mn><mo>)</mo></math>";
    return assert_nav_sequence("en", expr,
        &["ZoomIn", "MoveNext", "ZoomIn", "MoveNext", "ZoomOut"],
        &["zoom in; in part 1; 5 x plus 1, is congruent to 13", "move right; in part 2; mod 26",
          "zoom in; mod", "move right; 26", "zoom out; mod 26"]);
}

/// Issue #1317: a placemarker set in one expression was kept when a new expression was loaded. Its id isn't in the
/// new expression, so MoveTo0 said only "move to placeholder 0", and the next command gave an internal error.
/// Loading a new expression now clears the placemarkers, so MoveTo0 acts as it does for a placemarker never set.
#[test]
fn placemarker_cleared_by_new_expression() -> Result<()> {
    assert_nav_sequence("en", "<math><mi>x</mi><mo>+</mo><mi>y</mi></math>",
        &["ZoomIn", "SetPlacemarker0"], &["zoom in; x", "set placeholder 0; x"])?;
    return assert_nav_sequence("en", "<math><mi>a</mi><mo>-</mo><mi>b</mi></math>",
        &["MoveTo0", "MoveNext"], &["move to placeholder 0", "cannot move right; end of math"]);
}

// --- Nodes that intent makes (not in the MathML) ---

/// Run `test` and report an assert that fails in it (MathCAT's panic handler would otherwise hide it).
fn run_nav_test(test: impl FnOnce() -> Result<()>) -> Result<()> {
    init_panic_handler();
    return report_any_panic(std::panic::catch_unwind(std::panic::AssertUnwindSafe(test)));
}

/// Run `command` and check the speech and the navigation position (id and offset).
fn assert_nav_position(command: &str, speech: &str, id: &str, offset: usize) -> Result<()> {
    let heard = do_navigate_command(command)?;
    assert_eq!(speech, heard.trim_end_matches([' ', ',', ';']), "command '{command}'");
    assert_eq!(get_navigation_mathml_id()?, (id.to_string(), offset), "command '{command}': {heard}");
    return Ok(());
}

/// A node that intent makes has the id of the MathML element it came from and a data-id-offset (1, 2, ...) to tell
/// them apart: msubsup is power(indexed-by(v, 0), x), so the base v₀ (indexed-by) has the msubsup's id and offset 1.
/// Its braille is the msubsup's (that's the MathML element with the id), and moving on from it doesn't keep the offset.
#[test]
fn intent_made_node_has_source_id() -> Result<()> {
    return run_nav_test(|| {
        init_nav("en", "<math id='m'><msubsup id='s'><mi id='v'>v</mi><mn id='zero'>0</mn><mi id='x'>x</mi></msubsup></math>")?;
        set_preference("BrailleCode", "Nemeth")?;
        assert_nav_position("ZoomIn", "zoom in; in base; v sub 0", "s", 1)?;
        assert_eq!(get_navigation_braille()?, "⠧⠴⠘⠭");
        assert_eq!(get_braille_position()?, (0, 4));
        // the MathML for it is the intent node: there isn't any in the MathML
        let (nav_mathml, _) = get_navigation_mathml()?;
        assert!(nav_mathml.contains("indexed-by") && nav_mathml.contains("data-id-offset='1'"), "{nav_mathml}");
        assert_nav_position("SetPlacemarker1", "set placeholder 1; v sub 0", "s", 1)?;
        assert_nav_position("MoveNext", "move right; in exponent; x", "x", 0)?;
        assert_nav_position("MoveTo1", "move to placeholder 1; v sub 0", "s", 1)?;
        assert_nav_position("ZoomOut", "zoom out; out of base; v sub 0, to the x-th", "s", 0)?;
        return Ok(());
    });
}

/// In the intent tree, nodes that intent made from the same element have the same id. get_navigation_mathml returns the
/// intent node for a node that intent made: an id is used only once in it, so it doesn't have duplicate ids.
/// Here g(h(a)) and h(a) are both made from the msup: g(h(a)) keeps the id and offset, and h(a) has no id.
/// The offset returned with the string is the node's offset (the same as its data-id-offset).
#[test]
fn intent_made_node_mathml_has_no_duplicate_ids() -> Result<()> {
    return run_nav_test(|| {
        init_nav("en", "<math id='m'><msup id='s' intent='f(g(h($a)))'><mi id='a' arg='a'>a</mi><mn id='t'>2</mn></msup></math>")?;
        assert_nav_position("ZoomIn", "zoom in; in f; g of h of eigh", "s", 1)?;
        let (nav_mathml, offset) = get_navigation_mathml()?;
        assert_eq!(offset, 1);
        let ids: Vec<&str> = nav_mathml.split(" id='").skip(1).map(|rest| rest.split('\'').next().unwrap()).collect();
        assert_eq!(ids, ["s", "a"], "{nav_mathml}");
        assert!(nav_mathml.contains("<g id='s'") && nav_mathml.contains("data-id-offset='1'") &&
                !nav_mathml.contains("data-id-offset='2'"), "{nav_mathml}");
        // h(a) by itself keeps its id and offset
        assert_nav_position("ZoomIn", "zoom in; in g; h of eigh", "s", 2)?;
        let (nav_mathml, offset) = get_navigation_mathml()?;
        assert_eq!(offset, 2);
        assert!(nav_mathml.contains("<h id='s'") && nav_mathml.contains("data-id-offset='2'"), "{nav_mathml}");
        return Ok(());
    });
}

/// Set the navigation node to `id` and `offset`, and check the ids to highlight and the character to highlight.
fn assert_highlight(id: &str, offset: usize, highlight_ids: &[&str], character: usize) -> Result<()> {
    set_navigation_node(id, offset)?;
    let expected = (highlight_ids.iter().map(|id| id.to_string()).collect::<Vec<String>>(), character);
    assert_eq!(get_navigation_highlight_ids()?, expected, "navigation node '{id}' (offset {offset})");
    return Ok(());
}

/// A MathML element is highlighted by its id, and a character in a leaf by the leaf's id and the character.
/// Before navigation starts, the whole math is highlighted.
#[test]
fn highlight_mathml_element() -> Result<()> {
    return run_nav_test(|| {
        init_nav("en", "<math id='m'><mn id='n'>1234</mn><mo id='plus'>+</mo><mi id='x'>x</mi></math>")?;
        assert_eq!(get_navigation_highlight_ids()?, (vec!["m".to_string()], 0));
        assert_highlight("plus", 0, &["plus"], 0)?;
        assert_highlight("n", 0, &["n"], 0)?;
        assert_highlight("n", 3, &["n"], 3)?;
        return Ok(());
    });
}

/// v₀ in v₀ˣ is a node that intent made (power(indexed-by(v, 0), x)): it isn't displayed, so v and 0 are highlighted
/// (not all of the msubsup, which is the element whose id it has).
#[test]
fn highlight_intent_made_node() -> Result<()> {
    return run_nav_test(|| {
        init_nav("en", "<math id='m'><msubsup id='s'><mi id='v'>v</mi><mn id='zero'>0</mn><mi id='x'>x</mi></msubsup></math>")?;
        assert_highlight("s", 1, &["v", "zero"], 0)?;
        assert_highlight("s", 0, &["s"], 0)?;
        // the msubsup isn't a leaf, and intent didn't make a node with offset 9
        assert!(set_navigation_node("s", 9).is_err());
        return Ok(());
    });
}

/// In f(g(h($a), 123), first), intent makes g, h, 123, and first (offsets 1-4 on the msup's id).
/// Only a is displayed in g and h. 123 and first have nothing displayed, so the msup (the element they came from) is highlighted,
/// and there is no character even though 123 is a leaf.
#[test]
fn highlight_intent_made_nodes_and_literals() -> Result<()> {
    return run_nav_test(|| {
        init_nav("en", "<math id='m'><msup id='s' intent='f(g(h($a), 123), first)'><mi id='a' arg='a'>a</mi><mn id='t'>2</mn></msup></math>")?;
        assert_highlight("s", 1, &["a"], 0)?;
        assert_highlight("s", 2, &["a"], 0)?;
        assert_highlight("s", 3, &["s"], 0)?;
        assert_highlight("s", 4, &["s"], 0)?;
        return Ok(());
    });
}

/// In f($a, g($b, $a)), the a in g is a second copy of a (so it has an offset), but it is displayed.
/// The ids are in document order (a before b), not in the order of the intent's arguments.
#[test]
fn highlight_reordered_and_copied_arguments() -> Result<()> {
    return run_nav_test(|| {
        init_nav("en", "<math id='m'><msup id='s' intent='f($a, g($b, $a))'><mi id='a' arg='a'>a</mi><mi id='b' arg='b'>b</mi></msup></math>")?;
        assert_highlight("s", 1, &["a", "b"], 0)?;
        return Ok(());
    });
}

/// The literals in an intent (here "first" and "second") are nodes that intent makes, so they have the id of the element
/// the intent is on (with offsets 1 and 2). They are not in the MathML, so navigation can't move by character in them,
/// and Character mode (which navigates the MathML) starts at the element they came from.
#[test]
fn intent_made_leaf_has_source_id() -> Result<()> {
    return run_nav_test(|| {
        init_nav("en", "<math id='m'><mi id='f' intent='foo(first, second)'>f</mi></math>")?;
        assert_nav_position("ZoomIn", "zoom in; in part 1; first", "f", 1)?;
        assert_nav_position("ZoomIn", "zoomed in all of the way; first", "f", 1)?;
        assert_nav_position("MoveNext", "move right; in part 2; second", "f", 2)?;
        assert_nav_position("ZoomOut", "zoom out; out of part 2; foo of first comma, second", "f", 0)?;
        assert_nav_position("ZoomIn", "zoom in; in part 1; first", "f", 1)?;
        // a toggle doesn't move (the position is kept until the next move), but the speech is for the MathML element
        assert_nav_position("ToggleZoomLockUp", "character mode; f", "f", 1)?;
        assert_nav_position("MoveNext", "cannot move right; end of math", "f", 0)?;
        return Ok(());
    });
}

/// Intent drops the sign of "−13" (it is minus:prefix(13), spoken "negative 13"). Navigation adds a node for it with the
/// id of the mo, so zooming in lands on the sign, which is spoken as in the whole expression ("negative"), and the
/// braille is just the sign. The same is true of "+x" (plus:prefix(x), "positive x").
#[test]
fn prefix_sign_is_reachable() -> Result<()> {
    return run_nav_test(|| {
        init_nav("en", "<math id='m'><mrow id='neg'><mo id='minus'>-</mo><mn id='n'>13</mn></mrow></math>")?;
        set_preference("BrailleCode", "Nemeth")?;
        assert_nav_position("ZoomIn", "zoom in; negative", "minus", 0)?;
        assert_eq!(get_navigation_braille()?, "⠤");
        assert_nav_position("MoveNext", "move right; 13", "n", 0)?;
        assert_nav_position("MovePrevious", "move left; negative", "minus", 0)?;
        assert_nav_position("ZoomOut", "zoom out; negative 13", "neg", 0)?;

        init_nav("en", "<math id='m'><mrow id='plus'><mo id='p'>+</mo><mi id='x'>x</mi></mrow><mo id='eq'>=</mo><mn id='one'>1</mn></math>")?;
        assert_nav_position("ZoomIn", "zoom in; positive x", "plus", 0)?;
        assert_nav_position("ZoomIn", "zoom in; positive", "p", 0)?;
        assert_nav_position("MoveNext", "move right; x", "x", 0)?;
        return Ok(());
    });
}

/// The second and third "$a" in an intent have the same id as the first one and an offset (1, 2). The offset is not a character in "123".
/// So each of them should be spoken as "123". They used to be "1" and "2" (and a null character after the last digit).
#[test]
fn repeated_intent_argument_reads_whole_leaf() -> Result<()> {
    init_nav("en", "<math><mrow intent='f($a,$a,$a,$a,$a)'><mn arg='a' id='n'>123</mn></mrow></math>")?;
    set_preference("NavMode", "Enhanced")?;
    do_navigate_command("ZoomInAll")?;
    for offset in 1..=4 {
        let speech = do_navigate_command("MoveNext")?;
        assert_eq!(get_navigation_mathml_id()?, ("n".to_string(), offset));
        assert!(speech.ends_with("123"), "offset {offset}: '{speech}'");
        assert!(do_navigate_command("ReadCurrent")?.ends_with("123"), "ReadCurrent, offset {offset}");
        assert!(do_navigate_command("DescribeCurrent")?.ends_with("123"), "DescribeCurrent, offset {offset}");
    }
    return Ok(());
}

/// Navigation adds nodes for an intent that is not valid. They are only for navigation and have no speech of their own.
/// Their offsets used to be taken as characters in "sin".
#[test]
fn invalid_intent_reads_no_character() -> Result<()> {
    init_nav("en", "<math><mi intent='$'>sin</mi></math>")?;
    set_preference("NavMode", "Enhanced")?;
    for command in ["ZoomIn", "MoveNext", "ReadCurrent", "MovePrevious"] {
        let speech = do_navigate_command(command)?;
        assert!(!speech.contains('\0'), "{command}: {speech:?}");
        assert!(!speech.ends_with("; s") && !speech.ends_with("; n"), "{command}: {speech:?}");
    }
    return Ok(());
}

/// A program can set an offset that is past the end of a leaf. There is no character there, so all of the leaf should be spoken.
/// It used to be a null character, which C programs can't handle.
#[test]
fn offset_past_end_reads_leaf() -> Result<()> {
    init_nav("en", "<math><mi>x</mi><mo>+</mo><mn id='n'>123</mn></math>")?;
    set_preference("NavVerbosity", "Medium")?;
    for (offset, speech) in [(0, "123"), (1, "1"), (3, "3"), (4, "123"), (100, "123")] {
        set_navigation_node("n", offset)?;
        assert_eq!(do_navigate_command("ReadCurrent")?, speech, "offset {offset}");
    }
    return Ok(());
}
