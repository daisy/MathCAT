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
    test("en", "SimpleSpeak", expr, 
        "eigh grave, b tilde, c breve, b check, c grave; plus \
            r check plus; x dot, y dot, z double dot, u triple dot, v quadruple dot; plus x hat, plus vector t")?;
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
    test("en", "SimpleSpeak", expr, "the limit as x approaches 0, of, fraction, sine of x, over x, end fraction")?;
    test_prefs("en", "SimpleSpeak", vec![("Impairment", "LearningDisability")], expr,
            "the limit as x approaches 0, of; sine of x, over x")?;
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
    test("en", "SimpleSpeak", expr, "the limit as x approaches from below 0, of sine of x")?;
    return Ok(());

}


#[test]
fn binomial_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>C</mi><mi>m</mi><none/><mprescripts/><mi>n</mi><none/></mmultiscripts></math>";
    test("en", "SimpleSpeak", expr, "n choose m")?;
    return Ok(());

}

#[test]
fn binomial_mmultiscripts_other() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>C</mi><mi>m</mi><none/><mprescripts/><none/><mi>n</mi></mmultiscripts></math>";
    test("en", "SimpleSpeak", expr, "n choose m")?;
    return Ok(());

}

#[test]
fn binomial_subscript() -> Result<()> {  // C_{n,k}
    let expr = "<math><msub><mi>C</mi><mrow><mi>n</mi><mo>,</mo><mi>m</mi></mrow></msub></math>";
    test("en", "SimpleSpeak", expr, "n choose m")?;
    return Ok(());

}

#[test]
fn permutation_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>P</mi><mi>k</mi><none/><mprescripts/><mi>n</mi><none/></mmultiscripts></math>";
    test("en", "SimpleSpeak", expr, "k permutations of n")?;
    return Ok(());

}

#[test]
fn permutation_mmultiscripts_sup() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>P</mi><mi>k</mi><none/><mprescripts/><none/><mi>n</mi></mmultiscripts></math>";
    test("en", "SimpleSpeak", expr, "k permutations of n")?;
    return Ok(());

}

#[test]
fn permutation_msubsup() -> Result<()> {
    let expr = "<math><msubsup><mi>P</mi><mi>k</mi><mi>n</mi></msubsup></math>";
    test("en", "SimpleSpeak", expr, "k permutations of n")?;
    return Ok(());

}

#[test]
fn tensor_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts>
            <mi>R</mi> <mi>i</mi><none/> <none/><mi>j</mi> <mi>k</mi><none/> <mi>l</mi><none/> 
        </mmultiscripts></math>";
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
            "cap r with 4 postscripts, subscript i and superscript none subscript none and superscript j subscript k and superscript none subscript l and superscript none")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
            "cap r with 4 postscripts, sub i and super none sub none and super j sub k and super none sub l and super none")?;
            return Ok(());

}

#[test]
fn huge_num_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts>
            <mi>R</mi> <mi>i</mi><none/> <none/><mi>j</mi> <mi>k</mi><none/> <mi>l</mi><none/> <mi>m</mi><none/>
            <mprescripts/> <mi>I</mi><none/> <none/><mi>J</mi> <mi>K</mi><none/> <mi>L</mi><none/>
        </mmultiscripts></math>";
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
            "cap r with 4 prescripts, pre subscript cap i and pre superscript none, pre subscript none and pre superscript cap j, pre subscript cap k and pre superscript none, pre subscript cap l and pre superscript none and with 5 postscripts, subscript i and superscript none subscript none and superscript j subscript k and superscript none subscript l and superscript none subscript m and superscript none")?;
            return Ok(());

}

#[test]
fn prime() -> Result<()> {
    let expr = "<math> <msup><mi>x</mi><mo >&#x2032;</mo></msup> </math>";
    test("en", "SimpleSpeak", expr, "x prime")?;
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
    test("en", "ClearSpeak", expr, "d y by d x")?;
    test("en", "SimpleSpeak", expr, "d y by d x")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "the first derivative of y with respect to x")?;
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "the first derivative of y with respect to x")?;
    return Ok(());
}

