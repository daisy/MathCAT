/// Tests for rules in SharedRules/calculus.yaml and the intent rules in general.yaml
/// (határozott integrál, derivált, Leibniz-féle deriváltak, parciális deriváltak, szakaszos tizedes tört).
/// A várt szövegeket a magyar szabályokból vezettem le; futtatás után ellenőrizendők.
use crate::common::*;
use anyhow::Result;

const VERBOSE: [(&str, &str); 1] = [("Verbosity", "Verbose")];

#[test]
fn definite_integral_bounds() -> Result<()> {
    let expr = r#"<math>
        <msubsup intent="definite-integral($lo,$hi)">
            <mo>∫</mo><mn arg="lo">0</mn><mn arg="hi">1</mn>
        </msubsup>
    </math>"#;
    test("hu", "ClearSpeak", expr, "integrál ettől: 0 eddig: 1")?;
    test("hu", "SimpleSpeak", expr, "integrál ettől: 0 eddig: 1")?;
    Ok(())
}

#[test]
fn definite_integral_domain() -> Result<()> {
    let expr = r#"<math>
        <msub intent="definite-integral($domain)">
            <mo>∫</mo><mi arg="domain">D</mi>
        </msub>
    </math>"#;
    test("hu", "ClearSpeak", expr, "integrál nagy d felett")?;
    Ok(())
}

#[test]
fn derivative_intent_orders() -> Result<()> {
    let first = r#"<math><mrow intent="derivative($f,$x,1)"><mi arg="f">f</mi><mi arg="x">x</mi></mrow></math>"#;
    test("hu", "ClearSpeak", first, "f x szerinti deriváltja")?;
    let second = r#"<math><mrow intent="derivative($f,$x,2)"><mi arg="f">f</mi><mi arg="x">x</mi></mrow></math>"#;
    test("hu", "ClearSpeak", second, "f x szerinti második deriváltja")?;
    let symbolic = r#"<math><mrow intent="derivative($f,$x,$n)"><mi arg="f">f</mi><mi arg="x">x</mi><mi arg="n">n</mi></mrow></math>"#;
    test("hu", "ClearSpeak", symbolic, "f x szerinti n-edik deriváltja")?;
    Ok(())
}

