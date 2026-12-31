// Tests from the ONCE B5 mathematical signography guide and from
// Codigo matematico unificado para Iberoamerica V2 (fuente guia enmarcada).
// Ordered by chapter/section number as in the CMU V2 spec.
// The chemistry tests at the end (chem_...) are from the ONCE B 6-1 guide for linear chemistry; their numbers are its section numbers.
// Expected braille for V2 examples is the book's, with trailing line-fill blanks removed.
// A leading blank cell is kept. Comments marked uncertain are MathML readings the print did not settle.
use crate::common::*;
use anyhow::Result;

// CMU symbols added to unicode.yaml (∣, ∠, ∡, ℃, ⊾, ◯) and the blank after "|"
#[test]
fn divides() -> Result<()> {
    // CMU 14.2: "6|x" is "#f% x"; "∣" (\mid) is the same sign
    let expr = "<math><mn>6</mn><mo>∣</mo><mi>x</mi></math>";
    test_braille("CMU", expr, "⠼⠋⠸⠀⠭")?;
    // the blank is added only when the next sign has dots 1, 2 or 3
    let expr = "<math><mi>a</mi><mo>|</mo><mi>b</mi></math>";
    test_braille("CMU", expr, "⠁⠸⠀⠃")?;
    let expr = "<math><mi>A</mi><mo>|</mo><mi>B</mi></math>";
    test_braille("CMU", expr, "⠨⠁⠸⠨⠃")?;
    return Ok(());
}

#[test]
fn angle() -> Result<()> {
    // CMU 11.1: "ángulo A" is "^:{a"
    let expr = "<math><mo>∠</mo><mi>A</mi></math>";
    test_braille("CMU", expr, "⠘⠒⠨⠁")?;
    // "ángulo aob" is "^:?aob}": more than one letter goes in auxiliary parentheses
    let expr = "<math><mo>∠</mo><mi>a</mi><mi>o</mi><mi>b</mi></math>";
    test_braille("CMU", expr, "⠘⠒⠢⠁⠕⠃⠔")?;
    let expr = "<math><mo>∠</mo><mi>A</mi><mi>B</mi><mi>C</mi></math>";
    test_braille("CMU", expr, "⠘⠒⠢⠨⠁⠨⠃⠨⠉⠔")?;
    // ∡ (medida del ángulo) uses the same sign
    let expr = "<math><mo>∡</mo><mi>A</mi><mi>B</mi><mi>C</mi></math>";
    test_braille("CMU", expr, "⠘⠒⠢⠨⠁⠨⠃⠨⠉⠔")?;
    return Ok(());
}

#[test]
fn degree_celsius() -> Result<()> {
    // CMU apéndice 1.2: "°C" is ">{c"
    let expr = "<math><mn>25</mn><mo>℃</mo></math>";
    test_braille("CMU", expr, "⠼⠃⠑⠴⠨⠉")?;
    return Ok(());
}

#[test]
fn right_angle_and_circle_variants() -> Result<()> {
    // CMU 11.1 «ángulo recto» (∟⦜⦝ = %-) and 11.6 «círculo» (= 9o): ⊾ and ◯ use the same signs
    test_braille("CMU", "<math><mo>⊾</mo><mi>A</mi></math>", "⠸⠤⠨⠁")?;
    test_braille("CMU", "<math><mo>◯</mo><mi>A</mi></math>", "⠪⠕⠨⠁")?;
    // ⨀ is how the circle (circunferencia) is written in school
    test_braille("CMU", "<math><mo>⨀</mo><mi>O</mi></math>", "⠪⠕⠨⠕")?;
    return Ok(());
}

/// The rows of a spatial example are written in the source the way they line up in the book.
/// The leading newline and the shared indent are not part of the braille.
fn book_braille(text: &str) -> String {
    let mut lines: Vec<&str> = text.split('\n').map(|line| line.trim_end_matches('\r')).collect();
    if lines.first().is_some_and(|line| line.is_empty()) {
        lines.remove(0);
    }
    let indent = lines.iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.chars().take_while(|ch| *ch == ' ').count())
        .min()
        .unwrap_or(0);
    let mut stripped: Vec<&str> = lines.iter().map(|line| {
        let spaces = line.chars().take_while(|ch| *ch == ' ').count();
        let cut = spaces.min(indent);
        return &line[cut..];
    }).collect();
    while stripped.last().is_some_and(|line| line.is_empty()) {
        stripped.pop();
    }
    return stripped.join("\n");
}

#[test]
fn letter_number_1_0_1() -> Result<()> {
    let expr = "<math><mn>234a5</mn></math>";
    test_braille("CMU", expr, "⠼⠃⠉⠙⠐⠁⠑")?;
    return Ok(());

}

#[test]
fn letter_number_1_0_2() -> Result<()> {
    let expr = "<math><mn>234ae</mn></math>";
    test_braille("CMU", expr, "⠼⠃⠉⠙⠐⠁⠐⠑")?;
    return Ok(());

}

#[test]
fn greek_1_2_1() -> Result<()> {
    let expr = "<math><mi>π</mi></math>";
    test_braille("CMU", expr, "⠈⠏")?;
    return Ok(());

}

#[test]
fn greek_upper_1_2_2() -> Result<()> {
    let expr = "<math><mi>Σ</mi></math>";
    test_braille("CMU", expr, "⠘⠎")?;
    return Ok(());

}

#[test]
fn greek_var_1_2_3() -> Result<()> {
    let expr = "<math><mi>ϵ</mi></math>";
    test_braille("CMU", expr, "⠈⠬⠑")?;
    return Ok(());

}

#[test]
fn double_struck_1_3() -> Result<()> {
    // Double-struck letters default to the second typographic variant (1.3): ⠬ for lowercase, ⠩ for uppercase
    let expr = "<math><mi>&#x1D552;</mi><mo>+</mo><mi>&#x1D538;</mi></math>";
    test_braille("CMU", expr, "⠬⠁⠖⠩⠁")?;
    return Ok(());
}

#[test]
fn double_struck_no_prefix() -> Result<()> {
    // With an empty CMU_DoubleStruck pref, double-struck letters are plain letters (an uppercase letter keeps its capital sign)
    let expr = "<math><mi>&#x1D552;</mi><mo>+</mo><mi>&#x1D538;</mi></math>";
    test_braille_prefs("CMU", vec![("CMU_DoubleStruck", "")], expr, "⠁⠖⠨⠁")?;
    return Ok(());
}

#[test]
fn script_no_prefix() -> Result<()> {
    // By default, script letters are plain letters (only Fraktur and double-struck use the typographic variants)
    let expr = "<math><mi>&#x1D4B6;</mi><mo>+</mo><mi>&#x1D49C;</mi><mo>+</mo><mi>&#x2112;</mi></math>";
    test_braille("CMU", expr, "⠁⠖⠨⠁⠖⠨⠇")?;
    return Ok(());
}

#[test]
fn script_with_prefix() -> Result<()> {
    // With CMU_Script set to the second variant, script letters get ⠬ (lowercase) and ⠩ (uppercase, in place of the capital sign)
    let expr = "<math><mi>&#x1D4B6;</mi><mo>+</mo><mi>&#x1D49C;</mi><mo>+</mo><mi>&#x2112;</mi></math>";
    test_braille_prefs("CMU", vec![("CMU_Script", "⠬⠩")], expr, "⠬⠁⠖⠩⠁⠖⠩⠇")?;
    return Ok(());
}

#[test]
fn bold_not_marked() -> Result<()> {
    // Bold letters are not marked in CMU
    let expr = "<math><mi>&#x1D41A;</mi><mo>+</mo><mi>&#x1D400;</mi></math>";
    test_braille("CMU", expr, "⠁⠖⠨⠁")?;
    return Ok(());
}

#[test]
fn gothic_1_3_1() -> Result<()> {
    let expr = "<math><mi>𝔞𝔉</mi></math>";
    test_braille("CMU", expr, "⠠⠁⠰⠋")?;
    return Ok(());

}

#[test]
#[ignore]   // need to add a transcriber note pref for different fonts 
fn double_struck_1_3_2() -> Result<()> {
    let expr = "<math><mi>𝕔𝕎</mi></math>";
    test_braille("CMU", expr, "⠬⠉⠩⠺")?;
    return Ok(());

}

#[test]
fn number_2_2_1() -> Result<()> {
    let expr = "<math><mn>31.720</mn></math>";
    test_braille_prefs("CMU", vec![("DecimalSeparators", "."), ("BlockSeparators", ", ")], expr, "⠼⠉⠁⠄⠛⠃⠚")?;
    return Ok(());

}

#[test]
fn number_2_2_2() -> Result<()> {
    let expr = "<math><mn>3 802 197</mn></math>";
    test_braille_prefs("CMU", vec![("DecimalSeparators", "."), ("BlockSeparators", ", ")], expr, "⠼⠉⠄⠓⠚⠃⠄⠁⠊⠛")?;
    return Ok(());

}

#[test]
fn number_2_2_3() -> Result<()> {
    let expr = "<math><mn>46781</mn></math>";
    test_braille("CMU", expr, "⠼⠙⠋⠛⠓⠁")?;
    return Ok(());

}

#[test]
fn number_2_2_4() -> Result<()> {
    let expr = "<math><mo>-</mo><mn>7</mn></math>";
    test_braille("CMU", expr, "⠤⠼⠛")?;
    return Ok(());

}

#[test]
fn number_2_2_5() -> Result<()> {
    let expr = "<math><mo>-</mo><mn>29</mn></math>";
    test_braille("CMU", expr, "⠤⠼⠃⠊")?;
    return Ok(());

}

#[test]
fn number_2_2_6() -> Result<()> {
    let expr = "<math><mo>-</mo><mn>25 347</mn></math>";
    test_braille_prefs("CMU", vec![("DecimalSeparators", "."), ("BlockSeparators", ", ")], expr, "⠤⠼⠃⠑⠄⠉⠙⠛")?;
    return Ok(());

}

#[test]
fn number_2_3_1() -> Result<()> {
    let expr = "<math><mn>3.2</mn></math>";
    test_braille_prefs("CMU", vec![("DecimalSeparators", "."), ("BlockSeparators", ", ")], expr, "⠼⠉⠂⠃")?;

    return Ok(());

}

#[test]
fn number_2_3_2() -> Result<()> {
    let expr = "<math><mn>3,2</mn></math>";
    test_braille_prefs("CMU", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠼⠉⠂⠃")?;
    return Ok(());

}

#[test]
fn number_2_3_3() -> Result<()> {
    let expr = "<math><mn>3’2</mn></math>";
    test_braille_prefs("CMU", vec![("DecimalSeparators", "’,"), ("BlockSeparators", ". ")], expr, "⠼⠉⠂⠃")?;
    return Ok(());

}

#[test]
#[ignore]
fn number_2_3_3_wiris() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>’</mo><mn>2</mn></math>";
    test_braille("CMU", expr, "⠼⠉⠂⠃")?;
    return Ok(());

}

#[test]
fn number_2_3_4() -> Result<()> {
    let expr = "<math><mn>3,2</mn><mover><mn>54</mn><mo>^</mo></mover></math>";
    test_braille("CMU", expr, "⠼⠉⠂⠃⠂⠑⠙")?;
    return Ok(());

}

#[test]
fn number_2_3_5() -> Result<()> {
    let expr = "<math><mn>7,</mn><mover><mn>29</mn><mo>^</mo></mover></math>";
    test_braille("CMU", expr, "⠼⠛⠂⠂⠃⠊")?;
    return Ok(());

}

#[test]
fn number_2_3_6() -> Result<()> {
    // 2.3: 3,73456 with 345 repeating. The auxiliary parentheses mark the repeating digits.
    let expr = "<math><mn>3,73456</mn><mover><mn>345</mn><mo>^</mo></mover></math>";
    test_braille("CMU", expr, "⠼⠉⠂⠛⠉⠙⠑⠋⠂⠢⠉⠙⠑⠔")?;
    return Ok(());
}

#[test]
fn number_2_3_7() -> Result<()> {
    let expr = "<math><mn>3,1415</mn><mo>.</mo><mo>.</mo><mo>.</mo></math>";
    test_braille("CMU", expr, "⠼⠉⠂⠁⠙⠁⠑⠄⠄⠄")?;
    return Ok(());

}

#[test]
fn numeric_fraction_2_4_1() -> Result<()> {
    let expr = "<math><mfrac><mn>3</mn><mn>4</mn></mfrac></math>";
    test_braille("CMU", expr, "⠼⠉⠲⠀")?;
    return Ok(());

}

#[test]
fn numeric_fraction_2_4_2() -> Result<()> {
    let expr = "<math><mfrac><mn>38</mn><mn>63</mn></mfrac></math>";
    test_braille("CMU", expr, "⠼⠉⠓⠖⠒⠀")?;
    return Ok(());

}

#[test]
fn line_break_is_ignored() -> Result<()> {
    // Not from the book: braille has no line breaks yet, so an operator with a line break is written once, as if it weren't there.
    // Only braille cells should be returned -- not a newline.
    for style in ["before", "after", "duplicate"] {
        let expr = format!("<math><mi>x</mi><mo linebreak='newline' linebreakstyle='{style}'>=</mo><mi>y</mi></math>");
        test_braille("CMU", &expr, "⠭⠶⠽")?;
        let expr = format!("<math><mi>x</mi><mo linebreak='newline' linebreakstyle='{style}'>,</mo><mi>y</mi></math>");
        test_braille("CMU", &expr, "⠭⠀⠂⠽")?;
        let expr = format!("<math intent=':chemical-equation'><mi>He</mi><mo linebreak='newline' linebreakstyle='{style}'>+</mo><mi>Ne</mi></math>");
        test_braille("CMU", &expr, "⠨⠓⠑⠀⠖⠀⠨⠝⠑")?;
    }
    let expr = "<math><mfrac linebreak='newline' linebreakstyle='duplicate'><mi>a</mi><mi>b</mi></mfrac></math>";
    test_braille("CMU", expr, "⠁⠲⠃")?;
    return Ok(());
}

#[test]
fn numeric_fraction_with_separator() -> Result<()> {
    // Not in the guide: lowered digits are only used if the numbers are just digits. A decimal comma has no lowered form,
    //   so a fraction with one is written like other fractions.
    let expr = "<math><mfrac><mn>1</mn><mn>2,5</mn></mfrac></math>";
    test_braille("CMU", expr, "⠼⠁⠲⠼⠃⠂⠑")?;
    let expr = "<math><mfrac><mn>2,5</mn><mn>3</mn></mfrac></math>";
    test_braille("CMU", expr, "⠼⠃⠂⠑⠲⠼⠉")?;
    let expr = "<math><mn>1</mn><mo>/</mo><mn>2,5</mn></math>";
    test_braille("CMU", expr, "⠼⠁⠲⠼⠃⠂⠑")?;
    return Ok(());
}

#[test]
fn number_before_fraction() -> Result<()> {
    // Not in the guide, except for mixed numbers (2.4): a fraction that starts with a digit has its own number sign if there is
    //   a digit before it. Otherwise, "2 1/x" is the same as "21/x".
    let expr = "<math><mn>2</mn><mfrac><mn>1</mn><mi>x</mi></mfrac></math>";
    test_braille("CMU", expr, "⠼⠃⠼⠁⠲⠭")?;
    let expr = "<math><mn>2</mn><mo>&#x2062;</mo><mfrac><mn>3</mn><mn>4</mn></mfrac></math>";
    test_braille("CMU", expr, "⠼⠃⠼⠉⠲⠀")?;
    // the digit can be at the end of a script
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup><mfrac><mn>1</mn><mi>a</mi></mfrac></math>";
    test_braille("CMU", expr, "⠭⠡⠼⠃⠼⠁⠲⠁")?;
    // no extra number sign if there isn't a digit before the fraction or the fraction doesn't start with a digit
    let expr = "<math><mi>x</mi><mfrac><mn>1</mn><mn>2</mn></mfrac></math>";
    test_braille("CMU", expr, "⠭⠼⠁⠆⠀")?;
    let expr = "<math><mn>2</mn><mfrac><mi>x</mi><mi>a</mi></mfrac></math>";
    test_braille("CMU", expr, "⠼⠃⠭⠲⠁")?;
    // a fraction character and a bold digit have only one number sign
    let expr = "<math><mi>x</mi><mn>½</mn></math>";
    test_braille("CMU", expr, "⠭⠼⠁⠆")?;
    let expr = "<math><mn mathvariant='bold'>2</mn><mi>x</mi></math>";
    test_braille("CMU", expr, "⠼⠃⠭")?;
    return Ok(());
}

#[test]
fn number_after_invisible_times() -> Result<()> {
    // Not in the guide: a number has its own number sign if it is multiplied by something that ends with a digit.
    // Otherwise, "2 3^x" is the same as "23^x".
    let expr = "<math><mn>2</mn><mo>&#x2062;</mo><msup><mn>3</mn><mi>x</mi></msup></math>";
    test_braille("CMU", expr, "⠼⠃⠼⠉⠡⠭")?;
    let expr = "<math><msup><mn>2</mn><mn>3</mn></msup><msup><mn>4</mn><mn>5</mn></msup></math>";
    test_braille("CMU", expr, "⠼⠃⠡⠼⠉⠼⠙⠡⠼⠑")?;
    // a letter after the number is not affected
    let expr = "<math><mn>2</mn><mi>a</mi><mi>x</mi></math>";
    test_braille("CMU", expr, "⠼⠃⠐⠁⠭")?;
    return Ok(());
}

#[test]
fn fraction_characters() -> Result<()> {
    // 2.4: only the denominator is in the lower part of the cell
    let expr = "<math><mn>¾</mn></math>";
    test_braille("CMU", expr, "⠼⠉⠲")?;
    let expr = "<math><mn>⅗</mn><mo>+</mo><mn>⅜</mn><mo>+</mo><mn>⅚</mn><mo>+</mo><mn>⅝</mn></math>";
    test_braille("CMU", expr, "⠼⠉⠢⠖⠼⠉⠦⠖⠼⠑⠖⠖⠼⠑⠦")?;
    return Ok(());
}

#[test]
fn numeric_fraction_2_4_3() -> Result<()> {
    let expr = "<math><mn>3</mn><mfrac><mn>1</mn><mn>5</mn></mfrac></math>";
    test_braille("CMU", expr, "⠼⠉⠼⠁⠢⠀")?;
    return Ok(());

}

#[test]
fn pi_decimals_2_5_a() -> Result<()> {
    // 2.5 a: π=3,141592…
    let expr = "<math><mi>π</mi><mo>=</mo><mn>3,141592</mn><mo>…</mo></math>";
    test_braille("CMU", expr, "⠈⠏⠶⠼⠉⠂⠁⠙⠁⠑⠊⠃⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn e_decimals_2_5_a() -> Result<()> {
    // 2.5 a: e=2,718281…
    let expr = "<math><mi>e</mi><mo>=</mo><mn>2,718281</mn><mo>…</mo></math>";
    test_braille("CMU", expr, "⠑⠶⠼⠃⠂⠛⠁⠓⠃⠓⠁⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn complex_number_2_5_a() -> Result<()> {
    // 2.5 a: 1+2i. "i" could be read as a digit after a number, so ⠐ comes before it.
    let expr = "<math><mn>1</mn><mo>+</mo><mn>2</mn><mi>i</mi></math>";
    test_braille("CMU", expr, "⠼⠁⠖⠼⠃⠐⠊")?;
    return Ok(());
}

#[test]
fn letter_number_2_5_b_1() -> Result<()> {
    let expr = "<math><mn>1B4D</mn></math>";
    test_braille("CMU", expr, "⠼⠁⠨⠃⠙⠨⠙")?;
    return Ok(());

}

#[test]
fn letter_number_2_5_b_2() -> Result<()> {
    // 2.5 b: 1b4d, a number with letters as digits.
    let expr = "<math><mn>1b4d</mn></math>";
    test_braille("CMU", expr, "⠼⠁⠐⠃⠙⠐⠙")?;
    return Ok(());
}

#[test]
fn letter_number_2_5_b_3() -> Result<()> {
    // 2.5 b: 14bd, a number with letters as digits.
    let expr = "<math><mn>14bd</mn></math>";
    test_braille("CMU", expr, "⠼⠁⠙⠐⠃⠐⠙")?;
    return Ok(());
}

#[test]
fn letter_number_2_5_b_4() -> Result<()> {
    // 2.5 b: b1d4, a number with letters as digits. It starts with a letter, but it is still a number, so it starts with ⠼.
    let expr = "<math><mn>b1d4</mn></math>";
    test_braille("CMU", expr, "⠼⠐⠃⠁⠐⠙⠙")?;
    return Ok(());
}

#[test]
fn letter_number_2_5_b_5() -> Result<()> {
    // 2.5 b: 1axb, a number with letters as digits.
    let expr = "<math><mn>1axb</mn></math>";
    test_braille("CMU", expr, "⠼⠁⠐⠁⠭⠐⠃")?;
    return Ok(());
}

#[test]
fn letter_number_all_letters() -> Result<()> {
    // Not from the book: letters after "f" follow the same rule. Only "a" - "j" need ⠐ and a capital always has ⠨.
    test_braille("CMU", "<math><mn>2k7Zg</mn><mo>+</mo><mn>12</mn></math>", "⠼⠃⠅⠛⠨⠵⠐⠛⠖⠼⠁⠃")?;
    test_braille("CMU", "<math><mn>0x1F</mn></math>", "⠼⠚⠭⠁⠨⠋")?;
    return Ok(());
}

#[test]
#[ignore]  // really requires a transcriber's note
fn color_2_5_c_2() -> Result<()> {
    let expr = "<math><mn>3</mn><mn mathcolor='#FF0000'>4</mn><mn>2</mn><mn mathcolor='#00FF00'>9</mn></math>";
    test_braille("CMU", expr, "⠼⠉⠩⠙⠃⠰⠊")?;
    return Ok(());

}

#[test]
#[ignore = "unclear what font face is used and really requires transcription note --can't be roundtripped"]
fn number_typeface_2_5_c_24() -> Result<()> {
    // MathML uncertain: Chapter 2.5.c. The whole number 24 is in a typeface or color variant, so ⠰ precedes the number sign. The book does not say which variant.
    let expr = "<math><mn mathvariant='bold'>24</mn></math>";
    test_braille("CMU", expr, "⠰⠼⠃⠙")?;
    return Ok(());
}

#[test]
fn number_base_2_5_d_1() -> Result<()> {
    let expr = "<math><msub><mn>101</mn><mn>2</mn></msub></math>";
    test_braille("CMU", expr, "⠼⠁⠚⠁⠌⠼⠃")?;
    return Ok(());

}

#[test]
fn double_struck_irrationals_2_6() -> Result<()> {
    // Chapter 2.6. One suggested way to write the irrationals is double-struck I.
    // The book uses the first typographic variant (⠰ for uppercase) here, but double-struck defaults to the second variant
    //   (the first is used for Fraktur), so the pref is set to the first variant.
    let expr = "<math><mi>&#x1D540;</mi></math>";
    test_braille_prefs("CMU", vec![("CMU_DoubleStruck", "⠠⠰")], expr, "⠰⠊")?;
    return Ok(());
}

#[test]
fn number_set_2_6() -> Result<()> {
    // Double Struck N, Z, Q, R, C , I, P, D
    // this combines all the examples in the 3.5 into a set, so not exactly the example in the guide
    // ℭ is Fraktur C (1.3) unless it is marked as the octonions
    let expr = "<math><mo>{</mo>
            <mi>&#x2115;</mi><mo>,</mo><mi>&#x2124;</mi><mo>,</mo><mi>&#x211A;</mi><mo>,</mo>
            <mi>&#x211D;</mi><mo>,</mo><mi>&#x2102;</mi><mo>,</mo><mi>&#x210D;</mi><mo>,</mo>
            <mi intent='octonions'>&#x212D;</mi><mo>,</mo><mi>&#x2119;</mi>
            return Ok(());
        <mo>}</mo></math>";
    test_braille("CMU", expr, "⠐⠇⠸⠝⠀⠂⠸⠵⠀⠂⠸⠟⠀⠂⠸⠗⠀⠂⠸⠉⠀⠂⠸⠓⠀⠂⠸⠕⠀⠂⠸⠏⠸⠂")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn number_list_3_1() -> Result<()> {
    // Chapter 3.1. The numbers to sort: 3/2, -1, 4, 7,8, 0, 1/3, pi, 3,2. 7,8 and 3,2 are one number each because the comma has no space before it. The surrounding Spanish sentence is not part of the test.
    let expr = r#"<math>
        <mfrac><mn>3</mn><mn>2</mn></mfrac><mo>,</mo>
        <mo>&#x2212;</mo><mn>1</mn><mo>,</mo>
        <mn>4</mn><mo>,</mo>
        <mn>7,8</mn><mo>,</mo>
        <mn>0</mn><mo>,</mo>
        <mfrac><mn>1</mn><mn>3</mn></mfrac><mo>,</mo>
        <mi>&#x3C0;</mi><mo linebreak='newline'>,</mo>
        <mn>3,2</mn>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠉⠆⠀⠂⠤⠼⠁⠀⠂⠼⠙⠀⠂⠼⠛⠂⠓⠀⠂⠼⠚⠀⠂⠼⠁⠒⠀⠂⠈⠏
        ⠂⠼⠉⠂⠃
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn number_list_3_1_one_line() -> Result<()> {
    // Same example as number_list_3_1, on one line. A sign the book repeats after a line break is kept once.
    let expr = r#"<math>
        <mfrac><mn>3</mn><mn>2</mn></mfrac><mo>,</mo>
        <mo>&#x2212;</mo><mn>1</mn><mo>,</mo>
        <mn>4</mn><mo>,</mo>
        <mn>7,8</mn><mo>,</mo>
        <mn>0</mn><mo>,</mo>
        <mfrac><mn>1</mn><mn>3</mn></mfrac><mo>,</mo>
        <mi>&#x3C0;</mi><mo>,</mo>
        <mn>3,2</mn>
    </math>"#;
    test_braille("CMU", expr, "⠼⠉⠆⠀⠂⠤⠼⠁⠀⠂⠼⠙⠀⠂⠼⠛⠂⠓⠀⠂⠼⠚⠀⠂⠼⠁⠒⠀⠂⠈⠏⠀⠂⠼⠉⠂⠃")?;
    return Ok(());
}

#[test]
fn ratio_scale_3_1() -> Result<()> {
    // Chapter 3.1. The scale 1:30000. The surrounding Spanish sentence is not part of the test.
    let expr = "<math><mn>1</mn><mo>:</mo><mn>30000</mn></math>";
    test_braille("CMU", expr, "⠼⠁⠐⠂⠼⠉⠚⠚⠚⠚")?;
    return Ok(());
}

#[test]
fn number_3_1_1() -> Result<()> {
    let expr = "<math><mn>1.720</mn></math>";
    test_braille("CMU", expr, "⠼⠁⠄⠛⠃⠚")?;
    return Ok(());

}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn equation_system_3_2() -> Result<()> {
    // Chapter 3.2. A 3-equation system with a left brace. The first braille line includes the literary title Sistema de ecuaciones, which is not in the MathML.
    let expr = r#"<math><mo>{</mo>
        <mtable><mtr><mtd><mi>x</mi><mo>+</mo><mi>y</mi><mo>+</mo><mi>z</mi><mo>=</mo><mn>1</mn></mtd></mtr>
        <mtr><mtd><mn>2</mn><mi>x</mi><mo>&#x2212;</mo><mn>3</mn><mi>y</mi><mo>&#x2212;</mo><mn>4</mn><mi>z</mi>
        <mo>=</mo><mo>&#x2212;</mo><mn>2</mn></mtd></mtr>
        <mtr><mtd><mn>4</mn><mi>x</mi><mo>+</mo><mn>2</mn><mi>z</mi><mo>=</mo><mn>0</mn></mtd></mtr></mtable></math>"#;
    let braille = book_braille(r#"
        ⠼⠏⠼⠉⠹⠹⠀⠨⠎⠊⠎⠞⠑⠍⠁⠀⠙⠑⠀⠑⠉⠥⠁⠉⠊⠕⠝⠑⠎
        ⠭⠖⠽⠖⠵⠶⠼⠁
        ⠼⠃⠭⠤⠼⠉⠽⠤⠼⠙⠵⠶⠤⠼⠃
        ⠼⠙⠭⠖⠼⠃⠵⠶⠼⠚
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn piecewise_3_2() -> Result<()> {
    // Chapter 3.2. Piecewise function with a left brace. si is the Spanish word, written as literary braille.
    let expr = r#"<math>
        <mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>=</mo>
        <mo>{</mo>
        <mtable>
            <mtr><mtd><mn>3</mn><mi>x</mi><mtext>&#xA0;si&#xA0;</mtext><mi>x</mi><mo>&lt;</mo><mn>0</mn></mtd></mtr>
            <mtr><mtd><mn>6</mn><mi>x</mi><mtext>&#xA0;si&#xA0;</mtext><mi>x</mi><mo>&gt;</mo><mn>0</mn></mtd></mtr>
        </mtable>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠞⠼⠃⠳⠹⠀⠋⠣⠭⠜⠶
        ⠼⠉⠭⠀⠎⠊⠀⠭⠪⠼⠚⠀
        ⠼⠋⠭⠀⠎⠊⠀⠭⠕⠼⠚⠀
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn determinant_3_3_1() -> Result<()> {
    // Chapter 3.3.1. 3 by 3 determinant, explicit layout: rows (1, 2, 3), (10, 20, 30), (1,5, 2, 3).
    let expr = r#"<math>
        <mo>|</mo>
        <mtable>
            <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
            <mtr><mtd><mn>10</mn></mtd><mtd><mn>20</mn></mtd><mtd><mn>30</mn></mtd></mtr>
            <mtr><mtd><mn>1,5</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
        </mtable>
        <mo>|</mo>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠇⠼⠉⠦⠼⠉⠸⠹
        ⠀⠸⠀⠼⠁⠀⠀⠀⠼⠃⠀⠀⠼⠉⠀⠸
        ⠀⠸⠀⠼⠁⠚⠀⠀⠼⠃⠚⠀⠼⠉⠚⠸
        ⠀⠸⠀⠼⠁⠂⠑⠀⠼⠃⠀⠀⠼⠉⠀⠸
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_ellipsis_3_3_1() -> Result<()> {
    // Chapter 3.3.1. 3 by 3 matrix whose middle column is ⋯, ⋱, ⋯. The braille writes all three as ⠄⠄⠄.
    let expr = r#"<math>
        <mo>(</mo>
        <mtable>
            <mtr><mtd><mn>1</mn></mtd><mtd><mo>&#x22EF;</mo></mtd><mtd><mn>3</mn></mtd></mtr>
            <mtr><mtd><mn>10</mn></mtd><mtd><mo>&#x22F1;</mo></mtd><mtd><mn>30</mn></mtd></mtr>
            <mtr><mtd><mn>1,5</mn></mtd><mtd><mo>&#x22EF;</mo></mtd><mtd><mn>3</mn></mtd></mtr>
        </mtable>
        <mo>)</mo>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠉⠦⠼⠉⠱⠹
        ⠀⠎⠼⠁⠀⠀⠀⠄⠄⠄⠀⠀⠼⠉⠱
        ⠀⠇⠼⠁⠚⠀⠀⠄⠄⠄⠀⠼⠉⠚⠸
        ⠀⠣⠼⠁⠂⠑⠀⠄⠄⠄⠀⠀⠼⠉⠜
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_headers_3_3_1() -> Result<()> {
    // MathML uncertain: Chapter 3.3.1. 3 by 3 matrix in parentheses with column headers a, b, c above it and row headers 1, 2, 3 to its left. The headers are coded as table cells, and the parentheses (which enclose only the numbers) are not in the MathML.
    let expr = r#"<math>
        <mtable>
            <mtr><mtd></mtd><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd><mtd><mi>c</mi></mtd></mtr>
            <mtr><mtd><mn>1</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
            <mtr><mtd><mn>2</mn></mtd><mtd><mn>10</mn></mtd><mtd><mn>20</mn></mtd><mtd><mn>30</mn></mtd></mtr>
            <mtr><mtd><mn>3</mn></mtd><mtd><mn>1,5</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
        </mtable>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠉⠦⠼⠉⠱⠹
        ⠀⠀⠀⠀⠀⠀⠁⠀⠀⠀⠀⠃⠀⠀⠀⠀⠉⠀
        ⠼⠁⠀⠎⠀⠼⠁⠀⠀⠀⠀⠼⠃⠀⠀⠼⠉⠱
        ⠼⠃⠀⠇⠼⠁⠚⠀⠀⠀⠼⠃⠚⠀⠼⠉⠚⠸
        ⠼⠉⠀⠣⠀⠼⠁⠂⠑⠀⠀⠼⠃⠀⠀⠼⠉⠜
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_one_row_3_3_1() -> Result<()> {
    // Chapter 3.3.1. A single-row matrix is written as if it were the last row.
    let expr = r#"<math>
        <mo>(</mo>
        <mtable>
            <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
        </mtable>
        <mo>)</mo>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠁⠦⠼⠉⠱⠹
        ⠀⠣⠼⠁⠀⠼⠃⠀⠼⠉⠜
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_parentheses_3_3_1() -> Result<()> {
    // Chapter 3.3.1. The same 3 by 3 array in parentheses.
    let expr = r#"<math>
        <mo>(</mo>
        <mtable>
            <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
            <mtr><mtd><mn>10</mn></mtd><mtd><mn>20</mn></mtd><mtd><mn>30</mn></mtd></mtr>
            <mtr><mtd><mn>1,5</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
        </mtable>
        <mo>)</mo>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠉⠦⠼⠉⠱⠹
        ⠀⠎⠼⠁⠀⠀⠀⠼⠃⠀⠀⠼⠉⠀⠱
        ⠀⠇⠼⠁⠚⠀⠀⠼⠃⠚⠀⠼⠉⠚⠸
        ⠀⠣⠼⠁⠂⠑⠀⠼⠃⠀⠀⠼⠉⠀⠜
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_split_columns_3_3_1() -> Result<()> {
    // Chapter 3.3.1. A 2 by 6 matrix in parentheses broken across the braille line. The second row is a through f. The braille header says 2 rows by 6 columns.
    let expr = r#"<math><mo>(</mo><mtable><mtr><mtd><mn>300</mn></mtd><mtd><mn>400</mn></mtd><mtd><mn>500</mn></mtd>
        <mtd><mn>600</mn></mtd><mtd><mn>700</mn></mtd><mtd><mn>800</mn></mtd></mtr><mtr><mtd><mi>a</mi></mtd>
        <mtd><mi>b</mi></mtd><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd><mtd><mi>e</mi></mtd>
        <mtd><mi>f</mi></mtd></mtr></mtable><mo>)</mo></math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠃⠦⠼⠋⠱⠹
        ⠀⠎⠼⠉⠚⠚⠀⠼⠙⠚⠚⠀⠼⠑⠚⠚⠀⠼⠋⠚⠚
        ⠀⠣⠀⠀⠁⠀⠀⠀⠀⠃⠀⠀⠀⠀⠉⠀⠀⠀⠀⠙⠀
        ⠼⠛⠚⠚⠀⠼⠓⠚⠚⠱
        ⠀⠀⠑⠀⠀⠀⠀⠋⠀⠜
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn table_boxed_3_3_1() -> Result<()> {
    // MathML uncertain: Chapter 3.3.1. The same 3 by 3 array as a boxed table (the print draws a box around it), with no math fences. The MathML has no box.
    let expr = r#"<math>
        <mtable>
            <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
            <mtr><mtd><mn>10</mn></mtd><mtd><mn>20</mn></mtd><mtd><mn>30</mn></mtd></mtr>
            <mtr><mtd><mn>1,5</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
        </mtable>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠧⠼⠉⠦⠼⠉⠼⠹
        ⠀⠏⠼⠁⠀⠀⠀⠼⠃⠀⠀⠼⠉⠀⠹
        ⠀⠇⠼⠁⠚⠀⠀⠼⠃⠚⠀⠼⠉⠚⠸
        ⠀⠧⠼⠁⠂⠑⠀⠼⠃⠀⠀⠼⠉⠀⠼
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn tartaglia_3_3_1() -> Result<()> {
    // MathML uncertain: Chapter 3.3.1. Tartaglia triangle. The braille header says 5 rows by 11 columns; only the numeric entries are in the MathML.
    let expr = r#"<math><mo>(</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>1</mn></mtd></mtr>
        <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>1</mn></mtd>
        <mtd><mn>3</mn></mtd><mtd><mn>3</mn></mtd><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>1</mn></mtd>
        <mtd><mn>4</mn></mtd><mtd><mn>6</mn></mtd><mtd><mn>4</mn></mtd><mtd><mn>1</mn></mtd></mtr>
        <mtr><mtd><mn>1</mn></mtd><mtd><mn>5</mn></mtd><mtd><mn>10</mn></mtd><mtd><mn>10</mn></mtd><mtd><mn>5</mn></mtd>
        <mtd><mn>1</mn></mtd></mtr></mtable><mo>)</mo></math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠑⠦⠼⠁⠁⠱⠹
        ⠀⠎⠀⠀⠀⠀⠀⠀⠀⠀⠼⠁⠀⠀⠀⠼⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠱
        ⠀⠇⠀⠀⠀⠀⠀⠀⠼⠁⠀⠀⠀⠼⠃⠀⠀⠀⠼⠁⠀⠀⠀⠀⠀⠀⠸
        ⠀⠇⠀⠀⠀⠀⠼⠁⠀⠀⠼⠉⠀⠀⠀⠼⠉⠀⠀⠀⠼⠁⠀⠀⠀⠀⠸
        ⠀⠇⠀⠀⠼⠁⠀⠀⠼⠙⠀⠀⠀⠼⠋⠀⠀⠀⠼⠙⠀⠀⠼⠁⠀⠀⠸
        ⠀⠣⠼⠁⠀⠀⠼⠑⠀⠀⠼⠁⠚⠀⠀⠼⠁⠚⠀⠀⠼⠑⠀⠀⠼⠁⠜
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn two_matrices_horizontal_3_3_1() -> Result<()> {
    // Chapter 3.3.1. Two 3 by 3 letter matrices side by side. No operator between them is visible.
    let expr = r#"<math>
        <mo>(</mo>
        <mtable>
            <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd><mtd><mi>c</mi></mtd></mtr>
            <mtr><mtd><mi>d</mi></mtd><mtd><mi>e</mi></mtd><mtd><mi>f</mi></mtd></mtr>
            <mtr><mtd><mi>g</mi></mtd><mtd><mi>h</mi></mtd><mtd><mi>i</mi></mtd></mtr>
        </mtable>
        <mo>)</mo>
        <mo>(</mo>
        <mtable>
            <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd><mtd><mi>c</mi></mtd></mtr>
            <mtr><mtd><mi>d</mi></mtd><mtd><mi>e</mi></mtd><mtd><mi>f</mi></mtd></mtr>
            <mtr><mtd><mi>g</mi></mtd><mtd><mi>h</mi></mtd><mtd><mi>i</mi></mtd></mtr>
        </mtable>
        <mo>)</mo>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠉⠦⠼⠉⠱⠹⠀⠼⠎⠼⠉⠦⠼⠉⠱⠹
        ⠀⠎⠁⠀⠃⠀⠉⠱⠀⠀⠀⠎⠁⠀⠃⠀⠉⠱⠀
        ⠀⠇⠙⠀⠑⠀⠋⠸⠀⠀⠀⠇⠙⠀⠑⠀⠋⠸⠀
        ⠀⠣⠛⠀⠓⠀⠊⠜⠀⠀⠀⠣⠛⠀⠓⠀⠊⠜⠀
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_semilinear_3_3_2() -> Result<()> {
    // Chapter 3.3.2. The 3 by 3 numeric matrix in semilinear form.
    let expr = r#"<math>
        <mo>(</mo>
        <mtable>
            <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
            <mtr><mtd><mn>10</mn></mtd><mtd><mn>20</mn></mtd><mtd><mn>30</mn></mtd></mtr>
            <mtr><mtd><mn>1,5</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
        </mtable>
        <mo>)</mo>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠁⠀⠄⠼⠃⠀⠄⠼⠉
        ⠀⠆⠼⠁⠚⠀⠄⠼⠃⠚⠀⠄⠼⠉⠚⠀
        ⠀⠆⠼⠁⠂⠑⠀⠄⠼⠃⠀⠄⠼⠉⠱⠹
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_semilinear_column_feet_3_3_2() -> Result<()> {
    // MathML uncertain: Chapter 3.3.2. Semilinear 3 by 3 in parentheses with column feet a, (none), c. The headers and feet are coded as table cells, and the parentheses are not in the MathML.
    let expr = r#"<math>
        <mtable>
            <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
            <mtr><mtd><mn>10</mn></mtd><mtd><mn>20</mn></mtd><mtd><mn>30</mn></mtd></mtr>
            <mtr><mtd><mn>1,5</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
            <mtr><mtd><mi>a</mi></mtd><mtd></mtd><mtd><mi>c</mi></mtd></mtr>
        </mtable>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠉⠦⠼⠉⠱⠹
        ⠼⠎⠼⠁⠀⠄⠼⠃⠀⠄⠼⠉
        ⠀⠆⠼⠁⠚⠀⠄⠼⠃⠚⠀⠄⠼⠉⠚
        ⠀⠆⠼⠁⠂⠑⠀⠄⠼⠃⠀⠄⠼⠉⠀
        ⠀⠆⠆⠁⠀⠄⠀⠄⠉⠱⠹
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_semilinear_column_headers_3_3_2() -> Result<()> {
    // MathML uncertain: Chapter 3.3.2. Semilinear 3 by 3 in parentheses with column headers a, b, c. The headers and feet are coded as table cells, and the parentheses are not in the MathML.
    let expr = r#"<math>
        <mtable>
            <mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd><mtd><mi>c</mi></mtd></mtr>
            <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
            <mtr><mtd><mn>10</mn></mtd><mtd><mn>20</mn></mtd><mtd><mn>30</mn></mtd></mtr>
            <mtr><mtd><mn>1,5</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
        </mtable>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠆⠁⠀⠄⠃⠀⠄⠉
        ⠀⠆⠼⠁⠀⠄⠼⠃⠀⠄⠼⠉
        ⠀⠆⠼⠁⠚⠀⠄⠼⠃⠚⠀⠄⠼⠉⠚⠀
        ⠀⠆⠼⠁⠂⠑⠀⠄⠼⠃⠀⠄⠼⠉⠱⠹
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_semilinear_missing_header_3_3_2() -> Result<()> {
    // MathML uncertain: Chapter 3.3.2. Semilinear 3 by 3 in parentheses whose middle column has no header. The headers and feet are coded as table cells, and the parentheses are not in the MathML.
    let expr = r#"<math>
        <mtable>
            <mtr><mtd><mi>a</mi></mtd><mtd></mtd><mtd><mi>c</mi></mtd></mtr>
            <mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
            <mtr><mtd><mn>10</mn></mtd><mtd><mn>20</mn></mtd><mtd><mn>30</mn></mtd></mtr>
            <mtr><mtd><mn>1,5</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
        </mtable>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠉⠦⠼⠉⠱⠹
        ⠼⠎⠆⠁⠀⠄⠀⠄⠉
        ⠀⠆⠼⠁⠀⠄⠼⠃⠀⠄⠼⠉
        ⠀⠆⠼⠁⠚⠀⠄⠼⠃⠚⠀⠄⠼⠉⠚⠀
        ⠀⠆⠼⠁⠂⠑⠀⠄⠼⠃⠀⠄⠼⠉⠱⠹
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_semilinear_row_feet_3_3_2() -> Result<()> {
    // MathML uncertain: Chapter 3.3.2. Semilinear matrix in parentheses with column headers, row headers, row feet and column feet. Several cells are empty. The headers and feet are coded as table cells, and the parentheses are not in the MathML.
    let expr = r#"<math><mtable><mtr><mtd></mtd><mtd><mi>a</mi></mtd><mtd></mtd><mtd><mi>c</mi></mtd><mtd></mtd></mtr>
        <mtr><mtd><mi>A</mi></mtd><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd>
        <mtd><mn>1</mn></mtd></mtr><mtr><mtd></mtd><mtd><mn>10</mn></mtd><mtd><mn>20</mn></mtd><mtd><mn>30</mn></mtd>
        <mtd></mtd></mtr><mtr><mtd><mi>C</mi></mtd><mtd><mn>1,5</mn></mtd><mtd></mtd><mtd></mtd>
        <mtd><mn>3</mn></mtd></mtr><mtr><mtd></mtd><mtd><mi>a</mi></mtd><mtd></mtd><mtd><mi>c</mi></mtd>
        <mtd></mtd></mtr></mtable></math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠉⠦⠼⠉⠱⠹
        ⠼⠎⠆⠁⠀⠄⠀⠄⠉
        ⠀⠆⠐⠀⠨⠁⠀⠄⠼⠁⠀⠄⠼⠃⠀⠄⠼⠉⠐⠀⠼⠁
        ⠀⠆⠐⠀⠄⠼⠁⠚⠀⠄⠼⠃⠚⠀⠄⠼⠉⠚⠐
        ⠀⠆⠐⠀⠨⠉⠀⠄⠼⠁⠂⠑⠀⠄⠀⠄⠐⠀⠼⠉
        ⠀⠆⠆⠁⠀⠄⠀⠄⠉⠱⠹
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_semilinear_row_headers_3_3_2() -> Result<()> {
    // MathML uncertain: Chapter 3.3.2. Semilinear 3 by 3 in parentheses with row headers A, (none), C. The headers and feet are coded as table cells, and the parentheses are not in the MathML.
    let expr = r#"<math>
        <mtable>
            <mtr><mtd><mi>A</mi></mtd><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
            <mtr><mtd></mtd><mtd><mn>10</mn></mtd><mtd><mn>20</mn></mtd><mtd><mn>30</mn></mtd></mtr>
            <mtr><mtd><mi>C</mi></mtd><mtd><mn>1,5</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
        </mtable>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠐⠀⠨⠁⠀⠄⠼⠁⠀⠄⠼⠃⠀⠄⠼⠉
        ⠀⠆⠐⠀⠄⠼⠁⠚⠀⠄⠼⠃⠚⠀⠄⠼⠉⠚
        ⠀⠆⠐⠀⠨⠉⠀⠄⠼⠁⠂⠑⠀⠄⠼⠃⠀⠄⠼⠉⠱⠹
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_semilinear_wide_3_3_2() -> Result<()> {
    // MathML uncertain: Chapter 3.3.2. A 5 by 5 matrix in parentheses with column headers a, c, e, column feet b, d, row headers r, t, v and row feet x, t, y, in semilinear form with rows continued on the next line. The headers and feet are coded as table cells, and the parentheses are not in the MathML.
    let expr = r#"<math><mtable><mtr><mtd></mtd><mtd><mi>a</mi></mtd><mtd></mtd><mtd><mi>c</mi></mtd><mtd></mtd>
        <mtd><mi>e</mi></mtd></mtr><mtr><mtd><mi>r</mi></mtd><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd>
        <mtd><mn>3</mn></mtd><mtd><mfrac><mn>5</mn><mn>2</mn></mfrac></mtd><mtd><mn>14</mn></mtd><mtd></mtd></mtr>
        <mtr><mtd></mtd><mtd><mn>10</mn></mtd><mtd><mn>20</mn></mtd><mtd><mn>30</mn></mtd>
        <mtd><mfrac><mn>25</mn><mn>12</mn></mfrac></mtd><mtd><mi>z</mi></mtd><mtd><mi>x</mi></mtd></mtr>
        <mtr><mtd><mi>t</mi></mtd><mtd><mn>1,5</mn></mtd><mtd><mo>&#x2026;</mo></mtd><mtd><mo>&#x2026;</mo></mtd>
        <mtd><mn>545</mn></mtd><mtd><mfrac><mn>4</mn><mn>3</mn></mfrac></mtd><mtd><mi>t</mi></mtd></mtr><mtr><mtd></mtd>
        <mtd><mn>545</mn></mtd><mtd><mn>623</mn></mtd><mtd><mn>161</mn></mtd><mtd><mn>488</mn></mtd>
        <mtd><mn>487</mn></mtd><mtd><mi>y</mi></mtd></mtr><mtr><mtd><mi>v</mi></mtd><mtd><mn>115</mn></mtd>
        <mtd><mn>644</mn></mtd><mtd><mn>331</mn></mtd><mtd><mn>622</mn></mtd><mtd><mn>758</mn></mtd><mtd></mtd></mtr>
        <mtr><mtd></mtd><mtd></mtd><mtd><mi>b</mi></mtd><mtd></mtd><mtd><mi>d</mi></mtd>
        <mtd></mtd></mtr></mtable></math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠑⠦⠼⠑⠱⠹
        ⠼⠎⠆⠁⠀⠄⠀⠄⠉⠀⠄⠀⠄⠑
        ⠀⠆⠐⠀⠗⠀⠄⠼⠁⠀⠄⠼⠃⠀⠄⠼⠉⠀⠄⠼⠑⠆⠀⠄⠼⠁⠙⠐
        ⠀⠆⠐⠀⠄⠼⠁⠚⠀⠄⠼⠃⠚⠀⠄⠼⠉⠚⠀⠄⠼⠃⠑⠂⠆⠀⠄
        ⠀⠀⠄⠵⠐⠀⠭
        ⠀⠆⠐⠀⠞⠀⠄⠼⠁⠂⠑⠀⠄⠄⠄⠄⠀⠄⠄⠄⠄⠀⠄⠼⠑⠙⠑⠀⠄
        ⠀⠀⠄⠼⠙⠒⠀⠐⠀⠞
        ⠀⠆⠐⠀⠄⠼⠑⠙⠑⠀⠄⠼⠋⠃⠉⠀⠄⠼⠁⠋⠁⠀⠄⠼⠙⠓⠓⠀⠄
        ⠀⠀⠄⠼⠙⠓⠛⠐⠀⠽
        ⠀⠆⠐⠀⠧⠀⠄⠼⠁⠁⠑⠀⠄⠼⠋⠙⠙⠀⠄⠼⠉⠉⠁⠀⠄⠼⠋⠃⠃⠀⠄
        ⠀⠀⠄⠼⠛⠑⠓⠐
        ⠀⠆⠆⠀⠄⠃⠀⠄⠀⠄⠙⠀⠄⠱⠹
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_region_diagonal_3_4_1() -> Result<()> {
    // Chapter 3.4.1. The diagonal entries 1, 20 and 3 are red.
    let expr = r#"<math>
        <mo>(</mo>
        <mtable>
            <mtr><mtd><mn mathcolor='red'>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
            <mtr><mtd><mn>10</mn></mtd><mtd><mn mathcolor='red'>20</mn></mtd><mtd><mn>30</mn></mtd></mtr>
            <mtr><mtd><mn>1,5</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn mathcolor='red'>3</mn></mtd></mtr>
        </mtable>
        <mo>)</mo>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠉⠦⠼⠉⠱⠹
        ⠀⠎⠈⠔⠼⠁⠀⠀⠀⠀⠀⠼⠃⠀⠀⠀⠀⠼⠉⠀⠱
        ⠀⠇⠀⠀⠼⠁⠚⠀⠀⠈⠔⠼⠃⠚⠀⠀⠀⠼⠉⠚⠸
        ⠀⠣⠀⠀⠼⠁⠂⠑⠀⠀⠀⠼⠃⠀⠀⠈⠔⠼⠉⠀⠜
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_region_minor_3_4_1() -> Result<()> {
    // Chapter 3.4.1. The 3 by 3 matrix with the minor of a31 (2, 3, 20, 30) in red. The braille marks the region with a box.
    let expr = r#"<math><mo>(</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn mathcolor='red'>2</mn></mtd>
        <mtd><mn mathcolor='red'>3</mn></mtd></mtr><mtr><mtd><mn>10</mn></mtd><mtd><mn mathcolor='red'>20</mn></mtd>
        <mtd><mn mathcolor='red'>30</mn></mtd></mtr><mtr><mtd><mn>1,5</mn></mtd><mtd><mn>2</mn></mtd>
        <mtd><mn>3</mn></mtd></mtr></mtable><mo>)</mo></math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠉⠦⠼⠉⠱⠹
        ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠔⠒⠒⠒⠒⠒⠒⠒⠢⠀
        ⠀⠎⠀⠀⠼⠁⠀⠀⠀⠇⠀⠼⠃⠀⠼⠉⠀⠀⠱
        ⠀⠇⠀⠼⠁⠚⠀⠀⠀⠇⠼⠃⠚⠀⠼⠉⠚⠀⠸
        ⠀⠇⠀⠀⠀⠀⠀⠀⠀⠑⠒⠒⠒⠒⠒⠒⠒⠒⠺
        ⠀⠣⠀⠀⠼⠁⠂⠑⠀⠀⠼⠃⠀⠀⠼⠉⠀⠀⠜
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_region_two_boxes_3_4_1() -> Result<()> {
    // MathML uncertain: Chapter 3.4.1. The same matrix with the minor of a31 in red and a box around 10, 20, 1,5, 2. The MathML has no box.
    let expr = r#"<math><mo>(</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn mathcolor='red'>2</mn></mtd>
        <mtd><mn mathcolor='red'>3</mn></mtd></mtr><mtr><mtd><mn>10</mn></mtd><mtd><mn mathcolor='red'>20</mn></mtd>
        <mtd><mn mathcolor='red'>30</mn></mtd></mtr><mtr><mtd><mn>1,5</mn></mtd><mtd><mn>2</mn></mtd>
        <mtd><mn>3</mn></mtd></mtr></mtable><mo>)</mo></math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠉⠦⠼⠉⠱⠹
        ⠀⠀⠀⠀⠀⠀⠀⠀⠀⠔⠒⠒⠒⠒⠒⠒⠒⠒⠢⠀
        ⠀⠎⠀⠀⠀⠼⠁⠀⠀⠇⠀⠼⠃⠀⠀⠼⠉⠀⠀⠱
        ⠀⠗⠂⠂⠂⠂⠂⠂⠂⠗⠂⠂⠂⠢⠀⠀⠀⠀⠀⠸
        ⠀⠇⠀⠼⠁⠚⠀⠀⠀⠇⠼⠃⠚⠨⠀⠼⠉⠚⠀⠸
        ⠀⠇⠀⠀⠀⠀⠀⠀⠀⠑⠒⠒⠒⠺⠒⠒⠒⠒⠒⠺
        ⠀⠇⠀⠀⠼⠁⠂⠑⠀⠀⠼⠃⠀⠨⠀⠀⠼⠉⠀⠜
        ⠀⠑⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠂⠊
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_region_vertical_rule_3_4_1() -> Result<()> {
    // Chapter 3.4.1. A 2 by 4 matrix in parentheses split by a vertical rule between columns 2 and 3.
    let expr = r#"<math>
        <mo>(</mo>
        <mtable columnlines="none solid none">
            <mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd><mtd><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr>
            <mtr><mtd><mn>5</mn></mtd><mtd><mn>7</mn></mtd><mtd><mn>0</mn></mtd><mtd><mn>1</mn></mtd></mtr>
        </mtable>
        <mo>)</mo>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠃⠦⠼⠙⠱⠹
        ⠀⠎⠀⠼⠉⠀⠼⠙⠀⠇⠀⠼⠁⠀⠼⠚⠱
        ⠀⠣⠀⠼⠑⠀⠼⠛⠀⠇⠀⠼⠚⠀⠼⠁⠜
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_region_semilinear_3_4_2() -> Result<()> {
    // Chapter 3.4.2. Semilinear form of the matrix with the minor of a31 in red.
    let expr = r#"<math><mo>(</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn mathcolor='red'>2</mn></mtd>
        <mtd><mn mathcolor='red'>3</mn></mtd></mtr><mtr><mtd><mn>10</mn></mtd><mtd><mn mathcolor='red'>20</mn></mtd>
        <mtd><mn mathcolor='red'>30</mn></mtd></mtr><mtr><mtd><mn>1,5</mn></mtd><mtd><mn>2</mn></mtd>
        <mtd><mn>3</mn></mtd></mtr></mtable><mo>)</mo></math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠉⠦⠼⠉⠱⠹
        ⠼⠎⠼⠁⠈⠢⠼⠃⠀⠄⠼⠉
        ⠀⠆⠼⠁⠚⠈⠢⠼⠃⠚⠀⠄⠼⠉⠚⠀
        ⠀⠆⠼⠁⠂⠑⠀⠄⠼⠃⠀⠄⠼⠉⠱⠹
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_region_semilinear_diagonal_3_4_2() -> Result<()> {
    // Chapter 3.4.2. Semilinear form of the matrix whose diagonal entries 1, 20 and 3 are red.
    let expr = r#"<math>
        <mo>(</mo>
        <mtable>
            <mtr><mtd><mn mathcolor='red'>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>
            <mtr><mtd><mn>10</mn></mtd><mtd><mn mathcolor='red'>20</mn></mtd><mtd><mn>30</mn></mtd></mtr>
            <mtr><mtd><mn>1,5</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn mathcolor='red'>3</mn></mtd></mtr>
        </mtable>
        <mo>)</mo>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠉⠦⠼⠉⠱⠹
        ⠼⠎⠈⠔⠼⠁⠀⠄⠼⠃⠀⠄⠼⠉
        ⠀⠆⠼⠁⠚⠈⠔⠼⠃⠚⠀⠄⠼⠉⠚⠀
        ⠀⠆⠼⠁⠂⠑⠀⠄⠼⠃⠈⠔⠼⠉⠱⠹
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_region_semilinear_two_3_4_2() -> Result<()> {
    // MathML uncertain: Chapter 3.4.2. Semilinear form of the matrix with the red minor and the boxed region. The MathML has no box.
    let expr = r#"<math><mo>(</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn mathcolor='red'>2</mn></mtd>
        <mtd><mn mathcolor='red'>3</mn></mtd></mtr><mtr><mtd><mn>10</mn></mtd><mtd><mn mathcolor='red'>20</mn></mtd>
        <mtd><mn mathcolor='red'>30</mn></mtd></mtr><mtr><mtd><mn>1,5</mn></mtd><mtd><mn>2</mn></mtd>
        <mtd><mn>3</mn></mtd></mtr></mtable><mo>)</mo></math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠼⠉⠦⠼⠉⠱⠹
        ⠼⠎⠼⠁⠈⠢⠼⠃⠀⠄⠼⠉
        ⠀⠆⠘⠢⠼⠁⠚⠈⠢⠼⠃⠚⠰⠔⠼⠉⠚⠀
        ⠀⠆⠘⠢⠼⠁⠂⠑⠀⠄⠼⠃⠰⠔⠼⠉⠱⠹
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn script_4_2_1_1() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>z</mi><mprescripts/><mi>r</mi><none/></mmultiscripts></math>";
    test_braille("CMU", expr, "⠵⠠⠌⠗")?;
    return Ok(());

}

#[test]
fn script_4_2_1_2() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>z</mi><mprescripts/><none/><mi>r</mi></mmultiscripts></math>";
    test_braille("CMU", expr, "⠵⠈⠡⠗")?;
    return Ok(());

}

#[test]
fn script_4_2_1_3() -> Result<()> {
    let expr = "<math><munder><mi>z</mi><mi>r</mi></munder></math>";
    test_braille("CMU", expr, "⠵⠌⠌⠗")?;
    return Ok(());

}

#[test]
fn script_4_2_1_4() -> Result<()> {
    let expr = "<math><mover><mi>z</mi><mi>r</mi></mover></math>";
    test_braille("CMU", expr, "⠵⠡⠡⠗")?;
    return Ok(());

}

#[test]
fn script_4_2_1_5() -> Result<()> {
    let expr = "<math><msub><mi>z</mi><mi>r</mi></msub></math>";
    test_braille("CMU", expr, "⠵⠌⠗")?;
    return Ok(());

}

#[test]
fn script_4_2_1_6() -> Result<()> {
    let expr = "<math><msup><mi>z</mi><mi>r</mi></msup></math>";
    test_braille("CMU", expr, "⠵⠡⠗")?;
    return Ok(());

}

#[test]
fn script_4_2_1_7() -> Result<()> {
    // z_{n-1}
    let expr = "<math><msub><mi>z</mi><mrow><mi>n</mi><mo>-</mo><mn>1</mn></mrow></msub></math>";
    test_braille("CMU", expr, "⠵⠌⠢⠝⠤⠼⠁⠔")?;
    return Ok(());

}

#[test]
fn script_4_2_1_8() -> Result<()> {
    let expr = "<math><msup><mi>z</mi><mrow><mi>i</mi><mo>,</mo><mi>j</mi></mrow></msup></math>";
    test_braille("CMU", expr, "⠵⠡⠢⠊⠀⠂⠚⠔")?;
    return Ok(());

}

#[test]
fn script_4_2_1_9() -> Result<()> {
    // z_{i_r -1}
    let expr = "<math><msub><mi>z</mi><mrow><msub><mi>i</mi><mi>r</mi></msub><mo>-</mo><mn>1</mn></mrow></msub></math>";
    test_braille("CMU", expr, "⠵⠌⠢⠊⠌⠗⠤⠼⠁⠔")?;
    return Ok(());

}

#[test]
fn script_4_2_1_10() -> Result<()> {
    // z_i_{r-1}
    let expr = "<math><msub><mi>z</mi><msub><mi>i</mi><mrow><mi>r</mi><mo>-</mo><mn>1</mn></mrow></msub></msub></math>";
    test_braille("CMU", expr, "⠵⠌⠊⠌⠢⠗⠤⠼⠁⠔")?;
    return Ok(());

}

#[test]
fn script_4_2_1_11() -> Result<()> {
    // {}^{n-1}z
    let expr = "<math>
        <mmultiscripts><mi>z</mi><mprescripts/><none/><mrow><mi>n</mi><mo>-</mo><mn>1</mn></mrow></mmultiscripts>
        </math>";
    test_braille("CMU", expr, "⠵⠈⠡⠢⠝⠤⠼⠁⠔")?;
    return Ok(());

}

#[test]
fn script_4_2_1_12() -> Result<()> {
    // z^{-1/2}
    let expr = "<math><msup><mi>z</mi><mrow><mo>-</mo><mn>1</mn><mo>/</mo><mn>2</mn></mrow></msup></math>";
    test_braille("CMU", expr, "⠵⠡⠤⠼⠁⠆⠀")?;
    return Ok(());

}

#[test]
fn script_4_2_1_13() -> Result<()> {
    // z_i_0
    let expr = "<math><msub><mi>z</mi><msub><mi>i</mi><mn>0</mn></msub></msub></math>";
    test_braille("CMU", expr, "⠵⠌⠊⠌⠼⠚")?;
    return Ok(());

}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn numeric_subscripts_4_2_2() -> Result<()> {
    // 4.2.2: a11 a12 / a21 a22. In a two-dimensional layout, numeric subscripts are lowered numbers with no indicator.
    let expr = "<math><mtable><mtr><mtd><msub><mi>a</mi><mn>11</mn></msub></mtd><mtd><msub><mi>a</mi>
        <mn>12</mn></msub></mtd></mtr><mtr><mtd><msub><mi>a</mi><mn>21</mn></msub></mtd><mtd><msub><mi>a</mi>
        <mn>22</mn></msub></mtd></mtr></mtable></math>";
    let braille = book_braille(r#"
        ⠁⠂⠂⠀⠁⠂⠆
        ⠁⠆⠂⠀⠁⠆⠆
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn numeric_subscripts_with_comma_4_2_2() -> Result<()> {
    // 4.2.2: a1,1 a1,2 / a2,1 a2,2: the comma can be left out. In a two-dimensional layout, numeric subscripts are lowered numbers with no indicator.
    let expr = "<math><mtable><mtr><mtd><msub><mi>a</mi><mrow><mn>1</mn><mo>,</mo><mn>1</mn></mrow></msub></mtd>
        <mtd><msub><mi>a</mi><mrow><mn>1</mn><mo>,</mo><mn>2</mn></mrow></msub></mtd></mtr><mtr><mtd><msub><mi>a</mi>
        <mrow><mn>2</mn><mo>,</mo><mn>1</mn></mrow></msub></mtd><mtd><msub><mi>a</mi><mrow><mn>2</mn><mo>,</mo>
        <mn>2</mn></mrow></msub></mtd></mtr></mtable></math>";
    let braille = book_braille(r#"
        ⠁⠂⠂⠀⠁⠂⠆
        ⠁⠆⠂⠀⠁⠆⠆
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn prime_4_3_1_0() -> Result<()> {
    let expr = "<math><msup><mi>z</mi><mo>″</mo></msup></math>";
    test_braille("CMU", expr, "⠵⠳⠳")?;
    return Ok(());

}

#[test]
fn super_4_3_1_1() -> Result<()> {
    // z^{+}
    let expr = "<math><msup><mi>z</mi><mo>+</mo></msup></math>";
    test_braille("CMU", expr, "⠵⠖⠄")?;
    return Ok(());

}

#[test]
fn super_minus_4_3_1_2() -> Result<()> {
    // 4.3.1: z with a minus mark
    let expr = "<math><msup><mi>z</mi><mo>-</mo></msup></math>";
    test_braille("CMU", expr, "⠵⠤⠄")?;
    return Ok(());
}

#[test]
fn degree_4_3_1_3() -> Result<()> {
    let expr = "<math><msup><mi>z</mi><mo>°</mo></msup></math>";
    test_braille("CMU", expr, "⠵⠴⠄")?;
    return Ok(());

}

#[test]
fn super_star_4_3_1_4() -> Result<()> {
    // 4.3.1: z with an asterisk mark
    let expr = "<math><msup><mi>z</mi><mo>*</mo></msup></math>";
    test_braille("CMU", expr, "⠵⠲⠄")?;
    return Ok(());
}

#[test]
fn sup_plus_4_3_1_5() -> Result<()> {
    // z^{+++}
    let expr = "<math><msup><mi>z</mi><mrow><mo>+</mo><mo>+</mo><mo>+</mo></mrow></msup></math>";
    test_braille("CMU", expr, "⠵⠖⠖⠖⠄")?;
    return Ok(());

}

#[test]
fn sup_grave_4_3_1_6() -> Result<()> {
    // z^{``}
    let expr = "<math><msup><mi>z</mi><mrow><mo>`</mo><mo>`</mo></mrow></msup></math>";
    test_braille("CMU", expr, "⠵⠢⠢⠄")?;
    return Ok(());

}

#[test]
fn sup_star_minus_4_3_1_7() -> Result<()> {
    // z^{*-}
    let expr = "<math><msup><mi>z</mi><mrow><mo>*</mo><mo>-</mo></mrow></msup></math>";
    test_braille("CMU", expr, "⠵⠲⠤⠄")?;
    return Ok(());

}

#[test]
fn sup_4_3_1_8() -> Result<()> {
    // z^{4*}
    let expr = "<math><msup><mi>z</mi><mrow><mn>4</mn><mo>*</mo></mrow></msup></math>";
    test_braille("CMU", expr, "⠵⠡⠼⠙⠲⠄")?;
    return Ok(());

}

#[test]
fn sup_4_3_1_9() -> Result<()> {
    // z^{****} -- need to convert to 4*
    let expr = "<math><msup><mi>z</mi><mrow><mo>*</mo><mo>*</mo><mo>*</mo><mo>*</mo></mrow></msup></math>";
    test_braille("CMU", expr, "⠵⠡⠼⠙⠲⠄")?;
    return Ok(());

}

#[test]
fn sup_4_3_1_10() -> Result<()> {
    // z^\infty
    let expr = "<math><msup><mi>z</mi><mo>&#x221E;</mo></msup></math>";
    test_braille("CMU", expr, "⠵⠡⠼⠳⠄")?;
    return Ok(());

}

#[test]
fn bar_4_3_2_1() -> Result<()> {
    let expr = "<math><mover><mi>z</mi><mo>&#xAF;</mo></mover></math>";
    test_braille("CMU", expr, "⠈⠉⠵")?;
    return Ok(());

}

#[test]
fn unicode_bar_4_3_2_1() -> Result<()> {
    // Using U+2550
    let expr = "<math><mover><mi>z</mi><mo>&#x2550;</mo></mover></math>";
    test_braille("CMU", expr, "⠈⠉⠈⠉⠵")?;
    return Ok(());

}

#[test]
fn bar_4_3_2_2() -> Result<()> {
    // A double bar probably should be U+2550, but I don't know how to get a MathML generator to create this
    // Here we use nested mover's, which doesn't look great
    let expr = "<math><mover> <mover><mi>Z</mi><mo>&#xAF;</mo></mover> <mo>&#xAF;</mo></mover> </math>";
    test_braille("CMU", expr, "⠈⠉⠈⠉⠨⠵")?;
    return Ok(());

}

#[test]
fn tilde_4_3_2_3() -> Result<()> {
    let expr = "<math><mover><mi>z</mi><mo>~</mo></mover></math>";
    test_braille("CMU", expr, "⠐⠢⠵")?;
    return Ok(());

}

#[test]
fn ring_4_3_2_4() -> Result<()> {
    // 4.3.2: circle over z
    let expr = "<math><mover><mi>z</mi><mo>˚</mo></mover></math>";
    test_braille("CMU", expr, "⠈⠴⠵")?;
    return Ok(());
}

#[test]
fn frown_4_3_2_5() -> Result<()> {
    let expr = "<math><mover><mi>z</mi><mo>&#x23DC;</mo></mover></math>";
    test_braille("CMU", expr, "⠈⠒⠵")?;
    return Ok(());

}

#[test]
fn hat_4_3_2_5() -> Result<()> {
    let expr = "<math><mover><mi>z</mi><mo>^</mo></mover></math>";
    test_braille("CMU", expr, "⠰⠒⠵")?;
    return Ok(());

}

#[test]
fn caron_4_3_2_6() -> Result<()> {
    // 4.3.2: inverted circumflex over z
    let expr = "<math><mover><mi>z</mi><mo>ˇ</mo></mover></math>";
    test_braille("CMU", expr, "⠰⠤⠵")?;
    return Ok(());
}

#[test]
fn inverted_arc_4_3_2_8() -> Result<()> {
    // 4.3.2: inverted arc over z.
    // The print looks like a breve, but the book calls it "arco inverso", so it is ⏝ to match the arc (⏜) in frown_4_3_2_5.
    let expr = "<math><mover><mi>z</mi><mo>⏝</mo></mover></math>";
    test_braille("CMU", expr, "⠠⠒⠵")?;
    return Ok(());
}

#[test]
fn dot_over_capital_4_3_2_9() -> Result<()> {
    // 4.3.2: R with one dot over it
    let expr = "<math><mover><mi>R</mi><mo>˙</mo></mover></math>";
    test_braille("CMU", expr, "⠈⠨⠗")?;
    return Ok(());
}

#[test]
fn greek_dot_4_3_2_10() -> Result<()> {
    let expr = "<math><mover><mi>ζ</mi><mo>¨</mo></mover></math>";
    test_braille("CMU", expr, "⠈⠈⠈⠵")?;
    return Ok(());

}

#[test]
fn dot_4_3_2_11() -> Result<()> {
    // three dots above
    let expr = "<math><mover><mi>r</mi><mo>&#x20DB;</mo></mover></math>";
    test_braille("CMU", expr, "⠈⠈⠈⠐⠗")?;
    return Ok(());

}

#[test]
fn bar_4_3_2_12() -> Result<()> {
    let expr = "<math><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo stretchy=\"false\">&#xAF;</mo></mover></math>";
    test_braille("CMU", expr, "⠈⠉⠢⠨⠁⠨⠃⠔")?;
    return Ok(());

}

#[test]
fn bar_menclose_4_3_2_12() -> Result<()> {
    let expr = "<math><menclose notation=\"top\"><mi>A</mi><mi>B</mi></menclose></math>";
    test_braille("CMU", expr, "⠈⠉⠢⠨⠁⠨⠃⠔")?;
    return Ok(());

}

#[test]
fn bar_menclose_4_3_2_13() -> Result<()> {
    let expr = "<math><menclose notation=\"top\"><mi>z</mi><mo>''</mo></menclose></math>";
    test_braille("CMU", expr, "⠈⠉⠢⠵⠳⠳⠔")?;
    return Ok(());

}

#[test]
fn over_operator_4_3_2_14() -> Result<()> {
    let expr = "<math><mover><mi>z</mi><mrow><mo>+</mo><mo>+</mo></mrow></mover></math>";
    test_braille("CMU", expr, "⠵⠡⠡⠖⠖⠄")?;
    return Ok(());

}

#[test]
fn wavy_4_3_3_1() -> Result<()> {
    let expr = "<math><munder><mi>z</mi><mo>〰</mo></munder></math>";
    test_braille("CMU", expr, "⠂⠢⠵")?;
    return Ok(());

}

#[test]
fn underbar_4_3_3_2() -> Result<()> {
    let expr = "<math><munder><mi>z</mi><mo>_</mo></munder></math>";
    test_braille("CMU", expr, "⠠⠤⠵")?;
    return Ok(());

}

#[test]
fn underbar_4_3_3_3() -> Result<()> {
    let expr = "<math><menclose notation='bottom'><menclose notation='bottom'><mi>z</mi></menclose></menclose></math>";
    test_braille("CMU", expr, "⠠⠤⠠⠤⠵")?;
    return Ok(());

}

#[test]
fn bar_menclose_4_3_3_4() -> Result<()> {
    let expr = "<math><menclose notation=\"bottom\"><mi>a</mi><mi>b</mi></menclose></math>";
    test_braille("CMU", expr, "⠠⠤⠢⠁⠃⠔")?;
    return Ok(());

}

#[test]
fn bar_menclose_4_3_3_5() -> Result<()> {
    let expr = "<math><menclose notation=\"bottom\"><mi>z</mi><mo>''</mo></menclose></math>";
    test_braille("CMU", expr, "⠠⠤⠢⠵⠳⠳⠔")?;
    return Ok(());

}

#[test]
fn other_4_3_3_6() -> Result<()> {
    let expr = "<math><munder><mi>z</mi><mo>&lt;</mo></munder></math>";
    test_braille("CMU", expr, "⠵⠌⠌⠪⠄")?;
    return Ok(());

}

#[test]
fn scripts_4_3_4_1() -> Result<()> {
    let expr = "<math><msub><mi>z</mi><mo>+</mo></msub></math>";
    test_braille("CMU", expr, "⠵⠌⠖⠄")?;
    return Ok(());

}

#[test]
fn scripts_4_3_4_2() -> Result<()> {
    // needs to convert the "----" to "4-"
    let expr = "<math><mmultiscripts><mi>z</mi><mprescripts/>
                        <none/><mrow><mo>-</mo><mo>-</mo><mo>-</mo><mo>-</mo></mrow></mmultiscripts></math>";
    test_braille("CMU", expr, "⠵⠈⠡⠼⠙⠤⠄")?;
    return Ok(());

}

#[test]
fn scripts_4_3_4_3() -> Result<()> {
    let expr = "<math>
        <mmultiscripts>
            <mi>z</mi>
            <none/>
            <mo>″</mo>
            <mprescripts/>
            <mrow><mo>+</mo><mo>+</mo></mrow>
            <none/>
        </mmultiscripts>
    </math>";
    test_braille("CMU", expr, "⠵⠳⠳⠠⠌⠖⠖⠄")?;
    return Ok(());

}

#[test]
fn both_multiscripts_4_4_1_1() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>z</mi><mi>4</mi><mi>3</mi></mmultiscripts></math>";
    test_braille("CMU", expr, "⠵⠌⠼⠙⠡⠼⠉")?;
    return Ok(());

}

#[test]
fn both_scripts_4_4_1_1() -> Result<()> {
    let expr = "<math><msubsup><mi>z</mi><mn>4</mn><mn>3</mn></msubsup></math>";
    test_braille("CMU", expr, "⠵⠌⠼⠙⠡⠼⠉")?;
    return Ok(());

}

#[test]
fn both_multiscripts_4_4_1_2() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>z</mi><mrow><mi>i</mi><mo>,</mo><mi>j</mi></mrow><mi>2</mi></mmultiscripts>
        </math>";
    test_braille("CMU", expr, "⠵⠌⠢⠊⠀⠂⠚⠔⠡⠼⠃")?;
    return Ok(());

}

#[test]
fn both_scripts_4_4_1_2() -> Result<()> {
    let expr = "<math><msubsup><mi>z</mi><mrow><mi>i</mi><mo>,</mo><mi>j</mi></mrow><mn>2</mn></msubsup></math>";
    test_braille("CMU", expr, "⠵⠌⠢⠊⠀⠂⠚⠔⠡⠼⠃")?;
    return Ok(());

}

#[test]
fn both_scripts_4_4_1_3() -> Result<()> {
    let expr = "<math><msubsup><mi>z</mi><mn>0</mn><mo>'</mo></msubsup></math>";
    test_braille("CMU", expr, "⠵⠳⠌⠼⠚")?;
    return Ok(());

}

#[test]
fn both_scripts_4_4_1_4() -> Result<()> {
    let expr = "<math><msup><mrow><mi>z</mi><mo>'</mo></mrow><mn>3</mn></msup></math>";
    test_braille("CMU", expr, "⠵⠳⠡⠼⠉")?;
    return Ok(());

}

#[test]
fn both_scripts_4_4_1_5() -> Result<()> {
    let expr = "<math><mover><msub><mi>z</mi><mn>0</mn></msub><mo>&#x2015;</mo></mover></math>";
    test_braille("CMU", expr, "⠈⠉⠢⠵⠌⠼⠚⠔")?;
    return Ok(());

}

#[test]
fn both_scripts_4_4_1_6() -> Result<()> {
    let expr = "<math>
        <msup>
        <mover>
            <mrow>
            <mo>(</mo>
            <msubsup><mi>z</mi><mn>0</mn><mi>&#x2032;</mi></msubsup>
            <mo>)</mo>
            </mrow>
            <mo>&#x2015;</mo>
        </mover>
        <mn>2</mn>
        </msup>
    </math>";
    test_braille("CMU", expr, "⠈⠉⠣⠵⠳⠌⠼⠚⠜⠡⠼⠃")?;
    return Ok(());

}

#[test]
fn both_scripts_4_4_1_7() -> Result<()> {
    let expr = "<math><msup>
            <mover><msubsup><mi>z</mi><mn>0</mn><mi>&#x2032;</mi></msubsup><mo>&#x2015;</mo></mover>
            <mn>2</mn>
        </msup></math>";
    test_braille("CMU", expr, "⠈⠉⠢⠵⠳⠌⠼⠚⠔⠡⠼⠃")?;
    return Ok(());

}

#[test]
fn mmultiscripts_4_4_2_1() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>T</mi><mi>r</mi><none/><none/><mi>s</mi></mmultiscripts></math>";
    test_braille("CMU", expr, "⠨⠞⠌⠗⠘⠡⠎")?;
    return Ok(());

}

#[test]
fn scripts_4_4_2_1() -> Result<()> {
    let expr = "<math><msup><msub><mi>T</mi><mi>r</mi></msub><mi>s</mi></msup></math>";
    test_braille("CMU", expr, "⠨⠞⠌⠗⠘⠡⠎")?;
    return Ok(());

}

#[test]
fn mmultiscripts_4_4_2_2() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>T</mi><none/><mi>r</mi><mi>s</mi><none/></mmultiscripts></math>";
    test_braille("CMU", expr, "⠨⠞⠡⠗⠰⠌⠎")?;
    return Ok(());

}

#[test]
fn scripts_4_4_2_2() -> Result<()> {
    let expr = "<math><msub><msup><mi>T</mi><mi>r</mi></msup><mi>s</mi></msub></math>";
    test_braille("CMU", expr, "⠨⠞⠡⠗⠰⠌⠎")?;
    return Ok(());

}

#[test]
fn multi_scripts_4_4_2_3() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>T</mi><mi>s</mi><mi>r</mi></mmultiscripts></math>";
    test_braille("CMU", expr, "⠨⠞⠌⠎⠡⠗")?;
    return Ok(());

}

#[test]
fn scripts_4_4_2_3() -> Result<()> {
    let expr = "<math><msubsup><mi>T</mi><mi>s</mi><mi>r</mi></msubsup></math>";
    test_braille("CMU", expr, "⠨⠞⠌⠎⠡⠗")?;
    return Ok(());

}

#[test]
fn arith_5_1_1() -> Result<()> {
    let expr = "<math><mn>6</mn><mo>+</mo><mn>2</mn></math>";
    test_braille("CMU", expr, "⠼⠋⠖⠼⠃")?;
    return Ok(());

}

#[test]
fn arith_5_1_2() -> Result<()> {
    let expr = "<math><mn>6</mn><mo>-</mo><mn>2</mn></math>";
    test_braille("CMU", expr, "⠼⠋⠤⠼⠃")?;
    return Ok(());

}

#[test]
fn arith_5_1_3() -> Result<()> {
    let expr = "<math><mn>6</mn><mo>×</mo><mn>2</mn></math>";
    test_braille("CMU", expr, "⠼⠋⠦⠼⠃")?;
    return Ok(());

}

#[test]
fn arith_5_1_4() -> Result<()> {
    let expr = "<math><mn>6</mn><mo>·</mo><mn>2</mn></math>";
    test_braille("CMU", expr, "⠼⠋⠠⠀⠼⠃")?;
    return Ok(());

}

#[test]
fn arith_5_1_5() -> Result<()> {
    let expr = "<math><mn>6</mn><mo>⊚</mo><mn>2</mn></math>";
    test_braille("CMU", expr, "⠼⠋⠰⠄⠼⠃")?;
    return Ok(());

}

#[test]
fn arith_5_1_6() -> Result<()> {
    let expr = "<math><mn>3</mn><mi>b</mi></math>";
    test_braille("CMU", expr, "⠼⠉⠐⠃")?;
    return Ok(());

}

#[test]
fn arith_5_1_7() -> Result<()> {
    let expr = "<math><mn>3</mn><mi>a</mi><mo>+</mo><mn>5</mn><mi>x</mi></math>";
    test_braille("CMU", expr, "⠼⠉⠐⠁⠖⠼⠑⠭")?;
    return Ok(());

}

#[test]
fn arith_5_1_8() -> Result<()> {
    // 5.1: a+b-c
    let expr = "<math><mi>a</mi><mo>+</mo><mi>b</mi><mo>-</mo><mi>c</mi></math>";
    test_braille("CMU", expr, "⠁⠖⠃⠤⠉")?;
    return Ok(());
}

#[test]
fn arith_5_1_9() -> Result<()> {
    let expr = "<math><mi>x</mi><mo>&#xB7;</mo><mi>y</mi></math>";
    test_braille("CMU", expr, "⠭⠠⠀⠽")?;
    return Ok(());

}

#[test]
fn arith_5_1_10() -> Result<()> {
    // 5.1: x⊚y (x operated with y)
    let expr = "<math><mi>x</mi><mo>⊚</mo><mi>y</mi></math>";
    test_braille("CMU", expr, "⠭⠰⠄⠽")?;
    return Ok(());
}

#[test]
fn arith_5_1_11() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>:</mo><mn>4</mn></math>";
    test_braille("CMU", expr, "⠼⠉⠐⠂⠼⠙")?;
    return Ok(());

}

#[test]
fn arith_5_1_12() -> Result<()> {
    // 5.1: a/c with a horizontal bar
    let expr = "<math><mfrac><mi>a</mi><mi>c</mi></mfrac></math>";
    test_braille("CMU", expr, "⠁⠲⠉")?;
    return Ok(());
}

#[test]
fn arith_5_1_13() -> Result<()> {
    // 5.1: a/c multiplied by x. Only the letters next to the bar are in the fraction, so there is no grouping.
    let expr = "<math><mfrac><mi>a</mi><mi>c</mi></mfrac><mi>x</mi></math>";
    test_braille("CMU", expr, "⠁⠲⠉⠭")?;
    return Ok(());
}

#[test]
fn arith_5_1_14() -> Result<()> {
    let expr = "<math><mfrac><mi>a</mi><mrow><mi>c</mi><mo>·</mo><mi>x</mi></mrow></mfrac></math>";
    test_braille("CMU", expr, "⠁⠲⠢⠉⠠⠀⠭⠔")?;
    return Ok(());

}

#[test]
fn arith_5_1_15() -> Result<()> {
    let expr = "<math><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>c</mi></mfrac></math>";
    test_braille("CMU", expr, "⠢⠁⠖⠃⠔⠲⠉")?;
    return Ok(());

}

#[test]
fn arith_5_1_16() -> Result<()> {
    let expr = "<math><mfrac>
        <mrow><mi>a</mi><mo>+</mo><mfrac><mi>b</mi><mi>c</mi></mfrac></mrow>
        <mrow><mi>d</mi><mo>+</mo><mi>e</mi></mrow>
    </mfrac></math>";
    test_braille("CMU", expr, "⠢⠁⠖⠃⠲⠉⠔⠲⠢⠙⠖⠑⠔")?;
    return Ok(());

}

#[test]
fn arith_5_1_17() -> Result<()> {
    let expr = "<math><mi>a</mi><mo>+</mo><mi>b</mi><mo>/</mo><mi>c</mi></math>";
    test_braille("CMU", expr, "⠁⠖⠃⠲⠉")?;
    return Ok(());

}

#[test]
fn arith_5_1_18() -> Result<()> {
    let expr = "<math><mfrac>
        <mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mrow><mi>c</mi><mo>+</mo><mi>d</mi></mrow></mfrac>
        <mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow>
    </mfrac></math>";
    test_braille("CMU", expr, "⠢⠢⠁⠖⠃⠔⠲⠢⠉⠖⠙⠔⠔⠲⠢⠭⠖⠽⠔")?;
    return Ok(());

}

#[test]
fn arith_5_1_19() -> Result<()> {
    let expr = "<math>
        <mfrac><mn>3</mn><mn>5</mn></mfrac><mo>&#xB7;</mo>
        <mfrac><mn>2</mn><mn>7</mn></mfrac><mo>=</mo>
        <mfrac><mn>6</mn><mn>35</mn></mfrac></math>";
    // corrected: output corresponds to using 'x', not '·' as shown in example
    test_braille("CMU", expr, "⠼⠉⠢⠀⠠⠀⠼⠃⠶⠀⠶⠼⠋⠒⠢⠀")?;
    return Ok(());

}

#[test]
fn root_5_2_1_1() -> Result<()> {
    let expr = "<math><mroot><mn>8</mn><mn>3</mn></mroot></math>";
    test_braille("CMU", expr, "⠫⠼⠉⠱⠼⠓")?;
    return Ok(());

}

#[test]
fn root_5_2_1_2() -> Result<()> {
    let expr = "<math><msqrt><mn>8</mn></msqrt></math>";
    test_braille("CMU", expr, "⠫⠱⠼⠓")?;
    return Ok(());

}

#[test]
fn root_5_2_1_4() -> Result<()> {
    let expr = "<math><mroot><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>n</mi></mroot></math>";
    test_braille("CMU", expr, "⠫⠝⠱⠢⠁⠖⠃⠔")?;
    return Ok(());

}

#[test]
fn root_5_2_1_5() -> Result<()> {
    let expr = "<math><mroot><mi>a</mi><mi>n</mi></mroot><mo>+</mo><mi>b</mi></math>";
    test_braille("CMU", expr, "⠫⠝⠱⠁⠖⠃")?;
    return Ok(());

}

#[test]
fn root_5_2_1_6() -> Result<()> {
    let expr = "<math><mroot><mi>a</mi><mi>n</mi></mroot><mo>+</mo><mi>b</mi></math>";
    test_braille("CMU", expr, "⠫⠝⠱⠁⠖⠃")?;
    return Ok(());

}

#[test]
fn root_5_2_1_7() -> Result<()> {
    let expr = "<math><mroot><mfrac><mi>a</mi><mi>b</mi></mfrac><mrow><mi>n</mi><mo>-</mo><mn>1</mn></mrow></mroot>
        </math>";
    test_braille("CMU", expr, "⠫⠝⠤⠼⠁⠱⠢⠁⠲⠃⠔")?;
    return Ok(());

}

#[test]
fn root_5_2_1_8() -> Result<()> {
    // \sqrt{ \sqrt{8} }
    let expr = "<math><msqrt><msqrt><mn>16</mn></msqrt></msqrt></math>";
    test_braille("CMU", expr, "⠫⠱⠫⠱⠼⠁⠋")?;
    return Ok(());

}

#[test]
fn root_5_2_1_9() -> Result<()> {
    // \sqrt{ x^2+y^2 }
    let expr = "<math><msqrt><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></msqrt>
        </math>";
    test_braille("CMU", expr, "⠫⠱⠢⠭⠡⠼⠃⠖⠽⠡⠼⠃⠔")?;
    return Ok(());

}

#[test]
fn root_5_2_1_10() -> Result<()> {
    let expr = "<math>
        <mroot><mrow><mn>3</mn><msup><mi>a</mi><mn>2</mn></msup><mo>-</mo><mi>a</mi></mrow><mn>3</mn></mroot><mo>+</mo>
        <mn>9</mn></math>";
    test_braille("CMU", expr, "⠫⠼⠉⠱⠢⠼⠉⠐⠁⠡⠼⠃⠤⠁⠔⠖⠼⠊")?;
    return Ok(());

}

#[test]
fn power_5_2_1() -> Result<()> {
    // 5.2.1: x squared
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup></math>";
    test_braille("CMU", expr, "⠭⠡⠼⠃")?;
    return Ok(());
}

#[test]
fn power_5_2_2() -> Result<()> {
    // 5.2.1: x to the n
    let expr = "<math><msup><mi>x</mi><mi>n</mi></msup></math>";
    test_braille("CMU", expr, "⠭⠡⠝")?;
    return Ok(());
}

#[test]
fn power_5_2_3() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup></math>";
    test_braille("CMU", expr, "⠭⠡⠤⠼⠁")?;
    return Ok(());

}

#[test]
fn power_5_2_4() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mfrac><mn>1</mn><mn>2</mn></mfrac></msup></math>";
    test_braille("CMU", expr, "⠭⠡⠼⠁⠆⠀")?;
    return Ok(());

}

#[test]
fn power_5_2_5() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow></msup></math>";
    test_braille("CMU", expr, "⠭⠡⠢⠁⠖⠃⠔")?;
    return Ok(());

}

#[test]
fn power_5_2_6() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mrow><mo>-</mo><mo>(</mo><mi>a</mi><mo>+</mo><mi>b</mi><mo>)</mo></mrow></msup>
        </math>";
    test_braille("CMU", expr, "⠭⠡⠤⠣⠁⠖⠃⠜")?;
    return Ok(());

}

#[test]
fn power_5_2_7() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><msup><mi>n</mi><mn>2</mn></msup></msup></math>";
    test_braille("CMU", expr, "⠭⠡⠝⠡⠼⠃")?;
    return Ok(());

}

#[test]
fn power_5_2_8() -> Result<()> {
    let expr = "<math><mn>7</mn><msup><mi>x</mi><mn>3</mn></msup><mo>-</mo>
                <mn>2</mn><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mi>x</mi><mo>+</mo><mn>1</mn></math>";
    test_braille("CMU", expr, "⠼⠛⠭⠡⠼⠉⠤⠼⠃⠭⠡⠼⠃⠖⠭⠖⠼⠁")?;
    return Ok(());

}

#[test]
fn power_5_2_9() -> Result<()> {
    let expr = "<math><mn>3</mn><mi>a</mi><mo>+</mo><mfrac><mn>1</mn><mn>2</mn></mfrac><msup><mi>x</mi><mn>2</mn></msup>
        <msup><mi>y</mi><mn>3</mn></msup></math>";
    test_braille("CMU", expr, "⠼⠉⠐⠁⠖⠼⠁⠆⠀⠭⠡⠼⠃⠽⠡⠼⠉")?;
    return Ok(());

}

#[test]
fn power_5_2_10() -> Result<()> {
    // 5.2.1: (x²+1)/(x²-1)
    let expr = "<math><mfrac><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>1</mn></mrow><mrow><msup><mi>x</mi>
        <mn>2</mn></msup><mo>-</mo><mn>1</mn></mrow></mfrac></math>";
    test_braille("CMU", expr, "⠢⠭⠡⠼⠃⠖⠼⠁⠔⠲⠢⠭⠡⠼⠃⠤⠼⠁⠔")?;
    return Ok(());
}

#[test]
fn power_5_2_11() -> Result<()> {
    // 4/3a^2
    let expr = "<math><mfrac><mn>4</mn><mrow><mn>3</mn><msup><mi>a</mi><mn>2</mn></msup></mrow></mfrac></math>";
    test_braille("CMU", expr, "⠼⠙⠲⠢⠼⠉⠐⠁⠡⠼⠃⠔")?;
    return Ok(());

}

#[test]
fn power_5_2_12() -> Result<()> {
    // x^a+b
    let expr = "<math><msup><mi>x</mi><mi>a</mi></msup><mo>+</mo><mi>b</mi></math>";
    test_braille("CMU", expr, "⠭⠡⠁⠖⠃")?;
    return Ok(());

}

#[test]
fn factorial_5_3_1() -> Result<()> {
    let expr = "<math><mi>n</mi><mo>!</mo></math>";
    test_braille("CMU", expr, "⠝⠘⠄")?;
    return Ok(());

}

#[test]
fn double_factorial_5_3_2() -> Result<()> {
    // 5.3: double factorial of n
    let expr = "<math><mi>n</mi><mo>!</mo><mo>!</mo></math>";
    test_braille("CMU", expr, "⠝⠘⠄⠘⠄")?;
    return Ok(());
}

#[test]
fn binomial_5_3_3() -> Result<()> {
    let expr = "<math><mrow>
        <mo>(</mo>
        <mfrac linethickness='0'><mi>n</mi><mi>r</mi></mfrac>
        <mo>)</mo>
    </mrow></math>";
    test_braille("CMU", expr, "⠨⠣⠝⠒⠗⠜")?;
    return Ok(());

}

#[test]
fn sqrt_5_3_3() -> Result<()> {
    let expr = "<math><msqrt><mi>x</mi></msqrt></math>";
    test_braille("CMU", expr, "⠫⠱⠭")?;
    return Ok(());

}

#[test]
fn binomial_5_3_4() -> Result<()> {
    let expr = "<math>
        <msubsup><mi>C</mi><mi>n</mi><mi>k</mi></msubsup>
        <mo>=</mo>
        <mrow><mo>(</mo><mfrac linethickness='0'><mi>n</mi><mi>k</mi></mfrac><mo>)</mo></mrow>
        <mo>=</mo>
        <mfrac>
        <mrow><mi>n</mi><mo>!</mo></mrow>
        <mrow><mi>k</mi><mo>!</mo><mo>(</mo><mi>n</mi><mo>&#x2212;</mo><mi>k</mi><mo>)</mo><mo>!</mo></mrow>
        </mfrac>
    </math>";
    test_braille("CMU", expr, "⠨⠉⠌⠝⠡⠅⠶⠨⠣⠝⠒⠅⠜⠶⠝⠘⠄⠲⠢⠅⠘⠄⠣⠝⠤⠅⠜⠘⠄⠔")?;
    return Ok(());

}

#[test]
fn binomial_5_3_5() -> Result<()> {
    let expr = "<math><mi>C</mi><msubsup><mi>R</mi><mi>n</mi><mi>k</mi></msubsup><mo>=</mo><mrow><mo>(</mo>
        <mfrac linethickness='0'><mrow><mi>n</mi><mo>+</mo><mi>k</mi><mo>&#x2212;</mo><mn>1</mn></mrow>
        <mi>k</mi></mfrac><mo>)</mo></mrow></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠗⠌⠝⠡⠅⠶⠨⠣⠝⠖⠅⠤⠼⠁⠒⠅⠜")?;
    return Ok(());

}

#[test]
fn variation_5_3_6() -> Result<()> {
    let expr = "<math><msubsup><mi>V</mi><mi>n</mi><mi>k</mi></msubsup><mo>=</mo>
        <msup><mi>n</mi><menclose notation='bottom'><mi>k</mi></menclose></msup><mo>=</mo><mfrac><mrow><mi>n</mi>
        <mo>!</mo></mrow><mrow><mo>(</mo><mi>n</mi><mo>-</mo><mi>k</mi><mo>)</mo><mo>!</mo></mrow></mfrac></math>";
    test_braille("CMU", expr, "⠨⠧⠌⠝⠡⠅⠶⠝⠡⠠⠤⠅⠶⠝⠘⠄⠲⠣⠝⠤⠅⠜⠘⠄")?;
    return Ok(());

}

#[test]
fn variation_5_3_7() -> Result<()> {
    // 5.3: variations with repetition
    let expr = "<math><mi>V</mi><msubsup><mi>R</mi><mi>n</mi><mi>k</mi></msubsup><mo>=</mo><msup><mi>n</mi>
        <mi>k</mi></msup></math>";
    test_braille("CMU", expr, "⠨⠧⠨⠗⠌⠝⠡⠅⠶⠝⠡⠅")?;
    return Ok(());
}

#[test]
fn variation_5_3_8() -> Result<()> {
    let expr = "<math>
        <msub><mi>V</mi><mrow><mi>n</mi><mo>,</mo><mi>k</mi></mrow></msub><mo>=</mo>
        <mi>n</mi><mo>(</mo><mi>n</mi><mo>-</mo><mn>1</mn><mo>)</mo>
        <mo>(</mo><mi>n</mi><mo>-</mo><mn>2</mn><mo>)</mo><mo>&#x2026;</mo>
        <mo>(</mo><mi>n</mi><mo>-</mo><mi>k</mi><mo>+</mo><mn>1</mn><mo>)</mo></math>";
    test_braille("CMU", expr, "⠨⠧⠌⠢⠝⠀⠂⠅⠔⠶⠝⠣⠝⠤⠼⠁⠜⠣⠝⠤⠼⠃⠜⠄⠄⠄⠣⠝⠤⠅⠖⠼⠁⠜")?;
    return Ok(());

}

#[test]
fn operators_5_4_1() -> Result<()> {
    let expr = "<math><mn>6</mn><mo>&#xB1;</mo><mn>2</mn></math>";
    test_braille("CMU", expr, "⠼⠋⠖⠒⠤⠼⠃")?;
    return Ok(());

}

#[test]
fn operators_5_4_2() -> Result<()> {
    let expr = "<math><mn>21</mn><mo>%</mo></math>";
    test_braille("CMU", expr, "⠼⠃⠁⠸⠴")?;
    return Ok(());

}

#[test]
fn operators_5_4_3() -> Result<()> {
    let expr = "<math><mo>|</mo><mo>α</mo><mo>|</mo><mo>=</mo><mn>1</mn></math>";
    test_braille("CMU", expr, "⠸⠈⠁⠸⠀⠶⠼⠁")?;
    return Ok(());

}

#[test]
fn absolute_value_5_4() -> Result<()> {
    // 5.4: |x|=1. "x" has dots 1 and 3, so a blank comes after the opening bar.
    let expr = "<math><mrow><mo>|</mo><mi>x</mi><mo>|</mo></mrow><mo>=</mo><mn>1</mn></math>";
    test_braille("CMU", expr, "⠸⠀⠭⠸⠀⠶⠼⠁")?;
    return Ok(());
}

#[test]
fn gcd_5_5() -> Result<()> {
    // Chapter 5.5. m.c.d.(28, 34). The braille writes mcd as a function name ending in dot 3, not with periods between the letters.
    let expr = "<math><mi>mcd</mi><mo>(</mo><mn>28</mn><mo>,</mo><mn>34</mn><mo>)</mo></math>";
    test_braille("CMU", expr, "⠍⠉⠙⠄⠣⠼⠃⠓⠀⠂⠼⠉⠙⠜")?;
    return Ok(());
}

#[test]
fn max_5_5() -> Result<()> {
    // Chapter 5.5. máx.[28; 36]. The braille is m, a-acute, x, then the terminator dot.
    let expr = "<math><mi>m&#xE1;x</mi><mo>[</mo><mn>28</mn><mo>;</mo><mn>36</mn><mo>]</mo></math>";
    test_braille("CMU", expr, "⠍⠷⠭⠄⠷⠼⠃⠓⠀⠆⠼⠉⠋⠾")?;
    return Ok(());
}

#[test]
fn sum_5_5_1_1() -> Result<()> {
    let expr = "<math><munderover><mo>&#x2211;</mo><mrow><mi>j</mi><mo>=</mo><mn>1</mn></mrow><mn>4</mn></munderover>
        <msup><mi>j</mi><mn>2</mn></msup></math>";
    test_braille("CMU", expr, "⠘⠎⠚⠶⠼⠁⠒⠼⠙⠱⠚⠡⠼⠃")?;
    return Ok(());

}

#[test]
fn sum_5_5_1_2() -> Result<()> {
    let expr = "<math><msub><mo>&#x2211;</mo><mrow><mo>(</mo><mn>1</mn><mo>&#x2264;</mo><mi>j</mi><mo>&#x2264;</mo>
        <mn>4</mn><mo>)</mo></mrow></msub><msup><mi>j</mi><mn>2</mn></msup></math>";
    test_braille("CMU", expr, "⠘⠎⠼⠁⠪⠶⠚⠪⠶⠼⠙⠱⠚⠡⠼⠃")?;
    return Ok(());

}

#[test]
fn product_5_5_2_1() -> Result<()> {
    let expr = "<math><munderover><mo>&#x220F;</mo><mrow><mi>j</mi><mo>=</mo><mn>1</mn></mrow><mi>n</mi></munderover>
            <msub><mi>S</mi><mi>j</mi></msub></math>";
    test_braille("CMU", expr, "⠘⠏⠚⠶⠼⠁⠒⠝⠱⠨⠎⠌⠚")?;
    return Ok(());

}

#[test]
fn product_5_5_2_2() -> Result<()> {
    let expr = "<math>
        <msub><mo>&#x220F;</mo><mrow><mn>1</mn><mo>&#x2264;</mo><mi>j</mi><mo>&#x2264;</mo><mi>n</mi></mrow></msub>
        <msub><mi>S</mi><mi>j</mi></msub></math>";
    test_braille("CMU", expr, "⠘⠏⠼⠁⠪⠶⠚⠪⠶⠝⠱⠨⠎⠌⠚")?;
    return Ok(());

}

#[test]
fn coproduct_5_5_3_1() -> Result<()> {
    let expr = "<math><mi>X</mi><mo>=</mo>
        <munder><mo>&#x2210;</mo><mrow><mi>j</mi><mo>&#x2208;</mo><mi>J</mi></mrow></munder>
        <msub><mi>X</mi><mi>j</mi></msub></math>";
    test_braille("CMU", expr, "⠨⠭⠶⠘⠻⠚⠣⠂⠨⠚⠱⠨⠭⠌⠚")?;
    return Ok(());

}

#[test]
#[ignore = "spatial-braille: CMU two-dimensional layout is not implemented yet"]
fn matrix_sum_5_6() -> Result<()> {
    // Chapter 5.6. A + B equals the third matrix, laid out spatially. A is [[-2, 4], [2, 6], [0, -1]] and B is [[2, 1], [-3, 5], [-1, 0]].
    let expr = r#"<math>
        <mi>A</mi><mo>+</mo><mi>B</mi><mo>=</mo>
        <mo>(</mo>
        <mtable>
            <mtr><mtd><mo>&#x2212;</mo><mn>2</mn></mtd><mtd><mn>4</mn></mtd></mtr>
            <mtr><mtd><mn>2</mn></mtd><mtd><mn>6</mn></mtd></mtr>
            <mtr><mtd><mn>0</mn></mtd><mtd><mo>&#x2212;</mo><mn>1</mn></mtd></mtr>
        </mtable>
        <mo>)</mo>
        <mo>+</mo>
        <mo>(</mo>
        <mtable>
            <mtr><mtd><mn>2</mn></mtd><mtd><mn>1</mn></mtd></mtr>
            <mtr><mtd><mo>&#x2212;</mo><mn>3</mn></mtd><mtd><mn>5</mn></mtd></mtr>
            <mtr><mtd><mo>&#x2212;</mo><mn>1</mn></mtd><mtd><mn>0</mn></mtd></mtr>
        </mtable>
        <mo>)</mo>
        <mo>=</mo>
        <mo>(</mo>
        <mtable>
            <mtr><mtd><mn>0</mn></mtd><mtd><mn>5</mn></mtd></mtr>
            <mtr><mtd><mo>&#x2212;</mo><mn>1</mn></mtd><mtd><mn>11</mn></mtd></mtr>
            <mtr><mtd><mo>&#x2212;</mo><mn>1</mn></mtd><mtd><mo>&#x2212;</mo><mn>1</mn></mtd></mtr>
        </mtable>
        <mo>)</mo>
    </math>"#;
    let braille = book_braille(r#"
        ⠼⠎⠨⠁⠖⠨⠃⠱⠹⠶
        ⠀⠎⠤⠼⠃⠀⠀⠼⠙⠱⠀⠀⠀⠎⠀⠼⠃⠀⠼⠁⠱⠀⠀⠀⠎⠀⠼⠚⠀⠀⠼⠑⠱
        ⠀⠇⠀⠼⠃⠀⠀⠼⠋⠸⠀⠖⠀⠇⠤⠼⠉⠀⠼⠑⠸⠀⠶⠀⠇⠤⠼⠁⠀⠼⠁⠁⠸
        ⠀⠣⠀⠼⠚⠀⠤⠼⠁⠜⠀⠀⠀⠣⠤⠼⠁⠀⠼⠚⠜⠀⠀⠀⠣⠤⠼⠁⠀⠤⠼⠁⠜
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn relations_6_1_1() -> Result<()> {
    let expr = "<math><mi>p</mi><mo>≔</mo><mi>m</mi><mo>&#xB7;</mo><mi>v</mi></math>";
    test_braille("CMU", expr, "⠏⠰⠶⠍⠠⠀⠧")?;
    return Ok(());

}

#[test]
fn relations_6_1_2() -> Result<()> {
    let expr = "<math><mi>A</mi><mo>&#x2248;</mo><mi>B</mi></math>";
    test_braille("CMU", expr, "⠨⠁⠐⠶⠄⠨⠃")?;
    return Ok(());

}

#[test]
fn relations_6_1_3() -> Result<()> {
    let expr = "<math><mn>4</mn><mo>&#x2236;</mo><mn>3</mn><mo>&#x2237;</mo><mn>8</mn><mo>&#x2236;</mo>
        <mn>6</mn></math>";
    test_braille("CMU", expr, "⠼⠙⠐⠂⠼⠉⠰⠆⠼⠓⠐⠂⠼⠋")?;
    return Ok(());

}

#[test]
fn complement_operator_7_2() -> Result<()> {
    // 7.2: complement of A, printed as a C with the subscript A.
    // The MathML has "∁" (U+2201) because a plain C with a subscript is also a variable.
    let expr = "<math><msub><mo>∁</mo><mi>A</mi></msub></math>";
    test_braille("CMU", expr, "⠰⠉⠨⠁")?;
    return Ok(());
}

#[test]
fn complement_operator_variants() -> Result<()> {
    // Not from the book: "∁" before the set, a set with an operator, and the complement of A in U (the subscript is U, so it is needed).
    test_braille("CMU", "<math><mo>∁</mo><mi>A</mi></math>", "⠰⠉⠨⠁")?;
    let expr = "<math><msub><mo>∁</mo><mrow><mi>A</mi><mo>∪</mo><mi>B</mi></mrow></msub></math>";
    test_braille("CMU", expr, "⠰⠉⠢⠨⠁⠸⠜⠨⠃⠔")?;
    let expr = "<math><msub><mo>∁</mo><mi>U</mi></msub><mi>A</mi></math>";
    test_braille("CMU", expr, "⠰⠉⠌⠨⠥⠨⠁")?;
    return Ok(());
}

#[test]
fn complement_prime_7_2() -> Result<()> {
    // 7.2: complement of A, written as A′
    let expr = "<math><msup><mi>A</mi><mo>′</mo></msup></math>";
    test_braille("CMU", expr, "⠨⠁⠳")?;
    return Ok(());
}

#[test]
fn complement_bar_7_2() -> Result<()> {
    // 7.2: complement of A, written with a bar
    let expr = "<math><mover><mi>A</mi><mo>¯</mo></mover></math>";
    test_braille("CMU", expr, "⠈⠉⠨⠁")?;
    return Ok(());
}

#[test]
fn set_7_2_0() -> Result<()> {
    // 7.2: A = {2, 4, 6, 8, 10}
    let expr = "<math><mi>A</mi><mo>=</mo><mo>{</mo><mn>2</mn><mo>,</mo><mn>4</mn><mo>,</mo><mn>6</mn><mo>,</mo>
        <mn>8</mn><mo>,</mo><mn>10</mn><mo>}</mo></math>";
    test_braille("CMU", expr, "⠨⠁⠶⠐⠇⠼⠃⠀⠂⠼⠙⠀⠂⠼⠋⠀⠂⠼⠓⠀⠂⠼⠁⠚⠸⠂")?;
    return Ok(());
}

#[test]
fn set_7_2_1() -> Result<()> {
    let expr = "<math><mi>B</mi><mo>=</mo><mo>{</mo><mi>x</mi><mo>:</mo><mo>&#xA0;</mo><mi>x</mi><mo>∈</mo><mi>ℕ</mi>
        <mo>,</mo><mi>x</mi><mo>&lt;</mo><mn>7</mn><mo>}</mo></math>";
    test_braille("CMU", expr, "⠨⠃⠶⠐⠇⠭⠐⠂⠭⠣⠂⠸⠝⠀⠂⠭⠪⠼⠛⠸⠂")?;
    return Ok(());

}

#[test]
fn set_7_2_2() -> Result<()> {
    let expr = "<math><mi>A</mi><mo>&#x2229;</mo><mi>B</mi><mo>=</mo><mo>{</mo><mn>2</mn><mo>,</mo><mn>4</mn><mo>,</mo>
        <mn>6</mn><mo>}</mo></math>";
    test_braille("CMU", expr, "⠨⠁⠸⠱⠨⠃⠶⠐⠇⠼⠃⠀⠂⠼⠙⠀⠂⠼⠋⠸⠂")?;
    return Ok(());

}

#[test]
fn set_7_2_3() -> Result<()> {
    let expr = "<math><msub><mi>⋃</mi><mrow><mi>j</mi><mo>∈</mo><mi>I</mi></mrow></msub>
        <msub><mi>A</mi><mi>j</mi></msub></math>";
    test_braille("CMU", expr, "⠿⠜⠚⠣⠂⠨⠊⠱⠨⠁⠌⠚")?;
    return Ok(());

}

#[test]
fn relation_7_3() -> Result<()> {
    // 7.3: x is related to y by ℜ
    let expr = "<math><mi>x</mi><mo>ℜ</mo><mi>y</mi></math>";
    test_braille("CMU", expr, "⠭⠰⠗⠽")?;
    return Ok(());
}

#[test]
fn logic_8_2_1() -> Result<()> {
    let expr = "<math><mo>&#x2200;</mo><mi>p</mi><mo>,</mo><mi>q</mi><mo>&#xAC;</mo><mo>(</mo><mi>p</mi>
        <mo>&#x2227;</mo><mi>q</mi><mo>)</mo><mo>⟺</mo><mo>&#xAC;</mo><mi>p</mi><mo>&#x2228;</mo><mo>&#xAC;</mo>
        <mi>q</mi></math>";
    test_braille("CMU", expr, "⠨⠄⠏⠀⠂⠟⠠⠄⠣⠏⠸⠢⠟⠜⠪⠒⠕⠠⠄⠏⠸⠊⠠⠄⠟")?;
    return Ok(());

}

#[test]
fn logic_8_2_2() -> Result<()> {
    let expr = "<math><mo>&#x2204;</mo><mi>p</mi><mo>:</mo><mi>q</mi><mo>&#x2227;</mo><mo>~</mo><mi>p</mi><mo>=</mo>
        <mo>&#x22A9;</mo></math>";
    test_braille("CMU", expr, "⠘⠨⠢⠏⠐⠂⠟⠸⠢⠠⠄⠏⠶⠸⠶")?;
    return Ok(());

}

#[test]
fn inverse_9_1_1() -> Result<()> {
    let expr = "<math><mover><mo>⟶</mo><mi>f</mi></mover></math>";
    test_braille("CMU", expr, "⠒⠋⠒⠂")?;
    return Ok(());

}

#[test]
fn inverse_function_9_1() -> Result<()> {
    // 9.1: inverse function of f
    let expr = "<math><msup><mi>f</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup></math>";
    test_braille("CMU", expr, "⠋⠡⠤⠼⠁")?;
    return Ok(());
}

#[test]
fn inverse_function_9_1_abbreviated() -> Result<()> {
    // 9.1, abbreviated form (CMU_Abbreviate): inverse function of f
    let expr = "<math><msup><mi>f</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup></math>";
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠋⠬⠄")?;
    return Ok(());
}

#[test]
fn reciprocal_is_not_abbreviated() -> Result<()> {
    // Not from the book: x⁻¹ and A⁻¹ aren't inverse functions, so CMU_Abbreviate doesn't change them.
    let expr = "<math><msup><mi>x</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup><mo>+</mo><msup><mi>A</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup></math>";
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠭⠡⠤⠼⠁⠖⠨⠁⠡⠤⠼⠁")?;
    return Ok(());
}

#[test]
fn list_9_1_2() -> Result<()> {
    let expr = "<math><mo>(</mo><msub><mi>x</mi><mn>1</mn></msub><mo>,</mo><msub><mi>x</mi><mn>2</mn></msub>
        <mo>)</mo></math>";
    test_braille("CMU", expr, "⠣⠭⠌⠼⠁⠀⠂⠭⠌⠼⠃⠜")?;
    return Ok(());

}

#[test]
fn list_9_1_3() -> Result<()> {
    let expr = "<math><mfenced><mrow><mfrac><mn>1</mn><mn>2</mn></mfrac><mo>,</mo>
        <mfrac><mn>3</mn><mn>2</mn></mfrac></mrow></mfenced></math>";
    test_braille("CMU", expr, "⠣⠼⠁⠆⠀⠂⠼⠉⠆⠀⠜")?;
    return Ok(());

}

#[test]
fn function_map_9_1_4() -> Result<()> {
    let expr = "<math><mi>f</mi><mo>:</mo><mi>A</mi><mo>⟶</mo><mi>B</mi></math>";
    test_braille("CMU", expr, "⠋⠐⠂⠨⠁⠒⠒⠂⠨⠃")?;
    return Ok(());

}

#[test]
fn function_over_arrow_9_1_5() -> Result<()> {
    // 9.1: map f from A to B, with f over the arrow
    let expr = "<math><mi>A</mi><mover><mo>→</mo><mi>f</mi></mover><mi>B</mi></math>";
    test_braille("CMU", expr, "⠨⠁⠒⠋⠒⠂⠨⠃")?;
    return Ok(());
}

#[test]
fn arrow_inverse_9_1_6() -> Result<()> {
    // note: there appears to be an abbreviated form for x^{-1}, maybe for 'x' being a single letter? Not explained in the spec.
    let expr = "<math><mi>B</mi><mover><mo>⟶</mo><msup><mi>f</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup></mover>
        <mi>A</mi></math>";
    test_braille("CMU", expr, "⠨⠃⠒⠋⠡⠤⠼⠁⠒⠂⠨⠁")?;
    return Ok(());

}

#[test]
fn arrow_inverse_9_1_7_abbreviated() -> Result<()> {
    // 9.1, abbreviated form (CMU_Abbreviate): inverse map of f from B to A
    let expr = "<math><mi>B</mi><mover><mo>⟶</mo><msup><mi>f</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup></mover>
        <mi>A</mi></math>";
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠨⠃⠒⠋⠬⠄⠒⠂⠨⠁")?;
    return Ok(());
}

#[test]
fn arrow_9_1_8() -> Result<()> {
    let expr = "<math><mi>A</mi><mo>⟷</mo><mi>B</mi></math>";
    test_braille("CMU", expr, "⠨⠁⠐⠒⠒⠂⠨⠃")?;
    return Ok(());

}

#[test]
fn function_value_9_1_9() -> Result<()> {
    // 9.1: f(x)=y
    let expr = "<math><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>=</mo><mi>y</mi></math>";
    test_braille("CMU", expr, "⠋⠣⠭⠜⠶⠽")?;
    return Ok(());
}

#[test]
fn congruence_9_1_10() -> Result<()> {
    let expr = "<math><mi>f</mi><mo>&#x2261;</mo><mn>0</mn></math>";
    test_braille("CMU", expr, "⠋⠶⠶⠼⠚")?;
    return Ok(());

}

#[test]
fn composition_9_1_11() -> Result<()> {
    let expr = "<math><mi>f</mi><mo>&#x2218;</mo><mi>g</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>=</mo>
                        <mi>f</mi><mo>(</mo><mi>g</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>)</mo></math>";
    test_braille("CMU", expr, "⠋⠠⠆⠛⠣⠭⠜⠶⠋⠣⠛⠣⠭⠜⠜")?;
    return Ok(());

}

#[test]
fn interval_9_1_12() -> Result<()> {
    // note: there appears to be an abbreviated form for x^{-1}, maybe for 'x' being a single letter? Not explained in the spec.
    let expr = "<math><mo>]</mo><mi>a</mi><mo>,</mo><mi>b</mi><mo>[</mo></math>";
    test_braille("CMU", expr, "⠾⠁⠀⠂⠃⠷")?;
    return Ok(());

}

#[test]
fn interval_9_1_13() -> Result<()> {
    // 9.1: (a, b), the interval open
    let expr = "<math><mo>(</mo><mi>a</mi><mo>,</mo><mi>b</mi><mo>)</mo></math>";
    test_braille("CMU", expr, "⠣⠁⠀⠂⠃⠜")?;
    return Ok(());
}

#[test]
fn interval_9_1_14() -> Result<()> {
    // 9.1: [a, b], the interval closed
    let expr = "<math><mo>[</mo><mi>a</mi><mo>,</mo><mi>b</mi><mo>]</mo></math>";
    test_braille("CMU", expr, "⠷⠁⠀⠂⠃⠾")?;
    return Ok(());
}

#[test]
fn interval_9_1_15() -> Result<()> {
    // 9.1: [a, b[, the interval closed on the left
    let expr = "<math><mo>[</mo><mi>a</mi><mo>,</mo><mi>b</mi><mo>[</mo></math>";
    test_braille("CMU", expr, "⠷⠁⠀⠂⠃⠷")?;
    return Ok(());
}

#[test]
fn interval_9_1_16() -> Result<()> {
    // 9.1: [a, b), the interval closed on the left
    let expr = "<math><mo>[</mo><mi>a</mi><mo>,</mo><mi>b</mi><mo>)</mo></math>";
    test_braille("CMU", expr, "⠷⠁⠀⠂⠃⠜")?;
    return Ok(());
}

#[test]
fn interval_9_1_17() -> Result<()> {
    // 9.1: ]a, b], the interval closed on the right
    let expr = "<math><mo>]</mo><mi>a</mi><mo>,</mo><mi>b</mi><mo>]</mo></math>";
    test_braille("CMU", expr, "⠾⠁⠀⠂⠃⠾")?;
    return Ok(());
}

#[test]
fn interval_9_1_18() -> Result<()> {
    // 9.1: (a, b], the interval closed on the right
    let expr = "<math><mo>(</mo><mi>a</mi><mo>,</mo><mi>b</mi><mo>]</mo></math>";
    test_braille("CMU", expr, "⠣⠁⠀⠂⠃⠾")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn limit_chain_9_2() -> Result<()> {
    // Chapter 9.2. The worked limit; the braille uses the abbreviated lim. Equals signs repeated at the start of a line are the book's line break.
    let expr = r#"<math><munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mo>&#x221E;</mo></mrow></munder>
        <mfrac><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>3</mn><mi>x</mi></mrow><mrow><mi>x</mi>
        <mo>&#x2212;</mo><mn>5</mn></mrow></mfrac><mo linebreak='newline' linebreakstyle='duplicate'>=</mo>
        <mfrac><mo>&#x221E;</mo><mo>&#x221E;</mo></mfrac><mo linebreak='newline' linebreakstyle='duplicate'>=</mo>
        <munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mo>&#x221E;</mo></mrow></munder>
        <mfrac linebreak='newline' linebreakstyle='duplicate'><mrow>
        <mfrac><msup><mi>x</mi><mn>2</mn></msup><msup><mi>x</mi><mn>2</mn></msup></mfrac><mo>+</mo>
        <mfrac><mrow><mn>3</mn><mi>x</mi></mrow><msup><mi>x</mi><mn>2</mn></msup></mfrac></mrow>
        <mrow><mfrac><mi>x</mi><msup><mi>x</mi><mn>2</mn></msup></mfrac><mo>&#x2212;</mo>
        <mfrac><mn>5</mn><msup><mi>x</mi><mn>2</mn></msup></mfrac></mrow></mfrac>
        <mo linebreak='newline' linebreakstyle='duplicate'>=</mo>
        <munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mo>&#x221E;</mo></mrow></munder><mfrac><mrow><mn>1</mn>
        <mo>+</mo><mfrac><mn>3</mn><mi>x</mi></mfrac></mrow><mrow><mfrac><mn>1</mn><mi>x</mi></mfrac><mo>&#x2212;</mo>
        <mfrac><mn>5</mn><msup><mi>x</mi><mn>2</mn></msup></mfrac></mrow></mfrac>
        <mo linebreak='newline' linebreakstyle='duplicate'>=</mo><mfrac><mn>1</mn><mn>0</mn></mfrac><mo>=</mo>
        <mo>&#x221E;</mo></math>"#;
    let braille = book_braille(r#"
        ⠇⠼⠳⠱⠢⠭⠡⠼⠃⠖⠼⠉⠭⠔⠲⠢⠭⠤⠼⠑⠔⠶
        ⠶⠼⠳⠲⠼⠳⠶
        ⠶⠇⠼⠳⠱⠢⠭⠡⠼⠃⠲⠭⠡⠼⠃⠖⠼⠉⠭⠲⠭⠡⠼⠃⠔⠲
        ⠀⠀⠲⠢⠭⠲⠭⠡⠼⠃⠤⠼⠑⠲⠭⠡⠼⠃⠔⠶
        ⠶⠇⠼⠳⠱⠢⠼⠁⠖⠼⠉⠲⠭⠔⠲⠢⠼⠁⠲⠭⠤⠼⠑⠲⠭⠡⠼⠃⠔⠶
        ⠶⠼⠁⠲⠼⠚⠶⠼⠳
    "#);
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore="requires transcription note"]
fn limit_chain_9_2_one_line() -> Result<()> {
    // Same example as limit_chain_9_2, on one line. A sign the book repeats after a line break is kept once.
    let expr = r#"<math><munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mo>&#x221E;</mo></mrow></munder>
        <mfrac><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>3</mn><mi>x</mi></mrow><mrow><mi>x</mi>
        <mo>&#x2212;</mo><mn>5</mn></mrow></mfrac><mo>=</mo><mfrac><mo>&#x221E;</mo><mo>&#x221E;</mo></mfrac><mo>=</mo>
        <munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mo>&#x221E;</mo></mrow></munder>
        <mfrac><mrow><mfrac><msup><mi>x</mi><mn>2</mn></msup><msup><mi>x</mi><mn>2</mn></msup></mfrac><mo>+</mo>
        <mfrac><mrow><mn>3</mn><mi>x</mi></mrow><msup><mi>x</mi><mn>2</mn></msup></mfrac></mrow>
        <mrow><mfrac><mi>x</mi><msup><mi>x</mi><mn>2</mn></msup></mfrac><mo>&#x2212;</mo>
        <mfrac><mn>5</mn><msup><mi>x</mi><mn>2</mn></msup></mfrac></mrow></mfrac><mo>=</mo>
        <munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mo>&#x221E;</mo></mrow></munder><mfrac><mrow><mn>1</mn>
        <mo>+</mo><mfrac><mn>3</mn><mi>x</mi></mfrac></mrow><mrow><mfrac><mn>1</mn><mi>x</mi></mfrac><mo>&#x2212;</mo>
        <mfrac><mn>5</mn><msup><mi>x</mi><mn>2</mn></msup></mfrac></mrow></mfrac><mo>=</mo>
        <mfrac><mn>1</mn><mn>0</mn></mfrac><mo>=</mo><mo>&#x221E;</mo></math>"#;
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠇⠼⠳⠱⠢⠭⠡⠼⠃⠖⠼⠉⠭⠔⠲⠢⠭⠤⠼⠑⠔⠶⠼⠳⠲⠼⠳⠶⠇⠼⠳⠱⠢⠭⠡⠼⠃⠲⠭⠡⠼⠃⠖⠼⠉⠭⠲⠭⠡⠼⠃⠔⠲⠢⠭⠲⠭⠡⠼⠃⠤⠼⠑⠲⠭⠡⠼⠃⠔⠶⠇⠼⠳⠱⠢⠼⠁⠖⠼⠉⠲⠭⠔⠲⠢⠼⠁⠲⠭⠤⠼⠑⠲⠭⠡⠼⠃⠔⠶⠼⠁⠲⠼⠚⠶⠼⠳")?;
    return Ok(());
}

#[test]
fn limit_line_over_9_2_0() -> Result<()> {
    let expr = "<math><mrow><mover accent='true'><mrow><mi>lim</mi></mrow><mo>&#x00AF;</mo></mover></mrow></math>";
    test_braille("CMU", expr, "⠈⠉⠇⠊⠍⠄")?;
    return Ok(());

}

#[test]
fn limit_line_under_9_2_0() -> Result<()> {
    let expr = "<math><mrow><munder accent='true'><mrow><mi>lim</mi></mrow><mo>&#x00AF;</mo></munder></mrow></math>";
    test_braille("CMU", expr, "⠠⠤⠇⠊⠍⠄")?;
    return Ok(());

}

#[test]
fn limsup_9_2_1() -> Result<()> {
    // 9.2: upper limit written as "limsup"
    let expr = "<math><mi>limsup</mi></math>";
    test_braille("CMU", expr, "⠇⠊⠍⠎⠥⠏⠄")?;
    return Ok(());
}

#[test]
fn liminf_9_2_2() -> Result<()> {
    // 9.2: lower limit written as "liminf"
    let expr = "<math><mi>liminf</mi></math>";
    test_braille("CMU", expr, "⠇⠊⠍⠊⠝⠋⠄")?;
    return Ok(());
}

#[test]
fn limit_9_2_3() -> Result<()> {
    let expr = "<math><mrow><munder><mrow><mi>lim</mi></mrow><mrow><mi>x</mi><mo>→</mo><mi>c</mi></mrow></munder>
        </mrow></math>";
    test_braille("CMU", expr, "⠇⠊⠍⠄⠭⠒⠂⠉⠱")?;
    return Ok(());

}

#[test]
fn limit_9_2_4() -> Result<()> {
    let expr = "<math><mrow><munder><mrow><mi>lim</mi></mrow><mrow><mi>x</mi><mo>↑</mo><mi>c</mi></mrow></munder>
        </mrow></math>";
    test_braille("CMU", expr, "⠇⠊⠍⠄⠭⠸⠁⠉⠱")?;
    return Ok(());

}

#[test]
fn limit_9_2_5() -> Result<()> {
    let expr = "<math><munder><mi>lim</mi><mrow><mi>x</mi><mo>⟶</mo><msup><mn>0</mn><mo>-</mo></msup></mrow></munder>
        </math>";
    test_braille("CMU", expr, "⠇⠊⠍⠄⠭⠒⠂⠼⠚⠤⠄⠱")?;
    return Ok(());

}

#[test]
fn limit_9_2_6() -> Result<()> {
    let expr = "<math><mrow><munder><mrow><mi>lim</mi></mrow><mrow><mi>x</mi><mo>↓</mo><mi>c</mi></mrow></munder>
        </mrow></math>";
    test_braille("CMU", expr, "⠇⠊⠍⠄⠭⠸⠄⠉⠱")?;
    return Ok(());

}

#[test]
fn limit_9_2_7() -> Result<()> {
    // 9.2: limit as x tends to 0 from the right
    let expr = "<math><munder><mi>lim</mi><mrow><mi>x</mi><mo>→</mo><msup><mn>0</mn>
        <mo>+</mo></msup></mrow></munder></math>";
    test_braille("CMU", expr, "⠇⠊⠍⠄⠭⠒⠂⠼⠚⠖⠄⠱")?;
    return Ok(());
}

#[test]
fn limit_9_2_8() -> Result<()> {
    let expr = "<math>
    <munder><mo>lim</mo><mrow><mi>x</mi><mo>⟶</mo><mi>c</mi></mrow></munder>
    <mo>(</mo><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>+</mo><mi>g</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>)</mo>
    <mo>=</mo>
    <munder><mo>lim</mo><mrow><mi>x</mi><mo>⟶</mo><mi>c</mi></mrow></munder>
    <mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>+</mo>
    <munder><mo>lim</mo><mrow><mi>x</mi><mo>⟶</mo><mi>c</mi></mrow></munder>
    <mi>g</mi><mo>(</mo><mi>x</mi><mo>)</mo>
  </math>";
    test_braille("CMU", expr, "⠇⠊⠍⠄⠭⠒⠂⠉⠱⠣⠋⠣⠭⠜⠖⠛⠣⠭⠜⠜⠶⠇⠊⠍⠄⠭⠒⠂⠉⠱⠋⠣⠭⠜⠖⠇⠊⠍⠄⠭⠒⠂⠉⠱⠛⠣⠭⠜")?;
    return Ok(());

}

#[test]
fn limit_9_2_8_abbreviated() -> Result<()> {
    // 9.2: limit_9_2_8 with the abbreviated limit (CMU_Abbreviate): ⠇, the value x tends to, ⠱.
    let expr = "<math>
    <munder><mo>lim</mo><mrow><mi>x</mi><mo>⟶</mo><mi>c</mi></mrow></munder>
    <mo>(</mo><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>+</mo><mi>g</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>)</mo>
    <mo>=</mo>
    <munder><mo>lim</mo><mrow><mi>x</mi><mo>⟶</mo><mi>c</mi></mrow></munder>
    <mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>+</mo>
    <munder><mo>lim</mo><mrow><mi>x</mi><mo>⟶</mo><mi>c</mi></mrow></munder>
    <mi>g</mi><mo>(</mo><mi>x</mi><mo>)</mo>
  </math>";
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠇⠉⠱⠣⠋⠣⠭⠜⠖⠛⠣⠭⠜⠜⠶⠇⠉⠱⠋⠣⠭⠜⠖⠇⠉⠱⠛⠣⠭⠜")?;
    return Ok(());
}

#[test]
fn derivative_sentence_9_3_function() -> Result<()> {
    // Chapter 9.3 (page 79): first formula of "If f(x) = x^2, then f'(x) = 2x". Only the math is tested, not the Spanish words.
    let expr = r#"<math>
        <mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>=</mo><msup><mi>x</mi><mn>2</mn></msup>
    </math>"#;
    test_braille("CMU", expr, "⠋⠣⠭⠜⠶⠭⠡⠼⠃")?;
    return Ok(());
}

#[test]
fn derivative_sentence_9_3_derivative() -> Result<()> {
    // Chapter 9.3 (page 79): second formula of "If f(x) = x^2, then f'(x) = 2x". Only the math is tested, not the Spanish words.
    let expr = r#"<math>
        <msup><mi>f</mi><mo>&#x2032;</mo></msup><mo>(</mo><mi>x</mi><mo>)</mo><mo>=</mo><mn>2</mn><mi>x</mi>
    </math>"#;
    test_braille("CMU", expr, "⠋⠳⠣⠭⠜⠶⠼⠃⠭")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn partial_of_f_xy_9_3() -> Result<()> {
    // Chapter 9.3. d2 f(x, y) / (dx dy) = d/dy ( df(x, y)/dx ), then the same equation in the abbreviated partial notation. The equals sign is repeated after the line break.
    // This differs from the book: after the equals sign, the book (p. 82) has ⠸⠙⠲⠸⠙⠽⠣⠸⠙⠋⠣⠭⠀⠂⠽⠜⠲⠸⠙⠭⠜, without the auxiliary parentheses ⠢ and ⠔
    // around ∂y, ∂f(x, y), and ∂x. That must be a mistake: the tables just before the example (pp. 80-81) have them in every derivative
    // (∂f/∂x is ⠢⠸⠙⠋⠔⠲⠢⠸⠙⠭⠔ and ∂/∂x f is ⠸⠙⠲⠢⠸⠙⠭⠔⠋), and so does the left side of this equation.
    let expr = r#"<math><mfrac><mrow><msup><mo>&#x2202;</mo><mn>2</mn></msup><mi>f</mi><mo>(</mo><mi>x</mi><mo>,</mo>
        <mi>y</mi><mo>)</mo></mrow><mrow><mo>&#x2202;</mo><mi>x</mi><mo>&#x2202;</mo><mi>y</mi></mrow></mfrac>
        <mo linebreak='newline' linebreakstyle='duplicate'>=</mo>
        <mfrac><mo>&#x2202;</mo><mrow><mo>&#x2202;</mo><mi>y</mi></mrow></mfrac><mo>(</mo><mfrac><mrow><mo>&#x2202;</mo>
        <mi>f</mi><mo>(</mo><mi>x</mi><mo>,</mo><mi>y</mi><mo>)</mo></mrow><mrow><mo>&#x2202;</mo>
        <mi>x</mi></mrow></mfrac><mo>)</mo></math>"#;
    let braille = book_braille(r#"
        ⠢⠸⠙⠡⠼⠃⠐⠋⠣⠭⠀⠂⠽⠜⠔⠲⠢⠸⠙⠭⠸⠙⠽⠔⠶
        ⠀⠀⠶⠸⠙⠲⠢⠸⠙⠽⠔⠣⠢⠸⠙⠋⠣⠭⠀⠂⠽⠜⠔⠲⠢⠸⠙⠭⠔⠜
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn partial_of_f_xy_9_3_one_line() -> Result<()> {
    // Same example as partial_of_f_xy_9_3, on one line. A sign the book repeats after a line break is kept once.
    // As explained there, this differs from the book, which leaves out the auxiliary parentheses after the equals sign.
    let expr = r#"<math><mfrac><mrow><msup><mo>&#x2202;</mo><mn>2</mn></msup><mi>f</mi><mo>(</mo><mi>x</mi><mo>,</mo>
        <mi>y</mi><mo>)</mo></mrow><mrow><mo>&#x2202;</mo><mi>x</mi><mo>&#x2202;</mo><mi>y</mi></mrow></mfrac><mo>=</mo>
        <mfrac><mo>&#x2202;</mo><mrow><mo>&#x2202;</mo><mi>y</mi></mrow></mfrac><mo>(</mo><mfrac><mrow><mo>&#x2202;</mo>
        <mi>f</mi><mo>(</mo><mi>x</mi><mo>,</mo><mi>y</mi><mo>)</mo></mrow><mrow><mo>&#x2202;</mo>
        <mi>x</mi></mrow></mfrac><mo>)</mo></math>"#;
    test_braille("CMU", expr, "⠢⠸⠙⠡⠼⠃⠐⠋⠣⠭⠀⠂⠽⠜⠔⠲⠢⠸⠙⠭⠸⠙⠽⠔⠶⠸⠙⠲⠢⠸⠙⠽⠔⠣⠢⠸⠙⠋⠣⠭⠀⠂⠽⠜⠔⠲⠢⠸⠙⠭⠔⠜")?;
    return Ok(());
}

#[test]
fn partial_of_f_xy_abbreviated_9_3() -> Result<()> {
    // Chapter 9.3, abbreviated notation of the same partial-derivative equation. The print is the same; only the braille differs.
    let expr = r#"<math><mfrac><mrow><msup><mo>&#x2202;</mo><mn>2</mn></msup><mi>f</mi><mo>(</mo><mi>x</mi><mo>,</mo>
        <mi>y</mi><mo>)</mo></mrow><mrow><mo>&#x2202;</mo><mi>x</mi><mo>&#x2202;</mo><mi>y</mi></mrow></mfrac><mo>=</mo>
        <mfrac><mo>&#x2202;</mo><mrow><mo>&#x2202;</mo><mi>y</mi></mrow></mfrac><mo>(</mo><mfrac><mrow><mo>&#x2202;</mo>
        <mi>f</mi><mo>(</mo><mi>x</mi><mo>,</mo><mi>y</mi><mo>)</mo></mrow><mrow><mo>&#x2202;</mo>
        <mi>x</mi></mrow></mfrac><mo>)</mo></math>"#;
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠰⠹⠼⠃⠭⠽⠱⠋⠣⠭⠀⠂⠽⠜⠶⠰⠹⠽⠱⠣⠰⠹⠭⠱⠋⠣⠭⠀⠂⠽⠜⠜")?;
    return Ok(());
}

#[test]
fn deriv_9_3_1() -> Result<()> {
    let expr = "<math><mfrac><mrow><mi>d</mi><mi>f</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>";
    test_braille("CMU", expr, "⠢⠙⠋⠔⠲⠢⠙⠭⠔")?;
    return Ok(());

}

#[test]
fn deriv_9_3_1_abbreviated() -> Result<()> {
    // 9.3, abbreviated notation (CMU_Abbreviate): df/dx.
    let expr = "<math><mfrac><mrow><mi>d</mi><mi>f</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>";
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠹⠭⠱⠋")?;
    return Ok(());
}

#[test]
fn deriv_9_3_2() -> Result<()> {
    let expr = "<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mi>f</mi></math>";
    test_braille("CMU", expr, "⠙⠲⠢⠙⠭⠔⠋")?;
    return Ok(());

}

#[test]
fn deriv_9_3_2_abbreviated() -> Result<()> {
    // 9.3, abbreviated notation (CMU_Abbreviate): d/dx f.
    let expr = "<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mi>f</mi></math>";
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠹⠭⠱⠋")?;
    return Ok(());
}

#[test]
fn deriv_9_3_3() -> Result<()> {
    // 9.3: D(f(x))
    let expr = "<math><mi>D</mi><mo>(</mo><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mo>)</mo></math>";
    test_braille("CMU", expr, "⠨⠙⠣⠋⠣⠭⠜⠜")?;
    return Ok(());
}

#[test]
fn deriv_9_3_5() -> Result<()> {
    let expr = "<math><mfrac>
            <mrow><msup><mi>d</mi><mi>n</mi></msup><mi>f</mi></mrow>
            <mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow>
        </mfrac></math>";
    test_braille("CMU", expr, "⠢⠙⠡⠝⠋⠔⠲⠢⠙⠭⠡⠝⠔")?;
    return Ok(());

}

#[test]
fn deriv_9_3_5_abbreviated() -> Result<()> {
    // 9.3, abbreviated notation (CMU_Abbreviate): dⁿf/dxⁿ: the power of x is the order, so it is left out.
    let expr = "<math><mfrac><mrow><msup><mi>d</mi><mi>n</mi></msup><mi>f</mi></mrow><mrow><mi>d</mi>
        <msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac></math>";
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠹⠝⠭⠱⠋")?;
    return Ok(());
}

#[test]
fn deriv_9_3_6() -> Result<()> {
    let expr = "<math><mfrac>
        <msup><mi>d</mi><mi>n</mi></msup>
        <mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow>
    </mfrac><mi>f</mi></math>";
    test_braille("CMU", expr, "⠙⠡⠝⠲⠢⠙⠭⠡⠝⠔⠋")?;
    return Ok(());

}

#[test]
fn deriv_9_3_6_abbreviated() -> Result<()> {
    // 9.3, abbreviated notation (CMU_Abbreviate): dⁿ/dxⁿ f.
    let expr = "<math>
        <mfrac><msup><mi>d</mi><mi>n</mi></msup><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac>
        <mi>f</mi></math>";
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠹⠝⠭⠱⠋")?;
    return Ok(());
}

#[test]
fn partial_9_3_9() -> Result<()> {
    // 9.3: ∂f/∂x
    let expr = "<math><mfrac><mrow><mo>∂</mo><mi>f</mi></mrow><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac></math>";
    test_braille("CMU", expr, "⠢⠸⠙⠋⠔⠲⠢⠸⠙⠭⠔")?;
    return Ok(());
}

#[test]
fn partial_9_3_9_abbreviated() -> Result<()> {
    // 9.3, abbreviated notation (CMU_Abbreviate): ∂f/∂x: a partial derivative starts with ⠰.
    let expr = "<math><mfrac><mrow><mo>∂</mo><mi>f</mi></mrow><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac></math>";
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠰⠹⠭⠱⠋")?;
    return Ok(());
}

#[test]
fn partial_9_3_10() -> Result<()> {
    // 9.3: ∂/∂x of f. The print leaves out f, but the braille and the description of the example have it.
    let expr = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mi>f</mi></math>";
    test_braille("CMU", expr, "⠸⠙⠲⠢⠸⠙⠭⠔⠋")?;
    return Ok(());
}

#[test]
fn partial_9_3_10_abbreviated() -> Result<()> {
    // 9.3, abbreviated notation (CMU_Abbreviate): ∂/∂x f
    let expr = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mi>f</mi></math>";
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠰⠹⠭⠱⠋")?;
    return Ok(());
}

#[test]
fn partial_9_3_11() -> Result<()> {
    // 9.3: ∂ⁿf/∂xⁿ
    let expr = "<math><mfrac><mrow><msup><mo>∂</mo><mi>n</mi></msup><mi>f</mi></mrow><mrow><mo>∂</mo><msup><mi>x</mi>
        <mi>n</mi></msup></mrow></mfrac></math>";
    test_braille("CMU", expr, "⠢⠸⠙⠡⠝⠋⠔⠲⠢⠸⠙⠭⠡⠝⠔")?;
    return Ok(());
}

#[test]
fn partial_9_3_11_abbreviated() -> Result<()> {
    // 9.3, abbreviated notation (CMU_Abbreviate): ∂ⁿf/∂xⁿ
    let expr = "<math><mfrac><mrow><msup><mo>∂</mo><mi>n</mi></msup><mi>f</mi></mrow><mrow><mo>∂</mo><msup><mi>x</mi>
        <mi>n</mi></msup></mrow></mfrac></math>";
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠰⠹⠝⠭⠱⠋")?;
    return Ok(());
}

#[test]
fn increment_ratio_is_grouped() -> Result<()> {
    // Not from the book: Δy/Δx is grouped like the ∂y/∂x in the tables in 9.3, whether "Δ" is an operator or a letter.
    for delta in ["<mo>Δ</mo>", "<mi mathvariant='normal'>Δ</mi>"] {
        let expr = format!("<math><mfrac><mrow>{delta}<mi>y</mi></mrow><mrow>{delta}<mi>x</mi></mrow></mfrac></math>");
        test_braille("CMU", &expr, "⠢⠘⠙⠽⠔⠲⠢⠘⠙⠭⠔")?;
    }
    return Ok(());
}

#[test]
fn partial_9_3_12() -> Result<()> {
    // 9.3: ∂ⁿ/∂xⁿ f
    let expr = "<math><mfrac><msup><mo>∂</mo><mi>n</mi></msup><mrow><mo>∂</mo><msup><mi>x</mi>
        <mi>n</mi></msup></mrow></mfrac><mi>f</mi></math>";
    test_braille("CMU", expr, "⠸⠙⠡⠝⠲⠢⠸⠙⠭⠡⠝⠔⠋")?;
    return Ok(());
}

#[test]
fn partial_9_3_12_abbreviated() -> Result<()> {
    // 9.3, abbreviated notation (CMU_Abbreviate): ∂ⁿ/∂xⁿ f
    let expr = "<math><mfrac><msup><mo>∂</mo><mi>n</mi></msup><mrow><mo>∂</mo><msup><mi>x</mi>
        <mi>n</mi></msup></mrow></mfrac><mi>f</mi></math>";
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠰⠹⠝⠭⠱⠋")?;
    return Ok(());
}

#[test]
fn partial_9_3_15() -> Result<()> {
    let expr = "<math><mfrac>
            <msup><mo>∂</mo><mn>2</mn></msup>
            <mrow><mo>∂</mo><mi>x</mi><mo>∂</mo><mi>y</mi></mrow>
        </mfrac></math>";
    test_braille("CMU", expr, "⠸⠙⠡⠼⠃⠲⠢⠸⠙⠭⠸⠙⠽⠔")?;
    return Ok(());

}

#[test]
fn partial_9_3_16() -> Result<()> {
    let expr = "<math><mfrac>
            <mrow><msup><mo>∂</mo><mn>2</mn></msup><mi>f</mi></mrow>
            <mrow><mo>∂</mo><mi>x</mi><mo>∂</mo><mi>y</mi></mrow>
        </mfrac></math>";
    test_braille("CMU", expr, "⠢⠸⠙⠡⠼⠃⠐⠋⠔⠲⠢⠸⠙⠭⠸⠙⠽⠔")?;
    return Ok(());

}

#[test]
fn partial_9_3_16_abbreviated() -> Result<()> {
    // 9.3, abbreviated notation (CMU_Abbreviate): ∂²f/∂x∂y.
    let expr = "<math><mfrac><mrow><msup><mo>∂</mo><mn>2</mn></msup><mi>f</mi></mrow><mrow><mo>∂</mo><mi>x</mi>
        <mo>∂</mo><mi>y</mi></mrow></mfrac></math>";
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠰⠹⠼⠃⠭⠽⠱⠋")?;
    return Ok(());
}

#[test]
fn partial_9_3_15_abbreviated() -> Result<()> {
    // 9.3, abbreviated notation (CMU_Abbreviate): ∂²/∂x∂y f
    let expr = "<math><mfrac><msup><mo>∂</mo><mn>2</mn></msup><mrow><mo>∂</mo><mi>x</mi><mo>∂</mo>
        <mi>y</mi></mrow></mfrac><mi>f</mi></math>";
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠰⠹⠼⠃⠭⠽⠱⠋")?;
    return Ok(());
}

#[test]
fn partial_9_3_17() -> Result<()> {
    let expr = "<math><mfrac>
            <msup><mo>∂</mo><mrow><mi>m</mi><mo>+</mo><mi>n</mi></mrow></msup>
            <mrow><mo>∂</mo><msup><mi>x</mi><mi>m</mi></msup><mo>∂</mo><msup><mi>y</mi><mi>n</mi></msup></mrow>
        </mfrac></math>";
    test_braille("CMU", expr, "⠸⠙⠡⠢⠍⠖⠝⠔⠲⠢⠸⠙⠭⠡⠍⠸⠙⠽⠡⠝⠔")?;
    return Ok(());

}

#[test]
fn partial_9_3_17_abbreviated() -> Result<()> {
    // 9.3, abbreviated notation (CMU_Abbreviate): ∂^(m+n)/∂x^m∂y^n f
    let expr = "<math><mfrac><msup><mo>∂</mo><mrow><mi>m</mi><mo>+</mo><mi>n</mi></mrow></msup><mrow><mo>∂</mo>
        <msup><mi>x</mi><mi>m</mi></msup><mo>∂</mo><msup><mi>y</mi><mi>n</mi></msup></mrow></mfrac><mi>f</mi></math>";
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠰⠹⠍⠖⠝⠭⠍⠽⠝⠱⠋")?;
    return Ok(());
}

#[test]
fn partial_9_3_18() -> Result<()> {
    let expr = "<math><mfrac>
            <mrow><msup><mo>∂</mo><mrow><mi>m</mi><mo>+</mo><mi>n</mi></mrow></msup><mi>f</mi></mrow>
            <mrow><mo>∂</mo><msup><mi>x</mi><mi>m</mi></msup><mo>∂</mo><msup><mi>y</mi><mi>n</mi></msup></mrow>
        </mfrac></math>";
    test_braille("CMU", expr, "⠢⠸⠙⠡⠢⠍⠖⠝⠔⠋⠔⠲⠢⠸⠙⠭⠡⠍⠸⠙⠽⠡⠝⠔")?;
    return Ok(());

}

#[test]
fn partial_9_3_18_abbreviated() -> Result<()> {
    // 9.3, abbreviated notation (CMU_Abbreviate): ∂^(m+n)f/∂x^m∂y^n: with more than one variable, each is followed by its power.
    let expr = "<math><mfrac><mrow><msup><mo>∂</mo><mrow><mi>m</mi><mo>+</mo><mi>n</mi></mrow></msup><mi>f</mi></mrow>
        <mrow><mo>∂</mo><msup><mi>x</mi><mi>m</mi></msup><mo>∂</mo>
        <msup><mi>y</mi><mi>n</mi></msup></mrow></mfrac></math>";
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠰⠹⠍⠖⠝⠭⠍⠽⠝⠱⠋")?;
    return Ok(());
}

#[test]
fn integral_9_4_0() -> Result<()> {
    // countour integral over C
    let expr = "<math><msub><mo>&#x222E;</mo><mi>C</mi></msub></math>";
    test_braille("CMU", expr, "⠯⠴⠨⠉⠱")?;
    return Ok(());

}

#[test]
fn integral_9_4_1() -> Result<()> {
    let expr = "<math><mo>∫</mo><msup><mi>x</mi><mn>2</mn></msup><mi>d</mi><mi>x</mi></math>";
    test_braille("CMU", expr, "⠯⠱⠭⠡⠼⠃⠐⠙⠭")?;
    return Ok(());

}

#[test]
fn integral_9_4_2() -> Result<()> {
    let expr = "<math>
        <msubsup><mo>&#x222B;</mo><mn>1</mn><mn>4</mn></msubsup>
        <msup><mi>x</mi><mn>2</mn></msup>
        <mi>d</mi>
        <mi>x</mi>
        <mo>=</mo>
        <msubsup>
            <mfenced open='[' close=']'>
                <mrow><mfrac><mn>1</mn><mn>3</mn></mfrac><msup><mi>x</mi><mn>3</mn></msup></mrow>
            </mfenced>
            <mn>1</mn>
            <mn>4</mn>
        </msubsup>
        <mo>=</mo>
        <mn>21</mn>
    </math>";
    test_braille("CMU", expr, "⠯⠼⠁⠒⠼⠙⠱⠭⠡⠼⠃⠐⠙⠭⠶⠷⠼⠁⠒⠀⠭⠡⠼⠉⠾⠌⠼⠁⠡⠼⠙⠶⠼⠃⠁")?;
    return Ok(());

}

#[test]
fn definite_integral_9_4() -> Result<()> {
    // 9.4: integral from a to b. The blank before ⠱ in the table only stands for what follows the sign (see integral_9_4_2), so it is left out.
    let expr = "<math><msubsup><mo>∫</mo><mi>a</mi><mi>b</mi></msubsup></math>";
    test_braille("CMU", expr, "⠯⠁⠒⠃⠱")?;
    return Ok(());
}

#[test]
fn upper_integral_9_4() -> Result<()> {
    // 9.4: upper integral from a to b. The blank before ⠱ in the table only stands for what follows the sign (see integral_9_4_2), so it is left out.
    // The book prints the bar over the limits too, but it belongs only to the integral sign: "⨛" (U+2A1B, integral with overbar).
    let expr = "<math><msubsup><mo>⨛</mo><mi>a</mi><mi>b</mi></msubsup></math>";
    test_braille("CMU", expr, "⠈⠉⠯⠁⠒⠃⠱")?;
    return Ok(());
}

#[test]
fn lower_integral_9_4() -> Result<()> {
    // 9.4: lower integral from a to b. The blank before ⠱ in the table only stands for what follows the sign (see integral_9_4_2), so it is left out.
    // The book prints the bar under the limits too, but it belongs only to the integral sign: "⨜" (U+2A1C, integral with underbar).
    let expr = "<math><msubsup><mo>⨜</mo><mi>a</mi><mi>b</mi></msubsup></math>";
    test_braille("CMU", expr, "⠠⠤⠯⠁⠒⠃⠱")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn sequence_braces_10_1() -> Result<()> {
    // Chapter 10.1.1. {P sub k} = {0.9, 0.99, ..., 1 - 1/10^k, ...}. The print uses a prime as the decimal mark (0'9).
    let expr = r#"<math><mo>{</mo><msub><mi>P</mi><mi>k</mi></msub><mo>}</mo><mo>=</mo><mo>{</mo><mn>0,9</mn><mo>,</mo>
        <mn>0,99</mn><mo>,</mo><mo>&#x2026;</mo><mo linebreak='newline' linebreakstyle='after'>,</mo><mrow><mn>1</mn>
        <mo>&#x2212;</mo><mfrac><mn>1</mn><msup><mn>10</mn><mi>k</mi></msup></mfrac></mrow><mo>,</mo><mo>&#x2026;</mo>
        <mo>}</mo></math>"#;
    let braille = book_braille(r#"
        ⠐⠇⠨⠏⠌⠅⠸⠂⠶⠐⠇⠼⠚⠂⠊⠀⠂⠼⠚⠂⠊⠊⠀⠂⠄⠄⠄⠀⠂
        ⠀⠀⠼⠁⠤⠼⠁⠲⠢⠼⠁⠚⠡⠅⠔⠀⠂⠄⠄⠄⠸⠂
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
#[ignore = "awaiting feedback on whether spec has bug with ⠢ ... ⠔ around the 1/10^k term"]
fn sequence_braces_10_1_one_line() -> Result<()> {
    // Same example as sequence_braces_10_1, on one line. A sign the book repeats after a line break is kept once.
    let expr = r#"<math>
        <mo>{</mo><msub><mi>P</mi><mi>k</mi></msub><mo>}</mo><mo>=</mo>
        <mo>{</mo><mn>0,9</mn><mo>,</mo><mn>0,99</mn><mo>,</mo><mo>&#x2026;</mo><mo>,</mo>
        <mrow><mn>1</mn><mo>&#x2212;</mo><mfrac><mn>1</mn><msup><mn>10</mn><mi>k</mi></msup></mfrac></mrow>
        <mo>,</mo><mo>&#x2026;</mo><mo>}</mo>
    </math>"#;
    test_braille("CMU", expr, "⠐⠇⠨⠏⠌⠅⠸⠂⠶⠐⠇⠼⠚⠂⠊⠀⠂⠼⠚⠂⠊⠊⠀⠂⠄⠄⠄⠀⠂⠼⠁⠤⠼⠁⠲⠢⠼⠁⠚⠡⠅⠔⠀⠂⠄⠄⠄⠸⠂")?;
    return Ok(());
}

#[test]
fn sequence_general_term_10_1() -> Result<()> {
    // Chapter 10.1.1. (s sub n) = (1, 3, ..., 2n+1, ...).
    let expr = r#"<math>
        <mo>(</mo><msub><mi>s</mi><mi>n</mi></msub><mo>)</mo><mo>=</mo>
        <mo>(</mo><mn>1</mn><mo>,</mo><mn>3</mn><mo>,</mo><mo>&#x2026;</mo><mo>,</mo>
        <mrow><mn>2</mn><mi>n</mi><mo>+</mo><mn>1</mn></mrow><mo>,</mo><mo>&#x2026;</mo><mo>)</mo>
    </math>"#;
    test_braille("CMU", expr, "⠣⠎⠌⠝⠜⠶⠣⠼⠁⠀⠂⠼⠉⠀⠂⠄⠄⠄⠀⠂⠼⠃⠝⠖⠼⠁⠀⠂⠄⠄⠄⠜")?;
    return Ok(());
}

#[test]
fn limit_abbreviated_10_1() -> Result<()> {
    // Chapter 10.1.1. The same limit of S sub n as in once.rs, written with the abbreviated lim.
    // The book's braille (l#85sín) leaves out the capital sign on S; its full form (lim.n:,#85{sín) has it, so it is added here.
    let expr = r#"<math>
        <munder><mi>lim</mi><mrow><mi>n</mi><mo>&#x2192;</mo><mo>&#x221E;</mo></mrow></munder>
        <msub><mi>S</mi><mi>n</mi></msub>
    </math>"#;
    test_braille_prefs("CMU", vec![("CMU_Abbreviate", "true")], expr, "⠇⠼⠳⠱⠨⠎⠌⠝")?;
    return Ok(());
}

#[test]
fn succession_10_1_1_1() -> Result<()> {
    let expr = "<math><mo>(</mo><msub><mi>s</mi><mi>n</mi></msub><mo>)</mo></math>";
    test_braille("CMU", expr, "⠣⠎⠌⠝⠜")?;
    return Ok(());

}

#[test]
fn succession_10_1_1_2() -> Result<()> {
    // 10.1.1: sequence written with braces
    let expr = "<math><mo>{</mo><msub><mi>s</mi><mi>n</mi></msub><mo>}</mo></math>";
    test_braille("CMU", expr, "⠐⠇⠎⠌⠝⠸⠂")?;
    return Ok(());
}

#[test]
fn lim_10_1_1_6() -> Result<()> {
    let expr = "<math><munder><mi>lim</mi><mrow><mi>n</mi><mo>⟶</mo><mo>&#x221E;</mo></mrow></munder>
                        <msub><mi>S</mi><mi>n</mi></msub></math>";
    test_braille("CMU", expr, "⠇⠊⠍⠄⠝⠒⠂⠼⠳⠱⠨⠎⠌⠝")?;
    return Ok(());

}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn series_10_1_3_1_book() -> Result<()> {
    // Chapter 10.1.3. The series on page 86, with the book's line breaks, repeated equals signs, and two blank cells at the start of each continuation line.
    let expr = "<math>
            <munderover><mo>&#x2211;</mo><mrow><mi>n</mi><mo>=</mo><mn>1</mn></mrow><mo>&#x221E;</mo></munderover>
            <mfrac><mn>1</mn><msup><mi>n</mi><mn>2</mn></msup></mfrac>
            <mo linebreak='newline' linebreakstyle='duplicate'>=</mo>
            <munder><mi>lim</mi><mrow><mi>k</mi><mo>⟶</mo><mo>&#x221E;</mo></mrow></munder>
            <munderover><mo>&#x2211;</mo><mrow><mi>n</mi><mo>=</mo><mn>1</mn></mrow><mi>k</mi></munderover>
            <mfrac><mn>1</mn><msup><mi>n</mi><mn>2</mn></msup></mfrac>
            <mo linebreak='newline' linebreakstyle='duplicate'>=</mo>
            <mn>1</mn><mo>+</mo>
            <mfrac><mn>1</mn><mn>4</mn></mfrac><mo>+</mo>
            <mfrac><mn>1</mn><mn>9</mn></mfrac><mo>+</mo>
            <mfrac><mn>1</mn><mn>16</mn></mfrac><mo>+</mo>
        <mo>&#x22EF;</mo></math>";
    let braille = book_braille(r#"
        ⠘⠎⠝⠶⠼⠁⠒⠼⠳⠱⠼⠁⠲⠝⠡⠼⠃⠶
        ⠀⠀⠶⠇⠊⠍⠄⠅⠒⠂⠼⠳⠱⠘⠎⠝⠶⠼⠁⠒⠅⠱⠼⠁⠲⠝⠡⠼⠃⠶
        ⠀⠀⠶⠼⠁⠖⠼⠁⠲⠀⠖⠼⠁⠔⠀⠖⠼⠁⠂⠖⠀⠖⠄⠄⠄
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn series_10_1_3_1() -> Result<()> {
    let expr = "<math>
            <munderover><mo>&#x2211;</mo><mrow><mi>n</mi><mo>=</mo><mn>1</mn></mrow><mo>&#x221E;</mo></munderover>
            <mfrac><mn>1</mn><msup><mi>n</mi><mn>2</mn></msup></mfrac><mo>=</mo>
            <munder><mi>lim</mi><mrow><mi>k</mi><mo>⟶</mo><mo>&#x221E;</mo></mrow></munder>
            <munderover><mo>&#x2211;</mo><mrow><mi>n</mi><mo>=</mo><mn>1</mn></mrow><mi>k</mi></munderover>
            <mfrac><mn>1</mn><msup><mi>n</mi><mn>2</mn></msup></mfrac><mo>=</mo>
            <mn>1</mn><mo>+</mo>
            <mfrac><mn>1</mn><mn>4</mn></mfrac><mo>+</mo>
            <mfrac><mn>1</mn><mn>9</mn></mfrac><mo>+</mo>
            <mfrac><mn>1</mn><mn>16</mn></mfrac><mo>+</mo>
        <mo>&#x22EF;</mo></math>";
    // it looks like the spec is wrong -- correct to add "⠀⠖" near the end
    test_braille("CMU", expr, "⠘⠎⠝⠶⠼⠁⠒⠼⠳⠱⠼⠁⠲⠝⠡⠼⠃⠶⠇⠊⠍⠄⠅⠒⠂⠼⠳⠱⠘⠎⠝⠶⠼⠁⠒⠅⠱⠼⠁⠲⠝⠡⠼⠃⠶⠼⠁⠖⠼⠁⠲⠀⠖⠼⠁⠔⠀⠖⠼⠁⠂⠖⠀⠖⠄⠄⠄")?;
    return Ok(());

}

#[test]
fn log_10_2_2() -> Result<()> {
    let expr = "<math><msub><mi>log</mi><mi>b</mi></msub><mi>x</mi></math>";
    test_braille("CMU", expr, "⠇⠕⠛⠄⠃⠱⠭")?;
    return Ok(());

}

#[test]
fn log_10_2_3() -> Result<()> {
    // 10.2.1: decimal logarithm of x
    let expr = "<math><mi>log</mi><mi>x</mi></math>";
    test_braille("CMU", expr, "⠇⠕⠛⠄⠭")?;
    return Ok(());
}

#[test]
fn log_10_2_4() -> Result<()> {
    let expr = "<math><mi>Ln</mi><mi>x</mi></math>";
    test_braille("CMU", expr, "⠇⠝⠄⠭")?;
    return Ok(());

}

#[test]
fn log_10_2_5() -> Result<()> {
    let expr = "<math><mi>ln</mi><mi>x</mi></math>";
    test_braille("CMU", expr, "⠇⠝⠄⠭")?;
    return Ok(());

}

#[test]
fn log_10_2_6() -> Result<()> {
    let expr = "<math><mi>alog</mi><mi>x</mi></math>";
    test_braille("CMU", expr, "⠁⠇⠕⠛⠄⠭")?;
    return Ok(());

}

#[test]
fn log_10_2_7() -> Result<()> {
    let expr = "<math><mi>antilog</mi><mi>x</mi></math>";
    test_braille("CMU", expr, "⠁⠝⠞⠊⠇⠕⠛⠄⠭")?;
    return Ok(());

}

#[test]
fn log_10_2_8() -> Result<()> {
    // 10.2.1: natural antilogarithm of x
    let expr = "<math><mi>aln</mi><mi>x</mi></math>";
    test_braille("CMU", expr, "⠁⠇⠝⠄⠭")?;
    return Ok(());
}

#[test]
fn log_10_2_9() -> Result<()> {
    // 10.2.1: cologarithm of x
    let expr = "<math><mi>colog</mi><mi>x</mi></math>";
    test_braille("CMU", expr, "⠉⠕⠇⠕⠛⠄⠭")?;
    return Ok(());
}

#[test]
#[ignore]
fn log_10_2_10() -> Result<()> {
    let expr = "<math><mi>log</mi><mn>0,2</mn><mo>=</mo><mover><mn>1</mn><mo>&#xAF;</mo></mover><mo>,</mo>
        <mn>30103</mn></math>";
    test_braille("CMU", expr, "⠇⠕⠛⠄⠼⠚⠂⠃⠶⠼⠥⠂⠉⠚⠁⠚⠉")?;
    return Ok(());

}

#[test]
fn ray_11_1_1() -> Result<()> {
    let expr = "<math><mover><mi>r</mi><mo>⟷</mo></mover></math>";
    test_braille("CMU", expr, "⠐⠒⠂⠗")?;
    return Ok(());

}

#[test]
fn ray_11_1_2() -> Result<()> {
    let expr = "<math><mover><mrow><mi>P</mi><mi>Q</mi></mrow><mo>⟷</mo></mover></math>";
    test_braille("CMU", expr, "⠐⠒⠂⠢⠨⠏⠨⠟⠔")?;
    return Ok(());

}

#[test]
fn ray_11_1_3() -> Result<()> {
    let expr = "<math><mover><mi>z</mi><mo>→</mo></mover></math>";
    test_braille("CMU", expr, "⠒⠂⠵")?;
    return Ok(());

}

#[test]
fn ray_11_1_4() -> Result<()> {
    let expr = "<math><mover><mi>z</mi><mo>⟵</mo></mover></math>";
    test_braille("CMU", expr, "⠐⠒⠵")?;
    return Ok(());

}

#[test]
fn ray_11_1_5() -> Result<()> {
    // 11.1: ray from O through A
    let expr = "<math><mover><mrow><mi>O</mi><mi>A</mi></mrow><mo>→</mo></mover></math>";
    test_braille("CMU", expr, "⠒⠂⠢⠨⠕⠨⠁⠔")?;
    return Ok(());
}

#[test]
fn angle_11_1_7() -> Result<()> {
    let expr = "<math><mover><mi>A</mi><mo>^</mo></mover></math>";
    test_braille("CMU", expr, "⠘⠒⠨⠁")?;
    return Ok(());

}

#[test]
fn angle_11_1_8() -> Result<()> {
    let expr = "<math><mover><mrow><mi>a</mi><mi>o</mi><mi>b</mi></mrow><mo>^</mo></mover></math>";
    test_braille("CMU", expr, "⠘⠒⠢⠁⠕⠃⠔")?;
    return Ok(());

}

#[test]
fn arc_11_1_12() -> Result<()> {
    // 11.1: arc s
    let expr = "<math><mover><mi>s</mi><mo>⏜</mo></mover></math>";
    test_braille("CMU", expr, "⠈⠒⠎")?;
    return Ok(());
}

#[test]
fn arc_over_letters() -> Result<()> {
    // Not from the book: the arc over two points is the same sign as the arc over "s" in 11.1, whichever character is used for it.
    for arc in ["⏜", "⌢", "⌒"] {
        let expr = format!("<math><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo>{arc}</mo></mover></math>");
        test_braille("CMU", &expr, "⠈⠒⠢⠨⠁⠨⠃⠔")?;
    }
    return Ok(());
}

#[test]
fn arc_of_angle_11_1_13() -> Result<()> {
    // 11.1: arc of the angle abc.
    // This might be a mistake in the book (a small arc, open at the top, before "abc"). If another example differs, this one is likely wrong.
    let expr = "<math><mo>⌣</mo><mi>a</mi><mi>b</mi><mi>c</mi></math>";
    test_braille("CMU", expr, "⠢⠜⠢⠁⠃⠉⠔")?;
    return Ok(());
}

#[test]
fn opposite_vector_11_2_2() -> Result<()> {
    // 11.2: opposite of the vector v
    let expr = "<math><mover><mi>v</mi><mo>←</mo></mover></math>";
    test_braille("CMU", expr, "⠐⠒⠧")?;
    return Ok(());
}

#[test]
fn vector_11_2_3() -> Result<()> {
    let expr = "<math><mfenced open='|' close='|'><mover><mi>v</mi><mo>⟶</mo></mover></mfenced></math>";
    test_braille("CMU", expr, "⠸⠀⠒⠂⠧⠸⠀")?;
    return Ok(());

}

#[test]
fn vector_11_2_4() -> Result<()> {
    let expr = "<math><mfenced open='‖' close='‖'><mover><mi>v</mi><mo>⟶</mo></mover></mfenced></math>";
    test_braille("CMU", expr, "⠸⠇⠒⠂⠧⠸⠇")?;
    return Ok(());

}

#[test]
fn vector_11_2_5() -> Result<()> {
    let expr = "<math><mfenced open='|' close='|'><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo>⟶</mo></mover></mfenced>
        </math>";
    // modified to include space at end as in vector_11_2_3
    test_braille("CMU", expr, "⠸⠀⠒⠂⠢⠨⠁⠨⠃⠔⠸⠀")?;
    return Ok(());

}

#[test]
fn vector_11_2_6() -> Result<()> {
    let expr = "<math><mfenced open='‖' close='‖'><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo>⟶</mo></mover></mfenced>
        </math>";
    test_braille("CMU", expr, "⠸⠇⠒⠂⠢⠨⠁⠨⠃⠔⠸⠇")?;
    return Ok(());

}

#[test]
fn axial_vector_11_2_7() -> Result<()> {
    // 11.2: positive axial vector α.
    // The curved arrow is "⤻" (U+293B). The sign comes before the letter in braille.
    let expr = "<math><mover><mi>α</mi><mo>⤻</mo></mover></math>";
    test_braille("CMU", expr, "⠠⠱⠈⠁")?;
    return Ok(());
}

#[test]
fn axial_vector_11_2_8() -> Result<()> {
    // 11.2: negative axial vector α.
    // The curved arrow is "↷" (U+21B7). The sign comes before the letter in braille.
    let expr = "<math><mover><mi>α</mi><mo>↷</mo></mover></math>";
    test_braille("CMU", expr, "⠈⠜⠈⠁")?;
    return Ok(());
}

#[test]
fn vector_11_2_9() -> Result<()> {
    let expr = "<math><mfenced open='[' close=']'><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo>⟶</mo></mover></mfenced>
        </math>";
    test_braille("CMU", expr, "⠷⠒⠂⠢⠨⠁⠨⠃⠔⠾")?;
    return Ok(());

}

#[test]
fn parallel_11_3_1() -> Result<()> {
    let expr = "<math><mover><mi>l</mi><mo>&#x2194;</mo></mover><mo>&#x2225;</mo>
        <menclose notation='top'><mi>M</mi><mi>N</mi></menclose></math>";
    test_braille("CMU", expr, "⠐⠒⠂⠇⠸⠇⠈⠉⠢⠨⠍⠨⠝⠔")?;
    return Ok(());

}

#[test]
fn perpendicular_11_3_2() -> Result<()> {
    let expr = "<math><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo>&#x2194;</mo></mover><mo>&#x22A5;</mo>
        <mover><mrow><mi>O</mi><mi>X</mi></mrow><mo>&#x2192;</mo></mover></math>";
    test_braille("CMU", expr, "⠐⠒⠂⠢⠨⠁⠨⠃⠔⠼⠄⠒⠂⠢⠨⠕⠨⠭⠔")?;
    return Ok(());

}

#[test]
fn vector_11_4_1() -> Result<()> {
    let expr = "<math><mover><mi>v</mi><mo>&#x2192;</mo></mover><mo>&#xB7;</mo>
        <mover><mi>w</mi><mo>&#x2192;</mo></mover></math>";
    test_braille("CMU", expr, "⠒⠂⠧⠠⠀⠒⠂⠺")?;
    return Ok(());

}

#[test]
fn vector_11_4_2() -> Result<()> {
    let expr = "<math><mfenced open='&lt;' close='&gt;'><mrow><mover><mi>v</mi><mo>&#x2192;</mo></mover><mo>,</mo>
        <mover><mi>w</mi><mo>&#x2192;</mo></mover></mrow></mfenced></math>";
    test_braille("CMU", expr, "⠐⠅⠒⠂⠧⠀⠂⠒⠂⠺⠨⠂")?;
    return Ok(());

}

#[test]
fn scalar_product_no_arrows_11_4() -> Result<()> {
    // 11.4: scalar product of v and w. The arrows are left out, which the book allows if it is clear that they are vectors.
    let expr = "<math><mo>⟨</mo><mi>v</mi><mo>,</mo><mi>w</mi><mo>⟩</mo></math>";
    test_braille("CMU", expr, "⠐⠅⠧⠀⠂⠺⠨⠂")?;
    return Ok(());
}

#[test]
fn vector_11_4_3() -> Result<()> {
    let expr = "<math><mover><mi>v</mi><mo>&#x2192;</mo></mover><mo>×</mo>
        <mover><mi>w</mi><mo>&#x2192;</mo></mover></math>";
    test_braille("CMU", expr, "⠒⠂⠧⠈⠦⠒⠂⠺")?;
    return Ok(());

}

#[test]
fn vector_11_4_4() -> Result<()> {
    // 11.4: sum of the vectors v and w. The book has two versions of the braille: ⠒⠂⠧⠈⠖⠒⠂⠺ and this one, without dot 4.
    // Dot 4 could be used to avoid confusion with the scalar operation (⠈⠖ for the sum, ⠈⠤ for the difference, ⠈⠦ for the product).
    let expr = "<math><mover><mi>v</mi><mo>&#x2192;</mo></mover><mo>+</mo>
        <mover><mi>w</mi><mo>&#x2192;</mo></mover></math>";
    test_braille("CMU", expr, "⠒⠂⠧⠖⠒⠂⠺")?;
    return Ok(());

}

#[test]
fn degrees_11_5_1() -> Result<()> {
    let expr = "<math><mn>90</mn><mo>&#xB0;</mo></math>";
    test_braille("CMU", expr, "⠼⠊⠚⠴")?;
    return Ok(());

}

#[test]
fn degrees_11_5_2() -> Result<()> {
    let expr = "<math><mn>37</mn><mo>&#xB0;</mo><mn>22</mn><mo>'</mo><mn>49</mn><mo>''</mo></math>";
    test_braille("CMU", expr, "⠼⠉⠛⠴⠼⠃⠃⠳⠼⠙⠊⠳⠳")?;
    return Ok(());

}

#[test]
fn triangle_11_6() -> Result<()> {
    let expr = "<math><mo>&#x25B3;</mo><mi>a</mi><mi>b</mi><mi>c</mi></math>";
    test_braille("CMU", expr, "⠠⠾⠁⠃⠉")?;
    return Ok(());

}

#[test]
fn mean_12() -> Result<()> {
    // 12: mean of x
    let expr = "<math><mover><mi>x</mi><mo>¯</mo></mover></math>";
    test_braille("CMU", expr, "⠈⠉⠭")?;
    return Ok(());
}

#[test]
fn population_mean_12() -> Result<()> {
    // 12: population mean of x
    let expr = "<math><mo>⟨</mo><mi>x</mi><mo>⟩</mo></math>";
    test_braille("CMU", expr, "⠐⠅⠭⠨⠂")?;
    return Ok(());
}

#[test]
fn statistics_mo_12() -> Result<()> {
    // 12: Mo (mode). A notation with more than one letter ends with dot 3.
    let expr = "<math><mi>Mo</mi></math>";
    test_braille("CMU", expr, "⠨⠍⠕⠄")?;
    return Ok(());
}

#[test]
fn statistics_me_12() -> Result<()> {
    // 12: Me (median). A notation with more than one letter ends with dot 3.
    let expr = "<math><mi>Me</mi></math>";
    test_braille("CMU", expr, "⠨⠍⠑⠄")?;
    return Ok(());
}

#[test]
fn statistics_iqr_12() -> Result<()> {
    // 12: IQR (interquartile range). A notation with more than one letter ends with dot 3.
    let expr = "<math><mi>IQR</mi></math>";
    test_braille("CMU", expr, "⠨⠊⠨⠟⠨⠗⠄")?;
    return Ok(());
}

#[test]
fn statistics_var_12() -> Result<()> {
    // 12: Var (variance). A notation with more than one letter ends with dot 3.
    let expr = "<math><mi>Var</mi></math>";
    test_braille("CMU", expr, "⠨⠧⠁⠗⠄")?;
    return Ok(());
}

#[test]
fn statistics_qv_12() -> Result<()> {
    // 12: QV (quasi-variance). A notation with more than one letter ends with dot 3.
    let expr = "<math><mi>QV</mi></math>";
    test_braille("CMU", expr, "⠨⠟⠨⠧⠄")?;
    return Ok(());
}

#[test]
fn statistics_cv_12() -> Result<()> {
    // 12: CV (coefficient of variation). A notation with more than one letter ends with dot 3.
    let expr = "<math><mi>CV</mi></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠧⠄")?;
    return Ok(());
}

#[test]
fn statistics_cov_12() -> Result<()> {
    // 12: Cov (covariance). A notation with more than one letter ends with dot 3.
    let expr = "<math><mi>Cov</mi></math>";
    test_braille("CMU", expr, "⠨⠉⠕⠧⠄")?;
    return Ok(());
}

#[test]
fn statistics_ic_12() -> Result<()> {
    // 12: IC (confidence interval). A notation with more than one letter ends with dot 3.
    let expr = "<math><mi>IC</mi></math>";
    test_braille("CMU", expr, "⠨⠊⠨⠉⠄")?;
    return Ok(());
}

#[test]
fn statistics_be_12() -> Result<()> {
    // 12: Be (Bernoulli distribution). A notation with more than one letter ends with dot 3.
    let expr = "<math><mi>Be</mi></math>";
    test_braille("CMU", expr, "⠨⠃⠑⠄")?;
    return Ok(());
}

#[test]
fn finance_tae_13() -> Result<()> {
    // 13: T.A.E. (equivalent annual rate). The periods are left out.
    // The abbreviation is one token.
    let expr = "<math><mi>T.A.E.</mi></math>";
    test_braille("CMU", expr, "⠨⠞⠨⠁⠨⠑⠄")?;
    return Ok(());
}

#[test]
fn finance_va_13() -> Result<()> {
    // 13: VA (present value)
    let expr = "<math><mi>VA</mi></math>";
    test_braille("CMU", expr, "⠨⠧⠨⠁⠄")?;
    return Ok(());
}

#[test]
fn arithmetic_no_spaces_14_1() -> Result<()> {
    // Chapter 14.1. 3+4=7, written with no spaces.
    let expr = "<math><mn>3</mn><mo>+</mo><mn>4</mn><mo>=</mo><mn>7</mn></math>";
    test_braille("CMU", expr, "⠼⠉⠖⠼⠙⠶⠼⠛")?;
    return Ok(());
}

#[test]
fn comma_list_14_1() -> Result<()> {
    // Chapter 14.1. 1, 2, 3, 4. The comma is a separator, so a blank cell comes before it.
    let expr = "<math><mn>1</mn><mo>,</mo><mn>2</mn><mo>,</mo><mn>3</mn><mo>,</mo><mn>4</mn></math>";
    test_braille("CMU", expr, "⠼⠁⠀⠂⠼⠃⠀⠂⠼⠉⠀⠂⠼⠙")?;
    return Ok(());
}

#[test]
fn log_product_14_1() -> Result<()> {
    // Chapter 14.1. log(M × N) = log M + log N. The ink dot is the aspa times sign. The Spanish sentence around the formula is not part of the test.
    let expr = r#"<math>
        <mi>log</mi><mo>(</mo><mi>M</mi><mo>&#xD7;</mo><mi>N</mi><mo>)</mo>
        <mo>=</mo><mi>log</mi><mi>M</mi><mo>+</mo><mi>log</mi><mi>N</mi>
    </math>"#;
    test_braille("CMU", expr, "⠇⠕⠛⠄⠣⠨⠍⠦⠨⠝⠜⠶⠇⠕⠛⠄⠨⠍⠖⠇⠕⠛⠄⠨⠝")?;
    return Ok(());
}

#[test]
fn log_quotient_14_1() -> Result<()> {
    // Chapter 14.1. log(M/N) = log M - log N. The book repeats the equals sign after the line break; this test uses the formula once.
    let expr = r#"<math>
        <mi>log</mi><mfrac><mi>M</mi><mi>N</mi></mfrac>
        <mo>=</mo><mi>log</mi><mi>M</mi><mo>&#x2212;</mo><mi>log</mi><mi>N</mi>
    </math>"#;
    test_braille("CMU", expr, "⠇⠕⠛⠄⠢⠨⠍⠲⠨⠝⠔⠶⠇⠕⠛⠄⠨⠍⠤⠇⠕⠛⠄⠨⠝")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn pi_digits_line_break_14_2() -> Result<()> {
    // Chapter 14.2. The 38-decimal approximation itself, broken with the mathematical hyphen ⠿ repeated on the next line. The book brailles the number, not "pi equals".
    let expr = "<math><mn>3,14159265358979323846264338327950288419</mn></math>";
    let braille = book_braille(r#"
        ⠼⠉⠂⠁⠙⠁⠑⠊⠃⠋⠑⠉⠑⠓⠊⠛⠊⠉⠃⠉⠓⠙⠋⠃⠋⠙⠉⠉⠓⠉⠃⠿
        ⠿⠛⠊⠑⠚⠃⠓⠓⠙⠁⠊
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn pi_digits_line_break_14_2_one_line() -> Result<()> {
    // Same example as pi_digits_line_break_14_2, on one line. A sign the book repeats after a line break is kept once.
    let expr = "<math><mn>3,14159265358979323846264338327950288419</mn></math>";
    test_braille("CMU", expr, "⠼⠉⠂⠁⠙⠁⠑⠊⠃⠋⠑⠉⠑⠓⠊⠛⠊⠉⠃⠉⠓⠙⠋⠃⠋⠙⠉⠉⠓⠉⠃⠛⠊⠑⠚⠃⠓⠓⠙⠁⠊")?;
    return Ok(());
}

#[test]
fn product_39x_14_2() -> Result<()> {
    // Chapter 14.2. 39x - 147y + 44z, and the same expression broken after 147 with an inserted times sign repeated on the next line.
    let expr = r#"<math>
        <mn>39</mn><mi>x</mi><mo>&#x2212;</mo><mn>147</mn><mi>y</mi><mo>+</mo><mn>44</mn><mi>z</mi>
    </math>"#;
    test_braille("CMU", expr, "⠼⠉⠊⠭⠤⠼⠁⠙⠛⠽⠖⠼⠙⠙⠵")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn product_39x_broken_14_2() -> Result<()> {
    // Chapter 14.2. The break of 39x - 147y + 44z after 147. The times sign is repeated on the next line.
    let expr = r#"<math><mn>39</mn><mi>x</mi><mo>&#x2212;</mo><mn>147</mn>
        <mo linebreak='newline' linebreakstyle='duplicate'>&#xD7;</mo><mi>y</mi><mo>+</mo><mn>44</mn>
        <mi>z</mi></math>"#;
    let braille = book_braille(r#"
        ⠼⠉⠊⠭⠤⠼⠁⠙⠛⠦
        ⠀⠀⠦⠽⠖⠼⠙⠙⠵
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn product_39x_broken_14_2_one_line() -> Result<()> {
    // Same example as product_39x_broken_14_2, on one line. The times sign the book repeats after the line break is kept once.
    let expr = r#"<math><mn>39</mn><mi>x</mi><mo>&#x2212;</mo><mn>147</mn>
        <mo>&#xD7;</mo><mi>y</mi><mo>+</mo><mn>44</mn><mi>z</mi></math>"#;
    test_braille("CMU", expr, "⠼⠉⠊⠭⠤⠼⠁⠙⠛⠦⠽⠖⠼⠙⠙⠵")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn set_comprehension_line_break_14_2() -> Result<()> {
    // Chapter 14.2. C = {x / x in N, 6 divides x, x <= 12}. The slash is the braille ⠠⠂, not the "such that" colon. The less-than-or-equal sign is repeated at the start of the next braille line.
    let expr = r#"<math><mi>C</mi><mo>=</mo><mo>{</mo><mi>x</mi><mo>/</mo><mi>x</mi><mo>&#x2208;</mo><mi>&#x2115;</mi>
        <mo>,</mo><mn>6</mn><mo>|</mo><mi>x</mi><mo>,</mo><mi>x</mi>
        <mo linebreak='newline' linebreakstyle='duplicate'>&#x2264;</mo><mn>12</mn><mo>}</mo></math>"#;
    let braille = book_braille(r#"
        ⠨⠉⠶⠐⠇⠭⠠⠂⠭⠣⠂⠸⠝⠀⠂⠼⠋⠸⠀⠭⠀⠂⠭⠪⠶
        ⠀⠀⠀⠀⠀⠪⠶⠼⠁⠃⠸⠂
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn set_comprehension_line_break_14_2_one_line() -> Result<()> {
    // Same example as set_comprehension_line_break_14_2, on one line. A sign the book repeats after a line break is kept once.
    let expr = r#"<math>
        <mi>C</mi><mo>=</mo><mo>{</mo><mi>x</mi><mo>/</mo><mi>x</mi><mo>&#x2208;</mo><mi>&#x2115;</mi><mo>,</mo>
        <mn>6</mn><mo>|</mo><mi>x</mi><mo>,</mo><mi>x</mi><mo>&#x2264;</mo><mn>12</mn><mo>}</mo>
    </math>"#;
    test_braille("CMU", expr, "⠨⠉⠶⠐⠇⠭⠠⠂⠭⠣⠂⠸⠝⠀⠂⠼⠋⠸⠀⠭⠀⠂⠭⠪⠶⠼⠁⠃⠸⠂")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn set_extension_line_break_14_2() -> Result<()> {
    // Chapter 14.2. A = {a, b, c, d, e, f, g, h, i, j, k, l, m}. The print glyphs for i and m look like l; the braille is a through m. The line breaks after h and the comma is not repeated.
    let expr = r#"<math><mi>A</mi><mo>=</mo><mo>{</mo><mi>a</mi><mo>,</mo><mi>b</mi><mo>,</mo><mi>c</mi><mo>,</mo>
        <mi>d</mi><mo>,</mo><mi>e</mi><mo>,</mo><mi>f</mi><mo>,</mo><mi>g</mi><mo>,</mo><mi>h</mi>
        <mo linebreak='newline' linebreakstyle='after'>,</mo><mi>i</mi><mo>,</mo><mi>j</mi><mo>,</mo><mi>k</mi>
        <mo>,</mo><mi>l</mi><mo>,</mo><mi>m</mi><mo>}</mo></math>"#;
    let braille = book_braille(r#"
        ⠨⠁⠶⠐⠇⠁⠀⠂⠃⠀⠂⠉⠀⠂⠙⠀⠂⠑⠀⠂⠋⠀⠂⠛⠀⠂⠓⠀⠂
        ⠀⠀⠀⠀⠀⠊⠀⠂⠚⠀⠂⠅⠀⠂⠇⠀⠂⠍⠸⠂
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn set_extension_line_break_14_2_one_line() -> Result<()> {
    // Same example as set_extension_line_break_14_2, on one line. A sign the book repeats after a line break is kept once.
    let expr = r#"<math>
        <mi>A</mi><mo>=</mo><mo>{</mo>
        <mi>a</mi><mo>,</mo><mi>b</mi><mo>,</mo><mi>c</mi><mo>,</mo><mi>d</mi><mo>,</mo>
        <mi>e</mi><mo>,</mo><mi>f</mi><mo>,</mo><mi>g</mi><mo>,</mo><mi>h</mi><mo>,</mo>
        <mi>i</mi><mo>,</mo><mi>j</mi><mo>,</mo><mi>k</mi><mo>,</mo><mi>l</mi><mo>,</mo><mi>m</mi>
        <mo>}</mo>
    </math>"#;
    test_braille("CMU", expr, "⠨⠁⠶⠐⠇⠁⠀⠂⠃⠀⠂⠉⠀⠂⠙⠀⠂⠑⠀⠂⠋⠀⠂⠛⠀⠂⠓⠀⠂⠊⠀⠂⠚⠀⠂⠅⠀⠂⠇⠀⠂⠍⠸⠂")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn limit_line_break_14_2_a() -> Result<()> {
    // Chapter 14.2. lim (2x^3+15x) = lim (2x^3) = +infinity, as x tends to +infinity. Equals signs are repeated after each break.
    let expr = r#"<math>
        <munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mo>+</mo><mo>&#x221E;</mo></mrow></munder>
        <mo>(</mo><mn>2</mn><msup><mi>x</mi><mn>3</mn></msup><mo>+</mo><mn>15</mn><mi>x</mi><mo>)</mo>
        <mo linebreak='newline' linebreakstyle='duplicate'>=</mo>
        <munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mo>+</mo><mo>&#x221E;</mo></mrow></munder>
        <mo>(</mo><mn>2</mn><msup><mi>x</mi><mn>3</mn></msup><mo>)</mo>
        <mo linebreak='newline' linebreakstyle='duplicate'>=</mo><mo>+</mo><mo>&#x221E;</mo>
    </math>"#;
    let braille = book_braille(r#"
        ⠇⠊⠍⠄⠭⠒⠂⠖⠼⠳⠱⠣⠼⠃⠭⠡⠼⠉⠖⠼⠁⠑⠭⠜⠶
        ⠀⠀⠶⠇⠊⠍⠄⠭⠒⠂⠖⠼⠳⠱⠣⠼⠃⠭⠡⠼⠉⠜⠶
        ⠀⠀⠶⠖⠼⠳
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn limit_line_break_14_2_a_one_line() -> Result<()> {
    // Same example as limit_line_break_14_2_a, on one line. A sign the book repeats after a line break is kept once.
    let expr = r#"<math>
        <munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mo>+</mo><mo>&#x221E;</mo></mrow></munder>
        <mo>(</mo><mn>2</mn><msup><mi>x</mi><mn>3</mn></msup><mo>+</mo><mn>15</mn><mi>x</mi><mo>)</mo>
        <mo>=</mo>
        <munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mo>+</mo><mo>&#x221E;</mo></mrow></munder>
        <mo>(</mo><mn>2</mn><msup><mi>x</mi><mn>3</mn></msup><mo>)</mo>
        <mo>=</mo><mo>+</mo><mo>&#x221E;</mo>
    </math>"#;
    test_braille("CMU", expr, "⠇⠊⠍⠄⠭⠒⠂⠖⠼⠳⠱⠣⠼⠃⠭⠡⠼⠉⠖⠼⠁⠑⠭⠜⠶⠇⠊⠍⠄⠭⠒⠂⠖⠼⠳⠱⠣⠼⠃⠭⠡⠼⠉⠜⠶⠖⠼⠳")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn limit_line_break_14_2_b() -> Result<()> {
    // Chapter 14.2. The longer limit broken on operators, including a break in the middle of a sum so the operator is repeated.
    let expr = r#"<math>
        <munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mo>&#x2212;</mo><mo>&#x221E;</mo></mrow></munder>
        <mo>(</mo><mn>2</mn><msup><mi>x</mi><mn>3</mn></msup><mo>&#x2212;</mo><mn>15</mn>
        <msup><mi>y</mi><mn>3</mn></msup><mo>+</mo><mn>8</mn><mi>x</mi>
        <mo linebreak='newline' linebreakstyle='duplicate'>&#x2212;</mo><mn>5</mn><mi>y</mi><mo>+</mo><mn>12</mn>
        <mo>)</mo><mo linebreak='newline' linebreakstyle='duplicate'>=</mo>
        <munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mo>&#x2212;</mo><mo>&#x221E;</mo></mrow></munder>
        <mo>(</mo><mn>2</mn><msup><mi>x</mi><mn>3</mn></msup><mo>&#x2212;</mo><mn>15</mn>
        <msup><mi>y</mi><mn>3</mn></msup><mo linebreak='newline' linebreakstyle='duplicate'>+</mo><mn>12</mn><mo>)</mo>
        <mo>=</mo><mo>&#x2212;</mo><mo>&#x221E;</mo></math>"#;
    let braille = book_braille(r#"
        ⠇⠊⠍⠄⠭⠒⠂⠤⠼⠳⠱⠣⠼⠃⠭⠡⠼⠉⠤⠼⠁⠑⠽⠡⠼⠉⠖⠼⠓⠭⠤
        ⠀⠀⠤⠼⠑⠽⠖⠼⠁⠃⠜⠶
        ⠀⠀⠶⠇⠊⠍⠄⠭⠒⠂⠤⠼⠳⠱⠣⠼⠃⠭⠡⠼⠉⠤⠼⠁⠑⠽⠡⠼⠉⠖
        ⠀⠀⠖⠼⠁⠃⠜⠶⠤⠼⠳
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn limit_line_break_14_2_b_one_line() -> Result<()> {
    // Same example as limit_line_break_14_2_b, on one line. A sign the book repeats after a line break is kept once.
    let expr = r#"<math>
        <munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mo>&#x2212;</mo><mo>&#x221E;</mo></mrow></munder>
        <mo>(</mo><mn>2</mn><msup><mi>x</mi><mn>3</mn></msup><mo>&#x2212;</mo><mn>15</mn>
        <msup><mi>y</mi><mn>3</mn></msup><mo>+</mo><mn>8</mn><mi>x</mi><mo>&#x2212;</mo><mn>5</mn><mi>y</mi><mo>+</mo>
        <mn>12</mn><mo>)</mo><mo>=</mo>
        <munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mo>&#x2212;</mo><mo>&#x221E;</mo></mrow></munder>
        <mo>(</mo><mn>2</mn><msup><mi>x</mi><mn>3</mn></msup><mo>&#x2212;</mo><mn>15</mn>
        <msup><mi>y</mi><mn>3</mn></msup><mo>+</mo><mn>12</mn><mo>)</mo><mo>=</mo><mo>&#x2212;</mo>
        <mo>&#x221E;</mo></math>"#;
    test_braille("CMU", expr, "⠇⠊⠍⠄⠭⠒⠂⠤⠼⠳⠱⠣⠼⠃⠭⠡⠼⠉⠤⠼⠁⠑⠽⠡⠼⠉⠖⠼⠓⠭⠤⠼⠑⠽⠖⠼⠁⠃⠜⠶⠇⠊⠍⠄⠭⠒⠂⠤⠼⠳⠱⠣⠼⠃⠭⠡⠼⠉⠤⠼⠁⠑⠽⠡⠼⠉⠖⠼⠁⠃⠜⠶⠤⠼⠳")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn limit_line_break_14_2_c() -> Result<()> {
    // 14.2: the limit in limit_line_break_14_2_b with other breaks: an equals sign does not have to start a line.
    let expr = "<math><munder><mi>lim</mi><mrow><mi>x</mi><mo>→</mo><mo>-</mo><mo>∞</mo></mrow></munder><mo>(</mo>
        <mn>2</mn><msup><mi>x</mi><mn>3</mn></msup><mo>-</mo><mn>15</mn><msup><mi>y</mi><mn>3</mn></msup><mo>+</mo>
        <mn>8</mn><mi>x</mi><mo linebreak='newline' linebreakstyle='duplicate'>-</mo><mn>5</mn><mi>y</mi><mo>+</mo>
        <mn>12</mn><mo>)</mo><mo>=</mo><munder><mi>lim</mi><mrow><mi>x</mi><mo>→</mo><mo>-</mo>
        <mo>∞</mo></mrow></munder><mo>(</mo><mn>2</mn><msup><mi>x</mi><mn>3</mn></msup>
        <mo linebreak='newline' linebreakstyle='duplicate'>-</mo><mn>15</mn><msup><mi>y</mi><mn>3</mn></msup><mo>+</mo>
        <mn>12</mn><mo>)</mo><mo>=</mo><mo>-</mo><mo>∞</mo></math>";
    let braille = book_braille(r#"
        ⠇⠊⠍⠄⠭⠒⠂⠤⠼⠳⠱⠣⠼⠃⠭⠡⠼⠉⠤⠼⠁⠑⠽⠡⠼⠉⠖⠼⠓⠭⠤
        ⠀⠀⠤⠼⠑⠽⠖⠼⠁⠃⠜⠶⠇⠊⠍⠄⠭⠒⠂⠤⠼⠳⠱⠣⠼⠃⠭⠡⠼⠉⠤
        ⠀⠀⠤⠼⠁⠑⠽⠡⠼⠉⠖⠼⠁⠃⠜⠶⠤⠼⠳
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn limit_line_break_14_2_c_one_line() -> Result<()> {
    // Same example as limit_line_break_14_2_c, on one line. A sign the book repeats after a line break is kept once.
    let expr = r#"<math>
        <munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mo>&#x2212;</mo><mo>&#x221E;</mo></mrow></munder>
        <mo>(</mo><mn>2</mn><msup><mi>x</mi><mn>3</mn></msup><mo>&#x2212;</mo><mn>15</mn>
        <msup><mi>y</mi><mn>3</mn></msup><mo>+</mo><mn>8</mn><mi>x</mi><mo>&#x2212;</mo><mn>5</mn><mi>y</mi><mo>+</mo>
        <mn>12</mn><mo>)</mo><mo>=</mo>
        <munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mo>&#x2212;</mo><mo>&#x221E;</mo></mrow></munder>
        <mo>(</mo><mn>2</mn><msup><mi>x</mi><mn>3</mn></msup><mo>&#x2212;</mo><mn>15</mn>
        <msup><mi>y</mi><mn>3</mn></msup><mo>+</mo><mn>12</mn><mo>)</mo><mo>=</mo><mo>&#x2212;</mo>
        <mo>&#x221E;</mo></math>"#;
    test_braille("CMU", expr, "⠇⠊⠍⠄⠭⠒⠂⠤⠼⠳⠱⠣⠼⠃⠭⠡⠼⠉⠤⠼⠁⠑⠽⠡⠼⠉⠖⠼⠓⠭⠤⠼⠑⠽⠖⠼⠁⠃⠜⠶⠇⠊⠍⠄⠭⠒⠂⠤⠼⠳⠱⠣⠼⠃⠭⠡⠼⠉⠤⠼⠁⠑⠽⠡⠼⠉⠖⠼⠁⠃⠜⠶⠤⠼⠳")?;
    return Ok(());
}

#[test]
fn cancellation_14_3_3() -> Result<()> {
    // this uses various forms of crossouts to make the test better -- the original only has horizontal crossouts. All should have the same braille.
    let expr = "<math>
        <mfrac>
            <mrow>
                <menclose notation='downdiagonalstrike updiagonalstrike'><mn>2</mn><mi>x</mi></menclose>
                <mo>(</mo><mi>x</mi><mo>-</mo><mn>2</mn><mo>)</mo>
                <menclose notation='updiagonalstrike'>
                    <msup> <mrow><mo>(</mo><mi>x</mi><mo>-</mo><mn>1</mn><mo>)</mo></mrow> <mn>3</mn> </msup>
                </menclose>
            </mrow>
            <mrow>
                <menclose notation='downdiagonalstrike updiagonalstrike'><mn>2</mn><mi>x</mi></menclose>
                <mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo>
                <menclose notation='horizontalstrike'>
                    <mo>(</mo><mi>x</mi><mo>-</mo><mn>1</mn><mo>)</mo>
                </menclose>
            </mrow>
        </mfrac>
    </math>";
    test_braille("CMU", expr, "⠢⠻⠢⠼⠃⠭⠔⠣⠭⠤⠼⠃⠜⠻⠢⠣⠭⠤⠼⠁⠜⠡⠼⠉⠔⠔⠲⠢⠻⠢⠼⠃⠭⠔⠣⠭⠖⠼⠁⠜⠻⠣⠭⠤⠼⠁⠜⠔")?;
    return Ok(());

}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn cancellation_steps_14_3_a() -> Result<()> {
    // Chapter 14.3 a. The simplification written step by step as successive equalities; nothing is struck out.
    let expr = r#"<math><mfrac linebreak='newline' linebreakstyle='duplicate'><mrow><mn>2</mn><mi>x</mi><mo>(</mo>
        <mi>x</mi><mo>&#x2212;</mo><mn>2</mn><mo>)</mo>
        <msup><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow><mn>3</mn></msup></mrow>
        <mrow><mn>2</mn><mi>x</mi><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo><mo>(</mo><mi>x</mi>
        <mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow></mfrac><mo linebreak='newline' linebreakstyle='duplicate'>=</mo>
        <mfrac linebreak='newline' linebreakstyle='duplicate'><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>2</mn>
        <mo>)</mo><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo>
        <msup><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow><mn>2</mn></msup></mrow>
        <mrow><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn>
        <mo>)</mo></mrow></mfrac><mo linebreak='newline' linebreakstyle='duplicate'>=</mo>
        <mfrac linebreak='newline' linebreakstyle='duplicate'><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>2</mn>
        <mo>)</mo><msup><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow><mn>2</mn></msup></mrow>
        <mrow><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo></mrow></mfrac></math>"#;
    let braille = book_braille(r#"
        ⠢⠼⠃⠭⠣⠭⠤⠼⠃⠜⠣⠭⠤⠼⠁⠜⠡⠼⠉⠔⠲
        ⠀⠀⠲⠢⠼⠃⠭⠣⠭⠖⠼⠁⠜⠣⠭⠤⠼⠁⠜⠔⠶
        ⠶⠢⠣⠭⠤⠼⠃⠜⠣⠭⠤⠼⠁⠜⠣⠭⠤⠼⠁⠜⠡⠼⠃⠔⠲
        ⠀⠀⠲⠢⠣⠭⠖⠼⠁⠜⠣⠭⠤⠼⠁⠜⠔⠶
        ⠶⠢⠣⠭⠤⠼⠃⠜⠣⠭⠤⠼⠁⠜⠡⠼⠃⠔⠲
        ⠀⠀⠲⠣⠭⠖⠼⠁⠜
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn cancellation_steps_14_3_a_one_line() -> Result<()> {
    // Same example as cancellation_steps_14_3_a, on one line. A sign the book repeats after a line break is kept once.
    let expr = r#"<math><mfrac><mrow><mn>2</mn><mi>x</mi><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>2</mn><mo>)</mo>
        <msup><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow><mn>3</mn></msup></mrow>
        <mrow><mn>2</mn><mi>x</mi><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo><mo>(</mo><mi>x</mi>
        <mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow></mfrac><mo>=</mo><mfrac><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo>
        <mn>2</mn><mo>)</mo><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo>
        <msup><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow><mn>2</mn></msup></mrow>
        <mrow><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn>
        <mo>)</mo></mrow></mfrac><mo>=</mo><mfrac><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>2</mn><mo>)</mo>
        <msup><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow><mn>2</mn></msup></mrow>
        <mrow><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo></mrow></mfrac></math>"#;
    test_braille("CMU", expr, "⠢⠼⠃⠭⠣⠭⠤⠼⠃⠜⠣⠭⠤⠼⠁⠜⠡⠼⠉⠔⠲⠢⠼⠃⠭⠣⠭⠖⠼⠁⠜⠣⠭⠤⠼⠁⠜⠔⠶⠢⠣⠭⠤⠼⠃⠜⠣⠭⠤⠼⠁⠜⠣⠭⠤⠼⠁⠜⠡⠼⠃⠔⠲⠢⠣⠭⠖⠼⠁⠜⠣⠭⠤⠼⠁⠜⠔⠶⠢⠣⠭⠤⠼⠃⠜⠣⠭⠤⠼⠁⠜⠡⠼⠃⠔⠲⠣⠭⠖⠼⠁⠜")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn cancellation_final_14_3_b() -> Result<()> {
    // Chapter 14.3 b. The fraction equal to its final simplification; nothing is struck out.
    // The book's braille has a stray ⠢ (?) before the last denominator (x+1), with no closing ⠔; it is removed here (14.3 a and c don't have it).
    let expr = r#"<math><mfrac linebreak='newline' linebreakstyle='duplicate'><mrow><mn>2</mn><mi>x</mi><mo>(</mo>
        <mi>x</mi><mo>&#x2212;</mo><mn>2</mn><mo>)</mo>
        <msup><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow><mn>3</mn></msup></mrow>
        <mrow><mn>2</mn><mi>x</mi><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo><mo>(</mo><mi>x</mi>
        <mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow></mfrac><mo linebreak='newline' linebreakstyle='duplicate'>=</mo>
        <mfrac linebreak='newline' linebreakstyle='duplicate'><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>2</mn>
        <mo>)</mo><msup><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow><mn>2</mn></msup></mrow>
        <mrow><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo></mrow></mfrac></math>"#;
    let braille = book_braille(r#"
        ⠢⠼⠃⠭⠣⠭⠤⠼⠃⠜⠣⠭⠤⠼⠁⠜⠡⠼⠉⠔⠲
        ⠀⠀⠲⠢⠼⠃⠭⠣⠭⠖⠼⠁⠜⠣⠭⠤⠼⠁⠜⠔⠶
        ⠶⠢⠣⠭⠤⠼⠃⠜⠣⠭⠤⠼⠁⠜⠡⠼⠃⠔⠲
        ⠀⠀⠲⠣⠭⠖⠼⠁⠜
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn cancellation_final_14_3_b_one_line() -> Result<()> {
    // Same example as cancellation_final_14_3_b, on one line. A sign the book repeats after a line break is kept once.
    // The book's braille has a stray ⠢ (?) before the last denominator (x+1), with no closing ⠔; it is removed here (14.3 a and c don't have it).
    let expr = r#"<math><mfrac><mrow><mn>2</mn><mi>x</mi><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>2</mn><mo>)</mo>
        <msup><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow><mn>3</mn></msup></mrow>
        <mrow><mn>2</mn><mi>x</mi><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo><mo>(</mo><mi>x</mi>
        <mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow></mfrac><mo>=</mo><mfrac><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo>
        <mn>2</mn><mo>)</mo>
        <msup><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow><mn>2</mn></msup></mrow>
        <mrow><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo></mrow></mfrac></math>"#;
    test_braille("CMU", expr, "⠢⠼⠃⠭⠣⠭⠤⠼⠃⠜⠣⠭⠤⠼⠁⠜⠡⠼⠉⠔⠲⠢⠼⠃⠭⠣⠭⠖⠼⠁⠜⠣⠭⠤⠼⠁⠜⠔⠶⠢⠣⠭⠤⠼⠃⠜⠣⠭⠤⠼⠁⠜⠡⠼⠃⠔⠲⠣⠭⠖⠼⠁⠜")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn cancellation_with_strike_14_3_c() -> Result<()> {
    // Chapter 14.3 c. The fraction with its struck-out factors (horizontal strikes), equal to the simplified fraction. once.rs tests the struck fraction alone.
    let expr = r#"<math><mfrac linebreak='newline' linebreakstyle='duplicate'><mrow>
        <menclose notation='horizontalstrike'><mn>2</mn><mi>x</mi></menclose><mo>(</mo><mi>x</mi><mo>&#x2212;</mo>
        <mn>2</mn><mo>)</mo><menclose notation='horizontalstrike'>
        <msup><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow><mn>3</mn></msup></menclose></mrow>
        <mrow><menclose notation='horizontalstrike'><mn>2</mn><mi>x</mi></menclose><mo>(</mo><mi>x</mi><mo>+</mo>
        <mn>1</mn><mo>)</mo>
        <menclose notation='horizontalstrike'><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo></menclose>
        </mrow></mfrac><mo linebreak='newline' linebreakstyle='duplicate'>=</mo><mfrac><mrow><mo>(</mo><mi>x</mi>
        <mo>&#x2212;</mo><mn>2</mn><mo>)</mo>
        <msup><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow><mn>2</mn></msup></mrow>
        <mrow><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo></mrow></mfrac></math>"#;
    let braille = book_braille(r#"
        ⠢⠻⠢⠼⠃⠭⠔⠣⠭⠤⠼⠃⠜⠻⠢⠣⠭⠤⠼⠁⠜⠡⠼⠉⠔⠔⠲
        ⠀⠀⠲⠢⠻⠢⠼⠃⠭⠔⠣⠭⠖⠼⠁⠜⠻⠣⠭⠤⠼⠁⠜⠔⠶
        ⠶⠢⠣⠭⠤⠼⠃⠜⠣⠭⠤⠼⠁⠜⠡⠼⠃⠔⠲⠣⠭⠖⠼⠁⠜
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn cancellation_with_strike_14_3_c_one_line() -> Result<()> {
    // Same example as cancellation_with_strike_14_3_c, on one line. A sign the book repeats after a line break is kept once.
    let expr = r#"<math><mfrac><mrow><menclose notation='horizontalstrike'><mn>2</mn><mi>x</mi></menclose><mo>(</mo>
        <mi>x</mi><mo>&#x2212;</mo><mn>2</mn><mo>)</mo><menclose notation='horizontalstrike'>
        <msup><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow><mn>3</mn></msup></menclose></mrow>
        <mrow><menclose notation='horizontalstrike'><mn>2</mn><mi>x</mi></menclose><mo>(</mo><mi>x</mi><mo>+</mo>
        <mn>1</mn><mo>)</mo>
        <menclose notation='horizontalstrike'><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo></menclose>
        </mrow></mfrac><mo>=</mo><mfrac><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>2</mn><mo>)</mo>
        <msup><mrow><mo>(</mo><mi>x</mi><mo>&#x2212;</mo><mn>1</mn><mo>)</mo></mrow><mn>2</mn></msup></mrow>
        <mrow><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo></mrow></mfrac></math>"#;
    test_braille("CMU", expr, "⠢⠻⠢⠼⠃⠭⠔⠣⠭⠤⠼⠃⠜⠻⠢⠣⠭⠤⠼⠁⠜⠡⠼⠉⠔⠔⠲⠢⠻⠢⠼⠃⠭⠔⠣⠭⠖⠼⠁⠜⠻⠣⠭⠤⠼⠁⠜⠔⠶⠢⠣⠭⠤⠼⠃⠜⠣⠭⠤⠼⠁⠜⠡⠼⠃⠔⠲⠣⠭⠖⠼⠁⠜")?;
    return Ok(());
}

#[test]
#[ignore = "color not supported in MathCAT"]
fn colored_digits_14_4() -> Result<()> {
    // MathML uncertain: Chapter 14.4. 8592 written 8.592, with the odd digits 5 and 9 in blue. The dot is a thousands separator. Splitting the number into three mn around an mo is one way to color some of its digits.
    let expr = r#"<math>
        <mn>8</mn><mo>.</mo><mn mathcolor='#0000FF'>59</mn><mn>2</mn>
    </math>"#;
    test_braille("CMU", expr, "⠼⠓⠄⠵⠮⠃")?;
    return Ok(());
}

#[test]
#[ignore = "color not supported in MathCAT"]
fn colored_letters_14_4() -> Result<()> {
    // Chapter 14.4. X + y + z = H. X is black, y is red, z is green, H is green. The prefixes differ for the lowercase and the capital green letter.
    let expr = r#"<math>
        <mi>X</mi><mo>+</mo><mi mathcolor='red'>y</mi><mo>+</mo>
        <mi mathcolor='green'>z</mi><mo>=</mo><mi mathcolor='green'>H</mi>
    </math>"#;
    test_braille("CMU", expr, "⠨⠭⠖⠠⠽⠖⠬⠵⠶⠩⠓")?;
    return Ok(());
}

#[test]
fn omission_14_5_1() -> Result<()> {
    // Single and double '_' are used (from WIRIS) for a more robust test -- example seems to use two "_"s for a blank (added 'intent')
    let expr = "<math><mn>5</mn><mi intent=':blank'>_</mi><mn>4</mn><mi intent=':blank'>_</mi><mi intent=':blank'>_</mi>
        <mn>2</mn><mo>=</mo><mn>10</mn></math>";
    test_braille("CMU", expr, "⠼⠑⠰⠼⠙⠰⠼⠃⠶⠼⠁⠚")?;
    return Ok(());

}

#[test]
fn omission_14_5_2() -> Result<()> {
    // copied from example and pasted into WIRIS
    let expr = "<math><mn>12</mn><mo>+</mo><mn>13</mn><mo>=</mo><mi intent=':blank'>_</mi><mo>&#xA0;</mo>
        <mi intent=':blank'>_</mi></math>";
    test_braille("CMU", expr, "⠼⠁⠃⠖⠼⠁⠉⠶⠼⠰⠰")?;
    return Ok(());

}

#[test]
fn omission_14_5_3() -> Result<()> {
    // copied from example and pasted into WIRIS
    let expr = "<math><mn>23</mn><mo>+</mo><mn>145</mn><mo>=</mo><mn>1</mn><mi intent=':blank'>_</mi><mo>&#xA0;</mo>
        <mi intent=':blank'>_</mi></math>";
    test_braille("CMU", expr, "⠼⠃⠉⠖⠼⠁⠙⠑⠶⠼⠁⠰⠰")?;
    return Ok(());

}

#[test]
fn omission_14_5_4() -> Result<()> {
    // copied from example and pasted into WIRIS
    let expr = "<math><mn>719</mn><mo>+</mo><mn>83</mn><mo>=</mo><mi intent=':blank'>_</mi>
        <mi intent=':blank'>_</mi></math>";
    test_braille("CMU", expr, "⠼⠛⠁⠊⠖⠼⠓⠉⠶⠰⠤⠆")?;
    return Ok(());

}

#[test]
fn omission_14_5_5() -> Result<()> {
    let expr = "<math><mn>3</mn><mo>&#xF7;</mo><mn>12</mn><mo>=</mo><mn>18</mn><mo>&#xF7;</mo>
        <menclose notation='box'><mo>&#xA0;</mo><mo>&#xA0;</mo><mo>&#xA0;</mo></menclose></math>";
    test_braille("CMU", expr, "⠼⠉⠂⠆⠀⠶⠼⠁⠓⠲⠰⠤⠆")?;
    return Ok(());

}

#[test]
fn omission_three_digits_14_5() -> Result<()> {
    // 14.5: a blank for a number with three digits
    let expr = "<math><mi intent=':blank'>_</mi><mo>&#xA0;</mo><mi intent=':blank'>_</mi><mo>&#xA0;</mo>
        <mi intent=':blank'>_</mi></math>";
    test_braille("CMU", expr, "⠼⠰⠰⠰")?;
    return Ok(());
}

#[test]
fn units_appendix_1_2_1() -> Result<()> {
    let expr = "<math>
        <mi mathvariant='normal' intent=':unit'>J</mi>
        <mo>=</mo>
        <mi intent=':unit'>kg</mi>
        <mo>&#xA0;</mo>
        <msup><mi mathvariant='normal' intent=':unit'>m</mi><mn>2</mn></msup>
        <mo>&#xA0;</mo>
        <msup><mi mathvariant='normal' intent=':unit'>s</mi><mrow><mo>-</mo><mn>2</mn></mrow></msup>
    </math>";
    test_braille("CMU", expr, "⠨⠚⠶⠅⠛⠀⠍⠡⠼⠃⠀⠎⠡⠤⠼⠃")?;
    return Ok(());

}

#[test]
fn units_appendix_1_3_1() -> Result<()> {
    // manually added "intent" -- should have another test
    let expr = "<math><mn>1</mn><mo>&#xA0;</mo><mi mathvariant='normal' intent=':unit'>m</mi><mo>=</mo><mn>100</mn>
        <mo>&#xA0;</mo><mi intent=':unit'>cm</mi><mo>=</mo><mn>0</mn><mo>,</mo><mn>1</mn><mo>&#xA0;</mo>
        <mi intent=':unit'>km</mi></math>";
    test_braille_prefs("CMU", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠼⠁⠀⠍⠶⠼⠁⠚⠚⠀⠉⠍⠶⠼⠚⠂⠁⠀⠅⠍")?;

    return Ok(());

}

#[test]
fn units_appendix_1_1_no_print_space() -> Result<()> {
    // appendix 1.1: a non-breaking blank between the amount and the unit, even with no space in the print
    let expr = "<math><mn>10</mn><mi intent=':unit'>km</mi></math>";
    test_braille("CMU", expr, "⠼⠁⠚⠀⠅⠍")?;
    let expr = "<math><mn>40</mn><mi intent=':unit'>cd</mi></math>";
    test_braille("CMU", expr, "⠼⠙⠚⠀⠉⠙")?;
    // appendix 1.3
    let expr = "<math><mn>1002</mn><mi intent=':unit'>hPa</mi></math>";
    test_braille("CMU", expr, "⠼⠁⠚⠚⠃⠀⠓⠨⠏⠁")?;
    let expr = "<math><mn>1</mn><mi mathvariant='normal' intent=':unit'>m</mi><mo>=</mo><mn>100</mn>
        <mi intent=':unit'>cm</mi><mo>=</mo><mn>0</mn><mo>,</mo><mn>1</mn><mi intent=':unit'>km</mi></math>";
    test_braille_prefs("CMU", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠼⠁⠀⠍⠶⠼⠁⠚⠚⠀⠉⠍⠶⠼⠚⠂⠁⠀⠅⠍")?;
    // 11.5: no blank for angle degrees; appendix 2.3: no blank for currency
    let expr = "<math><mn>90</mn><mi intent=':unit'>°</mi></math>";
    test_braille("CMU", expr, "⠼⠊⠚⠴")?;
    let expr = "<math><mn>500</mn><mo>€</mo></math>";
    test_braille("CMU", expr, "⠼⠑⠚⠚⠸⠑")?;
    // a compound unit (kg/s, km/h) also gets the blank after the amount
    let expr = "<math><mn>5</mn><mi intent=':unit'>kg</mi><mo>/</mo>
        <mi mathvariant='normal' intent=':unit'>s</mi></math>";
    test_braille("CMU", expr, "⠼⠑⠀⠅⠛⠲⠎")?;
    let expr = "<math><mn>3</mn><mi intent=':unit'>km</mi><mo>/</mo>
        <mi mathvariant='normal' intent=':unit'>h</mi></math>";
    test_braille("CMU", expr, "⠼⠉⠀⠅⠍⠲⠓")?;
    // scientific notation: the amount ends with the power of ten (the unit is inferred, no intent)
    let expr = "<math><mn>3</mn><mo>×</mo><msup><mn>10</mn><mn>6</mn></msup><mi mathvariant='normal'>g</mi></math>";
    test_braille("CMU", expr, "⠼⠉⠦⠼⠁⠚⠡⠼⠋⠀⠛")?;
    let expr = "<math><mn>2</mn><mo>×</mo><msup><mn>10</mn><mrow><mo>-</mo><mn>3</mn></mrow></msup>
        <mi mathvariant='normal'>m</mi></math>";
    test_braille("CMU", expr, "⠼⠃⠦⠼⠁⠚⠡⠤⠼⠉⠀⠍")?;
    return Ok(());
}

#[test]
#[ignore]  // remove 'ignore' once MathCAT adds code to deal with Units/inferring units
fn units_appendix_1_3_1_auto_intent() -> Result<()> {
    // manually added "intent" -- should have another test
    let expr = "<math><mn>1</mn><mo>&#xA0;</mo><mi mathvariant='normal' >m</mi><mo>=</mo><mn>100</mn><mo>&#xA0;</mo>
        <mi >cm</mi><mo>=</mo><mn>0</mn><mo>,</mo><mn>1</mn><mo>&#xA0;</mo><mi >km</mi></math>";
    test_braille_prefs("CMU", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠼⠁⠀⠍⠶⠼⠁⠚⠚⠀⠉⠍⠶⠼⠚⠂⠁⠀⠅⠍")?;

    return Ok(());

}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn units_dm_14_appendix() -> Result<()> {
    // Appendix 1. 10 dm = 1 m = 100 cm = 0,1 dam = 0,001 km. The equals sign is repeated after the line break.
    let expr = r#"<math>
        <mn>10</mn><mo>&#xA0;</mo><mi intent=':unit'>dm</mi><mo>=</mo>
        <mn>1</mn><mo>&#xA0;</mo><mi intent=':unit'>m</mi><mo>=</mo>
        <mn>100</mn><mo>&#xA0;</mo><mi intent=':unit'>cm</mi><mo linebreak='newline' linebreakstyle='duplicate'>=</mo>
        <mn>0,1</mn><mo>&#xA0;</mo><mi intent=':unit'>dam</mi><mo>=</mo>
        <mn>0,001</mn><mo>&#xA0;</mo><mi intent=':unit'>km</mi>
    </math>"#;
    let braille = book_braille(r#"
        ⠀⠀⠼⠁⠚⠀⠙⠍⠶⠼⠁⠀⠍⠶⠼⠁⠚⠚⠀⠉⠍⠶
        ⠀⠀⠶⠼⠚⠂⠁⠀⠙⠁⠍⠶⠼⠚⠂⠚⠚⠁⠀⠅⠍
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn units_dm_14_appendix_one_line() -> Result<()> {
    // Same example as units_dm_14_appendix, on one line. A sign the book repeats after a line break is kept once.
    let expr = r#"<math>
        <mn>10</mn><mo>&#xA0;</mo><mi intent=':unit'>dm</mi><mo>=</mo>
        <mn>1</mn><mo>&#xA0;</mo><mi intent=':unit'>m</mi><mo>=</mo>
        <mn>100</mn><mo>&#xA0;</mo><mi intent=':unit'>cm</mi><mo>=</mo>
        <mn>0,1</mn><mo>&#xA0;</mo><mi intent=':unit'>dam</mi><mo>=</mo>
        <mn>0,001</mn><mo>&#xA0;</mo><mi intent=':unit'>km</mi>
    </math>"#;
    test_braille("CMU", expr, "⠼⠁⠚⠀⠙⠍⠶⠼⠁⠀⠍⠶⠼⠁⠚⠚⠀⠉⠍⠶⠼⠚⠂⠁⠀⠙⠁⠍⠶⠼⠚⠂⠚⠚⠁⠀⠅⠍")?;
    return Ok(());
}

#[test]
fn units_hpa_14_appendix() -> Result<()> {
    // Appendix 1. 1002 hPa.
    let expr = "<math><mn>1002</mn><mo>&#xA0;</mo><mi intent=':unit'>hPa</mi></math>";
    test_braille("CMU", expr, "⠼⠁⠚⠚⠃⠀⠓⠨⠏⠁")?;
    return Ok(());
}

#[test]
fn ordinal_1_o() -> Result<()> {
    // 1º: ⠼ + lowered 1 + o
    let expr = "<math><mn>1</mn><mi>º</mi></math>";
    test_braille("CMU", expr, "⠼⠂⠕")?;
    return Ok(());
}

#[test]
fn ordinal_1_er() -> Result<()> {
    // 1er ("primer"): ⠼ + lowered 1 + r
    let expr = "<math><mn>1</mn><mtext>er</mtext></math>";
    test_braille("CMU", expr, "⠼⠂⠗")?;
    return Ok(());
}

#[test]
fn ordinal_2_o() -> Result<()> {
    // 2º: ⠼ + lowered 2 + o
    let expr = "<math><mn>2</mn><mi>º</mi></math>";
    test_braille("CMU", expr, "⠼⠆⠕")?;
    return Ok(());
}

#[test]
fn ordinal_3_er() -> Result<()> {
    // 3er ("tercer"): ⠼ + lowered 3 + r
    let expr = "<math><mn>3</mn><mtext>er</mtext></math>";
    test_braille("CMU", expr, "⠼⠒⠗")?;
    return Ok(());
}

#[test]
fn ordinal_10_a() -> Result<()> {
    // 10ª: ⠼ + lowered 10 + a
    let expr = "<math><mn>10</mn><mi>ª</mi></math>";
    test_braille("CMU", expr, "⠼⠂⠴⠁")?;
    return Ok(());
}

#[test]
fn roman_numerals_simple() -> Result<()> {
    // not in spec, but the spec example is very complicated. Here's a simpler test that tests for a single cap indicator
    let expr = "<math><mi>XVI</mi></math>";
    test_braille("CMU", expr, "⠨⠭⠧⠊")?;
    return Ok(());

}

#[test]
#[ignore]
fn roman_numerals_appendix_2_2_1() -> Result<()> {
    let expr = "<math>
        <menclose notation='top'><menclose notation='top'><mi>VI</mi></menclose></menclose>
        <menclose notation='top'><mi>XL</mi></menclose>
        <mi>DXXI</mi>
    </math>";
    test_braille("CMU", expr, "⠨⠧⠊⠒⠒⠭⠇⠒⠙⠭⠭⠊")?;
    return Ok(());

}

#[test]
fn money_appendix_2_3_1() -> Result<()> {
    let expr = "<math><mo>$</mo><mn>10</mn><mo>=</mo><mn>1000</mn><mo>&#xA2;</mo></math>";
    test_braille("CMU", expr, "⠸⠏⠼⠁⠚⠶⠼⠁⠚⠚⠚⠘⠉")?;
    return Ok(());

}

#[test]
fn money_appendix_2_3_2() -> Result<()> {
    let expr = "<math><mn>5</mn><mo>$</mo><mo>=</mo><mn>4,23</mn><mo>&#x20AC;</mo></math>";
    test_braille("CMU", expr, "⠼⠑⠸⠎⠶⠼⠙⠂⠃⠉⠸⠑")?;
    return Ok(());

}

#[test]
fn script_letters_outside_the_alphabet_block() -> Result<()> {
    // ℋ and ℊ don't have a ⠁ at the end.
    test_braille("CMU", "<math><mi>ℋ</mi></math>", "⠨⠓")?;
    test_braille("CMU", "<math><mi>ℊ</mi></math>", "⠛")?;
    // ℬ and ℐ are like the other script letters (they were hex codes).
    test_braille("CMU", "<math><mi>ℬ</mi></math>", "⠨⠃")?;
    test_braille("CMU", "<math><mi>ℐ</mi></math>", "⠨⠊")?;
    return Ok(());
}

#[test]
fn money_appendix_2_3_3() -> Result<()> {
    // Appendix 2.3: R$150 (Brazilian real).
    // "R$" is one token. It is a currency symbol, not a variable.
    let expr = "<math><mi intent=':currency'>R$</mi><mn>150</mn></math>";
    test_braille("CMU", expr, "⠨⠗⠼⠁⠑⠚")?;
    return Ok(());
}

#[test]
fn left_right_arrow_over_letter_appendix_3() -> Result<()> {
    // Appendix 3: left-right arrow over z
    let expr = "<math><mover><mi>z</mi><mo>↔</mo></mover></math>";
    test_braille("CMU", expr, "⠐⠒⠂⠵")?;
    return Ok(());
}

#[test]
fn italic_h_planck() -> Result<()> {
    // LaTeX writes an italic h as U+210E (ℎ), not in the 𝑎-𝑧 block
    let expr = "<math><mi>ℎ</mi><mo>=</mo><mi>𝑔</mi></math>";
    test_braille("CMU", expr, "⠓⠶⠛")?;
    return Ok(());
}

#[test]
fn ordinals_appendix_2_1() -> Result<()> {
    // the number in the lower position, then the letter
    test_braille("CMU", "<math><mn>1</mn><msup><mo>.</mo><mtext>o</mtext></msup></math>", "⠼⠂⠕")?;
    test_braille("CMU", "<math><mn>2</mn><mtext>.ª</mtext></math>", "⠼⠆⠁")?;
    test_braille("CMU", "<math><mn>10</mn><msup><mo>.</mo><mtext>a</mtext></msup></math>", "⠼⠂⠴⠁")?;
    test_braille("CMU", "<math><mn>1</mn><msup><mo>.</mo><mtext>er</mtext></msup></math>", "⠼⠂⠗")?;
    test_braille("CMU", "<math><mn>3</mn><mo>.</mo><mi>º</mi></math>", "⠼⠒⠕")?;
    return Ok(());
}

#[test]
fn tends_to_9_2() -> Result<()> {
    // "x tiende a c" uses 25-2 also outside a limit; a map between sets keeps 25-25-2 (9.1)
    test_braille("CMU", "<math><mi>x</mi><mo>→</mo><mi>c</mi></math>", "⠭⠒⠂⠉")?;
    test_braille("CMU", "<math><mi>x</mi><mo>→</mo><mi>∞</mi></math>", "⠭⠒⠂⠼⠳")?;
    test_braille("CMU", "<math><mi>f</mi><mo>:</mo><mi>A</mi><mo>→</mo><mi>B</mi></math>", "⠋⠐⠂⠨⠁⠒⠒⠂⠨⠃")?;
    return Ok(());
}

#[test]
fn power_set_7_4() -> Result<()> {
    // only when marked as the power set: 𝒫 is also used for other things (e.g., a perimeter)
    test_braille("CMU", "<math><mi intent='power-set'>𝒫</mi><mo>(</mo><mi>A</mi><mo>)</mo></math>", "⠼⠏⠣⠨⠁⠜")?;
    test_braille("CMU", "<math><mi>𝒫</mi></math>", "⠨⠏")?;
    return Ok(());
}

#[test]
fn typeface_variants_1_3() -> Result<()> {
    // Fraktur takes the first variant (6/56); bold Fraktur is Fraktur
    test_braille("CMU", "<math><mi>ℭ</mi></math>", "⠰⠉")?;
    test_braille("CMU", "<math><mi>𝕬</mi></math>", "⠰⠁")?;
    // Bold is not marked by default (CMU_Bold is ""): no example in the CMU book distinguishes bold from regular letters
    //   (e.g., the bold italic 𝒇 in 9.1 is a plain f). These were ⠬⠧ and ⠩⠁ (bold as the second variant).
    // this needs to be verified
    test_braille("CMU", "<math><mi>𝐯</mi></math>", "⠧")?;
    // this needs to be verified
    test_braille("CMU", "<math><mi>𝐀</mi></math>", "⠨⠁")?;
    return Ok(());
}

#[test]
fn bold_with_prefix() -> Result<()> {
    // With CMU_Bold set to the second variant, bold letters get ⠬ (lowercase) and ⠩ (uppercase, in place of the capital sign);
    //   bold Fraktur is still just Fraktur
    test_braille_prefs("CMU", vec![("CMU_Bold", "⠬⠩")], "<math><mi>𝐯</mi><mo>+</mo><mi>𝐀</mi></math>", "⠬⠧⠖⠩⠁")?;
    test_braille_prefs("CMU", vec![("CMU_Bold", "⠬⠩")], "<math><mi>𝕬</mi></math>", "⠰⠁")?;
    return Ok(());
}

#[test]
fn mod_prefix_and_infix() -> Result<()> {
    // "mod" is an abbreviation like "div", so it ends with dot 3 (function theory table: "div.", "arg.", "rot.").
    test_braille("CMU", "<math><mi>a</mi><mo>mod</mo><mi>n</mi></math>", "⠁⠍⠕⠙⠄⠝")?;
    test_braille("CMU", "<math><mo>(</mo><mi>mod</mi><mi>n</mi><mo>)</mo></math>", "⠣⠍⠕⠙⠄⠝⠜")?;
    // Spanish "mód" (babel's \bmod and \pmod) also ends with dot 3
    test_braille("CMU", "<math><mi>a</mi><mi>mód</mi><mi>n</mi></math>", "⠁⠍⠬⠙⠄⠝")?;
    test_braille("CMU", "<math><mo>(</mo><mi>mód</mi><mi>n</mi><mo>)</mo></math>", "⠣⠍⠬⠙⠄⠝⠜")?;
    return Ok(());
}

#[test]
fn negated_relations_6_2() -> Result<()> {
    // CMU 6.2: a negated relation is dots 45 followed by the relation
    test_braille("CMU", "<math><mi>a</mi><mo>≢</mo><mi>b</mi></math>", "⠁⠘⠶⠶⠃")?;   // ≡ is ⠶⠶ (6.1)
    test_braille("CMU", "<math><mi>a</mi><mo>≉</mo><mi>b</mi></math>", "⠁⠘⠐⠶⠄⠃")?;  // ≈ is ⠐⠶⠄ (6.1)
    test_braille("CMU", "<math><mi>a</mi><mo>≇</mo><mi>b</mi></math>", "⠁⠘⠐⠢⠶⠃")?;  // ≅ is ⠐⠢⠶ (11.3)
    return Ok(());
}

#[test]
fn dot_operator_5_1() -> Result<()> {
    // CMU 5.1: 6·2 is #f_ #b and x·y is x_ y; LaTeX's \cdot is U+22C5
    test_braille("CMU", "<math><mn>6</mn><mo>&#x22C5;</mo><mn>2</mn></math>", "⠼⠋⠠⠀⠼⠃")?;
    test_braille("CMU", "<math><mi>x</mi><mo>&#x22C5;</mo><mi>y</mi></math>", "⠭⠠⠀⠽")?;
    return Ok(());
}

#[test]
fn aleph_7_4() -> Result<()> {
    // CMU 7.4: aleph is 6-1256
    test_braille("CMU", "<math><msub><mi>ℵ</mi><mn>0</mn></msub></math>", "⠠⠳⠌⠼⠚")?;
    return Ok(());
}

#[test]
fn universal_set_7_1() -> Result<()> {
    // CMU 7.1: the universal set 𝕌 is 456-136, like the number sets in 2.6
    test_braille("CMU", "<math><mi>A</mi><mo>⊂</mo><mi>𝕌</mi></math>", "⠨⠁⠣⠄⠸⠥")?;
    return Ok(());
}

#[test]
fn digamma_1_2() -> Result<()> {
    // CMU 1.2: digamma is 456-1236
    test_braille("CMU", "<math><mi>Ϝ</mi></math>", "⠸⠧")?;
    return Ok(());
}

#[test]
fn equilibrium_arrows_chemistry_6_3() -> Result<()> {
    // "Signografía braille para química lineal" (B 6-1): 6.3 is the equilibrium arrow, and 6.4 has the arrows with one longer half.
    // Norma 6.ª: there is a blank before and after the arrow.
    test_braille("CMU", "<math><mi>A</mi><mo>⇌</mo><mi>B</mi></math>", "⠨⠁⠀⠺⠒⠗⠀⠨⠃")?;
    test_braille("CMU", "<math><mi>A</mi><mo>&#x1F8D1;</mo><mi>B</mi></math>", "⠨⠁⠀⠺⠒⠗⠀⠨⠃")?;
    // longer to the right
    test_braille("CMU", "<math><mi>A</mi><mo>&#x1F8D2;</mo><mi>B</mi></math>", "⠨⠁⠀⠲⠒⠗⠀⠨⠃")?;
    // longer to the left
    test_braille("CMU", "<math><mi>A</mi><mo>&#x1F8D3;</mo><mi>B</mi></math>", "⠨⠁⠀⠺⠒⠖⠀⠨⠃")?;
    return Ok(());
}

#[test]
fn mhchem_equilibrium_arrow_chemistry_6_4() -> Result<()> {
    // mhchem builds "<=>>" from two harpoons, one above the other: it is the arrow that is longer to the right
    let expr = "<math><mi>A</mi><mover><mrow><mo>↽</mo></mrow><mrow><mo>−</mo><mo>⇀</mo></mrow></mover><mi>B</mi></math>";
    test_braille("CMU", expr, "⠨⠁⠀⠲⠒⠗⠀⠨⠃")?;
    return Ok(());
}

// ---------------------------------------------------------------------------------------------------------------------
// Chemistry: "Documento técnico B 6-1: Signografía braille para química lineal" (Comisión Braille Española, version 1, 2014)
// The MathML has an intent because a short formula such as C₆ or 2p² is otherwise the same as an algebraic expression.
// ---------------------------------------------------------------------------------------------------------------------

#[test]
fn chem_element_2_1_1() -> Result<()> {
    // 2.1: O
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠨⠕")?;
    return Ok(());
}

#[test]
fn chem_element_2_1_2() -> Result<()> {
    // 2.1: Na
    let expr = "<math intent=':chemical-formula'><mi>Na</mi></math>";
    test_braille("CMU", expr, "⠨⠝⠁")?;
    return Ok(());
}

#[test]
fn chem_numeric_subscript_2_2_1() -> Result<()> {
    // 2.2 a: Cl₂. A numeric subscript is a lowered number with no indicators.
    let expr = "<math intent=':chemical-formula'><msub><mi>Cl</mi><mn>2</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠇⠆")?;
    return Ok(());
}

#[test]
fn chem_numeric_subscript_2_2_2() -> Result<()> {
    // 2.2 a: O₃. A numeric subscript is a lowered number with no indicators.
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>O</mi><mn>3</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠕⠒")?;
    return Ok(());
}

#[test]
fn chem_numeric_subscript_2_2_3() -> Result<()> {
    // 2.2 a: C₆. A numeric subscript is a lowered number with no indicators.
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>C</mi><mn>6</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠖")?;
    return Ok(());
}

#[test]
fn chem_numeric_subscript_2_2_4() -> Result<()> {
    // 2.2 a: C₂₄. A numeric subscript is a lowered number with no indicators.
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>C</mi><mn>24</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠆⠲")?;
    return Ok(());
}

#[test]
fn chem_letter_subscript_2_2_1() -> Result<()> {
    // 2.2 b: C sub n. Other subscripts use the subscript sign.
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>C</mi><mi>n</mi></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠌⠝")?;
    return Ok(());
}

#[test]
fn chem_letter_subscript_2_2_2() -> Result<()> {
    // 2.2 b: S sub n-1. Other subscripts use the subscript sign.
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>S</mi><mrow><mi>n</mi><mo>-</mo>
        <mn>1</mn></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠎⠌⠢⠝⠤⠼⠁⠔")?;
    return Ok(());
}

#[test]
fn chem_letter_subscript_2_2_3() -> Result<()> {
    // 2.2 b: C sub 2n. Other subscripts use the subscript sign.
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>C</mi><mrow><mn>2</mn>
        <mi>n</mi></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠌⠢⠼⠃⠝⠔")?;
    return Ok(());
}

#[test]
fn chem_letter_subscript_2_2_4() -> Result<()> {
    // 2.2 b: C sub 14-1. Other subscripts use the subscript sign.
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>C</mi><mrow><mn>14</mn><mo>-</mo>
        <mn>1</mn></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠌⠢⠼⠁⠙⠤⠼⠁⠔")?;
    return Ok(());
}

#[test]
fn chem_compound_2_3() -> Result<()> {
    // 2.3: C₄H₁₀ (butane). The Spanish sentence around the formula is not part of the test.
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>C</mi><mn>4</mn></msub>
        <msub><mi mathvariant='normal'>H</mi><mn>10</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠲⠨⠓⠂⠴")?;
    return Ok(());
}

#[test]
fn chem_group_2_4_1() -> Result<()> {
    // 2.4: (NH₄)₂SO₄
    let expr = "<math intent=':chemical-formula'><msub><mrow><mo>(</mo><mi mathvariant='normal'>N</mi>
        <msub><mi mathvariant='normal'>H</mi><mn>4</mn></msub><mo>)</mo></mrow><mn>2</mn></msub>
        <mi mathvariant='normal'>S</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub></math>";
    test_braille("CMU", expr, "⠣⠨⠝⠨⠓⠲⠜⠆⠨⠎⠨⠕⠲")?;
    return Ok(());
}

#[test]
fn chem_group_2_4_2() -> Result<()> {
    // 2.4: (NH₄) sub n-1, SO₄
    let expr = "<math intent=':chemical-formula'><msub><mrow><mo>(</mo><mi mathvariant='normal'>N</mi>
        <msub><mi mathvariant='normal'>H</mi><mn>4</mn></msub><mo>)</mo></mrow><mrow><mi>n</mi><mo>-</mo>
        <mn>1</mn></mrow></msub><mi mathvariant='normal'>S</mi><msub><mi mathvariant='normal'>O</mi>
        <mn>4</mn></msub></math>";
    test_braille("CMU", expr, "⠣⠨⠝⠨⠓⠲⠜⠌⠢⠝⠤⠼⠁⠔⠨⠎⠨⠕⠲")?;
    return Ok(());
}

#[test]
fn chem_group_with_alternatives() -> Result<()> {
    // Not from the book: (Mg,Fe)₂SiO₄ (olivine). "Mg" and "Fe" are symbols, so they don't end with dot 3, and the subscript is a
    // lowered number (2.4). It is the same if it is part of a reaction.
    let olivine = "<msub><mrow><mo>(</mo><mi>Mg</mi><mo>,</mo><mi>Fe</mi><mo>)</mo></mrow><mn>2</mn></msub>
        <mi>Si</mi><msub><mi>O</mi><mn>4</mn></msub>";
    test_braille("CMU", &format!("<math intent=':chemical-formula'>{olivine}</math>"), "⠣⠨⠍⠛⠀⠂⠨⠋⠑⠜⠆⠨⠎⠊⠨⠕⠲")?;
    test_braille("CMU", &format!("<math intent=':chemical-equation'>{olivine}<mo>→</mo><mi>Mg</mi></math>"), "⠣⠨⠍⠛⠀⠂⠨⠋⠑⠜⠆⠨⠎⠊⠨⠕⠲⠀⠒⠗⠀⠨⠍⠛")?;
    return Ok(());
}

#[test]
fn chem_coefficient_2_5_1() -> Result<()> {
    // 2.5: 2H₂O
    let expr = "<math intent=':chemical-formula'><mn>2</mn><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠼⠃⠨⠓⠆⠨⠕")?;
    return Ok(());
}

#[test]
fn chem_coefficient_2_5_2() -> Result<()> {
    // 2.5: 3/2 H₂O. The denominator is a lowered number, with no blank after it.
    let expr = "<math intent=':chemical-formula'><mfrac><mn>3</mn><mn>2</mn></mfrac>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠼⠉⠆⠨⠓⠆⠨⠕")?;
    return Ok(());
}

#[test]
fn chem_coefficient_2_5_3() -> Result<()> {
    // 2.5: nH₂O
    let expr = "<math intent=':chemical-formula'><mi>n</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠝⠨⠓⠆⠨⠕")?;
    return Ok(());
}

#[test]
fn chem_coefficient_2_5_4() -> Result<()> {
    // 2.5: βH₂O
    let expr = "<math intent=':chemical-formula'><mi>β</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠈⠃⠨⠓⠆⠨⠕")?;
    return Ok(());
}

#[test]
fn chem_isotope_3_1() -> Result<()> {
    // 3.1: ³⁵Cl with atomic number 17. The braille is the same if the numbers are printed after the symbol.
    let expr = "<math intent=':chemical-formula'><mmultiscripts><mi>Cl</mi><mprescripts/><mn>17</mn>
        <mn>35</mn></mmultiscripts></math>";
    test_braille("CMU", expr, "⠨⠉⠇⠂⠶⠉⠑")?;
    let expr = "<math intent=':chemical-formula'><msubsup><mi>Cl</mi><mn>17</mn><mn>35</mn></msubsup></math>";
    test_braille("CMU", expr, "⠨⠉⠇⠂⠶⠉⠑")?;
    return Ok(());
}

#[test]
fn chem_isotope_or_charge() -> Result<()> {
    // Not from the book: with only one of the two numbers, the short form in 3.1 can't be used because the mass number would be read as letters.
    let expr = "<math intent=':chemical-formula'><mmultiscripts><mi mathvariant='normal'>C</mi><mprescripts/><none/><mn>14</mn></mmultiscripts></math>";
    test_braille("CMU", expr, "⠨⠉⠈⠡⠼⠁⠙")?;
    // For hydrogen, both numbers can be 1.
    let expr = "<math intent=':chemical-formula'><msubsup><mi mathvariant='normal'>H</mi><mn>1</mn><mn>1</mn></msubsup></math>";
    test_braille("CMU", expr, "⠨⠓⠂⠁")?;
    // A charge isn't a mass number.
    let expr = "<math intent=':chemical-formula'><msubsup><mi>Hg</mi><mn>2</mn><mrow><mn>2</mn><mo>+</mo></mrow></msubsup></math>";
    test_braille("CMU", expr, "⠨⠓⠛⠆⠡⠼⠃⠖")?;
    return Ok(());
}

#[test]
fn chem_four_indices_3_2() -> Result<()> {
    // 3.2: S with atomic number 16, mass number 32, 2 atoms and charge -2
    let expr = "<math intent=':chemical-formula'><mmultiscripts><mi mathvariant='normal'>S</mi><mn>2</mn>
        <mrow><mo>-</mo><mn>2</mn></mrow><mprescripts/><mn>16</mn><mn>32</mn></mmultiscripts></math>";
    test_braille("CMU", expr, "⠨⠎⠂⠖⠉⠃⠆⠡⠤⠼⠃")?;
    return Ok(());
}

#[test]
fn chem_charge_and_atoms_3_3() -> Result<()> {
    // 3.3: S with 2 atoms and charge -2
    let expr = "<math intent=':chemical-formula'><msubsup><mi mathvariant='normal'>S</mi><mn>2</mn><mrow><mo>-</mo>
        <mn>2</mn></mrow></msubsup></math>";
    test_braille("CMU", expr, "⠨⠎⠆⠡⠤⠼⠃")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn chem_decay_3_4() -> Result<()> {
    // 3.4: alpha decay of X. Indices with letters use the signs for left subscripts and superscripts. The sign at a line break is repeated on the next line.
    let expr = "<math intent=':chemical-equation'><mmultiscripts><mi mathvariant='normal'>X</mi><mprescripts/>
        <mi mathvariant='normal'>Z</mi><mi mathvariant='normal'>A</mi></mmultiscripts>
        <mo linebreak='newline' linebreakstyle='duplicate'>→</mo><mmultiscripts><mi mathvariant='normal'>X</mi>
        <mprescripts/><mrow><mi mathvariant='normal'>Z</mi><mo>-</mo><mn>2</mn></mrow>
        <mrow><mi mathvariant='normal'>A</mi><mo>-</mo><mn>4</mn></mrow></mmultiscripts>
        <mo linebreak='newline' linebreakstyle='duplicate'>+</mo><mmultiscripts><mi>He</mi><mprescripts/><mn>2</mn>
        <mn>4</mn></mmultiscripts></math>";
    let braille = book_braille(r#"
        ⠨⠭⠠⠌⠨⠵⠈⠡⠨⠁⠀⠒⠗
        ⠀⠀⠒⠗⠀⠨⠭⠠⠌⠢⠨⠵⠤⠼⠃⠔⠈⠡⠢⠨⠁⠤⠼⠙⠔⠀⠖
        ⠀⠀⠖⠀⠨⠓⠑⠆⠙
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn chem_decay_3_4_one_line() -> Result<()> {
    // Same example as chem_decay_3_4, on one line.
    let expr = "<math intent=':chemical-equation'><mmultiscripts><mi mathvariant='normal'>X</mi><mprescripts/>
        <mi mathvariant='normal'>Z</mi><mi mathvariant='normal'>A</mi></mmultiscripts><mo>→</mo>
        <mmultiscripts><mi mathvariant='normal'>X</mi><mprescripts/><mrow><mi mathvariant='normal'>Z</mi><mo>-</mo>
        <mn>2</mn></mrow><mrow><mi mathvariant='normal'>A</mi><mo>-</mo><mn>4</mn></mrow></mmultiscripts><mo>+</mo>
        <mmultiscripts><mi>He</mi><mprescripts/><mn>2</mn><mn>4</mn></mmultiscripts></math>";
    test_braille("CMU", expr, "⠨⠭⠠⠌⠨⠵⠈⠡⠨⠁⠀⠒⠗⠀⠨⠭⠠⠌⠢⠨⠵⠤⠼⠃⠔⠈⠡⠢⠨⠁⠤⠼⠙⠔⠀⠖⠀⠨⠓⠑⠆⠙")?;
    return Ok(());
}

#[test]
fn chem_ion_4_1_1_1() -> Result<()> {
    // 4.1.1: K⁺
    let expr = "<math intent=':chemical-formula'><msup><mi mathvariant='normal'>K</mi><mo>+</mo></msup></math>";
    test_braille("CMU", expr, "⠨⠅⠡⠖")?;
    return Ok(());
}

#[test]
fn chem_ion_4_1_1_2() -> Result<()> {
    // 4.1.1: NH₄⁺
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>N</mi><msubsup><mi mathvariant='normal'>H</mi>
        <mn>4</mn><mo>+</mo></msubsup></math>";
    test_braille("CMU", expr, "⠨⠝⠨⠓⠲⠡⠖")?;
    return Ok(());
}

#[test]
fn chem_ion_4_1_1_3() -> Result<()> {
    // 4.1.1: Fe⁺⁺
    let expr = "<math intent=':chemical-formula'><msup><mi>Fe</mi><mrow><mo>+</mo><mo>+</mo></mrow></msup></math>";
    test_braille("CMU", expr, "⠨⠋⠑⠡⠖⠖")?;
    return Ok(());
}

#[test]
fn chem_ion_4_1_1_4() -> Result<()> {
    // 4.1.1: SO₄⁻⁻
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>S</mi><msubsup><mi mathvariant='normal'>O</mi>
        <mn>4</mn><mrow><mo>-</mo><mo>-</mo></mrow></msubsup></math>";
    test_braille("CMU", expr, "⠨⠎⠨⠕⠲⠡⠤⠤")?;
    return Ok(());
}

#[test]
fn chem_ion_4_1_1_5() -> Result<()> {
    // 4.1.1: HPO₄⁻⁻
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>H</mi><mi mathvariant='normal'>P</mi>
        <msubsup><mi mathvariant='normal'>O</mi><mn>4</mn><mrow><mo>-</mo><mo>-</mo></mrow></msubsup></math>";
    test_braille("CMU", expr, "⠨⠓⠨⠏⠨⠕⠲⠡⠤⠤")?;
    return Ok(());
}

#[test]
fn chem_ion_4_1_1_6() -> Result<()> {
    // 4.1.1: F with a minus sign over it. A charge over the symbol is brailled like a superscript.
    let expr = "<math intent=':chemical-formula'><mover><mi mathvariant='normal'>F</mi><mo>-</mo></mover></math>";
    test_braille("CMU", expr, "⠨⠋⠡⠤")?;
    return Ok(());
}

#[test]
fn chem_ion_4_1_1_7() -> Result<()> {
    // 4.1.1: O with two minus signs over it
    let expr = "<math intent=':chemical-formula'><mover><mi mathvariant='normal'>O</mi><mrow><mo>-</mo>
        <mo>-</mo></mrow></mover></math>";
    test_braille("CMU", expr, "⠨⠕⠡⠤⠤")?;
    return Ok(());
}

#[test]
fn chem_ion_4_1_2() -> Result<()> {
    // 4.1.2: NH₄ with a plus sign over the whole formula
    let expr = "<math intent=':chemical-formula'><mover><mrow><mi mathvariant='normal'>N</mi>
        <msub><mi mathvariant='normal'>H</mi><mn>4</mn></msub></mrow><mo>+</mo></mover></math>";
    test_braille("CMU", expr, "⠨⠝⠨⠓⠲⠡⠖")?;
    return Ok(());
}

#[test]
fn chem_ion_over_other_mathml() -> Result<()> {
    // Not in the guide: other MathML for a charge over the symbol. A single "−" (U+2212) is changed to an overbar...
    let expr = "<math intent=':chemical-formula'><mover><mi mathvariant='normal'>F</mi><mo>−</mo></mover></math>";
    test_braille("CMU", expr, "⠨⠋⠡⠤")?;
    // ...or the letters of the symbol are separate, and the charge is over both of them (Cu⁺⁺)
    let expr = "<math><mover><mrow><mi>C</mi><mi>u</mi></mrow><mrow><mo>+</mo><mo>+</mo></mrow></mover></math>";
    test_braille("CMU", expr, "⠨⠉⠥⠡⠖⠖")?;
    // If the signs are only over the second letter, the letters aren't merged
    let expr = "<math><mi>C</mi><mover><mi>u</mi><mrow><mo>+</mo><mo>+</mo></mrow></mover></math>";
    test_braille("CMU", expr, "⠨⠉⠥⠡⠡⠖⠖⠄")?;
    return Ok(());
}

#[test]
fn chem_ion_4_1_3_1() -> Result<()> {
    // 4.1.3: Al³⁺
    let expr = "<math intent=':chemical-formula'><msup><mi>Al</mi><mrow><mn>3</mn><mo>+</mo></mrow></msup></math>";
    test_braille("CMU", expr, "⠨⠁⠇⠡⠼⠉⠖")?;
    return Ok(());
}

#[test]
fn chem_ion_4_1_3_2() -> Result<()> {
    // 4.1.3: Al⁺³
    let expr = "<math intent=':chemical-formula'><msup><mi>Al</mi><mrow><mo>+</mo><mn>3</mn></mrow></msup></math>";
    test_braille("CMU", expr, "⠨⠁⠇⠡⠖⠼⠉")?;
    return Ok(());
}

#[test]
fn chem_ion_4_1_3_3() -> Result<()> {
    // 4.1.3: CO₃²⁻
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>C</mi><msubsup><mi mathvariant='normal'>O</mi>
        <mn>3</mn><mrow><mn>2</mn><mo>-</mo></mrow></msubsup></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠕⠒⠡⠼⠃⠤")?;
    return Ok(());
}

#[test]
fn chem_ion_4_1_3_4() -> Result<()> {
    // 4.1.3: Fe(CN)₆⁴⁻
    let expr = "<math intent=':chemical-formula'><mi>Fe</mi><msubsup><mrow><mo>(</mo><mi mathvariant='normal'>C</mi>
        <mi mathvariant='normal'>N</mi><mo>)</mo></mrow><mn>6</mn><mrow><mn>4</mn><mo>-</mo></mrow></msubsup></math>";
    test_braille("CMU", expr, "⠨⠋⠑⠣⠨⠉⠨⠝⠜⠖⠡⠼⠙⠤")?;
    return Ok(());
}

#[test]
fn chem_ion_4_1_3_5() -> Result<()> {
    // 4.1.3: [Cu(NH₃)₄]²⁺
    let expr = "<math intent=':chemical-formula'><msup><mrow><mo>[</mo><mi>Cu</mi><msub><mrow><mo>(</mo>
        <mi mathvariant='normal'>N</mi><msub><mi mathvariant='normal'>H</mi><mn>3</mn></msub><mo>)</mo></mrow>
        <mn>4</mn></msub><mo>]</mo></mrow><mrow><mn>2</mn><mo>+</mo></mrow></msup></math>";
    test_braille("CMU", expr, "⠷⠨⠉⠥⠣⠨⠝⠨⠓⠒⠜⠲⠾⠡⠼⠃⠖")?;
    return Ok(());
}

#[test]
fn chem_oxidation_number_4_2_1() -> Result<()> {
    // 4.2: Fe with oxidation number II. The Roman number has no capital sign.
    let expr = "<math intent=':chemical-formula'><msup><mi>Fe</mi><mi>II</mi></msup></math>";
    test_braille("CMU", expr, "⠨⠋⠑⠡⠊⠊")?;
    return Ok(());
}

#[test]
fn chem_oxidation_number_4_2_2() -> Result<()> {
    // 4.2: Mn with oxidation number vii
    let expr = "<math intent=':chemical-formula'><msup><mi>Mn</mi><mi>vii</mi></msup></math>";
    test_braille("CMU", expr, "⠨⠍⠝⠡⠧⠊⠊")?;
    return Ok(());
}

#[test]
fn chem_oxidation_number_variants() -> Result<()> {
    // Not from the book: the rule in 4.2 is the same for the other Roman numbers, and if there is also a number of atoms.
    for (number, braille) in [("I", "⠊"), ("IV", "⠊⠧"), ("VI", "⠧⠊"), ("X", "⠭"), ("iii", "⠊⠊⠊")] {
        let expr = format!("<math intent=':chemical-formula'><msup><mi>Fe</mi><mi>{number}</mi></msup></math>");
        test_braille("CMU", &expr, &format!("⠨⠋⠑⠡{braille}"))?;
    }
    let expr = "<math intent=':chemical-formula'><msubsup><mi>Fe</mi><mn>3</mn><mi>II</mi></msubsup></math>";
    test_braille("CMU", expr, "⠨⠋⠑⠒⠡⠊⠊")?;
    return Ok(());
}

#[test]
fn chem_partial_charge() -> Result<()> {
    // Not from the book: the partial charge δ+ is written like the charges in 4.1, with no blank before the plus sign.
    let expr = "<math intent=':chemical-equation'><msup><mi>H</mi><mrow><mi>δ</mi><mo>+</mo></mrow></msup><mo>-</mo>
        <msup><mi>Cl</mi><mrow><mi>δ</mi><mo>-</mo></mrow></msup></math>";
    test_braille("CMU", expr, "⠨⠓⠡⠈⠙⠖⠐⠂⠨⠉⠇⠡⠈⠙⠤")?;
    return Ok(());
}

#[test]
fn chem_state_5_1_1_1() -> Result<()> {
    // 5.1.1: H₂SO₄(ac). The parentheses are left out and dot 6 comes before the state.
    // The state is printed as a subscript, but it is often on the baseline (e.g., mhchem's "\ce"). The braille is the same.
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>S</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>(</mo><mi>ac</mi>
        <mo>)</mo></math>";
    test_braille("CMU", expr, "⠨⠓⠆⠨⠎⠨⠕⠲⠠⠁⠉")?;
    // the state is a subscript of the whole
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>S</mi><msub><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mrow><mo>(</mo>
        <mi>ac</mi><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠓⠆⠨⠎⠨⠕⠲⠠⠁⠉")?;
    // the state is in the same subscript as the number
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>S</mi><msub><mi mathvariant='normal'>O</mi><mrow><mn>4</mn><mo>(</mo><mi>ac</mi>
        <mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠓⠆⠨⠎⠨⠕⠲⠠⠁⠉")?;
    return Ok(());
}

#[test]
fn chem_state_5_1_1_2() -> Result<()> {
    // 5.1.1: CaCO₃(s). The parentheses are left out and dot 6 comes before the state.
    // The state is printed as a subscript, but it is often on the baseline (e.g., mhchem's "\ce"). The braille is the same.
    let expr = "<math intent=':chemical-formula'><mi>Ca</mi><mi mathvariant='normal'>C</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>3</mn></msub><mo>(</mo><mi>s</mi><mo>)</mo></math>";
    test_braille("CMU", expr, "⠨⠉⠁⠨⠉⠨⠕⠒⠠⠎")?;
    // the state is a subscript of the whole
    let expr = "<math intent=':chemical-formula'><mi>Ca</mi><mi mathvariant='normal'>C</mi><msub><msub>
        <mi mathvariant='normal'>O</mi><mn>3</mn></msub><mrow><mo>(</mo><mi>s</mi><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠁⠨⠉⠨⠕⠒⠠⠎")?;
    // the state is in the same subscript as the number
    let expr = "<math intent=':chemical-formula'><mi>Ca</mi><mi mathvariant='normal'>C</mi><msub>
        <mi mathvariant='normal'>O</mi><mrow><mn>3</mn><mo>(</mo><mi>s</mi><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠁⠨⠉⠨⠕⠒⠠⠎")?;
    return Ok(());
}

#[test]
fn chem_state_5_1_1_3() -> Result<()> {
    // 5.1.1: Al(OH)₃(aq). The parentheses are left out and dot 6 comes before the state.
    // The state is printed as a subscript, but it is often on the baseline (e.g., mhchem's "\ce"). The braille is the same.
    let expr = "<math intent=':chemical-formula'><mi>Al</mi><msub><mrow><mo>(</mo><mi mathvariant='normal'>O</mi>
        <mi mathvariant='normal'>H</mi><mo>)</mo></mrow><mn>3</mn></msub><mo>(</mo><mi>aq</mi><mo>)</mo></math>";
    test_braille("CMU", expr, "⠨⠁⠇⠣⠨⠕⠨⠓⠜⠒⠠⠁⠟")?;
    // the state is a subscript of the whole
    let expr = "<math intent=':chemical-formula'><mi>Al</mi><msub><msub><mrow><mo>(</mo>
        <mi mathvariant='normal'>O</mi><mi mathvariant='normal'>H</mi><mo>)</mo></mrow><mn>3</mn></msub><mrow>
        <mo>(</mo><mi>aq</mi><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠁⠇⠣⠨⠕⠨⠓⠜⠒⠠⠁⠟")?;
    // the state is in the same subscript as the number
    let expr = "<math intent=':chemical-formula'><mi>Al</mi><msub><mrow><mo>(</mo><mi mathvariant='normal'>O</mi>
        <mi mathvariant='normal'>H</mi><mo>)</mo></mrow><mrow><mn>3</mn><mo>(</mo><mi>aq</mi><mo>)</mo></mrow></msub>
        </math>";
    test_braille("CMU", expr, "⠨⠁⠇⠣⠨⠕⠨⠓⠜⠒⠠⠁⠟")?;
    return Ok(());
}

#[test]
fn chem_state_5_1_1_4() -> Result<()> {
    // 5.1.1: O₂(g). The parentheses are left out and dot 6 comes before the state.
    // The state is printed as a subscript, but it is often on the baseline (e.g., mhchem's "\ce"). The braille is the same.
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>O</mi><mn>2</mn></msub><mo>(</mo>
        <mi>g</mi><mo>)</mo></math>";
    test_braille("CMU", expr, "⠨⠕⠆⠠⠛")?;
    // the state is a subscript of the whole
    let expr = "<math intent=':chemical-formula'><msub><msub><mi mathvariant='normal'>O</mi><mn>2</mn></msub><mrow>
        <mo>(</mo><mi>g</mi><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠕⠆⠠⠛")?;
    // the state is in the same subscript as the number
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>O</mi><mrow><mn>2</mn><mo>(</mo>
        <mi>g</mi><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠕⠆⠠⠛")?;
    return Ok(());
}

#[test]
fn chem_state_5_1_1_5() -> Result<()> {
    // 5.1.1: H₂O(l). The parentheses are left out and dot 6 comes before the state.
    // The state is printed as a subscript, but it is often on the baseline (e.g., mhchem's "\ce"). The braille is the same.
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>O</mi><mo>(</mo><mi>l</mi><mo>)</mo></math>";
    test_braille("CMU", expr, "⠨⠓⠆⠨⠕⠠⠇")?;
    // the state is a subscript
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><msub>
        <mi mathvariant='normal'>O</mi><mrow><mo>(</mo><mi>l</mi><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠓⠆⠨⠕⠠⠇")?;
    return Ok(());
}

#[test]
fn chem_state_5_1_1_6() -> Result<()> {
    // 5.1.1: Fe(s). The parentheses are left out and dot 6 comes before the state.
    // The state is printed as a subscript, but it is often on the baseline (e.g., mhchem's "\ce"). The braille is the same.
    let expr = "<math intent=':chemical-formula'><mi>Fe</mi><mo>(</mo><mi>s</mi><mo>)</mo></math>";
    test_braille("CMU", expr, "⠨⠋⠑⠠⠎")?;
    // the state is a subscript
    let expr = "<math intent=':chemical-formula'><msub><mi>Fe</mi><mrow><mo>(</mo><mi>s</mi><mo>)</mo></mrow></msub>
        </math>";
    test_braille("CMU", expr, "⠨⠋⠑⠠⠎")?;
    return Ok(());
}

#[test]
fn chem_state_with_space_5_1_2() -> Result<()> {
    // 5.1.2, rule 4: O₂ (g). A space before the state is left out.
    // The state is printed as a subscript, but it is often on the baseline (e.g., mhchem's "\ce"). The braille is the same.
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>O</mi><mn>2</mn></msub><mo>&#xA0;</mo>
        <mo>(</mo><mi>g</mi><mo>)</mo></math>";
    test_braille("CMU", expr, "⠨⠕⠆⠠⠛")?;
    // the state is a subscript of the whole
    let expr = "<math intent=':chemical-formula'><msub><msub><mi mathvariant='normal'>O</mi><mn>2</mn></msub><mrow>
        <mo>&#xA0;</mo><mo>(</mo><mi>g</mi><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠕⠆⠠⠛")?;
    // the state is in the same subscript as the number
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>O</mi><mrow><mn>2</mn><mo>&#xA0;</mo>
        <mo>(</mo><mi>g</mi><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠕⠆⠠⠛")?;
    return Ok(());
}

#[test]
fn chem_state_without_intent() -> Result<()> {
    // Not in the guide: CaCO₃(s) is recognized as chemistry without an intent, and the state is found in both places.
    let expr = "<math><mi>Ca</mi><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>O</mi><mn>3</mn></msub>
        <mo>(</mo><mi>s</mi><mo>)</mo></math>";
    test_braille("CMU", expr, "⠨⠉⠁⠨⠉⠨⠕⠒⠠⠎")?;
    let expr = "<math><mi>Ca</mi><mi mathvariant='normal'>C</mi><msub><msub><mi mathvariant='normal'>O</mi><mn>3</mn>
        </msub><mrow><mo>(</mo><mi>s</mi><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠁⠨⠉⠨⠕⠒⠠⠎")?;
    let expr = "<math><mi>Ca</mi><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>O</mi><mrow><mn>3</mn>
        <mo>(</mo><mi>s</mi><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠁⠨⠉⠨⠕⠒⠠⠎")?;
    return Ok(());
}

#[test]
fn chem_state_in_subscript_other_mathml() -> Result<()> {
    // Not in the guide: other MathML for a state in a subscript. The letters of "aq" are separate (TeX's "Fe_{(aq)}")...
    let expr = "<math><msub><mi>Fe</mi><mrow><mo>(</mo><mi>a</mi><mi>q</mi><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠋⠑⠠⠁⠟")?;
    let expr = "<math><mi>Al</mi><msub><mrow><mo>(</mo><mi mathvariant='normal'>O</mi><mi mathvariant='normal'>H</mi>
        <mo>)</mo></mrow><mrow><mn>3</mn><mo>(</mo><mi>a</mi><mi>q</mi><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠁⠇⠣⠨⠕⠨⠓⠜⠒⠠⠁⠟")?;
    // ...the state is text (TeX's "Fe_{\text{(aq)}}")...
    let expr = "<math><msub><mi>Fe</mi><mtext>(aq)</mtext></msub></math>";
    test_braille("CMU", expr, "⠨⠋⠑⠠⠁⠟")?;
    // ...or the state has its own empty base (TeX's "CaCO_3{}_{(s)}")
    let expr = "<math><mi>Ca</mi><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>O</mi><mn>3</mn></msub>
        <msub><mrow></mrow><mrow><mo>(</mo><mi>s</mi><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠁⠨⠉⠨⠕⠒⠠⠎")?;
    return Ok(());
}

#[test]
fn chem_state_and_charge() -> Result<()> {
    // Not in the guide: SO₄²⁻(aq). The charge comes before the state, even if the state is under the charge.
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>S</mi><msubsup>
        <mi mathvariant='normal'>O</mi><mn>4</mn><mrow><mn>2</mn><mo>-</mo></mrow></msubsup><mo>(</mo><mi>aq</mi>
        <mo>)</mo></math>";
    test_braille("CMU", expr, "⠨⠎⠨⠕⠲⠡⠼⠃⠤⠠⠁⠟")?;
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>S</mi><msubsup>
        <mi mathvariant='normal'>O</mi><mrow><mn>4</mn><mo>(</mo><mi>aq</mi><mo>)</mo></mrow><mrow><mn>2</mn>
        <mo>-</mo></mrow></msubsup></math>";
    test_braille("CMU", expr, "⠨⠎⠨⠕⠲⠡⠼⠃⠤⠠⠁⠟")?;
    return Ok(());
}

#[test]
fn not_chem_state_in_subscript() -> Result<()> {
    // Not in the guide: "x" isn't an element, so "(s)" is a normal subscript, not a state.
    let expr = "<math><msub><mi>x</mi><mrow><mo>(</mo><mi>s</mi><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠭⠌⠣⠎⠜")?;
    return Ok(());
}

#[test]
fn chem_specification_5_2_1() -> Result<()> {
    // 5.2: C (grafito). A word keeps its parentheses, with a blank before them.
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>C</mi><mo>&#xA0;</mo><mo>(</mo>
        <mtext>grafito</mtext><mo>)</mo></math>";
    test_braille("CMU", expr, "⠨⠉⠀⠣⠛⠗⠁⠋⠊⠞⠕⠜")?;
    return Ok(());
}

#[test]
fn chem_specification_5_2_2() -> Result<()> {
    // 5.2: H₂SO₄ (diluido)
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>S</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>&#xA0;</mo><mo>(</mo>
        <mtext>diluido</mtext><mo>)</mo></math>";
    test_braille("CMU", expr, "⠨⠓⠆⠨⠎⠨⠕⠲⠀⠣⠙⠊⠇⠥⠊⠙⠕⠜")?;
    return Ok(());
}

#[test]
fn chem_state_written_out() -> Result<()> {
    // 5.1.2: it isn't necessary to write the period of an abbreviation, and if a state is written out, it should be abbreviated.
    for state in ["s", "s.", "sólido"] {
        let expr = format!("<math intent=':chemical-formula'><mi>Ca</mi><mi>C</mi><msub><mi>O</mi><mn>3</mn></msub>
            <mo>(</mo><mtext>{state}</mtext><mo>)</mo></math>");
        test_braille("CMU", &expr, "⠨⠉⠁⠨⠉⠨⠕⠒⠠⠎")?;
    }
    return Ok(());
}

#[test]
fn chem_specification_variants() -> Result<()> {
    // 5.2: the word can also be in a subscript, and the braille is always the formula, a blank, and the word in parentheses.
    // Not from the book: it doesn't matter if there is a space in the print or if the parentheses are in the same token.
    let expr = "<math intent=':chemical-formula'><mi>C</mi><mo>(</mo><mtext>grafito</mtext><mo>)</mo></math>";
    test_braille("CMU", expr, "⠨⠉⠀⠣⠛⠗⠁⠋⠊⠞⠕⠜")?;
    let expr = "<math intent=':chemical-formula'><mi>C</mi><mtext>&#xA0;(grafito)</mtext></math>";
    test_braille("CMU", expr, "⠨⠉⠀⠣⠛⠗⠁⠋⠊⠞⠕⠜")?;
    let expr = "<math intent=':chemical-formula'><msub><mi>C</mi><mrow><mo>(</mo><mtext>grafito</mtext><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠀⠣⠛⠗⠁⠋⠊⠞⠕⠜")?;
    let expr = "<math intent=':chemical-formula'><msub><mi>H</mi><mn>2</mn></msub><mi>S</mi>
        <msub><mi>O</mi><mrow><mn>4</mn><mo>(</mo><mtext>diluido</mtext><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠨⠓⠆⠨⠎⠨⠕⠲⠀⠣⠙⠊⠇⠥⠊⠙⠕⠜")?;
    let expr = "<math intent=':chemical-equation'><mi>C</mi><mo>(</mo><mtext>grafito</mtext><mo>)</mo><mo>+</mo><msub><mi>O</mi><mn>2</mn></msub>
        <mo>→</mo><mi>C</mi><msub><mi>O</mi><mn>2</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠀⠣⠛⠗⠁⠋⠊⠞⠕⠜⠀⠖⠀⠨⠕⠆⠀⠒⠗⠀⠨⠉⠨⠕⠆")?;
    return Ok(());
}

#[test]
fn chem_ligand_is_not_specification() -> Result<()> {
    // Not from the book: "en" (ethylenediamine) in [Pt(en)Cl₂] is part of the formula, so there is no blank before it.
    let expr = "<math intent=':chemical-formula'><mo>[</mo><mi>Pt</mi><mo>(</mo><mi>en</mi><mo>)</mo><msub><mi>Cl</mi><mn>2</mn></msub><mo>]</mo></math>";
    test_braille("CMU", expr, "⠷⠨⠏⠞⠣⠑⠝⠜⠨⠉⠇⠆⠾")?;
    return Ok(());
}

#[test]
fn chem_right_arrow_6_1() -> Result<()> {
    // 6.1: the sign for reaction arrow to the right. The book shows it alone.
    let expr = "<math intent=':chemical-equation'><mo>→</mo></math>";
    test_braille("CMU", expr, "⠒⠗")?;
    return Ok(());
}

#[test]
fn chem_left_arrow_6_2() -> Result<()> {
    // 6.2: the sign for reaction arrow to the left. The book shows it alone.
    let expr = "<math intent=':chemical-equation'><mo>←</mo></math>";
    test_braille("CMU", expr, "⠺⠒")?;
    return Ok(());
}

#[test]
fn chem_equilibrium_6_3() -> Result<()> {
    // 6.3: the sign for equilibrium. The book shows it alone.
    let expr = "<math intent=':chemical-equation'><mo>⇄</mo></math>";
    test_braille("CMU", expr, "⠺⠒⠗")?;
    return Ok(());
}

#[test]
fn chem_equilibrium_to_right_6_4() -> Result<()> {
    // 6.4: the sign for equilibrium with the longer arrow to the right. The book shows it alone.
    let expr = "<math intent=':chemical-equation'><mo>⥂</mo></math>";
    test_braille("CMU", expr, "⠲⠒⠗")?;
    return Ok(());
}

#[test]
fn chem_equilibrium_to_left_6_4() -> Result<()> {
    // 6.4: the sign for equilibrium with the longer arrow to the left. The book shows it alone.
    let expr = "<math intent=':chemical-equation'><mo>⥄</mo></math>";
    test_braille("CMU", expr, "⠺⠒⠖")?;
    return Ok(());
}

#[test]
fn chem_arrow_shapes() -> Result<()> {
    // 6.1 and 6.2: the braille doesn't depend on how the arrow is drawn ("Independientemente de su representación visual").
    for (arrows, braille) in [("→⟶⇒⟹", "⠒⠗"), ("←⟵⇐⟸", "⠺⠒"), ("⇄⇆⇌⇋⇔⟺", "⠺⠒⠗")] {
        for arrow in arrows.chars() {
            let expr = format!("<math intent=':chemical-equation'><msub><mi>H</mi><mn>2</mn></msub><mo>{arrow}</mo><mn>2</mn><mi>H</mi></math>");
            test_braille("CMU", &expr, &format!("⠨⠓⠆⠀{braille}⠀⠼⠃⠨⠓"))?;
        }
    }
    // It is still "implies" if it isn't chemistry
    test_braille("CMU", "<math><mi>p</mi><mo>⇒</mo><mi>q</mi></math>", "⠏⠒⠕⠟")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn chem_reaction_6_4() -> Result<()> {
    // 6 and 6.4: CH₄ + 2O₂ → CO₂ + 2H₂O. In a reaction, operators and arrows have a blank before and after them. The sign at a line break is repeated on the next line.
    let expr = "<math intent=':chemical-equation'><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi>
        <mn>4</mn></msub><mo>+</mo><mn>2</mn><msub><mi mathvariant='normal'>O</mi><mn>2</mn></msub><mo>→</mo>
        <mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>O</mi><mn>2</mn></msub>
        <mo linebreak='newline' linebreakstyle='duplicate'>+</mo><mn>2</mn><msub><mi mathvariant='normal'>H</mi>
        <mn>2</mn></msub><mi mathvariant='normal'>O</mi></math>";
    let braille = book_braille(r#"
        ⠨⠉⠨⠓⠲⠀⠖⠀⠼⠃⠨⠕⠆⠀⠒⠗⠀⠨⠉⠨⠕⠆⠀⠖
        ⠀⠀⠖⠀⠼⠃⠨⠓⠆⠨⠕
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn chem_reaction_6_4_one_line() -> Result<()> {
    // Same example as chem_reaction_6_4, on one line.
    let expr = "<math intent=':chemical-equation'><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi>
        <mn>4</mn></msub><mo>+</mo><mn>2</mn><msub><mi mathvariant='normal'>O</mi><mn>2</mn></msub><mo>→</mo>
        <mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>O</mi><mn>2</mn></msub><mo>+</mo><mn>2</mn>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠓⠲⠀⠖⠀⠼⠃⠨⠕⠆⠀⠒⠗⠀⠨⠉⠨⠕⠆⠀⠖⠀⠼⠃⠨⠓⠆⠨⠕")?;
    return Ok(());
}

#[test]
fn chem_subtraction_in_reaction() -> Result<()> {
    // Not from the book, but it is what rule 5 says: a minus sign between terms has a blank before and after it. It isn't a bond.
    // There are no blanks in a coefficient.
    let expr = "<math intent=':chemical-equation'><mn>2</mn><msub><mi>H</mi><mn>2</mn></msub><mo>+</mo><msub><mi>O</mi><mn>2</mn></msub><mo>→</mo>
        <mn>2</mn><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi><mo>-</mo><mn>57</mn></math>";
    test_braille("CMU", expr, "⠼⠃⠨⠓⠆⠀⠖⠀⠨⠕⠆⠀⠒⠗⠀⠼⠃⠨⠓⠆⠨⠕⠀⠤⠀⠼⠑⠛")?;
    let expr = "<math intent=':chemical-equation'><msub><mi>H</mi><mn>2</mn></msub><mo>→</mo>
        <mo>(</mo><mi>n</mi><mo>-</mo><mn>1</mn><mo>)</mo><msub><mi>H</mi><mn>2</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠓⠆⠀⠒⠗⠀⠣⠝⠤⠼⠁⠜⠨⠓⠆")?;
    return Ok(());
}

#[test]
fn chem_gas_6_5() -> Result<()> {
    // 6.5: CO₂ released as a gas. The arrow can also be printed as ↗.
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>O</mi>
        <mn>2</mn></msub><mo>↑</mo></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠕⠆⠸⠁")?;
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>O</mi>
        <mn>2</mn></msub><mo>↗</mo></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠕⠆⠸⠁")?;
    return Ok(());
}

#[test]
fn chem_gas_with_state_6_5() -> Result<()> {
    // 6.5: CO₂(g)↑. The arrow comes after the state.
    // The state is printed as a subscript, but it is often on the baseline (e.g., mhchem's "\ce"). The braille is the same.
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>O</mi>
        <mn>2</mn></msub><mo>(</mo><mi>g</mi><mo>)</mo><mo>↑</mo></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠕⠆⠠⠛⠸⠁")?;
    // the state is a subscript of the whole
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>C</mi><msub><msub>
        <mi mathvariant='normal'>O</mi><mn>2</mn></msub><mrow><mo>(</mo><mi>g</mi><mo>)</mo></mrow></msub><mo>↑</mo>
        </math>";
    test_braille("CMU", expr, "⠨⠉⠨⠕⠆⠠⠛⠸⠁")?;
    // the state is in the same subscript as the number
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>O</mi>
        <mrow><mn>2</mn><mo>(</mo><mi>g</mi><mo>)</mo></mrow></msub><mo>↑</mo></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠕⠆⠠⠛⠸⠁")?;
    return Ok(());
}

#[test]
fn chem_precipitate_6_6() -> Result<()> {
    // 6.6: CaCO₃ precipitated. The arrow can also be printed as ↘.
    let expr = "<math intent=':chemical-formula'><mi>Ca</mi><mi mathvariant='normal'>C</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>3</mn></msub><mo>↓</mo></math>";
    test_braille("CMU", expr, "⠨⠉⠁⠨⠉⠨⠕⠒⠸⠄")?;
    let expr = "<math intent=':chemical-formula'><mi>Ca</mi><mi mathvariant='normal'>C</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>3</mn></msub><mo>↘</mo></math>";
    test_braille("CMU", expr, "⠨⠉⠁⠨⠉⠨⠕⠒⠸⠄")?;
    return Ok(());
}

#[test]
fn chem_precipitate_with_state_6_6() -> Result<()> {
    // 6.6: AgCl(g)↓. The arrow comes after the state.
    // The state is printed as a subscript, but it is often on the baseline (e.g., mhchem's "\ce"). The braille is the same.
    let expr = "<math intent=':chemical-formula'><mi>Ag</mi><mi>Cl</mi><mo>(</mo><mi>g</mi><mo>)</mo><mo>↓</mo></math>";
    test_braille("CMU", expr, "⠨⠁⠛⠨⠉⠇⠠⠛⠸⠄")?;
    // the state is a subscript
    let expr = "<math intent=':chemical-formula'><mi>Ag</mi><msub><mi>Cl</mi><mrow><mo>(</mo><mi>g</mi><mo>)</mo>
        </mrow></msub><mo>↓</mo></math>";
    test_braille("CMU", expr, "⠨⠁⠛⠨⠉⠇⠠⠛⠸⠄")?;
    return Ok(());
}

#[test]
fn chem_gas_arrow_in_superscript() -> Result<()> {
    // Not from the book: if the arrow for a gas (6.5) is raised, it is still the last thing and it isn't a superscript.
    let expr = "<math intent=':chemical-formula'><mi>C</mi><msubsup><mi>O</mi><mn>2</mn><mo>↑</mo></msubsup></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠕⠆⠸⠁")?;
    let expr = "<math intent=':chemical-formula'><mi>C</mi><msup><msub><mi>O</mi><mn>2</mn></msub><mo>↑</mo></msup></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠕⠆⠸⠁")?;
    return Ok(());
}

#[test]
fn chem_arrow_over_7_1_1() -> Result<()> {
    // 7.1: arrow with ΔH over it
    let expr = "<math intent=':chemical-equation'><mover><mo>→</mo><mrow><mi mathvariant='normal'>Δ</mi>
        <mi mathvariant='normal'>H</mi></mrow></mover></math>";
    test_braille("CMU", expr, "⠒⠘⠙⠨⠓⠐⠒⠗")?;
    return Ok(());
}

#[test]
fn chem_arrow_over_7_1_2() -> Result<()> {
    // 7.1: arrow with CaCO₃ over it
    let expr = "<math intent=':chemical-equation'><mover><mo>→</mo><mrow><mi>Ca</mi><mi mathvariant='normal'>C</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>3</mn></msub></mrow></mover></math>";
    test_braille("CMU", expr, "⠒⠨⠉⠁⠨⠉⠨⠕⠒⠐⠒⠗")?;
    return Ok(());
}

#[test]
fn chem_arrow_under_over_7_2_1() -> Result<()> {
    // 7.2: arrow with ΔH over it and ZnCl₂ under it
    let expr = "<math intent=':chemical-equation'><munderover><mo>→</mo><mrow><mi>Zn</mi><msub><mi>Cl</mi>
        <mn>2</mn></msub></mrow><mrow><mi mathvariant='normal'>Δ</mi>
        <mi mathvariant='normal'>H</mi></mrow></munderover></math>";
    test_braille("CMU", expr, "⠒⠘⠙⠨⠓⠐⠒⠨⠵⠝⠨⠉⠇⠆⠐⠒⠗")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn chem_arrow_under_over_7_2_2() -> Result<()> {
    // 7.2: 4NH₃ + 5O₂ → 6H₂O + 4NO, at 150 °C with Pt. After the line break, the arrow is repeated without what is over and under it.
    // The book has three blanks before the arrow, but its rule 6 asks for one.
    let expr = "<math intent=':chemical-equation'><mn>4</mn><mi mathvariant='normal'>N</mi>
        <msub><mi mathvariant='normal'>H</mi><mn>3</mn></msub><mo>+</mo><mn>5</mn><msub><mi mathvariant='normal'>O</mi>
        <mn>2</mn></msub><munderover><mo linebreak='newline' linebreakstyle='duplicate'>→</mo><mi>Pt</mi>
        <mrow><mn>150</mn><mo>°</mo><mi mathvariant='normal'>C</mi></mrow></munderover><mn>6</mn>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>O</mi><mo>+</mo><mn>4</mn>
        <mi mathvariant='normal'>N</mi><mi mathvariant='normal'>O</mi></math>";
    let braille = book_braille(r#"
        ⠼⠙⠨⠝⠨⠓⠒⠀⠖⠀⠼⠑⠨⠕⠆⠀⠒⠼⠁⠑⠚⠴⠨⠉⠐⠒⠨⠏⠞⠐⠒⠗
        ⠀⠀⠒⠗⠀⠼⠋⠨⠓⠆⠨⠕⠀⠖⠀⠼⠙⠨⠝⠨⠕
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn chem_arrow_under_over_7_2_2_one_line() -> Result<()> {
    // Same example as chem_arrow_under_over_7_2_2, on one line.
    let expr = "<math intent=':chemical-equation'><mn>4</mn><mi mathvariant='normal'>N</mi>
        <msub><mi mathvariant='normal'>H</mi><mn>3</mn></msub><mo>+</mo><mn>5</mn><msub><mi mathvariant='normal'>O</mi>
        <mn>2</mn></msub><munderover><mo>→</mo><mi>Pt</mi><mrow><mn>150</mn><mo>°</mo>
        <mi mathvariant='normal'>C</mi></mrow></munderover><mn>6</mn><msub><mi mathvariant='normal'>H</mi>
        <mn>2</mn></msub><mi mathvariant='normal'>O</mi><mo>+</mo><mn>4</mn><mi mathvariant='normal'>N</mi>
        <mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠼⠙⠨⠝⠨⠓⠒⠀⠖⠀⠼⠑⠨⠕⠆⠀⠒⠼⠁⠑⠚⠴⠨⠉⠐⠒⠨⠏⠞⠐⠒⠗⠀⠼⠋⠨⠓⠆⠨⠕⠀⠖⠀⠼⠙⠨⠝⠨⠕")?;
    return Ok(());
}

#[test]
fn chem_double_arrow_7_3_1() -> Result<()> {
    // 7.3: double arrow with ΔH and ZnCl₂. What belongs to the arrow to the left comes first, so both ways to print it have the same braille.
    let expr = "<math intent=':chemical-equation'><munderover><mo>⇄</mo><mrow><mi>Zn</mi><msub><mi>Cl</mi>
        <mn>2</mn></msub></mrow><mrow><mi mathvariant='normal'>Δ</mi>
        <mi mathvariant='normal'>H</mi></mrow></munderover></math>";
    test_braille("CMU", expr, "⠺⠒⠨⠵⠝⠨⠉⠇⠆⠐⠒⠘⠙⠨⠓⠐⠒⠗")?;
    let expr = "<math intent=':chemical-equation'><munderover><mo>⇆</mo><mrow><mi mathvariant='normal'>Δ</mi>
        <mi mathvariant='normal'>H</mi></mrow><mrow><mi>Zn</mi><msub><mi>Cl</mi>
        <mn>2</mn></msub></mrow></munderover></math>";
    test_braille("CMU", expr, "⠺⠒⠨⠵⠝⠨⠉⠇⠆⠐⠒⠘⠙⠨⠓⠐⠒⠗")?;
    return Ok(());
}

#[test]
fn chem_double_arrow_7_3_2() -> Result<()> {
    // 7.3: double arrow, longer to the right, with "presión" over it and "calor" under it
    let expr = "<math intent=':chemical-equation'><munderover><mo>⥂</mo><mtext>calor</mtext>
        <mtext>presión</mtext></munderover></math>";
    test_braille("CMU", expr, "⠲⠒⠉⠁⠇⠕⠗⠐⠒⠏⠗⠑⠎⠊⠬⠝⠐⠒⠗")?;
    return Ok(());
}

#[test]
fn chem_labeled_arrow_variants() -> Result<()> {
    // Not from the book: labels on the other arrows follow the same pattern as 7.1 - 7.3, using the arrow signs from 6.2 - 6.4.
    // A label is on the inside of the arrow whether it is over or under it, and an empty label is ignored.
    let expr = "<math intent=':chemical-equation'><msub><mi>N</mi><mn>2</mn></msub><mover><mo>←</mo><mi>Pt</mi></mover><mi>Na</mi></math>";
    test_braille("CMU", expr, "⠨⠝⠆⠀⠺⠒⠨⠏⠞⠐⠒⠀⠨⠝⠁")?;
    let expr = "<math intent=':chemical-equation'><msub><mi>N</mi><mn>2</mn></msub><munder><mo>⥄</mo><mi>Pt</mi></munder><mi>Na</mi></math>";
    test_braille("CMU", expr, "⠨⠝⠆⠀⠺⠒⠨⠏⠞⠐⠒⠖⠀⠨⠝⠁")?;
    let expr = "<math intent=':chemical-equation'><msub><mi>N</mi><mn>2</mn></msub><munderover><mo>→</mo><mrow/><mi>Pt</mi></munderover><mi>Na</mi></math>";
    test_braille("CMU", expr, "⠨⠝⠆⠀⠒⠨⠏⠞⠐⠒⠗⠀⠨⠝⠁")?;
    // In math, the label is between the two cells of the arrow (9.1)
    let expr = "<math><mi>A</mi><mover><mo>→</mo><mi>f</mi></mover><mi>B</mi></math>";
    test_braille("CMU", expr, "⠨⠁⠒⠋⠒⠂⠨⠃")?;
    return Ok(());
}

#[test]
fn chem_energy_ray_7_4_1() -> Result<()> {
    // 7.4.1: H₂ + ½O₂ → H₂O, with a line that cuts the arrow (energy ray).
    // The book has ⠼⠂⠃ for 1/2, which is corrected to ⠼⠁⠆ as in its section 2.5.
    // "⇸" is used for the cut arrow.
    let expr = "<math intent=':chemical-equation'><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mo>+</mo>
        <mfrac><mn>1</mn><mn>2</mn></mfrac><msub><mi mathvariant='normal'>O</mi><mn>2</mn></msub><mo>⇸</mo>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠨⠓⠆⠀⠖⠀⠼⠁⠆⠨⠕⠆⠀⠒⠳⠒⠗⠀⠨⠓⠆⠨⠕")?;
    return Ok(());
}

#[test]
fn chem_no_reaction_7_4_2() -> Result<()> {
    // 7.4.2: arrow with an X on it (no reaction). "🣖" is U+1F8D6 (Unicode 17), which was added for this.
    let expr = "<math intent=':chemical-equation'><mo>🣖</mo></math>";
    test_braille("CMU", expr, "⠒⠘⠒⠗⠒")?;
    return Ok(());
}

#[test]
fn chem_crossed_arrow_with_menclose() -> Result<()> {
    // 7.4: the same arrows as in chem_energy_ray_7_4_1 and chem_no_reaction_7_4_2, but drawn with lines through a normal arrow
    let expr = "<math intent=':chemical-equation'><msub><mi>H</mi><mn>2</mn></msub><menclose notation='verticalstrike'><mo>→</mo></menclose>
        <mn>2</mn><mi>H</mi></math>";
    test_braille("CMU", expr, "⠨⠓⠆⠀⠒⠳⠒⠗⠀⠼⠃⠨⠓")?;
    let expr = "<math intent=':chemical-equation'><msub><mi>H</mi><mn>2</mn></msub><menclose notation='updiagonalstrike downdiagonalstrike'><mo>→</mo></menclose>
        <mn>2</mn><mi>H</mi></math>";
    test_braille("CMU", expr, "⠨⠓⠆⠀⠒⠘⠒⠗⠒⠀⠼⠃⠨⠓")?;
    return Ok(());
}

#[test]
fn chem_single_bond_8_1_1() -> Result<()> {
    // 8.1.1: CH₃-CH₃
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi>
        <mn>3</mn></msub><mo>-</mo><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi>
        <mn>3</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠓⠒⠐⠂⠨⠉⠨⠓⠒")?;
    return Ok(());
}

#[test]
fn chem_dative_bond_8_1_1() -> Result<()> {
    // 8.1.1: [H₃N→H]⁺. Here the arrow is a dative bond, not a reaction.
    let expr = "<math intent=':chemical-formula'><msup><mrow><mo>[</mo><msub><mi mathvariant='normal'>H</mi>
        <mn>3</mn></msub><mi mathvariant='normal'>N</mi><mo>→</mo><mi mathvariant='normal'>H</mi><mo>]</mo></mrow>
        <mo>+</mo></msup></math>";
    test_braille("CMU", expr, "⠷⠨⠓⠒⠨⠝⠰⠄⠨⠓⠾⠡⠖")?;
    return Ok(());
}

#[test]
fn chem_single_bond_dashes() -> Result<()> {
    // Not from the book: several characters are used for the line in 8.1.1. A double bond (8.1.2) can also be "═".
    for dash in ["-", "−", "–", "—", "―", "─"] {
        let formula = format!("<mi>C</mi><msub><mi>H</mi><mn>3</mn></msub><mo>{dash}</mo><mi>C</mi><msub><mi>H</mi><mn>3</mn></msub>");
        test_braille("CMU", &format!("<math intent=':chemical-formula'>{formula}</math>"), "⠨⠉⠨⠓⠒⠐⠂⠨⠉⠨⠓⠒")?;
        test_braille("CMU", &format!("<math>{formula}</math>"), "⠨⠉⠨⠓⠒⠐⠂⠨⠉⠨⠓⠒")?;
    }
    let expr = "<math intent=':chemical-formula'><mi>C</mi><msub><mi>H</mi><mn>2</mn></msub><mo>═</mo><mi>C</mi><msub><mi>H</mi><mn>2</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠓⠆⠰⠆⠨⠉⠨⠓⠆")?;
    // the bond after a group in parentheses
    let expr = "<math intent=':chemical-formula'><mo>(</mo><mi>R</mi><mo>)</mo><mo>-</mo><mi>C</mi><msub><mi>H</mi><mn>3</mn></msub></math>";
    test_braille("CMU", expr, "⠣⠨⠗⠜⠐⠂⠨⠉⠨⠓⠒")?;
    return Ok(());
}

#[test]
fn chem_minus_in_subscript_is_not_bond() -> Result<()> {
    // 2.2: the subscript n-1 has a minus sign, not a bond. It doesn't matter which character is used or what comes after it.
    for minus in ["-", "−", "–"] {
        let expr = format!("<math intent=':chemical-formula'><msub><mi>S</mi><mrow><mi>n</mi><mo>{minus}</mo><mn>1</mn></mrow></msub></math>");
        test_braille("CMU", &expr, "⠨⠎⠌⠢⠝⠤⠼⠁⠔")?;
        let expr = format!("<math intent=':chemical-formula'><msub><mi>S</mi><mrow><mi>n</mi><mo>{minus}</mo><mi>m</mi></mrow></msub></math>");
        test_braille("CMU", &expr, "⠨⠎⠌⠢⠝⠤⠍⠔")?;
    }
    return Ok(());
}

#[test]
fn chem_dative_bond_without_brackets() -> Result<()> {
    // Not from the book: the dative bond in 8.1.1 doesn't have to be in brackets, can have the arrow on either side, and can be in a reaction.
    let expr = "<math intent=':chemical-formula'><msub><mi>H</mi><mn>3</mn></msub><mi>N</mi><mo>→</mo><mi>B</mi><msub><mi>F</mi><mn>3</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠓⠒⠨⠝⠰⠄⠨⠃⠨⠋⠒")?;
    let expr = "<math intent=':chemical-formula'><msub><mi>F</mi><mn>3</mn></msub><mi>B</mi><mo>←</mo><mi>N</mi><msub><mi>H</mi><mn>3</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠋⠒⠨⠃⠠⠆⠨⠝⠨⠓⠒")?;
    let expr = "<math intent=':chemical-equation'><mi>B</mi><msub><mi>F</mi><mn>3</mn></msub><mo>+</mo><mi>N</mi><msub><mi>H</mi><mn>3</mn></msub><mo>→</mo>
        <mo>[</mo><msub><mi>F</mi><mn>3</mn></msub><mi>B</mi><mo>←</mo><mi>N</mi><msub><mi>H</mi><mn>3</mn></msub><mo>]</mo></math>";
    test_braille("CMU", expr, "⠨⠃⠨⠋⠒⠀⠖⠀⠨⠝⠨⠓⠒⠀⠒⠗⠀⠷⠨⠋⠒⠨⠃⠠⠆⠨⠝⠨⠓⠒⠾")?;
    return Ok(());
}

#[test]
fn chem_reaction_with_formula_intent() -> Result<()> {
    // Not from the book: "→" is a reaction arrow and not a dative bond if there is a "+" or a coefficient, even if the intent is wrong.
    let expr = "<math intent=':chemical-formula'><msub><mi>H</mi><mn>2</mn></msub><mo>+</mo><msub><mi>Cl</mi><mn>2</mn></msub><mo>→</mo>
        <mn>2</mn><mi>H</mi><mi>Cl</mi></math>";
    test_braille("CMU", expr, "⠨⠓⠆⠀⠖⠀⠨⠉⠇⠆⠀⠒⠗⠀⠼⠃⠨⠓⠨⠉⠇")?;
    return Ok(());
}

#[test]
fn chem_double_bond_8_1_2() -> Result<()> {
    // 8.1.2: CH₂=CH₂. The table has ⠆⠆ for the double bond, but this and the other examples have ⠰⠆.
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi>
        <mn>2</mn></msub><mo>=</mo><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi>
        <mn>2</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠓⠆⠰⠆⠨⠉⠨⠓⠆")?;
    return Ok(());
}

#[test]
fn chem_triple_bond_8_1_3() -> Result<()> {
    // 8.1.3: CH≡CH. The book has a stray ⠒ at the start, which is left out.
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>C</mi><mi mathvariant='normal'>H</mi>
        <mo>≡</mo><mi mathvariant='normal'>C</mi><mi mathvariant='normal'>H</mi></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠓⠸⠇⠨⠉⠨⠓")?;
    return Ok(());
}

#[test]
fn chem_quadruple_bond_8_1_4() -> Result<()> {
    // 8.1.4: C≣C
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>C</mi><mo>≣</mo>
        <mi mathvariant='normal'>C</mi></math>";
    test_braille("CMU", expr, "⠨⠉⠼⠧⠨⠉")?;
    return Ok(());
}

#[test]
fn chem_hydrogen_bond_8_2_1() -> Result<()> {
    // 8.2.1: FH·HF. The book prints a period, but describes the bond as "un punto entre dos moléculas",
    // the same as the dot in 8.2.2, so the period is taken as a misprint for "·".
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>F</mi><mi mathvariant='normal'>H</mi>
        <mo>·</mo><mi mathvariant='normal'>H</mi><mi mathvariant='normal'>F</mi></math>";
    test_braille("CMU", expr, "⠨⠋⠨⠓⠐⠐⠨⠓⠨⠋")?;
    return Ok(());
}

#[test]
fn chem_hydrate_after_hydrogen() -> Result<()> {
    // Not from the book: in NaOH·H₂O, the dot is between two H's, but it is hydration (8.2.2), not a hydrogen bond (8.2.1).
    let expr = "<math intent=':chemical-formula'><mi>Na</mi><mi mathvariant='normal'>O</mi><mi mathvariant='normal'>H</mi>
        <mo>·</mo><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠨⠝⠁⠨⠕⠨⠓⠄⠨⠓⠆⠨⠕")?;
    return Ok(());
}

#[test]
fn chem_addition_8_2_2_1() -> Result<()> {
    // 8.2.2: Na₂SO₄·5H₂O (hydration or addition)
    let expr = "<math intent=':chemical-formula'><msub><mi>Na</mi><mn>2</mn></msub><mi mathvariant='normal'>S</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>·</mo><mn>5</mn><msub><mi mathvariant='normal'>H</mi>
        <mn>2</mn></msub><mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠨⠝⠁⠆⠨⠎⠨⠕⠲⠄⠼⠑⠨⠓⠆⠨⠕")?;
    return Ok(());
}

#[test]
fn chem_addition_8_2_2_2() -> Result<()> {
    // 8.2.2: K₃PO₄·6H₂O (hydration or addition)
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>K</mi><mn>3</mn></msub>
        <mi mathvariant='normal'>P</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>·</mo><mn>6</mn>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠨⠅⠒⠨⠏⠨⠕⠲⠄⠼⠋⠨⠓⠆⠨⠕")?;
    return Ok(());
}

#[test]
fn chem_addition_8_2_2_3() -> Result<()> {
    // 8.2.2: FeO·FeO (hydration or addition)
    let expr = "<math intent=':chemical-formula'><mi>Fe</mi><mi mathvariant='normal'>O</mi><mo>·</mo><mi>Fe</mi>
        <mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠨⠋⠑⠨⠕⠄⠨⠋⠑⠨⠕")?;
    return Ok(());
}

#[test]
fn chem_addition_8_2_2_4() -> Result<()> {
    // 8.2.2: CaCl·NH (hydration or addition)
    let expr = "<math intent=':chemical-formula'><mi>Ca</mi><mi>Cl</mi><mo>·</mo><mi mathvariant='normal'>N</mi>
        <mi mathvariant='normal'>H</mi></math>";
    test_braille("CMU", expr, "⠨⠉⠁⠨⠉⠇⠄⠨⠝⠨⠓")?;
    return Ok(());
}

#[test]
fn chem_free_radical_8_2_3_1() -> Result<()> {
    // 8.2.3: 2H· → H₂. The free radical can also be printed as a line.
    let expr = "<math intent=':chemical-equation'><mn>2</mn><mi mathvariant='normal'>H</mi><mo>·</mo><mo>→</mo>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub></math>";
    test_braille("CMU", expr, "⠼⠃⠨⠓⠐⠂⠀⠒⠗⠀⠨⠓⠆")?;
    let expr = "<math intent=':chemical-equation'><mn>2</mn><mi mathvariant='normal'>H</mi><mo>-</mo><mo>→</mo>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub></math>";
    test_braille("CMU", expr, "⠼⠃⠨⠓⠐⠂⠀⠒⠗⠀⠨⠓⠆")?;
    return Ok(());
}

#[test]
fn chem_free_radical_8_2_3_2() -> Result<()> {
    // 8.2.3: ·OH, with the free radical on the left.
    let expr = "<math intent=':chemical-formula'><mo>·</mo><mi mathvariant='normal'>O</mi>
        <mi mathvariant='normal'>H</mi></math>";
    test_braille("CMU", expr, "⠐⠂⠨⠕⠨⠓")?;
    return Ok(());
}

#[test]
fn chem_dot_characters() -> Result<()> {
    // Not from the book: several characters are used for the dot in 8.2
    for dot in ["·", "⋅", "∙", "•"] {
        let expr = format!("<math intent=':chemical-formula'><mi>F</mi><mi>H</mi><mo>{dot}</mo><mi>H</mi><mi>F</mi></math>");
        test_braille("CMU", &expr, "⠨⠋⠨⠓⠐⠐⠨⠓⠨⠋")?;            // 8.2.1: hydrogen bond
        let expr = format!("<math intent=':chemical-formula'><mi>Na</mi><mi>Cl</mi><mo>{dot}</mo><mn>2</mn><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi></math>");
        test_braille("CMU", &expr, "⠨⠝⠁⠨⠉⠇⠄⠼⠃⠨⠓⠆⠨⠕")?;       // 8.2.2: hydration
        let expr = format!("<math intent=':chemical-formula'><mo>{dot}</mo><mi>O</mi><mi>H</mi></math>");
        test_braille("CMU", &expr, "⠐⠂⠨⠕⠨⠓")?;                  // 8.2.3: free radical
    }
    return Ok(());
}

#[test]
fn chem_free_radical_in_superscript() -> Result<()> {
    // Not from the book: the dot for a free radical (8.2.3) is often raised. If there is also a charge, the charge has the superscript sign.
    for dot in ["·", "•"] {
        let expr = format!("<math intent=':chemical-formula'><mi>O</mi><msup><mi>H</mi><mo>{dot}</mo></msup></math>");
        test_braille("CMU", &expr, "⠨⠕⠨⠓⠐⠂")?;
        let expr = format!("<math intent=':chemical-formula'><mi>N</mi><msubsup><mi>O</mi><mn>2</mn><mo>{dot}</mo></msubsup></math>");
        test_braille("CMU", &expr, "⠨⠝⠨⠕⠆⠐⠂")?;
        let expr = format!("<math intent=':chemical-formula'><msubsup><mi>O</mi><mn>2</mn><mrow><mo>{dot}</mo><mo>-</mo></mrow></msubsup></math>");
        test_braille("CMU", &expr, "⠨⠕⠆⠡⠐⠂⠤")?;
        // in a reaction, with and without the intent
        for start in ["<math intent=':chemical-equation'>", "<math>"] {
            let expr = format!("{start}<msup><mi>Cl</mi><mo>{dot}</mo></msup><mo>+</mo><msub><mi>H</mi><mn>2</mn></msub><mo>→</mo>
                <mi>H</mi><mi>Cl</mi><mo>+</mo><msup><mi>H</mi><mo>{dot}</mo></msup></math>");
            test_braille("CMU", &expr, "⠨⠉⠇⠐⠂⠀⠖⠀⠨⠓⠆⠀⠒⠗⠀⠨⠓⠨⠉⠇⠀⠖⠀⠨⠓⠐⠂")?;
        }
    }
    return Ok(());
}

#[test]
fn chem_configuration_10_1_1() -> Result<()> {
    // 10.1: 1s² (helium). The number of electrons is a lowered number with no superscript sign.
    let expr = "<math intent=':chemical-formula'><mn>1</mn><msup><mi>s</mi><mn>2</mn></msup></math>";
    test_braille("CMU", expr, "⠼⠁⠎⠆")?;
    return Ok(());
}

#[test]
fn chem_configuration_10_1_2() -> Result<()> {
    // 10.1: 1s², 2s², 2p⁵, separated by commas or by spaces. In both cases, only a blank separates them.
    let expr = "<math intent=':chemical-formula'><mn>1</mn><msup><mi>s</mi><mn>2</mn></msup><mo>,</mo><mn>2</mn>
        <msup><mi>s</mi><mn>2</mn></msup><mo>,</mo><mn>2</mn><msup><mi>p</mi><mn>5</mn></msup></math>";
    test_braille("CMU", expr, "⠼⠁⠎⠆⠀⠼⠃⠎⠆⠀⠼⠃⠏⠢")?;
    let expr = "<math intent=':chemical-formula'><mn>1</mn><msup><mi>s</mi><mn>2</mn></msup><mo>&#xA0;</mo><mn>2</mn>
        <msup><mi>s</mi><mn>2</mn></msup><mo>&#xA0;</mo><mn>2</mn><msup><mi>p</mi><mn>5</mn></msup></math>";
    test_braille("CMU", expr, "⠼⠁⠎⠆⠀⠼⠃⠎⠆⠀⠼⠃⠏⠢")?;
    return Ok(());
}

#[test]
fn chem_configuration_10_1_3() -> Result<()> {
    // 10.1: 1s²2s²2p⁵ with nothing between the sublevels
    let expr = "<math intent=':chemical-formula'><mn>1</mn><msup><mi>s</mi><mn>2</mn></msup><mn>2</mn><msup><mi>s</mi>
        <mn>2</mn></msup><mn>2</mn><msup><mi>p</mi><mn>5</mn></msup></math>";
    test_braille("CMU", expr, "⠼⠁⠎⠆⠼⠃⠎⠆⠼⠃⠏⠢")?;
    return Ok(());
}

#[test]
fn chem_configuration_separators() -> Result<()> {
    // Not from the book: any other separator between sublevels is also a blank (10.1), and not all of them have their number of electrons.
    for separator in ["<mo>,</mo>", "<mo>;</mo>", "<mspace width='0.167em'/>", "<mtext>&#xA0;</mtext>"] {
        let expr = format!("<math intent=':chemical-formula'><mn>1</mn><msup><mi>s</mi><mn>2</mn></msup>{separator}<mn>2</mn><msup><mi>s</mi><mn>1</mn></msup></math>");
        test_braille("CMU", &expr, "⠼⠁⠎⠆⠀⠼⠃⠎⠂")?;
        let expr = format!("<math intent=':chemical-formula'><mn>1</mn><mi>s</mi>{separator}<mn>2</mn><mi>s</mi></math>");
        test_braille("CMU", &expr, "⠼⠁⠎⠀⠼⠃⠎")?;
    }
    // the general form
    let expr = "<math intent=':chemical-formula'><mi>n</mi><msup><mi>s</mi><mn>2</mn></msup><mo>&#xA0;</mo><mi>n</mi><msup><mi>p</mi><mn>4</mn></msup></math>";
    test_braille("CMU", expr, "⠝⠎⠆⠀⠝⠏⠲")?;
    return Ok(());
}

#[test]
fn chem_sublevel_markup() -> Result<()> {
    // Not from the book: 1s² is the same if the level is in the base or if the "s" isn't italic (it isn't "seconds").
    for base in ["<mrow><mn>1</mn><mi>s</mi></mrow>", "<mtext>1s</mtext>", "<mi>1s</mi>"] {
        let expr = format!("<math intent=':chemical-formula'><msup>{base}<mn>2</mn></msup></math>");
        test_braille("CMU", &expr, "⠼⠁⠎⠆")?;
    }
    let expr = "<math intent=':chemical-formula'><mn>1</mn><msup><mi mathvariant='normal'>s</mi><mn>2</mn></msup></math>";
    test_braille("CMU", expr, "⠼⠁⠎⠆")?;
    return Ok(());
}

#[test]
fn chem_orbitals_10_2_1_1() -> Result<()> {
    // 10.2.1: 2s² 2p²x 2p¹y 2p¹z. The orbital has no subscript sign and comes before the number of electrons.
    let expr = "<math intent=':chemical-formula'><mn>2</mn><msup><mi>s</mi><mn>2</mn></msup><mo>&#xA0;</mo><mn>2</mn>
        <msubsup><mi>p</mi><mi>x</mi><mn>2</mn></msubsup><mo>&#xA0;</mo><mn>2</mn><msubsup><mi>p</mi><mi>y</mi>
        <mn>1</mn></msubsup><mo>&#xA0;</mo><mn>2</mn><msubsup><mi>p</mi><mi>z</mi><mn>1</mn></msubsup></math>";
    test_braille("CMU", expr, "⠼⠃⠎⠆⠀⠼⠃⠏⠭⠆⠀⠼⠃⠏⠽⠂⠀⠼⠃⠏⠵⠂")?;
    return Ok(());
}

#[test]
fn chem_orbitals_10_2_1_2() -> Result<()> {
    // 10.2.1: 2s² 2p²x 2py 2pz. One electron is not always written.
    let expr = "<math intent=':chemical-formula'><mn>2</mn><msup><mi>s</mi><mn>2</mn></msup><mo>&#xA0;</mo><mn>2</mn>
        <msubsup><mi>p</mi><mi>x</mi><mn>2</mn></msubsup><mo>&#xA0;</mo><mn>2</mn><msub><mi>p</mi><mi>y</mi></msub>
        <mo>&#xA0;</mo><mn>2</mn><msub><mi>p</mi><mi>z</mi></msub></math>";
    test_braille("CMU", expr, "⠼⠃⠎⠆⠀⠼⠃⠏⠭⠆⠀⠼⠃⠏⠽⠀⠼⠃⠏⠵")?;
    return Ok(());
}

#[test]
fn chem_p_orbitals_10_2_1() -> Result<()> {
    // 10.2.1: the p orbitals
    let expr = "<math intent=':chemical-formula'><mn>2</mn><msubsup><mi>p</mi><mi>x</mi><mn>2</mn></msubsup></math>";
    test_braille("CMU", expr, "⠼⠃⠏⠭⠆")?;
    let expr = "<math intent=':chemical-formula'><mn>2</mn><msub><mi>p</mi><mi>y</mi></msub></math>";
    test_braille("CMU", expr, "⠼⠃⠏⠽")?;
    let expr = "<math intent=':chemical-formula'><mn>2</mn><msub><mi>p</mi><mi>z</mi></msub></math>";
    test_braille("CMU", expr, "⠼⠃⠏⠵")?;
    return Ok(());
}

#[test]
fn chem_d_orbitals_10_2_1() -> Result<()> {
    // 10.2.1: the d orbitals. "d" could be read as a digit after a number, so ⠐ comes before it.
    let expr = "<math intent=':chemical-formula'><mn>4</mn><msub><mi>d</mi><mrow><mi>x</mi>
        <mi>y</mi></mrow></msub></math>";
    test_braille("CMU", expr, "⠼⠙⠐⠙⠭⠽")?;
    let expr = "<math intent=':chemical-formula'><mn>4</mn><msub><mi>d</mi><mrow><mi>x</mi>
        <mi>z</mi></mrow></msub></math>";
    test_braille("CMU", expr, "⠼⠙⠐⠙⠭⠵")?;
    let expr = "<math intent=':chemical-formula'><mn>4</mn><msub><mi>d</mi><mrow><mi>y</mi>
        <mi>z</mi></mrow></msub></math>";
    test_braille("CMU", expr, "⠼⠙⠐⠙⠽⠵")?;
    let expr = "<math intent=':chemical-formula'><mn>4</mn><msub><mi>d</mi><mrow><msup><mi>x</mi><mn>2</mn></msup>
        <mo>-</mo><msup><mi>y</mi><mn>2</mn></msup></mrow></msub></math>";
    test_braille("CMU", expr, "⠼⠙⠐⠙⠭⠡⠼⠃⠤⠽⠡⠼⠃")?;
    let expr = "<math intent=':chemical-formula'><mn>4</mn><msub><mi>d</mi><msup><mi>z</mi>
        <mn>2</mn></msup></msub></math>";
    test_braille("CMU", expr, "⠼⠙⠐⠙⠵⠡⠼⠃")?;
    return Ok(());
}

#[test]
fn chem_f_orbitals_10_2_1() -> Result<()> {
    // 10.2.1: the f orbitals
    let expr = "<math intent=':chemical-formula'><mn>4</mn><msub><mi>f</mi><msup><mi>z</mi>
        <mn>3</mn></msup></msub></math>";
    test_braille("CMU", expr, "⠼⠙⠐⠋⠵⠡⠼⠉")?;
    let expr = "<math intent=':chemical-formula'><mn>4</mn><msub><mi>f</mi><mrow><mi>x</mi><msup><mi>z</mi>
        <mn>2</mn></msup></mrow></msub></math>";
    test_braille("CMU", expr, "⠼⠙⠐⠋⠭⠵⠡⠼⠃")?;
    let expr = "<math intent=':chemical-formula'><mn>4</mn><msub><mi>f</mi><mrow><mi>y</mi><msup><mi>z</mi>
        <mn>2</mn></msup></mrow></msub></math>";
    test_braille("CMU", expr, "⠼⠙⠐⠋⠽⠵⠡⠼⠃")?;
    let expr = "<math intent=':chemical-formula'><mn>4</mn><msub><mi>f</mi><mrow><mi>z</mi><mo>(</mo><msup><mi>x</mi>
        <mn>2</mn></msup><mo>-</mo><msup><mi>y</mi><mn>2</mn></msup><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠼⠙⠐⠋⠵⠣⠭⠡⠼⠃⠤⠽⠡⠼⠃⠜")?;
    let expr = "<math intent=':chemical-formula'><mn>4</mn><msub><mi>f</mi><mrow><mi>x</mi><mo>(</mo><msup><mi>x</mi>
        <mn>2</mn></msup><mo>-</mo><mn>3</mn><msup><mi>y</mi><mn>2</mn></msup><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠼⠙⠐⠋⠭⠣⠭⠡⠼⠃⠤⠼⠉⠽⠡⠼⠃⠜")?;
    let expr = "<math intent=':chemical-formula'><mn>4</mn><msub><mi>f</mi><mrow><mi>y</mi><mo>(</mo><mn>3</mn>
        <msup><mi>x</mi><mn>2</mn></msup><mo>-</mo><msup><mi>y</mi><mn>2</mn></msup><mo>)</mo></mrow></msub></math>";
    test_braille("CMU", expr, "⠼⠙⠐⠋⠽⠣⠼⠉⠭⠡⠼⠃⠤⠽⠡⠼⠃⠜")?;
    return Ok(());
}

#[test]
fn chem_orbital_numbers_10_2_2() -> Result<()> {
    // 10.2.2: 2s₀, 2p₊₁, 2p₀, 2p₋₁. An orbital written as a number has the subscript sign.
    let expr = "<math intent=':chemical-formula'><mn>2</mn><msub><mi>s</mi><mn>0</mn></msub><mo>,</mo><mn>2</mn>
        <msub><mi>p</mi><mrow><mo>+</mo><mn>1</mn></mrow></msub><mo>,</mo><mn>2</mn><msub><mi>p</mi><mn>0</mn></msub>
        <mo>,</mo><mn>2</mn><msub><mi>p</mi><mrow><mo>-</mo><mn>1</mn></mrow></msub></math>";
    test_braille("CMU", expr, "⠼⠃⠎⠌⠼⠚⠀⠼⠃⠏⠌⠖⠼⠁⠀⠼⠃⠏⠌⠼⠚⠀⠼⠃⠏⠌⠤⠼⠁")?;
    return Ok(());
}

#[test]
fn chem_orbital_script_order() -> Result<()> {
    // Not from the book: the orbital comes before the number of electrons (10.2.1) no matter how the scripts are nested or staggered.
    for script in ["<msubsup><mi>p</mi><mi>x</mi><mn>2</mn></msubsup>",
                   "<msup><msub><mi>p</mi><mi>x</mi></msub><mn>2</mn></msup>",
                   "<msub><msup><mi>p</mi><mn>2</mn></msup><mi>x</mi></msub>",
                   "<mmultiscripts><mi>p</mi><mi>x</mi><mn>2</mn></mmultiscripts>"] {
        test_braille("CMU", &format!("<math intent=':chemical-formula'><mn>2</mn>{script}</math>"), "⠼⠃⠏⠭⠆")?;
    }
    // 10.2.2 and 10.2.1 together: an orbital that is a number has the subscript sign, and the number of electrons is a lowered number
    let expr = "<math intent=':chemical-formula'><mn>2</mn><msubsup><mi>p</mi><mrow><mo>+</mo><mn>1</mn></mrow><mn>2</mn></msubsup></math>";
    test_braille("CMU", expr, "⠼⠃⠏⠌⠖⠼⠁⠆")?;
    return Ok(());
}

#[test]
fn chem_spin_10_3_1() -> Result<()> {
    // 10.3: 3d⁴ with the spin of its electrons. The last box is empty.
    // The electrons are printed as arrows in boxes (they can also be in circles or on a line). Unicode has no characters for that.
    let expr = "<math intent=':chemical-formula'><mn>3</mn><msup><mi>d</mi><mn>4</mn></msup>
        <menclose notation='box'><mo>↑</mo></menclose><menclose notation='box'><mo>↑</mo></menclose>
        <menclose notation='box'><mo>↑</mo></menclose><menclose notation='box'><mo>↑</mo></menclose>
        <menclose notation='box'><mspace width='1em'/></menclose></math>";
    test_braille("CMU", expr, "⠼⠉⠐⠙⠲⠸⠁⠸⠁⠸⠁⠸⠁⠸")?;
    return Ok(());
}

#[test]
fn chem_spin_10_3_2() -> Result<()> {
    // 10.3: 2s² 2p⁵ with the spin of the electrons of 2p.
    // The electrons are printed as arrows in boxes (they can also be in circles or on a line). Unicode has no characters for that.
    let expr = "<math intent=':chemical-formula'><mn>2</mn><msup><mi>s</mi><mn>2</mn></msup><mo>&#xA0;</mo><mn>2</mn>
        <msup><mi>p</mi><mn>5</mn></msup><menclose notation='box'><mrow><mo>↑</mo><mo>↓</mo></mrow></menclose>
        <menclose notation='box'><mrow><mo>↑</mo><mo>↓</mo></mrow></menclose><menclose notation='box'><mrow><mo>↑</mo>
        <mo>↓</mo></mrow></menclose><menclose notation='box'><mo>↑</mo></menclose></math>";
    test_braille("CMU", expr, "⠼⠃⠎⠆⠀⠼⠃⠏⠢⠸⠅⠸⠅⠸⠅⠸⠁")?;
    return Ok(());
}

#[test]
fn chem_spin_variants() -> Result<()> {
    // 10.3: the arrows can be in boxes, in circles, or on a line.
    // Not from the book: different ways to write that, and other characters for the arrows.
    let orbital = "<mn>1</mn><msup><mi>s</mi><mn>2</mn></msup>";
    for spin in ["<menclose notation='box'><mo>↑</mo><mo>↓</mo></menclose>",
                 "<menclose notation='circle'><mrow><mo>↑</mo><mo>↓</mo></mrow></menclose>",
                 "<menclose notation='bottom'><mrow><mo>↑</mo><mo>↓</mo></mrow></menclose>",
                 "<munder><mrow><mo>↑</mo><mo>↓</mo></mrow><mo>_</mo></munder>",
                 "<menclose notation='box'><mtext>↑↓</mtext></menclose>",
                 "<menclose notation='box'><mo>⇅</mo></menclose>",
                 "<menclose notation='box'><mo>↿</mo><mo>⇂</mo></menclose>"] {
        test_braille("CMU", &format!("<math intent=':chemical-formula'>{orbital}{spin}</math>"), "⠼⠁⠎⠆⠸⠅")?;
    }
    let expr = "<math intent=':chemical-formula'><mn>1</mn><msup><mi>s</mi><mn>1</mn></msup><menclose notation='box'><mo>↓</mo></menclose></math>";
    test_braille("CMU", expr, "⠼⠁⠎⠂⠸⠄")?;
    return Ok(());
}

#[test]
fn chem_spin_chromium_10_3() -> Result<()> {
    // 10.3: the orbitals of chromium. Each one is on its own line in the book.
    // The electrons are printed as arrows in boxes (they can also be in circles or on a line). Unicode has no characters for that.
    let expr = "<math intent=':chemical-formula'><mn>1</mn><msup><mi>s</mi><mn>2</mn></msup>
        <menclose notation='box'><mrow><mo>↑</mo><mo>↓</mo></mrow></menclose></math>";
    test_braille("CMU", expr, "⠼⠁⠎⠆⠸⠅")?;
    let expr = "<math intent=':chemical-formula'><mn>2</mn><msup><mi>s</mi><mn>2</mn></msup>
        <menclose notation='box'><mrow><mo>↑</mo><mo>↓</mo></mrow></menclose></math>";
    test_braille("CMU", expr, "⠼⠃⠎⠆⠸⠅")?;
    let expr = "<math intent=':chemical-formula'><mn>2</mn><msup><mi>p</mi><mn>6</mn></msup>
        <menclose notation='box'><mrow><mo>↑</mo><mo>↓</mo></mrow></menclose><menclose notation='box'><mrow><mo>↑</mo>
        <mo>↓</mo></mrow></menclose><menclose notation='box'><mrow><mo>↑</mo><mo>↓</mo></mrow></menclose></math>";
    test_braille("CMU", expr, "⠼⠃⠏⠖⠸⠅⠸⠅⠸⠅")?;
    let expr = "<math intent=':chemical-formula'><mn>3</mn><msup><mi>s</mi><mn>2</mn></msup>
        <menclose notation='box'><mrow><mo>↑</mo><mo>↓</mo></mrow></menclose></math>";
    test_braille("CMU", expr, "⠼⠉⠎⠆⠸⠅")?;
    let expr = "<math intent=':chemical-formula'><mn>3</mn><msup><mi>p</mi><mn>6</mn></msup>
        <menclose notation='box'><mrow><mo>↑</mo><mo>↓</mo></mrow></menclose><menclose notation='box'><mrow><mo>↑</mo>
        <mo>↓</mo></mrow></menclose><menclose notation='box'><mrow><mo>↑</mo><mo>↓</mo></mrow></menclose></math>";
    test_braille("CMU", expr, "⠼⠉⠏⠖⠸⠅⠸⠅⠸⠅")?;
    let expr = "<math intent=':chemical-formula'><mn>4</mn><msup><mi>s</mi><mn>2</mn></msup>
        <menclose notation='box'><mrow><mo>↑</mo><mo>↓</mo></mrow></menclose></math>";
    test_braille("CMU", expr, "⠼⠙⠎⠆⠸⠅")?;
    let expr = "<math intent=':chemical-formula'><mn>3</mn><msup><mi>d</mi><mn>4</mn></msup>
        <menclose notation='box'><mo>↑</mo></menclose><menclose notation='box'><mo>↑</mo></menclose>
        <menclose notation='box'><mo>↑</mo></menclose><menclose notation='box'><mo>↑</mo></menclose>
        <menclose notation='box'><mspace width='1em'/></menclose></math>";
    test_braille("CMU", expr, "⠼⠉⠐⠙⠲⠸⠁⠸⠁⠸⠁⠸⠁⠸")?;
    return Ok(());
}

#[test]
fn chem_bonding_orbitals_11_1() -> Result<()> {
    // 11.1: bonding molecular orbitals, alone or with the superscript b
    let expr = "<math intent=':chemical-formula'><mi>σ</mi></math>";
    test_braille("CMU", expr, "⠈⠎")?;
    let expr = "<math intent=':chemical-formula'><mi>π</mi></math>";
    test_braille("CMU", expr, "⠈⠏")?;
    let expr = "<math intent=':chemical-formula'><msup><mi>σ</mi><mi>b</mi></msup></math>";
    test_braille("CMU", expr, "⠈⠎⠡⠃")?;
    let expr = "<math intent=':chemical-formula'><msup><mi>π</mi><mi>b</mi></msup></math>";
    test_braille("CMU", expr, "⠈⠏⠡⠃")?;
    return Ok(());
}

#[test]
fn chem_antibonding_orbitals_11_1() -> Result<()> {
    // 11.1: antibonding molecular orbitals. In chemistry, the asterisk has the superscript sign.
    let expr = "<math intent=':chemical-formula'><msup><mi>σ</mi><mo>*</mo></msup></math>";
    test_braille("CMU", expr, "⠈⠎⠡⠲")?;
    let expr = "<math intent=':chemical-formula'><msup><mi>π</mi><mo>*</mo></msup></math>";
    test_braille("CMU", expr, "⠈⠏⠡⠲")?;
    return Ok(());
}

#[test]
fn chem_linked_orbitals_11_2_1() -> Result<()> {
    // 11.2: π with subscript x and superscript b.
    // The print has a capital Π, but orbitals use lowercase Greek letters, as in the braille and section 11.1.
    let expr = "<math intent=':chemical-formula'><msubsup><mi>π</mi><mi>x</mi><mi>b</mi></msubsup></math>";
    test_braille("CMU", expr, "⠈⠏⠌⠭⠡⠃")?;
    return Ok(());
}

#[test]
fn chem_linked_orbitals_11_2_2() -> Result<()> {
    // 11.2: π* with subscript xy.
    // The print has a capital Π, but orbitals use lowercase Greek letters, as in the braille and section 11.1.
    let expr = "<math intent=':chemical-formula'><msubsup><mi>π</mi><mrow><mi>x</mi><mi>y</mi></mrow>
        <mo>*</mo></msubsup></math>";
    test_braille("CMU", expr, "⠈⠏⠌⠢⠭⠽⠔⠡⠲")?;
    return Ok(());
}

#[test]
fn chem_linked_orbitals_11_2_3() -> Result<()> {
    // 11.2: π* with subscript xz,yz. There is no blank before the comma.
    // The print has a capital Π, but orbitals use lowercase Greek letters, as in the braille and section 11.1.
    let expr = "<math intent=':chemical-formula'><msubsup><mi>π</mi><mrow><mi>x</mi><mi>z</mi><mo>,</mo><mi>y</mi>
        <mi>z</mi></mrow><mo>*</mo></msubsup></math>";
    test_braille("CMU", expr, "⠈⠏⠌⠢⠭⠵⠂⠽⠵⠔⠡⠲")?;
    return Ok(());
}

#[test]
fn chem_linked_orbitals_11_2_4() -> Result<()> {
    // 11.2: σ* with subscript x²-y²
    let expr = "<math intent=':chemical-formula'><msubsup><mi>σ</mi><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>-</mo>
        <msup><mi>y</mi><mn>2</mn></msup></mrow><mo>*</mo></msubsup></math>";
    test_braille("CMU", expr, "⠈⠎⠌⠢⠭⠡⠼⠃⠤⠽⠡⠼⠃⠔⠡⠲")?;
    return Ok(());
}

#[test]
fn chem_linked_orbitals_11_2_5() -> Result<()> {
    // 11.2: σ*2s. "2s" is on the baseline, both in print and in braille.
    let expr = "<math intent=':chemical-formula'><msup><mi>σ</mi><mo>*</mo></msup><mn>2</mn><mi>s</mi></math>";
    test_braille("CMU", expr, "⠈⠎⠡⠲⠼⠃⠎")?;
    return Ok(());
}

#[test]
fn chem_molecular_orbital_variants() -> Result<()> {
    // Not from the book: δ and φ orbitals are written like σ and π in 11.1 and 11.2. The "*" is often "∗" (U+2217),
    // and the subscript comes first no matter how the scripts are nested.
    for (letter, braille) in [("σ", "⠈⠎"), ("π", "⠈⠏"), ("δ", "⠈⠙"), ("φ", "⠈⠋")] {
        for star in ["*", "∗"] {
            let expr = format!("<math intent=':chemical-formula'><msup><mi>{letter}</mi><mo>{star}</mo></msup></math>");
            test_braille("CMU", &expr, &format!("{braille}⠡⠲"))?;
            let xy = "<mrow><mi>x</mi><mi>y</mi></mrow>";
            let expr = format!("<math intent=':chemical-formula'><msubsup><mi>{letter}</mi>{xy}<mo>{star}</mo></msubsup></math>");
            test_braille("CMU", &expr, &format!("{braille}⠌⠢⠭⠽⠔⠡⠲"))?;
            let expr = format!("<math intent=':chemical-formula'><msub><msup><mi>{letter}</mi><mo>{star}</mo></msup>{xy}</msub></math>");
            test_braille("CMU", &expr, &format!("{braille}⠌⠢⠭⠽⠔⠡⠲"))?;
        }
    }
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn chem_long_reaction_12_1_1_1() -> Result<()> {
    // 12.1.1: a reaction that is broken after the arrow and, if it is still too long, at the operators. The sign at a line break is repeated on the next line.
    let expr = "<math intent=':chemical-equation'><mn>2</mn><mi>Cr</mi><msub><mrow><mo>(</mo>
        <mi mathvariant='normal'>O</mi><mi mathvariant='normal'>H</mi><mo>)</mo></mrow><mn>3</mn></msub><mo>+</mo>
        <mn>4</mn><mi mathvariant='normal'>K</mi><mi mathvariant='normal'>O</mi><mi mathvariant='normal'>H</mi>
        <mo>+</mo><mn>3</mn><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><msub><mi mathvariant='normal'>O</mi>
        <mn>2</mn></msub><mo linebreak='newline' linebreakstyle='duplicate'>→</mo><mn>2</mn>
        <msub><mi mathvariant='normal'>K</mi><mn>2</mn></msub><mi>Cr</mi><msub><mi mathvariant='normal'>O</mi>
        <mn>4</mn></msub><mo>+</mo><mn>8</mn><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>O</mi></math>";
    let braille = book_braille(r#"
        ⠼⠃⠨⠉⠗⠣⠨⠕⠨⠓⠜⠒⠀⠖⠀⠼⠙⠨⠅⠨⠕⠨⠓⠀⠖⠀⠼⠉⠨⠓⠆⠨⠕⠆⠀⠒⠗
        ⠀⠀⠒⠗⠀⠼⠃⠨⠅⠆⠨⠉⠗⠨⠕⠲⠀⠖⠀⠼⠓⠨⠓⠆⠨⠕
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn chem_long_reaction_12_1_1_1_one_line() -> Result<()> {
    // Same example as chem_long_reaction_12_1_1_1, on one line.
    let expr = "<math intent=':chemical-equation'><mn>2</mn><mi>Cr</mi><msub><mrow><mo>(</mo>
        <mi mathvariant='normal'>O</mi><mi mathvariant='normal'>H</mi><mo>)</mo></mrow><mn>3</mn></msub><mo>+</mo>
        <mn>4</mn><mi mathvariant='normal'>K</mi><mi mathvariant='normal'>O</mi><mi mathvariant='normal'>H</mi>
        <mo>+</mo><mn>3</mn><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><msub><mi mathvariant='normal'>O</mi>
        <mn>2</mn></msub><mo>→</mo><mn>2</mn><msub><mi mathvariant='normal'>K</mi><mn>2</mn></msub><mi>Cr</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>+</mo><mn>8</mn><msub><mi mathvariant='normal'>H</mi>
        <mn>2</mn></msub><mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠼⠃⠨⠉⠗⠣⠨⠕⠨⠓⠜⠒⠀⠖⠀⠼⠙⠨⠅⠨⠕⠨⠓⠀⠖⠀⠼⠉⠨⠓⠆⠨⠕⠆⠀⠒⠗⠀⠼⠃⠨⠅⠆⠨⠉⠗⠨⠕⠲⠀⠖⠀⠼⠓⠨⠓⠆⠨⠕")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn chem_long_reaction_12_1_1_2() -> Result<()> {
    // 12.1.1: a reaction that is broken after the arrow and, if it is still too long, at the operators. The sign at a line break is repeated on the next line.
    let expr = "<math intent=':chemical-equation'><mn>10</mn><mi mathvariant='normal'>H</mi>
        <mi mathvariant='normal'>N</mi><msub><mi mathvariant='normal'>O</mi><mn>3</mn></msub><mo>+</mo>
        <msub><mi mathvariant='normal'>I</mi><mn>2</mn></msub><mo linebreak='newline' linebreakstyle='duplicate'>→</mo>
        <mn>2</mn><mi mathvariant='normal'>H</mi><mi mathvariant='normal'>I</mi><msub><mi mathvariant='normal'>O</mi>
        <mn>3</mn></msub><mo>+</mo><mn>4</mn><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>O</mi><mo linebreak='newline' linebreakstyle='duplicate'>+</mo><mn>10</mn>
        <mi mathvariant='normal'>N</mi><msub><mi mathvariant='normal'>O</mi><mn>2</mn></msub></math>";
    let braille = book_braille(r#"
        ⠼⠁⠚⠨⠓⠨⠝⠨⠕⠒⠀⠖⠀⠨⠊⠆⠀⠒⠗
        ⠀⠀⠒⠗⠀⠼⠃⠨⠓⠨⠊⠨⠕⠒⠀⠖⠀⠼⠙⠨⠓⠆⠨⠕⠀⠖
        ⠀⠀⠖⠀⠼⠁⠚⠨⠝⠨⠕⠆
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn chem_long_reaction_12_1_1_2_one_line() -> Result<()> {
    // Same example as chem_long_reaction_12_1_1_2, on one line.
    let expr = "<math intent=':chemical-equation'><mn>10</mn><mi mathvariant='normal'>H</mi>
        <mi mathvariant='normal'>N</mi><msub><mi mathvariant='normal'>O</mi><mn>3</mn></msub><mo>+</mo>
        <msub><mi mathvariant='normal'>I</mi><mn>2</mn></msub><mo>→</mo><mn>2</mn><mi mathvariant='normal'>H</mi>
        <mi mathvariant='normal'>I</mi><msub><mi mathvariant='normal'>O</mi><mn>3</mn></msub><mo>+</mo><mn>4</mn>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>O</mi><mo>+</mo><mn>10</mn>
        <mi mathvariant='normal'>N</mi><msub><mi mathvariant='normal'>O</mi><mn>2</mn></msub></math>";
    test_braille("CMU", expr, "⠼⠁⠚⠨⠓⠨⠝⠨⠕⠒⠀⠖⠀⠨⠊⠆⠀⠒⠗⠀⠼⠃⠨⠓⠨⠊⠨⠕⠒⠀⠖⠀⠼⠙⠨⠓⠆⠨⠕⠀⠖⠀⠼⠁⠚⠨⠝⠨⠕⠆")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn chem_long_reaction_12_1_1_3() -> Result<()> {
    // 12.1.1: a reaction that is broken after the arrow and, if it is still too long, at the operators. As in the book, H₂O has no coefficient. The sign at a line break is repeated on the next line.
    let expr = "<math intent=':chemical-equation'><mn>10</mn><mi>Fe</mi><mi mathvariant='normal'>S</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>+</mo><mn>2</mn><mi mathvariant='normal'>K</mi>
        <mi>Mn</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub>
        <mo linebreak='newline' linebreakstyle='duplicate'>+</mo><mn>8</mn><msub><mi mathvariant='normal'>H</mi>
        <mn>2</mn></msub><mi mathvariant='normal'>S</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub>
        <mo linebreak='newline' linebreakstyle='duplicate'>→</mo><mn>5</mn><msub><mi>Fe</mi><mn>2</mn></msub>
        <msub><mrow><mo>(</mo><mi mathvariant='normal'>S</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub>
        <mo>)</mo></mrow><mn>3</mn></msub><mo linebreak='newline' linebreakstyle='duplicate'>+</mo><mn>2</mn><mi>Mn</mi>
        <mi mathvariant='normal'>S</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>+</mo>
        <msub><mi mathvariant='normal'>K</mi><mn>2</mn></msub><mi mathvariant='normal'>S</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo linebreak='newline' linebreakstyle='duplicate'>+</mo>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>O</mi></math>";
    let braille = book_braille(r#"
        ⠼⠁⠚⠨⠋⠑⠨⠎⠨⠕⠲⠀⠖⠀⠼⠃⠨⠅⠨⠍⠝⠨⠕⠲⠀⠖
        ⠖⠀⠼⠓⠨⠓⠆⠨⠎⠨⠕⠲⠀⠒⠗
        ⠀⠀⠒⠗⠀⠼⠑⠨⠋⠑⠆⠣⠨⠎⠨⠕⠲⠜⠒⠀⠖
        ⠀⠀⠖⠀⠼⠃⠨⠍⠝⠨⠎⠨⠕⠲⠀⠖⠀⠨⠅⠆⠨⠎⠨⠕⠲⠀⠖
        ⠀⠀⠖⠀⠨⠓⠆⠨⠕
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn chem_long_reaction_12_1_1_3_one_line() -> Result<()> {
    // Same example as chem_long_reaction_12_1_1_3, on one line.
    let expr = "<math intent=':chemical-equation'><mn>10</mn><mi>Fe</mi><mi mathvariant='normal'>S</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>+</mo><mn>2</mn><mi mathvariant='normal'>K</mi>
        <mi>Mn</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>+</mo><mn>8</mn>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>S</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>→</mo><mn>5</mn><msub><mi>Fe</mi><mn>2</mn></msub>
        <msub><mrow><mo>(</mo><mi mathvariant='normal'>S</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub>
        <mo>)</mo></mrow><mn>3</mn></msub><mo>+</mo><mn>2</mn><mi>Mn</mi><mi mathvariant='normal'>S</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>+</mo><msub><mi mathvariant='normal'>K</mi>
        <mn>2</mn></msub><mi mathvariant='normal'>S</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>+</mo>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠼⠁⠚⠨⠋⠑⠨⠎⠨⠕⠲⠀⠖⠀⠼⠃⠨⠅⠨⠍⠝⠨⠕⠲⠀⠖⠀⠼⠓⠨⠓⠆⠨⠎⠨⠕⠲⠀⠒⠗⠀⠼⠑⠨⠋⠑⠆⠣⠨⠎⠨⠕⠲⠜⠒⠀⠖⠀⠼⠃⠨⠍⠝⠨⠎⠨⠕⠲⠀⠖⠀⠨⠅⠆⠨⠎⠨⠕⠲⠀⠖⠀⠨⠓⠆⠨⠕")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn chem_long_reaction_12_1_1_4() -> Result<()> {
    // 12.1.1: a reaction that is broken after the arrow and, if it is still too long, at the operators. The sign at a line break is repeated on the next line.
    let expr = "<math intent=':chemical-equation'><msub><mi mathvariant='normal'>K</mi><mn>2</mn></msub>
        <msub><mi>Cr</mi><mn>2</mn></msub><msub><mi mathvariant='normal'>O</mi><mn>7</mn></msub><mo>+</mo><mn>6</mn>
        <mi mathvariant='normal'>H</mi><mi mathvariant='normal'>I</mi><mo>+</mo><mn>4</mn>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>S</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo linebreak='newline' linebreakstyle='duplicate'>→</mo>
        <msub><mi mathvariant='normal'>K</mi><mn>2</mn></msub><mi mathvariant='normal'>S</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>+</mo><msub><mi>Cr</mi><mn>2</mn></msub>
        <msub><mrow><mo>(</mo><mi mathvariant='normal'>S</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub>
        <mo>)</mo></mrow><mn>3</mn></msub><mo linebreak='newline' linebreakstyle='duplicate'>+</mo><mn>3</mn>
        <msub><mi mathvariant='normal'>I</mi><mn>2</mn></msub><mo>+</mo><mn>7</mn><msub><mi mathvariant='normal'>H</mi>
        <mn>2</mn></msub><mi mathvariant='normal'>O</mi></math>";
    let braille = book_braille(r#"
        ⠨⠅⠆⠨⠉⠗⠆⠨⠕⠶⠀⠖⠀⠼⠋⠨⠓⠨⠊⠀⠖⠀⠼⠙⠨⠓⠆⠨⠎⠨⠕⠲⠀⠒⠗
        ⠀⠀⠒⠗⠀⠨⠅⠆⠨⠎⠨⠕⠲⠀⠖⠀⠨⠉⠗⠆⠣⠨⠎⠨⠕⠲⠜⠒⠀⠖
        ⠀⠀⠖⠀⠼⠉⠨⠊⠆⠀⠖⠀⠼⠛⠨⠓⠆⠨⠕
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn chem_long_reaction_12_1_1_4_one_line() -> Result<()> {
    // Same example as chem_long_reaction_12_1_1_4, on one line.
    let expr = "<math intent=':chemical-equation'><msub><mi mathvariant='normal'>K</mi><mn>2</mn></msub>
        <msub><mi>Cr</mi><mn>2</mn></msub><msub><mi mathvariant='normal'>O</mi><mn>7</mn></msub><mo>+</mo><mn>6</mn>
        <mi mathvariant='normal'>H</mi><mi mathvariant='normal'>I</mi><mo>+</mo><mn>4</mn>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>S</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>→</mo><msub><mi mathvariant='normal'>K</mi>
        <mn>2</mn></msub><mi mathvariant='normal'>S</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>+</mo>
        <msub><mi>Cr</mi><mn>2</mn></msub><msub><mrow><mo>(</mo><mi mathvariant='normal'>S</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>)</mo></mrow><mn>3</mn></msub><mo>+</mo><mn>3</mn>
        <msub><mi mathvariant='normal'>I</mi><mn>2</mn></msub><mo>+</mo><mn>7</mn><msub><mi mathvariant='normal'>H</mi>
        <mn>2</mn></msub><mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠨⠅⠆⠨⠉⠗⠆⠨⠕⠶⠀⠖⠀⠼⠋⠨⠓⠨⠊⠀⠖⠀⠼⠙⠨⠓⠆⠨⠎⠨⠕⠲⠀⠒⠗⠀⠨⠅⠆⠨⠎⠨⠕⠲⠀⠖⠀⠨⠉⠗⠆⠣⠨⠎⠨⠕⠲⠜⠒⠀⠖⠀⠼⠉⠨⠊⠆⠀⠖⠀⠼⠛⠨⠓⠆⠨⠕")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn chem_long_reaction_12_1_1_5() -> Result<()> {
    // 12.1.1: a reaction that is broken after the arrow and, if it is still too long, at the operators. The sign at a line break is repeated on the next line.
    let expr = "<math intent=':chemical-equation'><mn>3</mn><mi>Cu</mi><mo>+</mo><mn>8</mn>
        <mi mathvariant='normal'>H</mi><mi mathvariant='normal'>N</mi><msub><mi mathvariant='normal'>O</mi>
        <mn>3</mn></msub><mo linebreak='newline' linebreakstyle='duplicate'>→</mo><mn>3</mn><mi>Cu</mi>
        <msub><mrow><mo>(</mo><mi mathvariant='normal'>N</mi><msub><mi mathvariant='normal'>O</mi><mn>3</mn></msub>
        <mo>)</mo></mrow><mn>2</mn></msub><mo>+</mo><mn>2</mn><mi mathvariant='normal'>N</mi>
        <mi mathvariant='normal'>O</mi><mo linebreak='newline' linebreakstyle='duplicate'>+</mo><mn>4</mn>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>O</mi></math>";
    let braille = book_braille(r#"
        ⠼⠉⠨⠉⠥⠀⠖⠀⠼⠓⠨⠓⠨⠝⠨⠕⠒⠀⠒⠗
        ⠀⠀⠒⠗⠀⠼⠉⠨⠉⠥⠣⠨⠝⠨⠕⠒⠜⠆⠀⠖⠀⠼⠃⠨⠝⠨⠕⠀⠖
        ⠀⠀⠖⠀⠼⠙⠨⠓⠆⠨⠕
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn chem_long_reaction_12_1_1_5_one_line() -> Result<()> {
    // Same example as chem_long_reaction_12_1_1_5, on one line.
    let expr = "<math intent=':chemical-equation'><mn>3</mn><mi>Cu</mi><mo>+</mo><mn>8</mn>
        <mi mathvariant='normal'>H</mi><mi mathvariant='normal'>N</mi><msub><mi mathvariant='normal'>O</mi>
        <mn>3</mn></msub><mo>→</mo><mn>3</mn><mi>Cu</mi><msub><mrow><mo>(</mo><mi mathvariant='normal'>N</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>3</mn></msub><mo>)</mo></mrow><mn>2</mn></msub><mo>+</mo><mn>2</mn>
        <mi mathvariant='normal'>N</mi><mi mathvariant='normal'>O</mi><mo>+</mo><mn>4</mn>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠼⠉⠨⠉⠥⠀⠖⠀⠼⠓⠨⠓⠨⠝⠨⠕⠒⠀⠒⠗⠀⠼⠉⠨⠉⠥⠣⠨⠝⠨⠕⠒⠜⠆⠀⠖⠀⠼⠃⠨⠝⠨⠕⠀⠖⠀⠼⠙⠨⠓⠆⠨⠕")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn chem_long_reaction_12_1_1_6() -> Result<()> {
    // 12.1.1: a reaction that is broken after the arrow and, if it is still too long, at the operators. The sign at a line break is repeated on the next line.
    let expr = "<math intent=':chemical-equation'><mi>Cu</mi><mi mathvariant='normal'>S</mi><mo>+</mo><mn>4</mn>
        <mi mathvariant='normal'>H</mi><mi mathvariant='normal'>N</mi><msub><mi mathvariant='normal'>O</mi>
        <mn>3</mn></msub><mo linebreak='newline' linebreakstyle='duplicate'>→</mo><mi mathvariant='normal'>S</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>2</mn></msub><mo>+</mo><mi>Cu</mi><msub><mrow><mo>(</mo>
        <mi mathvariant='normal'>N</mi><msub><mi mathvariant='normal'>O</mi><mn>3</mn></msub><mo>)</mo></mrow>
        <mn>2</mn></msub><mo>+</mo><mn>2</mn><mi mathvariant='normal'>N</mi><mi mathvariant='normal'>O</mi>
        <mo linebreak='newline' linebreakstyle='duplicate'>+</mo><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>O</mi></math>";
    let braille = book_braille(r#"
        ⠨⠉⠥⠨⠎⠀⠖⠀⠼⠙⠨⠓⠨⠝⠨⠕⠒⠀⠒⠗
        ⠀⠀⠒⠗⠀⠨⠎⠨⠕⠆⠀⠖⠀⠨⠉⠥⠣⠨⠝⠨⠕⠒⠜⠆⠀⠖⠀⠼⠃⠨⠝⠨⠕⠀⠖
        ⠀⠀⠖⠀⠨⠓⠆⠨⠕
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn chem_long_reaction_12_1_1_6_one_line() -> Result<()> {
    // Same example as chem_long_reaction_12_1_1_6, on one line.
    let expr = "<math intent=':chemical-equation'><mi>Cu</mi><mi mathvariant='normal'>S</mi><mo>+</mo><mn>4</mn>
        <mi mathvariant='normal'>H</mi><mi mathvariant='normal'>N</mi><msub><mi mathvariant='normal'>O</mi>
        <mn>3</mn></msub><mo>→</mo><mi mathvariant='normal'>S</mi><msub><mi mathvariant='normal'>O</mi><mn>2</mn></msub>
        <mo>+</mo><mi>Cu</mi><msub><mrow><mo>(</mo><mi mathvariant='normal'>N</mi><msub><mi mathvariant='normal'>O</mi>
        <mn>3</mn></msub><mo>)</mo></mrow><mn>2</mn></msub><mo>+</mo><mn>2</mn><mi mathvariant='normal'>N</mi>
        <mi mathvariant='normal'>O</mi><mo>+</mo><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠨⠉⠥⠨⠎⠀⠖⠀⠼⠙⠨⠓⠨⠝⠨⠕⠒⠀⠒⠗⠀⠨⠎⠨⠕⠆⠀⠖⠀⠨⠉⠥⠣⠨⠝⠨⠕⠒⠜⠆⠀⠖⠀⠼⠃⠨⠝⠨⠕⠀⠖⠀⠨⠓⠆⠨⠕")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn chem_long_reaction_12_1_1_7() -> Result<()> {
    // 12.1.1: a reaction that is broken after the arrow and, if it is still too long, at the operators. The sign at a line break is repeated on the next line.
    let expr = "<math intent=':chemical-equation'><mn>2</mn><mi>Cr</mi><msub><mi mathvariant='normal'>I</mi>
        <mn>3</mn></msub><mo>+</mo><mn>64</mn><mi mathvariant='normal'>K</mi><mi mathvariant='normal'>O</mi>
        <mi mathvariant='normal'>H</mi><mo>+</mo><mn>27</mn><msub><mi>Cl</mi><mn>2</mn></msub>
        <mo linebreak='newline' linebreakstyle='duplicate'>→</mo><mn>2</mn><msub><mi mathvariant='normal'>K</mi>
        <mn>2</mn></msub><mi>Cr</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>+</mo><mn>6</mn>
        <mi mathvariant='normal'>K</mi><mi mathvariant='normal'>I</mi><msub><mi mathvariant='normal'>O</mi>
        <mn>4</mn></msub><mo linebreak='newline' linebreakstyle='duplicate'>+</mo><mn>54</mn>
        <mi mathvariant='normal'>K</mi><mi>Cl</mi><mo>+</mo><mn>32</mn><msub><mi mathvariant='normal'>H</mi>
        <mn>2</mn></msub><mi mathvariant='normal'>O</mi></math>";
    let braille = book_braille(r#"
        ⠼⠃⠨⠉⠗⠨⠊⠒⠀⠖⠀⠼⠋⠙⠨⠅⠨⠕⠨⠓⠀⠖⠀⠼⠃⠛⠨⠉⠇⠆⠀⠒⠗
        ⠀⠀⠒⠗⠀⠼⠃⠨⠅⠆⠨⠉⠗⠨⠕⠲⠀⠖⠀⠼⠋⠨⠅⠨⠊⠨⠕⠲⠀⠖
        ⠀⠀⠖⠀⠼⠑⠙⠨⠅⠨⠉⠇⠀⠖⠀⠼⠉⠃⠨⠓⠆⠨⠕
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn chem_long_reaction_12_1_1_7_one_line() -> Result<()> {
    // Same example as chem_long_reaction_12_1_1_7, on one line.
    let expr = "<math intent=':chemical-equation'><mn>2</mn><mi>Cr</mi><msub><mi mathvariant='normal'>I</mi>
        <mn>3</mn></msub><mo>+</mo><mn>64</mn><mi mathvariant='normal'>K</mi><mi mathvariant='normal'>O</mi>
        <mi mathvariant='normal'>H</mi><mo>+</mo><mn>27</mn><msub><mi>Cl</mi><mn>2</mn></msub><mo>→</mo><mn>2</mn>
        <msub><mi mathvariant='normal'>K</mi><mn>2</mn></msub><mi>Cr</mi><msub><mi mathvariant='normal'>O</mi>
        <mn>4</mn></msub><mo>+</mo><mn>6</mn><mi mathvariant='normal'>K</mi><mi mathvariant='normal'>I</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>+</mo><mn>54</mn><mi mathvariant='normal'>K</mi>
        <mi>Cl</mi><mo>+</mo><mn>32</mn><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠼⠃⠨⠉⠗⠨⠊⠒⠀⠖⠀⠼⠋⠙⠨⠅⠨⠕⠨⠓⠀⠖⠀⠼⠃⠛⠨⠉⠇⠆⠀⠒⠗⠀⠼⠃⠨⠅⠆⠨⠉⠗⠨⠕⠲⠀⠖⠀⠼⠋⠨⠅⠨⠊⠨⠕⠲⠀⠖⠀⠼⠑⠙⠨⠅⠨⠉⠇⠀⠖⠀⠼⠉⠃⠨⠓⠆⠨⠕")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn chem_long_reaction_12_1_2_1() -> Result<()> {
    // 12.1.2: H₂SO₄ → H₂S₂O₃ with -O²⁻ over the arrow and +S²⁻ under it. After the line break, the arrow is repeated without them.
    let expr = "<math intent=':chemical-equation'><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>S</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub>
        <munderover><mo linebreak='newline' linebreakstyle='duplicate'>→</mo><mrow><mo>+</mo>
        <msup><mi mathvariant='normal'>S</mi><mrow><mn>2</mn><mo>-</mo></mrow></msup></mrow><mrow><mo>-</mo>
        <msup><mi mathvariant='normal'>O</mi><mrow><mn>2</mn><mo>-</mo></mrow></msup></mrow></munderover>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><msub><mi mathvariant='normal'>S</mi><mn>2</mn></msub>
        <msub><mi mathvariant='normal'>O</mi><mn>3</mn></msub></math>";
    let braille = book_braille(r#"
        ⠨⠓⠆⠨⠎⠨⠕⠲⠀⠒⠤⠨⠕⠡⠼⠃⠤⠐⠒⠖⠨⠎⠡⠼⠃⠤⠐⠒⠗
        ⠀⠀⠒⠗⠀⠨⠓⠆⠨⠎⠆⠨⠕⠒
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn chem_long_reaction_12_1_2_1_one_line() -> Result<()> {
    // Same example as chem_long_reaction_12_1_2_1, on one line.
    let expr = "<math intent=':chemical-equation'><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>S</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><munderover><mo>→</mo>
        <mrow><mo>+</mo><msup><mi mathvariant='normal'>S</mi><mrow><mn>2</mn><mo>-</mo></mrow></msup></mrow>
        <mrow><mo>-</mo><msup><mi mathvariant='normal'>O</mi><mrow><mn>2</mn>
        <mo>-</mo></mrow></msup></mrow></munderover><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <msub><mi mathvariant='normal'>S</mi><mn>2</mn></msub><msub><mi mathvariant='normal'>O</mi>
        <mn>3</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠓⠆⠨⠎⠨⠕⠲⠀⠒⠤⠨⠕⠡⠼⠃⠤⠐⠒⠖⠨⠎⠡⠼⠃⠤⠐⠒⠗⠀⠨⠓⠆⠨⠎⠆⠨⠕⠒")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn chem_long_reaction_12_1_2_2() -> Result<()> {
    // 12.1.2: elimination and addition. The arrow with its words does not fit on the first line, so it is on a line of its own, with the plain arrow before and after it.
    let expr = "<math intent=':chemical-equation'><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi>
        <mn>3</mn></msub><mo>-</mo><mi mathvariant='normal'>C</mi><mi mathvariant='normal'>H</mi>
        <mi mathvariant='normal'>O</mi><mi mathvariant='normal'>H</mi><mo>-</mo><mi mathvariant='normal'>C</mi>
        <msub><mi mathvariant='normal'>H</mi><mn>3</mn></msub>
        <munderover><mo linebreak='newline' linebreakstyle='duplicate'>↔</mo><mtext>adición</mtext>
        <mtext>eliminación</mtext></munderover><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi>
        <mn>3</mn></msub><mo>-</mo><mi mathvariant='normal'>C</mi><mi mathvariant='normal'>H</mi><mo>=</mo>
        <mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mo linebreak='newline' linebreakstyle='duplicate'>+</mo><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>O</mi></math>";
    let braille = book_braille(r#"
        ⠨⠉⠨⠓⠒⠐⠂⠨⠉⠨⠓⠨⠕⠨⠓⠐⠂⠨⠉⠨⠓⠒⠀⠺⠒⠗
        ⠀⠀⠺⠒⠑⠇⠊⠍⠊⠝⠁⠉⠊⠬⠝⠐⠒⠁⠙⠊⠉⠊⠬⠝⠐⠒⠗
        ⠀⠀⠺⠒⠗⠀⠨⠉⠨⠓⠒⠐⠂⠨⠉⠨⠓⠰⠆⠨⠉⠨⠓⠆⠀⠖
        ⠀⠀⠖⠀⠨⠓⠆⠨⠕
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn chem_long_reaction_12_1_2_2_one_line() -> Result<()> {
    // Same example as chem_long_reaction_12_1_2_2, on one line.
    let expr = "<math intent=':chemical-equation'><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi>
        <mn>3</mn></msub><mo>-</mo><mi mathvariant='normal'>C</mi><mi mathvariant='normal'>H</mi>
        <mi mathvariant='normal'>O</mi><mi mathvariant='normal'>H</mi><mo>-</mo><mi mathvariant='normal'>C</mi>
        <msub><mi mathvariant='normal'>H</mi><mn>3</mn></msub><munderover><mo>↔</mo><mtext>adición</mtext>
        <mtext>eliminación</mtext></munderover><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi>
        <mn>3</mn></msub><mo>-</mo><mi mathvariant='normal'>C</mi><mi mathvariant='normal'>H</mi><mo>=</mo>
        <mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mo>+</mo>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠓⠒⠐⠂⠨⠉⠨⠓⠨⠕⠨⠓⠐⠂⠨⠉⠨⠓⠒⠀⠺⠒⠑⠇⠊⠍⠊⠝⠁⠉⠊⠬⠝⠐⠒⠁⠙⠊⠉⠊⠬⠝⠐⠒⠗⠀⠨⠉⠨⠓⠒⠐⠂⠨⠉⠨⠓⠰⠆⠨⠉⠨⠓⠆⠀⠖⠀⠨⠓⠆⠨⠕")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn chem_hyphen_formula_12_2_1() -> Result<()> {
    // 12.2: the formula of vesuvianite. The chemical hyphen (⠿) ends the line and is repeated on the next one.
    let expr = "<math intent=':chemical-formula'><msub><mi>Ca</mi><mn>19</mn></msub><mi>Fe</mi><msub><mrow><mo>(</mo>
        <mi>Mg</mi><mo>,</mo><mi>Al</mi><mo>)</mo></mrow><mn>8</mn></msub><msub><mi>Al</mi><mn>4</mn></msub>
        <msub><mrow><mo>(</mo><mi>Si</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>)</mo></mrow>
        <mn>10</mn></msub><msub><mrow><mo>(</mo><msub><mi>Si</mi><mn>2</mn></msub><msub><mi mathvariant='normal'>O</mi>
        <mn>7</mn></msub><mo>)</mo></mrow><mn>4</mn></msub><msub><mrow><mo>(</mo><mi mathvariant='normal'>O</mi>
        <mi mathvariant='normal'>H</mi><mo>)</mo></mrow><mn>10</mn></msub></math>";
    let braille = book_braille(r#"
        ⠨⠉⠁⠂⠔⠨⠋⠑⠣⠨⠍⠛⠀⠂
        ⠨⠁⠇⠜⠦⠨⠁⠇⠲⠣⠨⠎⠊⠨⠕⠲⠜⠂⠴⠿
        ⠀⠀⠿⠣⠨⠎⠊⠆⠨⠕⠶⠜⠲⠣⠨⠕⠨⠓⠜⠂⠴
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn chem_hyphen_formula_12_2_1_one_line() -> Result<()> {
    // Same example as chem_hyphen_formula_12_2_1, on one line.
    let expr = "<math intent=':chemical-formula'><msub><mi>Ca</mi><mn>19</mn></msub><mi>Fe</mi><msub><mrow><mo>(</mo>
        <mi>Mg</mi><mo>,</mo><mi>Al</mi><mo>)</mo></mrow><mn>8</mn></msub><msub><mi>Al</mi><mn>4</mn></msub>
        <msub><mrow><mo>(</mo><mi>Si</mi><msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub><mo>)</mo></mrow>
        <mn>10</mn></msub><msub><mrow><mo>(</mo><msub><mi>Si</mi><mn>2</mn></msub><msub><mi mathvariant='normal'>O</mi>
        <mn>7</mn></msub><mo>)</mo></mrow><mn>4</mn></msub><msub><mrow><mo>(</mo><mi mathvariant='normal'>O</mi>
        <mi mathvariant='normal'>H</mi><mo>)</mo></mrow><mn>10</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠁⠂⠔⠨⠋⠑⠣⠨⠍⠛⠀⠂⠨⠁⠇⠜⠦⠨⠁⠇⠲⠣⠨⠎⠊⠨⠕⠲⠜⠂⠴⠣⠨⠎⠊⠆⠨⠕⠶⠜⠲⠣⠨⠕⠨⠓⠜⠂⠴")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn chem_hyphen_arrow_12_2_2() -> Result<()> {
    // 12.2: a reaction with text over and under the arrow, which is broken between the two. The chemical hyphen (⠿) ends the line and is repeated on the next one.
    let expr = "<math intent=':chemical-equation'><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi>
        <mn>3</mn></msub><mo>-</mo><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mo>-</mo><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>O</mi><mi mathvariant='normal'>H</mi><munderover><mo>→</mo><mrow><mn>60</mn><mo>-</mo>
        <mn>70</mn><mo>°</mo><mi mathvariant='normal'>C</mi></mrow><mrow><msub><mi>Cr</mi><mn>2</mn></msub>
        <msub><mi mathvariant='normal'>O</mi><mn>7</mn></msub><msub><mi>Na</mi><mn>2</mn></msub><mo>+</mo>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>S</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub></mrow></munderover><mi mathvariant='normal'>C</mi>
        <msub><mi mathvariant='normal'>H</mi><mn>3</mn></msub><mo>-</mo><mi mathvariant='normal'>C</mi>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mo>-</mo><mi mathvariant='normal'>C</mi>
        <mi mathvariant='normal'>H</mi><mi mathvariant='normal'>H</mi><mi mathvariant='normal'>O</mi></math>";
    let braille = book_braille(r#"
        ⠨⠉⠨⠓⠒⠐⠂⠨⠉⠨⠓⠆⠐⠂⠨⠉⠨⠓⠆⠨⠕⠨⠓⠀⠒⠗
        ⠀⠀⠒⠨⠉⠗⠆⠨⠕⠶⠨⠝⠁⠆⠀⠖⠀⠨⠓⠆⠨⠎⠨⠕⠲⠐⠒⠿
        ⠀⠀⠿⠒⠼⠋⠚⠤⠼⠛⠚⠴⠨⠉⠐⠒⠗
        ⠀⠀⠒⠗⠀⠨⠉⠨⠓⠒⠐⠂⠨⠉⠨⠓⠆⠐⠂⠨⠉⠨⠓⠨⠓⠨⠕
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn chem_hyphen_arrow_12_2_2_one_line() -> Result<()> {
    // Same example as chem_hyphen_arrow_12_2_2, on one line.
    let expr = "<math intent=':chemical-equation'><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi>
        <mn>3</mn></msub><mo>-</mo><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mo>-</mo><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mi mathvariant='normal'>O</mi><mi mathvariant='normal'>H</mi><munderover><mo>→</mo><mrow><mn>60</mn><mo>-</mo>
        <mn>70</mn><mo>°</mo><mi mathvariant='normal'>C</mi></mrow><mrow><msub><mi>Cr</mi><mn>2</mn></msub>
        <msub><mi mathvariant='normal'>O</mi><mn>7</mn></msub><msub><mi>Na</mi><mn>2</mn></msub><mo>+</mo>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>S</mi>
        <msub><mi mathvariant='normal'>O</mi><mn>4</mn></msub></mrow></munderover><mi mathvariant='normal'>C</mi>
        <msub><mi mathvariant='normal'>H</mi><mn>3</mn></msub><mo>-</mo><mi mathvariant='normal'>C</mi>
        <msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mo>-</mo><mi mathvariant='normal'>C</mi>
        <mi mathvariant='normal'>H</mi><mi mathvariant='normal'>H</mi><mi mathvariant='normal'>O</mi></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠓⠒⠐⠂⠨⠉⠨⠓⠆⠐⠂⠨⠉⠨⠓⠆⠨⠕⠨⠓⠀⠒⠨⠉⠗⠆⠨⠕⠶⠨⠝⠁⠆⠀⠖⠀⠨⠓⠆⠨⠎⠨⠕⠲⠐⠒⠼⠋⠚⠤⠼⠛⠚⠴⠨⠉⠐⠒⠗⠀⠨⠉⠨⠓⠒⠐⠂⠨⠉⠨⠓⠆⠐⠂⠨⠉⠨⠓⠨⠓⠨⠕")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn chem_hyphen_bond_12_2_3() -> Result<()> {
    // 12.2: a chain that is broken at a bond, which is also repeated. The chemical hyphen (⠿) ends the line and is repeated on the next one.
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi>
        <mn>3</mn></msub><mo>-</mo><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mo>-</mo><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mo>-</mo>
        <mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mo>-</mo>
        <mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mo>-</mo>
        <mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mo>-</mo>
        <mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>3</mn></msub></math>";
    let braille = book_braille(r#"
        ⠨⠉⠨⠓⠒⠐⠂⠨⠉⠨⠓⠆⠐⠂⠨⠉⠨⠓⠆⠐⠂⠨⠉⠨⠓⠆⠐⠂⠿
        ⠀⠀⠿⠐⠂⠨⠉⠨⠓⠆⠐⠂⠨⠉⠨⠓⠆⠐⠂⠨⠉⠨⠓⠒
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn chem_hyphen_bond_12_2_3_one_line() -> Result<()> {
    // Same example as chem_hyphen_bond_12_2_3, on one line.
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi>
        <mn>3</mn></msub><mo>-</mo><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mo>-</mo><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mo>-</mo>
        <mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mo>-</mo>
        <mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mo>-</mo>
        <mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mo>-</mo>
        <mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>3</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠓⠒⠐⠂⠨⠉⠨⠓⠆⠐⠂⠨⠉⠨⠓⠆⠐⠂⠨⠉⠨⠓⠆⠐⠂⠨⠉⠨⠓⠆⠐⠂⠨⠉⠨⠓⠆⠐⠂⠨⠉⠨⠓⠒")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn chem_hyphen_configuration_12_2_4() -> Result<()> {
    // 12.2: the electron configuration of rubidium, broken at a space. The chemical hyphen (⠿) ends the line and is repeated on the next one.
    let expr = "<math intent=':chemical-formula'><mn>1</mn><msup><mi>s</mi><mn>2</mn></msup><mo>&#xA0;</mo><mn>2</mn>
        <msup><mi>s</mi><mn>2</mn></msup><mo>&#xA0;</mo><mn>2</mn><msup><mi>p</mi><mn>6</mn></msup><mo>&#xA0;</mo>
        <mn>3</mn><msup><mi>s</mi><mn>2</mn></msup><mo>&#xA0;</mo><mn>3</mn><msup><mi>p</mi><mn>6</mn></msup>
        <mo>&#xA0;</mo><mn>4</mn><msup><mi>s</mi><mn>2</mn></msup><mo>&#xA0;</mo><mn>3</mn><msup><mi>d</mi>
        <mn>10</mn></msup><mo>&#xA0;</mo><mn>4</mn><msup><mi>p</mi><mn>6</mn></msup><mo>&#xA0;</mo><mn>5</mn>
        <msup><mi>s</mi><mn>1</mn></msup></math>";
    let braille = book_braille(r#"
        ⠼⠁⠎⠆⠀⠼⠃⠎⠆⠀⠼⠃⠏⠖⠀⠼⠉⠎⠆⠀⠼⠉⠏⠖⠀⠼⠙⠎⠆⠀⠼⠉⠐⠙⠂⠴⠿
        ⠀⠀⠿⠼⠙⠏⠖⠀⠼⠑⠎⠂
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn chem_hyphen_configuration_12_2_4_one_line() -> Result<()> {
    // Same example as chem_hyphen_configuration_12_2_4, on one line.
    let expr = "<math intent=':chemical-formula'><mn>1</mn><msup><mi>s</mi><mn>2</mn></msup><mo>&#xA0;</mo><mn>2</mn>
        <msup><mi>s</mi><mn>2</mn></msup><mo>&#xA0;</mo><mn>2</mn><msup><mi>p</mi><mn>6</mn></msup><mo>&#xA0;</mo>
        <mn>3</mn><msup><mi>s</mi><mn>2</mn></msup><mo>&#xA0;</mo><mn>3</mn><msup><mi>p</mi><mn>6</mn></msup>
        <mo>&#xA0;</mo><mn>4</mn><msup><mi>s</mi><mn>2</mn></msup><mo>&#xA0;</mo><mn>3</mn><msup><mi>d</mi>
        <mn>10</mn></msup><mo>&#xA0;</mo><mn>4</mn><msup><mi>p</mi><mn>6</mn></msup><mo>&#xA0;</mo><mn>5</mn>
        <msup><mi>s</mi><mn>1</mn></msup></math>";
    test_braille("CMU", expr, "⠼⠁⠎⠆⠀⠼⠃⠎⠆⠀⠼⠃⠏⠖⠀⠼⠉⠎⠆⠀⠼⠉⠏⠖⠀⠼⠙⠎⠆⠀⠼⠉⠐⠙⠂⠴⠀⠼⠙⠏⠖⠀⠼⠑⠎⠂")?;
    return Ok(());
}

#[test]
#[ignore = "spatial-braille: braille line breaking is not implemented yet"]
fn chem_hyphen_orbitals_12_2_5() -> Result<()> {
    // 12.2: molecular orbitals, broken between two of them. The book has ⠡⠏ for the last π, which is corrected to ⠈⠏. The chemical hyphen (⠿) ends the line and is repeated on the next one.
    // The print has a capital Π, but orbitals use lowercase Greek letters, as in the braille and section 11.1.
    let expr = "<math intent=':chemical-formula'><msup><mrow><mo>(</mo><msubsup><mi>π</mi><mrow><mi>x</mi><mi>z</mi>
        <mo>,</mo><mi>y</mi><mi>z</mi></mrow><mo>*</mo></msubsup><mo>)</mo></mrow><mn>4</mn></msup>
        <msup><mrow><mo>(</mo><msubsup><mi>σ</mi><msup><mi>z</mi><mn>2</mn></msup><mo>*</mo></msubsup><mo>)</mo></mrow>
        <mn>2</mn></msup><msup><mrow><mo>(</mo><msubsup><mi>π</mi><mrow><mi>x</mi><mi>y</mi></mrow><mo>*</mo></msubsup>
        <mo>)</mo></mrow><mn>2</mn></msup></math>";
    let braille = book_braille(r#"
        ⠣⠈⠏⠌⠢⠭⠵⠂⠽⠵⠔⠡⠲⠜⠡⠼⠙⠣⠈⠎⠌⠢⠵⠡⠼⠃⠔⠡⠲⠜⠡⠼⠃⠿
        ⠀⠀⠿⠣⠈⠏⠌⠢⠭⠽⠔⠡⠲⠜⠡⠼⠃
    "#);
    test_braille("CMU", expr, &braille)?;
    return Ok(());
}

#[test]
fn chem_hyphen_orbitals_12_2_5_one_line() -> Result<()> {
    // Same example as chem_hyphen_orbitals_12_2_5, on one line.
    let expr = "<math intent=':chemical-formula'><msup><mrow><mo>(</mo><msubsup><mi>π</mi><mrow><mi>x</mi><mi>z</mi>
        <mo>,</mo><mi>y</mi><mi>z</mi></mrow><mo>*</mo></msubsup><mo>)</mo></mrow><mn>4</mn></msup>
        <msup><mrow><mo>(</mo><msubsup><mi>σ</mi><msup><mi>z</mi><mn>2</mn></msup><mo>*</mo></msubsup><mo>)</mo></mrow>
        <mn>2</mn></msup><msup><mrow><mo>(</mo><msubsup><mi>π</mi><mrow><mi>x</mi><mi>y</mi></mrow><mo>*</mo></msubsup>
        <mo>)</mo></mrow><mn>2</mn></msup></math>";
    test_braille("CMU", expr, "⠣⠈⠏⠌⠢⠭⠵⠂⠽⠵⠔⠡⠲⠜⠡⠼⠙⠣⠈⠎⠌⠢⠵⠡⠼⠃⠔⠡⠲⠜⠡⠼⠃⠣⠈⠏⠌⠢⠭⠽⠔⠡⠲⠜⠡⠼⠃")?;
    return Ok(());
}

#[test]
fn chem_marks_13_2() -> Result<()> {
    // 13.2: H₃N-(CH₂)₆-NH₃ with a plus sign over each N and an asterisk on the C
    let expr = "<math intent=':chemical-formula'><msub><mi mathvariant='normal'>H</mi><mn>3</mn></msub>
        <mover><mi mathvariant='normal'>N</mi><mo>+</mo></mover><mo>-</mo><msub><mrow><mo>(</mo>
        <msup><mi mathvariant='normal'>C</mi><mo>*</mo></msup><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub>
        <mo>)</mo></mrow><mn>6</mn></msub><mo>-</mo><mover><mi mathvariant='normal'>N</mi><mo>+</mo></mover>
        <msub><mi mathvariant='normal'>H</mi><mn>3</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠓⠒⠨⠝⠡⠖⠐⠂⠣⠨⠉⠡⠲⠨⠓⠆⠜⠖⠐⠂⠨⠝⠡⠖⠨⠓⠒")?;
    return Ok(());
}

#[test]
fn chem_star_after_number_of_atoms() -> Result<()> {
    // Not from the book: an atom with a number of atoms and an asterisk. Like a charge, the asterisk comes after the number (13.2 and 4.1).
    let expr = "<math intent=':chemical-formula'><msubsup><mi>C</mi><mn>3</mn><mo>*</mo></msubsup><mi>H</mi></math>";
    test_braille("CMU", expr, "⠨⠉⠒⠡⠲⠨⠓")?;
    return Ok(());
}

#[test]
#[ignore = "color not supported in MathCAT"]
fn chem_colored_hydrogens_13_3() -> Result<()> {
    // 13.3: CH₃-CH₂-CH₃ with H₃ and H₂ in red. ⠸ comes before each colored element.
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>C</mi>
        <msub mathcolor='red'><mi mathvariant='normal'>H</mi><mn>3</mn></msub><mo>-</mo><mi mathvariant='normal'>C</mi>
        <msub mathcolor='red'><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mo>-</mo><mi mathvariant='normal'>C</mi>
        <msub mathcolor='red'><mi mathvariant='normal'>H</mi><mn>3</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠸⠨⠓⠒⠐⠂⠨⠉⠸⠨⠓⠆⠐⠂⠨⠉⠸⠨⠓⠒")?;
    return Ok(());
}

#[test]
#[ignore = "color not supported in MathCAT"]
fn chem_colored_segment_13_3() -> Result<()> {
    // 13.3: CH₃-CH=CH-CH₃ with CH=CH in red. ⠮ and ⠱ are around a longer colored segment.
    let expr = "<math intent=':chemical-formula'><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi>
        <mn>3</mn></msub><mo>-</mo><mrow mathcolor='red'><mi mathvariant='normal'>C</mi><mi mathvariant='normal'>H</mi>
        <mo>=</mo><mi mathvariant='normal'>C</mi><mi mathvariant='normal'>H</mi></mrow><mo>-</mo>
        <mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>3</mn></msub></math>";
    test_braille("CMU", expr, "⠨⠉⠨⠓⠒⠐⠂⠮⠨⠉⠨⠓⠰⠆⠨⠉⠨⠓⠱⠐⠂⠨⠉⠨⠓⠒")?;
    return Ok(());
}

/// A blank that has only a space is the same omission as an empty box (see omission_14_5_5). It was a crash because
/// a number indicator was written without a number after it.
#[test]
fn omission_with_only_space() -> Result<()> {
    test_braille("CMU", "<math><mi>x</mi><mo>=</mo><mi intent=':blank'>&#xA0;</mi></math>", "⠭⠶⠰⠤⠆")?;
    return Ok(());
}
