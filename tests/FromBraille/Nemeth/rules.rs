// These tests have the braille and MathML of the tests with the same names in tests/braille/Nemeth/rules.rs.
// `tests/from_braille_expected.rs` checks that they stay the same.
// Never change the MathML to what the parser gives. If braille can't show a difference, put an
// `// equivalent:` comment with the reason before the MathML.
#![allow(non_snake_case)]

use crate::common::*;
use anyhow::Result;

#[test]
fn num_indicator_9_a_1() -> Result<()> {
    let expr = "<math><mn>27</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠆⠶")?;
    Ok(())
}

#[test]
fn num_indicator_3_15() -> Result<()> {
    let expr = "<math><mrow><mi>y</mi><mo>=</mo><mrow><mn>2</mn><mo>&#x2062;</mo><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow></mrow></mrow></math>";
    test_from_braille("Nemeth", expr, "⠽⠀⠨⠅⠀⠼⠆⠎⠊⠝⠀⠭")?;
    Ok(())
}

#[test]
fn num_indicator_3_19() -> Result<()> {
    let expr = "<math><mrow><mi>sin</mi><mo>&#x2061;</mo><mn>1</mn></mrow></math>";
    test_from_braille("Nemeth", expr, "⠎⠊⠝⠀⠼⠂")?;
    Ok(())
}

#[test]
fn num_indicator_3_23() -> Result<()> {
    let expr = "<math><mrow><mo>∠</mo><mn>1</mn></mrow></math>";
    test_from_braille("Nemeth", expr, "⠫⠪⠀⠼⠂")?;
    Ok(())
}

#[test]
fn num_indicator_3_11() -> Result<()> {
    let expr = "<math><mo>-</mo><mn>1</mn></math>";
    test_from_braille("Nemeth", expr, "⠤⠼⠂")?;
    Ok(())
}

#[test]
fn num_indicator_3_12() -> Result<()> {
    let expr = "<math><mo>-</mo><mn>.3</mn></math>";
    test_from_braille("Nemeth", expr, "⠤⠼⠨⠒")?;
    Ok(())
}

#[test]
fn num_indicator_quote_9_b_1() -> Result<()> {
    // equivalent: the quotation marks are separate in the output test. The braille is the same as for num_indicator_quote_9_b_1_mtext, and quoted text is one mtext there and in eli_nemeth_UEB_rule_book_4_11_1.
    let expr = "<math><mtext displaystyle='true'>&#x201C;3 dogs&#x201D;</mtext></math>";
    test_from_braille("Nemeth", expr, "⠦⠼⠒⠀⠙⠕⠛⠎⠴")?;
    return Ok(());
}

#[test]
fn num_indicator_quote_9_b_1_mtext() -> Result<()> {
    let expr = "<math><mtext displaystyle='true'>&#x201C;3 dogs&#x201D;</mtext></math>";
    test_from_braille("Nemeth", expr, "⠦⠼⠒⠀⠙⠕⠛⠎⠴")?;
    return Ok(());
}

#[test]
fn num_indicator_quote_9_b_4() -> Result<()> {
    let expr = "<math><mrow><mo>“</mo><mrow><mo>-</mo><mn>4</mn></mrow></mrow></math>";
    test_from_braille("Nemeth", expr, "⠦⠤⠼⠲")?;
    Ok(())
}

#[test]
fn num_indicator_matrix_9_c_1_linear() -> Result<()> {
    let expr = "<math><mo>|</mo><mtable> <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr> <mtr><mtd><mo>-</mo><mn>3</mn></mtd><mtd><mo>-</mo><mn>4</mn></mtd></mtr> </mtable><mo>|</mo></math>";
    test_from_braille("Nemeth", expr, "⠠⠳⠼⠂⠀⠼⠆⠀⣍⠤⠒⠀⠤⠼⠲⠠⠳")?;
    Ok(())
}

#[test]
fn num_indicator_3_35() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>#</mo><mn>4</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠒⠨⠼⠼⠲")?;
    return Ok(());
}

#[test]
fn num_indicator_3_36() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>∗<!-- ∗ --></mo><mn>4</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠒⠈⠼⠼⠲")?;
    return Ok(());
}

#[test]
fn num_indicator_3_37() -> Result<()> {
    let expr = "<math><mn mathvariant='bold'>0</mn></math>";
    test_from_braille("Nemeth", expr, "⠸⠼⠴")?;
    return Ok(());
}

#[test]
fn num_indicator_9_e_5() -> Result<()> {
    let expr = "<math><mn>𝟒𝟑56</mn></math>";
    test_from_braille("Nemeth", expr, "⠸⠼⠲⠒⠼⠢⠖")?;
    return Ok(());
}

#[test]
fn num_indicator_3_41() -> Result<()> {
    let expr = "<math><mn>⑤</mn></math>";
    test_from_braille("Nemeth", expr, "⠫⠉⠸⠫⠼⠢⠻")?;
    return Ok(());
}

#[test]
fn num_indicator_9_f_1() -> Result<()> {
    // equivalent: all of it is one mtext in the output test. Braille does not show that.
    let expr = "<math><mn>1</mn><mo>-</mo><mtext>to</mtext><mo>-</mo><mn>1</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠤⠞⠕⠤⠼⠂")?;
    return Ok(());
}

#[test]
fn non_list_10_4() -> Result<()> {
    let expr = "<math><mo>(</mo><mn>1</mn><mo>,</mo><mn>2</mn><mo>,</mo><mtext>and&#xA0;</mtext><mn>3</mn><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠂⠠⠀⠼⠆⠠⠀⠁⠝⠙⠀⠼⠒⠾")?;
    return Ok(());
}

#[test]
fn list_10_6_1() -> Result<()> {
    let expr = "<math><mrow><mn>1</mn><mo>,</mo><mi>i</mi><mo>,</mo><mrow><mo>−</mo><mn>1</mn></mrow><mo>,</mo><mrow><mo>−</mo><mi>i</mi></mrow></mrow></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠠⠀⠰⠊⠠⠀⠤⠼⠂⠠⠀⠤⠊")?;
    Ok(())
}

#[test]
fn list_10_6_8() -> Result<()> {
    let expr = "<math>
        <mo>[</mo>
        <mrow><mo>&#x2220;</mo><mn>1</mn><mo>&#x00B0;</mo><mo>,</mo><mi>sin</mi><mn>1</mn><mo>&#x00B0;</mo></mrow>			<mo>]</mo>
    </math>";
    test_from_braille("Nemeth", expr, "⠈⠷⠫⠪⠀⠼⠂⠘⠨⠡⠠⠀⠎⠊⠝⠀⠼⠂⠘⠨⠡⠐⠈⠾")?;
    return Ok(());
}

#[test]
fn list_3_83() -> Result<()> {
    let expr = "<math><mo>(</mo>
          <mrow><mi>x</mi><mo>=</mo><mn>1</mn><mo>,</mo><mn>2</mn><mo>,</mo><mn>…</mn><mo>,</mo><mn>10</mn></mrow>
        <mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠭⠀⠨⠅⠀⠼⠂⠠⠀⠼⠆⠠⠀⠄⠄⠄⠠⠀⠼⠂⠴⠾")?;
    return Ok(());
}

#[test]
fn list_10_6_14() -> Result<()> {
    let expr = "<math><mfenced><mrow><mn>1</mn><mo>,</mo><mn>2</mn><mo>,</mo><mn>3</mn></mrow></mfenced></math>";
    test_from_braille("Nemeth", expr, "⠷⠂⠠⠀⠆⠠⠀⠒⠾")?;
    Ok(())
}

#[test]
fn list_num_ind_3_65() -> Result<()> {
    let expr = "<math><mo>[</mo><mn>0</mn><mo>,</mo><mn>1</mn><mo>]</mo></math>";
    test_from_braille("Nemeth", expr, "⠈⠷⠴⠠⠀⠂⠈⠾")?;
    Ok(())
}

#[test]
fn list_num_ind_3_66() -> Result<()> {
    let expr = "<math><mo>(</mo><mo>-</mo><mn>1</mn><mo>,</mo><mo>-</mo><mn>2</mn><mo>,</mo><mo>-</mo><mn>3</mn><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠤⠂⠠⠀⠤⠆⠠⠀⠤⠒⠾")?;
    Ok(())
}

#[test]
fn list_num_ind_3_67() -> Result<()> {
    let expr = "<math><mo>(</mo><mn>1</mn><mo>+</mo><mi>h</mi><mo>,</mo><mn>2</mn><mo>+</mo><mi>k</mi><mo>,</mo><mn>0</mn><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠂⠬⠓⠠⠀⠆⠬⠅⠠⠀⠴⠾")?;
    Ok(())
}

#[test]
fn list_num_ind_3_68() -> Result<()> {
    let expr = "<math><mfenced><mrow><mn>0</mn><mo>,</mo><mrow><mo>−</mo><mn>1</mn></mrow><mo>,</mo><mrow><mo>±</mo><mn>2</mn></mrow></mrow></mfenced></math>";
    test_from_braille("Nemeth", expr, "⠷⠴⠠⠀⠤⠂⠠⠀⠬⠤⠆⠾")?;
    Ok(())
}

#[test]
fn list_num_ind_3_69() -> Result<()> {
    // equivalent: the degree sign is on the baseline in the output test. The braille has it as a superscript.
    let expr = "<math><mrow><mo>(</mo><mn>2</mn><mi>sin</mi><msup><mn>30</mn><mo>°</mo></msup><mo>,</mo><mn>3</mn><mi>cos</mi><msup><mn>60</mn><mo>°</mo></msup><mo>)</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠷⠆⠎⠊⠝⠀⠼⠒⠴⠘⠨⠡⠠⠀⠒⠉⠕⠎⠀⠼⠖⠴⠘⠨⠡⠐⠾")?;
    return Ok(());
}

#[test]
fn lesson_11_35_1() -> Result<()> {
    let expr = "<math><mrow><mrow><mo>(</mo><mrow><mo>∠</mo><mn>1</mn><mo>,</mo><mo>∠</mo><mn>2</mn><mo>,</mo><mo>∠</mo><mn>3</mn></mrow><mo>)</mo></mrow></mrow></math>";
    test_from_braille("Nemeth", expr, "⠷⠫⠪⠀⠼⠂⠠⠀⠫⠪⠀⠼⠆⠠⠀⠫⠪⠀⠼⠒⠾")?;
    Ok(())
}

#[test]
fn list_num_ind_3_71() -> Result<()> {
    let expr = "<math><mo>(</mo><mi>x</mi><mo>,</mo><mn>7</mn><mo>,</mo><mn mathvariant='bold'>8</mn><mo>,</mo><mi>y</mi><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠭⠠⠀⠶⠠⠀⠸⠼⠦⠠⠀⠽⠾")?;
    return Ok(());
}

#[test]
fn list_num_ind_3_61() -> Result<()> {
    let expr = "<math><mi>&#x3C0;</mi><mo>=</mo><mn>3</mn><mo>.</mo><mn>14159</mn><mo>&#xA0;</mo><mn>26535</mn><mo>&#x2026;</mo></math>";
    test_from_braille("Nemeth", expr, "⠨⠏⠀⠨⠅⠀⠼⠒⠨⠂⠲⠂⠢⠔⠀⠆⠖⠢⠒⠢⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn list_num_ind_11_d_1() -> Result<()> {
    let expr = "<math><mrow><mn>65</mn><mo>-</mo><mn>75</mn></mrow></math>";
    test_from_braille("Nemeth", expr, "⠼⠖⠢⠤⠶⠢")?;
    Ok(())
}

#[test]
fn list_num_ind_11_d_2() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>:</mo><mn>30</mn><mo>&#x2212;</mo><mn>4</mn><mo>:</mo><mn>45</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠒⠸⠒⠼⠒⠴⠤⠲⠸⠒⠼⠲⠢")?;
    Ok(())
}

#[test]
fn no_num_ind_3_52() -> Result<()> {
    let expr = "<math><mrow><mi>r</mi><mn>5</mn></mrow></math>";
    test_from_braille("Nemeth", expr, "⠗⠐⠢")?;
    return Ok(());
}

#[test]
fn cap_roman_numeral_3_96() -> Result<()> {
    let expr = "<math><mtext>VII</mtext><mo>+</mo><mtext>V</mtext><mo>=</mo><mtext>XII</mtext></math>";
    test_from_braille("Nemeth", expr, "⠠⠠⠧⠊⠊⠬⠠⠧⠀⠨⠅⠀⠠⠠⠭⠊⠊")?;
    Ok(())
}

#[test]
fn lower_roman_numeral_3_104() -> Result<()> {
    let expr = "<math><mtext>vi</mtext><mo>+</mo><mtext>iv</mtext><mo>=</mo><mtext>x</mtext></math>";
    test_from_braille("Nemeth", expr, "⠧⠊⠬⠊⠧⠀⠨⠅⠀⠭")?;
    Ok(())
}

#[test]
fn cap_5_4() -> Result<()> {
    let expr = "<math><mo>&#x25B3;</mo><mo>&#xA0;</mo><mi>A</mi><mi>B</mi><mi>C</mi></math>";
    test_from_braille("Nemeth", expr, "⠫⠞⠀⠠⠁⠠⠃⠠⠉")?;
    Ok(())
}

#[test]
fn greek_6_1() -> Result<()> {
    let expr = "<math><mi>α</mi></math>";
    test_from_braille("Nemeth", expr, "⠨⠁")?;
    Ok(())
}

#[test]
fn german_5_1() -> Result<()> {
    let expr = "<math><mi>𝔄</mi></math>";
    test_from_braille("Nemeth", expr, "⠸⠠⠁")?;
    Ok(())
}

#[test]
fn hebrew_6_3() -> Result<()> {
    let expr = "<math><msub><mi>ℵ</mi><mn>0</mn></msub></math>";
    test_from_braille("Nemeth", expr, "⠠⠠⠁⠴")?;
    Ok(())
}

#[test]
fn russian_24_a_10() -> Result<()> {
    let expr = "<math><mi>А</mi></math>";
    test_from_braille("Nemeth", expr, "⠈⠈⠠⠁")?;
    Ok(())
}

#[test]
fn greek_6_6_together() -> Result<()> {
    let expr = "<math><mi>α</mi><mi>β</mi></math>";
    test_from_braille("Nemeth", expr, "⠨⠁⠨⠃")?;
    return Ok(());
}

#[test]
fn greek_6_6() -> Result<()> {
    let expr = "<math><mi>α</mi><mi>β</mi></math>";
    test_from_braille("Nemeth", expr, "⠨⠁⠨⠃")?;
    Ok(())
}

#[test]
fn eli_nemeth_UEB_rule_book_4_11_1() -> Result<()> {
    let expr = "<math>
            <mtext>p</mtext><mtext>&#xA0;</mtext>
            <mtext>D</mtext><mtext>&#xA0;</mtext>
            <mtext>z</mtext><mtext>&#xA0;</mtext>
            <mtext>R</mtext><mtext>&#xA0;</mtext>
            <mtext>x</mtext><mo>,</mo><mtext>&#xA0;</mtext>
            <mtext>“y”</mtext><mtext>&#xA0;</mtext>
            <mtext>“w S”</mtext><mtext>&#xA0;</mtext>
            <mtext>“x”</mtext><mo>+</mo><mtext>“y”</mtext>
        </math>";
    test_from_braille("Nemeth", expr, "⠰⠏⠀⠰⠠⠙⠀⠰⠵⠀⠰⠠⠗⠀⠰⠭⠠⠀⠦⠰⠽⠸⠴⠀⠦⠰⠺⠀⠰⠠⠎⠸⠴⠀⠦⠰⠭⠸⠴⠬⠸⠦⠰⠽⠸⠴")?;
    Ok(())
}

#[test]
fn letter_26_b_18() -> Result<()> {
    let expr = "<math><mo>(</mo><mi>p</mi><mo>&#xA0;</mo><mtext>and</mtext><mo>&#xA0;</mo><mi>q</mi><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠰⠏⠀⠁⠝⠙⠀⠰⠟⠾")?;
    Ok(())
}

#[test]
fn letter_26_b_19() -> Result<()> {
    let expr = "<math><mo>(</mo>
            <mi mathvariant='normal'>l</mi><mo>,</mo>
            <mi mathvariant='normal'>m</mi><mo>,</mo>
            <mi mathvariant='normal'>n</mi><mo>,</mo>
            <mtext>are in set&#xa0;</mtext>
            <mi mathvariant='normal'>R</mi>
        <mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠰⠇⠠⠀⠰⠍⠠⠀⠰⠝⠠⠀⠁⠗⠑⠀⠊⠝⠀⠎⠑⠞⠀⠰⠠⠗⠾")?;
    return Ok(());
}

#[test]
fn boldface_32_a_7() -> Result<()> {
    let expr = r#"<math><mi mathvariant="bold-fraktur">a</mi></math>"#;
    test_from_braille("Nemeth", expr, "⠸⠸⠁")?;
    return Ok(());
}

#[test]
fn boldface_7_5_2() -> Result<()> {
    let expr = r#"<math><mi mathvariant="sans-serif">H</mi></math>"#;
    test_from_braille("Nemeth", expr, "⠠⠨⠰⠠⠓")?;
    return Ok(());
}

#[test]
fn boldface_7_8() -> Result<()> {
    let expr = "<math><mn mathvariant='script'>2</mn></math>";
    test_from_braille("Nemeth", expr, "⠈⠼⠆")?;
    return Ok(());
}

#[test]
fn boldface_7_9() -> Result<()> {
    let expr = "<math><mn mathvariant='bold'>345</mn></math>";
    test_from_braille("Nemeth", expr, "⠸⠼⠒⠲⠢")?;
    return Ok(());
}

#[test]
fn boldface_7_12() -> Result<()> {
    let expr = "<math><mn>𝟒35</mn></math>";
    test_from_braille("Nemeth", expr, "⠸⠼⠲⠼⠒⠢")?;
    return Ok(());
}

#[test]
fn punct_37_1_1() -> Result<()> {
    let expr = "<math> <mfrac><mn>1</mn><mn>2</mn></mfrac> <mo>,</mo> <mfrac><mn>3</mn><mn>4</mn></mfrac> <mo>.</mo> </math>";
    test_from_braille("Nemeth", expr, "⠹⠂⠌⠆⠼⠠⠀⠹⠒⠌⠲⠼⠸⠲")?;
    Ok(())
}

#[test]
fn punct_8_3() -> Result<()> {
    let expr = "<math> <mover> <mi>velocity</mi> <mo>_</mo> </mover> <mtext>.</mtext> </math>";
    test_from_braille("Nemeth", expr, "⠐⠧⠑⠇⠕⠉⠊⠞⠽⠣⠱⠻⠸⠲")?;
    Ok(())
}

#[test]
fn punct_37_2_2() -> Result<()> {
    let expr = "<math><mtext>“</mtext> <mn>49</mn> <mtext>”</mtext></math>";
    test_from_braille("Nemeth", expr, "⠦⠼⠲⠔⠸⠴")?;
    Ok(())
}

#[test]
fn punct_37_3_1() -> Result<()> {
    let expr = "<math><mtext>I</mtext><mo>,</mo><mtext>II</mtext><mo>,</mo><mtext>III</mtext><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠰⠠⠊⠠⠀⠠⠠⠊⠊⠠⠀⠠⠠⠊⠊⠊⠸⠲")?;
    Ok(())
}

#[test]
fn punct_37_4_2() -> Result<()> {
    let expr = "<math><mn>1</mn><mo>,</mo><mn>3</mn><mo>,</mo><mo>…</mo><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠠⠀⠼⠒⠠⠀⠄⠄⠄⠸⠲")?;
    Ok(())
}

#[test]
fn punct_8_10() -> Result<()> {
    let expr = "<math><mn>5</mn><mo>×</mo><mn>3</mn><mo>=</mo><mo>?</mo><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠢⠈⠡⠒⠀⠨⠅⠀⠿⠸⠲")?;
    Ok(())
}

#[test]
fn punct_37_7_1() -> Result<()> {
    let expr = "<math><mi>a</mi><mo>,</mo><mi>b</mi><mo>,</mo><mi>c</mi><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠰⠁⠠⠀⠰⠃⠠⠀⠰⠉⠸⠲")?;
    Ok(())
}

