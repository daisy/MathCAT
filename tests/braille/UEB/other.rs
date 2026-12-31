
// UEB tests for the basic mathml tags
// These are additional tests from other sources
// Those labeled with "aph_" come from the APH lessons:
//   https://uebmath.aphtech.org/
use crate::common::*;
use anyhow::Result;


// Extra tests targeted at special cases in MathCAT

#[test]
fn overscript_grouping_aph_5_4_8() -> Result<()> {
    // this test was added because #220 (failed to add grouping around overscript)
    let expr = "<math> <mover> <mi>MN</mi> <mo>↔</mo> </mover> </math>";
    test_braille("UEB", expr, "⠰⠰⠣⠠⠠⠍⠝⠜⠨⠔⠳⠺⠗⠕")?;
    return Ok(());

}

#[test]
fn word_symbol_aph_6_7_5() -> Result<()> {
    // this test was added because ≟ (U+225F) uses a 'G1 Word mode' char, so is different than others
    let expr = "<math><mn>4</mn><mo>+</mo><mn>5</mn><mo>≟</mo><mn>12</mn></math>";
    test_braille("UEB", expr, "⠼⠙⠐⠖⠼⠑⠀⠰⠰⠦⠻⠐⠶⠀⠼⠁⠃")?;
    return Ok(());

}

#[test]
fn blank_aph_7_1_ex5() -> Result<()> {
    // this test was added because #153 (both the blank and spaces around "::")
    let expr = "<math><mn>3</mn><mo>:</mo><mn>15</mn> <mo>::</mo> <mn>60</mn><mo>:</mo><mo>_</mo></math>";
    test_braille("UEB", expr, "⠼⠉⠒⠼⠁⠑⠀⠒⠒⠀⠼⠋⠚⠒⠨⠤")?;
    return Ok(());

}

#[test]
fn word_symbol_aph_10_3_11() -> Result<()> {
    // this test was added because ⊻ (U+22bb) uses a 'G1 Word mode' char, so is different than others
    let expr = "<math> <mi>p</mi> <mo>⊻</mo> <mi>q</mi> </math>";
    test_braille("UEB", expr, "⠰⠰⠏⠈⠖⠠⠱⠟")?;
    return Ok(());

}

// Extra tests targeted at special cases in MathCAT
#[test]
fn number_space_before() -> Result<()> {
    let expr = "<math><mtext>&#xA0;</mtext><mn>2</mn></math>";
    test_braille("UEB", expr, "⠀⠼⠃")?;
    return Ok(());

}

#[test]
fn number_space_after() -> Result<()> {
    let expr = "<math><mn>2</mn><mtext>&#xA0;</mtext></math>";
    test_braille("UEB", expr, "⠼⠃⠀")?;
    return Ok(());

}

#[test]
fn number_space_before_and_after() -> Result<()> {
    let expr = "<math><mtext>&#xA0;</mtext><mn>2</mn><mtext>&#xA0;</mtext></math>";
    test_braille("UEB", expr, "⠀⠼⠃⠀")?;
    return Ok(());

}

#[test]
fn not_number_space_blocks() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/144
    let expr = "<math><mn>123</mn><mtext>&nbsp;&#x2063;</mtext><mn>456</mn></math>";
    test_braille("UEB", expr, "⠼⠁⠃⠉⠀⠼⠙⠑⠋")?;
    return Ok(());

}

#[test]
fn dot_above_bug_204() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/204
    let expr = "<math> <mn>0.</mn> <mover> <mn>6</mn> <mo>&middot;</mo> </mover> </math>";
    test_braille("UEB", expr, "⠼⠚⠲⠣⠼⠋⠜⠘⠲")?;
    return Ok(());

}

#[test]
fn tilde_prefix_bug_244() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/244
    let expr = "<math> <mo>~</mo> <mi>p</mi> </math>";
    test_braille("UEB", expr, "⠈⠔⠏")?;
    return Ok(());

}


#[test]
fn double_tilde_prefix_bug_244() -> Result<()> {
    // This is a a MathJax encoding of a double tilde -- see test Nemeth::tilde_137_3_mathjax
    let expr = "<math> <mo>~~</mo> <mi>p</mi> </math>";
    test_braille("UEB", expr, "⠈⠔⠈⠔⠏")?;
    return Ok(());

}

