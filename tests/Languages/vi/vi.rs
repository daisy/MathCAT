use crate::common::*;
use anyhow::Result;


#[test]
fn log_sup_sub() -> Result<()> {
    let expr = "<math><mrow><msubsup><mi mathvariant='normal' ame-texclass='op'>log</mi><mn>10</mn><mn>20</mn></msubsup><mo>&#x2061;</mo><mi>x</mi></mrow></math>";
    test("vi", "ClearSpeak", expr, "lóc mũ 20 cơ số 10; của x")?;
    return Ok(());

}

#[test]
fn number_1() -> Result<()> {
    let expr = "<math><mn>3.000,12</mn></math>";
    test("vi", "ClearSpeak", expr, "3.000,12")?;
    return Ok(());

}

#[test]
fn number_2() -> Result<()> {
    let expr = "<math><mn>3,14</mn></math>";
    test("vi", "ClearSpeak", expr, "3,14")?;
    return Ok(());

}

#[test]
fn number_1a() -> Result<()> {
    let expr = "<math><mn>3,000.12</mn></math>";
    // Changed: NEEDS Verification
    // Reason: "," is the decimal mark here, so "3,000.12" is a number from another locale. Its marks are now swapped so that
    //   it is spoken with the Vietnamese decimal mark. Before, they were spoken as written.
    test_prefs("vi", "ClearSpeak", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "3.000,12")?;
    return Ok(());

}

#[test]
fn number_2a() -> Result<()> {
    let expr = "<math><mn>3.14</mn></math>";
    // Changed: NEEDS Verification
    // Reason: "," is the decimal mark here and "." can't be separating groups of digits in "3.14", so it is a decimal point from
    //   another locale. It is now spoken with the Vietnamese decimal mark. Before, it was spoken as written.
    test_prefs("vi", "ClearSpeak", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "3,14")?;
    return Ok(());

}

#[test]
fn roman_numeral() -> Result<()> {
  let expr = "<math><mi>IX</mi><mo>+</mo><mi>VIII</mi><mo>=</mo><mi>XVII</mi></math>";
  test_prefs("vi", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "IX cộng VIII, bằng XVII")?;
  test_prefs("vi", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "IX cộng VIII, bằng XVII")?;
  return Ok(());
}

#[test]
fn vi_units_1() -> Result<()> {
    let expr = "<math><mrow><mn>1</mn><mi>t</mi><mi>ấ</mi><mi>n</mi><mn>10</mn><mi>t</mi><mi>ạ</mi><mn>100</mn><mi>y</mi><mi>ế</mi><mi>n</mi><mi>v</mi><mi>à</mi><mn>4</mn><mi>l</mi><mi>í</mi><mi>t</mi></mrow></math>";
    test("vi", "ClearSpeak", expr, "1 tấn 10 tạ 100 yếnvà 4 lít")?;
    return Ok(());

}

#[test]
fn salt() -> Result<()> {
  let expr = "<math><mi>Na</mi><mi>Cl</mi></math>";
  test_prefs("vi", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "n a, c l")?;
  return Ok(());

}

#[test]
fn water() -> Result<()> {
  let expr = "<math><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi></math>";
  test_prefs("vi", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "h, 2 o")?;
  return Ok(());

}

#[test]
fn carbon() -> Result<()> {
  let expr = "<math><mi>C</mi></math>";     // not enough to trigger recognition
  test_prefs("vi", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "c")?;
  return Ok(());

}

#[test]
fn sulfate() -> Result<()> {
  let expr = "<math><mrow><msup>
          <mrow><mo>[</mo><mi>S</mi><msub><mi>O</mi><mn>4</mn></msub><mo>]</mo></mrow>
          <mrow><mn>2</mn><mo>&#x2212;</mo></mrow>
      </msup></mrow></math>";
  test_prefs("vi", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "mở ngoặc vuông, s, o, 4, đóng ngoặc vuông 2 trừ")?;
  return Ok(());

}

#[test]
fn aluminum_sulfate() -> Result<()> {
  let expr = "<math><mrow><msub><mi>Al</mi><mn>2</mn></msub>
          <msub><mrow><mo>(</mo><mi>S</mi><msub><mi>O</mi><mn>4</mn></msub><mo>)</mo></mrow><mn>3</mn></msub></mrow></math>";
  test_prefs("vi", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "a l, 2; mở ngoặc đơn, s, o, 4, đóng ngoặc đơn 3")?;
  // "tất cả #X lần" phrase is just applied for chemistry case, not for math. "#X" is the sub 3.
  return Ok(());
}

