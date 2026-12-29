//! Draft Uzbek speech expectations for native-speaker review.

use crate::common::test;
use anyhow::Result;

/// Check the Uzbek reading of sine.
#[test]
fn sine() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>sin</mi><mo>&#x2061;</mo><mi>x</mi></mrow></math>"#,
        "sinus argumenti iks");
}

/// Check the Uzbek reading of cosine.
#[test]
fn cosine() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>cos</mi><mo>&#x2061;</mo><mi>x</mi></mrow></math>"#,
        "kosinus argumenti iks");
}

/// Check the Uzbek reading of tangent.
#[test]
fn tangent() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>tan</mi><mo>&#x2061;</mo><mi>x</mi></mrow></math>"#,
        "tangens argumenti iks");
}

/// Check the Uzbek reading of cotangent.
#[test]
fn cotangent() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>cot</mi><mo>&#x2061;</mo><mi>x</mi></mrow></math>"#,
        "kotangens argumenti iks");
}

/// Check the Uzbek reading of arcsine.
#[test]
fn arcsine() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>arcsin</mi><mo>&#x2061;</mo><mi>x</mi></mrow></math>"#,
        "arksinus argumenti iks");
}

/// Check the Uzbek reading of arctangent.
#[test]
fn arctangent() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>arctan</mi><mo>&#x2061;</mo><mi>y</mi></mrow></math>"#,
        "arktangens argumenti igrek");
}

/// Check the Uzbek reading of natural logarithm.
#[test]
fn natural_logarithm() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>ln</mi><mo>&#x2061;</mo><mi>x</mi></mrow></math>"#,
        "natural logarifm argumenti iks");
}

/// Check the Uzbek reading of logarithm base.
#[test]
fn logarithm_base() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><msub><mi>log</mi><mn>2</mn></msub><mo>&#x2061;</mo><mi>x</mi></mrow></math>"#,
        "logarifm, asosi ikki argumenti iks");
}

/// Check the Uzbek reading of exponential.
#[test]
fn exponential() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>exp</mi><mo>&#x2061;</mo><mi>x</mi></mrow></math>"#,
        "eksponenta argumenti iks");
}

/// Check the Uzbek reading of e power.
#[test]
fn e_power() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><msup><mi>e</mi><mi>x</mi></msup></math>"#,
        "e daraja koʻrsatkichi iks");
}

/// Check the Uzbek reading of limit.
#[test]
fn limit() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><munder><mi>lim</mi><mrow><mi>x</mi><mo>→</mo><mn>0</mn></mrow></munder><mi>x</mi></mrow></math>"#,
        "limit, sharti iks nolga intiladi shart oxiri ifoda iks limit oxiri");
}

/// Check the Uzbek reading of first derivative.
#[test]
fn first_derivative() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>"#,
        "hosila, funksiya igrek oʻzgaruvchi iks hosila oxiri");
}

/// Check the Uzbek reading of annotated derivative.
#[test]
fn annotated_derivative() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow intent="derivative($f,$v,$o)"><mi arg="f">y</mi><mi arg="v">x</mi><mn arg="o">2</mn></mrow></math>"#,
        "igrekning iks boʻyicha ikkinchi tartibli hosilasi");
}

/// Check the Uzbek reading of annotated partial.
#[test]
fn annotated_partial() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow intent="partial-derivative($f,$x,$two,$y,$one)"><mi arg="f">f</mi><mi arg="x">x</mi><mn arg="two">2</mn><mi arg="y">y</mi><mn arg="one">1</mn></mrow></math>"#,
        "xususiy hosila, funksiya ef oʻzgaruvchi iks tartibi ikki oʻzgaruvchi igrek tartibi bir xususiy hosila oxiri");
}

/// Check the Uzbek reading of integral symbol.
#[test]
fn integral_symbol() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>∫</mo></math>"#,
        "integral");
}

/// Check the Uzbek reading of annotated definite integral.
#[test]
fn annotated_definite_integral() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow intent="definite-integral($l,$u)"><mn arg="l">0</mn><mn arg="u">1</mn></mrow></math>"#,
        "aniq integral quyi chegara nol yuqori chegara bir");
}

