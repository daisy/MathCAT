use crate::common::*;
use anyhow::Result;


#[test]
fn case_1() -> Result<()> {
  let expr = "<math>
    <mi>f</mi>
    <mrow>
      <mo>(</mo>
      <mi>x</mi>
      <mo>)</mo>
    </mrow>
    <mo>=</mo>
    <mrow>
      <mo stretchy='true'>{</mo>
      <mtable>
        <mtr><mtd><mo>-</mo><mn>1</mn></mtd><mtd><mtext>si</mtext></mtd><mtd><mi>x</mi><mo>&lt;</mo><mn>0</mn></mtd></mtr>
        <mtr><mtd><mn>0</mn></mtd><mtd><mtext>si</mtext></mtd><mtd><mi>x</mi><mo>=</mo><mn>0</mn></mtd></mtr>
        <mtr><mtd><mn>1</mn></mtd><mtd><mtext>si</mtext></mtd><mtd><mi>x</mi><mo>&gt;</mo><mn>0</mn></mtd></mtr>
      </mtable>
    </mrow>
  </math>
   ";
  test_ClearSpeak("es", "ClearSpeak_MultiLineLabel", "Auto", expr,
    "f de x es igual a; 3 casos; caso 1; menos 1, si x es menor que 0; caso 2; 0, si x es igual a 0; caso 3; 1, si x es mayor que 0"
    )?;
    return Ok(());
}

#[test]
fn case_si_before_math_condition() -> Result<()> {
  // "si" is added when the condition is math, not when it is text
  let expr = "<math><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>=</mo><mrow><mo>{</mo><mtable>
        <mtr><mtd><msup><mi>x</mi><mn>2</mn></msup></mtd><mtd><mi>x</mi><mo>&lt;</mo><mn>0</mn></mtd></mtr>
        <mtr><mtd><mn>1</mn></mtd><mtd><mi>x</mi><mo>&lt;</mo><mn>1</mn></mtd></mtr>
        <mtr><mtd><mn>0</mn></mtd><mtd><mtext>en otro caso</mtext></mtd></mtr>
      </mtable></mrow></math>";
  test("es", "ClearSpeak", expr,
    "f de x es igual a; 3 casos; caso 1; x al cuadrado, si x es menor que 0; caso 2; 1, si x es menor que 1; caso 3; 0, en otro caso")?;
  return Ok(());
}

#[test]
fn case_final_punctuation() -> Result<()> {
  // the punctuation at the end of a cell is not spoken, and "0," is not the number "0,"
  let expr = "<math><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>=</mo><mrow><mo>{</mo><mtable>
        <mtr><mtd><msup><mi>x</mi><mn>2</mn></msup><mo>,</mo></mtd><mtd><mtext>si </mtext><mi>x</mi><mo>&lt;</mo><mn>0</mn><mo>,</mo></mtd></mtr>
        <mtr><mtd><mn>1</mn><mo>,</mo></mtd><mtd><mtext>si </mtext><mi>x</mi><mo>&lt;</mo><mn>1</mn><mo>;</mo></mtd></mtr>
        <mtr><mtd><mn>0</mn><mo>,</mo></mtd><mtd><mi>x</mi><mo>≥</mo><mn>1</mn><mo>.</mo></mtd></mtr>
      </mtable></mrow></math>";
  test("es", "ClearSpeak", expr,
    "f de x es igual a; 3 casos; caso 1; x al cuadrado, si x es menor que 0; caso 2; 1, si x es menor que 1; caso 3; 0, si x es mayor o igual que 1")?;
  return Ok(());
}

#[test]
fn case_empty_condition() -> Result<()> {
  // no "si" for an empty condition
  let expr = "<math><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>=</mo><mrow><mo>{</mo><mtable>
        <mtr><mtd><mi>x</mi></mtd><mtd><mi>x</mi><mo>&gt;</mo><mn>0</mn></mtd></mtr>
        <mtr><mtd><mn>0</mn></mtd><mtd></mtd></mtr>
      </mtable></mrow></math>";
  test("es", "ClearSpeak", expr,
    "f de x es igual a; 2 casos; caso 1; x, si x es mayor que 0; caso 2; 0")?;
  return Ok(());
}

#[test]
fn case_aligned_system() -> Result<()> {
  let cases = [
    // a system aligned at its signs is not value and condition: no "si"
    ("<math><mrow><mo>{</mo><mtable><mtr><mtd><mn>2</mn><mi>x</mi><mo>+</mo><mi>y</mi></mtd><mtd><mo>=</mo><mn>1</mn></mtd></mtr><mtr><mtd><mi>x</mi><mo>-</mo><mi>y</mi></mtd><mtd><mo>=</mo><mn>3</mn></mtd></mtr></mtable></mrow></math>",
     "2 casos; caso 1; 2 x más y, es igual a 1; caso 2; x menos y, es igual a 3"),
    ("<math><mrow><mo>{</mo><mtable><mtr><mtd><mi>x</mi></mtd><mtd><mo>≥</mo></mtd><mtd><mn>0</mn></mtd></mtr><mtr><mtd><mi>y</mi></mtd><mtd><mo>≤</mo></mtd><mtd><mn>3</mn></mtd></mtr></mtable></mrow></math>",
     "2 casos; caso 1; x es mayor o igual que 0; caso 2; y es menor o igual que 3"),
    ("<math><mrow><mo>{</mo><mtable><mtr><mtd><mi>x</mi></mtd><mtd><mo>+</mo><mi>y</mi><mo>=</mo><mn>1</mn></mtd></mtr><mtr><mtd><mi>x</mi></mtd><mtd><mo>-</mo><mi>y</mi><mo>=</mo><mn>3</mn></mtd></mtr></mtable></mrow></math>",
     "2 casos; caso 1; x más y es igual a 1; caso 2; x menos y es igual a 3"),
    ("<math><mrow><mo>{</mo><mtable><mtr><mtd><mi>x</mi><mo>=</mo><mi>t</mi></mtd><mtd><mi>t</mi><mo>∈</mo><mi>ℝ</mi></mtd></mtr><mtr><mtd><mi>y</mi><mo>=</mo><mn>1</mn></mtd><mtd><mtext>(2)</mtext></mtd></mtr></mtable></mrow></math>",
     "2 casos; caso 1; x es igual a t, t pertenece a los números reales; caso 2; y es igual a 1, 2"),
  ];
  for (expr, speech) in cases {
    test("es", "ClearSpeak", expr, speech)?;
  }
  return Ok(());
}

#[test]
fn case_condition_forms() -> Result<()> {
  let cases = [
    // no pause after the variable when the author wrote "si"
    ("<math><mrow><mo>{</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mtext>si </mtext><mi>x</mi><mo>≤</mo><mn>0</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><mtext>si </mtext><mn>0</mn><mo>≤</mo><mi>x</mi><mo>&lt;</mo><mn>1</mn></mtd></mtr></mtable></mrow></math>",
     "2 casos; caso 1; 1, si x es menor o igual que 0; caso 2; 0, si 0 es menor o igual que x, que es menor que 1"),
    // two relations joined by a word are not a chain
    ("<math><mrow><mo>{</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mi>x</mi><mo>&gt;</mo><mn>0</mn><mtext> y </mtext><mi>x</mi><mo>≠</mo><mn>1</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><mtext>en otro caso</mtext></mtd></mtr></mtable></mrow></math>",
     "2 casos; caso 1; 1, si x es mayor que, 0 y x, es distinto de 1; caso 2; 0, en otro caso"),
    // the comma in the condition is only a pause
    ("<math><mrow><mo>{</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mi>x</mi><mo>&gt;</mo><mn>0</mn><mo>,</mo><mi>x</mi><mo>≠</mo><mn>1</mn></mtd></mtr><mtr><mtd><mn>0</mn></mtd><mtd><mi>x</mi><mo>≤</mo><mn>0</mn></mtd></mtr></mtable></mrow></math>",
     "2 casos; caso 1; 1, si x es mayor que 0; x es distinto de 1; caso 2; 0, si x es menor o igual que 0"),
    // value and condition in the same cell
    ("<math><mrow><mo>{</mo><mtable><mtr><mtd><mi>x</mi><mo>,</mo><mi>x</mi><mo>&gt;</mo><mn>0</mn></mtd></mtr><mtr><mtd><mo>-</mo><mi>x</mi><mo>,</mo><mtext>si </mtext><mi>x</mi><mo>≤</mo><mn>0</mn></mtd></mtr></mtable></mrow></math>",
     "2 casos; caso 1; x, si x es mayor que 0; caso 2; menos x, si x es menor o igual que 0"),
    ("<math><mrow><mo>{</mo><mtable><mtr><mtd><mi>x</mi><mtext> si </mtext><mi>x</mi><mo>&gt;</mo><mn>0</mn></mtd></mtr><mtr><mtd><mn>0</mn><mo>,</mo><mtext>en otro caso</mtext></mtd></mtr></mtable></mrow></math>",
     "2 casos; caso 1; x, si x es mayor que 0; caso 2; 0, en otro caso"),
    // two equations in a cell are not value and condition
    ("<math><mrow><mo>{</mo><mtable><mtr><mtd><mi>x</mi><mo>=</mo><mn>1</mn><mo>,</mo><mi>y</mi><mo>=</mo><mn>2</mn></mtd></mtr><mtr><mtd><mi>z</mi><mo>=</mo><mn>3</mn></mtd></mtr></mtable></mrow></math>",
     "2 casos; caso 1; x es igual a 1, coma, y es igual a 2; caso 2; z es igual a 3"),
  ];
  for (expr, speech) in cases {
    test("es", "ClearSpeak", expr, speech)?;
  }
  return Ok(());
}

#[test]
fn equation_auto() -> Result<()> {
    let expr = "<math>
     <mrow>
      <mtable>
       <mtr> <mtd> <mrow> <mi>x</mi><mo>+</mo><mi>y</mi></mrow> </mtd>  <mtd><mo>=</mo> </mtd>  <mtd><mn>7</mn></mtd>  </mtr>
       <mtr> <mtd> <mrow> <mn>2</mn><mi>x</mi><mo>+</mo><mn>3</mn><mi>y</mi></mrow></mtd>  <mtd><mo>=</mo></mtd>  <mtd><mrow><mn>17</mn></mrow></mtd> </mtr>
      </mtable></mrow>
    </math>
   ";
   test_ClearSpeak("es", "ClearSpeak_MultiLineLabel", "Auto", expr,
                "2 líneas; línea 1; x más y, es igual a 7; línea 2; 2 x más 3 y; es igual a 17")?;
    return Ok(());
}


#[test]
fn equation_plus_at_start() -> Result<()> {
  let expr = "<math>
     <mrow>
      <mtable>
       <mtr> <mtd> <mi>x</mi></mtd><mtd><mo>+</mo><mi>y</mi> </mtd>  <mtd><mo>=</mo> </mtd>  <mtd><mn>7</mn></mtd>  </mtr>
       <mtr> <mtd> <mn>2</mn><mi>x</mi></mtd><mtd><mo>+</mo><mn>3</mn><mi>y</mi></mtd>  <mtd><mo>=</mo></mtd>  <mtd><mrow><mn>17</mn></mrow></mtd> </mtr>
      </mtable></mrow>
    </math>
   ";
   test_ClearSpeak("es", "ClearSpeak_MultiLineLabel", "Auto", expr, "2 líneas; línea 1; x más y, es igual a 7; línea 2; 2 x más 3 y; es igual a 17")?;
    return Ok(());
}

#[test]
fn equation_case() -> Result<()> {
    let expr = "<math>
     <mrow>
      <mtable>
       <mtr> <mtd> <mrow> <mi>x</mi><mo>+</mo><mi>y</mi></mrow> </mtd>  <mtd><mo>=</mo> </mtd>  <mtd><mn>7</mn></mtd>  </mtr>
       <mtr> <mtd> <mrow> <mn>2</mn><mi>x</mi><mo>+</mo><mn>3</mn><mi>y</mi></mrow></mtd>  <mtd><mo>=</mo></mtd>  <mtd><mrow><mn>17</mn></mrow></mtd> </mtr>
      </mtable></mrow>
    </math>
   ";
   test_ClearSpeak("es", "ClearSpeak_MultiLineLabel", "Case", expr, 
   "2 casos; caso 1; x más y, es igual a 7; caso 2; 2 x más 3 y; es igual a 17")?;
    return Ok(());
}

#[test]
fn equation_constraint() -> Result<()> {
  let expr = "<math>
     <mrow>
      <mtable>
       <mtr> <mtd> <mrow> <mi>x</mi><mo>+</mo><mi>y</mi></mrow> </mtd>  <mtd><mo>=</mo> </mtd>  <mtd><mn>7</mn></mtd>  </mtr>
       <mtr> <mtd> <mrow> <mn>2</mn><mi>x</mi><mo>+</mo><mn>3</mn><mi>y</mi></mrow></mtd>  <mtd><mo>=</mo></mtd>  <mtd><mrow><mn>17</mn></mrow></mtd> </mtr>
      </mtable></mrow>
    </math>
   ";
   test_ClearSpeak("es", "ClearSpeak_MultiLineLabel", "Constraint", expr, "2 restricciones; restricción 1; x más y, es igual a 7; restricción 2; 2 x más 3 y; es igual a 17")?;
   return Ok(());
}

#[test]
fn equation_equation() -> Result<()> {
    let expr = "<math>
     <mrow>
      <mtable>
       <mtr> <mtd> <mrow> <mi>x</mi><mo>+</mo><mi>y</mi></mrow> </mtd>  <mtd><mo>=</mo> </mtd>  <mtd><mn>7</mn></mtd>  </mtr>
       <mtr> <mtd> <mrow> <mn>2</mn><mi>x</mi><mo>+</mo><mn>3</mn><mi>y</mi></mrow></mtd>  <mtd><mo>=</mo></mtd>  <mtd><mrow><mn>17</mn></mrow></mtd> </mtr>
      </mtable></mrow>
    </math>
   ";
   test_ClearSpeak("es", "ClearSpeak_MultiLineLabel", "Equation", expr, "2 ecuaciones; ecuación 1; x más y, es igual a 7; ecuación 2; 2 x más 3 y; es igual a 17")?;
   return Ok(());
}

#[test]
fn equation_line() -> Result<()> {
    let expr = "<math>
     <mrow>
      <mtable>
       <mtr> <mtd> <mrow> <mi>x</mi><mo>+</mo><mi>y</mi></mrow> </mtd>  <mtd><mo>=</mo> </mtd>  <mtd><mn>7</mn></mtd>  </mtr>
       <mtr> <mtd> <mrow> <mn>2</mn><mi>x</mi><mo>+</mo><mn>3</mn><mi>y</mi></mrow></mtd>  <mtd><mo>=</mo></mtd>  <mtd><mrow><mn>17</mn></mrow></mtd> </mtr>
      </mtable></mrow>
    </math>
   ";
   test_ClearSpeak("es", "ClearSpeak_MultiLineLabel", "Line", expr, "2 líneas; línea 1; x más y, es igual a 7; línea 2; 2 x más 3 y; es igual a 17")?;
    return Ok(());
}

#[test]
fn equation_none() -> Result<()> {
    let expr = "<math>
     <mrow>
      <mtable>
       <mtr> <mtd> <mrow> <mi>x</mi><mo>+</mo><mi>y</mi></mrow> </mtd>  <mtd><mo>=</mo> </mtd>  <mtd><mn>7</mn></mtd>  </mtr>
       <mtr> <mtd> <mrow> <mn>2</mn><mi>x</mi><mo>+</mo><mn>3</mn><mi>y</mi></mrow></mtd>  <mtd><mo>=</mo></mtd>  <mtd><mrow><mn>17</mn></mrow></mtd> </mtr>
      </mtable></mrow>
    </math>
   ";
   test_ClearSpeak("es", "ClearSpeak_MultiLineLabel", "None", expr,
        "2 líneas; x más y, es igual a 7; 2 x más 3 y; es igual a 17")?;
   return Ok(());
}

#[test]
fn equation_row() -> Result<()> {
    let expr = "<math>
     <mrow>
      <mtable>
       <mtr> <mtd> <mrow> <mi>x</mi><mo>+</mo><mi>y</mi></mrow> </mtd>  <mtd><mo>=</mo> </mtd>  <mtd><mn>7</mn></mtd>  </mtr>
       <mtr> <mtd> <mrow> <mn>2</mn><mi>x</mi><mo>+</mo><mn>3</mn><mi>y</mi></mrow></mtd>  <mtd><mo>=</mo></mtd>  <mtd><mrow><mn>17</mn></mrow></mtd> </mtr>
      </mtable></mrow>
    </math>
   ";
   test_ClearSpeak("es", "ClearSpeak_MultiLineLabel", "Row", expr, "2 filas; fila 1; x más y, es igual a 7; fila 2; 2 x más 3 y; es igual a 17")?;
   return Ok(());
}

#[test]
fn equation_step() -> Result<()> {
    let expr = "<math>
     <mrow>
      <mtable>
       <mtr> <mtd> <mrow> <mi>x</mi><mo>+</mo><mi>y</mi></mrow> </mtd>  <mtd><mo>=</mo> </mtd>  <mtd><mn>7</mn></mtd>  </mtr>
       <mtr> <mtd> <mrow> <mn>2</mn><mi>x</mi><mo>+</mo><mn>3</mn><mi>y</mi></mrow></mtd>  <mtd><mo>=</mo></mtd>  <mtd><mrow><mn>17</mn></mrow></mtd> </mtr>
      </mtable></mrow>
    </math>
   ";
   test_ClearSpeak("es", "ClearSpeak_MultiLineLabel", "Step", expr, "2 pasos; paso 1; x más y, es igual a 7; paso 2; 2 x más 3 y; es igual a 17")?;
   return Ok(());
}

#[test]
fn continued_row() -> Result<()> {
  let expr = "<math>
  <mtable intent=':system-of-equations'>
   <mtr><mtd><mi>x</mi></mtd><mtd><mo>=</mo></mtd><mtd><mi>y</mi></mtd></mtr>
   <mtr intent=':continued-row'><mtd/><mtd/><mtd><mrow><mo>+</mo><mn>1</mn></mrow></mtd></mtr>
   <mtr><mtd><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>1</mn></mtd></mtr>
  </mtable>
</math>";
test("es", "SimpleSpeak", expr,
     "2 ecuaciones; ecuación 1; x es igual a y más 1; ecuación 2; y es igual a 1")?;
    return Ok(());
}
