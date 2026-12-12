// These tests have the braille and MathML of the tests with the same names in tests/braille/Nemeth/chemistry.rs.
// `tests/from_braille_expected.rs` checks that they stay the same.
// Never change the MathML to what the parser gives. If braille can't show a difference, put an
// `// equivalent:` comment with the reason before the MathML.
#![allow(non_snake_case)]

use crate::common::*;
use anyhow::Result;

#[test]
fn bond_2_1() -> Result<()> {
    let expr = r#"<math><mi mathvariant="normal">H</mi><mo>-</mo><mi>Be</mi><mo>-</mo><mi mathvariant="normal">H</mi></math>"#;
    test_from_braille("Nemeth", expr, "⠠⠓⠸⠒⠻⠠⠃⠑⠸⠒⠻⠠⠓")?;
    return Ok(());
}

#[test]
fn bond_2_2() -> Result<()> {
    let expr = r#"<math><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">C</mi><mo>=</mo>
                        <msub><mi>CH</mi><mn>2</mn></msub></math>"#;
    test_from_braille("Nemeth", expr, "⠠⠓⠆⠠⠉⠸⠶⠻⠠⠉⠠⠓⠆")?;
    return Ok(());
}

#[test]
fn bond_2_2_mhchem() -> Result<()> {
    let expr = r#"<math>
    <mrow data-mjx-texclass="ORD">
      <mi mathvariant="normal">H</mi>
      <msub>
        <mpadded width="0">
          <mphantom>
            <mi>A</mi>
          </mphantom>
        </mpadded>
        <mpadded height="0">
          <mn>2</mn>
        </mpadded>
      </msub>
      <mi mathvariant="normal">C</mi>
      <mo>=</mo>
      <mi data-mjx-auto-op="false">CH</mi>
      <msub>
        <mpadded width="0">
          <mphantom>
            <mi>A</mi>
          </mphantom>
        </mpadded>
        <mpadded height="0">
          <mn>2</mn>
        </mpadded>
      </msub>
    </mrow>
  </math>"#;
    test_from_braille("Nemeth", expr, "⠠⠓⠆⠠⠉⠸⠶⠻⠠⠉⠠⠓⠆")?;
    return Ok(());
}

#[test]
fn bond_2_3() -> Result<()> {
    let expr = r#"<math><mi mathvariant="normal">H</mi><mo>-</mo><mi mathvariant="normal">C</mi><mo>&#x2261;</mo>
                        <mi mathvariant="normal">C</mi><mo>-</mo><mi mathvariant="normal">H</mi></math>"#;
    test_from_braille("Nemeth", expr, "⠠⠓⠸⠒⠻⠠⠉⠸⠿⠻⠠⠉⠸⠒⠻⠠⠓")?;
    return Ok(());
}

#[test]
fn bond_2_5() -> Result<()> {
    let expr = r#"<math><mi>Fe</mi><mo>+</mo><msub><mi>Cl</mi><mn>2</mn></msub><mo>&#xA0;</mo><mo>=</mo>
                            <msub><mi>FeCl</mi><mn>3</mn></msub></math>"#;
    test_from_braille("Nemeth", expr, "⠠⠋⠑⠬⠠⠉⠇⠆⠀⠨⠅⠀⠠⠋⠑⠠⠉⠇⠒")?;
    return Ok(());
}

#[test]
fn arrow_bond_sec_2_2_2_c() -> Result<()> {
    let expr = r#"<math><mn>2</mn><mi>Na</mi><mo>+</mo><msub><mi>Cl</mi><mn>2</mn></msub><mo>&#x2192;</mo>
                            <mn>2</mn><mi>NaCl</mi></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠆⠠⠝⠁⠬⠠⠉⠇⠆⠀⠫⠕⠀⠼⠆⠠⠝⠁⠠⠉⠇")?;
    return Ok(());
}

#[test]
fn arrow_bond_sec_2_2_2_d() -> Result<()> {
    let expr = r#"<math>
         <msub><mi>RNH</mi><mn>2</mn></msub><mo>+</mo><mi>RX</mi><mo>&#x2192;</mo>
         <msub><mi mathvariant="normal">R</mi><mn>2</mn></msub>
            <msup><msub><mi>NH</mi><mn>2</mn></msub><mo>+</mo></msup><msup><mi mathvariant="normal">X</mi><mo>-</mo></msup></math>"#;
    test_from_braille("Nemeth", expr, "⠠⠗⠠⠝⠠⠓⠆⠬⠠⠗⠠⠭⠀⠫⠕⠀⠠⠗⠆⠠⠝⠠⠓⠆⠐⠘⠬⠐⠠⠭⠘⠤")?;
    return Ok(());
}

