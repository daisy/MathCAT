//! Core Simplified Chinese speech and navigation regression tests.

use crate::common::*;
use anyhow::Result;

#[test]
fn fractions_use_denominator_first_order() -> Result<()> {
    test(
        "zh-cn",
        "SimpleSpeak",
        "<math><mfrac><mn>1</mn><mn>2</mn></mfrac></math>",
        "2 分之 1",
    )?;

    let complex =
        "<math><mfrac><mi>a</mi><mrow><mi>b</mi><mo>+</mo><mn>1</mn></mrow></mfrac></math>";
    test(
        "zh-cn",
        "SimpleSpeak",
        complex,
        "分数, b 加 1, 分之 a, 结束分数",
    )?;
    test("zh-cn", "ClearSpeak", complex, "分数，分子为 a; 分母为 b 加 1")
}

#[test]
fn base_zh_locale_reads_a_simple_fraction() -> Result<()> {
    // The generic code must still load usable Chinese rules without a base zh rule file.
    return test(
        "zh",
        "SimpleSpeak",
        "<math><mfrac><mn>1</mn><mn>2</mn></mfrac></math>",
        "2 分之 1",
    );
}

#[test]
fn roots_and_powers_use_chinese_word_order() -> Result<()> {
    test(
        "zh-cn",
        "SimpleSpeak",
        "<math><msqrt><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow></msqrt></math>",
        "根号 x 加 y 结束根号",
    )?;
    test(
        "zh-cn",
        "SimpleSpeak",
        "<math><mroot><mi>x</mi><mi>n</mi></mroot></math>",
        "x 的 n 次方根",
    )?;
    test_prefs(
        "zh-cn",
        "SimpleSpeak",
        vec![("Verbosity", "Terse")],
        "<math><mroot><mi>x</mi><mn>3</mn></mroot></math>",
        "x 的 立方根",
    )?;
    test(
        "zh-cn",
        "SimpleSpeak",
        "<math><mroot><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mi>n</mi></mroot></math>",
        "x 加 y 的 n 次方根, 结束根号",
    )?;
    test(
        "zh-cn",
        "SimpleSpeak",
        "<math><msup><mi>x</mi><mi>n</mi></msup></math>",
        "x 的 n 次方",
    )?;
    test(
        "zh-cn",
        "LiteralSpeak",
        "<math><mroot><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mi>n</mi></mroot></math>",
        "根指数 n 根号, x 加 y, 结束根号",
    )
}

#[test]
fn clearspeak_ordinal_exponents_keep_the_chinese_power_noun() -> Result<()> {
    // Chinese exponent readings use "次方" rather than an inflected ordinal form.
    test_prefs(
        "zh-cn",
        "ClearSpeak",
        vec![("ClearSpeak_Exponents", "Ordinal")],
        "<math><msup><mi>x</mi><mn>4</mn></msup></math>",
        "x 的 4 次方",
    )
}

#[test]
fn confirmed_repairs_have_regression_coverage() -> Result<()> {
    // Keep the repaired readings consistent across both Chinese speech styles.
    let cases = [
        (
            "floor-and-ceiling",
            "<math><mrow><mo>&#x230a;</mo><mi>x</mi><mo>&#x230b;</mo></mrow><mo>+</mo><mrow><mo>&#x2308;</mo><mi>y</mi><mo>&#x2309;</mo></mrow></math>",
            "x 向下取整 加 y 向上取整",
        ),
        (
            "second-partial-derivative",
            "<math><mfrac><mrow><msup><mo>&#x2202;</mo><mn>2</mn></msup><mi>f</mi></mrow><mrow><mo>&#x2202;</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>",
            "f 对 x 的二阶偏导数",
        ),
        (
            "square-meter",
            "<math><mn>3</mn><msup><mi intent=':unit'>m</mi><mn>2</mn></msup></math>",
            "3 平方米",
        ),
        (
            "cubic-meter",
            "<math><mn>2</mn><msup><mi intent=':unit'>m</mi><mn>3</mn></msup></math>",
            "2 立方米",
        ),
        (
            "general-unit-power",
            "<math><msup><mi intent=':unit'>m</mi><mn>4</mn></msup></math>",
            "米的 4 次方",
        ),
        (
            "tilde-modified-variable",
            "<math><mover><mi>z</mi><mo>&#x303;</mo></mover></math>",
            "z 上加波浪线",
        ),
    ];

    for style in ["SimpleSpeak", "ClearSpeak"] {
        for (name, mathml, expected) in cases {
            test("zh-cn", style, mathml, expected)
                .map_err(|error| anyhow::anyhow!("{style}/{name}: {error}"))?;
        }
    }
    Ok(())
}

