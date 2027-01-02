//! Navigation ZoomIn speech vs NavigationParts and intent fixity.
//!
//! Uses only real intents / MathML from `definitions.yaml` and `Rules/Intent/*.yaml`
//! (same shapes as other en language tests). Fixities covered are those that actually
//! appear there: prefix, infix, postfix, function, silent, nofix.

use crate::common::*;
use anyhow::Result;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn init_nav(mathml: &str) -> Result<()> {
    init_nav_with_auto_zoom_out(mathml, false)
}

/// Same setup as `init_nav`, but lets a test choose the "AutoZoomOut" preference.
///
/// With AutoZoomOut == "False" the navigation rules stop at the edge of a notation and announce it
/// ("nem tud jobbra mozogni" + the part). With "True" they leave the notation automatically and announce
/// that with the "elhagyása" fragment ("nevező elhagyása").
fn init_nav_with_auto_zoom_out(mathml: &str, auto_zoom_out: bool) -> Result<()> {
    set_rules_dir(abs_rules_dir_path())?;
    set_preference("Language", "hu")?;
    set_preference("SpeechStyle", "SimpleSpeak")?;
    set_preference("Verbosity", "Medium")?;
    set_preference("NavMode", "Enhanced")?;
    set_preference("NavVerbosity", "Verbose")?;
    set_preference("AutoZoomOut", if auto_zoom_out { "True" } else { "False" })?;
    set_preference("Overview", "False")?;
    set_mathml(mathml)?;
    Ok(())
}

fn assert_zoom_in(command: &str, mathml: &str, expected: &str) -> Result<()> {
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        init_nav(mathml)?;
        let speech = do_navigate_command(command)?;
        let trimmed_speech = speech.trim_end_matches([' ', ',', ';']).to_string();
        assert_eq!(expected, trimmed_speech);
        Ok(())
    }));
    report_any_panic(result)
}

// --- Intents in NavigationParts (prefix, infix, function, silent; no postfix/nofix) ---

#[test]
fn parts_prefix_logarithm_with_base() -> Result<()> {
    // Intent/general.yaml log-with-base → logarithm-with-base:prefix; parts "base"
    let expr = r#"
      <math>
        <msub id="log">
          <mi>log</mi>
          <mi id="b">b</mi>
        </msub>
      </math>
    "#;
    // NEEDS HUMAN VERIFICATION: the shared part names call a logarithm's base just 'alap' (it was 'alap logaritmus')
    assert_zoom_in("ZoomIn", expr, "nagyítás; alap logaritmus; b")
}

#[test]
fn parts_infix_power() -> Result<()> {
    // power:infix; parts "base; exponent"
    let expr = r#"
      <math>
        <msup id="pow">
          <mi id="alap">x</mi>
          <mn id="kitevő">2</mn>
        </msup>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "nagyítás; alap; x")
}

#[test]
fn parts_infix_indexed_by() -> Result<()> {
    // indexed-by:infix; parts "base; subscript"
    let expr = r#"
      <math>
        <msub id="sub">
          <mi id="alap">x</mi>
          <mn id="i">1</mn>
        </msub>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "nagyítás; alap; x")
}

#[test]
fn parts_function_fraction() -> Result<()> {
    // fraction (from mfrac); parts "numerator; denominator"
    let expr = r#"
      <math>
        <mfrac id="frac">
          <mn id="számláló">1</mn>
          <mn id="nevező">2</mn>
        </mfrac>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "nagyítás; számláló; 1")
}

#[test]
fn parts_function_square_root() -> Result<()> {
    // square-root:function; parts "root"
    let expr = r#"
      <math>
        <msqrt id="root">
          <mi id="x">x</mi>
        </msqrt>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "nagyítás; gyök; x")
}

#[test]
fn parts_silent_skip_super() -> Result<()> {
    // skip-super:silent (degree); parts "base; superscript"
    let expr = r#"
      <math>
        <msup id="deg">
          <mi id="alap">x</mi>
          <mo id="deg-mark">°</mo>
        </msup>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "nagyítás; alap; x")
}

// --- Intents not in NavigationParts ---

#[test]
fn no_parts_prefix_unary_minus() -> Result<()> {
    // minus:prefix (Intent/general.yaml positive-or-negative) drops the "-": zoom in lands on it (issue #997)
    let expr = r#"
      <math>
        <mrow id="neg">
          <mo>-</mo>
          <mi id="b">b</mi>
        </mrow>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "nagyítás; negatív")
}

#[test]
fn no_parts_prefix_limit() -> Result<()> {
    // limit:prefix — silent "in"
    let expr = r#"
      <math>
        <mrow intent="limit:prefix($x)" id="lim">
          <mi arg="x" id="x">x</mi>
        </mrow>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "nagyítás; x")
}

#[test]
fn no_parts_prefix_vector() -> Result<()> {
    // vector:prefix from mover + arrow
    let expr = r#"
      <math>
        <mover id="vec">
          <mi id="v">v</mi>
          <mo>→</mo>
        </mover>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "nagyítás; v")
}

#[test]
fn no_parts_infix_binomial() -> Result<()> {
    // binomial:infix (choose); no NavigationParts → "part 1"
    let expr = r#"
      <math>
        <mrow id="bin">
          <mo>(</mo>
          <mfrac linethickness="0" id="choose">
            <mn id="n">7</mn>
            <mn id="k">3</mn>
          </mfrac>
          <mo>)</mo>
        </mrow>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "nagyítás; rész 1; 7")
}

#[test]
fn no_parts_postfix_transpose() -> Result<()> {
    // transpose:postfix — not prefix, so still announces its name
    let expr = r#"
      <math>
        <msup id="tr">
          <mi id="m">M</mi>
          <mi>T</mi>
        </msup>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "nagyítás; transzponált; nagy m")
}

#[test]
fn no_parts_function_absolute_value() -> Result<()> {
    // absolute-value:function
    let expr = r#"
      <math>
        <mrow id="abs">
          <mo>|</mo>
          <mi id="x">x</mi>
          <mo>|</mo>
        </mrow>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "nagyítás; az abszolút érték; x")
}

#[test]
fn no_parts_silent_modified_variable() -> Result<()> {
    // modified-variable:silent (x-hat) — no NavigationParts → silent
    let expr = r#"
      <math>
        <mover id="hat">
          <mi id="x">x</mi>
          <mo>^</mo>
        </mover>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "nagyítás; x")
}

