/// Tests for rules shared between various speech styles:
/// *  this has tests focused on the various alphabets
use crate::common::*;
use anyhow::Result;


#[test]
fn silent_intent() -> Result<()> {
    let expr = "<math> <mrow intent='testing:silent($arg1, $arg2)'><mn arg='arg1'>2</mn> <mi arg='arg2'>x</mi></mrow> </math>";
    test("nb", "SimpleSpeak", expr, "2 x")?;
    test("nb", "LiteralSpeak", expr, "2 x")?;
    return Ok(());

}

#[test]
fn prefix_intent() -> Result<()> {
    let expr = r#"<math><msup intent='testing:prefix($x)'> <mi arg='x'>x</mi> <mi>T</mi> </msup> </math>"#;
    test("nb", "SimpleSpeak", expr, "testing x")?;
    return Ok(());

}

#[test]
fn postfix_intent() -> Result<()> {
    let expr = r#"<math><msup intent='testing:postfix($x)'> <mi arg='x'>x</mi> <mi>T</mi> </msup> </math>"#;
    test("nb", "SimpleSpeak", expr, "x testing")?;
    return Ok(());

}

#[test]
fn infix_intent() -> Result<()> {
    let expr = r#"<math><mrow intent='testing:infix($x, $y, $z, 2)'>
        <mi arg='x'>x</mi>
        <mi arg='y'>y</mi>
        <mi arg='z'>z</mi>
    </mrow> </math>"#;
    test("nb", "SimpleSpeak", expr, "x testing y testing z testing 2")?;
    return Ok(());

}

#[test]
fn infix_intent_no_args() -> Result<()> {
    // this is illegal intent, so it is just an mrow with one child
    let expr = r#"<math><mrow intent='testing:infix()'>
        <mi arg='x'>x</mi>
    </mrow> </math>"#;
    test("nb", "SimpleSpeak", expr, "x")?;
    return Ok(());

}

#[test]
fn infix_intent_one_arg() -> Result<()> {
    let expr = r#"<math><mrow intent='testing:infix($x)'>
        <mi arg='x'>x</mi>
    </mrow> </math>"#;
    // Note: we say the intent name because there are infix plus/minus with a single arg due to continued rows or combined columns
    test("nb", "SimpleSpeak", expr, "testing x")?;
    return Ok(());

}

#[test]
fn function_intent() -> Result<()> {
    let expr = r#"<math><mrow intent='testing:function($x, $y, $z, 2)'>
        <mi arg='x'>x</mi>
        <mi arg='y'>y</mi>
        <mi arg='z'>z</mi>
    </mrow> </math>"#;
    test("nb", "SimpleSpeak", expr, "testing av x komma; y komma; z komma; 2")?;
    return Ok(());

}

#[test]
fn function_no_args_intent() -> Result<()> {
    // this is illegal intent, so it is just an mrow with one child
    let expr = r#"<math><mrow intent='testing:function()'>
        <mi arg='x'>x</mi>
    </mrow> </math>"#;
    test("nb", "SimpleSpeak", expr, "x")?;
    return Ok(());

}

#[test]
fn function_one_arg_intent() -> Result<()> {
    let expr = r#"<math><mrow intent='testing:function($x)'>
        <mi arg='x'>x</mi>
    </mrow> </math>"#;
    test("nb", "SimpleSpeak", expr, "testing av x")?;
    return Ok(());

}

#[test]
fn silent_intent_mi() -> Result<()> {
    let expr = "<math> <mn>2</mn> <mi intent=':silent'>x</mi></math>";
    test("nb", "SimpleSpeak", expr, "2")?;
    test("nb", "ClearSpeak", expr, "2")?;
    return Ok(());

}

#[test]
fn silent_intent_msup() -> Result<()> {
    let expr = "<math>
        <msup intent='index:silent($H,$n)'>
            <mi arg='H' mathvariant='normal'>H</mi>
            <mn arg='n'>2</mn>
        </msup></math>";
    test("nb", "SimpleSpeak", expr, "stor h 2")?;
    test("nb", "ClearSpeak", expr, "stor h 2")?;
    return Ok(());

}

