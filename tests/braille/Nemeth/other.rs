// These are additional Nemeth tests from other sources, mainly from bugs/issues
use crate::common::*;
use anyhow::{Context, Result};


#[test]
fn not_number_space_blocks() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/144
    let expr = "<math><mn>123</mn><mtext>&nbsp;&#x2063;</mtext><mn>456</mn></math>";
    test_braille("Nemeth", expr, "⠼⠂⠆⠒⠀⠼⠲⠢⠖")?;
    return Ok(());

}

#[test]
fn space_between_digits() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/144
    let expr = "<math><mn>1</mn><mtext>&#x00a0;</mtext><mn>3</mn><mtext>&#x00a0;</mtext><mn>5</mn></math>";
    test_braille("Nemeth", expr, "⠼⠂⠀⠼⠒⠀⠼⠢")?;
    return Ok(());

}

#[test]
fn space_hack_between_digits() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/144
    let expr = "<math><mn>1</mn><mtext>&#x00a0;&#x2063;</mtext><mn>3</mn><mtext>&#x00a0;&#x2063;</mtext>
        <mn>5</mn></math>";
    test_braille("Nemeth", expr, "⠼⠂⠀⠼⠒⠀⠼⠢")?;
    return Ok(());

}

#[test]
fn tilde_prefix_bug_244() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/244
    let expr = "<math> <mo>~</mo> <mi>p</mi> </math>";
    test_braille("Nemeth", expr, "⠈⠱⠏")?;
    return Ok(());

}

#[test]
fn double_struck_bug_334() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/334 -- double struck was problem (⠼ was missing); test all of the scripted numbers here
    let expr = "<math><mn>𝟙</mn><mo>,</mo><mn>𝟐</mn><mo>,</mo><mn>𝟯</mn><mo>,</mo><mn>𝟺</mn></math>";
    test_braille("Nemeth", expr, "⠠⠸⠼⠂⠠⠀⠸⠼⠆⠠⠀⠠⠨⠸⠼⠒⠠⠀⠼⠲")?;
    return Ok(());

}

#[test]
fn extra_indicators_bug_343() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/343 -- extra indicators before baseline indicator due to -x^2, not there for x^2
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
    test_braille("Nemeth", expr, "⠑⠘⠤⠭⠘⠘⠆⠐⠬⠠⠉⠂")?;
    return Ok(());

}


#[test]
fn find_baseline_indicator_bug_364() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/364
    let expr = r#" <math id='id-0'>
        <mrow data-changed='added' id='id-1'>
            <mi id='id-2'>π</mi>
            <mo id='id-3'>&#x2062;</mo>
            <msup id='id-4'>
                <mi id='id-5'>r</mi>
                <mn id='id-6'>2</mn>
            </msup>
        </mrow>
    </math>"#;
    test_braille_nav_position("Nemeth", expr, 4, "id-6", 0)?;
    return Ok(());
}

#[test]
fn no_omission_for_spaces_at_start_or_end_single() -> Result<()> {
    // http://github.com/TalkingCatSW/MathCAT/issues/468
    let expr = r#" <math><mtext>&#xA0;</mtext><mtext>&#xA0;</mtext><mi>x</mi><mtext>&#xA0;</mtext><mtext>&#xA0;</mtext></math>"#;
    test_braille("Nemeth", expr, "⠰⠭")?;
    return Ok(());

}

#[test]
fn no_omission_for_spaces_at_start() -> Result<()> {
    // http://github.com/TalkingCatSW/MathCAT/issues/468
    let expr = r#"<math><mtext>&#xA0;</mtext><mtext>&#xA0;</mtext><mn>2</mn><mo>+</mo><mi>x</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠬⠭")?;
    return Ok(());

}

#[test]
fn no_omission_for_spaces_at_end() -> Result<()> {
    // http://github.com/TalkingCatSW/MathCAT/issues/468
    let expr = r#"<math><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>9</mn><mtext>&#xA0;</mtext><mtext>&#xA0;</mtext>
        <mtext>&#xA0;</mtext><mtext>&#xA0;</mtext><mtext>&#xA0;</mtext></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠐⠬⠔")?;
    return Ok(());

}