#[test]
fn punct_8_13() -> Result<()> {
    let expr = "<math><mo>&#x25B3;</mo><mi>A</mi><mi>B</mi><mi>C</mi><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠫⠞⠀⠠⠁⠠⠃⠠⠉⠸⠲")?;
    Ok(())
}

#[test]
fn punct_8_15() -> Result<()> {
    let expr = "<math><mover><mi>x</mi><mo>&#xAF;</mo></mover><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠭⠱⠸⠲")?;
    Ok(())
}

#[test]
fn punct_8_23() -> Result<()> {
    let expr = "<math><mn>100</mn><mo>%</mo><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠴⠴⠈⠴⠸⠲")?;
    Ok(())
}

#[test]
fn punct_37_17_1() -> Result<()> {
    // equivalent: the output test has the quotation mark in an mo. Braille is the same for the mtext that the test for `“49”` has.
    let expr = "<math><mn>0</mn><mo>,</mo><mtext>”</mtext></math>";
    test_from_braille("Nemeth", expr, "⠼⠴⠠⠸⠴")?;
    return Ok(());
}

#[test]
fn punct_38_1_2() -> Result<()> {
    let expr = "<math><mo>’</mo><mn>49</mn></math>";
    test_from_braille("Nemeth", expr, "⠠⠴⠼⠲⠔")?;
    return Ok(());
}

#[test]
fn punct_8_33() -> Result<()> {
    let expr = "<math><mi>rate</mi><mo>×</mo><mi>time</mi><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠗⠁⠞⠑⠈⠡⠞⠊⠍⠑⠲")?;
    return Ok(());
}

#[test]
fn punct_38_6_1() -> Result<()> {
    let expr = "<math><mn>0</mn><mo>,</mo><mn>1</mn><mo>,</mo><mn>2</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠴⠠⠀⠼⠂⠠⠀⠼⠆")?;
    Ok(())
}

#[test]
fn punct_38_6_3() -> Result<()> {
    let expr = "<math><mo>(</mo><mn>1</mn><mo>)</mo><mo>,</mo><mo>(</mo><mn>2</mn><mo>)</mo><mo>,</mo><mo>(</mo><mn>3</mn><mo>)</mo><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠂⠾⠠⠀⠷⠆⠾⠠⠀⠷⠒⠾⠸⠲")?;
    Ok(())
}

#[test]
fn colon_40_1() -> Result<()> {
    let expr = "<math><mn>3</mn><mo intent='time'>:</mo><mn>30</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠒⠸⠒⠼⠒⠴")?;
    return Ok(());
}

#[test]
fn colon_40_1_mtext() -> Result<()> {
    // equivalent: all of it is one mtext in the output test. The braille is the same as for colon_40_1.
    let expr = "<math><mn>3</mn><mo intent='time'>:</mo><mn>30</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠒⠸⠒⠼⠒⠴")?;
    return Ok(());
}

#[test]
fn colon_8_47() -> Result<()> {
    let expr = "<math><mi>f</mi><mo>:</mo><mo>(</mo><mi>x</mi><mo>,</mo><mi>y</mi><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠰⠋⠸⠒⠷⠭⠠⠀⠽⠾")?;
    Ok(())
}

#[test]
fn dash_42_4() -> Result<()> {
    let expr = "<math><mfrac><mo>&#x2015;</mo><mn>15</mn></mfrac><mo>=</mo><mfrac><mn>2</mn><mn>3</mn></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠹⠤⠤⠤⠤⠀⠌⠂⠢⠼⠀⠨⠅⠀⠹⠆⠌⠒⠼")?;
    return Ok(());
}

#[test]
fn dash_8_57() -> Result<()> {
    let expr = "<math><mo>$</mo><mn>2</mn><mo>+</mo><mo>$</mo><mn>3</mn><mo>=</mo><mo>$</mo><mo>&#x2015;</mo></math>";
    test_from_braille("Nemeth", expr, "⠈⠎⠆⠬⠈⠎⠒⠀⠨⠅⠀⠈⠎⠤⠤⠤⠤")?;
    return Ok(());
}

#[test]
fn ellipsis_43_a_1() -> Result<()> {
    let expr = "<math><mn>1</mn><mo>,</mo><mn>3</mn><mo>,</mo><mn>5</mn><mo>,</mo><mo>…</mo><mo>,</mo><mn>15</mn><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠠⠀⠼⠒⠠⠀⠼⠢⠠⠀⠄⠄⠄⠠⠀⠼⠂⠢⠸⠲")?;
    Ok(())
}

#[test]
fn ellipsis_level_14_115() -> Result<()> {
    let expr = "<math>
        <msubsup><mi>p</mi><mn>1</mn><msub><mi>&#x3B1;</mi><mn>1</mn></msub></msubsup>
        <mo>&#x2026;</mo>
        <msubsup><mi>p</mi><mi>r</mi><msub><mi>&#x3B1;</mi><mi>r</mi></msub></msubsup>
        </math>";
    test_from_braille("Nemeth", expr, "⠏⠂⠘⠨⠁⠘⠰⠂⠀⠐⠄⠄⠄⠀⠏⠰⠗⠘⠨⠁⠘⠰⠗")?;
    return Ok(());
}

#[test]
fn ellipsis_8_67() -> Result<()> {
    let expr = "<math><mo>(</mo><mo>…</mo><mo>,</mo><mo>-</mo><mn>1</mn><mo>,</mo><mn>0</mn><mo>,</mo><mn>1</mn><mo>,</mo><mo>…</mo><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠄⠄⠄⠠⠀⠤⠂⠠⠀⠴⠠⠀⠂⠠⠀⠄⠄⠄⠾")?;
    Ok(())
}

#[test]
fn ellipsis_8_68() -> Result<()> {
    let expr = "<math><mn>12</mn><mi>¢</mi><mo>+</mo><mn>14</mn><mi>¢</mi><mo>=</mo><mo>…</mo><mi>¢</mi></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠆⠈⠉⠬⠂⠲⠈⠉⠀⠨⠅⠀⠄⠄⠄⠈⠉")?;
    return Ok(());
}

#[test]
fn omission_11_1() -> Result<()> {
    let expr = "<math><msup><mrow><mo>(</mo><mo>?</mo><mo>)</mo></mrow><mn>3</mn></msup><mo>=</mo><mn>27</mn></math>";
    test_from_braille("Nemeth", expr, "⠷⠿⠾⠘⠒⠀⠨⠅⠀⠼⠆⠶")?;
    return Ok(());
}

#[test]
fn omission_11_3() -> Result<()> {
    let expr = "<math><mn>7</mn><mo>&#xD7;</mo><mn>2</mn><mo>?</mo><mn>14</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠶⠈⠡⠆⠀⠿⠀⠼⠂⠲")?;
    Ok(())
}

#[test]
fn omission_11_4() -> Result<()> {
    let expr = "<math><mo>?</mo><mo>+</mo><mo>?</mo><mo>=</mo><mn>10</mn></math>";
    test_from_braille("Nemeth", expr, "⠿⠬⠿⠀⠨⠅⠀⠼⠂⠴")?;
    Ok(())
}

#[test]
fn omission_11_5() -> Result<()> {
    // equivalent: the question mark is underlined in the output test. All signs of omission have the same cells.
    let expr = "<math><mn>7</mn><mo>-</mo><mo>?</mo><mo>=</mo><mn>5</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠶⠤⠿⠀⠨⠅⠀⠼⠢")?;
    return Ok(());
}

#[test]
fn omission_11_6() -> Result<()> {
    // equivalent: the output test has -?- for the omission. All signs of omission have the same cells.
    let expr = "<math><mn>9</mn><mo>-</mo><mn>5</mn><mo>=</mo><mo>?</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠔⠤⠢⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn omission_57_7() -> Result<()> {
    // equivalent: the output test has blank spaces for the omissions. All signs of omission have the same cells.
    let expr = "<math><mrow><mo>(</mo><mn>5</mn><mo>,</mo><mo>?</mo><mo>)</mo></mrow><mo>+</mo><mrow><mo>(</mo><mo>?</mo><mo>,</mo><mn>15</mn><mo>)</mo></mrow><mo>=</mo><mrow><mo>(</mo><mn>7</mn><mo>,</mo><mn>13</mn><mo>)</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠷⠢⠠⠀⠿⠾⠬⠷⠿⠠⠀⠂⠢⠾⠀⠨⠅⠀⠷⠶⠠⠀⠂⠒⠾")?;
    return Ok(());
}

#[test]
fn omission_57_8() -> Result<()> {
    // equivalent: the output test has a blank space for the omission. All signs of omission have the same cells.
    let expr = "<math><mn>5</mn><mo>×</mo><mn>25</mn><mo>=</mo><mo>?</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠢⠈⠡⠆⠢⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn simple_frac_13_3() -> Result<()> {
    let expr = "<math><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>c</mi></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠹⠁⠬⠃⠌⠉⠼")?;
    Ok(())
}

#[test]
fn beveled_frac_13_6() -> Result<()> {
    let expr = "<math><mfrac bevelled='true'>
        <mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow>
        <mrow><mi>c</mi><mo>+</mo><mi>d</mi></mrow>
        </mfrac></math>";
    test_from_braille("Nemeth", expr, "⠹⠁⠬⠃⠸⠌⠉⠬⠙⠼")?;
    return Ok(());
}

#[test]
fn mixed_frac_13_8() -> Result<()> {
    let expr = "<math><mn>4</mn><mfrac><mn>3</mn><mn>8</mn></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠼⠲⠸⠹⠒⠌⠦⠸⠼")?;
    Ok(())
}

#[test]
fn mixed_frac_13_19() -> Result<()> {
    let expr = "<math><mn>4</mn><mn>3</mn><mo>/</mo><mn>8</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠲⠸⠹⠒⠸⠌⠦⠸⠼")?;
    Ok(())
}

#[test]
fn complex_frac_13_23() -> Result<()> {
    let expr = "<math><mfrac><mfrac><mn>3</mn><mn>8</mn></mfrac><mn>5</mn></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠠⠹⠹⠒⠌⠦⠼⠠⠌⠢⠠⠼")?;
    Ok(())
}

#[test]
fn non_hyper_complex_frac_13_31() -> Result<()> {
    let expr = "<math><mfrac><mi>a</mi><msup><mi>b</mi> <mfrac> <mfrac><mn>3</mn><mn>4</mn></mfrac> <mfrac><mn>5</mn><mn>6</mn></mfrac> </mfrac> </msup></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠹⠁⠌⠃⠘⠠⠹⠹⠒⠌⠲⠼⠠⠌⠹⠢⠌⠖⠼⠠⠼⠐⠼")?;
    Ok(())
}

#[test]
fn hyper_complex_frac_68_a_1() -> Result<()> {
    let expr = "<math><mfrac> <mfrac> <mrow><mn>1</mn><mfrac><mn>1</mn><mn>4</mn></mfrac></mrow> <mrow><mn>1</mn><mfrac><mn>3</mn><mn>5</mn></mfrac></mrow> </mfrac> <mn>5</mn> </mfrac></math>";
    test_from_braille("Nemeth", expr, "⠠⠠⠹⠠⠹⠂⠸⠹⠂⠌⠲⠸⠼⠠⠌⠂⠸⠹⠒⠌⠢⠸⠼⠠⠼⠠⠠⠌⠢⠠⠠⠼")?;
    Ok(())
}

#[test]
fn nested_sup_14_9() -> Result<()> {
    let expr = "<math><msup><mi>n</mi><msup><mi>x</mi><mi>y</mi></msup></msup></math>";
    test_from_braille("Nemeth", expr, "⠝⠘⠭⠘⠘⠽")?;
    Ok(())
}

#[test]
fn nested_sup_mmultiscripts_14_9() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>n</mi><none/><msup><mi>x</mi><mi>y</mi></msup></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠝⠘⠭⠘⠘⠽")?;
    return Ok(());
}

#[test]
fn nested_sup_14_12() -> Result<()> {
    let expr = "<math><msub><mi>n</mi><msub><mi>x</mi><mi>y</mi></msub></msub></math>";
    test_from_braille("Nemeth", expr, "⠝⠰⠭⠰⠰⠽")?;
    Ok(())
}

#[test]
fn nested_sub_sup_14_16() -> Result<()> {
    let expr = "<math><msup><mi>n</mi><msub><mi>x</mi><msub><mi>a</mi><mi>j</mi></msub></msub></msup></math>";
    test_from_braille("Nemeth", expr, "⠝⠘⠭⠘⠰⠁⠘⠰⠰⠚")?;
    Ok(())
}

#[test]
fn as_multiscript_nested_sub_sup_14_16() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>n</mi><none/><msub><mi>x</mi><msub><mi>a</mi><mi>j</mi></msub></msub></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠝⠘⠭⠘⠰⠁⠘⠰⠰⠚")?;
    return Ok(());
}

#[test]
fn left_sup_14_23() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>n</mi><mprescripts/><none/><mi>x</mi></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠘⠭⠐⠝")?;
    Ok(())
}

#[test]
fn left_sup_14_26() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>n</mi><mi>y</mi><none/><mprescripts/><mi>x</mi><none/></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠰⠭⠐⠝⠰⠽")?;
    return Ok(());
}

#[test]
fn left_sup_14_29() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>x</mi><mprescripts/><none/>
            <mmultiscripts><mi>n</mi><mprescripts/><mi>a</mi><none/></mmultiscripts>
        </mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠘⠰⠁⠘⠝⠐⠭")?;
    return Ok(());
}

#[test]
fn left_sup_14_30() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>x</mi><mprescripts/><msup><mi>n</mi><mi>a</mi></msup><none/></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠰⠝⠰⠘⠁⠐⠭")?;
    Ok(())
}

#[test]
fn left_sup_14_103() -> Result<()> {
    let expr = "<math><msup><mi>p</mi><mi>b</mi></msup><mmultiscripts><mi>q</mi><mprescripts/><none/><mi>c</mi></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠏⠘⠃⠐⠘⠉⠐⠟")?;
    return Ok(());
}

#[test]
fn left_sub_14_104() -> Result<()> {
    let expr = "<math><msub><mi>P</mi><mi>b</mi></msub><mmultiscripts><mi>Q</mi><mprescripts/><mi>c</mi><none/></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠠⠏⠰⠃⠐⠰⠉⠐⠠⠟")?;
    return Ok(());
}

#[test]
fn german_base_14_38() -> Result<()> {
    let expr = "<math><msub> <mi>𝔄</mi> <mn>1</mn> </msub></math>";
    test_from_braille("Nemeth", expr, "⠸⠠⠁⠂")?;
    Ok(())
}

#[test]
fn prime_14_39() -> Result<()> {
    let expr = "<math><msub> <msup><mi>x</mi><mo>'</mo></msup> <mn>1</mn> </msub></math>";
    test_from_braille("Nemeth", expr, "⠭⠄⠂")?;
    return Ok(());
}

#[test]
fn prescript_77_4_6() -> Result<()> {
    let expr = "<math><mmultiscripts> <mi>x</mi> <mprescripts/> <mn>3</mn><none/></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠰⠒⠐⠭")?;
    Ok(())
}

#[test]
fn prescript_14_40() -> Result<()> {
    let expr = "<math><msub><mi>x</mi><msub><mi>i</mi><mn>1</mn></msub></msub></math>";
    test_from_braille("Nemeth", expr, "⠭⠰⠊⠰⠰⠂")?;
    Ok(())
}

#[test]
fn log_14_41() -> Result<()> {
    let expr = "<math><msub><mi>log</mi><mn>2</mn></msub> <mi>x</mi></math>";
    test_from_braille("Nemeth", expr, "⠇⠕⠛⠆⠀⠭")?;
    Ok(())
}

#[test]
fn mmultiscripts_14_43() -> Result<()> {
    let expr = "<math>
    <mmultiscripts>
        <mrow>
            <mo>(</mo>
            <mi mathvariant='normal'>C</mi>
            <mmultiscripts>  <mi mathvariant='normal'>O</mi> <mn>3</mn> <none/> </mmultiscripts>
            <mo>)</mo>
        </mrow>
        <mn>2</mn>
        <none/>
    </mmultiscripts>
</math>
";
    test_from_braille("Nemeth", expr, "⠷⠠⠉⠠⠕⠒⠾⠰⠆")?;
    return Ok(());
}

#[test]
fn word_14_45() -> Result<()> {
    let expr = "<math><msub><mi>seven</mi><mn>3</mn></msub></math>";
    test_from_braille("Nemeth", expr, "⠎⠑⠧⠑⠝⠰⠒")?;
    Ok(())
}

#[test]
fn prescript_14_50() -> Result<()> {
    let expr = "<math><msub><mrow/><mn>3</mn></msub><msub><mi>x</mi><mn>1</mn></msub></math>";
    test_from_braille("Nemeth", expr, "⠰⠒⠐⠭⠂")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_50() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>x</mi><mn>1</mn><none/><mprescripts/><mn>3</mn><none/></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠰⠒⠐⠭⠂")?;
    return Ok(());
}

#[test]
fn comma_number_14_52() -> Result<()> {
    let expr = "<math><msub><mi>x</mi><mrow><mn>10</mn><mo>,</mo><mn>000</mn></mrow></msub></math>";
    test_from_braille("Nemeth", expr, "⠭⠂⠴⠠⠴⠴⠴")?;
    Ok(())
}

#[test]
fn sum_14_55() -> Result<()> {
    let expr = "<math><msubsup><mo>&#x2211;</mo><mn>0</mn><mi>n</mi></msubsup><msub><mi>a</mi><mi>k</mi></msub></math>";
    test_from_braille("Nemeth", expr, "⠨⠠⠎⠴⠘⠝⠐⠁⠰⠅")?;
    return Ok(());
}

#[test]
fn product_77_4_24() -> Result<()> {
    let expr = "<math><msubsup><mo>&#x220F;</mo><mn>0</mn><mi>n</mi></msubsup><msub><mi>a</mi><mi>k</mi></msub></math>";
    test_from_braille("Nemeth", expr, "⠨⠠⠏⠴⠘⠝⠐⠁⠰⠅")?;
    return Ok(());
}

#[test]
fn integral_14_57() -> Result<()> {
    let expr = "<math>
            <msubsup>
                <mo>&#x222B;</mo>
                <mn>0</mn>
                <msqrt><mn>1</mn><mo>-</mo><msup><mi>x</mi><mn>2</mn></msup></msqrt> 
            </msubsup>
            <mrow><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mi>d</mi><mi>x</mi></mrow>
        </math>";
    test_from_braille("Nemeth", expr, "⠮⠰⠴⠘⠜⠂⠤⠭⠘⠘⠆⠘⠻⠐⠋⠷⠭⠾⠙⠭")?;
    return Ok(());
}

#[test]
fn comma_space_14_58() -> Result<()> {
    let expr = "<math><msub><mi>x</mi> <mrow><mi>i</mi><mo>,</mo><mo>&#xA0;</mo><mi>j</mi><mo>,</mo><mo>&#xA0;</mo><mi>k</mi></mrow></msub></math>";
    test_from_braille("Nemeth", expr, "⠭⠰⠊⠪⠚⠪⠅")?;
    Ok(())
}

#[test]
fn comma_14_59() -> Result<()> {
    let expr = "<math><msub><mi>x</mi><mrow><mo>(</mo><mi>a</mi><mo>,</mo><mi>b</mi><mo>)</mo></mrow></msub></math>";
    test_from_braille("Nemeth", expr, "⠭⠰⠷⠁⠪⠃⠾")?;
    Ok(())
}

#[test]
fn comma_78_2_no_comma() -> Result<()> {
    // input only: the output test comma_78_2_invisible has an invisible comma, which braille shows as a comma, so its
    // braille is the same as comma_14_59. Without the comma, the letters are read as next to each other.
    let expr = "<math><msub><mi>x</mi><mrow><mo>(</mo><mi>a</mi><mi>b</mi><mo>)</mo></mrow></msub></math>";
    test_from_braille("Nemeth", expr, "⠭⠰⠷⠁⠃⠾")?;
    return Ok(());
}

#[test]
fn comma_14_60() -> Result<()> {
    let expr = "<math><msub><mi>x</mi><mrow><mn>1</mn><mo>,</mo><mn>2</mn></mrow></msub></math>";
    test_from_braille("Nemeth", expr, "⠭⠰⠂⠪⠆")?;
    return Ok(());
}

