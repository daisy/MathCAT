/// Tests for rules shared between various speech styles:
/// *  this has tests focused on the various alphabets
use crate::common::*;
use anyhow::Result;

#[test]
fn definite_integral_domain() -> Result<()> {
    // A single argument identifies the domain of integration.
    let expr = "
        <math>
            <msub intent='definite-integral($domain)'>
                <mo>∫</mo>
                <mi arg='domain'>d</mi>
            </msub>
        </math>";
    test("de", "ClearSpeak", expr, "integral über d")?;
    test("de", "SimpleSpeak", expr, "integral über d")?;
    return Ok(());
}

#[test]
fn definite_integral_bounds() -> Result<()> {
    // Announce both bounds in order, preserving the sign of a compound lower bound.
    let finite = "
        <math>
            <msubsup intent='definite-integral($lo,$hi)'>
                <mo>∫</mo>
                <mn arg='lo'>0</mn>
                <mn arg='hi'>1</mn>
            </msubsup>
        </math>";
    let infinite = "
        <math>
            <msubsup intent='definite-integral($lo,$hi)'>
                <mo>∫</mo>
                <mrow arg='lo'>
                    <mo>−</mo>
                    <mi>∞</mi>
                </mrow>
                <mi arg='hi'>∞</mi>
            </msubsup>
        </math>";
    test("de", "ClearSpeak", finite, "integral von 0 bis 1")?;
    test("de", "SimpleSpeak", finite, "integral von 0 bis 1")?;
    test("de", "ClearSpeak", infinite, "integral von minus unendlich bis unendlich")?;
    test("de", "SimpleSpeak", infinite, "integral von minus unendlich bis unendlich")?;
    return Ok(());
}

#[test]
fn complex_parts_keep_their_operands() -> Result<()> {
    // Explicit function intents must name the part and speak its argument.
    let real = "
        <math>
            <mrow intent='real-part($z)'>
                <mi arg='z'>z</mi>
            </mrow>
        </math>";
    let imaginary = "
        <math>
            <mrow intent='imaginary-part($z)'>
                <mi arg='z'>z</mi>
            </mrow>
        </math>";
    test("de", "ClearSpeak", real, "realteil von z")?;
    test("de", "SimpleSpeak", real, "realteil von z")?;
    test("de", "ClearSpeak", imaginary, "imaginärteil von z")?;
    test("de", "SimpleSpeak", imaginary, "imaginärteil von z")?;
    return Ok(());
}

#[test]
fn complex_parts_without_operands() -> Result<()> {
    // A standalone operator should say only its name, without a trailing "von".
    let real = "
        <math>
            <mi intent='real-part'>ℜ</mi>
        </math>";
    let imaginary = "
        <math>
            <mi intent='imaginary-part'>ℑ</mi>
        </math>";
    test("de", "ClearSpeak", real, "realteil")?;
    test("de", "SimpleSpeak", real, "realteil")?;
    test("de", "ClearSpeak", imaginary, "imaginärteil")?;
    test("de", "SimpleSpeak", imaginary, "imaginärteil")?;
    return Ok(());
}

#[test]
fn magnitude_is_localized_as_norm() -> Result<()> {
    // Double bars infer the magnitude intent, which should use the German term "Norm".
    let expr = "<math><mo>‖</mo><mi>x</mi><mo>‖</mo></math>";
    test("de", "ClearSpeak", expr, "Norm von x")?;
    test("de", "SimpleSpeak", expr, "Norm von x")?;
    Ok(())
}

#[test]
fn clear_speak_short_pause_intent() -> Result<()> {
    // A short pause intent should survive intent inference and render as a comma.
    let expr = "<math><mrow><mi>x</mi><mi intent=':pause-short:y'>y</mi></mrow></math>";
    test("de", "ClearSpeak", expr, "x, y")
}

#[test]
fn clear_speak_medium_pause_intent() -> Result<()> {
    // An unsuffixed pause intent requests the default medium pause.
    let expr = "<math><mrow><mi>x</mi><mi intent=':pause:y'>y</mi></mrow></math>";
    test("de", "ClearSpeak", expr, "x; y")
}

#[test]
fn clear_speak_long_pause_intent() -> Result<()> {
    // A long pause intent should be preserved in ClearSpeak text output.
    let expr = "<math><mrow><mi>x</mi><mi intent=':pause-long:y'>y</mi></mrow></math>";
    test("de", "ClearSpeak", expr, "x; y")
}


