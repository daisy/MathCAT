/// Tests for rules shared between various speech styles:
/// *  modified var
use crate::common::*;
use anyhow::Result;

// AI generated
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
    test("hu", "SimpleSpeak", expr, 
        "a súlyozott, b tilde, c rövid, b ellenőrzés, c súlyozott; plusz, r hacsek karakter mint repülő ékezet, plusz; x pont, y pont, z dupla pont, u hármas pont, v négyes pont; plusz x kalap, plusz vektor kezdete t")?;
            return Ok(());

}

// AI generated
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
    test("hu", "SimpleSpeak", expr, "határérték x megközelítések 0; tört, szinusz x, per x, tört vége")?;
    test_prefs("hu", "SimpleSpeak", vec![("Impairment", "LearningDisability")], expr,
            "határérték x megközelítések 0; szinusz x, per x")?;
            return Ok(());

}

// AI generated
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
    test("hu", "SimpleSpeak", expr, "határérték x alulról közelít 0; szinusz x")?;
    return Ok(());

}


// AI generated
#[test]
fn binomial_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>C</mi><mi>m</mi><none/><mprescripts/><mi>n</mi><none/></mmultiscripts></math>";
    test("hu", "SimpleSpeak", expr, "n alatt a m")?;
    return Ok(());

}

// AI generated
#[test]
fn binomial_mmultiscripts_other() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>C</mi><mi>m</mi><none/><mprescripts/><none/><mi>n</mi></mmultiscripts></math>";
    test("hu", "SimpleSpeak", expr, "n alatt a m")?;
    return Ok(());

}

// AI generated
#[test]
fn binomial_subscript() -> Result<()> {  // C_{n,k}
    let expr = "<math><msub><mi>C</mi><mrow><mi>n</mi><mo>,</mo><mi>m</mi></mrow></msub></math>";
    test("hu", "SimpleSpeak", expr, "n alatt a m")?;
    return Ok(());

}

// AI generated
#[test]
fn permutation_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>P</mi><mi>k</mi><none/><mprescripts/><mi>n</mi><none/></mmultiscripts></math>";
    test("hu", "SimpleSpeak", expr, "k permutációja n")?;
    return Ok(());

}

// AI generated
#[test]
fn permutation_mmultiscripts_sup() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>P</mi><mi>k</mi><none/><mprescripts/><none/><mi>n</mi></mmultiscripts></math>";
    test("hu", "SimpleSpeak", expr, "k permutációja n")?;
    return Ok(());

}

// AI generated
#[test]
fn permutation_msubsup() -> Result<()> {
    let expr = "<math><msubsup><mi>P</mi><mi>k</mi><mi>n</mi></msubsup></math>";
    test("hu", "SimpleSpeak", expr, "k permutációja n")?;
    return Ok(());

}

// AI generated
#[test]
fn tensor_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts>
            <mi>R</mi> <mi>i</mi><none/> <none/><mi>j</mi> <mi>k</mi><none/> <mi>l</mi><none/> 
        </mmultiscripts></math>";
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
            "nagy r jobb oldali indexek 4, alsó index i és felső index semmi alsó index semmi és felső index j alsó index k és felső index semmi alsó index l és felső index semmi")?;
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
            "nagy r jobb oldali indexek 4, alsó i és felső semmi alsó semmi és felső j alsó k és felső semmi alsó l és felső semmi")?;
            return Ok(());

}

// AI generated
#[test]
fn huge_num_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts>
            <mi>R</mi> <mi>i</mi><none/> <none/><mi>j</mi> <mi>k</mi><none/> <mi>l</mi><none/> <mi>m</mi><none/>
            <mprescripts/> <mi>I</mi><none/> <none/><mi>J</mi> <mi>K</mi><none/> <mi>L</mi><none/>
        </mmultiscripts></math>";
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
            "nagy r bal oldali indexek 4, bal alsó index nagy i és bal felső index semmi, bal alsó index semmi és bal felső index nagy j, bal alsó index nagy k és bal felső index semmi, bal alsó index nagy l és bal felső index semmi és jobb oldali indexek 5, alsó index i és felső index semmi alsó index semmi és felső index j alsó index k és felső index semmi alsó index l és felső index semmi alsó index m és felső index semmi")?;
            return Ok(());

}

// AI generated
#[test]
fn prime() -> Result<()> {
    let expr = "<math> <msup><mi>x</mi><mo >&#x2032;</mo></msup> </math>";
    test("hu", "SimpleSpeak", expr, "x prím")?;
    return Ok(());

}