#[test]
fn silent_intent_underscore() -> Result<()> {
    let expr = "<math>
        <msup intent='_($H,$n)'>
            <mi arg='H' mathvariant='normal'>H</mi>
            <mn arg='n'>2</mn>
        </msup></math>";
    test("nb", "SimpleSpeak", expr, "stor h 2")?;
    test("nb", "ClearSpeak", expr, "stor h 2")?;
    return Ok(());

}

#[test]
fn intent_prob_x() -> Result<()> {
    init_logger();
    let expr = "<math>
    <msup intent='$op($arg)'>
        <mi arg='arg'>x</mi>
        <mi arg='op' intent='sannsynligheten' mathvariant='normal'>P</mi>
    </msup></math>";
    test("nb", "ClearSpeak", expr, "sannsynligheten av x")?;
    return Ok(());

}

#[test]
fn image_function_intent() -> Result<()> {
    let expr = "<math>
    <mrow intent='image:function($x)'>
        <mi arg='x'>f</mi>
    </mrow></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Verbose")], expr, "bildet til f")?;
    return Ok(());

}

#[test]
fn domain_function_intent() -> Result<()> {
    let expr = r#"<math><msub intent='domain:function($f)'>
        <mi>D</mi>
        <mi arg='f'>f</mi>
    </msub></math>"#;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "definisjonsmengden til f")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "definisjonsmengden til f")?;
    return Ok(());
}

#[test]
fn codomain_function_intent() -> Result<()> {
    let expr = r#"<math><msub intent='codomain:function($f)'>
        <mi>V</mi>
        <mi arg='f'>f</mi>
    </msub></math>"#;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "verdimengden til f")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "verdimengden til f")?;
    return Ok(());
}

#[test]
fn gcd_function() -> Result<()> {
    let expr = r#"<math><mrow intent='greatest-common-divisor:function($x, $y)'>
        <mi>gcd</mi><mo>(</mo><mn arg='x'>8</mn><mo>,</mo><mn arg='y'>4</mn><mo>)</mo>
    </mrow></math>"#;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "største felles divisor til 8 og, 4")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "største felles divisor til 8 og, 4")?;
    return Ok(());
}

#[test]
fn lcm_function() -> Result<()> {
    let expr = r#"<math><mrow intent='least-common-multiple:function($x, $y)'>
        <mi>lcm</mi><mo>(</mo><mn arg='x'>2</mn><mo>,</mo><mn arg='y'>6</mn><mo>)</mo>
    </mrow></math>"#;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "minste felles multiplum til 2 og, 6")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "minste felles multiplum til 2 og, 6")?;
    return Ok(());
}


#[test]
fn set_difference_intent() -> Result<()> {
    let expr = r#"<math><mrow intent='set-difference:function($x, $y)'>
        <mi arg='x'>A</mi>
        <mo>\</mo>
        <mn arg='y'>B</mn>
    </mrow></math>"#;
    test("nb", "SimpleSpeak", expr, "mengdedifferanse av stor a og, stor b")?;
    test("nb", "ClearSpeak", expr, "mengdedifferanse av stor a og, stor b")?;
    return Ok(());
}

#[test]
fn cardinality_intent() -> Result<()> {
    let expr = r#"<math><mrow intent='cardinality:function($x)'>
    <mo>|</mo>
        <mi arg='x'>A</mi>
        <mo>|</mo>
    </mrow></math>"#;
    test("nb", "SimpleSpeak", expr, "kardinaliteten til stor a")?;
    test("nb", "ClearSpeak", expr, "kardinaliteten til stor a")?;
    return Ok(());
}

