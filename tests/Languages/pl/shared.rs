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
    test("pl", "SimpleSpeak", expr, 
        "a grawis, b tylda, c znak krótkości; b haczek, c grawis; plus r haczek plus; x kropka, y kropka, z diereza, u potrójny kropka; v poczwórny kropka; plus x daszek, plus wektor t")?;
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
    test("pl", "SimpleSpeak", expr, "granica gdy x dąży do 0, z, ułamek, sinus z x, przez x, koniec ułamka")?;
    test_prefs("pl", "SimpleSpeak", vec![("Impairment", "LearningDisability")], expr,
            "granica gdy x dąży do 0, z, sinus z x, przez x")?;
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
    test("pl", "SimpleSpeak", expr, "granica gdy x dąży od dołu 0, z sinus z x")?;
    return Ok(());

}


#[test]
fn binomial_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>C</mi><mi>m</mi><none/><mprescripts/><mi>n</mi><none/></mmultiscripts></math>";
    test("pl", "SimpleSpeak", expr, "n po m")?;
    return Ok(());

}

#[test]
fn binomial_mmultiscripts_other() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>C</mi><mi>m</mi><none/><mprescripts/><none/><mi>n</mi></mmultiscripts></math>";
    test("pl", "SimpleSpeak", expr, "n po m")?;
    return Ok(());

}

#[test]
fn binomial_subscript() -> Result<()> {  // C_{n,k}
    let expr = "<math><msub><mi>C</mi><mrow><mi>n</mi><mo>,</mo><mi>m</mi></mrow></msub></math>";
    test("pl", "SimpleSpeak", expr, "n po m")?;
    return Ok(());

}

#[test]
fn permutation_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>P</mi><mi>k</mi><none/><mprescripts/><mi>n</mi><none/></mmultiscripts></math>";
    test("pl", "SimpleSpeak", expr, "k permutacji z n")?;
    return Ok(());

}

#[test]
fn permutation_mmultiscripts_sup() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>P</mi><mi>k</mi><none/><mprescripts/><none/><mi>n</mi></mmultiscripts></math>";
    test("pl", "SimpleSpeak", expr, "k permutacji z n")?;
    return Ok(());

}

#[test]
fn permutation_msubsup() -> Result<()> {
    let expr = "<math><msubsup><mi>P</mi><mi>k</mi><mi>n</mi></msubsup></math>";
    test("pl", "SimpleSpeak", expr, "k permutacji z n")?;
    return Ok(());

}

#[test]
fn tensor_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts>
            <mi>R</mi> <mi>i</mi><none/> <none/><mi>j</mi> <mi>k</mi><none/> <mi>l</mi><none/> 
        </mmultiscripts></math>";
    test_prefs("pl", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
            "wielka r; pary indeksów po prawej: 4; indeks dolny i, brak indeksu górnego; brak indeksu dolnego, indeks górny j; indeks dolny k, brak indeksu górnego; indeks dolny l, brak indeksu górnego")?;
    test_prefs("pl", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
            "wielka r; pary indeksów po prawej: 4; indeks dolny i, brak indeksu górnego; brak indeksu dolnego, indeks górny j; indeks dolny k, brak indeksu górnego; indeks dolny l, brak indeksu górnego")?;
            return Ok(());

}

#[test]
fn huge_num_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts>
            <mi>R</mi> <mi>i</mi><none/> <none/><mi>j</mi> <mi>k</mi><none/> <mi>l</mi><none/> <mi>m</mi><none/>
            <mprescripts/> <mi>I</mi><none/> <none/><mi>J</mi> <mi>K</mi><none/> <mi>L</mi><none/>
        </mmultiscripts></math>";
    test_prefs("pl", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
            "wielka r; pary indeksów po lewej: 4; lewy indeks dolny wielka i, brak lewego indeksu górnego; brak lewego indeksu dolnego, lewy indeks górny wielka j; lewy indeks dolny wielka k, brak lewego indeksu górnego; lewy indeks dolny wielka l, brak lewego indeksu górnego; pary indeksów po prawej: 5; indeks dolny i, brak indeksu górnego; brak indeksu dolnego, indeks górny j; indeks dolny k, brak indeksu górnego; indeks dolny l, brak indeksu górnego; indeks dolny m, brak indeksu górnego")?;
            return Ok(());

}