#[test]
fn arrow_bond_sec_2_2_2_d_mhchem() -> Result<()> {
    // equivalent: the output test has the + on just H2. The braille is the same as when it is on all of NH2, as in arrow_bond_sec_2_2_2_d.
    let expr = r#"<math>
         <msub><mi>RNH</mi><mn>2</mn></msub><mo>+</mo><mi>RX</mi><mo>&#x2192;</mo>
         <msub><mi mathvariant="normal">R</mi><mn>2</mn></msub>
            <msup><msub><mi>NH</mi><mn>2</mn></msub><mo>+</mo></msup><msup><mi mathvariant="normal">X</mi><mo>-</mo></msup></math>"#;
    test_from_braille("Nemeth", expr, "⠠⠗⠠⠝⠠⠓⠆⠬⠠⠗⠠⠭⠀⠫⠕⠀⠠⠗⠆⠠⠝⠠⠓⠆⠐⠘⠬⠐⠠⠭⠘⠤")?;
    return Ok(());
}

#[test]
fn lewis_2_20() -> Result<()> {
    let expr = r#"<math><msub><mi>HO</mi><mn>2</mn></msub><mo>+</mo><mi>NO</mi><mo>&#x2192;</mo>
                            <msub><mi>NO</mi><mn>2</mn></msub><mo>+</mo><mo>&#x2022;</mo><mi>OH</mi></math>"#;
    test_from_braille("Nemeth", expr, "⠠⠓⠠⠕⠆⠬⠠⠝⠠⠕⠀⠫⠕⠀⠠⠝⠠⠕⠆⠬⠡⠠⠕⠠⠓")?;
    return Ok(());
}

#[test]
fn lewis_2_21() -> Result<()> {
    // equivalent: the output test has the electron dots as superscripts. The braille for them has no level indicator.
    let expr = "<math><mi>R</mi><mo>•</mo><mo>+</mo><mo>•</mo><msub><mi>CH</mi><mn>3</mn></msub><mo>→</mo><msub><mi>RCH</mi><mn>3</mn></msub></math>";
    test_from_braille("Nemeth", expr, "⠠⠗⠡⠬⠡⠠⠉⠠⠓⠒⠀⠫⠕⠀⠠⠗⠠⠉⠠⠓⠒")?;
    return Ok(());
}

#[test]
fn lewis_2_22() -> Result<()> {
    // equivalent: the output test has the electron dot as a superscript. The braille for it has no level indicator.
    let expr = "<math><mrow><mo>[</mo><mi>C</mi><msub><mi>H</mi><mn>3</mn></msub><mo>]</mo></mrow><mo>•</mo></math>";
    test_from_braille("Nemeth", expr, "⠈⠷⠠⠉⠠⠓⠒⠈⠾⠡")?;
    return Ok(());
}

#[test]
fn dots_2_37_a() -> Result<()> {
    // equivalent: the output test has three `:`. The braille for the three pairs of electrons is the same as in dots_2_37_b, which has `⋮⋮`.
    let expr = r#"<math><mo>:</mo><mi mathvariant="normal">N</mi><mo>&#x22EE;</mo><mo>&#x22EE;</mo><mi mathvariant="normal">N</mi><mo>:</mo></math>"#;
    test_from_braille("Nemeth", expr, "⠹⠠⠝⠨⠹⠠⠝⠹")?;
    return Ok(());
}

#[test]
fn dots_2_37_b() -> Result<()> {
    let expr = r#"<math><mi mathvariant="normal">H</mi><mo>:</mo><mi mathvariant="normal">C</mi>
                    <mo>&#x22EE;</mo><mo>&#x22EE;</mo>
                    <mi mathvariant="normal">C</mi><mo>:</mo><mi mathvariant="normal">H</mi></math>"#;
    test_from_braille("Nemeth", expr, "⠠⠓⠹⠠⠉⠨⠹⠠⠉⠹⠠⠓")?;
    return Ok(());
}