#[test]
fn space_hack_between_digits() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/144
    let expr = "<math><mn>1</mn><mtext>&#x00a0;&#x2063;</mtext><mn>3</mn><mtext>&#x00a0;&#x2063;</mtext>
        <mn>5</mn></math>";
    test_braille("UEB", expr, "⠼⠁⠀⠼⠉⠀⠼⠑")?;
    return Ok(());

}

#[test]
fn space_hack_around_operator() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/144
    let expr = "<math><mi>y</mi><mtext>&#x00a0;&#x2063;</mtext><mo>=</mo><mtext>&#x00a0;&#x2063;</mtext>
        <mn>5</mn></math>";
    test_braille("UEB", expr, "⠰⠽⠀⠐⠶⠀⠼⠑")?;
    return Ok(());

}

#[test]
fn forced_g1_symbol_mode() -> Result<()> {
    // A forced G1 should not count against starting in G2 mode
    // This is issue #170 -- surprisingly not tested by other tests 
    let expr = "<math><mo>∫</mo><mn>3</mn><msup><mi>x</mi><mn>2</mn></msup><mi>d</mi><mi>x</mi></math>";
    test_braille("UEB", expr, "⠰⠮⠼⠉⠭⠔⠼⠃⠰⠙⠭")?;
    return Ok(());

}

// extra tests targeted at contractions based on function names
#[test]
fn contractions_1() -> Result<()> {
    let expr = "<math>
        <mi>sech</mi><mo>&#x2061;</mo><mi>x</mi><mo>+</mo>
        <mi>cosh</mi><mo>&#x2061;</mo><mi>y</mi><mo>+</mo>
        <mi>arccos</mi><mo>&#x2061;</mo><mi>t</mi>
    </math>";
    // Abbreviated function names are not contracted, including the "ch"/"sh"/"ar" groupsigns.
    test_braille("UEB", expr, "⠎⠑⠉⠓⠀⠭⠐⠖⠉⠕⠎⠓⠀⠽⠐⠖⠁⠗⠉⠉⠕⠎⠀⠰⠞")?;
    return Ok(());

}
#[test]
fn contractions_2() -> Result<()> {
    let expr = "<math><mi>ker</mi><mo>&#x2061;</mo><mi>h</mi></math>";
    test_braille("UEB", expr, "⠅⠑⠗⠀⠰⠓")?;
    return Ok(());

}

#[test]
fn contractions_3() -> Result<()> {
    let expr = "<math><mi>argument</mi><mo>&#x2061;</mo><mo>(</mo><mi>f</mi><mo>)</mo></math>";
    // "argument" is a spelled-out function name, so grade-2 contractions still apply.
    test_braille("UEB", expr, "⠜⠛⠥⠰⠞⠐⠣⠋⠐⠜")?;
    return Ok(());

}

#[test]
fn contractions_4() -> Result<()> {
    let expr = "<math><mtext>error&#xA0;function&#xA0;</mtext><mi>erf</mi></math>";
    // "error" and "function" are ordinary words; "erf" is an abbreviation and is not contracted.
    test_braille("UEB", expr, "⠻⠗⠕⠗⠀⠋⠥⠝⠉⠰⠝⠀⠑⠗⠋")?;
    return Ok(());

}

#[test]
fn contractions_6() -> Result<()> {
    let expr = "<math>
        <mi>arctan</mi><mo>&#x2061;</mo><mi>x</mi><mo>+</mo>
        <mi>arcsin</mi><mo>&#x2061;</mo><mi>y</mi>
    </math>";
    // "arctan" and "arcsin" are abbreviations, so "ar" and "in" are not contracted.
    test_braille("UEB", expr, "⠁⠗⠉⠞⠁⠝⠀⠭⠐⠖⠁⠗⠉⠎⠊⠝⠀⠰⠽")?;
    return Ok(());

}

