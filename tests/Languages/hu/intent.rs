/// Tests for rules shared between various speech styles:
/// *  this has tests focused on the various alphabets
use crate::common::*;
use anyhow::Result;


// AI generated
#[test]
fn silent_intent() -> Result<()> {
    let expr = "<math> <mrow intent='teszteljük:silent($arg1, $arg2)'><mn arg='arg1'>2</mn> <mi arg='arg2'>x</mi></mrow> </math>";
    test("hu", "SimpleSpeak", expr, "2 x")?;
    test("hu", "LiteralSpeak", expr, "2 x")?;
    return Ok(());

}

#[test]
fn silent_intent_underscore() -> Result<()> {
    let expr = "<math>
        <msup intent='_($H,$n)'>
            <mi arg='H' mathvariant='normal'>H</mi>
            <mn arg='n'>2</mn>
        </msup></math>";
    test("hu", "SimpleSpeak", expr, "nagy h 2")?;
    test("hu", "ClearSpeak", expr, "nagy h 2")?;
    return Ok(());

}

#[test]
fn intent_prob_x() -> Result<()> {
    //init_logger();
    let expr = "<math>
    <msup intent='$op($arg)'>
        <mi arg='arg'>x</mi>
        <mi arg='op' intent='valószínűség' mathvariant='normal'>P</mi>
    </msup></math>";
    test("hu", "ClearSpeak", expr, "valószínűség x")?;
    return Ok(());

}

// AI generated
#[test]
fn prefix_intent() -> Result<()> {
    let expr = r#"<math><msup intent='tesztelés:prefix($x)'> <mi arg='x'>x</mi> <mi>T</mi> </msup> </math>"#;
    test("hu", "SimpleSpeak", expr, "tesztelés x")?;
    return Ok(());

}

// AI generated
#[test]
fn postfix_intent() -> Result<()> {
    let expr = r#"<math><msup intent='tesztelése:postfix($x)'> <mi arg='x'>x</mi> <mi>T</mi> </msup> </math>"#;
    test("hu", "SimpleSpeak", expr, "x tesztelése")?;
    return Ok(());

}

// AI generated
#[test]
fn infix_intent() -> Result<()> {
    let expr = r#"<math><mrow intent='tesztelés:infix($x, $y, $z, 2)'>
        <mi arg='x'>x</mi>
        <mi arg='y'>y</mi>
        <mi arg='z'>z</mi>
    </mrow> </math>"#;
    test("hu", "SimpleSpeak", expr, "x tesztelés y tesztelés z tesztelés 2")?;
    return Ok(());

}

// AI generated
#[test]
fn infix_intent_no_args() -> Result<()> {
    // this is illegal intent, so it is just an mrow with one child
    let expr = r#"<math><mrow intent='teszteljük:infix()'>
        <mi arg='x'>x</mi>
    </mrow> </math>"#;
    test("hu", "SimpleSpeak", expr, "x")?;
    return Ok(());

}

// AI generated
#[test]
fn infix_intent_one_arg() -> Result<()> {
    let expr = r#"<math><mrow intent='teszteljük:infix($x)'>
        <mi arg='x'>x</mi>
    </mrow> </math>"#;
    // Note: we say the intent name because there are infix plus/minus with a single arg due to continued rows or combined columns
    test("hu", "SimpleSpeak", expr, "teszteljük x")?;
    return Ok(());

}

// AI generated
#[test]
fn function_intent() -> Result<()> {
    let expr = r#"<math><mrow intent='teszteljük:function($x, $y, $z, 2)'>
        <mi arg='x'>x</mi>
        <mi arg='y'>y</mi>
        <mi arg='z'>z</mi>
    </mrow> </math>"#;
    test("hu", "SimpleSpeak", expr, "teszteljük x vessző, y vessző, z vessző, 2")?;
    return Ok(());

}

// AI generated
#[test]
fn function_no_args_intent() -> Result<()> {
    // this is illegal intent, so it is just an mrow with one child
    let expr = r#"<math><mrow intent='teszteljük:function()'>
        <mi arg='x'>x</mi>
    </mrow> </math>"#;
    test("hu", "SimpleSpeak", expr, "x")?;
    return Ok(());

}

