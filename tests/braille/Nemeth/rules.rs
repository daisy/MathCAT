// Nemeth tests for the basic mathml tags
// The numbering refers to the Nemeth green book in most cases.
// The newer NFB lessons include NFB (https://nfb.org/programs-services/braille-certification/mathematics-braille-transcribing)
// These lessons are still being developed, so it is possible the numbering gets changed from that used here.

// New source: https://www.brailleauthority.org/sites/default/files/2024-02/Nemeth_2022.pdf
use crate::common::*;
use anyhow::Result;

#[test]
fn num_indicator_9_a_1() -> Result<()> {
    let expr = "<math><mn>27</mn></math>";
    test_braille("Nemeth", expr, "⠼⠆⠶")?;
    return Ok(());
}

#[test]
fn num_indicator_3_15() -> Result<()> {
    // Nemeth 2022 Example 3-15; was num_indicator_9_a_4 (1972 code 9.a.4)
    let expr = "<math><mrow><mi>y</mi><mo>=</mo><mrow><mn>2</mn><mo>&#x2062;</mo><mrow><mi>sin</mi><mo>&#x2061;</mo>
        <mi>x</mi></mrow></mrow></mrow></math>";
    test_braille("Nemeth", expr, "⠽⠀⠨⠅⠀⠼⠆⠎⠊⠝⠀⠭")?;
    return Ok(());
}

#[test]
fn num_indicator_3_19() -> Result<()> {
    // Nemeth 2022 Example 3-19; was num_indicator_9_a_5 (1972 code 9.a.5)
    let expr = "<math><mrow><mi>sin</mi><mo>&#x2061;</mo><mn>1</mn></mrow></math>";
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn num_indicator_3_23() -> Result<()> {
    // Nemeth 2022 Example 3-23 (also Example 17-36); was num_indicator_9_a_9 (1972 code 9.a.9)
    let expr = "<math><mrow><mo>∠</mo><mn>1</mn></mrow></math>";
    test_braille("Nemeth", expr, "⠫⠪⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn num_indicator_3_11() -> Result<()> {
    // Nemeth 2022 Example 3-11; was num_indicator_9_a_14 (1972 code 9.a.14)
    let expr = "<math><mo>-</mo><mn>1</mn></math>";
    test_braille("Nemeth", expr, "⠤⠼⠂")?;
    return Ok(());
}

#[test]
fn num_indicator_3_12() -> Result<()> {
    // Nemeth 2022 Example 3-12; was num_indicator_9_a_15 (1972 code 9.a.15)
    let expr = "<math><mo>-</mo><mn>.3</mn></math>";
    test_braille("Nemeth", expr, "⠤⠼⠨⠒")?;
    return Ok(());
}

#[test]
fn num_indicator_quote_9_b_1() -> Result<()> {
    // was test_9_b_1 (1972 code 9.b.1; no matching 2022 example)
    let expr = "<math><mrow><mo>“</mo><mrow><mn>3</mn><mtext>&#xa0;dogs</mtext><mo>”</mo></mrow></mrow></math>";
    test_braille("Nemeth", expr, "⠦⠼⠒⠀⠙⠕⠛⠎⠴")?;
    return Ok(());
}

#[test]
fn num_indicator_quote_9_b_1_mtext() -> Result<()> {
    // was test_9_b_1_mtext (1972 code 9.b.1; no matching 2022 example)
    let expr = "<math><mtext displaystyle='true'>&#x201C;3 dogs&#x201D;</mtext></math>";
    test_braille("Nemeth", expr, "⠦⠼⠒⠀⠙⠕⠛⠎⠴")?;
    return Ok(());
}

#[test]
fn num_indicator_quote_9_b_4() -> Result<()> {
    // was test_9_b_4 (1972 code 9.b.4; no matching 2022 example)
    let expr = "<math><mrow><mo>“</mo><mrow><mo>-</mo><mn>4</mn></mrow></mrow></math>";
    test_braille("Nemeth", expr, "⠦⠤⠼⠲")?;
    return Ok(());
}
#[test]
fn num_indicator_matrix_9_c_1_linear() -> Result<()> {
    // was test_9_c_1_linear (1972 code 9.c.1; no matching 2022 example)
    // see https://github.com/daisy/MathCAT/issues/43 for discussion on linear layout
    let expr = "<math><mo>|</mo><mtable>
            <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr>
            <mtr><mtd><mo>-</mo><mn>3</mn></mtd><mtd><mo>-</mo><mn>4</mn></mtd></mtr>
        </mtable><mo>|</mo></math>";
    test_braille("Nemeth", expr, "⠠⠳⠼⠂⠀⠼⠆⠀⣍⠤⠒⠀⠤⠼⠲⠠⠳")?;
    return Ok(());
}

#[test]
fn num_indicator_3_35() -> Result<()> {
    // Nemeth 2022 Example 3-35; was num_indicator_9_d_2 (1972 code 9.d.2)
    let expr = "<math><mn>3</mn><mi mathvariant='normal'>#<!-- # --></mi><mn>4</mn></math>";
    test_braille("Nemeth", expr, "⠼⠒⠨⠼⠼⠲")?;
    return Ok(());
}

#[test]
fn num_indicator_3_36() -> Result<()> {
    // Nemeth 2022 Example 3-36 (also Example 20-23); was num_indicator_9_d_3 (1972 code 9.d.3)
    let expr = "<math><mn>3</mn><mo>∗<!-- ∗ --></mo><mn>4</mn></math>";
    test_braille("Nemeth", expr, "⠼⠒⠈⠼⠼⠲")?;
    return Ok(());
}

#[test]
fn num_indicator_3_37() -> Result<()> {
    // Nemeth 2022 Example 3-37 (also Example 4-36 (part 2), Example 7-7); was num_indicator_9_e_2 (1972 code 9.e.2)
    let expr = "<math><mn mathvariant='bold'>0</mn></math>";
    test_braille("Nemeth", expr, "⠸⠼⠴")?;
    return Ok(());
}

#[test]
fn num_indicator_9_e_5() -> Result<()> {
    let expr = "<math><mn>𝟒𝟑56</mn></math>";
    test_braille("Nemeth", expr, "⠸⠼⠲⠒⠼⠢⠖")?;
    return Ok(());
}

#[test]
fn num_indicator_3_41() -> Result<()> {
    // Nemeth 2022 Example 3-41; was num_indicator_9_e_6 (1972 code 9.e.6)
    let expr = "<math><mn>⑤</mn></math>";
    test_braille("Nemeth", expr, "⠫⠉⠸⠫⠼⠢⠻")?;
    return Ok(());
}

#[test]
fn num_indicator_9_f_1() -> Result<()> {
    // shortened to the math part (1-1) -- "correspondence" should probably be text and involves contractions
    let expr = "<math><mtext>1-to-1</mtext></math>";
    test_braille("Nemeth", expr, "⠼⠂⠤⠞⠕⠤⠼⠂")?;
    return Ok(());
}

#[test]
fn non_list_10_4() -> Result<()> {
    let expr = "<math><mo>(</mo><mn>1</mn><mo>,</mo><mn>2</mn><mo>,</mo><mtext>and&#xA0;</mtext><mn>3</mn>
        <mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠂⠠⠀⠼⠆⠠⠀⠁⠝⠙⠀⠼⠒⠾")?;
    return Ok(());
}

#[test]
fn list_10_6_1() -> Result<()> {
    let expr = "<math><mrow><mn>1</mn><mo>,</mo><mi>i</mi><mo>,</mo><mrow><mo>−</mo><mn>1</mn></mrow><mo>,</mo>
        <mrow><mo>−</mo><mi>i</mi></mrow></mrow></math>";
    test_braille("Nemeth", expr, "⠼⠂⠠⠀⠰⠊⠠⠀⠤⠼⠂⠠⠀⠤⠊")?;
    return Ok(());
}

#[test]
fn list_10_6_8() -> Result<()> {
    let expr = "<math><mo>[</mo><mrow><mo>&#x2220;</mo><mn>1</mn><mo>&#x00B0;</mo><mo>,</mo><mi>sin</mi><mn>1</mn>
        <mo>&#x00B0;</mo></mrow><mo>]</mo></math>";
    test_braille("Nemeth", expr, "⠈⠷⠫⠪⠀⠼⠂⠘⠨⠡⠠⠀⠎⠊⠝⠀⠼⠂⠘⠨⠡⠐⠈⠾")?;
    return Ok(());
}

#[test]
fn list_3_83() -> Result<()> {
    // Nemeth 2022 Example 3-83; was list_10_6_11 (1972 code 10.6.11)
    let expr = "<math><mo>(</mo>
          <mrow><mi>x</mi><mo>=</mo><mn>1</mn><mo>,</mo><mn>2</mn><mo>,</mo><mn>…</mn><mo>,</mo><mn>10</mn></mrow>
        <mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠭⠀⠨⠅⠀⠼⠂⠠⠀⠼⠆⠠⠀⠄⠄⠄⠠⠀⠼⠂⠴⠾")?;
    return Ok(());
}


#[test]
fn list_10_6_14() -> Result<()> {
    let expr = "<math><mfenced><mrow><mn>1</mn><mo>,</mo><mn>2</mn><mo>,</mo><mn>3</mn></mrow></mfenced></math>";
    test_braille("Nemeth", expr, "⠷⠂⠠⠀⠆⠠⠀⠒⠾")?;
    return Ok(());
}

#[test]
fn list_num_ind_3_65() -> Result<()> {
    // Nemeth 2022 Example 3-65; was list_num_ind_11_a_1 (1972 code 11.a.1)
    let expr = "<math><mo>[</mo><mn>0</mn><mo>,</mo><mn>1</mn><mo>]</mo></math>";
    test_braille("Nemeth", expr, "⠈⠷⠴⠠⠀⠂⠈⠾")?;
    return Ok(());
}

#[test]
fn list_num_ind_3_66() -> Result<()> {
    // Nemeth 2022 Example 3-66; was list_num_ind_11_a_2 (1972 code 11.a.2)
    let expr = "<math><mo>(</mo><mo>-</mo><mn>1</mn><mo>,</mo><mo>-</mo><mn>2</mn><mo>,</mo><mo>-</mo><mn>3</mn>
        <mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠤⠂⠠⠀⠤⠆⠠⠀⠤⠒⠾")?;
    return Ok(());
}

#[test]
fn list_num_ind_3_67() -> Result<()> {
    // Nemeth 2022 Example 3-67; was list_num_ind__11_a_3 (1972 code 11.a.3)
    let expr = "<math><mo>(</mo><mn>1</mn><mo>+</mo><mi>h</mi><mo>,</mo><mn>2</mn><mo>+</mo><mi>k</mi><mo>,</mo>
        <mn>0</mn><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠂⠬⠓⠠⠀⠆⠬⠅⠠⠀⠴⠾")?;
    return Ok(());
}


#[test]
fn list_num_ind_3_68() -> Result<()> {
    // Nemeth 2022 Example 3-68; was list_num_ind__11_a_4 (1972 code 11.a.4)
    let expr = "<math><mfenced><mrow><mn>0</mn><mo>,</mo><mrow><mo>−</mo><mn>1</mn></mrow><mo>,</mo><mrow><mo>±</mo>
        <mn>2</mn></mrow></mrow></mfenced></math>";
    test_braille("Nemeth", expr, "⠷⠴⠠⠀⠤⠂⠠⠀⠬⠤⠆⠾")?;
    return Ok(());
}

#[test]
fn list_num_ind_3_69() -> Result<()> {
    // Nemeth 2022 Example 3-69; was list_num_ind_11_a_5 (1972 code 11.a.5)
    let expr = "<math><mfenced class='paren'>
    <mrow>
      <mrow><mn>2</mn><mo>⁢</mo><mrow><mi>sin</mi><mo>⁡</mo><mrow><mn>30</mn><mo>⁢</mo><mo>°</mo></mrow></mrow></mrow>
      <mo>,</mo>
      <mrow><mn>3</mn><mo>⁢</mo><mrow><mi>cos</mi><mo>⁡</mo><mrow><mn>60</mn><mo>⁢</mo><mo>°</mo></mrow></mrow></mrow>
    </mrow>
  </mfenced></math>";
    test_braille("Nemeth", expr, "⠷⠆⠎⠊⠝⠀⠼⠒⠴⠘⠨⠡⠠⠀⠒⠉⠕⠎⠀⠼⠖⠴⠘⠨⠡⠐⠾")?;
    return Ok(());
}

#[test]
fn lesson_11_35_1() -> Result<()> {
    // this is about using a numeric indicator inside an enclosed list after an angle
    let expr = "<math><mrow><mrow><mo>(</mo><mrow><mo>∠</mo><mn>1</mn><mo>,</mo><mo>∠</mo><mn>2</mn><mo>,</mo><mo>∠</mo>
        <mn>3</mn></mrow><mo>)</mo></mrow></mrow></math>";
    test_braille("Nemeth", expr, "⠷⠫⠪⠀⠼⠂⠠⠀⠫⠪⠀⠼⠆⠠⠀⠫⠪⠀⠼⠒⠾")?;
    return Ok(());
}


#[test]
fn list_num_ind_3_71() -> Result<()> {
    // Nemeth 2022 Example 3-71; was list_num_ind_11_a_7 (1972 code 11.a.7)
    let expr = "<math><mo>(</mo><mi>x</mi><mo>,</mo><mn>7</mn><mo>,</mo><mn mathvariant='bold'>8</mn><mo>,</mo>
        <mi>y</mi><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠭⠠⠀⠶⠠⠀⠸⠼⠦⠠⠀⠽⠾")?;
    return Ok(());
}

#[test]
fn list_num_ind_3_61() -> Result<()> {
    // Nemeth 2022 Example 3-61; was list_num_ind_11_c_1 (1972 code 11.c.1)
    let expr = "<math><mi>&#x3C0;</mi><mo>=</mo><mn>3</mn><mo>.</mo><mn>14159</mn><mo>&#xA0;</mo><mn>26535</mn>
        <mo>&#x2026;</mo></math>";
    test_braille("Nemeth", expr, "⠨⠏⠀⠨⠅⠀⠼⠒⠨⠂⠲⠂⠢⠔⠀⠆⠖⠢⠒⠢⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn list_num_ind_11_d_1() -> Result<()> {
    let expr = "<math><mrow><mn>65</mn><mo>-</mo><mn>75</mn></mrow></math>";
    test_braille("Nemeth", expr, "⠼⠖⠢⠤⠶⠢")?;
    return Ok(());
}

#[test]
fn list_num_ind_11_d_2() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>:</mo><mn>30</mn><mo>&#x2212;</mo><mn>4</mn><mo>:</mo><mn>45</mn></math>";
    test_braille("Nemeth", expr, "⠼⠒⠸⠒⠼⠒⠴⠤⠲⠸⠒⠼⠲⠢")?;
    return Ok(());
}

#[test]
fn no_num_ind_3_52() -> Result<()> {
    // Nemeth 2022 Example 3-52; was no_num_ind_11_e_3 (1972 code 11.e.3)
    let expr = "<math><mrow><mi>r</mi><mn>5</mn></mrow></math>";
    test_braille("Nemeth", expr, "⠗⠐⠢")?;
    return Ok(());
}

#[test]
fn cap_roman_numeral_3_96() -> Result<()> {
    // Nemeth 2022 Example 3-96; was cap_roman_numeral_18_a_3 (1972 code 18.a.3)
    let expr = "<math><mtext>VII</mtext><mo>+</mo><mtext>V</mtext><mo>=</mo><mtext>XII</mtext></math>";
    test_braille("Nemeth", expr, "⠠⠠⠧⠊⠊⠬⠠⠧⠀⠨⠅⠀⠠⠠⠭⠊⠊")?;
    return Ok(());
}

#[test]
fn lower_roman_numeral_3_104() -> Result<()> {
    // Nemeth 2022 Example 3-104; was lower_roman_numeral_18_b_4 (1972 code 18.b.4)
    let expr = "<math><mtext>vi</mtext><mo>+</mo><mtext>iv</mtext><mo>=</mo><mtext>x</mtext></math>";
    test_braille("Nemeth", expr, "⠧⠊⠬⠊⠧⠀⠨⠅⠀⠭")?;
    return Ok(());
}

#[test]
fn cap_5_4() -> Result<()> {
    // Nemeth 2022 Example 5-4 (also Example 17-37); was cap_22_a_1 (1972 code 22.a.1)
    // from WIRIS
    let expr = "<math><mo>&#x25B3;</mo><mo>&#xA0;</mo><mi>A</mi><mi>B</mi><mi>C</mi></math>";
    test_braille("Nemeth", expr, "⠫⠞⠀⠠⠁⠠⠃⠠⠉")?;
    return Ok(());
}

#[test]
fn greek_6_1() -> Result<()> {
    // Nemeth 2022 Example 6-1; was greek_24_a_1 (1972 code 24.a.1)
    let expr = "<math><mi>α</mi></math>";
    test_braille("Nemeth", expr, "⠨⠁")?;
    return Ok(());
}

#[test]
fn german_5_1() -> Result<()> {
    // Nemeth 2022 Example 5-1; was german_24_a_7 (1972 code 24.a.7)
    let expr = "<math><mi>𝔄</mi></math>";
    test_braille("Nemeth", expr, "⠸⠠⠁")?;
    return Ok(());
}

#[test]
fn hebrew_6_3() -> Result<()> {
    // Nemeth 2022 Example 6-3; was hebrew_24_a_8 (1972 code 24.a.8)
    let expr = "<math><msub><mi>ℵ</mi><mn>0</mn></msub></math>";
    test_braille("Nemeth", expr, "⠠⠠⠁⠴")?;
    return Ok(());
}

#[test]
fn russian_24_a_10() -> Result<()> {
    let expr = "<math><mi>А</mi></math>";
    test_braille("Nemeth", expr, "⠈⠈⠠⠁")?;
    return Ok(());
}

#[test]
fn greek_6_6_together() -> Result<()> {
    // Nemeth 2022 Example 6-6; was greek_24_b_1_together (1972 code 24.b.1)
    let expr = "<math><mi>αβ</mi></math>";
    test_braille("Nemeth", expr, "⠨⠁⠨⠃")?;
    return Ok(());
}

#[test]
fn greek_6_6() -> Result<()> {
    // Nemeth 2022 Example 6-6; was greek_24_b_1 (1972 code 24.b.1)
    let expr = "<math><mi>α</mi><mi>β</mi></math>";
    test_braille("Nemeth", expr, "⠨⠁⠨⠃")?;
    return Ok(());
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
    test_braille("Nemeth", expr, "⠰⠏⠀⠰⠠⠙⠀⠰⠵⠀⠰⠠⠗⠀⠰⠭⠠⠀⠦⠰⠽⠸⠴⠀⠦⠰⠺⠀⠰⠠⠎⠸⠴⠀⠦⠰⠭⠸⠴⠬⠸⠦⠰⠽⠸⠴")?;
    return Ok(());
}

#[test]
fn letter_26_b_18() -> Result<()> {
    let expr = "<math><mo>(</mo><mi>p</mi><mo>&#xA0;</mo><mtext>and</mtext><mo>&#xA0;</mo><mi>q</mi><mo>)</mo></math>";
    // Note: NFB lessons now say 'don't use contractions in Nemeth' -- example modified
    test_braille("Nemeth", expr, "⠷⠰⠏⠀⠁⠝⠙⠀⠰⠟⠾")?;
    return Ok(());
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
    // Note: NFB lessons now say 'don't use contractions in Nemeth' -- example modified (no contraction for "re" and "in")
    // This likely would use an escape to UEB for the "are in set" under the new rules
    test_braille("Nemeth", expr, "⠷⠰⠇⠠⠀⠰⠍⠠⠀⠰⠝⠠⠀⠁⠗⠑⠀⠊⠝⠀⠎⠑⠞⠀⠰⠠⠗⠾")?;
    return Ok(());
}

#[test]
fn boldface_32_a_7() -> Result<()> {
    let expr = "<math><mn mathvariant='bold-fraktur'>a</mn></math>";
    test_braille("Nemeth", expr, "⠸⠸⠁")?;
    return Ok(());
}

#[test]
fn boldface_7_5_2() -> Result<()> {
    // Nemeth 2022 Example 7-5 (part 2); was boldface_32_a_14 (1972 code 32.a.14)
    let expr = "<math><mn mathvariant='sans-serif'>H</mn></math>";
    test_braille("Nemeth", expr, "⠠⠨⠰⠠⠓")?;
    return Ok(());
}

#[test]
fn boldface_7_8() -> Result<()> {
    // Nemeth 2022 Example 7-8 (also Example 3-38); was boldface_32_b_2 (1972 code 32.b.2)
    let expr = "<math><mn mathvariant='script'>2</mn></math>";
    test_braille("Nemeth", expr, "⠈⠼⠆")?;
    return Ok(());
}

#[test]
fn boldface_7_9() -> Result<()> {
    // Nemeth 2022 Example 7-9; was boldface_32_b_3 (1972 code 32.b.3)
    let expr = "<math><mn mathvariant='bold'>345</mn></math>";
    test_braille("Nemeth", expr, "⠸⠼⠒⠲⠢")?;
    return Ok(());
}

#[test]
fn boldface_7_12() -> Result<()> {
    // Nemeth 2022 Example 7-12; was boldface_32_b_6 (1972 code 32.b.6)
    let expr = "<math><mn>𝟒35</mn></math>";
    test_braille("Nemeth", expr, "⠸⠼⠲⠼⠒⠢")?;
    return Ok(());
}

#[test]
fn punct_37_1_1() -> Result<()> {
    let expr = "<math>
            <mfrac><mn>1</mn><mn>2</mn></mfrac>
            <mo>,</mo>
            <mfrac><mn>3</mn><mn>4</mn></mfrac>
            <mo>.</mo>
        </math>";
    test_braille("Nemeth", expr, "⠹⠂⠌⠆⠼⠠⠀⠹⠒⠌⠲⠼⠸⠲")?;
    return Ok(());
}

#[test]
fn punct_8_3() -> Result<()> {
    // Nemeth 2022 Example 8-3; was punct_37_1_2 (1972 code 37.1.2)
    let expr = "<math>
            <mover> <mi>velocity</mi> <mo>_</mo> </mover>
            <mtext>.</mtext>
        </math>";
    test_braille("Nemeth", expr, "⠐⠧⠑⠇⠕⠉⠊⠞⠽⠣⠱⠻⠸⠲")?;
    return Ok(());
}

#[test]
fn punct_37_2_2() -> Result<()> {
    let expr = "<math><mtext>“</mtext> <mn>49</mn> <mtext>”</mtext></math>";
    test_braille("Nemeth", expr, "⠦⠼⠲⠔⠸⠴")?;
    return Ok(());
}

#[test]
fn punct_37_3_1() -> Result<()> {
    let expr = "<math><mtext>I</mtext><mo>,</mo><mtext>II</mtext><mo>,</mo><mtext>III</mtext><mo>.</mo></math>";
    test_braille("Nemeth", expr, "⠰⠠⠊⠠⠀⠠⠠⠊⠊⠠⠀⠠⠠⠊⠊⠊⠸⠲")?;
    return Ok(());
}

#[test]
fn punct_37_4_2() -> Result<()> {
    let expr = "<math><mn>1</mn><mo>,</mo><mn>3</mn><mo>,</mo><mo>…</mo><mo>.</mo></math>";
    test_braille("Nemeth", expr, "⠼⠂⠠⠀⠼⠒⠠⠀⠄⠄⠄⠸⠲")?;
    return Ok(());
}

#[test]
fn punct_8_10() -> Result<()> {
    // Nemeth 2022 Example 8-10; was punct_37_6_1 (1972 code 37.6.1)
    let expr = "<math><mn>5</mn><mo>×</mo><mn>3</mn><mo>=</mo><mo>?</mo><mo>.</mo></math>";
    test_braille("Nemeth", expr, "⠼⠢⠈⠡⠒⠀⠨⠅⠀⠿⠸⠲")?;
    return Ok(());
}

#[test]
fn punct_37_7_1() -> Result<()> {
    let expr = "<math><mi>a</mi><mo>,</mo><mi>b</mi><mo>,</mo><mi>c</mi><mo>.</mo></math>";
    test_braille("Nemeth", expr, "⠰⠁⠠⠀⠰⠃⠠⠀⠰⠉⠸⠲")?;
    return Ok(());
}

#[test]
fn punct_8_13() -> Result<()> {
    // Nemeth 2022 Example 8-13; was punct_37_8_1 (1972 code 37.8.1)
    let expr = "<math><mo>&#x25B3;</mo><mi>A</mi><mi>B</mi><mi>C</mi><mo>.</mo></math>";
    test_braille("Nemeth", expr, "⠫⠞⠀⠠⠁⠠⠃⠠⠉⠸⠲")?;
    return Ok(());
}

#[test]
fn punct_8_15() -> Result<()> {
    // Nemeth 2022 Example 8-15; was punct_37_11_1 (1972 code 37.11.1)
    let expr = "<math><mover><mi>x</mi><mo>&#xAF;</mo></mover><mo>.</mo></math>";
    test_braille("Nemeth", expr, "⠭⠱⠸⠲")?;
    return Ok(());
}

#[test]
fn punct_8_23() -> Result<()> {
    // Nemeth 2022 Example 8-23; was punct_37_16_1 (1972 code 37.16.1)
    let expr = "<math><mn>100</mn><mo>%</mo><mo>.</mo></math>";
    test_braille("Nemeth", expr, "⠼⠂⠴⠴⠈⠴⠸⠲")?;
    return Ok(());
}

#[test]
fn punct_37_17_1() -> Result<()> {
    let expr = "<math><mn>0</mn><mo>,</mo><mo>”</mo></math>";
    test_braille("Nemeth", expr, "⠼⠴⠠⠸⠴")?;
    return Ok(());
}

#[test]
fn punct_38_1_2() -> Result<()> {
    let expr = "<math><mo>’</mo><mn>49</mn></math>";
    // Corrected: the green book has the quote mark encoded as if the character was a double quote (”), but this seems like a typo 
    test_braille("Nemeth", expr, "⠠⠴⠼⠲⠔")?;
    return Ok(());
}

#[test]
fn punct_8_33() -> Result<()> {
    // Nemeth 2022 Example 8-33; was punct_38_4_12 (1972 code 38.4.12)
    let expr = "<math><mi>rate</mi><mo>×</mo><mi>time</mi><mo>.</mo></math>";
    test_braille("Nemeth", expr, "⠗⠁⠞⠑⠈⠡⠞⠊⠍⠑⠲")?;
    return Ok(());
}

#[test]
fn punct_38_6_1() -> Result<()> {
    let expr = "<math><mn>0</mn><mo>,</mo><mn>1</mn><mo>,</mo><mn>2</mn></math>";
    test_braille("Nemeth", expr, "⠼⠴⠠⠀⠼⠂⠠⠀⠼⠆")?;
    return Ok(());
}

#[test]
fn punct_38_6_3() -> Result<()> {
    let expr = "<math><mo>(</mo><mn>1</mn><mo>)</mo><mo>,</mo><mo>(</mo><mn>2</mn><mo>)</mo><mo>,</mo><mo>(</mo>
        <mn>3</mn><mo>)</mo><mo>.</mo></math>";
    test_braille("Nemeth", expr, "⠷⠂⠾⠠⠀⠷⠆⠾⠠⠀⠷⠒⠾⠸⠲")?;
    return Ok(());
}

