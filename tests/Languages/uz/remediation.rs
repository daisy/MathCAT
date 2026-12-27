use crate::common::{get_overview_text, init_nav, test, test_prefs};
use anyhow::Result;

#[test]
fn explicit_dot_decimal_retains_its_value() -> Result<()> {
    for style in ["SimpleSpeak", "ClearSpeak"] {
        test_prefs("uz", style, vec![("DecimalSeparator", ".")], "<math><mn>3.14</mn></math>", "uch butun yuzdan oʻn toʻrt")?;
    }
    return Ok(());
}

#[test]
fn grouping_uses_the_resolved_separator() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mn>1.234</mn></math>", "bir ming ikki yuz oʻttiz toʻrt")?;
    test("uz", "SimpleSpeak", "<math><mn>1 234,05</mn></math>",
        "bir ming ikki yuz oʻttiz toʻrt butun yuzdan besh")?;
    test_prefs("uz", "SimpleSpeak", vec![("DecimalSeparator", ".")],
        "<math><mn>1,234</mn></math>", "bir ming ikki yuz oʻttiz toʻrt")?;
    return Ok(());
}

#[test]
fn the_differential_closes_the_additive_integrand() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mo>∫</mo><mi>x</mi><mo>+</mo><mn>1</mn><mi>d</mi><mi>x</mi></math>",
        "integral integral ostida iks plus bir differensial iks integral oxiri")?;
    return test("uz", "SimpleSpeak", "<math><mo>∫</mo><mi>d</mi><mi>x</mi></math>",
        "integral integral ostida differensial iks integral oxiri");
}

#[test]
fn authored_invisible_times_in_a_derivative() -> Result<()> {
    // An author can write the invisible times in dy/dx, so this is still a derivative and not a fraction with products.
    // NEEDS VERIFICATION by an Uzbek speaker: this was read as a fraction, now it is read as a derivative
    return test("uz", "SimpleSpeak", "<math><mfrac><mrow><mi>d</mi><mo>⁢</mo><mi>y</mi></mrow><mrow><mi>d</mi><mo>⁢</mo><mi>x</mi></mrow></mfrac></math>",
        "hosila, funksiya igrek oʻzgaruvchi iks hosila oxiri");
}

#[test]
fn overview_describes_structure_without_rereading_the_operands() -> Result<()> {
    init_nav("uz", "<math><mfrac><mi>x</mi><mi>y</mi></mfrac></math>")?;
    assert_eq!(get_overview_text()?, "kasr");
    init_nav("uz", "<math><msqrt><mi>x</mi></msqrt></math>")?;
    assert_eq!(get_overview_text()?, "kvadrat ildiz");
    init_nav("uz", "<math><msup><mi>x</mi><mn>3</mn></msup></math>")?;
    assert_eq!(get_overview_text()?, "darajali ifoda");
    init_nav("uz", "<math><mo>(</mo><mtable><mtr><mtd><mn>1</mn></mtd></mtr></mtable><mo>)</mo></math>")?;
    assert_eq!(get_overview_text()?, "matritsa bir satr bir ustun");
    return Ok(());
}

#[test]
fn units_and_signed_scripts_keep_their_semantics() -> Result<()> {
    test("uz", "ClearSpeak", r#"<math><mn>5</mn><mi intent=":unit">kg</mi></math>"#, "besh kilogramm")?;
    return test("uz", "ClearSpeak", "<math><msup><mi>x</mi><mo>+</mo></msup></math>", "iks yuqori indeks plus");
}

#[test]
fn a_set_separator_does_not_become_divisibility() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mo>{</mo><mi>x</mi><mo>∣</mo><mi>x</mi><mo>&gt;</mo><mn>1</mn><mo>}</mo></math>",
        "toʻplam iks shart iks birdan katta toʻplam oxiri");
}

#[test]
fn a_barless_binomial_retains_both_roles() -> Result<()> {
    return test("uz", "SimpleSpeak", r#"<math><mo>(</mo><mfrac linethickness="0"><mn>2</mn><mn>1</mn></mfrac><mo>)</mo></math>"#,
        "tanlashlar soni, jami ikki tanlanadiganlar soni bir");
}

