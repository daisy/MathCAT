/// Tests for fractions
///   includes simple fractions and more complex fractions
///   also tests mixed fractions (implicit and explicit)
use crate::common::*;
use anyhow::Result;

#[test]
fn common_fraction_half() -> Result<()> {
    let expr = "<math>
                    <mfrac> <mn>1</mn> <mn>2</mn> </mfrac>
                </math>";
    test("es", "ClearSpeak", expr, "un medio")?;
    return Ok(());

}

#[test]
fn common_fraction_thirds() -> Result<()> {
    let expr = "<math>
                    <mfrac> <mn>2</mn> <mn>3</mn> </mfrac>
                </math>";
    test("es", "ClearSpeak", expr, "2 tercios")?;
    return Ok(());

}

#[test]
fn common_fraction_tenths() -> Result<()> {
    let expr = "<math>
                    <mfrac> <mn>17</mn> <mn>10</mn> </mfrac>
                </math>";
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "Auto")], expr, "17 décimos")?;
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "Ordinal")], expr, "17 décimos")?;
    return Ok(());

}

#[test]
fn common_fraction_onceavo() -> Result<()> {
    // de 11 a 19 el partitivo termina en -avo (RAE)
    let prefs = vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "Ordinal")];
    test_prefs("es", "ClearSpeak", prefs.clone(), "<math><mfrac><mn>1</mn><mn>11</mn></mfrac></math>", "un onceavo")?;
    test_prefs("es", "ClearSpeak", prefs, "<math><mfrac><mn>5</mn><mn>16</mn></mfrac></math>", "5 dieciseisavos")?;
    return Ok(());
}

#[test]
#[allow(non_snake_case)]
fn not_ClearSpeak_common_fraction_tenths() -> Result<()> {
    let expr = "<math>
                    <mfrac> <mn>89</mn> <mn>10</mn> </mfrac>
                </math>";
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "Auto")], expr, "89 partido por 10")?;
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "Ordinal")], expr, "89 décimos")?;
    return Ok(());

}

#[test]
fn non_simple_fraction() -> Result<()> {
    let expr = "
    <math>
        <mrow>
        <mfrac>
        <mrow>
        <mi>x</mi><mo>+</mo><mi>y</mi></mrow>
        <mrow>
        <mi>x</mi><mo>-</mo><mi>y</mi></mrow>
        </mfrac>
        </mrow>
    </math>";
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "Auto")], expr, "la fracción con numerador; x más y; y denominador x menos y")?;
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "Ordinal")], expr, "la fracción con numerador; x más y; y denominador x menos y")?;
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "Over")], expr, "x más y partido por x menos y")?;
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "FracOver")], expr, "la fracción x más y partido por x menos y")?;
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "General")], expr, "la fracción con numerador; x más y; y denominador x menos y")?;
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "EndFrac")], expr, "la fracción con numerador; x más y; y denominador x menos y; fin de fracción")?;
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "GeneralEndFrac")], expr, "la fracción con numerador; x más y; y denominador x menos y; fin de fracción")?;
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "OverEndFrac")], expr, "x más y partido por x menos y, fin de fracción")?;
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "Per")], expr, "x más y por x menos y")?;
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Verbose"),("ClearSpeak_Fractions", "Auto")], expr, "la fracción con numerador; x más y; y denominador x menos y; fin de fracción")?;
    return Ok(());

}

#[test]
fn frac_with_units() -> Result<()> {
    let expr = "
    <math>
        <mrow>
        <mn>62</mn>
        <mfrac>
        <mi intent=':unit'>mi</mi>
        <mi intent=':unit'>hr</mi>
        </mfrac>
        </mrow>
    </math>";
    test("es", "ClearSpeak", expr, "62 millas por hora")?;
    return Ok(());

}


#[test]
fn mixed_number() -> Result<()> {
    let expr = "<math>
                    <mn>3</mn>
                    <mfrac> <mn>1</mn> <mn>2</mn> </mfrac>
                </math>";
    test("es", "ClearSpeak", expr, "3 enteros y un medio")?;
    return Ok(());

}