#[test]
fn derivative_leibniz_second_order_no_intent() -> Result<()> {
    // d^2 y / dx^2 with y inside the fraction.
    let expr = "<math><mfrac><mrow><msup><mi>d</mi><mn>2</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>";
    test("en", "ClearSpeak", expr, "d squared y by d x squared")?;
    test("en", "SimpleSpeak", expr, "d squared y by d x squared")?;
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "the second derivative of y with respect to x")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "the second derivative of y with respect to x")?;
    return Ok(());
}

#[test]
fn derivative_leibniz_third_order_no_intent() -> Result<()> {
    // d^3 y / dx^3 with y inside the fraction.
    let expr = "<math><mfrac><mrow><msup><mi>d</mi><mn>3</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>3</mn></msup></mrow></mfrac></math>";
    test("en", "ClearSpeak", expr, "d cubed y by d x cubed")?;
    test("en", "SimpleSpeak", expr, "d cubed y by d x cubed")?;
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "the third derivative of y with respect to x")?;
    return Ok(());
}

#[test]
fn derivative_leibniz_nth_order_no_intent() -> Result<()> {
    // d^n y / dx^n with y inside the fraction and a symbolic order.
    let expr = "<math><mfrac><mrow><msup><mi>d</mi><mi>n</mi></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac></math>";
    test("en", "ClearSpeak", expr, "d to the n y by d x to the n")?;
    test("en", "SimpleSpeak", expr, "d to the n y by d x to the n")?;
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "the n-th derivative of y with respect to x")?;
    return Ok(());
}

#[test]
fn derivative_operator_first_order_no_intent() -> Result<()> {
    // d/dx followed by y: the fraction is the operator and y is outside it.
    let expr = "<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mi>y</mi></math>";
    test("en", "ClearSpeak", expr, "d y by d x")?;
    test("en", "SimpleSpeak", expr, "d y by d x")?;
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "the first derivative of y with respect to x")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "the first derivative of y with respect to x")?;
    return Ok(());
}

#[test]
fn derivative_operator_plus_is_not_operand_no_intent() -> Result<()> {
    // d/dx + y: the plus is an addition, not the invisible times of the operator form, so the
    // fraction is not read as a derivative operator and the plus is spoken (not "d y by d x").
    let expr = "<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mo>+</mo><mi>y</mi></math>";
    test("en", "SimpleSpeak", expr, "fraction, d over, d x, end fraction; plus y")?;
    return Ok(());
}

#[test]
fn derivative_operator_second_order_no_intent() -> Result<()> {
    // d^2/dx^2 followed by y.
    let expr = "<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test("en", "ClearSpeak", expr, "d squared y by d x squared")?;
    test("en", "SimpleSpeak", expr, "d squared y by d x squared")?;
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "the second derivative of y with respect to x")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "the second derivative of y with respect to x")?;
    return Ok(());
}

#[test]
fn derivative_operator_third_order_no_intent() -> Result<()> {
    // d^3/dx^3 followed by y.
    let expr = "<math><mfrac><msup><mi>d</mi><mn>3</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>3</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test("en", "ClearSpeak", expr, "d cubed y by d x cubed")?;
    test("en", "SimpleSpeak", expr, "d cubed y by d x cubed")?;
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "the third derivative of y with respect to x")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "the third derivative of y with respect to x")?;
    return Ok(());
}

#[test]
fn derivative_operator_nth_order_no_intent() -> Result<()> {
    // d^n/dx^n followed by y, with a symbolic order.
    let expr = "<math><mfrac><msup><mi>d</mi><mi>n</mi></msup><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("en", "ClearSpeak", expr, "d to the n y by d x to the n")?;
    test("en", "SimpleSpeak", expr, "d to the n y by d x to the n")?;
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "the n-th derivative of y with respect to x")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "the n-th derivative of y with respect to x")?;
    return Ok(());
}

#[test]
fn derivative_operator_function_no_intent() -> Result<()> {
    // d/dx and d^2/dx^2 followed by sin x: the operand outside the fraction is a function application,
    // which is spoken as one unit.
    let first = "<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow></math>";
    test("en", "ClearSpeak", first, "d sine x by d x")?;
    test("en", "SimpleSpeak", first, "d sine of x by d x")?;
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], first, "the first derivative of sine x with respect to x")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], first, "the first derivative of sine of x with respect to x")?;
    let second = "<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow></math>";
    test("en", "ClearSpeak", second, "d squared sine x by d x squared")?;
    test("en", "SimpleSpeak", second, "d squared sine of x by d x squared")?;
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], second, "the second derivative of sine x with respect to x")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], second, "the second derivative of sine of x with respect to x")?;
    return Ok(());
}