#[test]
fn absolute_values_use_argument_first_order() -> Result<()> {
    let expr =
        "<math><mrow><mo>|</mo><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow><mo>|</mo></mrow></math>";
    test("zh-cn", "SimpleSpeak", expr, "x 加 1 的绝对值")?;
    test("zh-cn", "ClearSpeak", expr, "x 加 1 的绝对值")?;
    test_prefs(
        "zh-cn",
        "ClearSpeak",
        vec![("ClearSpeak_AbsoluteValue", "AbsEnd")],
        expr,
        "x 加 1 的绝对值, 结束绝对值",
    )?;
    test_prefs(
        "zh-cn",
        "ClearSpeak",
        vec![("ClearSpeak_AbsoluteValue", "Cardinality")],
        "<math><mrow><mo>|</mo><mi>S</mi><mo>|</mo></mrow></math>",
        "大写 s 的基数",
    )
}

#[test]
fn literal_speech_matches_documented_examples() -> Result<()> {
    test(
        "zh-cn",
        "LiteralSpeak",
        "<math><mfrac><mn>1</mn><mn>2</mn></mfrac></math>",
        "2 分之 1",
    )?;
    test(
        "zh-cn",
        "LiteralSpeak",
        "<math><msqrt><mi>x</mi></msqrt></math>",
        "根号 x, 结束根号",
    )
}

#[test]
fn units_increment_and_calculus_operators_use_standard_terms() -> Result<()> {
    // Differential operators put their operand before the operator name in Chinese.
    test(
        "zh-cn",
        "SimpleSpeak",
        "<math><mn>1</mn><mi intent=':unit'>kat</mi></math>",
        "1 开特",
    )?;
    test(
        "zh-cn",
        "SimpleSpeak",
        "<math><mo>&#x2206;</mo><mi>x</mi></math>",
        "增量 x",
    )?;
    test(
        "zh-cn",
        "ClearSpeak",
        "<math><mrow intent='laplacian($x)'><mi arg='x'>f</mi></mrow></math>",
        "f 的拉普拉斯算子",
    )?;
    test(
        "zh-cn",
        "ClearSpeak",
        "<math><mrow intent='divergence($x)'><mi arg='x'>f</mi></mrow></math>",
        "f 的散度",
    )?;
    test(
        "zh-cn",
        "ClearSpeak",
        "<math><mrow intent='curl($x)'><mi arg='x'>f</mi></mrow></math>",
        "f 的旋度",
    )?;
    test(
        "zh-cn",
        "ClearSpeak",
        "<math><mrow intent='gradient($x)'><mi arg='x'>f</mi></mrow></math>",
        "f 的梯度",
    )
}

#[test]
fn limit_arrows_and_variable_bars_use_mathematical_context() -> Result<()> {
    // Diagonal arrows denote one-sided limits only in a limit, and a bar over a variable is not a phonetic macron.
    test(
        "zh-cn",
        "SimpleSpeak",
        "<math><munder><mo>lim</mo><mrow><mi>x</mi><mo>&#x2197;</mo><mn>0</mn></mrow></munder></math>",
        "极限，当 x 从下方趋于 0",
    )?;
    test(
        "zh-cn",
        "SimpleSpeak",
        "<math><munder><mo>lim</mo><mrow><mi>x</mi><mo>&#x2198;</mo><mn>0</mn></mrow></munder></math>",
        "极限，当 x 从上方趋于 0",
    )?;
    test(
        "zh-cn",
        "SimpleSpeak",
        "<math><mi>x</mi><mo>&#x2197;</mo><mi>y</mi><mo>,</mo><mi>x</mi><mo>&#x2198;</mo><mi>y</mi></math>",
        "x 右上箭头 y, 逗号; x 右下箭头 y",
    )?;
    test(
        "zh-cn",
        "SimpleSpeak",
        "<math><mover><mi>x</mi><mo>&#xaf;</mo></mover></math>",
        "x 上横线",
    )?;
    test(
        "zh-cn",
        "SimpleSpeak",
        "<math><mo>&#xaf;</mo></math>",
        "长音符",
    )
}