#[test]
fn contractions_5() -> Result<()> {
    let expr = "<math><mi>Real</mi><mo>(</mo><mi>z</mi><mo>)</mo></math>";
    test_braille("UEB", expr, "⠠⠗⠂⠇⠐⠣⠵⠐⠜")?;
    return Ok(());

}

#[test]
fn caps_bug_279() -> Result<()> {
    let expr = "<math><mfrac><mrow><mi>A</mi><mi>B</mi></mrow><mi>B</mi></mfrac></math>";
    test_braille("UEB", expr, "⠰⠰⠷⠠⠠⠁⠃⠨⠌⠠⠃⠾")?;
    return Ok(());

}

#[test]
fn caps_bug_295() -> Result<()> {
    let expr = "<math><mi>P</mi><mo>⁢</mo><mi>Q</mi><mo>+</mo>
                            <mi>Q</mi><mo>⁢</mo><mi>R</mi><mo>=</mo>
                            <mi>R</mi><mo>⁢</mo><mi>S</mi><mo>+</mo>
                            <mi>Q</mi><mo>⁢</mo><mi>R</mi></math>
";
    test_braille("UEB", expr, "⠠⠠⠠⠏⠟⠐⠖⠟⠗⠀⠐⠶⠀⠗⠎⠐⠖⠟⠗⠠⠄")?;
    return Ok(());

}

#[test]
fn unicode_superscript_chars_in_and_out_of_script_position() -> Result<()> {
    // Scripted: msup adds ⠔; unicode then-clause omits 1 and ⠔ so result matches non-scripted
    let expr = "<math><msup><mi>x</mi><mo>¹</mo></msup></math>";
    test_braille("UEB", expr, "⠭⠰⠔⠼⠁")?;
    let expr = "<math><mrow><mi>x</mi><mo>¹</mo></mrow></math>";
    test_braille("UEB", expr, "⠭⠰⠔⠼⠁")?;
    let expr = "<math><msup><mi>x</mi><mo>⁺</mo></msup></math>";
    test_braille("UEB", expr, "⠭⠰⠔⠐⠖")?;
    let expr = "<math><mrow><mi>x</mi><mo>⁺</mo></mrow></math>";
    test_braille("UEB", expr, "⠭⠰⠔⠐⠖")?;
    return Ok(());
}

#[test]
fn unicode_subscript_chars_in_and_out_of_script_position() -> Result<()> {
    let expr = "<math><msub><mi>x</mi><mn>₁</mn></msub></math>";
    test_braille("UEB", expr, "⠭⠰⠢⠼⠁")?;
    let expr = "<math><mrow><mi>x</mi><mn>₁</mn></mrow></math>";
    test_braille("UEB", expr, "⠭⠰⠢⠼⠁")?;
    let expr = "<math><msub><mi>x</mi><mo>₊</mo></msub></math>";
    test_braille("UEB", expr, "⠭⠰⠢⠐⠖")?;
    let expr = "<math><mrow><mi>x</mi><mo>₊</mo></mrow></math>";
    test_braille("UEB", expr, "⠭⠰⠢⠐⠖")?;
    return Ok(());
}

#[test]
fn ueb_no_italic_typeform_for_math_letters() -> Result<()> {
    // UEB omits italic typeform for math letters (GTM 1.5); Greek uses ⠨ via G only.
    // Plain, mathvariant italic, and Mathematical Italic x should match (no italic ⠨).
    let plain = "<math><mi>x</mi></math>";
    let attr_italic = "<math><mi mathvariant='italic'>x</mi></math>";
    let plane1_italic = "<math><mi>𝑥</mi></math>";
    test_braille("UEB", plain, "⠰⠭")?;
    test_braille("UEB", attr_italic, "⠰⠭")?;
    test_braille("UEB", plane1_italic, "⠰⠭")?;

    // Greek letter indicator (same cell as italic typeform) still used for α
    test_braille("UEB", "<math><mi>α</mi></math>", "⠨⠁")?;

    // Bold-italic keeps bold ⠘, not italic typeform
    test_braille("UEB", "<math><mi mathvariant='bold-italic'>x</mi></math>", "⠘⠆⠰⠭")?;
    test_braille("UEB", "<math><mi>𝒙</mi></math>", "⠘⠆⠰⠭")?;
    return Ok(());
}

