/// Tests for:
/// *  functions including trig functions, logs, and functions to powers
/// *  implied times/functional call and explicit times/function call
/// *  parens
/// These are all intertwined, so they are in one file
use crate::common::*;
use anyhow::Result;

#[test]
fn repeating_decimal_parentheses() -> Result<()> {
    // Recognize a decimal and parenthesized digits before language-specific speech rules run.
    let mathml = "<math><mrow><mn>0,58</mn><mo>(</mo><mn>003</mn><mo>)</mo></mrow></math>";
    let intent = "<math data-from-mathml='math'>
      <repeating-decimal data-from-mathml='mrow'>
        <mn data-from-mathml='mn'>0,58</mn>
        <mn data-from-mathml='mn'>003</mn>
      </repeating-decimal>
    </math>";
    test_intent(mathml, intent, vec![("Language", "ru"), ("DecimalSeparators", ","), ("BlockSeparators", " ")])?;
    return Ok(());
}

#[test]
fn repeating_decimal_parentheses_not_english() -> Result<()> {
    // English doesn't write the repeating part in parentheses: "2.5(3)" is 2.5 times 3.
    let mathml = "<math><mrow><mn>2.5</mn><mo>(</mo><mn>3</mn><mo>)</mo></mrow></math>";
    let intent = "<math data-from-mathml='math'>
      <mrow data-from-mathml='mrow'>
        <mn data-from-mathml='mn'>2.5</mn>
        <mo data-from-mathml='mo' data-changed='added'>&#x2062;</mo>
        <mrow data-from-mathml='mrow' data-changed='added'>
          <mo data-from-mathml='mo'>(</mo>
          <mn data-from-mathml='mn'>3</mn>
          <mo data-from-mathml='mo'>)</mo>
        </mrow>
      </mrow>
    </math>";
    test_intent(mathml, intent, vec![])?;
    return Ok(());
}

#[test]
fn repeating_decimal_parentheses_explicit_times() -> Result<()> {
    // An explicit multiplication sign keeps its meaning, even where parentheses mark the repeating part.
    let mathml = "<math><mrow><mn>0,5</mn><mo>×</mo><mo>(</mo><mn>3</mn><mo>)</mo></mrow></math>";
    let intent = "<math data-from-mathml='math'>
      <mrow data-from-mathml='mrow'>
        <mn data-from-mathml='mn'>0,5</mn>
        <mo data-from-mathml='mo'>×</mo>
        <mrow data-from-mathml='mrow' data-changed='added'>
          <mo data-from-mathml='mo'>(</mo>
          <mn data-from-mathml='mn'>3</mn>
          <mo data-from-mathml='mo'>)</mo>
        </mrow>
      </mrow>
    </math>";
    test_intent(mathml, intent, vec![("Language", "ru"), ("DecimalSeparators", ","), ("BlockSeparators", " ")])?;
    return Ok(());
}

#[test]
fn repeating_decimal_parentheses_not_digits() -> Result<()> {
    // Only digits can be the repeating part: "0,5(x)" is 0,5 times x.
    let mathml = "<math><mrow><mn>0,5</mn><mo>(</mo><mi>x</mi><mo>)</mo></mrow></math>";
    let intent = "<math data-from-mathml='math'>
      <mrow data-from-mathml='mrow'>
        <mn data-from-mathml='mn'>0,5</mn>
        <mo data-from-mathml='mo' data-changed='added'>&#x2062;</mo>
        <mrow data-from-mathml='mrow' data-changed='added'>
          <mo data-from-mathml='mo'>(</mo>
          <mi data-from-mathml='mi'>x</mi>
          <mo data-from-mathml='mo'>)</mo>
        </mrow>
      </mrow>
    </math>";
    test_intent(mathml, intent, vec![("Language", "ru"), ("DecimalSeparators", ","), ("BlockSeparators", " ")])?;
    return Ok(());
}

#[test]
fn repeating_decimal_parentheses_author_intent() -> Result<()> {
    // An intent written by the author is kept.
    let mathml = "<math><mrow intent='times($a,$b)'><mn arg='a'>0,5</mn><mo>⁢</mo><mrow arg='b'><mo>(</mo><mn>3</mn><mo>)</mo></mrow></mrow></math>";
    let intent = "<math data-from-mathml='math'>
      <times data-from-mathml='mrow' data-intent-property=':infix:'>
        <mn data-from-mathml='mn' arg='a'>0,5</mn>
        <mrow data-from-mathml='mrow' arg='b'>
          <mo data-from-mathml='mo'>(</mo>
          <mn data-from-mathml='mn'>3</mn>
          <mo data-from-mathml='mo'>)</mo>
        </mrow>
      </times>
    </math>";
    test_intent(mathml, intent, vec![("Language", "ru"), ("DecimalSeparators", ","), ("BlockSeparators", " ")])?;
    return Ok(());
}

