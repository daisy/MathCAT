/// Tests for rules shared between various speech styles:
/// *  this has tests focused on the various alphabets
use crate::common::*;
use anyhow::Result;


#[test]
fn silent_intent() -> Result<()> {
    let expr = "<math> <mrow intent='testing:silent($arg1, $arg2)'><mn arg='arg1'>2</mn> <mi arg='arg2'>x</mi></mrow> </math>";
    test("en", "SimpleSpeak", expr, "2 x")?;
    test("en", "LiteralSpeak", expr, "2 x")?;
    return Ok(());

}

#[test]
fn prefix_intent() -> Result<()> {
    let expr = r#"<math><msup intent='testing:prefix($x)'> <mi arg='x'>x</mi> <mi>T</mi> </msup> </math>"#;
    test("en", "SimpleSpeak", expr, "testing x")?;
    return Ok(());

}

#[test]
fn postfix_intent() -> Result<()> {
    let expr = r#"<math><msup intent='testing:postfix($x)'> <mi arg='x'>x</mi> <mi>T</mi> </msup> </math>"#;
    test("en", "SimpleSpeak", expr, "x testing")?;
    return Ok(());

}

#[test]
fn infix_intent() -> Result<()> {
    let expr = r#"<math><mrow intent='testing:infix($x, $y, $z, 2)'>
        <mi arg='x'>x</mi>
        <mi arg='y'>y</mi>
        <mi arg='z'>z</mi>
    </mrow> </math>"#;
    test("en", "SimpleSpeak", expr, "x testing y testing z testing 2")?;
    return Ok(());

}

#[test]
fn infix_intent_no_args() -> Result<()> {
    // this is illegal intent, so it is just an mrow with one child
    let expr = r#"<math><mrow intent='testing:infix()'>
        <mi arg='x'>x</mi>
    </mrow> </math>"#;
    test("en", "SimpleSpeak", expr, "x")?;
    return Ok(());

}

#[test]
fn infix_intent_one_arg() -> Result<()> {
    let expr = r#"<math><mrow intent='testing:infix($x)'>
        <mi arg='x'>x</mi>
    </mrow> </math>"#;
    // Note: we say the intent name because there are infix plus/minus with a single arg due to continued rows or combined columns
    test("en", "SimpleSpeak", expr, "testing x")?;
    return Ok(());

}

#[test]
fn function_intent() -> Result<()> {
    let expr = r#"<math><mrow intent='testing:function($x, $y, $z, 2)'>
        <mi arg='x'>x</mi>
        <mi arg='y'>y</mi>
        <mi arg='z'>z</mi>
    </mrow> </math>"#;
    test("en", "SimpleSpeak", expr, "testing of x comma, y comma, z comma, 2")?;
    return Ok(());

}

#[test]
fn function_no_args_intent() -> Result<()> {
    // this is illegal intent, so it is just an mrow with one child
    let expr = r#"<math><mrow intent='testing:function()'>
        <mi arg='x'>x</mi>
    </mrow> </math>"#;
    test("en", "SimpleSpeak", expr, "x")?;
    return Ok(());

}

#[test]
fn function_one_arg_intent() -> Result<()> {
    let expr = r#"<math><mrow intent='testing:function($x)'>
        <mi arg='x'>x</mi>
    </mrow> </math>"#;
    test("en", "SimpleSpeak", expr, "testing of x")?;
    return Ok(());

}

#[test]
fn silent_intent_mi() -> Result<()> {
    let expr = "<math> <mn>2</mn> <mi intent=':silent'>x</mi></math>";
    test("en", "SimpleSpeak", expr, "2")?;
    test("en", "ClearSpeak", expr, "2")?;
    return Ok(());

}

#[test]
fn silent_intent_msup() -> Result<()> {
    let expr = "<math>
        <msup intent='index:silent($H,$n)'>
            <mi arg='H' mathvariant='normal'>H</mi>
            <mn arg='n'>2</mn>
        </msup></math>";
    test("en", "SimpleSpeak", expr, "cap h 2")?;
    test("en", "ClearSpeak", expr, "cap h 2")?;
    return Ok(());

}

