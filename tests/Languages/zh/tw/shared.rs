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
    test("zh-tw", "SimpleSpeak", expr, 
        "a grave, b tilde, c breve, b check, c grave; 加 r check 加; \
            x 點, y dot, z double dot, u triple dot, v quadruple dot; 加 x hat, 加 向量 t")?;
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
    test("zh-tw", "SimpleSpeak", expr, "極限 x 趨近 0; 分數 x 分之, sine x 結束分數")?;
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
    test("zh-tw", "SimpleSpeak", expr, "極限 x 從下方趨近 0; sine x")?;
    return Ok(());

}


#[test]
fn binomial_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>C</mi><mi>m</mi><none/><mprescripts/><mi>n</mi><none/></mmultiscripts></math>";
    test("zh-tw", "SimpleSpeak", expr, "n 選 m")?;
    return Ok(());

}

#[test]
fn binomial_mmultiscripts_other() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>C</mi><mi>m</mi><none/><mprescripts/><none/><mi>n</mi></mmultiscripts></math>";
    test("zh-tw", "SimpleSpeak", expr, "n 選 m")?;
    return Ok(());

}

#[test]
fn binomial_subscript() -> Result<()> {  // C_{n,k}
    let expr = "<math><msub><mi>C</mi><mrow><mi>n</mi><mo>,</mo><mi>m</mi></mrow></msub></math>";
    test("zh-tw", "SimpleSpeak", expr, "n 選 m")?;
    return Ok(());

}


#[test]
fn permutation_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>P</mi><mi>k</mi><none/><mprescripts/><mi>n</mi><none/></mmultiscripts></math>";
    test("zh-tw", "SimpleSpeak", expr, "n 排列 k")?;
    return Ok(());

}

#[test]
fn permutation_mmultiscripts_sup() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>P</mi><mi>k</mi><none/><mprescripts/><none/><mi>n</mi></mmultiscripts></math>";
    test("zh-tw", "SimpleSpeak", expr, "n 排列 k")?;
    return Ok(());

}

#[test]
fn permutation_msubsup() -> Result<()> {
    let expr = "<math><msubsup><mi>P</mi><mi>k</mi><mi>n</mi></msubsup></math>";
    test("zh-tw", "SimpleSpeak", expr, "n 排列 k")?;
    return Ok(());

}

#[test]
fn tensor_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts>
            <mi>R</mi> <mi>i</mi><none/> <none/><mi>j</mi> <mi>k</mi><none/> <mi>l</mi><none/> 
        </mmultiscripts></math>";
    test_prefs("zh-tw", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
            "大寫 r 有 4 後標, 下標 i 且 上標 無 下標 無 且 上標 j 下標 k 且 上標 無 下標 l 且 上標 無")?;
    test_prefs("zh-tw", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
            "大寫 r 有 4 後標, 下標 i 且 上標 無 下標 無 且 上標 j 下標 k 且 上標 無 下標 l 且 上標 無")?;
            return Ok(());

}

#[test]
fn huge_num_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts>
            <mi>R</mi> <mi>i</mi><none/> <none/><mi>j</mi> <mi>k</mi><none/> <mi>l</mi><none/> <mi>m</mi><none/>
            <mprescripts/> <mi>I</mi><none/> <none/><mi>J</mi> <mi>K</mi><none/> <mi>L</mi><none/>
        </mmultiscripts></math>";
    test_prefs("zh-tw", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
            "大寫 r 有 4 前標, 前下標 大寫 i 且 前上標 無, 前下標 無 且 前上標 大寫 j, 前下標 大寫 k 且 前上標 無, 前下標 大寫 l 且 前上標 無 且 有 5 後標, 下標 i 且 上標 無 下標 無 且 上標 j 下標 k 且 上標 無 下標 l 且 上標 無 下標 m 且 上標 無")?;
            return Ok(());

}

#[test]
fn prime() -> Result<()> {
    let expr = "<math> <msup><mi>x</mi><mo >&#x2032;</mo></msup> </math>";
    test("zh-tw", "SimpleSpeak", expr, "x prime")?;
    return Ok(());

}

#[test]
fn given() -> Result<()> {
    let expr = "<math><mi>P</mi><mo>(</mo><mi>A</mi><mo>|</mo><mi>B</mi><mo>)</mo></math>";
    test("zh-tw", "SimpleSpeak", expr, "大寫 p, 左小括, 大寫 a 給定 大寫 b, 右小括")?;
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
    test("zh-tw", "SimpleSpeak", expr, "x 下標 k, 的 i 次方")?;
    return Ok(());

}

#[test]
fn non_simple_msubsup() -> Result<()> {
    let expr = "<math><msubsup><mi>i</mi><mrow><mi>j</mi><mo>&#x2212;</mo><mn>2</mn></mrow><mi>k</mi></msubsup></math>";
    test("zh-tw", "SimpleSpeak", expr, "i 下標 j 減 2 結束下標, 的 k 次方")?;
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
    test("zh-tw", "SimpleSpeak", expr, "x 下標 k, 的 i 次方")?;
    return Ok(());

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
    test("zh-tw", "SimpleSpeak", expr, "大寫 p; 左小括, 大寫 a and 大寫 b; 右小括; 等於; 大寫 p, 左小括, 大寫 a 交集 大寫 b, 右小括; 等於, 大寫 p 大寫 a, 大寫 p 大寫 b")?;
    return Ok(());

}

