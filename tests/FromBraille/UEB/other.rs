// These tests have the braille and MathML of the tests with the same names in tests/braille/UEB/other.rs.
// `tests/from_braille_expected.rs` checks that they stay the same.
// Never change the MathML to what the parser gives. If braille can't show a difference, put an
// `// equivalent:` comment with the reason before the MathML.
#![allow(non_snake_case)]

use crate::common::*;
use anyhow::Result;

#[test]
fn overscript_grouping_aph_5_4_8() -> Result<()> {
    let expr = "<math> <mover> <mi>MN</mi> <mo>↔</mo> </mover> </math>";
    test_from_braille("UEB", expr, "⠰⠰⠣⠠⠠⠍⠝⠜⠨⠔⠳⠺⠗⠕")?;
    return Ok(());
}

#[test]
fn word_symbol_aph_6_7_5() -> Result<()> {
    let expr = "<math><mn>4</mn><mo>+</mo><mn>5</mn><mo>≟</mo><mn>12</mn></math>";
    test_from_braille("UEB", expr, "⠼⠙⠐⠖⠼⠑⠀⠰⠰⠦⠻⠐⠶⠀⠼⠁⠃")?;
    Ok(())
}

#[test]
fn blank_aph_7_1_ex5() -> Result<()> {
    // equivalent: the _ is an mo in the output test. Braille has the same cells for an mi, as in omission_3_6_2.
    let expr = "<math><mn>3</mn><mo>:</mo><mn>15</mn> <mo>::</mo> <mn>60</mn><mo>:</mo><mi>_</mi></math>";
    test_from_braille("UEB", expr, "⠼⠉⠒⠼⠁⠑⠀⠒⠒⠀⠼⠋⠚⠒⠨⠤")?;
    return Ok(());
}

#[test]
fn word_symbol_aph_10_3_11() -> Result<()> {
    let expr = "<math> <mi>p</mi> <mo>⊻</mo> <mi>q</mi> </math>";
    test_from_braille("UEB", expr, "⠰⠰⠏⠈⠖⠠⠱⠟")?;
    return Ok(());
}

#[test]
fn number_space_before() -> Result<()> {
    let expr = "<math><mtext>&#xA0;</mtext><mn>2</mn></math>";
    test_from_braille("UEB", expr, "⠀⠼⠃")?;
    return Ok(());
}

#[test]
fn number_space_after() -> Result<()> {
    let expr = "<math><mn>2</mn><mtext>&#xA0;</mtext></math>";
    test_from_braille("UEB", expr, "⠼⠃⠀")?;
    return Ok(());
}

#[test]
fn number_space_before_and_after() -> Result<()> {
    let expr = "<math><mtext>&#xA0;</mtext><mn>2</mn><mtext>&#xA0;</mtext></math>";
    test_from_braille("UEB", expr, "⠀⠼⠃⠀")?;
    return Ok(());
}

#[test]
fn not_number_space_blocks() -> Result<()> {
    let expr = "<math><mn>123</mn><mtext>&nbsp;&#x2063;</mtext><mn>456</mn></math>";
    test_from_braille("UEB", expr, "⠼⠁⠃⠉⠀⠼⠙⠑⠋")?;
    return Ok(());
}

#[test]
fn dot_above_bug_204() -> Result<()> {
    let expr = "<math> <mn>0.</mn> <mover> <mn>6</mn> <mo>&middot;</mo> </mover> </math>";
    test_from_braille("UEB", expr, "⠼⠚⠲⠣⠼⠋⠜⠘⠲")?;
    return Ok(());
}

#[test]
fn tilde_prefix_bug_244() -> Result<()> {
    let expr = "<math> <mo>~</mo> <mi>p</mi> </math>";
    test_from_braille("UEB", expr, "⠈⠔⠏")?;
    Ok(())
}

#[test]
fn double_tilde_prefix_bug_244() -> Result<()> {
    let expr = "<math> <mo>~~</mo> <mi>p</mi> </math>";
    test_from_braille("UEB", expr, "⠈⠔⠈⠔⠏")?;
    Ok(())
}

