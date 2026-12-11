use crate::common::*;
use anyhow::Result;

// ClearSpeak uses the classroom fractional form; SimpleSpeak keeps a concise decimal reading.
fn test_repeating_decimal(mathml: &str, clear: &str, simple: &str) -> Result<()> {
    for (style, expected) in [("ClearSpeak", clear), ("SimpleSpeak", simple)] {
        for verbosity in ["Terse", "Medium", "Verbose"] {
            test_prefs("ru", style,
                vec![("Verbosity", verbosity), ("IntentErrorRecovery", "Error"),
                     ("DecimalSeparators", ".,"), ("BlockSeparators", " ")], mathml, expected)?;
        }
    }
    return Ok(());
}

#[test]
fn w3c_repeating_decimal_feminine_prefix() -> Result<()> {
    // Both the whole number and the fractional numerator must agree with their feminine nouns.
    test_repeating_decimal("<math><mrow intent='repeating-decimal($p,45)'><mn arg='p'>21.01</mn></mrow></math>",
        "двадцать одна целая одна сотая и сорок пять в периоде",
        "двадцать один запятая ноль один, сорок пять в периоде")?;
    return test_repeating_decimal("<math><mrow intent='repeating-decimal($p,45)'><mn arg='p'>22.02</mn></mrow></math>",
        "двадцать две целых две сотых и сорок пять в периоде",
        "двадцать два запятая ноль два, сорок пять в периоде");
}

#[test]
fn w3c_repeating_decimal_comma_prefix() -> Result<()> {
    // A decimal comma and a decimal point denote the same prefix; zero thousandths keeps three places.
    return test_repeating_decimal("<math><mn>0,000</mn><mover intent='repeating-decimal($r)'><mn arg='r'>03</mn><mo>¯</mo></mover></math>",
        "ноль целых ноль тысячных и ноль три в периоде",
        "ноль запятая ноль ноль ноль, ноль три в периоде");
}

#[test]
fn w3c_repeating_decimal_negative_prefix() -> Result<()> {
    // The sign belongs to the complete decimal, and a numerator of two takes the feminine form.
    return test_repeating_decimal("<math><mrow intent='repeating-decimal($p,6)'><mn arg='p'>-1.02</mn></mrow></math>",
        "минус одна целая две сотых и шесть в периоде",
        "минус один запятая ноль два, шесть в периоде");
}

#[test]
fn w3c_repeating_decimal_long_period() -> Result<()> {
    // A multi-group period is a cardinal number, with feminine agreement in its thousands group.
    return test_w3c_speech("<math><mrow intent='repeating-decimal(142857)'/></math>",
        "сто сорок две тысячи восемьсот пятьдесят семь в периоде");
}

#[test]
fn w3c_repeating_decimal_zero_period() -> Result<()> {
    // A zero period remains an explicit repeating digit, including the length of an all-zero block.
    test_w3c_speech("<math><mrow intent='repeating-decimal(0)'/></math>", "ноль в периоде")?;
    return test_w3c_speech("<math><mrow intent='repeating-decimal($r)'><mn arg='r'>000</mn></mrow></math>",
        "ноль ноль ноль в периоде");
}

// Check this language's W3C speech in both styles and at every verbosity.
fn test_w3c_speech(mathml: &str, expected: &str) -> Result<()> {
    for style in ["ClearSpeak", "SimpleSpeak"] {
        for verbosity in ["Terse", "Medium", "Verbose"] {
            test_prefs("ru", style, vec![("Verbosity", verbosity), ("IntentErrorRecovery", "Error")], mathml, expected)?;
        }
    }
    return Ok(());
}

#[test]
fn w3c_repeating_decimal_one_argument() -> Result<()> {
    // W3C supplies the period alone; a missing second child must never cause an XPath error.
    test_w3c_speech("<math><mover intent='repeating-decimal($repeat)'><mn arg='repeat'>45</mn><mo>_</mo></mover></math>", "сорок пять в периоде")?;
    return test_w3c_speech("<math><mrow intent='repeating-decimal(45)'/></math>", "сорок пять в периоде");
}

