// These tests have the braille and MathML of the tests with the same names in tests/braille/Nemeth/other.rs.
// `tests/from_braille_expected.rs` checks that they stay the same.
// Never change the MathML to what the parser gives. If braille can't show a difference, put an
// `// equivalent:` comment with the reason before the MathML.
#![allow(non_snake_case)]

use crate::common::*;
use anyhow::{Context, Result};

#[test]
fn not_number_space_blocks() -> Result<()> {
    let expr = "<math><mn>123</mn><mtext>&nbsp;&#x2063;</mtext><mn>456</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠆⠒⠀⠼⠲⠢⠖")?;
    return Ok(());
}

#[test]
fn space_between_digits() -> Result<()> {
    let expr = "<math><mn>1</mn><mtext>&#x00a0;</mtext><mn>3</mn><mtext>&#x00a0;</mtext><mn>5</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠀⠼⠒⠀⠼⠢")?;
    Ok(())
}

#[test]
fn space_hack_between_digits() -> Result<()> {
    // equivalent: the output test also has an invisible separator in the space. Braille shows just the space.
    let expr = "<math><mn>1</mn><mtext>&#x00a0;</mtext><mn>3</mn><mtext>&#x00a0;</mtext><mn>5</mn></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠀⠼⠒⠀⠼⠢")?;
    return Ok(());
}

#[test]
fn tilde_prefix_bug_244() -> Result<()> {
    let expr = "<math> <mo>~</mo> <mi>p</mi> </math>";
    test_from_braille("Nemeth", expr, "⠈⠱⠏")?;
    Ok(())
}

#[test]
fn double_struck_bug_334() -> Result<()> {
    // equivalent: the output test has a monospace 4. Nemeth has no monospace typeform.
    let expr = r#"<math><mn mathvariant="double-struck">1</mn><mo>,</mo><mn mathvariant="bold">2</mn><mo>,</mo><mn mathvariant="bold-sans-serif">3</mn><mo>,</mo><mn>4</mn></math>"#;
    test_from_braille("Nemeth", expr, "⠠⠸⠼⠂⠠⠀⠸⠼⠆⠠⠀⠠⠨⠸⠼⠒⠠⠀⠼⠲")?;
    return Ok(());
}

#[test]
fn extra_indicators_bug_343() -> Result<()> {
    let expr = "<math xmlns='http://www.w3.org/1998/Math/MathML'>
                        <mrow>
                        <msup>
                            <mi>e</mi>
                            <mrow>
                            <mo>-</mo>
                            <msup>
                                <mi>x</mi>
                                <mn>2</mn>
                            </msup>
                            </mrow>
                        </msup>
                        <mo>+</mo>
                        <msub>
                            <mi>C</mi>
                            <mn>1</mn>
                        </msub>
                        </mrow>
                    </math>";
    test_from_braille("Nemeth", expr, "⠑⠘⠤⠭⠘⠘⠆⠐⠬⠠⠉⠂")?;
    Ok(())
}

#[test]
fn no_omission_for_spaces_at_start_or_end_single() -> Result<()> {
    let expr = "<math><mtext> </mtext><mtext> </mtext><mi>x</mi><mtext> </mtext><mtext> </mtext></math>";
    test_from_braille("Nemeth", expr, "⠰⠭")?;
    Ok(())
}

#[test]
fn no_omission_for_spaces_at_start() -> Result<()> {
    let expr = "<math><mtext> </mtext><mtext> </mtext><mn>2</mn><mo>+</mo><mi>x</mi></math>";
    test_from_braille("Nemeth", expr, "⠼⠆⠬⠭")?;
    Ok(())
}

#[test]
fn no_omission_for_spaces_at_end() -> Result<()> {
    let expr = "<math><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>9</mn> <mtext> </mtext><mtext> </mtext><mtext> </mtext><mtext> </mtext><mtext> </mtext></math>";
    test_from_braille("Nemeth", expr, "⠭⠘⠆⠐⠬⠔")?;
    Ok(())
}