#[test]
fn prime() -> Result<()> {
    let expr = "<math> <msup><mi>x</mi><mo >&#x2032;</mo></msup> </math>";
    test("pl", "SimpleSpeak", expr, "x prim")?;
    return Ok(());

}

#[test]
fn given() -> Result<()> {
    let expr = "<math><mi>P</mi><mo>(</mo><mi>A</mi><mo>|</mo><mi>B</mi><mo>)</mo></math>";
    test("pl", "SimpleSpeak", expr, "wielka p; nawias otwierający, wielka a pod warunkiem wielka b; nawias zamykający")?;
    test("pl", "ClearSpeak", expr,  "wielka p; nawias otwierający, wielka a pod warunkiem wielka b; nawias zamykający")?; // not good, but follows the spec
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
    test("pl", "ClearSpeak", expr, "x indeks dolny k, do potęgi i")?;
    return Ok(());

}

#[test]
fn non_simple_msubsup() -> Result<()> {
  let expr = "<math><msubsup><mi>i</mi><mrow><mi>j</mi><mo>&#x2212;</mo><mn>2</mn></mrow><mi>k</mi></msubsup></math>";
  test("pl", "SimpleSpeak", expr, "i indeks dolny j minus 2 koniec indeksu dolnego, do potęgi k")?;
  test("pl", "ClearSpeak", expr, "i indeks dolny j minus 2 koniec indeksu dolnego, do potęgi k")?;
  test_prefs("pl", "SimpleSpeak", vec![("Impairment", "LearningDisability")], expr,
          "i indeks dolny j minus 2, do potęgi k")?;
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
    test("pl", "ClearSpeak", expr, "x indeks dolny k, do potęgi i")?;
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
    test("pl", "ClearSpeak", expr, "wielka i równa się, minus b r plus z do potęgi wielka i")?;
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
    test("pl", "ClearSpeak", expr, "wielka c plus wielka i plus wielka x")?;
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
    test("pl", "SimpleSpeak", expr, "wielka p; nawias otwierający, wielka a and wielka b; nawias zamykający; równa się; wielka p; nawias otwierający, wielka a przecięcie wielka b; nawias zamykający; równa się; wielka p z wielka a, wielka p z wielka b")?;
    return Ok(());

}

#[test]
fn ignore_mtext_period() -> Result<()> {
    let expr = "<math><mrow><mrow><mo>{</mo><mn>2</mn><mo>}</mo></mrow><mtext>.</mtext></mrow></math>";
    test("pl", "SimpleSpeak", expr, "zbiór 2")?;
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
    test("pl", "SimpleSpeak", expr, "fi z x równa się; c razy, e do potęgi minus h do kwadratu, x do kwadratu")?;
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
    test("pl", "ClearSpeak", expr, "wielka p; nawias otwierający, wielka a pod warunkiem wielka b; nawias zamykający; równa się; ułamek z licznikiem; wielka p; nawias otwierający, wielka a przecięcie wielka b; nawias zamykający; i mianownikiem wielka p z wielka b")?;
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
  test("pl", "SimpleSpeak",expr, "przedział lewostronnie domknięty prawostronnie otwarty od 0 do 2 pi")?;
  return Ok(());

}

#[test]
fn caret_and_hat() -> Result<()> {
  let expr = "<math><mi>x</mi><mo>^</mo><mn>2</mn><mo>+</mo><mover><mi>y</mi><mo>^</mo></mover></math>";
  test("pl", "SimpleSpeak",expr, "x daszek 2 plus y daszek")?;
  return Ok(());

}