#[test]
fn yields_3_1() -> Result<()> {
    let expr = r#"<math><msub><mi>CH</mi><mn>4</mn></msub><mo>(</mo><mi mathvariant="normal">g</mi><mo>)</mo><mo>+</mo>
                <mn>2</mn><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>(</mo><mi mathvariant="normal">g</mi><mo>)</mo>
                <mo>&#x2192;</mo>
                <msub><mi>CO</mi><mn>2</mn></msub><mo>(</mo><mi mathvariant="normal">g</mi><mo>)</mo><mo>+</mo>
                <mn>2</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi><mo>(</mo><mi mathvariant="normal">g</mi><mo>)</mo></math>"#;
    test_from_braille("Nemeth", expr, "⠠⠉⠠⠓⠲⠷⠛⠾⠬⠆⠠⠕⠆⠷⠛⠾⠀⠫⠕⠀⠠⠉⠠⠕⠆⠷⠛⠾⠬⠆⠠⠓⠆⠠⠕⠷⠛⠾")?;
    return Ok(());
}

#[test]
fn reverse_3_2() -> Result<()> {
    let expr = r#"<math><msub><mi mathvariant="normal">N</mi><mn>2</mn></msub><mo>+</mo>
                    <mn>3</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mo>&#x2190;</mo>
                    <mn>2</mn><msub><mi>NH</mi><mn>3</mn></msub></math>"#;
    test_from_braille("Nemeth", expr, "⠠⠝⠆⠬⠒⠠⠓⠆⠀⠫⠪⠒⠒⠀⠼⠆⠠⠝⠠⠓⠒")?;
    return Ok(());
}

#[test]
fn reaction_arrow_3_9() -> Result<()> {
    let expr = r#"<math><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mo>(</mo><mi mathvariant="normal">g</mi><mo>)</mo><mo>+</mo>
                <msub><mi mathvariant="normal">I</mi><mn>2</mn></msub><mo>(</mo><mi mathvariant="normal">g</mi><mo>)</mo><mo>&#x21CC;</mo>
                <mn>2</mn><mi>HI</mi><mo>(</mo><mi mathvariant="normal">g</mi><mo>)</mo></math>"#;
    test_from_braille("Nemeth", expr, "⠠⠓⠆⠷⠛⠾⠬⠠⠊⠆⠷⠛⠾⠀⠫⠒⠕⠫⠪⠒⠀⠼⠆⠠⠓⠠⠊⠷⠛⠾")?;
    return Ok(());
}

#[test]
fn reaction_arrow_3_13() -> Result<()> {
    let expr = r#"<math><msub><mi mathvariant="normal">H</mi><mn>3</mn></msub><mi mathvariant="normal">C</mi><mo>-</mo>
            <mi mathvariant="normal">C</mi><mo>≡</mo>
            <msup><mi mathvariant="normal">C</mi><mo>-</mo></msup><msup><mi>Na</mi><mo>+</mo>
            </msup><mo>+</mo><msub><mi>NH</mi><mn>3</mn></msub><mo>⥃</mo>
            <msub><mi mathvariant="normal">H</mi><mn>3</mn></msub><mi mathvariant="normal">C</mi><mo>-</mo>
            <mi mathvariant="normal">C</mi><mo>≡</mo><mi mathvariant="normal">C</mi><mo>-</mo>
            <mi mathvariant="normal">H</mi><mo>+</mo>
            <msup><mi>Na</mi><mo>+</mo></msup><msup><msub><mi>NH</mi><mn>2</mn></msub><mo>-</mo></msup></math>"#;
    test_from_braille("Nemeth", expr, "⠠⠓⠒⠠⠉⠸⠒⠻⠠⠉⠸⠿⠻⠠⠉⠘⠤⠐⠠⠝⠁⠘⠬⠐⠬⠠⠝⠠⠓⠒⠀⠫⠪⠒⠒⠫⠒⠕⠀⠠⠓⠒⠠⠉⠸⠒⠻⠠⠉⠸⠿⠻⠠⠉⠸⠒⠻⠠⠓⠬⠠⠝⠁⠘⠬⠐⠠⠝⠠⠓⠆⠐⠘⠤")?;
    return Ok(());
}

#[test]
fn reaction_arrow_3_14_a() -> Result<()> {
    let expr = "<math intent=':chemical-equation'><mi mathvariant=\"normal\">R</mi><mo>⥂</mo><mi mathvariant=\"normal\">P</mi></math>";
    test_from_braille("Nemeth", expr, "⠠⠗⠀⠫⠒⠒⠕⠫⠪⠒⠀⠠⠏")?;
    Ok(())
}