#[test]
fn no_omission_for_spaces_in_middle() -> Result<()> {
    let expr = "<math xmlns=\"http://www.w3.org/1998/Math/MathML\" display=\"block\"> <mstyle displaystyle=\"true\" scriptlevel=\"0\"> <mfrac> <mn>1</mn> <mn>2</mn> </mfrac> </mstyle> <mo stretchy=\"false\">(</mo> <mi>p</mi> <mo>+</mo> <mi>q</mi> <mo stretchy=\"false\">)</mo> <mtext>&#xA0;</mtext> <mtext>&#xA0;</mtext> <mtext>&#xA0;</mtext> <mtext>&#xA0;</mtext> <mtext>or</mtext> <mtext>&#xA0;</mtext> <mtext>&#xA0;</mtext> <mtext>&#xA0;</mtext> <mtext>&#xA0;</mtext> <mstyle displaystyle=\"true\" scriptlevel=\"0\"> <mfrac> <mrow> <mi>p</mi> <mo>+</mo> <mi>q</mi> </mrow> <mn>2</mn> </mfrac> </mstyle> </math>";
    test_from_braille("Nemeth", expr, "⠹⠂⠌⠆⠼⠷⠏⠬⠟⠾⠀⠕⠗⠀⠹⠏⠬⠟⠌⠆⠼")?;
    Ok(())
}

#[test]
fn dots() -> Result<()> {
    let expr = "<math>
         <mover><mi>x</mi><mo>.</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>..</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>...</mo></mover>
    </math>";
    test_from_braille("Nemeth", expr, "⠐⠭⠣⠡⠻⠬⠐⠭⠣⠡⠡⠻⠬⠐⠭⠣⠡⠡⠡⠻")?;
    return Ok(());
}

#[test]
fn styled_greek_capitals_bug_1016() -> Result<()> {
    // Unicode places capital theta symbol (ϴ) between rho and sigma in all five styled alphabets.
    // Omitting its cell shifts sigma through psi and drops omega.
    let letter_cells = "⠁⠃⠛⠙⠑⠵⠱⠹⠊⠅⠇⠍⠝⠭⠕⠏⠗⠹⠎⠞⠥⠋⠯⠽⠺";
    for (capitals, typeface) in [
        ('𝚨'..='𝛀', "⠸"),    // bold
        ('𝛢'..='𝛺', ""),     // italic
        ('𝜜'..='𝜴', "⠸"),    // bold italic
        ('𝝖'..='𝝮', "⠠⠨⠸"),  // sans-serif bold
        ('𝞐'..='𝞨', "⠠⠨⠸"),  // sans-serif bold italic
    ] {
        // The theta symbol has the same cells as theta, which is what the braille is read as.
        for (capital, cell) in capitals.zip(letter_cells.chars()).filter(|(capital, _)| !"𝚹𝛳𝜭𝝧𝞡".contains(*capital)) {
            let mathml = format!("<math><mi>{capital}</mi></math>");
            let expected = format!("{typeface}⠨⠠{cell}");
            test_from_braille("Nemeth", &mathml, &expected)
                .with_context(|| format!("styled Greek capital {capital} (U+{:04X})", u32::from(capital)))?;
        }
    }
    return Ok(());
}

#[test]
fn italic_h_planck() -> Result<()> {
    // LaTeX writes an italic h as U+210E (ℎ), not in the 𝑎-𝑧 block
    let expr = "<math><mi>ℎ</mi><mo>=</mo><mi>𝑔</mi></math>";
    test_from_braille("Nemeth", expr, "⠓⠀⠨⠅⠀⠛")?;
    return Ok(());
}

#[test]
fn styled_greek_lowercase() -> Result<()> {
    // Styled lowercase Greek is the typeform indicator, then the Greek letter (⠨ + letter).
    // The Greek letter indicator was doubled (𝛂 was ⠸⠨⠨⠁, and 𝛼 was ⠨⠨⠁).
    let letter_cells = "⠁⠃⠛⠙⠑⠵⠱⠹⠊⠅⠇⠍⠝⠭⠕⠏⠗";      // α through ρ
    for (lowercase, typeface) in [
        ('𝛂'..='𝛒', "⠸"),    // bold
        ('𝛼'..='𝜌', ""),     // italic
        ('𝜶'..='𝝆', "⠸"),    // bold italic
        ('𝝰'..='𝞀', "⠠⠨⠸"),  // sans-serif bold
        ('𝞪'..='𝞺', "⠠⠨⠸"),  // sans-serif bold italic
    ] {
        for (letter, cell) in lowercase.zip(letter_cells.chars()) {
            let mathml = format!("<math><mi>{letter}</mi></math>");
            let expected = format!("{typeface}⠨{cell}");
            test_from_braille("Nemeth", &mathml, &expected)
                .with_context(|| format!("styled Greek letter {letter} (U+{:04X})", u32::from(letter)))?;
        }
    }
    return Ok(());
}