#[test]
fn sum_intent() -> Result<()> {
    let expr = r#"<math><mrow intent='sum:function($x, $y, $z)'>
    <munderover>
    <mo>∑</mo>
        <mn arg='x'>1</mn>
        <mn arg='y'>10</mn>
        </munderover><mi arg='z'>x</mi>
    </mrow></math>"#;
    test("nb", "SimpleSpeak", expr, "sum fra 1 til 10 av x")?;
    test("nb", "ClearSpeak", expr, "sum fra 1 til 10 av x")?;
    return Ok(());
}

#[test]
fn sin_intent() -> Result<()> {
    let expr = r#"<math><mrow intent='sine:function($x)'>
    <mi>sin</mi><mi arg='x'>x</mi>
    </mrow></math>"#;
    test("nb", "SimpleSpeak", expr, "sinus av x")?;
    test("nb", "ClearSpeak", expr, "sinus av x")?;
    return Ok(());
}

#[test]
fn conditional_probability_intent() -> Result<()> {
    let expr = r#"<math><mrow intent='conditional-probability:function($x, $y)'>
    <mi>P</mi><mo>(</mo>
        <mn arg='x'>A</mn>
        <mo>|</mo>
        <mn arg='y'>B</mn><mo>)</mo>
    </mrow></math>"#;
    test("nb", "SimpleSpeak", expr, "sannsynligheten av stor a gitt, stor b")?;
    test("nb", "ClearSpeak", expr, "sannsynligheten av stor a gitt, stor b")?;
    return Ok(());
}

#[test]
fn braced_group_function() -> Result<()> {
    let expr = r#"<math><mrow intent='braced-group:function($x, $y)'>
        <mo>(</mo><mi arg='x'>x</mi><mo>,</mo><mi arg='y'>y</mi><mo>)</mo>
    </mrow></math>"#;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Medium")], expr, "gruppering av x komma; y")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "gruppering av x komma; y")?;
    return Ok(());
}

#[test]
fn partial_derivative_nb() -> Result<()> {
    let expr = r#"<math>
      <mfrac intent='partial-derivative($f,$x,1)'>
    <mrow>
      <mo>∂</mo><mi arg='f'>f</mi>
    </mrow>
    <mrow>
      <mo>∂</mo>
      <mi arg='x'>x</mi>
    </mrow>
  </mfrac>
    </math>"#;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "dell f, over, dell x")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "partiellderivert av f med hensyn på x")?;
    return Ok(());
}

#[test]
fn partial_derivative_second_nb() -> Result<()> {
    let expr = r#"<math>
  <mfrac intent='partial-derivative($f,$x,2)'>
    <mrow>
      <msup><mo>∂</mo><mn>2</mn></msup>
      <mi arg='f'>f</mi>
    </mrow>
    <mrow>
      <mo>∂</mo>
      <msup><mi arg='x'>x</mi><mn>2</mn></msup>
    </mrow>
  </mfrac>
    </math>"#;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "dell i andre f, over, dell x i andre")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "andreordens partiellderivert av f med hensyn på x")?;
    return Ok(());
}

#[test]
fn partial_derivative_second_two_variables_nb() -> Result<()> {
    let expr = r#"<math>
  <mfrac intent='partial-derivative($f,$x,1,$y,1)'>
    <mrow>
      <msup><mo>∂</mo><mn>2</mn></msup>
      <mi arg='f'>f</mi>
    </mrow>
    <mrow>
      <mo>∂</mo>
      <mi arg='x'>x</mi>
            <mo>∂</mo>
      <mi arg='y'>y</mi>
    </mrow>
  </mfrac>
    </math>"#;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "dell i andre f, over, dell x, dell y")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "andreordens partiellderivert av f, først med hensyn på y, så med hensyn på x")?;
    return Ok(());
}