// AI generated
#[test]
fn given() -> Result<()> {
    let expr = "<math><mi>P</mi><mo>(</mo><mi>A</mi><mo>|</mo><mi>B</mi><mo>)</mo></math>";
    test("hu", "SimpleSpeak", expr, "nagy p; nyitott zárójel, nagy a adott nagy b, zárt zárójel")?;
    test("hu", "ClearSpeak", expr,  "nagy p; nyitott zárójel, nagy a adott nagy b, zárt zárójel")?; // not good, but follows the spec
    return Ok(());

}

// AI generated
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
    test("hu", "ClearSpeak", expr, "x alsó index k, a(z) i-edik hatványon")?;
    return Ok(());

}

// AI generated
#[test]
fn non_simple_msubsup() -> Result<()> {
  let expr = "<math><msubsup><mi>i</mi><mrow><mi>j</mi><mo>&#x2212;</mo><mn>2</mn></mrow><mi>k</mi></msubsup></math>";
  test("hu", "SimpleSpeak", expr, "i alsó index j mínusz 2 alsó index vége, a(z) k-edik hatványon")?;
  test("hu", "ClearSpeak", expr, "i alsó index j mínusz 2 alsó index vége, a(z) k-edik hatványon")?;
  test_prefs("hu", "SimpleSpeak", vec![("Impairment", "LearningDisability")], expr,
          "i alsó index j mínusz 2, a(z) k-edik hatványon")?;
          return Ok(());

}

// AI generated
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
    test("hu", "ClearSpeak", expr, "x alsó index k, a(z) i-edik hatványon")?;
    return Ok(());

}

// AI generated
#[test]
fn ignore_period() -> Result<()> {
    // from https://hu.wikipedia.org/wiki/Probability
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
              <mtext>&nbsp;és&nbsp;</mtext>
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
    test("hu", "SimpleSpeak", expr, "nagy p; nyitott zárójel, nagy a és nagy b; zárt zárójel; egyenlő; nagy p; nyitott zárójel, nagy a metszet nagy b, zárt zárójel; egyenlő, nagy p nagy a, nagy p nagy b")?;
    return Ok(());

}

// AI generated
#[test]
fn ignore_mtext_period() -> Result<()> {
    let expr = "<math><mrow><mrow><mo>{</mo><mn>2</mn><mo>}</mo></mrow><mtext>.</mtext></mrow></math>";
    test("hu", "SimpleSpeak", expr, "a(z) 2 halmaz")?;
    return Ok(());

}

// AI generated
#[test]
fn ignore_comma() -> Result<()> {
    // from https://hu.wikipedia.org/wiki/Probability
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
    test("hu", "SimpleSpeak", expr, "phi x egyenlő; c szorozva; e emelve a következő kitevőre:, negatív h a négyzeten, x a négyzeten, kitevő vége")?;
    return Ok(());

}

// AI generated
#[test]
fn ignore_period_and_space() -> Result<()> {
    // from https://hu.wikipedia.org/wiki/Probability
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
    test("hu", "ClearSpeak", expr, "nagy p; nyitott zárójel, nagy a adott nagy b, zárt zárójel; egyenlő; a tört, melynek számlálója; nagy p; nyitott zárójel, nagy a metszet nagy b, zárt zárójel; nevezője pedig nagy p nagy b")?;
    return Ok(());

}


// AI generated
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
  test("hu", "SimpleSpeak",expr, "0 től 2 pí ig terjedő intervallum, tartalmazza a(z) 0 elemet de nem tartalmazza a(z) 2 pí elemet")?;
  return Ok(());

}

// AI generated
#[test]
fn caret_and_hat() -> Result<()> {
  let expr = "<math><mi>x</mi><mo>^</mo><mn>2</mn><mo>+</mo><mover><mi>y</mi><mo>^</mo></mover></math>";
  test("hu", "SimpleSpeak",expr, "x fölfelényíl 2, plusz y kalap")?;
  return Ok(());

}

// AI generated
#[test]
fn mn_with_space() -> Result<()> {
  let expr = "<math><mn>1 234 567</mn></math>";
  test_prefs("hu", "SimpleSpeak", vec![("DecimalSeparators", "."), ("BlockSeparators", " ,")], expr, "1234567")?;
  return Ok(());

}

// AI generated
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
  test_prefs("hu", "SimpleSpeak", vec![("IgnoreBold", "false")],
             expr, "félkövér x egyenlő, 2 szinusz félkövér t; mínusz 1")?;
  test_prefs("hu", "SimpleSpeak", vec![("IgnoreBold", "true")],
             expr, "x egyenlő, 2 szinusz t, mínusz 1")?;
             return Ok(());

}