#[test]
fn russian_alphabet() -> Result<()> {
    // Russian letters are the Russian-letter indicator ⠈⠈, then the letter's cell (Nemeth 6.1.3).
    // A capital letter puts the capital indicator after ⠈⠈. Most letters were wrong or missing.
    let lowercase = "абвгдеёжзийклмнопрстуфхцчшщъыьэюя";
    let uppercase = "АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯ";
    let cells = "⠁⠃⠺⠛⠙⠑⠡⠚⠵⠊⠯⠅⠇⠍⠝⠕⠏⠗⠎⠞⠥⠋⠓⠉⠟⠱⠭⠷⠮⠾⠪⠳⠫";
    for ((lower, upper), cell) in lowercase.chars().zip(uppercase.chars()).zip(cells.chars()) {
        test_from_braille("Nemeth", &format!("<math><mi>{lower}</mi></math>"), &format!("⠈⠈{cell}"))
            .with_context(|| format!("Russian letter {lower}"))?;
        test_from_braille("Nemeth", &format!("<math><mi>{upper}</mi></math>"), &format!("⠈⠈⠠{cell}"))
            .with_context(|| format!("Russian letter {upper}"))?;
    }
    return Ok(());
}

#[test]
fn russian_letters_typeforms() -> Result<()> {
    // Nemeth Example 7-3 (boldface sha) and Appendix C (script Russian is ⠈⠈⠈).
    test_from_braille("Nemeth", "<math><mi mathvariant='bold'>ш</mi></math>", "⠸⠈⠈⠱")?;
    test_from_braille("Nemeth", "<math><mi mathvariant='script'>ш</mi></math>", "⠈⠈⠈⠱")?;
    return Ok(());
}

#[test]
fn fraktur_digits() -> Result<()> {
    // Fraktur is the German alphabet, not a typeform (Nemeth 7.1), so a fraktur digit is a
    // regular digit and a bold fraktur digit is a bold digit. A fraktur 7 was ⠸⠶.
    // equivalent: braille for a fraktur digit is the same as for a regular digit
    test_from_braille("Nemeth", "<math><mn>7</mn></math>", "⠼⠶")?;
    // equivalent: braille for a bold fraktur digit is the same as for a bold digit
    test_from_braille("Nemeth", "<math><mn mathvariant='bold'>7</mn></math>", "⠸⠼⠶")?;
    return Ok(());
}

#[test]
fn bold_script_and_sans_serif_digits() -> Result<()> {
    // Each typeform indicator is followed by the numeric indicator (Nemeth 7.2.2).
    // Bold script and sans-serif italic digits had lost their typeforms.
    test_from_braille("Nemeth", "<math><mn mathvariant='bold-script'>7</mn></math>", "⠸⠈⠼⠶")?;
    test_from_braille("Nemeth", "<math><mn mathvariant='sans-serif-italic'>7</mn></math>", "⠠⠨⠼⠶")?;
    return Ok(());
}

#[test]
fn math_italic_letter_next_to_regular_letter() -> Result<()> {
    // Italic is indicated when it distinguishes letters (Nemeth 7.4.3): "𝑎" is an italic character, but "b" is a regular one.
    // A letter with a typeform indicator also has the English-letter indicator (Nemeth 6.3.4).
    test_from_braille("Nemeth", "<math><mrow><mi>𝑎</mi><mi>b</mi></mrow></math>", "⠨⠰⠁⠃")?;
    test_from_braille("Nemeth", "<math><mrow><mi>𝐴</mi><mi>b</mi></mrow></math>", "⠨⠰⠠⠁⠃")?;
    return Ok(());
}

#[test]
fn single_letters_get_english_letter_indicator() -> Result<()> {
    // Like a, a single dotless i or a double-struck italic d takes the English-letter indicator.
    // equivalent: braille does not show that the i has no dot
    test_from_braille("Nemeth", "<math><mi>i</mi></math>", "⠰⠊")?;
    // equivalent: braille does not show that the d is double-struck
    test_from_braille("Nemeth", "<math><mi>d</mi></math>", "⠰⠙")?;
    // equivalent: braille does not show that the d is double-struck
    test_from_braille("Nemeth", "<math><mrow><mi>d</mi><mi>x</mi></mrow></math>", "⠙⠭")?;
    return Ok(());
}

#[test]
fn undefined_bmp_char_is_four_hex_digits() -> Result<()> {
    // ≒ (U+2252) has no Nemeth braille. MathCAT spells it as \x2252: digits are lower cells after ⠐, with no numeric indicator.
    let expr = "<math><mi>x</mi><mo>≒</mo><mi>y</mi></math>";
    test_from_braille("Nemeth", expr, "⠭⠀⠸⠡⠭⠐⠆⠆⠢⠆⠀⠽")?;
    return Ok(());
}