#[test]
fn elementary_roles_are_audible() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mstack><mn>12</mn><msrow><mo>+</mo><mn>34</mn></msrow><msline/><mn>46</mn></mstack></math>",
        "ustun shaklida qoʻshish; 12, plus, 34, teng; 46; hisob oxiri")?;
    return test("uz", "ClearSpeak", "<math><mmultiscripts><mi>a</mi><mi>i</mi><mi>j</mi><mprescripts/><mi>k</mi><mi>l</mi></mmultiscripts></math>",
        "asos a chap quyi indeks ka chap yuqori indeks el oʻng quyi indeks i oʻng yuqori indeks je indekslar oxiri");
}

#[test]
fn double_accent_and_one_sided_limit_are_directional() -> Result<()> {
    test("uz", "SimpleSpeak", r#"<math><munderover accent="true" accentunder="true"><mi>x</mi><mo>_</mo><mo>^</mo></munderover></math>"#,
        "iks ostida chiziq ustida qalpoqcha belgisi")?;
    return test("uz", "SimpleSpeak", r#"<math><munder><mi>lim</mi><mrow><mi>x</mi><mo>→</mo><msup><mn>0</mn><mo>+</mo></msup></mrow></munder><mi>x</mi></math>"#,
        "limit, sharti iks quyidagi qiymatga nol oʻng tomondan intiladi shart oxiri ifoda iks limit oxiri");
}

#[test]
fn terms_after_the_differential_stay_outside_the_integral() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mo>∫</mo><mi>x</mi><mo>+</mo><mn>1</mn><mi>d</mi><mi>x</mi><mo>+</mo><mn>2</mn></math>",
        "integral integral ostida iks plus bir differensial iks integral oxiri plus ikki");
}

#[test]
fn explicit_dot_decimal_with_a_leading_zero() -> Result<()> {
    return test_prefs("uz", "ClearSpeak", vec![("DecimalSeparator", ".")], "<math><mn>0.125</mn></math>", "nol butun mingdan yuz yigirma besh");
}

#[test]
fn currency_symbols_modify_their_own_amounts() -> Result<()> {
    return test("uz", "ClearSpeak", "<math><mo>$</mo><mn>15</mn><mo>+</mo><mo>€</mo><mn>5</mn></math>",
        "oʻn besh dollar plus besh yevro");
}