// AI generated
#[test]
fn function_one_arg_intent() -> Result<()> {
    let expr = r#"<math><mrow intent='teszteljük:function($x)'>
        <mi arg='x'>x</mi>
    </mrow> </math>"#;
    test("hu", "SimpleSpeak", expr, "teszteljük x")?;
    return Ok(());

}

// AI generated
#[test]
fn silent_intent_mi() -> Result<()> {
    let expr = "<math> <mn>2</mn> <mi intent=':silent'>x</mi></math>";
    test("hu", "SimpleSpeak", expr, "2")?;
    test("hu", "ClearSpeak", expr, "2")?;
    return Ok(());

}

// AI generated
#[test]
fn silent_intent_msup() -> Result<()> {
    let expr = "<math>
        <msup intent='index:silent($H,$n)'>
            <mi arg='H' mathvariant='normal'>H</mi>
            <mn arg='n'>2</mn>
        </msup></math>";
    test("hu", "SimpleSpeak", expr, "nagy h 2")?;
    test("hu", "ClearSpeak", expr, "nagy h 2")?;
    return Ok(());

}

#[test]
fn partial_derivative_non_verbose() -> Result<()> {
    // A teljes rend sorszámnév. Az 1-es rend a változó után kimarad.
    let first = "<math><mrow intent='partial-derivative($f,$x,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>1</mn></mrow></math>";
    for style in ["ClearSpeak", "SimpleSpeak"] {
        for verbosity in ["Terse", "Medium"] {
            test_prefs("hu", style, vec![("Verbosity", verbosity)], first, "parciális első f parciális x")?;
        }
    }

    // Másodrendű változó: "négyzet" a változó után; a teljes rend továbbra is sorszámnév.
    let second = "<math><mrow intent='partial-derivative($f,$x,2)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>2</mn></mrow></math>";
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Medium")], second, "parciális második f parciális x négyzet")?;

    // A rendek összeadódnak: 2 + 1 = harmadik; a 2-esre "négyzet", az 1-es rend kimarad.
    let mixed = "<math><mrow intent='partial-derivative($f,$x,2,$y,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>2</mn><mi arg='y'>y</mi><mn>1</mn></mrow></math>";
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Medium")], mixed, "parciális harmadik f parciális x négyzet parciális y")?;

    // Három változó: 2 + 1 + 3 = hatodik; a 3-asra "köb".
    let three = "<math><mrow intent='partial-derivative($f,$x,2,$y,1,$z,3)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>2</mn><mi arg='y'>y</mi><mn>1</mn><mi arg='z'>z</mi><mn>3</mn></mrow></math>";
    test_prefs("hu", "SimpleSpeak", vec![("Verbosity", "Terse")], three, "parciális hatodik f parciális x négyzet parciális y parciális z köb")?;

    // Más egész számok: "<sorszám> hatvány".
    let fourth = "<math><mrow intent='partial-derivative($f,$x,4)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>4</mn></mrow></math>";
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Medium")], fourth, "parciális negyedik f parciális x negyedik hatvány")?;

    // Szimbolikus rend: a változó mellett "n-edik hatvány"; a teljes rend "n-edik".
    let symbolic = "<math><mrow intent='partial-derivative($f,$x,$n)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='n'>n</mi></mrow></math>";
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Medium")], symbolic, "parciális n-edik f parciális x n-edik hatvány")?;

    // Két szimbolikus rend: a teljes rend "m plusz n-edik".
    let two_symbolic = "<math><mrow intent='partial-derivative($f,$x,$m,$y,$n)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='m'>m</mi><mi arg='y'>y</mi><mi arg='n'>n</mi></mrow></math>";
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Medium")], two_symbolic, "parciális m plusz n-edik f parciális x m-edik hatvány parciális y n-edik hatvány")?;

    // Számszerű utolsó rend szimbolikus összegben: "n plusz első".
    let symbolic_plus_one = "<math><mrow intent='partial-derivative($f,$x,$n,$y,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='n'>n</mi><mi arg='y'>y</mi><mn>1</mn></mrow></math>";
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Medium")], symbolic_plus_one, "parciális n plusz első f parciális x n-edik hatvány parciális y")?;

    // Verbose: megnevezi a deriváltat, és megmondja, hányszor deriválunk az egyes változók szerint.
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], first, "f első parciális deriváltja x szerint egyszer")?;
    let verbose_fourth = "<math><mrow intent='partial-derivative($f,$x,3,$y,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>3</mn><mi arg='y'>y</mi><mn>1</mn></mrow></math>";
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], verbose_fourth, "f negyedik parciális deriváltja x szerint három alkalommal és y szerint egyszer")?;

    // Verbose, szimbolikus rendekkel: a teljes rend a rendek összege "-edik" toldalékkal.
    let verbose_symbolic = "<math><mrow intent='partial-derivative($f,$x,$m,$y,$n)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='m'>m</mi><mi arg='y'>y</mi><mi arg='n'>n</mi></mrow></math>";
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], verbose_symbolic, "f m plusz n-edik parciális deriváltja x szerint m alkalommal és y szerint n alkalommal")?;

    // Verbose, számszerű utolsó renddel szimbolikus összegben: "n plusz első".
    let verbose_symbolic_plus_one = "<math><mrow intent='partial-derivative($f,$x,$n,$y,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='n'>n</mi><mi arg='y'>y</mi><mn>1</mn></mrow></math>";
    test_prefs("hu", "ClearSpeak", vec![("Verbosity", "Verbose")], verbose_symbolic_plus_one, "f n plusz első parciális deriváltja x szerint n alkalommal és y szerint egyszer")?;
    return Ok(());
}