#[test]
fn undefined_astral_char_is_six_hex_digits() -> Result<()> {
    // 😀 (U+1F600) is above U+FFFF, so it is \y01f600: six hex digits. The letter f comes between two runs of digits.
    let expr = "<math><mi>x</mi><mo>😀</mo><mi>y</mi></math>";
    test_from_braille("Nemeth", expr, "⠭⠸⠡⠽⠐⠴⠂⠋⠐⠖⠴⠴⠽")?;
    return Ok(());
}

#[test]
fn literary_punctuation_after_words() -> Result<()> {
    // input only: Nemeth 2022 Example 4-29. "ft.," has a literary period and comma, which look like a subscript 41. The
    // forward rules write a mathematical comma.
    let expr = "<math><mn>3.5</mn><mtext>&#xA0;</mtext><mi>ft</mi><mo>.</mo><mo>,</mo><mtext>&#xA0;</mtext><mn>4</mn><mtext>&#xA0;</mtext><mi>ft</mi><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠒⠨⠢⠀⠋⠞⠲⠂⠀⠼⠲⠀⠋⠞⠲")?;
    // input only: Example 19-3. Names in set notation with literary commas after them.
    let expr = "<math><mo>{</mo><mi>Mary</mi><mo>,</mo><mtext>&#xA0;</mtext><mi>Sally</mi><mo>,</mo><mtext>&#xA0;</mtext><mi>Jean</mi><mo>}</mo></math>";
    test_from_braille("Nemeth", expr, "⠨⠷⠠⠍⠁⠗⠽⠂⠀⠠⠎⠁⠇⠇⠽⠂⠀⠠⠚⠑⠁⠝⠨⠾")?;
    // input only: Example 10-45. "p.e." is letters with periods, not p₄e₄.
    let expr = "<math><msub><mi>Q</mi><mn>1</mn></msub><mo>=</mo><msub><mi>U</mi><mn>1</mn></msub><mo>-</mo><mtext>&#xA0;</mtext><mi>p.e.</mi></math>";
    test_from_braille("Nemeth", expr, "⠠⠟⠂⠀⠨⠅⠀⠠⠥⠂⠤⠀⠏⠲⠑⠲")?;
    // equivalent: the words are mtext in the output test. Braille does not show if they are an mtext or an mi.
    // Example 20-46. The period of "sec." after a slash.
    let expr = "<math><mn>1</mn><mtext>&#xA0;</mtext><mi>watt</mi><mo>=</mo><mn>1</mn><mtext>&#xA0;</mtext><mi>joule</mi><mo>/</mo><mi>sec</mi><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠂⠀⠺⠁⠞⠞⠀⠨⠅⠀⠼⠂⠀⠚⠕⠥⠇⠑⠸⠌⠎⠑⠉⠲")?;
    // equivalent: the quotation marks, "oz", and the period are mtext in the output test. Braille does not show that.
    // Example 3-28. A period and then a closing quotation mark.
    let expr = "<math><mo>“</mo><mn>.5</mn><mtext>&#xA0;</mtext><mi>oz</mi><mo>.</mo><mo>”</mo></math>";
    test_from_braille("Nemeth", expr, "⠦⠼⠨⠢⠀⠕⠵⠲⠴")?;
    return Ok(());
}

#[test]
fn quoted_signs() -> Result<()> {
    // input only: Nemeth 2022 Example 8-18. A sign in quotation marks.
    let expr = "<math><mo>“</mo><mo>+</mo><mo>”</mo></math>";
    test_from_braille("Nemeth", expr, "⠦⠬⠸⠴")?;
    return Ok(());
}

#[test]
fn decimal_numeric_subscript() -> Result<()> {
    // input only: Nemeth 2022 Example 14-54. A numeric subscript can start with a decimal point.
    let expr = "<math><msub><mi>x</mi><mn>.6</mn></msub></math>";
    test_from_braille("Nemeth", expr, "⠭⠨⠖")?;
    return Ok(());
}

