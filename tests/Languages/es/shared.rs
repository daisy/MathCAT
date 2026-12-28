/// Tests for rules shared between various speech styles:
/// *  modified var
use crate::common::*;
use anyhow::Result;

#[test]
fn contractions() -> Result<()> {
    // "de" + "el" vienen de reglas distintas y se contraen en "del"
    let expr = "<math><mi>max</mi><mrow><mo>{</mo><mi>a</mi><mo>,</mo><mi>b</mi><mo>}</mo></mrow></math>";
    test("es", "SimpleSpeak", expr, "el máximo del conjunto a coma, b")?;
    test("es", "ClearSpeak", expr, "el máximo del conjunto a coma, b")?;
    // "de él" no se toca
    let expr = "<math><mi>f</mi><mo>(</mo><mtext>de él</mtext><mo>)</mo></math>";
    test("es", "SimpleSpeak", expr, "f de, abrir paréntesis de él cerrar paréntesis")?;
    return Ok(());
}

#[test]
fn modified_vars() -> Result<()> {
    let expr = "<math> <mrow>
        <mover> <mi>a</mi> <mo>`</mo> </mover>
        <mover> <mi>b</mi> <mo>~</mo> </mover>
        <mover> <mi>c</mi> <mo>&#x0306;</mo> </mover>
        <mover> <mi>b</mi> <mo>&#x030c;</mo> </mover>
        <mover> <mi>c</mi> <mo>`</mo> </mover>  <mo>+</mo>
        <mover> <mi>r</mi> <mo>ˇ</mo> </mover>  <mo>+</mo>
        <mover> <mi>x</mi> <mo>.</mo> </mover>
        <mover> <mi>y</mi> <mo>&#x2D9;</mo> </mover>
        <mover> <mi>z</mi> <mo>&#x00A8;</mo> </mover>
        <mover> <mi>u</mi> <mo>&#x20DB;</mo> </mover>
        <mover> <mi>v</mi> <mo>&#x20DC;</mo> </mover> <mo>+</mo>
        <mover> <mi>x</mi> <mo>^</mo> </mover> <mo>+</mo>
        <mover> <mi>t</mi> <mo>→</mo> </mover>
        </mrow> </math>";
    test("es", "SimpleSpeak", expr, 
        "a acento grave, b tilde, c breve, b carón, c acento grave; más r carón más; x punto, y punto, z diéresis, u tres puntos, v cuatro puntos; más x sombrero, más vector t")?;
            return Ok(());

}