#[test]
fn colon_40_1() -> Result<()> {
    // including 'intent' is a little bit of a cheat, but there is no way to know whether this is time or ratio without it
    let expr = "<math><mn>3</mn><mo intent='time'>:</mo><mn>30</mn></math>";
    test_braille("Nemeth", expr, "⠼⠒⠸⠒⠼⠒⠴")?;
    return Ok(());
}

#[test]
fn colon_40_1_mtext() -> Result<()> {
    let expr = "<math><mtext>3:30</mtext></math>";
    test_braille("Nemeth", expr, "⠼⠒⠸⠒⠼⠒⠴")?;
    return Ok(());
}

#[test]
fn colon_8_47() -> Result<()> {
    // Nemeth 2022 Example 8-47; was colon_40_2 (1972 code 40.2)
    let expr = "<math><mi>f</mi><mo>:</mo><mo>(</mo><mi>x</mi><mo>,</mo><mi>y</mi><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠰⠋⠸⠒⠷⠭⠠⠀⠽⠾")?;
    return Ok(());
}

#[test]
fn dash_42_4() -> Result<()> {
    let expr = "<math><mfrac><mo>&#x2015;</mo><mn>15</mn></mfrac><mo>=</mo><mfrac><mn>2</mn><mn>3</mn></mfrac></math>";
    test_braille("Nemeth", expr, "⠹⠤⠤⠤⠤⠀⠌⠂⠢⠼⠀⠨⠅⠀⠹⠆⠌⠒⠼")?;
    return Ok(());
}

#[test]
fn dash_8_57() -> Result<()> {
    // Nemeth 2022 Example 8-57; was dash_42_6 (1972 code 42.6)
    let expr = "<math><mo>$</mo><mn>2</mn><mo>+</mo><mo>$</mo><mn>3</mn><mo>=</mo><mo>$</mo><mo>&#x2015;</mo></math>";
    test_braille("Nemeth", expr, "⠈⠎⠆⠬⠈⠎⠒⠀⠨⠅⠀⠈⠎⠤⠤⠤⠤")?;
    return Ok(());
}

#[test]
fn ellipsis_43_a_1() -> Result<()> {
    let expr = "<math><mn>1</mn><mo>,</mo><mn>3</mn><mo>,</mo><mn>5</mn><mo>,</mo><mo>…</mo><mo>,</mo><mn>15</mn>
        <mo>.</mo></math>";
    test_braille("Nemeth", expr, "⠼⠂⠠⠀⠼⠒⠠⠀⠼⠢⠠⠀⠄⠄⠄⠠⠀⠼⠂⠢⠸⠲")?;
    return Ok(());
}

#[test]
fn ellipsis_level_14_115() -> Result<()> {
    // Nemeth 2022 Example 14-115 (with lowercase p); was ellipsis_43_b_3 (1972 code 43.b.3)
    // The space before the ellipsis comes before the baseline indicator (8.8.1, 8.8.2b, 14.3)
    let expr = "<math>
        <msubsup><mi>p</mi><mn>1</mn><msub><mi>&#x3B1;</mi><mn>1</mn></msub></msubsup>
        <mo>&#x2026;</mo>
        <msubsup><mi>p</mi><mi>r</mi><msub><mi>&#x3B1;</mi><mi>r</mi></msub></msubsup>
        </math>";
    test_braille("Nemeth", expr, "⠏⠂⠘⠨⠁⠘⠰⠂⠀⠐⠄⠄⠄⠀⠏⠰⠗⠘⠨⠁⠘⠰⠗")?;
    return Ok(());
}

#[test]
fn ellipsis_8_67() -> Result<()> {
    // Nemeth 2022 Example 8-67; was ellipsis_43_b_4 (1972 code 43.b.4)
    let expr = "<math><mo>(</mo><mo>…</mo><mo>,</mo><mo>-</mo><mn>1</mn><mo>,</mo><mn>0</mn><mo>,</mo><mn>1</mn>
        <mo>,</mo><mo>…</mo><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠄⠄⠄⠠⠀⠤⠂⠠⠀⠴⠠⠀⠂⠠⠀⠄⠄⠄⠾")?;
    return Ok(());
}

#[test]
fn ellipsis_8_68() -> Result<()> {
    // Nemeth 2022 Example 8-68; was ellipsis_43_b_5 (1972 code 43.b.5)
    let expr = "<math><mn>12</mn><mi>¢</mi><mo>+</mo><mn>14</mn><mi>¢</mi><mo>=</mo><mo>…</mo><mi>¢</mi></math>";
    test_braille("Nemeth", expr, "⠼⠂⠆⠈⠉⠬⠂⠲⠈⠉⠀⠨⠅⠀⠄⠄⠄⠈⠉")?;
    return Ok(());
}

#[test]
fn omission_11_1() -> Result<()> {
    // Nemeth 2022 Example 11-1; was omission_57_1 (1972 code 57.1)
    let expr = "<math><msup><mrow><mo>(</mo><mo>?</mo><mo>)</mo></mrow><mn>3</mn></msup><mo>=</mo><mn>27</mn></math>";
    test_braille("Nemeth", expr, "⠷⠿⠾⠘⠒⠀⠨⠅⠀⠼⠆⠶")?;
    return Ok(());
}

#[test]
fn omission_11_3() -> Result<()> {
    // Nemeth 2022 Example 11-3; was omission_57_3 (1972 code 57.3)
    let expr = " <math><mn>7</mn><mo>&#xD7;</mo><mn>2</mn><mo>?</mo><mn>14</mn></math>";
    test_braille("Nemeth", expr, "⠼⠶⠈⠡⠆⠀⠿⠀⠼⠂⠲")?;
    return Ok(());
}

#[test]
fn omission_11_4() -> Result<()> {
    // Nemeth 2022 Example 11-4; was omission_57_4 (1972 code 57.4)
    let expr = "<math><mo>?</mo><mo>+</mo><mo>?</mo><mo>=</mo><mn>10</mn></math>";
    test_braille("Nemeth", expr, "⠿⠬⠿⠀⠨⠅⠀⠼⠂⠴")?;
    return Ok(());
}

#[test]
fn omission_11_5() -> Result<()> {
    // Nemeth 2022 Example 11-5; was omission_57_5 (1972 code 57.5)
    let expr = "<math><mn>7</mn><mo>-</mo><menclose notation='bottom'><mo>?</mo></menclose><mo>=</mo><mn>5</mn></math>";
    test_braille("Nemeth", expr, "⠼⠶⠤⠿⠀⠨⠅⠀⠼⠢")?;
    return Ok(());
}

#[test]
fn omission_11_6() -> Result<()> {
    // Nemeth 2022 Example 11-6; was omission_57_6 (1972 code 57.6)
    let expr = "<math><mn>9</mn><mo>-</mo><mn>5</mn><mo>=</mo><mtext>-?-</mtext></math>";
    test_braille("Nemeth", expr, "⠼⠔⠤⠢⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn question_mark_ends_question() -> Result<()> {
    // A "?" at the end, after a number, ends a question: it is punctuation (⠸⠦), not the omission symbol.
    // Temml marks it as postfix, which shouldn't matter.
    let expr = r#"<math><mi>x</mi><mo>=</mo><mn>5</mn><mo form="postfix">?</mo></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠨⠅⠀⠼⠢⠸⠦")?;
    return Ok(());
}

#[test]
fn omitted_operation_is_unspaced() -> Result<()> {
    // A "?" between two numbers is spaced like a comparison sign only when there is no other comparison sign;
    // here there is an "=", so the "?" stands for an operation sign and is unspaced (11.1.4, UEB GTM 3.6 "3 □ 7 = 10").
    let expr = r#"<math><mn>3</mn><mo>?</mo><mn>7</mn><mo>=</mo><mn>10</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠿⠶⠀⠨⠅⠀⠼⠂⠴")?;
    return Ok(());
}

#[test]
fn blank_space_for_comparison_is_spaced() -> Result<()> {
    // A wide space between two numbers, with no comparison sign anywhere, stands for one, so the omission is spaced (11-16).
    let expr = r#"<math><mn>12</mn><mspace width="2em"/><mn>4</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠀⠿⠀⠼⠲")?;
    return Ok(());
}

#[test]
fn number_list_in_one_mn_in_subscript() -> Result<()> {
    // Temml puts "1,2" (no space after the comma) into one mn: in a subscript, it is two numbers with the contracted comma (14.7).
    let expr = "<math><msub><mi>x</mi><mn>1,2</mn></msub></math>";
    test_braille("Nemeth", expr, "⠭⠰⠂⠪⠆")?;
    return Ok(());
}

#[test]
fn omission_57_7() -> Result<()> {
    // test uses a couple of different forms of blank spaces
    let expr = "<math>
            <mo>(</mo><mn>5</mn><mo>,</mo><mspace width='1.5em'/><mo>)</mo><mo>+</mo>
            <mo>(</mo><mo>&#xA0;</mo><mo>&#xA0;</mo><mo>,</mo><mn>15</mn><mo>)</mo><mo>=</mo>
            <mo>(</mo><mn>7</mn><mo>,</mo><mn>13</mn><mo>)</mo>
        </math>";
    test_braille("Nemeth", expr, "⠷⠢⠠⠀⠿⠾⠬⠷⠿⠠⠀⠂⠢⠾⠀⠨⠅⠀⠷⠶⠠⠀⠂⠒⠾")?;
    return Ok(());
}

#[test]
fn omission_57_8() -> Result<()> {
    let expr = "<math><mn>5</mn><mo>×</mo><mn>25</mn><mo>=</mo><mspace width='1.5em'/></math>";
    test_braille("Nemeth", expr, "⠼⠢⠈⠡⠆⠢⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn simple_frac_13_3() -> Result<()> {
    // Nemeth 2022 Example 13-3; was simple_frac_62_a_3 (1972 code 62.a.3)
    let expr = "<math><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>c</mi></mfrac></math>";
    test_braille("Nemeth", expr, "⠹⠁⠬⠃⠌⠉⠼")?;
    return Ok(());
}

#[test]
fn beveled_frac_13_6() -> Result<()> {
    // Nemeth 2022 Example 13-6; was beveled_frac_62_b_1 (1972 code 62.b.1)
    let expr = "<math><mfrac bevelled='true'>
        <mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow>
        <mrow><mi>c</mi><mo>+</mo><mi>d</mi></mrow>
        </mfrac></math>";
    test_braille("Nemeth", expr, "⠹⠁⠬⠃⠸⠌⠉⠬⠙⠼")?;
    return Ok(());
}

#[test]
fn mixed_frac_13_8() -> Result<()> {
    // Nemeth 2022 Example 13-8 (also Example 13-18); was mixed_frac_63_a_1 (1972 code 63.a.1)
    let expr = "<math><mn>4</mn><mfrac><mn>3</mn><mn>8</mn></mfrac></math>";
    test_braille("Nemeth", expr, "⠼⠲⠸⠹⠒⠌⠦⠸⠼")?;
    return Ok(());
}

#[test]
fn mixed_frac_13_19() -> Result<()> {
    // Nemeth 2022 Example 13-19; was mixed_frac_64_2 (1972 code 64.2)
    let expr = "<math><mn>4</mn><mn>3</mn><mo>/</mo><mn>8</mn></math>";
    test_braille("Nemeth", expr, "⠼⠲⠸⠹⠒⠸⠌⠦⠸⠼")?;
    return Ok(());
}

#[test]
fn complex_frac_13_23() -> Result<()> {
    // Nemeth 2022 Example 13-23; was complex_frac_66_1 (1972 code 66.1)
    let expr = "<math><mfrac><mfrac><mn>3</mn><mn>8</mn></mfrac><mn>5</mn></mfrac></math>";
    test_braille("Nemeth", expr, "⠠⠹⠹⠒⠌⠦⠼⠠⠌⠢⠠⠼")?;
    return Ok(());
}

#[test]
fn non_hyper_complex_frac_13_31() -> Result<()> {
    // Nemeth 2022 Example 13-31; was non_hyper_complex_frac_67_1 (1972 code 67.1)
    let expr = "<math><mfrac><mi>a</mi><msup><mi>b</mi>
            <mfrac>
                <mfrac><mn>3</mn><mn>4</mn></mfrac>
                <mfrac><mn>5</mn><mn>6</mn></mfrac>
            </mfrac>
        </msup></mfrac></math>";
    test_braille("Nemeth", expr, "⠹⠁⠌⠃⠘⠠⠹⠹⠒⠌⠲⠼⠠⠌⠹⠢⠌⠖⠼⠠⠼⠐⠼")?;
    return Ok(());
}

#[test]
fn hyper_complex_frac_68_a_1() -> Result<()> {
    // book uses 2d layout -- linear is used here
    let expr = "<math><mfrac>
            <mfrac>
            <mrow><mn>1</mn><mfrac><mn>1</mn><mn>4</mn></mfrac></mrow>
            <mrow><mn>1</mn><mfrac><mn>3</mn><mn>5</mn></mfrac></mrow>
            </mfrac>
            <mn>5</mn>
        </mfrac></math>";
    test_braille("Nemeth", expr, "⠠⠠⠹⠠⠹⠂⠸⠹⠂⠌⠲⠸⠼⠠⠌⠂⠸⠹⠒⠌⠢⠸⠼⠠⠼⠠⠠⠌⠢⠠⠠⠼")?;
    return Ok(());
}

#[test]
fn nested_sup_14_9() -> Result<()> {
    // Nemeth 2022 Example 14-9; was nested_sup_74_b_1 (1972 code 74.b.1)
    let expr = "<math><msup><mi>n</mi><msup><mi>x</mi><mi>y</mi></msup></msup></math>";
    test_braille("Nemeth", expr, "⠝⠘⠭⠘⠘⠽")?;
    return Ok(());
}

#[test]
fn nested_sup_mmultiscripts_14_9() -> Result<()> {
    // Nemeth 2022 Example 14-9; was nested_sup_mmultiscripts_74_b_1 (1972 code 74.b.1)
    let expr = "<math><mmultiscripts><mi>n</mi><none/><msup><mi>x</mi><mi>y</mi></msup></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠝⠘⠭⠘⠘⠽")?;
    return Ok(());
}

#[test]
fn nested_sup_14_12() -> Result<()> {
    // Nemeth 2022 Example 14-12; was nested_sup_74_b_4 (1972 code 74.b.4)
    let expr = "<math><msub><mi>n</mi><msub><mi>x</mi><mi>y</mi></msub></msub></math>";
    test_braille("Nemeth", expr, "⠝⠰⠭⠰⠰⠽")?;
    return Ok(());
}

#[test]
fn nested_sub_sup_14_16() -> Result<()> {
    // Nemeth 2022 Example 14-16; was nested_sub_sup_74_c_5 (1972 code 74.c.5)
    let expr = "<math><msup><mi>n</mi><msub><mi>x</mi><msub><mi>a</mi><mi>j</mi></msub></msub></msup></math>";
    test_braille("Nemeth", expr, "⠝⠘⠭⠘⠰⠁⠘⠰⠰⠚")?;
    return Ok(());
}

#[test]
fn as_multiscript_nested_sub_sup_14_16() -> Result<()> {
    // Nemeth 2022 Example 14-16; was as_multiscript_nested_sub_sup_74_c_5 (1972 code 74.c.5)
    let expr = "<math>
        <mmultiscripts><mi>n</mi><none/><msub><mi>x</mi><msub><mi>a</mi><mi>j</mi></msub></msub></mmultiscripts>
        </math>";
    test_braille("Nemeth", expr, "⠝⠘⠭⠘⠰⠁⠘⠰⠰⠚")?;
    return Ok(());
}

#[test]
fn left_sup_14_23() -> Result<()> {
    // Nemeth 2022 Example 14-23; was left_sup_75_1 (1972 code 75.1)
    let expr = "<math><mmultiscripts><mi>n</mi><mprescripts/><none/><mi>x</mi></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠘⠭⠐⠝")?;
    return Ok(());
}

#[test]
fn left_sup_14_26() -> Result<()> {
    // Nemeth 2022 Example 14-26; was left_sup_75_4 (1972 code 75.4)
    let expr = "<math><mmultiscripts><mi>n</mi><mi>y</mi><none/><mprescripts/><mi>x</mi><none/></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠰⠭⠐⠝⠰⠽")?;
    return Ok(());
}

#[test]
fn left_sup_14_29() -> Result<()> {
    // Nemeth 2022 Example 14-29; was left_sup_75_7 (1972 code 75.7)
    let expr = "<math><mmultiscripts><mi>x</mi><mprescripts/><none/>
            <mmultiscripts><mi>n</mi><mprescripts/><mi>a</mi><none/></mmultiscripts>
        </mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠘⠰⠁⠘⠝⠐⠭")?;
    return Ok(());
}

#[test]
fn left_sup_14_30() -> Result<()> {
    // Nemeth 2022 Example 14-30; was left_sup_75_8 (1972 code 75.8)
    let expr = "<math><mmultiscripts><mi>x</mi><mprescripts/><msup><mi>n</mi><mi>a</mi></msup><none/></mmultiscripts>
        </math>";
    test_braille("Nemeth", expr, "⠰⠝⠰⠘⠁⠐⠭")?;
    return Ok(());
}

#[test]
fn left_sup_14_103() -> Result<()> {
    // Nemeth 2022 Example 14-103; was left_sup_75_12 (1972 code 75.12)
    // updated to 2022 rev: Example 14-103: Left Superscript Following Right Superscript
    let expr = "<math><msup><mi>p</mi><mi>b</mi></msup>
        <mmultiscripts><mi>q</mi><mprescripts/><none/><mi>c</mi></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠏⠘⠃⠐⠘⠉⠐⠟")?;
    return Ok(());
}

#[test]
fn left_sup_after_subsup() -> Result<()> {
    // Not a book example: like 14-103, but the right scripts are an msubsup.
    // A left script that follows a right script needs the multipurpose indicator (24.1d)
    let expr = "<math><msubsup><mi>p</mi><mi>a</mi><mi>b</mi></msubsup>
        <mmultiscripts><mi>q</mi><mprescripts/><none/><mi>c</mi></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠏⠰⠁⠘⠃⠐⠘⠉⠐⠟")?;
    return Ok(());
}

#[test]
fn left_sub_14_104() -> Result<()> {
    // Right Subscript Followed by Left Subscript
    let expr = "<math><msub><mi>P</mi><mi>b</mi></msub>
        <mmultiscripts><mi>Q</mi><mprescripts/><mi>c</mi><none/></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠠⠏⠰⠃⠐⠰⠉⠐⠠⠟")?;
    return Ok(());
}


#[test]
fn german_base_14_38() -> Result<()> {
    // Nemeth 2022 Example 14-38; was german_base_77_4_3 (1972 code 77.4.3)
    let expr = "<math><msub> <mi>𝔄</mi> <mn>1</mn> </msub></math>";
    test_braille("Nemeth", expr, "⠸⠠⠁⠂")?;
    return Ok(());
}

#[test]
fn prime_14_39() -> Result<()> {
    // Nemeth 2022 Example 14-39 (also Example 23-39); was prime_77_4_4 (1972 code 77.4.4)
    let expr = "<math><msub> <msup><mi>x</mi><mo>'</mo></msup> <mn>1</mn> </msub></math>";
    test_braille("Nemeth", expr, "⠭⠄⠂")?;
    return Ok(());
}

#[test]
fn prescript_77_4_6() -> Result<()> {
    let expr = "<math><mmultiscripts> <mi>x</mi> <mprescripts/> <mn>3</mn><none/></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠰⠒⠐⠭")?;
    return Ok(());
}

#[test]
fn prescript_14_40() -> Result<()> {
    // Nemeth 2022 Example 14-40; was prescript_77_4_7 (1972 code 77.4.7)
    let expr = "<math><msub><mi>x</mi><msub><mi>i</mi><mn>1</mn></msub></msub></math>";
    test_braille("Nemeth", expr, "⠭⠰⠊⠰⠰⠂")?;
    return Ok(());
}

#[test]
fn log_14_41() -> Result<()> {
    // Nemeth 2022 Example 14-41; was log_77_4_8 (1972 code 77.4.8)
    let expr = "<math><msub><mi>log</mi><mn>2</mn></msub> <mi>x</mi></math>";
    test_braille("Nemeth", expr, "⠇⠕⠛⠆⠀⠭")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_43() -> Result<()> {
    // Nemeth 2022 Example 14-43; was mmultiscripts_77_4_10 (1972 code 77.4.10)
    // not  right to use msub because the subscripts should be aligned -- nested msub's won't align subscripts -- mmultiscripts solves this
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
    test_braille("Nemeth", expr, "⠷⠠⠉⠠⠕⠒⠾⠰⠆")?;
    return Ok(());
}

#[test]
fn word_14_45() -> Result<()> {
    // Nemeth 2022 Example 14-45; was word_77_4_12 (1972 code 77.4.12)
    let expr = "<math><msub><mi>seven</mi><mn>3</mn></msub></math>";
    test_braille("Nemeth", expr, "⠎⠑⠧⠑⠝⠰⠒")?;
    return Ok(());
}

#[test]
fn prescript_14_50() -> Result<()> {
    // Nemeth 2022 Example 14-50; was prescript_77_4_18 (1972 code 77.4.18)
    // from MathJaX
    let expr = "<math><msub><mrow/><mn>3</mn></msub><msub><mi>x</mi><mn>1</mn></msub></math>";
    test_braille("Nemeth", expr, "⠰⠒⠐⠭⠂")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_50() -> Result<()> {
    // Nemeth 2022 Example 14-50; was mmultiscripts_77_4_18 (1972 code 77.4.18)
    // from WIRIS (changed empty mrow to 'none')
    let expr = "<math><mmultiscripts><mi>x</mi><mn>1</mn><none/><mprescripts/><mn>3</mn><none/></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠰⠒⠐⠭⠂")?;
    return Ok(());
}

#[test]
fn comma_number_14_52() -> Result<()> {
    // Nemeth 2022 Example 14-52; was comma_number_77_4_20 (1972 code 77.4.20)
    // mathml from mathjax output for "x_{10,000}"
    let expr = "<math><msub><mi>x</mi><mrow><mn>10</mn><mo>,</mo><mn>000</mn></mrow></msub></math>";
    test_braille("Nemeth", expr, "⠭⠂⠴⠠⠴⠴⠴")?;
    return Ok(());
}

#[test]
fn sum_14_55() -> Result<()> {
    // Nemeth 2022 Example 14-55; was sum_77_4_23 (1972 code 77.4.23)
    let expr = "<math><msubsup><mo>&#x2211;</mo><mn>0</mn><mi>n</mi></msubsup><msub><mi>a</mi><mi>k</mi></msub></math>";
    test_braille("Nemeth", expr, "⠨⠠⠎⠴⠘⠝⠐⠁⠰⠅")?;
    return Ok(());
}

#[test]
fn product_77_4_24() -> Result<()> {
    let expr = "<math><msubsup><mo>&#x220F;</mo><mn>0</mn><mi>n</mi></msubsup><msub><mi>a</mi><mi>k</mi></msub></math>";
    test_braille("Nemeth", expr, "⠨⠠⠏⠴⠘⠝⠐⠁⠰⠅")?;
    return Ok(());
}

#[test]
fn integral_14_57() -> Result<()> {
    // Nemeth 2022 Example 14-57; was integral_77_4_26 (1972 code 77.4.26)
    let expr = "<math>
            <msubsup>
                <mo>&#x222B;</mo>
                <mn>0</mn>
                <msqrt><mn>1</mn><mo>-</mo><msup><mi>x</mi><mn>2</mn></msup></msqrt> 
            </msubsup>
            <mrow><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mi>d</mi><mi>x</mi></mrow>
        </math>";
    test_braille("Nemeth", expr, "⠮⠰⠴⠘⠜⠂⠤⠭⠘⠘⠆⠘⠻⠐⠋⠷⠭⠾⠙⠭")?;
    return Ok(());
}

#[test]
fn comma_space_14_58() -> Result<()> {
    // Nemeth 2022 Example 14-58; was comma_space_78_1 (1972 code 78.1)
    // WIRIS output when typed with spaces (which I doubt people do)
    let expr = "<math><msub><mi>x</mi>
         <mrow><mi>i</mi><mo>,</mo><mo>&#xA0;</mo><mi>j</mi><mo>,</mo><mo>&#xA0;</mo><mi>k</mi></mrow></msub></math>";
    test_braille("Nemeth", expr, "⠭⠰⠊⠪⠚⠪⠅")?;
    return Ok(());
}

#[test]
fn comma_14_59() -> Result<()> {
    // Nemeth 2022 Example 14-59; was comma_78_2 (1972 code 78.2)
    let expr = "<math><msub><mi>x</mi><mrow><mo>(</mo><mi>a</mi><mo>,</mo><mi>b</mi><mo>)</mo></mrow></msub></math>";
    test_braille("Nemeth", expr, "⠭⠰⠷⠁⠪⠃⠾")?;
    return Ok(());
}

#[test]
fn comma_14_59_invisible() -> Result<()> { // test with invisible comma -- should be the same (issue #40)
    // Nemeth 2022 Example 14-59; was comma_78_2_invisible (1972 code 78.2)
    let expr = "<math><msub><mi>x</mi><mrow><mo>(</mo><mi>a</mi><mo>&#x2063;</mo><mi>b</mi><mo>)</mo></mrow></msub>
        </math>";
    test_braille("Nemeth", expr, "⠭⠰⠷⠁⠪⠃⠾")?;
    return Ok(());
}

#[test]
fn comma_14_60() -> Result<()> {
    // Nemeth 2022 Example 14-60; was comma_78_3 (1972 code 78.3)
    let expr = "<math><msub><mi>x</mi><mrow><mn>1</mn><mo>,</mo><mn>2</mn></mrow></msub></math>";
    test_braille("Nemeth", expr, "⠭⠰⠂⠪⠆")?;
    return Ok(());
}

#[test]
fn comma_14_63() -> Result<()> {
    // Nemeth 2022 Example 14-63 (also Example 8-51); was comma_78_6 (1972 code 78.6)
    // WIRIS output when typed with spaces
    let expr = "<math><mo>(</mo><mi>x</mi><mo>,</mo><mo>&#xA0;</mo><mi>y</mi><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠭⠠⠀⠽⠾")?;
    return Ok(());
}

#[test]
fn nested_super_14_65() -> Result<()> {
    // Nemeth 2022 Example 14-65; was nested_super_79_a_2 (1972 code 79.a.2)
    let expr = "<math><msub><mi>x</mi><mi>a</mi></msub><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></math>";
    test_braille("Nemeth", expr, "⠭⠰⠁⠐⠬⠽⠘⠆")?;
    return Ok(());
}

#[test]
fn nested_super_14_66() -> Result<()> {
    // Nemeth 2022 Example 14-66; was nested_super_79_a_3 (1972 code 79.a.3)
    let expr = "<math>
        <mfrac><mrow><msup><mi>e</mi><mrow><msup><mi>x</mi><mn>2</mn></msup></mrow></msup></mrow><mn>2</mn></mfrac>
        </math>";
    test_braille("Nemeth", expr, "⠹⠑⠘⠭⠘⠘⠆⠐⠌⠆⠼")?;
    return Ok(());
}

#[test]
fn punctuation_after_sup_14_69() -> Result<()> {
    // Nemeth 2022 Example 14-69; was punctuation_after_sup_79_b_2 (1972 code 79.b.2)
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup><mo>,</mo><msup><mi>x</mi><mn>3</mn></msup></math>";
    test_braille("Nemeth", expr, "⠭⠘⠆⠠⠀⠭⠘⠒")?;
    return Ok(());
}