/// Check the Uzbek reading of double integral symbol.
#[test]
fn double_integral_symbol() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>∬</mo></math>"#,
        "ikki karrali integral");
}

/// Check the Uzbek reading of summation with bounds.
#[test]
fn summation_with_bounds() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><munderover><mo>∑</mo><mrow><mi>k</mi><mo>=</mo><mn>1</mn></mrow><mi>n</mi></munderover></math>"#,
        "yigʻindi quyi chegara ka birga teng yuqori chegara en chegaralar oxiri");
}

/// Check the Uzbek reading of product with bounds.
#[test]
fn product_with_bounds() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><munderover><mo>∏</mo><mn>1</mn><mi>n</mi></munderover></math>"#,
        "koʻpaytma quyi chegara bir yuqori chegara en chegaralar oxiri");
}

/// Check the Uzbek reading of matrix rows.
#[test]
fn matrix_rows() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>[</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr><mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr></mtable><mo>]</mo></mrow></math>"#,
        "matritsa ikki satr ikki ustun birinchi satr bir keyingi katak ikki ikkinchi satr uch keyingi katak toʻrt matritsa oxiri");
}

/// Check the Uzbek reading of determinant rows.
#[test]
fn determinant_rows() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>|</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr><mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr></mtable><mo>|</mo></mrow></math>"#,
        "determinant ikki satr ikki ustun birinchi satr bir keyingi katak ikki ikkinchi satr uch keyingi katak toʻrt determinant oxiri");
}

/// Check the Uzbek reading of scalar determinant.
#[test]
fn scalar_determinant() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>|</mo><mtable><mtr><mtd><mn>7</mn></mtd></mtr></mtable><mo>|</mo></mrow></math>"#,
        "determinant bir satr bir ustun birinchi satr yetti determinant oxiri");
}

/// Check the Uzbek reading of vector arrow.
#[test]
fn vector_arrow() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mover><mi>v</mi><mo>→</mo></mover></math>"#,
        "ve vektori");
}

/// Check the Uzbek reading of complex unit.
#[test]
fn complex_unit() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mn>3</mn><mo>+</mo><mrow><mn>2</mn><mi>ⅈ</mi></mrow></mrow></math>"#,
        "uch plus ikki koʻpaytirish mavhum birlik");
}

/// Check the Uzbek reading of scientific notation.
#[test]
fn scientific_notation() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mn>6,02</mn><mo>×</mo><msup><mn>10</mn><mn>23</mn></msup></mrow></math>"#,
        "olti butun yuzdan ikki koʻpaytirish oʻn daraja koʻrsatkichi yigirma uch");
}

/// Check the Uzbek reading of negative infinity.
#[test]
fn negative_infinity() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>−</mo><mo>∞</mo></mrow></math>"#,
        "minus cheksizlik");
}

/// Check the Uzbek reading of finite set.
#[test]
fn finite_set() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>{</mo><mrow><mn>1</mn><mo>,</mo><mn>2</mn></mrow><mo>}</mo></mrow></math>"#,
        "toʻplam bir vergul ikki toʻplam oxiri");
}

/// Check the Uzbek reading of membership.
#[test]
fn membership() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>x</mi><mo>∈</mo><mi>ℝ</mi></mrow></math>"#,
        "iks haqiqiy sonlar toʻplamiga tegishli");
}

/// Check the Uzbek reading of nonmembership.
#[test]
fn nonmembership() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>x</mi><mo>∉</mo><mi>ℤ</mi></mrow></math>"#,
        "iks butun sonlar toʻplamiga tegishli emas");
}

/// Check the Uzbek reading of set intersection.
#[test]
fn set_intersection() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>a</mi><mo>∩</mo><mi>b</mi></mrow></math>"#,
        "a kesishma be");
}

/// Check the Uzbek reading of empty set.
#[test]
fn empty_set() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mi>∅</mi></math>"#,
        "boʻsh toʻplam");
}

/// Check the Uzbek reading of union.
#[test]
fn union() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>a</mi><mo>∪</mo><mi>b</mi></mrow></math>"#,
        "a birlashma be");
}