#[test]
fn space_hack_between_digits() -> Result<()> {
    // equivalent: the output test also has an invisible separator in the space. Braille shows just the space.
    let expr = "<math><mn>1</mn><mtext>&#xA0;</mtext><mn>3</mn><mtext>&#xA0;</mtext><mn>5</mn></math>";
    test_from_braille("UEB", expr, "⠼⠁⠀⠼⠉⠀⠼⠑")?;
    return Ok(());
}

#[test]
fn space_hack_around_operator() -> Result<()> {
    // equivalent: the output test has spaces around the =. Braille always has them.
    let expr = "<math><mi>y</mi><mo>=</mo><mn>5</mn></math>";
    test_from_braille("UEB", expr, "⠰⠽⠀⠐⠶⠀⠼⠑")?;
    return Ok(());
}

#[test]
fn forced_g1_symbol_mode() -> Result<()> {
    let expr = "<math><mo>∫</mo><mn>3</mn><msup><mi>x</mi><mn>2</mn></msup><mi>d</mi><mi>x</mi></math>";
    test_from_braille("UEB", expr, "⠰⠮⠼⠉⠭⠔⠼⠃⠰⠙⠭")?;
    Ok(())
}

#[test]
fn contractions_1() -> Result<()> {
    let expr = "<math>
        <mi>sech</mi><mo>&#x2061;</mo><mi>x</mi><mo>+</mo>
        <mi>cosh</mi><mo>&#x2061;</mo><mi>y</mi><mo>+</mo>
        <mi>arccos</mi><mo>&#x2061;</mo><mi>t</mi>
    </math>";
    test_from_braille("UEB", expr, "⠎⠑⠉⠓⠀⠭⠐⠖⠉⠕⠎⠓⠀⠽⠐⠖⠁⠗⠉⠉⠕⠎⠀⠰⠞")?;
    return Ok(());
}

#[test]
fn contractions_2() -> Result<()> {
    let expr = "<math><mi>ker</mi><mo>&#x2061;</mo><mi>h</mi></math>";
    test_from_braille("UEB", expr, "⠅⠑⠗⠀⠰⠓")?;
    return Ok(());
}

#[test]
fn contractions_3() -> Result<()> {
    let expr = "<math><mi>argument</mi><mo>&#x2061;</mo><mo>(</mo><mi>f</mi><mo>)</mo></math>";
    test_from_braille("UEB", expr, "⠜⠛⠥⠰⠞⠐⠣⠋⠐⠜")?;
    return Ok(());
}

#[test]
fn contractions_4() -> Result<()> {
    let expr = "<math><mtext>error&#xA0;function&#xA0;</mtext><mi>erf</mi></math>";
    test_from_braille("UEB", expr, "⠻⠗⠕⠗⠀⠋⠥⠝⠉⠰⠝⠀⠑⠗⠋")?;
    return Ok(());
}

#[test]
fn contractions_6() -> Result<()> {
    let expr = "<math>
        <mi>arctan</mi><mo>&#x2061;</mo><mi>x</mi><mo>+</mo>
        <mi>arcsin</mi><mo>&#x2061;</mo><mi>y</mi>
    </math>";
    // "arctan" and "arcsin" are abbreviations, so "ar" and "in" are not contracted.
    test_from_braille("UEB", expr, "⠁⠗⠉⠞⠁⠝⠀⠭⠐⠖⠁⠗⠉⠎⠊⠝⠀⠰⠽")?;
    return Ok(());
}

#[test]
fn contractions_5() -> Result<()> {
    let expr = "<math><mi>Real</mi><mo>(</mo><mi>z</mi><mo>)</mo></math>";
    test_from_braille("UEB", expr, "⠠⠗⠂⠇⠐⠣⠵⠐⠜")?;
    Ok(())
}

#[test]
fn caps_bug_279() -> Result<()> {
    let expr = "<math><mfrac><mrow><mi>A</mi><mi>B</mi></mrow><mi>B</mi></mfrac></math>";
    test_from_braille("UEB", expr, "⠰⠰⠷⠠⠠⠁⠃⠨⠌⠠⠃⠾")?;
    Ok(())
}