#[test]
fn explicit_mixed_number() -> Result<()> {
    let expr = "<math>
                    <mn>3</mn>
                    <mo>&#x2064;</mo>
                    <mfrac> <mn>1</mn> <mn>8</mn> </mfrac>
                </math>";
    test("es", "ClearSpeak", expr, "3 enteros y un octavo")?;
    return Ok(());

}

#[test]
fn mixed_number_big() -> Result<()> {
    let expr = "<math>
                    <mn>3</mn>
                    <mfrac> <mn>7</mn> <mn>83</mn> </mfrac>
                </math>";
    test("es", "ClearSpeak", expr, "3 enteros y 7 partido por 83")?;
    return Ok(());

}

#[test]
fn simple_text() -> Result<()> {
    let expr = "<math>
    <mfrac> <mi>distancia</mi> <mi>tiempo</mi> </mfrac>
                </math>";
    test("es", "ClearSpeak", expr, "distancia partido por tiempo")?;
    return Ok(());

}

#[test]
fn number_and_text() -> Result<()> {
    let expr = "<math>
            <mfrac>
            <mrow>
                <mn>2</mn><mtext>millas</mtext></mrow>
            <mrow>
                <mn>3</mn><mtext>galones</mtext></mrow>
            </mfrac>
        </math>";
    test("es", "ClearSpeak", expr, "2 millas partido por 3 galones")?;
    return Ok(());

}


#[test]
fn nested_simple_fractions() -> Result<()> {
    let expr = "<math>
                <mrow>
                <mfrac>
                    <mrow>
                    <mfrac>
                        <mn>1</mn>
                        <mn>2</mn>
                    </mfrac>
                    </mrow>
                    <mrow>
                    <mfrac>
                        <mn>2</mn>
                        <mn>3</mn>
                    </mfrac>
                    </mrow>
                </mfrac>
                </mrow>
            </math>";
    test_prefs("es", "ClearSpeak", vec![("ClearSpeak_Fractions", "Auto")], expr, "un medio partido por 2 tercios")?;
    test_prefs("es", "ClearSpeak", vec![("ClearSpeak_Fractions", "Ordinal")], expr, "un medio partido por 2 tercios")?;
    test_prefs("es", "ClearSpeak", vec![("ClearSpeak_Fractions", "Over")], expr, "1 partido por 2 partido por 2 partido por 3")?;
    test_prefs("es", "ClearSpeak", vec![("ClearSpeak_Fractions", "FracOver")], expr,
            "la fracción la fracción 1 partido por 2 partido por la fracción 2 partido por 3")?;
    test_prefs("es", "ClearSpeak", vec![("ClearSpeak_Fractions", "General")], expr,
            "la fracción con numerador la fracción con numerador 1; y denominador 2; y denominador la fracción con numerador 2; y denominador 3")?;
    test_prefs("es", "ClearSpeak", vec![("ClearSpeak_Fractions", "EndFrac")], expr, "un medio partido por 2 tercios")?;
    test_prefs("es", "ClearSpeak", vec![("ClearSpeak_Fractions", "GeneralEndFrac")], expr,
            "la fracción con numerador la fracción con numerador 1; y denominador 2; fin de fracción; y denominador la fracción con numerador 2; y denominador 3; fin de fracción; fin de fracción")?;
    test_prefs("es", "ClearSpeak", vec![("ClearSpeak_Fractions", "OverEndFrac")], expr,
            "1 partido por 2, fin de fracción, partido por 2 partido por 3, fin de fracción; fin de fracción")?;
            return Ok(());

}