#[test]
fn script_level_kept_across_blanks() -> Result<()> {
    // input only: Nemeth 2022 Example 14-81. The blank after a function name keeps the superscript level (14.8.4).
    let expr = "<math><msup><mi>e</mi><mrow><mi>sin</mi><mtext>&#xA0;</mtext><mi>x</mi><mo>+</mo><mi>i</mi><mi>cos</mi><mtext>&#xA0;</mtext><mi>x</mi></mrow></msup></math>";
    test_from_braille("Nemeth", expr, "⠑⠘⠎⠊⠝⠀⠭⠬⠊⠉⠕⠎⠀⠭")?;
    // equivalent: the words are one mtext in the output test. Braille does not show that.
    // Example 10-37. The level is restated after the blank between the parts of a phrase (14.8.3).
    let expr = "<math><msub><mi>S</mi><mrow><mi>part</mi><mo>.</mo><mtext>&#xA0;</mtext><mi>sum</mi></mrow></msub></math>";
    test_from_braille("Nemeth", expr, "⠠⠎⠰⠏⠁⠗⠞⠲⠀⠰⠎⠥⠍")?;
    // input only: Example 14-114. The level restated before an ellipsis, and the blank after it, keep it in the script (14.8.6).
    let expr = "<math><msub><mi>P</mi><mrow><msub><mi>s</mi><mn>1</mn></msub><mo>…</mo><msub><mi>s</mi><mi>n</mi></msub></mrow></msub></math>";
    test_from_braille("Nemeth", expr, "⠠⠏⠰⠎⠰⠰⠂⠀⠰⠄⠄⠄⠀⠎⠰⠰⠝")?;
    return Ok(());
}

#[test]
fn nested_left_scripts() -> Result<()> {
    // input only: Nemeth 2022 Example 14-33. y is a left subscript of x, and that is a left subscript of n. After a letter, ⠰
    // is a level indicator, not the English-letter indicator.
    let expr = "<math><mmultiscripts><mi>n</mi><mprescripts/><mmultiscripts><mi>x</mi><mprescripts/><mi>y</mi><none/></mmultiscripts><none/></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠰⠰⠽⠰⠭⠐⠝")?;
    // input only: Example 14-31. a is a left superscript of n, and that is a left subscript of x.
    let expr = "<math><mmultiscripts><mi>x</mi><mprescripts/><mmultiscripts><mi>n</mi><mprescripts/><none/><mi>a</mi></mmultiscripts><none/></mmultiscripts></math>";
    test_from_braille("Nemeth", expr, "⠰⠘⠁⠰⠝⠐⠭")?;
    return Ok(());
}

#[test]
fn modifiers_of_higher_order() -> Result<()> {
    // equivalent: the bar is `_`, and each munder is around the one before, in the output test. Braille does not show that.
    // Nemeth 2022 Example 15-35. Each modifier is under the one before it: ⠩, then ⠩⠩, then ⠩⠩⠩.
    let expr = "<math><munder><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><munder><mo>¯</mo><munder><mrow><mi>a</mi><mo>=</mo><mn>3</mn></mrow><mrow><mi>b</mi><mo>=</mo><mn>2</mn></mrow></munder></munder></munder></math>";
    test_from_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠱⠩⠩⠁⠀⠨⠅⠀⠼⠒⠩⠩⠩⠃⠀⠨⠅⠀⠼⠆⠻")?;
    // equivalent: the double bar is = in the output test. Braille has the same cells for two bars.
    // Example 15-41. Two bars under and one over. The two bars are stacked, so each is under the one before it.
    let expr = r#"<math><munder accentunder="true"><munder accentunder="true"><mover accent="true"><mi>x</mi><mo>¯</mo></mover><mo>¯</mo></munder><mo>¯</mo></munder></math>"#;
    test_from_braille("Nemeth", expr, "⠐⠭⠩⠱⠱⠣⠱⠻")?;
    // Example 15-72. The inverted caret under x.
    let expr = "<math><munder><mi>x</mi><mo>ˇ</mo></munder></math>";
    test_from_braille("Nemeth", expr, "⠐⠭⠩⠸⠩⠻")?;
    return Ok(());
}

