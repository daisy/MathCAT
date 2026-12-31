// Matemática elemental (mstack, mlongdiv): mismas expresiones que tests/Languages/en/elem_math.rs
use crate::common::*;
use anyhow::Result;

#[test]
fn addition_operator_left() -> Result<()> {
    let expr = "<math><mstack><mn>424</mn><msrow><mo>+</mo><none/><mn>33</mn></msrow><msline/></mstack></math>";
    test("es", "ClearSpeak", expr,
        "ejercicio de suma; 424, más, 33; es igual a; fin del ejercicio")?;
    return Ok(());
}

#[test]
fn addition_operator_right() -> Result<()> {
    let expr = "<math><mstack><mn>123</mn><msrow><mn>456</mn><mo>+</mo></msrow><msline/><mn>579</mn></mstack></math>";
    test("es", "ClearSpeak", expr,
        "ejercicio de suma; 123, más, 456, es igual a; 579; fin del ejercicio")?;
    return Ok(());
}

#[test]
fn subtraction_borrow_above() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mscarries crossout='updiagonalstrike'><mn>2</mn><mn>12</mn><mscarry crossout='none'><none/></mscarry></mscarries>
                        <mn>2,327</mn>
                        <msrow><mo>-</mo><mn>1,156</mn></msrow>
                        <msline/>
                        <mn>1,171</mn>
                        </mstack>
                        </math>"#;
    test("es", "ClearSpeak", expr,
        "ejercicio de resta; tachado y reserva 2 en la columna de las centenas, tachado y reserva 12 en la columna de las decenas; 2327, menos, 1156, es igual a; 1171; fin del ejercicio")?;
    return Ok(());
}

#[test]
fn subtraction_borrow_aboveleft() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mscarries location='nw'><none/><mscarry crossout='updiagonalstrike' location='n'><mn>2</mn></mscarry><mn>1</mn><none/></mscarries>
                        <mn>2,327</mn>
                        <msrow><mo>-</mo><mn>1,156</mn></msrow>
                        <msline/>
                        <mn>1,171</mn>
                        </mstack></math>"#;
    test("es", "ClearSpeak", expr,
        "ejercicio de resta; tachado y reserva 2 en la columna de las centenas, reserva 1 en la columna de las decenas; 2327, menos, 1156, es igual a; 1171; fin del ejercicio")?;
    return Ok(());
}

#[test]
fn subtraction_borrow_swedish() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mscarries><mscarry crossout='updiagonalstrike'><none/></mscarry><menclose notation='bottom'><mn>10</mn></menclose></mscarries>
                        <mn>52</mn>
                        <msrow><mo>-</mo><mn>7</mn></msrow>
                        <msline/>
                        <mn>45</mn>
                        </mstack></math>"#;
    test("es", "ClearSpeak", expr,
        "ejercicio de resta; tachado en la columna de las decenas, reserva 10 en la columna de las unidades, 52, menos, 7, es igual a; 45; fin del ejercicio")?;
    return Ok(());
}

#[test]
fn multiplication_simple() -> Result<()> {
    let expr = r#"<math><mstack>
                        <msgroup>
                          <mn>123</mn>
                          <msrow><mo>&#xD7;</mo><mn>321</mn></msrow>
                        </msgroup><msline/>
                        <msgroup shift='1'>
                            <mn>123</mn>
                            <mn>246</mn>
                            <mn>369</mn>
                        </msgroup>
                        <msline/>
                        </mstack></math>"#;
    test("es", "ClearSpeak", expr,
        "ejercicio de multiplicación; 123, por, 321, es igual a; 123, más, 246 en la columna de las decenas, más, 369 en la columna de las centenas; es igual a; fin del ejercicio")?;
    return Ok(());
}