#[test]
fn comma_14_63() -> Result<()> {
    let expr = "<math><mo>(</mo><mi>x</mi><mo>,</mo><mo>&#xA0;</mo><mi>y</mi><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠭⠠⠀⠽⠾")?;
    Ok(())
}

#[test]
fn nested_super_14_65() -> Result<()> {
    let expr = "<math><msub><mi>x</mi><mi>a</mi></msub><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></math>";
    test_from_braille("Nemeth", expr, "⠭⠰⠁⠐⠬⠽⠘⠆")?;
    Ok(())
}

#[test]
fn nested_super_14_66() -> Result<()> {
    let expr = "<math><mfrac><mrow><msup><mi>e</mi><mrow><msup><mi>x</mi><mn>2</mn></msup></mrow></msup></mrow><mn>2</mn></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠹⠑⠘⠭⠘⠘⠆⠐⠌⠆⠼")?;
    Ok(())
}

#[test]
fn punctuation_after_sup_14_69() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup><mo>,</mo><msup><mi>x</mi><mn>3</mn></msup></math>";
    test_from_braille("Nemeth", expr, "⠭⠘⠆⠠⠀⠭⠘⠒")?;
    Ok(())
}

#[test]
fn comma_in_number_in_sup_14_70() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mrow><mn>10</mn><mo>,</mo><mn>000</mn></mrow></msup></math>";
    test_from_braille("Nemeth", expr, "⠭⠘⠂⠴⠠⠴⠴⠴")?;
    Ok(())
}

#[test]
fn comma_in_sup_14_71() -> Result<()> {
    let expr = "<math><msub><mi>x</mi><mrow><mi>i</mi><mo>,</mo><mi>j</mi></mrow></msub></math>";
    test_from_braille("Nemeth", expr, "⠭⠰⠊⠪⠚")?;
    Ok(())
}

#[test]
fn comma_ellipsis_in_sub_79_b_5() -> Result<()> {
    let expr = "<math> <msub><mi>P</mi>
        <mrow><msub><mi>n</mi><mn>1</mn></msub>
          <mo>,</mo>
          <msub><mi>n</mi><mn>2</mn></msub>
          <mo>,</mo><mo>&#x2026;</mo>
          </mrow></msub></math>";
    test_from_braille("Nemeth", expr, "⠠⠏⠰⠝⠰⠰⠂⠰⠪⠝⠰⠰⠆⠰⠪⠀⠄⠄⠄")?;
    Ok(())
}

#[test]
fn text_after_sup_14_73() -> Result<()> {
    let expr = "<math><mn>6</mn><mo>.</mo><mn>696</mn><mo>×</mo><msup><mn>10</mn><mn>8</mn></msup><mo>&#xA0;</mo><mtext>mph</mtext></math>";
    test_from_braille("Nemeth", expr, "⠼⠖⠨⠖⠔⠖⠈⠡⠂⠴⠘⠦⠀⠍⠏⠓")?;
    return Ok(());
}

#[test]
fn table_entry_after_sup_14_74() -> Result<()> {
    // equivalent: the output test has a table with one row. Braille shows a blank between the entries and nothing else.
    let expr = "<math><mo>(</mo><msup><mi>x</mi><mn>2</mn></msup><mtext>&#xA0;</mtext><msup><mi>y</mi><mn>2</mn></msup><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠭⠘⠆⠀⠽⠘⠆⠐⠾")?;
    return Ok(());
}

#[test]
fn nested_super_space_14_79() -> Result<()> {
    let expr = "<math><msup><mi>cos</mi><mn>2</mn></msup><mi>x</mi></math>";
    test_from_braille("Nemeth", expr, "⠉⠕⠎⠘⠆⠀⠭")?;
    return Ok(());
}

#[test]
fn nested_super_space_14_80() -> Result<()> {
    let expr = "<math><mrow><msup><mi>e</mi><mrow><msup><mi>cos</mi><mn>2</mn></msup><mi>x</mi></mrow></msup></mrow></math>";
    test_from_braille("Nemeth", expr, "⠑⠘⠉⠕⠎⠘⠘⠆⠀⠭")?;
    return Ok(());
}

#[test]
fn nested_sup_sup_space_14_83() -> Result<()> {
    let expr = "<math><msup><mi>q</mi><mrow><msub><mi>log</mi><mi>q</mi></msub><mi>a</mi></mrow></msup></math>";
    test_from_braille("Nemeth", expr, "⠟⠘⠇⠕⠛⠘⠰⠟⠀⠁")?;
    return Ok(());
}

#[test]
fn whitespace_in_sup_14_85() -> Result<()> {
    let expr = "<math><msup><mi>e</mi><mn>3.14159 26535</mn></msup></math>";
    test_from_braille("Nemeth", expr, "⠑⠘⠒⠨⠂⠲⠂⠢⠔⠀⠆⠖⠢⠒⠢")?;
    return Ok(());
}

#[test]
fn ellipsis_level_14_86() -> Result<()> {
    let expr = "<math><msup><mi>x</mi>
        <mrow><mn>1</mn><mo>+</mo><mn>1</mn><mo>/</mo><mn>2</mn><mo>+</mo><mn>1</mn><mo>/</mo><mn>3</mn><mo>+</mo>
        <mo>…</mo><mo>+</mo><mn>1</mn><mo>/</mo><mi>n</mi></mrow></msup></math>";
    test_from_braille("Nemeth", expr, "⠭⠘⠂⠬⠂⠸⠌⠆⠬⠂⠸⠌⠒⠬⠀⠄⠄⠄⠀⠬⠂⠸⠌⠝")?;
    return Ok(());
}

#[test]
fn comparison_14_92() -> Result<()> {
    let expr = "<math><msup><mn>2</mn><mi>x</mi></msup><mo>&lt;</mo><msup><mn>3</mn><mi>x</mi></msup></math>";
    test_from_braille("Nemeth", expr, "⠼⠆⠘⠭⠀⠐⠅⠀⠼⠒⠘⠭")?;
    return Ok(());
}

#[test]
fn sub_ind_14_94() -> Result<()> {
    let expr = "<math><msub><mo>∫</mo><mrow><mi>u</mi><mo>=</mo><mi>a</mi></mrow></msub></math>";
    test_from_braille("Nemeth", expr, "⠮⠰⠥⠀⠰⠨⠅⠀⠁")?;
    Ok(())
}

#[test]
fn baseline_14_95() -> Result<()> {
    let expr = "<math><msqrt><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></msqrt></math>";
    test_from_braille("Nemeth", expr, "⠜⠭⠘⠆⠐⠬⠽⠘⠆⠐⠻")?;
    Ok(())
}

#[test]
fn superscript_14_96() -> Result<()> {
    let expr = "<math><msup><mi>e</mi><msqrt><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></msqrt></msup></math>";
    test_from_braille("Nemeth", expr, "⠑⠘⠜⠭⠘⠘⠆⠘⠬⠽⠘⠘⠆⠘⠻")?;
    Ok(())
}

#[test]
fn sub_ind_80_b_3() -> Result<()> {
    let expr = "<math><msub><mi>P</mi><mn>1</mn></msub><mmultiscripts><mi>Q</mi><mprescripts/><mn>2</mn><none/></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠠⠏⠂⠐⠰⠆⠐⠠⠟")?;
    return Ok(());
}

#[test]
fn left_sub_14_105() -> Result<()> {
    let expr = "<math><msub><mi>P</mi><mn>1</mn></msub><mmultiscripts><mi>Q</mi><mprescripts/><mn>2</mn><none/></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠠⠏⠂⠐⠰⠆⠐⠠⠟")?;
    return Ok(());
}

#[test]
fn sub_ind_mmultiscripts_14_105() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>P</mi><mn>1</mn><none/></mmultiscripts>
                           <mmultiscripts><mi>Q</mi><mprescripts/><mn>2</mn><none/></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠠⠏⠂⠐⠰⠆⠐⠠⠟")?;
    return Ok(());
}

#[test]
fn sub_ind_14_106() -> Result<()> {
    let expr = "<math><msub><mi>A</mi><mrow><mover><mi>x</mi><mo>~</mo></mover><mo>+</mo><mover><mi>y</mi><mo>~</mo></mover></mrow></msub></math>";
    test_from_braille("Nemeth", expr, "⠠⠁⠰⠐⠭⠣⠈⠱⠻⠬⠰⠐⠽⠣⠈⠱⠻")?;
    return Ok(());
}

#[test]
fn numeric_sub_14_116() -> Result<()> {
    let expr = "<math><mo>(</mo><msub><mi>x</mi><mn>1</mn></msub><mo>+</mo><mn>1</mn><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠭⠂⠬⠂⠾")?;
    Ok(())
}

#[test]
fn msubsup_14_121() -> Result<()> {
    let expr = "<math><msubsup><mi>x</mi><mi>a</mi><mi>n</mi></msubsup></math>";
    test_from_braille("Nemeth", expr, "⠭⠰⠁⠘⠝")?;
    Ok(())
}

#[test]
fn msubsup_14_123() -> Result<()> {
    let expr = "<math><msubsup><mi>x</mi><mn>1</mn><mn>2</mn></msubsup></math>";
    test_from_braille("Nemeth", expr, "⠭⠂⠘⠆")?;
    Ok(())
}

#[test]
fn mmultiscripts_14_121() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>x</mi><mi>a</mi><mi>n</mi></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠭⠰⠁⠘⠝")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_122() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>x</mi><mprescripts/><mi>a</mi><mi>n</mi></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠰⠁⠘⠝⠐⠭")?;
    Ok(())
}

#[test]
fn mmultiscripts_14_123() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>x</mi><mn>1</mn><mn>2</mn></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠭⠂⠘⠆")?;
    return Ok(());
}

#[test]
fn sub_sup_14_124() -> Result<()> {
    let expr = "<math><msub><msup><mi>a</mi><mi>n</mi></msup><mi>m</mi></msub></math>";
    test_from_braille("Nemeth", expr, "⠁⠘⠝⠐⠰⠍")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_124() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>a</mi><none/><mi>n</mi><mi>m</mi><none/></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠁⠘⠝⠐⠰⠍")?;
    return Ok(());
}

#[test]
fn sub_sup_14_125() -> Result<()> {
    let expr = "<math><msup><msub><mi>a</mi><mi>m</mi></msub><mi>n</mi></msup></math>";
    test_from_braille("Nemeth", expr, "⠁⠰⠍⠐⠘⠝")?;
    Ok(())
}

#[test]
fn mmultiscripts_14_125() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>a</mi><mi>m</mi><none/><none/><mi>n</mi></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠁⠰⠍⠐⠘⠝")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_126() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>x</mi><mprescripts/><none/><mi>a</mi><mi>b</mi><none/></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠘⠁⠐⠰⠃⠐⠭")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_127() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>x</mi><mprescripts/><mi>b</mi><none/><none/><mi>a</mi></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠰⠃⠐⠘⠁⠐⠭")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_128() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>x</mi><mn>1</mn><none/><none/><mn>2</mn></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠭⠂⠐⠘⠆")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_129() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>x</mi><mi>a</mi><mo>'</mo><none/><mi>b</mi></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠭⠄⠰⠁⠐⠘⠃")?;
    return Ok(());
}

#[test]
fn prime_14_131() -> Result<()> {
    let expr = "<math><msubsup><mi>x</mi><mi>a</mi><mo>'</mo></msubsup></math>";
    test_from_braille("Nemeth", expr, "⠭⠄⠰⠁")?;
    Ok(())
}

#[test]
fn prime_mmultiscripts_14_132() -> Result<()> {
    let expr = "<math><mmultiscripts> <mi>x</mi> <none/><mo>'</mo> <none/><mn>2</mn></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠭⠄⠘⠆")?;
    return Ok(());
}

#[test]
fn prime_mathjax_14_132() -> Result<()> {
    let expr = "<math><msup> <mrow><mi>x</mi><mo>'</mo></mrow> <mn>2</mn></msup></math>";
    test_from_braille("Nemeth", expr, "⠭⠄⠘⠆")?;
    return Ok(());
}

#[test]
fn prime_wiris_14_132() -> Result<()> {
    let expr = "<math><msup><mi>x</mi> <mrow><mi>&#x2032;</mi><mn>2</mn></mrow> </msup></math>";
    test_from_braille("Nemeth", expr, "⠭⠄⠘⠆")?;
    Ok(())
}

#[test]
fn prime_14_133() -> Result<()> {
    let expr = "<math><mmultiscripts> <mi>x</mi> <none/><mo>'</mo> <mi>a</mi><mi>b</mi></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠭⠄⠰⠁⠘⠃")?;
    return Ok(());
}

#[test]
fn prime_14_134() -> Result<()> {
    let expr = "<math><msubsup> <msup><mi>x</mi><mo>''</mo></msup> <mn>1</mn> <mn>3</mn></msubsup></math>";
    test_from_braille("Nemeth", expr, "⠭⠄⠄⠂⠘⠒")?;
    return Ok(());
}

#[test]
fn prime_mmultiscripts_14_134() -> Result<()> {
    let expr = "<math><mmultiscripts> <mi>x</mi> <none/><mo>''</mo> <mn>1</mn><mn>3</mn></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠭⠄⠄⠂⠘⠒")?;
    return Ok(());
}

#[test]
fn prime_14_135() -> Result<()> {
    let expr = "<math><mmultiscripts> <mi>x</mi> <none/><mo>'</mo> <none/><mo>*</mo></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠭⠄⠘⠈⠼")?;
    return Ok(());
}

#[test]
fn prime_14_136() -> Result<()> {
    let expr = "<math><msup> <mi>x</mi> <mrow><mo>*</mo> <mo>'</mo></mrow> </msup></math>";
    test_from_braille("Nemeth", expr, "⠭⠘⠈⠼⠄")?;
    return Ok(());
}

#[test]
fn prime_14_137() -> Result<()> {
    let expr = "<math>
        <msubsup>
            <mi>A</mi>
            <mrow><mi>u</mi><mi>e</mi></mrow>
            <mrow><mo>&#x2217;</mo><mo>&#x2032;</mo></mrow>
        </msubsup>
    </math>";
    test_from_braille("Nemeth", expr, "⠠⠁⠰⠥⠑⠘⠈⠼⠄")?;
    return Ok(());
}

#[test]
fn prime_14_138() -> Result<()> {
    let expr = "<math>
        <msubsup>
            <mi>A</mi>
            <mrow><mi>u</mi><mi>e</mi></mrow>
            <mrow><mo>&#x2032;</mo><mo>&#x2217;</mo></mrow>
        </msubsup>
    </math>";
    test_from_braille("Nemeth", expr, "⠠⠁⠄⠰⠥⠑⠘⠈⠼")?;
    return Ok(());
}

#[test]
fn underbar_15_24() -> Result<()> {
    let expr = "<math><munder><mi>x</mi><mo>&#xAF;</mo></munder></math>";
    test_from_braille("Nemeth", expr, "⠭⠩⠱")?;
    Ok(())
}

#[test]
fn menclose_15_24() -> Result<()> {
    let expr = "<math><menclose notation='bottom'><mi>x</mi></menclose></math>";
    test_from_braille("Nemeth", expr, "⠭⠩⠱")?;
    return Ok(());
}

#[test]
fn lim_15_3() -> Result<()> {
    let expr = "<math><munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mn>0</mn></mrow></munder><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠐⠇⠊⠍⠩⠭⠀⠫⠕⠀⠼⠴⠻⠀⠋⠷⠭⠾")?;
    Ok(())
}

#[test]
fn overbar_15_4() -> Result<()> {
    let expr = "<math><mover><msup><mi>x</mi><mn>2</mn></msup><mo>&#xAF;</mo></mover></math>";
    test_from_braille("Nemeth", expr, "⠐⠭⠘⠆⠐⠣⠱⠻")?;
    Ok(())
}

#[test]
fn menclose_15_4() -> Result<()> {
    let expr = "<math><menclose notation='top'><msup><mi>x</mi><mn>2</mn></msup></menclose></math>";
    test_from_braille("Nemeth", expr, "⠐⠭⠘⠆⠐⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn overbar_86_a_5() -> Result<()> {
    let expr = "<math><mover><msup><mi>x</mi><mn>2</mn></msup><mo>&#xAF;</mo></mover></math>";
    test_from_braille("Nemeth", expr, "⠐⠭⠘⠆⠐⠣⠱⠻")?;
    Ok(())
}

#[test]
fn mathml_spec_example_86_a() -> Result<()> {
    let expr = "<math>
        <munder><mo>(</mo><mo>&#x5F;<!--LOW LINE--></mo></munder>
        <mfrac><mi>a</mi><mi>b</mi></mfrac>
        <mover><mo>)</mo><mo>&#x203E;<!--OVERLINE--></mo></mover>
    </math>";
    test_from_braille("Nemeth", expr, "⠐⠷⠩⠱⠻⠹⠁⠌⠃⠼⠐⠾⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn mathml_spec_example_alt_char_86_a() -> Result<()> {
    let expr = "<math>
        <munder><mo>(</mo><mo>&#x2015;</mo></munder>
        <mfrac><mi>a</mi><mi>b</mi></mfrac>
        <mover><mo>)</mo><mo>&#x2015;</mo></mover>
    </math>";
    test_from_braille("Nemeth", expr, "⠐⠷⠩⠱⠻⠹⠁⠌⠃⠼⠐⠾⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn menclose_lesson_12_5_5_5() -> Result<()> {
    let expr = "<math><mi>A</mi><mo>(</mo><menclose notation='bottom'><mi>s</mi></menclose><mi>n</mi><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠠⠁⠷⠎⠩⠱⠝⠾")?;
    return Ok(());
}

#[test]
fn munder_lesson_12_5_5_5() -> Result<()> {
    let expr = "<math><mi>A</mi><mo>(</mo><munder><mi>s</mi><mo>&#xAF;</mo></munder><mi>n</mi><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠠⠁⠷⠎⠩⠱⠝⠾")?;
    return Ok(());
}

#[test]
fn overbar_15_9() -> Result<()> {
    let expr = "<math><mover><mi>x</mi><mo>&#xAF;</mo></mover></math>";
    test_from_braille("Nemeth", expr, "⠭⠱")?;
    Ok(())
}

#[test]
fn menclose_15_9() -> Result<()> {
    let expr = "<math><menclose notation='top'><mi>x</mi></menclose></math>";
    test_from_braille("Nemeth", expr, "⠭⠱")?;
    return Ok(());
}

#[test]
fn overbar_15_2() -> Result<()> {
    let expr = "<math><mover> <mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow> <mo>&#xAF;</mo> </mover></math>";
    test_from_braille("Nemeth", expr, "⠐⠭⠬⠽⠣⠱⠻")?;
    Ok(())
}

#[test]
fn primed_15_14() -> Result<()> {
    let expr = "<math><msup><mrow><mover><mi>x</mi><mo>&#xAF;</mo></mover></mrow><mo>&#x2032;</mo></msup></math>";
    test_from_braille("Nemeth", expr, "⠭⠱⠄")?;
    Ok(())
}

#[test]
fn menclose_primed_15_14() -> Result<()> {
    let expr = "<math><msup><menclose notation='top'><mi>x</mi></menclose><mo>&#x2032;</mo></msup></math>";
    test_from_braille("Nemeth", expr, "⠭⠱⠄")?;
    return Ok(());
}

#[test]
fn overbar_15_18() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>.</mo><mn>5</mn><mover><mn>4</mn><mo>&#xAF;</mo></mover></math>";
    test_from_braille("Nemeth", expr, "⠼⠒⠨⠢⠲⠱")?;
    return Ok(());
}