#[test]
fn permutation_cycles_and_repeating_decimals_use_concise_terms() -> Result<()> {
    // Use the standard nouns "轮换" and "循环节", without literal English-style expansion.
    test(
        "zh-cn",
        "ClearSpeak",
        "<math><mrow intent='permutation-cycle($x)'><mi arg='x'>x</mi></mrow></math>",
        "轮换 x",
    )?;
    test(
        "zh-cn",
        "SimpleSpeak",
        "<math><mrow intent='repeating-decimal($a,$b)'><mn arg='a'>0.1</mn><mn arg='b'>6</mn></mrow></math>",
        "0.1 循环节为 6",
    )
}

#[test]
fn permutation_counts_use_mainland_textbook_word_order() -> Result<()> {
    // All supported P-notation layouts mean the number of permutations obtained by taking k from n.
    let cases = [
        "<math><mmultiscripts><mi>P</mi><mi>k</mi><none/><mprescripts/><mi>n</mi><none/></mmultiscripts></math>",
        "<math><mmultiscripts><mi>P</mi><mi>k</mi><none/><mprescripts/><none/><mi>n</mi></mmultiscripts></math>",
        "<math><msubsup><mi>P</mi><mi>k</mi><mi>n</mi></msubsup></math>",
    ];

    for mathml in cases {
        test("zh-cn", "SimpleSpeak", mathml, "n 取 k 的排列数")?;
    }
    Ok(())
}

#[test]
fn ellipses_use_the_standard_symbol_name() -> Result<()> {
    // U+2026 is the general ellipsis; U+22EF keeps its distinct midline name.
    test(
        "zh-cn",
        "SimpleSpeak",
        "<math><mn>1</mn><mo>&#x2026;</mo><mn>3</mn><mo>,</mo><mo>&#x22ef;</mo></math>",
        "1 省略号 3, 逗号, 中线水平省略号",
    )
}

#[test]
fn chemical_equilibrium_arrows_use_standard_reaction_terms() -> Result<()> {
    // Input chemistry marks are stripped, so ⇌ is read as the arrow itself.
    // mhchem's equilibrium arrows are still read as reactions, including which side is favored.
    let equation = |arrow: &str| {
        format!(
            "<math><mrow data-chem-equation='3'><mi mathvariant='normal' data-chem-element='1'>H</mi><mo data-chem-equation-op='1'>{arrow}</mo><mi mathvariant='normal' data-chem-element='1'>I</mi></mrow></math>"
        )
    };
    test(
        "zh-cn",
        "SimpleSpeak",
        &equation("&#x21cc;"),
        "大写 h, 上方为向右鱼叉箭头，下方为向左鱼叉箭头; 大写 i",
    )?;
    test(
        "zh-cn",
        "SimpleSpeak",
        &equation("&#x1f8d1;"),
        "大写 h 可逆反应 大写 i",
    )?;
    test(
        "zh-cn",
        "SimpleSpeak",
        &equation("&#x1f8d3;"),
        "大写 h 平衡偏左 大写 i",
    )?;
    test(
        "zh-cn",
        "SimpleSpeak",
        &equation("&#x1f8d2;"),
        "大写 h 平衡偏右 大写 i",
    )
}

#[test]
fn chemical_quadruple_bond_uses_the_standard_bond_order_term() -> Result<()> {
    // A bond formed by four shared electron pairs is a 四重键, parallel to 单键、双键、三键.
    test(
        "zh-cn",
        "SimpleSpeak",
        "<math><mrow data-chem-formula='3'><mi mathvariant='normal' data-chem-element='1'>C</mi><mo data-chemical-bond='true' data-chem-formula-op='1'>&#x2263;</mo><mi mathvariant='normal' data-chem-element='1'>C</mi></mrow></math>",
        "大写 c, 四重键 大写 c",
    )
}

// MathJax 4 arrow variants retain their reaction meaning in a complete chemical equation.
#[test]
fn mathjax_chemical_arrows() -> Result<()> {
    for (arrow, expected) in [
        ("&#xE408;", "大写 h, 可逆反应 大写 i"),
        ("&#xE409;", "大写 h, 平衡偏右 大写 i"),
        ("&#xE40A;", "大写 h, 平衡偏左 大写 i"),
        ("&#xE429;", "大写 h, 反应形成 大写 i"),
        ("&#xE42D;", "大写 h, 反应形成 大写 i"),
    ] {
        let expr = format!("<math intent=':chemical-equation'><mi mathvariant='normal'>H</mi><mo>{arrow}</mo><mi mathvariant='normal'>I</mi></math>");
        for style in ["SimpleSpeak", "ClearSpeak"] {
            test("zh-cn", style, &expr, expected)?;
        }
    }
    return Ok(());
}

