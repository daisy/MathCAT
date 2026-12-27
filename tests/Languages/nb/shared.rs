/// Tests for rules shared between various speech styles:
/// *  modified var
use crate::common::*;
use anyhow::Result;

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
    test("nb", "SimpleSpeak", expr, 
        "a grav aksent, b tilde, c breve, b hake, c grav aksent; pluss r hake pluss; x prikk, y prikk, z trema, u trippel prikk; v fire prikker; pluss x hatt, pluss vektor t")?;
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
    test("nb", "SimpleSpeak", expr, "grenseverdien når x går mot 0, av, brøk, sinus av x, over x, slutt brøk")?;
    test_prefs("nb", "SimpleSpeak", vec![("Impairment", "LearningDisability")], expr,
            "grenseverdien når x går mot 0, av, brøk, sinus av x, over x, slutt brøk")?;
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
    test("nb", "SimpleSpeak", expr, "grenseverdien når x går fra venstre mot 0, av sinus av x")?;
    return Ok(());

}


#[test]
fn binomial_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>C</mi><mi>m</mi><none/><mprescripts/><mi>n</mi><none/></mmultiscripts></math>";
    test("nb", "SimpleSpeak", expr, "n over m")?;
    return Ok(());

}

#[test]
fn binomial_mmultiscripts_other() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>C</mi><mi>m</mi><none/><mprescripts/><none/><mi>n</mi></mmultiscripts></math>";
    test("nb", "SimpleSpeak", expr, "n over m")?;
    return Ok(());

}

#[test]
fn binomial_subscript() -> Result<()> {  // C_{n,k}
    let expr = "<math><msub><mi>C</mi><mrow><mi>n</mi><mo>,</mo><mi>m</mi></mrow></msub></math>";
    test("nb", "SimpleSpeak", expr, "n over m")?;
    return Ok(());

}

#[test]
fn permutation_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>P</mi><mi>k</mi><none/><mprescripts/><mi>n</mi><none/></mmultiscripts></math>";
    test("nb", "SimpleSpeak", expr, "antallet permutasjoner av k elementer av n")?;
    return Ok(());

}

#[test]
fn permutation_mmultiscripts_sup() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>P</mi><mi>k</mi><none/><mprescripts/><none/><mi>n</mi></mmultiscripts></math>";
    test("nb", "SimpleSpeak", expr, "antallet permutasjoner av k elementer av n")?;
    return Ok(());

}

#[test]
fn permutation_msubsup() -> Result<()> {
    let expr = "<math><msubsup><mi>P</mi><mi>k</mi><mi>n</mi></msubsup></math>";
    test("nb", "SimpleSpeak", expr, "antallet permutasjoner av k elementer av n")?;
    return Ok(());

}

#[test]
fn tensor_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts>
            <mi>R</mi> <mi>i</mi><none/> <none/><mi>j</mi> <mi>k</mi><none/> <mi>l</mi><none/> 
        </mmultiscripts></math>";
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
            "stor r med 4 høyre indeks, senket i, og hevet ingen, senket ingen, og hevet j, senket k, og hevet ingen, senket l, og hevet ingen")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
            "stor r med 4 høyre indeks, senket i, og hevet ingen, senket ingen, og hevet j, senket k, og hevet ingen, senket l, og hevet ingen")?;
            return Ok(());

}

#[test]
fn huge_num_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts>
            <mi>R</mi> <mi>i</mi><none/> <none/><mi>j</mi> <mi>k</mi><none/> <mi>l</mi><none/> <mi>m</mi><none/>
            <mprescripts/> <mi>I</mi><none/> <none/><mi>J</mi> <mi>K</mi><none/> <mi>L</mi><none/>
        </mmultiscripts></math>";
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
            "stor r med 4 venstre indeks, senket stor i, og hevet ingen; senket ingen, og hevet stor j; senket stor k, og hevet ingen; senket stor l, og hevet ingen, og med 5 høyre indeks, senket i, og hevet ingen, senket ingen, og hevet j, senket k, og hevet ingen, senket l, og hevet ingen, senket m, og hevet ingen")?;
            return Ok(());

}

#[test]
fn prime() -> Result<()> {
    let expr = "<math> <msup><mi>x</mi><mo >&#x2032;</mo></msup> </math>";
    test("nb", "SimpleSpeak", expr, "x primtegn")?;
    return Ok(());

}