#[test]
fn reaction_arrow_3_14_b() -> Result<()> {
    let expr = "<math intent=':chemical-equation'><mi mathvariant=\"normal\">R</mi><mo>⥄</mo><mi mathvariant=\"normal\">P</mi></math>";
    test_from_braille("Nemeth", expr, "⠠⠗⠀⠫⠒⠕⠫⠪⠒⠒⠀⠠⠏")?;
    Ok(())
}

#[test]
fn arrow_3_36() -> Result<()> {
    let expr = r#"<math><mn>2</mn><mi>Al</mi><mo>+</mo><mn>2</mn><mi>NaOH</mi><mo>+</mo>
                <mn>2</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi><mo>&#x2192;</mo>
                <msub><mi>Na</mi><mn>2</mn></msub><msub><mi>Al</mi><mn>2</mn></msub><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mo>+</mo>
                <mn>3</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mo>↑</mo></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠆⠠⠁⠇⠬⠆⠠⠝⠁⠠⠕⠠⠓⠬⠆⠠⠓⠆⠠⠕⠀⠫⠕⠀⠠⠝⠁⠆⠠⠁⠇⠆⠠⠕⠲⠬⠒⠠⠓⠆⠫⠣")?;
    return Ok(());
}

#[test]
fn arrow_3_37() -> Result<()> {
    let expr = r#"<math><mi>Ca</mi><msub><mrow><mo>(</mo><msub><mi>HCO</mi><mn>3</mn></msub><mo>)</mo></mrow><mn>2</mn></msub><mo>+</mo>
            <mi>Ca</mi><msub><mrow><mo>(</mo><mi>OH</mi><mo>)</mo></mrow><mn>2</mn></msub><mo>&#x2192;</mo>
            <mn>2</mn><msub><mi>CaCO</mi><mn>3</mn></msub><mo>&#x2193;</mo><mo>+</mo>
            <mn>2</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi></math>"#;
    test_from_braille("Nemeth", expr, "⠠⠉⠁⠷⠠⠓⠠⠉⠠⠕⠒⠾⠰⠆⠐⠬⠠⠉⠁⠷⠠⠕⠠⠓⠾⠰⠆⠀⠫⠕⠀⠼⠆⠠⠉⠁⠠⠉⠠⠕⠒⠫⠩⠀⠬⠆⠠⠓⠆⠠⠕")?;
    return Ok(());
}

#[test]
fn dot_4_5() -> Result<()> {
    // equivalent: the same MathML with an mrow for each pair of brackets. Without them, canonicalization pairs the wrong brackets.
    let expr = "<math><msub><mi>K</mi><mn>1</mn></msub><mrow><mo>[</mo><mi>P</mi><msub><mi>Cl</mi><mn>5</mn></msub><mo>]</mo></mrow><mo>=</mo><msub><mi>K</mi><mn>2</mn></msub><mrow><mo>[</mo><mi>P</mi><msub><mi>Cl</mi><mn>3</mn></msub><mo>]</mo></mrow><mo>·</mo><mrow><mo>[</mo><msub><mi>Cl</mi><mn>2</mn></msub><mo>]</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠠⠅⠂⠈⠷⠠⠏⠠⠉⠇⠢⠈⠾⠀⠨⠅⠀⠠⠅⠆⠈⠷⠠⠏⠠⠉⠇⠒⠈⠾⠡⠈⠷⠠⠉⠇⠆⠈⠾")?;
    return Ok(());
}

#[test]
fn charge_5_1_c() -> Result<()> {
    let expr = r#"<math><mn>2</mn><mi>Al</mi><mo>&#x2192;</mo>
                <mn>2</mn><msup><mi>Al</mi><mrow><mn>3</mn><mo>+</mo></mrow></msup><mo>+</mo>
                <mn>6</mn><msup><mi mathvariant="normal">e</mi><mo>-</mo></msup></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠆⠠⠁⠇⠀⠫⠕⠀⠼⠆⠠⠁⠇⠘⠒⠬⠐⠬⠖⠑⠘⠤")?;
    return Ok(());
}

#[test]
fn charge_5_3_a() -> Result<()> {
    // equivalent: the output test has two minus signs. The braille has a 2 and one minus sign.
    let expr = "<math><msup><mrow><mi>H</mi><mi>P</mi><msub><mi>O</mi><mn>4</mn></msub></mrow><mrow><mn>2</mn><mo>-</mo></mrow></msup></math>";
    test_from_braille("Nemeth", expr, "⠠⠓⠠⠏⠠⠕⠲⠐⠘⠆⠤")?;
    return Ok(());
}