#[test]
fn binomial() -> Result<()> {
  let mathml = "<math><mrow>
        <mo>(</mo>
        <mfrac linethickness='0'> <mn arg='n'>7</mn> <mn arg='m'>3</mn> </mfrac>
        <mo>)</mo>
    </mrow></math>";
  let intent = "<math data-from-mathml='math'>
        <binomial data-from-mathml='mrow' data-intent-property=':infix:'>
          <mn data-from-mathml='mn' arg='n'>7</mn>
          <mn data-from-mathml='mn' arg='m'>3</mn>
        </binomial>
    </math>";
  test_intent(mathml, intent, vec![])?;
  return Ok(());

}

#[test]
fn closed_interval() -> Result<()> {
    let expr = r#"<math>
      <mo stretchy="false">[</mo>
      <mi>a</mi>
      <mo>,</mo>
      <mi>b</mi>
      <mo stretchy="false">]</mo>
    </math>"#;
    let target = "<math data-from-mathml='math'>
      <closed-interval data-from-mathml='mrow' data-changed='added'>
        <mi data-from-mathml='mi'>a</mi>
        <mi data-from-mathml='mi'>b</mi>
      </closed-interval>
    </math>";
    test_intent(expr, target, vec![])?;
    return Ok(());

}

#[test]
fn nested_interval_bug_329() -> Result<()> {
    let expr = r#"<math>
      <mo stretchy="false">[</mo>
      <mi>A</mi>
      <mo>,</mo>
      <mo stretchy="false">[</mo>
      <mi>B</mi>
      <mo>,</mo>
      <mi>C</mi>
      <mo stretchy="false">]</mo>
      <mo stretchy="false">]</mo>
    </math>"#;
    let target = "<math data-from-mathml='math'>
    <mrow data-from-mathml='mrow' data-changed='added'>
      <mo data-from-mathml='mo' stretchy='false'>[</mo>
      <mrow data-from-mathml='mrow' data-changed='added'>
        <mi data-from-mathml='mi'>A</mi>
        <mo data-from-mathml='mo'>,</mo>
        <mrow data-from-mathml='mrow' data-changed='added'>
          <mo data-from-mathml='mo' stretchy='false'>[</mo>
          <mrow data-from-mathml='mrow' data-changed='added'>
            <mi data-from-mathml='mi'>B</mi>
            <mo data-from-mathml='mo'>,</mo>
            <mi data-from-mathml='mi'>C</mi>
          </mrow>
          <mo data-from-mathml='mo' stretchy='false'>]</mo>
        </mrow>
      </mrow>
      <mo data-from-mathml='mo' stretchy='false'>]</mo>
    </mrow>
   </math>";
    test_intent(expr, target, vec![])?;
    return Ok(());

}

#[test]
fn evaluated_at() -> Result<()> {
    let expr = r#"<math>
          <msubsup>
              <mrow>
                  <mo>[</mo>
                  <msup><mi>x</mi><mn>2</mn></msup>
                  <mo>+</mo>
                  <mi>x</mi>
                  <mo>]</mo>
              </mrow>
              <mn>0</mn>
              <mn>1</mn>
          </msubsup>
        </math>"#;
    let target = "<math data-from-mathml='math'>
        <evaluate data-from-mathml='msubsup'>
          <mrow data-from-mathml='mrow' data-changed='added'>
            <power data-from-mathml='msup'>
              <mi data-from-mathml='mi'>x</mi>
              <mn data-from-mathml='mn'>2</mn>
            </power>
            <mo data-from-mathml='mo'>+</mo>
            <mi data-from-mathml='mi'>x</mi>
          </mrow>
          <mn data-from-mathml='mn'>0</mn>
          <mn data-from-mathml='mn'>1</mn>
      </evaluate>
    </math>";
    test_intent(expr, target, vec![])?;
    return Ok(());

}

#[test]
fn function_mapping() -> Result<()> {
    // "f⁻¹: B → A": ":" followed by "A → B" is a function with its domain and codomain; f⁻¹ is the inverse function
    let expr = "<math><msup><mi>f</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup><mo>:</mo><mi>B</mi><mo>→</mo><mi>A</mi></math>";
    let target = "<math data-from-mathml='math'>
        <mapping data-from-mathml='mrow' data-changed='added'>
          <inverse-function data-from-mathml='msup'>
            <mi data-from-mathml='mi'>f</mi>
          </inverse-function>
          <mi data-from-mathml='mi'>B</mi>
          <mi data-from-mathml='mi'>A</mi>
        </mapping>
      </math>";
    test_intent(expr, target, vec![])?;
    return Ok(());
}

#[test]
fn colon_without_arrow_is_not_mapping() -> Result<()> {
    // ":" has many meanings; without "A → B" after it, it is not a mapping
    let expr = "<math><mi>f</mi><mo>:</mo><mi>A</mi></math>";
    let target = "<math data-from-mathml='math'>
        <mrow data-from-mathml='mrow' data-changed='added'>
          <mi data-from-mathml='mi'>f</mi>
          <mo data-from-mathml='mo'>:</mo>
          <mi data-from-mathml='mi'>A</mi>
        </mrow>
      </math>";
    test_intent(expr, target, vec![])?;
    return Ok(());
}