#[test]
fn comma_in_number_in_sup_14_70() -> Result<()> {
    // Nemeth 2022 Example 14-70; was comma_in_number_in_sup_79_b_3 (1972 code 79.b.3)
    // bad mn from Wiris
    let expr = "<math><msup><mi>x</mi><mrow><mn>10</mn><mo>,</mo><mn>000</mn></mrow></msup></math>";
    test_braille("Nemeth", expr, "⠭⠘⠂⠴⠠⠴⠴⠴")?;
    return Ok(());
}

#[test]
fn comma_in_sup_14_71() -> Result<()> {
    // Nemeth 2022 Example 14-71; was comma_in_sup_79_b_4 (1972 code 79.b.4)
    let expr = "<math><msub><mi>x</mi><mrow><mi>i</mi><mo>,</mo><mi>j</mi></mrow></msub></math>";
    test_braille("Nemeth", expr, "⠭⠰⠊⠪⠚")?;
    return Ok(());
}


#[test]
fn comma_ellipsis_in_sub_79_b_5() -> Result<()> {
    let expr = "<math> <msub><mi>P</mi>
        <mrow><msub><mi>n</mi><mn>1</mn></msub>
          <mo>,</mo>
          <msub><mi>n</mi><mn>2</mn></msub>
          <mo>,</mo><mo>&#x2026;</mo>
          </mrow></msub></math>";
    test_braille("Nemeth", expr, "⠠⠏⠰⠝⠰⠰⠂⠰⠪⠝⠰⠰⠆⠰⠪⠀⠄⠄⠄")?;
    return Ok(());
}
#[test]
fn text_after_sup_14_73() -> Result<()> {
    // Nemeth 2022 Example 14-73; was text_after_sup_79_c_3 (1972 code 79.c.3)
    // bad mn from Wiris; also &A0;
    let expr = "<math><mn>6</mn><mo>.</mo><mn>696</mn><mo>×</mo><msup><mn>10</mn><mn>8</mn></msup><mo>&#xA0;</mo>
        <mtext>mph</mtext></math>";
    test_braille("Nemeth", expr, "⠼⠖⠨⠖⠔⠖⠈⠡⠂⠴⠘⠦⠀⠍⠏⠓")?;
    return Ok(());
}

#[test]
fn table_entry_after_sup_14_74() -> Result<()> {
    // Nemeth 2022 Example 14-74; was table_entry_after_sup_79_c_4 (1972 code 79.c.4)
    let expr = "<math><mrow><mo>(</mo>
        <mtable><mtr>
          <mtd><msup><mi>x</mi><mn>2</mn></msup></mtd>
          <mtd><msup><mi>y</mi><mn>2</mn></msup></mtd>
        </mtr></mtable>
        <mo>)</mo></mrow></math>";
    test_braille("Nemeth", expr, "⠷⠭⠘⠆⠀⠽⠘⠆⠐⠾")?;
    return Ok(());
}

#[test]
fn nested_super_space_14_79() -> Result<()> {
    // Nemeth 2022 Example 14-79 (also Example 18-8); was nested_super_space_79_d_3 (1972 code 79.d.3)
    let expr = "<math><msup><mi>cos</mi><mn>2</mn></msup><mi>x</mi></math>";
    test_braille("Nemeth", expr, "⠉⠕⠎⠘⠆⠀⠭")?;
    return Ok(());
}

#[test]
fn nested_super_space_14_80() -> Result<()> {
    // Nemeth 2022 Example 14-80; was nested_super_space_79_d_7 (1972 code 79.d.7)
    let expr = "<math><mrow><msup><mi>e</mi><mrow><msup><mi>cos</mi><mn>2</mn></msup><mi>x</mi></mrow></msup></mrow>
        </math>";
    test_braille("Nemeth", expr, "⠑⠘⠉⠕⠎⠘⠘⠆⠀⠭")?;
    return Ok(());
}

#[test]
fn nested_sup_sup_space_14_83() -> Result<()> {
    // Nemeth 2022 Example 14-83; was nested_sup_sup_space_79_d_9 (1972 code 79.d.9)
    let expr = "<math><msup><mi>q</mi><mrow><msub><mi>log</mi><mi>q</mi></msub><mi>a</mi></mrow></msup></math>";
    test_braille("Nemeth", expr, "⠟⠘⠇⠕⠛⠘⠰⠟⠀⠁")?;
    return Ok(());
}

#[test]
fn whitespace_in_sup_14_85() -> Result<()> {
    // Nemeth 2022 Example 14-85; was whitespace_in_sup_79_e_1 (1972 code 79.e.1)
    let expr = "<math><msup><mi>e</mi><mn>3.14159 26535</mn></msup></math>";
    test_braille("Nemeth", expr, "⠑⠘⠒⠨⠂⠲⠂⠢⠔⠀⠆⠖⠢⠒⠢")?;
    return Ok(());
}

#[test]
fn ellipsis_level_14_86() -> Result<()> {
    // Nemeth 2022 Example 14-86; was ellipsis_level_79_f_1 (1972 code 79.f.1)
    let expr = "<math><msup><mi>x</mi>
        <mrow><mn>1</mn><mo>+</mo><mn>1</mn><mo>/</mo><mn>2</mn><mo>+</mo><mn>1</mn><mo>/</mo><mn>3</mn><mo>+</mo>
        <mo>…</mo><mo>+</mo><mn>1</mn><mo>/</mo><mi>n</mi></mrow></msup></math>";
    test_braille("Nemeth", expr, "⠭⠘⠂⠬⠂⠸⠌⠆⠬⠂⠸⠌⠒⠬⠀⠄⠄⠄⠀⠬⠂⠸⠌⠝")?;
    return Ok(());
}

#[test]
fn comparison_14_92() -> Result<()> {
    // Nemeth 2022 Example 14-92; was comparison_79_g_2 (1972 code 79.g.2)
    let expr = "<math><msup><mn>2</mn><mi>x</mi></msup><mo>&lt;</mo><msup><mn>3</mn><mi>x</mi></msup></math>";
    test_braille("Nemeth", expr, "⠼⠆⠘⠭⠀⠐⠅⠀⠼⠒⠘⠭")?;
    return Ok(());
}

#[test]
fn sub_ind_14_94() -> Result<()> {
    // Nemeth 2022 Example 14-94; was sub_ind_79_g_4 (1972 code 79.g.4)
    let expr = "<math><msub><mo>∫</mo><mrow><mi>u</mi><mo>=</mo><mi>a</mi></mrow></msub></math>";
    test_braille("Nemeth", expr, "⠮⠰⠥⠀⠰⠨⠅⠀⠁")?;
    return Ok(());
}

#[test]
fn baseline_14_95() -> Result<()> {
    // Nemeth 2022 Example 14-95 (also Example 16-4); was baseline_80_a_1 (1972 code 80.a.1)
    let expr = "<math><msqrt><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></msqrt>
        </math>";
    test_braille("Nemeth", expr, "⠜⠭⠘⠆⠐⠬⠽⠘⠆⠐⠻")?;
    return Ok(());
}

#[test]
fn superscript_14_96() -> Result<()> {
    // Nemeth 2022 Example 14-96; was superscript_80_a_2 (1972 code 80.a.2)
    let expr = "<math><msup><mi>e</mi>
        <msqrt><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></msqrt></msup></math>";
    test_braille("Nemeth", expr, "⠑⠘⠜⠭⠘⠘⠆⠘⠬⠽⠘⠘⠆⠘⠻")?;
    return Ok(());
}


#[test]
fn left_sub_14_105() -> Result<()> {
    // Right Numeric Subscript and Left Subscript
    let expr = "<math><msub><mi>P</mi><mn>1</mn></msub>
        <mmultiscripts><mi>Q</mi><mprescripts/><mn>2</mn><none/></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠠⠏⠂⠐⠰⠆⠐⠠⠟")?;
    return Ok(());
}

#[test]
fn sub_ind_mmultiscripts_14_105() -> Result<()> {
    // Nemeth 2022 Example 14-105 (right subscript written with mmultiscripts); was sub_ind_mmultiscripts_80_b_3 (1972 code 80.b.3)
    // A left script that follows a right script needs the multipurpose indicator (24.1d)
    let expr = "<math><mmultiscripts><mi>P</mi><mn>1</mn><none/></mmultiscripts>
                           <mmultiscripts><mi>Q</mi><mprescripts/><mn>2</mn><none/></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠠⠏⠂⠐⠰⠆⠐⠠⠟")?;
    return Ok(());
}

#[test]
fn sub_ind_14_106() -> Result<()> {
    // Nemeth 2022 Example 14-106 (also Example 15-46); was sub_ind_80_b_4 (1972 code 80.b.4)
    // also Example 14-106: Subscript with Subscript
    let expr = "<math><msub><mi>A</mi><mrow><mover><mi>x</mi><mo>~</mo></mover><mo>+</mo>
        <mover><mi>y</mi><mo>~</mo></mover></mrow></msub></math>";
    test_braille("Nemeth", expr, "⠠⠁⠰⠐⠭⠣⠈⠱⠻⠬⠰⠐⠽⠣⠈⠱⠻")?;
    return Ok(());
}

#[test]
fn numeric_sub_14_116() -> Result<()> {
    // Nemeth 2022 Example 14-116; was numeric_sub_81_a_1 (1972 code 81.a.1)
    let expr = "<math><mo>(</mo><msub><mi>x</mi><mn>1</mn></msub><mo>+</mo><mn>1</mn><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠭⠂⠬⠂⠾")?;
    return Ok(());
}

#[test]
fn msubsup_14_121() -> Result<()> {
    // Nemeth 2022 Example 14-121; was msubsup_82_a_1 (1972 code 82.a.1)
    let expr = "<math><msubsup><mi>x</mi><mi>a</mi><mi>n</mi></msubsup></math>";
    test_braille("Nemeth", expr, "⠭⠰⠁⠘⠝")?;
    return Ok(());
}

#[test]
fn msubsup_14_123() -> Result<()> {
    // Nemeth 2022 Example 14-123; was msubsup_82_a_3 (1972 code 82.a.3)
    let expr = "<math><msubsup><mi>x</mi><mn>1</mn><mn>2</mn></msubsup></math>";
    test_braille("Nemeth", expr, "⠭⠂⠘⠆")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_121() -> Result<()> {
    // Nemeth 2022 Example 14-121; was mmultiscripts_82_a_1 (1972 code 82.a.1)
    let expr = "<math><mmultiscripts><mi>x</mi><mi>a</mi><mi>n</mi></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠭⠰⠁⠘⠝")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_122() -> Result<()> {
    // Nemeth 2022 Example 14-122; was mmultiscripts_82_a_2 (1972 code 82.a.2)
    let expr = "<math><mmultiscripts><mi>x</mi><mprescripts/><mi>a</mi><mi>n</mi></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠰⠁⠘⠝⠐⠭")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_123() -> Result<()> {
    // Nemeth 2022 Example 14-123; was mmultiscripts_82_a_3 (1972 code 82.a.3)
    let expr = "<math><mmultiscripts><mi>x</mi><mn>1</mn><mn>2</mn></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠭⠂⠘⠆")?;
    return Ok(());
}

#[test]
fn sub_sup_14_124() -> Result<()> {
    // Nemeth 2022 Example 14-124; was sub_sup_82_b_1 (1972 code 82.b.1)
    let expr = "<math><msub><msup><mi>a</mi><mi>n</mi></msup><mi>m</mi></msub></math>";
    test_braille("Nemeth", expr, "⠁⠘⠝⠐⠰⠍")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_124() -> Result<()> {
    // Nemeth 2022 Example 14-124; was mmultiscripts_82_b_1 (1972 code 82.b.1)
    let expr = "<math><mmultiscripts><mi>a</mi><none/><mi>n</mi><mi>m</mi><none/></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠁⠘⠝⠐⠰⠍")?;
    return Ok(());
}

#[test]
fn sub_sup_14_125() -> Result<()> {
    // Nemeth 2022 Example 14-125; was sub_sup_82_b_2 (1972 code 82.b.2)
    let expr = "<math><msup><msub><mi>a</mi><mi>m</mi></msub><mi>n</mi></msup></math>";
    test_braille("Nemeth", expr, "⠁⠰⠍⠐⠘⠝")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_125() -> Result<()> {
    // Nemeth 2022 Example 14-125; was mmultiscripts_82_b_2 (1972 code 82.b.2)
    let expr = "<math><mmultiscripts><mi>a</mi><mi>m</mi><none/><none/><mi>n</mi></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠁⠰⠍⠐⠘⠝")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_126() -> Result<()> {
    // Nemeth 2022 Example 14-126; was mmultiscripts_82_b_3 (1972 code 82.b.3)
    let expr = "<math><mmultiscripts><mi>x</mi><mprescripts/><none/><mi>a</mi><mi>b</mi><none/></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠘⠁⠐⠰⠃⠐⠭")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_127() -> Result<()> {
    // Nemeth 2022 Example 14-127; was mmultiscripts_82_b_4 (1972 code 82.b.4)
    let expr = "<math><mmultiscripts><mi>x</mi><mprescripts/><mi>b</mi><none/><none/><mi>a</mi></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠰⠃⠐⠘⠁⠐⠭")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_128() -> Result<()> {
    // Nemeth 2022 Example 14-128; was mmultiscripts_82_b_5 (1972 code 82.b.5)
    let expr = "<math><mmultiscripts><mi>x</mi><mn>1</mn><none/><none/><mn>2</mn></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠭⠂⠐⠘⠆")?;
    return Ok(());
}

#[test]
fn mmultiscripts_14_129() -> Result<()> {
    // Nemeth 2022 Example 14-129; was mmultiscripts_82_b_6 (1972 code 82.b.6)
    let expr = "<math><mmultiscripts><mi>x</mi><mi>a</mi><mo>'</mo><none/><mi>b</mi></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠭⠄⠰⠁⠐⠘⠃")?;
    return Ok(());
}

#[test]
fn prime_14_131() -> Result<()> {
    // Nemeth 2022 Example 14-131; was prime_83_b_1 (1972 code 83.b.1)
    let expr = "<math><msubsup><mi>x</mi><mi>a</mi><mo>'</mo></msubsup></math>";
    test_braille("Nemeth", expr, "⠭⠄⠰⠁")?;
    return Ok(());
}

#[test]
fn prime_mmultiscripts_14_132() -> Result<()> {
    // Nemeth 2022 Example 14-132 (also Example 23-37); was prime_mmultiscripts_83_b_2 (1972 code 83.b.2)
    let expr = "<math><mmultiscripts> <mi>x</mi> <none/><mo>'</mo> <none/><mn>2</mn></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠭⠄⠘⠆")?;
    return Ok(());
}

#[test]
fn prime_mathjax_14_132() -> Result<()> {
    // Nemeth 2022 Example 14-132 (also Example 23-37); was prime_mathjax_83_b_2 (1972 code 83.b.2)
    // from MathJax with input x^{\prime 2}
    let expr = "<math><msup> <mrow><mi>x</mi><mo>'</mo></mrow> <mn>2</mn></msup></math>";
    test_braille("Nemeth", expr, "⠭⠄⠘⠆")?;
    return Ok(());
}

#[test]
fn prime_wiris_14_132() -> Result<()> {
    // Nemeth 2022 Example 14-132 (also Example 23-37); was prime_wiris_83_b_2 (1972 code 83.b.2)
    let expr = "<math><msup><mi>x</mi> <mrow><mi>&#x2032;</mi><mn>2</mn></mrow> </msup></math>";
    test_braille("Nemeth", expr, "⠭⠄⠘⠆")?;
    return Ok(());
}

#[test]
fn prime_14_133() -> Result<()> {
    // Nemeth 2022 Example 14-133; was prime_83_b_3 (1972 code 83.b.3)
    let expr = "<math><mmultiscripts> <mi>x</mi> <none/><mo>'</mo> <mi>a</mi><mi>b</mi></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠭⠄⠰⠁⠘⠃")?;
    return Ok(());
}

#[test]
fn prime_14_134() -> Result<()> {
    // Nemeth 2022 Example 14-134; was prime_83_b_4 (1972 code 83.b.4)
    let expr = "<math><msubsup> <msup><mi>x</mi><mo>''</mo></msup> <mn>1</mn> <mn>3</mn></msubsup></math>";
    test_braille("Nemeth", expr, "⠭⠄⠄⠂⠘⠒")?;
    return Ok(());
}

#[test]
fn prime_mmultiscripts_14_134() -> Result<()> {
    // Nemeth 2022 Example 14-134; was prime_mmultiscripts_83_b_4 (1972 code 83.b.4)
    let expr = "<math><mmultiscripts> <mi>x</mi> <none/><mo>''</mo> <mn>1</mn><mn>3</mn></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠭⠄⠄⠂⠘⠒")?;
    return Ok(());
}

#[test]
fn prime_14_135() -> Result<()> {
    // Nemeth 2022 Example 14-135; was prime_83_b_5 (1972 code 83.b.5)
    let expr = "<math><mmultiscripts> <mi>x</mi> <none/><mo>'</mo> <none/><mo>*</mo></mmultiscripts></math>";
    test_braille("Nemeth", expr, "⠭⠄⠘⠈⠼")?;
    return Ok(());
}

#[test]
fn prime_14_136() -> Result<()> {
    // Nemeth 2022 Example 14-136; was prime_83_b_6 (1972 code 83.b.6)
    let expr = "<math><msup> <mi>x</mi> <mrow><mo>*</mo> <mo>'</mo></mrow> </msup></math>";
    test_braille("Nemeth", expr, "⠭⠘⠈⠼⠄")?;
    return Ok(());
}

#[test]
fn prime_14_137() -> Result<()> {
    // Nemeth 2022 Example 14-137; was prime_83_b_7 (1972 code 83.b.7)
    let expr = "<math>
        <msubsup>
            <mi>A</mi>
            <mrow><mi>u</mi><mi>e</mi></mrow>
            <mrow><mo>&#x2217;</mo><mo>&#x2032;</mo></mrow>
        </msubsup>
    </math>";
    test_braille("Nemeth", expr, "⠠⠁⠰⠥⠑⠘⠈⠼⠄")?;
    return Ok(());
}

#[test]
fn prime_14_138() -> Result<()> {
    // Nemeth 2022 Example 14-138; was prime_83_b_8 (1972 code 83.b.8)
    let expr = "<math>
        <msubsup>
            <mi>A</mi>
            <mrow><mi>u</mi><mi>e</mi></mrow>
            <mrow><mo>&#x2032;</mo><mo>&#x2217;</mo></mrow>
        </msubsup>
    </math>";
    test_braille("Nemeth", expr, "⠠⠁⠄⠰⠥⠑⠘⠈⠼")?;
    return Ok(());
}

#[test]
fn underbar_15_24() -> Result<()> {
    // Nemeth 2022 Example 15-24; was underbar_86_a_1 (1972 code 86.a.1)
    // Note: NFB lessons added a contracted form (lesson 12.5.1.b)
    let expr = "<math><munder><mi>x</mi><mo>&#xAF;</mo></munder></math>";
    test_braille("Nemeth", expr, "⠭⠩⠱")?;
    return Ok(());
}

#[test]
fn menclose_15_24() -> Result<()> {
    // Nemeth 2022 Example 15-24; was menclose_86_a_1 (1972 code 86.a.1)
    // Note: NFB lessons added a contracted form (lesson 12.5.1.b)
    let expr = "<math><menclose notation='bottom'><mi>x</mi></menclose></math>";
    test_braille("Nemeth", expr, "⠭⠩⠱")?;
    return Ok(());
}