#[test]
fn overbar_15_19() -> Result<()> {
    let expr = "<math><mover><mfenced>
            <mrow><mover><mi>a</mi><mo>&#xAF;</mo></mover><mi mathvariant='bold'>A</mi><mo>+</mo>
                <mover><mi>b</mi><mo>&#xAF;</mo></mover><mi mathvariant='bold'>B</mi></mrow>
        </mfenced><mo>&#xAF;</mo></mover></math>";
    test_from_braille("Nemeth", expr, "⠐⠷⠁⠱⠸⠰⠠⠁⠬⠃⠱⠸⠰⠠⠃⠾⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn menclose_15_19() -> Result<()> {
    let expr = "<math><menclose notation='top'><mfenced>
            <mrow><menclose notation='top'><mi>a</mi></menclose><mi mathvariant='bold'>A</mi><mo>+</mo>
            <menclose notation='top'><mi>b</mi></menclose><mi mathvariant='bold'>B</mi></mrow>
        </mfenced></menclose></math>";
    test_from_braille("Nemeth", expr, "⠐⠷⠁⠱⠸⠰⠠⠁⠬⠃⠱⠸⠰⠠⠃⠾⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn order2_overbar_15_34() -> Result<()> {
    let expr = "<math><mover> <mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow> <mover><mo>&#xAF;</mo><mrow><mi>a</mi><mo>=</mo><mn>3</mn></mrow></mover> </mover></math>";
    test_from_braille("Nemeth", expr, "⠐⠭⠬⠽⠣⠱⠣⠣⠁⠀⠨⠅⠀⠼⠒⠻")?;
    Ok(())
}

#[test]
fn bar_above_and_below_15_36() -> Result<()> {
    let expr = "<math><munderover> <mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow> <mo>&#xAF;</mo> <mo>&#xAF;</mo> </munderover></math>";
    test_from_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠱⠣⠱⠻")?;
    Ok(())
}

#[test]
fn above_and_below_15_37() -> Result<()> {
    let expr = "<math><munderover><mo>&#x2211;</mo><mrow><mi>n</mi><mo>=</mo><mn>1</mn></mrow><mo>&#x221E;</mo></munderover>
                            <mfrac><mn>1</mn><msup><mn>2</mn><mi>n</mi></msup></mfrac><mo>=</mo><mn>1</mn></math>";
    test_from_braille("Nemeth", expr, "⠐⠨⠠⠎⠩⠝⠀⠨⠅⠀⠼⠂⠣⠠⠿⠻⠹⠂⠌⠆⠘⠝⠐⠼⠀⠨⠅⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn menclose_top_bottom_15_36() -> Result<()> {
    // The bars are made with menclose in the output test. The braille is the same as for bar_above_and_below_15_36.
    let expr = "<math><munderover>
            <mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow>
            <mo>&#xAF;</mo>
            <mo>&#xAF;</mo>
        </munderover></math>";
    test_from_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠱⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn binomial_15_43() -> Result<()> {
    let expr = "<math><mo>(</mo><mfrac linethickness='0'><mi>n</mi><mi>k</mi></mfrac><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠝⠩⠅⠾")?;
    Ok(())
}

#[test]
fn binomial_15_43_mtable() -> Result<()> {
    // equivalent: the output test has a table with two rows. The braille is the same as for binomial_15_43.
    let expr = "<math><mo>(</mo><mfrac linethickness='0'><mi>n</mi><mi>k</mi></mfrac><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠝⠩⠅⠾")?;
    return Ok(());
}

#[test]
fn modifier_in_script_15_45() -> Result<()> {
    let expr = "<math><msub><mi>A</mi><mover><mi>x</mi><mo>~</mo></mover></msub></math>";
    test_from_braille("Nemeth", expr, "⠠⠁⠰⠐⠭⠣⠈⠱⠻")?;
    return Ok(());
}

#[test]
fn arrow_15_57() -> Result<()> {
    let expr = "<math> <mover> <mrow><mi mathvariant='normal'>A</mi> <mi mathvariant='normal'>B</mi></mrow> <mo>→</mo> </mover> </math>";
    test_from_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠣⠫⠕⠻")?;
    Ok(())
}

#[test]
fn arrow_15_66() -> Result<()> {
    let expr = "<math>
        <mi>X</mi>
        <mover>
        <mo>→</mo>
        <mrow><mi>f</mi> <mo>∘</mo><mi>g</mi></mrow>
        </mover>
        <mi>Y</mi>
    </math>";
    test_from_braille("Nemeth", expr, "⠠⠭⠀⠐⠫⠒⠒⠕⠣⠋⠨⠡⠛⠻⠀⠠⠽")?;
    return Ok(());
}

#[test]
fn bar_15_67() -> Result<()> {
    let expr = "<math><mo>.</mo><mover><mn>3</mn><mo>&#xAF;</mo></mover></math>";
    test_from_braille("Nemeth", expr, "⠼⠨⠒⠱")?;
    return Ok(());
}

#[test]
fn menclose_bar_15_67() -> Result<()> {
    let expr = "<math><mo>.</mo><menclose notation='top'><mn>3</mn></menclose></math>";
    test_from_braille("Nemeth", expr, "⠼⠨⠒⠱")?;
    return Ok(());
}

#[test]
fn menclose_bar_15_69() -> Result<()> {
    let expr = "<math><mn>3.57</mn><mover><mn>29</mn><mo stretchy='true'>&#xAF;</mo></mover></math>";
    test_from_braille("Nemeth", expr, "⠼⠒⠨⠢⠶⠐⠆⠔⠣⠱⠻")?;
    Ok(())
}

#[test]
fn caret_15_70() -> Result<()> {
    let expr = "<math><mover><mi>x</mi><mo>^</mo></mover></math>";
    test_from_braille("Nemeth", expr, "⠐⠭⠣⠸⠣⠻")?;
    Ok(())
}

#[test]
fn dots_15_75() -> Result<()> {
    let expr = "<math><mo>.</mo><mover><mn>3</mn><mo>&#x2D9;</mo></mover></math>";
    test_from_braille("Nemeth", expr, "⠼⠨⠐⠒⠣⠡⠻")?;
    return Ok(());
}

#[test]
fn dots_15_76() -> Result<()> {
    // equivalent: the output test has a dot over each digit. Braille has one dot for all of them (15.16.1 in the 2022 code).
    let expr = "<math><mo>.</mo><mover><mn>135</mn><mo>&#x2D9;</mo></mover></math>";
    test_from_braille("Nemeth", expr, "⠼⠨⠐⠂⠒⠢⠣⠡⠻")?;
    return Ok(());
}

#[test]
fn dots_15_77() -> Result<()> {
    let expr = "<math><mn>.13</mn><mover><mn>5</mn><mo>&#x2D9;</mo></mover></math>";
    test_from_braille("Nemeth", expr, "⠼⠨⠂⠒⠐⠢⠣⠡⠻")?;
    return Ok(());
}

#[test]
fn ring_dot_15_82() -> Result<()> {
    let expr = "<math><mo>≗</mo></math>";
    test_from_braille("Nemeth", expr, "⠐⠨⠅⠣⠨⠡⠻")?;
    return Ok(());
}

#[test]
fn question_mark_over_equals_15_83() -> Result<()> {
    let expr = "<math><mover><mo>=</mo><mo>?</mo></mover></math>";
    test_from_braille("Nemeth", expr, "⠐⠨⠅⠣⠸⠦⠻")?;
    return Ok(());
}

#[test]
fn question_mark_under_equals_15_84() -> Result<()> {
    let expr = "<math><munder><mo>=</mo><mo>?</mo></munder></math>";
    test_from_braille("Nemeth", expr, "⠐⠨⠅⠩⠸⠦⠻")?;
    return Ok(());
}

#[test]
fn sqrt_16_2() -> Result<()> {
    let expr = "<math><msqrt><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow></msqrt></math>";
    test_from_braille("Nemeth", expr, "⠜⠭⠬⠽⠻")?;
    Ok(())
}

#[test]
fn sqrt_16_4() -> Result<()> {
    let expr = "<math><msqrt> <msup><mi>x</mi><mn>2</mn></msup> <mo>+</mo> <msup><mi>y</mi><mn>2</mn></msup> </msqrt></math>";
    test_from_braille("Nemeth", expr, "⠜⠭⠘⠆⠐⠬⠽⠘⠆⠐⠻")?;
    Ok(())
}

#[test]
fn sqrt_16_9() -> Result<()> {
    let expr = "<math><mo>√</mo><mo>(</mo><mi>x</mi><mo>+</mo><mi>y</mi><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠜⠷⠭⠬⠽⠾")?;
    return Ok(());
}

#[test]
fn root_16_10() -> Result<()> {
    let expr = "<math><mroot><mn>2</mn><mn>3</mn></mroot></math>";
    test_from_braille("Nemeth", expr, "⠣⠒⠜⠆⠻")?;
    Ok(())
}

#[test]
fn root_16_13() -> Result<()> {
    let expr = "<math><mroot> <mrow><mi>p</mi><mo>+</mo><mi>q</mi></mrow> <mrow><mi>m</mi><mo>+</mo><mi>n</mi></mrow> </mroot></math>";
    test_from_braille("Nemeth", expr, "⠣⠍⠬⠝⠜⠏⠬⠟⠻")?;
    Ok(())
}

#[test]
fn nested_sqrt_16_14() -> Result<()> {
    let expr = "<math><msqrt><mi>x</mi><mo>+</mo> <msqrt><mi>x</mi><mo>+</mo><mi>y</mi></msqrt> <mo>+</mo><mi>z</mi></msqrt></math>";
    test_from_braille("Nemeth", expr, "⠜⠭⠬⠨⠜⠭⠬⠽⠨⠻⠬⠵⠻")?;
    Ok(())
}

#[test]
fn nested_root_16_15() -> Result<()> {
    let expr = "<math><mroot> <mrow> <msup> <mi>x</mi><mn>2</mn> </msup> <mo>+</mo> <mroot> <mrow> <msup> <mi>x</mi> <mn>2</mn> </msup> <mo>+</mo> <msup> <mi>y</mi> <mn>2</mn> </msup> </mrow> <mn>3</mn> </mroot> <mo>+</mo> <msup> <mi>y</mi> <mn>2</mn> </msup> </mrow> <mn>3</mn> </mroot></math>";
    test_from_braille("Nemeth", expr, "⠣⠒⠜⠭⠘⠆⠐⠬⠨⠣⠒⠜⠭⠘⠆⠐⠬⠽⠘⠆⠐⠨⠻⠬⠽⠘⠆⠐⠻")?;
    Ok(())
}

#[test]
fn nested_sqrt_16_16() -> Result<()> {
    let expr = "<math> <msqrt> <mroot> <mi>x</mi><mn>3</mn> </mroot> </msqrt> <mo>=</mo> <mroot> <msqrt><mi>x</mi></msqrt> <mn>3</mn></mroot> </math>";
    test_from_braille("Nemeth", expr, "⠜⠨⠣⠒⠜⠭⠨⠻⠻⠀⠨⠅⠀⠣⠒⠜⠨⠜⠭⠨⠻⠻")?;
    Ok(())
}

#[test]
fn nested_sqrt_16_17() -> Result<()> {
    let expr = "<math> <msqrt><mi>x</mi><mo>+</mo><msqrt><mi>y</mi><mo>+</mo><msqrt><mi>z</mi></msqrt></msqrt></msqrt> </math>";
    test_from_braille("Nemeth", expr, "⠜⠭⠬⠨⠜⠽⠬⠨⠨⠜⠵⠨⠨⠻⠨⠻⠻")?;
    Ok(())
}

#[test]
fn menclose_17_20() -> Result<()> {
    let expr = "<math><menclose notation='phasorangle'><mrow><mn>30</mn><mo>&#xB0;</mo></mrow></menclose></math>";
    test_from_braille("Nemeth", expr, "⠫⠪⠸⠫⠼⠒⠴⠘⠨⠡⠐⠻")?;
    return Ok(());
}

#[test]
fn menclose_17_17() -> Result<()> {
    let expr = "<math><menclose notation='circle'><mi>A</mi></menclose></math>";
    test_from_braille("Nemeth", expr, "⠫⠉⠸⠫⠠⠁⠻")?;
    return Ok(());
}

#[test]
fn shape_17_36() -> Result<()> {
    let expr = "<math><mo>∠</mo><mn>1</mn></math>";
    test_from_braille("Nemeth", expr, "⠫⠪⠀⠼⠂")?;
    Ok(())
}

#[test]
fn shape_17_38() -> Result<()> {
    let expr = "<math><mo>&#x25CB;</mo><mi>R</mi></math>";
    test_from_braille("Nemeth", expr, "⠫⠉⠀⠠⠗")?;
    Ok(())
}

#[test]
fn shape_17_41() -> Result<()> {
    let expr = "<math><mo>∟</mo><mi>A</mi></math>";
    test_from_braille("Nemeth", expr, "⠫⠪⠨⠗⠻⠀⠠⠁")?;
    Ok(())
}

#[test]
fn shape_115_a_11() -> Result<()> {
    let expr = "<math><mi>m</mi><mo>&#x2220;</mo><mi>A</mi><mi>B</mi><mi>C</mi></math>";
    test_from_braille("Nemeth", expr, "⠍⠫⠪⠀⠠⠁⠠⠃⠠⠉")?;
    Ok(())
}

#[test]
fn function_space_18_16() -> Result<()> {
    let expr = "<math><mi>sin</mi><mn>30</mn><mo>&#xB0;</mo><mi>cos</mi><mn>45</mn><mo>&#xB0;</mo>
           <mo>+</mo><mi>cos</mi><mn>30</mn><mo>&#xB0;</mo><mi>sin</mi><mn>45</mn><mo>&#xB0;</mo></math>";
    test_from_braille("Nemeth", expr, "⠎⠊⠝⠀⠼⠒⠴⠘⠨⠡⠐⠉⠕⠎⠀⠼⠲⠢⠘⠨⠡⠐⠬⠉⠕⠎⠀⠼⠒⠴⠘⠨⠡⠐⠎⠊⠝⠀⠼⠲⠢⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn brace_above_19_17() -> Result<()> {
    let expr = "<math><mover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>&#x23DE;</mo></mover></math>";
    test_from_braille("Nemeth", expr, "⠐⠭⠬⠽⠣⠨⠷⠻")?;
    return Ok(());
}

#[test]
fn brace_below_19_18() -> Result<()> {
    let expr = "<math><munder><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>&#x23DF;</mo></munder></math>";
    test_from_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠨⠾⠻")?;
    return Ok(());
}

#[test]
fn bracket_above_19_19() -> Result<()> {
    let expr = "<math><mover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>&#x23B4;</mo></mover></math>";
    test_from_braille("Nemeth", expr, "⠐⠭⠬⠽⠣⠈⠷⠻")?;
    return Ok(());
}

#[test]
fn bracket_below_19_20() -> Result<()> {
    let expr = "<math><munder><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>&#x23B5;</mo></munder></math>";
    test_from_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠈⠾⠻")?;
    return Ok(());
}

#[test]
fn identity_matrix_126_linearize() -> Result<()> {
    let expr = "<math> <mrow><mo>(</mo> <mtable> <mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd></mtr> <mtr><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr> <mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr> </mtable><mo>)</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠠⠷⠼⠂⠀⠼⠴⠀⠼⠴⠀⣍⠴⠀⠼⠂⠀⠼⠴⠀⣍⠴⠀⠼⠴⠀⠼⠂⠠⠾")?;
    Ok(())
}

#[test]
fn multipurpose_20_36() -> Result<()> {
    let expr = "<math><mo>+</mo><mn>2</mn><mo>-</mo><mo>+</mo><mn>3</mn></math>";
    test_from_braille("Nemeth", expr, "⠬⠆⠤⠐⠬⠒")?;
    Ok(())
}

#[test]
fn plus_minus_20_40() -> Result<()> {
    let expr = "<math><mi>x</mi><mo>&#xB1;</mo><mi>y</mi></math>";
    test_from_braille("Nemeth", expr, "⠭⠬⠤⠽")?;
    Ok(())
}

#[test]
fn multipurpose_lesson_5_2_3() -> Result<()> {
    let expr = "<math><mn>10</mn><mo>+</mo><mo>-</mo><mn>5</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠴⠬⠐⠤⠢")?;
    Ok(())
}

#[test]
fn multipurpose_lesson_5_2_4() -> Result<()> {
    let expr = "<math><mn>10</mn><mo>-</mo><mo>+</mo><mn>5</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠴⠤⠐⠬⠢")?;
    Ok(())
}

#[test]
fn multipurpose_lesson_5_2_5() -> Result<()> {
    let expr = "<math><mn>10</mn><mo>-</mo><mo>-</mo><mn>5</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠴⠤⠐⠤⠢")?;
    Ok(())
}

#[test]
fn tilde_20_51() -> Result<()> {
    let expr = "<math><mo>∼</mo><mi>p</mi><mo>∨</mo><mo>∼</mo><mi>q</mi><mo>∨</mo><mo>∼</mo><mi>r</mi></math>";
    test_from_braille("Nemeth", expr, "⠈⠱⠏⠈⠬⠈⠱⠟⠈⠬⠈⠱⠗")?;
    return Ok(());
}

#[test]
fn tilde_20_52() -> Result<()> {
    let expr = "<math><mo>~</mo><mo>~</mo><mi>T</mi><mo>&#x2228;</mo><mi>R</mi></math>";
    test_from_braille("Nemeth", expr, "⠈⠱⠐⠈⠱⠠⠞⠈⠬⠠⠗")?;
    return Ok(());
}

#[test]
fn tilde_20_52_mathjax() -> Result<()> {
    // equivalent: the two tildes are one mo in the output test. The braille is the same as for tilde_20_52.
    let expr = "<math><mo>~</mo><mo>~</mo><mi>T</mi><mo>&#x2228;</mo><mi>R</mi></math>";
    test_from_braille("Nemeth", expr, "⠈⠱⠐⠈⠱⠠⠞⠈⠬⠠⠗")?;
    return Ok(());
}

#[test]
fn tilde_21_16() -> Result<()> {
    let expr = "<math><mi>x</mi><mo>∼</mo><mi>y</mi></math>";
    test_from_braille("Nemeth", expr, "⠭⠀⠈⠱⠀⠽")?;
    Ok(())
}

#[test]
fn set_vertical_bar_21_19() -> Result<()> {
    let expr = "<math><mo>{</mo><mi>x</mi><mo>|</mo><mo>|</mo><mi>x</mi><mo>|</mo><mo>&lt;</mo><mn>10</mn><mo>}</mo></math>";
    test_from_braille("Nemeth", expr, "⠨⠷⠭⠀⠳⠀⠳⠭⠳⠀⠐⠅⠀⠼⠂⠴⠨⠾")?;
    Ok(())
}

#[test]
fn vertical_bar_145_4() -> Result<()> {
    // equivalent: | and ∣ have the same cells. With no blanks it is read as the operation sign ∣.
    let expr = "<math><mi>P</mi><mo>(</mo><mi>A</mi><mo>∣</mo><mi>B</mi><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠠⠏⠷⠠⠁⠳⠠⠃⠾")?;
    Ok(())
}

#[test]
fn ratio_21_34() -> Result<()> {
    let expr = "<math><mn>1</mn><mo>:</mo><mn>2</mn><mo>∷</mo><mn>3</mn><mo>:</mo><mn>6</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠀⠐⠂⠀⠼⠆⠀⠰⠆⠀⠼⠒⠀⠐⠂⠀⠼⠖")?;
    return Ok(());
}

#[test]
fn ratio_21_35() -> Result<()> {
    let expr = "<math><mi>a</mi><mo>+</mo><mi>b</mi><mo>:</mo><mi>b</mi><mo>∷</mo><mi>c</mi><mo>+</mo><mi>d</mi><mo>:</mo><mi>d</mi></math>";
    test_from_braille("Nemeth", expr, "⠁⠬⠃⠀⠐⠂⠀⠃⠀⠰⠆⠀⠉⠬⠙⠀⠐⠂⠀⠙")?;
    return Ok(());
}

#[test]
fn space_after_punct_bug_152() -> Result<()> {
    let expr = "<math><mn>7</mn><mover><mo>=</mo><mo>?</mo></mover><mn>8</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠶⠀⠐⠨⠅⠣⠸⠦⠻⠀⠼⠦")?;
    return Ok(());
}

#[test]
fn arrow_lesson_9_5_1() -> Result<()> {
    let expr = "<math><mi>A</mi><mo>→</mo><mi>B</mi></math>";
    test_from_braille("Nemeth", expr, "⠠⠁⠀⠫⠕⠀⠠⠃")?;
    Ok(())
}

#[test]
fn not_ratio_nfb_5_7_b_2() -> Result<()> {
    let expr = "<math><mo>{</mo><mi>x</mi><mo>:</mo><mi>x</mi><mo>></mo><mn>0</mn><mo>}</mo></math>";
    test_from_braille("Nemeth", expr, "⠨⠷⠰⠭⠸⠒⠀⠭⠀⠨⠂⠀⠼⠴⠨⠾")?;
    return Ok(());
}