#[test]
fn no_parts_nofix_set_of_reals() -> Result<()> {
    // set-of-reals:nofix — leaf
    let expr = r#"
      <math>
        <mi intent="set-of-reals:nofix" id="r">R</mi>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "teljesen ráközelített; az összes valós szám halmaza")
}

// --- No intent= attribute (native MathML only; may still be inferred) ---

#[test]
fn no_intent_sum_mrow() -> Result<()> {
    let expr = r#"
      <math>
        <mrow id="sum">
          <mi id="x">x</mi>
          <mo>+</mo>
          <mi id="y">y</mi>
        </mrow>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "nagyítás; x")
}

#[test]
fn no_intent_times_mrow() -> Result<()> {
    let expr = r#"
      <math>
        <mrow id="prod">
          <mn id="two">2</mn>
          <mo>&#x2062;</mo>
          <mi id="a">a</mi>
        </mrow>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "nagyítás; 2")
}

#[test]
fn no_intent_mi() -> Result<()> {
    let expr = r#"
      <math>
        <mi id="x">x</mi>
      </math>
    "#;
    assert_zoom_in("ZoomIn", expr, "teljesen ráközelített; x")
}

// --- Move2D words (out of / start of / end of) and the zoom out / zoom in all commands ---
//
// Hungarian puts a case suffix on the part name ("a számlálóban"), which cannot be built for arbitrary
// part names. So "in" is silent and the other words follow the part name: "számláló elhagyása",
// "nevező vége", "számláló eleje". These tests check the fragments in order (not the exact separators
// or the speech of the node that is landed on) and that no English navigation word is left over.

fn nav_speech(commands: &[&str], mathml: &str, auto_zoom_out: bool) -> Result<String> {
    init_nav_with_auto_zoom_out(mathml, auto_zoom_out)?;
    let mut speech = String::new();
    for command in commands {
        speech = do_navigate_command(command)?;
    }
    Ok(speech)
}

/// Runs `commands` one after the other and checks the speech of the LAST one: every fragment must occur,
/// in the given order, and no English navigation word may be left over (AutoZoomOut is off).
fn assert_nav_fragments(commands: &[&str], mathml: &str, fragments: &[&str]) -> Result<()> {
    assert_nav_fragments_with(commands, mathml, false, fragments)
}

/// Like `assert_nav_fragments`, but with AutoZoomOut switched on.
fn assert_nav_fragments_auto_zoom_out(commands: &[&str], mathml: &str, fragments: &[&str]) -> Result<()> {
    assert_nav_fragments_with(commands, mathml, true, fragments)
}

fn assert_nav_fragments_with(commands: &[&str], mathml: &str, auto_zoom_out: bool, fragments: &[&str]) -> Result<()> {
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        let speech = nav_speech(commands, mathml, auto_zoom_out)?;
        let mut rest = speech.as_str();
        for fragment in fragments {
            match rest.find(fragment) {
                Some(pos) => rest = &rest[pos + fragment.len()..],
                None => panic!("'{}' not found (in this order) in speech '{}'", fragment, speech),
            }
        }
        let english = ["in", "out", "of", "start", "end", "zoom", "move", "cannot", "read", "describe", "current"];
        for word in speech.split(|c: char| !c.is_alphanumeric()) {
            assert!(!english.contains(&word), "English word '{}' left in speech '{}'", word, speech);
        }
        Ok(())
    }));
    report_any_panic(result)
}

/// Runs `commands` and compares the speech of the LAST one exactly (trailing separators are ignored).
fn assert_nav_exact(commands: &[&str], mathml: &str, auto_zoom_out: bool, expected: &str) -> Result<()> {
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        let speech = nav_speech(commands, mathml, auto_zoom_out)?;
        assert_eq!(expected, speech.trim_end_matches([' ', ',', ';']));
        Ok(())
    }));
    report_any_panic(result)
}

const FRACTION: &str = r#"
      <math>
        <mfrac id="frac">
          <mn id="számláló">1</mn>
          <mn id="nevező">2</mn>
        </mfrac>
      </math>
    "#;

const POWER: &str = r#"
      <math>
        <msup id="pow">
          <mi id="alap">x</mi>
          <mn id="kitevő">2</mn>
        </msup>
      </math>
    "#;

/// 1/2 + y: the fraction has material to its right, so it is not at the edge of the math.
const FRACTION_PLUS_Y: &str = r#"
      <math>
        <mrow>
          <mfrac id="frac">
            <mn id="számláló">1</mn>
            <mn id="nevező">2</mn>
          </mfrac>
          <mo id="plusz">+</mo>
          <mi id="y">y</mi>
        </mrow>
      </math>
    "#;

/// y + 1/2: the fraction has material to its left.
const Y_PLUS_FRACTION: &str = r#"
      <math>
        <mrow>
          <mi id="y">y</mi>
          <mo id="plusz">+</mo>
          <mfrac id="frac">
            <mn id="számláló">1</mn>
            <mn id="nevező">2</mn>
          </mfrac>
        </mrow>
      </math>
    "#;

/// Native mmultiscripts: base x, postscripts (subscript 1, superscript 2), prescripts (subscript 3, superscript 4).
/// Children are: x, 1, 2, <mprescripts/>, 3, 4. Numbers are used for the scripts so the test does not depend
/// on how single letters are spoken.
const MULTISCRIPTS: &str = r#"
      <math>
        <mmultiscripts id="ms">
          <mi id="alap">x</mi>
          <mn id="alsó">1</mn>
          <mn id="felső">2</mn>
          <mprescripts/>
          <mn id="bal-alsó">3</mn>
          <mn id="bal-felső">4</mn>
        </mmultiscripts>
      </math>
    "#;

// --- ZoomOut / ZoomOutAll / ZoomInAll command phrases ---

#[test]
fn zoom_out_of_numerator() -> Result<()> {
    assert_nav_fragments(&["ZoomIn", "ZoomOut"], FRACTION, &["kicsinyítés", "számláló elhagyása"])
}

#[test]
fn zoom_out_of_power_base() -> Result<()> {
    assert_nav_fragments(&["ZoomIn", "ZoomOut"], POWER, &["kicsinyítés", "alap elhagyása"])
}

