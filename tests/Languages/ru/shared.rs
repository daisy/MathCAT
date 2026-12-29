/// Тесты для правил, общих для различных стилей речи:
/// * модифицированная переменная
use crate::common::*;

use anyhow::Result;

// New localization rules must work in both speech styles at every verbosity.
fn localized_speech(expr: &str, expected: &str) -> Result<()> {
    for style in ["ClearSpeak", "SimpleSpeak"] {
        for verbosity in ["Terse", "Medium", "Verbose"] {
            test_prefs("ru", style, vec![("Verbosity", verbosity)], expr, expected)?;
        }
    }
    return Ok(());
}

#[test]
fn localized_derivative_leibniz() -> Result<()> {
    // Both ordinary d and the differential symbol denote a first derivative.
    localized_speech("<math><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>",
        "производная игрек по икс")?;
    return localized_speech("<math><mfrac><mrow><mi>ⅆ</mi><mi>y</mi></mrow><mrow><mi>ⅆ</mi><mi>x</mi></mrow></mfrac></math>",
        "производная игрек по икс");
}

#[test]
fn localized_derivative_higher_order() -> Result<()> {
    // The matching numerator and denominator exponents supply the derivative order.
    return localized_speech("<math><mfrac><mrow><msup><mi>d</mi><mn>2</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>",
        "производная порядка 2 игрек по икс");
}

#[test]
fn localized_derivative_symbolic_order() -> Result<()> {
    // A symbolic order must remain present, without an English ordinal suffix.
    return localized_speech("<math><mfrac><mrow><msup><mi>d</mi><mi>n</mi></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac></math>",
        "производная порядка эн игрек по икс");
}

#[test]
fn localized_derivative_operator() -> Result<()> {
    // In operator notation the differentiated function is outside the fraction.
    localized_speech("<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mi>y</mi></math>",
        "производная игрек по икс")?;
    localized_speech("<math><mfrac><msup><mi>d</mi><mn>3</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>3</mn></msup></mrow></mfrac><mi>y</mi></math>",
        "производная порядка 3 игрек по икс")?;
    return localized_speech("<math><mfrac><mi>ⅆ</mi><mrow><mi>ⅆ</mi><mi>x</mi></mrow></mfrac><mi>y</mi></math>",
        "производная игрек по икс");
}

#[test]
fn localized_derivative_boundaries() -> Result<()> {
    // Different orders, an explicit plus, and literal markup must not trigger the heuristic.
    let expressions = [
        "<math><mfrac><mrow><msup><mi>d</mi><mn>2</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>3</mn></msup></mrow></mfrac></math>",
        "<math><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mo>+</mo><mi>y</mi></math>",
        "<math><mfrac intent=':literal'><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>",
    ];
    for expr in expressions {
        for style in ["ClearSpeak", "SimpleSpeak"] {
            init_nav("ru", expr)?;
            set_preference("SpeechStyle", style)?;
            let speech = get_spoken_text()?;
            assert!(!speech.contains("производная"), "{style}: {speech}");
            assert!(speech.contains("игрек") && speech.contains("икс"), "{style}: {speech}");
        }
    }
    return Ok(());
}

#[test]
fn localized_partial_derivative_variable() -> Result<()> {
    // The one-argument W3C form needs a localized operator and a navigable argument.
    return localized_speech("<math><mrow intent='partial-derivative($x)'><mi arg='x'>x</mi></mrow></math>",
        "частная производная икс");
}

#[test]
fn localized_partial_derivative_leibniz() -> Result<()> {
    // Both fraction and operator notation preserve the partial derivative's order and variable.
    localized_speech("<math><mfrac><mrow><mi>∂</mi><mi>f</mi></mrow><mrow><mi>∂</mi><mi>x</mi></mrow></mfrac></math>",
        "частная производная эф по икс")?;
    localized_speech("<math><mfrac><mrow><msup><mi>∂</mi><mn>2</mn></msup><mi>f</mi></mrow><mrow><mi>∂</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>",
        "частная производная порядка 2 эф по икс")?;
    localized_speech("<math><mfrac><mi>∂</mi><mrow><mi>∂</mi><mi>x</mi></mrow></mfrac><mi>f</mi></math>",
        "частная производная эф по икс")?;
    return localized_speech("<math><mfrac><msup><mi>∂</mi><mi>n</mi></msup><mrow><mi>∂</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>f</mi></math>",
        "частная производная порядка эн эф по икс");
}

#[test]
fn localized_one_sided_limits() -> Result<()> {
    // A superscript plus or minus on the approached value names the side of the limit.
    localized_speech("<math><munder><mi>lim</mi><mrow><mi>x</mi><mo>→</mo><msup><mn>0</mn><mo>+</mo></msup></mrow></munder><mi>x</mi></math>",
        "предел при икс стремящемся к 0 справа, от икс")?;
    return localized_speech("<math><munder><mi>lim</mi><mrow><mi>x</mi><mo>→</mo><msup><mn>0</mn><mo>−</mo></msup></mrow></munder><mi>x</mi></math>",
        "предел при икс стремящемся к 0 слева, от икс");
}