#[test]
fn partial_derivative_three_variables_nb() -> Result<()> {
    let expr = r#"<math>
  <mfrac intent='partial-derivative($f,$x,2,$y,1,$z,1)'>
    <mrow>
      <msup><mo>∂</mo><mn>4</mn></msup>
      <mi arg='f'>f</mi>
    </mrow>
    <mrow>
      <mo>∂</mo>
      <msup><mi arg='x'>x</mi><mn>2</mn></msup>
      <mo>∂</mo>
      <mi arg='y'>y</mi>
            <mo>∂</mo>
      <mi arg='z'>z</mi>
    </mrow>
  </mfrac>
    </math>"#;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "dell i fjerde f, over, dell x i andre, dell y, dell z")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "fjerdeordens partiellderivert av f, først med hensyn på z, så med hensyn på y, så 2 ganger med hensyn på x")?;
    return Ok(());
}

#[test]
fn partial_derivative_four_variables_nb() -> Result<()> {
    let expr = r#"<math>
  <mfrac intent='partial-derivative($f,$x,2,$y,1,$z,1,$k,2)'>
    <mrow>
      <msup><mo>∂</mo><mn>6</mn></msup>
      <mi arg='f'>f</mi>
    </mrow>
    <mrow>
      <mo>∂</mo>
      <msup><mi arg='x'>x</mi><mn>2</mn></msup>
      <mo>∂</mo>
      <mi arg='y'>y</mi>
            <mo>∂</mo>
      <mi arg='z'>z</mi>
            <mo>∂</mo>
      <msup><mi arg='k'>k</mi><mn>2</mn></msup>
    </mrow>
  </mfrac>
    </math>"#;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "dell i sjette f, over, dell x i andre, dell y, dell z, dell k i andre")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "sjetteordens partiellderivert av f, først 2 ganger med hensyn på k, så med hensyn på z, så med hensyn på y, så 2 ganger med hensyn på x")?;
    return Ok(());
}

#[test]
fn partial_derivative_symbols_nb() -> Result<()> {
    let expr = r#"<math>
  <mfrac intent='partial-derivative($f,$x,$n)'>
    <mrow>
      <msup><mo>∂</mo><mi arg='n'>n</mi></msup>
      <mi arg='f'>f</mi>
    </mrow>
    <mrow>
      <mo>∂</mo>
      <msup><mi arg='x'>x</mi><mi>n</mi></msup>
    </mrow>
  </mfrac>
    </math>"#;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "dell opphøyd i n, f, over, dell x opphøyd i n")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "partiellderivert av f, av orden n med hensyn på x")?;
    return Ok(());
}

#[test]
fn partial_derivative_symbols_plus_one_nb() -> Result<()> {
    let expr = r#"<math>
  <mfrac intent='partial-derivative($f,$x,$n,$y,1)'>
    <mrow>
      <msup><mo>∂</mo><mrow><mi arg='n'>n</mi><mo>+</mo><mn>1</mn></mrow></msup>
      <mi arg='f'>f</mi>
    </mrow>
    <mrow>
      <mo>∂</mo>
      <msup><mi arg='x'>x</mi><mi>n</mi></msup>
      <mo>∂</mo><mi arg='y'>y</mi>
    </mrow>
  </mfrac>
    </math>"#;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], expr, "dell opphøyd i n pluss 1, f, over, dell x opphøyd i n, dell y")?;
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Verbose")], expr, "partiellderivert av f, av orden n pluss 1, først med hensyn på y, så n ganger med hensyn på x")?;
    return Ok(());
}