/// Check the Uzbek reading of logical conjunction.
#[test]
fn logical_conjunction() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>p</mi><mo>∧</mo><mi>q</mi></mrow></math>"#,
        "pe va qu");
}

/// Check the Uzbek reading of logical disjunction.
#[test]
fn logical_disjunction() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>p</mi><mo>∨</mo><mi>q</mi></mrow></math>"#,
        "pe yoki qu");
}

/// Check the Uzbek reading of logical implication.
#[test]
fn logical_implication() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>p</mi><mo>⇒</mo><mi>q</mi></mrow></math>"#,
        "agar pe boʻlsa, u holda qu");
}

/// Check the Uzbek reading of universal quantifier.
#[test]
fn universal_quantifier() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mo>∀</mo><mi>x</mi></mrow></math>"#,
        "barcha uchun iks");
}

/// Check the Uzbek reading of geometry angle.
#[test]
fn geometry_angle() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mo>∠</mo></math>"#,
        "burchak");
}

/// Check the Uzbek reading of geometry parallel.
#[test]
fn geometry_parallel() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>a</mi><mo>∥</mo><mi>b</mi></mrow></math>"#,
        "a parallel be");
}

/// Check the Uzbek reading of geometry perpendicular.
#[test]
fn geometry_perpendicular() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mi>a</mi><mo>⊥</mo><mi>b</mi></mrow></math>"#,
        "a perpendikulyar be");
}

/// Check the Uzbek reading of geometry segment.
#[test]
fn geometry_segment() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow intent="line-segment($a,$b)"><mi arg="a">a</mi><mi arg="b">b</mi></mrow></math>"#,
        "a be kesmasi");
}

/// Check the Uzbek reading of degrees.
#[test]
fn degrees() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math xmlns="http://www.w3.org/1998/Math/MathML"><mrow><mn>90</mn><mo>°</mo></mrow></math>"#,
        "toʻqson gradus");
}
/// Each row of a system is read as an equation without solving it.
#[test]
fn system_of_equations() -> Result<()> {
    return test("uz", "SimpleSpeak", r#"<math><mrow><mo>{</mo><mtable intent=':system-of-equations'>
        <mtr><mtd><mi>x</mi><mo>+</mo><mi>y</mi><mo>=</mo><mn>3</mn></mtd></mtr>
        <mtr><mtd><mi>x</mi><mo>−</mo><mi>y</mi><mo>=</mo><mn>1</mn></mtd></mtr>
        </mtable></mrow></math>"#,
        "tenglamalar sistemasi birinchi satr iks plus igrek uchga teng ikkinchi satr iks minus igrek birga teng satrlar oxiri");
}

/// Standard integral syntax keeps the upper and lower bounds and the differential separate.
#[test]
fn definite_integral_with_differential() -> Result<()> {
    return test("uz", "SimpleSpeak", r#"<math><msubsup><mo>∫</mo><mn>0</mn><mn>1</mn></msubsup><mi>x</mi><mi>ⅆ</mi><mi>x</mi></math>"#,
        "aniq integral quyi chegara nol yuqori chegara bir chegaralar oxiri integral ostida iks differensial iks integral oxiri");
}

/// Plain d can be a differential at the end of an integral.
#[test]
fn indefinite_integral_with_plain_d() -> Result<()> {
    return test("uz", "SimpleSpeak", r#"<math><mo>∫</mo><mi>x</mi><mi>d</mi><mi>x</mi></math>"#,
        "integral integral ostida iks differensial iks integral oxiri");
}

/// Recognize the ordinary fraction notation for a first-order partial derivative.
#[test]
fn first_order_partial_fraction() -> Result<()> {
    return test("uz", "SimpleSpeak", r#"<math><mfrac>
        <mrow><mo>∂</mo><mi>f</mi></mrow><mrow><mo>∂</mo><mi>x</mi></mrow>
        </mfrac></math>"#,
        "xususiy hosila, funksiya ef oʻzgaruvchi iks xususiy hosila oxiri");
}

/// Without an integral sign, the variable d remains part of the product.
#[test]
fn variable_d_outside_integral() -> Result<()> {
    return test("uz", "SimpleSpeak", r#"<math><mi>x</mi><mi>d</mi><mi>y</mi></math>"#,
        "iks koʻpaytirish de koʻpaytirish igrek");
}