#[test]
fn dots() -> Result<()> {
  let expr = "<math>
         <mover><mi>x</mi><mo>.</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>..</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>...</mo></mover>
    </math>";
  test("pl", "SimpleSpeak",expr, "x kropka, plus x .., plus x ...")?;
  return Ok(());
}

#[test]
fn mn_with_space() -> Result<()> {
  let expr = "<math><mn>1 234 567</mn></math>";
  test_prefs("pl", "SimpleSpeak", vec![("DecimalSeparators", "."), ("BlockSeparators", " ,")], expr, "1234567")?;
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
  test_prefs("pl", "SimpleSpeak", vec![("IgnoreBold", "false")],
             expr, "pogrubione x równa się, 2 sinus z pogrubione t; minus 1")?;
  test_prefs("pl", "SimpleSpeak", vec![("IgnoreBold", "true")],
             expr, "pogrubione x równa się, 2 sinus z pogrubione t; minus 1")?;
             return Ok(());

}

#[test]
fn mn_with_block_and_decimal_separators() -> Result<()> {
  let expr = "<math><mn>1,234.56</mn></math>";                                       // may want to change this for another language
  test_prefs("pl", "SimpleSpeak", vec![("DecimalSeparators", "."), ("BlockSeparators", " ,")], expr, "1234.56")?;
  return Ok(());

}

#[test]
fn divergence() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mo>&#xB7;</mo><mi mathvariant='normal'>F</mi></math>";                                       // may want to change this for another language
  test_prefs("pl", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "dywergencja wielka f")?;
  test_prefs("pl", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "dywergencja z wielka f")?;
  return Ok(());

}

#[test]
fn curl() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mo>&#xD7;</mo><mi mathvariant='normal'>F</mi></math>";          
  // may want to change this for another language
  test_prefs("pl", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "rotacja wielka f")?;
  test_prefs("pl", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "rotacja z wielka f")?;
  return Ok(());

}

#[test]
fn gradient() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mi mathvariant='normal'>F</mi></math>";          
  // may want to change this for another language
  test_prefs("pl", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "gradient wielka f")?;
  test_prefs("pl", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "gradient z wielka f")?;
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
  test("pl", "LiteralSpeak", expr, "wielka a strzałka w prawo, dół wielka b strzałka w prawo")?;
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
  test("pl", "LiteralSpeak", expr, "kreska pionowa; x krzyż, y kropka z ukośnik 2; plus a; podwójna pionowa kreska, b plus x wykrzyknik; kreska pionowa")?;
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
  test("pl", "LiteralSpeak", expr, "forced f z, lewy nawias x wykrzyknik, prawy nawias")?;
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
  test("pl", "LiteralSpeak", expr, "f z, lewy nawias x wykrzyknik, prawy nawias")?;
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
  test("pl", "SimpleSpeak", expr, "wielka a strzałka w prawo, jest prostopadłe do, wielka b strzałka w prawo")?;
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
  test("pl", "SimpleSpeak", expr, "forced f z, nawias otwierający, x wykrzyknik, nawias zamykający")?;
  return Ok(());

}

#[test]
fn inverse_function_genitive() -> Result<()> {
    // Use genitive after do for both named inverse functions.
    for style in ["ClearSpeak", "SimpleSpeak"] {
        let expr = r#"<math><msup><mi>ln</mi><mrow><mo>−</mo><mn>1</mn></mrow></msup><mo>&#x2061;</mo><mo>(</mo><mi>x</mi><mo>)</mo></math>"#;
        test("pl", style, expr, "funkcja odwrotna do logarytmu naturalnego, dla argumentu x")?;
        let expr = r#"<math><msup><mi>exp</mi><mrow><mo>−</mo><mn>1</mn></mrow></msup><mo>&#x2061;</mo><mo>(</mo><mi>x</mi><mo>)</mo></math>"#;
        test("pl", style, expr, "funkcja odwrotna do funkcji wykładniczej, dla argumentu x")?;
    }
    return Ok(());
}