#[test]
fn localized_chemical_operators() -> Result<()> {
    // Chemical intent distinguishes gas/precipitate/hydrate notation from ordinary arrows and products.
    localized_speech("<math><mo intent='chemical-equation-operator'>↑</mo></math>", "выделение газа")?;
    localized_speech("<math><mo intent='chemical-formula-operator'>↓</mo></math>", "выпадение осадка")?;
    localized_speech("<math><mo intent='chemical-formula-operator'>·</mo></math>", "точка")?;
    localized_speech("<math><mo intent='chemical-arrow-operator'>⇄</mo></math>", "находится в равновесии с")?;
    return localized_speech("<math><mo intent='chemical-arrow-operator'>⇆</mo></math>", "находится в равновесии с");
}

#[test]
fn localized_chemical_heating() -> Result<()> {
    // Delta over a reaction arrow specifies heating; the arrow retains its verbosity-dependent reading.
    let expr = "<math><mover><mo intent='chemical-arrow-operator'>→</mo><mi>Δ</mi></mover></math>";
    for style in ["ClearSpeak", "SimpleSpeak"] {
        test_prefs("ru", style, vec![("Verbosity", "Terse")], expr, "образует при нагревании")?;
        test_prefs("ru", style, vec![("Verbosity", "Medium")], expr, "реагирует с образованием при нагревании")?;
        test_prefs("ru", style, vec![("Verbosity", "Verbose")], expr, "реагирует с образованием при нагревании")?;
    }
    return Ok(());
}

#[test]
fn localized_currency_agreement() -> Result<()> {
    // Russian distinguishes amounts ending in one, two to four, and five to twenty.
    localized_speech("<math><mi>$</mi><mn>1</mn></math>", "1 доллар")?;
    localized_speech("<math><mi>$</mi><mn>2</mn></math>", "2 доллара")?;
    localized_speech("<math><mn>5</mn><mi>$</mi></math>", "5 долларов")?;
    localized_speech("<math><mn>11</mn><mo>₽</mo></math>", "11 рублей")?;
    localized_speech("<math><mo>₽</mo><mn>21</mn></math>", "21 рубль")?;
    return localized_speech("<math><mn>24</mn><mo>₽</mo></math>", "24 рубля");
}

#[test]
fn localized_currency_symbols() -> Result<()> {
    // Symbols missing from the original Russian map must use Russian currency names.
    localized_speech("<math><mo>¥</mo><mn>200</mn></math>", "200 иен")?;
    localized_speech("<math><mn>5</mn><mo>₴</mo></math>", "5 гривен")?;
    localized_speech("<math><mo>₲</mo><mn>200</mn></math>", "200 гуарани")?;
    localized_speech("<math><mn>5</mn><mo>€</mo></math>", "5 евро")?;
    return localized_speech("<math><mi>₺</mi><mn>10</mn></math>", "10 лир");
}

#[test]
fn localized_currency_fractional_amount() -> Result<()> {
    // A decimal amount takes a genitive singular currency, even when numerically equal to one.
    for style in ["ClearSpeak", "SimpleSpeak"] {
        test_prefs("ru", style, vec![("DecimalSeparators", ".,"), ("BlockSeparators", " ")],
            "<math><mn>1.0</mn><mo>₽</mo></math>", "1.0 рубля")?;
        test_prefs("ru", style, vec![("DecimalSeparators", ".,"), ("BlockSeparators", " ")],
            "<math><mi>$</mi><mn>2,5</mn></math>", "2,5 доллара")?;
    }
    return Ok(());
}

#[test]
fn localized_currency_author_intent() -> Result<()> {
    // An author's name for the symbol must win over the default dollar interpretation.
    return localized_speech("<math><mi intent='peso'>$</mi><mn>200</mn></math>", "peso 200");
}

#[test]
fn localized_currency_navigation() -> Result<()> {
    // Reordering full speech must not prevent visiting the symbol and the amount separately.
    for style in ["ClearSpeak", "SimpleSpeak"] {
        init_nav("ru", "<math><mi>$</mi><mn>3</mn></math>")?;
        set_preference("SpeechStyle", style)?;
        set_preference("NavMode", "Enhanced")?;
        let symbol = do_navigate_command("ZoomIn")?;
        assert!(symbol.contains("доллар"), "{style}: {symbol}");
        let amount = do_navigate_command("MoveNext")?;
        assert!(amount.contains('3'), "{style}: {amount}");
    }
    return Ok(());
}

