use crate::common::*;
use anyhow::Result;

#[test]
fn complex() -> Result<()> {
    let expr = "<math>
                    <mi>ℂ</mi>
                </math>";
    test("es", "ClearSpeak", expr, "los números complejos")?;
    return Ok(());

}

#[test]
fn natural() -> Result<()> {
    let expr = "<math>
                    <mi>ℕ</mi>
                </math>";
    test("es", "ClearSpeak", expr, "los números naturales")?;
    return Ok(());

}

#[test]
fn rationals() -> Result<()> {
    let expr = "<math>
                    <mi>ℚ</mi>
                </math>";
    test("es", "ClearSpeak", expr, "los números racionales")?;
    return Ok(());

}

#[test]
fn reals() -> Result<()> {
    let expr = "<math>
                    <mi>ℝ</mi>
                </math>";
    test("es", "ClearSpeak", expr, "los números reales")?;
    return Ok(());

}

#[test]
fn integers() -> Result<()> {
    let expr = "<math>
                    <mi>ℤ</mi>
                </math>";
    test("es", "ClearSpeak", expr, "los enteros")?;
    return Ok(());

}



#[test]
fn msup_complex() -> Result<()> {
    let expr = "<math>
                <msup>
                    <mi>ℂ</mi>
                    <mn>2</mn>
                </msup>
                </math>";
    test("es", "ClearSpeak", expr, "C 2")?;
    return Ok(());

}

#[test]
fn msup_natural() -> Result<()> {
    let expr = "<math>
                <msup>
                    <mi>ℕ</mi>
                    <mn>2</mn>
                </msup>
            </math>";
    test("es", "ClearSpeak", expr, "N 2")?;
    return Ok(());

}

#[test]
fn msup_rationals() -> Result<()> {
    let expr = "<math>
                <msup>
                    <mi>ℚ</mi>
                    <mn>2</mn>
                </msup>
            </math>";
    test("es", "ClearSpeak", expr, "Q 2")?;
    return Ok(());

}

#[test]
fn msup_reals() -> Result<()> {
    let expr = "<math>
                <msup>
                    <mi>ℝ</mi>
                    <mn>3</mn>
                </msup>
            </math>";
    test("es", "ClearSpeak", expr, "R 3")?;
    return Ok(());

}

#[test]
fn msup_integers() -> Result<()> {
    let expr = "<math>
                <msup>
                    <mi>ℤ</mi>
                    <mn>4</mn>
                </msup>
            </math>";
    test("es", "ClearSpeak", expr, "Z 4")?;
    return Ok(());

}

#[test]
fn msup_positive_integers() -> Result<()> {
    let expr = "<math>
                <msup>
                    <mi>ℤ</mi>
                    <mo>+</mo>
                </msup>
            </math>";
    test("es", "ClearSpeak", expr, "los enteros positivos")?;
    return Ok(());

}

#[test]
fn msup_negative_integers() -> Result<()> {
    let expr = "<math>
                <msup>
                    <mi>ℤ</mi>
                    <mo>-</mo>
                </msup>
            </math>";
    test("es", "ClearSpeak", expr, "los enteros negativos")?;
    return Ok(());

}

#[test]
fn msup_positive_rationals() -> Result<()> {
    let expr = "<math>
                <msup>
                    <mi>ℚ</mi>
                    <mo>+</mo>
                </msup>
            </math>";
    test("es", "ClearSpeak", expr, "los números racionales positivos")?;
    return Ok(());

}

#[test]
fn msup_negative_rationals() -> Result<()> {
    let expr = "<math>
                <msup>
                    <mi>ℚ</mi>
                    <mo>-</mo>
                </msup>
            </math>";
    test("es", "ClearSpeak", expr, "los números racionales negativos")?;
    return Ok(());

}

#[test]
fn empty_set() -> Result<()> {
    let expr = "<math>
                <mo>{</mo> <mo>}</mo>
            </math>";
    test("es", "ClearSpeak", expr, "el conjunto vacío")?;
    return Ok(());

}

#[test]
fn single_element_set() -> Result<()> {
    let expr = "<math>
                <mo>{</mo> <mn>12</mn><mo>}</mo>
            </math>";
    test("es", "ClearSpeak", expr, "el conjunto 12")?;
    return Ok(());

}