#[test]
fn derivative_leibniz_function_in_numerator_no_intent() -> Result<()> {
    // d sin x / d x and d^2 sin x / d x^2: the function application is inside the numerator after the d.
    let first = "<math><mfrac><mrow><mi>d</mi><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>";
    test("en", "ClearSpeak", first, "d sine x by d x")?;
    test("en", "SimpleSpeak", first, "d sine of x by d x")?;
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], first, "the first derivative of sine x with respect to x")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], first, "the first derivative of sine of x with respect to x")?;
    let second = "<math><mfrac><mrow><msup><mi>d</mi><mn>2</mn></msup><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>";
    test("en", "ClearSpeak", second, "d squared sine x by d x squared")?;
    test("en", "SimpleSpeak", second, "d squared sine of x by d x squared")?;
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], second, "the second derivative of sine x with respect to x")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], second, "the second derivative of sine of x with respect to x")?;
    return Ok(());
}

#[test]
fn derivative_prime_notation_no_intent() -> Result<()> {
    // f'(x) and f''(x) are spoken with prime words and are not recognized as derivatives.
    let first = "<math><msup><mi>f</mi><mo>&#x2032;</mo></msup><mo>(</mo><mi>x</mi><mo>)</mo></math>";
    test("en", "ClearSpeak", first, "f prime, of x")?;
    test("en", "SimpleSpeak", first, "f prime, of x")?;
    let second = "<math><msup><mi>f</mi><mo>&#x2033;</mo></msup><mo>(</mo><mi>x</mi><mo>)</mo></math>";
    test("en", "ClearSpeak", second, "f double prime, of x")?;
    test("en", "SimpleSpeak", second, "f double prime, of x")?;
    return Ok(());
}

#[test]
fn given() -> Result<()> {
    let expr = "<math><mi>P</mi><mo>(</mo><mi>A</mi><mo>|</mo><mi>B</mi><mo>)</mo></math>";
    test("en", "SimpleSpeak", expr, "cap p, open paren, cap eigh given cap b, close paren")?;
    test("en", "ClearSpeak", expr,  "cap p, open paren, cap eigh given cap b, close paren")?; // not good, but follows the spec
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
    test("en", "ClearSpeak", expr, "x sub k, to the i-th power")?;
    return Ok(());

}

#[test]
fn non_simple_msubsup() -> Result<()> {
  let expr = "<math><msubsup><mi>i</mi><mrow><mi>j</mi><mo>&#x2212;</mo><mn>2</mn></mrow><mi>k</mi></msubsup></math>";
  test("en", "SimpleSpeak", expr, "i sub j minus 2 end sub, to the k-th")?;
  test("en", "ClearSpeak", expr, "i sub j minus 2 end sub, to the k-th power")?;
  test_prefs("en", "SimpleSpeak", vec![("Impairment", "LearningDisability")], expr,
          "i sub j minus 2, to the k-th")?;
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
    test("en", "ClearSpeak", expr, "x sub k, to the i-th power")?;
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
    test("en", "ClearSpeak", expr, "cap i is equal to, negative b r, plus z to the cap i-th power")?;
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
    test("en", "ClearSpeak", expr, "cap c plus cap i plus cap x")?;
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
    test("en", "SimpleSpeak", expr, "cap p; open paren, cap eigh and cap b; close paren; is equal to; cap p, open paren, cap eigh intersection cap b; close paren; is equal to, cap p of cap eigh, cap p of cap b")?;
    return Ok(());

}

#[test]
fn ignore_mtext_period() -> Result<()> {
    let expr = "<math><mrow><mrow><mo>{</mo><mn>2</mn><mo>}</mo></mrow><mtext>.</mtext></mrow></math>";
    test("en", "SimpleSpeak", expr, "the set 2")?;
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
    test("en", "SimpleSpeak", expr, "phi of x is equal to; c times, e raised to the negative h squared, x squared power")?;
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
    test("en", "ClearSpeak", expr, "cap p, open paren, cap eigh given cap b, close paren; is equal to; the fraction with numerator; cap p, open paren, cap eigh intersection cap b; close paren; and denominator cap p of cap b")?;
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
  test("en", "SimpleSpeak",expr, "the closed open interval from 0 to 2 pi")?;
  return Ok(());

}