#[test]
fn modified_vars() -> Result<()> {
    let expr = "<math> <mrow>
        <mover> <mi>a</mi> <mo>`</mo> </mover>
        <mover> <mi>b</mi> <mo>~</mo> </mover>
        <mover> <mi>c</mi> <mo>&#x0306;</mo> </mover>
        <mover> <mi>b</mi> <mo>&#x030c;</mo> </mover>
        <mover> <mi>c</mi> <mo>`</mo> </mover>  <mo>+</mo>
        <mover> <mi>r</mi> <mo>ˇ</mo> </mover>  <mo>+</mo>
        <mover> <mi>x</mi> <mo>.</mo> </mover>
        <mover> <mi>y</mi> <mo>&#x2D9;</mo> </mover>
        <mover> <mi>z</mi> <mo>&#x00A8;</mo> </mover>
        <mover> <mi>u</mi> <mo>&#x20DB;</mo> </mover>
        <mover> <mi>v</mi> <mo>&#x20DC;</mo> </mover> <mo>+</mo>
        <mover> <mi>x</mi> <mo>^</mo> </mover> <mo>+</mo>
        <mover> <mi>t</mi> <mo>→</mo> </mover>
        </mrow> </math>";
    test("ru", "SimpleSpeak", expr, 
        "а гравис, б тильда, цэ брэвэ, б гачек, цэ гравис; плюс \
            эр гачек; плюс икс точка, игрек точка, зэт две точки, у три точки, вэ четыре точки; плюс икс циркумфлекс, плюс вектор тэ")?;
            return Ok(());
}

#[test]
fn double_overline() -> Result<()> {
    // A nested overline should be announced as one standard Russian mathematical term.
    let expr = "<math>
        <mover accent='false' class='mml-overline'>
            <mover accent='true'><mi>z</mi><mo>¯</mo></mover>
            <mo accent='true'>¯</mo>
        </mover>
    </math>";
    let expected = "зэт с двойным надчёркиванием";
    test("ru", "LiteralSpeak", expr, expected)?;
    test("ru", "ClearSpeak", expr, expected)?;
    test("ru", "SimpleSpeak", expr, expected)?;
    Ok(())
}

#[test]
fn complex_number_modulus_identity() -> Result<()> {
    // An overlined variable and an absolute value should use natural Russian terminology.
    let expr = "<math><mrow>
        <mrow><mi>z</mi><mo>&#x2062;</mo><mover accent='true'><mi>z</mi><mo>¯</mo></mover></mrow>
        <mo>=</mo>
        <mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></mrow>
        <mo>=</mo>
        <msup><mrow><mo>|</mo><mi>z</mi><mo>|</mo></mrow><mn>2</mn></msup>
    </mrow></math>";
    test("ru", "ClearSpeak", expr,
        "зэт зэт с чертой равно икс в квадрате плюс игрек в квадрате равно модуль зэт, в квадрате")?;
    test("ru", "SimpleSpeak", expr,
        "зэт зэт с чертой равно икс в квадрате плюс игрек в квадрате равно модуль зэт в квадрате")?;
    test("ru", "LiteralSpeak", expr,
        "зэт зэт с чертой равно икс верхний индекс 2 конец верхнего индекса плюс игрек верхний индекс 2 конец верхнего индекса равно вертикальная черта зэт вертикальная черта верхний индекс 2 конец верхнего индекса")?;
    Ok(())
}

#[test]
fn limit() -> Result<()> {
    let expr = "<math>
            <munder>
            <mo>lim</mo>
            <mrow>  <mi>x</mi> <mo>&#x2192;</mo>  <mn>0</mn>  </mrow>
            </munder>
            <mrow>
            <mfrac>
                <mrow>  <mi>sin</mi>  <mo>&#x2061;</mo> <mi>x</mi> </mrow>
                <mi>x</mi>
            </mfrac>
            </mrow>
        </math>";
    test("ru", "SimpleSpeak", expr, "предел при икс стремящемся к 0, от, дроби, синус икс, делить на, икс, конец дроби")?;
    test_prefs("ru", "SimpleSpeak", vec![("Impairment", "LearningDisability")], expr,
            "предел при икс стремящемся к 0, от; синус икс, делить на икс")?;
            return Ok(());
}

#[test]
fn limit_from_below() -> Result<()> {
    let expr = "<math>
            <munder>
            <mo>lim</mo>
            <mrow>  <mi>x</mi> <mo>↗</mo>  <mn>0</mn>  </mrow>
            </munder>
            <mrow>
                <mrow>  <mi>sin</mi>  <mo>&#x2061;</mo> <mi>x</mi> </mrow>
            </mrow>
        </math>";
    test("ru", "SimpleSpeak", expr, "предел при икс стремящемся к 0 снизу, от синус икс")?;
    return Ok(());
}

#[test]
fn binomial_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>C</mi><mi>m</mi><none/><mprescripts/><mi>n</mi><none/></mmultiscripts></math>";
    test("ru", "SimpleSpeak", expr, "число сочетаний из эн по эм")?;
    return Ok(());
}

#[test]
fn binomial_mmultiscripts_other() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>C</mi><mi>m</mi><none/><mprescripts/><none/><mi>n</mi></mmultiscripts></math>";
    test("ru", "SimpleSpeak", expr, "число сочетаний из эн по эм")?;
    return Ok(());
}

#[test]
fn binomial_subscript() -> Result<()> {  // C_{n,k}
    let expr = "<math><msub><mi>C</mi><mrow><mi>n</mi><mo>,</mo><mi>m</mi></mrow></msub></math>";
    test("ru", "SimpleSpeak", expr, "число сочетаний из эн по эм")?;
    return Ok(());
}