#[test]
fn not_ratio_nfb_5_7_b_4() -> Result<()> {
    let expr = "<math><mi>p</mi><mo>:</mo><mi>r</mi><mo>=</mo><mi>q</mi><mo>:</mo><mi>s</mi></math>";
    test_from_braille("Nemeth", expr, "⠰⠏⠸⠒⠗⠀⠨⠅⠀⠟⠸⠒⠰⠎")?;
    Ok(())
}

#[test]
fn trilinear_not_ratio() -> Result<()> {
    let expr = "<math><mi>a</mi><mo>:</mo><mi>b</mi><mo>:</mo><mi>c</mi></math>";
    test_from_braille("Nemeth", expr, "⠰⠁⠸⠒⠰⠃⠸⠒⠰⠉")?;
    Ok(())
}

#[test]
fn extension_field_not_ratio() -> Result<()> {
    let expr = "<math><mo>[</mo><mi>K</mi><mo>:</mo><mi>F</mi><mo>]</mo></math>";
    test_from_braille("Nemeth", expr, "⠈⠷⠰⠠⠅⠸⠒⠰⠠⠋⠈⠾")?;
    Ok(())
}

#[test]
fn proportional_21_36() -> Result<()> {
    let expr = "<math><mi>x</mi><mo>∝</mo><mi>y</mi></math>";
    test_from_braille("Nemeth", expr, "⠭⠀⠸⠿⠀⠽")?;
    Ok(())
}

#[test]
fn comparison_ops_21_38() -> Result<()> {
    let expr = "<math><mo>{</mo><mi>x</mi><mo>|</mo><mn>0</mn><mo>≤</mo><mi>x</mi><mo>≤</mo><mn>1</mn><mo>}</mo></math>";
    test_from_braille("Nemeth", expr, "⠨⠷⠭⠀⠳⠀⠼⠴⠀⠐⠅⠱⠀⠭⠀⠐⠅⠱⠀⠼⠂⠨⠾")?;
    Ok(())
}

#[test]
fn no_space_comparison_21_40() -> Result<()> {
    let expr = "<math><mo>(</mo><mo>&lt;</mo><mo>,</mo><mo>=</mo><mo>,</mo><mo>&gt;</mo><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠐⠅⠠⠀⠨⠅⠠⠀⠨⠂⠾")?;
    return Ok(());
}

#[test]
fn in_scripts_comparison_21_41() -> Result<()> {
    let expr = "<math>
            <msubsup>
            <mo>∫</mo>
            <mrow><mi>x</mi><mo>=</mo><mi>a</mi></mrow>
            <mrow><mi>x</mi><mo>=</mo><mi>b</mi></mrow>
            </msubsup>
            <mrow>
            <mrow>
                <mi>f</mi>
                <mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow>
            </mrow>
            <mi>d</mi>
            <mi>x</mi>
            </mrow>
        </math>";
    test_from_braille("Nemeth", expr, "⠮⠰⠭⠀⠰⠨⠅⠀⠁⠘⠭⠀⠘⠨⠅⠀⠃⠐⠋⠷⠭⠾⠙⠭")?;
    return Ok(());
}

#[test]
fn degrees_23_13() -> Result<()> {
    let expr = "<math><mn>90</mn><mo>&#xB0;</mo><mo>+</mo><mn>90</mn><mo>&#xB0;</mo><mo>=</mo><mn>180</mn><mo>&#xB0;</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠔⠴⠘⠨⠡⠐⠬⠔⠴⠘⠨⠡⠀⠨⠅⠀⠼⠂⠦⠴⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn prime_23_38() -> Result<()> {
    let expr = "<math><msubsup><mi>x</mi><mi>i</mi><mo>'</mo></msubsup></math>";
    test_from_braille("Nemeth", expr, "⠭⠄⠰⠊")?;
    Ok(())
}

#[test]
fn prime_23_39() -> Result<()> {
    let expr = "<math><msubsup><mi>x</mi><mn>1</mn><mo>'</mo></msubsup></math>";
    test_from_braille("Nemeth", expr, "⠭⠄⠂")?;
    return Ok(());
}

#[test]
fn prime_23_41() -> Result<()> {
    let expr = "<math><msup><mover><mi>x</mi><mo>&#xAF;</mo></mover><mo>'</mo></msup></math>";
    test_from_braille("Nemeth", expr, "⠭⠱⠄")?;
    Ok(())
}

#[test]
fn prime_23_42() -> Result<()> {
    let expr = "<math><msup><mn>5</mn><mo>'</mo></msup><msup><mn>8</mn><mrow><mo>'</mo><mo>'</mo></mrow></msup></math>";
    test_from_braille("Nemeth", expr, "⠼⠢⠄⠦⠄⠄")?;
    return Ok(());
}

#[test]
fn multipurpose_24_1() -> Result<()> {
    let expr = "<math><mi>x</mi><mn>5</mn></math>";
    test_from_braille("Nemeth", expr, "⠭⠐⠢")?;
    Ok(())
}

#[test]
fn multipurpose_24_2() -> Result<()> {
    let expr = "<math> <mi>x</mi> <mn>.6</mn> </math>";
    test_from_braille("Nemeth", expr, "⠭⠐⠨⠖")?;
    Ok(())
}

#[test]
fn multipurpose_24_5() -> Result<()> {
    let expr = "<math> <msub><mi>c</mi><mn>0</mn></msub> <msup><mn>10</mn><mn>2</mn></msup> <mo>+</mo> <msub><mi>c</mi><mn>1</mn></msub> <mn>10</mn><mo>+</mo> <msub><mi>c</mi><mn>2</mn></msub> </math>";
    test_from_braille("Nemeth", expr, "⠉⠴⠐⠂⠴⠘⠆⠐⠬⠉⠂⠐⠂⠴⠬⠉⠆")?;
    Ok(())
}

#[test]
fn multipurpose_24_12() -> Result<()> {
    let expr = "<math><mn>0.</mn><msub><mi>a</mi><mn>1</mn></msub><msub><mi>a</mi><mn>2</mn></msub><mo>…</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠴⠨⠐⠁⠂⠁⠆⠀⠄⠄⠄")?;
    Ok(())
}

#[test]
fn multipurpose_24_15() -> Result<()> {
    let expr = "<math><mn>3.</mn><mo>+</mo><mn>.4</mn><mo>=</mo><mn>3.4</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠒⠨⠐⠬⠨⠲⠀⠨⠅⠀⠼⠒⠨⠲")?;
    Ok(())
}

#[test]
fn multipurpose_24_16() -> Result<()> {
    let expr = "<math><mo>(</mo><mn>3.</mn><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠒⠨⠐⠾")?;
    Ok(())
}

#[test]
fn multipurpose_24_17() -> Result<()> {
    let expr = "<math><mfrac><mn>1.</mn><mn>2.</mn></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠹⠂⠨⠐⠌⠆⠨⠐⠼")?;
    Ok(())
}

#[test]
fn multipurpose_24_19() -> Result<()> {
    let expr = "<math><mrow><mo>|</mo><mi>x</mi><mo>|</mo></mrow><mrow><mo>|</mo><mi>y</mi><mo>|</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠳⠭⠳⠐⠳⠽⠳")?;
    Ok(())
}

#[test]
fn multipurpose_24_20() -> Result<()> {
    let expr = "<math><mrow><mo>‖</mo><mi>x</mi><mo>‖</mo></mrow><mrow><mo>‖</mo><mi>y</mi><mo>‖</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠳⠳⠭⠳⠳⠐⠳⠳⠽⠳⠳")?;
    Ok(())
}

#[test]
fn multipurpose_24_25() -> Result<()> {
    let expr = "<math><mo>∼</mo><mo>∼</mo><mi>T</mi></math>";
    test_from_braille("Nemeth", expr, "⠈⠱⠐⠈⠱⠠⠞")?;
    return Ok(());
}

#[test]
fn no_multipurpose_lesson_5_2_6() -> Result<()> {
    let expr = "<math><mo>-</mo><mn>10</mn><mo>+</mo><mo>+</mo><mn>5</mn></math>";
    test_from_braille("Nemeth", expr, "⠤⠼⠂⠴⠬⠬⠢")?;
    Ok(())
}

#[test]
fn multipurpose_lesson_5_9_1_1() -> Result<()> {
    let expr = "<math><mi>n</mi><mo>&gt;</mo><mo>&lt;</mo><mn>1</mn></math>";
    test_from_braille("Nemeth", expr, "⠝⠀⠨⠂⠐⠐⠅⠀⠼⠂")?;
    Ok(())
}

#[test]
fn multipurpose_lesson_5_9_2_1() -> Result<()> {
    let expr = "<math><mi>n</mi><mo>&lt;</mo><mo>&gt;</mo><mn>1</mn></math>";
    test_from_braille("Nemeth", expr, "⠝⠀⠐⠅⠐⠨⠂⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn multipurpose_lesson_5_9_2_2() -> Result<()> {
    let expr = "<math><mi>n</mi><mo>&lt;</mo><mo>=</mo><mo>&gt;</mo><mn>1</mn></math>";
    test_from_braille("Nemeth", expr, "⠝⠀⠐⠅⠐⠨⠅⠐⠨⠂⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn lesson_11_24_1() -> Result<()> {
    let expr = "<math><menclose notation='roundedbox'><msup><mi>x</mi><mn>2</mn></msup></menclose></math>";
    test_from_braille("Nemeth", expr, "⠫⠅⠭⠘⠆⠐⠻")?;
    return Ok(());
}

#[test]
fn ms_38_4_8() -> Result<()> {
    // equivalent: the output test has an ms. Braille shows just its quotation marks and text.
    let expr = "<math><mrow><mo>(</mo><mtext>“three”</mtext><mo>)</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠷⠸⠦⠞⠓⠗⠑⠑⠴⠾")?;
    return Ok(());
}

#[test]
fn ms() -> Result<()> {
    // equivalent: the output test has two ms elements. Braille shows just their quotation marks and text.
    let expr = "<math><mtext>&quot;a string&quot;</mtext><mo>,</mo><mtext>‘another string’</mtext></math>";
    test_from_braille("Nemeth", expr, "⠄⠄⠁⠀⠎⠞⠗⠊⠝⠛⠄⠄⠠⠀⠸⠠⠦⠁⠝⠕⠞⠓⠑⠗⠀⠎⠞⠗⠊⠝⠛⠠⠴")?;
    return Ok(());
}

#[test]
fn full_binomial() -> Result<()> {
    let expr = "<math>
    <mo stretchy='false'>(</mo>
    <mi>x</mi>
    <mo>+</mo>
    <mi>a</mi>
    <msup>
        <mo stretchy='false'>)</mo>
        <mrow>
            <mi>n</mi>
        </mrow>
    </msup>
    <mo>=</mo>
    <munderover>
        <mo>∑</mo>
        <mrow>
            <mi>k</mi>
            <mo>=</mo>
            <mn>0</mn>
        </mrow>
        <mrow>
            <mi>n</mi>
        </mrow>
    </munderover>
    <mrow>
        <mo>(</mo>
        <mfrac linethickness='0'>
            <mi>n</mi>
            <mi>k</mi>
        </mfrac>
        <mo>)</mo>
    </mrow>
    <msup>
        <mi>x</mi>
        <mrow>
            <mi>k</mi>
        </mrow>
    </msup>
    <msup>
        <mi>a</mi>
        <mrow>
            <mi>n</mi>
            <mo>−</mo>
            <mi>k</mi>
        </mrow>
    </msup>
</math>
";
    test_from_braille("Nemeth", expr, "⠷⠭⠬⠁⠾⠘⠝⠀⠨⠅⠀⠐⠨⠠⠎⠩⠅⠀⠨⠅⠀⠼⠴⠣⠝⠻⠷⠝⠩⠅⠾⠭⠘⠅⠐⠁⠘⠝⠤⠅")?;
    return Ok(());
}

#[test]
fn number_space_before() -> Result<()> {
    let expr = "<math><mtext>&#xA0;</mtext><mn>2</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠆")?;
    Ok(())
}

#[test]
fn number_space_after() -> Result<()> {
    let expr = "<math><mn>2</mn><mtext>&#xA0;</mtext></math>";
    test_from_braille("Nemeth", expr, "⠼⠆")?;
    Ok(())
}

#[test]
fn number_space_before_and_after() -> Result<()> {
    let expr = "<math><mtext>&#xA0;</mtext><mn>2</mn><mtext>&#xA0;</mtext></math>";
    test_from_braille("Nemeth", expr, "⠼⠆")?;
    Ok(())
}

#[test]
fn tensor_from_mathml_spec() -> Result<()> {
    let expr = "<math>
    <mmultiscripts>
      <mi>R</mi>
      <mi>i</mi> <none></none>
      <none></none> <mi>j</mi>
      <mi>k</mi> <none></none>
      <mi>l</mi> <none></none>
    </mmultiscripts>
    </math>";
    test_from_braille("Nemeth", expr, "⠠⠗⠰⠊⠐⠘⠚⠐⠰⠅⠐⠰⠇")?;
    return Ok(());
}

#[test]
fn perpendicular_17_57() -> Result<()> {
    let expr = "<math><mi>A</mi><mi>B</mi><mo>&#x22A5;</mo><mi>C</mi><mi>D</mi></math>";
    test_from_braille("Nemeth", expr, "⠠⠁⠠⠃⠀⠫⠏⠀⠠⠉⠠⠙")?;
    return Ok(());
}

#[test]
fn chem_HOH_1_1_1_mchem() -> Result<()> {
    let expr = "<math>
      <mi mathvariant='normal'>H</mi>
      <mo>-</mo>
      <mi mathvariant='normal'>O</mi>
      <mo>-</mo>
      <mi mathvariant='normal'>H</mi>
   </math>";
    test_from_braille("Nemeth", expr, "⠠⠓⠸⠒⠻⠠⠕⠸⠒⠻⠠⠓")?;
    return Ok(());
}

#[test]
fn chem_2_5_1_mchem() -> Result<()> {
    let expr = "<math>
        <mrow>
        <mrow><mi>CaC</mi></mrow>
        <msub>
            <mrow><mrow><mpadded width='0'><mphantom><mi>A</mi></mphantom></mpadded></mrow></mrow>
            <mrow><mrow><mpadded height='0'><mn>2</mn></mpadded></mrow></mrow>
        </msub>
        <mrow></mrow>
        <mo>+</mo>
        <mrow></mrow>
        <mn>2</mn>
        <mstyle scriptlevel='0'><mspace width='0.167em'/></mstyle>
        <mrow><mi>HOH</mi></mrow>
        <mrow></mrow>
        <mrow><mo stretchy='false'>&#x27F6;</mo></mrow>
        <mrow></mrow>
        <mrow><mi mathvariant='normal'>H</mi></mrow>
        <mrow><mo>&#x2212;</mo></mrow>
        <mrow><mi mathvariant='normal'>C</mi></mrow>
        <mrow><mo>&#x2261;</mo></mrow>
        <mrow><mi mathvariant='normal'>C</mi></mrow>
        <mrow><mo>&#x2212;</mo></mrow>
        <mrow><mi mathvariant='normal'>H</mi></mrow>
        <mrow></mrow>
        <mo>+</mo>
        <mrow></mrow>
        <mrow><mi>Ca</mi></mrow>
        <mo stretchy='false'>(</mo>
        <mrow><mi>OH</mi></mrow>
        <mo stretchy='false'>)</mo>
        <msub>
            <mrow><mrow><mpadded width='0'><mphantom><mi>A</mi></mphantom></mpadded></mrow></mrow>
            <mrow><mrow><mpadded height='0'><mn>2</mn></mpadded></mrow></mrow>
        </msub>
        </mrow>
    </math>";
    test_from_braille("Nemeth", expr, "⠠⠉⠁⠠⠉⠆⠬⠆⠠⠓⠠⠕⠠⠓⠀⠫⠒⠒⠒⠕⠀⠠⠓⠸⠒⠻⠠⠉⠸⠿⠻⠠⠉⠸⠒⠻⠠⠓⠬⠠⠉⠁⠷⠠⠕⠠⠓⠾⠰⠆")?;
    return Ok(());
}

#[test]
fn punct_after_variables_8_3_2() -> Result<()> {
    // Purpose: two variables are not a word (8.3.2), so the punctuation indicator is used before the period.
    let expr = "<math><mi>b</mi><mi>c</mi><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠃⠉⠸⠲")?;
    return Ok(());
}

#[test]
fn punct_after_function_name_8_2_14() -> Result<()> {
    // Purpose: the punctuation indicator is used after an abbreviated function name (8.2.14) -- it is not a word.
    let expr = "<math><mi>sin</mi><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠎⠊⠝⠸⠲")?;
    return Ok(());
}

#[test]
fn punct_after_word_8_3_2() -> Result<()> {
    // Purpose: the punctuation indicator is not used after a word (8.3.2), including a word in the middle of an mtext.
    let expr = "<math><mtext>and so</mtext><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠁⠝⠙⠀⠎⠕⠲")?;
    return Ok(());
}

#[test]
fn punct_after_multiletter_mi_8_3_2() -> Result<()> {
    // Purpose: a multi-letter mi that is not a function name (here, a unit abbreviation) is treated as a word (8.3.2).
    let expr = "<math><mi>ft</mi><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠋⠞⠲")?;
    return Ok(());
}

#[test]
fn row_matrix_minus_3_3_3() -> Result<()> {
    // Purpose: the numeric indicator is used after a minus that follows the left grouping symbol of a matrix (3.3.3).
    // equivalent: the output test has a table with one row. Braille shows just a blank between the entries.
    let expr = "<math><mrow><mo>[</mo><mrow><mo>-</mo><mn>2</mn><mo>&#xA0;</mo><mn>3</mn></mrow><mo>]</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠈⠷⠤⠼⠆⠀⠼⠒⠈⠾")?;
    return Ok(());
}

#[test]
fn row_matrix_power_3_3_3() -> Result<()> {
    // Purpose: a number that is the base of a power at the start of a row matrix still follows the grouping symbol,
    // so it gets the numeric indicator (3.3.3).
    // equivalent: the output test has a table with one row. Braille shows just a blank between the entries.
    let expr = "<math><mrow><mo>[</mo><mrow><msup><mn>2</mn><mn>3</mn></msup><mo>&#xA0;</mo><mn>4</mn></mrow><mo>]</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠈⠷⠼⠆⠘⠒⠀⠼⠲⠈⠾")?;
    return Ok(());
}

#[test]
fn row_matrix_number_not_first_3_3_3() -> Result<()> {
    // Purpose: only a number at the start of the first entry gets the numeric indicator; the 3 in "x+3" does not.
    // equivalent: the output test has a table with one row. Braille shows just a blank between the entries.
    let expr = "<math><mrow><mo>[</mo><mrow><mi>x</mi><mo>+</mo><mn>3</mn><mo>&#xA0;</mo><mn>4</mn></mrow><mo>]</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠈⠷⠭⠬⠒⠀⠼⠲⠈⠾")?;
    return Ok(());
}

/// The punctuation indicator ends a script.
#[test]
fn punctuation_after_script_14_68() -> Result<()> {
    // input only: Example 14-68 has no output test.
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠭⠘⠆⠸⠲")?;
    return Ok(());
}

/// The punctuation indicator ends a script that ends with an operator.
#[test]
fn punctuation_after_charge() -> Result<()> {
    // input only: Rule 14.8.2 for a script that ends with a plus sign.
    let expr = "<math><msup><mi>x</mi><mo>+</mo></msup><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠭⠘⠬⠸⠲")?;
    return Ok(());
}

/// A level indicator before the punctuation indicator keeps the punctuation in the script.
#[test]
fn punctuation_in_script_14_67() -> Result<()> {
    // input only: only the apostrophe of Example 14-67.
    let expr = "<math><msup><mi>a</mi><mrow><mi>n</mi><mtext>&#x2019;s</mtext></mrow></msup></math>";
    test_from_braille("Nemeth", expr, "⠁⠘⠝⠘⠸⠄⠎")?;
    return Ok(());
}

