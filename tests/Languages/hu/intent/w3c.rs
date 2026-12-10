use crate::common::*;
use anyhow::Result;

// Az adott nyelv W3C-beszédének ellenőrzése mindkét stílusban és minden bőbeszédűségi szinten.
fn test_w3c_speech(mathml: &str, expected: &str) -> Result<()> {
    for style in ["ClearSpeak", "SimpleSpeak"] {
        for verbosity in ["Terse", "Medium", "Verbose"] {
            test_prefs("hu", style, vec![("Verbosity", verbosity), ("IntentErrorRecovery", "Error")], mathml, expected)?;
        }
    }
    Ok(())
}

// A számjegyes (SPELL) kimenetek elvárt szövege becslés: ellenőrizni kell.
#[test]
fn w3c_repeating_decimal_one_argument() -> Result<()> {
    // A W3C csak a periódust adja meg; a hiányzó második gyerek soha nem okozhat XPath-hibát.
    test_w3c_speech("<math><mover intent='repeating-decimal($repeat)'><mn arg='repeat'>45</mn><mo>_</mo></mover></math>", "szakaszos tizedes tört: 4 5")?;
    test_w3c_speech("<math><mrow intent='repeating-decimal(45)'/></math>", "szakaszos tizedes tört: 4 5")
}

#[test]
fn w3c_repeating_decimal_leading_zeroes() -> Result<()> {
    // A periódus számjegysorozat: a 003 mindkét vezető nullát megtartja.
    test_w3c_speech("<math><mover intent='repeating-decimal:function($repeat)'><mn arg='repeat'>003</mn><mo>¯</mo></mover></math>", "szakaszos tizedes tört: 0 0 3")
}

#[test]
fn w3c_repeating_decimal_legacy_arguments() -> Result<()> {
    // A meglévő prefixum/periódus bővítés megmarad az automatikus következtetéshez.
    test_w3c_speech("<math><mrow intent='repeating-decimal($prefix,$repeat)'><mn arg='prefix'>12</mn><mn arg='repeat'>003</mn></mrow></math>", "12 ismétlődő szakasszal: 0 0 3")?;
    test_w3c_speech("<math><mn>12</mn><mover><mn>45</mn><mo>¯</mo></mover></math>", "12 ismétlődő szakasszal: 4 5")
}

#[test]
fn w3c_repeating_decimal_complete_w3c_example() -> Result<()> {
    // A W3C környező tizedes törtje a prefixumot és a periódus mindkét számjegyét megtartja.
    let mathml="<math><mn>0.0</mn><mover intent='repeating-decimal($repeat)'><mn arg='repeat'>45</mn><mo>_</mo></mover></math>";
    let (language,expected) = ("hu","0.0 ismétlődő szakasszal: 4 5");
    for style in ["ClearSpeak","SimpleSpeak"] {
        for verbosity in ["Terse","Medium","Verbose"] {
            test_prefs(language,style,vec![("Verbosity",verbosity),("IntentErrorRecovery","Error"),("DecimalSeparators","."),("BlockSeparators",", ")],mathml,expected)?;
        }
    }
    Ok(())
}

#[test]
fn w3c_repeating_decimal_semantic_navigation() -> Result<()> {
    // A szemantikus olvasás ugyanazt az egyargumentumú szabályt használja az aktuális kifejezés újraolvasásakor.
    let (language,expected) = ("hu","szakaszos tizedes tört: 4 5");
    for style in ["ClearSpeak","SimpleSpeak"] {
        init_nav(language,"<math><mrow intent='repeating-decimal(45)'/></math>")?;
        set_preference("SpeechStyle",style)?;
        let speech=do_navigate_command("ReadCurrent")?;
        assert!(speech.contains(expected),"{language}/{style}: {speech}");
    }
    Ok(())
}

#[test]
fn w3c_blank_intent_representations() -> Result<()> {
    // A szemantikus üres elem független a látható alakjától, a csak szóközből állóét is beleértve.
    test_w3c_speech("<math><mi intent='blank'>__</mi></math>", "üres")?;
    test_w3c_speech("<math><mo intent='blank'>?</mo></math>", "üres")?;
    test_w3c_speech("<math><mspace intent='blank' width='3em'/></math>", "üres")
}

#[test]
fn w3c_invisible_times_keeps_operands() -> Result<()> {
    // A W3C néma fixitást ad: az operátor nevét elnyomjuk, az operandusokat soha.
    test_w3c_speech("<math><mrow intent='invisible-times($x,$y)'><mi arg='x'>x</mi><mi arg='y'>y</mi></mrow></math>", "x y")
}