#[test]
fn permutation_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>P</mi><mi>k</mi><none/><mprescripts/><mi>n</mi><none/></mmultiscripts></math>";
    test("ru", "SimpleSpeak", expr, "число размещений из эн по ка")?;
    return Ok(());
}

#[test]
fn permutation_mmultiscripts_sup() -> Result<()> {
    let expr = "<math><mmultiscripts><mi>P</mi><mi>k</mi><none/><mprescripts/><none/><mi>n</mi></mmultiscripts></math>";
    test("ru", "SimpleSpeak", expr, "число размещений из эн по ка")?;
    return Ok(());
}

#[test]
fn permutation_msubsup() -> Result<()> {
    let expr = "<math><msubsup><mi>P</mi><mi>k</mi><mi>n</mi></msubsup></math>";
    test("ru", "SimpleSpeak", expr, "число размещений из эн по ка")?;
    return Ok(());
}

#[test]
fn tensor_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts>
            <mi>R</mi> <mi>i</mi><none/> <none/><mi>j</mi> <mi>k</mi><none/> <mi>l</mi><none/> 
        </mmultiscripts></math>";
    test_prefs("ru", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
            "заглавная эр с 4 индексами после, нижний индекс и и верхний индекс нет нижний индекс нет и верхний индекс йот нижний индекс ка и верхний индекс нет нижний индекс эль и верхний индекс нет")?;
    test_prefs("ru", "SimpleSpeak", vec![("Verbosity", "Medium")], expr,
            "заглавная эр с 4 индексами после, нижний и и верхний нет нижний нет и верхний йот нижний ка и верхний нет нижний эль и верхний нет")?;
            return Ok(());
}

#[test]
fn huge_num_mmultiscripts() -> Result<()> {
    let expr = "<math><mmultiscripts>
            <mi>R</mi> <mi>i</mi><none/> <none/><mi>j</mi> <mi>k</mi><none/> <mi>l</mi><none/> <mi>m</mi><none/>
            <mprescripts/> <mi>I</mi><none/> <none/><mi>J</mi> <mi>K</mi><none/> <mi>L</mi><none/>
        </mmultiscripts></math>";
    test_prefs("ru", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr,
            "заглавная эр с 4 индексами перед, левый нижний индекс заглавная и и левый верхний индекс нет, левый нижний индекс нет и левый верхний индекс заглавная йот, левый нижний индекс заглавная ка и левый верхний индекс нет, левый нижний индекс заглавная эль и левый верхний индекс нет и с 5 индексами после, нижний индекс и и верхний индекс нет нижний индекс нет и верхний индекс йот нижний индекс ка и верхний индекс нет нижний индекс эль и верхний индекс нет нижний индекс эм и верхний индекс нет")?;
            return Ok(());
}

#[test]
fn prime() -> Result<()> {
    let expr = "<math> <msup><mi>x</mi><mo >&#x2032;</mo></msup> </math>";
    test("ru", "SimpleSpeak", expr, "икс штрих")?;
    return Ok(());
}

#[test]
fn given() -> Result<()> {
    let expr = "<math><mi>P</mi><mo>(</mo><mi>A</mi><mo>|</mo><mi>B</mi><mo>)</mo></math>";
    test("ru", "SimpleSpeak", expr, "пэ большое, скобка открывается, а большое при условии бэ большое, скобка закрывается")?;
    test("ru", "ClearSpeak", expr,  "пэ большое, скобка открывается, а большое при условии бэ большое, скобка закрывается")?;
    return Ok(());
}

#[test]
fn compact_unicode_uses_mathematical_terminology() -> Result<()> {
    // The compact Unicode table takes precedence over unicode-full, so its
    // common relation and operator names must retain their mathematical meaning.
    test("ru", "SimpleSpeak", "<math><mi>a</mi><mo>⇒</mo><mi>b</mi></math>",
        "а следует бэ")?;
    test("ru", "SimpleSpeak", "<math><mo>∐</mo></math>", "копроизведение")?;
    test("ru", "SimpleSpeak", "<math><mi>a</mi><mo>≦</mo><mi>b</mi><mo>≧</mo><mi>c</mi></math>",
        "а меньше или равно бэ больше или равно цэ")?;
    test("ru", "SimpleSpeak", "<math><mi>x</mi><mo>∊</mo><mi>A</mi></math>",
        "икс принадлежит заглавной а")?;
    return Ok(());
}

#[test]
fn simple_msubsup() -> Result<()> {
    let expr = "<math>
            <mstyle displaystyle='true' scriptlevel='0'>
            <msubsup>
                <mi>x</mi>
                <mrow>
                <mi>k</mi>
                </mrow>
                <mrow>
                <mi>i</mi>
                </mrow>
            </msubsup>
            </mstyle>
        </math>";
    test("ru", "ClearSpeak", expr, "икс нижний индекс ка, в степени и")?;
    return Ok(());
}

#[test]
fn non_simple_msubsup() -> Result<()> {
  let expr = "<math><msubsup><mi>i</mi><mrow><mi>j</mi><mo>&#x2212;</mo><mn>2</mn></mrow><mi>k</mi></msubsup></math>";
  test("ru", "SimpleSpeak", expr, "и нижний индекс йот минус 2, в степени ка")?;
  test("ru", "ClearSpeak", expr, "и нижний индекс йот минус 2, в степени ка")?;
  test_prefs("ru", "SimpleSpeak", vec![("Impairment", "LearningDisability")], expr,
          "и нижний индекс йот минус 2, в степени ка")?;
          return Ok(());
}