#[test]
fn caps_bug_295() -> Result<()> {
    let expr = "<math><mi>P</mi><mo>⁢</mo><mi>Q</mi><mo>+</mo> <mi>Q</mi><mo>⁢</mo><mi>R</mi><mo>=</mo> <mi>R</mi><mo>⁢</mo><mi>S</mi><mo>+</mo> <mi>Q</mi><mo>⁢</mo><mi>R</mi></math>";
    test_from_braille("UEB", expr, "⠠⠠⠠⠏⠟⠐⠖⠟⠗⠀⠐⠶⠀⠗⠎⠐⠖⠟⠗⠠⠄")?;
    Ok(())
}

#[test]
fn unicode_superscript_chars_in_and_out_of_script_position() -> Result<()> {
    // equivalent: the output test has a Unicode superscript character. Braille has the same cells for an msup.
    let expr = "<math><msup><mi>x</mi><mn>1</mn></msup></math>";
    test_from_braille("UEB", expr, "⠭⠰⠔⠼⠁")?;
    // equivalent: the output test has a Unicode superscript character. Braille has the same cells for an msup.
    let expr = "<math><msup><mi>x</mi><mn>1</mn></msup></math>";
    test_from_braille("UEB", expr, "⠭⠰⠔⠼⠁")?;
    // equivalent: the output test has a Unicode superscript character. Braille has the same cells for an msup.
    let expr = "<math><msup><mi>x</mi><mo>+</mo></msup></math>";
    test_from_braille("UEB", expr, "⠭⠰⠔⠐⠖")?;
    // equivalent: the output test has a Unicode superscript character. Braille has the same cells for an msup.
    let expr = "<math><msup><mi>x</mi><mo>+</mo></msup></math>";
    test_from_braille("UEB", expr, "⠭⠰⠔⠐⠖")?;
    return Ok(());
}

#[test]
fn unicode_subscript_chars_in_and_out_of_script_position() -> Result<()> {
    // equivalent: the output test has a Unicode subscript character. Braille has the same cells for an msub.
    let expr = "<math><msub><mi>x</mi><mn>1</mn></msub></math>";
    test_from_braille("UEB", expr, "⠭⠰⠢⠼⠁")?;
    // equivalent: the output test has a Unicode subscript character. Braille has the same cells for an msub.
    let expr = "<math><msub><mi>x</mi><mn>1</mn></msub></math>";
    test_from_braille("UEB", expr, "⠭⠰⠢⠼⠁")?;
    // equivalent: the output test has a Unicode subscript character. Braille has the same cells for an msub.
    let expr = "<math><msub><mi>x</mi><mo>+</mo></msub></math>";
    test_from_braille("UEB", expr, "⠭⠰⠢⠐⠖")?;
    // equivalent: the output test has a Unicode subscript character. Braille has the same cells for an msub.
    let expr = "<math><msub><mi>x</mi><mo>+</mo></msub></math>";
    test_from_braille("UEB", expr, "⠭⠰⠢⠐⠖")?;
    return Ok(());
}

#[test]
fn ueb_no_italic_typeform_for_math_letters() -> Result<()> {
    // UEB omits italic typeform for math letters (GTM 1.5); Greek uses ⠨ via G only.
    // Plain, mathvariant italic, and Mathematical Italic x should match (no italic ⠨).
    let plain = "<math><mi>x</mi></math>";
    let attr_italic = "<math><mi mathvariant='italic'>x</mi></math>";
    let plane1_italic = "<math><mi>𝑥</mi></math>";
    test_from_braille("UEB", plain, "⠰⠭")?;
    test_from_braille("UEB", attr_italic, "⠰⠭")?;
    test_from_braille("UEB", plane1_italic, "⠰⠭")?;

    // Greek letter indicator (same cell as italic typeform) still used for α
    test_from_braille("UEB", "<math><mi>α</mi></math>", "⠨⠁")?;

    // Bold-italic keeps bold ⠘, not italic typeform
    test_from_braille("UEB", "<math><mi mathvariant='bold-italic'>x</mi></math>", "⠘⠆⠰⠭")?;
    test_from_braille("UEB", "<math><mi>𝒙</mi></math>", "⠘⠆⠰⠭")?;
    return Ok(());
}

