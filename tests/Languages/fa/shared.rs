//! Persian (fa): General notation: arithmetic operators, relations, numbers and decimal/block separators.
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// Purpose: Latin letters use Persian names; '+' is 'به اضافه' and '=' is 'مساوی'.
#[test]
fn addition_and_equals() -> Result<()> {
    let expr = r#"
        <math>
            <mi>x</mi>
            <mo>+</mo>
            <mi>y</mi>
            <mo>=</mo>
            <mn>2</mn>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "ایکس به اضافه وای; مساوی 2");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: '-' is 'منها' and an explicit '×' is 'ضرب در'.
#[test]
fn subtraction_and_times() -> Result<()> {
    let expr = r#"
        <math>
            <mi>a</mi>
            <mo>-</mo>
            <mi>b</mi>
            <mo>×</mo>
            <mi>c</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "اِی منها, بی ضرب در سی");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: '≤' and '<' drop the English copula 'is' and use 'کوچک‌تر'.
#[test]
fn inequalities() -> Result<()> {
    let expr = r#"
        <math>
            <mi>a</mi>
            <mo>≤</mo>
            <mi>b</mi>
            <mo>&lt;</mo>
            <mi>c</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "اِی کوچک‌تر یا مساوی, بی کوچک‌تر از سی");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: '≠' is 'نامساوی'.
#[test]
fn not_equal() -> Result<()> {
    let expr = r#"
        <math>
            <mi>a</mi>
            <mo>≠</mo>
            <mi>b</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "اِی نامساوی بی");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: '∈' and '∉' are 'عضو' and 'عضو نیست'.
#[test]
fn element_of() -> Result<()> {
    let expr = r#"
        <math>
            <mi>x</mi>
            <mo>∈</mo>
            <mi>A</mi>
            <mo>,</mo>
            <mi>y</mi>
            <mo>∉</mo>
            <mi>B</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "ایکس عضو اِی بزرگ; ویرگول; وای عضو نیست بی بزرگ");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: |x| is 'قدر مطلق'.
#[test]
fn absolute_value() -> Result<()> {
    let expr = r#"
        <math>
            <mo>|</mo>
            <mi>x</mi>
            <mo>|</mo>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "قدر مطلق ایکس");
}

/// Purpose: '!' after a number is 'فاکتوریل' and '%' is 'درصد'.
#[test]
fn factorial_and_percent() -> Result<()> {
    let expr = r#"
        <math>
            <mn>5</mn>
            <mo>!</mo>
            <mo>+</mo>
            <mn>12</mn>
            <mo>%</mo>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "5 فاکتوریل, به اضافه, 12 درصد");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: 'fa' uses '.' as decimal separator (src/prefs.rs), so 2.5 stays one number.
#[test]
fn decimal_point() -> Result<()> {
    let expr = r#"
        <math>
            <mn>2.5</mn>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "2.5");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: ',' is a block separator for 'fa', so 1,000 is the number 1000.
#[test]
fn thousands_separator() -> Result<()> {
    let expr = r#"
        <math>
            <mn>1,000</mn>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "1000");
}

/// Purpose: End-to-end check combining fraction, ±, root and powers.
#[test]
fn quadratic_formula() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mrow>
                    <mo>-</mo>
                    <mi>b</mi>
                    <mo>±</mo>
                    <msqrt>
                        <msup>
                            <mi>b</mi>
                            <mn>2</mn>
                        </msup>
                        <mo>-</mo>
                        <mn>4</mn>
                        <mi>a</mi>
                        <mi>c</mi>
                    </msqrt>
                </mrow>
                <mrow>
                    <mn>2</mn>
                    <mi>a</mi>
                </mrow>
            </mfrac>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "کسر, منفی بی, به اضافه یا منها; جذر بی به توان دو, منها, 4 اِی سی, پایان جذر; بر, 2 اِی, پایان کسر");
}

#[test]
fn mmultiscripts_empty_slots() -> Result<()> {
    for (scripts, expected) in [
        ("<mn>1</mn><none/><mprescripts/><none/><mn>2</mn>", "ایکس پیش‌بالانویس 2, اندیس 1"),
        ("<none/><mn>2</mn><mprescripts/><mn>1</mn><none/>", "ایکس پیش‌اندیس 1, بالانویس 2"),
        ("<none/><none/><mprescripts/><none/><none/>", "ایکس"),
        (
            "<none/><none/><mn>1</mn><none/><mprescripts/><none/><none/><none/><mn>2</mn>",
            "ایکس پیش‌بالانویس 2, اندیس 1",
        ),
        (
            "<mn>1</mn><mn>2</mn><mprescripts/><mn>3</mn><mn>4</mn>",
            "ایکس پیش‌اندیس 3 و پیش‌بالانویس 4, اندیس 1 و بالانویس 2",
        ),
    ] {
        let expr = format!("<math><mmultiscripts><mi>x</mi>{scripts}</mmultiscripts></math>");
        for style in ["SimpleSpeak", "ClearSpeak"] {
            test("fa", style, &expr, expected)?;
        }
    }
    return Ok(());
}