#[test]
fn presentation_mathml_in_semantics() -> Result<()> {
    let expr = "<math>
        <semantics>
            <annotation encoding='application/x-tex'>{\\displaystyle x_k^i}</annotation>
            <annotation-xml encoding='MathML-Presentation'>
                <msubsup>
                    <mi>x</mi>
                    <mrow>
                    <mi>k</mi>
                    </mrow>
                    <mrow>
                    <mi>i</mi>
                    </mrow>
                </msubsup>
            </annotation-xml>
        </semantics>
    </math>";
    test("ru", "ClearSpeak", expr, "икс нижний индекс ка, в степени и")?;
    return Ok(());
}

#[test]
fn ignore_period() -> Result<()> {
    let expr = "<math>
    <semantics>
    <annotation encoding='application/x-tex'>{\\displaystyle x_k^i}</annotation>
    <annotation-xml encoding='MathML-Presentation'>
      <mrow>
        <mstyle displaystyle='true' scriptlevel='0'>
          <mi>P</mi>
          <mo stretchy='false'>(</mo>
          <mi>A</mi>
          <mrow>
            <mstyle displaystyle='false' scriptlevel='0'>
              <mtext>&nbsp;and&nbsp;</mtext>
            </mstyle>
          </mrow>
          <mi>B</mi>
          <mo stretchy='false'>)</mo>
          <mo>=</mo>
          <mi>P</mi>
          <mo stretchy='false'>(</mo>
          <mi>A</mi>
          <mo>∩<!-- ∩ --></mo>
          <mi>B</mi>
          <mo stretchy='false'>)</mo>
          <mo>=</mo>
          <mi>P</mi>
          <mo stretchy='false'>(</mo>
          <mi>A</mi>
          <mo stretchy='false'>)</mo>
          <mi>P</mi>
          <mo stretchy='false'>(</mo>
          <mi>B</mi>
          <mo stretchy='false'>)</mo>
          <mo>.</mo>
        </mstyle>
      </mrow>
      </annotation-xml>
    </semantics>  
  </math>";
    test("ru", "SimpleSpeak", expr, "заглавная пэ; открывающая круглая скобка, заглавная а и заглавная бэ; закрывающая круглая скобка; равно; заглавная пэ, открывающая круглая скобка, заглавная а пересечение заглавная бэ; закрывающая круглая скобка; равно, заглавная пэ от заглавной а, заглавная пэ от заглавной бэ")?;
    return Ok(());
}

#[test]
fn ignore_mtext_period() -> Result<()> {
    let expr = "<math><mrow><mrow><mo>{</mo><mn>2</mn><mo>}</mo></mrow><mtext>.</mtext></mrow></math>";
    test("ru", "SimpleSpeak", expr, "множество 2")?;
    return Ok(());
}

#[test]
fn ignore_comma() -> Result<()> {
    let expr = "<math>
    <mrow>
      <mstyle displaystyle='true' scriptlevel='0'>
        <mi>ϕ<!-- ϕ --></mi>
        <mo stretchy='false'>(</mo>
        <mi>x</mi>
        <mo stretchy='false'>)</mo>
        <mo>=</mo>
        <mi>c</mi>
        <msup>
          <mi>e</mi>
          <mrow>
            <mo>−<!-- − --></mo>
            <msup>
              <mi>h</mi>
              <mrow>
                <mn>2</mn>
              </mrow>
            </msup>
            <msup>
              <mi>x</mi>
              <mrow>
                <mn>2</mn>
              </mrow>
            </msup>
          </mrow>
        </msup>
        <mo>,</mo>
      </mstyle>
    </mrow>
</math>";
    test("ru", "SimpleSpeak", expr, "фи от икс равно; цэ, е в степени минус аш в квадрате, икс в квадрате")?;
    return Ok(());
}

#[test]
fn ignore_period_and_space() -> Result<()> {
    let expr = "<math>
      <mrow>
        <mstyle displaystyle='true' scriptlevel='0'>
          <mi>P</mi>
          <mo stretchy='false'>(</mo>
          <mi>A</mi>
          <mo>∣<!-- ∣ --></mo>
          <mi>B</mi>
          <mo stretchy='false'>)</mo>
          <mo>=</mo>
          <mrow>
            <mfrac>
              <mrow>
                <mi>P</mi>
                <mo stretchy='false'>(</mo>
                <mi>A</mi>
                <mo>∩<!-- ∩ --></mo>
                <mi>B</mi>
                <mo stretchy='false'>)</mo>
              </mrow>
              <mrow>
                <mi>P</mi>
                <mo stretchy='false'>(</mo>
                <mi>B</mi>
                <mo stretchy='false'>)</mo>
              </mrow>
            </mfrac>
          </mrow>
          <mo>.</mo>
          <mspace width='thinmathspace'></mspace>
        </mstyle>
      </mrow>
</math>";
    test("ru", "ClearSpeak", expr, "заглавная пэ; открывающая круглая скобка, заглавная а при условии заглавная бэ, закрывающая круглая скобка равно дробь, числитель: заглавная пэ, открывающая круглая скобка, заглавная а пересечение заглавная бэ, закрывающая круглая скобка; знаменатель: заглавная пэ от заглавной бэ")?;
    return Ok(());
}