#[test]
fn upper_limit_and_integral() -> Result<()> {
    // Nemeth 2022 Example 18-4. The bar over "lim" is part of its symbol, not a modifier (Rule 18.3).
    let expr = "<math><munder><mover><mi>lim</mi><mo>¯</mo></mover><mrow><mi>n</mi><mo>→</mo><mo>∞</mo></mrow></munder><mtext>&#xA0;</mtext><msub><mi>f</mi><mi>n</mi></msub><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠐⠣⠇⠊⠍⠩⠝⠀⠫⠕⠀⠠⠿⠻⠀⠋⠰⠝⠐⠷⠭⠾")?;
    // equivalent: the output test has an ∫ with a bar over it. Example 23-18. ⠣⠮ is the upper integral (Rule 23.12).
    let expr = "<math><msubsup><mo>⨛</mo><mi>a</mi><mi>b</mi></msubsup><mi>f</mi><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow><mi>d</mi><mi>x</mi><mo>=</mo><mn>0</mn></math>";
    test_from_braille("Nemeth", expr, "⠣⠮⠰⠁⠘⠃⠐⠋⠷⠭⠾⠙⠭⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn literary_punctuation_in_set_notation() -> Result<()> {
    // input only: Nemeth 2022 Example 3-86. A literary comma after each word in set notation. The forward rules write a
    // mathematical comma.
    let expr = "<math><mo>{</mo><mi>Minnesota</mi><mo>,</mo><mtext>&#xA0;</mtext><mi>Wisconsin</mi><mo>,</mo><mtext>&#xA0;</mtext><mi>Iowa</mi><mo>}</mo></math>";
    test_from_braille("Nemeth", expr, "⠨⠷⠠⠍⠊⠝⠝⠑⠎⠕⠞⠁⠂⠀⠠⠺⠊⠎⠉⠕⠝⠎⠊⠝⠂⠀⠠⠊⠕⠺⠁⠨⠾")?;
    // equivalent: each abbreviation and its period are one mtext in the output test. Braille does not show that.
    // Example 8-30. A literary period and comma after each abbreviation; the period before } has no comma.
    let expr = "<math><mo>{</mo><mi>Wed</mi><mo>.</mo><mo>,</mo><mtext>&#xA0;</mtext><mi>Thurs</mi><mo>.</mo><mo>,</mo><mtext>&#xA0;</mtext><mi>Fri</mi><mo>.</mo><mo>}</mo></math>";
    test_from_braille("Nemeth", expr, "⠨⠷⠠⠺⠑⠙⠲⠂⠀⠠⠞⠓⠥⠗⠎⠲⠂⠀⠠⠋⠗⠊⠲⠨⠾")?;
    // equivalent: each abbreviation and its period are one mtext in the output test. Braille does not show that.
    // Example 10-34. The same with other abbreviations.
    let expr = "<math><mo>{</mo><mi>Ariz</mi><mo>.</mo><mo>,</mo><mtext>&#xA0;</mtext><mi>Ark</mi><mo>.</mo><mo>,</mo><mtext>&#xA0;</mtext><mi>Conn</mi><mo>.</mo><mo>}</mo></math>";
    test_from_braille("Nemeth", expr, "⠨⠷⠠⠁⠗⠊⠵⠲⠂⠀⠠⠁⠗⠅⠲⠂⠀⠠⠉⠕⠝⠝⠲⠨⠾")?;
    return Ok(());
}

#[test]
fn quoted_comparison_signs() -> Result<()> {
    // input only: Nemeth 2022 Example 8-19. The punctuation indicator is between a comparison sign and the closing quotation
    // mark (8.2.12). The braille is the part of the sentence inside the Nemeth switch. "or" is a word of the sentence, after
    // the single-word switch indicator ⠠⠄, which the forward rules don't write. A math comma has a blank after it in braille,
    // so there is no space in the MathML.
    let expr = "<math><mo>“</mo><mo>&lt;</mo><mo>”</mo><mo>,</mo><mo>“</mo><mo>=</mo><mo>”</mo><mo>,</mo><mtext>or</mtext><mtext>&#xA0;</mtext><mo>“</mo><mo>&gt;</mo><mo>”</mo></math>";
    test_from_braille("Nemeth", expr, "⠦⠐⠅⠸⠴⠠⠀⠦⠨⠅⠸⠴⠠⠀⠠⠄⠕⠗⠀⠦⠨⠂⠸⠴")?;
    return Ok(());
}

#[test]
fn abbreviation_with_period_and_comma() -> Result<()> {
    // input only: Nemeth 2022 Example 10-31. Mixed numbers, each followed by an abbreviation with a literary period and
    // (except the last) a literary comma. The forward rules write a mathematical comma.
    let expr = "<math><mn>3</mn><mfrac><mn>1</mn><mn>2</mn></mfrac><mtext>&#xA0;</mtext><mi>gal</mi><mo>.</mo><mo>,</mo><mtext>&#xA0;</mtext><mn>2</mn><mfrac><mn>1</mn><mn>4</mn></mfrac><mtext>&#xA0;</mtext><mi>qt</mi><mo>.</mo><mo>,</mo><mtext>&#xA0;</mtext><mn>1</mn><mfrac><mn>1</mn><mn>8</mn></mfrac><mtext>&#xA0;</mtext><mi>pt</mi><mo>.</mo></math>";
    test_from_braille("Nemeth", expr, "⠼⠒⠸⠹⠂⠌⠆⠸⠼⠀⠛⠁⠇⠲⠂⠀⠼⠆⠸⠹⠂⠌⠲⠸⠼⠀⠟⠞⠲⠂⠀⠼⠂⠸⠹⠂⠌⠦⠸⠼⠀⠏⠞⠲")?;
    return Ok(());
}