#[test]
fn ueb_space_because_and_qed() -> Result<()> {
    // ∵ and ∎ are spaced like ∴ (GTM 11 miscellaneous; same mo AddSpaces path as 1.7.9).
    test_from_braille("UEB", "<math><mo>∵</mo><mi>x</mi><mo>=</mo><mn>1</mn></math>", "⠈⠌⠀⠰⠭⠀⠐⠶⠀⠼⠁")?;
    test_from_braille("UEB", "<math><mi>x</mi><mo>=</mo><mn>1</mn><mo>∎</mo></math>", "⠰⠭⠀⠐⠶⠀⠼⠁⠀⠸⠫⠼⠙⠱")?;
    return Ok(());
}

#[test]
fn ueb_math_typeform_not_part_of_word() -> Result<()> {
    // Double-struck/script/fraktur letters are math alphabets, not part of an English
    // letters-sequence, so a following whole word still takes its contraction (time → ⠐⠞).
    test_from_braille("UEB", "<math><mi mathvariant='double-struck'>R</mi><mtext>time</mtext></math>", "⠈⠆⠠⠗⠐⠞")?;
    // equivalent: a fraktur R in the output test. ℝ has the same cells, because fraktur and double-struck letters both have ⠈ by default.
    test_from_braille("UEB", "<math><mi>ℝ</mi></math>", "⠈⠆⠰⠠⠗")?;
    return Ok(());
}

#[test]
fn ueb_italic_typeform_for_digits() -> Result<()> {
    // UEB uses italic typeform for digits (GTM 2.7 emphasis of numeric material).
    test_from_braille("UEB", "<math><mn mathvariant='italic'>3</mn></math>", "⠨⠆⠼⠉")?;
    test_from_braille("UEB", "<math><mn mathvariant='italic'>.3</mn></math>", "⠨⠂⠼⠲⠉")?;
    return Ok(());
}

#[test]
fn undefined_bmp_char_is_four_hex_digits() -> Result<()> {
    // ◇ (U+25C7) is not a UEB symbol. Spell it as \x25c7: four hex digits, no quotes.
    // c needs a grade-1 indicator so it is not read as a digit.
    let expr = "<math><mo>◇</mo></math>";
    test_from_braille("UEB", expr, "⠸⠡⠭⠼⠃⠑⠰⠉⠼⠛")?;
    Ok(())
}

#[test]
fn undefined_astral_char_is_six_hex_digits() -> Result<()> {
    // 😀 (U+1F600) is above U+FFFF, so it is \y01f600: six hex digits. f needs a grade-1 indicator after the digits.
    let expr = "<math><mi>x</mi><mo>😀</mo><mi>y</mi></math>";
    test_from_braille("UEB", expr, "⠭⠸⠡⠽⠼⠚⠁⠰⠋⠼⠋⠚⠚⠽")?;
    return Ok(());
}

#[test]
fn polygon_shapes() -> Result<()> {
    // White polygons use the shape indicator; black polygons use the filled indicator.
    // Horizontal black hexagon adds ⠈ so it is not the same cells as the regular black hexagon.
    test_from_braille("UEB", "<math><mo>○</mo></math>", "⠰⠫⠿⠱")?;
    test_from_braille("UEB", "<math><mo>●</mo></math>", "⠸⠫⠿⠱")?;
    test_from_braille("UEB", "<math><mo>⬠</mo></math>", "⠰⠫⠼⠑⠱")?; // U+2B20
    test_from_braille("UEB", "<math><mo>⬟</mo></math>", "⠸⠫⠼⠑⠱")?; // U+2B1F
    test_from_braille("UEB", "<math><mo>⬢</mo></math>", "⠸⠫⠼⠋⠱")?; // U+2B22
    test_from_braille("UEB", "<math><mo>⬣</mo></math>", "⠸⠫⠈⠼⠋⠱")?; // U+2B23
    test_from_braille("UEB", "<math><mo>⯄</mo></math>", "⠰⠫⠼⠓⠱")?; // U+2BC4
    test_from_braille("UEB", "<math><mo>⯃</mo></math>", "⠸⠫⠼⠓⠱")?; // U+2BC3
    Ok(())
}