#[test]
fn script_counts_are_independent() -> Result<()> {
    // Omit empty slots only on the side with a single pair.
    for style in ["ClearSpeak", "SimpleSpeak"] {
        let expr = r#"<math><mmultiscripts><mi>x</mi><mi>a</mi><none/><mprescripts/><none/><mi>b</mi><mi>c</mi><none/></mmultiscripts></math>"#;
        test("pl", style, expr, "x; pary indeksów po lewej: 2; brak lewego indeksu dolnego, lewy indeks górny b; lewy indeks dolny c, brak lewego indeksu górnego; indeks dolny a")?;
        let expr = r#"<math><mmultiscripts><mi>x</mi><mi>a</mi><none/><none/><mi>c</mi><mprescripts/><none/><mi>b</mi></mmultiscripts></math>"#;
        test("pl", style, expr, "x lewy indeks górny b; pary indeksów po prawej: 2; indeks dolny a, brak indeksu górnego; brak indeksu dolnego, indeks górny c")?;
        let expr = r#"<math><mmultiscripts><mi>x</mi><mi>a</mi><mi>b</mi><mprescripts/><mi>a</mi><mi>b</mi></mmultiscripts></math>"#;
        test("pl", style, expr, "x lewy indeks dolny a i lewy indeks górny b, indeks dolny a i indeks górny b")?;
        let expr = r#"<math><mmultiscripts><mi>x</mi><mi>a</mi><none/></mmultiscripts></math>"#;
        test("pl", style, expr, "x indeks dolny a")?;
    }
    return Ok(());
}

#[test]
fn repeating_decimal_navigation() -> Result<()> {
    // Speaking the argument must preserve leading zeroes, its id and offset.
    let expr = r#"<math><mover intent="repeating-decimal($d)"><mn id="digits" arg="d">007</mn><mo>¯</mo></mover></math>"#;
    for style in ["ClearSpeak", "SimpleSpeak"] {
        init_nav("pl", expr)?;
        set_preference("SpeechStyle", style)?;
        assert_eq!(get_spoken_text()?, "ułamek dziesiętny okresowy, okres 0 0 7");
        assert_eq!(do_navigate_command("ZoomIn")?, "przybliż; wejście, ułamek okresowy; 0 0 7");
        assert_eq!(get_navigation_mathml_id()?, ("digits".to_string(), 0));
        assert_eq!(do_navigate_command("ReadCurrent")?, "czytaj bieżący; 0 0 7");
        assert_eq!(get_navigation_mathml_id()?, ("digits".to_string(), 0));
    }
    return Ok(());
}

#[test]
fn repeating_decimal_prefix_and_control() -> Result<()> {
    // Spell only the repetend. Neither the prefix nor ordinary numbers are split.
    let expr = r#"<math><mrow intent="repeating-decimal($a,$b)"><mn arg="a">12</mn><mn arg="b">27</mn></mrow></math>"#;
    assert_nav_sequence("pl", expr, &["ZoomIn", "MoveNext", "ReadCurrent"], &[
        "przybliż; do części 1; 12",
        "przejdź w prawo; do części 2; 2 7",
        "czytaj bieżący; 2 7",
    ])?;
    return assert_nav_sequence("pl", "<math><mn>27</mn><mo>+</mo><mn>007</mn></math>",
        &["ZoomIn", "ReadCurrent", "MoveNext", "MoveNext"], &[
            "przybliż; 27", "czytaj bieżący; 27", "przejdź w prawo; plus", "przejdź w prawo; 007",
        ]);
}

// Name the operator in all three spellings, retaining both the index and the argument.
#[test]
fn injective_projective_limit_operators() -> Result<()> {
    for style in ["SimpleSpeak", "ClearSpeak"] {
        for (prefix, name) in [("inj", "granica induktywna"), ("proj", "granica projektywna")] {
            for space in ["&#x2006;", " ", ""] {
                let operator = format!("{prefix}{space}lim");
                let expr = format!("<math><munder><mo movablelimits='true'>{operator}</mo><mi>n</mi></munder><mi>x</mi></math>");
                test("pl", style, &expr, &format!("{name}, u dołu, n z x"))?;
                let expr = format!("<math><mi>{operator}</mi><mo>&#x2061;</mo><mi>x</mi></math>");
                test("pl", style, &expr, &format!("{name} z x"))?;
            }
        }
    }
    return Ok(());
}