#[test]
fn zoom_out_all_of_numerator() -> Result<()> {
    // ZoomOutAll leaves every notation on the way up: the command phrase comes first, then the part that was left
    assert_nav_fragments(&["ZoomIn", "ZoomOutAll"], FRACTION, &["teljes kicsinyítés", "számláló elhagyása"])
}

#[test]
fn zoom_out_all_of_power_base() -> Result<()> {
    assert_nav_fragments(&["ZoomIn", "ZoomOutAll"], POWER, &["teljes kicsinyítés", "alap elhagyása"])
}

#[test]
fn zoom_out_at_top_of_math() -> Result<()> {
    // first ZoomOut leaves the numerator, the second one reaches the top: "zoomed out all of the way"
    assert_nav_fragments(&["ZoomIn", "ZoomOut", "ZoomOut"], FRACTION, &["teljesen kicsinyítve"])
}

#[test]
fn zoom_in_all_command_phrase() -> Result<()> {
    assert_nav_fragments(&["ZoomInAll"], FRACTION, &["teljes nagyítás"])
}

// --- MoveNext / MovePrevious inside a notation and at its edges (AutoZoomOut off) ---

#[test]
fn move_right_into_denominator() -> Result<()> {
    assert_nav_fragments(&["ZoomIn", "MoveNext"], FRACTION, &["ugrás jobbra", "nevező", "2"])
}

#[test]
fn move_right_at_end_of_denominator() -> Result<()> {
    assert_nav_fragments(&["ZoomIn", "MoveNext", "MoveNext"], FRACTION, &["nem tud jobbra mozogni", "nevező vége"])
}

#[test]
fn move_left_at_start_of_numerator() -> Result<()> {
    assert_nav_fragments(&["ZoomIn", "MovePrevious"], FRACTION, &["nem tud balra mozogni", "számláló eleje"])
}

#[test]
fn move_right_at_end_of_math_without_auto_zoom_out() -> Result<()> {
    // With AutoZoomOut off, the edge of the whole math is said as the end of the math ("matematikai blokk vége").
    let expr = r#"
      <math>
        <mi id="x">x</mi>
      </math>
    "#;
    // NEEDS HUMAN VERIFICATION: this used to be only "nem tud jobbra mozogni" (the end of the math wasn't said)
    assert_nav_exact(&["ZoomIn", "MoveNext"], expr, false, "nem tud jobbra mozogni; matematikai blokk vége")
}

#[test]
fn move_left_at_start_of_math_without_auto_zoom_out() -> Result<()> {
    let expr = r#"
      <math>
        <mi id="x">x</mi>
      </math>
    "#;
    assert_nav_fragments(&["ZoomIn", "MovePrevious"], expr, &["nem tud balra mozogni"])
}

// --- AutoZoomOut on: leaving a notation automatically ("out of" -> "elhagyása") ---
//
// With AutoZoomOut == "True" the edge-of-notation rule is skipped. If there is more math beyond the notation,
// MoveNext/MovePrevious leave it automatically and say which part was left. Only at the very end of the math
// the "cannot move" announcement is made, followed by "matematikai blokk vége" / "matematikai blokk kezdete".
// Expected walk through 1/2 + y: ZoomIn (fraction), ZoomIn (numerator), MoveNext (denominator),
// MoveNext (leaves the denominator, lands on "+").

#[test]
fn auto_zoom_out_move_right_leaves_denominator() -> Result<()> {
    assert_nav_fragments_auto_zoom_out(
        &["ZoomIn", "ZoomIn", "MoveNext", "MoveNext"],
        FRACTION_PLUS_Y,
        &["ugrás jobbra", "nevező elhagyása"],
    )
}

#[test]
fn auto_zoom_out_move_left_leaves_numerator() -> Result<()> {
    // y + 1/2: ZoomIn (y), MoveNext (+), MoveNext (fraction), ZoomIn (numerator), MovePrevious (leaves it)
    assert_nav_fragments_auto_zoom_out(
        &["ZoomIn", "MoveNext", "MoveNext", "ZoomIn", "MovePrevious"],
        Y_PLUS_FRACTION,
        &["ugrás balra", "számláló elhagyása"],
    )
}

#[test]
fn auto_zoom_out_move_right_at_end_of_math() -> Result<()> {
    let expr = r#"
      <math>
        <mi id="x">x</mi>
      </math>
    "#;
    assert_nav_fragments_auto_zoom_out(&["ZoomIn", "MoveNext"], expr, &["nem tud jobbra mozogni", "matematikai blokk vége"])
}

#[test]
fn auto_zoom_out_read_and_describe_right_at_end_of_math() -> Result<()> {
    let expr = r#"
      <math>
        <mi id="x">x</mi>
      </math>
    "#;
    assert_nav_fragments_auto_zoom_out(&["ZoomIn", "ReadNext"], expr, &["nem tud jobbra olvasni", "matematikai blokk vége"])?;
    assert_nav_fragments_auto_zoom_out(&["ZoomIn", "DescribeNext"], expr, &["nem tud jobbra leírni", "matematikai blokk vége"])
}

#[test]
fn auto_zoom_out_move_left_at_start_of_math() -> Result<()> {
    let expr = r#"
      <math>
        <mi id="x">x</mi>
      </math>
    "#;
    assert_nav_fragments_auto_zoom_out(&["ZoomIn", "MovePrevious"], expr, &["matematikai blokk kezdete"])
}

// --- mmultiscripts part names ---
//
// Children of the mmultiscripts: base, subscript, superscript, <mprescripts/>, pre-subscript, pre-superscript.
// The names are "alap", "alsó index", "felső index", "bal alsó index" and "bal felső index".

#[test]
fn multiscripts_zoom_in_base() -> Result<()> {
    assert_nav_fragments(&["ZoomIn"], MULTISCRIPTS, &["nagyítás", "alap", "x"])
}

#[test]
fn multiscripts_move_right_to_subscript() -> Result<()> {
    assert_nav_fragments(&["ZoomIn", "MoveNext"], MULTISCRIPTS, &["ugrás jobbra", "alsó index", "1"])
}

#[test]
fn multiscripts_move_right_to_superscript() -> Result<()> {
    assert_nav_fragments(&["ZoomIn", "MoveNext", "MoveNext"], MULTISCRIPTS, &["ugrás jobbra", "felső index", "2"])
}

