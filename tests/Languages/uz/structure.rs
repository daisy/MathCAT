//! Draft Uzbek speech expectations for native-speaker review.

use crate::common::{test, test_prefs};
use anyhow::Result;

/// Check the Uzbek reading of half.
#[test]
fn half() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mn>1</mn><mn>2</mn></mfrac></math>"#,
        "ikkidan bir");
}

/// Check the Uzbek reading of two thirds.
#[test]
fn two_thirds() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mn>2</mn><mn>3</mn></mfrac></math>"#,
        "uchdan ikki");
}

/// Check the Uzbek reading of five sevenths.
#[test]
fn five_sevenths() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mn>5</mn><mn>7</mn></mfrac></math>"#,
        "yettidan besh");
}

/// Check the Uzbek reading of tenths.
#[test]
fn tenths() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mn>3</mn><mn>10</mn></mfrac></math>"#,
        "oʻndan uch");
}

/// Check the Uzbek reading of improper fraction.
#[test]
fn improper_fraction() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mn>11</mn><mn>8</mn></mfrac></math>"#,
        "sakkizdan oʻn bir");
}

/// Check the Uzbek reading of non small denominator.
#[test]
fn non_small_denominator() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mn>1</mn><mn>12</mn></mfrac></math>"#,
        "kasr, surati bir maxraji oʻn ikki kasr oxiri");
}

/// Check the Uzbek reading of fraction of variables.
#[test]
fn fraction_of_variables() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mi>a</mi><mi>b</mi></mfrac></math>"#,
        "kasr, surati a maxraji be kasr oxiri");
}

/// Check the Uzbek reading of zero denominator is read.
#[test]
fn zero_denominator_is_read() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mn>1</mn><mn>0</mn></mfrac></math>"#,
        "kasr, surati bir maxraji nol kasr oxiri");
}

/// Check the Uzbek reading of sum after fraction.
#[test]
fn sum_after_fraction() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mfrac><mi>a</mi><mi>b</mi></mfrac><mo>+</mo><mi>c</mi></mrow></math>"#,
        "kasr, surati a maxraji be kasr oxiri plus se");
}

/// Check the Uzbek reading of sum in numerator.
#[test]
fn sum_in_numerator() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>c</mi></mfrac></math>"#,
        "kasr, surati a plus be maxraji se kasr oxiri");
}

/// Check the Uzbek reading of sum before fraction.
#[test]
fn sum_before_fraction() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>a</mi><mo>+</mo><mfrac><mi>b</mi><mi>c</mi></mfrac></mrow></math>"#,
        "a plus kasr, surati be maxraji se kasr oxiri");
}

/// Check the Uzbek reading of sum in denominator.
#[test]
fn sum_in_denominator() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mi>a</mi><mrow><mi>b</mi><mo>+</mo><mi>c</mi></mrow></mfrac></math>"#,
        "kasr, surati a maxraji be plus se kasr oxiri");
}

/// Check the Uzbek reading of nested left fraction.
#[test]
fn nested_left_fraction() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mfrac><mi>a</mi><mi>b</mi></mfrac><mi>c</mi></mfrac></math>"#,
        "kasr, surati kasr, surati a maxraji be kasr oxiri maxraji se kasr oxiri");
}

/// Check the Uzbek reading of nested right fraction.
#[test]
fn nested_right_fraction() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mi>a</mi><mfrac><mi>b</mi><mi>c</mi></mfrac></mfrac></math>"#,
        "kasr, surati a maxraji kasr, surati be maxraji se kasr oxiri kasr oxiri");
}

/// Check the Uzbek reading of nested numeric fraction.
#[test]
fn nested_numeric_fraction() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mfrac><mn>1</mn><mn>2</mn></mfrac><mn>3</mn></mfrac></math>"#,
        "kasr, surati kasr, surati bir maxraji ikki kasr oxiri maxraji uch kasr oxiri");
}

/// Check the Uzbek reading of square.
#[test]
fn square() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mi>x</mi><mn>2</mn></msup></math>"#,
        "iks kvadrati");
}

/// Check the Uzbek reading of cube.
#[test]
fn cube() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mi>x</mi><mn>3</mn></msup></math>"#,
        "iks kubi");
}

/// Check the Uzbek reading of negative exponent.
#[test]
fn negative_exponent() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mi>x</mi><mrow><mo>−</mo><mn>3</mn></mrow></msup></math>"#,
        "iks daraja koʻrsatkichi minus uch daraja oxiri");
}