#[test]
fn lim_15_3() -> Result<()> {
    // Nemeth 2022 Example 15-3 (also Example 18-11, Example 18-6); was lim_86_a_3 (1972 code 86.a.3)
    let expr = "<math><munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mn>0</mn></mrow></munder><mi>f</mi>
        <mo>(</mo><mi>x</mi><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠐⠇⠊⠍⠩⠭⠀⠫⠕⠀⠼⠴⠻⠀⠋⠷⠭⠾")?;
    return Ok(());
}

#[test]
fn overbar_15_4() -> Result<()> {
    // Nemeth 2022 Example 15-4 (also Example 14-99); was overbar_86_a_4 (1972 code 86.a.4)
    let expr = "<math><mover><msup><mi>x</mi><mn>2</mn></msup><mo>&#xAF;</mo></mover></math>";
    test_braille("Nemeth", expr, "⠐⠭⠘⠆⠐⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn menclose_15_4() -> Result<()> {
    // Nemeth 2022 Example 15-4 (also Example 14-99); was menclose_86_a_4 (1972 code 86.a.4)
    let expr = "<math><menclose notation='top'><msup><mi>x</mi><mn>2</mn></msup></menclose></math>";
    test_braille("Nemeth", expr, "⠐⠭⠘⠆⠐⠣⠱⠻")?;
    return Ok(());
}


#[test]
fn mathml_spec_example_86_a() -> Result<()> {
    let expr = "<math>
        <munder><mo>(</mo><mo>&#x5F;<!--LOW LINE--></mo></munder>
        <mfrac><mi>a</mi><mi>b</mi></mfrac>
        <mover><mo>)</mo><mo>&#x203E;<!--OVERLINE--></mo></mover>
    </math>";
    test_braille("Nemeth", expr, "⠐⠷⠩⠱⠻⠹⠁⠌⠃⠼⠐⠾⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn mathml_spec_example_alt_char_86_a() -> Result<()> {
    let expr = "<math>
        <munder><mo>(</mo><mo>&#x2015;</mo></munder>
        <mfrac><mi>a</mi><mi>b</mi></mfrac>
        <mover><mo>)</mo><mo>&#x2015;</mo></mover>
    </math>";
    test_braille("Nemeth", expr, "⠐⠷⠩⠱⠻⠹⠁⠌⠃⠼⠐⠾⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn menclose_lesson_12_5_5_5() -> Result<()> {
    // this is what WIRIS exports
    let expr = "<math><mi>A</mi><mo>(</mo><menclose notation='bottom'><mi>s</mi></menclose><mi>n</mi><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠠⠁⠷⠎⠩⠱⠝⠾")?;
    return Ok(());
}

#[test]
fn munder_lesson_12_5_5_5() -> Result<()> {
    let expr = "<math><mi>A</mi><mo>(</mo><munder><mi>s</mi><mo>&#xAF;</mo></munder><mi>n</mi><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠠⠁⠷⠎⠩⠱⠝⠾")?;
    return Ok(());
}

#[test]
fn overbar_15_9() -> Result<()> {
    // Nemeth 2022 Example 15-9; was overbar_86_b_1 (1972 code 86.b.1)
    let expr = "<math><mover><mi>x</mi><mo>&#xAF;</mo></mover></math>";
    test_braille("Nemeth", expr, "⠭⠱")?;
    return Ok(());
}

#[test]
fn menclose_15_9() -> Result<()> {
    // Nemeth 2022 Example 15-9; was menclose_86_b_1 (1972 code 86.b.1)
    let expr = "<math><menclose notation='top'><mi>x</mi></menclose></math>";
    test_braille("Nemeth", expr, "⠭⠱")?;
    return Ok(());
}

#[test]
fn overbar_15_2() -> Result<()> {
    // Nemeth 2022 Example 15-2; was overbar_86_b_2 (1972 code 86.b.2)
    let expr = "<math><mover>
            <mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow>
            <mo>&#xAF;</mo>
        </mover></math>";
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn primed_15_14() -> Result<()> {
    // Nemeth 2022 Example 15-14 (also Example 23-41); was primed_86_b_6 (1972 code 86.b.6)
    let expr = "<math><msup><mrow><mover><mi>x</mi><mo>&#xAF;</mo></mover></mrow><mo>&#x2032;</mo></msup></math>";
    test_braille("Nemeth", expr, "⠭⠱⠄")?;
    return Ok(());
}

#[test]
fn menclose_primed_15_14() -> Result<()> {
    // Nemeth 2022 Example 15-14 (also Example 23-41); was menclose_primed_86_b_6 (1972 code 86.b.6)
    let expr = "<math><msup><menclose notation='top'><mi>x</mi></menclose><mo>&#x2032;</mo></msup></math>";
    test_braille("Nemeth", expr, "⠭⠱⠄")?;
    return Ok(());
}

#[test]
fn overbar_15_18() -> Result<()> {
    // Nemeth 2022 Example 15-18; was overbar_86_b_10 (1972 code 86.b.10)
    let expr = "<math><mn>3</mn><mo>.</mo><mn>5</mn><mover><mn>4</mn><mo>&#xAF;</mo></mover></math>";
    test_braille("Nemeth", expr, "⠼⠒⠨⠢⠲⠱")?;
    return Ok(());
}

#[test]
fn overbar_15_19() -> Result<()> {
    // Nemeth 2022 Example 15-19; was overbar_86_b_11 (1972 code 86.b.11)
    let expr = "<math><mover><mfenced>
            <mrow><mover><mi>a</mi><mo>&#xAF;</mo></mover><mi mathvariant='bold'>A</mi><mo>+</mo>
                <mover><mi>b</mi><mo>&#xAF;</mo></mover><mi mathvariant='bold'>B</mi></mrow>
        </mfenced><mo>&#xAF;</mo></mover></math>";
    test_braille("Nemeth", expr, "⠐⠷⠁⠱⠸⠰⠠⠁⠬⠃⠱⠸⠰⠠⠃⠾⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn menclose_15_19() -> Result<()> {
    // Nemeth 2022 Example 15-19; was menclose_86_b_11 (1972 code 86.b.11)
    let expr = "<math><menclose notation='top'><mfenced>
            <mrow><menclose notation='top'><mi>a</mi></menclose><mi mathvariant='bold'>A</mi><mo>+</mo>
            <menclose notation='top'><mi>b</mi></menclose><mi mathvariant='bold'>B</mi></mrow>
        </mfenced></menclose></math>";
    test_braille("Nemeth", expr, "⠐⠷⠁⠱⠸⠰⠠⠁⠬⠃⠱⠸⠰⠠⠃⠾⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn order2_overbar_15_34() -> Result<()> {
    // Nemeth 2022 Example 15-34; was order2_overbar_87_a_1 (1972 code 87.a.1)
    let expr = "<math><mover>
            <mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow>
            <mover><mo>&#xAF;</mo><mrow><mi>a</mi><mo>=</mo><mn>3</mn></mrow></mover>
        </mover></math>";
    // this is a possible other interpretation of 87a(1), but I think the above is the right one
    // let expr = "<math><mover>
    //         <mover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>&#xAF;</mo></mover>
    //         <mrow><mi>a</mi><mo>=</mo><mn>3</mn></mrow>
    //      </mover></math>";
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠣⠱⠣⠣⠁⠀⠨⠅⠀⠼⠒⠻")?;
    return Ok(());
}

#[test]
fn bar_above_and_below_15_36() -> Result<()> {
    // Nemeth 2022 Example 15-36; was bar_above_and_below_88_1 (1972 code 88.1)
    let expr = "<math><munderover>
            <mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow>
            <mo>&#xAF;</mo>
            <mo>&#xAF;</mo>
        </munderover></math>";
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠱⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn above_and_below_15_37() -> Result<()> {
    // Nemeth 2022 Example 15-37; was above_and_below_88_2 (1972 code 88.2)
    let expr = "<math>
        <munderover><mo>&#x2211;</mo><mrow><mi>n</mi><mo>=</mo><mn>1</mn></mrow><mo>&#x221E;</mo></munderover>
        <mfrac><mn>1</mn><msup><mn>2</mn><mi>n</mi></msup></mfrac><mo>=</mo><mn>1</mn></math>";
    test_braille("Nemeth", expr, "⠐⠨⠠⠎⠩⠝⠀⠨⠅⠀⠼⠂⠣⠠⠿⠻⠹⠂⠌⠆⠘⠝⠐⠼⠀⠨⠅⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn menclose_top_bottom_15_36() -> Result<()> {
    // Nemeth 2022 Example 15-36; was menclose_top_bottom_88_1 (1972 code 88.1)
    let expr = "<math><menclose notation='top bottom'><mi>x</mi><mo>+</mo><mi>y</mi></menclose></math>";
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠱⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn binomial_15_43() -> Result<()> {
    // Nemeth 2022 Example 15-43; was binomial_90_1 (1972 code 90.1)
    let expr = "<math><mo>(</mo><mfrac linethickness='0'><mi>n</mi><mi>k</mi></mfrac><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠝⠩⠅⠾")?;
    return Ok(());
}

#[test]
fn binomial_15_43_mtable() -> Result<()> {
    // Nemeth 2022 Example 15-43; was binomial_90_1_mtable (1972 code 90.1)
    // intent name not finalized -- may change
    let expr = "<math><mrow intent='binomial($n,$k)'>
            <mo>(</mo>
                <mtable>
                <mtr><mtd><mi arg='n'>n</mi></mtd></mtr>
                <mtr><mtd><mi arg='k'>k</mi></mtd></mtr>
                </mtable>
            <mo>)</mo>
        </mrow></math>";
    test_braille("Nemeth", expr, "⠷⠝⠩⠅⠾")?;
    return Ok(());
}

#[test]
fn modifier_in_script_15_45() -> Result<()> {
    // Nemeth 2022 Example 15-45; was modifier_in_script_91_1 (1972 code 91.1)
    let expr = "<math><msub><mi>A</mi><mover><mi>x</mi><mo>~</mo></mover></msub></math>";
    test_braille("Nemeth", expr, "⠠⠁⠰⠐⠭⠣⠈⠱⠻")?;
    return Ok(());
}

#[test]
fn arrow_15_57() -> Result<()> {
    // Nemeth 2022 Example 15-57 (also Example 17-61); was arrow_96_1 (1972 code 96.1)
    let expr = "<math>
        <mover>
        <mrow><mi mathvariant='normal'>A</mi> <mi mathvariant='normal'>B</mi></mrow>
        <mo>→</mo>
        </mover>
    </math>";
    test_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠣⠫⠕⠻")?;
    return Ok(());
}

#[test]
fn arrow_15_66() -> Result<()> {
    // Nemeth 2022 Example 15-66 (also Example 21-10); was arrow_96_10 (1972 code 96.10)
    let expr = "<math>
        <mi>X</mi>
        <mover>
        <mo>→</mo>
        <mrow><mi>f</mi> <mo>∘</mo><mi>g</mi></mrow>
        </mover>
        <mi>Y</mi>
    </math>";
    test_braille("Nemeth", expr, "⠠⠭⠀⠐⠫⠒⠒⠕⠣⠋⠨⠡⠛⠻⠀⠠⠽")?;
    return Ok(());
}

#[test]
fn bar_15_67() -> Result<()> {
    // Nemeth 2022 Example 15-67; was bar_97_b_1 (1972 code 97.b.1)
    let expr = "<math><mo>.</mo><mover><mn>3</mn><mo>&#xAF;</mo></mover></math>";
    test_braille("Nemeth", expr, "⠼⠨⠒⠱")?;
    return Ok(());
}

#[test]
fn menclose_bar_15_67() -> Result<()> {
    // Nemeth 2022 Example 15-67; was menclose_bar_97_b_1 (1972 code 97.b.1)
    let expr = "<math><mo>.</mo><menclose notation='top'><mn>3</mn></menclose></math>";
    test_braille("Nemeth", expr, "⠼⠨⠒⠱")?;
    return Ok(());
}

#[test]
fn menclose_bar_15_69() -> Result<()> {
    // Nemeth 2022 Example 15-69; was menclose_bar_97_b_3 (1972 code 97.b.3)
    let expr = "<math><mn>3.57</mn><mover><mn>29</mn><mo stretchy='true'>&#xAF;</mo></mover></math>";
    test_braille("Nemeth", expr, "⠼⠒⠨⠢⠶⠐⠆⠔⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn caret_15_70() -> Result<()> {
    // Nemeth 2022 Example 15-70; was carrot_98_1 (1972 code 98.1)
    let expr = "<math><mover><mi>x</mi><mo>^</mo></mover></math>";
    test_braille("Nemeth", expr, "⠐⠭⠣⠸⠣⠻")?;
    return Ok(());
}

#[test]
fn dots_15_75() -> Result<()> {
    // Nemeth 2022 Example 15-75; was dots_99_a_1 (1972 code 99.a.1)
    let expr = "<math><mo>.</mo><mover><mn>3</mn><mo>&#x2D9;</mo></mover></math>";
    test_braille("Nemeth", expr, "⠼⠨⠐⠒⠣⠡⠻")?;
    return Ok(());
}

#[test]
fn dots_15_76() -> Result<()> {
    // Nemeth 2022 Example 15-76; was dots_99_a_2 (1972 code 99.a.2)
    let expr = "<math><mo>.</mo><mover><mn>1</mn><mo>&#x2D9;</mo></mover><mover><mn>3</mn><mo>&#x2D9;</mo></mover>
        <mover><mn>5</mn><mo>&#x2D9;</mo></mover></math>";
    test_braille("Nemeth", expr, "⠼⠨⠐⠂⠒⠢⠣⠡⠻")?;
    return Ok(());
}

#[test]
fn dots_15_77() -> Result<()> {
    // Nemeth 2022 Example 15-77; was dots_99_a_3 (1972 code 99.a.3)
    let expr = "<math><mn>.13</mn><mover><mn>5</mn><mo>&#x2D9;</mo></mover></math>";
    test_braille("Nemeth", expr, "⠼⠨⠂⠒⠐⠢⠣⠡⠻")?;
    return Ok(());
}

#[test]
fn ring_dot_15_82() -> Result<()> {
    // Nemeth 2022 Example 15-82; was ring_dot_100_1 (1972 code 100.1)
    let expr = "<math><mo>≗</mo></math>";
    test_braille("Nemeth", expr, "⠐⠨⠅⠣⠨⠡⠻")?;
    return Ok(());
}

#[test]
fn question_mark_over_equals_15_83() -> Result<()> {
    // Nemeth 2022 Example 15-83 (also Example 21-21); was question_mark_over_equals_101_1 (1972 code 101.1)
    let expr = "<math><mover><mo>=</mo><mo>?</mo></mover></math>";
    test_braille("Nemeth", expr, "⠐⠨⠅⠣⠸⠦⠻")?;
    return Ok(());
}

#[test]
fn question_mark_under_equals_15_84() -> Result<()> {
    // Nemeth 2022 Example 15-84; was question_mark_under_equals_101_2 (1972 code 101.2)
    let expr = "<math><munder><mo>=</mo><mo>?</mo></munder></math>";
    test_braille("Nemeth", expr, "⠐⠨⠅⠩⠸⠦⠻")?;
    return Ok(());
}

#[test]
fn sqrt_16_2() -> Result<()> {
    // Nemeth 2022 Example 16-2; was sqrt_103_a_2 (1972 code 103.a.2)
    let expr = "<math><msqrt><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow></msqrt></math>";
    test_braille("Nemeth", expr, "⠜⠭⠬⠽⠻")?;
    return Ok(());
}

#[test]
fn sqrt_16_4() -> Result<()> {
    // Nemeth 2022 Example 16-4 (also Example 14-95); was sqrt_103_a_4 (1972 code 103.a.4)
    let expr = "<math><msqrt>
            <msup><mi>x</mi><mn>2</mn></msup>
            <mo>+</mo>
            <msup><mi>y</mi><mn>2</mn></msup>
        </msqrt></math>";
    test_braille("Nemeth", expr, "⠜⠭⠘⠆⠐⠬⠽⠘⠆⠐⠻")?;
    return Ok(());
}

#[test]
fn sqrt_16_9() -> Result<()> {
    // Nemeth 2022 Example 16-9; was sqrt_103_b_2 (1972 code 103.b.2)
    let expr = "<math><mo>√</mo><mo>(</mo><mi>x</mi><mo>+</mo><mi>y</mi><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠜⠷⠭⠬⠽⠾")?;
    return Ok(());
}

#[test]
fn root_16_10() -> Result<()> {
    // Nemeth 2022 Example 16-10; was root_104_iii_1 (1972 code 104.iii.1)
    let expr = "<math><mroot><mn>2</mn><mn>3</mn></mroot></math>";
    test_braille("Nemeth", expr, "⠣⠒⠜⠆⠻")?;
    return Ok(());
}

#[test]
fn root_16_13() -> Result<()> {
    // Nemeth 2022 Example 16-13; was root_104_iii_4 (1972 code 104.iii.4)
    let expr = "<math><mroot>
            <mrow><mi>p</mi><mo>+</mo><mi>q</mi></mrow>
            <mrow><mi>m</mi><mo>+</mo><mi>n</mi></mrow>
        </mroot></math>";
    test_braille("Nemeth", expr, "⠣⠍⠬⠝⠜⠏⠬⠟⠻")?;
    return Ok(());
}

#[test]
fn nested_sqrt_16_14() -> Result<()> {
    // Nemeth 2022 Example 16-14; was nested_sqrt_105_1 (1972 code 105.1)
    let expr = "<math><msqrt><mi>x</mi><mo>+</mo>
            <msqrt><mi>x</mi><mo>+</mo><mi>y</mi></msqrt>
            <mo>+</mo><mi>z</mi></msqrt></math>";
    test_braille("Nemeth", expr, "⠜⠭⠬⠨⠜⠭⠬⠽⠨⠻⠬⠵⠻")?;
    return Ok(());
}

#[test]
fn nested_root_16_15() -> Result<()> {
    // Nemeth 2022 Example 16-15; was nested_root_105_2 (1972 code 105.2)
    let expr = "<math><mroot>
    <mrow>
        <msup> <mi>x</mi><mn>2</mn> </msup>
        <mo>+</mo>
        <mroot>
            <mrow>
                <msup> <mi>x</mi> <mn>2</mn> </msup>
                <mo>+</mo>
                <msup> <mi>y</mi> <mn>2</mn>  </msup>
            </mrow>
            <mn>3</mn>
        </mroot>
        <mo>+</mo>
        <msup> <mi>y</mi> <mn>2</mn> </msup>
    </mrow>
    <mn>3</mn>
</mroot></math>";
    test_braille("Nemeth", expr, "⠣⠒⠜⠭⠘⠆⠐⠬⠨⠣⠒⠜⠭⠘⠆⠐⠬⠽⠘⠆⠐⠨⠻⠬⠽⠘⠆⠐⠻")?;
    return Ok(());
}


#[test]
fn nested_sqrt_16_16() -> Result<()> {
    // Nemeth 2022 Example 16-16; was nested_sqrt_105_3 (1972 code 105.3)
    let expr = "<math>
        <msqrt> <mroot> <mi>x</mi><mn>3</mn> </mroot> </msqrt>
        <mo>=</mo>
        <mroot> <msqrt><mi>x</mi></msqrt> <mn>3</mn></mroot>
    </math>";
    test_braille("Nemeth", expr, "⠜⠨⠣⠒⠜⠭⠨⠻⠻⠀⠨⠅⠀⠣⠒⠜⠨⠜⠭⠨⠻⠻")?;
    return Ok(());
}

#[test]
fn nested_sqrt_16_17() -> Result<()> {
    // Nemeth 2022 Example 16-17; was nested_sqrt_105_4 (1972 code 105.4)
    let expr = "<math>
            <msqrt><mi>x</mi><mo>+</mo><msqrt><mi>y</mi><mo>+</mo><msqrt><mi>z</mi></msqrt></msqrt></msqrt>
        </math>";
    test_braille("Nemeth", expr, "⠜⠭⠬⠨⠜⠽⠬⠨⠨⠜⠵⠨⠨⠻⠨⠻⠻")?;
    return Ok(());
}

#[test]
fn menclose_17_20() -> Result<()> {
    // Nemeth 2022 Example 17-20; was menclose_111_a_4 (1972 code 111.a.4)
    let expr = "<math><menclose notation='phasorangle'><mrow><mn>30</mn><mo>&#xB0;</mo></mrow></menclose></math>";
    test_braille("Nemeth", expr, "⠫⠪⠸⠫⠼⠒⠴⠘⠨⠡⠐⠻")?;
    return Ok(());
}

#[test]
fn menclose_17_17() -> Result<()> {
    // Nemeth 2022 Example 17-17; was menclose_111_a_1 (1972 code 111.a.1)
    let expr = "<math><menclose notation='circle'><mi>A</mi></menclose></math>";
    test_braille("Nemeth", expr, "⠫⠉⠸⠫⠠⠁⠻")?;
    return Ok(());
}

#[test]
fn letter_touching_both_grouping_signs() -> Result<()> {
    // 6.4.8: a letter that touches both its left and right signs of grouping has no English-letter indicator (6-43 "[x]").
    let expr = "<math><mo>(</mo><mi>x</mi><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠭⠾")?;
    // 6.4.9: with only one sign of grouping, it is used as if the sign weren't there
    let expr = "<math><mo>(</mo><mi>x</mi></math>";
    test_braille("Nemeth", expr, "⠷⠰⠭")?;
    return Ok(());
}

#[test]
fn chemical_element_single_letter() -> Result<()> {
    // 6.4.12: the symbol of a chemical element has no English-letter indicator (6-53). A single letter is known to be one
    // only if the author says so; otherwise it is a variable and has the indicator.
    let expr = "<math><mi mathvariant='normal' intent=':chemical-element'>H</mi></math>";
    test_braille("Nemeth", expr, "⠠⠓")?;
    let expr = "<math><mi mathvariant='normal'>H</mi></math>";
    test_braille("Nemeth", expr, "⠰⠠⠓")?;
    return Ok(());
}

#[test]
fn exists_uniquely_one() -> Result<()> {
    // 23.17: the exclamation point in "∃!" is transcribed as a vertical bar (23-48). Any other one is still a factorial.
    let expr = "<math><mo>∃</mo><mo>!</mo><mi>n</mi></math>";
    test_braille("Nemeth", expr, "⠈⠿⠳⠝")?;
    let expr = "<math><mo>∃!</mo><mi>n</mi></math>";
    test_braille("Nemeth", expr, "⠈⠿⠳⠝")?;
    let expr = "<math><mo>∃</mo><mi>n</mi><mo>!</mo></math>";
    test_braille("Nemeth", expr, "⠈⠿⠝⠯")?;
    return Ok(());
}

#[test]
fn ratios_in_list_4_53() -> Result<()> {
    // A ":" between two numbers is a ratio, also when it is an item of a list (Nemeth 2022 Example 4-53).
    let expr = "<math><mn>15</mn><mo>:</mo><mn>9</mn><mo>,</mo><mn>10</mn><mo>:</mo><mn>6</mn></math>";
    test_braille("Nemeth", expr, "⠼⠂⠢⠀⠐⠂⠀⠼⠔⠠⠀⠼⠂⠴⠀⠐⠂⠀⠼⠖")?;
    return Ok(());
}

#[test]
fn complex_fraction_with_linear_fractions_13_25() -> Result<()> {
    // A fraction that contains a linear fraction is a complex fraction (Nemeth 2022 Example 13-25).
    let expr = "<math><mfrac><mrow><mn>2</mn><mo>/</mo><mn>3</mn></mrow><mrow><mn>3</mn><mo>/</mo><mn>2</mn></mrow></mfrac></math>";
    test_braille("Nemeth", expr, "⠠⠹⠆⠸⠌⠒⠠⠌⠒⠸⠌⠆⠠⠼")?;
    // 13.5: it isn't one if the only linear fraction is in a script.
    let expr = "<math><mfrac><msup><mi>x</mi><mrow><mn>1</mn><mo>/</mo><mn>2</mn></mrow></msup><mi>y</mi></mfrac></math>";
    test_braille("Nemeth", expr, "⠹⠭⠘⠂⠸⠌⠆⠐⠌⠽⠼")?;
    return Ok(());
}

#[test]
fn mixed_number_with_shape_17_50() -> Result<()> {
    // A shape that stands for an omitted number can be part of a mixed number (Nemeth 2022 Example 17-50).
    let expr = "<math><mn>6</mn><mfrac><mi>△</mi><mn>3</mn></mfrac></math>";
    test_braille("Nemeth", expr, "⠼⠖⠸⠹⠫⠞⠌⠒⠸⠼")?;
    let expr = "<math><mn>6</mn><mfrac><mn>2</mn><mi>△</mi></mfrac></math>";
    test_braille("Nemeth", expr, "⠼⠖⠸⠹⠆⠌⠫⠞⠸⠼")?;
    // A letter doesn't stand for a number, so this isn't a mixed number (13-22).
    let expr = "<math><mn>3</mn><mfrac><mn>1</mn><mi>y</mi></mfrac></math>";
    test_braille("Nemeth", expr, "⠼⠒⠹⠂⠌⠽⠼")?;
    return Ok(());
}

#[test]
fn period_after_last_number_23_10() -> Result<()> {
    // A period after a number that ends the math is punctuation (Nemeth 2022 Example 23-10).
    let expr = "<math><mi>b</mi><mo>=</mo><mn>0.</mn></math>";
    test_braille("Nemeth", expr, "⠃⠀⠨⠅⠀⠼⠴⠸⠲")?;
    // It is a decimal point if something follows the number, or if the number is all there is.
    let expr = "<math><mn>3.</mn><mo>+</mo><mn>.4</mn></math>";
    test_braille("Nemeth", expr, "⠼⠒⠨⠐⠬⠨⠲")?;
    let expr = "<math><mn>3.</mn></math>";
    test_braille("Nemeth", expr, "⠼⠒⠨")?;
    return Ok(());
}

#[test]
fn enclosed_letter_chars_17_17() -> Result<()> {
    // A circled letter character has the same braille as the letter in a circle (Nemeth 2022 Example 17-17).
    // The other enclosed capital letters also have just one capitalization indicator.
    let expr = "<math><mi>Ⓐ</mi></math>";
    test_braille("Nemeth", expr, "⠫⠉⠸⠫⠠⠁⠻")?;
    let expr = "<math><mi>ⓑ</mi></math>";
    test_braille("Nemeth", expr, "⠫⠉⠸⠫⠃⠻")?;
    let expr = "<math><mi>🅰</mi></math>";
    test_braille("Nemeth", expr, "⠫⠸⠲⠸⠫⠠⠁⠻")?;
    let expr = "<math><mi>🄐</mi></math>";       // same as "(A)" (no ⠰: 6.4.8)
    test_braille("Nemeth", expr, "⠷⠠⠁⠾")?;
    return Ok(());
}

#[test]
fn shape_17_36() -> Result<()> {
    // Nemeth 2022 Example 17-36 (also Example 3-23); was shape_115_a_1 (1972 code 115.a.1)
    let expr = "<math><mo>∠</mo><mn>1</mn></math>";
    test_braille("Nemeth", expr, "⠫⠪⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn shape_17_38() -> Result<()> {
    // Nemeth 2022 Example 17-38; was shape_115_a_3 (1972 code 115.a.3)
    let expr = "<math><mo>&#x25CB;</mo><mi>R</mi></math>";
    test_braille("Nemeth", expr, "⠫⠉⠀⠠⠗")?;
    return Ok(());
}

#[test]
fn shape_17_41() -> Result<()> {
    // Nemeth 2022 Example 17-41; was shape_115_a_6 (1972 code 115.a.6)
    let expr = "<math><mo>∟</mo><mi>A</mi></math>";
    test_braille("Nemeth", expr, "⠫⠪⠨⠗⠻⠀⠠⠁")?;
    return Ok(());
}

#[test]
fn shape_115_a_11() -> Result<()> {
    let expr = "<math><mi>m</mi><mo>&#x2220;</mo><mi>A</mi><mi>B</mi><mi>C</mi></math>";
    test_braille("Nemeth", expr, "⠍⠫⠪⠀⠠⠁⠠⠃⠠⠉")?;
    return Ok(());
}

#[test]
fn function_space_18_16() -> Result<()> {
    // Nemeth 2022 Example 18-16; was function_space_119_c_3 (1972 code 119.c.3)
    // this depends upon a canonicalization to get the degree sign into a superscript position
    let expr = "<math><mi>sin</mi><mn>30</mn><mo>&#xB0;</mo><mi>cos</mi><mn>45</mn><mo>&#xB0;</mo>
           <mo>+</mo><mi>cos</mi><mn>30</mn><mo>&#xB0;</mo><mi>sin</mi><mn>45</mn><mo>&#xB0;</mo></math>";
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠼⠒⠴⠘⠨⠡⠐⠉⠕⠎⠀⠼⠲⠢⠘⠨⠡⠐⠬⠉⠕⠎⠀⠼⠒⠴⠘⠨⠡⠐⠎⠊⠝⠀⠼⠲⠢⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn brace_above_19_17() -> Result<()> {
    // Nemeth 2022 Example 19-17; was brace_above_121_1 (1972 code 121.1)
    let expr = "<math><mover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>&#x23DE;</mo></mover></math>";
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠣⠨⠷⠻")?;
    return Ok(());
}

#[test]
fn brace_below_19_18() -> Result<()> {
    // Nemeth 2022 Example 19-18; was brace_below_121_2 (1972 code 121.2)
    let expr = "<math><munder><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>&#x23DF;</mo></munder></math>";
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠨⠾⠻")?;
    return Ok(());
}

#[test]
fn bracket_above_19_19() -> Result<()> {
    // Nemeth 2022 Example 19-19; was bracket_above_121_3 (1972 code 121.3)
    let expr = "<math><mover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>&#x23B4;</mo></mover></math>";
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠣⠈⠷⠻")?;
    return Ok(());
}

#[test]
fn bracket_below_19_20() -> Result<()> {
    // Nemeth 2022 Example 19-20; was racket_below_121_4 (1972 code 121.4)
    let expr = "<math><munder><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>&#x23B5;</mo></munder></math>";
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠈⠾⠻")?;
    return Ok(());
}

#[test]
fn identity_matrix_126_linearize() -> Result<()> {
    // see https://github.com/daisy/MathCAT/issues/43 for discussion on linear layout
    let expr = "<math> <mrow><mo>(</mo> <mtable>
        <mtr><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd></mtr>
        <mtr><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr>
        <mtr><mtd><mn>0</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr>
      </mtable><mo>)</mo></mrow></math>";
    // Note: braille pattern is just a guess as to how to linearize a matrix
    test_braille("Nemeth", expr, "⠠⠷⠼⠂⠀⠼⠴⠀⠼⠴⠀⣍⠴⠀⠼⠂⠀⠼⠴⠀⣍⠴⠀⠼⠴⠀⠼⠂⠠⠾")?;
    return Ok(());
}

#[test]
fn multipurpose_20_36() -> Result<()> {
    // Nemeth 2022 Example 20-36; was multipurpose_134_1 (1972 code 134.1)
    let expr = "<math><mo>+</mo><mn>2</mn><mo>-</mo><mo>+</mo><mn>3</mn></math>";
    test_braille("Nemeth", expr, "⠬⠆⠤⠐⠬⠒")?;
    return Ok(());
}

#[test]
fn plus_minus_20_40() -> Result<()> {
    // Nemeth 2022 Example 20-40; was plus_minus_134_4 (1972 code 134.4)
    let expr = "<math><mi>x</mi><mo>&#xB1;</mo><mi>y</mi></math>";
    test_braille("Nemeth", expr, "⠭⠬⠤⠽")?;
    return Ok(());
}

#[test]
fn multipurpose_lesson_5_2_3() -> Result<()> {
    let expr = "<math><mn>10</mn><mo>+</mo><mo>-</mo><mn>5</mn></math>";
    test_braille("Nemeth", expr, "⠼⠂⠴⠬⠐⠤⠢")?;
    return Ok(());
}

#[test]
fn multipurpose_lesson_5_2_4() -> Result<()> {
    let expr = "<math><mn>10</mn><mo>-</mo><mo>+</mo><mn>5</mn></math>";
    test_braille("Nemeth", expr, "⠼⠂⠴⠤⠐⠬⠢")?;
    return Ok(());
}

#[test]
fn multipurpose_lesson_5_2_5() -> Result<()> {
    let expr = "<math><mn>10</mn><mo>-</mo><mo>-</mo><mn>5</mn></math>";
    test_braille("Nemeth", expr, "⠼⠂⠴⠤⠐⠤⠢")?;
    return Ok(());
}

#[test]
fn tilde_20_51() -> Result<()> {
    // Nemeth 2022 Example 20-51; was tilde_137_2 (1972 code 137.2)
    let expr = "<math><mo>∼</mo><mi>p</mi><mo>∨</mo><mo>∼</mo><mi>q</mi><mo>∨</mo><mo>∼</mo><mi>r</mi></math>";
    test_braille("Nemeth", expr, "⠈⠱⠏⠈⠬⠈⠱⠟⠈⠬⠈⠱⠗")?;
    return Ok(());
}

#[test]
fn tilde_20_52() -> Result<()> {
    // Nemeth 2022 Example 20-52; was tilde_137_3 (1972 code 137.3)
    let expr = "<math><mo>~</mo><mo>~</mo><mi>T</mi><mo>&#x2228;</mo><mi>R</mi></math>";
    test_braille("Nemeth", expr, "⠈⠱⠐⠈⠱⠠⠞⠈⠬⠠⠗")?;
    return Ok(());
}

#[test]
fn tilde_20_52_mathjax() -> Result<()> {
    // Nemeth 2022 Example 20-52; was tilde_137_3_mathjax (1972 code 137.3)
    let expr = "<math><mo>∼∼</mo><mi>T</mi><mo>∨</mo><mi>R</mi></math>";
    test_braille("Nemeth", expr, "⠈⠱⠐⠈⠱⠠⠞⠈⠬⠠⠗")?;
    return Ok(());
}

#[test]
fn tilde_21_16() -> Result<()> {
    // Nemeth 2022 Example 21-16; was tilde_144_1 (1972 code 144.1)
    let expr = "<math><mi>x</mi><mo>∼</mo><mi>y</mi></math>";
    test_braille("Nemeth", expr, "⠭⠀⠈⠱⠀⠽")?;
    return Ok(());
}

#[test]
fn set_vertical_bar_21_19() -> Result<()> {
    // Nemeth 2022 Example 21-19 (also Example 23-55); was set_vertical_bar_145_1 (1972 code 145.1)
    let expr = "<math><mo>{</mo><mi>x</mi><mo>|</mo><mo>|</mo><mi>x</mi><mo>|</mo><mo>&lt;</mo><mn>10</mn>
        <mo>}</mo></math>";
    test_braille("Nemeth", expr, "⠨⠷⠭⠀⠳⠀⠳⠭⠳⠀⠐⠅⠀⠼⠂⠴⠨⠾")?;
    return Ok(());
}

#[test]
fn vertical_bar_145_4() -> Result<()> {
    // this test was added in an addendum (to the 1972 code, which spaced the bar);
    // the 2022 code doesn't space a bar that means "given" (Example 23-57 "P(purple | yellow)")
    let expr = "<math><mi>P</mi><mo>(</mo><mi>A</mi><mo>|</mo><mi>B</mi><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠠⠏⠷⠠⠁⠳⠠⠃⠾")?;
    return Ok(());
}

#[test]
fn given_bar_before_comparison() -> Result<()> {
    // The bar means "given", so it is unspaced (23-57 "P(purple | yellow)"), even though a comparison follows it,
    // which usually is a sign of "such that" (21-18 "Choose x | x = y²").
    let expr = "<math><mi>P</mi><mo>(</mo><mi>A</mi><mo>|</mo><mi>X</mi><mo>=</mo><mn>2</mn><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠠⠏⠷⠠⠁⠳⠠⠭⠀⠨⠅⠀⠼⠆⠾")?;
    // an expected value is written with brackets
    let expr = "<math><mi>E</mi><mo>[</mo><mi>X</mi><mo>|</mo><mi>Y</mi><mo>=</mo><mn>2</mn><mo>]</mo></math>";
    test_braille("Nemeth", expr, "⠠⠑⠈⠷⠠⠭⠳⠠⠽⠀⠨⠅⠀⠼⠆⠈⠾")?;
    return Ok(());
}

#[test]
fn given_bar_between_comparisons() -> Result<()> {
    // P, Y, and X can be chemical symbols, but this is a probability, so the bar means "given" and is unspaced (23-57).
    let expr = "<math><mi>P</mi><mo>(</mo><mi>Y</mi><mo>=</mo><mn>1</mn><mo>|</mo><mi>X</mi><mo>=</mo><mn>2</mn><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠠⠏⠷⠠⠽⠀⠨⠅⠀⠼⠂⠳⠠⠭⠀⠨⠅⠀⠼⠆⠾")?;
    return Ok(());
}

#[test]
fn such_that_set_in_function_argument() -> Result<()> {
    // The bar is in the braces of a set that is the argument of a function, so it means "such that" and is spaced (21.7).
    let expr = "<math><mi>P</mi><mo>(</mo><mo>{</mo><mi>x</mi><mo>|</mo><mi>x</mi><mo>=</mo><mn>2</mn><mo>}</mo><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠠⠏⠷⠨⠷⠭⠀⠳⠀⠭⠀⠨⠅⠀⠼⠆⠨⠾⠾")?;
    return Ok(());
}

#[test]
fn such_that_and_divides_bars() -> Result<()> {
    // LaTeX's \mid (U+2223) is used for both meanings: in a set, the first one means "such that", a sign of comparison
    // that is spaced (Nemeth 21.7); the second one means "divides", an operation sign that is unspaced (20-19).
    let expr = "<math><mo>{</mo><mi>n</mi><mo>∈</mo><mi>ℕ</mi><mo>∣</mo><mn>3</mn><mo>∣</mo><mi>n</mi>
        <mo>}</mo></math>";
    test_braille("Nemeth", expr, "⠨⠷⠝⠀⠈⠑⠀⠠⠸⠰⠠⠝⠀⠳⠀⠼⠒⠳⠝⠨⠾")?;
    return Ok(());
}

#[test]
fn ratio_21_34() -> Result<()> {
    // Nemeth 2022 Example 21-34; was ratio_151_10 (1972 code 151.10)
    let expr = "<math><mn>1</mn><mo>:</mo><mn>2</mn><mo>∷</mo><mn>3</mn><mo>:</mo><mn>6</mn></math>";
    test_braille("Nemeth", expr, "⠼⠂⠀⠐⠂⠀⠼⠆⠀⠰⠆⠀⠼⠒⠀⠐⠂⠀⠼⠖")?;
    return Ok(());
}

#[test]
fn ratio_21_35() -> Result<()> {
    // Nemeth 2022 Example 21-35; was ratio_151_11 (1972 code 151.11)
    let expr = "<math><mi>a</mi><mo>+</mo><mi>b</mi><mo>:</mo><mi>b</mi><mo>∷</mo><mi>c</mi><mo>+</mo><mi>d</mi>
        <mo>:</mo><mi>d</mi></math>";
    test_braille("Nemeth", expr, "⠁⠬⠃⠀⠐⠂⠀⠃⠀⠰⠆⠀⠉⠬⠙⠀⠐⠂⠀⠙")?;
    return Ok(());
}

#[test]
fn space_after_punct_bug_152() -> Result<()> {
    // this was a bug involving a bad cleanup rule for whitespace after punctuation
    let expr = "<math><mn>7</mn><mover><mo>=</mo><mo>?</mo></mover><mn>8</mn></math>";
    test_braille("Nemeth", expr, "⠼⠶⠀⠐⠨⠅⠣⠸⠦⠻⠀⠼⠦")?;
    return Ok(());
}

#[test]
fn arrow_21_8() -> Result<()> {
    // Nemeth 2022 Example 21-8; was arrow_lesson_9_5_1 (NFB lesson 9.5.1)
    // Nemeth rule 152
    let expr = "<math><mi>A</mi><mo>→</mo><mi>B</mi></math>";
    test_braille("Nemeth", expr, "⠠⠁⠀⠫⠕⠀⠠⠃")?;
    return Ok(());
}

#[test]
fn not_ratio_8_46() -> Result<()> {
    // Nemeth 2022 Example 8-46; was not_ratio_nfb_5_7_b_2 (NFB lessons 5.7.b.2)
    let expr = "<math><mo>{</mo><mi>x</mi><mo>:</mo><mi>x</mi><mo>></mo><mn>0</mn><mo>}</mo></math>";
    test_braille("Nemeth", expr, "⠨⠷⠰⠭⠸⠒⠀⠭⠀⠨⠂⠀⠼⠴⠨⠾")?;
    return Ok(());
}

#[test]
fn not_ratio_nfb_5_7_b_4() -> Result<()> {
    let expr = "<math><mi>p</mi><mo>:</mo><mi>r</mi><mo>=</mo><mi>q</mi><mo>:</mo><mi>s</mi></math>";
    test_braille("Nemeth", expr, "⠰⠏⠸⠒⠗⠀⠨⠅⠀⠟⠸⠒⠰⠎")?;
    return Ok(());
}

#[test]
fn trilinear_not_ratio() -> Result<()> {
    let expr = "<math><mi>a</mi><mo>:</mo><mi>b</mi><mo>:</mo><mi>c</mi></math>";
    // decided because spacing is symmetric, no space added after ':'
    test_braille("Nemeth", expr, "⠰⠁⠸⠒⠰⠃⠸⠒⠰⠉")?;
    return Ok(());
}

#[test]
fn extension_field_not_ratio() -> Result<()> {
    let expr = "<math><mo>[</mo><mi>K</mi><mo>:</mo><mi>F</mi><mo>]</mo></math>";
    // decided because spacing is symmetric, no space added after ':'
    test_braille("Nemeth", expr, "⠈⠷⠰⠠⠅⠸⠒⠰⠠⠋⠈⠾")?;
    return Ok(());
}

#[test]
fn proportional_21_36() -> Result<()> {
    // Nemeth 2022 Example 21-36; was proportional_151_12 (1972 code 151.12)
    let expr = "<math><mi>x</mi><mo>∝</mo><mi>y</mi></math>";
    test_braille("Nemeth", expr, "⠭⠀⠸⠿⠀⠽")?;
    return Ok(());
}

#[test]
fn comparison_ops_21_38() -> Result<()> {
    // Part of Nemeth 2022 Example 21-38; was comparison_ops_151_14 (1972 code 151.14)
    let expr = "<math><mo>{</mo><mi>x</mi><mo>|</mo><mn>0</mn><mo>≤</mo><mi>x</mi><mo>≤</mo><mn>1</mn>
        <mo>}</mo></math>";
    test_braille("Nemeth", expr, "⠨⠷⠭⠀⠳⠀⠼⠴⠀⠐⠅⠱⠀⠭⠀⠐⠅⠱⠀⠼⠂⠨⠾")?;
    return Ok(());
}

