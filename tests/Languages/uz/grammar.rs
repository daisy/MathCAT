//! Independently specified Uzbek expectations for native-speaker review.

use anyhow::Result;
use crate::common::{test, test_prefs};

/// A single decimal digit denotes tenths.
#[test]
fn decimal_tenths() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mn>8,3</mn></math>"#,
        "sakkiz butun oʻndan uch");
}

/// The denominator makes two leading fractional zeros audible.
#[test]
fn decimal_thousandths() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mn>0,004</mn></math>"#,
        "nol butun mingdan toʻrt");
}

/// The fractional numerator has two spoken words.
#[test]
fn decimal_hundredths_multi_digit() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mn>25,41</mn></math>"#,
        "yigirma besh butun yuzdan qirq bir");
}

/// Written trailing zeros remain separate digits.
#[test]
fn decimal_written_precision() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mn>4,500</mn></math>"#,
        "toʻrt vergul 5 0 0");
}

/// A zero after the decimal separator is explicit.
#[test]
fn decimal_zero_fraction() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mn>12,0</mn></math>"#,
        "oʻn ikki vergul 0");
}

/// Longer fractional strings retain every written digit.
#[test]
fn decimal_beyond_thousandths() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mn>1,0037</mn></math>"#,
        "bir vergul 0 0 3 7");
}

/// The missing integer part denotes zero.
#[test]
fn decimal_without_integer() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mn>,05</mn></math>"#,
        "nol butun yuzdan besh");
}

/// The sign applies to the whole fraction.
#[test]
fn decimal_negative_zero() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mn>−0,04</mn></math>"#,
        "minus nol butun yuzdan toʻrt");
}

/// Group separators do not alter place value.
#[test]
fn decimal_grouped_integer() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mn>1&#x202F;234,05</mn></math>"#,
        "bir ming ikki yuz oʻttiz toʻrt butun yuzdan besh");
}

/// Verbose speech preserves a digit-by-digit reading.
#[test]
fn decimal_verbosity() -> Result<()> {
    return test_prefs("uz", "SimpleSpeak", vec![("Verbosity", "Verbose")],
        r#"<math><mn>5,06</mn></math>"#,
        "besh vergul 0 6");
}

/// Genitive attaches to the first term and dative to the second.
#[test]
fn ratio_variable_terms() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mi>a</mi><mo>∶</mo><mi>b</mi></mrow></math>"#,
        "aning bega nisbati");
}

/// The dative suffix assimilates after qirq.
#[test]
fn ratio_qirq_assimilation() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mn>9</mn><mo>:</mo><mn>140</mn></mrow></math>"#,
        "toʻqqizning yuz qirqqa nisbati");
}

/// Complex terms have explicitly identified roles.
#[test]
fn ratio_compound() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mrow><mo>(</mo><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mo>)</mo></mrow><mo>∶</mo><mi>c</mi></mrow></math>"#,
        "nisbat, birinchi had qavs ochildi a plus be qavs yopildi ikkinchi had se nisbat oxiri");
}

/// Qirq takes the assimilated dative.
#[test]
fn equality_qirq_assimilation() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mi>x</mi><mo>=</mo><mn>40</mn></mrow></math>"#,
        "iks qirqqa teng");
}

/// The ablative suffix stays dan.
#[test]
fn equality_ablative_qirq() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mi>x</mi><mo>&lt;</mo><mn>40</mn></mrow></math>"#,
        "iks qirqdan kichik");
}

/// The word ancha preserves the extra comparison information.
#[test]
fn comparison_much_less() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mi>a</mi><mo>≪</mo><mi>b</mi></mrow></math>"#,
        "a bedan ancha kichik");
}

/// The direction of strict comparison is preserved.
#[test]
fn comparison_much_greater() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mi>a</mi><mo>≫</mo><mi>b</mi></mrow></math>"#,
        "a bedan ancha katta");
}

/// The whole sum is the right operand.
#[test]
fn comparison_compound_right() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mi>x</mi><mo>&lt;</mo><mrow><mi>y</mi><mo>+</mo><mn>5</mn></mrow></mrow></math>"#,
        "iks quyidagi ifodadan igrek plus besh ifoda oxiri kichik");
}

/// A chain stays in written order, with both comparisons present.
#[test]
fn comparison_chained() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mn>1</mn><mo>&lt;</mo><mi>x</mi><mo>≤</mo><mn>5</mn></mrow></math>"#,
        "bir kichik iks kichik yoki teng besh");
}