#[test]
fn ordinals() -> Result<()> {
    // ordinales como llegan desde LaTeX (luamml): la letra marca el género, el plural y el apócope
    let cases = [
        // 1\text{.\textsuperscript{o}}
        ("<math><mn>1</mn><mtext>.o</mtext></math>", "primero"),
        ("<math><mn>2</mn><mtext>.a</mtext></math>", "segunda"),
        ("<math><mn>3</mn><mtext>.er</mtext></math>", "tercer"),
        ("<math><mn>2</mn><mtext>.os</mtext></math>", "segundos"),
        ("<math><mn>1</mn><mtext>.as</mtext></math>", "primeras"),
        ("<math><mn>13</mn><mtext>.er</mtext></math>", "decimotercer"),
        ("<math><mn>21</mn><mtext>.a</mtext></math>", "vigésima primera"),
        ("<math><mn>30</mn><mtext>.o</mtext></math>", "trigésimo"),
        ("<math><mn>99</mn><mtext>.o</mtext></math>", "nonagésimo noveno"),
        // 1.\text{º}, \text{1.\textsuperscript{o}}
        ("<math><mn>1</mn><mo>.</mo><mtext>º</mtext></math>", "primero"),
        ("<math><mn>2</mn><mo>.</mo><mtext>ª</mtext></math>", "segunda"),
        ("<math><mtext>1.o</mtext></math>", "primero"),
        // 1.^{\text{o}} y 1^{\text{o}}
        ("<math><mn>1</mn><msup><mo>.</mo><mtext>o</mtext></msup></math>", "primero"),
        ("<math><mn>3</mn><msup><mo>.</mo><mtext>er</mtext></msup></math>", "tercer"),
        // sin punto no es ordinal (suele ser un grado mal escrito: 30º)
        ("<math><mn>1</mn><mtext>º</mtext></math>", "1 ordinal masculino"),
        // dentro de una fórmula
        ("<math><msub><mi>a</mi><mrow><mn>1</mn><mtext>.o</mtext></mrow></msub><mo>+</mo><msub><mi>a</mi><mrow><mn>2</mn><mtext>.o</mtext></mrow></msub></math>",
            "a sub primero fin de sub; más, a sub segundo fin de sub"),
        ("<math><mtext>el </mtext><mn>1</mn><mtext>.er término es </mtext><msub><mi>a</mi><mn>1</mn></msub></math>",
            "el primer término es a sub 1"),
        // no son ordinales
        ("<math><mn>100</mn><mtext>.o</mtext></math>", "100 .o"),
        ("<math><mn>2</mn><mo>.</mo><mi>a</mi></math>", "2 punto a"),
        ("<math><msup><mn>2</mn><mi>a</mi></msup></math>", "2 elevado a a"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
        test("es", "SimpleSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn limit_sup_inf() -> Result<()> {
    // \limsup y \liminf: "límite superior/inferior" (Rules/Intent los llama limit-sup y limit-inf), con "de" como lim
    let sup = "<math><munder><mo>lim sup</mo><mrow><mi>n</mi><mo>→</mo><mi>∞</mi></mrow></munder><msub><mi>a</mi><mi>n</mi></msub></math>";
    let inf = "<math><munder><mo>lim&#x2009;inf</mo><mrow><mi>n</mi><mo>→</mo><mi>∞</mi></mrow></munder><msub><mi>a</mi><mi>n</mi></msub></math>";
    let mi = "<math><munder><mi>limsup</mi><mrow><mi>n</mi><mo>→</mo><mi>∞</mi></mrow></munder><msub><mi>a</mi><mi>n</mi></msub></math>";
    test("es", "ClearSpeak", sup, "el límite superior cuando n tiende a infinito, de a sub n")?;
    test("es", "SimpleSpeak", inf, "el límite inferior cuando n tiende a infinito, de a sub n")?;
    test("es", "ClearSpeak", mi, "el límite superior cuando n tiende a infinito, de a sub n")?;
    test_prefs("es", "SimpleSpeak", vec![("Verbosity", "Terse")], sup, "lím sup cuando n tiende a infinito; a sub n")?;
    return Ok(());
}

#[test]
fn min_max_with_condition() -> Result<()> {
    // la condición va al final, como se dice: "el mínimo de f de x cuando x pertenece a A"
    let min = "<math><munder><mo movablelimits=\"true\">min</mo><mrow><mi>x</mi><mo>∈</mo><mi>A</mi></mrow></munder><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>";
    let sup = "<math><munder><mo movablelimits=\"true\">sup</mo><mrow><mi>x</mi><mo>&gt;</mo><mn>0</mn></mrow></munder><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>";
    let plus = "<math><munder><mo movablelimits=\"true\">min</mo><mrow><mi>x</mi><mo>∈</mo><mi>A</mi></mrow></munder><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>+</mo><mn>1</mn></math>";
    test("es", "ClearSpeak", min, "el mínimo de f de x, cuando x pertenece a mayúscula a")?;
    test("es", "SimpleSpeak", sup, "el supremo de f de x, cuando x es mayor que 0")?;
    test("es", "ClearSpeak", plus, "el mínimo de f de x, cuando x pertenece a mayúscula a; más 1")?;
    test_prefs("es", "SimpleSpeak", vec![("Verbosity", "Terse")], min, "mín de f x, cuando x pertenece a mayúscula a")?;
    return Ok(());
}

#[test]
fn spoken_function_names() -> Result<()> {
  // CMU 2024 (p. 62, 70): sup, ínf, Card; también el grado y el argumento principal
  let cases = [
    ("<math><mi>sup</mi><mo>⁡</mo><mi>A</mi></math>", "el supremo de mayúscula a"),
    ("<math><mi>inf</mi><mo>⁡</mo><mi>A</mi></math>", "el ínfimo de mayúscula a"),
    ("<math><mi>ínf</mi><mi>𝐴</mi></math>", "el ínfimo de mayúscula a"),
    ("<math><mi>Card</mi><mo>⁡</mo><mi>A</mi></math>", "el cardinal de mayúscula a"),
    ("<math><mi>gr</mi><mo>(</mo><mi>P</mi><mo>)</mo></math>", "el grado de mayúscula p"),
    ("<math><mi>deg</mi><mo>⁡</mo><mi>P</mi></math>", "el grado de mayúscula p"),
    ("<math><mi>Arg</mi><mo>⁡</mo><mi>z</mi></math>", "el argumento principal de z"),
    ("<math><mi>Ln</mi><mo>⁡</mo><mi>x</mi></math>", "el logaritmo natural de x"),
    // forma española de las funciones hiperbólicas
    ("<math><mi>sh</mi><mo>⁡</mo><mi>x</mi></math>", "seno hiperbólico de x"),
    ("<math><mi>ch</mi><mo>⁡</mo><mi>x</mi></math>", "coseno hiperbólico de x"),
    ("<math><mi>th</mi><mo>⁡</mo><mi>x</mi></math>", "tangente hiperbólica de x"),
    ("<math><mi>argsh</mi><mo>⁡</mo><mi>x</mi></math>", "argumento seno hiperbólico de x"),
    ("<math><mi>argch</mi><mo>⁡</mo><mi>x</mi></math>", "argumento coseno hiperbólico de x"),
    ("<math><mi>argth</mi><mo>⁡</mo><mi>x</mi></math>", "argumento tangente hiperbólica de x"),
    // "c h" es un producto, no "ch"
    ("<math><mi>c</mi><mi>h</mi></math>", "c h"),
  ];
  for (expr, speech) in cases {
    test("es", "ClearSpeak", expr, speech)?;
  }
  return Ok(());
}

#[test]
fn limit_and_max_as_subscript() -> Result<()> {
  // \lim y \max dentro del texto (msub) se leen como en display (munder); "lím" con tilde es "lim"
  for tag in ["munder", "msub"] {
    let expr = format!("<math><{tag}><mi>lím</mi><mrow><mi>x</mi><mo>→</mo><msup><mn>0</mn><mo>+</mo></msup></mrow></{tag}><mi>f</mi></math>");
    test("es", "ClearSpeak", &expr, "el límite cuando x tiende a 0 por la derecha, de f")?;
    let expr = format!("<math><{tag}><mi>lím sup</mi><mrow><mi>n</mi><mo>→</mo><mi>∞</mi></mrow></{tag}><msub><mi>a</mi><mi>n</mi></msub></math>");
    test("es", "ClearSpeak", &expr, "el límite superior cuando n tiende a infinito, de a sub n")?;
    let expr = format!("<math><{tag}><mi>mín</mi><mrow><mi>x</mi><mo>∈</mo><mi>A</mi></mrow></{tag}><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>");
    test("es", "ClearSpeak", &expr, "el mínimo de f de x, cuando x pertenece a mayúscula a")?;
    let expr = format!("<math><{tag}><mi>sup</mi><mrow><mi>x</mi><mo>∈</mo><mi>A</mi></mrow></{tag}><mi>f</mi></math>");
    test("es", "ClearSpeak", &expr, "el supremo de f, cuando x pertenece a mayúscula a")?;
    // solo un índice: "sobre i", como "la suma sobre i de"
    let expr = format!("<math><{tag}><mi>máx</mi><mi>i</mi></{tag}><msub><mi>a</mi><mi>i</mi></msub></math>");
    test("es", "ClearSpeak", &expr, "el máximo sobre i de a sub i")?;
  }
  return Ok(());
}

#[test]
fn logic_and_set_phrases() -> Result<()> {
  // "∼p" es la negación; "a ∼ b", "es similar a"
  test("es", "ClearSpeak", "<math><mo>~</mo><mi>p</mi></math>", "no p")?;
  test("es", "ClearSpeak", "<math><mi>p</mi><mo>∧</mo><mo>~</mo><mi>q</mi></math>", "p y no q")?;
  test("es", "ClearSpeak", "<math><mi>a</mi><mo>∼</mo><mi>b</mi></math>", "a es similar a b")?;
  // "∃₁ x", como "∃! x"
  test("es", "ClearSpeak", "<math><msub><mo>∃</mo><mn>1</mn></msub><mi>x</mi></math>", "existe un único x")?;
  // "Aᶜ": el complemento, como "∁A"; "x^c" sigue siendo una potencia
  test("es", "ClearSpeak", "<math><msup><mi>A</mi><mi>c</mi></msup></math>", "el complemento de mayúscula a")?;
  test("es", "SimpleSpeak", "<math><msup><mi>𝐴</mi><mi>𝑐</mi></msup></math>", "el complemento de mayúscula a")?;
  test("es", "ClearSpeak", "<math><msup><mi>x</mi><mi>c</mi></msup></math>", "x elevado a c")?;
  // "≝", como "≔"
  test("es", "ClearSpeak", "<math><mi>a</mi><mo>≝</mo><mi>b</mi></math>", "a es igual por definición a b")?;
  return Ok(());
}

#[test]
fn quantifiers() -> Result<()> {
  // "perteneciente a", como en los conjuntos ("los x pertenecientes a"); la desigualdad, sin "es"
  let cases = [
    ("<math><mo>∀</mo><mi>x</mi><mo>∈</mo><mi>A</mi></math>", "para todo x perteneciente a mayúscula a"),
    ("<math><mo>∃</mo><mi>x</mi><mo>∉</mo><mi>A</mi></math>", "existe x no perteneciente a mayúscula a"),
    ("<math><mo>∃!</mo><mi>x</mi><mo>∈</mo><mi>A</mi></math>", "existe un único x perteneciente a mayúscula a"),
    ("<math><msup><mo>∃</mo><mo>!</mo></msup><mi>x</mi></math>", "existe un único x"),
    ("<math><mo>∀</mo><mi>x</mi><mo>≠</mo><mn>0</mn></math>", "para todo x distinto de 0"),
    // después de ∀, el ":" o la coma son solo una pausa; después de ∃, "tal que"
    ("<math><mo>∀</mo><mi>x</mi><mo>∈</mo><mi>ℝ</mi><mo>:</mo><msup><mi>x</mi><mn>2</mn></msup><mo>≥</mo><mn>0</mn></math>",
     "para todo x perteneciente a los números reales; x al cuadrado es mayor o igual que 0"),
    ("<math><mo>∀</mo><mi>ε</mi><mo>&gt;</mo><mn>0</mn><mo>,</mo><mo>∃</mo><mi>δ</mi><mo>&gt;</mo><mn>0</mn></math>",
     "para todo épsilon mayor que 0; existe delta mayor que 0"),
    ("<math><mo>∃</mo><mi>x</mi><mo>∈</mo><mi>A</mi><mo>:</mo><mi>P</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>",
     "existe x perteneciente a mayúscula a, tal que mayúscula p de x"),
    ("<math><mo>∃</mo><mi>x</mi><mo>|</mo><mi>P</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>", "existe x tal que mayúscula p de x"),
    ("<math><mo>∃</mo><mi>x</mi><mo>/</mo><mi>P</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>", "existe, x tal que mayúscula p de x"),
    ("<math><mo>∃</mo><mi>x</mi><mo>∣</mo><mi>P</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>", "existe, x tal que mayúscula p de x"),
    // la condición como subíndice
    ("<math><msub><mo>∀</mo><mrow><mi>x</mi><mo>∈</mo><mi>A</mi></mrow></msub><mi>P</mi></math>", "para todo x perteneciente a mayúscula a; mayúscula p"),
    // sin cuantificador no cambia
    ("<math><mi>a</mi><mo>|</mo><mi>b</mi></math>", "a divide a b"),
    ("<math><mi>x</mi><mo>/</mo><mn>2</mn></math>", "x dividido por 2"),
  ];
  for (expr, speech) in cases {
    test("es", "ClearSpeak", expr, speech)?;
  }
  return Ok(());
}

#[test]
fn quantifier_over_a_list() -> Result<()> {
  let cases = [
    // la pertenencia es de todas las variables
    ("<math><mo>∀</mo><mi>x</mi><mo>,</mo><mi>y</mi><mo>∈</mo><mi>A</mi></math>",
     "para todo x, y pertenecientes a mayúscula a"),
    ("<math><mo>∀</mo><mi>x</mi><mo>,</mo><mi>y</mi><mo>∈</mo><mi>A</mi><mo>:</mo><mi>x</mi><mo>&lt;</mo><mi>y</mi></math>",
     "para todo x; y pertenecientes a mayúscula a; x es menor que y"),
    ("<math><mo>∀</mo><mi>x</mi><mo>,</mo><mi>y</mi><mo>,</mo><mi>z</mi><mo>∈</mo><mi>ℝ</mi></math>",
     "para todo x, y, z pertenecientes a los números reales"),
    ("<math><mo>∃</mo><mi>m</mi><mo>,</mo><mi>n</mi><mo>∈</mo><mi>ℤ</mi><mo>:</mo><mi>m</mi><mo>=</mo><mi>n</mi></math>",
     "existen m; n pertenecientes a los enteros, tal que m es igual a n"),
    // no es una lista: "∀x, x ∈ A", "∀x, f(x) ∈ A", o sin cuantificador
    ("<math><mo>∀</mo><mi>x</mi><mo>,</mo><mi>x</mi><mo>∈</mo><mi>A</mi></math>",
     "para todo x; x pertenece a mayúscula a"),
    ("<math><mo>∀</mo><mi>x</mi><mo>,</mo><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>∈</mo><mi>A</mi></math>",
     "para todo x; f de x pertenece a mayúscula a"),
    ("<math><mi>x</mi><mo>,</mo><mi>y</mi><mo>∈</mo><mi>A</mi></math>",
     "x coma; y pertenece a mayúscula a"),
  ];
  for (expr, speech) in cases {
    test("es", "ClearSpeak", expr, speech)?;
  }
  return Ok(());
}

#[test]
fn tilde_complement_and_capital_trig() -> Result<()> {
  let cases = [
    // "∼" delante de un número no es una negación
    ("<math><mo>∼</mo><mn>100</mn><mi intent=':unit'>km</mi></math>",
     "aproximadamente, 100 kilómetros"),
    ("<math><mi>x</mi><mo>=</mo><mo>~</mo><mn>5</mn></math>",
     "x es igual a aproximadamente 5"),
    ("<math><mo>~</mo><mo>(</mo><mi>p</mi><mo>∨</mo><mi>q</mi><mo>)</mo></math>",
     "no, abrir paréntesis p o q cerrar paréntesis"),
    // el complemento de una operación entre conjuntos
    ("<math><mo>(</mo><mi>A</mi><mo>∪</mo><mi>B</mi><msup><mo>)</mo><mi>c</mi></msup></math>",
     "el complemento de abrir paréntesis, mayúscula a unión mayúscula b; cerrar paréntesis"),
    ("<math><mo>(</mo><mi>a</mi><mo>+</mo><mi>b</mi><msup><mo>)</mo><mi>c</mi></msup></math>",
     "abrir paréntesis, a más b, cerrar paréntesis elevado a c"),
    // Sen, Cos, Tg
    ("<math><mi>Sen</mi><mi>x</mi></math>",
     "seno x"),
    ("<math><mi>Cos</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>",
     "coseno de x"),
    ("<math><msup><mi>Tg</mi><mn>2</mn></msup><mi>x</mi></math>",
     "tangente al cuadrado de x"),
  ];
  for (expr, speech) in cases {
    test("es", "ClearSpeak", expr, speech)?;
  }
  return Ok(());
}

#[test]
fn literal_exclamation_mark() -> Result<()> {
  // solo el "!" es literal: no es un factorial ni "existe un único"
  test("es", "ClearSpeak", "<math><mn>5</mn><mo intent=':literal'>!</mo></math>", "5 signo de exclamación")?;
  test("es", "SimpleSpeak", "<math><mi>x</mi><mo intent=':literal'>!!</mo></math>", "x doble signo de exclamación")?;
  test("es", "ClearSpeak", "<math><mo>∃</mo><mo intent=':literal'>!</mo><mi>x</mi></math>", "existe signo de exclamación x")?;
  test("es", "ClearSpeak", "<math><mn>5</mn><mo>!</mo></math>", "factorial de 5")?;
  return Ok(());
}

#[test]
fn accented_operators_babel() -> Result<()> {
    // babel en español escribe lím, lím sup, lím ínf, mín, máx e ínf con tilde
    let lim = |op: &str| format!("<math><munder><mo>{op}</mo><mrow><mi>n</mi><mo>→</mo><mi>∞</mi></mrow></munder><msub><mi>a</mi><mi>n</mi></msub></math>");
    let op = |op: &str| format!("<math><munder><mo movablelimits=\"true\">{op}</mo><mrow><mi>x</mi><mo>∈</mo><mi>A</mi></mrow></munder><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>");
    test("es", "ClearSpeak", &lim("lím sup"), "el límite superior cuando n tiende a infinito, de a sub n")?;
    test("es", "ClearSpeak", &lim("lím ínf"), "el límite inferior cuando n tiende a infinito, de a sub n")?;
    test("es", "SimpleSpeak", &lim("lím&#x2009;sup"), "el límite superior cuando n tiende a infinito, de a sub n")?;
    test("es", "ClearSpeak", &op("mín"), "el mínimo de f de x, cuando x pertenece a mayúscula a")?;
    test("es", "SimpleSpeak", &op("máx"), "el máximo de f de x, cuando x pertenece a mayúscula a")?;
    test("es", "ClearSpeak", &op("ínf"), "el ínfimo de f de x, cuando x pertenece a mayúscula a")?;
    return Ok(());
}

#[test]
fn limit() -> Result<()> {
    let expr = "<math>
            <munder>
            <mo>lim</mo>
            <mrow>  <mi>x</mi> <mo>&#x2192;</mo>  <mn>0</mn>  </mrow>
            </munder>
            <mrow>
            <mfrac>
                <mrow>  <mi>sin</mi>  <mo>&#x2061;</mo> <mi>x</mi> </mrow>
                <mi>x</mi>
            </mfrac>
            </mrow>
        </math>";
    test("es", "SimpleSpeak", expr, "el límite cuando x tiende a 0, de, fracción, seno de x, partido por x, fin de fracción")?;
    test_prefs("es", "SimpleSpeak", vec![("Impairment", "LearningDisability")], expr,
            "el límite cuando x tiende a 0, de; seno de x, partido por x")?;
            return Ok(());

}

#[test]
fn limit_from_below() -> Result<()> {
    let expr = "<math>
            <munder>
            <mo>lim</mo>
            <mrow>  <mi>x</mi> <mo>↗</mo>  <mn>0</mn>  </mrow>
            </munder>
            <mrow>
                <mrow>  <mi>sin</mi>  <mo>&#x2061;</mo> <mi>x</mi> </mrow>
            </mrow>
        </math>";
    test("es", "SimpleSpeak", expr, "el límite cuando x tiende por la izquierda a 0, de seno de x")?;
    return Ok(());

}

// prueba propia del español: "0⁻" y "0⁺" dentro de un límite
#[test]
fn limit_one_sided_superscript() -> Result<()> {
    let expr = "<math>
            <munder>
            <mo>lim</mo>
            <mrow>  <mi>x</mi> <mo>→</mo>  <msup><mn>0</mn><mo>-</mo></msup>  </mrow>
            </munder>
            <mrow>  <mi>sin</mi>  <mo>&#x2061;</mo> <mi>x</mi> </mrow>
        </math>";
    test("es", "SimpleSpeak", expr, "el límite cuando x tiende a 0 por la izquierda, de seno de x")?;
    let expr = "<math>
            <munder>
            <mo>lim</mo>
            <mrow>  <mi>x</mi> <mo>→</mo>  <msup><mn>0</mn><mo>+</mo></msup>  </mrow>
            </munder>
            <mrow>  <mi>sin</mi>  <mo>&#x2061;</mo> <mi>x</mi> </mrow>
        </math>";
    test("es", "ClearSpeak", expr, "el límite cuando x tiende a 0 por la derecha, de seno x")?;
    return Ok(());
}


#[test]
fn composed_with() -> Result<()> {
    // ∘: "f compuesta con g" (función, permutación, relación: femenino)
    test("es", "ClearSpeak", "<math><mi>f</mi><mo>∘</mo><mi>g</mi></math>", "f compuesta con g")?;
    test("es", "SimpleSpeak", "<math><mi>f</mi><mo>∘</mo><mi>g</mi><mo>∘</mo><mi>k</mi></math>", "f compuesta con g compuesta con k")?;
    // ℎ (U+210E) es la h cursiva que llega desde LaTeX: "h", no "constante de Planck"
    test("es", "ClearSpeak", "<math><mi>f</mi><mo>∘</mo><mi>ℎ</mi></math>", "f compuesta con h")?;
    test("es", "ClearSpeak", "<math><mi>ℎ</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>", "h de x")?;
    return Ok(());
}

#[test]
fn binomial_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>C</mi><mi>m</mi><none/><mprescripts/><mi>n</mi><none/></mmultiscripts></math>";
    test("es", "SimpleSpeak", expr, "n sobre m")?;
    return Ok(());

}

#[test]
fn binomial_mmultiscripts_other() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>C</mi><mi>m</mi><none/><mprescripts/><none/><mi>n</mi></mmultiscripts></math>";
    test("es", "SimpleSpeak", expr, "n sobre m")?;
    return Ok(());

}

#[test]
fn binomial_subscript() -> Result<()> {  // C_{n,k}
    let expr = "<math><msub><mi>C</mi><mrow><mi>n</mi><mo>,</mo><mi>m</mi></mrow></msub></math>";
    test("es", "SimpleSpeak", expr, "n sobre m")?;
    return Ok(());

}

#[test]
fn permutation_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>P</mi><mi>k</mi><none/><mprescripts/><mi>n</mi><none/></mmultiscripts></math>";
    test("es", "SimpleSpeak", expr, "k permutaciones de n")?;
    return Ok(());

}