#[test]
fn charge_5_3_b() -> Result<()> {
    // equivalent: the output test has two plus signs. The braille has a 2 and one plus sign.
    let expr = "<math><msup><mmultiscripts><mi>He</mi><mprescripts/><mn>2</mn><mn>4</mn></mmultiscripts><mrow><mn>2</mn><mo>+</mo></mrow></msup></math>";
    test_from_braille("Nemeth", expr, "⠰⠆⠘⠲⠐⠠⠓⠑⠘⠆⠬")?;
    return Ok(());
}

#[test]
fn simultaneious_scripts_5_8_b() -> Result<()> {
    let expr = r#"<math><msubsup><mi>SO</mi><mn>4</mn><mrow><mn>2</mn><mo>-</mo></mrow></msubsup></math>"#;
    test_from_braille("Nemeth", expr, "⠠⠎⠠⠕⠲⠘⠆⠤")?;
    return Ok(());
}

#[test]
fn staggered_scripts_5_9_a() -> Result<()> {
    let expr = "<math><mn>5</mn><msub><mi mathvariant=\"normal\">C</mi><mn>2</mn></msub> <msup><msub><mi mathvariant=\"normal\">O</mi><mn>4</mn></msub><mrow><mn>2</mn><mo>-</mo></mrow></msup> <mo>(</mo><mi>a</mi><mi>q</mi><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠢⠠⠉⠆⠠⠕⠲⠐⠘⠆⠤⠐⠷⠁⠟⠾")?;
    Ok(())
}

#[test]
fn staggered_scripts_5_9_b() -> Result<()> {
    let expr = r#"<math><msup><msub><mrow><mo>(</mo><msub><mi>SiO</mi><mn>3</mn></msub><mo>)</mo></mrow>
                    <mi>n</mi></msub>
                    <mrow><mn>2</mn><mi>n</mi><mo>-</mo></mrow></msup></math>"#;
    test_from_braille("Nemeth", expr, "⠷⠠⠎⠊⠠⠕⠒⠾⠰⠝⠐⠘⠆⠝⠤")?;
    return Ok(());
}

#[test]
fn state_5_10() -> Result<()> {
    // equivalent: the output test has the increment sign, which has the same cells as the Greek letter. It has the scripts on
    // ΔH, but braille doesn't group it. The scripts could be on H.
    let expr = "<math><mi>Δ</mi><msubsup><mi>H</mi><mrow><mo>(</mo><mi>reaction</mi><mo>)</mo></mrow><mo>°</mo></msubsup></math>";
    test_from_braille("Nemeth", expr, "⠨⠠⠙⠠⠓⠘⠨⠡⠰⠷⠗⠑⠁⠉⠞⠊⠕⠝⠾")?;
    return Ok(());
}

#[test]
fn state_as_subscript_5_13() -> Result<()> {
    // equivalent: the output test has the state as a subscript. The braille has it on the baseline.
    let expr = "<math><msup><mi>Sn</mi><mrow><mn>2</mn><mo>+</mo></mrow></msup><mrow><mo>(</mo><mi>aq</mi><mo>)</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠠⠎⠝⠘⠆⠬⠐⠷⠁⠟⠾")?;
    return Ok(());
}

#[test]
fn prescripts_5_14() -> Result<()> {
    let expr = r#"<math><mmultiscripts><mi>Es</mi><mprescripts/><mn>99</mn><mn>254</mn></mmultiscripts><mo>+</mo>
                <mmultiscripts><mi>He</mi><mprescripts/><mn>2</mn><mn>4</mn></mmultiscripts><mo>&#x2192;</mo>
                <mmultiscripts><mi>Md</mi><mprescripts/><mn>101</mn><mn>256</mn></mmultiscripts><mo>+</mo>
                <mn>2</mn><mmultiscripts><mi>n</mi><mprescripts/><mn>0</mn><mn>1</mn></mmultiscripts></math>"#;
    test_from_braille("Nemeth", expr, "⠰⠔⠔⠘⠆⠢⠲⠐⠠⠑⠎⠬⠰⠆⠘⠲⠐⠠⠓⠑⠀⠫⠕⠀⠰⠂⠴⠂⠘⠆⠢⠖⠐⠠⠍⠙⠬⠆⠰⠴⠘⠂⠐⠝")?;
    return Ok(());
}