#[test]
fn ignore_mtext_period() -> Result<()> {
    let expr = "<math><mrow><mrow><mo>{</mo><mn>2</mn><mo>}</mo></mrow><mtext>.</mtext></mrow></math>";
    test("zh-tw", "SimpleSpeak", expr, "集合 2")?;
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
    test("zh-tw", "SimpleSpeak", expr, "phi x 等於, c 乘, e 的 負 h 平方 x 平方 次方")?;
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
test("zh-tw", "SimpleSpeak", expr, "大寫 p, 左小括, 大寫 a 給定 大寫 b, 右小括; 等於; 分數 大寫 p 大寫 b, 分之, 大寫 p, 左小括, 大寫 a 交集 大寫 b, 右小括 結束分數")?;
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
  test("zh-tw", "SimpleSpeak",expr, "閉開區間 0 逗號 2 pi")?;
  return Ok(());

}

#[test]
fn caret_and_hat() -> Result<()> {
  let expr = "<math><mi>x</mi><mo>^</mo><mn>2</mn><mo>+</mo><mover><mi>y</mi><mo>^</mo></mover></math>";
  test("zh-tw", "SimpleSpeak",expr, "x caret 2 加 y hat")?;
  return Ok(());

}

#[test]
fn mn_with_space() -> Result<()> {
    let expr = "<math><mn>1 234 567</mn></math>";
    test("zh-tw", "SimpleSpeak", expr, "1234567")?;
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
  test_prefs("zh-tw", "SimpleSpeak", vec![("IgnoreBold", "false")],
             expr, "粗斜體 x 等於, 2 sine 粗斜體 t, 減 1")?;
  test_prefs("zh-tw", "SimpleSpeak", vec![("IgnoreBold", "true")],
             expr, "x 等於, 2 sine t, 減 1")?;
             return Ok(());

}

#[test]
fn mn_with_block_and_decimal_separators() -> Result<()> {
  let expr = "<math><mn>1,234.56</mn></math>";                                       // may want to change this for another language
  test_prefs("zh-tw", "SimpleSpeak", vec![("DecimalSeparators", "."), ("BlockSeparators", " ,")], expr, "1234.56")?;
  return Ok(());

}

#[test]
fn divergence() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mo>&#xB7;</mo><mi mathvariant='normal'>F</mi></math>";                                       // may want to change this for another language
  test_prefs("zh-tw", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "div 大寫 f")?;
  test_prefs("zh-tw", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "divergence 大寫 f")?;
  return Ok(());

}

#[test]
fn curl() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mo>&#xD7;</mo><mi mathvariant='normal'>F</mi></math>";          
  // may want to change this for another language
  test_prefs("zh-tw", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "curl 大寫 f")?;
  test_prefs("zh-tw", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "curl 大寫 f")?;
  return Ok(());

}

#[test]
fn gradient() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mi mathvariant='normal'>F</mi></math>";          
  // may want to change this for another language
  test_prefs("zh-tw", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "del 大寫 f")?;
  test_prefs("zh-tw", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "gradient 大寫 f")?;
  return Ok(());

}

//#[test]
//fn literal_speak_perpendicular() -> Result<()> {
//  let expr = r#"<math data-latex='\vec{A} \perp \vec{B}' display='block'>
//  <mrow data-changed='added'>
//    <mover data-latex='\vec{A}'>
//      <mi data-latex='A'>A</mi>
//      <mo stretchy='false'>→</mo>
//    </mover>
//    <mo intent='perpendicular'>⊥</mo>
//    <mover data-latex='\vec{B}'>
//      <mi data-latex='B'>B</mi>
//      <mo stretchy='false'>→</mo>
//    </mover>
//  </mrow>
// </math>"#; 
//  test("zh-tw", "LiteralSpeak", expr, "大寫 a 右箭頭, 垂直於, 大寫 b 右箭頭")?;
//  return Ok(());
//
//}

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
  test("zh-tw", "LiteralSpeak", expr, "豎線; x cross, y 乘 z slash 2; 加 a; 雙豎線, b 加 x 階乘; 豎線")?;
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
  test("zh-tw", "LiteralSpeak", expr, "forced f, 左小括 x 階乘 右小括")?;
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
  test("zh-tw", "LiteralSpeak", expr, "f, 左小括 x 階乘 右小括")?;
  return Ok(());

}

//#[test]
//fn literal_intent_property() -> Result<()> {
//  let expr = r#"<math data-latex='\vec{A} \perp \vec{B}' display='block'>
//  <mrow intent=":literal">
//    <mover data-latex='\vec{A}'>
//      <mi data-latex='A'>A</mi>
//      <mo stretchy='false'>→</mo>
//    </mover>
//    <mo intent='perpendicular'>⊥</mo>
//    <mover data-latex='\vec{B}'>
//      <mi data-latex='B'>B</mi>
//      <mo stretchy='false'>→</mo>
//    </mover>
//  </mrow>
// </math>"#; 
//  test("zh-tw", "SimpleSpeak", expr, "大寫 a 右箭頭, 垂直於, 大寫 b 右箭頭")?;
//  return Ok(());
//
//}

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
  test("zh-tw", "SimpleSpeak", expr, "forced f, 左小括 x 階乘 右小括")?;
  return Ok(());

}