#[test]
fn multiscripts_move_right_to_pre_subscript() -> Result<()> {
    assert_nav_fragments(&["ZoomIn", "MoveNext", "MoveNext", "MoveNext"], MULTISCRIPTS, &["ugrás jobbra", "bal alsó index", "3"])
}

#[test]
fn multiscripts_move_right_to_pre_superscript() -> Result<()> {
    assert_nav_fragments(
        &["ZoomIn", "MoveNext", "MoveNext", "MoveNext", "MoveNext"],
        MULTISCRIPTS,
        &["ugrás jobbra", "bal felső index", "4"],
    )
}

#[test]
fn multiscripts_move_left_to_base() -> Result<()> {
    assert_nav_fragments(&["ZoomIn", "MoveNext", "MovePrevious"], MULTISCRIPTS, &["ugrás balra", "alap", "x"])
}

#[test]
fn multiscripts_zoom_out_of_base() -> Result<()> {
    assert_nav_fragments(&["ZoomIn", "ZoomOut"], MULTISCRIPTS, &["kicsinyítés", "alap elhagyása"])
}

#[test]
fn multiscripts_zoom_out_of_pre_superscript() -> Result<()> {
    assert_nav_fragments(
        &["ZoomIn", "MoveNext", "MoveNext", "MoveNext", "MoveNext", "ZoomOut"],
        MULTISCRIPTS,
        &["kicsinyítés", "bal felső index elhagyása"],
    )
}

// --- ReadCurrent / DescribeCurrent ---

#[test]
fn read_current() -> Result<()> {
    assert_nav_fragments(&["ZoomIn", "ReadCurrent"], FRACTION, &["az aktuális elem felolvasása"])
}

#[test]
fn describe_current() -> Result<()> {
    assert_nav_fragments(&["ZoomIn", "DescribeCurrent"], FRACTION, &["az aktuális elem leírása"])
}

// ---- Az angol tesztkészlet újabb navigációs tesztjei (honosítva). Az elvárt szövegek becslések: ellenőrizni kell.

#[test]
fn overview_table_size() -> Result<()> {
    // A sorok az mtable gyerekei; az oszlopok az első sor cellái (#961).
    let expr = "<math><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr>\
                <mtr><mtd><mn>4</mn></mtd><mtd><mn>5</mn></mtd><mtd><mn>6</mn></mtd></mtr></mtable></math>";
    init_nav(expr)?;
    assert_eq!(get_overview_text()?.split_whitespace().collect::<Vec<_>>().join(" "), "2 szer 3 táblázat");
    // A sorcímke nem oszlop.
    let expr = "<math><mtable><mlabeledtr><mtd><mtext>(1)</mtext></mtd><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mlabeledtr>\
                <mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr></mtable></math>";
    init_nav(expr)?;
    assert_eq!(get_overview_text()?.split_whitespace().collect::<Vec<_>>().join(" "), "2 szer 2 táblázat");
    Ok(())
}

#[test]
fn system_of_equations_row() -> Result<()> {
    let expr = r#"<math><mtable columnalign="right left right center right">
      <mtr><mtd><mi>x</mi></mtd><mtd><mo>&#x2212;</mo></mtd><mtd><mn>3</mn><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>5</mn></mtd></mtr>
      <mtr><mtd><mn>2</mn><mi>x</mi></mtd><mtd><mo>+</mo></mtd><mtd><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>1</mn></mtd></mtr>
    </mtable></math>"#;
    return assert_nav_sequence("hu", expr,
        &["ZoomIn", "ZoomIn", "ZoomIn", "MoveNext", "MoveNext", "ZoomOut", "MoveNext", "MoveNext", "MoveNext",
          "ZoomOut", "MoveNext", "ZoomIn", "ZoomIn", "MovePrevious"],
        &["nagyítás; egyenlet 1; x mínusz 3 y, egyenlő 5", "nagyítás; x mínusz 3 y", "nagyítás; x", "ugrás jobbra; mínusz",
          "ugrás jobbra; 3 y", "kicsinyítés; x mínusz 3 y", "ugrás jobbra; egyenlő", "ugrás jobbra; 5",
          "nem tud jobbra mozogni; egyenlet 1 vége", "kicsinyítés; egyenlet 1; x mínusz 3 y, egyenlő 5",
          "ugrás jobbra; egyenlet 2; 2 x plusz y, egyenlő 1", "nagyítás; 2 x plusz y", "nagyítás; 2 x",
          "nem tud balra mozogni; egyenlet 2 eleje"]);
}

#[test]
fn system_of_equations_cells() -> Result<()> {
    let expr = r#"<math><mtable columnalign="right left right center right">
      <mtr><mtd><mi>x</mi></mtd><mtd><mo>&#x2212;</mo></mtd><mtd><mn>3</mn><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>5</mn></mtd></mtr>
      <mtr><mtd><mn>2</mn><mi>x</mi></mtd><mtd><mo>+</mo></mtd><mtd><mi>y</mi></mtd><mtd><mo>=</mo></mtd><mtd><mn>1</mn></mtd></mtr>
    </mtable></math>"#;
    return assert_nav_sequence("hu", expr,
        &["ZoomIn", "ZoomIn", "ZoomIn", "MoveCellNext", "ReadCellCurrent", "MoveLineEnd", "MoveLineStart", "MoveCellDown",
          "MoveCellDown", "MoveCellUp", "MoveStart", "MoveEnd"],
        &["nagyítás; egyenlet 1; x mínusz 3 y, egyenlő 5", "nagyítás; x mínusz 3 y", "nagyítás; x",
          "nem tud jobbra mozogni; nincs következő oszlop", "az aktuális elem felolvasása; egyenlet 1, x", "ugrás a sor végére; 5",
          "ugrás a sor elejére; x mínusz 3 y", "ugrás lefelé; egyenlet 2; 2 x plusz y, egyenlő 1",
          "nem tud lefelé mozogni; nincs következő sor", "ugrás felfelé; egyenlet 1; x mínusz 3 y, egyenlő 5",
          "ugrás a matematikai blokk elejére; x mínusz 3 y", "ugrás a matematikai blokk végére; 1"]);
}