#[test]
fn ueb_space_because_and_qed() -> Result<()> {
    // ∵ and ∎ are spaced like ∴ (GTM 11 miscellaneous; same mo AddSpaces path as 1.7.9).
    test_braille("UEB", "<math><mo>∵</mo><mi>x</mi><mo>=</mo><mn>1</mn></math>", "⠈⠌⠀⠰⠭⠀⠐⠶⠀⠼⠁")?;
    test_braille("UEB", "<math><mi>x</mi><mo>=</mo><mn>1</mn><mo>∎</mo></math>", "⠰⠭⠀⠐⠶⠀⠼⠁⠀⠸⠫⠼⠙⠱")?;
    return Ok(());
}

#[test]
fn ueb_math_typeform_not_part_of_word() -> Result<()> {
    // Double-struck/script/fraktur letters are math alphabets, not part of an English
    // letters-sequence, so a following whole word still takes its contraction (time → ⠐⠞).
    test_braille("UEB", "<math><mi mathvariant='double-struck'>R</mi><mtext>time</mtext></math>", "⠈⠆⠠⠗⠐⠞")?;
    test_braille("UEB", "<math><mi mathvariant='fraktur'>R</mi></math>", "⠈⠆⠰⠠⠗")?;
    return Ok(());
}

#[test]
fn ueb_italic_typeform_for_digits() -> Result<()> {
    // UEB uses italic typeform for digits (GTM 2.7 emphasis of numeric material).
    test_braille("UEB", "<math><mn mathvariant='italic'>3</mn></math>", "⠨⠆⠼⠉")?;
    test_braille("UEB", "<math><mn mathvariant='italic'>.3</mn></math>", "⠨⠂⠼⠲⠉")?;
    return Ok(());
}

#[test]
fn undefined_bmp_char_is_four_hex_digits() -> Result<()> {
    // ◇ (U+25C7) is not a UEB symbol. Spell it as \x25c7: four hex digits, no quotes.
    // c needs a grade-1 indicator so it is not read as a digit.
    let expr = "<math><mo>◇</mo></math>";
    test_braille("UEB", expr, "⠸⠡⠭⠼⠃⠑⠰⠉⠼⠛")?;
    Ok(())
}

#[test]
fn undefined_astral_char_is_six_hex_digits() -> Result<()> {
    // 😀 (U+1F600) is above U+FFFF, so it is \y01f600: six hex digits. f needs a grade-1 indicator after the digits.
    let expr = "<math><mi>x</mi><mo>😀</mo><mi>y</mi></math>";
    test_braille("UEB", expr, "⠭⠸⠡⠽⠼⠚⠁⠰⠋⠼⠋⠚⠚⠽")?;
    return Ok(());
}

#[test]
fn polygon_shapes() -> Result<()> {
    // White polygons use the shape indicator; black polygons use the filled indicator.
    // Horizontal black hexagon adds ⠈ so it is not the same cells as the regular black hexagon.
    test_braille("UEB", "<math><mo>○</mo></math>", "⠰⠫⠿⠱")?;
    test_braille("UEB", "<math><mo>●</mo></math>", "⠸⠫⠿⠱")?;
    test_braille("UEB", "<math><mo>⬠</mo></math>", "⠰⠫⠼⠑⠱")?; // U+2B20
    test_braille("UEB", "<math><mo>⬟</mo></math>", "⠸⠫⠼⠑⠱")?; // U+2B1F
    test_braille("UEB", "<math><mo>⬢</mo></math>", "⠸⠫⠼⠋⠱")?; // U+2B22
    test_braille("UEB", "<math><mo>⬣</mo></math>", "⠸⠫⠈⠼⠋⠱")?; // U+2B23
    test_braille("UEB", "<math><mo>⯄</mo></math>", "⠰⠫⠼⠓⠱")?; // U+2BC4
    test_braille("UEB", "<math><mo>⯃</mo></math>", "⠸⠫⠼⠓⠱")?; // U+2BC3
    Ok(())
}