#[test]
fn multiplication_carries() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mscarries><mn>1</mn><mn>1</mn><none/></mscarries>
                        <mscarries><mn>1</mn><mn>1</mn><none/></mscarries>
                        <mn>1,234</mn>
                        <msrow><mo>&#xD7;</mo><mn>4,321</mn></msrow>
                        <msline/>
                        <mscarries position='2'><mn>1</mn><none/><mn>1</mn><mn>1</mn><mn>1</mn><none/><mn>1</mn></mscarries>
                        <msgroup shift='1'>
                          <mn>1,234</mn>
                          <mn>24,68</mn>
                          <mn>370,2</mn>
                          <msrow position='1'><mn>4,936</mn></msrow>
                        </msgroup>
                        <msline/>
                        <mn>5,332,114</mn>
                        </mstack></math>"#;
    test("es", "ClearSpeak", expr,
        "ejercicio de multiplicación; reserva 1 en la columna de las centenas, reserva 1 en la columna de las decenas, fila siguiente; reserva 1 en la columna de las centenas, reserva 1 en la columna de las decenas; 1234, por, 4321, es igual a, reserva 1 en la columna de las unidades de millón, reserva 1 en la columna de las centenas de mil, reserva 1 en la columna de las decenas de mil, reserva 1 en la columna de las unidades de mil, reserva 1 en la columna de las centenas; 1234, más, 24 68 en la columna de las decenas, más, 370 2 en la columna de las centenas, más, 4 936 en la columna de las unidades de mil, es igual a; 5332114; fin del ejercicio")?;
    return Ok(());
}

#[test]
fn repeating_decimal_line_over_3() -> Result<()> {
    let expr = r#"<math><mstack decimalcharacter=',' stackalign='right'><msline length='1'/><mn>0,3333</mn></mstack></math>"#;
    test("es", "ClearSpeak", expr,
        "el decimal periódico, 0 coma 3 3 3, seguido del dígito periódico, 3")?;
    return Ok(());
}

#[test]
fn repeating_decimal_line_over_fraction() -> Result<()> {
    let expr = r#"<math><mstack decimalcharacter=',' stackalign='right'><msline length='6'/><mn>0,142857</mn></mstack></math>"#;
    test("es", "ClearSpeak", expr,
        "el decimal periódico, 0 coma, seguido de los dígitos periódicos, 1 4 2 8 5 7")?;
    return Ok(());
}

#[test]
fn repeating_decimal_line_under_fraction() -> Result<()> {
    let expr = r#"<math><mstack decimalcharacter=',' stackalign='right'><mn>0,142857</mn><msline length='6'/></mstack></math>"#;
    test("es", "ClearSpeak", expr,
        "el decimal periódico, 0 coma, seguido de los dígitos periódicos, 1 4 2 8 5 7")?;
    return Ok(());
}

#[test]
fn repeating_decimal_dots_over_fraction() -> Result<()> {
    let expr = r#"<math><mstack stackalign='right'><msrow><mo>.</mo><none/><none/><none/><none/><mo>.</mo></msrow><mn>
0.142857</mn></mstack></math>"#;
    test("es", "ClearSpeak", expr,
        "el decimal periódico, 0 coma, seguido de los dígitos periódicos, 1 4 2 8 5 7")?;
    return Ok(());
}

#[test]
fn longdiv_lefttop() -> Result<()> {
    let expr = r#"<math><mlongdiv decimalcharacter=',' longdivstyle='lefttop'>
                        <mn>3</mn>
                        <mn>435,3</mn>
                        <mn>1306</mn>
                        <msgroup position='2' shift='-1'>
                          <msgroup>
                            <mn>12</mn>
                            <msline length='2'/>
                            </msgroup>
                            <msgroup>
                            <mn>10</mn>
                            <mn>9</mn>
                            <msline length='2'/>
                            </msgroup>
                            <msgroup>
                            <mn>16</mn>
                            <mn>15</mn>
                            <msline length='2'/>
                            <mn>1,0</mn>
                            </msgroup>
                            <msgroup position='-1'>
                            <mn>9</mn>
                            <msline length='3'/>
                            <mn>1</mn>
                            </msgroup>
                        </msgroup>
                        </mlongdiv></math>"#;
    test("es", "ClearSpeak", expr,
        "1306, dividido por 3, es igual a, 435,3; procedimiento; 3 por, 4 en la columna de las centenas es igual a 12 en la columna de las centenas; 1306 en la columna de las unidades, menos, 12 en la columna de las centenas es igual a 1 en la columna de las centenas; siguiente paso: 3 por, 3 en la columna de las decenas es igual a 9 en la columna de las decenas; 10 en la columna de las decenas, menos, 9 en la columna de las decenas es igual a 1 en la columna de las decenas; siguiente paso: 3 por, 5 en la columna de las unidades es igual a 15; 16 en la columna de las unidades, menos, 15 en la columna de las unidades es igual a 1 en la columna de las unidades; siguiente paso: 3 por, 3 en la columna de las décimas es igual a 9 en la columna de las décimas; 1,0 en la columna de las unidades, menos, 9 en la columna de las décimas es igual a 1 en la columna de las décimas, fin de la división")?;
    return Ok(());
}

