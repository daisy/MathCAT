//! Navigation ZoomIn speech vs NavigationParts and intent fixity (Norwegian).
//!
//! Uses only real intents / MathML from `definitions.yaml` and `Rules/Intent/*.yaml`
//! (same shapes as other nb language tests). Fixities covered are those that actually
//! appear there: prefix, infix, postfix, function, silent, nofix.

use crate::common::*;
use anyhow::Result;

fn assert_zoom_in(command: &str, mathml: &str, expected: &str) -> Result<()> {
    return assert_nav_sequence("nb", mathml, &[command], &[expected]);
}

// --- Intents in NavigationParts (prefix, infix, function, silent; no postfix/nofix) ---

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
    assert_zoom_in("ZoomIn", expr, "zoom inn; i base; b")
}

#[test]
fn parts_infix_power() -> Result<()> {
    // power:infix; parts "base; eksponent"
    let expr = r#"
      <math>
        <msup id="pow">
          <mi id="base">x</mi>
          <mn id="exp">2</mn>
        </msup>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom inn; i base; x")
}

#[test]
fn parts_infix_indexed_by() -> Result<()> {
    // indexed-by:infix; parts "base; nedre indeks"
    let expr = r#"
      <math>
        <msub id="sub">
          <mi id="base">x</mi>
          <mn id="i">1</mn>
        </msub>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom inn; i base; x")
}

#[test]
fn parts_function_fraction() -> Result<()> {
    // fraction (from mfrac); parts "teller; nevner"
    let expr = r#"
      <math>
        <mfrac id="frac">
          <mn id="num">1</mn>
          <mn id="den">2</mn>
        </mfrac>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom inn; i teller; 1")
}

#[test]
fn parts_function_square_root() -> Result<()> {
    // square-root:function; parts "rot"
    let expr = r#"
      <math>
        <msqrt id="root">
          <mi id="x">x</mi>
        </msqrt>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom inn; i rot; x")
}

#[test]
fn parts_silent_skip_super() -> Result<()> {
    // skip-super:silent (degree); parts "base; øvre indeks"
    let expr = r#"
      <math>
        <msup id="deg">
          <mi id="base">x</mi>
          <mo id="deg-mark">°</mo>
        </msup>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom inn; i base; x")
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
    assert_zoom_in("ZoomIn", expr, "zoom inn; minus")
}

#[test]
fn no_parts_prefix_limit() -> Result<()> {
    // limit:prefix — silent "i"
    let expr = r#"
      <math>
        <mrow intent="limit:prefix($x)" id="lim">
          <mi arg="x" id="x">x</mi>
        </mrow>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom inn; x")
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
    assert_zoom_in("ZoomIn", expr, "zoom inn; v")
}

#[test]
fn no_parts_infix_binomial() -> Result<()> {
    // binomial:infix (choose); no NavigationParts → "i del 1"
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
    assert_zoom_in("ZoomIn", expr, "zoom inn; i del 1; 7")
}

#[test]
fn no_parts_postfix_transpose() -> Result<()> {
    // transpose:postfix — not prefix, so still announces "i …"
    let expr = r#"
      <math>
        <msup id="tr">
          <mi id="m">M</mi>
          <mi>T</mi>
        </msup>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom inn; i transponert; stor m")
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
    assert_zoom_in("ZoomIn", expr, "zoom inn; i absoluttverdien; x")
}

#[test]
fn no_parts_silent_modified_variable() -> Result<()> {
    // modified-variable:silent (x-hat) — no NavigationParts → silent "i"
    let expr = r#"
      <math>
        <mover id="hat">
          <mi id="x">x</mi>
          <mo>^</mo>
        </mover>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoom inn; x")
}

#[test]
#[ignore]  // needs translation
fn no_parts_nofix_set_of_reals() -> Result<()> {
    // set-of-reals:nofix — leaf (falls back to English IntentMappings if not in nb)
    let expr = r#"
      <math>
        <mi intent="set-of-reals:nofix" id="r">R</mi>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoomet helt inn; set of reals")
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
    assert_zoom_in("ZoomIn", expr, "zoom inn; x")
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
    assert_zoom_in("ZoomIn", expr, "zoom inn; 2")
}

#[test]
fn no_intent_mi() -> Result<()> {
    let expr = r#"
      <math>
        <mi id="x">x</mi>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "zoomet helt inn; x")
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
    return assert_nav_sequence("nb", expr,
        &["ZoomIn", "ZoomIn", "ZoomIn", "MoveNext", "MoveNext", "ZoomOut", "MoveNext", "MoveNext", "MoveNext",
          "ZoomOut", "MoveNext", "ZoomIn", "ZoomIn", "MovePrevious"],
        &["zoom inn; likning 1; x minus 3 y, er lik 5", "zoom inn; x minus 3 y", "zoom inn; x", "gå høyre; minus",
          "gå høyre; 3 y", "zoom ut; x minus 3 y", "gå høyre; er lik", "gå høyre; 5",
          "kan ikke gå høyre; slutt på likning 1", "zoom ut; likning 1; x minus 3 y, er lik 5",
          "gå høyre; likning 2; 2 x pluss y, er lik 1", "zoom inn; 2 x pluss y", "zoom inn; 2 x",
          "kan ikke gå venstre; start på likning 2"]);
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
    return assert_nav_sequence("nb", expr,
        &["ZoomIn", "ZoomIn", "ZoomIn", "MoveCellNext", "ReadCellCurrent", "MoveLineEnd", "MoveLineStart", "MoveCellDown",
          "MoveCellDown", "MoveCellUp", "MoveStart", "MoveEnd"],
        &["zoom inn; likning 1; x minus 3 y, er lik 5", "zoom inn; x minus 3 y", "zoom inn; x",
          "kan ikke gå høyre; ingen flere kolonner", "les nåværende celle; likning 1, x", "gå til slutten av raden; 5",
          "gå til starten av raden; x minus 3 y", "gå ned; likning 2; 2 x pluss y, er lik 1",
          "kan ikke gå ned; ingen flere rader", "gå opp; likning 1; x minus 3 y, er lik 5",
          "gå til starten av uttrykket; x minus 3 y", "gå til slutten av uttrykket; 1"]);
}