#[test]
fn no_omission_for_spaces_in_middle() -> Result<()> {
    // http://github.com/TalkingCatSW/MathCAT/issues/468
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="block">
        <mstyle displaystyle="true" scriptlevel="0">
            <mfrac>
            <mn>1</mn>
            <mn>2</mn>
            </mfrac>
        </mstyle>
        <mo stretchy="false">(</mo>
        <mi>p</mi>
        <mo>+</mo>
        <mi>q</mi>
        <mo stretchy="false">)</mo>
        <mtext>&#xA0;</mtext>
        <mtext>&#xA0;</mtext>
        <mtext>&#xA0;</mtext>
        <mtext>&#xA0;</mtext>
        <mtext>or</mtext>
        <mtext>&#xA0;</mtext>
        <mtext>&#xA0;</mtext>
        <mtext>&#xA0;</mtext>
        <mtext>&#xA0;</mtext>
        <mstyle displaystyle="true" scriptlevel="0">
            <mfrac>
            <mrow>
                <mi>p</mi>
                <mo>+</mo>
                <mi>q</mi>
            </mrow>
            <mn>2</mn>
            </mfrac>
        </mstyle>
    </math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠆⠼⠷⠏⠬⠟⠾⠀⠕⠗⠀⠹⠏⠬⠟⠌⠆⠼")?;
    return Ok(());

}

#[test]
fn dots() -> Result<()> {
  let expr = "<math>
         <mover><mi>x</mi><mo>.</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>..</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>...</mo></mover>
    </math>";
    test_braille("Nemeth",expr, "⠐⠭⠣⠡⠻⠬⠐⠭⠣⠡⠡⠻⠬⠐⠭⠣⠡⠡⠡⠻")?;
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
        for (capital, cell) in capitals.zip(letter_cells.chars()) {
            let mathml = format!("<math><mi>{capital}</mi></math>");
            let expected = format!("{typeface}⠨⠠{cell}");
            test_braille("Nemeth", &mathml, &expected)
                .with_context(|| format!("styled Greek capital {capital} (U+{:04X})", u32::from(capital)))?;
        }
    }
    return Ok(());
}

#[test]
fn italic_h_planck() -> Result<()> {
    // LaTeX writes an italic h as U+210E (ℎ), not in the 𝑎-𝑧 block
    let expr = "<math><mi>ℎ</mi><mo>=</mo><mi>𝑔</mi></math>";
    test_braille("Nemeth", expr, "⠓⠀⠨⠅⠀⠛")?;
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
            test_braille("Nemeth", &mathml, &expected)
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
        test_braille("Nemeth", &format!("<math><mi>{lower}</mi></math>"), &format!("⠈⠈{cell}"))
            .with_context(|| format!("Russian letter {lower}"))?;
        test_braille("Nemeth", &format!("<math><mi>{upper}</mi></math>"), &format!("⠈⠈⠠{cell}"))
            .with_context(|| format!("Russian letter {upper}"))?;
    }
    return Ok(());
}

#[test]
fn russian_letters_typeforms() -> Result<()> {
    // Nemeth Example 7-3 (boldface sha) and Appendix C (script Russian is ⠈⠈⠈).
    test_braille("Nemeth", "<math><mi mathvariant='bold'>ш</mi></math>", "⠸⠈⠈⠱")?;
    test_braille("Nemeth", "<math><mi mathvariant='script'>ш</mi></math>", "⠈⠈⠈⠱")?;
    return Ok(());
}

#[test]
fn fraktur_digits() -> Result<()> {
    // Fraktur is the German alphabet, not a typeform (Nemeth 7.1), so a fraktur digit is a
    // regular digit and a bold fraktur digit is a bold digit. A fraktur 7 was ⠸⠶.
    test_braille("Nemeth", "<math><mn mathvariant='fraktur'>7</mn></math>", "⠼⠶")?;
    test_braille("Nemeth", "<math><mn mathvariant='bold-fraktur'>7</mn></math>", "⠸⠼⠶")?;
    return Ok(());
}

#[test]
fn fraktur_mathvariant_letters() -> Result<()> {
    // A letter with mathvariant='fraktur' (as MathJax and KaTeX write \mathfrak) is the same as the fraktur char:
    // one German indicator (Nemeth 5-1 "𝔄"), not two. Bold fraktur adds the boldface indicator (Nemeth 7.1).
    test_braille("Nemeth", "<math><mi mathvariant='fraktur'>A</mi></math>", "⠸⠠⠁")?;
    test_braille("Nemeth", "<math><mi>𝔄</mi></math>", "⠸⠠⠁")?;
    test_braille("Nemeth", "<math><mi mathvariant='fraktur'>v</mi></math>", "⠸⠧")?;
    test_braille("Nemeth", "<math><mi mathvariant='bold-fraktur'>A</mi></math>", "⠸⠸⠠⠁")?;
    return Ok(());
}