/// A descending chain keeps the inclusive bound.
#[test]
fn comparison_chained_greater() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mn>9</mn><mo>&gt;</mo><mi>x</mi><mo>≥</mo><mn>0</mn></mrow></math>"#,
        "toʻqqiz katta iks katta yoki teng nol");
}

/// Explicit parentheses distinguish a grouped relation from a chain.
#[test]
fn comparison_enclosed_chain() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mi>x</mi><mo>≤</mo><mrow><mo>(</mo><mrow><mi>y</mi><mo>&lt;</mo><mn>5</mn></mrow><mo>)</mo></mrow></mrow></math>"#,
        "iks quyidagi ifodadan qavs ochildi igrek beshdan kichik qavs yopildi ifoda oxiri kichik yoki unga teng");
}

/// A written multiplication sign is always read in SimpleSpeak.
#[test]
fn typed_middle_dot() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mn>5</mn><mo>⋅</mo><mi>x</mi></mrow></math>"#,
        "besh koʻpaytirish iks");
}

/// A written asterisk is not elided as juxtaposition.
#[test]
fn typed_asterisk() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mn>2</mn><mo>*</mo><mi>x</mi></mrow></math>"#,
        "ikki koʻpaytirish iks");
}

/// A nontrivial power keeps an audible multiplication between coefficient and base.
#[test]
fn implicit_complex_power() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mn>2</mn><msup><mi>x</mi><mrow><mn>1</mn><mo>+</mo><mi>y</mi></mrow></msup></mrow></math>"#,
        "ikki koʻpaytirish iks daraja koʻrsatkichi bir plus igrek daraja oxiri");
}

/// A named constant stays distinct from numerical adjectives.
#[test]
fn implicit_constant() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mn>2</mn><mi>ⅈ</mi></mrow></math>"#,
        "ikki koʻpaytirish mavhum birlik");
}

/// Dative suffixes follow the final spoken sound, not the written digit.
#[test]
fn dative_after_ellik() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>x</mi><mo>=</mo><mn>50</mn></math>", "iks ellikka teng")?;
    test("uz", "SimpleSpeak", "<math><mi>x</mi><mo>∶</mo><mn>150</mn></math>", "iksning yuz ellikka nisbati")?;
    return test("uz", "SimpleSpeak", "<math><mi>x</mi><mo>&lt;</mo><mn>50</mn></math>", "iks ellikdan kichik");
}

/// Igrek and cheksizlik take -ka in both plain and styled notation.
#[test]
fn dative_after_symbol_ending_in_k() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>x</mi><mo>=</mo><mi>y</mi></math>", "iks igrekka teng")?;
    test("uz", "SimpleSpeak", "<math><mi>x</mi><mo>∶</mo><mi>𝑦</mi></math>", "iksning igrekka nisbati")?;
    return test("uz", "SimpleSpeak", "<math><mi>x</mi><mo>=</mo><mo>∞</mo></math>", "iks cheksizlikka teng");
}

/// Latin-1 fractions have the same readings as the equivalent mfrac elements.
#[test]
fn single_glyph_fractions() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mn>¼</mn></math>", "toʻrtdan bir")?;
    test("uz", "SimpleSpeak", "<math><mn>½</mn></math>", "ikkidan bir")?;
    return test("uz", "SimpleSpeak", "<math><mn>¾</mn></math>", "toʻrtdan uch");
}

/// A fraction written inside an mn is part of the number, not a product.
#[test]
fn mixed_single_token_fraction() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mn>2½</mn></math>", "ikki butun ikkidan bir")?;
    test("uz", "SimpleSpeak", "<math><mn>𝟚½</mn></math>", "ikki butun ikkidan bir")?;
    test("uz", "SimpleSpeak", "<math><mn>1 234⅔</mn></math>", "bir ming ikki yuz oʻttiz toʻrt butun uchdan ikki")?;
    test("uz", "SimpleSpeak", "<math><mn>−2⅚</mn></math>", "minus ikki butun oltidan besh")?;
    test("uz", "SimpleSpeak", "<math><mn>+4½</mn></math>", "plus toʻrt butun ikkidan bir")?;
    test("uz", "SimpleSpeak", "<math><mn>1234⅔</mn></math>", "bir ming ikki yuz oʻttiz toʻrt butun uchdan ikki")?;
    return test("uz", "SimpleSpeak", "<math><mn>2</mn><mo>×</mo><mn>¾</mn></math>",
        "ikki koʻpaytirish toʻrtdan uch");
}