#[test]
fn silent_intent_underscore() -> Result<()> {
    let expr = "<math>
        <msup intent='_($H,$n)'>
            <mi arg='H' mathvariant='normal'>H</mi>
            <mn arg='n'>2</mn>
        </msup></math>";
    test("en", "SimpleSpeak", expr, "cap h 2")?;
    test("en", "ClearSpeak", expr, "cap h 2")?;
    return Ok(());

}

#[test]
fn intent_prob_x() -> Result<()> {
    let expr = "<math>
    <msup intent='$op($arg)'>
        <mi arg='arg'>x</mi>
        <mi arg='op' intent='probability' mathvariant='normal'>P</mi>
    </msup></math>";
    test("en", "ClearSpeak", expr, "probability of x")?;
    return Ok(());

}

#[test]
fn partial_derivative_non_verbose() -> Result<()> {
    // The total order is an ordinal. An order of 1 is left off after its variable.
    let first = "<math><mrow intent='partial-derivative($f,$x,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>1</mn></mrow></math>";
    for style in ["ClearSpeak", "SimpleSpeak"] {
        for verbosity in ["Terse", "Medium"] {
            test_prefs("en", style, vec![("Verbosity", verbosity)], first, "partial first f partial x")?;
        }
    }

    // A second-order variable is "squared" after its variable; the total order is still an ordinal.
    let second = "<math><mrow intent='partial-derivative($f,$x,2)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>2</mn></mrow></math>";
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Medium")], second, "partial second f partial x squared")?;

    // The orders add. 2 + 1 is third; "squared" is spoken for the 2 and the order of 1 is omitted.
    let mixed = "<math><mrow intent='partial-derivative($f,$x,2,$y,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>2</mn><mi arg='y'>y</mi><mn>1</mn></mrow></math>";
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Medium")], mixed, "partial third f partial x squared partial y")?;

    // Three variables: 2 + 1 + 3 is sixth; 3 is "cubed".
    let three = "<math><mrow intent='partial-derivative($f,$x,2,$y,1,$z,3)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>2</mn><mi arg='y'>y</mi><mn>1</mn><mi arg='z'>z</mi><mn>3</mn></mrow></math>";
    test_prefs("en", "SimpleSpeak", vec![("Verbosity", "Terse")], three, "partial sixth f partial x squared partial y partial z cubed")?;

    // Other integers are "to the <ordinal>", without the word "power".
    let fourth = "<math><mrow intent='partial-derivative($f,$x,4)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>4</mn></mrow></math>";
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Medium")], fourth, "partial fourth f partial x to the fourth")?;

    // A symbolic order is not turned into an ordinal. It is spoken as "to the n" beside its variable.
    let symbolic = "<math><mrow intent='partial-derivative($f,$x,$n)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='n'>n</mi></mrow></math>";
    // A symbolic total is spoken as the sum of the orders: "n-th" for a single symbolic order.
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Medium")], symbolic, "partial n-th f partial x to the n")?;

    // Two symbolic orders: the total is "m plus n-th", and each order follows its variable.
    let two_symbolic = "<math><mrow intent='partial-derivative($f,$x,$m,$y,$n)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='m'>m</mi><mi arg='y'>y</mi><mi arg='n'>n</mi></mrow></math>";
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Medium")], two_symbolic, "partial m plus n-th f partial x to the m partial y to the n")?;

    // A numeric last order in a symbolic total is an ordinal word: "n plus first".
    let symbolic_plus_one = "<math><mrow intent='partial-derivative($f,$x,$n,$y,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='n'>n</mi><mi arg='y'>y</mi><mn>1</mn></mrow></math>";
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Medium")], symbolic_plus_one, "partial n plus first f partial x to the n partial y")?;

    // Verbose names the derivative and says how many times each variable is differentiated.
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], first, "the first partial derivative of f with respect to x once")?;

    // Verbose: the orders are summed for the ordinal; "times" follows each count.
    let verbose_fourth = "<math><mrow intent='partial-derivative($f,$x,3,$y,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mn>3</mn><mi arg='y'>y</mi><mn>1</mn></mrow></math>";
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], verbose_fourth, "the fourth partial derivative of f with respect to x three times and y once")?;

    // Verbose with symbolic orders: the total is spoken as the sum of the orders, with "-th".
    let verbose_symbolic = "<math><mrow intent='partial-derivative($f,$x,$m,$y,$n)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='m'>m</mi><mi arg='y'>y</mi><mi arg='n'>n</mi></mrow></math>";
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], verbose_symbolic, "the m plus n-th partial derivative of f with respect to x m times and y n times")?;

    // Verbose with a numeric last order in a symbolic total: "the n plus first".
    let verbose_symbolic_plus_one = "<math><mrow intent='partial-derivative($f,$x,$n,$y,1)'><mi arg='f'>f</mi><mi arg='x'>x</mi><mi arg='n'>n</mi><mi arg='y'>y</mi><mn>1</mn></mrow></math>";
    test_prefs("en", "ClearSpeak", vec![("Verbosity", "Verbose")], verbose_symbolic_plus_one, "the n plus first partial derivative of f with respect to x n times and y once")?;
    return Ok(());
}