#[test]
fn persian_and_arabic_root_indices() -> Result<()> {
    for (expr, expected) in [
        ("<math><mroot><mi>x</mi><mn>۳</mn></mroot></math>", "ریشه سوم ایکس"),
        ("<math><mroot><mi>x</mi><mn>٣</mn></mroot></math>", "ریشه سوم ایکس"),
        ("<math><mroot><mi>x</mi><mn>۵</mn></mroot></math>", "ریشه پنجم ایکس"),
        ("<math><mroot><mi>x</mi><mn>١٢</mn></mroot></math>", "ریشه دوازدهم ایکس"),
    ] {
        for style in ["SimpleSpeak", "ClearSpeak"] {
            test("fa", style, expr, expected)?;
        }
    }
    return Ok(());
}

#[test]
fn decimal_separators() -> Result<()> {
    for style in ["SimpleSpeak", "ClearSpeak"] {
        test("fa", style, "<math><mn>1,234.56</mn></math>", "1234.56")?;
        test("fa", style, "<math><mn>۲.۵</mn></math>", "۲.۵")?;
        test("fa", style, "<math><mn>۲٫۵</mn></math>", "۲٫۵")?;
        test_prefs("fa", style, vec![("DecimalSeparator", ",")], "<math><mn>2,5</mn></math>", "2,5")?;
    }
    return Ok(());
}

/// The Persian decimal mark (٫) and group mark (٬) are part of a number, also when they are separate elements.
#[test]
fn persian_number_marks() -> Result<()> {
    for style in ["SimpleSpeak", "ClearSpeak"] {
        test("fa", style, "<math><mn>۳</mn><mo>٫</mo><mn>۱۴</mn></math>", "۳٫۱۴")?;
        test("fa", style, "<math><mn>۱٬۲۳۴٫۵</mn></math>", "۱۲۳۴٫۵")?;
        test("fa", style, "<math><mn>۱</mn><mo>٬</mo><mn>۲۳۴</mn></math>", "۱۲۳۴")?;
    }
    return Ok(());
}

#[test]
fn compound_unicode_subscripts() -> Result<()> {
    for (expr, expected) in [
        ("<math><mi>x₋₁</mi></math>", "ایکس اندیس منفی 1"),
        ("<math><mi>xₙ₊₁</mi></math>", "ایکس اندیس اِن به اضافه 1"),
        ("<math><mi>xₙ₋₁₂</mi></math>", "ایکس اندیس اِن منها 12"),
        ("<math><mi>xᵢⱼ</mi></math>", "ایکس اندیس آی جِی"),
    ] {
        for style in ["SimpleSpeak", "ClearSpeak"] {
            test("fa", style, expr, expected)?;
        }
    }
    return Ok(());
}

#[test]
fn named_functions_and_minutes() -> Result<()> {
    for style in ["SimpleSpeak", "ClearSpeak"] {
        for (name, expected) in [
            ("arcsin", "آرْک‌سینوس, ایکس"),
            ("arccos", "آرْک‌کُسینوس, ایکس"),
            ("arctan", "آرْک‌تانژانْت, ایکس"),
            ("arccot", "آرْک‌کُتانْژانْت, ایکس"),
            ("det", "دِتِرْمینان, ایکس"),
            ("min", "کمینه ایکس"),
            ("max", "بیشینه ایکس"),
            ("gcd", "بزرگ‌ترین مَقْسوم‌عَلَیْهِ مشترک; ایکس"),
            ("lcm", "کوچک‌ترین مَضْرَبِ مشترک; ایکس"),
        ] {
            let expr = format!("<math><mi>{name}</mi><mo>&#x2061;</mo><mi>x</mi></math>");
            test_prefs("fa", style, vec![("Verbosity", "Verbose")], &expr, expected)?;
        }
        test("fa", style, "<math><mn>5</mn><mi>min</mi></math>", "5 دقیقه")?;
        test("fa", style, r#"<math><mn>5</mn><mi intent=":unit">min</mi></math>"#, "5 دقیقه")?;
    }
    return Ok(());
}

#[test]
fn unicode_exponents_and_indices() -> Result<()> {
    for (expr, expected) in [
        ("<math><mi>x⁻¹²</mi></math>", "ایکس به توان منفی 12"),
        ("<math><mi>x¹²</mi></math>", "ایکس به توان 12"),
        ("<math><mi>x₂²</mi></math>", "ایکس اندیس 2 به توان دو"),
        ("<math><mi>xₙ²</mi></math>", "ایکس اندیس اِن به توان دو"),
        ("<math><mi>x₁₂</mi></math>", "ایکس اندیس 12"),
        ("<math><mi>xᵢ</mi></math>", "ایکس اندیس آی"),
        ("<math><mi>x</mi><mi>₁</mi><mi>₂</mi></math>", "ایکس اندیس 12"),
    ] {
        for style in ["SimpleSpeak", "ClearSpeak"] {
            test("fa", style, expr, expected)?;
        }
    }
    return Ok(());
}

#[test]
fn counted_script_pairs() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>x</mi><mn>1</mn><none/><mn>2</mn><none/>
        <mprescripts/><mn>3</mn><none/><mn>4</mn><none/></mmultiscripts></math>";
    return test("fa", "SimpleSpeak", expr,
        "ایکس با 2 پیش‌نویس, پیش‌اندیس 3, پیش‌اندیس 4 و با 2 پس‌نویس, اندیس 1 اندیس 2");
}