#[test]
fn congruence_modulo() -> Result<()> {
  // "a ≡ b (mod n)": "(mod n)" qualifies the whole relation, so no "times" or parens are spoken, and "≡" is "congruent to".
  // AI-generated translation (Claude Opus 5.5) -- needs review by a native speaker.
  let expr = "<math><mn>5</mn><mi>x</mi><mo>+</mo><mn>1</mn><mo>≡</mo><mn>13</mn><mo>(</mo><mi>mod</mi><mn>26</mn><mo>)</mo></math>";
  // NEEDS VERIFICATION
  test("zh-cn", "ClearSpeak", expr, "5 x 加 1, 同余 13, 模 26")?;
  let not_congruent = "<math><mi>q</mi><mo>≢</mo><mn>1</mn><mo>(</mo><mi>mod</mi><mi>p</mi><mo>)</mo></math>";
  // NEEDS VERIFICATION
  test("zh-cn", "ClearSpeak", not_congruent, "q 不同余 1, 模 p")?;
  return Ok(());
}

/// Purpose: a menclose with only a line on the top and/or bottom is spoken like a bar over and/or under its contents.
#[test]
fn menclose_top_and_bottom_lines() -> Result<()> {
    // NEEDS VERIFICATION by a Simplified Chinese speaker
    test("zh-cn", "ClearSpeak", "<math><menclose notation='top'><mi>x</mi></menclose></math>",
        "x 上横线")?;
    // NEEDS VERIFICATION by a Simplified Chinese speaker
    test("zh-cn", "ClearSpeak", "<math><menclose notation='bottom'><mfrac><mn>3</mn><mn>2</mn></mfrac></menclose></math>",
        "2 分之 3 下方有 长音符")?;
    // NEEDS VERIFICATION by a Simplified Chinese speaker
    test("zh-cn", "ClearSpeak", "<math><menclose notation='top bottom'><mfrac><mn>3</mn><mn>2</mn></mfrac></menclose></math>",
        "2 分之 3 下方有 长音符 上方有 长音符")?;
    return Ok(());
}

/// dy/dx, d/dx y, and the same with "∂" are derivatives. The words are in "Phrases" in definitions.yaml.
/// With a "+" after the fraction, there is nothing to differentiate, so it is just a fraction.
#[test]
fn leibniz_derivatives() -> Result<()> {
    let first = "<math><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>";
    test("zh-cn", "SimpleSpeak", first, "y 对 x 的导数")?;
    let second = "<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test("zh-cn", "SimpleSpeak", second, "y 对 x 的二阶导数")?;
    let fifth = "<math><mfrac><mrow><msup><mi>d</mi><mn>5</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>5</mn></msup></mrow></mfrac></math>";
    test("zh-cn", "SimpleSpeak", fifth, "y 对 x 的 5 阶导数")?;
    let nth = "<math><mfrac><msup><mi>d</mi><mi>n</mi></msup><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("zh-cn", "SimpleSpeak", nth, "y 对 x 的 n 阶导数")?;
    let partial_first = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mi>y</mi></math>";
    test("zh-cn", "SimpleSpeak", partial_first, "y 对 x 的偏导数")?;
    let partial_second = "<math><mfrac><mrow><msup><mo>∂</mo><mn>2</mn></msup><mi>y</mi></mrow><mrow><mo>∂</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>";
    test("zh-cn", "SimpleSpeak", partial_second, "y 对 x 的二阶偏导数")?;
    let partial_nth = "<math><mfrac><msup><mo>∂</mo><mi>n</mi></msup><mrow><mo>∂</mo><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("zh-cn", "SimpleSpeak", partial_nth, "y 对 x 的 n 阶偏导数")?;
    let plus = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mo>+</mo><mi>y</mi></math>";
    test("zh-cn", "SimpleSpeak", plus, "分数, 偏导数 x, 分之 偏导数, 结束分数; 加 y")?;
    return Ok(());
}