#[test]
fn multiple_lines() -> Result<()> {
    let expr = "<math><mtable><mtr><mtd><mi>x</mi></mtd><mtd><mrow><mo>=</mo><mi>f</mi><mo>(</mo><mi>t</mi><mo>)</mo></mrow></mtd></mtr><mtr><mtd><mi>y</mi></mtd><mtd><mrow><mo>=</mo><mi>g</mi><mo>(</mo><mi>t</mi><mo>)</mo></mrow></mtd></mtr></mtable></math>";
    test_from_braille("UEB", expr, "⠰⠭⠀⠐⠶⠀⠋⠐⠣⠞⠐⠜⠸⠀⠰⠽⠀⠐⠶⠀⠛⠐⠣⠞⠐⠜⠸⠀")?;
    // other braille: without the line indicator after the last line.
    test_from_braille("UEB", expr, "⠰⠭⠀⠐⠶⠀⠋⠐⠣⠞⠐⠜⠸⠀⠰⠽⠀⠐⠶⠀⠛⠐⠣⠞⠐⠜")?;
    return Ok(());
}

#[test]
fn italic_h_planck() -> Result<()> {
    // LaTeX writes an italic h as U+210E (ℎ), not in the 𝑎-𝑧 block
    let expr = "<math><mi>ℎ</mi><mo>=</mo><mi>𝑔</mi></math>";
    test_from_braille("UEB", expr, "⠰⠓⠀⠐⠶⠀⠰⠛")?;
    return Ok(());
}

#[test]
fn script_letters_outside_the_alphabet_block() -> Result<()> {
    // These are not in the 𝒜-𝒵 and 𝒶-𝓏 blocks, so each has its own entry.
    // equivalent: ℋ in the output test. ℍ has the same cells, because script and double-struck letters both have ⠈ by default.
    test_from_braille("UEB", "<math><mi>ℍ</mi></math>", "⠈⠆⠰⠠⠓")?;
    test_from_braille("UEB", "<math><mi>ℊ</mi></math>", "⠈⠆⠰⠛")?;
    test_from_braille("UEB", "<math><mi>ℬ</mi></math>", "⠈⠆⠰⠠⠃")?;
    test_from_braille("UEB", "<math><mi>ℐ</mi></math>", "⠈⠆⠠⠊")?;
    return Ok(());
}

#[test]
fn double_struck_greek() -> Result<()> {
    // Unicode has these four double-struck Greek letters.
    test_from_braille("UEB", "<math><mi>ℽ</mi></math>", "⠈⠆⠨⠛")?;
    test_from_braille("UEB", "<math><mi>ℼ</mi></math>", "⠈⠆⠨⠏")?;
    test_from_braille("UEB", "<math><mi>ℾ</mi></math>", "⠈⠆⠠⠨⠛")?;
    test_from_braille("UEB", "<math><mi>ℿ</mi></math>", "⠈⠆⠠⠨⠏")?;
    return Ok(());
}

#[test]
fn styled_nabla() -> Result<()> {
    // ∇ is ⠘⠙ (GTM 11). A bold one has the bold symbol indicator first; italic is not shown.
    test_from_braille("UEB", "<math><mo>𝛻</mo></math>", "⠘⠙")?;
    // input only: the output test has this braille in a loop, which `from_braille_expected.rs` can't read. It is for 𝛁 and also
    // for 𝜵, 𝝯, and 𝞩, because UEB does not show the italic or the sans-serif.
    test_from_braille("UEB", "<math><mo>𝛁</mo></math>", "⠘⠆⠘⠙")?;
    return Ok(());
}

#[test]
fn styled_theta_and_kappa_symbols() -> Result<()> {
    // Bold italic ϑ and ϰ were swapped, and capital ϴ was a sigma.
    // UEB does not show that these are the variant forms of the letters.
    // equivalent: 𝝑 in the output test
    test_from_braille("UEB", "<math><mi>𝜽</mi></math>", "⠘⠆⠨⠹")?;
    // equivalent: 𝝒 in the output test
    test_from_braille("UEB", "<math><mi>𝜿</mi></math>", "⠘⠆⠨⠅")?;
    // equivalent: 𝚹 in the output test
    test_from_braille("UEB", "<math><mi>𝚯</mi></math>", "⠘⠆⠠⠨⠹")?;
    // equivalent: 𝛳 in the output test
    test_from_braille("UEB", "<math><mi>Θ</mi></math>", "⠠⠨⠹")?;
    return Ok(());
}