#[test]
fn multiple_lines() -> Result<()> {
    // Bare equation-line mtable: `⠸⠀` between rows, no start/end bounds.
    let expr = "<math><mtable><mtr><mtd><mi>x</mi></mtd>
        <mtd><mrow><mo>=</mo><mi>f</mi><mo>(</mo><mi>t</mi><mo>)</mo></mrow></mtd></mtr><mtr><mtd><mi>y</mi></mtd>
        <mtd><mrow><mo>=</mo><mi>g</mi><mo>(</mo><mi>t</mi><mo>)</mo></mrow></mtd></mtr></mtable></math>";
    test_braille(
        "UEB",
        expr,
        "⠰⠭⠀⠐⠶⠀⠋⠐⠣⠞⠐⠜⠸⠀⠰⠽⠀⠐⠶⠀⠛⠐⠣⠞⠐⠜⠸⠀",
    )?;
    Ok(())
}

#[test]
fn italic_h_planck() -> Result<()> {
    // LaTeX writes an italic h as U+210E (ℎ), not in the 𝑎-𝑧 block
    let expr = "<math><mi>ℎ</mi><mo>=</mo><mi>𝑔</mi></math>";
    test_braille("UEB", expr, "⠰⠓⠀⠐⠶⠀⠰⠛")?;
    return Ok(());
}

#[test]
fn script_letters() -> Result<()> {
    // Script letters have one typeform symbol indicator (⠈⠆). It used to be ⠈⠆⠆.
    test_braille("UEB", "<math><mi>𝓍</mi></math>", "⠈⠆⠰⠭")?;
    test_braille("UEB", "<math><mi>𝒳</mi></math>", "⠈⠆⠰⠠⠭")?;
    test_braille("UEB", "<math><mi>𝓐</mi></math>", "⠘⠆⠈⠆⠠⠁")?;
    test_braille("UEB", "<math><mi>𝓪</mi></math>", "⠘⠆⠈⠆⠁")?;
    return Ok(());
}

#[test]
fn script_letters_outside_the_alphabet_block() -> Result<()> {
    // These are not in the 𝒜-𝒵 and 𝒶-𝓏 blocks, so each has its own entry.
    test_braille("UEB", "<math><mi>ℋ</mi></math>", "⠈⠆⠰⠠⠓")?;
    test_braille("UEB", "<math><mi>ℊ</mi></math>", "⠈⠆⠰⠛")?;
    test_braille("UEB", "<math><mi>ℬ</mi></math>", "⠈⠆⠰⠠⠃")?;
    test_braille("UEB", "<math><mi>ℐ</mi></math>", "⠈⠆⠠⠊")?;
    return Ok(());
}

#[test]
fn double_struck_greek() -> Result<()> {
    // Unicode has these four double-struck Greek letters.
    test_braille("UEB", "<math><mi>ℽ</mi></math>", "⠈⠆⠨⠛")?;
    test_braille("UEB", "<math><mi>ℼ</mi></math>", "⠈⠆⠨⠏")?;
    test_braille("UEB", "<math><mi>ℾ</mi></math>", "⠈⠆⠠⠨⠛")?;
    test_braille("UEB", "<math><mi>ℿ</mi></math>", "⠈⠆⠠⠨⠏")?;
    return Ok(());
}

#[test]
fn styled_nabla() -> Result<()> {
    // ∇ is ⠘⠙ (GTM 11). A bold one has the bold symbol indicator first; italic is not shown.
    test_braille("UEB", "<math><mo>𝛻</mo></math>", "⠘⠙")?;
    for nabla in ["𝛁", "𝜵", "𝝯", "𝞩"] {
        test_braille("UEB", &format!("<math><mo>{nabla}</mo></math>"), "⠘⠆⠘⠙")?;
    }
    return Ok(());
}

#[test]
fn styled_theta_and_kappa_symbols() -> Result<()> {
    // Bold italic ϑ and ϰ were swapped, and capital ϴ was a sigma.
    test_braille("UEB", "<math><mi>𝝑</mi></math>", "⠘⠆⠨⠹")?;
    test_braille("UEB", "<math><mi>𝝒</mi></math>", "⠘⠆⠨⠅")?;
    test_braille("UEB", "<math><mi>𝚹</mi></math>", "⠘⠆⠠⠨⠹")?;
    test_braille("UEB", "<math><mi>𝛳</mi></math>", "⠠⠨⠹")?;
    return Ok(());
}