#[test]
fn permutation_mmultiscripts_sup() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>P</mi><mi>k</mi><none/><mprescripts/><none/><mi>n</mi></mmultiscripts></math>";
    test("es", "SimpleSpeak", expr, "k permutaciones de n")?;
    return Ok(());

}

#[test]
fn permutation_msubsup() -> Result<()> {
    let expr = "<math><msubsup><mi>P</mi><mi>k</mi><mi>n</mi></msubsup></math>";
    test("es", "SimpleSpeak", expr, "k permutaciones de n")?;
    return Ok(());

}

#[test]
fn tensor_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts>
            <mi>R</mi> <mi>i</mi><none/> <none/><mi>j</mi> <mi>k</mi><none/> <mi>l</mi><none/> 
        </mmultiscripts></math>";
    test_prefs("es", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
            "mayúscula r con 4 índices, subíndice i y superíndice vacío subíndice vacío y superíndice j subíndice k y superíndice vacío subíndice l y superíndice vacío")?;
    test_prefs("es", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
            "mayúscula r con 4 índices, sub i y superíndice vacío sub vacío y superíndice j sub k y superíndice vacío sub l y superíndice vacío")?;
            return Ok(());

}

// Expected speech announces each none as «vacío» under the new mmultiscripts rule.
#[test]
fn huge_num_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts>
            <mi>R</mi> <mi>i</mi><none/> <none/><mi>j</mi> <mi>k</mi><none/> <mi>l</mi><none/> <mi>m</mi><none/>
            <mprescripts/> <mi>I</mi><none/> <none/><mi>J</mi> <mi>K</mi><none/> <mi>L</mi><none/>
        </mmultiscripts></math>";
    test_prefs("es", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
            "mayúscula r con 4 preíndices, presubíndice mayúscula i y presuperíndice vacío, presubíndice vacío y presuperíndice mayúscula j, presubíndice mayúscula k y presuperíndice vacío, presubíndice mayúscula l y presuperíndice vacío y con 5 índices, subíndice i y superíndice vacío subíndice vacío y superíndice j subíndice k y superíndice vacío subíndice l y superíndice vacío subíndice m y superíndice vacío")?;
            return Ok(());

}

#[test]
fn prime() -> Result<()> {
    let expr = "<math> <msup><mi>x</mi><mo >&#x2032;</mo></msup> </math>";
    test("es", "SimpleSpeak", expr, "x prima")?;
    return Ok(());

}

#[test]
fn given() -> Result<()> {
    let expr = "<math><mi>P</mi><mo>(</mo><mi>A</mi><mo>|</mo><mi>B</mi><mo>)</mo></math>";
    test("es", "SimpleSpeak", expr, "mayúscula p; abrir paréntesis, mayúscula a dado mayúscula b; cerrar paréntesis")?;
    test("es", "ClearSpeak", expr,  "mayúscula p; abrir paréntesis, mayúscula a dado mayúscula b; cerrar paréntesis")?; // not good, but follows the spec
    return Ok(());

}

#[test]
fn simple_msubsup() -> Result<()> {
    let expr = "<math>
            <mstyle displaystyle='true' scriptlevel='0'>
            <msubsup>
                <mi>x</mi>
                <mrow>
                <mi>k</mi>
                </mrow>
                <mrow>
                <mi>i</mi>
                </mrow>
            </msubsup>
            </mstyle>
        </math>";
    test("es", "ClearSpeak", expr, "x sub k, elevado a i")?;
    return Ok(());

}