#[test]
fn no_space_comparison_21_40() -> Result<()> {
    // Nemeth 2022 Example 21-40; was no_space_comparison_151_16 (1972 code 151.16)
    let expr = "<math><mo>(</mo><mo>&lt;</mo><mo>,</mo><mo>=</mo><mo>,</mo><mo>&gt;</mo><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠐⠅⠠⠀⠨⠅⠠⠀⠨⠂⠾")?;
    return Ok(());
}

#[test]
fn in_scripts_comparison_21_41() -> Result<()> {
    // Nemeth 2022 Example 21-41; was in_scripts_comparison_151_17 (1972 code 151.17)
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
    test_braille("Nemeth", expr, "⠮⠰⠭⠀⠰⠨⠅⠀⠁⠘⠭⠀⠘⠨⠅⠀⠃⠐⠋⠷⠭⠾⠙⠭")?;
    return Ok(());
}

#[test]
fn degrees_23_13() -> Result<()> {
    // Nemeth 2022 Example 23-13; was degrees_165_1 (1972 code 165.1)
    let expr = "<math><mn>90</mn><mo>&#xB0;</mo><mo>+</mo><mn>90</mn><mo>&#xB0;</mo><mo>=</mo><mn>180</mn>
        <mo>&#xB0;</mo></math>";
    test_braille("Nemeth", expr, "⠼⠔⠴⠘⠨⠡⠐⠬⠔⠴⠘⠨⠡⠀⠨⠅⠀⠼⠂⠦⠴⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn prime_23_38() -> Result<()> {
    // Nemeth 2022 Example 23-38; was prime_172_5 (1972 code 172.5)
    let expr = "<math><msubsup><mi>x</mi><mi>i</mi><mo>'</mo></msubsup></math>";
    test_braille("Nemeth", expr, "⠭⠄⠰⠊")?;
    return Ok(());
}

#[test]
fn prime_23_39() -> Result<()> {
    // Nemeth 2022 Example 23-39 (also Example 14-39); was prime_172_6 (1972 code 172.6)
    let expr = "<math><msubsup><mi>x</mi><mn>1</mn><mo>'</mo></msubsup></math>";
    test_braille("Nemeth", expr, "⠭⠄⠂")?;
    return Ok(());
}

#[test]
fn prime_23_41() -> Result<()> {
    // Nemeth 2022 Example 23-41 (also Example 15-14); was prime_172_8 (1972 code 172.8)
    let expr = "<math><msup><mover><mi>x</mi><mo>&#xAF;</mo></mover><mo>'</mo></msup></math>";
    test_braille("Nemeth", expr, "⠭⠱⠄")?;
    return Ok(());
}

#[test]
fn prime_23_42() -> Result<()> {
    // Nemeth 2022 Example 23-42; was prime_172_9 (1972 code 172.9)
    let expr = "<math><msup><mn>5</mn><mo>'</mo></msup><msup><mn>8</mn><mrow><mo>'</mo><mo>'</mo></mrow></msup></math>";
    test_braille("Nemeth", expr, "⠼⠢⠄⠦⠄⠄")?;
    return Ok(());
}

#[test]
fn multipurpose_24_1() -> Result<()> {
    // Nemeth 2022 Example 24-1; was multipurpose_177_2_1 (1972 code 177.2.1)
    let expr = "<math> <mi>x5</mi> </math>";
    test_braille("Nemeth", expr, "⠭⠐⠢")?;
    return Ok(());
}

#[test]
fn multipurpose_24_2() -> Result<()> {
    // Nemeth 2022 Example 24-2; was multipurpose_177_2_2 (1972 code 177.2.2)
    let expr = "<math> <mi>x</mi> <mn>.6</mn> </math>";
    test_braille("Nemeth", expr, "⠭⠐⠨⠖")?;
    return Ok(());
}

#[test]
fn multipurpose_24_5() -> Result<()> {
    // Nemeth 2022 Example 24-5; was multipurpose_177_3_1 (1972 code 177.3.1)
    let expr = "<math>
            <msub><mi>c</mi><mn>0</mn></msub>
            <msup><mn>10</mn><mn>2</mn></msup>
            <mo>+</mo>
            <msub><mi>c</mi><mn>1</mn></msub>
            <mn>10</mn><mo>+</mo>
            <msub><mi>c</mi><mn>2</mn></msub>
        </math>";
    test_braille("Nemeth", expr, "⠉⠴⠐⠂⠴⠘⠆⠐⠬⠉⠂⠐⠂⠴⠬⠉⠆")?;
    return Ok(());
}

#[test]
fn multipurpose_24_12() -> Result<()> {
    // Nemeth 2022 Example 24-12; was multipurpose_177_5_1 (1972 code 177.5.1)
    let expr = "<math><mn>0.</mn><msub><mi>a</mi><mn>1</mn></msub><msub><mi>a</mi><mn>2</mn></msub><mo>…</mo></math>";
    test_braille("Nemeth", expr, "⠼⠴⠨⠐⠁⠂⠁⠆⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn multipurpose_24_15() -> Result<()> {
    // Nemeth 2022 Example 24-15; was multipurpose_177_5_4 (1972 code 177.5.4)
    let expr = "<math><mn>3.</mn><mo>+</mo><mn>.4</mn><mo>=</mo><mn>3.4</mn></math>";
    test_braille("Nemeth", expr, "⠼⠒⠨⠐⠬⠨⠲⠀⠨⠅⠀⠼⠒⠨⠲")?;
    return Ok(());
}

#[test]
fn multipurpose_24_16() -> Result<()> {
    // Nemeth 2022 Example 24-16; was multipurpose_177_5_5 (1972 code 177.5.5)
    let expr = "<math><mo>(</mo><mn>3.</mn><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠒⠨⠐⠾")?;
    return Ok(());
}

#[test]
fn multipurpose_24_17() -> Result<()> {
    // Nemeth 2022 Example 24-17; was multipurpose_177_5_6 (1972 code 177.5.6)
    let expr = "<math><mfrac><mn>1.</mn><mn>2.</mn></mfrac></math>";
    test_braille("Nemeth", expr, "⠹⠂⠨⠐⠌⠆⠨⠐⠼")?;
    return Ok(());
}

#[test]
fn multipurpose_24_19() -> Result<()> {
    // Nemeth 2022 Example 24-19 (also Example 19-27); was multipurpose_177_7_1 (1972 code 177.7.1)
    let expr = "<math><mrow><mo>|</mo><mi>x</mi><mo>|</mo></mrow><mrow><mo>|</mo><mi>y</mi><mo>|</mo></mrow></math>";
    test_braille("Nemeth", expr, "⠳⠭⠳⠐⠳⠽⠳")?;
    return Ok(());
}

#[test]
fn multipurpose_24_20() -> Result<()> {
    // Nemeth 2022 Example 24-20; was multipurpose_177_7_2 (1972 code 177.7.2)
    let expr = "<math><mrow><mo>‖</mo><mi>x</mi><mo>‖</mo></mrow><mrow><mo>‖</mo><mi>y</mi><mo>‖</mo></mrow></math>";
    test_braille("Nemeth", expr, "⠳⠳⠭⠳⠳⠐⠳⠳⠽⠳⠳")?;
    return Ok(());
}

#[test]
fn double_bars_around_absolute_value() -> Result<()> {
    // 24.1.i: a multipurpose indicator goes between two bars that are grouping symbols of different sizes (24-21).
    // The first bar doesn't touch the double bar here ("‖2|x|‖"), so only the last two have the indicator.
    let expr = "<math><mo>‖</mo><mn>2</mn><mo>|</mo><mi>x</mi><mo>|</mo><mo>‖</mo></math>";
    test_braille("Nemeth", expr, "⠳⠳⠆⠳⠭⠳⠐⠳⠳")?;
    return Ok(());
}

#[test]
fn bold_double_bars_around_absolute_value() -> Result<()> {
    // The multipurpose indicator (24.1.i) goes before the boldface indicator, and both bars of "‖" are boldface (19-25).
    let expr = "<math><mo mathvariant='bold'>‖</mo><mo>|</mo><mi>x</mi><mo>|</mo><mo mathvariant='bold'>‖</mo></math>";
    test_braille("Nemeth", expr, "⠸⠳⠸⠳⠐⠳⠭⠳⠐⠸⠳⠸⠳")?;
    return Ok(());
}

#[test]
fn absolute_values_with_script() -> Result<()> {
    // The left bar of the second absolute value is inside the base of a script, but it is still next to a right bar (24.1.i).
    let expr = "<math><mo>|</mo><mi>x</mi><mo>|</mo>
        <msup><mrow><mo>|</mo><mi>y</mi><mo>|</mo></mrow><mn>2</mn></msup></math>";
    test_braille("Nemeth", expr, "⠳⠭⠳⠐⠳⠽⠳⠘⠆")?;
    return Ok(());
}

#[test]
fn absolute_values_not_adjacent() -> Result<()> {
    // The opening fraction indicator is between the bars, so there is no multipurpose indicator.
    let expr = "<math><mo>|</mo><mi>x</mi><mo>|</mo>
        <mfrac><mrow><mo>|</mo><mi>y</mi><mo>|</mo></mrow><mn>2</mn></mfrac></math>";
    test_braille("Nemeth", expr, "⠳⠭⠳⠹⠳⠽⠳⠌⠆⠼")?;
    return Ok(());
}

#[test]
fn such_that_before_absolute_value() -> Result<()> {
    // The first bar means "such that". It is a sign of comparison, not a grouping symbol, so it only has spaces (21-19).
    let expr = "<math><mo>{</mo><mi>x</mi><mo>|</mo><mo>‖</mo><mi>x</mi><mo>‖</mo><mo>&gt;</mo><mn>0</mn><mo>}</mo></math>";
    test_braille("Nemeth", expr, "⠨⠷⠭⠀⠳⠀⠳⠳⠭⠳⠳⠀⠨⠂⠀⠼⠴⠨⠾")?;
    return Ok(());
}

#[test]
fn absolute_value_of_comparison() -> Result<()> {
    // A bar before a comparison means "such that" (23-45), but not when a closing bar follows the comparison.
    let expr = "<math><mi>a</mi><mo>|</mo><mi>x</mi><mo>=</mo><mi>y</mi><mo>|</mo></math>";
    test_braille("Nemeth", expr, "⠁⠳⠭⠀⠨⠅⠀⠽⠳")?;
    return Ok(());
}

#[test]
fn long_division_default_menclose() -> Result<()> {
    // 25.5.1: a division with only a divisor and a dividend has the division sign between them, and the dividend has
    // no numeric indicator (25-32). An menclose without a notation is a long division.
    let expr = "<math><mn>6</mn><menclose><mn>48</mn></menclose></math>";
    test_braille("Nemeth", expr, "⠼⠖⠕⠲⠦")?;
    return Ok(());
}

#[test]
fn multipurpose_24_25() -> Result<()> {
    // Nemeth 2022 Example 24-25; was multipurpose_177_7_9 (1972 code 177.7.9)
    let expr = "<math><mo>∼</mo><mo>∼</mo><mi>T</mi></math>";
    test_braille("Nemeth", expr, "⠈⠱⠐⠈⠱⠠⠞")?;
    return Ok(());
}

#[test]
fn no_multipurpose_lesson_5_2_6() -> Result<()> {
    let expr = "<math><mo>-</mo><mn>10</mn><mo>+</mo><mo>+</mo><mn>5</mn></math>";
    test_braille("Nemeth", expr, "⠤⠼⠂⠴⠬⠬⠢")?;
    return Ok(());
}

#[test]
fn multipurpose_lesson_5_9_1_1() -> Result<()> {
    let expr = "<math><mi>n</mi><mo>&gt;</mo><mo>&lt;</mo><mn>1</mn></math>";
    test_braille("Nemeth", expr, "⠝⠀⠨⠂⠐⠐⠅⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn multipurpose_lesson_5_9_2_1() -> Result<()> {
    let expr = "<math><mi>n</mi><mo>&lt;</mo><mo>&gt;</mo><mn>1</mn></math>";
    test_braille("Nemeth", expr, "⠝⠀⠐⠅⠐⠨⠂⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn multipurpose_lesson_5_9_2_2() -> Result<()> {
    let expr = "<math><mi>n</mi><mo>&lt;</mo><mo>=</mo><mo>&gt;</mo><mn>1</mn></math>";
    test_braille("Nemeth", expr, "⠝⠀⠐⠅⠐⠨⠅⠐⠨⠂⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn lesson_11_24_1() -> Result<()> {
    let expr = "<math><menclose notation='roundedbox'><msup><mi>x</mi><mn>2</mn></msup></menclose></math>";
    test_braille("Nemeth", expr, "⠫⠅⠭⠘⠆⠐⠻")?;
    return Ok(());
}

#[test]
fn ms_38_4_8() -> Result<()> {
    let expr = "<math><mo>(</mo><ms lquote='“' rquote='”'>three</ms><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠸⠦⠞⠓⠗⠑⠑⠴⠾")?;
    return Ok(());
}

#[test]
fn ms() -> Result<()> {
    let expr = "<math><ms>a string</ms><mo>,</mo><ms lquote='‘' rquote='’'>another string</ms></math>";
    // Not 100% sure this is the right output -- I am a little skeptical of "⠄⠄" being the braille for '"'
    // Note: no punct indicator after word (see 38_4_8)
    test_braille("Nemeth", expr, "⠄⠄⠁⠀⠎⠞⠗⠊⠝⠛⠄⠄⠠⠀⠸⠠⠦⠁⠝⠕⠞⠓⠑⠗⠀⠎⠞⠗⠊⠝⠛⠠⠴")?;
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
    test_braille("Nemeth", expr, "⠷⠭⠬⠁⠾⠘⠝⠀⠨⠅⠀⠐⠨⠠⠎⠩⠅⠀⠨⠅⠀⠼⠴⠣⠝⠻⠷⠝⠩⠅⠾⠭⠘⠅⠐⠁⠘⠝⠤⠅")?;
    return Ok(());
}

// Extra tests targeted at special cases in MathCAT
#[test]
fn number_space_before() -> Result<()> {
    let expr = "<math><mtext>&#xA0;</mtext><mn>2</mn></math>";
    test_braille("Nemeth", expr, "⠼⠆")?;
    return Ok(());
}

#[test]
fn number_space_after() -> Result<()> {
    let expr = "<math><mn>2</mn><mtext>&#xA0;</mtext></math>";
    test_braille("Nemeth", expr, "⠼⠆")?;
    return Ok(());
}

#[test]
fn number_space_before_and_after() -> Result<()> {
    let expr = "<math><mtext>&#xA0;</mtext><mn>2</mn><mtext>&#xA0;</mtext></math>";
    test_braille("Nemeth", expr, "⠼⠆")?;
    return Ok(());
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
    // Note: the braille answer was verified to be correct (see https://github.com/daisy/MathCAT/issues/55)
    test_braille("Nemeth", expr, "⠠⠗⠰⠊⠐⠘⠚⠐⠰⠅⠐⠰⠇")?;
    return Ok(());
}

// The following are from the new BANA Nemeth Code (2020): https://www.brailleauthority.org/nemeth/2020-nemeth-code.html

#[test]
fn perpendicular_17_57() -> Result<()> {
    let expr = "<math><mi>A</mi><mi>B</mi><mo>&#x22A5;</mo><mi>C</mi><mi>D</mi></math>";
    test_braille("Nemeth", expr, "⠠⠁⠠⠃⠀⠫⠏⠀⠠⠉⠠⠙")?;
    return Ok(());
}




// The following are chemistry tests from Braille Code of Chemical Notation 1997 (http://www.brl.org/chemistry/ which seems bug, update in late 2023?)
#[test]
fn chem_HOH_1_1_1_mchem() -> Result<()> {
    let expr = "<math>
      <mi mathvariant='normal'>H</mi>
      <mo>-</mo>
      <mi mathvariant='normal'>O</mi>
      <mo>-</mo>
      <mi mathvariant='normal'>H</mi>
   </math>";
    test_braille("Nemeth", expr, "⠠⠓⠸⠒⠻⠠⠕⠸⠒⠻⠠⠓")?;
    return Ok(());
}

// The following are chemistry tests from Braille Code of Chemical Notation 1997 (http://www.brl.org/chemistry/ which seems bug, update in late 2023?)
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
    // The example uses a short right arrow but chemistry normally uses a long one -- this test has a long right arrow so that char differs from the reference
    test_braille("Nemeth", expr, "⠠⠉⠁⠠⠉⠆⠬⠆⠠⠓⠠⠕⠠⠓⠀⠫⠒⠒⠒⠕⠀⠠⠓⠸⠒⠻⠠⠉⠸⠿⠻⠠⠉⠸⠒⠻⠠⠓⠬⠠⠉⠁⠷⠠⠕⠠⠓⠾⠰⠆")?;
    return Ok(());
}

#[test]
fn punct_after_variables_8_3_2() -> Result<()> {
    // Purpose: two variables are not a word (8.3.2), so the punctuation indicator is used before the period.
    let expr = "<math><mi>b</mi><mi>c</mi><mo>.</mo></math>";
    test_braille("Nemeth", expr, "⠃⠉⠸⠲")?;
    return Ok(());
}

#[test]
fn punct_after_function_name_8_2_14() -> Result<()> {
    // Purpose: the punctuation indicator is used after an abbreviated function name (8.2.14) -- it is not a word.
    let expr = "<math><mi>sin</mi><mo>.</mo></math>";
    test_braille("Nemeth", expr, "⠎⠊⠝⠸⠲")?;
    return Ok(());
}

#[test]
fn punct_after_word_8_3_2() -> Result<()> {
    // Purpose: the punctuation indicator is not used after a word (8.3.2), including a word in the middle of an mtext.
    let expr = "<math><mtext>and so</mtext><mo>.</mo></math>";
    test_braille("Nemeth", expr, "⠁⠝⠙⠀⠎⠕⠲")?;
    return Ok(());
}

#[test]
fn punct_after_multiletter_mi_8_3_2() -> Result<()> {
    // Purpose: a multi-letter mi that is not a function name (here, a unit abbreviation) is treated as a word (8.3.2).
    let expr = "<math><mi>ft</mi><mo>.</mo></math>";
    test_braille("Nemeth", expr, "⠋⠞⠲")?;
    return Ok(());
}

#[test]
fn row_matrix_minus_3_3_3() -> Result<()> {
    // Purpose: the numeric indicator is used after a minus that follows the left grouping symbol of a matrix (3.3.3).
    let expr = "<math><mrow><mo>[</mo><mtable><mtr><mtd><mo>-</mo><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr></mtable>
        <mo>]</mo></mrow></math>";
    test_braille("Nemeth", expr, "⠈⠷⠤⠼⠆⠀⠼⠒⠈⠾")?;
    return Ok(());
}

#[test]
fn row_matrix_power_3_3_3() -> Result<()> {
    // Purpose: a number that is the base of a power at the start of a row matrix still follows the grouping symbol,
    // so it gets the numeric indicator (3.3.3).
    let expr = "<math><mrow><mo>[</mo><mtable><mtr><mtd><msup><mn>2</mn><mn>3</mn></msup></mtd>
        <mtd><mn>4</mn></mtd></mtr></mtable><mo>]</mo></mrow></math>";
    test_braille("Nemeth", expr, "⠈⠷⠼⠆⠘⠒⠀⠼⠲⠈⠾")?;
    return Ok(());
}

#[test]
fn row_matrix_number_not_first_3_3_3() -> Result<()> {
    // Purpose: only a number at the start of the first entry gets the numeric indicator; the 3 in "x+3" does not.
    let expr = "<math><mrow><mo>[</mo><mtable><mtr><mtd><mi>x</mi><mo>+</mo><mn>3</mn></mtd>
        <mtd><mn>4</mn></mtd></mtr></mtable><mo>]</mo></mrow></math>";
    test_braille("Nemeth", expr, "⠈⠷⠭⠬⠒⠀⠼⠲⠈⠾")?;
    return Ok(());
}

