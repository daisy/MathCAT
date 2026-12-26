//! Tests for rules that no other Spanish test used (found with `audit-translations --rule-coverage`).

use crate::common::*;
use anyhow::Result;

fn test_all(style: &str, tests: &[(&str, &str)]) -> Result<()> {
    for (mathml, speech) in tests {
        test("es", style, &format!("<math>{mathml}</math>"), speech)?;
    }
    return Ok(());
}

fn test_overview(tests: &[(&str, &str)]) -> Result<()> {
    for (mathml, speech) in tests {
        init_nav("es", &format!("<math>{mathml}</math>"))?;
        let overview = get_overview_text()?;
        assert_eq!(*speech, overview.split_whitespace().collect::<Vec<_>>().join(" "), "overview of {mathml}");
    }
    return Ok(());
}

const LONG_SUM: &str = "<mrow><mi>a</mi><mo>+</mo><mi>b</mi><mo>+</mo><mi>c</mi><mo>+</mo><mi>d</mi></mrow>";
const TABLE_2X2: &str = "<mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr><mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr></mtable>";

#[test]
fn overview_fractions_and_roots() -> Result<()> {
    return test_overview(&[
        ("<mfrac><mn>1</mn><mn>2</mn></mfrac>", "1 partido por 2"),
        (&format!("<mfrac>{LONG_SUM}<mn>2</mn></mfrac>"), "fracción"),
        ("<msqrt><mi>x</mi></msqrt>", "la raíz cuadrada de x"),
        (&format!("<msqrt>{LONG_SUM}</msqrt>"), "la raíz cuadrada"),
        ("<mroot><mi>x</mi><mn>3</mn></mroot>", "la raíz cúbica de x"),
        ("<mroot><mi>x</mi><mn>5</mn></mroot>", "la raíz quinta de x"),
        ("<mroot><mi>x</mi><mi>n</mi></mroot>", "la raíz enésima de x"),
        (&format!("<mroot>{LONG_SUM}<mn>3</mn></mroot>"), "la raíz cúbica"),
    ]);
}

#[test]
fn overview_rows_and_matrices() -> Result<()> {
    return test_overview(&[
        (LONG_SUM, "a más b más c etc."),
        (&format!("<mrow><mo>(</mo>{TABLE_2X2}<mo>)</mo></mrow>"), "la matriz 2 por 2"),
        (&format!("<mrow><mo>|</mo>{TABLE_2X2}<mo>|</mo></mrow>"), "el determinante 2 por 2"),
    ]);
}

#[test]
fn inverse_functions() -> Result<()> {
    for (name, speech) in [
        ("arccos", "arco coseno"),
        ("arcsec", "arco secante"),
        ("arccsc", "arco cosecante"),
        ("arccot", "arco cotangente"),
        ("arccosh", "argumento coseno hiperbólico"),
        ("arctanh", "argumento tangente hiperbólica"),
        ("arcsech", "argumento secante hiperbólica"),
        ("arccsch", "argumento cosecante hiperbólica"),
        ("arccoth", "argumento cotangente hiperbólica"),
    ] {
        test("es", "ClearSpeak", &format!("<math><mi>{name}</mi><mo>&#x2061;</mo><mi>x</mi></math>"), &format!("{speech} de x"))?;
    }
    return Ok(());
}

#[test]
fn derivative_intent_order() -> Result<()> {
    for (order, speech) in [
        ("<mn arg='n'>1</mn>", "la derivada de f respecto de x"),
        ("<mn arg='n'>2</mn>", "la derivada segunda de f respecto de x"),
        ("<mn arg='n'>3</mn>", "la derivada tercera de f respecto de x"),
        ("<mn arg='n'>4</mn>", "la derivada cuarta de f respecto de x"),
        ("<mn arg='n'>5</mn>", "la derivada de orden 5 de f respecto de x"),
        ("<mi arg='n'>n</mi>", "la derivada enésima de f respecto de x"),
    ] {
        let mathml = format!("<math><mrow intent='derivative($f,$x,$n)'><mi arg='f'>f</mi><mi arg='x'>x</mi>{order}</mrow></math>");
        test("es", "ClearSpeak", &mathml, speech)?;
    }
    return Ok(());
}