/// Positive and negative number sets preserve their signs.
#[test]
fn signed_number_sets() -> Result<()> {
    return test("uz", "SimpleSpeak", r#"<math><msup><mi>ℝ</mi><mo>+</mo></msup>
        <mo>∪</mo><msup><mi>ℤ</mi><mo>−</mo></msup></math>"#,
        "musbat haqiqiy sonlar toʻplami birlashma manfiy butun sonlar toʻplami");
}

/// A superscript dimension on a standard number set is a Cartesian power.
#[test]
fn cartesian_power_of_number_set() -> Result<()> {
    return test("uz", "SimpleSpeak", r#"<math><msup><mi>ℝ</mi><mn>3</mn></msup></math>"#,
        "haqiqiy sonlar toʻplami dekart darajasi uch");
}

/// Conventional Uzbek abbreviations do not need an explicit ApplyFunction.
#[test]
fn implicit_local_trig_functions() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mi>ctg</mi><mi>x</mi></math>", "kotangens argumenti iks")?;
    test("uz", "SimpleSpeak", "<math><mi>arctg</mi><mi>x</mi></math>", "arktangens argumenti iks")?;
    return test("uz", "SimpleSpeak", "<math><mi>arcctg</mi><mi>x</mi></math>", "arkkotangens argumenti iks");
}

/// A power can modify the function; an explicit product must stay a product.
#[test]
fn powered_or_multiplied_cotangent() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><msup><mi>ctg</mi><mn>2</mn></msup><mi>x</mi></math>",
        "kotangens kvadrati argumenti iks")?;
    return test("uz", "SimpleSpeak", "<math><mi>ctg</mi><mo>×</mo><mi>x</mi></math>",
        "kotangens koʻpaytirish iks");
}

/// dy/dx, d/dx y, and the same with "∂" are derivatives. The words are in "Phrases" in definitions.yaml.
/// With a "+" after the fraction, there is nothing to differentiate, so it is just a fraction.
#[test]
fn leibniz_derivatives() -> Result<()> {
    let first = "<math><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>";
    test("uz", "SimpleSpeak", first, "hosila, funksiya igrek oʻzgaruvchi iks hosila oxiri")?;
    let second = "<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test("uz", "SimpleSpeak", second, "hosila, funksiya igrek oʻzgaruvchi iks tartibi ikki hosila oxiri")?;
    let fifth = "<math><mfrac><mrow><msup><mi>d</mi><mn>5</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>5</mn></msup></mrow></mfrac></math>";
    test("uz", "SimpleSpeak", fifth, "hosila, funksiya igrek oʻzgaruvchi iks tartibi besh hosila oxiri")?;
    let nth = "<math><mfrac><msup><mi>d</mi><mi>n</mi></msup><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("uz", "SimpleSpeak", nth, "hosila, funksiya igrek oʻzgaruvchi iks tartibi en hosila oxiri")?;
    let partial_first = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mi>y</mi></math>";
    test("uz", "SimpleSpeak", partial_first, "xususiy hosila, funksiya igrek oʻzgaruvchi iks xususiy hosila oxiri")?;
    let partial_second = "<math><mfrac><mrow><msup><mo>∂</mo><mn>2</mn></msup><mi>y</mi></mrow><mrow><mo>∂</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>";
    test("uz", "SimpleSpeak", partial_second, "xususiy hosila, funksiya igrek oʻzgaruvchi iks tartibi ikki xususiy hosila oxiri")?;
    let partial_nth = "<math><mfrac><msup><mo>∂</mo><mi>n</mi></msup><mrow><mo>∂</mo><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("uz", "SimpleSpeak", partial_nth, "xususiy hosila, funksiya igrek oʻzgaruvchi iks tartibi en xususiy hosila oxiri")?;
    let plus = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mo>+</mo><mi>y</mi></math>";
    test("uz", "SimpleSpeak", plus, "kasr, surati xususiy differensial belgisi maxraji xususiy differensial belgisi iks kasr oxiri plus igrek")?;
    return Ok(());
}