#[test]
fn no_concat_indicator_in_mo() -> Result<()> {
    // Rules with 'tc:' end in an internal character (U+F8FF) that must not reach the braille.
    test_braille("UEB", "<math><mi>x</mi><mo>⨯</mo><mi>y</mi></math>", "⠭⠐⠦⠽")?;
    return Ok(());
}

#[test]
fn words_in_mi() -> Result<()> {
    // Each word is one mi with several letters. The braille is the same as when the words are mtext
    // (see SRE_Nemeth72 test_031 and UEB grade1_1_7_5_a).
    let expr = "<math><mi>velocity</mi><mo>=</mo><mfrac><mi>distance</mi><mi>time</mi></mfrac></math>";
    test_braille("UEB", expr, "⠧⠑⠇⠕⠉⠰⠽⠀⠐⠶⠀⠰⠷⠙⠊⠌⠨⠑⠨⠌⠐⠞⠰⠾")?;
    return Ok(());
}

#[test]
fn mathjax4_private_use_equilibrium_arrow() -> Result<()> {
    // MathJax 4 writes mhchem's "<=>" as the private-use char U+E408; canonicalization changes it to U+1F8D1
    let expr = r#"<math><mrow><msub><mi mathvariant="normal">N</mi><mn>2</mn></msub><mo>+</mo><mn>3</mn>
        <msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mo stretchy="true">&#xE408;</mo><mn>2</mn>
        <mi mathvariant="normal">N</mi><msub><mi mathvariant="normal">H</mi><mn>3</mn></msub></mrow></math>"#;
    test_braille("UEB", expr, "⠠⠝⠰⠢⠼⠃⠐⠖⠼⠉⠠⠓⠢⠼⠃⠀⠘⠸⠶⠀⠼⠃⠠⠝⠠⠓⠢⠼⠉")?;
    // the same braille as the real character
    test_braille("UEB", &expr.replace("&#xE408;", "🣑"), "⠠⠝⠰⠢⠼⠃⠐⠖⠼⠉⠠⠓⠢⠼⠃⠀⠘⠸⠶⠀⠼⠃⠠⠝⠠⠓⠢⠼⠉")?;
    return Ok(());
}

#[test]
fn separate_letters_not_contracted_st() -> Result<()> {
    // RUEB 10.12.1: letters that are read separately are not contracted.
    // "st" here is the product of the variables s and t, so it must not become ⠌ ("still").
    let expr = "<math><mi>v</mi><mo>=</mo><mi>s</mi><mo>⁢</mo><mi>t</mi></math>";
    test_braille("UEB", expr, "⠰⠧⠀⠐⠶⠀⠎⠞")?;
    return Ok(());
}

#[test]
fn separate_letters_not_contracted_ar() -> Result<()> {
    // RUEB 10.12.1: the product of the variables a and r is not contracted to ⠜ ("ar").
    // The standing-alone capital S still needs a grade 1 indicator (⠠⠎ alone is "So").
    let expr = "<math><mi>S</mi><mo>=</mo><mi>a</mi><mo>⁢</mo><mi>r</mi></math>";
    test_braille("UEB", expr, "⠰⠠⠎⠀⠐⠶⠀⠁⠗")?;
    return Ok(());
}

#[test]
fn separate_letters_not_contracted_three_letters() -> Result<()> {
    // RUEB 10.12.1: the product of a, n and d is not the word "and" (⠯), and "th" in the product of t and h is not ⠹.
    let expr = "<math><mi>a</mi><mo>⁢</mo><mi>n</mi><mo>⁢</mo><mi>d</mi><mo>+</mo><mi>t</mi><mo>⁢</mo>
        <mi>h</mi></math>";
    test_braille("UEB", expr, "⠁⠝⠙⠐⠖⠞⠓")?;
    return Ok(());
}