#[test]
fn caret_and_hat() -> Result<()> {
  let expr = "<math><mi>x</mi><mo>^</mo><mn>2</mn><mo>+</mo><mover><mi>y</mi><mo>^</mo></mover></math>";
  test("en", "SimpleSpeak",expr, "x caret 2 plus y hat")?;
  return Ok(());

}

#[test]
fn ac_current() -> Result<()> {
  // U+23E6 is spelled 'ac' before "current"; the value of spell is an XPath,
  // so it has to be the quoted string 'ac' -- the bare name ac matched no child and the whole expression failed
  let expr = "<math><mn>230</mn><mi mathvariant='normal'>V</mi><mo>&#x23e6;</mo></math>";
  test("en", "SimpleSpeak", expr, "230 volts, eigh c current")?;
  return Ok(());
}

#[test]
fn dots() -> Result<()> {
  let expr = "<math>
         <mover><mi>x</mi><mo>.</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>..</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>...</mo></mover>
    </math>";
  test("en", "SimpleSpeak",expr, "x dot, plus x .., plus x ...")?;
  return Ok(());
}

#[test]
fn mn_with_space() -> Result<()> {
  let expr = "<math><mn>1 234 567</mn></math>";
  test_prefs("en", "SimpleSpeak", vec![("DecimalSeparators", "."), ("BlockSeparators", " ,")], expr, "1234567")?;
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
  test_prefs("en", "SimpleSpeak", vec![("IgnoreBold", "false")],
             expr, "bold x is equal to, 2 sine of bold t, minus 1")?;
  test_prefs("en", "SimpleSpeak", vec![("IgnoreBold", "true")],
             expr, "x is equal to, 2 sine of t, minus 1")?;
             return Ok(());

}

#[test]
fn mn_with_block_and_decimal_separators() -> Result<()> {
  let expr = "<math><mn>1,234.56</mn></math>";                                       // may want to change this for another language
  test_prefs("en", "SimpleSpeak", vec![("DecimalSeparators", "."), ("BlockSeparators", " ,")], expr, "1234.56")?;
  return Ok(());

}

#[test]
fn divergence() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mo>&#xB7;</mo><mi mathvariant='normal'>F</mi></math>";                                       // may want to change this for another language
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "div cap f")?;
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "divergence of cap f")?;
  return Ok(());

}

#[test]
fn curl() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mo>&#xD7;</mo><mi mathvariant='normal'>F</mi></math>";          
  // may want to change this for another language
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "curl cap f")?;
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "curl of cap f")?;
  return Ok(());

}

#[test]
fn gradient() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mi mathvariant='normal'>F</mi></math>";          
  // may want to change this for another language
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "del cap f")?;
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "gradient of cap f")?;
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
  test("en", "LiteralSpeak", expr, "cap eigh right arrow, up tack cap b right arrow")?;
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
  test("en", "LiteralSpeak", expr, "vertical line; x cross, y dot z slash 2; plus eigh; double vertical line, b plus x exclamation point; vertical line")?;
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
  test("en", "LiteralSpeak", expr, "forced f, left paren x exclamation point, right paren")?;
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
  test("en", "LiteralSpeak", expr, "f, left paren x exclamation point, right paren")?;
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
  test("en", "SimpleSpeak", expr, "cap eigh right arrow, is perpendicular to, cap b right arrow")?;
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
  test("en", "SimpleSpeak", expr, "forced f, open paren x exclamation point, close paren")?;
  return Ok(());

}