#[test]
fn ethanol_bonds() -> Result<()> {
  let expr = "<math>
          <mrow>
              <mi>C</mi>
              <msub>  <mi>H</mi> <mn>3</mn> </msub>
              <mo>&#x2212;</mo>
              <mi>C</mi>
              <msub>  <mi>H</mi> <mn>2</mn> </msub>
              <mo>&#x2212;</mo>
              <mi>O</mi>
              <mi>H</mi>
          </mrow>
      </math>";
  test_prefs("vi", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "c, h, 3 nối đơn c, h, 2 nối đơn o, h")?;
  return Ok(());

}

#[test]
fn dichlorine_hexoxide() -> Result<()> {
  let expr = "<math><mrow>
      <msup>
        <mrow><mo>[</mo><mi>Cl</mi><msub><mi>O</mi><mn>2</mn></msub><mo>]</mo></mrow>
        <mo>+</mo>
      </msup>
      <msup>
        <mrow><mo>[</mo><mi>Cl</mi><msub><mi>O</mi><mn>4</mn></msub><mo>]</mo></mrow>
        <mo>-</mo>
      </msup>
    </mrow></math>";
  test_prefs("vi", "ClearSpeak", vec![("Verbosity", "Medium")], expr,
             "mở ngoặc vuông, c l, o, 2, đóng ngoặc vuông cộng; mở ngoặc vuông, c l, o, 4, đóng ngoặc vuông trừ")?;
             return Ok(());

}

#[test]
fn ethylene_with_bond() -> Result<()> {
  let expr = "<math><mrow>
          <msub><mi>H</mi><mn>2</mn></msub><mi>C</mi>
          <mo>=</mo>
          <mi>C</mi><msub><mi>H</mi><mn>2</mn></msub>
      </mrow></math>";
  test_prefs("vi", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "h, 2 c, nối đôi c, h, 2")?;
  return Ok(());

}

#[test]
fn ferric_chloride_aq() -> Result<()> {
  let expr = "<math><mrow>
        <mi>Fe</mi>
        <msub><mi>Cl</mi><mn>3</mn></msub>
        <mrow><mo>(</mo><mrow><mi>aq</mi></mrow><mo>)</mo></mrow>
    </mrow></math>";
  test_prefs("vi", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "f e, c l, 3 thể lỏng")?;
  return Ok(());

  }

#[test]
fn ethylene_with_colon_bond() -> Result<()> {
  let expr = "<math><mrow>
          <msub><mi>H</mi><mn>2</mn></msub><mi>C</mi>
          <mo>::</mo>
          <mi>C</mi><msub><mi>H</mi><mn>2</mn></msub>
      </mrow></math>";
  test_prefs("vi", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "h, 2 c, nối đôi c, h, 2")?;
  return Ok(());

}

#[test]
fn mhchem_roman_in_superscript() -> Result<()> {
  let expr = " <math>
      <mrow>
        <mmultiscripts>
          <mi>Fe</mi>
          <none></none>
          <mi>II</mi>
        </mmultiscripts>
        <mo>&#x2063;</mo>
        <mmultiscripts>
          <mi>Fe</mi>
          <none></none>
          <mi data-number='3'>III</mi>
        </mmultiscripts>
        <mo>&#x2063;</mo>
        <mmultiscripts>
          <mi mathvariant='normal' >O</mi>
          <mn>4</mn>
          <none></none>
        </mmultiscripts>
      </mrow>
    </math>";
  test_prefs("vi", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "f hoa e, hóa trị 2 la mã; f hoa e, hóa trị 3 la mã; o hoa, 4")?;
  test_prefs("vi", "ClearSpeak", vec![("Verbosity", "Medium")], expr, "f e, hóa trị 2; f e, hóa trị 3; o, 4")?;
  // when Roman numbers written on superscript at the middle, it should be added prefix text "hóa trị" then + the number
  return Ok(());
}