// An applied limit with an msub keeps its name, lower index and argument.
#[test]
fn indexed_applied_projective_limit() -> Result<()> {
    let expr = "<math><msub><mo>projlim</mo><mi>n</mi></msub><mo>&#x2061;</mo><mi>x</mi></math>";
    for style in ["SimpleSpeak", "ClearSpeak"] {
        test("pl", style, expr, "granica projektywna indeks dolny n, z x")?;
    }
    return Ok(());
}

// A movable lower limit alone does not imply a function application.
#[test]
fn unapplied_projective_limit() -> Result<()> {
    let expr = "<math><munder><mo movablelimits='true'>projlim</mo><mi>n</mi></munder></math>";
    for style in ["SimpleSpeak", "ClearSpeak"] {
        test("pl", style, expr, "projlim, u dołu, n")?;
    }
    return Ok(());
}

// Identifiers are not operator names, and literal intent overrides even an applied limit.
#[test]
fn injective_projective_limit_literal_identifiers() -> Result<()> {
    for style in ["SimpleSpeak", "ClearSpeak"] {
        test("pl", style, "<math><mi>projlim</mi></math>", "projlim")?;
        test("pl", style, "<math><munder><mi>x</mi><mi>injlim</mi></munder></math>", "x, u dołu, injlim")?;
        test("pl", style, "<math><mi intent=':literal'>projlim</mi><mo>&#x2061;</mo><mi>x</mi></math>", "projlim z x")?;
        test("pl", style, "<math><mrow intent=':literal'><munder><mo movablelimits='true'>projlim</mo><mi>n</mi></munder><mo>&#x2061;</mo><mi>x</mi></mrow></math>", "projlim, u dołu, n z x")?;
    }
    return Ok(());
}

#[test]
fn repeating_decimal_character_with_space() -> Result<()> {
    let expr = r#"<math><mover intent="repeating-decimal ($d)"><mn id="digits" arg="d">007</mn><mo>¯</mo></mover></math>"#;
    for style in ["ClearSpeak", "SimpleSpeak"] {
        init_nav("pl", expr)?;
        set_preference("SpeechStyle", style)?;
        set_preference("NavMode", "Character")?;
        assert_eq!(do_navigate_command("ZoomIn")?, "przybliż; do podstawy; 0 0 7");
        assert_eq!(do_navigate_command("ReadCurrent")?, "czytaj bieżący; 0 0 7");
        assert_eq!(get_navigation_mathml_id()?, ("digits".to_string(), 0));
    }
    return Ok(());
}

#[test]
fn inverse_function_application_none() -> Result<()> {
    let expr = r#"<math><msup><mi>ln</mi><mrow><mo>−</mo><mn>1</mn></mrow></msup><mo>&#x2061;</mo><mo>(</mo><mi>x</mi><mo>)</mo></math>"#;
    return test_ClearSpeak_prefs("pl", vec![("ClearSpeak_Functions", "None")], expr,
        "odwrotność l n razy, nawias otwierający x nawias zamykający");
}

#[test]
fn nested_nonrepeating_prefix_in_character_mode() -> Result<()> {
    let expr = r#"<math><mrow intent="repeating-decimal(nonrepeating($a),$b)">
        <mn arg="a">12</mn><mn arg="b">27</mn></mrow></math>"#;
    for style in ["ClearSpeak", "SimpleSpeak"] {
        init_nav("pl", expr)?;
        set_preference("SpeechStyle", style)?;
        set_preference("NavMode", "Character")?;
        do_navigate_command("ZoomIn")?;
        assert_eq!(do_navigate_command("ReadCurrent")?, "czytaj bieżący; 12");
        do_navigate_command("MoveNext")?;
        assert_eq!(do_navigate_command("ReadCurrent")?, "czytaj bieżący; 2 7");
    }
    return Ok(());
}