#[test]
fn separate_letters_not_contracted_in_script_base() -> Result<()> {
    // RUEB 10.12.1: the variables e and d are separate letters even when d is the base of a script, so no ⠫ ("ed").
    // The superscript indicator after letters needs grade 1 (⠔ could be read as "in").
    let expr = "<math><mi>e</mi><mo>⁢</mo><msup><mi>d</mi><mn>2</mn></msup></math>";
    test_braille("UEB", expr, "⠑⠙⠰⠔⠼⠃")?;
    return Ok(());
}

#[test]
fn multi_letter_mi_is_contracted() -> Result<()> {
    // A multi-letter mi is a word, so it is contracted: "<mi>st</mi>" is not the product of separate letters.
    let expr = "<math><mi>v</mi><mo>=</mo><mi>st</mi></math>";
    test_braille("UEB", expr, "⠰⠧⠀⠐⠶⠀⠌")?;
    return Ok(());
}

#[test]
fn inverse_hyperbolic_function_names_not_contracted() -> Result<()> {
    // GTM 1.7.5: function abbreviations are not words, so "arsinh" is not contracted to ⠜⠎⠔⠓.
    // GTM 9.3.2: a space follows the function name before a lowercase letter;
    // the x then stands alone and needs a grade 1 indicator (⠭ alone is "it").
    let expr = "<math><mi>arsinh</mi><mo>⁡</mo><mi>x</mi></math>";
    test_braille("UEB", expr, "⠁⠗⠎⠊⠝⠓⠀⠰⠭")?;
    let expr = "<math><mi>artanh</mi><mo>⁡</mo><mi>x</mi></math>";
    test_braille("UEB", expr, "⠁⠗⠞⠁⠝⠓⠀⠰⠭")?;
    return Ok(());
}

#[test]
fn mod_prefix_and_infix() -> Result<()> {
    // "mod" must not run into the letters around it.
    // Prefix "(mod n)": a space after "mod", as in print (GTM 3 has "5(mod 4)" with a space before the 4: gtm3_1_1_l).
    test_braille("UEB", "<math><mn>10</mn><mo>≡</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mi>n</mi><mo>)</mo></math>", "⠼⠁⠚⠀⠸⠿⠀⠼⠁⠐⠣⠍⠕⠙⠀⠰⠝⠐⠜")?;
    // Infix "a mod n" and "10 mod 3": spaced on both sides, as in print.
    test_braille("UEB", "<math><mi>a</mi><mo>mod</mo><mi>n</mi></math>", "⠁⠀⠍⠕⠙⠀⠰⠝")?;
    test_braille("UEB", "<math><mn>10</mn><mi>mod</mi><mn>3</mn><mo>=</mo><mn>1</mn></math>", "⠼⠁⠚⠀⠍⠕⠙⠀⠼⠉⠀⠐⠶⠀⠼⠁")?;
    return Ok(());
}

/// Ligatures: the examples in RUEB 4.3 and section 12. "Æ" used to crash unless there was a letter before it.
/// In a word in capitals, there is no second capital indicator.
#[test]
fn ligatured_letters() -> Result<()> {
    for (text, braille) in [
        ("Æ", "⠠⠁⠠⠘⠖⠑"), ("æ", "⠁⠘⠖⠑"), ("Œ", "⠠⠕⠠⠘⠖⠑"), ("œ", "⠕⠘⠖⠑"),
        ("Ætna", "⠠⠁⠠⠘⠖⠑⠞⠝⠁"), ("ŒDIPUS", "⠠⠠⠕⠘⠖⠑⠙⠊⠏⠥⠎"), ("BÆ", "⠠⠠⠃⠁⠘⠖⠑"), ("Cœur", "⠠⠉⠕⠘⠖⠑⠥⠗"),
    ] {
        test_braille("UEB", &format!("<math><mtext>{text}</mtext></math>"), braille)?;
    }
    return Ok(());
}

