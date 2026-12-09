//! Navigation ZoomIn speech vs NavigationParts and intent fixity.
//!
//! Uses only real intents / MathML from `definitions.yaml` and `Rules/Intent/*.yaml`
//! (same shapes as other en language tests). Fixities covered are those that actually
//! appear there: prefix, infix, postfix, function, silent, nofix.

use crate::common::*;
use anyhow::Result;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn assert_zoom_in(command: &str, mathml: &str, expected: &str) -> Result<()> {
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        init_nav("es", mathml)?;
        let speech = do_navigate_command(command)?;
        let trimmed_speech = speech.trim_end_matches([' ', ',', ';']).to_string();
        assert_eq!(expected, trimmed_speech);
        Ok(())
    }));
    report_any_panic(result)
}

// --- Intents in NavigationParts (prefix, infix, function, silent; no postfix/nofix) ---

#[test]
fn overview_table_size() -> Result<()> {
    // una etiqueta de fila (mlabeledtr) no es una columna
    let expr = "<math><mtable><mlabeledtr><mtd><mtext>(1)</mtext></mtd><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mlabeledtr>\
                <mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr></mtable></math>";
    init_nav("es", expr)?;
    assert_eq!(get_overview_text()?.split_whitespace().collect::<Vec<_>>().join(" "), "la tabla 2 por 2");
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
    assert_zoom_in("ZoomIn", expr, "acercar; en base; b")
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
    assert_zoom_in("ZoomIn", expr, "acercar; en base; x")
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
    assert_zoom_in("ZoomIn", expr, "acercar; en base; x")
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
    assert_zoom_in("ZoomIn", expr, "acercar; en numerador; 1")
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
    assert_zoom_in("ZoomIn", expr, "acercar; en raíz; x")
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
    assert_zoom_in("ZoomIn", expr, "acercar; en base; x")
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
    assert_zoom_in("ZoomIn", expr, "acercar; menos")   // the sign can be reached
}

#[test]
fn zoom_in_negative_number() -> Result<()> {
    // `<mn>−13</mn>` es lo mismo que `<mo>−</mo><mn>13</mn>`: se llega al signo
    for expr in ["<math><mn>&#x2212;13</mn></math>", "<math><mo>&#x2212;</mo><mn>13</mn></math>"] {
        assert_nav_sequence(expr, &["ZoomIn", "MoveNext", "MovePrevious", "ZoomOut"],
                            &["acercar; menos", "mover a la derecha; 13", "mover a la izquierda; menos", "alejar; menos 13"])?;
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
    assert_zoom_in("ZoomIn", expr, "acercar; x")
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
    assert_zoom_in("ZoomIn", expr, "acercar; v")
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
    assert_zoom_in("ZoomIn", expr, "acercar; en parte 1; 7")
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
    assert_zoom_in("ZoomIn", expr, "acercar; en transpuesta; mayúscula m")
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
    assert_zoom_in("ZoomIn", expr, "acercar; en el valor absoluto; x")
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
    assert_zoom_in("ZoomIn", expr, "acercar; x")
}

#[test]
fn no_parts_nofix_set_of_reals() -> Result<()> {
    // set-of-reals:nofix — leaf
    let expr = r#"
      <math>
        <mi intent="set-of-reals:nofix" id="r">R</mi>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "acercado al máximo; el conjunto de los números reales")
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
    assert_zoom_in("ZoomIn", expr, "acercar; x")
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
    assert_zoom_in("ZoomIn", expr, "acercar; 2")
}

#[test]
fn no_intent_mi() -> Result<()> {
    let expr = r#"
      <math>
        <mi id="x">x</mi>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "acercado al máximo; x")
}

// --- Propios del español ---

#[test]
fn zoom_in_all_accented_limit() -> Result<()> {
    // babel escribe \lim como "lím"; la navegación tiene que poder llegar a ese nodo
    let expr = r#"
      <math>
        <munder><mi mathvariant="normal">lím</mi><mrow><mi>x</mi><mo>→</mo><mn>0</mn></mrow></munder>
        <mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo>
      </math>
    "#;
    assert_zoom_in("ZoomInAll", expr, "acercado al máximo; en base; lím")
}

#[test]
fn zoom_in_all_babel_arc() -> Result<()> {
    // babel escribe \arcsen como "arc\,sen"
    let expr = r#"
      <math>
        <mrow><mi>arc</mi><mspace width="0.167em"/><mi>sen</mi></mrow><mspace width="0.167em"/><mi>x</mi>
      </math>
    "#;
    assert_zoom_in("ZoomInAll", expr, "acercado al máximo; arco seno")
}

#[test]
fn zoom_in_signed_number_in_parens() -> Result<()> {
    // (−2) + (+1) con verbosidad Verbose: al entrar al primer término se oye "2 negativo", igual que en la lectura completa
    let expr = r#"
      <math>
        <mo>(</mo><mo>−</mo><mn>2</mn><mo>)</mo><mo>+</mo><mo>(</mo><mo>+</mo><mn>1</mn><mo>)</mo>
      </math>
    "#;
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        init_nav("es", expr)?;
        libmathcat::interface::set_preference("Verbosity", "Verbose")?;
        let speech = do_navigate_command("ZoomIn")?;
        assert_eq!("acercar; 2 negativo", speech.trim_end_matches([' ', ',', ';']));
        Ok(())
    }));
    report_any_panic(result)
}