#[test]
fn multiscripts_one_pair_skips_none() -> Result<()> {
  // with only one pair of scripts before or after the base, its empty script is not spoken: its place is clear (#1142)
  let pre_sub = "<math><mmultiscripts><mi>x</mi><mprescripts/><mn>2</mn><mrow/></mmultiscripts></math>";
  test("en", "SimpleSpeak", pre_sub, "x pre sub 2")?;
  let pre_super = "<math><mmultiscripts><mi>x</mi><mprescripts/><none/><mi>b</mi></mmultiscripts></math>";
  test("en", "SimpleSpeak", pre_super, "x pre super b")?;
  let both_sides = "<math><mmultiscripts><mi>x</mi><mi>a</mi><none/><mprescripts/><none/><mi>b</mi></mmultiscripts></math>";
  test("en", "SimpleSpeak", both_sides, "x pre super b, sub eigh")?;
  // with two pairs, "none" says which place each script is in
  let two_pairs = "<math><mmultiscripts><mi>x</mi><mi>a</mi><none/><none/><mi>c</mi></mmultiscripts></math>";
  test("en", "SimpleSpeak", two_pairs, "x with 2 postscripts, sub eigh and super none sub none and super c")?;
  return Ok(());
}

#[test]
fn congruence_paren_mod() -> Result<()> {
  // "(mod n)" qualifies the whole relation: no "times" before it and no parens are spoken; "≡" is "congruent to"
  let expr = "<math><mn>5</mn><mi>x</mi><mo>+</mo><mn>1</mn><mo>≡</mo><mn>13</mn><mo>(</mo><mi>mod</mi><mn>26</mn><mo>)</mo></math>";
  test("en", "ClearSpeak", expr, "5 x plus 1, is congruent to 13, modulo 26")?;
  test("en", "SimpleSpeak", expr, "5 x plus 1, is congruent to 13, modulo 26")?;
  test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "5 x plus 1, congruent to 13, mod 26")?;
  // MathJax's \pmod (with spacing), several factors before "(mod p)", and "≢"
  let pmod = "<math><mi>r</mi><mo>≡</mo><mi>s</mi><mspace width='0.444em'></mspace><mo stretchy='false'>(</mo><mi>mod</mi><mspace width='0.333em'></mspace><mi>n</mi><mo stretchy='false'>)</mo></math>";
  test("en", "ClearSpeak", pmod, "r is congruent to s, modulo n")?;
  let factors = "<math><mi>a</mi><mo>≡</mo><mn>2</mn><mi>x</mi><mo>(</mo><mi>mod</mi><mn>3</mn><mo>)</mo></math>";
  test("en", "ClearSpeak", factors, "eigh is congruent to 2 x, modulo 3")?;
  let not_congruent = "<math><mi>q</mi><mo>≢</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mi>p</mi><mo>)</mo></math>";
  test("en", "ClearSpeak", not_congruent, "q is not congruent to 1, modulo p")?;
  return Ok(());
}

#[test]
fn congruence_infix_mod() -> Result<()> {
  // "a ≡ b mod n" (\mod, \bmod) is the same congruence; with other relations or alone, "mod" is the operation
  let congruence = "<math><mi>x</mi><mo>≡</mo><mn>3</mn><mspace width='1em'/><mi>mod</mi><mspace width='0.333em'/><mn>7</mn></math>";
  test("en", "ClearSpeak", congruence, "x is congruent to 3, modulo 7")?;
  let operation = "<math><mn>10</mn><mo>mod</mo><mn>3</mn><mo>=</mo><mn>1</mn></math>";
  test("en", "ClearSpeak", operation, "10 mod 3, is equal to 1")?;
  let equals = "<math><mi>a</mi><mo>=</mo><mi>b</mi><mo>mod</mo><mi>n</mi></math>";
  test("en", "ClearSpeak", equals, "eigh is equal to b mod n")?;
  return Ok(());
}

/// The relation next to the modulus decides whether a chain of relations is a congruence when there are no parens.
/// "(mod n)" always qualifies the whole chain.
#[test]
fn congruence_in_chain_of_relations() -> Result<()> {
  let infix = "<math><mi>a</mi><mo>=</mo><mi>b</mi><mo>≡</mo><mi>c</mi><mi>mod</mi><mi>n</mi></math>";
  test("en", "ClearSpeak", infix, "eigh is equal to b is congruent to c, modulo n")?;
  let operation = "<math><mi>a</mi><mo>≡</mo><mi>b</mi><mo>=</mo><mi>c</mi><mi>mod</mi><mi>n</mi></math>";
  test("en", "ClearSpeak", operation, "eigh is identical to b is equal to c mod n")?;
  let paren = "<math><mi>a</mi><mo>≡</mo><mi>b</mi><mo>=</mo><mi>c</mi><mo>(</mo><mi>mod</mi><mi>n</mi><mo>)</mo></math>";
  test("en", "ClearSpeak", paren, "eigh is congruent to b is equal to c, modulo n")?;
  return Ok(());
}