#[test]
fn no_concat_indicator_in_mo() -> Result<()> {
    // Rules with 'tc:' end in an internal character (U+F8FF) that must not reach the braille.
    // equivalent: ⨯ in the output test. × has the same cells, and it is more usual.
    test_from_braille("UEB", "<math><mi>x</mi><mo>×</mo><mi>y</mi></math>", "⠭⠐⠦⠽")?;
    return Ok(());
}

#[test]
fn fraction_without_grade1_indicators() -> Result<()> {
    // Without ⠰, ⠷ is "of" and ⠾ is "with". With a fraction line between them, they are still a fraction.
    // input only: MathCAT writes ⠰⠰ before the expression.
    let expr = "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>";
    test_from_braille("UEB", expr, "⠷⠁⠨⠌⠃⠾")?;
    return Ok(());
}

#[test]
fn script_group_without_grade1_indicator() -> Result<()> {
    // After a level indicator, ⠣ can't be "gh", so it starts a group even with no ⠰ before it.
    // input only: MathCAT writes ⠰⠰ before the expression.
    let expr = "<math><msup><mi>x</mi><mrow><mi>n</mi><mo>+</mo><mn>1</mn></mrow></msup></math>";
    test_from_braille("UEB", expr, "⠭⠔⠣⠝⠐⠖⠼⠁⠜")?;
    return Ok(());
}

#[test]
fn comma_with_no_blank_after_it() -> Result<()> {
    // ⠂ between two letters is "ea", but two letters and ⠂ that are all that is in parentheses are a pair, also if they spell a word.
    // input only: MathCAT writes a blank after the comma.
    let expr = "<math><mi>gcd</mi><mo>&#x2061;</mo><mrow><mo>(</mo><mrow><mi>m</mi><mo>,</mo><mi>n</mi></mrow><mo>)</mo></mrow></math>";
    test_from_braille("UEB", expr, "⠛⠉⠙⠐⠣⠍⠂⠝⠐⠜")?;
    return Ok(());
}

#[test]
fn one_cell_quotation_marks() -> Result<()> {
    // input only: RUEB 7.6. ⠦ at the start of a word is an opening quotation mark, not a question mark, and ⠴ closes it.
    let expr = "<math><mo>“</mo><mi>g</mi><mo>”</mo></math>";
    test_from_braille("UEB", expr, "⠦⠰⠛⠴")?;
    return Ok(());
}

#[test]
fn sin_contracted_before_number() -> Result<()> {
    // input only: GTM 9.3.3. ⠔ in ⠎⠔ is "in" of sin, not a superscript without its grade 1 indicator.
    let expr = "<math><mi>x</mi><mi>Sin</mi><mn>60</mn></math>";
    test_from_braille("UEB", expr, "⠭⠠⠎⠔⠼⠋⠚")?;
    // input only: GTM 9.3.1.
    let expr = "<math><mi>sin</mi><mn>2</mn><mi>β</mi></math>";
    test_from_braille("UEB", expr, "⠎⠔⠼⠃⠨⠃")?;
    return Ok(());
}

#[test]
fn quoted_single_letter_a() -> Result<()> {
    // input only: RUEB 5.7.1, the letters "a" to "g". After the one-cell quotation mark ⠦, ⠁ is the letter, not the word "a",
    // and needs no grade 1 indicator. (⠛ does: see one_cell_quotation_marks.)
    let expr = "<math><mo>“</mo><mi>a</mi><mo>”</mo></math>";
    test_from_braille("UEB", expr, "⠦⠁⠴")?;
    return Ok(());
}

#[test]
fn function_name_directly_before_number() -> Result<()> {
    // input only: GTM 9.3.1, Sin30. A function name directly followed by a number has no space. ⠔ in ⠎⠔ is "in" of Sin, not a
    // superscript without its grade 1 indicator.
    let expr = "<math><mi>Sin</mi><mn>30</mn></math>";
    test_from_braille("UEB", expr, "⠠⠎⠔⠼⠉⠚")?;
    return Ok(());
}