/// A dot is audible in character mode and the complete token retains its fractional value.
#[test]
fn decimal_speech_agrees_with_navigation_about_the_separator() -> Result<()> {
    use crate::common::{do_navigate_command, get_spoken_text, set_navigation_node, set_preference};
    init_nav("uz", r#"<math><mn id="decimal">3.14</mn></math>"#)?;
    set_preference("DecimalSeparator", ".")?;
    set_preference("NavMode", "Character")?;
    set_preference("Verbosity", "Medium")?;
    assert_eq!(get_spoken_text()?, "uch butun yuzdan oʻn toʻrt");
    set_navigation_node("decimal", 2)?;
    assert!(do_navigate_command("ReadCurrent")?.contains("nuqta"));
    return Ok(());
}

/// Assert mathematical roles in sequence while allowing independently chosen TTS pauses.
fn assert_roles(mathml: &str, roles: &[&str]) -> Result<()> {
    use crate::common::{get_spoken_text, set_preference};
    init_nav("uz", mathml)?;
    set_preference("Verbosity", "Medium")?;
    let speech = get_spoken_text()?;
    let mut remaining = speech.as_str();
    for role in roles {
        let Some((_, rest)) = remaining.split_once(role) else {
            panic!("role {role:?} is missing or out of order in {speech:?}");
        };
        remaining = rest;
    }
    return Ok(());
}

/// A long division is said as "dividend divided by divisor equals result", then its steps (the shared elementary math rules).
#[test]
fn long_division_preserves_roles() -> Result<()> {
    return test("uz", "SimpleSpeak",
        "<math><mlongdiv><mn>4</mn><mn>3</mn><mn>12</mn><msrow><mn>12</mn></msrow><msline/><mn>0</mn></mlongdiv></math>",
        "ustun shaklida boʻlish, 12, boʻlish 4, teng, 3; hisoblash qadamlari; 4 karra, birliklar ustunida 3 teng 12; birliklar ustunida 12, minus, birliklar ustunida 12 teng birliklar ustunida 0, boʻlish oxiri");
}

/// Endpoint inclusion and set membership separators carry different meaning.
#[test]
fn interval_and_divisibility_mark_the_asymmetric_roles() -> Result<()> {
    assert_roles("<math><mo>[</mo><mn>0</mn><mo>,</mo><mn>1</mn><mo>)</mo></math>",
        &["chap chegarasi nol kiradi", "oʻng chegarasi bir kirmaydi"])?;
    return assert_roles("<math><mn>2</mn><mo>∣</mo><mn>6</mn></math>",
        &["ikki", "olti boʻluvchisi"]);
}

/// A compound unit and an ionic charge keep the operator's original scope.
#[test]
fn compound_units_and_ion_signs_remain_attached() -> Result<()> {
    assert_roles(r#"<math><mn>9</mn><mfrac><mi intent=":unit">m</mi><msup><mi intent=":unit">s</mi><mn>2</mn></msup></mfrac></math>"#,
        &["toʻqqiz metr", "taqsim", "kvadrat sekund"])?;
    return assert_roles("<math><msup><mi>Na</mi><mo>+</mo></msup><mo>+</mo><msup><mi>Cl</mi><mo>−</mo></msup></math>",
        &["natriy zaryad musbat", "plus", "xlor zaryad manfiy"]);
}

/// The label belongs to the row, and each case keeps its own condition.
#[test]
fn labeled_rows_and_piecewise_conditions_stay_separate() -> Result<()> {
    assert_roles("<math><mtable><mlabeledtr><mtd><mtext>A</mtext></mtd><mtd><mn>7</mn></mtd><mtd><mn>8</mn></mtd></mlabeledtr></mtable></math>",
        &["ikki ustun", "satr yorligʻi", "satr qiymatlari", "yetti", "sakkiz"])?;
    return assert_roles("<math><mo>{</mo><mtable><mtr><mtd><mi>x</mi></mtd><mtd><mi>x</mi><mo>&gt;</mo><mn>0</mn></mtd></mtr><mtr><mtd><mo>−</mo><mi>x</mi></mtd><mtd><mi>x</mi><mo>≤</mo><mn>0</mn></mtd></mtr></mtable></math>",
        &["qiymati iks", "sharti", "katta", "qiymati minus iks", "sharti", "kichik yoki unga teng"]);
}

/// Annotated and inferred calculus terms retain the variable or written mixed-order sequence.
#[test]
fn mixed_partial_and_literal_operator_are_distinct() -> Result<()> {
    assert_roles("<math><mfrac><mrow><msup><mo>∂</mo><mn>2</mn></msup><mi>f</mi></mrow><mrow><mo>∂</mo><mi>x</mi><mo>∂</mo><mi>y</mi></mrow></mfrac></math>",
        &["ikkinchi tartibli", "xususiy hosila", "funksiya ef", "maxrajda avval iks", "keyin igrek"])?;
    return assert_roles(r#"<math><mrow intent=":literal"><msup><mi>x</mi><mn>2</mn></msup></mrow></math>"#,
        &["iks yuqori indeks ikki"]);
}

/// Font descriptions distinguish mathematical glyph families in Verbose.
#[test]
fn styled_letters_keep_a_distinguishing_description() -> Result<()> {
    return test_prefs("uz", "ClearSpeak", vec![("Verbosity", "Verbose")],
        "<math><mi>𝔤</mi></math>", "gotik yozuvda ge");
}

/// A recurring block must remain identifiable, with its leading zeros and digit order.
#[test]
fn repeating_decimal_keeps_its_period() -> Result<()> {
    use libmathcat::interface::{get_spoken_text, set_preference};

    let inputs = [
        "<math><mn>0,1</mn><mover><mn>003</mn><mo>¯</mo></mover></math>",
        "<math><mrow intent='repeating-decimal(0.1,003)'/></math>",
        "<math><mstack stackalign='right'><msline length='3'/><mn>0,1003</mn></mstack></math>",
        "<math><mstack stackalign='right'><mn>0,1003</mn><msline length='3'/></mstack></math>",
        "<math><mstack stackalign='right'><msrow><mo>.</mo><none/><mo>.</mo></msrow><mn>0,1003</mn></mstack></math>",
    ];
    for input in inputs {
        init_nav("uz", input)?;
        set_preference("SpeechStyle", "SimpleSpeak")?;
        for verbosity in ["Terse", "Medium", "Verbose"] {
            set_preference("Verbosity", verbosity)?;
            let speech = get_spoken_text()?;
            let (prefix, period) = speech.rsplit_once("davri")   // the last one: "davriy oʻnli kasr" (repeating decimal) can come first
                .ok_or_else(|| anyhow::anyhow!("Missing period label for {input}: {speech}"))?;
            assert!(prefix.contains("bir") || prefix.contains("1"), "{input}: {speech}");
            let period: Vec<_> = period.trim_start_matches([',', ' ']).split_whitespace().collect();
            assert!(period.starts_with(&["0", "0", "3"]) || period.starts_with(&["nol", "nol", "uch"]),
                "{input}: {speech}");
        }
    }
    return Ok(());
}


/// Saved ClearSpeak settings use the sole Uzbek style without leaking deferred preferences.
#[test]
fn deferred_clearspeak_uses_simplespeak() -> Result<()> {
    use libmathcat::interface::{get_spoken_text, get_supported_speech_styles, set_preference};
    init_nav("uz", "<math><mn>3</mn><mi>x</mi><mo>+</mo><mfrac><mn>1</mn><mn>2</mn></mfrac></math>")?;
    assert_eq!(get_supported_speech_styles("uz")?, ["SimpleSpeak"]);
    let expected = get_spoken_text()?;
    set_preference("SpeechStyle", "ClearSpeak")?;
    set_preference("ClearSpeak_ImpliedTimes", "MoreImpliedTimes")?;
    set_preference("ClearSpeak_Fractions", "EndFrac")?;
    assert_eq!(get_spoken_text()?, expected);
    return Ok(());
}

/// Explicit geometry preserves ordered point labels and the type of object.
#[test]
fn geometry_point_order() -> Result<()> {
    use libmathcat::interface::{get_spoken_text, set_preference};
    for (intent, name) in [("line-segment", "kesma"), ("ray", "nur"), ("arc", "yoy")] {
        let mathml = format!("<math><mrow intent='{intent}($start,$end)'><mi arg='start'>x</mi><mi arg='end'>y</mi></mrow></math>");
        init_nav("uz", &mathml)?;
        for verbosity in ["Terse", "Medium", "Verbose"] {
            set_preference("Verbosity", verbosity)?;
            let speech = get_spoken_text()?;
            anyhow::ensure!(speech.contains(name) && speech.find("iks") < speech.find("igrek"), "{mathml}: {speech}");
            anyhow::ensure!(!speech.contains("vergul"), "Unexpected coordinate separator in {speech}");
        }
    }
    return Ok(());
}

/// An explicitly silent operator cannot discard its arguments or announce an internal name.
#[test]
fn invisible_intents_preserve_arguments() -> Result<()> {
    for intent in ["invisible-times", "invisible-separator"] {
        let mathml = format!("<math><mrow intent='{intent}($first,$second)'><mn arg='first'>2</mn><mn arg='second'>3</mn></mrow></math>");
        test("uz", "SimpleSpeak", &mathml, "ikki uch")?;
    }
    return Ok(());
}

/// The small membership glyph has the same mathematical relation as its full-size form.
#[test]
fn membership_glyphs_are_equivalent() -> Result<()> {
    use libmathcat::interface::{get_spoken_text, set_mathml};
    init_nav("uz", "<math><mi>x</mi><mo>∈</mo><mi>A</mi></math>")?;
    let expected = get_spoken_text()?;
    set_mathml("<math><mi>x</mi><mo>∊</mo><mi>A</mi></math>")?;
    assert_eq!(get_spoken_text()?, expected);
    set_mathml("<math><mo>∀</mo><mi>x</mi><mo>∈</mo><mi>ℝ</mi></math>")?;
    let quantified = get_spoken_text()?;
    set_mathml("<math><mo>∀</mo><mi>x</mi><mo>∊</mo><mi>ℝ</mi></math>")?;
    assert_eq!(get_spoken_text()?, quantified);
    return Ok(());
}

/// A semantic blank is audible independently of its authored visual placeholder.
#[test]
fn semantic_blank_is_not_an_internal_name() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mi intent='blank'>__</mi></math>", "boʻsh");
}