/// Check the Uzbek reading of fractional exponent.
#[test]
fn fractional_exponent() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mi>x</mi><mfrac><mn>1</mn><mn>2</mn></mfrac></msup></math>"#,
        "iks daraja koʻrsatkichi ikkidan bir daraja oxiri");
}

/// Check the Uzbek reading of sum in exponent.
#[test]
fn sum_in_exponent() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mi>x</mi><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow></msup></math>"#,
        "iks daraja koʻrsatkichi a plus be daraja oxiri");
}

/// Check the Uzbek reading of sum after exponent.
#[test]
fn sum_after_exponent() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><msup><mi>x</mi><mi>a</mi></msup><mo>+</mo><mi>b</mi></mrow></math>"#,
        "iks daraja koʻrsatkichi a plus be");
}

/// Check the Uzbek reading of sum in base.
#[test]
fn sum_in_base() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mrow><mo>(</mo><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mo>)</mo></mrow><mn>2</mn></msup></math>"#,
        "asos qavs ochildi a plus be qavs yopildi daraja koʻrsatkichi ikki");
}

/// Check the Uzbek reading of simple subscript.
#[test]
fn simple_subscript() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><msub><mi>x</mi><mn>2</mn></msub></math>"#,
        "iks indeks ikki");
}

/// Check the Uzbek reading of compound subscript.
#[test]
fn compound_subscript() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><msub><mi>x</mi><mrow><mi>i</mi><mo>+</mo><mn>1</mn></mrow></msub></math>"#,
        "iks indeks i plus bir indeks oxiri");
}

/// Check the Uzbek reading of subscript and power.
#[test]
fn subscript_and_power() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><msubsup><mi>x</mi><mi>i</mi><mn>2</mn></msubsup></math>"#,
        "iks indeks i daraja koʻrsatkichi ikki");
}

/// Check the Uzbek reading of root of atom.
#[test]
fn root_of_atom() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><msqrt><mi>a</mi></msqrt></math>"#,
        "kvadrat ildiz a");
}

/// Check the Uzbek reading of root then addition.
#[test]
fn root_then_addition() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><msqrt><mi>a</mi></msqrt><mo>+</mo><mi>b</mi></mrow></math>"#,
        "kvadrat ildiz a plus be");
}

/// Check the Uzbek reading of root of sum.
#[test]
fn root_of_sum() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><msqrt><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow></msqrt></math>"#,
        "kvadrat ildiz a plus be ildiz oxiri");
}

/// Check the Uzbek reading of cube root.
#[test]
fn cube_root() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mroot><mn>27</mn><mn>3</mn></mroot></math>"#,
        "kub ildiz yigirma yetti");
}

/// Check the Uzbek reading of indexed root.
#[test]
fn indexed_root() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mroot><mi>x</mi><mn>4</mn></mroot></math>"#,
        "toʻrtinchi darajali ildiz iks ildiz oxiri");
}

/// Check the Uzbek reading of symbolic indexed root.
#[test]
fn symbolic_indexed_root() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mroot><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>n</mi></mroot></math>"#,
        "ildiz, darajasi en ildiz ostida a plus be ildiz oxiri");
}

/// Check the Uzbek reading of absolute value atom.
#[test]
fn absolute_value_atom() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>|</mo><mi>x</mi><mo>|</mo></mrow></math>"#,
        "modul iks");
}

/// Check the Uzbek reading of absolute value sum.
#[test]
fn absolute_value_sum() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>|</mo><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mo>|</mo></mrow></math>"#,
        "modul a plus be modul oxiri");
}

/// Check the Uzbek reading of root of numeric fraction.
#[test]
fn root_of_numeric_fraction() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><msqrt><mfrac><mn>1</mn><mn>2</mn></mfrac></msqrt></math>"#,
        "kvadrat ildiz ikkidan bir ildiz oxiri");
}

/// Check the Uzbek reading of linear equation.
#[test]
fn linear_equation() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mrow><mrow><mn>2</mn><mi>x</mi></mrow><mo>+</mo><mn>3</mn></mrow><mo>=</mo><mn>11</mn></mrow></math>"#,
        "ikki iks plus uch oʻn birga teng");
}

/// Check the Uzbek reading of quadratic equation.
#[test]
fn quadratic_equation() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>−</mo><mn>9</mn></mrow><mo>=</mo><mn>0</mn></mrow></math>"#,
        "iks kvadrati minus toʻqqiz nolga teng");
}