#[test]
fn non_simple_msubsup() -> Result<()> {
  let expr = "<math><msubsup><mi>i</mi><mrow><mi>j</mi><mo>&#x2212;</mo><mn>2</mn></mrow><mi>k</mi></msubsup></math>";
  test("es", "SimpleSpeak", expr, "i sub j menos 2 fin de sub, elevado a k")?;
  test("es", "ClearSpeak", expr, "i sub j menos 2 fin de sub, elevado a k")?;
  test_prefs("es", "SimpleSpeak", vec![("Impairment", "LearningDisability")], expr,
          "i sub j menos 2, elevado a k")?;
          return Ok(());

}

#[test]
fn presentation_mathml_in_semantics() -> Result<()> {
    let expr = "<math>
        <semantics>
            <annotation encoding='application/x-tex'>{\\displaystyle x_k^i}</annotation>
            <annotation-xml encoding='MathML-Presentation'>
                <msubsup>
                    <mi>x</mi>
                    <mrow>
                    <mi>k</mi>
                    </mrow>
                    <mrow>
                    <mi>i</mi>
                    </mrow>
                </msubsup>
            </annotation-xml>
        </semantics>
    </math>";
    test("es", "ClearSpeak", expr, "x sub k, elevado a i")?;
    return Ok(());

}

#[test]
fn roman_like_superscript_identifier_is_not_chemistry() -> Result<()> {
    // Regression test for https://github.com/daisy/MathCAT/issues/528
    let expr = "<math>
        <mi>I</mi>
        <mo>=</mo>
        <mo>−</mo>
        <mi>b</mi>
        <mi>r</mi>
        <mo>+</mo>
        <msup>
            <mi>z</mi>
            <mi>I</mi>
        </msup>
    </math>";
    test("es", "ClearSpeak", expr, "mayúscula i es igual a, menos b r más z elevado a mayúscula i")?;
    Ok(())
}

#[test]
fn roman_like_identifier_sequence_is_not_number() -> Result<()> {
    // Regression test for https://github.com/daisy/MathCAT/issues/528
    let expr = "<math>
        <mi>C</mi>
        <mo>+</mo>
        <mi>I</mi>
        <mo>+</mo>
        <mi>X</mi>
    </math>";
    test("es", "ClearSpeak", expr, "mayúscula c más mayúscula i más mayúscula x")?;
    Ok(())
}


#[test]
fn ignore_period() -> Result<()> {
    // from https://en.wikipedia.org/wiki/Probability
    let expr = "<math>
    <semantics>
    <annotation encoding='application/x-tex'>{\\displaystyle x_k^i}</annotation>
    <annotation-xml encoding='MathML-Presentation'>
      <mrow>
        <mstyle displaystyle='true' scriptlevel='0'>
          <mi>P</mi>
          <mo stretchy='false'>(</mo>
          <mi>A</mi>
          <mrow>
            <mstyle displaystyle='false' scriptlevel='0'>
              <mtext>&nbsp;y&nbsp;</mtext>
            </mstyle>
          </mrow>
          <mi>B</mi>
          <mo stretchy='false'>)</mo>
          <mo>=</mo>
          <mi>P</mi>
          <mo stretchy='false'>(</mo>
          <mi>A</mi>
          <mo>∩<!-- ∩ --></mo>
          <mi>B</mi>
          <mo stretchy='false'>)</mo>
          <mo>=</mo>
          <mi>P</mi>
          <mo stretchy='false'>(</mo>
          <mi>A</mi>
          <mo stretchy='false'>)</mo>
          <mi>P</mi>
          <mo stretchy='false'>(</mo>
          <mi>B</mi>
          <mo stretchy='false'>)</mo>
          <mo>.</mo>
        </mstyle>
      </mrow>
      </annotation-xml>
    </semantics>  
  </math>";
    test("es", "SimpleSpeak", expr, "mayúscula p; abrir paréntesis, mayúscula a y mayúscula b; cerrar paréntesis; es igual a; mayúscula p; abrir paréntesis, mayúscula a intersección mayúscula b; cerrar paréntesis; que es igual a; mayúscula p de mayúscula a; mayúscula p de mayúscula b")?;
    return Ok(());

}

#[test]
fn ignore_mtext_period() -> Result<()> {
    let expr = "<math><mrow><mrow><mo>{</mo><mn>2</mn><mo>}</mo></mrow><mtext>.</mtext></mrow></math>";
    test("es", "SimpleSpeak", expr, "el conjunto 2")?;
    return Ok(());

}

#[test]
fn ignore_comma() -> Result<()> {
    // from https://en.wikipedia.org/wiki/Probability
    let expr = "<math>
    <mrow>
      <mstyle displaystyle='true' scriptlevel='0'>
        <mi>ϕ<!-- ϕ --></mi>
        <mo stretchy='false'>(</mo>
        <mi>x</mi>
        <mo stretchy='false'>)</mo>
        <mo>=</mo>
        <mi>c</mi>
        <msup>
          <mi>e</mi>
          <mrow>
            <mo>−<!-- − --></mo>
            <msup>
              <mi>h</mi>
              <mrow>
                <mn>2</mn>
              </mrow>
            </msup>
            <msup>
              <mi>x</mi>
              <mrow>
                <mn>2</mn>
              </mrow>
            </msup>
          </mrow>
        </msup>
        <mo>,</mo>
      </mstyle>
    </mrow>
</math>";
    test("es", "SimpleSpeak", expr, "fi de x es igual a; c por, e elevado a menos h al cuadrado, x al cuadrado fin de exponente")?;
    return Ok(());

}

#[test]
fn ignore_period_and_space() -> Result<()> {
    // from https://en.wikipedia.org/wiki/Probability
    let expr = "<math>
      <mrow>
        <mstyle displaystyle='true' scriptlevel='0'>
          <mi>P</mi>
          <mo stretchy='false'>(</mo>
          <mi>A</mi>
          <mo>∣<!-- ∣ --></mo>
          <mi>B</mi>
          <mo stretchy='false'>)</mo>
          <mo>=</mo>
          <mrow>
            <mfrac>
              <mrow>
                <mi>P</mi>
                <mo stretchy='false'>(</mo>
                <mi>A</mi>
                <mo>∩<!-- ∩ --></mo>
                <mi>B</mi>
                <mo stretchy='false'>)</mo>
              </mrow>
              <mrow>
                <mi>P</mi>
                <mo stretchy='false'>(</mo>
                <mi>B</mi>
                <mo stretchy='false'>)</mo>
              </mrow>
            </mfrac>
          </mrow>
          <mo>.</mo>
          <mspace width='thinmathspace'></mspace>
        </mstyle>
      </mrow>
</math>";
    test("es", "ClearSpeak", expr, "mayúscula p; abrir paréntesis, mayúscula a dado mayúscula b; cerrar paréntesis; es igual a; la fracción con numerador; mayúscula p; abrir paréntesis, mayúscula a intersección mayúscula b; cerrar paréntesis; y denominador mayúscula p de mayúscula b")?;
    return Ok(());

}


#[test]
fn bug_199_2pi() -> Result<()> {
  let expr = "<math>
      <mrow>
        <mo stretchy=\"false\" form=\"prefix\">[</mo>
        <mspace width=\"0.333em\"></mspace>
        <mn>0</mn>
        <mspace width=\"0.333em\"></mspace>
        <mo>,</mo>
        <mspace width=\"0.333em\"></mspace>
        <mn>2</mn>
        <mi>π</mi>
        <mspace width=\"0.333em\"></mspace>
        <mo stretchy=\"false\" form=\"postfix\">)</mo>
      </mrow>
    </math>";
  test("es", "SimpleSpeak",expr, "el intervalo abierto por la derecha de extremos 0 y 2 pi")?;
  return Ok(());

}

#[test]
fn caret_and_hat() -> Result<()> {
  let expr = "<math><mi>x</mi><mo>^</mo><mn>2</mn><mo>+</mo><mover><mi>y</mi><mo>^</mo></mover></math>";
  test("es", "SimpleSpeak",expr, "x acento circunflejo 2, más y sombrero")?;
  return Ok(());

}

#[test]
fn dots() -> Result<()> {
  let expr = "<math>
         <mover><mi>x</mi><mo>.</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>..</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>...</mo></mover>
    </math>";
  test("es", "SimpleSpeak",expr, "x punto, más x .., más x ...")?;
  return Ok(());
}

#[test]
fn mn_with_space() -> Result<()> {
  let expr = "<math><mn>1 234 567</mn></math>";
  test_prefs("es", "SimpleSpeak", vec![("DecimalSeparators", "."), ("BlockSeparators", " ,")], expr, "1234567")?;
  return Ok(());

}

#[test]
fn ignore_bold() -> Result<()> {
  let expr = r#"<math>
				<mi mathvariant="bold-italic">x</mi>
				<mo>=</mo>
				<mn>2</mn>
				<mrow>
				<mi>𝒔𝒊𝒏</mi>
				<mo>&#x2061;</mo>
				<mrow><mi mathvariant="bold-italic">t</mi></mrow>
				</mrow>
				<mo>-</mo>
				<mn>1</mn>
			</math>"#; 
  test_prefs("es", "SimpleSpeak", vec![("IgnoreBold", "false")],
             expr, "negrita x es igual a, 2 seno de negrita t, menos 1")?;
  test_prefs("es", "SimpleSpeak", vec![("IgnoreBold", "true")],
             expr, "x es igual a, 2 seno de t, menos 1")?;
             return Ok(());

}

#[test]
fn mn_with_block_and_decimal_separators() -> Result<()> {
  let expr = "<math><mn>1,234.56</mn></math>";                                       // may want to change this for another language
  test_prefs("es", "SimpleSpeak", vec![("DecimalSeparators", "."), ("BlockSeparators", " ,")], expr, "1234 punto 56")?;
  return Ok(());

}