/// The compatibility symbol denotes a Celsius unit even outside annotated unit markup.
#[test]
fn celsius_symbol_has_a_unit_name() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><mo>℃</mo></math>", "Selsiy gradusi");
}

/// A compound function and variable keep explicit derivative roles and a closing boundary.
#[test]
fn compound_derivative_keeps_roles() -> Result<()> {
    use libmathcat::interface::{get_spoken_text, set_preference};
    init_nav("uz", "<math><mrow intent='derivative($function,$variable,2)'><mrow arg='function'><mi>x</mi><mo>+</mo><mn>1</mn></mrow><mrow arg='variable'><mi>y</mi><mo>+</mo><mn>2</mn></mrow></mrow></math>")?;
    for verbosity in ["Terse", "Medium", "Verbose"] {
        set_preference("Verbosity", verbosity)?;
        let speech = get_spoken_text()?;
        for cue in ["hosila", "funksiya", "oʻzgaruvchi", "tartibi", "hosila oxiri"] {
            anyhow::ensure!(speech.contains(cue), "Missing {cue} in {speech}");
        }
        anyhow::ensure!(speech.find("iks") < speech.find("igrek"), "Function and variable order lost in {speech}");
    }
    return Ok(());
}

/// Left and right script pairs remain separate when multiple pairs are authored.
#[test]
fn multiple_script_pairs_preserve_positions() -> Result<()> {
    use libmathcat::interface::get_spoken_text;
    init_nav("uz", "<math><mmultiscripts><mi>x</mi><mn>1</mn><mn>2</mn><mn>3</mn><none/><mprescripts/><mn>4</mn><mn>5</mn></mmultiscripts></math>")?;
    let speech = get_spoken_text()?;
    for cue in ["asos", "chap quyi indeks", "chap yuqori indeks", "oʻng quyi indeks", "oʻng yuqori indeks", "indekslar oxiri"] {
        anyhow::ensure!(speech.contains(cue), "Missing {cue} in {speech}");
    }
    anyhow::ensure!(speech.matches("oʻng quyi indeks").count()==2 && speech.matches("oʻng yuqori indeks").count()==1,
        "Missing script or phantom superscript in {speech}");
    return Ok(());
}

