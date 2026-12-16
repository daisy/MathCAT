//! Draft Uzbek speech expectations for native-speaker review.

use crate::common::{test, test_prefs};
use anyhow::Result;

/// Check the Uzbek reading of zero.
#[test]
fn zero() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>0</mn></math>"#,
        "nol");
}

/// Check the Uzbek reading of one.
#[test]
fn one() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>1</mn></math>"#,
        "bir");
}

/// Check the Uzbek reading of ten.
#[test]
fn ten() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>10</mn></math>"#,
        "oʻn");
}

/// Check the Uzbek reading of teen.
#[test]
fn teen() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>19</mn></math>"#,
        "oʻn toʻqqiz");
}

/// Check the Uzbek reading of tens and ones.
#[test]
fn tens_and_ones() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>27</mn></math>"#,
        "yigirma yetti");
}

/// Check the Uzbek reading of hundred.
#[test]
fn hundred() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>100</mn></math>"#,
        "yuz");
}

/// Check the Uzbek reading of with zero tens.
#[test]
fn with_zero_tens() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>204</mn></math>"#,
        "ikki yuz toʻrt");
}

/// Check the Uzbek reading of with zero ones.
#[test]
fn with_zero_ones() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>480</mn></math>"#,
        "toʻrt yuz sakson");
}

/// Check the Uzbek reading of thousands.
#[test]
fn thousands() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>3405</mn></math>"#,
        "uch ming toʻrt yuz besh");
}

/// Check the Uzbek reading of large with zeros.
#[test]
fn large_with_zeros() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>1&#x202F;002&#x202F;030</mn></math>"#,
        "bir million ikki ming oʻttiz");
}

/// Check the Uzbek reading of hundred billions.
#[test]
fn hundred_billions() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>101000000900</mn></math>"#,
        "yuz bir milliard toʻqqiz yuz");
}

/// Check the Uzbek reading of trillions.
#[test]
fn trillions() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>5000000000008</mn></math>"#,
        "besh trillion sakkiz");
}

/// Check the Uzbek reading of digits beyond trillions.
#[test]
fn digits_beyond_trillions() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>1000000000000000</mn></math>"#,
        "raqamlar 1 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0");
}

/// Check the Uzbek reading of negative number.
#[test]
fn negative_number() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>−</mo><mn>15</mn></mrow></math>"#,
        "minus oʻn besh");
}

/// Check the Uzbek reading of signed numeric token.
#[test]
fn signed_numeric_token() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>−32</mn></math>"#,
        "minus oʻttiz ikki");
}

/// Check the Uzbek reading of explicit positive sign.
#[test]
fn explicit_positive_sign() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>+</mo><mn>15</mn></mrow></math>"#,
        "plus oʻn besh");
}

/// Check the Uzbek reading of decimal with leading fractional zero.
#[test]
fn decimal_with_leading_fractional_zero() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>7,05</mn></math>"#,
        "yetti butun yuzdan besh");
}

/// Check the Uzbek reading of decimal with trailing fractional zero.
#[test]
fn decimal_with_trailing_fractional_zero() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>0,50</mn></math>"#,
        "nol vergul 5 0");
}

/// Check the Uzbek reading of negative decimal.
#[test]
fn negative_decimal() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>−</mo><mn>2,5</mn></mrow></math>"#,
        "minus ikki butun oʻndan besh");
}

/// Check the Uzbek reading of decimal period preference.
#[test]
fn decimal_period_preference() -> Result<()> {
    return test_prefs("uz", "SimpleSpeak", vec![("DecimalSeparator", ".")],
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>1.25</mn></math>"#,
        "bir butun yuzdan yigirma besh");
}

/// Check the Uzbek reading of addition.
#[test]
fn addition() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mn>1</mn><mo>+</mo><mn>2</mn></mrow></math>"#,
        "bir plus ikki");
}

/// Check the Uzbek reading of subtraction.
#[test]
fn subtraction() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mn>5</mn><mo>−</mo><mn>3</mn></mrow></math>"#,
        "besh minus uch");
}

/// Check the Uzbek reading of multiplication.
#[test]
fn multiplication() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mn>2</mn><mo>×</mo><mn>3</mn></mrow></math>"#,
        "ikki koʻpaytirish uch");
}

/// Check the Uzbek reading of multiplication dot.
#[test]
fn multiplication_dot() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mn>2</mn><mo>⋅</mo><mn>3</mn></mrow></math>"#,
        "ikki koʻpaytirish uch");
}

/// Check the Uzbek reading of division sign.
#[test]
fn division_sign() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mn>8</mn><mo>÷</mo><mn>2</mn></mrow></math>"#,
        "sakkiz boʻlish ikki");
}

/// Check the Uzbek reading of division slash.
#[test]
fn division_slash() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>a</mi><mo>/</mo><mi>b</mi></mrow></math>"#,
        "a boʻlish be");
}

/// Check the Uzbek reading of ratio.
#[test]
fn ratio() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mn>3</mn><mo>:</mo><mn>2</mn></mrow></math>"#,
        "uchning ikkiga nisbati");
}

/// Check the Uzbek reading of percentage.
#[test]
fn percentage() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mn>25</mn><mo>%</mo></mrow></math>"#,
        "yigirma besh foiz");
}

/// Check the Uzbek reading of equality.
#[test]
fn equality() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>x</mi><mo>=</mo><mn>2</mn></mrow></math>"#,
        "iks ikkiga teng");
}