#[test]
fn bold_script_and_sans_serif_digits() -> Result<()> {
    // Each typeform indicator is followed by the numeric indicator (Nemeth 7.2.2).
    // Bold script and sans-serif italic digits had lost their typeforms.
    test_braille("Nemeth", "<math><mn mathvariant='bold-script'>7</mn></math>", "⠸⠈⠼⠶")?;
    test_braille("Nemeth", "<math><mn mathvariant='sans-serif-italic'>7</mn></math>", "⠠⠨⠼⠶")?;
    return Ok(());
}

#[test]
fn math_italic_letter_next_to_regular_letter() -> Result<()> {
    // Italic is indicated when it distinguishes letters (Nemeth 7.4.3): "𝑎" is an italic character, but "b" is a regular one.
    // A letter with a typeform indicator also has the English-letter indicator (Nemeth 6.3.4).
    test_braille("Nemeth", "<math><mrow><mi>𝑎</mi><mi>b</mi></mrow></math>", "⠨⠰⠁⠃")?;
    test_braille("Nemeth", "<math><mrow><mi>𝐴</mi><mi>b</mi></mrow></math>", "⠨⠰⠠⠁⠃")?;
    return Ok(());
}

#[test]
fn single_letters_get_english_letter_indicator() -> Result<()> {
    // Like a, a single dotless i or a double-struck italic d takes the English-letter indicator.
    test_braille("Nemeth", "<math><mi>𝚤</mi></math>", "⠰⠊")?;
    test_braille("Nemeth", "<math><mi>ⅆ</mi></math>", "⠰⠙")?;
    test_braille("Nemeth", "<math><mrow><mi>ⅆ</mi><mi>x</mi></mrow></math>", "⠙⠭")?;
    return Ok(());
}

#[test]
fn bold_plus() -> Result<()> {
    // Nemeth 20-2: boldface plus.
    let expr = "<math><mi>a</mi><mo mathvariant='bold'>+</mo><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠸⠬⠃")?;
    return Ok(());
}

#[test]
fn bold_minus() -> Result<()> {
    // Nemeth 20-1: boldface minus.
    let expr = "<math><mi>a</mi><mo mathvariant='bold'>-</mo><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠸⠤⠃")?;
    return Ok(());
}

#[test]
fn bold_minus_before_number() -> Result<()> {
    // The numeric indicator follows a minus that is first, also when it is boldface.
    let expr = "<math><mo mathvariant='bold'>-</mo><mn>2</mn></math>";
    test_braille("Nemeth", expr, "⠸⠤⠼⠆")?;
    return Ok(());
}

#[test]
fn bold_plus_then_bold_minus() -> Result<()> {
    // Nemeth 20-2: boldface plus followed by boldface minus. The multipurpose indicator is before dots 456.
    let expr = "<math><mi>a</mi><mo mathvariant='bold'>+</mo><mrow><mo mathvariant='bold'>-</mo>
        <mi>b</mi></mrow></math>";
    test_braille("Nemeth", expr, "⠁⠸⠬⠐⠸⠤⠃")?;
    return Ok(());
}

#[test]
fn bold_brackets_19_21() -> Result<()> {
    // Nemeth Example 19-21: boldface brackets.
    let expr = "<math><mo mathvariant='bold'>[</mo><mi>x</mi><mo mathvariant='bold'>]</mo></math>";
    test_braille("Nemeth", expr, "⠸⠈⠷⠭⠸⠈⠾")?;
    return Ok(());
}

#[test]
fn bold_bars() -> Result<()> {
    // Nemeth 19-1: boldface single vertical bars.
    let expr = "<math><mo mathvariant='bold'>|</mo><mi>x</mi><mo mathvariant='bold'>|</mo></math>";
    test_braille("Nemeth", expr, "⠸⠳⠭⠸⠳")?;
    return Ok(());
}

#[test]
fn bold_double_bars_19_25() -> Result<()> {
    // Nemeth Example 19-25: boldface double vertical bars. Each bar has dots 456.
    let expr = "<math><mo mathvariant='bold'>‖</mo><mi>f</mi><mo mathvariant='bold'>‖</mo></math>";
    test_braille("Nemeth", expr, "⠸⠳⠸⠳⠋⠸⠳⠸⠳")?;
    return Ok(());
}

#[test]
fn bold_right_arrow() -> Result<()> {
    // Nemeth 22.1 and 22.3: a boldface right arrow has dots 456 before the shaft, and is not contracted.
    let expr = "<math><mi>a</mi><mo mathvariant='bold'>→</mo><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠀⠫⠸⠒⠒⠕⠀⠃")?;
    return Ok(());
}