/// Issue #1292: SAPI5 pauses were written as `<silence msec=='400ms'/>`, which is not valid XML, and SAPI5 wants a
/// whole number of milliseconds. Pitch changes ended with the SSML `</prosody>` instead of `</pitch>`.
#[test]
fn sapi5_tags() -> Result<()> {
    let expr = "<math><mfrac><mi>A</mi><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow></mfrac></math>";
    test_prefs("en", "SimpleSpeak", vec![("TTS", "SAPI5"), ("CapitalLetters_Pitch", "30")], expr,
        r#"fraction <silence msec='200'/> cap <pitch middle="9"><spell>a</spell></pitch> over <silence msec='200'/> <spell>x</spell> plus 1 <silence msec='200'/> end fraction <silence msec='400'/>"#)?;
    return Ok(());
}

/// "∃!" is read as "there exists a unique", whether it is written as two elements or one. The "!" isn't a factorial.
/// The first expression is what Temml generates; it marks the "!" as postfix.
#[test]
fn exists_unique() -> Result<()> {
    let expr = "<math><mi>∃</mi><mo form='postfix' stretchy='false'>!</mo><mi>n</mi><mo>∈</mo><mi>A</mi></math>";
    test("en", "SimpleSpeak", expr, "there exists a unique, n is an element of cap eigh")?;
    test("en", "ClearSpeak", expr, "there exists a unique, n is a member of cap eigh")?;
    test("en", "SimpleSpeak", "<math><mo>∃!</mo><mi>x</mi></math>", "there exists a unique x")?;
    test("en", "SimpleSpeak", "<math><mo>∃</mo><mi>n</mi><mo>!</mo></math>", "there exists n factorial")?;
    return Ok(());
}

/// Literal speech and character navigation speak each character of "∃!" even though they are merged into one operator.
#[test]
fn exists_unique_literal() -> Result<()> {
    let expr = "<math><mo>∃</mo><mo>!</mo><mi>x</mi></math>";
    test("en", "LiteralSpeak", expr, "there exists exclamation point x")?;
    let literal = "<math><mrow intent=':literal'><mo>∃</mo><mo>!</mo><mi>x</mi></mrow></math>";
    test("en", "SimpleSpeak", literal, "there exists exclamation point x")?;
    init_nav("en", expr)?;
    libmathcat::interface::set_preference("NavMode", "Character")?;
    assert_eq!(libmathcat::interface::do_navigate_command("ZoomIn")?, "zoom in; there exists exclamation point");
    return Ok(());
}

/// Groups of digits other than threes are read as one number when the language or the preference says they are used.
#[test]
fn digit_grouping() -> Result<()> {
    let indian = "<math><mn>12</mn><mo>,</mo><mn>34</mn><mo>,</mo><mn>567</mn></math>";
    test("en", "SimpleSpeak", indian, "12 comma, 34 comma, 567")?;
    test("en-in", "SimpleSpeak", indian, "1234567")?;
    test_prefs("en", "SimpleSpeak", vec![("DigitGrouping", "Indian")], indian, "1234567")?;
    test_prefs("en-in", "SimpleSpeak", vec![("DigitGrouping", "3")], indian, "12 comma, 34 comma, 567")?;
    let fours = "<math><mn>1</mn><mo>,</mo><mn>2345</mn></math>";
    test("en", "SimpleSpeak", fours, "1 comma, 2345")?;
    test_prefs("en", "SimpleSpeak", vec![("DigitGrouping", "4")], fours, "12345")?;
    return Ok(());
}

/// A number written with another locale's decimal mark keeps its value.
#[test]
fn decimal_mark_from_another_locale() -> Result<()> {
    test("en", "SimpleSpeak", "<math><mn>2,5</mn></math>", "2.5")?;
    test("en", "SimpleSpeak", "<math><mn>1.234,5</mn></math>", "1234.5")?;
    test("en", "SimpleSpeak", "<math><mn>1,234</mn></math>", "1234")?;
    test("en", "SimpleSpeak", "<math><mn>3٫14</mn></math>", "3.14")?;
    test("de", "SimpleSpeak", "<math><mn>2.5</mn></math>", "2,5")?;
    test("de", "SimpleSpeak", "<math><mn>1.234</mn></math>", "1234")?;
    return Ok(());
}

/// "∂" with no intent is a partial derivative in both the operator form (∂/∂x y) and the fraction form (∂y/∂x), for any order.
#[test]
fn partial_derivative_no_intent() -> Result<()> {
    let first = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mi>y</mi></math>";
    test("en", "SimpleSpeak", first, "partial first y partial x")?;
    test("en", "ClearSpeak", first, "partial first y partial x")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], first, "partial first y partial x")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], first, "the first partial derivative of y with respect to x once")?;

    let first_fraction = "<math><mfrac><mrow><mo>∂</mo><mi>y</mi></mrow><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac></math>";
    test("en", "SimpleSpeak", first_fraction, "partial first y partial x")?;
    test("en", "ClearSpeak", first_fraction, "partial first y partial x")?;

    let second = "<math><mfrac><msup><mo>∂</mo><mn>2</mn></msup><mrow><mo>∂</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test("en", "SimpleSpeak", second, "partial second y partial x squared")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], second, "the second partial derivative of y with respect to x twice")?;

    let fourth_fraction = "<math><mfrac><mrow><msup><mo>∂</mo><mn>4</mn></msup><mi>y</mi></mrow><mrow><mo>∂</mo><msup><mi>x</mi><mn>4</mn></msup></mrow></mfrac></math>";
    test("en", "SimpleSpeak", fourth_fraction, "partial fourth y partial x to the fourth")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], fourth_fraction, "the fourth partial derivative of y with respect to x four times")?;

    let nth = "<math><mfrac><msup><mo>∂</mo><mi>n</mi></msup><mrow><mo>∂</mo><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("en", "SimpleSpeak", nth, "partial n-th y partial x to the n")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], nth, "the n-th partial derivative of y with respect to x n times")?;
    return Ok(());
}