// AI generated
#[test]
fn mn_with_block_and_decimal_separators() -> Result<()> {
  let expr = "<math><mn>1,234.56</mn></math>";                                       // may want to change this for another language
  test_prefs("hu", "SimpleSpeak", vec![("DecimalSeparators", "."), ("BlockSeparators", " ,")], expr, "1234.56")?;
  return Ok(());

}

// AI generated
#[test]
fn divergence() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mo>&#xB7;</mo><mi mathvariant='normal'>F</mi></math>";                                       // may want to change this for another language
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "divergencia nagy f")?;
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "divergencia nagy f")?;
  return Ok(());

}

// AI generated
#[test]
fn curl() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mo>&#xD7;</mo><mi mathvariant='normal'>F</mi></math>";          
  // may want to change this for another language
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "rotáció nagy f")?;
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "rotáció nagy f")?;
  return Ok(());

}

// AI generated
#[test]
fn gradient() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mi mathvariant='normal'>F</mi></math>";          
  // may want to change this for another language
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "gradiens nagy f")?;
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "gradiens nagy f")?;
  return Ok(());

}

// AI generated
#[test]
fn literal_speak_perpendicular() -> Result<()> {
  let expr = r#"<math data-latex='\vec{A} \perp \vec{B}' display='block'>
  <mrow data-changed='added'>
    <mover data-latex='\vec{A}'>
      <mi data-latex='A'>A</mi>
      <mo stretchy='false'>→</mo>
    </mover>
    <mo intent='merőleges'>⊥</mo>
    <mover data-latex='\vec{B}'>
      <mi data-latex='B'>B</mi>
      <mo stretchy='false'>→</mo>
    </mover>
  </mrow>
 </math>"#; 
  test("hu", "LiteralSpeak", expr, "nagy a jobbra nyíl, felfelé mutató merőleges, nagy b jobbra nyíl")?;
  return Ok(());

}

// AI generated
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
  test("hu", "LiteralSpeak", expr, "függőleges vonal; x kereszt, y szorozva z per 2; plusz a; dupla függőleges vonal, b plusz x felkiáltójel; függőleges vonal")?;
  return Ok(());

}

// AI generated
#[test]
fn literal_speak_with_name() -> Result<()> {
  let expr = r#"<math intent='kényszerített($x)'>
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
  test("hu", "LiteralSpeak", expr, "kényszerített f, bal zárójel, x felkiáltójel, jobb zárójel")?;
  return Ok(());

}

// AI generated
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
  test("hu", "LiteralSpeak", expr, "f, bal zárójel, x felkiáltójel, jobb zárójel")?;
  return Ok(());

}

// AI generated
#[test]
fn literal_intent_property() -> Result<()> {
  let expr = r#"<math data-latex='\vec{A} \perp \vec{B}' display='block'>
  <mrow intent=":literal">
    <mover data-latex='\vec{A}'>
      <mi data-latex='A'>A</mi>
      <mo stretchy='false'>→</mo>
    </mover>
    <mo intent='merőleges'>⊥</mo>
    <mover data-latex='\vec{B}'>
      <mi data-latex='B'>B</mi>
      <mo stretchy='false'>→</mo>
    </mover>
  </mrow>
 </math>"#; 
  test("hu", "SimpleSpeak", expr, "nagy a jobbra nyíl, a(z) merőleges, nagy b jobbra nyíl")?;
  return Ok(());

}

// AI generated
#[test]
fn literal_intent_property_with_name() -> Result<()> {
  let expr = r#"<math intent='kényszerített:literal($x)'>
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
  test("hu", "SimpleSpeak", expr, "kényszerített f, nyitott zárójel, x felkiáltójel, zárt zárójel")?;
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
    test("hu", "ClearSpeak", expr, "nagy i egyenlő, negatív b r, plusz z a(z) nagy i-edik hatványon")?;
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
    test("hu", "ClearSpeak", expr, "nagy c plusz nagy i plusz nagy x")?;
    Ok(())
}

#[test]
fn ac_current() -> Result<()> {
  // U+23E6 az 'ac' betűzése után a "jelenlegi" szó következik; a spell értéke XPath, ezért idézőjeles szöveg kell: 'ac'
  let expr = "<math><mn>230</mn><mi mathvariant='normal'>V</mi><mo>&#x23e6;</mo></math>";
  test("hu", "SimpleSpeak", expr, "230 volt, a c jelenlegi")?;
  return Ok(());
}

#[test]
fn dots() -> Result<()> {
  let expr = "<math>
         <mover><mi>x</mi><mo>.</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>..</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>...</mo></mover>
    </math>";
  test("hu", "SimpleSpeak",expr, "x pont, plusz x .., plusz x ...")?;
  return Ok(());
}