/// Check the Uzbek reading of polynomial.
#[test]
fn polynomial() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mrow><msup><mi>x</mi><mn>3</mn></msup><mo>+</mo><mrow><mn>2</mn><msup><mi>x</mi><mn>2</mn></msup></mrow></mrow><mo>+</mo><mn>1</mn></mrow></math>"#,
        "iks kubi plus ikki iks kvadrati plus bir");
}

/// Check the Uzbek reading of exponent explicit end.
#[test]
fn exponent_explicit_end() -> Result<()> {
    return test_prefs("uz", "SimpleSpeak", vec![("Verbosity", "Verbose")],
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mi>x</mi><mi>a</mi></msup></math>"#,
        "iks daraja koʻrsatkichi a daraja oxiri");
}

/// Check the Uzbek reading of terse retains structure.
#[test]
fn terse_retains_structure() -> Result<()> {
    return test_prefs("uz", "SimpleSpeak", vec![("Verbosity", "Terse")],
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><msqrt><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow></msqrt></math>"#,
        "kvadrat ildiz a plus be ildiz oxiri");
}

/// A compound numeric index uses the ordinal suffix on the final word.
#[test]
fn compound_root_ordinal() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mroot><mi>x</mi><mn>27</mn></mroot></math>"#,
        "yigirma yettinchi darajali ildiz iks ildiz oxiri");
}

/// Purpose: counted imperial units retain the base form, not an English plural.
#[test]
fn counted_imperial_units() -> Result<()> {
    // The Uzbek names for imperial units still need native-speaker review.
    test("uz", "SimpleSpeak", r#"<math><mn>2</mn><mi intent=":unit">in</mi></math>"#, "ikki dyuym")?;
    test("uz", "SimpleSpeak", r#"<math><mn>3</mn><mi intent=":unit">ft</mi></math>"#, "uch fut")?;
    return test("uz", "SimpleSpeak", r#"<math><mn>4</mn><mi intent=":unit">mi</mi></math>"#, "toʻrt mil");
}

/// Annotated SI symbols are units, not variable names or element symbols.
#[test]
fn derived_si_units() -> Result<()> {
    for (symbol, reading) in [
        ("rad", "radian"), ("sr", "steradian"), ("lm", "lyumen"), ("lx", "lyuks"),
        ("C", "kulon"), ("S", "simens"), ("H", "genri"), ("kat", "katal"),
        ("mH", "milligenri"), ("µC", "mikrokulon"), ("zs", "zeptosekund"), ("ys", "ioktosekund"),
    ] {
        let mathml = format!(r#"<math><mn>2</mn><mi intent=":unit">{symbol}</mi></math>"#);
        test("uz", "SimpleSpeak", &mathml, &format!("ikki {reading}"))?;
    }
    return test("uz", "SimpleSpeak", "<math><mn>2</mn><mi>C</mi></math>", "ikki bosh harf se");
}

/// Purpose: a menclose with only a line on the top and/or bottom is spoken like a bar over and/or under its contents.
#[test]
fn menclose_top_and_bottom_lines() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><menclose notation='top'><mi>x</mi></menclose></math>",
        "iks ustida chiziq")?;
    test("uz", "SimpleSpeak", "<math><menclose notation='bottom'><mfrac><mn>3</mn><mn>2</mn></mfrac></menclose></math>",
        "ikkidan uch ostida chiziq")?;
    test("uz", "SimpleSpeak", "<math><menclose notation='top bottom'><mfrac><mn>3</mn><mn>2</mn></mfrac></menclose></math>",
        "ikkidan uch ostida chiziq ustida chiziq")?;
    return Ok(());
}

/// A variable's overbar specifies its direction, unlike a stand-alone line.
#[test]
fn variable_overbar_direction() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mover accent='true'><mi>x</mi><mo>¯</mo></mover></math>",
        "iks ustida chiziq")?;
    test("uz", "SimpleSpeak", "<math><mover><mi>a</mi><mo>¯</mo></mover></math>",
        "a ustida chiziq")?;
    test("uz", "SimpleSpeak", "<math><mover><mfrac><mn>3</mn><mn>2</mn></mfrac><mo>¯</mo></mover></math>",
        "ikkidan uch ustida chiziq")?;
    return test("uz", "SimpleSpeak", "<math><mo>¯</mo></math>", "chiziq");
}