#[test]
fn other_intents() -> Result<()> {
    return test_all("ClearSpeak", &[
        ("<mrow intent='point($x,$y)'><mo>(</mo><mn arg='x'>1</mn><mo>,</mo><mn arg='y'>2</mn><mo>)</mo></mrow>", "el punto 1 coma 2"),
        ("<mi intent='real-part'>R</mi>", "la parte real"),
        ("<mi intent='imaginary-part'>I</mi>", "la parte imaginaria"),
        ("<mrow intent='measure-of-angle($a,$b,$c)'><mi arg='a'>a</mi><mi arg='b'>b</mi><mi arg='c'>c</mi></mrow>", "medida del ángulo a b c"),
        ("<mrow intent='invisible-separator($x,$y,$z)'><mi arg='x'>x</mi><mi arg='y'>y</mi><mi arg='z'>z</mi></mrow>", "x y z"),
        ("<mrow intent='apply-function($f,$x)'><mi arg='f'>f</mi><mi arg='x'>x</mi></mrow>", "f de x"),
        ("<mrow intent='power-indexed-by($f,$x)'><mi arg='f'>f</mi><mi arg='x'>x</mi></mrow>", "f sub x"),
        ("<mtable intent=':lines'><mtr><mtd><mi>x</mi><mo>=</mo><mn>1</mn></mtd></mtr><mtr><mtd><mi>y</mi><mo>=</mo><mn>2</mn></mtd></mtr></mtable>",
         "2 líneas; línea 1; x es igual a 1; línea 2; y es igual a 2"),
    ]);
}

#[test]
fn silent_and_pause_properties() -> Result<()> {
    let silent = ("<mi>x</mi><mo intent=':silent'>+</mo><mn intent=':silent'>3</mn>", "x");
    test_all("ClearSpeak", &[silent, ("<mi>x</mi><mi intent=':pause-long'>y</mi><mi>z</mi>", "x; y z")])?;
    return test_all("SimpleSpeak", &[silent, ("<mi>x</mi><mi intent=':pause-short'>y</mi><mi>z</mi>", "x, y z")]);
}

#[test]
fn negative_number_in_intent() -> Result<()> {
    let tests = [("<mrow intent='power($b,-4)'><mi arg='b'>x</mi></mrow>", "x elevado a menos 4")];
    test_all("ClearSpeak", &tests)?;
    return test_all("SimpleSpeak", &tests);
}

#[test]
fn literal_property() -> Result<()> {
    return test_all("ClearSpeak", &[
        ("<msub intent=':literal'><mi>x</mi><mn>1</mn></msub>", "x sub 1"),
        ("<msubsup intent=':literal'><mi>x</mi><mn>1</mn><mn>2</mn></msubsup>", "x sub 1 superíndice 2 fin de superíndice"),
        ("<msqrt intent=':literal'><mi>x</mi></msqrt>", "la raíz de x, fin de raíz"),
        ("<mfrac intent=':literal'><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>c</mi></mfrac>", "inicio, a más b, partido por c, fin"),
        ("<mtable intent=':literal'><mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr></mtable>",
         "tabla con 1 fila y 2 columnas; fila 1; columna 1; 1, columna 2; 2"),
    ]);
}

#[test]
fn sign_after_number_in_parentheses() -> Result<()> {
    let expr = "<math><mrow><mo>(</mo><mrow><mo>-</mo><mn>2</mn></mrow><mo>)</mo></mrow><mo>+</mo>\
                <mrow><mo>(</mo><mrow><mo>+</mo><mn>1</mn></mrow><mo>)</mo></mrow></math>";
    return test_prefs("es", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "2 negativo más 1 positivo");
}