#[test]
fn space_after_abbreviated_function_names() -> Result<()> {
    // Nemeth 2022 Example 14-82. The space after each sin keeps the superscript level of the sin (14.8.4), so
    // x and y are on the level of the sin and not of its exponent.
    let expr = "<math><msup><mi>e</mi><mrow><msup><mi>sin</mi><mn>2</mn></msup><mtext>&#xA0;</mtext><mi>x</mi><mo>+</mo><msup><mi>sin</mi><mn>2</mn></msup><mtext>&#xA0;</mtext><mi>y</mi></mrow></msup></math>";
    test_from_braille("Nemeth", expr, "⠑⠘⠎⠊⠝⠘⠘⠆⠀⠭⠬⠎⠊⠝⠘⠘⠆⠀⠽")?;
    return Ok(());
}

#[test]
fn parallel_bars_as_modifiers() -> Result<()> {
    // Nemeth 2022 Example 15-38. A bar under x+y which has a=3 under it, and a bar over it which has b=2 over it.
    let expr = "<math><munderover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><munder><mo>¯</mo><mrow><mi>a</mi><mo>=</mo><mn>3</mn></mrow></munder><mover><mo>¯</mo><mrow><mi>b</mi><mo>=</mo><mn>2</mn></mrow></mover></munderover></math>";
    test_from_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠱⠩⠩⠁⠀⠨⠅⠀⠼⠒⠣⠱⠣⠣⠃⠀⠨⠅⠀⠼⠆⠻")?;
    return Ok(());
}

#[test]
fn stacked_bars_as_one_modifier() -> Result<()> {
    // equivalent: the double bars are = in the output test. Nemeth 2022 Example 15-40. A double bar under x and a double bar over it. The bars are stacked, so each one
    // is another accent on the one before it (nesting munder and mover); an mrow of bars would put them side by side. A double
    // bar is one modifier (15.5), so the braille is ⠩⠱⠱, not the ⠩⠱⠩⠩⠱ of a bar with a bar under it.
    let expr = r#"<math><munder accentunder="true"><munder accentunder="true"><mover accent="true"><mover accent="true"><mi>x</mi><mo>¯</mo></mover><mo>¯</mo></mover><mo>¯</mo></munder><mo>¯</mo></munder></math>"#;
    test_from_braille("Nemeth", expr, "⠐⠭⠩⠱⠱⠣⠱⠱⠻")?;
    // equivalent: the triple bar is ≡ in the output test. Example 15-42. A triple bar under x.
    let expr = r#"<math><munder accentunder="true"><munder accentunder="true"><munder accentunder="true"><mi>x</mi><mo>¯</mo></munder><mo>¯</mo></munder><mo>¯</mo></munder></math>"#;
    test_from_braille("Nemeth", expr, "⠐⠭⠩⠱⠱⠱⠻")?;
    return Ok(());
}

#[test]
fn limit_symbols() -> Result<()> {
    // Nemeth 2022 Example 18-4. The bar over "lim" is part of its symbol, not a modifier (Rule 18.3).
    let expr = "<math><munder><mover><mi>lim</mi><mo>¯</mo></mover><mrow><mi>n</mi><mo>→</mo><mo>∞</mo></mrow></munder><mtext>&#xA0;</mtext><msub><mi>f</mi><mi>n</mi></msub><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠐⠣⠇⠊⠍⠩⠝⠀⠫⠕⠀⠠⠿⠻⠀⠋⠰⠝⠐⠷⠭⠾")?;
    // Nemeth 2022 Example 18-5. The bar under "lim" is part of its symbol, not a modifier (Rule 18.3).
    let expr = "<math><munder><munder><mi>lim</mi><mo>¯</mo></munder><mrow><mi>n</mi><mo>→</mo><mo>∞</mo></mrow></munder><mtext>&#xA0;</mtext><msub><mi>f</mi><mi>n</mi></msub><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow></math>";
    test_from_braille("Nemeth", expr, "⠐⠩⠇⠊⠍⠩⠝⠀⠫⠕⠀⠠⠿⠻⠀⠋⠰⠝⠐⠷⠭⠾")?;
    return Ok(());
}