#[test]
fn inverse_function_power_is_not_ln() -> Result<()> {
    let expr = r#"<math><mrow intent="inverse-function($a)"><msup arg="a"><mi>l</mi><mi>n</mi></msup></mrow>
        <mo>&#x2061;</mo><mi>x</mi></math>"#;
    for style in ["ClearSpeak", "SimpleSpeak"] {
        test("pl", style, expr, "funkcja odwrotna do l do potęgi n, dla argumentu x")?;
    }
    return Ok(());
}

#[test]
fn congruence_modulo() -> Result<()> {
  // "a ≡ b (mod n)": "(mod n)" qualifies the whole relation, so no "times" or parens are spoken, and "≡" is "congruent to".
  // AI-generated translation (Claude Opus 5.5) -- needs review by a native speaker.
  let expr = "<math><mn>5</mn><mi>x</mi><mo>+</mo><mn>1</mn><mo>≡</mo><mn>13</mn><mo>(</mo><mi>mod</mi><mn>26</mn><mo>)</mo></math>";
  // NEEDS VERIFICATION
  test("pl", "ClearSpeak", expr, "5 x plus 1, jest przystające do 13, modulo 26")?;
  let not_congruent = "<math><mi>q</mi><mo>≢</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mi>p</mi><mo>)</mo></math>";
  // NEEDS VERIFICATION
  test("pl", "ClearSpeak", not_congruent, "q jest nieprzystające do 1, modulo p")?;
  return Ok(());
}

// A sign attached to a whole fraction needs the instrumental, not its dictionary form.
#[test]
fn inflected_script_marks() -> Result<()> {
    for style in ["ClearSpeak", "SimpleSpeak"] {
        test("pl", style, "<math><mover><mfrac><mn>3</mn><mn>2</mn></mfrac><mo>^</mo></mover></math>",
            "wyrażenie 3 drugie z daszkiem u góry")?;
        test("pl", style, "<math><munder><mfrac><mn>3</mn><mn>2</mn></mfrac><mo>→</mo></munder></math>",
            "wyrażenie 3 drugie ze strzałką w prawo u dołu")?;
        test("pl", style, "<math><mover><mfrac><mn>3</mn><mn>2</mn></mfrac><mo>¯¯</mo></mover></math>",
            "wyrażenie 3 drugie z dwiema kreskami u góry")?;
    }
    return Ok(());
}

// Preserve both positions, including reversed pairs. Only the initial arrow takes 'ze'.
#[test]
fn mixed_script_marks() -> Result<()> {
    for style in ["ClearSpeak", "SimpleSpeak"] {
        test("pl", style, "<math><munderover><mi>x</mi><mo>¯</mo><mo>^</mo></munderover></math>",
            "x z kreską u dołu i daszkiem u góry")?;
        test("pl", style, "<math><munderover><mi>x</mi><mo>^</mo><mo>¯</mo></munderover></math>",
            "x z daszkiem u dołu i kreską u góry")?;
        test("pl", style, "<math><munderover><mi>x</mi><mo>~</mo><mo>→</mo></munderover></math>",
            "x z tyldą u dołu i strzałką w prawo u góry")?;
        test("pl", style, "<math><munderover><mi>x</mi><mo>→</mo><mo>˙</mo></munderover></math>",
            "x ze strzałką w prawo u dołu i kropką u góry")?;
    }
    return Ok(());
}

// Announce the position before the script and recurse even if its only leaf is a bar.
#[test]
fn script_expression_is_not_a_sign() -> Result<()> {
    for style in ["ClearSpeak", "SimpleSpeak"] {
        test("pl", style, "<math><mover><mfrac><mn>3</mn><mn>2</mn></mfrac><msqrt><mi>x</mi></msqrt></mover></math>",
            "wyrażenie 3 drugie, u góry, pierwiastek kwadratowy z x")?;
        test("pl", style, "<math><munderover><mi>x</mi><mi>n</mi><msqrt><mo>¯</mo></msqrt></munderover></math>",
            "x, u dołu, n; u góry, pierwiastek kwadratowy z kreski")?;
    }
    return Ok(());
}