/// Nothing is quoted at the start of a script, so ⠸⠴ is the empty set and not a quotation mark.
#[test]
fn empty_set_in_script() -> Result<()> {
    // input only: no output test has an empty set as a script.
    let expr = "<math><msub><mi>x</mi><mi>&#x2205;</mi></msub></math>";
    test_from_braille("Nemeth", expr, "⠭⠰⠸⠴")?;
    return Ok(());
}

/// Two cells of dots 36 before a numeric indicator are a dash, not two minus signs.
#[test]
fn short_dash_8_37() -> Result<()> {
    // equivalent: the output test (ex_8_37) has an en dash. The short dash has the same cells for both dashes.
    let expr = "<math><mn>6.5</mn><mo>&#x2014;</mo><mn>7.5</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠖⠨⠢⠤⠤⠼⠶⠨⠢")?;
    return Ok(());
}

/// A decimal point can be by itself before a long dash.
#[test]
fn decimal_point_before_long_dash_8_61() -> Result<()> {
    // equivalent: the output test (ex_8_61) has an underlined space for the long dash. The character for a long dash has the same cells.
    // The period at its end is literary.
    let expr = "<math><mn>4</mn><mo>%</mo><mo>=</mo><mo>.</mo><mo>&#x2015;</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠲⠈⠴⠀⠨⠅⠀⠨⠐⠤⠤⠤⠤")?;
    return Ok(());
}

/// A script, prime, bar, or numeric subscript after some variables is on the last one.
#[test]
fn script_on_last_letter() -> Result<()> {
    // input only: no output test has just this.
    let expr = "<math><mi>a</mi><msup><mi>x</mi><mn>2</mn></msup></math>";
    test_from_braille("Nemeth", expr, "⠁⠭⠘⠆")?;
    // input only: no output test has just this.
    let expr = "<math><mi>x</mi><msub><mi>y</mi><mn>2</mn></msub></math>";
    test_from_braille("Nemeth", expr, "⠭⠽⠆")?;
    // input only: no output test has just this.
    let expr = "<math><mi>x</mi><msup><mi>y</mi><mo>&#x2032;</mo></msup></math>";
    test_from_braille("Nemeth", expr, "⠭⠽⠄")?;
    // input only: no output test has just this.
    let expr = "<math><mi>a</mi><mover><mi>b</mi><mo>&#xAF;</mo></mover></math>";
    test_from_braille("Nemeth", expr, "⠁⠃⠱")?;
    // input only: no output test has just this.
    let expr = "<math><mi>m</mi><msup><mi>l</mi><mn>2</mn></msup></math>";
    test_from_braille("Nemeth", expr, "⠍⠇⠘⠆")?;
    return Ok(());
}

/// A script after a function name is on all of it, also for names that only definitions.yaml has.
#[test]
fn script_on_function_name() -> Result<()> {
    // input only: no output test has these functions.
    let expr = "<math><msub><mi>coth</mi><mn>2</mn></msub><mo>&#xA0;</mo><mi>x</mi></math>";
    test_from_braille("Nemeth", expr, "⠉⠕⠞⠓⠆⠀⠭")?;
    // input only: no output test has these functions.
    let expr = "<math><msup><mi>sech</mi><mn>2</mn></msup><mo>&#xA0;</mo><mi>x</mi></math>";
    test_from_braille("Nemeth", expr, "⠎⠑⠉⠓⠘⠆⠀⠭")?;
    return Ok(());
}

/// Variables right before a function name are not part of it.
#[test]
fn variables_before_function_name() -> Result<()> {
    // input only: no output test has just this.
    let expr = "<math><mi>b</mi><mi>c</mi><mi>cos</mi><mo>&#xA0;</mo><mi>A</mi></math>";
    test_from_braille("Nemeth", expr, "⠃⠉⠉⠕⠎⠀⠠⠁")?;
    // input only: no output test has just this.
    let expr = "<math><mi>x</mi><mi>sin</mi><mo>&#xA0;</mo><mi>y</mi></math>";
    test_from_braille("Nemeth", expr, "⠭⠎⠊⠝⠀⠽")?;
    return Ok(());
}

/// After a number and a blank, a script after the symbol for a unit is on all of it.
#[test]
fn script_on_unit() -> Result<()> {
    // input only: no output test has a unit with a script.
    let expr = "<math><mn>5</mn><mo>&#xA0;</mo><msup><mi>cm</mi><mn>2</mn></msup></math>";
    test_from_braille("Nemeth", expr, "⠼⠢⠀⠉⠍⠘⠆")?;
    // input only: no output test has a unit with a script.
    let expr = "<math><mn>5</mn><mo>&#xA0;</mo><mi>kHz</mi></math>";
    test_from_braille("Nemeth", expr, "⠼⠢⠀⠅⠠⠓⠵")?;
    return Ok(());
}

/// ⠲ after an abbreviation is a period and not a 4, also with a script (Examples 10-28 and 10-29).
#[test]
fn abbreviation_with_period_10_28() -> Result<()> {
    // input only: no output test has abbreviations with a period like those in Rule 10.
    let expr = "<math><mn>9</mn><mo>&#xA0;</mo><msup><mrow><mi>ft</mi><mo>.</mo></mrow><mn>2</mn></msup></math>";
    test_from_braille("Nemeth", expr, "⠼⠔⠀⠋⠞⠲⠘⠆")?;
    // input only: no output test has abbreviations with a period like those in Rule 10.
    let expr = "<math><msup><mrow><mi>m</mi><mo>.</mo></mrow><mn>2</mn></msup></math>";
    test_from_braille("Nemeth", expr, "⠰⠍⠲⠘⠆")?;
    return Ok(());
}

/// `min` and `sec` are units here and not functions (Example 10-35).
#[test]
fn abbreviations_with_slash_10_35() -> Result<()> {
    // input only: no output test has abbreviations with a period like those in Rule 10.
    let expr = "<math><mn>6</mn><mo>&#xA0;</mo><mi>min</mi><mo>.</mo><mo>/</mo><mn>360</mn><mo>&#xA0;</mo><mi>sec</mi><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠖⠀⠍⠊⠝⠲⠸⠌⠒⠖⠴⠀⠎⠑⠉⠲")?;
    return Ok(());
}

/// A letter with an English-letter indicator is an abbreviation when ⠲ is after it (Example 10-27).
#[test]
fn abbreviations_in_fraction_10_27() -> Result<()> {
    // input only: no output test has abbreviations with a period like those in Rule 10.
    let expr = "<math><mfrac><mrow><mi>w</mi><mo>.</mo></mrow><mrow><mi>v</mi><mo>.</mo></mrow></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠹⠰⠺⠲⠌⠰⠧⠲⠼")?;
    return Ok(());
}

/// A filled shape is not a bold arrow, and only an arrow or comparison sign has blanks that are not part of the math.
#[test]
fn filled_shape_is_not_an_arrow() -> Result<()> {
    // input only: no output test has a filled pentagon.
    let expr = "<math><mi>a</mi><mo>&#x2B1F;</mo><mi>b</mi></math>";
    test_from_braille("Nemeth", expr, "⠁⠫⠸⠢⠃")?;
    // input only: no output test has the equilibrium arrows of Unicode 17.
    let expr = "<math><mi>x</mi><mo>&#x1F8D1;</mo><mi>y</mi></math>";
    test_from_braille("Nemeth", expr, "⠭⠀⠫⠒⠒⠒⠈⠕⠫⠠⠪⠒⠒⠒⠀⠽")?;
    return Ok(());
}

/// A unit has a blank before it, and its exponent is on all of it (Examples 10-40 and 10-48).
#[test]
fn unit_after_number_10_48() -> Result<()> {
    // input only: no output test has abbreviations like those in Rule 10.
    let expr = "<math><msup><mrow><mo>(</mo><mn>3</mn><mo>&#xA0;</mo><mi>yd</mi><mo>)</mo></mrow><mn>2</mn></msup><mo>=</mo><mn>9</mn><mo>&#xA0;</mo><msup><mi>yd</mi><mn>2</mn></msup></math>";
    test_from_braille("Nemeth", expr, "⠷⠒⠀⠽⠙⠾⠘⠆⠀⠨⠅⠀⠼⠔⠀⠽⠙⠘⠆")?;
    return Ok(());
}

/// A unit can be after a fence or a fraction (Examples 10-49 and 10-50).
#[test]
fn unit_after_fence_or_fraction_10_49() -> Result<()> {
    // input only: no output test has abbreviations like those in Rule 10.
    let expr = "<math><mrow><mo>(</mo><mn>2</mn><mi>x</mi><mo>-</mo><mn>3</mn><mi>y</mi><mo>)</mo></mrow><mo>&#xA0;</mo><mi>mi</mi><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠆⠭⠤⠒⠽⠾⠀⠍⠊⠲")?;
    // input only: no output test has abbreviations like those in Rule 10.
    let expr = "<math><mfrac><mn>1</mn><mn>2</mn></mfrac><mo>&#xA0;</mo><mi>hr</mi><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠹⠂⠌⠆⠼⠀⠓⠗⠲")?;
    return Ok(());
}

/// Each letter of an abbreviation can have a period (Example 10-9).
#[test]
fn unit_with_periods_10_9() -> Result<()> {
    let expr = "<math><mn>10.5</mn><mo>&#xA0;</mo><mi>m.p.h.</mi></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠴⠨⠢⠀⠍⠲⠏⠲⠓⠲")?;
    return Ok(());
}

/// The first word of a unit is an abbreviation too, with and without a blank after it (Examples 10-52 and 10-53).
#[test]
fn unit_with_two_words_10_52() -> Result<()> {
    // equivalent: the abbreviations are one mtext in the output test (ex_10_52). Braille does not show that.
    let expr = "<math><mn>1.2</mn><mo>&#xA0;</mo><mi>sq</mi><mo>.</mo><mo>&#xA0;</mo><mi>ft</mi><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠨⠆⠀⠎⠟⠲⠀⠋⠞⠲")?;
    // Example 10-53. The abbreviations are one mtext in the output test, which is the same after canonicalization.
    let expr = "<math><mn>1.2</mn><mo>&#xA0;</mo><mi>sq</mi><mo>.</mo><mi>ft</mi><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠨⠆⠀⠎⠟⠲⠋⠞⠲")?;
    return Ok(());
}

/// Units can be in a fraction, also with no number (Examples 10-36, 10-42, and 10-51).
#[test]
fn units_in_fraction_10_36() -> Result<()> {
    // input only: no output test has abbreviations like those in Rule 10.
    let expr = "<math><mfrac><mrow><mn>1</mn><mo>&#xA0;</mo><mi>hr</mi><mo>.</mo></mrow><mrow><mn>60</mn><mo>&#xA0;</mo><mi>min</mi><mo>.</mo></mrow></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠹⠂⠀⠓⠗⠲⠌⠖⠴⠀⠍⠊⠝⠲⠼")?;
    // input only: no output test has abbreviations like those in Rule 10.
    let expr = "<math><mfrac><mrow><mi>ft</mi><mo>.</mo></mrow><mrow><mi>sec</mi><mo>.</mo></mrow></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠹⠋⠞⠲⠌⠎⠑⠉⠲⠼")?;
    // input only: no output test has abbreviations like those in Rule 10.
    let expr = "<math><mfrac><msup><mi>cm</mi><mn>2</mn></msup><mi>s</mi></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠹⠉⠍⠘⠆⠐⠌⠰⠎⠼")?;
    return Ok(());
}

/// The English-letter indicator of a unit with one letter is not a subscript on the dot or slash before it (Examples 10-56 and 10-57).
#[test]
fn units_with_dot_and_slash_10_57() -> Result<()> {
    // input only: no output test has abbreviations like those in Rule 10.
    let expr = "<math><mn>1</mn><mo>&#xA0;</mo><mi>kg</mi><mo>&#x22C5;</mo><msup><mi>m</mi><mn>2</mn></msup><mo>/</mo><msup><mi>s</mi><mn>2</mn></msup></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠀⠅⠛⠡⠰⠍⠘⠆⠐⠸⠌⠰⠎⠘⠆")?;
    // input only: no output test has abbreviations like those in Rule 10.
    let expr = "<math><mn>1</mn><mrow><mo>(</mo><mi>kg</mi><mo>&#x22C5;</mo><mi>m</mi><mo>/</mo><msup><mi>s</mi><mn>2</mn></msup><mo>)</mo></mrow><mo>&#x22C5;</mo><mi>m</mi></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠷⠅⠛⠡⠰⠍⠸⠌⠰⠎⠘⠆⠐⠾⠡⠰⠍")?;
    // input only: no output test has abbreviations like those in Rule 10.
    let expr = "<math><mrow><mo>(</mo><mi>W</mi><mo>&#x22C5;</mo><mi>h</mi><mo>)</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠷⠰⠠⠺⠡⠰⠓⠾")?;
    return Ok(());
}

/// With nothing that shows that they are a unit, letters are variables, also when they could be the symbol for one.
#[test]
fn letters_that_are_not_a_unit() -> Result<()> {
    // input only: no output test has just this.
    let expr = "<math><mi>E</mi><mo>=</mo><mi>m</mi><msup><mi>l</mi><mn>2</mn></msup></math>";
    test_from_braille("Nemeth", expr, "⠠⠑⠀⠨⠅⠀⠍⠇⠘⠆")?;
    // input only: no output test has just this.
    let expr = "<math><mn>3</mn><mi>m</mi><msup><mi>l</mi><mn>2</mn></msup></math>";
    test_from_braille("Nemeth", expr, "⠼⠒⠍⠇⠘⠆")?;
    // input only: no output test has just this.
    let expr = "<math><mi>x</mi><mo>/</mo><mi>c</mi><msup><mi>d</mi><mn>2</mn></msup></math>";
    test_from_braille("Nemeth", expr, "⠭⠸⠌⠉⠙⠘⠆")?;
    return Ok(());
}

/// With no ⠰ the subscript is on just the last letter, also when the cell could be a period.
#[test]
fn letters_with_numeric_subscript_14_6() -> Result<()> {
    // input only: no output test has this.
    let expr = "<math><mi>a</mi><mi>b</mi><msub><mi>c</mi><mn>4</mn></msub></math>";
    test_from_braille("Nemeth", expr, "⠁⠃⠉⠲")?;
    // input only: no output test has this.
    let expr = "<math><mi>a</mi><msub><mi>b</mi><mn>4</mn></msub></math>";
    test_from_braille("Nemeth", expr, "⠁⠃⠲")?;
    return Ok(());
}

/// Letters next to each other are variables, unless they are a likely word or have a blank that only a word explains.
#[test]
fn letters_are_variables_or_word() -> Result<()> {
    // input only: no output test has this.
    let expr = "<math><mi>x</mi><mi>y</mi><mo>=</mo><mi>a</mi><mi>b</mi></math>";
    test_from_braille("Nemeth", expr, "⠭⠽⠀⠨⠅⠀⠁⠃")?;
    // input only: no output test has this.
    let expr = "<math><mi>x</mi><mo>&#xA0;</mo><mi>or</mi><mo>&#xA0;</mo><mi>y</mi></math>";
    test_from_braille("Nemeth", expr, "⠭⠀⠕⠗⠀⠽")?;
    // input only: no output test has this.
    let expr = "<math><mi>velocity</mi></math>";
    test_from_braille("Nemeth", expr, "⠧⠑⠇⠕⠉⠊⠞⠽")?;
    return Ok(());
}

/// The blank after a function name is missing, so the letters after it are variables. They are the rest of a word in `single`.
#[test]
fn function_name_with_variables_and_no_blank() -> Result<()> {
    // input only: the braille has a blank missing.
    let expr = "<math><mi>sin</mi><mi>x</mi></math>";
    test_from_braille("Nemeth", expr, "⠎⠊⠝⠭")?;
    // input only: the braille has a blank missing.
    let expr = "<math><mi>sin</mi><mi>a</mi><mi>b</mi></math>";
    test_from_braille("Nemeth", expr, "⠎⠊⠝⠁⠃")?;
    // input only: the braille has a blank missing.
    let expr = "<math><mi>log</mi><mi>x</mi><mi>y</mi><mi>z</mi></math>";
    test_from_braille("Nemeth", expr, "⠇⠕⠛⠭⠽⠵")?;
    // input only: no output test has this.
    let expr = "<math><mi>single</mi></math>";
    test_from_braille("Nemeth", expr, "⠎⠊⠝⠛⠇⠑")?;
    return Ok(());
}

/// Variables have no blank before a function name. The argument after its blank is variables too.
#[test]
fn variables_around_function_name() -> Result<()> {
    // input only: no output test has this.
    let expr = "<math><mi>n</mi><mi>ln</mi><mo>&#xA0;</mo><mi>x</mi></math>";
    test_from_braille("Nemeth", expr, "⠝⠇⠝⠀⠭")?;
    // input only: no output test has this.
    let expr = "<math><msup><mi>sin</mi><mn>2</mn></msup><mo>&#xA0;</mo><mi>a</mi><mi>b</mi></math>";
    test_from_braille("Nemeth", expr, "⠎⠊⠝⠘⠆⠀⠁⠃")?;
    return Ok(());
}

/// A Roman numeral with the English-letter indicator is like a single letter (Example 3-102). i and i as a subscript are variables.
#[test]
fn lowercase_roman_numeral_3_102() -> Result<()> {
    // input only: no output test has this example.
    let expr = "<math><mi>ii</mi><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠰⠊⠊⠸⠲")?;
    // input only: no output test has this.
    let expr = "<math><msub><mi>a</mi><mrow><mi>i</mi><mi>i</mi></mrow></msub></math>";
    test_from_braille("Nemeth", expr, "⠁⠰⠊⠊")?;
    return Ok(());
}

/// The end-of-proof icon is the same for all the shapes that print has (Example 23-10).
#[test]
fn end_of_proof_icon_23_10() -> Result<()> {
    // input only: the output side has ⠸⠳ for this.
    let expr = "<math><mi>x</mi><mo>&#xA0;</mo><mo>∎</mo></math>";
    test_from_braille("Nemeth", expr, "⠭⠀⠈⠫⠟⠑⠙")?;
    return Ok(());
}

/// The blanks between the entries of a matrix do not make words of the entries.
#[test]
fn variables_in_matrix() -> Result<()> {
    // input only: no output test has this.
    let expr = "<math><mrow><mo>(</mo><mtable><mtr><mtd><mi>a</mi><mi>b</mi></mtd><mtd><mi>c</mi><mi>d</mi></mtd></mtr><mtr><mtd><mi>e</mi><mi>f</mi></mtd><mtd><mi>g</mi><mi>h</mi></mtd></mtr></mtable><mo>)</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠠⠷⠁⠃⠀⠉⠙⣍⠑⠋⠀⠛⠓⠠⠾")?;
    return Ok(());
}

#[test]
fn cancellation_12_3() -> Result<()> {
    // Example 12-3, linear form: what is canceled is between ⠪ and ⠻.
    let expr = "<math><mfrac><menclose notation='updiagonalstrike'><mrow><mo>(</mo><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>)</mo></mrow></menclose><mrow><menclose notation='updiagonalstrike'><mrow><mo>(</mo><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>)</mo></mrow></menclose><mrow><mo>(</mo><mrow><mi>y</mi><mo>+</mo><mi>z</mi></mrow><mo>)</mo></mrow></mrow></mfrac><mo>=</mo><mfrac><mn>1</mn><mrow><mi>y</mi><mo>+</mo><mi>z</mi></mrow></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠹⠪⠷⠭⠬⠽⠾⠻⠌⠪⠷⠭⠬⠽⠾⠻⠷⠽⠬⠵⠾⠼⠀⠨⠅⠀⠹⠂⠌⠽⠬⠵⠼")?;
    return Ok(());
}

#[test]
fn cancellation_12_5() -> Result<()> {
    // Example 12-5, linear form: letters that are canceled one at a time each have their own indicators.
    let expr = "<math><mfrac><mrow><menclose notation='updiagonalstrike'><mi>x</mi></menclose><menclose notation='updiagonalstrike'><mi>y</mi></menclose></mrow><mrow><menclose notation='updiagonalstrike'><mi>x</mi></menclose><menclose notation='updiagonalstrike'><mi>y</mi></menclose><mi>z</mi></mrow></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠹⠪⠭⠻⠪⠽⠻⠌⠪⠭⠻⠪⠽⠻⠵⠼")?;
    return Ok(());
}

