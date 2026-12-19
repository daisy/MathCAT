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
    // minus:prefix (Intent/general.yaml positive-or-negative) — silent "in"
    let expr = r#"
      <math>
        <mrow id="neg">
          <mo>-</mo>
          <mi id="b">b</mi>
        </mrow>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom in; minus")   // the sign can be reached
}

#[test]
fn zoom_in_negative_number() -> Result<()> {
    // `<mn>−13</mn>` is split by canonicalize, so it is the same as `<mo>−</mo><mn>13</mn>`: the sign can be reached
    for expr in ["<math><mn>&#x2212;13</mn></math>", "<math><mo>&#x2212;</mo><mn>13</mn></math>"] {
        assert_nav_sequence("en", expr, &["ZoomIn", "MoveNext", "MovePrevious", "ZoomOut"],
                            &["zoom in; minus", "move right; 13", "move left; minus", "zoom out; negative 13"])?;
    }
    return Ok(());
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