#[test]
fn multiple_element_set() -> Result<()> {
    let expr = "<math>
                <mo>{</mo> <mn>5</mn> <mo>,</mo> <mn>10</mn>  <mo>,</mo> <mn>15</mn> <mo>}</mo>
            </math>";
    test("es", "ClearSpeak", expr, "el conjunto 5 coma, 10 coma, 15")?;
    return Ok(());

}

#[test]
fn set_with_colon() -> Result<()> {
    let expr = "<math>
                    <mo>{</mo> <mrow><mi>x</mi><mo>:</mo><mi>x</mi><mo>&#x003E;</mo><mn>2</mn></mrow> <mo>}</mo>
            </math>";
    test("es", "ClearSpeak", expr, "el conjunto de todos los x tal que x es mayor que 2")?;
    return Ok(());

}

#[test]
fn set_with_slash() -> Result<()> {
    // In Spanish, "/" after the variable at the start of a set means "such that" ("tal que")
    let expr = "<math>
                    <mo>{</mo><mi>x</mi><mo>/</mo><mi>x</mi><mo>&#x003E;</mo><mn>2</mn><mo>}</mo>
            </math>";
    test("es", "ClearSpeak", expr, "el conjunto de todos los x tal que x es mayor que 2")?;
    return Ok(());
}

#[test]
fn set_with_slash_in_mrow() -> Result<()> {
    // Same as set_with_slash, with the contents of the braces in an mrow
    let expr = "<math>
                    <mo>{</mo> <mrow><mi>x</mi><mo>/</mo><mi>x</mi><mo>&#x003E;</mo><mn>2</mn></mrow> <mo>}</mo>
            </math>";
    test("es", "ClearSpeak", expr, "el conjunto de todos los x tal que x es mayor que 2")?;
    return Ok(());
}

#[test]
fn set_with_division_slash() -> Result<()> {
    // The division slash (∕, U+2215) is canonicalized to "/", so it also means "such that" here
    let expr = "<math>
                    <mo>{</mo><mi>x</mi><mo>&#x2215;</mo><mi>x</mi><mo>&#x003E;</mo><mn>2</mn><mo>}</mo>
            </math>";
    test("es", "ClearSpeak", expr, "el conjunto de todos los x tal que x es mayor que 2")?;
    return Ok(());
}

#[test]
fn set_with_bar() -> Result<()> {
    let expr = "<math>
                    <mo>{</mo> <mrow><mi>x</mi><mo>|</mo><mi>x</mi><mo>&#x003E;</mo><mn>2</mn></mrow> <mo>}</mo>
            </math>";
    test("es", "ClearSpeak", expr, "el conjunto de todos los x tal que x es mayor que 2")?;
    return Ok(());

}

#[test]
fn element_alone() -> Result<()> {
    let expr = "<math>
            <mn>3</mn><mo>+</mo><mn>2</mn><mi>i</mi><mo>∉</mo><mi>ℝ</mi>
        </math>";
    test("es", "ClearSpeak", expr, "3 más 2 i, no pertenece a los números reales")?;
    return Ok(());

}

#[test]
fn element_under_sum() -> Result<()> {
    let expr = "<math>
            <munder>
                <mo>∑</mo>
                <mrow> <mi>i</mi> <mo>∈</mo> <mi>ℤ</mi> </mrow>
            </munder>
            <mfrac>
                <mn>1</mn>
                <mrow> <msup>  <mi>i</mi> <mn>2</mn> </msup> </mrow>
            </mfrac>
        </math>";
    test("es", "ClearSpeak", expr,
                    "la suma sobre i pertenece a los enteros de; la fracción con numerador 1; y denominador i al cuadrado")?;
                    return Ok(());

}

#[test]
fn complicated_set_with_colon() -> Result<()> {
    let expr = "<math>
            <mo>{</mo>
            <mi>x</mi>
            <mo>∈</mo>
            <mi>ℤ</mi>
            <mo>:</mo>
            <mn>2</mn>
            <mo>&#x003C;</mo>
            <mi>x</mi>
            <mo>&#x003C;</mo>
            <mn>7</mn>
            <mo>}</mo>
        </math>";
    test("es", "ClearSpeak", expr, "el conjunto de todos los x pertenecientes a los enteros tal que 2 es menor que x, que es menor que 7")?;
    return Ok(());

}

#[test]
fn complicated_set_with_mtext() -> Result<()> {
    // as of 8/5/21, parsing of "|" is problematic in the example, so <mrows> are needed for this test
    let expr = "<math>
        <mo>{</mo>
        <mrow> <mi>x</mi><mo>∈</mo><mi>ℕ</mi></mrow>
        <mo>|</mo>
        <mrow><mi>x</mi> <mtext>es un número par</mtext> </mrow>
        <mo>}</mo>
        </math>";
    test("es", "ClearSpeak", expr, 
            "el conjunto de todos los x pertenecientes a, los números naturales tal que x es un número par")?;
            return Ok(());

}


#[test]
fn set_with_bar_member() -> Result<()> {
    let expr = "<math>
            <mo>{</mo>
            <mi>x</mi>
            <mo>∈</mo>
            <mi>ℤ</mi>
            <mo>:</mo>
            <mi>x</mi>
            <mo>&#x003E;</mo>
            <mn>5</mn>
            <mo>}</mo>
            </math>";
    test_ClearSpeak("es", "ClearSpeak_SetMemberSymbol", "Member",
                expr, "el conjunto de todos los x miembro de los enteros tal que x es mayor que 5")?;
                return Ok(());

}

#[test]
fn element_alone_member() -> Result<()> {
    let expr = "<math>
            <mn>3</mn><mo>+</mo><mn>2</mn><mi>i</mi><mo>∉</mo><mi>ℝ</mi>
        </math>";
    test_ClearSpeak("es", "ClearSpeak_SetMemberSymbol", "Member",
                expr, "3 más 2 i, no es miembro de, los números reales")?;
                return Ok(());

}

#[test]
fn element_under_sum_member() -> Result<()> {
    let expr = "<math>
            <munder>
                <mo>∑</mo>
                <mrow> <mi>i</mi> <mo>∈</mo> <mi>ℤ</mi> </mrow>
            </munder>
            <mfrac>
                <mn>1</mn>
                <mrow> <msup>  <mi>i</mi> <mn>2</mn> </msup> </mrow>
            </mfrac>
        </math>";
    test_ClearSpeak("es", "ClearSpeak_SetMemberSymbol", "Member",
                expr, "la suma sobre i es miembro de los enteros de; la fracción con numerador 1; y denominador i al cuadrado")?;
                return Ok(());

}


#[test]
fn set_with_bar_element() -> Result<()> {
    let expr = "<math>
            <mo>{</mo>
            <mi>x</mi>
            <mo>∈</mo>
            <mi>ℤ</mi>
            <mo>:</mo>
            <mi>x</mi>
            <mo>&#x003E;</mo>
            <mn>5</mn>
            <mo>}</mo>
            </math>";
    test_ClearSpeak("es", "ClearSpeak_SetMemberSymbol", "Element",
                expr, "el conjunto de todos los x elemento de los enteros tal que x es mayor que 5")?;
                return Ok(());

}

#[test]
fn element_alone_element() -> Result<()> {
    let expr = "<math>
            <mn>3</mn><mo>+</mo><mn>2</mn><mi>i</mi><mo>∉</mo><mi>ℝ</mi>
        </math>";
    test_ClearSpeak("es", "ClearSpeak_SetMemberSymbol", "Element",
                expr, "3 más 2 i, no es un elemento de, los números reales")?;
                return Ok(());

}

#[test]
fn element_under_sum_element() -> Result<()> {
    let expr = "<math>
            <munder>
                <mo>∑</mo>
                <mrow> <mi>i</mi> <mo>∈</mo> <mi>ℤ</mi> </mrow>
            </munder>
            <mfrac>
                <mn>1</mn>
                <mrow> <msup>  <mi>i</mi> <mn>2</mn> </msup> </mrow>
            </mfrac>
        </math>";
    test_ClearSpeak("es", "ClearSpeak_SetMemberSymbol", "Element",
                expr, "la suma sobre i es un elemento de los enteros de; la fracción con numerador 1; y denominador i al cuadrado")?;
                return Ok(());

}

#[test]
fn set_with_bar_in() -> Result<()> {
    let expr = "<math>
            <mo>{</mo>
            <mi>x</mi>
            <mo>∈</mo>
            <mi>ℤ</mi>
            <mo>:</mo>
            <mi>x</mi>
            <mo>&#x003E;</mo>
            <mn>5</mn>
            <mo>}</mo>
            </math>";
    test_ClearSpeak("es", "ClearSpeak_SetMemberSymbol", "In",
                expr, "el conjunto de todos los x en los enteros tal que x es mayor que 5")?;
                return Ok(());

}

#[test]
fn element_alone_in() -> Result<()> {
    let expr = "<math>
            <mn>3</mn><mo>+</mo><mn>2</mn><mi>i</mi><mo>∉</mo><mi>ℝ</mi>
        </math>";
    test_ClearSpeak("es", "ClearSpeak_SetMemberSymbol", "In",
                expr, "3 más 2 i, no está en los números reales")?;
                return Ok(());

}

#[test]
fn element_under_sum_in() -> Result<()> {
    let expr = "<math>
            <munder>
                <mo>∑</mo>
                <mrow> <mi>i</mi> <mo>∈</mo> <mi>ℤ</mi> </mrow>
            </munder>
            <mfrac>
                <mn>1</mn>
                <mrow> <msup>  <mi>i</mi> <mn>2</mn> </msup> </mrow>
            </mfrac>
        </math>";
    test_ClearSpeak("es", "ClearSpeak_SetMemberSymbol", "In",
                expr, "la suma sobre i está en los enteros de; la fracción con numerador 1; y denominador i al cuadrado")?;
                return Ok(());

}

#[test]
fn set_with_bar_belongs() -> Result<()> {
    let expr = "<math>
            <mo>{</mo>
            <mi>x</mi>
            <mo>∈</mo>
            <mi>ℤ</mi>
            <mo>:</mo>
            <mi>x</mi>
            <mo>&#x003E;</mo>
            <mn>5</mn>
            <mo>}</mo>
            </math>";
    test_ClearSpeak("es", "ClearSpeak_SetMemberSymbol", "Belongs",
                expr, "el conjunto de todos los x pertenecientes a los enteros tal que x es mayor que 5")?;
                return Ok(());

}

#[test]
fn element_alone_belongs() -> Result<()> {
    let expr = "<math>
            <mn>3</mn><mo>+</mo><mn>2</mn><mi>i</mi><mo>∉</mo><mi>ℝ</mi>
        </math>";
    test_ClearSpeak("es", "ClearSpeak_SetMemberSymbol", "Belongs",
                expr, "3 más 2 i, no pertenece a los números reales")?;
                return Ok(());

}

#[test]
fn element_under_sum_belongs() -> Result<()> {
    let expr = "<math>
            <munder>
                <mo>∑</mo>
                <mrow> <mi>i</mi> <mo>∈</mo> <mi>ℤ</mi> </mrow>
            </munder>
            <mfrac>
                <mn>1</mn>
                <mrow> <msup>  <mi>i</mi> <mn>2</mn> </msup> </mrow>
            </mfrac>
        </math>";
    test_ClearSpeak("es", "ClearSpeak_SetMemberSymbol", "Belongs",
                expr, "la suma sobre i pertenece a los enteros de; la fracción con numerador 1; y denominador i al cuadrado")?;
                return Ok(());

}


#[test]
fn set_member_woall() -> Result<()> {
    let expr = "<math>
            <mo>{</mo>
            <mi>x</mi>
            <mo>∈</mo>
            <mi>ℤ</mi>
            <mo>:</mo>
            <mi>x</mi>
            <mo>&#x003E;</mo>
            <mn>5</mn>
            <mo>}</mo>
            </math>";
            test_ClearSpeak_prefs("es", vec![("ClearSpeak_SetMemberSymbol", "Member"), ("ClearSpeak_Sets", "woAll")],
                expr, "el conjunto de x miembro de los enteros tal que x es mayor que 5")?;
                return Ok(());

}

#[test]
fn multiple_element_set_woall() -> Result<()> {
    let expr = "<math>
                <mo>{</mo> <mn>5</mn> <mo>,</mo> <mn>10</mn>  <mo>,</mo> <mn>15</mn> <mo>}</mo>
            </math>";
    test_ClearSpeak("es", "ClearSpeak_Sets", "woAll", expr, "el conjunto 5 coma, 10 coma, 15")?;
    return Ok(());

}

#[test]
fn multiple_element_set_silent_bracket() -> Result<()> {
    let expr = "<math>
                <mo>{</mo> <mn>5</mn> <mo>,</mo> <mn>10</mn>  <mo>,</mo> <mn>15</mn> <mo>}</mo>
            </math>";
            test_ClearSpeak("es", "ClearSpeak_Sets", "SilentBracket", expr, "5 coma, 10 coma, 15")?;
            return Ok(());

        }

#[test]
fn silent_bracket() -> Result<()> {
    let expr = "<math>
                <mo>{</mo><mrow><mi>x</mi><mo>|</mo><mi>x</mi><mo>&#x003E;</mo><mn>2</mn></mrow><mo>}</mo>
            </math>";
            test_ClearSpeak("es", "ClearSpeak_Sets", "SilentBracket", expr,
                    "el conjunto de todos los x tal que x es mayor que 2")?;
                    return Ok(());

        }

#[test]
fn number_sets_terse_without_article() -> Result<()> {
    // en modo breve los conjuntos de números van sin artículo, todos por igual
    let expr = "<math><mi>n</mi><mo>∈</mo><mi>ℕ</mi></math>";
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "n pertenece a números naturales")?;
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "n pertenece a los números naturales")?;
    let expr = "<math><msup><mi>ℤ</mi><mo>−</mo></msup></math>";
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "enteros negativos")?;
    return Ok(());
}

#[test]
fn set_with_comma_in_condition() -> Result<()> {
  // la condición es todo lo que sigue al "tal que" (#1345); la coma es solo una pausa
  let cases = [
    ("<math><mo>{</mo><mi>x</mi><mo>∣</mo><mi>x</mi><mo>∈</mo><mi>A</mi><mo>,</mo><mi>x</mi><mo>&gt;</mo><mn>0</mn><mo>}</mo></math>",
     "el conjunto de todos los x tal que x pertenece a mayúscula a; x es mayor que 0"),
    ("<math><mo>{</mo><mi>x</mi><mo>/</mo><mi>x</mi><mo>∈</mo><mi>ℕ</mi><mo>,</mo><mi>x</mi><mo>&lt;</mo><mn>5</mn><mo>}</mo></math>",
     "el conjunto de todos los x tal que x pertenece a los números naturales; x es menor que 5"),
    ("<math><mo>{</mo><mi>x</mi><mo>∈</mo><mi>ℝ</mi><mo>|</mo><mi>x</mi><mo>&gt;</mo><mn>0</mn><mo>,</mo><mi>x</mi><mo>&lt;</mo><mn>1</mn><mo>}</mo></math>",
     "el conjunto de todos los x pertenecientes a, los números reales tal que x es mayor que 0; x es menor que 1"),
    // "pertenecientes" solo para la variable, no en la condición
    ("<math><mo>{</mo><msup><mi>x</mi><mn>2</mn></msup><mo>:</mo><mi>x</mi><mo>∈</mo><mi>A</mi><mo>}</mo></math>",
     "el conjunto de todos los x al cuadrado tal que x pertenece a mayúscula a"),
  ];
  for (expr, speech) in cases {
    test("es", "ClearSpeak", expr, speech)?;
  }
  return Ok(());
}

#[test]
fn set_with_semicolon() -> Result<()> {
  // CMU 2024 (p. 67): ";" is one of the signs for "tal que"; in the condition it is only a pause
  let cases = [
    ("<math><mo>{</mo><mi>x</mi><mo>∈</mo><mi>ℝ</mi><mo>;</mo><mi>x</mi><mo>&gt;</mo><mn>0</mn><mo>}</mo></math>",
     "el conjunto de todos los x pertenecientes a, los números reales tal que x es mayor que 0"),
    ("<math><mo>{</mo><mi>x</mi><mo>∈</mo><mi>ℝ</mi><mo>;</mo><mi>x</mi><mo>&gt;</mo><mn>0</mn><mo>;</mo><mi>x</mi><mo>≠</mo><mn>1</mn><mo>}</mo></math>",
     "el conjunto de todos los x pertenecientes a, los números reales tal que x es mayor que 0; x es distinto de 1"),
    ("<math><mo>{</mo><mi>x</mi><mo>:</mo><mi>x</mi><mo>∈</mo><mi>A</mi><mo>;</mo><mi>x</mi><mo>&gt;</mo><mn>0</mn><mo>}</mo></math>",
     "el conjunto de todos los x tal que x pertenece a mayúscula a; x es mayor que 0"),
    // a list
    ("<math><mo>{</mo><mn>1</mn><mo>;</mo><mn>2</mn><mo>}</mo></math>", "abrir llaves, 1 punto y coma 2, cerrar llaves"),
  ];
  for (expr, speech) in cases {
    test("es", "ClearSpeak", expr, speech)?;
  }
  return Ok(());
}