#[test]
fn w3c_repeating_decimal_leading_zeroes() -> Result<()> {
    // A period is a digit sequence: 003 must retain both leading zeroes rather than become 3.
    return test_w3c_speech("<math><mover intent='repeating-decimal:function($repeat)'><mn arg='repeat'>003</mn><mo>¯</mo></mover></math>", "ноль ноль три в периоде");
}

#[test]
fn w3c_repeating_decimal_legacy_arguments() -> Result<()> {
    // Keep the existing prefix/period extension used by automatic inference.
    test_repeating_decimal("<math><mrow intent='repeating-decimal($prefix,$repeat)'><mn arg='prefix'>12</mn><mn arg='repeat'>003</mn></mrow></math>",
        "двенадцать целых и ноль ноль три в периоде", "двенадцать запятая ноль ноль три в периоде")?;
    return test_repeating_decimal("<math><mn>12</mn><mover><mn>45</mn><mo>¯</mo></mover></math>",
        "двенадцать целых и сорок пять в периоде", "двенадцать запятая сорок пять в периоде");
}

#[test]
fn w3c_repeating_decimal_complete_w3c_example() -> Result<()> {
    // The W3C surrounding decimal must retain its prefix as well as both period digits.
    let mathml="<math><mn>0.0</mn><mover intent='repeating-decimal($repeat)'><mn arg='repeat'>45</mn><mo>_</mo></mover></math>";
    return test_repeating_decimal(mathml, "ноль целых ноль десятых и сорок пять в периоде",
        "ноль запятая ноль, сорок пять в периоде");
}

#[test]
fn w3c_repeating_decimal_semantic_navigation() -> Result<()> {
    // Semantic reading must use the same one-argument rule when revisiting the current expression.
    let (language,expected) = ("ru","сорок пять в периоде");
    for style in ["ClearSpeak","SimpleSpeak"] {
        init_nav(language,"<math><mrow intent='repeating-decimal(45)'/></math>")?;
        set_preference("SpeechStyle",style)?;
        let speech=do_navigate_command("ReadCurrent")?;
        assert!(speech.contains(expected),"{language}/{style}: {speech}");
    }
    return Ok(());
}

#[test]
fn w3c_blank_intent_representations() -> Result<()> {
    // The semantic blank is independent of its visible spelling, including a space-only blank.
    test_w3c_speech("<math><mi intent='blank'>__</mi></math>", "пустое место")?;
    test_w3c_speech("<math><mo intent='blank'>?</mo></math>", "пустое место")?;
    return test_w3c_speech("<math><mspace intent='blank' width='3em'/></math>", "пустое место");
}

#[test]
fn w3c_invisible_times_keeps_operands() -> Result<()> {
    // W3C assigns silent fixity: suppress the operator name, never its operands.
    return test_w3c_speech("<math><mrow intent='invisible-times($x,$y)'><mi arg='x'>x</mi><mi arg='y'>y</mi></mrow></math>", "икс игрек");
}

#[test]
fn w3c_invisible_separator_keeps_operands() -> Result<()> {
    // A silent separator must not add the word 'comma' or drop any listed operand.
    return test_w3c_speech("<math><mrow intent='invisible-separator($x,$y,$z)'><mi arg='x'>x</mi><mi arg='y'>y</mi><mi arg='z'>z</mi></mrow></math>", "икс игрек зэт");
}

#[test]
fn w3c_invisible_operator_leaves_are_silent() -> Result<()> {
    // Explicit annotations on the Unicode operator itself have no spoken name or argument.
    test_w3c_speech("<math><mo intent='invisible-times'>&#x2062;</mo></math>", "")?;
    return test_w3c_speech("<math><mo intent='invisible-separator'>&#x2063;</mo></math>", "");
}