mod w3c;

#[test]
fn no_argument_intent_on_mrow_as_argument() -> Result<()> {
    test("hu", "SimpleSpeak", r#"<math><mrow intent="f($a)"><mrow arg="a" intent="g"><mi>x</mi></mrow></mrow></math>"#, "f g")?;
    test("hu", "SimpleSpeak", r#"<math><mrow intent="negatív($a)"><mrow arg="a" intent="g"><mi>x</mi></mrow></mrow></math>"#, "negatív g")?;
    test("hu", "SimpleSpeak", r#"<math><mrow intent="inverse($a)"><mrow arg="a" intent="g"><mi>x</mi></mrow></mrow></math>"#, "inverz g")?;
    test("hu", "SimpleSpeak", r#"<math><mrow intent="pár($a,$a)"><mrow arg="a" intent="g"><mi>x</mi></mrow></mrow></math>"#, "pár g vessző, g")?;
    test("hu", "SimpleSpeak", r#"<math><mrow intent="f($a)"><mrow arg="a"><mrow intent="g"><mi>x</mi></mrow></mrow></mrow></math>"#, "f g")?;
    test("hu", "SimpleSpeak",
        r#"<math><mrow intent="f($b,$a)"><mrow arg="a" intent="g"><mi>x</mi></mrow><mo>+</mo><mrow arg="b"><mi>y</mi></mrow></mrow></math>"#,
        "f y vessző, g")?;
    return Ok(());
}

#[test]
fn no_argument_intent_on_mrow_navigation() -> Result<()> {
    let expr = r#"<math><mrow intent="f($a,$b)"><mrow arg="a" intent="g"><mi>x</mi></mrow><mo>+</mo><mrow arg="b" intent="h"><mi>y</mi></mrow></mrow></math>"#;
    return assert_nav_sequence("hu", expr, &["MovePrevious", "ToggleZoomLockUp", "MoveNext"], &["nem tud balra mozogni; matematikai blokk kezdete", "karakter mód; rész 1; x plusz y", "nem tud jobbra mozogni; matematikai blokk vége"]);
}

#[test]
fn nested_args_with_different_names() -> Result<()> {
    test("hu", "SimpleSpeak", r#"<math><mrow intent="f($a)"><mo>−</mo><mrow arg="a"><mrow arg="c"><mi>x</mi></mrow></mrow></mrow></math>"#, "f x")?;
    test("hu", "SimpleSpeak", r#"<math><mrow intent="f($a)"><mo>−</mo><mrow arg="a"><mrow arg="a"><mi>x</mi></mrow></mrow></mrow></math>"#, "f x")?;
    test("hu", "SimpleSpeak", r#"<math><mrow intent="f($a)"><mo>−</mo><mrow arg="a"><mrow><mrow arg="c"><mi>x</mi></mrow></mrow></mrow></mrow></math>"#, "f x")?;
    test("hu", "SimpleSpeak",
        r#"<math><mrow intent="f($a)"><mo>−</mo><mrow arg="a"><mrow arg="c" intent="g($d)"><mi arg="d">x</mi><mo>!</mo></mrow></mrow></mrow></math>"#,
        "f g x")?;
    test("hu", "SimpleSpeak",
        r#"<math><mrow intent="plus($a,$b)"><mrow arg="a"><mi>x</mi></mrow><mo>+</mo><mrow arg="b"><mrow arg="c"><mi>y</mi></mrow></mrow></mrow></math>"#,
        "x plusz y")?;
    return Ok(());
}

/// Rossz argumentumszám esetén az intent nevét közönséges névként mondjuk ki
/// (ezért hangzik el néhány angol név: "fraction", "square root", "open interval").
#[test]
fn wrong_number_of_arguments() -> Result<()> {
    for (intent, speech) in [
        ("fraction($a)", "fraction x"),
        ("fraction($a,$b)", "x per y"),
        ("fraction($a,$b,$c)", "fraction x vessző, y vessző, z"),
        ("power($a)", "a hatványra x"),
        ("power($a,$b)", "x a(z) y-edik hatványon"),
        ("power($a,$b,$c)", "x a hatványra y a hatványra z"),
        ("root($a)", "gyök x"),
        ("square-root($a,$b)", "square root x vessző, y"),
        ("absolute-value($a,$b)", "az abszolút érték x vessző, y"),
        ("set($a,$b)", "a halmaz x vessző, y"),
        ("open-interval($a)", "open interval x"),
        ("open-interval($a,$b,$c)", "open interval x vessző, y vessző, z"),
        ("matrix($a,$b)", "mátrix x vessző, y"),
    ] {
        let expr = format!("<math><mrow intent='{intent}'><mi arg='a'>x</mi><mi arg='b'>y</mi><mi arg='c'>z</mi></mrow></math>");
        test("hu", "SimpleSpeak", &expr, speech)?;
    }
    test("hu", "SimpleSpeak", "<math><mn>2</mn><mo intent='fraction'>/</mo><mn>3</mn></math>", "2 fraction 3")?;
    // az `f` önmagában argumentum nélküli, de függvényként vannak argumentumai
    return test("hu", "SimpleSpeak",
        "<math><mrow intent='$f($a,$b)'><mi arg='a'>x</mi><mo arg='f' intent='power'>^</mo><mi arg='b'>y</mi></mrow></math>", "x a(z) y-edik hatványon");
}

/// A mátrix szabályainak sorok kellenek; a W3C `matrix($m)` intent a táblázatot adja át.
#[test]
fn matrix_intent_with_table() -> Result<()> {
    let table = "<mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr><mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr>";
    test("hu", "SimpleSpeak", &format!("<math><mrow intent='matrix($m)'><mtable arg='m' intent=':matrix'>{table}</mtable></mrow></math>"),
        "mátrix a(z) 2 x 2 mátrix; 1 . sor; 1, 2; 2 . sor; 3, 4")?;
    return test("hu", "SimpleSpeak", &format!("<math><mrow intent='matrix($m)'><mtable arg='m'>{table}</mtable></mrow></math>"),
        "mátrix tömb 2 sorral és 2 oszloppal; sor 1; oszlop 1; 1, oszlop 2; 2; sor 2; oszlop 1; 3, oszlop 2; 4");
}

/// Ha egy intentnek több fixitása van, az argumentumszámhoz illőt használjuk.
#[test]
fn fixity_from_number_of_arguments() -> Result<()> {
    for (intent, speech) in [
        ("minus($a)", "negatív x"),
        ("minus($a,$b)", "x mínusz y"),
        ("plus($a)", "pozitív x"),
        ("transpose($a)", "x transzponált"),
        ("transpose($a,$b)", "transzponált x vessző, y"),
        ("line($a,$b)", "vonal x y"),        // csak "prefix" alakja van
    ] {
        test("hu", "SimpleSpeak", &format!("<math><mrow intent='{intent}'><mi arg='a'>x</mi><mi arg='b'>y</mi></mrow></math>"), speech)?;
    }
    return Ok(());
}