#[test]
fn fraktur_mathvariant_letters() -> Result<()> {
    // A letter with mathvariant='fraktur' (as MathJax and KaTeX write \mathfrak) is the same as the fraktur char:
    // one German indicator (Nemeth 5-1 "𝔄"), not two. Bold fraktur adds the boldface indicator (Nemeth 7.1).
    test_from_braille("Nemeth", "<math><mi mathvariant='fraktur'>A</mi></math>", "⠸⠠⠁")?;
    test_from_braille("Nemeth", "<math><mi>𝔄</mi></math>", "⠸⠠⠁")?;
    test_from_braille("Nemeth", "<math><mi mathvariant='fraktur'>v</mi></math>", "⠸⠧")?;
    test_from_braille("Nemeth", "<math><mi mathvariant='bold-fraktur'>A</mi></math>", "⠸⠸⠠⠁")?;
    return Ok(());
}

#[test]
fn words_in_mi() -> Result<()> {
    // Each word is one mi with several letters. The braille is the same as when the words are mtext
    // (see SRE_Nemeth72 test_031 and UEB grade1_1_7_5_a).
    let expr = "<math><mi>velocity</mi><mo>=</mo><mfrac><mi>distance</mi><mi>time</mi></mfrac></math>";
    test_from_braille("Nemeth", expr, "⠧⠑⠇⠕⠉⠊⠞⠽⠀⠨⠅⠀⠹⠙⠊⠎⠞⠁⠝⠉⠑⠌⠞⠊⠍⠑⠼")?;
    return Ok(());
}

#[test]
fn decimal_comma() -> Result<()> {
    // NFB lesson 1.14: a decimal comma has the same braille as a decimal point
    let expr = "<math><mn>3,14</mn></math>";
    test_from_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠼⠒⠨⠂⠲")?;
    return Ok(());
}

#[test]
fn decimal_comma_with_digit_groups() -> Result<()> {
    // NFB lesson 1.13: the mark between groups of digits is dot 6, even if it is a period in print
    let expr = "<math><mn>1.234.567,5</mn></math>";
    test_from_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠼⠂⠠⠆⠒⠲⠠⠢⠖⠶⠨⠢")?;
    return Ok(());
}

#[test]
fn decimal_comma_before_punctuation() -> Result<()> {
    // Only the comma inside of the number is a decimal comma, and the period at the end is still a period
    let expr = "<math><mi>x</mi><mo>=</mo><mn>3,5</mn><mo>,</mo><mi>y</mi><mo>=</mo><mn>2</mn><mo>.</mo></math>";
    test_from_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠭⠀⠨⠅⠀⠼⠒⠨⠢⠠⠀⠽⠀⠨⠅⠀⠼⠆⠸⠲")?;
    return Ok(());
}

#[test]
fn decimal_comma_in_numeric_subscript() -> Result<()> {
    // A numeric subscript with a decimal comma has no level indicator (Rule 77)
    let expr = "<math><msub><mi>x</mi><mn>3,5</mn></msub></math>";
    test_from_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠭⠒⠨⠢")?;
    return Ok(());
}

#[test]
fn decimal_comma_bold() -> Result<()> {
    // A decimal comma in a bold number
    let expr = "<math><mn mathvariant='bold'>3,5</mn></math>";
    test_from_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠸⠼⠒⠨⠢")?;
    return Ok(());
}

#[test]
fn decimal_comma_before_repeating_digits() -> Result<()> {
    // The decimal comma is at the end of the mn because the digit after it has a dot over it
    let expr = "<math><mn>0,</mn><mover><mn>3</mn><mo>˙</mo></mover></math>";
    test_from_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠼⠴⠨⠐⠒⠣⠡⠻")?;
    return Ok(());
}

#[test]
fn decimal_comma_with_no_digits() -> Result<()> {
    // A decimal comma that is by itself because the only digit has a bar over it
    let expr = "<math><mn>,</mn><mover><mn>4</mn><mo>¯</mo></mover></math>";
    test_from_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠼⠨⠲⠱")?;
    return Ok(());
}

#[test]
fn decimal_comma_in_hexadecimal() -> Result<()> {
    // Like Nemeth 2022 Example 3-93, but with a decimal comma
    let expr = "<math><mn>FA9.B7C,0A</mn></math>";
    test_from_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠼⠋⠁⠔⠠⠃⠶⠉⠨⠴⠁")?;
    return Ok(());
}

#[test]
fn decimal_comma_in_fraction_after_number() -> Result<()> {
    // A fraction with a decimal in it isn't part of a mixed number
    let expr = "<math><mn>2</mn><mfrac><mn>1,5</mn><mn>2</mn></mfrac></math>";
    test_from_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠼⠆⠹⠂⠨⠢⠌⠆⠼")?;
    return Ok(());
}