// Derivatives written as plain presentation MathML (no `intent`) are not inferred as derivatives.
// Leibniz forms (d y/d x and d/d x y, with y inside or outside the fraction) are spoken by the rules in
// SharedRules/calculus.yaml: "d squared y by d x squared", or when Verbose "the second derivative of y with respect to x".
// Prime notation is spoken as the primes it looks like. These tests record that current speech
// so a future derivative heuristic shows up as a deliberate change.

#[test]
fn derivative_leibniz_first_order_no_intent() -> Result<()> {
    // dy/dx with y inside the fraction.
    let expr = "<math><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "d y over d x")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "d y over d x")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "den deriverte av y, med hensyn på x")?;
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "den deriverte av y, med hensyn på x")?;
    return Ok(());
}

#[test]
fn derivative_leibniz_second_order_no_intent() -> Result<()> {
    // d^2 y / dx^2 with y inside the fraction.
    let expr = "<math><mfrac><mrow><msup><mi>d</mi><mn>2</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "d i andre, y, over d x i andre")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "d i andre, y, over d x i andre")?;
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "den andre deriverte av y, med hensyn på x")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "den andre deriverte av y, med hensyn på x")?;
    return Ok(());
}

#[test]
fn derivative_leibniz_third_order_no_intent() -> Result<()> {
    // d^3 y / dx^3 with y inside the fraction.
    let expr = "<math><mfrac><mrow><msup><mi>d</mi><mn>3</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>3</mn></msup></mrow></mfrac></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "d i tredje, y, over d x i tredje")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "d i tredje, y, over d x i tredje")?;
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "den tredje deriverte av y, med hensyn på x")?;
    return Ok(());
}

#[test]
fn derivative_leibniz_nth_order_no_intent() -> Result<()> {
    // d^n y / dx^n with y inside the fraction and a symbolic order.
    let expr = "<math><mfrac><mrow><msup><mi>d</mi><mi>n</mi></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "d opphøyd i n, y, over d x opphøyd i n")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "d opphøyd i n, y, over d x opphøyd i n")?;
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "den deriverte av orden n, av y, med hensyn på x")?;
    return Ok(());
}

#[test]
fn derivative_operator_first_order_no_intent() -> Result<()> {
    // d/dx followed by y: the fraction is the operator and y is outside it.
    let expr = "<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mi>y</mi></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "d y over d x")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "d y over d x")?;
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "den deriverte av y, med hensyn på x")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "den deriverte av y, med hensyn på x")?;
    return Ok(());
}

#[test]
fn derivative_operator_plus_is_not_operand_no_intent() -> Result<()> {
    // d/dx + y: the plus is an addition, not the invisible times of the operator form, so the
    // fraction is not read as a derivative operator and the plus is spoken (not "d y over d x").
    let expr = "<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mo>+</mo><mi>y</mi></math>";
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "brøk, d over, d x, slutt brøk; pluss y")?;
    return Ok(());
}

#[test]
fn derivative_operator_second_order_no_intent() -> Result<()> {
    // d^2/dx^2 followed by y.
    let expr = "<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "d i andre, y, over d x i andre")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "d i andre, y, over d x i andre")?;
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "den andre deriverte av y, med hensyn på x")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "den andre deriverte av y, med hensyn på x")?;
    return Ok(());
}

#[test]
fn derivative_operator_third_order_no_intent() -> Result<()> {
    // d^3/dx^3 followed by y.
    let expr = "<math><mfrac><msup><mi>d</mi><mn>3</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>3</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "d i tredje, y, over d x i tredje")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "d i tredje, y, over d x i tredje")?;
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "den tredje deriverte av y, med hensyn på x")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "den tredje deriverte av y, med hensyn på x")?;
    return Ok(());
}

#[test]
fn derivative_operator_nth_order_no_intent() -> Result<()> {
    // d^n/dx^n followed by y, with a symbolic order.
    let expr = "<math><mfrac><msup><mi>d</mi><mi>n</mi></msup><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "d opphøyd i n, y, over d x opphøyd i n")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "d opphøyd i n, y, over d x opphøyd i n")?;
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "den deriverte av orden n, av y, med hensyn på x")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "den deriverte av orden n, av y, med hensyn på x")?;
    return Ok(());
}

#[test]
fn derivative_operator_function_no_intent() -> Result<()> {
    // d/dx and d^2/dx^2 followed by sin x: the operand outside the fraction is a function application,
    // which is spoken as one unit.
    let first = "<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], first, "d sin x over d x")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], first, "d sin x over d x")?;
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Verbose")], first, "den deriverte av sinus x, med hensyn på x")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], first, "den deriverte av sinus av x, med hensyn på x")?;
    let second = "<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], second, "d i andre, sin x, over d x i andre")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], second, "d i andre, sin x, over d x i andre")?;
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Verbose")], second, "den andre deriverte av sinus x, med hensyn på x")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], second, "den andre deriverte av sinus av x, med hensyn på x")?;
    return Ok(());
}