fn assert_nav_sequence(mathml: &str, commands: &[&str], expected: &[&str]) -> Result<()> {
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        init_nav("es", mathml)?;
        for (command, expected) in commands.iter().zip(expected) {
            let speech = do_navigate_command(command)?;
            assert_eq!(*expected, speech.trim_end_matches([' ', ',', ';']));
        }
        Ok(())
    }));
    report_any_panic(result)
}

#[test]
fn min_with_condition_navigation() -> Result<()> {
    // \min_{x∈A} f(x) se lee con la condición al final; al navegar se llega a cada parte
    let expr = "<math><munder><mo movablelimits=\"true\">min</mo><mrow><mi>x</mi><mo>∈</mo><mi>A</mi></mrow></munder><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>";
    assert_nav_sequence(expr, &["ZoomIn", "MoveNext"], &["acercar; el mínimo", "mover a la derecha; f"])?;
    assert_nav_sequence(expr, &["ZoomIn", "ZoomIn", "MoveNext"], &["acercar; el mínimo", "acercar; en base; el mínimo", "mover a la derecha; en límite inferior; x pertenece a mayúscula a"])
}

#[test]
fn elem_math_subtraction_navigation() -> Result<()> {
    let expr = r#"<math><mstack> <mscarries crossout='updiagonalstrike'><mn>2</mn><mn>12</mn><mscarry crossout='none'><none/></mscarry></mscarries> <mn>2,327</mn> <msrow><mo>-</mo><mn>1,156</mn></msrow> <msline/> <mn>1,171</mn> </mstack> </math>"#;
    assert_nav_sequence(expr,
        &["ZoomIn", "MoveNext", "ZoomIn", "MoveCellDown", "MoveCellDown", "MoveCellPrevious", "MoveCellUp", "ReadCellCurrent", "MoveLineEnd", "MoveCellDown", "MoveCellDown", "MoveCellDown"],
        &["acercar; fila 1, tachado y reserva 2 en la columna de las centenas, tachado y reserva 12 en la columna de las decenas",
          "mover a la derecha; 2327",
          "acercar; 2 en la columna de las unidades de mil",
          "mover abajo; fila 3; 1",
          "mover abajo; fila 4; es igual a",
          "mover a la izquierda; columna del operador; es igual a",
          "mover arriba; fila 3; menos",
          "leer la celda actual; fila 3, columna del operador, menos",
          "mover al fin de la línea; 6 en la columna de las unidades",
          "mover abajo; fila 4; es igual a",
          "mover abajo; fila 5; 1 en la columna de las unidades",
          "no se puede mover abajo; no hay fila siguiente"])
}

#[test]
fn elem_math_longdiv_navigation() -> Result<()> {
    let expr = r#"<math><mlongdiv decimalcharacter=',' longdivstyle='lefttop'> <mn>3</mn> <mn>435,3</mn> <mn>1306</mn> <msgroup position='2' shift='-1'> <msgroup> <mn>12</mn> <msline length='2'/> </msgroup> <msgroup> <mn>10</mn> <mn>9</mn> <msline length='2'/> </msgroup> <msgroup> <mn>16</mn> <mn>15</mn> <msline length='2'/> <mn>1,0</mn> </msgroup> <msgroup position='-1'> <mn>9</mn> <msline length='3'/> <mn>1</mn> </msgroup> </msgroup> </mlongdiv></math>"#;
    assert_nav_sequence(expr,
        &["ZoomIn", "MoveNext", "MoveNext", "ZoomIn", "MoveCellDown", "MoveCellNext", "MoveCellUp"],
        &["acercar; cociente, 435,3",
          "mover a la derecha; divisor; 3",
          "mover a la derecha; dividendo; 1306",
          "acercar; 1 en la columna de las unidades de mil",
          "mover abajo; fila 2; 1",
          "mover a la derecha; 2 en la columna de las centenas",
          "mover arriba; dividendo; 3"])
}

/// Sistema de ecuaciones: cada fila es una ecuación; los bordes dicen qué ecuación es (como en inglés)
#[test]
fn system_of_equations_row() -> Result<()> {
    let expr = r#"<math><mtable columnalign="right left right center right">
      <mtr><mtd><mi>x</mi></mtd><mtd><mo>&#x2212;</mo></mtd><mtd><mn>3</mn><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>5</mn></mtd></mtr>
      <mtr><mtd><mn>2</mn><mi>x</mi></mtd><mtd><mo>+</mo></mtd><mtd><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>1</mn></mtd></mtr>
    </mtable></math>"#;
    assert_nav_sequence(expr,
        &["ZoomIn", "ZoomIn", "ZoomIn", "MoveNext", "MoveNext", "ZoomOut", "MoveNext", "MoveNext", "MoveNext",
          "ZoomOut", "MoveNext", "ZoomIn", "ZoomIn", "MovePrevious"],
        &["acercar; ecuación 1; x menos 3 y, es igual a 5", "acercar; x menos 3 y", "acercar; x", "mover a la derecha; menos",
          "mover a la derecha; 3 y", "alejar; x menos 3 y", "mover a la derecha; es igual a", "mover a la derecha; 5",
          "no se puede mover a la derecha; fin de la ecuación 1", "alejar; ecuación 1; x menos 3 y, es igual a 5",
          "mover a la derecha; ecuación 2; 2 x más y, es igual a 1", "acercar; 2 x más y", "acercar; 2 x",
          "no se puede mover a la izquierda; inicio de la ecuación 2"])
}