#[test]
fn cancellation_12_3() -> Result<()> {
    // Example 12-3, linear form: what is canceled is between ⠪ and ⠻.
    let expr = "<math><mfrac><menclose notation='updiagonalstrike'><mrow><mo>(</mo><mrow><mi>x</mi><mo>+</mo>
        <mi>y</mi></mrow><mo>)</mo></mrow></menclose><mrow><menclose notation='updiagonalstrike'><mrow><mo>(</mo>
        <mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>)</mo></mrow></menclose><mrow><mo>(</mo><mrow><mi>y</mi>
        <mo>+</mo><mi>z</mi></mrow><mo>)</mo></mrow></mrow></mfrac><mo>=</mo>
        <mfrac><mn>1</mn><mrow><mi>y</mi><mo>+</mo><mi>z</mi></mrow></mfrac></math>";
    test_braille("Nemeth", expr, "⠹⠪⠷⠭⠬⠽⠾⠻⠌⠪⠷⠭⠬⠽⠾⠻⠷⠽⠬⠵⠾⠼⠀⠨⠅⠀⠹⠂⠌⠽⠬⠵⠼")?;
    return Ok(());
}

#[test]
fn cancellation_12_5() -> Result<()> {
    // Example 12-5, linear form: letters that are canceled one at a time each have their own indicators.
    let expr = "<math><mfrac><mrow><menclose notation='updiagonalstrike'><mi>x</mi></menclose>
        <menclose notation='updiagonalstrike'><mi>y</mi></menclose></mrow>
        <mrow><menclose notation='updiagonalstrike'><mi>x</mi></menclose>
        <menclose notation='updiagonalstrike'><mi>y</mi></menclose><mi>z</mi></mrow></mfrac></math>";
    test_braille("Nemeth", expr, "⠹⠪⠭⠻⠪⠽⠻⠌⠪⠭⠻⠪⠽⠻⠵⠼")?;
    return Ok(());
}

#[test]
fn cancellation_14_100() -> Result<()> {
    // Example 14-100: the cancellation indicators are both on the baseline, so ⠐ comes before each of them.
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup>
        <menclose notation='updiagonalstrike'><msup><mi>y</mi><mn>2</mn></msup></menclose></math>";
    test_braille("Nemeth", expr, "⠭⠘⠆⠐⠪⠽⠘⠆⠐⠻")?;
    return Ok(());
}

/// A unit has a blank after it before a sign of operation (Rule 10.6.1).
#[test]
fn unit_before_minus_10_46() -> Result<()> {
    // Example 10-46: the blank between "yds" and the minus is only braille spacing.
    let expr = "<math><mn>6</mn><mo>&#xA0;</mo><mi>yds</mi><mo>-</mo><mn>2</mn><mo>&#xA0;</mo><mi>ft</mi></math>";
    test_braille("Nemeth", expr, "⠼⠖⠀⠽⠙⠎⠀⠤⠼⠆⠀⠋⠞")?;
    return Ok(());
}

/// A unit with an exponent has a blank after it before a sign of operation (Rule 10.6.1).
#[test]
fn unit_with_exponent_before_plus_10_48() -> Result<()> {
    // Example 10-48: the exponent does not return to the baseline before the blank, and the blank before ⠬ is only braille spacing.
    let expr = "<math><mn>5</mn><mo>&#xA0;</mo><msup><mi>ft</mi><mn>2</mn></msup><mo>+</mo><mn>4</mn><mo>&#xA0;</mo>
        <msup><mi>ft</mi><mn>2</mn></msup><mo>+</mo><mn>2</mn><mo>&#xA0;</mo><msup><mi>ft</mi><mn>2</mn></msup></math>";
    test_braille("Nemeth", expr, "⠼⠢⠀⠋⠞⠘⠆⠀⠬⠲⠀⠋⠞⠘⠆⠀⠬⠆⠀⠋⠞⠘⠆")?;
    return Ok(());
}

/// Canceled units with exponents, and a multiplication dot with a blank before it (Rules 10.6.2 and 12).
#[test]
fn canceled_units_10_51() -> Result<()> {
    // Example 10-51, linear form: the blank before a canceled unit is before the ⠪, and the exponent of "in." is ⠘⠒, not ⠘⠼⠒.
    let expr = "<math><mn>7888</mn><mo>&#xA0;</mo>
        <menclose notation='updiagonalstrike'><msup><mrow><mi>in</mi><mo>.</mo></mrow><mn>3</mn></msup></menclose>
        <mo>&#x22C5;</mo><mfrac><mrow><mn>1</mn><mo>&#xA0;</mo><msup><mi>ft</mi><mn>3</mn></msup></mrow>
        <mrow><mn>1728</mn><mo>&#xA0;</mo>
        <menclose notation='updiagonalstrike'><msup><mrow><mi>in</mi><mo>.</mo></mrow><mn>3</mn></msup></menclose>
        </mrow></mfrac></math>";
    test_braille("Nemeth", expr, "⠼⠶⠦⠦⠦⠀⠪⠊⠝⠲⠘⠒⠐⠻⠀⠡⠹⠂⠀⠋⠞⠘⠒⠐⠌⠂⠶⠆⠦⠀⠪⠊⠝⠲⠘⠒⠐⠻⠼")?;
    return Ok(());
}

// ---- Examples from the Nemeth 2022 code (https://www.brailleauthority.org/sites/default/files/2024-02/Nemeth_2022.pdf) ----

#[test]
fn triple_prime_23_36() -> Result<()> {
    // ‴ is three primes (it was in the table with ASCII periods).
    // Nemeth 2022 Example 23-36: Triple Prime
    let expr = r#"<math><msup><mi>x</mi><mo>‴</mo></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn per_mille_23_33() -> Result<()> {
    // ‰ is ⠈⠴⠴ (it was in the table as ASCII braille).
    // Nemeth 2022 Example 23-33: Per Mille Symbol
    let expr = r#"<math><mn>10</mn><mo>‰</mo></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠈⠴⠴")?;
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
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠂⠴⠠⠴⠴⠴⠀⠨⠍⠀⠨⠅⠀⠼⠂⠀⠈⠠⠁")?;
    return Ok(());
}

#[test]
fn two_and_three_dots_over_15_79() -> Result<()> {
    // ¨ and ⃛ (two and three dots over a letter) are modifiers ⠡⠡ and ⠡⠡⠡.
    // Nemeth 2022 Example 15-79: x with Two Superscribed Dots
    let expr = r#"<math><mover><mi>x</mi><mo>¨</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠣⠡⠡⠻")?;
    // Nemeth 2022 Example 15-80: x with Three Superscribed Dots
    let expr = r#"<math><mover><mi>x</mi><mo>⃛</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠣⠡⠡⠡⠻")?;
    return Ok(());
}

#[test]
fn arc_over_15_54() -> Result<()> {
    // ⌢ over letters is the arc ⠫⠁.
    // Nemeth 2022 Example 15-54: AB with Superscribed Arc Concave Downward
    let expr = r#"<math><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo>⌢</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠣⠫⠁⠻")?;
    return Ok(());
}

#[test]
fn circle_with_bar_17_33() -> Result<()> {
    // ⌽ is a circle with a vertical bar over it.
    // Nemeth 2022 Example 17-33: Circle with Superposed Vertical Bar
    let expr = r#"<math><mo>⌽</mo></math>"#;
    test_braille("Nemeth", expr, "⠳⠈⠫⠉⠻")?;
    return Ok(());
}

#[test]
fn star_operation_20_30() -> Result<()> {
    // ✩ is the star shape ⠫⠎.
    // Nemeth 2022 Example 20-30: Star as Operation Sign
    let expr = r#"<math><mi>A</mi><mo>✩</mo><mi>B</mi></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠫⠎⠠⠃")?;
    return Ok(());
}

#[test]
fn two_way_harpoons_22_44() -> Result<()> {
    // ⥎ ⥐ ⥊ ⥋: two-way arrows with barbs.
    // Nemeth 2022 Example 22-44: Two-Way Arrow with Upper Barbs Only
    let expr = r#"<math><mo>⥎</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠈⠪⠒⠒⠈⠕")?;
    // Nemeth 2022 Example 22-45: Two-Way Arrow with Lower Barbs Only
    let expr = r#"<math><mo>⥐</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠠⠪⠒⠒⠠⠕")?;
    // Nemeth 2022 Example 22-46: Arrow with Left Upper and Right Lower Barbs
    let expr = r#"<math><mo>⥊</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠈⠪⠒⠒⠠⠕")?;
    // Nemeth 2022 Example 22-47: Arrow with Left Lower and Right Upper Barbs
    let expr = r#"<math><mo>⥋</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠠⠪⠒⠒⠈⠕")?;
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
    test_braille("Nemeth", expr, "⠈⠠⠗⠷⠠⠏⠂⠠⠏⠆⠠⠀⠠⠏⠒⠠⠏⠲⠾")?;
    return Ok(());
}

#[test]
fn crossed_lambda_23_5() -> Result<()> {
    // ƛ is ⠈⠨⠇.
    // Nemeth 2022 Example 23-5: Crossed Lambda
    let expr = r#"<math><mi>ƛ</mi><mo>=</mo><mfrac><mi>λ</mi><mrow><mn>2</mn><mi>π</mi></mrow></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠈⠨⠇⠀⠨⠅⠀⠹⠨⠇⠌⠆⠨⠏⠼")?;
    return Ok(());
}

#[test]
fn caret_23_3() -> Result<()> {
    // ‸ is ⠸⠣.
    // Nemeth 2022 Example 23-3: Caret
    let expr = r#"<math><mn>.35</mn><mo>‸</mo><mn>73</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠒⠢⠸⠣⠶⠒")?;
    return Ok(());
}

#[test]
fn shapes_of_all_sizes() -> Result<()> {
    // Nemeth has one sign for each kind of shape, so chars that differ only in size, or in being vertical, have the same braille.
    // They are also spaced the same between two operands (17.10.2).
    test_shapes("○◯⚪⚬⭘⭕", "⠫⠉")?;
    test_shapes("●⬤⚫", "⠫⠸⠉")?;
    test_shapes("△▵", "⠫⠞")?;
    test_shapes("▲▴", "⠫⠸⠞")?;
    test_shapes("▽▿", "⠨⠫")?;
    test_shapes("▼▾", "⠸⠨⠫")?;
    test_shapes("□▫◻◽⬜⬞", "⠫⠲")?;
    test_shapes("■▪◼◾⬛⬝", "⠫⠸⠲")?;
    test_shapes("▭▯", "⠫⠗")?;
    test_shapes("▬▮", "⠫⠸⠗")?;
    test_shapes("◇◊⬦⬨⬫", "⠫⠙")?;
    test_shapes("◆⬥⬩⧫⬧⬪", "⠫⠸⠙")?;
    test_shapes("⏢", "⠫⠵")?;
    test_shapes("⬟", "⠫⠸⠢")?;
    test_shapes("⬠", "⠫⠢")?;
    test_shapes("⬡", "⠫⠖")?;
    test_shapes("⬢⬣", "⠫⠸⠖")?;
    test_shapes("⯃⯄", "⠫⠸⠦")?;
    test_shapes("⬭⬯", "⠫⠑")?;
    test_shapes("⬬⬮", "⠫⠸⠑")?;
    return Ok(());

    fn test_shapes(shapes: &str, braille: &str) -> Result<()> {
        for shape in shapes.chars() {
            let expr = format!("<math><mi>x</mi><mo>{shape}</mo><mi>y</mi></math>");
            test_braille("Nemeth", &expr, &format!("⠭⠀{braille}⠀⠽"))?;
        }
        return Ok(());
    }
}

#[test]
fn stars_20_30() -> Result<()> {
    // Nemeth 2022 Example 20-30 (✩) uses a star as an operation sign, so it isn't spaced. The other stars are the same.
    for star in "☆✩⭐⭒".chars() {
        test_braille("Nemeth", &format!("<math><mi>x</mi><mo>{star}</mo><mi>y</mi></math>"), "⠭⠫⠎⠽")?;
    }
    for star in "★⭑".chars() {
        test_braille("Nemeth", &format!("<math><mi>x</mi><mo>{star}</mo><mi>y</mi></math>"), "⠭⠫⠸⠎⠽")?;
    }
    return Ok(());
}

#[test]
fn circular_arrows_22_17() -> Result<()> {
    // Unicode has several counterclockwise and clockwise arrows; those in each direction have the same braille.
    // Nemeth 2022 Example 22-17: Counterclockwise Arrow
    test_braille("Nemeth", "<math><mo>↺</mo></math>", "⠫⠢⠔⠕")?;
    test_braille("Nemeth", "<math><mo>↶</mo></math>", "⠫⠢⠔⠕")?;
    test_braille("Nemeth", "<math><mo>⟲</mo></math>", "⠫⠢⠔⠕")?;
    // Nemeth 2022 Example 22-18: Clockwise Arrow
    test_braille("Nemeth", "<math><mo>↻</mo></math>", "⠫⠪⠢⠔")?;
    test_braille("Nemeth", "<math><mo>↷</mo></math>", "⠫⠪⠢⠔")?;
    test_braille("Nemeth", "<math><mo>⟳</mo></math>", "⠫⠪⠢⠔")?;
    return Ok(());
}

#[test]
fn wavy_dash_is_a_comparison_sign() -> Result<()> {
    // 〰 (U+3030) is a comparison sign, so it is spaced.
    // Nemeth 2022 Example 21-17 (Extended Tilde) isn't tested: Unicode has no extended tilde, and a tilde only stretches in an
    //   munder, mover, or munderover.
    let expr = r#"<math><mi>x</mi><mo>〰</mo><mi>y</mi></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠈⠠⠱⠀⠽")?;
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
    test_braille("Nemeth", expr, "⠉⠀⠨⠅⠀⠼⠆⠔⠔⠀⠶⠔⠆⠀⠲⠢⠦⠀⠰⠍⠸⠌⠰⠎")?;
    return Ok(());
}

#[test]
fn abbreviation_unspaced_in_print_10_39() -> Result<()> {
    // 10.6.1: a space goes between a number and an abbreviation, even when print has none.
    // Nemeth 2022 Example 10-39: Abbreviation Not Spaced in Print
    let expr = r#"<math><mn>26.4</mn><mi>mpg</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠖⠨⠲⠀⠍⠏⠛")?;
    return Ok(());
}

#[test]
fn one_letter_unit_10_18() -> Result<()> {
    // 10.4, 10.6.1: a one-letter unit after a number gets ⠰, and a space before the sign of operation after it.
    // Nemeth 2022 Example 10-18: Single-Letter Abbreviation with No Period
    let expr = r#"<math><mn>10</mn><mtext>&#xA0;</mtext><mi mathvariant="normal">g</mi><mo>+</mo><mn>10</mn>
        <mtext>&#xA0;</mtext><mi mathvariant="normal">g</mi><mo>=</mo><mn>20</mn><mtext>&#xA0;</mtext>
        <mi mathvariant="normal">g</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠀⠰⠛⠀⠬⠂⠴⠀⠰⠛⠀⠨⠅⠀⠼⠆⠴⠀⠰⠛")?;
    return Ok(());
}

#[test]
fn typeform_change_in_numeral_3_40() -> Result<()> {
    // 3.3.5: the numeric indicator is used after a change back to regular type within a numeral.
    // Nemeth 2022 Example 3-40: Number with Two Different Typeforms
    let expr = r#"<math><mn mathvariant="italic">43</mn><mn>56</mn></math>"#;
    test_braille("Nemeth", expr, "⠨⠼⠲⠒⠼⠢⠖")?;
    return Ok(());
}

#[test]
fn hyphen_after_abbreviation_3_44() -> Result<()> {
    // 3.3.8: a hyphen in text is not a minus: no space after the abbreviation, and the numeric indicator after it.
    // Nemeth 2022 Example 3-44: Hyphen Between Abbreviation and Number
    let expr = r#"<math><mn>4.5</mn><mtext>&#xA0;mL</mtext><mtext>-</mtext><mn>5.3</mn><mtext>&#xA0;mL</mtext></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠨⠢⠀⠍⠠⠇⠤⠼⠢⠨⠒⠀⠍⠠⠇")?;
    return Ok(());
}

#[test]
fn hyphen_between_punctuation_3_45() -> Result<()> {
    // 3.3.8: the numeric indicator after a hyphen that follows punctuation; no punctuation indicator after the hyphen.
    // Nemeth 2022 Example 3-45: Hyphen Between Punctuation and Number
    let expr = r#"<math><mtext>“</mtext><mn>3.5</mn><mtext>”-“</mtext><mn>4.5</mn><mtext>”</mtext></math>"#;
    test_braille("Nemeth", expr, "⠦⠼⠒⠨⠢⠸⠴⠤⠦⠼⠲⠨⠢⠸⠴")?;
    return Ok(());
}

#[test]
fn nondecimal_numeral_3_93() -> Result<()> {
    // 3.6: letters in a numeral to another base are lowercase digits, with no English-letter indicators.
    // Nemeth 2022 Example 3-93: Letters are Numerals in Base-16
    let expr = r#"<math><mn>FA9,B7C.0A</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠋⠁⠔⠠⠃⠶⠉⠨⠴⠁")?;
    return Ok(());
}

#[test]
fn nondecimal_numeral_starting_with_letter_3_91() -> Result<()> {
    // 3.6.3: a numeral that starts with a letter digit has the numeric indicator.
    // Nemeth 2022 Example 3-91: Numeric Indicator Used for Numeral "t"
    let expr = r#"<math><mn>t2e4</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠞⠆⠑⠲")?;
    return Ok(());
}

#[test]
fn period_after_abbreviation_8_28() -> Result<()> {
    // 8.3.2: no punctuation indicator before the period after an abbreviation.
    // Nemeth 2022 Example 8-28: Period After an Abbreviation
    let expr = r#"<math><mn>1</mn><mo>/</mo><mn>4</mn><mtext>&#xA0;</mtext><mi>c</mi><mo>.</mo></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠲⠀⠰⠉⠲")?;
    return Ok(());
}

#[test]
fn dotted_abbreviation_10_9() -> Result<()> {
    // Letters and periods after a space are one abbreviation: no English-letter indicator and no punctuation indicators.
    // Nemeth 2022 Example 10-9: Measurement Abbreviation for "miles per hour"
    let expr = r#"<math><mn>10.5</mn><mtext>&#xA0;</mtext><mi>m</mi><mo>.</mo><mi>p</mi><mo>.</mo><mi>h</mi>
        <mo>.</mo></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠨⠢⠀⠍⠲⠏⠲⠓⠲")?;
    return Ok(());
}

#[test]
fn period_after_abbreviation_then_operator_10_25() -> Result<()> {
    // The space after an abbreviation with a period is kept before + and =.
    // Nemeth 2022 Example 10-25: Single-Letter Abbreviation with a Period
    let expr = r#"<math><mn>1</mn><mtext>&#xA0;</mtext><mi>c</mi><mo>.</mo><mo>+</mo><mn>1</mn><mtext>&#xA0;</mtext>
        <mi>c</mi><mo>.</mo><mo>=</mo><mn>2</mn><mtext>&#xA0;</mtext><mi>c</mi><mo>.</mo></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠀⠰⠉⠲⠀⠬⠂⠀⠰⠉⠲⠀⠨⠅⠀⠼⠆⠀⠰⠉⠲")?;
    return Ok(());
}

#[test]
fn abbreviation_with_hyphen_10_11() -> Result<()> {
    // A hyphen between abbreviations is not a minus, so there is no space before it.
    // Nemeth 2022 Example 10-11: Measurement Abbreviation for "foot-pounds"
    let expr = r#"<math><mn>6.3</mn><mtext>&#xA0;</mtext><mi>ft</mi><mo>.</mo><mo>-</mo><mi>lbs</mi><mo>.</mo></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠨⠒⠀⠋⠞⠲⠤⠇⠃⠎⠲")?;
    return Ok(());
}

#[test]
fn abbreviation_period_and_space_10_8() -> Result<()> {
    // The period in "sq." followed by a space stays a period; it is not a decimal point.
    // Nemeth 2022 Example 10-8: Measurement Abbreviation for "square inch"
    let expr = r#"<math><mn>2.5</mn><mtext>&#xA0;</mtext><mi>sq</mi><mo>.</mo><mtext>&#xA0;</mtext>
        <mi>inch</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠨⠢⠀⠎⠟⠲⠀⠊⠝⠉⠓")?;
    return Ok(());
}

#[test]
fn abbreviation_period_before_number_10_19() -> Result<()> {
    // The period after "lat" followed by a space and a number is a period, not a decimal point.
    // Nemeth 2022 Example 10-19: Single-Letter Abbreviation with No Period
    let expr = r#"<math><mi>lat</mi><mo>.</mo><mtext>&#xA0;</mtext><msup><mn>30</mn><mo>°</mo></msup>
        <msup><mn>20</mn><mo>′</mo></msup><mtext>&#xA0;</mtext><mi mathvariant="normal">N</mi></math>"#;
    test_braille("Nemeth", expr, "⠇⠁⠞⠲⠀⠼⠒⠴⠘⠨⠡⠐⠆⠴⠄⠀⠰⠠⠝")?;
    return Ok(());
}

#[test]
fn units_in_fraction_10_55() -> Result<()> {
    // 60 min / h: both are units, so h is an abbreviation with ⠰.
    // Nemeth 2022 Example 10-55: Abbreviations in a Fraction
    let expr = r#"<math>
        <mfrac><mrow><mn>60</mn><mtext>&#xA0;</mtext><mi>min</mi></mrow><mi mathvariant="normal">h</mi></mfrac>
        </math>"#;
    test_braille("Nemeth", expr, "⠹⠖⠴⠀⠍⠊⠝⠌⠰⠓⠼")?;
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
    test_braille("Nemeth", expr, "⠼⠂⠀⠚⠕⠥⠇⠑⠀⠨⠅⠀⠼⠂⠀⠰⠠⠚⠀⠨⠅⠀⠼⠂⠀⠰⠠⠝⠡⠰⠍⠀⠨⠅⠀⠼⠂⠀⠷⠅⠛⠡⠰⠍⠸⠌⠰⠎⠘⠆⠐⠾⠡⠰⠍⠀⠨⠅⠀⠼⠂⠀⠅⠛⠡⠰⠍⠘⠆⠐⠸⠌⠰⠎⠘⠆")?;
    return Ok(());
}

#[test]
fn shape_as_omitted_operation_17_52() -> Result<()> {
    // 17.4: a shape with intent="blank" stands for an omitted operation sign and is brailled as the shape, unspaced.
    // Nemeth 2022 Example 17-52: Square Represents Omitted Operation Sign
    let expr = r#"<math>
        <mi>x</mi><mo intent="blank">□</mo><mi>y</mi><mo>=</mo><mi>y</mi><mo intent="blank">□</mo><mi>x</mi>
    </math>"#;
    test_braille("Nemeth", expr, "⠭⠫⠲⠽⠀⠨⠅⠀⠽⠫⠲⠭")?;
    return Ok(());
}

#[test]
fn shape_then_number_24_23() -> Result<()> {
    // 24.1: the multipurpose indicator goes between a shape and a digit that follows it.
    // Nemeth 2022 Example 24-23: Square Shape Followed by a Number
    let expr = r#"<math><mn>9</mn><mo intent="blank">◻</mo><mn>14</mn><mo>=</mo><mn>23</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠫⠲⠐⠂⠲⠀⠨⠅⠀⠼⠆⠒")?;
    return Ok(());
}

#[test]
fn solid_square_then_number_24_24() -> Result<()> {
    // ◼ is ⠫⠸⠲; as in 24-23, the multipurpose indicator goes between it and a following digit.
    // Nemeth 2022 Example 24-24: Solid Square Shape Followed by a Number
    let expr = r#"<math>
        <msub><mn>9</mn><mn>7</mn></msub><mo intent="blank">◼</mo><msub><mn>13</mn><mn>7</mn></msub>
    </math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠰⠶⠐⠫⠸⠲⠐⠂⠒⠰⠶")?;
    return Ok(());
}