#[test]
fn bug_199_2pi() -> Result<()> {
  let expr = "<math>
      <mrow>
        <mo stretchy=\"false\" form=\"prefix\">[</mo>
        <mspace width=\"0.333em\"></mspace>
        <mn>0</mn>
        <mspace width=\"0.333em\"></mspace>
        <mo>,</mo>
        <mspace width=\"0.333em\"></mspace>
        <mn>2</mn>
        <mi>π</mi>
        <mspace width=\"0.333em\"></mspace>
        <mo stretchy=\"false\" form=\"postfix\">)</mo>
      </mrow>
    </math>";
  test("ru", "SimpleSpeak",expr, "полуинтервал от 0 до 2 пи")?;
  return Ok(());
}

#[test]
fn caret_and_hat() -> Result<()> {
  let expr = "<math><mi>x</mi><mo>^</mo><mn>2</mn><mo>+</mo><mover><mi>y</mi><mo>^</mo></mover></math>";
  test("ru", "SimpleSpeak",expr, "икс крышка 2 плюс игрек циркумфлекс")?;
  return Ok(());
}

#[test]
fn mn_with_space() -> Result<()> {
  let expr = "<math><mn>1 234 567</mn></math>";
  test_prefs("ru", "SimpleSpeak", vec![("DecimalSeparators", "."), ("BlockSeparators", " ,")], expr, "1234567")?;
  return Ok(());
}

#[test]
fn mn_with_block_and_decimal_separators() -> Result<()> {
  let expr = "<math><mn>1,234.56</mn></math>";                                      
  test_prefs("ru", "SimpleSpeak", vec![("DecimalSeparators", "."), ("BlockSeparators", " ,")], expr, "1234.56")?;
  return Ok(());
}

#[test]
fn named_operators_with_lower_limits() -> Result<()> {
  // TeX4ht wraps named operators and the invisible apply character in the munder base.
  let max_expr = "<math><munder><mrow><mi class='qopname' mathvariant='normal'>max</mi><mo>⁡</mo></mrow><mi>i</mi></munder></math>";
  let lim_expr = "<math><munder><mrow><mi class='qopname' mathvariant='normal'>lim</mi><mo>⁡</mo></mrow><mrow><mi>x</mi><mo>→</mo><mi>∞</mi></mrow></munder></math>";
  test("ru", "SimpleSpeak", max_expr, "максимум по и")?;
  test("ru", "ClearSpeak", max_expr, "максимум по и")?;
  test("ru", "SimpleSpeak", lim_expr, "предел при икс стремящемся к бесконечности")?;
  test("ru", "ClearSpeak", lim_expr, "предел при икс стремящемся к бесконечности")?;
  return Ok(());
}

#[test]
fn divergence() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mo>&#xB7;</mo><mi mathvariant='normal'>F</mi></math>";                                       
  test_prefs("ru", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "див заглавной эф")?;
  test_prefs("ru", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "дивергенция заглавной эф")?;
  return Ok(());
}

#[test]
fn curl() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mo>&#xD7;</mo><mi mathvariant='normal'>F</mi></math>";          
    test_prefs("ru", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "ротор заглавной эф")?;
  test_prefs("ru", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "ротор заглавной эф")?;
  return Ok(());
}

#[test]
fn gradient() -> Result<()> {
  let expr = "<math><mo>&#x2207;</mo><mi mathvariant='normal'>F</mi></math>";          
  test_prefs("ru", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "набла заглавной эф")?;
  test_prefs("ru", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "градиент заглавной эф")?;
  return Ok(());
}

#[test]
fn literal_speak() -> Result<()> {
  let expr = r#"<math data-latex='\vec{A} \perp \vec{B}' display='block'>
  <mrow data-changed='added'>
    <mover data-latex='\vec{A}'>
      <mi data-latex='A'>A</mi>
      <mo stretchy='false'>→</mo>
    </mover>
    <mo intent='perpendicular'>⊥</mo>
    <mover data-latex='\vec{B}'>
      <mi data-latex='B'>B</mi>
      <mo stretchy='false'>→</mo>
    </mover>
  </mrow>
 </math>"#; 
  test("ru", "LiteralSpeak", expr, "заглавная а со стрелкой перпендикулярно заглавная бэ со стрелкой")?;
  return Ok(());
}

#[test]
fn literal_speak_with_name() -> Result<()> {
  let expr = r#"<math intent='forced($x)'>
      <mrow arg="x">
        <mi>f</mi>
        <mo data-changed='added'>&#x2061;</mo>
        <mrow data-changed='added'>
          <mo>(</mo>
          <mrow data-changed='added'>
            <mi>x</mi>
            <mo>!</mo>
          </mrow>
          <mo>)</mo>
        </mrow>
      </mrow>
    </math>"#;
  test("ru", "LiteralSpeak", expr, "форсид эф, открывающая круглая скобка икс восклицательный знак, закрывающая круглая скобка")?;
  return Ok(());
}