#[test]
fn decimal_separator_as_word() -> Result<()> {
  // the decimal separator is said as a word: es-MX voices read "1,5" as "uno a cinco"
  let expr = "<math><mn>1,5</mn></math>";
  test_prefs("es", "ClearSpeak", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "1 coma 5")?;
  test_prefs("es", "SimpleSpeak", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "1 coma 5")?;
  test_prefs("es", "ClearSpeak", vec![("Verbosity", "Terse"), ("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "1 coma 5")?;
  let expr = "<math><mn>1.234,56</mn></math>";
  test_prefs("es", "ClearSpeak", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "1234 coma 56")?;
  let expr = "<math><mn>1.5</mn></math>";
  test_prefs("es", "ClearSpeak", vec![("DecimalSeparators", "."), ("BlockSeparators", ", ")], expr, "1 punto 5")?;
  let expr = "<math><mn>1234</mn></math>";
  test_prefs("es", "ClearSpeak", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "1234")?;
  return Ok(());
}

#[test]
fn relation_chain() -> Result<()> {
  // "0 ≤ x < 1": la cadena se lee "0 es menor o igual que x, que es menor que 1"
  let expr = "<math><mn>0</mn><mo>≤</mo><mi>x</mi><mo>&lt;</mo><mn>1</mn></math>";
  test("es", "ClearSpeak", expr, "0 es menor o igual que x, que es menor que 1")?;
  test("es", "SimpleSpeak", expr, "0 es menor o igual que x, que es menor que 1")?;
  let expr = "<math><mo>-</mo><mn>2</mn><mo>&lt;</mo><mn>2</mn><mi>x</mi><mo>+</mo><mn>1</mn><mo>≤</mo><mn>5</mn></math>";
  test("es", "ClearSpeak", expr, "menos 2 es menor que, 2 x más 1, que es menor o igual que 5")?;
  let expr = "<math><mi>a</mi><mo>&gt;</mo><mi>b</mi><mo>≥</mo><mi>c</mi><mo>&gt;</mo><mi>d</mi></math>";
  test("es", "ClearSpeak", expr, "a es mayor que b, que es mayor o igual que c, que es mayor que d")?;
  // en sentidos opuestos: el "que" une "es mayor que c" con b
  let expr = "<math><mi>a</mi><mo>&lt;</mo><mi>b</mi><mo>&gt;</mo><mi>c</mi></math>";
  test("es", "ClearSpeak", expr, "a es menor que b, que es mayor que c")?;
  // cualquier relación, no solo las desigualdades
  let expr = "<math><mi>a</mi><mo>=</mo><mi>b</mi><mo>≤</mo><mi>c</mi><mo>&lt;</mo><mi>d</mi></math>";
  test("es", "ClearSpeak", expr, "a es igual a b, que es menor o igual que c, que es menor que d")?;
  let expr = "<math><mi>x</mi><mo>∈</mo><mi>A</mi><mo>⊂</mo><mi>B</mi></math>";
  test("es", "ClearSpeak", expr, "x pertenece a mayúscula a, que está incluido en mayúscula b")?;
  let expr = "<math><mi>x</mi><mo>≈</mo><mi>y</mi><mo>=</mo><mn>3</mn></math>";
  test("es", "SimpleSpeak", expr, "x es casi igual a y, que es igual a 3")?;
  return Ok(());
}

#[test]
fn divergence() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mo>&#xB7;</mo><mi mathvariant='normal'>F</mi></math>";                                       // may want to change this for another language
  test_prefs("es", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "div mayúscula f")?;
  test_prefs("es", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "divergencia de mayúscula f")?;
  return Ok(());

}

#[test]
fn curl() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mo>&#xD7;</mo><mi mathvariant='normal'>F</mi></math>";          
  // may want to change this for another language
  test_prefs("es", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "rot mayúscula f")?;
  test_prefs("es", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "rotacional de mayúscula f")?;
  return Ok(());

}

#[test]
fn gradient() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mi mathvariant='normal'>F</mi></math>";          
  // may want to change this for another language
  test_prefs("es", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "grad mayúscula f")?;
  test_prefs("es", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "gradiente de mayúscula f")?;
  return Ok(());

}

#[test]
fn literal_speak_perpendicular() -> Result<()> {
  let expr = r#"<math data-latex='\vec{A} \perp \vec{B}' display='block'>
  <mrow data-changed='added'>
    <mover data-latex='\vec{A}'>
      <mi data-latex='A'>A</mi>
      <mo stretchy='false'>→</mo>
    </mover>
    <mo intent='perpendicular-a'>⊥</mo>
    <mover data-latex='\vec{B}'>
      <mi data-latex='B'>B</mi>
      <mo stretchy='false'>→</mo>
    </mover>
  </mrow>
 </math>"#; 
  test("es", "LiteralSpeak", expr, "mayúscula a flecha derecha, tachuela hacia arriba, mayúscula b flecha derecha")?;
  return Ok(());

}

#[test]
fn literal_speak_chars() -> Result<()> {
  let expr = r#"<math>
        <mfenced open="|" close="|">
            <mrow>
                <mi>x</mi><mo>&#xD7;</mo><mi>y</mi>
                <mo>&#xB7;</mo>
                <mi>z</mi><mo>/</mo><mn>2</mn>
                <mo>+</mo>
                <mi>a</mi><mo>&#x2225;</mo><mi>b</mi>
                <mo>+</mo>
                <mi>x</mi><mo>!</mo>
            </mrow>
        </mfenced>
    </math>"#; 
  test("es", "LiteralSpeak", expr, "barra vertical; x cruz, y punto z barra oblicua 2; más a; doble barra vertical, b más x signo de exclamación; barra vertical")?;
  return Ok(());

}

#[test]
fn literal_speak_with_name() -> Result<()> {
  let expr = r#"<math intent='forzado($x)'>
      <mrow arg="x">
        <mi>f</mi>
        <mo data-changed='added'>&#x2061;</mo>
        <mrow data-changed='added'>
          <mo>(</mo>
          <mrow data-changed='added'>
            <mi>x</mi>
            <mo>!</mo>
          </mrow>
          <mo>)</mo>
        </mrow>
      </mrow>
    </math>"#;
  test("es", "LiteralSpeak", expr, "forzado f, abrir paréntesis, x signo de exclamación, cerrar paréntesis")?;
  return Ok(());

}

#[test]
fn literal_speak_with_property() -> Result<()> {
  let expr = r#"<math intent=':prefix'>
      <mrow arg="x">
        <mi>f</mi>
        <mo data-changed='added'>&#x2061;</mo>
        <mrow data-changed='added'>
          <mo>(</mo>
          <mrow data-changed='added'>
            <mi>x</mi>
            <mo>!</mo>
          </mrow>
          <mo>)</mo>
        </mrow>
      </mrow>
    </math>"#; 
  test("es", "LiteralSpeak", expr, "f, abrir paréntesis, x signo de exclamación, cerrar paréntesis")?;
  return Ok(());

}

#[test]
fn literal_intent_property() -> Result<()> {
  let expr = r#"<math data-latex='\vec{A} \perp \vec{B}' display='block'>
  <mrow intent=":literal">
    <mover data-latex='\vec{A}'>
      <mi data-latex='A'>A</mi>
      <mo stretchy='false'>→</mo>
    </mover>
    <mo intent='perpendicular-a'>⊥</mo>
    <mover data-latex='\vec{B}'>
      <mi data-latex='B'>B</mi>
      <mo stretchy='false'>→</mo>
    </mover>
  </mrow>
 </math>"#; 
  test("es", "SimpleSpeak", expr, "mayúscula a flecha derecha, es perpendicular a, mayúscula b flecha derecha")?;
  return Ok(());

}

#[test]
fn literal_intent_property_with_name() -> Result<()> {
  let expr = r#"<math intent='forzado:literal($x)'>
      <mrow arg="x">
        <mi>f</mi>
        <mo data-changed='added'>&#x2061;</mo>
        <mrow data-changed='added'>
          <mo>(</mo>
          <mrow data-changed='added'>
            <mi>x</mi>
            <mo>!</mo>
          </mrow>
          <mo>)</mo>
        </mrow>
      </mrow>
    </math>"#; 
  test("es", "SimpleSpeak", expr, "forzado f, abrir paréntesis, x signo de exclamación, cerrar paréntesis")?;
  return Ok(());

}

#[test]
fn coordinate_point() -> Result<()> {
  let expr = r#"<math><mrow intent="coordinate(1,2)"><mn>1</mn><mn>2</mn></mrow></math>"#;
  test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "punto, 1 coma 2")?;
  test_prefs("es", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "el punto de coordenadas, 1 coma 2, fin del punto")?;
  return Ok(());
}

// pruebas propias del español: abreviaturas con tilde o en español
#[test]
fn limit_with_accent() -> Result<()> {
  let expr = "<math><munder><mo>lím</mo><mrow><mi>x</mi><mo>→</mo><mn>0</mn></mrow></munder>
                <mi>f</mi><mo>&#x2061;</mo><mo>(</mo><mi>x</mi><mo>)</mo></math>";
  test("es", "ClearSpeak", expr, "el límite cuando x tiende a 0, de f de x")?;
  let expr = "<math><munder><mi>lím</mi><mrow><mi>x</mi><mo>→</mo><msup><mn>0</mn><mo>+</mo></msup></mrow></munder>
                <mfrac><mn>1</mn><mi>x</mi></mfrac></math>";
  test("es", "ClearSpeak", expr, "el límite cuando x tiende a 0 por la derecha, de 1 partido por x")?;
  return Ok(());
}

#[test]
fn spanish_function_names() -> Result<()> {
  let expr = "<math><mi>sen</mi><mo>&#x2061;</mo><mi>x</mi></math>";
  test("es", "ClearSpeak", expr, "seno x")?;
  let expr = "<math><msup><mi>sen</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup><mo>&#x2061;</mo><mi>x</mi></math>";
  test("es", "ClearSpeak", expr, "seno inverso de x")?;
  let expr = "<math><mi>senh</mi><mo>&#x2061;</mo><mi>x</mi></math>";
  test("es", "ClearSpeak", expr, "seno hiperbólico de x")?;
  return Ok(());
}