/// Check the Uzbek reading of inequality.
#[test]
fn inequality() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>a</mi><mo>≠</mo><mi>b</mi></mrow></math>"#,
        "a bega teng emas");
}

/// Check the Uzbek reading of less than.
#[test]
fn less_than() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>x</mi><mo>&lt;</mo><mn>5</mn></mrow></math>"#,
        "iks beshdan kichik");
}

/// Check the Uzbek reading of greater than.
#[test]
fn greater_than() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mn>9</mn><mo>&gt;</mo><mi>x</mi></mrow></math>"#,
        "toʻqqiz iksdan katta");
}

/// Check the Uzbek reading of less or equal.
#[test]
fn less_or_equal() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>x</mi><mo>≤</mo><mn>8</mn></mrow></math>"#,
        "iks sakkizdan kichik yoki unga teng");
}

/// Check the Uzbek reading of greater or equal.
#[test]
fn greater_or_equal() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>x</mi><mo>≥</mo><mn>0</mn></mrow></math>"#,
        "iks noldan katta yoki unga teng");
}

/// Check the Uzbek reading of approximation.
#[test]
fn approximation() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>π</mi><mo>≈</mo><mn>3,14</mn></mrow></math>"#,
        "pi quyidagi ifodaga uch butun yuzdan oʻn toʻrt ifoda oxiri taqriban teng");
}

/// Check the Uzbek reading of parentheses.
#[test]
fn parentheses() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mn>2</mn><mo>×</mo><mrow><mo>(</mo><mrow><mn>3</mn><mo>+</mo><mn>4</mn></mrow><mo>)</mo></mrow></mrow></math>"#,
        "ikki koʻpaytirish qavs ochildi uch plus toʻrt qavs yopildi");
}

/// Check the Uzbek reading of coefficient.
#[test]
fn coefficient() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mn>3</mn><mi>x</mi></mrow></math>"#,
        "uch iks");
}

/// Check the Uzbek reading of coefficient with parentheses.
#[test]
fn coefficient_with_parentheses() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mn>3</mn><mrow><mo>(</mo><mrow><mi>x</mi><mo>+</mo><mn>4</mn></mrow><mo>)</mo></mrow></mrow></math>"#,
        "uch koʻpaytirish qavs ochildi iks plus toʻrt qavs yopildi");
}

/// Check the Uzbek reading of minus before parentheses.
#[test]
fn minus_before_parentheses() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>−</mo><mrow><mo>(</mo><mrow><mi>a</mi><mo>−</mo><mi>b</mi></mrow><mo>)</mo></mrow></mrow></math>"#,
        "minus qavs ochildi a minus be qavs yopildi");
}

/// Check the Uzbek reading of factorial.
#[test]
fn factorial() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mn>5</mn><mo>!</mo></mrow></math>"#,
        "besh faktorial");
}

/// Check the Uzbek reading of latin letter x.
#[test]
fn latin_letter_x() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>x</mi></math>"#,
        "iks");
}

/// Check the Uzbek reading of latin letter y.
#[test]
fn latin_letter_y() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>y</mi></math>"#,
        "igrek");
}

/// Check the Uzbek reading of uppercase letter.
#[test]
fn uppercase_letter() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>A</mi></math>"#,
        "bosh harf a");
}

/// Check the Uzbek reading of unadorned greek.
#[test]
fn unadorned_greek() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>φ</mi></math>"#,
        "fi");
}

/// Check the Uzbek reading of greek variant.
#[test]
fn greek_variant() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>ϑ</mi></math>"#,
        "teta");
}

/// Check the Uzbek reading of fine grade whitespace.
#[test]
fn fine_grade_whitespace() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>12&#xA0;345</mn></math>"#,
        "oʻn ikki ming uch yuz qirq besh");
}

/// Check the Uzbek reading of large zero groups.
#[test]
fn large_zero_groups() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mn>1000000</mn></math>"#,
        "bir million");
}

/// Upstream canonicalizes the ASCII MathML apostrophe operator to a prime.
#[test]
fn ascii_prime() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>&#39;</mo></math>"#,
        "shtrix");
}

/// Check the Uzbek reading of apostrophe modifier.
#[test]
fn apostrophe_modifier() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>&#x02BC;</mo></math>"#,
        "tutuq belgisi");
}

/// Check the Uzbek reading of apostrophe upper modifier.
#[test]
fn apostrophe_upper_modifier() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>&#x02BB;</mo></math>"#,
        "tutuq belgisi");
}

/// Check the Uzbek reading of apostrophe right quote.
#[test]
fn apostrophe_right_quote() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>&#x2019;</mo></math>"#,
        "tutuq belgisi");
}

/// Check the Uzbek reading of full unicode.
#[test]
fn full_unicode() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>a</mi><mo>∝</mo><mi>b</mi></mrow></math>"#,
        "a proporsional be");
}

/// The mathematical italic letter and styled digits name the underlying symbols.
#[test]
fn mathematical_alphabet() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mi>𝑥</mi><mo>+</mo><mi>𝜋</mi><mo>+</mo><mn>𝟛𝟚</mn></math>"#,
        "iks plus pi plus oʻttiz ikki");
}

/// A bold variable's style is announced at verbose settings.
#[test]
fn bold_variable() -> Result<()> {
    return test_prefs("uz", "SimpleSpeak", vec![("Verbosity", "Verbose")],
        r#"<math><mi>𝐱</mi></math>"#, "qalin iks");
}