#[test]
fn cancellation_14_100() -> Result<()> {
    // Example 14-100: the cancellation indicators are both on the baseline, so ⠐ comes before each of them.
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup><menclose notation='updiagonalstrike'><msup><mi>y</mi><mn>2</mn></msup></menclose></math>";
    test_from_braille("Nemeth", expr, "⠭⠘⠆⠐⠪⠽⠘⠆⠐⠻")?;
    return Ok(());
}

/// A unit has a blank after it before a sign of operation (Rule 10.6.1).
#[test]
fn unit_before_minus_10_46() -> Result<()> {
    // Example 10-46: the blank between "yds" and the minus is only braille spacing.
    let expr = "<math><mn>6</mn><mo>&#xA0;</mo><mi>yds</mi><mo>-</mo><mn>2</mn><mo>&#xA0;</mo><mi>ft</mi></math>";
    test_from_braille("Nemeth", expr, "⠼⠖⠀⠽⠙⠎⠀⠤⠼⠆⠀⠋⠞")?;
    return Ok(());
}

/// A unit with an exponent has a blank after it before a sign of operation (Rule 10.6.1).
#[test]
fn unit_with_exponent_before_plus_10_48() -> Result<()> {
    // Example 10-48: the exponent does not return to the baseline before the blank, and the blank before ⠬ is only braille spacing.
    let expr = "<math><mn>5</mn><mo>&#xA0;</mo><msup><mi>ft</mi><mn>2</mn></msup><mo>+</mo><mn>4</mn><mo>&#xA0;</mo><msup><mi>ft</mi><mn>2</mn></msup><mo>+</mo><mn>2</mn><mo>&#xA0;</mo><msup><mi>ft</mi><mn>2</mn></msup></math>";
    test_from_braille("Nemeth", expr, "⠼⠢⠀⠋⠞⠘⠆⠀⠬⠲⠀⠋⠞⠘⠆⠀⠬⠆⠀⠋⠞⠘⠆")?;
    return Ok(());
}

/// Canceled units with exponents, and a multiplication dot with a blank before it (Rules 10.6.2 and 12).
#[test]
fn canceled_units_10_51() -> Result<()> {
    // Example 10-51, linear form: the blank before a canceled unit is before the ⠪, and the exponent of "in." is ⠘⠒, not ⠘⠼⠒.
    let expr = "<math><mn>7888</mn><mo>&#xA0;</mo><menclose notation='updiagonalstrike'><msup><mrow><mi>in</mi><mo>.</mo></mrow><mn>3</mn></msup></menclose><mo>&#x22C5;</mo><mfrac><mrow><mn>1</mn><mo>&#xA0;</mo><msup><mi>ft</mi><mn>3</mn></msup></mrow><mrow><mn>1728</mn><mo>&#xA0;</mo><menclose notation='updiagonalstrike'><msup><mrow><mi>in</mi><mo>.</mo></mrow><mn>3</mn></msup></menclose></mrow></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠼⠶⠦⠦⠦⠀⠪⠊⠝⠲⠘⠒⠐⠻⠀⠡⠹⠂⠀⠋⠞⠘⠒⠐⠌⠂⠶⠆⠦⠀⠪⠊⠝⠲⠘⠒⠐⠻⠼")?;
    return Ok(());
}

#[test]
fn question_mark_ends_question() -> Result<()> {
    // A "?" at the end, after a number, ends a question: it is punctuation (⠸⠦), not the omission symbol.
    // Temml marks it as postfix, which shouldn't matter.
    let expr = r#"<math><mi>x</mi><mo>=</mo><mn>5</mn><mo form="postfix">?</mo></math>"#;
    test_from_braille("Nemeth", expr, "⠭⠀⠨⠅⠀⠼⠢⠸⠦")?;
    return Ok(());
}

#[test]
fn omitted_operation_is_unspaced() -> Result<()> {
    // A "?" between two numbers is spaced like a comparison sign only when there is no other comparison sign;
    // here there is an "=", so the "?" stands for an operation sign and is unspaced (11.1.4, UEB GTM 3.6 "3 □ 7 = 10").
    let expr = r#"<math><mn>3</mn><mo>?</mo><mn>7</mn><mo>=</mo><mn>10</mn></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠒⠿⠶⠀⠨⠅⠀⠼⠂⠴")?;
    return Ok(());
}

#[test]
fn blank_space_for_comparison_is_spaced() -> Result<()> {
    // A wide space between two numbers, with no comparison sign anywhere, stands for one, so the omission is spaced (11-16).
    // equivalent: all signs of omission have the same cells, so the space is read as a "?".
    let expr = r#"<math><mn>12</mn><mo>?</mo><mn>4</mn></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠂⠆⠀⠿⠀⠼⠲")?;
    return Ok(());
}

#[test]
fn left_sup_after_subsup() -> Result<()> {
    // Not a book example: like 14-103, but the right scripts are an msubsup.
    // A left script that follows a right script needs the multipurpose indicator (24.1d)
    let expr = "<math><msubsup><mi>p</mi><mi>a</mi><mi>b</mi></msubsup>
        <mmultiscripts><mi>q</mi><mprescripts/><none/><mi>c</mi></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠏⠰⠁⠘⠃⠐⠘⠉⠐⠟")?;
    return Ok(());
}

#[test]
fn such_that_and_divides_bars() -> Result<()> {
    // LaTeX's \mid (U+2223) is used for both meanings: in a set, the first one means "such that", a sign of comparison
    // that is spaced (Nemeth 21.7); the second one means "divides", an operation sign that is unspaced (20-19).
    // equivalent: ∣ and | have the same cells. With a blank on each side it is read as |.
    let expr = "<math><mo>{</mo><mi>n</mi><mo>∈</mo><mi>ℕ</mi><mo>|</mo><mn>3</mn><mo>∣</mo><mi>n</mi>
        <mo>}</mo></math>";
    test_from_braille("Nemeth", expr, "⠨⠷⠝⠀⠈⠑⠀⠠⠸⠰⠠⠝⠀⠳⠀⠼⠒⠳⠝⠨⠾")?;
    return Ok(());
}

#[test]
fn triple_prime_23_36() -> Result<()> {
    // ‴ is three primes (it was in the table with ASCII periods).
    // Nemeth 2022 Example 23-36: Triple Prime
    let expr = r#"<math><msup><mi>x</mi><mo>‴</mo></msup></math>"#;
    test_from_braille("Nemeth", expr, "⠭⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn per_mille_23_33() -> Result<()> {
    // ‰ is ⠈⠴⠴ (it was in the table as ASCII braille).
    // Nemeth 2022 Example 23-33: Per Mille Symbol
    let expr = r#"<math><mn>10</mn><mo>‰</mo></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠂⠴⠈⠴⠴")?;
    return Ok(());
}

#[test]
fn angstrom_23_1() -> Result<()> {
    // Å is ⠈⠠⠁: the ⠈ goes before the capital indicator.
    // Nemeth 2022 Example 23-1: Angstrom
    let expr = r#"<math>
        <mn>1</mn><mo>/</mo><mn>10,000</mn><mtext>&#xA0;</mtext><mi>μ</mi>
        <mo>=</mo><mn>1</mn><mtext>&#xA0;</mtext><mi>Å</mi>
    </math>"#;
    test_from_braille("Nemeth", expr, "⠼⠂⠸⠌⠂⠴⠠⠴⠴⠴⠀⠨⠍⠀⠨⠅⠀⠼⠂⠀⠈⠠⠁")?;
    return Ok(());
}

#[test]
fn two_and_three_dots_over_15_79() -> Result<()> {
    // ¨ and ⃛ (two and three dots over a letter) are modifiers ⠡⠡ and ⠡⠡⠡.
    // Nemeth 2022 Example 15-79: x with Two Superscribed Dots
    let expr = r#"<math><mover><mi>x</mi><mo>¨</mo></mover></math>"#;
    test_from_braille("Nemeth", expr, "⠐⠭⠣⠡⠡⠻")?;
    // Nemeth 2022 Example 15-80: x with Three Superscribed Dots
    let expr = r#"<math><mover><mi>x</mi><mo>⃛</mo></mover></math>"#;
    test_from_braille("Nemeth", expr, "⠐⠭⠣⠡⠡⠡⠻")?;
    return Ok(());
}

#[test]
fn arc_over_15_54() -> Result<()> {
    // ⌢ over letters is the arc ⠫⠁.
    // Nemeth 2022 Example 15-54: AB with Superscribed Arc Concave Downward
    let expr = r#"<math><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo>⌢</mo></mover></math>"#;
    test_from_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠣⠫⠁⠻")?;
    return Ok(());
}

#[test]
fn circle_with_bar_17_33() -> Result<()> {
    // ⌽ is a circle with a vertical bar over it.
    // Nemeth 2022 Example 17-33: Circle with Superposed Vertical Bar
    let expr = r#"<math><mo>⌽</mo></math>"#;
    test_from_braille("Nemeth", expr, "⠳⠈⠫⠉⠻")?;
    return Ok(());
}

#[test]
fn star_operation_20_30() -> Result<()> {
    // ✩ is the star shape ⠫⠎.
    // Nemeth 2022 Example 20-30: Star as Operation Sign
    // equivalent: ✩ and ⋆ have the same cells.
    let expr = r#"<math><mi>A</mi><mo>⋆</mo><mi>B</mi></math>"#;
    test_from_braille("Nemeth", expr, "⠠⠁⠫⠎⠠⠃")?;
    return Ok(());
}

#[test]
fn two_way_harpoons_22_44() -> Result<()> {
    // ⥎ ⥐ ⥊ ⥋: two-way arrows with barbs.
    // Nemeth 2022 Example 22-44: Two-Way Arrow with Upper Barbs Only
    let expr = r#"<math><mo>⥎</mo></math>"#;
    test_from_braille("Nemeth", expr, "⠫⠈⠪⠒⠒⠈⠕")?;
    // Nemeth 2022 Example 22-45: Two-Way Arrow with Lower Barbs Only
    let expr = r#"<math><mo>⥐</mo></math>"#;
    test_from_braille("Nemeth", expr, "⠫⠠⠪⠒⠒⠠⠕")?;
    // Nemeth 2022 Example 22-46: Arrow with Left Upper and Right Lower Barbs
    let expr = r#"<math><mo>⥊</mo></math>"#;
    test_from_braille("Nemeth", expr, "⠫⠈⠪⠒⠒⠠⠕")?;
    // Nemeth 2022 Example 22-47: Arrow with Left Lower and Right Upper Barbs
    let expr = r#"<math><mo>⥋</mo></math>"#;
    test_from_braille("Nemeth", expr, "⠫⠠⠪⠒⠒⠈⠕")?;
    return Ok(());
}

#[test]
fn crossed_r_23_4() -> Result<()> {
    // ℞ is ⠈⠠⠗.
    // Nemeth 2022 Example 23-4: Crossed R
    let expr = r#"<math>
        <mo>℞</mo><mo>(</mo><msub><mi>P</mi><mn>1</mn></msub><msub><mi>P</mi><mn>2</mn></msub><mo>,</mo>
        <msub><mi>P</mi><mn>3</mn></msub><msub><mi>P</mi><mn>4</mn></msub><mo>)</mo>
    </math>"#;
    test_from_braille("Nemeth", expr, "⠈⠠⠗⠷⠠⠏⠂⠠⠏⠆⠠⠀⠠⠏⠒⠠⠏⠲⠾")?;
    return Ok(());
}

#[test]
fn crossed_lambda_23_5() -> Result<()> {
    // ƛ is ⠈⠨⠇.
    // Nemeth 2022 Example 23-5: Crossed Lambda
    let expr = r#"<math><mi>ƛ</mi><mo>=</mo><mfrac><mi>λ</mi><mrow><mn>2</mn><mi>π</mi></mrow></mfrac></math>"#;
    test_from_braille("Nemeth", expr, "⠈⠨⠇⠀⠨⠅⠀⠹⠨⠇⠌⠆⠨⠏⠼")?;
    return Ok(());
}

#[test]
fn caret_23_3() -> Result<()> {
    // ‸ is ⠸⠣.
    // Nemeth 2022 Example 23-3: Caret
    // equivalent: the caret ‸ and ^ have the same cells.
    let expr = r#"<math><mn>.35</mn><mo>^</mo><mn>73</mn></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠨⠒⠢⠸⠣⠶⠒")?;
    return Ok(());
}

#[test]
fn extended_tilde_21_17() -> Result<()> {
    // 〰 is a comparison sign, so it is spaced.
    // Nemeth 2022 Example 21-17: Extended Tilde
    let expr = r#"<math><mi>x</mi><mo>〰</mo><mi>y</mi></math>"#;
    test_from_braille("Nemeth", expr, "⠭⠀⠈⠠⠱⠀⠽")?;
    return Ok(());
}

#[test]
fn one_letter_abbreviations_3_110() -> Result<()> {
    // 10.4: one-letter abbreviations get the English-letter indicator even when they aren't alone (m/s).
    // Nemeth 2022 Example 3-110: Large Number Grouped by Spacing
    let expr = r#"<math>
        <mi>c</mi>
        <mo>=</mo><mn>299 792 458</mn><mtext>&#xA0;</mtext><mi mathvariant="normal">m</mi><mo>/</mo>
        <mi mathvariant="normal">s</mi>
    </math>"#;
    test_from_braille("Nemeth", expr, "⠉⠀⠨⠅⠀⠼⠆⠔⠔⠀⠶⠔⠆⠀⠲⠢⠦⠀⠰⠍⠸⠌⠰⠎")?;
    return Ok(());
}

#[test]
fn abbreviation_unspaced_in_print_10_39() -> Result<()> {
    // 10.6.1: a space goes between a number and an abbreviation, even when print has none.
    // Nemeth 2022 Example 10-39: Abbreviation Not Spaced in Print
    let expr = r#"<math><mn>26.4</mn><mi>mpg</mi></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠆⠖⠨⠲⠀⠍⠏⠛")?;
    return Ok(());
}

#[test]
fn one_letter_unit_10_18() -> Result<()> {
    // 10.4, 10.6.1: a one-letter unit after a number gets ⠰, and a space before the sign of operation after it.
    // Nemeth 2022 Example 10-18: Single-Letter Abbreviation with No Period
    let expr = r#"<math><mn>10</mn><mtext>&#xA0;</mtext><mi mathvariant="normal">g</mi><mo>+</mo><mn>10</mn>
        <mtext>&#xA0;</mtext><mi mathvariant="normal">g</mi><mo>=</mo><mn>20</mn><mtext>&#xA0;</mtext>
        <mi mathvariant="normal">g</mi></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠂⠴⠀⠰⠛⠀⠬⠂⠴⠀⠰⠛⠀⠨⠅⠀⠼⠆⠴⠀⠰⠛")?;
    return Ok(());
}

#[test]
fn typeform_change_in_numeral_3_40() -> Result<()> {
    // 3.3.5: the numeric indicator is used after a change back to regular type within a numeral.
    // Nemeth 2022 Example 3-40: Number with Two Different Typeforms
    let expr = r#"<math><mn mathvariant="italic">43</mn><mn>56</mn></math>"#;
    test_from_braille("Nemeth", expr, "⠨⠼⠲⠒⠼⠢⠖")?;
    return Ok(());
}

#[test]
fn hyphen_after_abbreviation_3_44() -> Result<()> {
    // 3.3.8: a hyphen in text is not a minus: no space after the abbreviation, and the numeric indicator after it.
    // Nemeth 2022 Example 3-44: Hyphen Between Abbreviation and Number
    let expr = r#"<math><mn>4.5</mn><mtext>&#xA0;mL</mtext><mtext>-</mtext><mn>5.3</mn><mtext>&#xA0;mL</mtext></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠲⠨⠢⠀⠍⠠⠇⠤⠼⠢⠨⠒⠀⠍⠠⠇")?;
    return Ok(());
}

#[test]
fn hyphen_between_punctuation_3_45() -> Result<()> {
    // 3.3.8: the numeric indicator after a hyphen that follows punctuation; no punctuation indicator after the hyphen.
    // Nemeth 2022 Example 3-45: Hyphen Between Punctuation and Number
    // equivalent: the quotation marks and the hyphen are one mtext in the output test. Braille does not show that.
    let expr = r#"<math><mtext>“</mtext><mn>3.5</mn><mtext>”</mtext><mo>&#x2010;</mo><mtext>“</mtext><mn>4.5</mn><mtext>”</mtext></math>"#;
    test_from_braille("Nemeth", expr, "⠦⠼⠒⠨⠢⠸⠴⠤⠦⠼⠲⠨⠢⠸⠴")?;
    return Ok(());
}

#[test]
fn nondecimal_numeral_3_93() -> Result<()> {
    // 3.6: letters in a numeral to another base are lowercase digits, with no English-letter indicators.
    // Nemeth 2022 Example 3-93: Letters are Numerals in Base-16
    let expr = r#"<math><mn>FA9,B7C.0A</mn></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠋⠁⠔⠠⠃⠶⠉⠨⠴⠁")?;
    return Ok(());
}

#[test]
fn nondecimal_numeral_starting_with_letter_3_91() -> Result<()> {
    // 3.6.3: a numeral that starts with a letter digit has the numeric indicator.
    // Nemeth 2022 Example 3-91: Numeric Indicator Used for Numeral "t"
    let expr = r#"<math><mn>t2e4</mn></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠞⠆⠑⠲")?;
    return Ok(());
}

#[test]
fn period_after_abbreviation_8_28() -> Result<()> {
    // 8.3.2: no punctuation indicator before the period after an abbreviation.
    // Nemeth 2022 Example 8-28: Period After an Abbreviation
    let expr = r#"<math><mn>1</mn><mo>/</mo><mn>4</mn><mtext>&#xA0;</mtext><mi>c</mi><mo>.</mo></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠂⠸⠌⠲⠀⠰⠉⠲")?;
    return Ok(());
}

#[test]
fn period_after_abbreviation_then_operator_10_25() -> Result<()> {
    // The space after an abbreviation with a period is kept before + and =.
    // Nemeth 2022 Example 10-25: Single-Letter Abbreviation with a Period
    let expr = r#"<math><mn>1</mn><mtext>&#xA0;</mtext><mi>c</mi><mo>.</mo><mo>+</mo><mn>1</mn><mtext>&#xA0;</mtext>
        <mi>c</mi><mo>.</mo><mo>=</mo><mn>2</mn><mtext>&#xA0;</mtext><mi>c</mi><mo>.</mo></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠂⠀⠰⠉⠲⠀⠬⠂⠀⠰⠉⠲⠀⠨⠅⠀⠼⠆⠀⠰⠉⠲")?;
    return Ok(());
}

#[test]
fn abbreviation_with_hyphen_10_11() -> Result<()> {
    // A hyphen between abbreviations is not a minus, so there is no space before it.
    // Nemeth 2022 Example 10-11: Measurement Abbreviation for "foot-pounds"
    let expr = r#"<math><mn>6.3</mn><mtext>&#xA0;</mtext><mi>ft</mi><mo>.</mo><mo>-</mo><mi>lbs</mi><mo>.</mo></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠖⠨⠒⠀⠋⠞⠲⠤⠇⠃⠎⠲")?;
    return Ok(());
}

#[test]
fn abbreviation_period_and_space_10_8() -> Result<()> {
    // The period in "sq." followed by a space stays a period; it is not a decimal point.
    // Nemeth 2022 Example 10-8: Measurement Abbreviation for "square inch"
    let expr = r#"<math><mn>2.5</mn><mtext>&#xA0;</mtext><mi>sq</mi><mo>.</mo><mtext>&#xA0;</mtext>
        <mi>inch</mi></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠆⠨⠢⠀⠎⠟⠲⠀⠊⠝⠉⠓")?;
    return Ok(());
}

#[test]
fn abbreviation_period_before_number_10_19() -> Result<()> {
    // The period after "lat" followed by a space and a number is a period, not a decimal point.
    // Nemeth 2022 Example 10-19: Single-Letter Abbreviation with No Period
    let expr = r#"<math><mi>lat</mi><mo>.</mo><mtext>&#xA0;</mtext><msup><mn>30</mn><mo>°</mo></msup>
        <msup><mn>20</mn><mo>′</mo></msup><mtext>&#xA0;</mtext><mi mathvariant="normal">N</mi></math>"#;
    test_from_braille("Nemeth", expr, "⠇⠁⠞⠲⠀⠼⠒⠴⠘⠨⠡⠐⠆⠴⠄⠀⠰⠠⠝")?;
    return Ok(());
}

#[test]
fn units_in_fraction_10_55() -> Result<()> {
    // 60 min / h: both are units, so h is an abbreviation with ⠰.
    // Nemeth 2022 Example 10-55: Abbreviations in a Fraction
    let expr = r#"<math>
        <mfrac><mrow><mn>60</mn><mtext>&#xA0;</mtext><mi>min</mi></mrow><mi mathvariant="normal">h</mi></mfrac>
        </math>"#;
    test_from_braille("Nemeth", expr, "⠹⠖⠴⠀⠍⠊⠝⠌⠰⠓⠼")?;
    return Ok(());
}

#[test]
fn units_in_parentheses_10_57() -> Result<()> {
    // 10.6.1: a space goes before parentheses holding units after a number, as before the units themselves.
    // Nemeth 2022 Example 10-57: Abbreviations with Parentheses, Dots, Slashes
    let expr = r#"<math><mn>1</mn><mtext>&#xA0;</mtext><mtext>joule</mtext><mo>=</mo><mn>1</mn><mtext>&#xA0;</mtext>
        <mi mathvariant="normal">J</mi><mo>=</mo><mn>1</mn><mtext>&#xA0;</mtext><mi mathvariant="normal">N</mi>
        <mo>⋅</mo><mi mathvariant="normal">m</mi><mo>=</mo><mn>1</mn><mo>(</mo><mi>kg</mi><mo>⋅</mo>
        <mi mathvariant="normal">m</mi><mo>/</mo><msup><mi mathvariant="normal">s</mi><mn>2</mn></msup><mo>)</mo>
        <mo>⋅</mo><mi mathvariant="normal">m</mi><mo>=</mo><mn>1</mn><mtext>&#xA0;</mtext><mi>kg</mi><mo>⋅</mo>
        <msup><mi mathvariant="normal">m</mi><mn>2</mn></msup><mo>/</mo>
        <msup><mi mathvariant="normal">s</mi><mn>2</mn></msup></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠂⠀⠚⠕⠥⠇⠑⠀⠨⠅⠀⠼⠂⠀⠰⠠⠚⠀⠨⠅⠀⠼⠂⠀⠰⠠⠝⠡⠰⠍⠀⠨⠅⠀⠼⠂⠀⠷⠅⠛⠡⠰⠍⠸⠌⠰⠎⠘⠆⠐⠾⠡⠰⠍⠀⠨⠅⠀⠼⠂⠀⠅⠛⠡⠰⠍⠘⠆⠐⠸⠌⠰⠎⠘⠆")?;
    return Ok(());
}

#[test]
fn shape_as_omitted_operation_17_52() -> Result<()> {
    // 17.4: a shape with intent="blank" stands for an omitted operation sign and is brailled as the shape, unspaced.
    // Nemeth 2022 Example 17-52: Square Represents Omitted Operation Sign
    let expr = r#"<math>
        <mi>x</mi><mo intent="blank">□</mo><mi>y</mi><mo>=</mo><mi>y</mi><mo intent="blank">□</mo><mi>x</mi>
    </math>"#;
    test_from_braille("Nemeth", expr, "⠭⠫⠲⠽⠀⠨⠅⠀⠽⠫⠲⠭")?;
    return Ok(());
}

#[test]
fn shape_then_number_24_23() -> Result<()> {
    // 24.1: the multipurpose indicator goes between a shape and a digit that follows it.
    // Nemeth 2022 Example 24-23: Square Shape Followed by a Number
    // equivalent: ◻ and □ have the same cells.
    let expr = r#"<math><mn>9</mn><mo intent="blank">□</mo><mn>14</mn><mo>=</mo><mn>23</mn></math>"#;
    test_from_braille("Nemeth", expr, "⠼⠔⠫⠲⠐⠂⠲⠀⠨⠅⠀⠼⠆⠒")?;
    return Ok(());
}

#[test]
fn solid_square_then_number_24_24() -> Result<()> {
    // ◼ is ⠫⠸⠲; as in 24-23, the multipurpose indicator goes between it and a following digit.
    // Nemeth 2022 Example 24-24: Solid Square Shape Followed by a Number
    // equivalent: ◼ and ■ have the same cells.
    let expr = r#"<math>
        <msub><mn>9</mn><mn>7</mn></msub><mo intent="blank">■</mo><msub><mn>13</mn><mn>7</mn></msub>
    </math>"#;
    test_from_braille("Nemeth", expr, "⠼⠔⠰⠶⠐⠫⠸⠲⠐⠂⠒⠰⠶")?;
    return Ok(());
}

#[test]
fn centered_ellipsis_8_65() -> Result<()> {
    // Nemeth 2022 Example 8-65 (Period Applies to the Ellipsis), with a centered ellipsis (U+22EF):
    // Nemeth treats it like a baseline ellipsis, so it has a space after the plus sign (issue #1258).
    // equivalent: the centered and the baseline ellipsis have the same cells.
    let expr = "<math><mi>x</mi><mo>+</mo><mi>y</mi><mo>+</mo><mo>…</mo><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠭⠬⠽⠬⠀⠄⠄⠄⠸⠲")?;
    return Ok(());
}

