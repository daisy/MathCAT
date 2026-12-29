//! Independently specified Uzbek expectations for native-speaker review.

use anyhow::Result;
use crate::common::test;

/// The sum in the base is delimited before the exponent.
#[test]
fn square_group() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><msup><mrow><mo>(</mo><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mo>)</mo></mrow><mn>2</mn></msup></math>"#,
        "asos qavs ochildi a plus be qavs yopildi daraja koʻrsatkichi ikki");
}

/// Only the second addend is squared.
#[test]
fn square_second_only() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mi>a</mi><mo>+</mo><msup><mi>b</mi><mn>2</mn></msup></mrow></math>"#,
        "a plus be kvadrati");
}

/// Minus precedes the squared term.
#[test]
fn minus_outside_power() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mo>−</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></math>"#,
        "minus iks kvadrati");
}

/// The negative variable is the entire base.
#[test]
fn minus_inside_power() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><msup><mrow><mo>(</mo><mrow><mo>−</mo><mi>x</mi></mrow><mo>)</mo></mrow><mn>2</mn></msup></math>"#,
        "asos qavs ochildi minus iks qavs yopildi daraja koʻrsatkichi ikki");
}

/// Both addends are in the parentheses after the function name.
#[test]
fn sin_entire_argument() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mi>sin</mi><mo>⁡</mo><mrow><mo>(</mo><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>)</mo></mrow></mrow></math>"#,
        "sinus argumenti qavs ochildi iks plus igrek qavs yopildi");
}

/// The addition follows the closing parenthesis.
#[test]
fn sin_then_addition() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mrow><mi>sin</mi><mo>⁡</mo><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow></mrow><mo>+</mo><mi>y</mi></mrow></math>"#,
        "sinus argumenti qavs ochildi iks qavs yopildi plus igrek");
}

/// Both terms occur before the end of the fraction.
#[test]
fn denominator_entire_sum() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mfrac><mn>1</mn><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow></mfrac></math>"#,
        "kasr, surati bir maxraji iks plus bir kasr oxiri");
}

/// The final addend follows the end of the fraction.
#[test]
fn denominator_then_addition() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mfrac><mn>1</mn><mi>x</mi></mfrac><mo>+</mo><mn>1</mn></mrow></math>"#,
        "kasr, surati bir maxraji iks kasr oxiri plus bir");
}

/// Juxtaposition with a proper fraction denotes a mixed number.
#[test]
fn mixed_number() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mn>2</mn><mfrac><mn>1</mn><mn>3</mn></mfrac></mrow></math>"#,
        "ikki butun uchdan bir");
}

/// The minus applies to the complete fraction.
#[test]
fn negative_fraction() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mo>−</mo><mfrac><mn>1</mn><mn>3</mn></mfrac></mrow></math>"#,
        "minus uchdan bir");
}

/// Each differential belongs to its own integral.
#[test]
fn nested_integral_variables() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mo>∫</mo><mrow><mo>(</mo><mrow><mo>∫</mo><mi>x</mi><mi>y</mi><mi>ⅆ</mi><mi>y</mi></mrow><mo>)</mo></mrow><mi>ⅆ</mi><mi>x</mi></mrow></math>"#,
        "integral integral ostida qavs ochildi integral integral ostida iks koʻpaytirish igrek differensial igrek integral oxiri qavs yopildi differensial iks integral oxiri");
}

/// The entire parenthesized operand lies under the limit.
#[test]
fn limit_group() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><munder><mi>lim</mi><mrow><mi>x</mi><mo>→</mo><mn>0</mn></mrow></munder><mrow><mo>(</mo><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow><mo>)</mo></mrow></mrow></math>"#,
        "limit, sharti iks nolga intiladi shart oxiri ifoda qavs ochildi iks plus bir qavs yopildi limit oxiri");
}