#[test]
fn literal_speak_with_property() -> Result<()> {
  let expr = r#"<math intent=':prefix'>
      <mrow arg="x">
        <mi>f</mi>
        <mo data-changed='added'>&#x2061;</mo>
        <mrow data-changed='added'>
          <mo>(</mo>
          <mrow data-changed='added'>
            <mi>x</mi>
            <mo>!</mo>
          </mrow>
          <mo>)</mo>
        </mrow>
      </mrow>
    </math>"#; 
  test("ru", "LiteralSpeak", expr, "эф, открывающая круглая скобка икс восклицательный знак, закрывающая круглая скобка")?;
  return Ok(());
}

#[test]
fn literal_intent_property() -> Result<()> {
  let expr = r#"<math data-latex='\vec{A} \perp \vec{B}' display='block'>
  <mrow intent=":literal">
    <mover data-latex='\vec{A}'>
      <mi data-latex='A'>A</mi>
      <mo stretchy='false'>→</mo>
    </mover>
    <mo intent='perpendicular'>⊥</mo>
    <mover data-latex='\vec{B}'>
      <mi data-latex='B'>B</mi>
      <mo stretchy='false'>→</mo>
    </mover>
  </mrow>
 </math>"#; 
  test("ru", "SimpleSpeak", expr, "заглавная а со стрелкой перпендикулярно заглавная бэ со стрелкой")?;
  return Ok(());
}

#[test]
fn literal_intent_property_with_name() -> Result<()> {
  let expr = r#"<math intent='forced:literal($x)'>
      <mrow arg="x">
        <mi>f</mi>
        <mo data-changed='added'>&#x2061;</mo>
        <mrow data-changed='added'>
          <mo>(</mo>
          <mrow data-changed='added'>
            <mi>x</mi>
            <mo>!</mo>
          </mrow>
          <mo>)</mo>
        </mrow>
      </mrow>
    </math>"#; 
  test("ru", "SimpleSpeak", expr, "форсид эф, открывающая круглая скобка икс восклицательный знак, закрывающая круглая скобка")?;
  return Ok(());
}

#[test]
fn bar_annotations_instrumental() -> Result<()> {
    // A bar after "с" takes the instrumental case, for either speech style and every verbosity.
    localized_speech("<math><munder><mfrac><mn>3</mn><mn>2</mn></mfrac><mo>¯</mo></munder></math>",
        "выражение три вторых с чертой снизу")?;
    localized_speech("<math><mover><mfrac><mn>3</mn><mn>2</mn></mfrac><mo>¯</mo></mover></math>",
        "выражение три вторых с чертой сверху")?;
    localized_speech("<math><munderover><mfrac><mn>3</mn><mn>2</mn></mfrac><mo>¯</mo><mo>¯</mo></munderover></math>",
        "выражение три вторых с чертой снизу и чертой сверху")?;
    return localized_speech("<math><munderover><mfrac><mn>3</mn><mn>2</mn></mfrac><mi>y</mi><mo>¯</mo></munderover></math>",
        "выражение три вторых с игрек снизу и чертой сверху");
}

#[test]
fn congruence_modulo_speech_modes() -> Result<()> {
    // Negated modular congruence must not acquire an English-style copula in Medium/Verbose speech.
    localized_speech("<math><mi>q</mi><mo>≢</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mi>p</mi><mo>)</mo></math>",
        "ку не сравнимо с 1, по модулю пэ")?;
    return localized_speech("<math><mi>q</mi><mo>≡</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mi>p</mi><mo>)</mo></math>",
        "ку сравнимо с 1, по модулю пэ");
}

#[test]
fn congruence_modulo() -> Result<()> {
  // "a ≡ b (mod n)": "(mod n)" qualifies the whole relation, so no "times" or parens are spoken, and "≡" is "congruent to".
  let expr = "<math><mn>5</mn><mi>x</mi><mo>+</mo><mn>1</mn><mo>≡</mo><mn>13</mn><mo>(</mo><mi>mod</mi><mn>26</mn><mo>)</mo></math>";
  test("ru", "ClearSpeak", expr, "5 икс плюс 1 сравнимо с 13, по модулю 26")?;
  let not_congruent = "<math><mi>q</mi><mo>≢</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mi>p</mi><mo>)</mo></math>";
  test("ru", "ClearSpeak", not_congruent, "ку не сравнимо с 1, по модулю пэ")?;
  return Ok(());
}

#[test]
fn localized_partial_derivative_subscript() -> Result<()> {
    // PRs #1448 and #1453: subscript notation has the same Russian reading in every speech mode.
    localized_speech("<math><msub><mo>∂</mo><mi>x</mi></msub><mi>f</mi></math>",
        "частная производная эф по икс")?;
    localized_speech("<math><msub><mi>𝜕</mi><mi>𝑥</mi></msub><mi>f</mi></math>",
        "частная производная эф по икс")?;
    return localized_speech("<math><msubsup><mo>∂</mo><mi>x</mi><mn>2</mn></msubsup><mi>f</mi></math>",
        "частная производная порядка 2 эф по икс");
}