// pruebas propias del español: símbolos que cambiaban el significado
#[test]
fn spanish_symbols_p1() -> Result<()> {
  test("es", "SimpleSpeak", "<math><mn>2</mn><mo>·</mo><mn>5</mn></math>", "2 por 5")?;
  test("es", "SimpleSpeak", "<math><mn>2</mn><mo>⋅</mo><mn>5</mn></math>", "2 por 5")?;
  test("es", "ClearSpeak", "<math><mn>2</mn><mo>⋅</mo><mn>5</mn></math>", "2 por 5")?;
  test("es", "SimpleSpeak", "<math><mi>a</mi><mo>∤</mo><mi>b</mi></math>", "a no es divisor de b")?;
  test("es", "SimpleSpeak", "<math><mn>90</mn><mo>°</mo></math>", "90 grados")?;
  test("es", "SimpleSpeak", "<math><mn>5</mn><mo>%</mo></math>", "5 por ciento")?;
  test("es", "SimpleSpeak", "<math><mi>μ</mi><mo>+</mo><mi>ν</mi></math>", "mu más nu")?;
  test("es", "SimpleSpeak", "<math><mfrac><mn>1</mn><mn>2</mn></mfrac></math>", "un medio")?;
  return Ok(());
}

// pruebas propias del español: las primas se leen por el símbolo (sirve en cálculo, geometría y ángulos)
#[test]
fn spanish_primes() -> Result<()> {
  test("es", "ClearSpeak", "<math><msup><mi>f</mi><mo>′</mo></msup></math>", "f prima")?;
  test("es", "ClearSpeak", "<math><msup><mi>f</mi><mo>″</mo></msup></math>", "f segunda")?;
  test("es", "ClearSpeak", "<math><msup><mi>f</mi><mo>‴</mo></msup></math>", "f tercera")?;
  test("es", "ClearSpeak", "<math><msup><mi>f</mi><mo>⁗</mo></msup></math>", "f cuarta")?;
  test("es", "SimpleSpeak", "<math><msup><mi>A</mi><mo>″</mo></msup></math>", "mayúscula a segunda")?;
  return Ok(());
}