#[test]
fn w3c_definite_integral_domain() -> Result<()> {
    // The single W3C argument is an integration domain, not an integrand or integral sign.
    return test_w3c_speech("<math><msub intent='definite-integral($d)'><mo>∫</mo><mi arg='d'>x</mi></msub></math>", "интеграл по икс");
}

#[test]
fn w3c_definite_integral_bounds() -> Result<()> {
    // Two W3C arguments are lower and upper bounds, in that order; neither may disappear.
    return test_w3c_speech("<math><msubsup intent='definite-integral($lo,$hi)'><mo>∫</mo><mn arg='lo'>0</mn><mn arg='hi'>1</mn></msubsup></math>", "интеграл от 0 до 1");
}

#[test]
fn w3c_definite_integral_infinite_bounds() -> Result<()> {
    // Infinite bounds need the Russian genitive after both 'от' and 'до'.
    let mathml="<math><msubsup intent='definite-integral($lo,$hi)'><mo>∫</mo><mrow arg='lo'><mo>−</mo><mi>∞</mi></mrow><mi arg='hi'>∞</mi></msubsup></math>";
    return test_w3c_speech(mathml, "интеграл от минус бесконечности до бесконечности");
}

#[test]
fn w3c_derivative_leibniz_second_order() -> Result<()> {
    // The three arguments denote function, variable, and order, regardless of fraction layout.
    let mathml = "<math><mfrac intent='derivative($f,$x,$n)'><mrow><msup><mi>d</mi><mn arg='n'>2</mn></msup><mi arg='f'>y</mi></mrow><mrow><mi>d</mi><msup><mi arg='x'>x</mi><mn>2</mn></msup></mrow></mfrac></math>";
    return test_w3c_speech(mathml, "производная порядка 2 игрек по икс");
}

#[test]
fn w3c_derivative_prime_first_order() -> Result<()> {
    // Prime notation needs the same semantic meaning, without assuming a spoken Leibniz fraction.
    let mathml = "<math><mrow intent='derivative($f,$x,1)'><msup><mi arg='f'>f</mi><mo>′</mo></msup><mo>(</mo><mi arg='x'>x</mi><mo>)</mo></mrow></math>";
    return test_w3c_speech(mathml, "производная эф по икс");
}

#[test]
fn w3c_derivative_symbolic_order() -> Result<()> {
    // Symbolic orders need an order phrase, not a numeric-ordinal conversion of the letter n.
    let mathml="<math><mrow intent='derivative($f,$x,$n)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='n'>n</mi></mrow></math>";
    return test_w3c_speech(mathml, "производная порядка эн эф по икс");
}

#[test]
fn w3c_calculus_intent_read_current() -> Result<()> {
    // Semantic navigation must use the same integral and derivative readings as full speech.
    let (language, integral, derivative) = ("ru", "интеграл от 0 до 1", "производная эф по икс");
    for style in ["ClearSpeak", "SimpleSpeak"] {
        init_nav(language, "<math><msubsup intent='definite-integral(0,1)'><mo>∫</mo><mn>0</mn><mn>1</mn></msubsup></math>")?;
        set_preference("SpeechStyle", style)?;
        let speech=do_navigate_command("ReadCurrent")?.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(speech.contains(integral), "{language}/{style}: {speech}");
        init_nav(language, "<math><msup intent='derivative($f,x,1)'><mi arg='f'>f</mi><mo>′</mo></msup></math>")?;
        set_preference("SpeechStyle", style)?;
        let speech=do_navigate_command("ReadCurrent")?.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(speech.contains(derivative), "{language}/{style}: {speech}");
    }
    return Ok(());
}

#[test]
fn w3c_binomial_coefficient() -> Result<()> {
    // The W3C alias reuses binomial speech without changing inferred semantics.
    return test_w3c_speech("<math><mrow intent='binomial-coefficient($n,$k)'><mn arg='n'>7</mn><mn arg='k'>3</mn></mrow></math>", "число сочетаний из 7 по 3");
}