#[test]
fn mixed_number_and_decimal_power() -> Result<()> {
    return test_all("SimpleSpeak", &[
        ("<mn>3</mn><mfrac><mn>1</mn><mn>2</mn></mfrac>", "3 enteros y un medio"),
        ("<mn>3</mn><mfrac><mn>7</mn><mn>8</mn></mfrac>", "3 enteros y 7 octavos"),
        ("<msup><mn>3</mn><mn>5,0</mn></msup>", "3 elevado a 5 coma 0"),
        ("<msup><mi>x</mi><mtext>hola</mtext></msup>", "x elevado a hola"),
    ]);
}

#[test]
fn nested_negative_square() -> Result<()> {
    return test_all("ClearSpeak", &[
        ("<msup><mi>e</mi><mrow><mo>-</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></msup>", "e elevado a menos x al cuadrado fin de exponente"),
        ("<msup><mi>e</mi><mrow><mo>-</mo><mfrac><mn>1</mn><mn>2</mn></mfrac><msup><mi>x</mi><mn>2</mn></msup></mrow></msup>",
         "e elevado a menos un medio x al cuadrado"),
    ]);
}

#[test]
fn units_dates_and_text() -> Result<()> {
    return test_all("ClearSpeak", &[
        ("<mo>$</mo><mn>5</mn>", "5 pesos"),
        ("<mo>€</mo><mn>1</mn>", "un euro"),
        ("<mn>5</mn><mtext>€</mtext>", "5 euros"),
        ("<mn>1</mn><mi>℃</mi>", "un grado Celsius"),
        ("<mn>1</mn><mi>℉</mi>", "un grado Fahrenheit"),
        ("<mi intent=':time'>9:30</mi>", "las 9 y media"),
        ("<mn intent=':time'>9:30</mn>", "las 9 y media"),
        ("<mi intent=':date'>15/03/2002</mi>", "15 de marzo de 2002"),
        ("<mn>1</mn><mi>.º</mi>", "primero"),
        ("<mn>1</mn><msup><mo>.</mo><mi>o</mi></msup>", "primero"),
        ("<ms>hola</ms>", "la cadena, hola"),
        ("<menclose notation='box'><mtext>&#xA0;</mtext></menclose>", "recuadro vacío"),
    ]);
}

#[test]
fn limits_norms_and_quantifiers() -> Result<()> {
    return test_all("ClearSpeak", &[
        ("<munder><mo>lim</mo><mrow><mi>x</mi><mo>→</mo><msup><mn>0</mn><mo>+</mo></msup></mrow></munder><mi>x</mi>",
         "el límite cuando x tiende a 0 por la derecha, de x"),
        ("<munder><mo>lim</mo><mrow><mi>x</mi><mo>→</mo><msup><mn>0</mn><mo>-</mo></msup></mrow></munder><mi>x</mi>",
         "el límite cuando x tiende a 0 por la izquierda, de x"),
        ("<msub><mrow><mo>‖</mo><mi>v</mi><mo>‖</mo></mrow><mn>2</mn></msub>", "la norma 2 de v"),
        ("<mo>∃</mo><mo>!</mo><mi>x</mi>", "existe un único x"),
    ]);
}

#[test]
fn chemistry_gas_and_hydrate() -> Result<()> {
    return test_all("ClearSpeak", &[
        ("<msub><mi>CO</mi><mn>2</mn></msub><mo>↑</mo>", "mayúscula c, mayúscula o, sub 2; desprendimiento gaseoso"),
        ("<mi>Cu</mi><mi>S</mi><msub><mi>O</mi><mn>4</mn></msub><mo>⋅</mo><mn>5</mn><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi>",
         "mayúscula c u; mayúscula s, mayúscula o, sub 4, punto 5; mayúscula h, sub 2, mayúscula o"),
    ]);
}