#[test]
fn derivative_leibniz_function_in_numerator_no_intent() -> Result<()> {
    // d sin x / d x and d^2 sin x / d x^2: the function application is inside the numerator after the d.
    let first = "<math><mfrac><mrow><mi>d</mi><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], first, "d sin x over d x")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], first, "d sin x over d x")?;
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Verbose")], first, "den deriverte av sinus x, med hensyn på x")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], first, "den deriverte av sinus av x, med hensyn på x")?;
    let second = "<math><mfrac><mrow><msup><mi>d</mi><mn>2</mn></msup><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], second, "d i andre, sin x, over d x i andre")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], second, "d i andre, sin x, over d x i andre")?;
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Verbose")], second, "den andre deriverte av sinus x, med hensyn på x")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], second, "den andre deriverte av sinus av x, med hensyn på x")?;
    return Ok(());
}

#[test]
fn derivative_prime_notation_no_intent() -> Result<()> {
    // f'(x) and f''(x) are spoken with prime words and are not recognized as derivatives.
    let first = "<math><msup><mi>f</mi><mo>&#x2032;</mo></msup><mo>(</mo><mi>x</mi><mo>)</mo></math>";
    test("nb", "ClearSpeak", first, "f primtegn, av x")?;
    test("nb", "SimpleSpeak", first, "f primtegn, av x")?;
    let second = "<math><msup><mi>f</mi><mo>&#x2033;</mo></msup><mo>(</mo><mi>x</mi><mo>)</mo></math>";
    test("nb", "ClearSpeak", second, "f dobbelt primtegn, av x")?;
    test("nb", "SimpleSpeak", second, "f dobbelt primtegn, av x")?;
    return Ok(());
}

#[test]
fn given() -> Result<()> {
    let expr = "<math><mi>P</mi><mo>(</mo><mi>A</mi><mo>|</mo><mi>B</mi><mo>)</mo></math>";
    test("nb", "SimpleSpeak", expr, "stor p; startparentes; stor a, gitt stor b; sluttparentes")?;
    test("nb", "ClearSpeak", expr,  "stor p; startparentes; stor a, gitt stor b; sluttparentes")?; // not good, but follows the spec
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
    test("nb", "ClearSpeak", expr, "x, senket k, opphøyd i i")?;
    return Ok(());

}

#[test]
fn non_simple_msubsup() -> Result<()> {
  let expr = "<math><msubsup><mi>i</mi><mrow><mi>j</mi><mo>&#x2212;</mo><mn>2</mn></mrow><mi>k</mi></msubsup></math>";
  test("nb", "SimpleSpeak", expr, "i senket j minus 2 slutt senket, opphøyd i k")?;
  test("nb", "ClearSpeak", expr, "i senket j minus 2 slutt senket, opphøyd i k")?;
  test_prefs("nb", "SimpleSpeak", vec![("Impairment", "LearningDisability")], expr,
          "i senket j minus 2, opphøyd i k")?;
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
    test("nb", "ClearSpeak", expr, "x, senket k, opphøyd i i")?;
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
    test("nb", "ClearSpeak", expr, "stor i er lik, minus b r pluss z opphøyd i stor i")?;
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
    test("nb", "ClearSpeak", expr, "stor c pluss stor i pluss stor x")?;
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
              <mtext>&nbsp;and&nbsp;</mtext>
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
    test("nb", "SimpleSpeak", expr, "stor p; startparentes; stor a and stor b; sluttparentes; er lik; stor p; startparentes; stor a snitt stor b; sluttparentes; er lik, stor p av stor a, stor p av stor b")?;
    return Ok(());

}

#[test]
fn ignore_mtext_period() -> Result<()> {
    let expr = "<math><mrow><mrow><mo>{</mo><mn>2</mn><mo>}</mo></mrow><mtext>.</mtext></mrow></math>";
    test("nb", "SimpleSpeak", expr, "mengden 2")?;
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
    test("nb", "SimpleSpeak", expr, "fi av x er lik; c ganger, e opphøyd i minus h i andre x i andre, slutt eksponent")?;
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
    test("nb", "ClearSpeak", expr, "stor p; startparentes; stor a, gitt stor b; sluttparentes; er lik; brøken med teller; stor p; startparentes; stor a snitt stor b; sluttparentes; og nevner stor p av stor b")?;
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
  test("nb", "SimpleSpeak",expr, "det halvåpne intervallet fra og med 0 til 2 pi")?;
  return Ok(());

}