#[test]
fn derivative_leibniz_first_order_no_intent() -> Result<()> {
    // dy/dx, az y a törten belül.
    let expr = "<math><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>";
    test("hu", "ClearSpeak", expr, "d y per d x")?;
    test("hu", "SimpleSpeak", expr, "d y per d x")?;
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "y x szerinti első deriváltja")?;
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "y x szerinti első deriváltja")?;
    return Ok(());
}

#[test]
fn derivative_leibniz_second_order_no_intent() -> Result<()> {
    // d²y/dx², az y a törten belül.
    let expr = "<math><mfrac><mrow><msup><mi>d</mi><mn>2</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>";
    test("hu", "ClearSpeak", expr, "d négyzet y per d x négyzet")?;
    test("hu", "SimpleSpeak", expr, "d négyzet y per d x négyzet")?;
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "y x szerinti második deriváltja")?;
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "y x szerinti második deriváltja")?;
    return Ok(());
}

#[test]
fn derivative_leibniz_third_order_no_intent() -> Result<()> {
    // d³y/dx³, az y a törten belül.
    let expr = "<math><mfrac><mrow><msup><mi>d</mi><mn>3</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>3</mn></msup></mrow></mfrac></math>";
    test("hu", "ClearSpeak", expr, "d köb y per d x köb")?;
    test("hu", "SimpleSpeak", expr, "d köb y per d x köb")?;
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "y x szerinti harmadik deriváltja")?;
    return Ok(());
}

#[test]
fn derivative_leibniz_nth_order_no_intent() -> Result<()> {
    // dⁿy/dxⁿ, az y a törten belül, szimbolikus renddel.
    let expr = "<math><mfrac><mrow><msup><mi>d</mi><mi>n</mi></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac></math>";
    test("hu", "ClearSpeak", expr, "d n-edik hatvány y per d x n-edik hatvány")?;
    test("hu", "SimpleSpeak", expr, "d n-edik hatvány y per d x n-edik hatvány")?;
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "y x szerinti n-edik deriváltja")?;
    return Ok(());
}

#[test]
fn derivative_operator_first_order_no_intent() -> Result<()> {
    // d/dx, utána y: a tört az operátor, az y rajta kívül áll.
    let expr = "<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mi>y</mi></math>";
    test("hu", "ClearSpeak", expr, "d y per d x")?;
    test("hu", "SimpleSpeak", expr, "d y per d x")?;
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "y x szerinti első deriváltja")?;
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "y x szerinti első deriváltja")?;
    return Ok(());
}

#[test]
fn derivative_operator_plus_is_not_operand_no_intent() -> Result<()> {
    // d/dx + y: the plus is an addition, not the invisible times of the operator form, so the
    // fraction is not read as a derivative operator and the plus is spoken (not "d y per d x").
    let expr = "<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mo>+</mo><mi>y</mi></math>";
    test("hu", "SimpleSpeak", expr, "tört, d per, d x, tört vége; plusz y")?;
    return Ok(());
}

#[test]
fn derivative_operator_second_order_no_intent() -> Result<()> {
    // d²/dx², utána y.
    let expr = "<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test("hu", "ClearSpeak", expr, "d négyzet y per d x négyzet")?;
    test("hu", "SimpleSpeak", expr, "d négyzet y per d x négyzet")?;
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "y x szerinti második deriváltja")?;
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "y x szerinti második deriváltja")?;
    return Ok(());
}

#[test]
fn derivative_operator_third_order_no_intent() -> Result<()> {
    // d³/dx³, utána y.
    let expr = "<math><mfrac><msup><mi>d</mi><mn>3</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>3</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test("hu", "ClearSpeak", expr, "d köb y per d x köb")?;
    test("hu", "SimpleSpeak", expr, "d köb y per d x köb")?;
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "y x szerinti harmadik deriváltja")?;
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "y x szerinti harmadik deriváltja")?;
    return Ok(());
}

#[test]
fn derivative_operator_nth_order_no_intent() -> Result<()> {
    // dⁿ/dxⁿ, utána y, szimbolikus renddel.
    let expr = "<math><mfrac><msup><mi>d</mi><mi>n</mi></msup><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("hu", "ClearSpeak", expr, "d n-edik hatvány y per d x n-edik hatvány")?;
    test("hu", "SimpleSpeak", expr, "d n-edik hatvány y per d x n-edik hatvány")?;
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "y x szerinti n-edik deriváltja")?;
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "y x szerinti n-edik deriváltja")?;
    return Ok(());
}