#[test]
fn semi_nested_fraction() -> Result<()> {
    let expr = "<math>
                <mrow>
                        <mfrac>
                        <mrow>
                        <mfrac>
                        <mn>2</mn>
                        <mn>3</mn>
                        </mfrac>
                        <mi>x</mi>
                    </mrow>
                    <mn>6</mn>
                    </mfrac>
                </mrow>
                </math>";
    test("es", "ClearSpeak", expr, "2 tercios x partido por 6")?;
    return Ok(());

}

#[test]
fn general_nested_fraction() -> Result<()> {
    let expr = "
    <math>
    <mrow>
        <mfrac>
        <mrow>
        <mfrac>
            <mn>10</mn>
            <mi>n</mi>
        </mfrac>
        </mrow>
        <mrow>
        <mfrac>
        <mn>2</mn>
        <mi>n</mi>
        </mfrac>
        </mrow>
        </mfrac>
        </mrow>
    </math>
                    ";
    test("es", "ClearSpeak", expr, "la fracción con numerador; 10 partido por n; y denominador 2 partido por n")?;
    return Ok(());

}

#[test]
fn complex_nested_fraction() -> Result<()> {
    let expr = "
    <math>
    <mrow>
        <mfrac>
        <mrow>
        <mfrac>
            <mrow> <mi>n</mi> <mo>+</mo> <mn>10</mn> </mrow>
            <mi>n</mi>
        </mfrac>
        </mrow>
        <mrow>
        <mfrac>
        <mn>2</mn>
        <mi>n</mi>
        </mfrac>
        </mrow>
        </mfrac>
        </mrow>
    </math>
                    ";
    test("es", "ClearSpeak", expr, "la fracción con numerador; la fracción con numerador; n más 10; y denominador n; y denominador 2 partido por n")?;
    return Ok(());

}

#[test]
fn simple_function() -> Result<()> {
    let expr = "<math><mfrac><mrow><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo></mrow><mn>2</mn></mfrac></math>";
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "Auto")], expr, "f de x partido por 2")?;
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Verbose"), ("ClearSpeak_Fractions", "Auto")], expr, "f de x partido por 2, fin de fracción")?;
    return Ok(());

}

#[test]
fn function_over_function() -> Result<()> {
    let expr = "<math><mfrac>
            <mrow><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo></mrow>
            <mrow><mi>g</mi><mo>(</mo><mi>x</mi><mo>)</mo></mrow>
        </mfrac></math>";
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "Auto")], expr, "f de x partido por g de x")?;
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Verbose"), ("ClearSpeak_Fractions", "Auto")], expr, "f de x partido por g de x, fin de fracción")?;
    return Ok(());

}

#[test]
fn non_simple_function_over_function() -> Result<()> {
    let expr = "<math><mfrac>
            <mrow><mi>f</mi><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo></mrow>
            <mrow><mi>g</mi><mo>(</mo><mi>x</mi><mo>)</mo></mrow>
        </mfrac></math>";
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "Auto")], expr,
             "la fracción con numerador; f de, abrir paréntesis, x más 1, cerrar paréntesis; y denominador g de x")?;
    test_prefs("es", "ClearSpeak", vec![("Verbosity", "Verbose"), ("ClearSpeak_Fractions", "Auto")], expr,
             "la fracción con numerador; f de, abrir paréntesis, x más 1, cerrar paréntesis; y denominador g de x; fin de fracción")?;
             return Ok(());

}

#[test]
fn binomial() -> Result<()> {
    let expr = "<math>
                    <mn>2</mn>
                    <mo>(</mo>
                    <mfrac linethickness='0'> <mn>7</mn> <mn>3</mn> </mfrac>
                    <mo>)</mo>
                </math>";
    test("es", "ClearSpeak", expr, "2 por 7 sobre 3")?;
    return Ok(());

}