#[test]
fn addition_mn_rows() -> Result<()> {
    let expr = r#"<math><mstack>
                            <mn>123</mn>
                            <mn>98</mn>
                            <msrow><mo>+</mo><mn>456</mn></msrow>
                            <msline></msline>
                            <mn>677</mn>
                        </mstack></math>"#;
    test("es", "ClearSpeak", expr,
        "ejercicio de suma; 123, más, 98, más, 456, es igual a; 677; fin del ejercicio")?;
    return Ok(());
}

#[test]
fn formatted_subtraction_stack() -> Result<()> {
    let expr = r#"<math><mstack><mn>1,234,567.23</mn><msrow><mo>-</mo><mn>6 543.98</mn></msrow><msline></msline></mstack></math>"#;
    test("es", "ClearSpeak", expr,
        "ejercicio de resta; 1234567,23, menos, 6543,98; es igual a; fin del ejercicio")?;
    return Ok(());
}

#[test]
fn carry_formatted_subtraction() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mscarries crossout='updiagonalstrike'><mn>2</mn><mn>12</mn><none/></mscarries>
                        <mn>2,327</mn>
                        <msrow><mo>-</mo><mn>1,156</mn></msrow>
                        <msline/>
                        <mn>1,171</mn>
                        </mstack></math>"#;
    test("es", "ClearSpeak", expr,
        "ejercicio de resta; tachado y reserva 2 en la columna de las centenas, tachado y reserva 12 en la columna de las decenas; 2327, menos, 1156, es igual a; 1171; fin del ejercicio")?;
    return Ok(());
}

/// Uses the default decimal point '.', so this checks that '435.3' is spoken with the Spanish ',' ("435,3").
#[test]
fn longdiv_msgroup() -> Result<()> {
    let expr = r#"<math><mlongdiv longdivstyle='lefttop'><mn>3</mn><mn>435.3</mn><mn>1306</mn><msgroup position='2' 
         shift='-1'><msgroup><mn>12</mn><msline length='2'/></msgroup><msgroup><mn>10</mn><mn>9</mn><msline 
         length='2'/></msgroup></msgroup></mlongdiv></math>"#;
    test("es", "ClearSpeak", expr,
        "ejercicio de división, 1306, dividido por 3, es igual a, 435,3; procedimiento; 3 por, 4 en la columna de las centenas es igual a 12 en la columna de las centenas; 1306 en la columna de las unidades, menos, 12 en la columna de las centenas es igual a 1 en la columna de las centenas; siguiente paso: 3 por, 3 en la columna de las decenas es igual a 9 en la columna de las decenas; 10 en la columna de las decenas, menos, 9 en la columna de las decenas es igual a, fin de la división")?;
    return Ok(());
}

#[test]
fn addition_stack() -> Result<()> {
    let expr = r#"<math><mstack>
                        <msrow><mo>+</mo><mn>2</mn><mn>7</mn></msrow>
                        <msrow><mn>1</mn><mn>4</mn></msrow>
                        <msline/>
                        <msrow><mn>4</mn><mn>1</mn></msrow>
                        </mstack></math>"#;
    test("es", "ClearSpeak", expr,
        "ejercicio de suma; 27, más, 14, es igual a; 41; fin del ejercicio")?;
    return Ok(());
}