/// Authored prosody changes the pause while leaving the operands and order intact.
#[test]
fn authored_pause_keeps_math_and_emits_ssml_break() -> Result<()> {
    use libmathcat::interface::{get_spoken_text, set_mathml, set_preference};
    init_nav("uz", "<math><mi>x</mi><mo>+</mo><mi>y</mi></math>")?;
    set_preference("TTS", "SSML")?;
    let ordinary = get_spoken_text()?;
    set_mathml("<math><mi intent='x:pause-long'>x</mi><mo>+</mo><mi>y</mi></math>")?;
    let paused = get_spoken_text()?;
    anyhow::ensure!(paused.matches("<break").count() > ordinary.matches("<break").count(),
        "Expected a break. Ordinary {ordinary:?}, authored {paused:?}");
    anyhow::ensure!(paused.contains("iks") && paused.contains("igrek"), "{paused}");
    return Ok(());
}

/// Evaluation subtracts the lower value from the upper value and closes each compound endpoint.
#[test]
fn evaluate_compound_bounds_preserves_scope() -> Result<()> {
    return test("uz", "SimpleSpeak",
        r#"<math><mrow intent="evaluate($f,$a,$b)"><mi arg="f">f</mi><mrow arg="a"><mi>x</mi><mo>-</mo><mn>1</mn></mrow><mrow arg="b"><mi>x</mi><mo>+</mo><mn>1</mn></mrow></mrow><mo>+</mo><mn>2</mn></math>"#,
        "ef ifodaning quyidagi nuqtadagi qiymati iks plus bir nuqta oxiri minus shu ifodaning quyidagi nuqtadagi qiymati iks minus bir nuqta oxiri plus ikki");
}

/// An indexed norm retains both the index and the full norm operand.
#[test]
fn indexed_norm_preserves_its_grouped_operand() -> Result<()> {
    return test("uz", "SimpleSpeak",
        "<math><msub><mrow><mo>∥</mo><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>∥</mo></mrow><mi>p</mi></msub><mo>+</mo><mi>z</mi></math>",
        "norma indeksi pe ifoda iks plus igrek norma oxiri plus zet");
}