#[test]
fn derivative_operator_function_no_intent() -> Result<()> {
    // d/dx és d²/dx² utána sin x: a törten kívüli operandus függvényalkalmazás, egy egységként mondjuk ki.
    let first = "<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow></math>";
    test("hu", "ClearSpeak", first, "d szinusz x per d x")?;
    test("hu", "SimpleSpeak", first, "d szinusz x per d x")?;
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], first, "szinusz x x szerinti első deriváltja")?;
    let second = "<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow></math>";
    test("hu", "ClearSpeak", second, "d négyzet szinusz x per d x négyzet")?;
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], second, "szinusz x x szerinti második deriváltja")?;
    return Ok(());
}

#[test]
fn derivative_leibniz_function_in_numerator_no_intent() -> Result<()> {
    // d sin x / d x és d² sin x / d x²: a függvényalkalmazás a számlálóban áll, a d után.
    let first = "<math><mfrac><mrow><mi>d</mi><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>";
    test("hu", "ClearSpeak", first, "d szinusz x per d x")?;
    test("hu", "SimpleSpeak", first, "d szinusz x per d x")?;
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], first, "szinusz x x szerinti első deriváltja")?;
    let second = "<math><mfrac><mrow><msup><mi>d</mi><mn>2</mn></msup><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>";
    test("hu", "ClearSpeak", second, "d négyzet szinusz x per d x négyzet")?;
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], second, "szinusz x x szerinti második deriváltja")?;
    return Ok(());
}

#[test]
fn derivative_prime_notation_no_intent() -> Result<()> {
    // f'(x) és f''(x) prím szavakkal hangzik el, és nem ismeri fel deriváltként.
    let first = "<math><msup><mi>f</mi><mo>&#x2032;</mo></msup><mo>(</mo><mi>x</mi><mo>)</mo></math>";
    test("hu", "ClearSpeak", first, "f prím, x")?;
    test("hu", "SimpleSpeak", first, "f prím, x")?;
    let second = "<math><msup><mi>f</mi><mo>&#x2033;</mo></msup><mo>(</mo><mi>x</mi><mo>)</mo></math>";
    test("hu", "ClearSpeak", second, "f dupla prím, x")?;
    test("hu", "SimpleSpeak", second, "f dupla prím, x")?;
    return Ok(());
}

#[test]
fn multiscripts_one_pair_skips_none() -> Result<()> {
  // Ha csak egy index-pár áll az alap előtt vagy után, az üres index nem hangzik el: a helye egyértelmű (#1142)
  let pre_sub = "<math><mmultiscripts><mi>x</mi><mprescripts/><mn>2</mn><mrow/></mmultiscripts></math>";
  test("hu", "SimpleSpeak", pre_sub, "x bal alsó 2")?;
  let pre_super = "<math><mmultiscripts><mi>x</mi><mprescripts/><none/><mi>b</mi></mmultiscripts></math>";
  test("hu", "SimpleSpeak", pre_super, "x bal felső b")?;
  let both_sides = "<math><mmultiscripts><mi>x</mi><mi>a</mi><none/><mprescripts/><none/><mi>b</mi></mmultiscripts></math>";
  test("hu", "SimpleSpeak", both_sides, "x bal felső b, alsó a")?;
  // Két pár esetén a "semmi" megmondja, melyik helyen áll az egyes index
  let two_pairs = "<math><mmultiscripts><mi>x</mi><mi>a</mi><none/><none/><mi>c</mi></mmultiscripts></math>";
  test("hu", "SimpleSpeak", two_pairs, "x jobb oldali indexek 2, alsó a és felső semmi alsó semmi és felső c")?;
  return Ok(());
}

#[test]
fn congruence_modulo() -> Result<()> {
  // "a ≡ b (mod n)": "(mod n)" qualifies the whole relation, so no "times" or parens are spoken, and "≡" is "congruent to".
  let expr = "<math><mn>5</mn><mi>x</mi><mo>+</mo><mn>1</mn><mo>≡</mo><mn>13</mn><mo>(</mo><mi>mod</mi><mn>26</mn><mo>)</mo></math>";
  test("hu", "ClearSpeak", expr, "5 x plusz 1, kongruens 13, modulo 26")?;
  let not_congruent = "<math><mi>q</mi><mo>≢</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mi>p</mi><mo>)</mo></math>";
  test("hu", "ClearSpeak", not_congruent, "q nem kongruens 1, modulo p")?;
  return Ok(());
}