#[test]
fn caret_and_hat() -> Result<()> {
  let expr = "<math><mi>x</mi><mo>^</mo><mn>2</mn><mo>+</mo><mover><mi>y</mi><mo>^</mo></mover></math>";
  test("nb", "SimpleSpeak",expr, "x hatt 2 pluss y hatt")?;
  return Ok(());

}

#[test]
fn ac_current() -> Result<()> {
  // U+23E6 is spelled 'ac' before "current"; the value of spell is an XPath,
  // so it has to be the quoted string 'ac' -- the bare name ac matched no child and the whole expression failed
  let expr = "<math><mn>230</mn><mi mathvariant='normal'>V</mi><mo>&#x23e6;</mo></math>";
  test("nb", "SimpleSpeak", expr, "230 volt, vekselstrøm")?;
  return Ok(());
}

#[test]
fn dots() -> Result<()> {
  let expr = "<math>
         <mover><mi>x</mi><mo>.</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>..</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>...</mo></mover>
    </math>";
  test("nb", "SimpleSpeak",expr, "x prikk, pluss x .., pluss x ...")?;
  return Ok(());
}

#[test]
fn mn_with_space() -> Result<()> {
  let expr = "<math><mn>1 234 567</mn></math>";
  test_prefs("nb", "SimpleSpeak", vec![("DecimalSeparators", "."), ("BlockSeparators", " ,")], expr, "1234567")?;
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
  test_prefs("nb", "SimpleSpeak", vec![("IgnoreBold", "false")],
             expr, "fet x er lik, 2 sinus av fet t, minus 1")?;
  test_prefs("nb", "SimpleSpeak", vec![("IgnoreBold", "true")],
             expr, "x er lik, 2 sinus av t, minus 1")?;
             return Ok(());

}

#[test]
fn mn_with_block_and_decimal_separators() -> Result<()> {
  let expr = "<math><mn>1.234,56</mn></math>";                                       // may want to change this for another language
  test_prefs("nb", "SimpleSpeak", vec![("DecimalSeparators", ","), ("BlockSeparators", " .")], expr, "1234,56")?;
  return Ok(());

}

#[test]
fn divergence() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mo>&#xB7;</mo><mi mathvariant='normal'>F</mi></math>";                                       // may want to change this for another language
  test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "div stor f")?;
  test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "divergensen til stor f")?;
  return Ok(());

}

#[test]
fn curl() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mo>&#xD7;</mo><mi mathvariant='normal'>F</mi></math>";          
  // may want to change this for another language
  test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "curl stor f")?;
  test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "curlen til stor f")?;
  return Ok(());

}

#[test]
fn gradient() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mi mathvariant='normal'>F</mi></math>";          
  // may want to change this for another language
  test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "gradienten til stor f")?;
  test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "gradienten til stor f")?;
  return Ok(());

}

#[test]
fn laplace_no_children() -> Result<()> {
  let expr = "<math>
    <msup>
      <mo>&#x2207;</mo>
      <mn>2</mn>
    </msup>
  </math>";          
  // may want to change this for another language
  test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "laplas")?;
  test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "laplas")?;
  return Ok(());

}

#[test]
fn laplace_children() -> Result<()> {
  let expr = "<math>
    <mrow>
      <msup>
        <mo>&#x2207;</mo>
        <mn>2</mn>
      </msup>
      <mi>f</mi>
    </mrow>
  </math>";          
  // may want to change this for another language
  test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "laplas av f")?;
  test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "laplas av f")?;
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
    <mo intent='perpendicular'>⊥</mo>
    <mover data-latex='\vec{B}'>
      <mi data-latex='B'>B</mi>
      <mo stretchy='false'>→</mo>
    </mover>
  </mrow>
 </math>"#; 
  test("nb", "LiteralSpeak", expr, "stor a høyrepil bunn stor b høyrepil")?;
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
  test("nb", "LiteralSpeak", expr, "vertikal strek; x kryss, y midtstilt prikk, z skråstrek 2; pluss a; dobbel vertikal linje, b pluss x utropstegn; vertikal strek")?;
  return Ok(());

}