/// The variable can have a subscript: ∂y/∂x₁, ∂²y/∂x₁², ∂/∂x₁ y, dy/dx₁. The subscript is not the order (∂²y/∂x₂ is a fraction).
#[test]
fn derivative_variable_with_subscript() -> Result<()> {
    let first = "<math><mfrac><mrow><mo>∂</mo><mi>y</mi></mrow><mrow><mo>∂</mo><msub><mi>x</mi><mn>1</mn></msub></mrow></mfrac></math>";
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], first, "the first partial derivative of y with respect to x sub 1, once")?;
    let second = "<math><mfrac><mrow><msup><mo>∂</mo><mn>2</mn></msup><mi>y</mi></mrow><mrow><mo>∂</mo><msubsup><mi>x</mi><mn>1</mn><mn>2</mn></msubsup></mrow></mfrac></math>";
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], second, "the second partial derivative of y with respect to x sub 1, twice")?;
    let operator = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><msub><mi>x</mi><mn>1</mn></msub></mrow></mfrac><mi>y</mi></math>";
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], operator, "the first partial derivative of y with respect to x sub 1, once")?;
    let ordinary = "<math><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><msub><mi>x</mi><mn>1</mn></msub></mrow></mfrac></math>";
    test("en", "SimpleSpeak", ordinary, "d y by d x sub 1")?;
    let mismatch = "<math><mfrac><mrow><msup><mo>∂</mo><mn>2</mn></msup><mi>y</mi></mrow><mrow><mo>∂</mo><msub><mi>x</mi><mn>2</mn></msub></mrow></mfrac></math>";
    test("en", "SimpleSpeak", mismatch, "fraction, partial derivative squared y, over, partial derivative, x sub 2; end fraction")?;
    return Ok(());
}