// Egy vezető vagy záró láthatatlan operátor (pl. egy átalakító által hozzáadott U+2063) nem mond semmit:
// a nagyítás vagy az elejére/végére ugrás a mellette lévő elemre lép, és a néma csomópontok sora nem állítja meg a navigációt.
fn assert_nav_sequence_mode_hu(mode: &str, mathml: &str, commands: &[&str], expected: &[&str]) -> Result<()> {
    // Az angol teszt közös init_nav-ja a szélen "…vége/kezdete" szöveget is mondatja, ezért itt AutoZoomOut = true kell.
    init_nav_with_auto_zoom_out(mathml, true)?;
    set_preference("NavMode", mode)?;
    // Nem állunk meg az első eltérésnél: minden lépés várt és kapott kimenetét összegyűjtjük, és Err-ként adjuk vissza
    // (a közös panic-kezelő a sima assert_eq! üzenetét elnyelheti, az Err viszont mindig megjelenik a hibalistában).
    let mut report = String::new();
    for (command, expected) in commands.iter().zip(expected) {
        match do_navigate_command(command) {
            Ok(speech) => {
                let actual = speech.trim_end_matches([' ', ',', ';']);
                if actual != *expected {
                    report.push_str(&format!("\n  [{mode}] {command}\n      várt:   {expected:?}\n      kapott: {actual:?}"));
                }
            }
            Err(e) => report.push_str(&format!("\n  [{mode}] {command}\n      hiba: {e}")),
        }
    }
    if report.is_empty() {
        return Ok(());
    }
    return Err(anyhow::anyhow!("navigációs eltérések:{report}"));
}

#[test]
fn leading_invisible_separator_navigation() -> Result<()> {
    let mathml = r#"<math><mo intent=":silent">&#x2063;</mo><mi>x</mi><mo>+</mo><mn>1</mn></math>"#;
    assert_nav_sequence_mode_hu("Enhanced", mathml,
        &["ZoomIn", "ZoomIn", "MoveNext", "MoveEnd", "MoveStart"],
        &["nagyítás; x plusz 1", "nagyítás; x", "ugrás jobbra; plusz", "ugrás a matematikai blokk végére; x plusz 1", "ugrás a matematikai blokk elejére; x plusz 1"])?;
    assert_nav_sequence_mode_hu("Simple", mathml,
        &["ZoomIn", "ZoomIn", "MoveNext", "MoveEnd", "MoveStart"],
        &["nagyítás; x", "teljesen ráközelített; x", "ugrás jobbra; plusz", "ugrás a matematikai blokk végére; 1", "ugrás a matematikai blokk elejére; x"])?;
    assert_nav_sequence_mode_hu("Character", mathml,
        &["ZoomIn", "ZoomIn", "MoveNext", "MoveEnd", "MoveStart"],
        &["nagyítás; x", "teljesen ráközelített; x", "ugrás jobbra; plusz", "ugrás a matematikai blokk végére; 1", "ugrás a matematikai blokk elejére; x"])?;
    return Ok(());
}

#[test]
fn trailing_invisible_separator_navigation() -> Result<()> {
    let mathml = r#"<math><mi>x</mi><mo>+</mo><mn>1</mn><mo intent=":silent">&#x2063;</mo></math>"#;
    assert_nav_sequence_mode_hu("Enhanced", mathml,
        &["ZoomInAll", "MoveEnd", "MovePrevious", "MoveStart"],
        &["teljes nagyítás; x", "ugrás a matematikai blokk végére; x plusz 1", "nem tud balra mozogni; matematikai blokk kezdete", "ugrás a matematikai blokk elejére; x plusz 1"])?;
    assert_nav_sequence_mode_hu("Simple", mathml,
        &["ZoomInAll", "MoveEnd", "MovePrevious", "MoveStart"],
        &["teljes nagyítás; x", "ugrás a matematikai blokk végére; 1", "ugrás balra; plusz", "ugrás a matematikai blokk elejére; x"])?;
    assert_nav_sequence_mode_hu("Character", mathml,
        &["ZoomInAll", "MoveEnd", "MovePrevious", "MoveStart"],
        &["teljes nagyítás; x", "ugrás a matematikai blokk végére; 1", "ugrás balra; plusz", "ugrás a matematikai blokk elejére; x"])?;
    return Ok(());
}

// A spanyol MathML-intent tesztekből: sok néma csomópont egymás után (Simple módban korábban
// "Navigation exceeded limit of number of times no speech generated" hibát adott).
// Semmi nem mond semmit (az intent="_-" elhagyja a 6-ost), így nincs mibe nagyítani vagy hová lépni.
#[test]
fn all_silent_navigation() -> Result<()> {
    let mathml = r#"<math><mi intent=":silent">D</mi><mo intent=":silent">(</mo><mrow intent="_-"><mn>6</mn></mrow><mo intent=":silent">)</mo></math>"#;
    for mode in ["Enhanced", "Simple"] {
        assert_nav_sequence_mode_hu(mode, mathml,
            &["ZoomIn", "MoveNext", "MovePrevious", "ZoomInAll", "MoveEnd"],
            &["teljesen ráközelített", "nem tud jobbra mozogni; matematikai blokk vége", "nem tud balra mozogni; matematikai blokk kezdete",
              "teljesen ráközelített", "ugrás a matematikai blokk végére"])?;
    }
    return Ok(());
}

#[test]
fn congruence_modulo_parts() -> Result<()> {
    // Az "a ≡ b (mod n)" két részből áll: a relációból és a "mod n"-ből (a modulust "mod"-dal mondjuk, nem önmagában)
    let expr = "<math><mn>5</mn><mi>x</mi><mo>+</mo><mn>1</mn><mo>≡</mo><mn>13</mn><mo>(</mo><mi>mod</mi><mn>26</mn><mo>)</mo></math>";
    return assert_nav_sequence("hu", expr,
        &["ZoomIn", "MoveNext", "ZoomIn", "MoveNext", "ZoomOut"],
        &["nagyítás; rész 1; 5 x plusz 1, kongruens 13", "ugrás jobbra; rész 2; mod 26",
          "nagyítás; mod", "ugrás jobbra; 26", "kicsinyítés; mod 26"]);
}

#[test]
fn placemarker_cleared_by_new_expression() -> Result<()> {
    assert_nav_sequence("hu", "<math><mi>x</mi><mo>+</mo><mi>y</mi></math>",
        &["ZoomIn", "SetPlacemarker0"], &["nagyítás; x", "helyjelző 0 beállítása; x"])?;
    return assert_nav_sequence("hu", "<math><mi>a</mi><mo>-</mo><mi>b</mi></math>",
        &["MoveTo0", "MoveNext"], &["ugrás a helyjelzőre 0", "nem tud jobbra mozogni; matematikai blokk vége"]);
}