#[test]
fn print_spaces_around_function_names_18_16() -> Result<()> {
    // 18.4.3: print spaces next to function names and operation signs are thrown out; the spacing rules add back the ones they require.
    // Nemeth 2022 Example 18-16: Function Name Following a Number
    // the book's line breaks after ⠼⠲⠢⠘⠨⠡; the space the extraction put there is left out
    let expr = r#"<math>
        <mi>sin</mi><mo>&#x2061;</mo><msup><mn>30</mn><mo>°</mo></msup><mtext>&#xA0;</mtext><mi>cos</mi>
        <mo>&#x2061;</mo><msup><mn>45</mn><mo>°</mo></msup><mtext>&#xA0;</mtext><mo>+</mo><mtext>&#xA0;</mtext>
        <mi>cos</mi><mo>&#x2061;</mo><msup><mn>30</mn><mo>°</mo></msup><mtext>&#xA0;</mtext><mi>sin</mi>
        <mo>&#x2061;</mo><msup><mn>45</mn><mo>°</mo></msup>
    </math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠼⠒⠴⠘⠨⠡⠐⠉⠕⠎⠀⠼⠲⠢⠘⠨⠡⠐⠬⠉⠕⠎⠀⠼⠒⠴⠘⠨⠡⠐⠎⠊⠝⠀⠼⠲⠢⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn space_after_abbreviated_function_names() -> Result<()> {
    // Nemeth 2022 Example 14-82. The space after each sin keeps the superscript level of the sin (14.8.4), so
    // x and y are on the level of the sin and not of its exponent.
    let expr = "<math><msup><mi>e</mi><mrow><msup><mi>sin</mi><mn>2</mn></msup><mtext>&#xA0;</mtext><mi>x</mi><mo>+</mo>
        <msup><mi>sin</mi><mn>2</mn></msup><mtext>&#xA0;</mtext><mi>y</mi></mrow></msup></math>";
    test_braille("Nemeth", expr, "⠑⠘⠎⠊⠝⠘⠘⠆⠀⠭⠬⠎⠊⠝⠘⠘⠆⠀⠽")?;
    return Ok(());
}

#[test]
fn parallel_bars_as_modifiers() -> Result<()> {
    // Nemeth 2022 Example 15-38. A bar under x+y which has a=3 under it, and a bar over it which has b=2 over it.
    let expr = "<math><munderover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow>
        <munder><mo>¯</mo><mrow><mi>a</mi><mo>=</mo><mn>3</mn></mrow></munder>
        <mover><mo>¯</mo><mrow><mi>b</mi><mo>=</mo><mn>2</mn></mrow></mover></munderover></math>";
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠱⠩⠩⠁⠀⠨⠅⠀⠼⠒⠣⠱⠣⠣⠃⠀⠨⠅⠀⠼⠆⠻")?;
    return Ok(());
}

#[test]
fn limit_symbols() -> Result<()> {
    // Nemeth 2022 Example 18-4. The bar over "lim" is part of its symbol, not a modifier (Rule 18.3).
    let expr = "<math><munder><mover><mi>lim</mi><mo>¯</mo></mover><mrow><mi>n</mi><mo>→</mo><mo>∞</mo></mrow></munder>
        <mtext>&#xA0;</mtext><msub><mi>f</mi><mi>n</mi></msub><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow></math>";
    test_braille("Nemeth", expr, "⠐⠣⠇⠊⠍⠩⠝⠀⠫⠕⠀⠠⠿⠻⠀⠋⠰⠝⠐⠷⠭⠾")?;
    // Nemeth 2022 Example 18-5. The bar under "lim" is part of its symbol, not a modifier (Rule 18.3).
    let expr = "<math>
        <munder><munder><mi>lim</mi><mo>¯</mo></munder><mrow><mi>n</mi><mo>→</mo><mo>∞</mo></mrow></munder>
        <mtext>&#xA0;</mtext><msub><mi>f</mi><mi>n</mi></msub><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow></math>";
    test_braille("Nemeth", expr, "⠐⠩⠇⠊⠍⠩⠝⠀⠫⠕⠀⠠⠿⠻⠀⠋⠰⠝⠐⠷⠭⠾")?;
    return Ok(());
}

#[test]
fn bar_over_function_name_is_a_modifier_18_3() -> Result<()> {
    // 15.13.3, 18.3: only a bar over or under "limit" or "lim" is part of the symbol. With any other function name, the bar
    //   is a modifier, so it is brailled with the five-step rule.
    let expr = "<math><mover><mi>sin</mi><mo>¯</mo></mover><mi>x</mi></math>";
    test_braille("Nemeth", expr, "⠐⠎⠊⠝⠣⠱⠻⠀⠭")?;
    let expr = "<math><munder><mi>log</mi><mo>¯</mo></munder><mi>x</mi></math>";
    test_braille("Nemeth", expr, "⠐⠇⠕⠛⠩⠱⠻⠀⠭")?;
    let expr = "<math><munder><mi>limit</mi><mo>¯</mo></munder><mi>x</mi></math>";
    test_braille("Nemeth", expr, "⠐⠩⠇⠊⠍⠊⠞⠀⠭")?;
    return Ok(());
}

#[test]
fn unit_that_is_a_function_name_10_6_1() -> Result<()> {
    // 10.6.1: "min" and "sec" are also function names, but when they are marked as units they are abbreviations: they have
    //   a space on both sides, and a script is part of the abbreviation.
    let expr = "<math><mn>5</mn><mi intent=':unit'>min</mi><mo>+</mo><mn>3</mn><mi intent=':unit'>sec</mi></math>";
    test_braille("Nemeth", expr, "⠼⠢⠀⠍⠊⠝⠀⠬⠒⠀⠎⠑⠉")?;
    let expr = "<math><mn>5</mn><msup><mi intent=':unit'>min</mi><mn>2</mn></msup></math>";
    test_braille("Nemeth", expr, "⠼⠢⠀⠍⠊⠝⠘⠆")?;
    return Ok(());
}

#[test]
fn centered_ellipsis_8_65() -> Result<()> {
    // Nemeth 2022 Example 8-65 (Period Applies to the Ellipsis), with a centered ellipsis (U+22EF):
    // Nemeth treats it like a baseline ellipsis, so it has a space after the plus sign (issue #1258).
    let expr = "<math><mi>x</mi><mo>+</mo><mi>y</mi><mo>+</mo><mo>⋯</mo><mo>.</mo></math>";
    test_braille("Nemeth", expr, "⠭⠬⠽⠬⠀⠄⠄⠄⠸⠲")?;
    return Ok(());
}

#[test]
fn centered_ellipsis_8_66() -> Result<()> {
    // Nemeth 2022 Example 8-66 (Ellipsis Followed by a Termination Indicator), with a centered ellipsis (U+22EF):
    // a space before the ellipsis but not before the termination indicator.
    let expr = "<math><msqrt><mi>a</mi><mo>+</mo><mi>b</mi><mo>+</mo><mi>c</mi><mo>+</mo><mo>⋯</mo></msqrt></math>";
    test_braille("Nemeth", expr, "⠜⠁⠬⠃⠬⠉⠬⠀⠄⠄⠄⠻")?;
    return Ok(());
}

#[test]
fn centered_ellipsis_8_67() -> Result<()> {
    // Nemeth 2022 Example 8-67 (Ellipsis with Related Grouping Symbol), with centered ellipses (U+22EF):
    // no space between an ellipsis and the parenthesis next to it.
    let expr = "<math><mo>(</mo><mo>⋯</mo><mo>,</mo><mo>-</mo><mn>1</mn><mo>,</mo><mn>0</mn><mo>,</mo><mn>1</mn>
        <mo>,</mo><mo>⋯</mo><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠄⠄⠄⠠⠀⠤⠂⠠⠀⠴⠠⠀⠂⠠⠀⠄⠄⠄⠾")?;
    return Ok(());
}

#[test]
fn centered_ellipsis_8_68() -> Result<()> {
    // Nemeth 2022 Example 8-68 (Ellipsis with Related Cent Symbol), with a centered ellipsis (U+22EF):
    // no space between the ellipsis and the cent sign after it.
    let expr = "<math><mn>12</mn><mi>¢</mi><mo>+</mo><mn>14</mn><mi>¢</mi><mo>=</mo><mo>⋯</mo><mi>¢</mi></math>";
    test_braille("Nemeth", expr, "⠼⠂⠆⠈⠉⠬⠂⠲⠈⠉⠀⠨⠅⠀⠄⠄⠄⠈⠉")?;
    return Ok(());
}

#[test]
fn centered_ellipsis_spacing() -> Result<()> {
    // Issue #1258: other cases (not book examples) where a centered ellipsis (U+22EF) is spaced like a baseline ellipsis (U+2026).
    // A sum: spaces on both sides.
    let expr = "<math><mn>1</mn><mo>+</mo><mn>2</mn><mo>+</mo><mo>⋯</mo><mo>+</mo><mi>n</mi></math>";
    test_braille("Nemeth", expr, "⠼⠂⠬⠆⠬⠀⠄⠄⠄⠀⠬⠝")?;
    // Minus sign on both sides: spaces on both sides.
    let expr = "<math><mi>a</mi><mo>−</mo><mo>⋯</mo><mo>−</mo><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠤⠀⠄⠄⠄⠀⠤⠃")?;
    // Subscripted product: spaces on both sides.
    let expr = "<math><msub><mi>x</mi><mn>1</mn></msub><msub><mi>x</mi><mn>2</mn></msub><mo>⋯</mo>
        <msub><mi>x</mi><mi>n</mi></msub></math>";
    test_braille("Nemeth", expr, "⠭⠂⠭⠆⠀⠄⠄⠄⠀⠭⠰⠝")?;
    // Closing parenthesis directly after the ellipsis: no space after it.
    let expr = "<math><mo>(</mo><mn>1</mn><mo>+</mo><mo>⋯</mo><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠂⠬⠀⠄⠄⠄⠾")?;
    // Currency symbol directly before the ellipsis (with an inferred invisible times): no space before the ellipsis.
    let expr = "<math><mi>$</mi><mo>⁢</mo><mo>⋯</mo><mo>+</mo><mn>1</mn></math>";
    test_braille("Nemeth", expr, "⠈⠎⠄⠄⠄⠀⠬⠂")?;
    return Ok(());
}

#[test]
fn long_dash_8_55() -> Result<()> {
    // Nemeth 2022 Example 8-55 (Long Dash): a space after the long dash, before the minus sign.
    let expr = "<math><mo>―</mo><mo>−</mo><mn>5</mn><mo>=</mo><mn>3</mn></math>";
    test_braille("Nemeth", expr, "⠤⠤⠤⠤⠀⠤⠼⠢⠀⠨⠅⠀⠼⠒")?;
    return Ok(());
}

#[test]
fn long_dash_8_56() -> Result<()> {
    // Nemeth 2022 Example 8-56 (Grouping Symbol Applies to the Long Dash): no space between a long dash and the parenthesis next to it.
    let expr = "<math><mo>(</mo><mo>―</mo><mo>,</mo><mn>4</mn><mo>,</mo><mn>6</mn><mo>,</mo><mn>8</mn><mo>,</mo>
        <mo>―</mo><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠤⠤⠤⠤⠠⠀⠲⠠⠀⠖⠠⠀⠦⠠⠀⠤⠤⠤⠤⠾")?;
    return Ok(());
}

#[test]
fn long_dash_8_58() -> Result<()> {
    // Nemeth 2022 Example 8-58 (Cent Symbol Applies to the Long Dash): no space between the long dash and the cent sign after it.
    let expr = "<math><mn>2</mn><mi>¢</mi><mo>+</mo><mn>3</mn><mi>¢</mi><mo>=</mo><mo>―</mo><mi>¢</mi></math>";
    test_braille("Nemeth", expr, "⠼⠆⠈⠉⠬⠒⠈⠉⠀⠨⠅⠀⠤⠤⠤⠤⠈⠉")?;
    return Ok(());
}

#[test]
fn long_dash_8_59() -> Result<()> {
    // Nemeth 2022 Example 8-59 (Percent Symbol Applies to the Long Dash): no space between the long dash and the percent sign after it.
    let expr = "<math><mn>2</mn><mo>%</mo><mo>+</mo><mn>3</mn><mo>%</mo><mo>=</mo><mo>―</mo><mo>%</mo></math>";
    test_braille("Nemeth", expr, "⠼⠆⠈⠴⠬⠒⠈⠴⠀⠨⠅⠀⠤⠤⠤⠤⠈⠴")?;
    return Ok(());
}

#[test]
fn long_dash_8_60() -> Result<()> {
    // Nemeth 2022 Example 8-60 (Pound Symbol Applies to the Long Dash): no space between the pound sign and the long dash after it.
    let expr = "<math><mi>£</mi><mn>2</mn><mo>+</mo><mi>£</mi><mn>3</mn><mo>=</mo><mi>£</mi><mo>―</mo></math>";
    test_braille("Nemeth", expr, "⠈⠇⠆⠬⠈⠇⠒⠀⠨⠅⠀⠈⠇⠤⠤⠤⠤")?;
    return Ok(());
}

#[test]
fn long_dash_8_62() -> Result<()> {
    // Nemeth 2022 Example 8-62 (Double Prime Symbol Applies to the Long Dash): no space between the long dash and the double prime.
    let expr = "<math><msup><mn>12</mn><mo>′</mo></msup><mo>=</mo><msup><mo>―</mo><mo>″</mo></msup></math>";
    test_braille("Nemeth", expr, "⠼⠂⠆⠄⠀⠨⠅⠀⠤⠤⠤⠤⠄⠄")?;
    return Ok(());
}

#[test]
fn negated_comparison_overlay_21_2() -> Result<()> {
    // 21.1: a comparison sign negated by a combining overlay (here U+20D2, a vertical line) has the negation sign before it,
    // and is spaced like the comparison sign.
    // Nemeth 2022 Example 21-2 (Vertical Negated Equals Sign), put between two letters.
    let expr = "<math><mrow><mi>x</mi><mo>=⃒</mo><mi>y</mi></mrow></math>";
    test_braille("Nemeth", expr, "⠭⠀⠌⠨⠅⠀⠽")?;
    return Ok(());
}

#[test]
fn negated_comparison_overlay_21_6() -> Result<()> {
    // 21.1: the combining overlay (U+20D2 or U+0338) is dropped and the negation sign goes before the comparison sign.
    // Nemeth 2022 Example 21-6: Vertical Negated Greater Than Equals To
    let expr = "<math><mo>≧⃒</mo></math>";       // the print has a vertical line
    test_braille("Nemeth", expr, "⠌⠨⠂⠨⠅")?;
    let expr = "<math><mo>≧̸</mo></math>";
    test_braille("Nemeth", expr, "⠌⠨⠂⠨⠅")?;
    return Ok(());
}

#[test]
fn does_not_divide_reversed_slash_4_21() -> Result<()> {
    // U+2AEE (does not divide, with a reversed negation slash) is the same as ∤; it is not a comparison sign, so it is unspaced.
    // Nemeth 2022 Example 4-21 (Transcriber's Note, part 2)
    let expr = "<math><mn>13</mn><mo>⫮</mo><mn>24</mn></math>";
    test_braille("Nemeth", expr, "⠼⠂⠒⠌⠳⠆⠲")?;
    return Ok(());
}

#[test]
fn caron_modifier_15_72() -> Result<()> {
    // The caron (U+02C7) is the inverted caret, used here as a modifier under a letter.
    // Nemeth 2022 Example 15-72
    let expr = "<math><munder><mi>x</mi><mo>ˇ</mo></munder></math>";
    test_braille("Nemeth", expr, "⠐⠭⠩⠸⠩⠻")?;
    return Ok(());
}

#[test]
fn variation_selector_ignored_17_59() -> Result<()> {
    // A variation selector (U+FE0E, text style) after a character adds nothing to the braille.
    // Nemeth 2022 Example 17-59: Circle with Plus Sign as Omitted Operation Sign
    let expr = "<math><mrow><mi>x</mi><mo>⊕\u{FE0E}</mo><mi>y</mi></mrow></math>";
    test_braille("Nemeth", expr, "⠭⠫⠉⠸⠫⠬⠻⠽")?;
    return Ok(());
}

#[test]
#[ignore = "a shape between two operands: nothing in the MathML says whether it is an operation or a comparison sign (as for 20-13)"]
fn solid_square_as_operation_17_60() -> Result<()> {
    // Nemeth 2022 Example 17-60: Solid Square as Omitted Operation Sign (unspaced; 6-19 has spaces around the square)
    let expr = "<math><mrow><mi>x</mi><mo>■</mo><mi>y</mi></mrow></math>";
    test_braille("Nemeth", expr, "⠭⠫⠸⠲⠽")?;
    return Ok(());
}

#[test]
fn end_of_proof_23_8() -> Result<()> {
    // 23.8: ∎ at the end is the end of proof icon, with a space before it.
    let expr = "<math><mrow><mi>x</mi><mo>=</mo><mi>y</mi><mo>∎</mo></mrow></math>";
    test_braille("Nemeth", expr, "⠭⠀⠨⠅⠀⠽⠀⠈⠫⠟⠑⠙")?;
    return Ok(());
}

#[test]
fn low_asterisk_before_numeral() -> Result<()> {
    // The low asterisk (U+204E) is the asterisk; a numeral after it has the numeric indicator.
    let expr = "<math><mi>a</mi><mo>⁎</mo><mn>2</mn></math>";
    test_braille("Nemeth", expr, "⠁⠈⠼⠼⠆")?;
    return Ok(());
}

#[test]
fn double_bar_modifier_15_40() -> Result<()> {
    // 15.5: parallel bars above or below something other than a comparison sign are a double bar modifier, not the equals sign.
    // Nemeth 2022 Example 15-40: Subscribed and Superscribed Double Bars
    let expr = "<math><munderover><mi>x</mi><mo>=</mo><mo>=</mo></munderover></math>";
    test_braille("Nemeth", expr, "⠐⠭⠩⠱⠱⠣⠱⠱⠻")?;
    return Ok(());
}

#[test]
fn triple_bar_modifier_15_42() -> Result<()> {
    // 15.5: three parallel bars under a letter are a triple bar modifier, not the identity sign.
    // Nemeth 2022 Example 15-42: x with Subscribed Triple Bar
    let expr = "<math><munder><mi>x</mi><mo>≡</mo></munder></math>";
    test_braille("Nemeth", expr, "⠐⠭⠩⠱⠱⠱⠻")?;
    return Ok(());
}

#[test]
fn equals_over_comparison_stays_equals() -> Result<()> {
    // 15.5 only applies to bars over something other than a comparison sign: "=" over "<" is still the equals sign.
    // Rule 21 list, NFB lesson 5.8.4: "equals sign over less than" is a comparison sign compounded vertically (21.9).
    let expr = "<math><mi>a</mi><mover><mo>&lt;</mo><mo>=</mo></mover><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠀⠨⠅⠐⠅⠀⠃")?;
    return Ok(());
}

#[test]
fn comparison_signs_compounded_vertically_21_9() -> Result<()> {
    // 21.9: comparison signs over one another are brailled from top to bottom, unspaced, the same as the single character (≲).
    let expr = "<math><mi>a</mi><munder><mo>&lt;</mo><mo>∼</mo></munder><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠀⠐⠅⠈⠱⠀⠃")?;
    test_braille("Nemeth", "<math><mi>a</mi><mo>≲</mo><mi>b</mi></math>", "⠁⠀⠐⠅⠈⠱⠀⠃")?;
    let expr = "<math><mi>a</mi><mover><mo>∼</mo><mo>&lt;</mo></mover><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠀⠐⠅⠈⠱⠀⠃")?;
    return Ok(());
}

#[test]
fn arrow_over_comparison_sign_15_12() -> Result<()> {
    // 15.12: an arrow over a comparison sign isn't a modifier; it is part of a sign compounded vertically, so it isn't contracted.
    // Nemeth 2022 Example 21-22 (Arrows Compounded Vertically), put between two letters.
    let expr = "<math><mi>a</mi><mover><mo>←</mo><mo>→</mo></mover><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠀⠫⠒⠒⠕⠫⠪⠒⠒⠀⠃")?;
    let expr = "<math><mi>a</mi><mover><mo>=</mo><mo>→</mo></mover><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠀⠫⠒⠒⠕⠨⠅⠀⠃")?;
    // 15.12: over a letter, it is still a (contracted) modifier
    test_braille("Nemeth", "<math><mover><mi>x</mi><mo>→</mo></mover></math>", "⠐⠭⠣⠫⠕⠻")?;
    return Ok(());
}

#[test]
fn modified_comparison_sign_spacing() -> Result<()> {
    // 21.13: a comparison sign with modifiers both under and over it is spaced like one with a single modifier,
    // and there are no spaces inside of it, even if the MathML has nested elements.
    let expr = "<math><mi>a</mi><munderover><mo>=</mo><mi>k</mi><mi>n</mi></munderover><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠀⠐⠨⠅⠩⠅⠣⠝⠻⠀⠃")?;
    let expr = "<math><mi>a</mi><munder><mover><mo>=</mo><mi>n</mi></mover><mi>k</mi></munder><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠀⠐⠨⠅⠣⠝⠩⠅⠻⠀⠃")?;
    return Ok(());
}

#[test]
fn tilde_over_union_is_modifier() -> Result<()> {
    // 15.19, 20.4: only a bar turns ∪ into a comparison sign; a tilde over it is still a modifier.
    let expr = "<math><mi>a</mi><mover><mo>∪</mo><mo>∼</mo></mover><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠐⠨⠬⠣⠈⠱⠻⠃")?;
    return Ok(());
}

#[test]
fn ellipsis_as_dots_modifier_15_80() -> Result<()> {
    // 15.16.2: an ellipsis over a letter is three dots, each the dot modifier, and it isn't spaced like an ellipsis.
    // Nemeth 2022 Example 15-80: x with Three Superscribed Dots
    let expr = r#"<math><mover><mi>x</mi><mo stretchy="false">…</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠣⠡⠡⠡⠻")?;
    return Ok(());
}

#[test]
fn modified_base_has_subscript_indicator_15_15() -> Result<()> {
    // A numeric subscript on a modified base (x with a bar over it) has the subscript indicator.
    // Nemeth 2022 Example 15-15: x with Superscribed Bar and Subscript 1
    let expr = "<math><msub><mover><mi>x</mi><mo>¯</mo></mover><mn>1</mn></msub></math>";
    test_braille("Nemeth", expr, "⠭⠱⠰⠂")?;
    return Ok(());
}

#[test]
fn modifier_of_second_order_15_34() -> Result<()> {
    // 15.3.1: a modifier over a modified expression is second order (⠣⠣), with one multipurpose indicator
    // before and one termination indicator after both modifiers.
    // Nemeth 2022 Example 15-34: Modifier of Second Order
    let expr = "<math><mover><mover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>¯</mo></mover>
                    <mrow><mi>a</mi><mo>=</mo><mn>3</mn></mrow></mover></math>";
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠣⠱⠣⠣⠁⠀⠨⠅⠀⠼⠒⠻")?;
    return Ok(());
}

#[test]
fn modifier_of_third_order_15_35() -> Result<()> {
    // 15.3.1: two more levels of modifiers under a modified expression are second and third order (⠩⠩, ⠩⠩⠩).
    // Nemeth 2022 Example 15-35: Modifier of Third Order
    let expr = "<math><munder><munder><munder><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>_</mo></munder>
                    <mrow><mi>a</mi><mo>=</mo><mn>3</mn></mrow></munder>
                    <mrow><mi>b</mi><mo>=</mo><mn>2</mn></mrow></munder></math>";
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠱⠩⠩⠁⠀⠨⠅⠀⠼⠒⠩⠩⠩⠃⠀⠨⠅⠀⠼⠆⠻")?;
    return Ok(());
}

#[test]
fn modified_modifiers_15_38() -> Result<()> {
    // 15.3: each bar is itself modified ("a=3" under the underbar, "b=2" over the overbar): those are second order.
    // Nemeth 2022 Example 15-38: Subscribed and Superscribed Expressions
    let expr = "<math><munderover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow>
                    <munder><mo>_</mo><mrow><mi>a</mi><mo>=</mo><mn>3</mn></mrow></munder>
                    <mover><mo>¯</mo><mrow><mi>b</mi><mo>=</mo><mn>2</mn></mrow></mover></munderover></math>";
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠱⠩⠩⠁⠀⠨⠅⠀⠼⠒⠣⠱⠣⠣⠃⠀⠨⠅⠀⠼⠆⠻")?;
    return Ok(());
}