#[test]
fn w3c_invisible_separator_keeps_operands() -> Result<()> {
    // A néma elválasztó nem tehet hozzá "vessző" szót, és egyik operandust sem hagyhatja el.
    test_w3c_speech("<math><mrow intent='invisible-separator($x,$y,$z)'><mi arg='x'>x</mi><mi arg='y'>y</mi><mi arg='z'>z</mi></mrow></math>", "x y z")
}

#[test]
fn w3c_invisible_operator_leaves_are_silent() -> Result<()> {
    // A Unicode-operátoron lévő explicit annotációnak nincs kimondott neve vagy argumentuma.
    test_w3c_speech("<math><mo intent='invisible-times'>&#x2062;</mo></math>", "")?;
    test_w3c_speech("<math><mo intent='invisible-separator'>&#x2063;</mo></math>", "")
}

#[test]
fn w3c_definite_integral_domain() -> Result<()> {
    // Az egyetlen W3C-argumentum az integrálási tartomány, nem az integrandus vagy az integráljel.
    test_w3c_speech("<math><msub intent='definite-integral($d)'><mo>∫</mo><mi arg='d'>x</mi></msub></math>", "integrál x felett")
}

#[test]
fn w3c_definite_integral_bounds() -> Result<()> {
    // Két W3C-argumentum az alsó és a felső határ ebben a sorrendben; egyik sem tűnhet el.
    test_w3c_speech("<math><msubsup intent='definite-integral($lo,$hi)'><mo>∫</mo><mn arg='lo'>0</mn><mn arg='hi'>1</mn></msubsup></math>", "integrál ettől: 0 eddig: 1")
}

#[test]
fn w3c_definite_integral_infinite_bounds() -> Result<()> {
    // A végtelen határok megtartják az előjelet és a végpontok értékét is.
    let mathml="<math><msubsup intent='definite-integral($lo,$hi)'><mo>∫</mo><mrow arg='lo'><mo>−</mo><mi>∞</mi></mrow><mi arg='hi'>∞</mi></msubsup></math>";
    test_w3c_speech(mathml, "integrál ettől: negatív végtelen eddig: végtelen")
}

#[test]
fn w3c_derivative_leibniz_second_order() -> Result<()> {
    // A három argumentum a függvény, a változó és a rend, a tört elrendezésétől függetlenül.
    let mathml = "<math><mfrac intent='derivative($f,$x,$n)'><mrow><msup><mi>d</mi><mn arg='n'>2</mn></msup><mi arg='f'>y</mi></mrow><mrow><mi>d</mi><msup><mi arg='x'>x</mi><mn>2</mn></msup></mrow></mfrac></math>";
    test_w3c_speech(mathml, "y x szerinti második deriváltja")
}

#[test]
fn w3c_derivative_prime_first_order() -> Result<()> {
    // A vesszős jelölésnek ugyanaz a szemantikus jelentése, Leibniz-tört kimondása nélkül.
    let mathml = "<math><mrow intent='derivative($f,$x,1)'><msup><mi arg='f'>f</mi><mo>′</mo></msup><mo>(</mo><mi arg='x'>x</mi><mo>)</mo></mrow></math>";
    test_w3c_speech(mathml, "f x szerinti deriváltja")
}

#[test]
fn w3c_derivative_symbolic_order() -> Result<()> {
    // A szimbolikus rendhez rendkifejezés kell, nem az n betű számnévi sorszámmá alakítása.
    let mathml="<math><mrow intent='derivative($f,$x,$n)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='n'>n</mi></mrow></math>";
    test_w3c_speech(mathml, "f x szerinti n-edik deriváltja")
}

#[test]
fn w3c_calculus_intent_read_current() -> Result<()> {
    // A szemantikus navigáció ugyanazt az integrál- és deriváltolvasatot használja, mint a teljes beszéd.
    let (language, integral, derivative) = ("hu", "integrál ettől: 0 eddig: 1", "f x szerinti deriváltja");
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
    Ok(())
}

#[test]
fn w3c_binomial_coefficient() -> Result<()> {
    // A W3C-alias a binomiális beszédet használja újra, a következtetett szemantika módosítása nélkül.
    test_w3c_speech("<math><mrow intent='binomial-coefficient($n,$k)'><mn arg='n'>7</mn><mn arg='k'>3</mn></mrow></math>", "7 alatt a 3")
}