#[test]
fn bold_vertical_arrow_22_1() -> Result<()> {
    // Nemeth Example 22-1: the direction comes before the arrow type. It is spaced as a comparison sign.
    let expr = "<math><mi>a</mi><mo mathvariant='bold'>↕</mo><mi>b</mi></math>";
    test_braille("Nemeth", expr, "⠁⠀⠫⠣⠸⠪⠒⠒⠕⠀⠃")?;
    return Ok(());
}

#[test]
fn undefined_bmp_char_is_four_hex_digits() -> Result<()> {
    // ≒ (U+2252) has no Nemeth braille. MathCAT spells it as \x2252: digits are lower cells after ⠐, with no numeric indicator.
    let expr = "<math><mi>x</mi><mo>≒</mo><mi>y</mi></math>";
    test_braille("Nemeth", expr, "⠭⠀⠸⠡⠭⠐⠆⠆⠢⠆⠀⠽")?;
    return Ok(());
}

#[test]
fn undefined_astral_char_is_six_hex_digits() -> Result<()> {
    // 😀 (U+1F600) is above U+FFFF, so it is \y01f600: six hex digits. The letter f comes between two runs of digits.
    let expr = "<math><mi>x</mi><mo>😀</mo><mi>y</mi></math>";
    test_braille("Nemeth", expr, "⠭⠸⠡⠽⠐⠴⠂⠋⠐⠖⠴⠴⠽")?;
    return Ok(());
}

#[test]
fn words_in_mi() -> Result<()> {
    // Each word is one mi with several letters. The braille is the same as when the words are mtext
    // (see SRE_Nemeth72 test_031 and UEB grade1_1_7_5_a).
    let expr = "<math><mi>velocity</mi><mo>=</mo><mfrac><mi>distance</mi><mi>time</mi></mfrac></math>";
    test_braille("Nemeth", expr, "⠧⠑⠇⠕⠉⠊⠞⠽⠀⠨⠅⠀⠹⠙⠊⠎⠞⠁⠝⠉⠑⠌⠞⠊⠍⠑⠼")?;
    return Ok(());
}

#[test]
fn decimal_comma() -> Result<()> {
    // NFB lesson 1.14: a decimal comma has the same braille as a decimal point
    let expr = "<math><mn>3,14</mn></math>";
    test_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠼⠒⠨⠂⠲")?;
    return Ok(());
}

#[test]
fn decimal_comma_with_digit_groups() -> Result<()> {
    // NFB lesson 1.13: the mark between groups of digits is dot 6, even if it is a period in print
    let expr = "<math><mn>1.234.567,5</mn></math>";
    test_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠼⠂⠠⠆⠒⠲⠠⠢⠖⠶⠨⠢")?;
    return Ok(());
}

#[test]
fn decimal_comma_before_punctuation() -> Result<()> {
    // Only the comma inside of the number is a decimal comma, and the period at the end is still a period
    let expr = "<math><mi>x</mi><mo>=</mo><mn>3,5</mn><mo>,</mo><mi>y</mi><mo>=</mo><mn>2</mn><mo>.</mo></math>";
    test_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠭⠀⠨⠅⠀⠼⠒⠨⠢⠠⠀⠽⠀⠨⠅⠀⠼⠆⠸⠲")?;
    return Ok(());
}

#[test]
fn decimal_comma_in_numeric_subscript() -> Result<()> {
    // A numeric subscript with a decimal comma has no level indicator (Rule 77)
    let expr = "<math><msub><mi>x</mi><mn>3,5</mn></msub></math>";
    test_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠭⠒⠨⠢")?;
    return Ok(());
}

#[test]
fn decimal_comma_bold() -> Result<()> {
    // A decimal comma in a bold number
    let expr = "<math><mn mathvariant='bold'>3,5</mn></math>";
    test_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠸⠼⠒⠨⠢")?;
    return Ok(());
}

#[test]
fn decimal_comma_before_repeating_digits() -> Result<()> {
    // The decimal comma is at the end of the mn because the digit after it has a dot over it
    let expr = "<math><mn>0,</mn><mover><mn>3</mn><mo>˙</mo></mover></math>";
    test_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠼⠴⠨⠐⠒⠣⠡⠻")?;
    return Ok(());
}

#[test]
fn decimal_comma_with_no_digits() -> Result<()> {
    // A decimal comma that is by itself because the only digit has a bar over it
    let expr = "<math><mn>,</mn><mover><mn>4</mn><mo>¯</mo></mover></math>";
    test_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠼⠨⠲⠱")?;
    return Ok(());
}