// An outer script should not introduce its already announced base a second time.
#[test]
fn nested_script_base() -> Result<()> {
    let expr = "<math><munder><mover><mfrac><mn>3</mn><mn>2</mn></mfrac><mo>^</mo></mover><mo>→</mo></munder></math>";
    for style in ["ClearSpeak", "SimpleSpeak"] {
        test("pl", style, expr, "wyrażenie 3 drugie z daszkiem u góry, ze strzałką w prawo u dołu")?;
        test("pl", style, "<math><mover><mi>x</mi><mo>¯¯</mo></mover></math>", "x z dwiema kreskami u góry")?;
    }
    return Ok(());
}

// Each sign has its own bookmark; reading just the sign uses the dictionary form.
#[test]
fn script_marks_navigation() -> Result<()> {
    let expr = "<math><munderover><mfrac><mn>3</mn><mn>2</mn></mfrac><mo id='low'>¯</mo><mo id='high'>→</mo></munderover></math>";
    for style in ["ClearSpeak", "SimpleSpeak"] {
        init_nav("pl", expr)?;
        set_preference("SpeechStyle", style)?;
        set_preference("TTS", "SSML")?;
        set_preference("Bookmark", "true")?;
        let speech = get_spoken_text()?;
        assert_eq!(speech.matches("<mark name='low'/>").count(), 1);
        assert_eq!(speech.matches("<mark name='high'/>").count(), 1);
        set_preference("Bookmark", "false")?;
        set_preference("TTS", "None")?;
        do_navigate_command("ZoomIn")?;
        do_navigate_command("MoveNext")?;
        assert_eq!(get_navigation_mathml_id()?, ("low".to_string(), 0));
        assert_eq!(do_navigate_command("ReadCurrent")?, "czytaj bieżący; linia");
        do_navigate_command("MoveNext")?;
        assert_eq!(get_navigation_mathml_id()?, ("high".to_string(), 0));
        assert_eq!(do_navigate_command("ReadCurrent")?, "czytaj bieżący; strzałka w prawo");
    }
    return Ok(());
}

// Two separate bars are one spoken accent; a fraction made of bars is not.
#[test]
fn split_bar_scripts() -> Result<()> {
    let over = "<math><mover><mi>x</mi><mrow><mo>¯</mo><mo>¯</mo></mrow></mover></math>";
    let under = "<math><munder><mfrac><mn>3</mn><mn>2</mn></mfrac><mrow><mo>¯</mo><mo>¯</mo></mrow></munder></math>";
    let mixed = "<math><munderover><mi>x</mi><mo>^</mo><mrow><mo>¯</mo><mo>¯</mo></mrow></munderover></math>";
    let reverse = "<math><munderover><mi>x</mi><mrow><mo>¯</mo><mo>¯</mo></mrow><mo>→</mo></munderover></math>";
    for style in ["ClearSpeak", "SimpleSpeak"] {
        test("pl", style, over, "x z dwiema kreskami u góry")?;
        test("pl", style, under, "wyrażenie 3 drugie z dwiema kreskami u dołu")?;
        test("pl", style, mixed, "x z daszkiem u dołu i dwiema kreskami u góry")?;
        test("pl", style, reverse, "x z dwiema kreskami u dołu i strzałką w prawo u góry")?;
        let expr = "<math><munder><mi>x</mi><mfrac><mo>¯</mo><mo>¯</mo></mfrac></munder></math>";
        init_nav("pl", expr)?;
        set_preference("SpeechStyle", style)?;
        assert!(!get_spoken_text()?.contains("dwiema kreskami"));
    }
    return Ok(());
}