#[test]
fn determinant_4x4() -> Result<()> {
    let row = "<mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr>";
    let expr = format!("<math><mrow><mo>|</mo><mtable>{row}{row}{row}{row}</mtable><mo>|</mo></mrow></math>");
    let speech = (1..=4).map(|i| format!("; fila {i}; columna 1; 1, columna 2; 2, columna 3; 3, columna 4; 4")).collect::<String>();
    return test("es", "ClearSpeak", &expr, &format!("el determinante 4 por 4{speech}"));
}

#[test]
fn elem_math_empty_carries() -> Result<()> {
    // una reserva vacía y tachada, escrita de varias formas
    for cell in ["<none/>", "<mscarry><none/></mscarry>", "<menclose notation='updiagonalstrike'><none/></menclose>",
                 "<mn>&#xA0;</mn>", "<mtext>&#xA0;</mtext>"] {
        test("es", "ClearSpeak", &carries(cell), &carries_speech("tachado"))?;
    }
    test("es", "ClearSpeak", &carries("<mscarry><mn>2</mn></mscarry>"), &carries_speech("tachado y reserva 2"))?;
    return test("es", "ClearSpeak", &carries("<mscarry crossout='none'><mn>2</mn></mscarry>"), &carries_speech("reserva 2"));
}

fn carries(cell: &str) -> String {
    return format!("<math><mstack><mscarries crossout='updiagonalstrike' location='n'><mn>4</mn>{cell}<mn>9</mn><mn>14</mn></mscarries>\
                    <mn>5204</mn><msrow><mo>-</mo><mn>627</mn></msrow><msline/><mn>4577</mn></mstack></math>");
}

fn carries_speech(cell: &str) -> String {
    return format!("ejercicio de resta; tachado y reserva 4 en la columna de las unidades de mil, {cell} en la columna de las centenas, \
                    tachado y reserva 9 en la columna de las decenas, tachado y reserva 14 en la columna de las unidades; \
                    5204, menos, 627, es igual a; 4577; fin del ejercicio");
}

#[test]
fn long_division_with_decimal_quotient() -> Result<()> {
    let expr = "<math><mstyle decimalpoint=','><mlongdiv longdivstyle='stackedrightright'>\
                  <mn>3</mn><mn>435,3</mn><mn>1306</mn>\
                  <msgroup position='2' shift='-1'>\
                    <msgroup><mn>12</mn><msline length='2'/></msgroup>\
                    <msgroup><mn>10</mn><mn>9</mn><msline length='2'/></msgroup>\
                    <msgroup><mn>16</mn><mn>15</mn><msline length='2'/><mn>1,0</mn></msgroup>\
                    <msgroup position='-1'><mn>9</mn><msline length='3'/><mn>1</mn></msgroup>\
                  </msgroup></mlongdiv></mstyle></math>";
    return test("es", "ClearSpeak", expr,
        "1306, dividido por 3, es igual a, 435,3; procedimiento; \
         3 por, 4 en la columna de las centenas es igual a 12 en la columna de las centenas; \
         1306 en la columna de las unidades, menos, 12 en la columna de las centenas es igual a 1 en la columna de las centenas; \
         siguiente paso: 3 por, 3 en la columna de las decenas es igual a 9 en la columna de las decenas; \
         10 en la columna de las decenas, menos, 9 en la columna de las decenas es igual a 1 en la columna de las decenas; \
         siguiente paso: 3 por, 5 en la columna de las unidades es igual a 15; \
         16 en la columna de las unidades, menos, 15 en la columna de las unidades es igual a 1 en la columna de las unidades; \
         siguiente paso: 3 por, 3 en la columna de las décimas es igual a 9 en la columna de las décimas; \
         1,0 en la columna de las unidades, menos, 9 en la columna de las décimas es igual a 1 en la columna de las décimas, \
         fin de la división");
}