#[test]
fn localized_partial_derivative_subscript_orders() -> Result<()> {
    // First order is implicit; numeric and symbolic higher orders are spoken once, without an ordinal suffix.
    localized_speech("<math><msubsup><mo>∂</mo><mi>x</mi><mn>1</mn></msubsup><mi>f</mi></math>",
        "частная производная эф по икс")?;
    localized_speech("<math><msubsup><mo>∂</mo><mi>x</mi><mn>5</mn></msubsup><mi>f</mi></math>",
        "частная производная порядка 5 эф по икс")?;
    return localized_speech("<math><msubsup><mo>∂</mo><mi>x</mi><mi>n</mi></msubsup><mi>f</mi></math>",
        "частная производная порядка эн эф по икс");
}

#[test]
fn localized_derivative_compound_operand() -> Result<()> {
    // The shared phrase slot must introduce a compound operand with the genitive "выражения".
    for expr in [
        "<math><mfrac><mrow><mi>d</mi><mrow><mo>(</mo><mi>x</mi><mo>+</mo><mi>y</mi><mo>)</mo></mrow></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>",
        "<math><msub><mo>∂</mo><mi>x</mi></msub><mrow><mo>(</mo><mi>x</mi><mo>+</mo><mi>y</mi><mo>)</mo></mrow></math>",
    ] {
        for style in ["ClearSpeak", "SimpleSpeak"] {
            for verbosity in ["Terse", "Medium", "Verbose"] {
                init_nav("ru", expr)?;
                set_preference("SpeechStyle", style)?;
                set_preference("Verbosity", verbosity)?;
                let speech = get_spoken_text()?;
                assert!(speech.contains("производная выражения"), "{style}/{verbosity}: {speech}");
                assert!(speech.contains("икс плюс игрек"), "{style}/{verbosity}: {speech}");
                assert!(speech.ends_with("по икс"), "{style}/{verbosity}: {speech}");
            }
        }
    }
    return Ok(());
}

#[test]
fn localized_derivative_invisible_times() -> Result<()> {
    // An authored U+2062 can encode Leibniz notation; an explicit multiplication dot cannot.
    localized_speech("<math><mfrac><mrow><mi>d</mi><mo>⁢</mo><mi>y</mi></mrow><mrow><mi>d</mi><mo>⁢</mo><mi>x</mi></mrow></mfrac></math>",
        "производная игрек по икс")?;
    for style in ["ClearSpeak", "SimpleSpeak"] {
        init_nav("ru", "<math><mfrac><mrow><mi>d</mi><mo>⋅</mo><mi>y</mi></mrow><mrow><mi>d</mi><mo>⋅</mo><mi>x</mi></mrow></mfrac></math>")?;
        set_preference("SpeechStyle", style)?;
        let speech = get_spoken_text()?;
        assert!(!speech.contains("производная"), "{style}: {speech}");
        assert!(speech.contains("игрек") && speech.contains("икс"), "{style}: {speech}");
    }
    return Ok(());
}

#[test]
fn localized_partial_derivative_subscript_boundaries() -> Result<()> {
    // A standalone operator, inverse, mixed variable, or literal notation must retain its written structure.
    let expressions = [
        "<math><msub><mo>∂</mo><mi>x</mi></msub><mo>+</mo><mi>f</mi></math>",
        "<math><msup><msub><mo>∂</mo><mi>x</mi></msub><mrow><mo>-</mo><mn>1</mn></mrow></msup><mi>f</mi></math>",
        "<math><msub><mo>∂</mo><mrow><mi>x</mi><mi>x</mi></mrow></msub><mi>f</mi></math>",
        "<math><mrow intent=':literal'><msub><mo>∂</mo><mi>x</mi></msub><mi>f</mi></mrow></math>",
    ];
    for expr in expressions {
        for style in ["ClearSpeak", "SimpleSpeak"] {
            init_nav("ru", expr)?;
            set_preference("SpeechStyle", style)?;
            let speech = get_spoken_text()?;
            assert!(!speech.contains("по икс"), "{style}: {speech}");
            assert!(speech.contains("эф") && speech.contains("икс"), "{style}: {speech}");
        }
    }
    return Ok(());
}

#[test]
fn localized_inferred_derivative_navigation() -> Result<()> {
    // ReadCurrent must agree with full speech for inferred notation as well as explicit derivative intents.
    for expr in [
        "<math><mfrac><mrow><mo>∂</mo><mi>f</mi></mrow><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac></math>",
        "<math><msub><mo>∂</mo><mi>x</mi></msub><mi>f</mi></math>",
    ] {
        for style in ["ClearSpeak", "SimpleSpeak"] {
            init_nav("ru", expr)?;
            set_preference("SpeechStyle", style)?;
            let speech = do_navigate_command("ReadCurrent")?.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(speech.contains("частная производная эф по икс"), "{style}: {speech}");
        }
    }
    return Ok(());
}