#[test]
fn congruence_paren_mod() -> Result<()> {
  // A "(mod n)" az egész relációra vonatkozik: nincs előtte "szorozva", és a zárójelek nem hangzanak el; a "≡" "kongruens"
  let expr = "<math><mn>5</mn><mi>x</mi><mo>+</mo><mn>1</mn><mo>≡</mo><mn>13</mn><mo>(</mo><mi>mod</mi><mn>26</mn><mo>)</mo></math>";
  test("hu", "ClearSpeak", expr, "5 x plusz 1, kongruens 13, modulo 26")?;
  test("hu", "SimpleSpeak", expr, "5 x plusz 1, kongruens 13, modulo 26")?;
  test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "5 x plusz 1, kongruens 13, mod 26")?;
  // A MathJax \pmod (térközökkel), több tényező a "(mod p)" előtt, és a "≢"
  let pmod = "<math><mi>r</mi><mo>≡</mo><mi>s</mi><mspace width='0.444em'></mspace><mo stretchy='false'>(</mo><mi>mod</mi><mspace width='0.333em'></mspace><mi>n</mi><mo stretchy='false'>)</mo></math>";
  test("hu", "ClearSpeak", pmod, "r kongruens s, modulo n")?;
  let factors = "<math><mi>a</mi><mo>≡</mo><mn>2</mn><mi>x</mi><mo>(</mo><mi>mod</mi><mn>3</mn><mo>)</mo></math>";
  test("hu", "ClearSpeak", factors, "a kongruens 2 x, modulo 3")?;
  let not_congruent = "<math><mi>q</mi><mo>≢</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mi>p</mi><mo>)</mo></math>";
  test("hu", "ClearSpeak", not_congruent, "q nem kongruens 1, modulo p")?;
  return Ok(());
}

#[test]
fn congruence_infix_mod() -> Result<()> {
  // Az "a ≡ b mod n" (\mod, \bmod) ugyanaz a kongruencia; más relációkkal vagy önállóan a "mod" művelet
  let congruence = "<math><mi>x</mi><mo>≡</mo><mn>3</mn><mspace width='1em'/><mi>mod</mi><mspace width='0.333em'/><mn>7</mn></math>";
  test("hu", "ClearSpeak", congruence, "x kongruens 3, modulo 7")?;
  let operation = "<math><mn>10</mn><mo>mod</mo><mn>3</mn><mo>=</mo><mn>1</mn></math>";
  test("hu", "ClearSpeak", operation, "10 mod 3 egyenlő 1")?;
  let equals = "<math><mi>a</mi><mo>=</mo><mi>b</mi><mo>mod</mo><mi>n</mi></math>";
  test("hu", "ClearSpeak", equals, "a egyenlő b mod n")?;
  return Ok(());
}