// ---- Az angol tesztkészlet újabb navigációs tesztjei (honosítva): segédfüggvények ----

fn assert_endpoint_move(command: &str, id: &str, words: &[&str]) -> Result<()> {
    let speech = do_navigate_command(command)?;
    assert_eq!(get_navigation_mathml_id()?.0, id, "{command}: {speech}");
    for word in words {
        assert!(speech.contains(word), "{command}: expected {word:?} in {speech:?}");
    }
    return Ok(());
}

/// Run `test` and report an assert that fails in it (MathCAT's panic handler would otherwise hide it).
fn run_nav_test(test: impl FnOnce() -> Result<()>) -> Result<()> {
    init_panic_handler();
    return report_any_panic(std::panic::catch_unwind(std::panic::AssertUnwindSafe(test)));
}

/// Run `command` and check the speech and the navigation position (id and offset).
fn assert_nav_position(command: &str, speech: &str, id: &str, offset: usize) -> Result<()> {
    let heard = do_navigate_command(command)?;
    assert_eq!(speech, heard.trim_end_matches([' ', ',', ';']), "command '{command}'");
    assert_eq!(get_navigation_mathml_id()?, (id.to_string(), offset), "command '{command}': {heard}");
    return Ok(());
}

/// Set the navigation node to `id` and `offset`, and check the ids to highlight and the character to highlight.
fn assert_highlight(id: &str, offset: usize, highlight_ids: &[&str], character: usize) -> Result<()> {
    set_navigation_node(id, offset)?;
    let expected = (highlight_ids.iter().map(|id| id.to_string()).collect::<Vec<String>>(), character);
    assert_eq!(get_navigation_highlight_ids()?, expected, "navigation node '{id}' (offset {offset})");
    return Ok(());
}


#[test]
fn endpoint_reads_keep_position() -> Result<()> {
    let mathml = "<math id='root'><mn id='first'>7</mn><mo>+</mo><mfrac id='frac'>
        <mrow><mi id='x'>x</mi><mo id='plus'>+</mo><mi id='y'>y</mi></mrow>
        <mn id='den'>5</mn></mfrac><mo>+</mo><mi id='z'>z</mi></math>";
    init_nav(mathml)?;
    for mode in ["Enhanced", "Simple", "Character"] {
        set_preference("NavMode", mode)?;
        set_navigation_node("plus", 0)?;
        for (command, expected) in [
            ("ReadLineStart", "x"), ("ReadLineEnd", "y"),
            ("ReadStart", "7"), ("ReadEnd", "z"), ("ReadCurrent", "plusz"),
        ] {
            let speech = do_navigate_command(command)?;
            let position = get_navigation_mathml_id()?;
            anyhow::ensure!(speech.contains(expected) && position == ("plus".to_string(), 0),
                "{mode}/{command}: expected {expected:?}, heard {speech:?} at {position:?}");
            assert!(!speech.contains("ugrás a"), "{command}: {speech}");
        }
    }
    return Ok(());
}

#[test]
fn matrix_column_endpoints() -> Result<()> {
    let mathml = "<math><mo>[</mo><mtable>
        <mtr><mtd><mn id='a'>1</mn></mtd><mtd><mn id='b'>2</mn></mtd></mtr>
        <mtr><mtd><mn id='c'>3</mn></mtd><mtd><mn id='d'>4</mn></mtd></mtr>
        </mtable><mo>]</mo></math>";
    init_nav(mathml)?;
    for mode in ["Enhanced", "Simple", "Character"] {
        set_preference("NavMode", mode)?;
        set_navigation_node("b", 0)?;
        assert_endpoint_move("MoveColumnEnd", "d", &["4"])?;
        assert_endpoint_move("MoveColumnStart", "b", &["2"])?;
    }
    return Ok(());
}

#[test]
fn missing_column_endpoint() -> Result<()> {
    let mathml = "<math><mo>[</mo><mtable>
        <mtr><mtd><mn>1</mn></mtd><mtd><mn id='b'>2</mn></mtd></mtr>
        <mtr><mtd><mn>3</mn></mtd></mtr></mtable><mo>]</mo></math>";
    init_nav(mathml)?;
    set_navigation_node("b", 0)?;
    assert_endpoint_move("MoveColumnEnd", "b", &["semmi oszlop 2"])?;
    return Ok(());
}

#[test]
fn exit_and_unimplemented_read_to_key_are_safe() -> Result<()> {
    init_nav("<math id='root'><mi id='child'>x</mi></math>")?;
    set_navigation_node("child", 0)?;
    for key in [0x24, 0x23] {
        let error = do_navigate_keypress(key, true, true, false, false).unwrap_err();
        assert!(error.to_string().contains("ReadTo"), "{error}");
        assert_eq!(get_navigation_mathml_id()?, ("child".to_string(), 0));
    }
    do_navigate_command("SetPlacemarker1")?;
    assert_eq!(do_navigate_command("Exit")?, "");
    assert_eq!(get_navigation_mathml_id()?, ("root".to_string(), 0));
    do_navigate_command("MoveTo1")?;
    assert_eq!(get_navigation_mathml_id()?, ("child".to_string(), 0));
    set_navigation_node("child", 0)?;
    assert_eq!(do_navigate_keypress(0x1b, false, false, false, false)?, "");
    assert_eq!(get_navigation_mathml_id()?, ("root".to_string(), 0));
    return Ok(());
}

#[test]
fn endpoint_reads_from_a_digit() -> Result<()> {
    let mathml = "<math><mn>1234</mn><mo>+</mo><mn id='b'>5678</mn><mo>+</mo><mn>9012</mn></math>";
    init_nav(mathml)?;
    for mode in ["Enhanced", "Simple", "Character"] {
        set_preference("NavMode", mode)?;
        set_navigation_node("b", 0)?;
        do_navigate_command("ZoomIn")?;
        do_navigate_command("MoveNext")?;
        for (command, expected) in [
            ("ReadStart", "1234"), ("ReadEnd", "9012"), ("ReadLineStart", "1234"), ("ReadLineEnd", "9012"),
        ] {
            assert_eq!(do_navigate_command(command)?, expected, "{mode}/{command}");
            assert_eq!(get_navigation_mathml_id()?, ("b".to_string(), 2));
        }
        assert_endpoint_move("MoveLastLocation", "b", &["5"])?;
        assert_eq!(get_navigation_mathml_id()?.1, 1);
    }
    return Ok(());
}