fn leibniz(order: &str) -> String {
    format!(r#"<math>
        <mfrac>
            <mrow><msup><mi>d</mi><mn>{order}</mn></msup><mo>&#x2062;</mo><mi>y</mi></mrow>
            <mrow><mi>d</mi><mo>&#x2062;</mo><msup><mi>x</mi><mn>{order}</mn></msup></mrow>
        </mfrac>
    </math>"#)
}

#[test]
fn leibniz_first_order() -> Result<()> {
    let expr = r#"<math>
        <mfrac>
            <mrow><mi>d</mi><mo>&#x2062;</mo><mi>y</mi></mrow>
            <mrow><mi>d</mi><mo>&#x2062;</mo><mi>x</mi></mrow>
        </mfrac>
    </math>"#;
    test("hu", "ClearSpeak", expr, "d y per d x")?;
    test_prefs("hu", "ClearSpeak", VERBOSE.to_vec(), expr, "y x szerinti első deriváltja")?;
    Ok(())
}

#[test]
fn leibniz_higher_order() -> Result<()> {
    test("hu", "ClearSpeak", &leibniz("2"), "d négyzet y per d x négyzet")?;
    test("hu", "SimpleSpeak", &leibniz("2"), "d négyzet y per d x négyzet")?;
    test("hu", "ClearSpeak", &leibniz("3"), "d köb y per d x köb")?;
    test("hu", "ClearSpeak", &leibniz("4"), "d negyedik hatvány y per d x negyedik hatvány")?;
    test_prefs("hu", "ClearSpeak", VERBOSE.to_vec(), &leibniz("2"), "y x szerinti második deriváltja")?;
    test_prefs("hu", "ClearSpeak", VERBOSE.to_vec(), &leibniz("3"), "y x szerinti harmadik deriváltja")?;
    Ok(())
}

#[test]
fn leibniz_operator_form() -> Result<()> {
    // d/dx y és d²/dx² y: az operandus a tört után áll
    let first = r#"<math>
        <mrow>
            <mfrac>
                <mi>d</mi>
                <mrow><mi>d</mi><mo>&#x2062;</mo><mi>x</mi></mrow>
            </mfrac>
            <mo>&#x2062;</mo>
            <mi>y</mi>
        </mrow>
    </math>"#;
    test("hu", "ClearSpeak", first, "d y per d x")?;
    test_prefs("hu", "ClearSpeak", VERBOSE.to_vec(), first, "y x szerinti első deriváltja")?;
    let second = r#"<math>
        <mrow>
            <mfrac>
                <msup><mi>d</mi><mn>2</mn></msup>
                <mrow><mi>d</mi><mo>&#x2062;</mo><msup><mi>x</mi><mn>2</mn></msup></mrow>
            </mfrac>
            <mo>&#x2062;</mo>
            <mi>y</mi>
        </mrow>
    </math>"#;
    test("hu", "ClearSpeak", second, "d négyzet y per d x négyzet")?;
    test_prefs("hu", "ClearSpeak", VERBOSE.to_vec(), second, "y x szerinti második deriváltja")?;
    Ok(())
}

#[test]
fn partial_derivative_variable() -> Result<()> {
    let expr = r#"<math><mrow intent="partial-derivative($x)"><mo>∂</mo><mi arg="x">x</mi></mrow></math>"#;
    test("hu", "ClearSpeak", expr, "parciális x")?;
    Ok(())
}

#[test]
fn partial_derivative_single_variable() -> Result<()> {
    let expr = r#"<math><mrow intent="partial-derivative($f,$x,2)"><mi arg="f">f</mi><mi arg="x">x</mi></mrow></math>"#;
    test("hu", "ClearSpeak", expr, "parciális második f parciális x négyzet")?;
    test_prefs("hu", "ClearSpeak", VERBOSE.to_vec(), expr, "f második parciális deriváltja x szerint kétszer")?;
    Ok(())
}

#[test]
fn partial_derivative_two_variables() -> Result<()> {
    let expr = r#"<math><mrow intent="partial-derivative($f,$x,3,$y,1)">
        <mi arg="f">f</mi><mi arg="x">x</mi><mi arg="y">y</mi></mrow></math>"#;
    test("hu", "ClearSpeak", expr, "parciális negyedik f parciális x köb parciális y")?;
    test_prefs("hu", "ClearSpeak", VERBOSE.to_vec(), expr,
        "f negyedik parciális deriváltja x szerint három alkalommal és y szerint egyszer")?;
    Ok(())
}

#[test]
fn partial_derivative_symbolic_order() -> Result<()> {
    let expr = r#"<math><mrow intent="partial-derivative($f,$x,$n)">
        <mi arg="f">f</mi><mi arg="x">x</mi><mi arg="n">n</mi></mrow></math>"#;
    test("hu", "ClearSpeak", expr, "parciális n-edik f parciális x n-edik hatvány")?;
    test_prefs("hu", "ClearSpeak", VERBOSE.to_vec(), expr, "f n-edik parciális deriváltja x szerint n alkalommal")?;
    Ok(())
}

#[test]
fn repeating_decimal_with_prefix() -> Result<()> {
    let expr = r#"<math><mrow intent="repeating-decimal($prefix,$rep)">
        <mn arg="prefix">0,1</mn><mn arg="rep">3</mn></mrow></math>"#;
    test("hu", "ClearSpeak", expr, "0,1 ismétlődő szakasszal: 3")?;
    Ok(())
}

#[test]
fn repeating_decimal_period_only() -> Result<()> {
    let expr = r#"<math><mrow intent="repeating-decimal($rep)"><mn arg="rep">3</mn></mrow></math>"#;
    test("hu", "ClearSpeak", expr, "szakaszos tizedes tört: 3")?;
    Ok(())
}

#[test]
fn blank_and_invisible_operator_intents() -> Result<()> {
    let blank = r#"<math><mi>x</mi><mo>=</mo><mrow intent="blank"/></math>"#;
    test("hu", "ClearSpeak", blank, "x egyenlő üres")?;
    let invisible = r#"<math><mrow intent="invisible-times($a,$b)"><mi arg="a">a</mi><mi arg="b">b</mi></mrow></math>"#;
    test("hu", "ClearSpeak", invisible, "a b")?;
    Ok(())
}

/// dy/dx, d/dx y, and the same with "∂" are derivatives. The words are in "Phrases" in definitions.yaml.
/// With a "+" after the fraction, there is nothing to differentiate, so it is just a fraction.
#[test]
fn leibniz_derivatives() -> Result<()> {
    let first = "<math><mfrac><mrow><mi>d</mi><mi>y</mi></mrow><mrow><mi>d</mi><mi>x</mi></mrow></mfrac></math>";
    test("hu", "SimpleSpeak", first, "d y per d x")?;
    let second = "<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test("hu", "SimpleSpeak", second, "d négyzet y per d x négyzet")?;
    let fifth = "<math><mfrac><mrow><msup><mi>d</mi><mn>5</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>5</mn></msup></mrow></mfrac></math>";
    test("hu", "SimpleSpeak", fifth, "d ötödik hatvány y per d x ötödik hatvány")?;
    let nth = "<math><mfrac><msup><mi>d</mi><mi>n</mi></msup><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("hu", "SimpleSpeak", nth, "d n-edik hatvány y per d x n-edik hatvány")?;
    let partial_first = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mi>y</mi></math>";
    test("hu", "SimpleSpeak", partial_first, "parciális első y parciális x")?;
    let partial_second = "<math><mfrac><mrow><msup><mo>∂</mo><mn>2</mn></msup><mi>y</mi></mrow><mrow><mo>∂</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>";
    test("hu", "SimpleSpeak", partial_second, "parciális második y parciális x négyzet")?;
    let partial_nth = "<math><mfrac><msup><mo>∂</mo><mi>n</mi></msup><mrow><mo>∂</mo><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test("hu", "SimpleSpeak", partial_nth, "parciális n-edik y parciális x n-edik hatvány")?;
    let plus = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mo>+</mo><mi>y</mi></math>";
    test("hu", "SimpleSpeak", plus, "tört, parciális derivált per, parciális derivált x, tört vége; plusz y")?;
    return Ok(());
}

/// The words for derivatives depend on the verbosity.
#[test]
fn leibniz_derivative_verbosity() -> Result<()> {
    let second = "<math><mfrac><msup><mi>d</mi><mn>2</mn></msup><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac><mi>y</mi></math>";
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], second, "y x szerinti második deriváltja")?;
    let nth = "<math><mfrac><msup><mi>d</mi><mi>n</mi></msup><mrow><mi>d</mi><msup><mi>x</mi><mi>n</mi></msup></mrow></mfrac><mi>y</mi></math>";
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], nth, "y x szerinti n-edik deriváltja")?;
    let partial_first = "<math><mfrac><mo>∂</mo><mrow><mo>∂</mo><mi>x</mi></mrow></mfrac><mi>y</mi></math>";
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], partial_first, "y első parciális deriváltja x szerint egyszer")?;
    let partial_second = "<math><mfrac><mrow><msup><mo>∂</mo><mn>2</mn></msup><mi>y</mi></mrow><mrow><mo>∂</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>";
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Verbose")], partial_second, "y második parciális deriváltja x szerint kétszer")?;
    return Ok(());
}