#[test]
fn congruence_modulo() -> Result<()> {
  // "a ≡ b (mod n)": "(mod n)" qualifies the whole relation, so no "times" or parens are spoken, and "≡" is "congruent to".
  // AI-generated translation (Claude Opus 5.5) -- needs review by a native speaker.
  let expr = "<math><mn>5</mn><mi>x</mi><mo>+</mo><mn>1</mn><mo>≡</mo><mn>13</mn><mo>(</mo><mi>mod</mi><mn>26</mn><mo>)</mo></math>";
  // NEEDS VERIFICATION
  test("zh-tw", "SimpleSpeak", expr, "5 x 加 1, 同餘 13, 模 26")?;
  let not_congruent = "<math><mi>q</mi><mo>≢</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mi>p</mi><mo>)</mo></math>";
  // NEEDS VERIFICATION
  test("zh-tw", "SimpleSpeak", not_congruent, "q 不同餘 1, 模 p")?;
  return Ok(());
}

/// A comma before exactly four digits separates groups of ten thousands, not a decimal.
#[test]
fn groups_of_four_digits() -> Result<()> {
    test("zh-tw", "SimpleSpeak", "<math><mn>1,2345</mn></math>", "12345")?;
    test("zh-tw", "SimpleSpeak", "<math><mn>1</mn><mo>,</mo><mn>2345</mn><mo>,</mo><mn>6789</mn></math>", "123456789")?;
    return Ok(());
}

/// Purpose: a menclose with only a line on the top and/or bottom is spoken like a bar over and/or under its contents.
#[test]
fn menclose_top_and_bottom_lines() -> Result<()> {
    // NEEDS VERIFICATION by a Traditional Chinese speaker
    test("zh-tw", "SimpleSpeak", "<math><menclose notation='top'><mi>x</mi></menclose></math>",
        "x 橫線")?;
    // NEEDS VERIFICATION by a Traditional Chinese speaker
    test("zh-tw", "SimpleSpeak", "<math><menclose notation='bottom'><mfrac><mn>3</mn><mn>2</mn></mfrac></menclose></math>",
        "2 分之 3 下層 橫線")?;
    // NEEDS VERIFICATION by a Traditional Chinese speaker
    test("zh-tw", "SimpleSpeak", "<math><menclose notation='top bottom'><mfrac><mn>3</mn><mn>2</mn></mfrac></menclose></math>",
        "2 分之 3 下層 橫線 上層 橫線")?;
    return Ok(());
}

/// dy/dx, d/dx y, and the same with "∂" are derivatives. The words are in "Phrases" in definitions.yaml.
/// With a "+" after the fraction, there is nothing to differentiate, so it is just a fraction.
#[test]
fn leibniz_derivatives() -> Result<()> {
    let first = "<math><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>";
    test("zh-tw", "SimpleSpeak", first, "y 對 x 的導數")?;
    let second = "<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test("zh-tw", "SimpleSpeak", second, "y 對 x 的二階導數")?;
    let fifth = "<math><mfrac><mrow><msup><mi>d</mi><mn>5</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>5</mn></msup></mrow></mfrac></math>";
    test("zh-tw", "SimpleSpeak", fifth, "y 對 x 的 5 階導數")?;
    let nth = "<math><mfrac><msup><mi>d</mi><mi>n</mi></msup><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("zh-tw", "SimpleSpeak", nth, "y 對 x 的 n 階導數")?;
    let partial_first = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mi>y</mi></math>";
    test("zh-tw", "SimpleSpeak", partial_first, "y 對 x 的偏導數")?;
    let partial_second = "<math><mfrac><mrow><msup><mo>∂</mo><mn>2</mn></msup><mi>y</mi></mrow><mrow><mo>∂</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>";
    test("zh-tw", "SimpleSpeak", partial_second, "y 對 x 的二階偏導數")?;
    let partial_nth = "<math><mfrac><msup><mo>∂</mo><mi>n</mi></msup><mrow><mo>∂</mo><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("zh-tw", "SimpleSpeak", partial_nth, "y 對 x 的 n 階偏導數")?;
    let plus = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mo>+</mo><mi>y</mi></math>";
    test("zh-tw", "SimpleSpeak", plus, "分數 偏微分 x, 分之 偏微分 結束分數; 加 y")?;
    return Ok(());
}

/// The Laplacian is said with the word in definitions.yaml, not with a spelling meant to change how it sounds ("LahPlahsian").
#[test]
fn laplacian() -> Result<()> {
    test("zh-tw", "SimpleSpeak", "<math><msup><mo>∇</mo><mn>2</mn></msup><mi>f</mi></math>", "laplacian f")?;
    return Ok(());
}