#[test]
fn fraction_line_reads_from_a_digit() -> Result<()> {
    let mathml = "<math><mfrac><mrow><mn>1234</mn><mo>+</mo><mn id='b'>5678</mn><mo>+</mo><mn>9012</mn></mrow>
                  <mn>3</mn></mfrac></math>";
    init_nav(mathml)?;
    set_navigation_node("b", 2)?;
    assert_eq!(do_navigate_command("ReadLineStart")?, "1234");
    assert_eq!(do_navigate_command("ReadLineEnd")?, "9012");
    assert_eq!(get_navigation_mathml_id()?, ("b".to_string(), 2));
    return Ok(());
}

#[test]
fn column_jump_does_not_carry_character_offset() -> Result<()> {
    let mathml = "<math><mo>[</mo><mtable>
        <mtr><mtd><mn>11</mn></mtd><mtd><mn id='b'>1234</mn></mtd></mtr>
        <mtr><mtd><mn>55</mn></mtd><mtd><mn id='d'>79</mn></mtd></mtr>
        </mtable><mo>]</mo></math>";
    init_nav(mathml)?;
    for mode in ["Enhanced", "Simple", "Character"] {
        set_preference("NavMode", mode)?;
        set_navigation_node("b", 0)?;
        do_navigate_command("ZoomIn")?;
        do_navigate_command("MoveNext")?;
        do_navigate_command("MoveNext")?;
        assert_endpoint_move("MoveColumnEnd", "d", &["79"])?;
        assert_eq!(get_navigation_mathml_id()?.1, 0);
        assert_endpoint_move("ReadCurrent", "d", &["79"])?;
        assert_eq!(do_navigate_command("MoveLastLocation")?, "3", "{mode}");
        assert_eq!(get_navigation_mathml_id()?, ("b".to_string(), 3));
    }
    return Ok(());
}

#[test]
fn mixed_labeled_column_endpoints() -> Result<()> {
    let mathml = "<math><mtable>
        <mtr><mtd><mn>11</mn></mtd><mtd><mn id='b'>12</mn></mtd></mtr>
        <mlabeledtr><mtd><mtext id='label'>label</mtext></mtd><mtd><mn>21</mn></mtd><mtd><mn id='d'>22</mn></mtd></mlabeledtr>
        </mtable></math>";
    init_nav(mathml)?;
    for mode in ["Enhanced", "Simple", "Character"] {
        set_preference("NavMode", mode)?;
        set_navigation_node("b", 0)?;
        assert_endpoint_move("MoveColumnEnd", "d", &["oszlop 2", "22"])?;
        assert_endpoint_move("MoveColumnStart", "b", &["oszlop 2", "12"])?;
        assert_endpoint_move("MoveCellDown", "d", &["oszlop 2", "22"])?;
        assert_endpoint_move("MoveCellUp", "b", &["oszlop 2", "12"])?;
        set_navigation_node("label", 0)?;
        let speech = do_navigate_command("MoveColumnStart")?;
        assert!(speech.contains("semmi") && !speech.contains("oszlop 0"), "{mode}: {speech}");
        assert_eq!(get_navigation_mathml_id()?, ("label".to_string(), 0));
    }
    return Ok(());
}

#[test]
fn intent_made_node_has_source_id() -> Result<()> {
    return run_nav_test(|| {
        init_nav("<math id='m'><msubsup id='s'><mi id='v'>v</mi><mn id='zero'>0</mn><mi id='x'>x</mi></msubsup></math>")?;
        set_preference("BrailleCode", "Nemeth")?;
        assert_nav_position("ZoomIn", "nagyítás; alap; v alsó index 0", "s", 1)?;
        assert_eq!(get_navigation_braille()?, "⠧⠴⠘⠭");
        assert_eq!(get_braille_position()?, (0, 4));
        // the MathML for it is the intent node: there isn't any in the MathML
        let (nav_mathml, _) = get_navigation_mathml()?;
        assert!(nav_mathml.contains("indexed-by") && nav_mathml.contains("data-id-offset='1'"), "{nav_mathml}");
        assert_nav_position("SetPlacemarker1", "helyjelző 1 beállítása; v alsó index 0", "s", 1)?;
        assert_nav_position("MoveNext", "ugrás jobbra; kitevő; x", "x", 0)?;
        assert_nav_position("MoveTo1", "ugrás a helyjelzőre 1; v alsó index 0", "s", 1)?;
        assert_nav_position("ZoomOut", "kicsinyítés; alap elhagyása; v alsó index 0, a(z) x-edik hatványon", "s", 0)?;
        return Ok(());
    });
}

#[test]
fn intent_made_node_mathml_has_no_duplicate_ids() -> Result<()> {
    return run_nav_test(|| {
        init_nav("<math id='m'><msup id='s' intent='f(g(h($a)))'><mi id='a' arg='a'>a</mi><mn id='t'>2</mn></msup></math>")?;
        assert_nav_position("ZoomIn", "nagyítás; f; g h a", "s", 1)?;
        let (nav_mathml, offset) = get_navigation_mathml()?;
        assert_eq!(offset, 1);
        let ids: Vec<&str> = nav_mathml.split(" id='").skip(1).map(|rest| rest.split('\'').next().unwrap()).collect();
        assert_eq!(ids, ["s", "a"], "{nav_mathml}");
        assert!(nav_mathml.contains("<g id='s'") && nav_mathml.contains("data-id-offset='1'") &&
                !nav_mathml.contains("data-id-offset='2'"), "{nav_mathml}");
        // h(a) by itself keeps its id and offset
        assert_nav_position("ZoomIn", "nagyítás; g; h a", "s", 2)?;
        let (nav_mathml, offset) = get_navigation_mathml()?;
        assert_eq!(offset, 2);
        assert!(nav_mathml.contains("<h id='s'") && nav_mathml.contains("data-id-offset='2'"), "{nav_mathml}");
        return Ok(());
    });
}