#[test]
fn sapi5_tags() -> Result<()> {
    let expr = "<math><mfrac><mi>A</mi><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow></mfrac></math>";
    test_prefs("hu", "SimpleSpeak", vec![("TTS", "SAPI5"), ("CapitalLetters_Pitch", "30")], expr,
        r#"tört <silence msec='200'/> nagy <pitch middle="9"><spell>a</spell></pitch> per <silence msec='200'/> <spell>x</spell> plusz 1 <silence msec='200'/> tört vége <silence msec='400'/>"#)?;
    return Ok(());
}

#[test]
fn congruence_in_chain_of_relations() -> Result<()> {
  let infix = "<math><mi>a</mi><mo>=</mo><mi>b</mi><mo>≡</mo><mi>c</mi><mi>mod</mi><mi>n</mi></math>";
  test("hu", "ClearSpeak", infix, "a egyenlő b kongruens c, modulo n")?;
  let operation = "<math><mi>a</mi><mo>≡</mo><mi>b</mi><mo>=</mo><mi>c</mi><mi>mod</mi><mi>n</mi></math>";
  test("hu", "ClearSpeak", operation, "a azonos b egyenlő c mod n")?;
  let paren = "<math><mi>a</mi><mo>≡</mo><mi>b</mi><mo>=</mo><mi>c</mi><mo>(</mo><mi>mod</mi><mi>n</mi><mo>)</mo></math>";
  test("hu", "ClearSpeak", paren, "a kongruens b egyenlő c, modulo n")?;
  return Ok(());
}

#[test]
fn exists_unique() -> Result<()> {
    let expr = "<math><mi>∃</mi><mo form='postfix' stretchy='false'>!</mo><mi>n</mi><mo>∈</mo><mi>A</mi></math>";
    test("hu", "SimpleSpeak", expr, "létezik pontosan egy, n eleme ennek: nagy a")?;
    test("hu", "ClearSpeak", expr, "létezik pontosan egy, n tagja az alábbi halmaznak:, nagy a")?;
    test("hu", "SimpleSpeak", "<math><mo>∃!</mo><mi>x</mi></math>", "létezik pontosan egy x")?;
    test("hu", "SimpleSpeak", "<math><mo>∃</mo><mi>n</mi><mo>!</mo></math>", "létezik n faktoriális")?;
    return Ok(());
}

#[test]
fn exists_unique_literal() -> Result<()> {
    let expr = "<math><mo>∃</mo><mo>!</mo><mi>x</mi></math>";
    test("hu", "LiteralSpeak", expr, "létezik felkiáltójel x")?;
    let literal = "<math><mrow intent=':literal'><mo>∃</mo><mo>!</mo><mi>x</mi></mrow></math>";
    test("hu", "SimpleSpeak", literal, "létezik felkiáltójel x")?;
    init_nav("hu", expr)?;
    libmathcat::interface::set_preference("NavMode", "Character")?;
    assert_eq!(libmathcat::interface::do_navigate_command("ZoomIn")?, "nagyítás; létezik felkiáltójel");
    return Ok(());
}

#[test]
fn digit_grouping() -> Result<()> {
    let indian = "<math><mn>12</mn><mo>,</mo><mn>34</mn><mo>,</mo><mn>567</mn></math>";
    test("hu", "SimpleSpeak", indian, "12 vessző, 34 vessző, 567")?;
    test_prefs("hu", "SimpleSpeak", vec![("DigitGrouping", "Indian")], indian, "12 vessző, 34 vessző, 567")?;
    let fours = "<math><mn>1</mn><mo>,</mo><mn>2345</mn></math>";
    test("hu", "SimpleSpeak", fours, "1,2345")?;
    test_prefs("hu", "SimpleSpeak", vec![("DigitGrouping", "4")], fours, "1,2345")?;
    return Ok(());
}

#[test]
fn decimal_mark_from_another_locale() -> Result<()> {
    test("hu", "SimpleSpeak", "<math><mn>2.5</mn></math>", "2,5")?;
    test("hu", "SimpleSpeak", "<math><mn>1,234.5</mn></math>", "1234,5")?;
    test("hu", "SimpleSpeak", "<math><mn>1.234</mn></math>", "1234")?;
    test("hu", "SimpleSpeak", "<math><mn>3٫14</mn></math>", "3,14")?;
    return Ok(());
}

#[test]
fn partial_derivative_no_intent() -> Result<()> {
    let first = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mi>y</mi></math>";
    test("hu", "SimpleSpeak", first, "parciális első y parciális x")?;
    test("hu", "ClearSpeak", first, "parciális első y parciális x")?;
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], first, "parciális első y parciális x")?;
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], first, "y első parciális deriváltja x szerint egyszer")?;

    let first_fraction = "<math><mfrac><mrow><mo>∂</mo><mi>y</mi></mrow><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac></math>";
    test("hu", "SimpleSpeak", first_fraction, "parciális első y parciális x")?;
    test("hu", "ClearSpeak", first_fraction, "parciális első y parciális x")?;

    let second = "<math><mfrac><msup><mo>∂</mo><mn>2</mn></msup><mrow><mo>∂</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test("hu", "SimpleSpeak", second, "parciális második y parciális x négyzet")?;
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], second, "y második parciális deriváltja x szerint kétszer")?;

    let fourth_fraction = "<math><mfrac><mrow><msup><mo>∂</mo><mn>4</mn></msup><mi>y</mi></mrow><mrow><mo>∂</mo><msup><mi>x</mi><mn>4</mn></msup></mrow></mfrac></math>";
    test("hu", "SimpleSpeak", fourth_fraction, "parciális negyedik y parciális x negyedik hatvány")?;
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], fourth_fraction, "y negyedik parciális deriváltja x szerint négy alkalommal")?;

    let nth = "<math><mfrac><msup><mo>∂</mo><mi>n</mi></msup><mrow><mo>∂</mo><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("hu", "SimpleSpeak", nth, "parciális n-edik y parciális x n-edik hatvány")?;
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], nth, "y n-edik parciális deriváltja x szerint n alkalommal")?;
    return Ok(());
}

#[test]
fn not_leibniz_derivatives() -> Result<()> {
    let plus = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mo>+</mo><mi>y</mi></math>";
    test("hu", "SimpleSpeak", plus, "tört, parciális derivált per, parciális derivált x, tört vége; plusz y")?;
    let mismatch = "<math><mfrac><mrow><msup><mo>∂</mo><mn>2</mn></msup><mi>y</mi></mrow><mrow><mo>∂</mo><msup><mi>x</mi><mn>3</mn></msup></mrow></mfrac></math>";
    test("hu", "SimpleSpeak", mismatch, "tört, parciális derivált a négyzeten y, per, parciális derivált, x a köbön, tört vége")?;
    let mix = "<math><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac></math>";
    test("hu", "SimpleSpeak", mix, "tört, d y, per, parciális derivált x, tört vége")?;
    return Ok(());
}