/// Matching Leibniz orders imply a derivative. Mismatched orders retain the original fraction.
#[test]
fn leibniz_order_must_match_both_scripts() -> Result<()> {
    test("uz", "SimpleSpeak",
        "<math><mfrac><mrow><msup><mi>d</mi><mn>2</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>2</mn></msup></mrow></mfrac></math>",
        "hosila, funksiya igrek oʻzgaruvchi iks tartibi ikki hosila oxiri")?;
    test("uz", "SimpleSpeak",
        "<math><mfrac><mrow><msup><mi>∂</mi><mn>3</mn></msup><mi>f</mi></mrow><mrow><mi>∂</mi><msup><mi>x</mi><mn>3</mn></msup></mrow></mfrac></math>",
        "xususiy hosila, funksiya ef oʻzgaruvchi iks tartibi uch xususiy hosila oxiri")?;
    return test("uz", "SimpleSpeak",
        "<math><mfrac><mrow><msup><mi>d</mi><mn>2</mn></msup><mi>y</mi></mrow><mrow><mi>d</mi><msup><mi>x</mi><mn>3</mn></msup></mrow></mfrac></math>",
        "kasr, surati de kvadrati koʻpaytirish igrek maxraji de koʻpaytirish iks kubi kasr oxiri");
}

/// The selected sample size is distinct from the population in a k-permutation.
#[test]
fn permutation_says_population_and_sample_size() -> Result<()> {
    return test("uz", "SimpleSpeak", "<math><msubsup><mi>P</mi><mn>2</mn><mn>5</mn></msubsup></math>",
        "oʻrinlashtirishlar soni, jami besh tanlanadiganlar soni ikki");
}

/// Standard glyphs use Uzbek speech and retain distinctions in context.
#[test]
fn unicode_fraction_arrow_and_inequality_in_context() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mn>⅝</mn></math>", "sakkizdan besh")?;
    test("uz", "SimpleSpeak", "<math><mi>a</mi><mo>↩</mo><mi>b</mi></math>", "a chapga ilgakli strelka be")?;
    test("uz", "SimpleSpeak", "<math><mi>x</mi><mo>≨</mo><mn>2</mn></math>", "iks kichik, ammo teng emas ikki")?;
    return test("uz", "SimpleSpeak", "<math><mo>∯</mo><mi>x</mi></math>", "yopiq sirt integrali iks");
}

/// Explicit and inferred complex component names reach Uzbek, including when the intent has no child.
#[test]
fn complex_components_keep_their_mathematical_roles() -> Result<()> {
    test("uz", "SimpleSpeak", r#"<math><mi intent="real-part">ℜ</mi></math>"#, "haqiqiy qism")?;
    test("uz", "SimpleSpeak", "<math><mi>ℑ</mi><mo>⁡</mo><mi>z</mi></math>", "mavhum qism argumenti zet")?;
    return test("uz", "SimpleSpeak", r#"<math><mi intent="complex-numbers">C</mi></math>"#,
        "kompleks sonlar toʻplami");
}

/// Explicit covariance and the Cov function name share the same Uzbek statistics term.
#[test]
fn covariance_uses_uzbek_statistics_terminology() -> Result<()> {
    test("uz", "SimpleSpeak",
        r#"<math><mrow intent="covariance($x,$y)"><mi arg="x">x</mi><mi arg="y">y</mi></mrow></math>"#,
        "kovariatsiya iks vergul igrek")?;
    return test("uz", "SimpleSpeak", "<math><mi>Cov</mi><mo>⁡</mo><mi>x</mi></math>",
        "kovariatsiya argumenti iks");
}

/// Authored literal intent reads the written exclamation mark as punctuation.
#[test]
fn literal_exclamation_is_distinct_from_factorial() -> Result<()> {
    test("uz", "SimpleSpeak", r#"<math><mrow intent=":literal"><mi>a</mi><mo>!</mo></mrow></math>"#,
        "a undov belgisi")?;
    return test("uz", "SimpleSpeak", "<math><mi>a</mi><mo>!</mo></math>", "a faktorial");
}

/// The decimal comma keeps all three digits, and a point that can't be separating groups of digits is a decimal mark.
#[test]
fn decimal_precision_and_invalid_grouping() -> Result<()> {
    test("uz", "SimpleSpeak", "<math><mn>7,050</mn></math>", "yetti vergul 0 5 0")?;
    // Changed: NEEDS Verification
    // Reason: "," is the decimal mark in Uzbek and "." can't be separating groups of digits in "3.14", so it is a decimal point
    //   from another locale. It is now spoken the same as "3,14". Before, it was treated as an invalid number and spelled out.
    return test("uz", "SimpleSpeak", "<math><mn>3.14</mn></math>", "uch butun yuzdan oʻn toʻrt");
}