#[test]
fn overparen() -> Result<()> {
  let expr = r#"<math><mover accent="false"><mrow><mi>A</mi><mi>B</mi></mrow><mo accent="true">&#x23DC;</mo></mover></math>"#;
  test_prefs("vi", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "cung a hoa b hoa")?;
  return Ok(());

}

#[test]
fn unit_after_number() -> Result<()> {
  // PluralForms is empty in vi: an empty map must not stop the unit rule
  let expr = r#"<math><mn>230</mn><mi intent=":unit">V</mi></math>"#;
  test("vi", "ClearSpeak", expr, "230 volt")?;
  return Ok(());
}

#[test]
fn congruence_modulo() -> Result<()> {
  // "a ≡ b (mod n)": "(mod n)" qualifies the whole relation, so no "times" or parens are spoken, and "≡" is "congruent to".
  // AI-generated translation (Claude Opus 5.5) -- needs review by a native speaker.
  let expr = "<math><mn>5</mn><mi>x</mi><mo>+</mo><mn>1</mn><mo>≡</mo><mn>13</mn><mo>(</mo><mi>mod</mi><mn>26</mn><mo>)</mo></math>";
  // NEEDS VERIFICATION
  test("vi", "ClearSpeak", expr, "5 x cộng 1, đồng dư với 13, theo môđun 26")?;
  let not_congruent = "<math><mi>q</mi><mo>≢</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mi>p</mi><mo>)</mo></math>";
  // NEEDS VERIFICATION
  test("vi", "ClearSpeak", not_congruent, "q là không đồng dư với 1, theo môđun p")?;
  return Ok(());
}

/// Purpose: a menclose with only a line on the top and/or bottom is spoken like a bar over and/or under its contents.
#[test]
fn menclose_top_and_bottom_lines() -> Result<()> {
    // NEEDS VERIFICATION by a Vietnamese speaker
    test("vi", "ClearSpeak", "<math><menclose notation='top'><mi>x</mi></menclose></math>",
        "x ngang")?;
    // NEEDS VERIFICATION by a Vietnamese speaker
    test("vi", "ClearSpeak", "<math><menclose notation='bottom'><mfrac><mn>3</mn><mn>2</mn></mfrac></menclose></math>",
        "3 phần hai đáy")?;
    // NEEDS VERIFICATION by a Vietnamese speaker
    test("vi", "ClearSpeak", "<math><menclose notation='top bottom'><mfrac><mn>3</mn><mn>2</mn></mfrac></menclose></math>",
        "3 phần hai đáy và dòng ngang")?;
    return Ok(());
}

/// dy/dx, d/dx y, and the same with "∂" are derivatives. The words are in "Phrases" in definitions.yaml.
/// With a "+" after the fraction, there is nothing to differentiate, so it is just a fraction.
#[test]
fn leibniz_derivatives() -> Result<()> {
    let first = "<math><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>";
    test("vi", "SimpleSpeak", first, "đạo hàm của y theo x")?;
    let second = "<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test("vi", "SimpleSpeak", second, "đạo hàm cấp 2 của y theo x")?;
    let fifth = "<math><mfrac><mrow><msup><mi>d</mi><mn>5</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>5</mn></msup></mrow></mfrac></math>";
    test("vi", "SimpleSpeak", fifth, "đạo hàm cấp 5 của y theo x")?;
    let nth = "<math><mfrac><msup><mi>d</mi><mi>n</mi></msup><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("vi", "SimpleSpeak", nth, "đạo hàm cấp n của y theo x")?;
    let partial_first = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mi>y</mi></math>";
    test("vi", "SimpleSpeak", partial_first, "đạo hàm riêng của y theo x")?;
    let partial_second = "<math><mfrac><mrow><msup><mo>∂</mo><mn>2</mn></msup><mi>y</mi></mrow><mrow><mo>∂</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>";
    test("vi", "SimpleSpeak", partial_second, "đạo hàm riêng cấp 2 của y theo x")?;
    let partial_nth = "<math><mfrac><msup><mo>∂</mo><mi>n</mi></msup><mrow><mo>∂</mo><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("vi", "SimpleSpeak", partial_nth, "đạo hàm riêng cấp n của y theo x")?;
    let plus = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mo>+</mo><mi>y</mi></math>";
    test("vi", "SimpleSpeak", plus, "phân số, đạo hàm riêng trên, đạo hàm riêng x, hết phân số; cộng y")?;
    return Ok(());
}