#[test]
fn silent_intent() -> Result<()> {
    let expr = "<math> <mrow intent='testing:silent($arg1, $arg2)'><mn arg='arg1'>2</mn> <mi arg='arg2'>x</mi></mrow> </math>";
    test("de", "SimpleSpeak", expr, "2 x")?;
    test("de", "LiteralSpeak", expr, "2 x")?;
    return Ok(());

}

#[test]
fn prefix_intent() -> Result<()> {
    let expr = r#"<math><msup intent='testing:prefix($x)'> <mi arg='x'>x</mi> <mi>T</mi> </msup> </math>"#;
    test("de", "SimpleSpeak", expr, "testing x")?;
    return Ok(());

}

#[test]
fn postfix_intent() -> Result<()> {
    let expr = r#"<math><msup intent='testing:postfix($x)'> <mi arg='x'>x</mi> <mi>T</mi> </msup> </math>"#;
    test("de", "SimpleSpeak", expr, "x testing")?;
    return Ok(());

}

#[test]
fn infix_intent() -> Result<()> {
    let expr = r#"<math><mrow intent='testing:infix($x, $y, $z, 2)'>
        <mi arg='x'>x</mi>
        <mi arg='y'>y</mi>
        <mi arg='z'>z</mi>
    </mrow> </math>"#;
    test("de", "SimpleSpeak", expr, "x testing y testing z testing 2")?;
    return Ok(());

}

#[test]
fn infix_intent_no_args() -> Result<()> {
    // this is illegal intent, so it is just an mrow with one child
    let expr = r#"<math><mrow intent='testing:infix()'>
        <mi arg='x'>x</mi>
    </mrow> </math>"#;
    test("de", "SimpleSpeak", expr, "x")?;
    return Ok(());

}

#[test]
fn infix_intent_one_arg() -> Result<()> {
    let expr = r#"<math><mrow intent='testing:infix($x)'>
        <mi arg='x'>x</mi>
    </mrow> </math>"#;
    // Note: we say the intent name because there are infix plus/minus with a single arg due to continued rows or combined columns
    test("de", "SimpleSpeak", expr, "testing x")?;
    return Ok(());

}

#[test]
fn function_intent() -> Result<()> {
    let expr = r#"<math><mrow intent='testing:function($x, $y, $z, 2)'>
        <mi arg='x'>x</mi>
        <mi arg='y'>y</mi>
        <mi arg='z'>z</mi>
    </mrow> </math>"#;
    test("de", "SimpleSpeak", expr, "testing von x komma y komma z komma 2")?;
    return Ok(());

}

#[test]
fn function_no_args_intent() -> Result<()> {
    // this is illegal intent, so it is just an mrow with one child
    let expr = r#"<math><mrow intent='testing:function()'>
        <mi arg='x'>x</mi>
    </mrow> </math>"#;
    test("de", "SimpleSpeak", expr, "x")?;
    return Ok(());

}

#[test]
fn function_one_arg_intent() -> Result<()> {
    let expr = r#"<math><mrow intent='testing:function($x)'>
        <mi arg='x'>x</mi>
    </mrow> </math>"#;
    test("de", "SimpleSpeak", expr, "testing von x")?;
    return Ok(());

}

#[test]
fn silent_intent_mi() -> Result<()> {
    let expr = "<math> <mn>2</mn> <mi intent=':silent'>x</mi></math>";
    test("de", "SimpleSpeak", expr, "2")?;
    test("de", "ClearSpeak", expr, "2")?;
    return Ok(());

}

#[test]
fn silent_intent_msup() -> Result<()> {
    let expr = "<math>
        <msup intent='index:silent($H,$n)'>
            <mi arg='H' mathvariant='normal'>H</mi>
            <mn arg='n'>2</mn>
        </msup></math>";
    test("de", "SimpleSpeak", expr, "groß h 2")?;
    test("de", "ClearSpeak", expr, "groß h 2")?;
    return Ok(());

}

#[test]
fn silent_intent_underscore() -> Result<()> {
    let expr = "<math>
        <msup intent='_($H,$n)'>
            <mi arg='H' mathvariant='normal'>H</mi>
            <mn arg='n'>2</mn>
        </msup></math>";
    test("de", "SimpleSpeak", expr, "groß h 2")?;
    test("de", "ClearSpeak", expr, "groß h 2")?;
    return Ok(());

}

#[test]
fn intent_prob_x() -> Result<()> {
    let expr = "<math>
    <msup intent='$op($arg)'>
        <mi arg='arg'>x</mi>
        <mi arg='op' intent='wahrscheinlichtkeit' mathvariant='normal'>P</mi>
    </msup></math>";
    test("de", "ClearSpeak", expr, "wahrscheinlichtkeit von x")?;
    return Ok(());

}