#[test]
fn subtraction_stack() -> Result<()> {
    let expr = r#"<math><mstack><msrow><mo>−</mo><mn>5</mn><mn>0</mn><mn>5</mn></msrow><msrow><mn>2</mn><mn>2</mn>
<mn>5</mn></msrow><msline/><msrow><mn>2</mn><mn>8</mn><mn>0</mn></msrow></mstack></math>"#;
    test("es", "ClearSpeak", expr,
        "ejercicio de resta; 505, menos, 225, es igual a; 280; fin del ejercicio")?;
    return Ok(());
}

#[test]
fn simple_longdiv() -> Result<()> {
    let expr = r#"<math><mlongdiv><mn>3</mn><mn>435</mn><mn>1306</mn></mlongdiv></math>"#;
    test("es", "ClearSpeak", expr,
        "ejercicio de división 1306 dividido por 3 es igual a 435, fin de la división")?;
    return Ok(());
}

#[test]
fn carry_row() -> Result<()> {
    let expr = r#"<math display="block"><mstack stackalign="right">
      <mscarries><mn>1</mn><none/><none/></mscarries>
      <msrow><mn>8</mn><mn>3</mn></msrow>
      <msrow><mo>+</mo><mrow/><mn>4</mn><mn>5</mn></msrow>
      <msline/>
      <msrow><mn>1</mn><mn>2</mn><mn>8</mn></msrow>
      </mstack></math>"#;
    test("es", "ClearSpeak", expr,
        "ejercicio de suma; reserva 1 en la columna de las centenas; 83, más, 45, es igual a; 128; fin del ejercicio")?;
    return Ok(());
}

#[test]
fn multiplication_shifted_partial_product() -> Result<()> {
    let expr = r#"<math><mstack>
                        <mn>123</mn>
                        <msrow><mo>&#xD7;</mo><mn>21</mn></msrow>
                        <msline/>
                        <mn>123</mn>
                        <msrow position='1'><mn>246</mn></msrow>
                        <msline/>
                        <mn>2583</mn>
                        </mstack></math>"#;
    test("es", "ClearSpeak", expr,
        "ejercicio de multiplicación; 123, por, 21, es igual a; 123, más, 246 en la columna de las decenas, es igual a; 2583; fin del ejercicio")?;
    return Ok(());
}

#[test]
fn longdiv_shifted_row() -> Result<()> {
    let expr = r#"<math><mlongdiv longdivstyle='lefttop'>
                        <mn>3</mn>
                        <mn>43</mn>
                        <mn>130</mn>
                        <msrow position='1'><mn>12</mn></msrow>
                        <msline/>
                        <mn>10</mn>
                        <mn>9</mn>
                        <msline/>
                        <mn>1</mn>
                        </mlongdiv></math>"#;
    test("es", "ClearSpeak", expr,
        "ejercicio de división, 130, dividido por 3, es igual a, 43; procedimiento; 3 por, 4 en la columna de las decenas es igual a 12 en la columna de las decenas; 130 en la columna de las unidades, menos, 12 en la columna de las decenas es igual a 1 en la columna de las decenas; siguiente paso: 3 por, 3 en la columna de las unidades es igual a 9; 10 en la columna de las unidades, menos, 9 en la columna de las unidades es igual a 1 en la columna de las unidades, fin de la división")?;
    return Ok(());
}

#[test]
fn carries_without_place_values() -> Result<()> {
    let expr = r#"<math><mstack decimalcharacter=',' stackalign='right'>
                        <mscarries><mn>1</mn><none/><none/></mscarries>
                        <mn>1204,5</mn>
                        <msrow><mo>+</mo><mn>3,125</mn></msrow>
                        <msline/>
                        <mn>1207,625</mn>
                        </mstack></math>"#;
    test("es", "ClearSpeak", expr,
        "ejercicio de suma; reserva 1 en la columna 6; 1204,5, más, 3,125, es igual a; 1207,625; fin del ejercicio")?;
    return Ok(());
}