#[test]
fn literal_speak_with_name() -> Result<()> {
  let expr = r#"<math intent='forced($x)'>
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
  test("nb", "LiteralSpeak", expr, "forced f av, venstreparentes; x utropstegn; høyreparentes")?;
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
  test("nb", "LiteralSpeak", expr, "f av, venstreparentes; x utropstegn; høyreparentes")?;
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
    <mo intent='perpendicular'>⊥</mo>
    <mover data-latex='\vec{B}'>
      <mi data-latex='B'>B</mi>
      <mo stretchy='false'>→</mo>
    </mover>
  </mrow>
 </math>"#; 
  test("nb", "SimpleSpeak", expr, "stor a høyrepil, er vinkelrett på, stor b høyrepil")?;
  return Ok(());

}

#[test]
fn literal_intent_property_with_name() -> Result<()> {
  let expr = r#"<math intent='forced:literal($x)'>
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
  test("nb", "SimpleSpeak", expr, "forced f av; startparentes; x utropstegn; sluttparentes")?;
  return Ok(());

}

#[test]
fn congruence_modulo() -> Result<()> {
  // "a ≡ b (mod n)": "(mod n)" qualifies the whole relation, so no "times" or parens are spoken, and "≡" is "congruent to".
  // AI-generated translation (Claude Opus 5.5) -- needs review by a native speaker.
  let expr = "<math><mn>5</mn><mi>x</mi><mo>+</mo><mn>1</mn><mo>≡</mo><mn>13</mn><mo>(</mo><mi>mod</mi><mn>26</mn><mo>)</mo></math>";
  // NEEDS VERIFICATION
  test("nb", "ClearSpeak", expr, "5 x pluss 1, er kongruent med 13, modulo 26")?;
  let not_congruent = "<math><mi>q</mi><mo>≢</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mi>p</mi><mo>)</mo></math>";
  // NEEDS VERIFICATION
  test("nb", "ClearSpeak", not_congruent, "q er ikke kongruent med 1, modulo p")?;
  return Ok(());
}

/// dy/dx, d/dx y, and the same with "∂" are derivatives. The words are in "Phrases" in definitions.yaml.
/// With a "+" after the fraction, there is nothing to differentiate, so it is just a fraction.
#[test]
fn leibniz_derivatives() -> Result<()> {
    let first = "<math><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>";
    test("nb", "SimpleSpeak", first, "den deriverte av y, med hensyn på x")?;
    let second = "<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test("nb", "SimpleSpeak", second, "den andre deriverte av y, med hensyn på x")?;
    let fifth = "<math><mfrac><mrow><msup><mi>d</mi><mn>5</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>5</mn></msup></mrow></mfrac></math>";
    test("nb", "SimpleSpeak", fifth, "den femte deriverte av y, med hensyn på x")?;
    let nth = "<math><mfrac><msup><mi>d</mi><mi>n</mi></msup><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("nb", "SimpleSpeak", nth, "den deriverte av orden n, av y, med hensyn på x")?;
    let partial_first = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mi>y</mi></math>";
    test("nb", "SimpleSpeak", partial_first, "partiellderivert av y med hensyn på x")?;
    let partial_second = "<math><mfrac><mrow><msup><mo>∂</mo><mn>2</mn></msup><mi>y</mi></mrow><mrow><mo>∂</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>";
    test("nb", "SimpleSpeak", partial_second, "andreordens partiellderivert av y med hensyn på x")?;
    let partial_nth = "<math><mfrac><msup><mo>∂</mo><mi>n</mi></msup><mrow><mo>∂</mo><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("nb", "SimpleSpeak", partial_nth, "partiellderivert av y, av orden n med hensyn på x")?;
    let plus = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mo>+</mo><mi>y</mi></math>";
    test("nb", "SimpleSpeak", plus, "brøk, partiell derivert over, partiell derivert x, slutt brøk; pluss y")?;
    return Ok(());
}

/// The words for derivatives depend on the verbosity.
#[test]
fn leibniz_derivative_verbosity() -> Result<()> {
    let second = "<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], second, "d i andre, y, over d x i andre")?;
    let nth = "<math><mfrac><msup><mi>d</mi><mi>n</mi></msup><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], nth, "d opphøyd i n, y, over d x opphøyd i n")?;
    let partial_first = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mi>y</mi></math>";
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], partial_first, "dell y, over, dell x")?;
    let partial_second = "<math><mfrac><mrow><msup><mo>∂</mo><mn>2</mn></msup><mi>y</mi></mrow><mrow><mo>∂</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>";
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], partial_second, "dell i andre y, over, dell x i andre")?;
    return Ok(());
}