#[test]
fn centered_ellipsis_8_66() -> Result<()> {
    // Nemeth 2022 Example 8-66 (Ellipsis Followed by a Termination Indicator), with a centered ellipsis (U+22EF):
    // a space before the ellipsis but not before the termination indicator.
    // equivalent: the centered and the baseline ellipsis have the same cells.
    let expr = "<math><msqrt><mi>a</mi><mo>+</mo><mi>b</mi><mo>+</mo><mi>c</mi><mo>+</mo><mo>…</mo></msqrt></math>";
    test_from_braille("Nemeth", expr, "⠜⠁⠬⠃⠬⠉⠬⠀⠄⠄⠄⠻")?;
    return Ok(());
}

#[test]
fn centered_ellipsis_spacing() -> Result<()> {
    // Issue #1258: other cases (not book examples) where a centered ellipsis (U+22EF) is spaced like a baseline ellipsis (U+2026).
    // A sum: spaces on both sides.
    // equivalent: the centered and the baseline ellipsis have the same cells.
    let expr = "<math><mn>1</mn><mo>+</mo><mn>2</mn><mo>+</mo><mo>…</mo><mo>+</mo><mi>n</mi></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠬⠆⠬⠀⠄⠄⠄⠀⠬⠝")?;
    // Minus sign on both sides: spaces on both sides.
    // equivalent: the centered and the baseline ellipsis have the same cells.
    let expr = "<math><mi>a</mi><mo>−</mo><mo>…</mo><mo>−</mo><mi>b</mi></math>";
    test_from_braille("Nemeth", expr, "⠁⠤⠀⠄⠄⠄⠀⠤⠃")?;
    // Subscripted product: spaces on both sides.
    // equivalent: the centered and the baseline ellipsis have the same cells.
    let expr = "<math><msub><mi>x</mi><mn>1</mn></msub><msub><mi>x</mi><mn>2</mn></msub><mo>…</mo>
        <msub><mi>x</mi><mi>n</mi></msub></math>";
    test_from_braille("Nemeth", expr, "⠭⠂⠭⠆⠀⠄⠄⠄⠀⠭⠰⠝")?;
    // Closing parenthesis directly after the ellipsis: no space after it.
    // equivalent: the centered and the baseline ellipsis have the same cells.
    let expr = "<math><mo>(</mo><mn>1</mn><mo>+</mo><mo>…</mo><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠂⠬⠀⠄⠄⠄⠾")?;
    // Currency symbol directly before the ellipsis (with an inferred invisible times): no space before the ellipsis.
    // equivalent: the centered and the baseline ellipsis have the same cells, and a currency sign can be an mi or an mo.
    let expr = "<math><mo>$</mo><mo>…</mo><mo>+</mo><mn>1</mn></math>";
    test_from_braille("Nemeth", expr, "⠈⠎⠄⠄⠄⠀⠬⠂")?;
    return Ok(());
}

#[test]
fn long_dash_8_55() -> Result<()> {
    // Nemeth 2022 Example 8-55 (Long Dash): a space after the long dash, before the minus sign.
    let expr = "<math><mo>―</mo><mo>−</mo><mn>5</mn><mo>=</mo><mn>3</mn></math>";
    test_from_braille("Nemeth", expr, "⠤⠤⠤⠤⠀⠤⠼⠢⠀⠨⠅⠀⠼⠒")?;
    return Ok(());
}

#[test]
fn long_dash_8_56() -> Result<()> {
    // Nemeth 2022 Example 8-56 (Grouping Symbol Applies to the Long Dash): no space between a long dash and the parenthesis next to it.
    let expr = "<math><mo>(</mo><mo>―</mo><mo>,</mo><mn>4</mn><mo>,</mo><mn>6</mn><mo>,</mo><mn>8</mn><mo>,</mo>
        <mo>―</mo><mo>)</mo></math>";
    test_from_braille("Nemeth", expr, "⠷⠤⠤⠤⠤⠠⠀⠲⠠⠀⠖⠠⠀⠦⠠⠀⠤⠤⠤⠤⠾")?;
    return Ok(());
}

#[test]
fn long_dash_8_58() -> Result<()> {
    // Nemeth 2022 Example 8-58 (Cent Symbol Applies to the Long Dash): no space between the long dash and the cent sign after it.
    let expr = "<math><mn>2</mn><mi>¢</mi><mo>+</mo><mn>3</mn><mi>¢</mi><mo>=</mo><mo>―</mo><mi>¢</mi></math>";
    test_from_braille("Nemeth", expr, "⠼⠆⠈⠉⠬⠒⠈⠉⠀⠨⠅⠀⠤⠤⠤⠤⠈⠉")?;
    return Ok(());
}

#[test]
fn long_dash_8_59() -> Result<()> {
    // Nemeth 2022 Example 8-59 (Percent Symbol Applies to the Long Dash): no space between the long dash and the percent sign after it.
    let expr = "<math><mn>2</mn><mo>%</mo><mo>+</mo><mn>3</mn><mo>%</mo><mo>=</mo><mo>―</mo><mo>%</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠆⠈⠴⠬⠒⠈⠴⠀⠨⠅⠀⠤⠤⠤⠤⠈⠴")?;
    return Ok(());
}

#[test]
fn long_dash_8_60() -> Result<()> {
    // Nemeth 2022 Example 8-60 (Pound Symbol Applies to the Long Dash): no space between the pound sign and the long dash after it.
    let expr = "<math><mi>£</mi><mn>2</mn><mo>+</mo><mi>£</mi><mn>3</mn><mo>=</mo><mi>£</mi><mo>―</mo></math>";
    test_from_braille("Nemeth", expr, "⠈⠇⠆⠬⠈⠇⠒⠀⠨⠅⠀⠈⠇⠤⠤⠤⠤")?;
    return Ok(());
}

#[test]
fn long_dash_8_62() -> Result<()> {
    // Nemeth 2022 Example 8-62 (Double Prime Symbol Applies to the Long Dash): no space between the long dash and the double prime.
    let expr = "<math><msup><mn>12</mn><mo>′</mo></msup><mo>=</mo><msup><mo>―</mo><mo>″</mo></msup></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠆⠄⠀⠨⠅⠀⠤⠤⠤⠤⠄⠄")?;
    return Ok(());
}

#[test]
fn negated_comparison_overlay_21_2() -> Result<()> {
    // 21.1: a comparison sign negated by a combining overlay (here U+20D2, a vertical line) has the negation sign before it,
    // and is spaced like the comparison sign.
    // Nemeth 2022 Example 21-2 (Vertical Negated Equals Sign), put between two letters.
    // equivalent: a negation has the same cells with a slash and with a vertical line.
    let expr = "<math><mrow><mi>x</mi><mo>≠</mo><mi>y</mi></mrow></math>";
    test_from_braille("Nemeth", expr, "⠭⠀⠌⠨⠅⠀⠽")?;
    return Ok(());
}

#[test]
fn negated_comparison_overlay_21_6() -> Result<()> {
    // 21.1: the combining long solidus (U+0338) is dropped and the negation sign goes before the comparison sign.
    // Nemeth 2022 Example 21-6: Vertical Negated Greater Than Equals To
    let expr = "<math><mo>≧̸</mo></math>";
    test_from_braille("Nemeth", expr, "⠌⠨⠂⠨⠅")?;
    return Ok(());
}

#[test]
fn does_not_divide_reversed_slash_4_21() -> Result<()> {
    // U+2AEE (does not divide, with a reversed negation slash) is the same as ∤; it is not a comparison sign, so it is unspaced.
    // Nemeth 2022 Example 4-21 (Transcriber's Note, part 2)
    // equivalent: ⫮ and ∤ have the same cells.
    let expr = "<math><mn>13</mn><mo>∤</mo><mn>24</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠒⠌⠳⠆⠲")?;
    return Ok(());
}

#[test]
fn variation_selector_ignored_17_59() -> Result<()> {
    // A variation selector (U+FE0E, text style) after a character adds nothing to the braille.
    // Nemeth 2022 Example 17-59: Circle with Plus Sign as Omitted Operation Sign
    let expr = "<math><mrow><mi>x</mi><mo>⊕\u{FE0E}</mo><mi>y</mi></mrow></math>";
    test_from_braille("Nemeth", expr, "⠭⠫⠉⠸⠫⠬⠻⠽")?;
    return Ok(());
}

#[test]
fn solid_square_as_operation_17_60() -> Result<()> {
    // ∎ between two operands is the solid square as an omitted operation sign, not the end of proof icon.
    // Nemeth 2022 Example 17-60: Solid Square as Omitted Operation Sign
    // The square is where an operation sign is, so it stands for an omitted one.
    let expr = "<math><mrow><mi>x</mi><mo intent='blank'>■</mo><mi>y</mi></mrow></math>";
    test_from_braille("Nemeth", expr, "⠭⠫⠸⠲⠽")?;
    return Ok(());
}

#[test]
fn end_of_proof_23_8() -> Result<()> {
    // 23.8: ∎ at the end is the end of proof icon, with a space before it.
    let expr = "<math><mrow><mi>x</mi><mo>=</mo><mi>y</mi><mo>∎</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠭⠀⠨⠅⠀⠽⠀⠈⠫⠟⠑⠙")?;
    return Ok(());
}

#[test]
fn low_asterisk_before_numeral() -> Result<()> {
    // The low asterisk (U+204E) is the asterisk; a numeral after it has the numeric indicator.
    // equivalent: the low asterisk and * have the same cells.
    let expr = "<math><mi>a</mi><mo>*</mo><mn>2</mn></math>";
    test_from_braille("Nemeth", expr, "⠁⠈⠼⠼⠆")?;
    return Ok(());
}

#[test]
fn equals_over_comparison_stays_equals() -> Result<()> {
    // 15.5 only applies to bars over something other than a comparison sign: "=" over "<" is still the equals sign.
    // equivalent: the output test has "=" in an mover over "<". The character ⪙ (double-line equal to or less-than) has the same cells.
    test_from_braille("Nemeth", "<math><mi>a</mi><mo>⪙</mo><mi>b</mi></math>", "⠁⠀⠨⠅⠐⠅⠀⠃")?;
    // other braille: the sign with "=" as a modifier over it instead of a compound sign (21.9).
    let expr = "<math><mi>a</mi><mover><mo>&lt;</mo><mo>=</mo></mover><mi>b</mi></math>";
    test_from_braille("Nemeth", expr, "⠁⠀⠐⠐⠅⠣⠨⠅⠻⠀⠃")?;
    return Ok(());
}

#[test]
fn ellipsis_as_dots_modifier_15_80() -> Result<()> {
    // 15.16.2: an ellipsis over a letter is three dots, each the dot modifier, and it isn't spaced like an ellipsis.
    // Nemeth 2022 Example 15-80: x with Three Superscribed Dots
    let expr = r#"<math><mover><mi>x</mi><mo stretchy="false">…</mo></mover></math>"#;
    test_from_braille("Nemeth", expr, "⠐⠭⠣⠡⠡⠡⠻")?;
    return Ok(());
}

#[test]
fn modified_base_has_subscript_indicator_15_15() -> Result<()> {
    // A numeric subscript on a modified base (x with a bar over it) has the subscript indicator.
    // Nemeth 2022 Example 15-15: x with Superscribed Bar and Subscript 1
    let expr = "<math><msub><mover><mi>x</mi><mo>¯</mo></mover><mn>1</mn></msub></math>";
    test_from_braille("Nemeth", expr, "⠭⠱⠰⠂")?;
    return Ok(());
}

#[test]
fn ellipsis_as_whole_script_14_21() -> Result<()> {
    // 14.4.4: an ellipsis that begins a script has no space before it: the level indicator is enough.
    // Nemeth 2022 Example 14-21: Superscript with Four Components
    let expr = "<math>
        <msup><mi>n</mi><msup><mi>x</mi><msup><mi>y</mi><msup><mi>z</mi><mo>…</mo></msup></msup></msup></msup></math>";
    test_from_braille("Nemeth", expr, "⠝⠘⠭⠘⠘⠽⠘⠘⠘⠵⠘⠘⠘⠘⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn script_starting_with_left_superscript_14_27() -> Result<()> {
    // 14.5: a superscript that starts with a left superscript gets only the left superscript's level indicator.
    // Nemeth 2022 Example 14-27: Right Superscript with Left Superscript (10 to the minus 4)
    let expr = "<math><msup><mn>10</mn><mmultiscripts><mn>4</mn><mprescripts/><none/><mo>−</mo></mmultiscripts></msup>
        </math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠴⠘⠘⠤⠘⠲")?;
    return Ok(());
}

#[test]
fn level_restated_after_spaces_in_script_14_67() -> Result<()> {
    // 14.9.3: in a script, the level indicator is restated after a space before a word or letter (but not before an
    //   ellipsis), and it goes before the punctuation indicator of an apostrophe-s so that it stays in the script (14.8.2).
    // Nemeth 2022 Example 14-67: Level Indicator and Punctuation Indicator
    let expr = "<math><msup><mi>a</mi><mrow><mi>n</mi><mo>+</mo><mi>n</mi><mo>+</mo><mi>n</mi><mtext>&#xA0;</mtext>
        <mi>…</mi><mtext>&#xA0;to&#xA0;</mtext><mi>m</mi><mtext>&#xA0;</mtext><mi>n</mi><mtext>’s</mtext></mrow></msup>
        <mo>=</mo><msup><mi>a</mi><mrow><mi>m</mi><mi>n</mi></mrow></msup></math>";
    test_from_braille("Nemeth", expr, "⠁⠘⠝⠬⠝⠬⠝⠀⠄⠄⠄⠀⠘⠞⠕⠀⠘⠍⠀⠘⠝⠘⠸⠄⠎⠀⠨⠅⠀⠁⠘⠍⠝")?;
    return Ok(());
}

#[test]
fn level_restated_after_word_in_subscript_14_109() -> Result<()> {
    // 14.9.3: the subscript indicator is restated before C after the word "path" (so C is not a "single letter").
    // Nemeth 2022 Example 14-109 (first part): Subscript with a Letter
    let expr = "<math><msub><mo>∫</mo><mrow><mtext>path&#xA0;</mtext><mi>C</mi></mrow></msub><mi>f</mi><mi>d</mi>
        <mi>s</mi></math>";
    test_from_braille("Nemeth", expr, "⠮⠰⠏⠁⠞⠓⠀⠰⠠⠉⠐⠋⠙⠎")?;
    return Ok(());
}

#[test]
fn level_restated_before_each_word_in_script() -> Result<()> {
    // 14.9.3: the level indicator is restated before each word of a phrase in a script, not just the second one
    //   (like Nemeth 2022 Example 14-107 "△ sub regular polygon", but with three words).
    let expr = "<math><msub><mi>x</mi><mtext>regular convex polygon</mtext></msub></math>";
    test_from_braille("Nemeth", expr, "⠭⠰⠗⠑⠛⠥⠇⠁⠗⠀⠰⠉⠕⠝⠧⠑⠭⠀⠰⠏⠕⠇⠽⠛⠕⠝")?;
    return Ok(());
}