#[test]
fn highlight_mathml_element() -> Result<()> {
    return run_nav_test(|| {
        init_nav("<math id='m'><mn id='n'>1234</mn><mo id='plus'>+</mo><mi id='x'>x</mi></math>")?;
        assert_eq!(get_navigation_highlight_ids()?, (vec!["m".to_string()], 0));
        assert_highlight("plus", 0, &["plus"], 0)?;
        assert_highlight("n", 0, &["n"], 0)?;
        assert_highlight("n", 3, &["n"], 3)?;
        return Ok(());
    });
}

#[test]
fn highlight_intent_made_node() -> Result<()> {
    return run_nav_test(|| {
        init_nav("<math id='m'><msubsup id='s'><mi id='v'>v</mi><mn id='zero'>0</mn><mi id='x'>x</mi></msubsup></math>")?;
        assert_highlight("s", 1, &["v", "zero"], 0)?;
        assert_highlight("s", 0, &["s"], 0)?;
        // the msubsup isn't a leaf, and intent didn't make a node with offset 9
        assert!(set_navigation_node("s", 9).is_err());
        return Ok(());
    });
}

#[test]
fn highlight_intent_made_nodes_and_literals() -> Result<()> {
    return run_nav_test(|| {
        init_nav("<math id='m'><msup id='s' intent='f(g(h($a), 123), first)'><mi id='a' arg='a'>a</mi><mn id='t'>2</mn></msup></math>")?;
        assert_highlight("s", 1, &["a"], 0)?;
        assert_highlight("s", 2, &["a"], 0)?;
        assert_highlight("s", 3, &["s"], 0)?;
        assert_highlight("s", 4, &["s"], 0)?;
        return Ok(());
    });
}

#[test]
fn highlight_reordered_and_copied_arguments() -> Result<()> {
    return run_nav_test(|| {
        init_nav("<math id='m'><msup id='s' intent='f($a, g($b, $a))'><mi id='a' arg='a'>a</mi><mi id='b' arg='b'>b</mi></msup></math>")?;
        assert_highlight("s", 1, &["a", "b"], 0)?;
        return Ok(());
    });
}

#[test]
fn intent_made_leaf_has_source_id() -> Result<()> {
    return run_nav_test(|| {
        init_nav("<math id='m'><mi id='f' intent='foo(first, second)'>f</mi></math>")?;
        assert_nav_position("ZoomIn", "nagyítás; rész 1; first", "f", 1)?;
        assert_nav_position("ZoomIn", "teljesen ráközelített; first", "f", 1)?;
        assert_nav_position("MoveNext", "ugrás jobbra; rész 2; second", "f", 2)?;
        assert_nav_position("ZoomOut", "kicsinyítés; rész 2 elhagyása; foo first vessző, second", "f", 0)?;
        assert_nav_position("ZoomIn", "nagyítás; rész 1; first", "f", 1)?;
        // a toggle doesn't move (the position is kept until the next move), but the speech is for the MathML element
        assert_nav_position("ToggleZoomLockUp", "karakter mód; f", "f", 1)?;
        assert_nav_position("MoveNext", "nem tud jobbra mozogni; matematikai blokk vége", "f", 0)?;
        return Ok(());
    });
}

#[test]
fn prefix_sign_is_reachable() -> Result<()> {
    return run_nav_test(|| {
        init_nav("<math id='m'><mrow id='neg'><mo id='minus'>-</mo><mn id='n'>13</mn></mrow></math>")?;
        set_preference("BrailleCode", "Nemeth")?;
        assert_nav_position("ZoomIn", "nagyítás; negatív", "minus", 0)?;
        assert_eq!(get_navigation_braille()?, "⠤");
        assert_nav_position("MoveNext", "ugrás jobbra; 13", "n", 0)?;
        assert_nav_position("MovePrevious", "ugrás balra; negatív", "minus", 0)?;
        assert_nav_position("ZoomOut", "kicsinyítés; negatív 13", "neg", 0)?;

        init_nav("<math id='m'><mrow id='plus'><mo id='p'>+</mo><mi id='x'>x</mi></mrow><mo id='eq'>=</mo><mn id='one'>1</mn></math>")?;
        assert_nav_position("ZoomIn", "nagyítás; pozitív x", "plus", 0)?;
        assert_nav_position("ZoomIn", "nagyítás; pozitív", "p", 0)?;
        assert_nav_position("MoveNext", "ugrás jobbra; x", "x", 0)?;
        return Ok(());
    });
}

#[test]
fn repeated_intent_argument_reads_whole_leaf() -> Result<()> {
    init_nav("<math><mrow intent='f($a,$a,$a,$a,$a)'><mn arg='a' id='n'>123</mn></mrow></math>")?;
    set_preference("NavMode", "Enhanced")?;
    do_navigate_command("ZoomInAll")?;
    for offset in 1..=4 {
        let speech = do_navigate_command("MoveNext")?;
        assert_eq!(get_navigation_mathml_id()?, ("n".to_string(), offset));
        assert!(speech.ends_with("123"), "offset {offset}: '{speech}'");
        assert!(do_navigate_command("ReadCurrent")?.ends_with("123"), "ReadCurrent, offset {offset}");
        assert!(do_navigate_command("DescribeCurrent")?.ends_with("123"), "DescribeCurrent, offset {offset}");
    }
    return Ok(());
}

#[test]
fn invalid_intent_reads_no_character() -> Result<()> {
    init_nav("<math><mi intent='$'>sin</mi></math>")?;
    set_preference("NavMode", "Enhanced")?;
    for command in ["ZoomIn", "MoveNext", "ReadCurrent", "MovePrevious"] {
        let speech = do_navigate_command(command)?;
        assert!(!speech.contains('\0'), "{command}: {speech:?}");
        assert!(!speech.ends_with("; s") && !speech.ends_with("; n"), "{command}: {speech:?}");
    }
    return Ok(());
}

#[test]
fn offset_past_end_reads_leaf() -> Result<()> {
    init_nav("<math><mi>x</mi><mo>+</mo><mn id='n'>123</mn></math>")?;
    set_preference("NavVerbosity", "Medium")?;
    for (offset, speech) in [(0, "123"), (1, "1"), (3, "3"), (4, "123"), (100, "123")] {
        set_navigation_node("n", offset)?;
        assert_eq!(do_navigate_command("ReadCurrent")?, speech, "offset {offset}");
    }
    return Ok(());
}