#[test]
fn partial_derivative_non_verbose() -> Result<()> {
    // The total order is an ordinal. An order of 1 is left off after its variable.
    let first = "<math><mrow intent='partial-derivative($f,$x,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>1</mn></mrow></math>";
    for style in ["ClearSpeak", "SimpleSpeak"] {
        for verbosity in ["Terse"] {
            test_prefs("nb", style, vec![("Verbosity", verbosity)], first, "dell f, over, dell x")?;
        }
    }

    // A second-order variable is "squared" after its variable; the total order is still an ordinal.
    let second = "<math><mrow intent='partial-derivative($f,$x,2)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>2</mn></mrow></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], second, "dell i andre f, over, dell x i andre")?;

    // The orders add. 2 + 1 is third; "squared" is spoken for the 2 and the order of 1 is omitted.
    let mixed = "<math><mrow intent='partial-derivative($f,$x,2,$y,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>2</mn><mi arg='y'>y</mi><mn>1</mn></mrow></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], mixed, "dell i tredje f, over, dell x i andre, dell y")?;

    // Three variables: 2 + 1 + 3 is sixth; 3 is "cubed".
    let three = "<math><mrow intent='partial-derivative($f,$x,2,$y,1,$z,3)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>2</mn><mi arg='y'>y</mi><mn>1</mn><mi arg='z'>z</mi><mn>3</mn></mrow></math>";
    test_prefs("nb", "SimpleSpeak", vec![("Verbosity", "Terse")], three, "dell i sjette f, over, dell x i andre, dell y, dell z i tredje")?;

    // Other integers are "to the <ordinal>", without the word "power".
    let fourth = "<math><mrow intent='partial-derivative($f,$x,4)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>4</mn></mrow></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], fourth, "dell i fjerde f, over, dell x i fjerde")?;

    // A symbolic order is not turned into an ordinal. It is spoken as "to the n" beside its variable.
    let symbolic = "<math><mrow intent='partial-derivative($f,$x,$n)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='n'>n</mi></mrow></math>";
    // A symbolic total is spoken as the sum of the orders: "n-th" for a single symbolic order.
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], symbolic, "dell opphøyd i n, f, over, dell x opphøyd i n")?;

    // Two symbolic orders: the total is "m plus n-th", and each order follows its variable.
    let two_symbolic = "<math><mrow intent='partial-derivative($f,$x,$m,$y,$n)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='m'>m</mi><mi arg='y'>y</mi><mi arg='n'>n</mi></mrow></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], two_symbolic, "dell opphøyd i m pluss n, f, over, dell x opphøyd i m, dell y opphøyd i n")?;

    // A numeric last order in a symbolic total is an ordinal word: "n plus first".
    let symbolic_plus_one = "<math><mrow intent='partial-derivative($f,$x,$n,$y,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='n'>n</mi><mi arg='y'>y</mi><mn>1</mn></mrow></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Terse")], symbolic_plus_one, "dell opphøyd i n pluss 1, f, over, dell x opphøyd i n, dell y")?;

    // Verbose names the derivative and says how many times each variable is differentiated.
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Verbose")], first, "partiellderivert av f med hensyn på x")?;

    // Verbose: the orders are summed for the ordinal; "times" follows each count.
    let verbose_fourth = "<math><mrow intent='partial-derivative($f,$x,3,$y,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>3</mn><mi arg='y'>y</mi><mn>1</mn></mrow></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Verbose")], verbose_fourth, "fjerdeordens partiellderivert av f, først med hensyn på y, så 3 ganger med hensyn på x")?;

    // Verbose with symbolic orders: the total is spoken as the sum of the orders, with "-th".
    let verbose_symbolic = "<math><mrow intent='partial-derivative($f,$x,$m,$y,$n)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='m'>m</mi><mi arg='y'>y</mi><mi arg='n'>n</mi></mrow></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Verbose")], verbose_symbolic, "partiellderivert av f, av orden m pluss n, først n ganger med hensyn på y, så m ganger med hensyn på x")?;

    // Verbose with a numeric last order in a symbolic total: "the n plus first".
    let verbose_symbolic_plus_one = "<math><mrow intent='partial-derivative($f,$x,$n,$y,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='n'>n</mi><mi arg='y'>y</mi><mn>1</mn></mrow></math>";
    test_prefs("nb", "ClearSpeak", vec![("Verbosity", "Verbose")], verbose_symbolic_plus_one, "partiellderivert av f, av orden n pluss 1, først med hensyn på y, så n ganger med hensyn på x")?;
    return Ok(());
}

mod w3c;