/// These look like derivatives, but should be read as fractions: a "+" after the fraction, orders that don't match, and a mix of "d" and "∂".
#[test]
fn not_leibniz_derivatives() -> Result<()> {
    let plus = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mo>+</mo><mi>y</mi></math>";
    test("en", "SimpleSpeak", plus, "fraction, partial derivative over, partial derivative x, end fraction; plus y")?;
    let mismatch = "<math><mfrac><mrow><msup><mo>∂</mo><mn>2</mn></msup><mi>y</mi></mrow><mrow><mo>∂</mo><msup><mi>x</mi><mn>3</mn></msup></mrow></mfrac></math>";
    test("en", "SimpleSpeak", mismatch, "fraction, partial derivative squared y, over, partial derivative x cubed, end fraction")?;
    let mix = "<math><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac></math>";
    test("en", "SimpleSpeak", mix, "fraction, d y, over, partial derivative x, end fraction")?;
    return Ok(());
}

/// The "-th" of an n-th derivative is in a phrase in definitions.yaml, but the speech engine should still be told how to pronounce it.
#[test]
fn nth_derivative_pronunciation() -> Result<()> {
    let nth = "<math><mfrac><mrow><msup><mi>d</mi><mi>n</mi></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac></math>";
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose"), ("TTS", "SAPI5")], nth,
        "the <spell>n</spell> <pron sym='th'>-th</pron> derivative of <spell>y</spell> with respect to <spell>x</spell>")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose"), ("TTS", "SSML")], nth,
        "the <say-as interpret-as='characters'>n</say-as> <phoneme alphabet='ipa' ph='θ'>-th</phoneme> derivative of \
         <say-as interpret-as='characters'>y</say-as> with respect to <say-as interpret-as='characters'>x</say-as>")?;
    return Ok(());
}

/// "ⅆ" is read the same as "d" is.
#[test]
fn derivative_double_struck_d() -> Result<()> {
    let fraction = "<math><mfrac><mrow><mi>ⅆ</mi><mi>y</mi></mrow><mrow><mi>ⅆ</mi><mi>x</mi></mrow></mfrac></math>";
    test("en", "SimpleSpeak", fraction, "d y by d x")?;
    let operator = "<math><mfrac><mi>ⅆ</mi><mrow><mi>ⅆ</mi><mi>x</mi></mrow></mfrac><mi>y</mi></math>";
    test("en", "SimpleSpeak", operator, "d y by d x")?;
    return Ok(());
}

/// "∂" with the variable as a subscript (∂ₓ f, ∂ₓ² f) is a partial derivative and has the same words as ∂f/∂x.
#[test]
fn partial_derivative_subscript() -> Result<()> {
    let first = "<math><msub><mo>∂</mo><mi>x</mi></msub><mi>f</mi></math>";
    test("en", "SimpleSpeak", first, "partial first f partial x")?;
    test("en", "ClearSpeak", first, "partial first f partial x")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], first, "the first partial derivative of f with respect to x once")?;
    test("en", "SimpleSpeak", "<math><msub><mi>𝜕</mi><mi>𝑥</mi></msub><mi>f</mi></math>", "partial first f partial x")?;

    let second = "<math><msubsup><mo>∂</mo><mi>x</mi><mn>2</mn></msubsup><mi>f</mi></math>";
    test("en", "SimpleSpeak", second, "partial second f partial x squared")?;
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Verbose")], second, "the second partial derivative of f with respect to x twice")?;
    return Ok(());
}

/// These have "∂" with a subscript, but aren't a derivative of one variable: nothing to differentiate, an inverse,
/// more than one variable (a mixed partial), and literal.
#[test]
fn not_partial_derivative_subscript() -> Result<()> {
    test("en", "SimpleSpeak", "<math><msub><mo>∂</mo><mi>x</mi></msub><mo>+</mo><mi>f</mi></math>", "partial derivative sub x; positive f")?;
    test("en", "SimpleSpeak", "<math><msup><msub><mo>∂</mo><mi>x</mi></msub><mrow><mo>-</mo><mn>1</mn></mrow></msup><mi>f</mi></math>", "partial derivative sub x, to the negative 1 f")?;
    test("en", "SimpleSpeak", "<math><msub><mo>∂</mo><mrow><mi>x</mi><mi>x</mi></mrow></msub><mi>f</mi></math>", "partial derivative sub x x, f")?;
    test("en", "SimpleSpeak", "<math><mrow intent=':literal'><msub><mo>∂</mo><mi>x</mi></msub><mi>f</mi></mrow></math>", "partial derivative sub x f")?;
    return Ok(());
}