// Even when equal accents share a name, both bars in the upper accent remain reachable.
#[test]
fn split_bar_bookmarks_and_navigation() -> Result<()> {
    let expr = "<math><munderover><mi>x</mi><mo id='low'>¯¯</mo>
        <mrow><mo id='first'>¯</mo><mo id='second'>¯</mo></mrow></munderover></math>";
    for style in ["ClearSpeak", "SimpleSpeak"] {
        init_nav("pl", expr)?;
        set_preference("SpeechStyle", style)?;
        assert_eq!(get_spoken_text()?, "x z dwiema kreskami u dołu i u góry");
        set_preference("TTS", "SSML")?;
        set_preference("Bookmark", "true")?;
        let speech = get_spoken_text()?;
        for id in ["low", "first", "second"] {
            assert_eq!(speech.matches(&format!("<mark name='{id}'/>")).count(), 1);
        }
        set_preference("Bookmark", "false")?;
        set_preference("TTS", "None")?;
        do_navigate_command("ZoomIn")?;
        do_navigate_command("MoveNext")?;
        do_navigate_command("MoveNext")?;
        assert_eq!(do_navigate_command("ReadCurrent")?, "czytaj bieżący; dwie kreski");
        do_navigate_command("ZoomIn")?;
        assert_eq!(get_navigation_mathml_id()?, ("first".to_string(), 0));
        assert_eq!(do_navigate_command("ReadCurrent")?, "czytaj bieżący; linia");
        do_navigate_command("MoveNext")?;
        assert_eq!(get_navigation_mathml_id()?, ("second".to_string(), 0));
        assert_eq!(do_navigate_command("ReadCurrent")?, "czytaj bieżący; linia");
    }
    return Ok(());
}

// Inflect a standalone radicand after z/ze, but not a separately read arrow.
#[test]
fn square_root_script_marks() -> Result<()> {
    let expr = "<math><msqrt><mo>→</mo></msqrt></math>";
    for style in ["ClearSpeak", "SimpleSpeak"] {
        test("pl", style, expr, "pierwiastek kwadratowy ze strzałki w prawo")?;
        test("pl", style, "<math><msqrt><mo>⇀</mo></msqrt></math>", "pierwiastek kwadratowy z prawego harpuna górnego")?;
        test("pl", style, "<math><msqrt><mo>^</mo></msqrt></math>", "pierwiastek kwadratowy z daszka")?;
        test("pl", style, "<math><msqrt><mo>¯</mo></msqrt></math>", "pierwiastek kwadratowy z kreski")?;
        test("pl", style, "<math><msqrt><mo>¯¯</mo></msqrt></math>", "pierwiastek kwadratowy z dwóch kresek")?;
        test("pl", style, "<math><msqrt><mrow><mo>¯</mo><mo>¯</mo></mrow></msqrt></math>",
             "pierwiastek kwadratowy z dwóch kresek")?;
        init_nav("pl", expr)?;
        set_preference("SpeechStyle", style)?;
        do_navigate_command("ZoomIn")?;
        let (node, offset) = get_navigation_mathml()?;
        assert!(node.trim_start().starts_with("<mo ") && node.contains(">→</mo>"));
        assert_eq!(offset, 0);
        assert_eq!(do_navigate_command("ReadCurrent")?, "czytaj bieżący; strzałka w prawo");
    }
    return Ok(());
}

// Terse omits the preposition; the positive sign and end marker are independent of inflection.
#[test]
fn square_root_mark_preferences() -> Result<()> {
    let expr = "<math><msqrt><mo>→</mo></msqrt></math>";
    test_prefs("pl", "ClearSpeak", vec![("Verbosity", "Terse")], expr, "pierwiastek kwadratowy, strzałka w prawo")?;
    test_ClearSpeak("pl", "ClearSpeak_Roots", "PosNegSqRootEnd", expr,
                    "plus pierwiastek kwadratowy ze strzałki w prawo, koniec pierwiastka")?;
    return Ok(());
}