#[test]
fn radical_notation_and_square_root() -> Result<()> {
    let enclosure = r#"<math><menclose notation="radical"><mi>x</mi></menclose></math>"#;
    test("fa", "SimpleSpeak", enclosure, "رادیکال, دربرگرفته با ایکس")?;
    return test("fa", "SimpleSpeak", "<math><msqrt><mi>x</mi></msqrt></math>", "جذر ایکس");
}

/// Purpose: a menclose with only a line on the top and/or bottom is spoken like a bar over and/or under its contents.
#[test]
fn menclose_top_and_bottom_lines() -> Result<()> {
    // NEEDS VERIFICATION by a Persian speaker
    test("fa", "SimpleSpeak", "<math><menclose notation='top'><mi>x</mi></menclose></math>",
        "ایکس خط")?;
    // NEEDS VERIFICATION by a Persian speaker
    test("fa", "SimpleSpeak", "<math><menclose notation='bottom'><mfrac><mn>3</mn><mn>2</mn></mfrac></menclose></math>",
        "عبارت 3 دوم با خط پایین")?;
    // NEEDS VERIFICATION by a Persian speaker
    test("fa", "SimpleSpeak", "<math><menclose notation='top bottom'><mfrac><mn>3</mn><mn>2</mn></mfrac></menclose></math>",
        "عبارت 3 دوم با خط پایین و خط بالا")?;
    return Ok(());
}

/// dy/dx, d/dx y, and the same with "∂" are derivatives. The words are in "Phrases" in definitions.yaml.
/// With a "+" after the fraction, there is nothing to differentiate, so it is just a fraction.
#[test]
fn leibniz_derivatives() -> Result<()> {
    let first = "<math><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>";
    test("fa", "SimpleSpeak", first, "مشتق وای نسبت به ایکس")?;
    let second = "<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test("fa", "SimpleSpeak", second, "مشتق دوم وای نسبت به ایکس")?;
    let fifth = "<math><mfrac><mrow><msup><mi>d</mi><mn>5</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>5</mn></msup></mrow></mfrac></math>";
    test("fa", "SimpleSpeak", fifth, "مشتق پنجم وای نسبت به ایکس")?;
    let nth = "<math><mfrac><msup><mi>d</mi><mi>n</mi></msup><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("fa", "SimpleSpeak", nth, "مشتق مرتبه اِن از وای نسبت به ایکس")?;
    let partial_first = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mi>y</mi></math>";
    test("fa", "SimpleSpeak", partial_first, "مشتق جزئی وای نسبت به ایکس")?;
    let partial_second = "<math><mfrac><mrow><msup><mo>∂</mo><mn>2</mn></msup><mi>y</mi></mrow><mrow><mo>∂</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>";
    test("fa", "SimpleSpeak", partial_second, "مشتق جزئی دوم وای نسبت به ایکس")?;
    let partial_nth = "<math><mfrac><msup><mo>∂</mo><mi>n</mi></msup><mrow><mo>∂</mo><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("fa", "SimpleSpeak", partial_nth, "مشتق جزئی مرتبه اِن از وای نسبت به ایکس")?;
    let plus = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mo>+</mo><mi>y</mi></math>";
    test("fa", "SimpleSpeak", plus, "کسر, مشتق جزئی بر, مشتق جزئی ایکس, پایان کسر; به اضافه وای")?;
    return Ok(());
}