#[test]
fn ordinal_partitive_avo() -> Result<()> {
    // RAE (DPD «fraccionarios»): desde 1/11 los partitivos terminan en -avo; 1/100 es centésimo
    let prefs = vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "Ordinal")];
    let expr = "<math><mfrac><mn>1</mn><mn>21</mn></mfrac></math>";
    test_prefs("es", "ClearSpeak", prefs.clone(), expr, "un veintiunavo")?;
    let expr = "<math><mfrac><mn>3</mn><mn>45</mn></mfrac></math>";
    test_prefs("es", "ClearSpeak", prefs.clone(), expr, "3 cuarentaicincoavos")?;
    let expr = "<math><mfrac><mn>1</mn><mn>30</mn></mfrac></math>";
    test_prefs("es", "ClearSpeak", prefs.clone(), expr, "un treintavo")?;
    let expr = "<math><mfrac><mn>3</mn><mn>100</mn></mfrac></math>";
    test_prefs("es", "ClearSpeak", prefs.clone(), expr, "3 centésimos")?;
    // más de 100: «partido por»
    let expr = "<math><mfrac><mn>1</mn><mn>121</mn></mfrac></math>";
    test_prefs("es", "ClearSpeak", prefs, expr, "1 partido por 121")?;
    return Ok(());
}

#[test]
fn ordinal_partitive_avo_20_to_99() -> Result<()> {
    // every denominator from 20 to 99, singular (1/n) and plural (2/n), RAE spelling
    let words = [
        "veinteavo", "veintiunavo", "veintidosavo", "veintitresavo", "veinticuatroavo",
        "veinticincoavo", "veintiseisavo", "veintisieteavo", "veintiochoavo", "veintinueveavo",
        "treintavo", "treintaiunavo", "treintaidosavo", "treintaitresavo", "treintaicuatroavo",
        "treintaicincoavo", "treintaiseisavo", "treintaisieteavo", "treintaiochoavo", "treintainueveavo",
        "cuarentavo", "cuarentaiunavo", "cuarentaidosavo", "cuarentaitresavo", "cuarentaicuatroavo",
        "cuarentaicincoavo", "cuarentaiseisavo", "cuarentaisieteavo", "cuarentaiochoavo", "cuarentainueveavo",
        "cincuentavo", "cincuentaiunavo", "cincuentaidosavo", "cincuentaitresavo", "cincuentaicuatroavo",
        "cincuentaicincoavo", "cincuentaiseisavo", "cincuentaisieteavo", "cincuentaiochoavo", "cincuentainueveavo",
        "sesentavo", "sesentaiunavo", "sesentaidosavo", "sesentaitresavo", "sesentaicuatroavo",
        "sesentaicincoavo", "sesentaiseisavo", "sesentaisieteavo", "sesentaiochoavo", "sesentainueveavo",
        "setentavo", "setentaiunavo", "setentaidosavo", "setentaitresavo", "setentaicuatroavo",
        "setentaicincoavo", "setentaiseisavo", "setentaisieteavo", "setentaiochoavo", "setentainueveavo",
        "ochentavo", "ochentaiunavo", "ochentaidosavo", "ochentaitresavo", "ochentaicuatroavo",
        "ochentaicincoavo", "ochentaiseisavo", "ochentaisieteavo", "ochentaiochoavo", "ochentainueveavo",
        "noventavo", "noventaiunavo", "noventaidosavo", "noventaitresavo", "noventaicuatroavo",
        "noventaicincoavo", "noventaiseisavo", "noventaisieteavo", "noventaiochoavo", "noventainueveavo",
    ];
    let prefs = vec![("Verbosity", "Medium"), ("ClearSpeak_Fractions", "Ordinal")];
    for (i, word) in words.iter().enumerate() {
        let n = i + 20;
        let expr = format!("<math><mfrac><mn>1</mn><mn>{n}</mn></mfrac></math>");
        test_prefs("es", "ClearSpeak", prefs.clone(), &expr, &format!("un {word}"))?;
        let expr = format!("<math><mfrac><mn>2</mn><mn>{n}</mn></mfrac></math>");
        test_prefs("es", "ClearSpeak", prefs.clone(), &expr, &format!("2 {word}s"))?;
    }
    return Ok(());
}