/// Issue #1255: an intent with no arguments on an mrow (here `g`) is a leaf, but it was marked as coming from an mrow.
/// When it was an argument of the generic "f of ..." rule (and of negative, inverse, pair, ...), looking for brackets
/// around it found its text instead of an element and MathCAT crashed. Each now reads like the intent on an `mi`.
#[test]
fn no_argument_intent_on_mrow_as_argument() -> Result<()> {
    test("en", "SimpleSpeak", r#"<math><mrow intent="f($a)"><mrow arg="a" intent="g"><mi>x</mi></mrow></mrow></math>"#, "f of g")?;
    test("en", "SimpleSpeak", r#"<math><mrow intent="negative($a)"><mrow arg="a" intent="g"><mi>x</mi></mrow></mrow></math>"#, "negative of g")?;
    test("en", "SimpleSpeak", r#"<math><mrow intent="inverse($a)"><mrow arg="a" intent="g"><mi>x</mi></mrow></mrow></math>"#, "inverse of g")?;
    test("en", "SimpleSpeak", r#"<math><mrow intent="pair($a,$a)"><mrow arg="a" intent="g"><mi>x</mi></mrow></mrow></math>"#, "pair of g comma, g")?;
    test("en", "SimpleSpeak", r#"<math><mrow intent="f($a)"><mrow arg="a"><mrow intent="g"><mi>x</mi></mrow></mrow></mrow></math>"#, "f of g")?;
    test("en", "SimpleSpeak",
        r#"<math><mrow intent="f($b,$a)"><mrow arg="a" intent="g"><mi>x</mi></mrow><mo>+</mo><mrow arg="b"><mi>y</mi></mrow></mrow></math>"#,
        "f of y comma, g")?;
    return Ok(());
}

/// Issue #1255: navigation also crashed on such a leaf, because it was treated as an mrow to look inside.
#[test]
fn no_argument_intent_on_mrow_navigation() -> Result<()> {
    let expr = r#"<math><mrow intent="f($a,$b)"><mrow arg="a" intent="g"><mi>x</mi></mrow><mo>+</mo><mrow arg="b" intent="h"><mi>y</mi></mrow></mrow></math>"#;
    return assert_nav_sequence("en", expr, &["MovePrevious", "ToggleZoomLockUp", "MoveNext"], &["cannot move left; start of math", "character mode; in part 1; x plus y", "cannot move right; end of math"]);
}

/// Issue #1257: when an intent argument's only child also has an `arg` (with a different name), canonicalization merged
/// the two rows and kept only the inner `arg`, so the outer argument (`$a`) wasn't found and speech failed.
/// The rows are now kept apart when their `arg` names differ, also when an mrow between them is removed.
#[test]
fn nested_args_with_different_names() -> Result<()> {
    test("en", "SimpleSpeak", r#"<math><mrow intent="f($a)"><mo>−</mo><mrow arg="a"><mrow arg="c"><mi>x</mi></mrow></mrow></mrow></math>"#, "f of x")?;
    test("en", "SimpleSpeak", r#"<math><mrow intent="f($a)"><mo>−</mo><mrow arg="a"><mrow arg="a"><mi>x</mi></mrow></mrow></mrow></math>"#, "f of x")?;
    test("en", "SimpleSpeak", r#"<math><mrow intent="f($a)"><mo>−</mo><mrow arg="a"><mrow><mrow arg="c"><mi>x</mi></mrow></mrow></mrow></mrow></math>"#, "f of x")?;
    test("en", "SimpleSpeak",
        r#"<math><mrow intent="f($a)"><mo>−</mo><mrow arg="a"><mrow arg="c" intent="g($d)"><mi arg="d">x</mi><mo>!</mo></mrow></mrow></mrow></math>"#,
        "f of g of x")?;
    test("en", "SimpleSpeak",
        r#"<math><mrow intent="plus($a,$b)"><mrow arg="a"><mi>x</mi></mrow><mo>+</mo><mrow arg="b"><mrow arg="c"><mi>y</mi></mrow></mrow></mrow></math>"#,
        "x plus y")?;
    return Ok(());
}

/// If an intent has rules of its own (see `IntentArgumentCounts` in definitions.yaml) but the wrong number of arguments, it is
/// spoken like any other name. With too few arguments, there was no speech at all; with too many, the others weren't spoken.
#[test]
fn wrong_number_of_arguments() -> Result<()> {
    for (intent, speech) in [
        ("fraction($a)", "fraction of x"),
        ("fraction($a,$b)", "x over y"),
        ("fraction($a,$b,$c)", "fraction of x comma, y comma, z"),
        ("power($a)", "to the power x"),
        ("power($a,$b)", "x to the y-th"),
        ("power($a,$b,$c)", "x to the power y to the power z"),
        ("root($a)", "root of x"),
        ("square-root($a,$b)", "square root of x comma, y"),
        ("absolute-value($a,$b)", "the absolute value of x comma, y"),
        ("set($a,$b)", "the set of x comma, y"),
        ("open-interval($a)", "open interval of x"),
        ("open-interval($a,$b,$c)", "open interval of x comma, y comma, z"),
        ("matrix($a,$b)", "matrix of x comma, y"),
    ] {
        let expr = format!("<math><mrow intent='{intent}'><mi arg='a'>x</mi><mi arg='b'>y</mi><mi arg='c'>z</mi></mrow></math>");
        test("en", "SimpleSpeak", &expr, speech)?;
    }
    test("en", "SimpleSpeak", "<math><mn>2</mn><mo intent='fraction'>/</mo><mn>3</mn></math>", "2 fraction 3")?;
    // `f` has no arguments of its own, but it does when it is used as a function
    return test("en", "SimpleSpeak",
        "<math><mrow intent='$f($a,$b)'><mi arg='a'>x</mi><mo arg='f' intent='power'>^</mo><mi arg='b'>y</mi></mrow></math>", "x to the y-th");
}

/// The rules for a matrix need its rows. The W3C intent `matrix($m)` has the table instead: that was an error or a "1 by 2 row matrix".
#[test]
fn matrix_intent_with_table() -> Result<()> {
    let table = "<mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr><mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr>";
    test("en", "SimpleSpeak", &format!("<math><mrow intent='matrix($m)'><mtable arg='m' intent=':matrix'>{table}</mtable></mrow></math>"),
        "matrix of the 2 by 2 matrix; row 1; 1, 2; row 2; 3, 4")?;
    return test("en", "SimpleSpeak", &format!("<math><mrow intent='matrix($m)'><mtable arg='m'>{table}</mtable></mrow></math>"),
        "matrix of array with 2 rows and 2 columns; row 1; column 1; 1, column 2; 2; row 2; column 1; 3, column 2; 4");
}

/// If IntentMappings has several fixities for an intent, the one that is right for the number of arguments is used.
#[test]
fn fixity_from_number_of_arguments() -> Result<()> {
    for (intent, speech) in [
        ("minus($a)", "negative x"),
        ("minus($a,$b)", "x minus y"),
        ("plus($a)", "positive x"),
        ("transpose($a)", "x transpose"),
        ("transpose($a,$b)", "transpose of x comma, y"),
        ("line($a,$b)", "line x y"),        // only has "prefix", which is used for any number of arguments
    ] {
        test("en", "SimpleSpeak", &format!("<math><mrow intent='{intent}'><mi arg='a'>x</mi><mi arg='b'>y</mi></mrow></math>"), speech)?;
    }
    return Ok(());
}

mod w3c;