#[test]
fn cmu_2024_readings() -> Result<()> {
    // lecturas alineadas con el Código Matemático Unificado para Iberoamérica (2.ª ed., 2024)
    let cases = [
        ("<math><mo>±</mo><mn>2</mn></math>", "más o menos 2"),
        ("<math><mi>a</mi><mo>≠</mo><mi>b</mi></math>", "a es distinto de b"),
        ("<math><mi>a</mi><mo>≤</mo><mi>b</mi></math>", "a es menor o igual que b"),
        ("<math><mi>A</mi><mo>⊂</mo><mi>B</mi></math>", "mayúscula a está incluido en mayúscula b"),
        ("<math><mi>p</mi><mo>⇒</mo><mi>q</mi></math>", "p implica q"),
        ("<math><mi>l</mi><mo>∥</mo><mi>m</mi></math>", "l es paralela a m"),
        ("<math><mi>n</mi><mo>!</mo></math>", "factorial de n"),
        ("<math><mn>1</mn><mfrac><mn>1</mn><mn>2</mn></mfrac></math>", "1 entero y un medio"),
        ("<math><mi>mcd</mi><mo>&#x2061;</mo><mo>(</mo><mn>4</mn><mo>,</mo><mn>6</mn><mo>)</mo></math>",
            "el máximo común divisor de, abrir paréntesis, 4 coma, 6, cerrar paréntesis"),
        ("<math><mi>log</mi><mo>&#x2061;</mo><mi>x</mi></math>", "el logaritmo de x"),
        ("<math><mroot><mi>x</mi><mi>n</mi></mroot></math>", "la raíz enésima de x"),
    ];
    for (expr, speech) in cases {
        test("es", "SimpleSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn cmu_2024_additions() -> Result<()> {
    // lecturas añadidas desde el Código Matemático Unificado para Iberoamérica (2.ª ed., 2024)
    let cases = [
        ("<math><mo>∃</mo><mo>!</mo><mi>x</mi></math>", "existe un único x"),
        ("<math><mo>⌊</mo><mi>x</mi><mo>⌋</mo></math>", "abrir suelo x cerrar suelo"),
        ("<math><mo>⌈</mo><mi>x</mi><mo>⌉</mo></math>", "abrir techo x cerrar techo"),
        ("<math><mn>3</mn><mi>€</mi></math>", "3 euros"),
        ("<math><mn>1</mn><mi>€</mi></math>", "un euro"),
        ("<math><mi>a</mi><mo>∾</mo><mi>b</mi></math>", "a es semejante a b"),
        ("<math><mi>a</mi><mo>≙</mo><mi>b</mi></math>", "a corresponde a b"),
        ("<math><mi>x</mi><mo>∈</mo><mi>ℍ</mi></math>", "x pertenece a los cuaterniones"),
        ("<math><mi>p</mi><mo>∈</mo><mi>ℙ</mi></math>", "p pertenece a los números primos"),
        ("<math><munder><mi>lím</mi><mrow><mi>x</mi><mo>↓</mo><mn>0</mn></mrow></munder><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>", "el límite cuando x tiende decreciendo a 0, de f de x"),
        ("<math><munder><mi>lím</mi><mrow><mi>x</mi><mo>↑</mo><mn>0</mn></mrow></munder><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>", "el límite cuando x tiende creciendo a 0, de f de x"),
        ("<math><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>", "la derivada de y respecto de x"),
        ("<math><mfrac><mrow><msup><mi>d</mi><mn>2</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>", "la derivada segunda de y respecto de x"),
        ("<math><mfrac><mrow><mo>∂</mo><mi>f</mi></mrow><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac></math>", "la derivada parcial de f respecto de x"),
        ("<math><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo>¯</mo></mover></math>", "el segmento mayúscula a mayúscula b"),
        ("<math><mo>#</mo><mi>A</mi></math>", "el cardinal de mayúscula a"),
        ("<math><mi mathvariant=\"normal\">#</mi><mi>A</mi></math>", "el cardinal de mayúscula a"),
        ("<math><mi mathvariant=\"normal\">#</mi><mn>3</mn></math>", "almohadilla 3"),
        ("<math><mi>sgn</mi><mo>&#x2061;</mo><mi>x</mi></math>", "el signo de x"),
        ("<math><mi>Dom</mi><mo>&#x2061;</mo><mi>f</mi></math>", "el dominio de f"),
        ("<math><mi>Rec</mi><mo>&#x2061;</mo><mi>f</mi></math>", "el recorrido de f"),
        ("<math><mi>rg</mi><mo>&#x2061;</mo><mi>A</mi></math>", "el rango de mayúscula a"),
        ("<math><mi>Adj</mi><mo>&#x2061;</mo><mi>A</mi></math>", "la adjunta de mayúscula a"),
        ("<math><mi>antilog</mi><mo>&#x2061;</mo><mi>x</mi></math>", "el antilogaritmo de x"),
        ("<math><mi>colog</mi><mo>&#x2061;</mo><mi>x</mi></math>", "el cologaritmo de x"),
        ("<math><mi>arg</mi><mo>&#x2061;</mo><mi>z</mi></math>", "el argumento de z"),
        ("<math><mi>rot</mi><mo>&#x2061;</mo><mi>F</mi></math>", "el rotacional de mayúscula f"),
        ("<math><mi>div</mi><mo>&#x2061;</mo><mi>F</mi></math>", "la divergencia de mayúscula f"),
        ("<math><mi>grad</mi><mo>&#x2061;</mo><mi>f</mi></math>", "el gradiente de f"),
        ("<math><mi>Img</mi><mo>&#x2061;</mo><mi>f</mi></math>", "la imagen de f"),
        ("<math><mi>det</mi><mo>&#x2061;</mo><mi>A</mi></math>", "el determinante de mayúscula a"),
        ("<math><mi>rank</mi><mo>&#x2061;</mo><mi>A</mi></math>", "el rango de mayúscula a"),
        ("<math><mi mathvariant=\"normal\">det</mi><mspace width=\"0.167em\"></mspace><mi>𝐴</mi></math>", "el determinante de mayúscula a"),
        ("<math><mi mathvariant=\"normal\">Var</mi><mo>(</mo><mi>X</mi><mo>)</mo></math>", "la varianza de mayúscula x"),
        ("<math><mi>A</mi><mo>∆</mo><mi>B</mi></math>", "mayúscula a diferencia simétrica, mayúscula b"),
        ("<math><mo>∆</mo><mi>x</mi></math>", "el incremento x"),
        ("<math><mi>a</mi><mo>≟</mo><mi>b</mi></math>", "a cuestionado que sea igual a b"),
        ("<math><mi mathvariant=\"normal\">Cov</mi><mo>&#x2061;</mo><mi>X</mi></math>", "la covarianza de mayúscula x"),
        // como llegan desde un PDF etiquetado (luamml): letras itálicas, nombres sin U+2061
        ("<math><mroot><mi>𝑥</mi><mi>𝑛</mi></mroot></math>", "la raíz enésima de x"),
        ("<math><mfrac><mrow><msup><mi>𝑑</mi><mi>𝑛</mi></msup><mi>𝑦</mi></mrow><mrow><mi>𝑑</mi><msup><mi>𝑥</mi><mi>𝑛</mi></msup></mrow></mfrac></math>", "la derivada enésima de y respecto de x"),
        ("<math><mfrac><mrow><mi>𝑑</mi><mi>𝑦</mi></mrow><mrow><mi>𝑑</mi><mi>𝑥</mi></mrow></mfrac></math>", "la derivada de y respecto de x"),
        ("<math><mfrac><mrow><msup><mi>𝑑</mi><mn>2</mn></msup><mi>𝑦</mi></mrow><mrow><mi>𝑑</mi><msup><mi>𝑥</mi><mn>2</mn></msup></mrow></mfrac></math>", "la derivada segunda de y respecto de x"),
        ("<math><mfrac><mrow><mi>𝜕</mi><mi>𝑓</mi></mrow><mrow><mi>𝜕</mi><mi>𝑥</mi></mrow></mfrac></math>", "la derivada parcial de f respecto de x"),
        ("<math><mfrac><mrow><msup><mi>𝜕</mi><mn>2</mn></msup><mi>𝑓</mi></mrow><mrow><mi>𝜕</mi><msup><mi>𝑥</mi><mn>2</mn></msup></mrow></mfrac></math>", "la derivada parcial segunda de f respecto de x"),
        ("<math><mi mathvariant=\"normal\">Dom</mi><mspace width=\"0.167em\"></mspace><mi>𝑓</mi></math>", "el dominio de f"),
        ("<math><mi mathvariant=\"normal\">Rec</mi><mspace width=\"0.167em\"></mspace><mi>𝑓</mi></math>", "el recorrido de f"),
        ("<math><mi mathvariant=\"normal\">Adj</mi><mspace width=\"0.167em\"></mspace><mi>𝐴</mi></math>", "la adjunta de mayúscula a"),
    ];
    for (expr, speech) in cases {
        test("es", "SimpleSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn time_and_date() -> Result<()> {
    // intent ":time" y ":date": la hora y la fecha en palabras, como las dice la voz del MathCAT Demo
    let cases = [
        ("<math><mtext intent=\":time\">9:00</mtext></math>", "las 9"),
        ("<math><mtext intent=\":time\">9:05</mtext></math>", "las 9 y 5"),
        ("<math><mtext intent=\":time\">9:15</mtext></math>", "las 9 y cuarto"),
        ("<math><mtext intent=\":time\">9:30</mtext></math>", "las 9 y media"),
        ("<math><mtext intent=\":time\">9:45</mtext></math>", "las 9 y 45"),
        ("<math><mtext intent=\":time\">12:30</mtext></math>", "las 12 y media"),
        ("<math><mtext intent=\":time\">13:30</mtext></math>", "las 13 y 30"),
        ("<math><mtext intent=\":time\">0:00</mtext></math>", "las 12 de la noche"),
        ("<math><mtext intent=\":time\">00:21</mtext></math>", "las 12 y 21 de la noche"),
        ("<math><mtext intent=\":time\">1:30</mtext></math>", "la una y media"),
        ("<math><mtext intent=\":time\">23:45:10</mtext></math>", "las 23 y 45 con 10 segundos"),
        ("<math><mtext intent=\":time\">1:00:01</mtext></math>", "la una con 1 segundo"),
        ("<math><mtext intent=\":time\">25:70</mtext></math>", "25:70"),
        ("<math><mtext intent=\":date\">02/01/1981</mtext></math>", "2 de enero de 1981"),
        ("<math><mtext intent=\":date\">1981-01-02</mtext></math>", "2 de enero de 1981"),
        ("<math><mtext intent=\":date\">31/12/1999</mtext></math>", "31 de diciembre de 1999"),
        ("<math><mn intent=\":date\">2002-03-15</mn></math>", "15 de marzo de 2002"),
        ("<math><mtext intent=\":date\">13/13/2000</mtext></math>", "13/13/2000"),
        ("<math><mtext intent=\":time\">23:45</mtext><mi intent=\"_minutos\">⁣</mi></math>", "las 23 y 45 minutos"),
        ("<math><mtext intent=\":time:literal\">9:30</mtext></math>", "9:30"),
        // en un mrow, con "." como separador de fecha (#1151), o con "−" y "/"
        ("<math><mrow intent=\":date\"><mn>15</mn><mo>.</mo><mn>03</mn><mo>.</mo><mn>2002</mn></mrow></math>", "15 de marzo de 2002"),
        ("<math><mrow intent=\":date\"><mn>15</mn><mo>/</mo><mn>03</mn><mo>/</mo><mn>2002</mn></mrow></math>", "15 de marzo de 2002"),
        ("<math><mrow intent=\":date\"><mn>2002</mn><mo>−</mo><mn>03</mn><mo>−</mo><mn>15</mn></mrow></math>", "15 de marzo de 2002"),
        ("<math><mn intent=\":date\">15.03.2002</mn></math>", "15 de marzo de 2002"),
        ("<math><mrow intent=\":date\"><mn>45</mn><mo>.</mo><mn>13</mn><mo>.</mo><mn>2002</mn></mrow></math>", "45 punto 13 punto 2002"),
        ("<math><mrow intent=\":time\"><mn>13</mn><mo>:</mo><mn>05</mn><mo>:</mo><mn>07</mn></mrow></math>", "las 13 y 5 con 7 segundos"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn derivative_operator_plus_is_not_operand_no_intent() -> Result<()> {
    // d/dx + y: the plus is an addition, not the invisible times of the operator form, so the
    // fraction is not read as a derivative operator and the plus is spoken.
    let expr = "<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mo>+</mo><mi>y</mi></math>";
    test("es", "SimpleSpeak", expr, "fracción, d partido por, d x, fin de fracción; más y")?;
    return Ok(());
}

/// Cálculo (#938): Leibniz, forma de operador, primas y partial-derivative con intent
#[test]
fn calculus_derivatives() -> Result<()> {
    let cases = [
        ("<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mi>y</mi></math>", "la derivada de y respecto de x", "la derivada de y respecto de x"),
        ("<math><msup><mi>f</mi><mo>&#x2033;</mo></msup><mo>(</mo><mi>x</mi><mo>)</mo></math>", "f segunda, de x", "f segunda, de x"),
        ("<math><msup><mi>f</mi><mo>&#x2032;</mo></msup><mo>(</mo><mi>x</mi><mo>)</mo></math>", "f prima, de x", "f prima, de x"),
        ("<math><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>", "la derivada de y respecto de x", "la derivada de y respecto de x"),
        ("<math><mrow intent='partial-derivative($f,$x,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>1</mn></mrow></math>", "la derivada parcial de f respecto de x", "la derivada parcial de f respecto de x"),
        ("<math><mrow intent='partial-derivative($f,$x,4)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>4</mn></mrow></math>", "la derivada parcial cuarta de f respecto de x", "la derivada parcial cuarta de f respecto de x"),
        ("<math><mrow intent='partial-derivative($f,$x,2)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>2</mn></mrow></math>", "la derivada parcial segunda de f respecto de x", "la derivada parcial segunda de f respecto de x"),
        ("<math><mrow intent='partial-derivative($f,$x,$n)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='n'>n</mi></mrow></math>", "la derivada parcial de orden n de f respecto de x", "la derivada parcial de orden n de f respecto de x"),
        ("<math><mfrac><mrow><mi>d</mi><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>", "la derivada de seno x respecto de x", "la derivada de seno de x respecto de x"),
        ("<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow></math>", "la derivada de seno x respecto de x", "la derivada de seno de x respecto de x"),
        ("<math><mfrac><msup><mi>d</mi><mn>3</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>3</mn></msup></mrow></mfrac><mi>y</mi></math>", "la derivada tercera de y respecto de x", "la derivada tercera de y respecto de x"),
        ("<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mi>y</mi></math>", "la derivada segunda de y respecto de x", "la derivada segunda de y respecto de x"),
        ("<math><mfrac><msup><mi>d</mi><mi>n</mi></msup><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>", "la derivada enésima de y respecto de x", "la derivada enésima de y respecto de x"),
        ("<math><mfrac><mrow><msup><mi>d</mi><mn>3</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>3</mn></msup></mrow></mfrac></math>", "la derivada tercera de y respecto de x", "la derivada tercera de y respecto de x"),
        ("<math><mfrac><mrow><msup><mi>d</mi><mn>2</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>", "la derivada segunda de y respecto de x", "la derivada segunda de y respecto de x"),
        ("<math><mfrac><mrow><msup><mi>d</mi><mi>n</mi></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac></math>", "la derivada enésima de y respecto de x", "la derivada enésima de y respecto de x"),
        ("<math><mrow intent='partial-derivative($f,$x,3,$y,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>3</mn><mi arg='y'>y</mi><mn>1</mn></mrow></math>", "la derivada parcial cuarta de f respecto de x 3 veces y respecto de y una vez", "la derivada parcial cuarta de f respecto de x 3 veces y respecto de y una vez"),
        ("<math><mrow intent='partial-derivative($f,$x,2,$y,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>2</mn><mi arg='y'>y</mi><mn>1</mn></mrow></math>", "la derivada parcial tercera de f respecto de x dos veces y respecto de y una vez", "la derivada parcial tercera de f respecto de x dos veces y respecto de y una vez"),
        ("<math><mrow intent='partial-derivative($f,$x,$n,$y,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='n'>n</mi><mi arg='y'>y</mi><mn>1</mn></mrow></math>", "la derivada parcial de orden n más 1 de f respecto de x n veces y respecto de y una vez", "la derivada parcial de orden n más 1 de f respecto de x n veces y respecto de y una vez"),
        ("<math><mrow intent='partial-derivative($f,$x,$m,$y,$n)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='m'>m</mi><mi arg='y'>y</mi><mi arg='n'>n</mi></mrow></math>", "la derivada parcial de orden m más n de f respecto de x m veces y respecto de y n veces", "la derivada parcial de orden m más n de f respecto de x m veces y respecto de y n veces"),
        ("<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow></math>", "la derivada segunda de seno x respecto de x", "la derivada segunda de seno de x respecto de x"),
        ("<math><mfrac><mrow><msup><mi>d</mi><mn>2</mn></msup><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>", "la derivada segunda de seno x respecto de x", "la derivada segunda de seno de x respecto de x"),
        ("<math><mrow intent='partial-derivative($f,$x,2,$y,1,$z,3)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>2</mn><mi arg='y'>y</mi><mn>1</mn><mi arg='z'>z</mi><mn>3</mn></mrow></math>", "la derivada parcial de orden 6 de f respecto de x dos veces y respecto de y una vez y respecto de z 3 veces", "la derivada parcial de orden 6 de f respecto de x dos veces y respecto de y una vez y respecto de z 3 veces"),
    ];
    for (expr, clearspeak, simplespeak) in cases {
        test("es", "ClearSpeak", expr, clearspeak)?;
        test("es", "SimpleSpeak", expr, simplespeak)?;
    }
    // en Terse, sin "la"
    let expr = "<math><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>";
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "derivada de y respecto de x")?;
    let expr = "<math><mrow intent='partial-derivative($f,$x,2,$y,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>2</mn><mi arg='y'>y</mi><mn>1</mn></mrow></math>";
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "derivada parcial tercera de f respecto de x dos veces y respecto de y una vez")?;
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "la derivada parcial tercera de f respecto de x dos veces y respecto de y una vez")?;
    return Ok(());
}

/// Intents de W3C (#938): definite-integral, blank, operadores invisibles y decimal periódico de un argumento
#[test]
fn w3c_general_intents() -> Result<()> {
    let cases = [
        ("<math><mrow intent='definite-integral($a,$b)'><mi arg='a'>a</mi><mi arg='b'>b</mi></mrow></math>", "la integral desde a hasta b"),
        ("<math><mrow intent='definite-integral($d)'><mi arg='d'>D</mi></mrow></math>", "la integral sobre mayúscula d"),
        ("<math><mi intent='blank'>_</mi><mo>+</mo><mn>2</mn></math>", "espacio en blanco más 2"),
        ("<math><mrow intent='invisible-times($a,$b)'><mi arg='a'>a</mi><mi arg='b'>b</mi></mrow></math>", "a b"),
        ("<math><mrow intent='repeating-decimal($p)'><mn arg='p'>142857</mn></mrow></math>", "decimal periódico 1 4 2 8 5 7"),
        ("<math><mn>0,</mn><mover intent='repeating-decimal($p)'><mn arg='p'>3</mn><mo>¯</mo></mover></math>", "0 coma con período 3"),
    ];
    for (expr, speech) in cases {
        test("es", "ClearSpeak", expr, speech)?;
    }
    return Ok(());
}

#[test]
fn angle_quotes_and_braces() -> Result<()> {
    // « » (#1085) y llaves en plural, como el CMU
    let expr = "<math><mo>«</mo><mi>x</mi><mo>»</mo></math>";
    test("es", "SimpleSpeak", expr, "abrir comillas angulares, x cerrar comillas angulares")?;
    let expr = "<math><mo>{</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>}</mo></math>";
    test("es", "SimpleSpeak", expr, "abrir llaves x más 1, cerrar llaves")?;
    return Ok(());
}

#[test]
fn congruence_modulo() -> Result<()> {
  // "a ≡ b (mod n)": "(mod n)" qualifies the whole relation, so no "times" or parens are spoken, and "≡" is "congruent to".
  let expr = "<math><mn>5</mn><mi>x</mi><mo>+</mo><mn>1</mn><mo>≡</mo><mn>13</mn><mo>(</mo><mi>mod</mi><mn>26</mn><mo>)</mo></math>";
  test("es", "ClearSpeak", expr, "5 x más 1, es congruente con 13, módulo 26")?;
  let not_congruent = "<math><mi>q</mi><mo>≢</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mi>p</mi><mo>)</mo></math>";
  test("es", "ClearSpeak", not_congruent, "q no es congruente con 1, módulo p")?;
  test_prefs("es", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "5 x más 1, congruente con 13, mod 26")?;
  return Ok(());
}

#[test]
fn gcd_lcm_verbosity() -> Result<()> {
  // como el nombre escrito ("mcd(2, 3)"), el intent dice la forma larga; la abreviatura queda solo en Terse
  let gcd = "<math><mrow intent='greatest-common-divisor($a,$b)'><mi>mcd</mi><mo>(</mo><mn arg='a'>2</mn><mo>,</mo><mn arg='b'>3</mn><mo>)</mo></mrow></math>";
  test("es", "ClearSpeak", gcd, "el máximo común divisor de 2 coma, 3")?;
  test_prefs("es", "ClearSpeak", vec![("Verbosity", "Terse")], gcd, "mcd 2 coma, 3")?;
  let lcm = "<math><mrow intent='least-common-multiple($a,$b)'><mi>mcm</mi><mo>(</mo><mn arg='a'>4</mn><mo>,</mo><mn arg='b'>6</mn><mo>)</mo></mrow></math>";
  test("es", "SimpleSpeak", lcm, "el mínimo común múltiplo de 4 coma, 6")?;
  test_prefs("es", "SimpleSpeak", vec![("Verbosity", "Terse")], lcm, "mcm 4 coma, 6")?;
  return Ok(());
}

#[test]
fn literal_root_index_first() -> Result<()> {
  // con ":literal" (y en LiteralSpeak) se dice primero el índice (el segundo hijo de mroot) y después el radicando
  let expr = "<math intent=':literal'><mroot><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow><mn>3</mn></mroot></math>";
  test("es", "ClearSpeak", expr, "la raíz con índice 3, de x más 1, fin de raíz")?;
  test("es", "SimpleSpeak", expr, "la raíz con índice 3, de x más 1, fin de raíz")?;
  let expr = "<math><mroot><mi>x</mi><mrow><mi>n</mi><mo>+</mo><mn>1</mn></mrow></mroot></math>";
  test("es", "LiteralSpeak", expr, "la raíz con índice n más 1, de x")?;
  return Ok(());
}

#[test]
fn mod_operator() -> Result<()> {
  // "a mod n" as an operation (not a congruence) is "a módulo n"; Terse keeps "mod"
  let expr = "<math><mi>a</mi><mo>mod</mo><mi>n</mi></math>";
  test("es", "ClearSpeak", expr, "a módulo n")?;
  test("es", "SimpleSpeak", expr, "a módulo n")?;
  test_prefs("es", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "a mod n")?;
  let expr = "<math><mn>10</mn><mo>mod</mo><mn>3</mn><mo>=</mo><mn>1</mn></math>";
  test("es", "ClearSpeak", expr, "10 módulo 3, es igual a 1")?;
  return Ok(());
}

#[test]
fn mod_with_accent() -> Result<()> {
  // babel's Spanish \bmod and \pmod write "mód"; it is read like "mod"
  let expr = "<math><mn>10</mn><mo>≡</mo><mn>1</mn><mo>(</mo><mi>mód</mi><mn>3</mn><mo>)</mo></math>";
  test("es", "ClearSpeak", expr, "10 es congruente con 1, módulo 3")?;
  let expr = "<math><mi>a</mi><mo>≡</mo><mi>b</mi><mi>mód</mi><mi>n</mi></math>";
  test("es", "ClearSpeak", expr, "a es congruente con b, módulo n")?;
  let expr = "<math><mi>a</mi><mi>mód</mi><mi>n</mi></math>";
  test("es", "ClearSpeak", expr, "a módulo n")?;
  return Ok(());
}

/// "∂" sin intent, en forma de operador: ∂/∂x y. Con un "+" después de la fracción no es una derivada.
#[test]
fn partial_derivative_operator_no_intent() -> Result<()> {
    let first = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mi>y</mi></math>";
    test("es", "SimpleSpeak", first, "la derivada parcial de y respecto de x")?;
    test_prefs("es", "SimpleSpeak", vec![("Verbosity", "Terse")], first, "derivada parcial de y respecto de x")?;
    let second = "<math><mfrac><msup><mo>∂</mo><mn>2</mn></msup><mrow><mo>∂</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test("es", "SimpleSpeak", second, "la derivada parcial segunda de y respecto de x")?;
    let fifth = "<math><mfrac><msup><mo>∂</mo><mn>5</mn></msup><mrow><mo>∂</mo><msup><mi>x</mi><mn>5</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test("es", "SimpleSpeak", fifth, "la derivada parcial de orden 5 de y respecto de x")?;
    let plus = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mo>+</mo><mi>y</mi></math>";
    test("es", "SimpleSpeak", plus, "fracción, derivada parcial partido por, derivada parcial x, fin de fracción; más y")?;
    return Ok(());
}

/// El producto invisible de una derivada no se dice ("la derivada de por abrir paréntesis…", "respecto de por x").
#[test]
fn derivative_invisible_times_not_spoken() -> Result<()> {
    let parens = "<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mrow><mo>(</mo><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>1</mn><mo>)</mo></mrow></math>";
    test("es", "SimpleSpeak", parens, "la derivada de abrir paréntesis, x al cuadrado más 1, cerrar paréntesis respecto de x")?;
    let n_plus_1 = "<math><mfrac><mrow><msup><mi>d</mi><mrow><mi>n</mi><mo>+</mo><mn>1</mn></mrow></msup><mi>y</mi></mrow>\
                          <mrow><mi>d</mi><msup><mi>x</mi><mrow><mi>n</mi><mo>+</mo><mn>1</mn></mrow></msup></mrow></mfrac></math>";
    test("es", "SimpleSpeak", n_plus_1, "la derivada de orden n más 1 de y respecto de x")?;
    return Ok(());
}

/// "∂" con la variable como subíndice: ∂ₓf y ∂ₓ²f. Con un "+" después no hay nada que derivar.
#[test]
fn partial_derivative_subscript() -> Result<()> {
    let first = "<math><msub><mo>∂</mo><mi>x</mi></msub><mi>f</mi></math>";
    test("es", "SimpleSpeak", first, "la derivada parcial de f respecto de x")?;
    test("es", "ClearSpeak", first, "la derivada parcial de f respecto de x")?;
    test("es", "SimpleSpeak", "<math><msubsup><mo>∂</mo><mi>x</mi><mn>2</mn></msubsup><mi>f</mi></math>", "la derivada parcial segunda de f respecto de x")?;
    let plus = "<math><msub><mo>∂</mo><mi>x</mi></msub><mo>+</mo><mi>f</mi></math>";
    test("es", "SimpleSpeak", plus, "derivada parcial sub x; más f")?;
    test("es", "ClearSpeak", plus, "derivada parcial sub x; más f")?;
    return Ok(());
}