#[test]
fn barred_function_name_is_not_a_modifier_order_18_5() -> Result<()> {
    // 18.3: the bar under "lim" is part of the symbol, so the limit under it is a first order modifier.
    // Nemeth 2022 Example 18-5 (KaTeX's structure for \varliminf)
    let expr = "<math><munder><munder><mi>lim</mi><mo>¯</mo></munder>
                    <mrow><mi>n</mi><mo>→</mo><mi>∞</mi></mrow></munder>
                    <msub><mi>f</mi><mi>n</mi></msub><mo>(</mo><mi>x</mi><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠐⠩⠇⠊⠍⠩⠝⠀⠫⠕⠀⠠⠿⠻⠀⠋⠰⠝⠐⠷⠭⠾")?;
    return Ok(());
}

#[test]
fn integral_with_bar_above_23_18() -> Result<()> {
    // 23.12: a bar over the integral sign is written before it (⠣⠮), not as a modifier.
    // Nemeth 2022 Example 23-18: Integral with Modifier Bar Above
    let expr = "<math><msubsup><mover><mo>∫</mo><mo>¯</mo></mover><mi>a</mi><mi>b</mi></msubsup>
                    <mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mi>d</mi><mi>x</mi><mo>=</mo><mn>0</mn></math>";
    test_braille("Nemeth", expr, "⠣⠮⠰⠁⠘⠃⠐⠋⠷⠭⠾⠙⠭⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ellipsis_as_whole_script_14_21() -> Result<()> {
    // 14.4.4: an ellipsis that begins a script has no space before it: the level indicator is enough.
    // Nemeth 2022 Example 14-21: Superscript with Four Components
    let expr = "<math>
        <msup><mi>n</mi><msup><mi>x</mi><msup><mi>y</mi><msup><mi>z</mi><mo>…</mo></msup></msup></msup></msup></math>";
    test_braille("Nemeth", expr, "⠝⠘⠭⠘⠘⠽⠘⠘⠘⠵⠘⠘⠘⠘⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn script_starting_with_left_superscript_14_27() -> Result<()> {
    // 14.5: a superscript that starts with a left superscript gets only the left superscript's level indicator.
    // Nemeth 2022 Example 14-27: Right Superscript with Left Superscript (10 to the minus 4)
    let expr = "<math><msup><mn>10</mn><mmultiscripts><mn>4</mn><mprescripts/><none/><mo>−</mo></mmultiscripts></msup>
        </math>";
    test_braille("Nemeth", expr, "⠼⠂⠴⠘⠘⠤⠘⠲")?;
    return Ok(());
}

#[test]
fn prime_after_asterisk_in_superscript_14_136() -> Result<()> {
    // 14.12.2: a prime that does not begin the superscript keeps its print position, after the asterisk.
    // Nemeth 2022 Example 14-136: Superscript Asterisk with Prime Sign
    let expr = "<math><msup><mi>x</mi><mrow><mo>∗</mo><mo>′</mo></mrow></msup></math>";
    test_braille("Nemeth", expr, "⠭⠘⠈⠼⠄")?;
    return Ok(());
}

#[test]
fn prime_after_asterisk_in_simultaneous_superscript_14_137() -> Result<()> {
    // 14.12.2: a prime that does not begin the superscript of simultaneous scripts keeps its print position.
    // Nemeth 2022 Example 14-137: Simultaneous Sub and Superscript with Prime
    let expr = "<math><msubsup><mi>A</mi><mrow><mi>u</mi><mi>e</mi></mrow><mrow><mo>∗</mo><mo>′</mo></mrow></msubsup>
        </math>";
    test_braille("Nemeth", expr, "⠠⠁⠰⠥⠑⠘⠈⠼⠄")?;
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
    test_braille("Nemeth", expr, "⠁⠘⠝⠬⠝⠬⠝⠀⠄⠄⠄⠀⠘⠞⠕⠀⠘⠍⠀⠘⠝⠘⠸⠄⠎⠀⠨⠅⠀⠁⠘⠍⠝")?;
    return Ok(());
}

#[test]
fn level_restated_after_word_in_subscript_14_109() -> Result<()> {
    // 14.9.3: the subscript indicator is restated before C after the word "path" (so C is not a "single letter").
    // Nemeth 2022 Example 14-109 (first part): Subscript with a Letter
    let expr = "<math><msub><mo>∫</mo><mrow><mtext>path&#xA0;</mtext><mi>C</mi></mrow></msub><mi>f</mi><mi>d</mi>
        <mi>s</mi></math>";
    test_braille("Nemeth", expr, "⠮⠰⠏⠁⠞⠓⠀⠰⠠⠉⠐⠋⠙⠎")?;
    return Ok(());
}

#[test]
fn chemistry_with_script_on_close_paren_14_43() -> Result<()> {
    // MathJax and KaTeX put the subscript of "(CO_3)_2" on the close paren; it is still recognized as chemistry,
    //   so C and O are separate elements and the 3 is a numeric subscript.
    // Nemeth 2022 Example 14-43 (MathJax's structure)
    let expr = "<math><mo stretchy='false'>(</mo><msub><mrow><mi>CO</mi></mrow><mn>3</mn></msub>
        <msub><mo stretchy='false'>)</mo><mn>2</mn></msub></math>";
    test_braille("Nemeth", expr, "⠷⠠⠉⠠⠕⠒⠾⠰⠆")?;
    return Ok(());
}

#[test]
fn level_restated_before_each_word_in_script() -> Result<()> {
    // 14.9.3: the level indicator is restated before each word of a phrase in a script, not just the second one
    //   (like Nemeth 2022 Example 14-107 "△ sub regular polygon", but with three words).
    let expr = "<math><msub><mi>x</mi><mtext>regular convex polygon</mtext></msub></math>";
    test_braille("Nemeth", expr, "⠭⠰⠗⠑⠛⠥⠇⠁⠗⠀⠰⠉⠕⠝⠧⠑⠭⠀⠰⠏⠕⠇⠽⠛⠕⠝")?;
    return Ok(());
}

#[test]
fn shape_as_comparison_sign_6_19() -> Result<()> {
    // 17.10.2: a shape between two operands with no comparison sign in the row is spaced as a comparison sign, and the letters
    //   next to it have no English-letter indicator (6.4.3). It is the same when intent="blank" says it is an omission.
    // Nemeth 2022 Examples 21-25: Square as Comparison Sign, and 6-19: Shape as Sign of Omission
    let expr = "<math><mi>x</mi><mo>□</mo><mi>y</mi></math>";
    test_braille("Nemeth", expr, "⠭⠀⠫⠲⠀⠽")?;
    let expr = "<math><mi>x</mi><mo intent='blank'>□</mo><mi>y</mi></math>";
    test_braille("Nemeth", expr, "⠭⠀⠫⠲⠀⠽")?;
    return Ok(());
}

#[test]
fn shape_naming_letters_is_not_an_operator() -> Result<()> {
    // A shape followed by an uppercase letter names something, even when it is an mo with something before it.
    let expr = "<math><mi>m</mi><mo>△</mo><mi>A</mi><mi>B</mi><mi>C</mi></math>";
    test_braille("Nemeth", expr, "⠍⠫⠞⠀⠠⠁⠠⠃⠠⠉")?;
    return Ok(());
}

#[test]
fn plural_shapes_6_20() -> Result<()> {
    // 17.10.1, 6.4.3: a space after the plural of a shape, and an English-letter indicator for the single letter after it.
    // Nemeth 2022 Examples 6-20 and 17-40. Examples 6-26 and 8-41 are printed with the "s" inside the shape (⧌ and ⦞).
    let expr = "<math><mrow><mo>∠</mo><mtext>s</mtext></mrow><mi>C</mi></math>";
    test_braille("Nemeth", expr, "⠫⠪⠎⠀⠰⠠⠉")?;
    let expr = "<math><mrow><mo>△</mo><mtext>s</mtext></mrow><mi>A</mi><mi>B</mi><mi>C</mi></math>";
    test_braille("Nemeth", expr, "⠫⠞⠎⠀⠠⠁⠠⠃⠠⠉")?;
    let expr = "<math><mi>⧌</mi><mi>U</mi><mi>V</mi><mi>W</mi></math>";
    test_braille("Nemeth", expr, "⠫⠞⠎⠀⠠⠥⠠⠧⠠⠺")?;
    let expr = "<math><mi>⦞</mi><mn>1</mn></math>";
    test_braille("Nemeth", expr, "⠫⠪⠎⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn comparison_sign_next_to_quoted_letters_6_41() -> Result<()> {
    // 21.13: quotation marks that apply to the letters, not to the comparison sign, don't remove the space around the sign.
    // Nemeth 2022 Example 6-41: Letter Not Next to a Comparison Sign
    let expr = "<math><mtext>“</mtext><mi>x</mi><mtext>”</mtext><mo>=</mo><mtext>“</mtext><mi>y</mi>
        <mtext>”</mtext></math>";
    test_braille("Nemeth", expr, "⠦⠰⠭⠸⠴⠀⠨⠅⠀⠦⠰⠽⠸⠴")?;
    return Ok(());
}

#[test]
fn cancelled_abbreviation_12_6() -> Result<()> {
    // 12.1.2: the space before an abbreviation goes before the opening cancellation indicator, and the one after it goes after
    //   the closing cancellation indicator.
    // Based on Nemeth 2022 Example 12-6: Cancellation of Abbreviations
    let expr = "<math><mn>7888</mn>
        <menclose notation='updiagonalstrike'><msup><mtext>in.</mtext><mn>3</mn></msup></menclose><mo>⋅</mo>
        <mn>2</mn></math>";
    test_braille("Nemeth", expr, "⠼⠶⠦⠦⠦⠀⠪⠊⠝⠲⠘⠒⠐⠻⠀⠡⠆")?;
    return Ok(());
}

#[test]
fn not_parallel_17_58() -> Result<()> {
    // 17.10.3: 'is not parallel to' is a comparison sign, so it is spaced.
    // Nemeth 2022 Example 17-58: Parallel Negation is a Sign of Comparison
    let expr = "<math><mi>A</mi><mi>B</mi><mo>∦</mo><mi>C</mi><mi>D</mi></math>";
    test_braille("Nemeth", expr, "⠠⠁⠠⠃⠀⠌⠫⠇⠀⠠⠉⠠⠙")?;
    return Ok(());
}

#[test]
fn function_names_without_arguments_18_20() -> Result<()> {
    // 18.4.1: a space after a function name even when an operation sign follows, but not before a fraction indicator (18-21).
    // The first is like MathJax (no invisible function apply), the second is like Temml and KaTeX.
    // Nemeth 2022 Examples 18-20 and 18-21
    let expr = "<math><mn>1</mn><mo>/</mo><mi>cos</mi><mo>−</mo><mi>cos</mi><mo>=</mo><mi>tan</mi><mo>⋅</mo>
        <mi>sin</mi></math>";
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠉⠕⠎⠀⠤⠉⠕⠎⠀⠨⠅⠀⠞⠁⠝⠀⠡⠎⠊⠝")?;
    let expr = "<math><mfrac><mn>1</mn><mrow><mi>cos</mi><mo>&#x2061;</mo></mrow></mfrac><mo>−</mo><mi>cos</mi>
        <mo>&#x2061;</mo><mo>=</mo><mi>tan</mi><mo>&#x2061;</mo><mo>⋅</mo><mi>sin</mi><mo>&#x2061;</mo></math>";
    test_braille("Nemeth", expr, "⠹⠂⠌⠉⠕⠎⠼⠤⠉⠕⠎⠀⠨⠅⠀⠞⠁⠝⠀⠡⠎⠊⠝")?;
    return Ok(());
}

#[test]
fn scripted_function_names_without_arguments() -> Result<()> {
    // 18.4.1: if a function name has scripts or modifiers, the space goes after them. "sin² − cos²" is like "sin − cos":
    //   the base says that it is a function name. No invisible function apply is needed (MathJax doesn't generate one).
    // There is no space when the base isn't a function name.
    let expr = "<math><msup><mi>sin</mi><mn>2</mn></msup><mo>−</mo><msup><mi>cos</mi><mn>2</mn></msup></math>";
    test_braille("Nemeth", expr, "⠎⠊⠝⠘⠆⠀⠤⠉⠕⠎⠘⠆")?;
    let expr = "<math><msub><mi>log</mi><mn>2</mn></msub><mo>−</mo><msub><mi>log</mi><mn>3</mn></msub></math>";
    test_braille("Nemeth", expr, "⠇⠕⠛⠆⠀⠤⠇⠕⠛⠒")?;
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup><mo>−</mo><msup><mi>y</mi><mn>2</mn></msup></math>";
    test_braille("Nemeth", expr, "⠭⠘⠆⠐⠤⠽⠘⠆")?;
    return Ok(());
}

#[test]
fn blank_between_braces_19_45() -> Result<()> {
    // 19.9.2: a space between grouping symbols that have only a blank between them in print, and none if there is no blank.
    // Nemeth 2022 Example 19-45: Empty Set
    let expr = "<math><mo>{</mo><mspace width='0.2778em'/><mo>}</mo></math>";
    test_braille("Nemeth", expr, "⠨⠷⠀⠨⠾")?;
    let expr = "<math><mo>{</mo><mo>}</mo></math>";
    test_braille("Nemeth", expr, "⠨⠷⠨⠾")?;
    return Ok(());
}

#[test]
fn letter_as_relation_21_14() -> Result<()> {
    // 21.5: a letter between two expressions that shows they are related is a comparison sign (the second is from MathJax).
    // Nemeth 2022 Examples 21-14 and 21-15
    let expr = "<math><mi>a</mi><mo>R</mo><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠀⠠⠗⠀⠃")?;
    let expr = "<math><mi>a</mi><mrow data-mjx-texclass='REL'><mi>θ</mi></mrow><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠀⠨⠹⠀⠃")?;
    return Ok(());
}

#[test]
fn differential_d_as_mo_is_not_a_relation() -> Result<()> {
    // Some editors make the 'd' of a differential an mo -- it isn't a letter used as a relation (21.5).
    let expr = "<math><mo>∫</mo><mi>x</mi><mo>d</mo><mi>x</mi></math>";
    test_braille("Nemeth", expr, "⠮⠭⠙⠭")?;
    return Ok(());
}

#[test]
fn spaced_at_since_and_therefore_23_2() -> Result<()> {
    // 23.2, 23.18: a space on both sides of the at, since, and therefore signs, except next to grouping symbols.
    // Nemeth 2022 Examples 23-2, 23-49, and 23-50 (the last one isn't from the book)
    let expr = "<math><mo>@</mo><mn>27</mn><mi>¢</mi></math>";
    test_braille("Nemeth", expr, "⠈⠁⠀⠼⠆⠶⠈⠉")?;
    let expr = "<math><mo>∵</mo><mi>A</mi><mi>B</mi><mo>=</mo><mi>A</mi><mi>C</mi></math>";
    test_braille("Nemeth", expr, "⠈⠌⠀⠠⠁⠠⠃⠀⠨⠅⠀⠠⠁⠠⠉")?;
    let expr = "<math><mo>∴</mo><mi>A</mi><mi>B</mi><mo>=</mo><mi>A</mi><mi>C</mi></math>";
    test_braille("Nemeth", expr, "⠠⠡⠀⠠⠁⠠⠃⠀⠨⠅⠀⠠⠁⠠⠉")?;
    let expr = "<math><mo>(</mo><mo>∴</mo><mi>x</mi><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠠⠡⠀⠭⠾")?;
    return Ok(());
}

#[test]
fn accented_letters_in_words() -> Result<()> {
    // Any accent is ⠈ before the letter, and the capital indicator is before that: "č" and "š" are like "é", and "Č" is like "É".
    let expr = r#"<math><mtext>Čebyšev</mtext></math>"#;
    test_braille("Nemeth", expr, "⠠⠈⠉⠑⠃⠽⠈⠎⠑⠧")?;
    let expr = r#"<math><mtext>é</mtext></math>"#;
    test_braille("Nemeth", expr, "⠈⠑")?;
    return Ok(());
}

#[test]
fn letters_with_two_accents_or_a_stroke() -> Result<()> {
    // There is only one ⠈ for a letter with two accents (Vietnamese "ấ"). A stroke ("ł") is the same as an accent, as it is for "ø".
    let expr = r#"<math><mtext>ất</mtext></math>"#;
    test_braille("Nemeth", expr, "⠈⠁⠞")?;
    let expr = r#"<math><mtext>Łódź</mtext></math>"#;
    test_braille("Nemeth", expr, "⠠⠈⠇⠈⠕⠙⠈⠵")?;
    return Ok(());
}

#[test]
fn bold_word_7_3_2() -> Result<()> {
    // 7.3.2: one typeform indicator before a word, and no English-letter indicators. A single letter in text is a letter (7.2.1).
    let expr = r#"<math><mtext mathvariant="bold">if&#xA0;</mtext><mi>x</mi><mo>&gt;</mo><mn>0</mn></math>"#;
    test_braille("Nemeth", expr, "⠸⠊⠋⠀⠭⠀⠨⠂⠀⠼⠴")?;
    let expr = r#"<math><mtext mathvariant="bold">v</mtext></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠧")?;
    return Ok(());
}

#[test]
fn bold_phrase_inside_text_7_3_4() -> Result<()> {
    // 7.3.4: two or more bold words are between opening and closing indicators. The words around them are regular type.
    let expr = r#"<math><mtext>the 𝐧𝐮𝐥𝐥 𝐯𝐞𝐜𝐭𝐨𝐫 is</mtext></math>"#;
    test_braille("Nemeth", expr, "⠞⠓⠑⠀⠠⠄⠸⠀⠝⠥⠇⠇⠀⠧⠑⠉⠞⠕⠗⠀⠸⠠⠄⠀⠊⠎")?;
    return Ok(());
}

#[test]
fn italic_phrase_from_katex() -> Result<()> {
    // KaTeX splits "\textit{pieces per person}" at the spaces. It is still one phrase.
    let expr = r#"<math><semantics><mrow><mtext mathvariant="italic">pieces</mtext><mtext>&#xA0;</mtext>
        <mtext mathvariant="italic">per</mtext><mtext>&#xA0;</mtext><mtext mathvariant="italic">person</mtext></mrow>
        <annotation encoding="application/x-tex">\textit{pieces per person}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠄⠨⠀⠏⠊⠑⠉⠑⠎⠀⠏⠑⠗⠀⠏⠑⠗⠎⠕⠝⠀⠨⠠⠄")?;
    return Ok(());
}

#[test]
fn hyphenated_word_changes_typeform_7_3_3() -> Result<()> {
    // 7.3.3: a change to regular type after the hyphen needs the terminator before it; a change to bold needs only the indicator.
    let expr = r#"<math><mtext>𝐧𝐨𝐧-zero</mtext></math>"#;
    test_braille("Nemeth", expr, "⠸⠝⠕⠝⠠⠄⠤⠵⠑⠗⠕")?;
    let expr = r#"<math><mtext>non-𝐳𝐞𝐫𝐨</mtext></math>"#;
    test_braille("Nemeth", expr, "⠝⠕⠝⠤⠸⠵⠑⠗⠕")?;
    return Ok(());
}

#[test]
fn bold_digit_chars_with_decimal_point_7_2_2() -> Result<()> {
    // Temml writes "\mathbf{4.5}" with bold digit characters. The decimal point doesn't end the typeform.
    let expr = r#"<math><mn>𝟒.𝟓</mn></math>"#;
    test_braille("Nemeth", expr, "⠸⠼⠲⠨⠢")?;
    return Ok(());
}

#[test]
fn bold_letters_in_one_mi_7_2_1() -> Result<()> {
    // 7.2.1: each letter has its own typeform indicator. MathJax puts the letters of "\mathbf{AB}" in one mi (6-12).
    let expr = r#"<math><mi mathvariant="bold">AB</mi></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠠⠁⠸⠰⠠⠃")?;
    return Ok(());
}

#[test]
fn bold_italic_plus() -> Result<()> {
    // KaTeX makes the "+" of "\boldsymbol{a+b}" bold italic. Signs only have a boldface form (7.5.1).
    let expr = r#"<math><mi>a</mi><mo mathvariant="bold-italic">+</mo><mi>b</mi></math>"#;
    test_braille("Nemeth", expr, "⠁⠸⠬⠃")?;
    return Ok(());
}

#[test]
fn explicit_italic_letter_7_2_1() -> Result<()> {
    // 7.4.3: the default italic of an mi isn't indicated, but one that someone asked for is (MathJax's "\mathit{t}+x").
    let expr = r#"<math><mi mathvariant="italic">t</mi><mo>+</mo><mi>x</mi></math>"#;
    test_braille("Nemeth", expr, "⠨⠰⠞⠬⠭")?;
    let expr = r#"<math><mtext mathvariant="italic">t</mtext></math>"#;
    test_braille("Nemeth", expr, "⠨⠰⠞")?;
    return Ok(());
}

#[test]
fn italic_math_alphanumerics_7_4_3() -> Result<()> {
    // 7.4.3: italic is indicated only if it distinguishes letters. It does if "𝑥" is used with a plain "x",
    //   but not if all of the letters are italic characters.
    let expr = "<math><mi>𝑥</mi><mo>+</mo><mi>x</mi></math>";
    test_braille("Nemeth", expr, "⠨⠰⠭⠬⠭")?;
    let expr = "<math><mi>𝑥</mi><mo>+</mo><mi>𝑦</mi></math>";
    test_braille("Nemeth", expr, "⠭⠬⠽")?;
    return Ok(());
}

#[test]
fn italic_name_with_several_letters_7_4_3() -> Result<()> {
    // Names are usually set in italic, so the italic of an mi with several letters isn't indicated (Nemeth 2022 Example 8-9
    //   and Example 11-25 of the NFB lessons, "P(A and B)"). It is for a word in an mtext (Example 7-13).
    let expr = r#"<math><msub><mi>ε</mi><mi mathvariant="italic">mach</mi></msub></math>"#;
    test_braille("Nemeth", expr, "⠨⠑⠰⠍⠁⠉⠓")?;
    let expr = "<math><msub><mi>ε</mi><mi>𝑚𝑎𝑐ℎ</mi></msub></math>";
    test_braille("Nemeth", expr, "⠨⠑⠰⠍⠁⠉⠓")?;
    let expr = r#"<math><mi>P</mi><mo>(</mo><mi>A</mi><mtext>&#xA0;</mtext><mi mathvariant="italic">and</mi><mtext>&#xA0;</mtext>
        <mi>B</mi><mo>)</mo></math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠷⠠⠁⠀⠁⠝⠙⠀⠰⠠⠃⠾")?;
    let expr = r#"<math><mi>P</mi><mo>(</mo><mi>A</mi><mtext mathvariant="italic">&#xA0;and&#xA0;</mtext><mi>B</mi><mo>)</mo></math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠷⠠⠁⠀⠨⠁⠝⠙⠀⠰⠠⠃⠾")?;
    return Ok(());
}

#[test]
fn bold_expression_7_3_5() -> Result<()> {
    // 7.3.5: a bold expression with numbers and symbols has opening and closing indicators, and its parts don't have any.
    let expr = r#"<math><mn mathvariant="bold">2</mn><mo mathvariant="bold">+</mo><mn mathvariant="bold">3</mn></math>"#;
    test_braille("Nemeth", expr, "⠠⠄⠸⠀⠼⠆⠬⠒⠀⠸⠠⠄")?;
    let expr = r#"<math><mtext mathvariant="bold">59%</mtext></math>"#;
    test_braille("Nemeth", expr, "⠠⠄⠸⠀⠼⠢⠔⠈⠴⠀⠸⠠⠄")?;
    return Ok(());
}

#[test]
fn bold_letters_in_expression_7_2_1() -> Result<()> {
    // Bold letters are probably vectors, so they have their own indicators (7.2.1, 7.5.2), even if the sign is bold too.
    let expr = r#"<math><mi mathvariant="bold">a</mi><mo mathvariant="bold">+</mo><mi mathvariant="bold">b</mi></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠁⠸⠬⠸⠰⠃")?;
    return Ok(());
}

#[test]
fn bar_or_equals_with_union_and_logical_signs_21_10() -> Result<()> {
    // 20.5, 21.9, 21.10, NFB lessons 5.8.5, 5.8.6, 5.8.9: with a bar or an equals sign over or under them, ∪, ∧, and ∨ are
    // comparison signs. They are spaced, and the signs are written from top to bottom without modifier indicators.
    let expr = "<math><mi>A</mi><munder><mo>∪</mo><mo>¯</mo></munder><mi>B</mi></math>";
    test_braille("Nemeth", expr, "⠠⠁⠀⠨⠬⠱⠀⠠⠃")?;
    let expr = "<math><mo>{</mo><mi>A</mi><mo>}</mo><munder><mo>∧</mo><mo>=</mo></munder><mi>K</mi></math>";
    test_braille("Nemeth", expr, "⠨⠷⠠⠁⠨⠾⠀⠈⠩⠨⠅⠀⠠⠅")?;
    let expr = "<math><mi>P</mi><mo>(</mo><mi>E</mi><munder><mo>∨</mo><mo>¯</mo></munder><mi>F</mi><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠠⠏⠷⠠⠑⠀⠈⠬⠱⠀⠠⠋⠾")?;
    return Ok(());
}

#[test]
fn bar_and_equals_with_logical_sign_21_9() -> Result<()> {
    // Rule 21 list: "equals sign over and bar under logical sum" is ⠨⠅⠈⠬⠱, written as a munderover or as nested elements.
    let expr = "<math><mi>p</mi><munderover><mo>∨</mo><mo>¯</mo><mo>=</mo></munderover><mi>q</mi></math>";
    test_braille("Nemeth", expr, "⠏⠀⠨⠅⠈⠬⠱⠀⠟")?;
    let expr = "<math><mi>p</mi><mover><munder><mo>∨</mo><mo>¯</mo></munder><mo>=</mo></mover><mi>q</mi></math>";
    test_braille("Nemeth", expr, "⠏⠀⠨⠅⠈⠬⠱⠀⠟")?;
    return Ok(());
}

#[test]
fn bar_or_equals_with_inclusion_21_9() -> Result<()> {
    // NFB lesson 5.8.2: a bar or an equals sign over an inclusion sign is part of one comparison sign, not a modifier.
    let expr = "<math><mi>C</mi><mover><mo>⊂</mo><mo>¯</mo></mover><msup><mi>B</mi><mo>′</mo></msup></math>";
    test_braille("Nemeth", expr, "⠠⠉⠀⠱⠸⠐⠅⠀⠠⠃⠄")?;
    let expr = "<math><mi>C</mi><mover><mo>⊂</mo><mo>=</mo></mover><msup><mi>B</mi><mo>′</mo></msup></math>";
    test_braille("Nemeth", expr, "⠠⠉⠀⠨⠅⠸⠐⠅⠀⠠⠃⠄")?;
    return Ok(());
}

#[test]
fn menclose_bar_under_union_21_23() -> Result<()> {
    // 21.10, 21-23: ∪ with a bar under it is a comparison sign. A menclose with a line on the bottom is the same as a munder.
    let expr = "<math><mi>a</mi><menclose notation='bottom'><mo>∪</mo></menclose><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠀⠨⠬⠱⠀⠃")?;
    test_braille("Nemeth", "<math><menclose notation='bottom'><mo>∪</mo></menclose></math>", "⠨⠬⠱")?;
    return Ok(());
}

#[test]
fn enclosed_list_with_boxed_omission() -> Result<()> {
    // Rule 10: an omission can be an item in an enclosed list, so "x" doesn't get an English-letter indicator.
    // It doesn't matter whether the omission is "?", an underlined "?", or a boxed "?" (11-5).
    test_braille("Nemeth", "<math><mo>(</mo><mo>?</mo><mo>,</mo><mi>x</mi><mo>)</mo></math>", "⠷⠿⠠⠀⠭⠾")?;
    let expr = "<math><mo>(</mo><menclose notation='bottom'><mo>?</mo></menclose><mo>,</mo><mi>x</mi><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠿⠠⠀⠭⠾")?;
    let expr = "<math><mo>(</mo><menclose notation='box'><mo>?</mo></menclose><mo>,</mo><mi>x</mi><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠿⠠⠀⠭⠾")?;
    return Ok(());
}

#[test]
fn characters_with_bar_or_equals_21_10() -> Result<()> {
    // NFB lessons 5.8.5 and 5.8.6: a single character for "∧" or "∨" with a bar or an equals sign over or under it is a spaced
    // comparison sign, the same as when it is written with a munder or mover.
    let expr = "<math><mo>{</mo><mi>A</mi><mo>}</mo><mo>⩠</mo><mi>K</mi></math>";
    test_braille("Nemeth", expr, "⠨⠷⠠⠁⠨⠾⠀⠈⠩⠨⠅⠀⠠⠅")?;
    let expr = "<math><mi>A</mi><mi>B</mi><mi>C</mi><mo>⊽</mo><mi>D</mi></math>";
    test_braille("Nemeth", expr, "⠠⠁⠠⠃⠠⠉⠀⠱⠈⠬⠀⠠⠙")?;
    let expr = "<math><mi>p</mi><mo>⩟</mo><mi>q</mi></math>";
    test_braille("Nemeth", expr, "⠏⠀⠈⠩⠱⠀⠟")?;
    return Ok(());
}

#[test]
fn small_less_than_over_equals_is_caret_15_73() -> Result<()> {
    // 15-73: "<" over "=" is a left-pointing caret. "≦" is still "less than" over "equals".
    let expr = "<math><mi>a</mi><mover><mo>=</mo><mo>&lt;</mo></mover><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠀⠐⠨⠅⠣⠰⠣⠻⠀⠃")?;
    let expr = "<math><mi>a</mi><mo>≦</mo><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠀⠐⠅⠨⠅⠀⠃")?;
    return Ok(());
}

#[test]
fn accented_greek_letters() -> Result<()> {
    // Like an accented Latin letter, an accented Greek letter has ⠈ for the accent. The accent is before the Greek-letter indicator,
    // the same as in the crossed lambda (Nemeth 2022 Example 23-5), because ⠨⠈ is the indicator for an alternative letter (6.1.5).
    test_braille("Nemeth", "<math><mtext>γων&#x3AF;α</mtext></math>", "⠨⠛⠨⠺⠨⠝⠈⠨⠊⠨⠁")?;
    test_braille("Nemeth", "<math><mtext>γωνι&#x301;α</mtext></math>", "⠨⠛⠨⠺⠨⠝⠈⠨⠊⠨⠁")?;   // with a combining accent
    test_braille("Nemeth", "<math><mi>&#x386;</mi><mo>+</mo><mi>ᾧ</mi></math>", "⠈⠨⠠⠁⠬⠈⠨⠺")?;
    test_braille("Nemeth", "<math><mi>ƛ</mi></math>", "⠈⠨⠇")?;
    // 6.1.5: the alternative form of beta isn't an accented letter
    test_braille("Nemeth", "<math><mi>ϐ</mi></math>", "⠨⠈⠃")?;
    return Ok(());
}

#[test]
fn crossed_d_and_h() -> Result<()> {
    // NFB lesson 13.1.2: "đQ = dU − đW" and "2πħv"
    let expr = "<math><mi>đ</mi><mi>Q</mi><mo>=</mo><mi>d</mi><mi>U</mi><mo>-</mo><mi>đ</mi><mi>W</mi></math>";
    test_braille("Nemeth", expr, "⠈⠫⠠⠟⠀⠨⠅⠀⠙⠠⠥⠤⠈⠫⠠⠺")?;
    let expr = "<math><mn>2</mn><mi>π</mi><mi>ħ</mi><mi>v</mi></math>";
    test_braille("Nemeth", expr, "⠼⠆⠨⠏⠈⠓⠧")?;
    return Ok(());
}

#[test]
fn dotless_i_and_j() -> Result<()> {
    // The dot is only missing to make room for the accent, so these are the same as "i" and "j" with a caret or an arrow over them.
    test_braille("Nemeth", r#"<math><mover accent="true"><mi>ı</mi><mo>^</mo></mover></math>"#, "⠐⠊⠣⠸⠣⠻")?;
    test_braille("Nemeth", r#"<math><mover accent="true"><mi>i</mi><mo>^</mo></mover></math>"#, "⠐⠊⠣⠸⠣⠻")?;
    test_braille("Nemeth", r#"<math><mover accent="true"><mi>ȷ</mi><mo>→</mo></mover></math>"#, "⠐⠚⠣⠫⠕⠻")?;
    return Ok(());
}

#[test]
fn ligatures_and_other_letters() -> Result<()> {
    // The Nemeth books don't cover these letters. They are written with the letters that usually replace them ("Strasse").
    test_braille("Nemeth", "<math><mtext>Straße</mtext></math>", "⠠⠎⠞⠗⠁⠎⠎⠑")?;
    test_braille("Nemeth", "<math><mtext>Cæsar</mtext></math>", "⠠⠉⠁⠑⠎⠁⠗")?;
    test_braille("Nemeth", "<math><mtext>œuvre</mtext></math>", "⠕⠑⠥⠧⠗⠑")?;
    test_braille("Nemeth", "<math><mtext>Þór</mtext></math>", "⠠⠞⠓⠈⠕⠗")?;
    return Ok(());
}

#[test]
fn unit_in_reaction() -> Result<()> {
    // The unit in a reaction has a space before it as it does everywhere else; it isn't the elements "Me" and "V".
    let expr = "<math><mmultiscripts><mi>Po</mi><mprescripts/><mn>84</mn><mn>215</mn></mmultiscripts><mo>→</mo>
        <mmultiscripts><mi>Pb</mi><mprescripts/><mn>82</mn><mn>211</mn></mmultiscripts><mo>+</mo>
        <mmultiscripts><mi>He</mi><mprescripts/><mn>2</mn><mn>4</mn></mmultiscripts><mo>+</mo><mn>7.4</mn><mi>MeV</mi></math>";
    test_braille("Nemeth", expr, "⠰⠦⠲⠘⠆⠂⠢⠐⠠⠏⠕⠀⠫⠕⠀⠰⠦⠆⠘⠆⠂⠂⠐⠠⠏⠃⠬⠰⠆⠘⠲⠐⠠⠓⠑⠬⠶⠨⠲⠀⠠⠍⠑⠠⠧")?;
    return Ok(());
}