/// The quantifier restricts x to the real-number domain.
#[test]
fn universal_domain() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mo>∀</mo><mi>x</mi><mo>∈</mo><mi>ℝ</mi></mrow></math>"#,
        "haqiqiy sonlar toʻplamidan olingan har bir iks uchun");
}

/// The first set is strictly contained in the second.
#[test]
fn proper_subset() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mi>A</mi><mo>⊊</mo><mi>B</mi></mrow></math>"#,
        "bosh harf a bosh harf bening qatʼiy qism toʻplami");
}

/// The biconditional is stronger than one implication.
#[test]
fn equivalence() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mi>p</mi><mo>⇔</mo><mi>q</mi></mrow></math>"#,
        "pe faqat va faqat shunda qu");
}

/// Existence is restricted to the integers.
#[test]
fn existential_domain() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mo>∃</mo><mrow><mi>x</mi><mo>∈</mo><mi>ℤ</mi></mrow></mrow></math>"#,
        "butun sonlar toʻplamidan iks mavjud");
}

/// Negation applies to the existence claim.
#[test]
fn negative_existential_domain() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mo>∄</mo><mrow><mi>x</mi><mo>∈</mo><mi>ℚ</mi></mrow></mrow></math>"#,
        "ratsional sonlar toʻplamidan iks mavjud emas");
}

/// The right operand is the condition.
#[test]
fn reverse_implication() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mi>p</mi><mo>⇐</mo><mi>q</mi></mrow></math>"#,
        "agar qu boʻlsa, u holda pe");
}

/// Negation governs the disjunction inside parentheses.
#[test]
fn binary_negation() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mo>¬</mo><mrow><mo>(</mo><mrow><mi>p</mi><mo>∨</mo><mi>q</mi></mrow><mo>)</mo></mrow></mrow></math>"#,
        "inkor qavs ochildi pe yoki qu qavs yopildi");
}

/// The final addend follows the summation.
#[test]
fn sum_then_addition() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mo>∑</mo><mi>x</mi><mo>+</mo><mi>y</mi></mrow></math>"#,
        "yigʻindi ifoda iks yigʻindi oxiri plus igrek");
}

/// The complete parenthesized sum is the operand.
#[test]
fn sum_over_addition() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mo>∑</mo><mrow><mo>(</mo><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>)</mo></mrow></mrow></math>"#,
        "yigʻindi ifoda qavs ochildi iks plus igrek qavs yopildi yigʻindi oxiri");
}

/// The product boundary comes before the addition.
#[test]
fn product_then_addition() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mo>∏</mo><mi>x</mi><mo>+</mo><mi>y</mi></mrow></math>"#,
        "koʻpaytma ifoda iks koʻpaytma oxiri plus igrek");
}

/// A named determinant carries no invented dimensions.
#[test]
fn named_determinant() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mo>|</mo><mi>A</mi><mo>|</mo></mrow></math>"#,
        "bosh harf a determinanti");
}

/// The position of a blank cell is explicit.
#[test]
fn matrix_empty_cell() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mo>[</mo><mtable><mtr><mtd></mtd><mtd><mn>2</mn></mtd></mtr><mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr></mtable><mo>]</mo></mrow></math>"#,
        "matritsa ikki satr ikki ustun birinchi satr boʻsh katak keyingi katak ikki ikkinchi satr uch keyingi katak toʻrt matritsa oxiri");
}

/// An irregular table does not claim a false rectangular width.
#[test]
fn ragged_matrix() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mo>[</mo><mtable><mtr><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr></mtable><mo>]</mo></mrow></math>"#,
        "matritsa ikki satr birinchi satr bir ikkinchi satr uch keyingi katak toʻrt matritsa oxiri");
}

/// A general arrow is not automatically a limit.
#[test]
fn arrow_outside_limit() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow><mi>x</mi><mo>→</mo><mi>y</mi></mrow></math>"#,
        "iks oʻngga strelka igrek");
}