#[test]
fn decimal_comma_in_hexadecimal() -> Result<()> {
    // Like Nemeth 2022 Example 3-93, but with a decimal comma
    let expr = "<math><mn>FA9.B7C,0A</mn></math>";
    test_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠼⠋⠁⠔⠠⠃⠶⠉⠨⠴⠁")?;
    return Ok(());
}

#[test]
fn decimal_comma_in_fraction_after_number() -> Result<()> {
    // A fraction with a decimal in it isn't part of a mixed number
    let expr = "<math><mn>2</mn><mfrac><mn>1,5</mn><mn>2</mn></mfrac></math>";
    test_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], expr, "⠼⠆⠹⠂⠨⠢⠌⠆⠼")?;
    return Ok(());
}

#[test]
fn english_number_when_decimal_mark_is_comma() -> Result<()> {
    // Numbers in English style have the same braille whatever the preference is, because they show what their decimal mark is
    for (number, braille) in [("3.14", "⠼⠒⠨⠂⠲"), (".5", "⠼⠨⠢"), ("0.125", "⠼⠴⠨⠂⠆⠢"), ("1,234.5", "⠼⠂⠠⠆⠒⠲⠨⠢"), ("1,234,567", "⠼⠂⠠⠆⠒⠲⠠⠢⠖⠶")] {
        test_braille_prefs("Nemeth", vec![("DecimalSeparators", ","), ("BlockSeparators", ". ")], &format!("<math><mn>{number}</mn></math>"), braille)?;
    }
    return Ok(());
}

#[test]
fn decimal_point_in_mn_with_no_digits() -> Result<()> {
    // The decimal point is by itself because the only digit has a bar over it. The braille is the same as when it is in an mo.
    let expr = "<math><mn>.</mn><mover><mn>4</mn><mo>¯</mo></mover></math>";
    test_braille("Nemeth", expr, "⠼⠨⠲⠱")?;
    return Ok(());
}

#[test]
fn prime_pair_in_mrow_does_not_hang() -> Result<()> {
    // f'' with the primes in their own mrow inside another mrow used to loop forever (handle_pseudo_scripts returned the parent mrow, which got put inside itself).
    let expr = "<math><mrow><mi>f</mi><mrow><mo>′</mo><mo>′</mo></mrow></mrow></math>";
    test_braille("Nemeth", expr, "⠋⠄⠄")?;
    return Ok(());
}

#[test]
fn prime_pair_in_mrow_after_equals() -> Result<()> {
    // Same as above, but not at the start of the expression.
    let expr = "<math><mi>y</mi><mo>=</mo><mrow><mi>f</mi><mrow><mo>′</mo><mo>′</mo></mrow></mrow></math>";
    test_braille("Nemeth", expr, "⠽⠀⠨⠅⠀⠋⠄⠄")?;
    return Ok(());
}

/// Nemeth has nothing for an enclosing arrow, so only the contents are brailled. The words "up arrow" used to be in the braille.
#[test]
fn menclose_arrow() -> Result<()> {
    test_braille("Nemeth", "<math><menclose notation='uparrow'><mi>x</mi><mo>+</mo><mi>y</mi></menclose></math>", "⠭⠬⠽")?;
    test_braille("Nemeth", "<math><menclose notation='downarrow'><mi>x</mi><mo>+</mo><mi>y</mi></menclose></math>", "⠭⠬⠽")?;
    return Ok(());
}

/// An ms in parentheses with commas: it is text, so this isn't an enclosed list (Rule 10). Looking inside of it was a crash.
#[test]
fn ms_in_list() -> Result<()> {
    let expr = "<math><mrow><mo>(</mo><mi>a</mi><mo>,</mo><ms>b</ms><mo>)</mo></mrow></math>";
    test_braille("Nemeth", expr, "⠷⠰⠁⠠⠀⠄⠄⠃⠄⠄⠾")?;
    return Ok(());
}

/// An mrow with one child is kept if it has an intent. If the child is a fence, it was taken for a bracketed expression (a crash).
#[test]
fn single_fence_with_intent_in_list() -> Result<()> {
    let expr = "<math><mo>(</mo><mrow intent='bar'><mo>|</mo></mrow><mo>,</mo><mi>x</mi><mo>)</mo></math>";
    test_braille("Nemeth", expr, "⠷⠳⠠⠀⠭⠾")?;
    return Ok(());
}