#[test]
fn derivative_double_struck_d() -> Result<()> {
    let fraction = "<math><mfrac><mrow><mi>ⅆ</mi><mi>y</mi></mrow><mrow><mi>ⅆ</mi><mi>x</mi></mrow></mfrac></math>";
    test("hu", "SimpleSpeak", fraction, "d y per d x")?;
    let operator = "<math><mfrac><mi>ⅆ</mi><mrow><mi>ⅆ</mi><mi>x</mi></mrow></mfrac><mi>y</mi></math>";
    test("hu", "SimpleSpeak", operator, "d y per d x")?;
    return Ok(());
}

#[test]
fn partial_derivative_subscript() -> Result<()> {
    let first = "<math><msub><mo>∂</mo><mi>x</mi></msub><mi>f</mi></math>";
    test("hu", "SimpleSpeak", first, "parciális első f parciális x")?;
    test("hu", "ClearSpeak", first, "parciális első f parciális x")?;
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], first, "f első parciális deriváltja x szerint egyszer")?;
    test("hu", "SimpleSpeak", "<math><msub><mi>𝜕</mi><mi>𝑥</mi></msub><mi>f</mi></math>", "parciális első f parciális x")?;

    let second = "<math><msubsup><mo>∂</mo><mi>x</mi><mn>2</mn></msubsup><mi>f</mi></math>";
    test("hu", "SimpleSpeak", second, "parciális második f parciális x négyzet")?;
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], second, "f második parciális deriváltja x szerint kétszer")?;
    return Ok(());
}

#[test]
fn not_partial_derivative_subscript() -> Result<()> {
    test("hu", "SimpleSpeak", "<math><msub><mo>∂</mo><mi>x</mi></msub><mo>+</mo><mi>f</mi></math>", "alsó index kezdete parciális derivált alsó index x; pozitív f")?;
    test("hu", "SimpleSpeak", "<math><msup><msub><mo>∂</mo><mi>x</mi></msub><mrow><mo>-</mo><mn>1</mn></mrow></msup><mi>f</mi></math>", "alsó index kezdete parciális derivált alsó index x, a mínusz első hatványon f")?;
    test("hu", "SimpleSpeak", "<math><msub><mo>∂</mo><mrow><mi>x</mi><mi>x</mi></mrow></msub><mi>f</mi></math>", "alsó index kezdete parciális derivált alsó index x x, f")?;
    test("hu", "SimpleSpeak", "<math><mrow intent=':literal'><msub><mo>∂</mo><mi>x</mi></msub><mi>f</mi></mrow></math>", "parciális derivált alsó index x f")?;
    return Ok(());
}

/// Az n-edik derivált "-edik" toldalékának kiejtését is megkapja a beszédmotor.
#[test]
fn nth_derivative_pronunciation() -> Result<()> {
    let nth = "<math><mfrac><mrow><msup><mi>d</mi><mi>n</mi></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac></math>";
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose"), ("TTS", "SAPI5")], nth,
        "<spell>y</spell> <spell>x</spell> szerinti <spell>n</spell>-edik deriváltja")?;
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose"), ("TTS", "SSML")], nth,
        "<say-as interpret-as='characters'>y</say-as> <say-as interpret-as='characters'>x</say-as> szerinti \
         <say-as interpret-as='characters'>n</say-as> <phoneme alphabet='ipa' ph='ɛdik'>-edik</phoneme> deriváltja")?;
    return Ok(());
}

/// A literális mroot az indexet (*[2]) mondja az alap (*[1]) előtt; összetett alap után "gyök vége" áll.
#[test]
fn literal_mroot() -> Result<()> {
    let expr = "<math><mrow intent=':literal'><mroot><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow><mn>3</mn></mroot></mrow></math>";
    test("hu", "SimpleSpeak", expr, "gyök indexszel 3, x plusz 1, gyök vége")?;
    let leaf_base = "<math><mrow intent=':literal'><mroot><mi>x</mi><mrow><mi>n</mi><mo>+</mo><mn>1</mn></mrow></mroot></mrow></math>";
    test("hu", "SimpleSpeak", leaf_base, "gyök indexszel n plusz 1, x")?;
    return Ok(());
}

/// Relációjelek magyarul kopula ("van") nélkül.
#[test]
fn relations_without_copula() -> Result<()> {
    for (op, speech) in [
        ("≠", "a nem egyenlő b"),
        ("∥", "a párhuzamos b"),
        ("∦", "a nem párhuzamos b"),
        ("∊", "a eleme ennek: b"),
        ("∾", "a legpozitívabb b"),
    ] {
        let expr = format!("<math><mi>a</mi><mo>{op}</mo><mi>b</mi></math>");
        test("hu", "SimpleSpeak", &expr, speech)?;
    }
    return Ok(());
}