/// Eth, thorn, and eszett (RUEB 4.6 and section 12). The capital letters used to crash.
#[test]
fn eth_thorn_and_eszett() -> Result<()> {
    for (text, braille) in [
        ("Ð", "⠠⠼⠫"), ("ð", "⠼⠫"), ("Þ", "⠠⠼⠮"), ("þ", "⠼⠮"), ("ẞ", "⠠⠨⠮"), ("ß", "⠨⠮"),
        ("ÞB", "⠠⠠⠼⠮⠃"), ("Großaspach", "⠠⠛⠗⠕⠨⠮⠁⠎⠏⠁⠡"),
    ] {
        test_braille("UEB", &format!("<math><mtext>{text}</mtext></math>"), braille)?;
    }
    test_braille("UEB", "<math><mi>x</mi><mo>+</mo><mi>Ð</mi></math>", "⠭⠐⠖⠠⠼⠫")?;
    return Ok(());
}

/// The "a" in "æ" would be a digit after a number, so it needs a grade 1 indicator like "a" does.
#[test]
fn ligature_after_number() -> Result<()> {
    test_braille("UEB", "<math><mn>3</mn><mi>æ</mi></math>", "⠼⠉⠰⠁⠘⠖⠑")?;
    return Ok(());
}

/// RUEB 4.2.4 and 4.3.2: a modified or ligatured letter isn't part of a contraction, but it can be next to one (10.6.5).
/// The words are examples in RUEB, except for "édile".
#[test]
fn modified_letters_and_contractions() -> Result<()> {
    for (text, braille) in [
        ("ædile", "⠁⠘⠖⠑⠙⠊⠇⠑"), ("færie", "⠋⠁⠘⠖⠑⠗⠊⠑"), ("édile", "⠘⠌⠑⠙⠊⠇⠑"), ("Étienne", "⠠⠘⠌⠑⠞⠊⠢⠝⠑"),
        ("Bjørnstjerne", "⠠⠃⠚⠈⠡⠕⠗⠝⠌⠚⠻⠝⠑"), ("abbé", "⠁⠆⠘⠌⠑"),
    ] {
        test_braille("UEB", &format!("<math><mtext>{text}</mtext></math>"), braille)?;
    }
    return Ok(());
}

/// RUEB 4.2.2: an indicator goes before the modifier. There used to be a second bold indicator after the modifier.
#[test]
fn bold_modified_letters() -> Result<()> {
    test_braille("UEB", "<math><mi mathvariant='bold'>ø</mi></math>", "⠘⠆⠈⠡⠕")?;
    test_braille("UEB", "<math><mi mathvariant='bold'>Æ</mi></math>", "⠘⠆⠠⠁⠠⠘⠖⠑")?;
    return Ok(());
}

/// RUEB 8.6: the capitals terminator is "⠠⠄" (it was only "⠄"). The words are examples in RUEB 8.6.3 and 10.6.3.
#[test]
fn capitals_terminator() -> Result<()> {
    for (text, braille) in [
        ("ABCs", "⠠⠠⠁⠃⠉⠠⠄⠎"), ("WASPs", "⠠⠠⠺⠁⠎⠏⠠⠄⠎"), ("VIIb", "⠠⠠⠧⠊⠊⠠⠄⠃"), ("unSELFish", "⠥⠝⠠⠠⠎⠑⠇⠋⠠⠄⠊⠩"),
        ("DISlike", "⠠⠠⠙⠊⠎⠠⠄⠇⠊⠅⠑"),
    ] {
        test_braille("UEB", &format!("<math><mtext>{text}</mtext></math>"), braille)?;
    }
    return Ok(());
}

/// A lowercase Greek letter after capitals also needs the terminator: without it, "α" would be read as a capital.
#[test]
fn capitals_terminator_before_greek() -> Result<()> {
    test_braille("UEB", "<math><mi>A</mi><mi>B</mi><mi>α</mi></math>", "⠠⠠⠁⠃⠠⠄⠨⠁")?;
    test_braille("UEB", "<math><mtext>ΦΒΚ</mtext></math>", "⠠⠠⠨⠋⠨⠃⠨⠅")?;     // RUEB 4.5.1: capitals stay in the mode
    return Ok(());
}

/// The terminator of a typeform doesn't change: it already has the typeform's prefix (RUEB 9.4).
#[test]
fn bold_terminator() -> Result<()> {
    test_braille("UEB", "<math><mi mathvariant='bold'>ab</mi><mi>c</mi></math>", "⠘⠂⠁⠃⠘⠄⠉")?;
    return Ok(());
}
