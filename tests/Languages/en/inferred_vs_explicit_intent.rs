//! An intent that MathCAT infers should be spoken and navigated exactly as the same intent written in an `intent` attribute.
//!
//! Each test gives the same expression twice: once with no `intent` (the Intent rules infer it) and once with the
//! intent that is inferred written out. Both must give the same speech (ClearSpeak and SimpleSpeak) and the same
//! navigation (Enhanced and Simple modes): the speech of each command of a walk and the id and offset it lands on.
//! The matching elements have the same ids, so the ids can be compared (except where noted).
//! A phrase from the speech is also checked, so a test fails if the intent stops being inferred.

use crate::common::*;
use anyhow::Result;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// A walk that zooms in and out and moves both ways, at each level.
const NAV_WALK: &[&str] = &[
    "ZoomIn", "MoveNext", "MoveNext", "MoveNext", "MoveNext", "ZoomOutAll",
    "ZoomInAll", "MoveNext", "MoveNext", "MoveNext", "MoveNext", "MovePrevious", "MovePrevious",
    "ZoomOut", "ZoomOut", "ZoomOut",
];

/// The speech of `mathml` followed by, for each command of `NAV_WALK`, its speech and where it lands.
/// The landing place is left out if `compare_ids` is false.
fn speech_and_navigation(mathml: &str, style: &str, nav_mode: &str, compare_ids: bool) -> Result<Vec<String>> {
    set_rules_dir(abs_rules_dir_path())?;
    set_navigation_test_preferences("en", nav_mode, false)?;
    set_preference("SpeechStyle", style)?;
    set_mathml(mathml)?;
    let mut result = vec![format!("speech: {}", get_spoken_text()?)];
    for command in NAV_WALK {
        let speech = do_navigate_command(command)?;
        if compare_ids {
            let (id, offset) = get_navigation_mathml_id()?;
            result.push(format!("{command} -> {id}+{offset}: {speech}"));
        } else {
            result.push(format!("{command}: {speech}"));
        }
    }
    return Ok(result);
}

/// Check that `inferred` and `explicit` are spoken and navigated the same, and that the speech contains `phrase`.
fn assert_same_as_explicit(inferred: &str, explicit: &str, phrase: &str, compare_ids: bool) -> Result<()> {
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        for style in ["ClearSpeak", "SimpleSpeak"] {
            for nav_mode in ["Enhanced", "Simple"] {
                let from_inferred = speech_and_navigation(inferred, style, nav_mode, compare_ids)?;
                let from_explicit = speech_and_navigation(explicit, style, nav_mode, compare_ids)?;
                assert!(from_inferred[0].contains(phrase), "{style}: '{phrase}' is not in the {}", from_inferred[0]);
                for (inferred_line, explicit_line) in from_inferred.iter().zip(&from_explicit) {
                    assert_eq!(inferred_line, explicit_line, "{style}/{nav_mode}: inferred (left) and explicit (right) intent differ");
                }
            }
        }
        return Ok(());
    }));
    return report_any_panic(result);
}

#[test]
fn power() -> Result<()> {
    let inferred = "<math id='m'><msup id='s'><mi id='x'>x</mi><mn id='t'>2</mn></msup></math>";
    let explicit = "<math id='m'><msup id='s' intent='power($b,$e)'><mi id='x' arg='b'>x</mi><mn id='t' arg='e'>2</mn></msup></math>";
    return assert_same_as_explicit(inferred, explicit, "squared", true);
}

#[test]
fn negative() -> Result<()> {
    // the inferred intent drops the "−": navigation can still stop on it
    let inferred = "<math id='m'><mrow id='r'><mo id='o'>−</mo><mn id='n'>13</mn></mrow></math>";
    let explicit = "<math id='m'><mrow id='r' intent='minus:prefix($n)'><mo id='o'>−</mo><mn id='n' arg='n'>13</mn></mrow></math>";
    return assert_same_as_explicit(inferred, explicit, "negative 13", true);
}

#[test]
fn negative_in_sum() -> Result<()> {
    let inferred = "<math id='m'><mrow id='s'><mi id='a'>a</mi><mo id='p'>+</mo>\
                      <mrow id='r'><mo id='o'>−</mo><mn id='n'>13</mn></mrow></mrow></math>";
    let explicit = "<math id='m'><mrow id='s'><mi id='a'>a</mi><mo id='p'>+</mo>\
                      <mrow id='r' intent='minus:prefix($n)'><mo id='o'>−</mo><mn id='n' arg='n'>13</mn></mrow></mrow></math>";
    return assert_same_as_explicit(inferred, explicit, "negative 13", true);
}

#[test]
fn absolute_value() -> Result<()> {
    let inferred = "<math id='m'><mrow id='r'><mo id='l'>|</mo><mi id='x'>x</mi><mo id='rr'>|</mo></mrow></math>";
    let explicit = "<math id='m'><mrow id='r' intent='absolute-value:function($x)'>\
                      <mo id='l'>|</mo><mi id='x' arg='x'>x</mi><mo id='rr'>|</mo></mrow></math>";
    return assert_same_as_explicit(inferred, explicit, "absolute value", true);
}

#[test]
fn absolute_value_in_sum() -> Result<()> {
    let inferred = "<math id='m'><mrow id='s'><mn id='one'>1</mn><mo id='p'>+</mo>\
                      <mrow id='r'><mo id='l'>|</mo><mi id='x'>x</mi><mo id='rr'>|</mo></mrow></mrow></math>";
    let explicit = "<math id='m'><mrow id='s'><mn id='one'>1</mn><mo id='p'>+</mo>\
                      <mrow id='r' intent='absolute-value:function($x)'><mo id='l'>|</mo><mi id='x' arg='x'>x</mi><mo id='rr'>|</mo></mrow></mrow></math>";
    return assert_same_as_explicit(inferred, explicit, "absolute value", true);
}

#[test]
fn power_of_indexed_by() -> Result<()> {
    // intent makes a node that is not in the MathML (v₀): it has the msubsup's id and an offset
    let inferred = "<math id='m'><msubsup id='s'><mi id='v'>v</mi><mn id='z'>0</mn><mn id='t'>2</mn></msubsup></math>";
    let explicit = "<math id='m'><msubsup id='s' intent='power(indexed-by:infix($v,$z),$t)'>\
                      <mi id='v' arg='v'>v</mi><mn id='z' arg='z'>0</mn><mn id='t' arg='t'>2</mn></msubsup></math>";
    return assert_same_as_explicit(inferred, explicit, "squared", true);
}

#[test]
fn matrix() -> Result<()> {
    // the inferred matrix replaces the parentheses: `$t` does that for the explicit intent
    let inferred = "<math id='m'><mrow id='r'><mo id='lp'>(</mo><mtable id='t'>\
                      <mtr id='r1'><mtd id='c11'><mi id='a'>a</mi></mtd><mtd id='c12'><mi id='b'>b</mi></mtd></mtr>\
                      <mtr id='r2'><mtd id='c21'><mi id='c'>c</mi></mtd><mtd id='c22'><mi id='d'>d</mi></mtd></mtr>\
                    </mtable><mo id='rp'>)</mo></mrow></math>";
    let explicit = "<math id='m'><mrow id='r' intent='$t'><mo id='lp'>(</mo><mtable id='t' arg='t' intent=':matrix'>\
                      <mtr id='r1'><mtd id='c11'><mi id='a'>a</mi></mtd><mtd id='c12'><mi id='b'>b</mi></mtd></mtr>\
                      <mtr id='r2'><mtd id='c21'><mi id='c'>c</mi></mtd><mtd id='c22'><mi id='d'>d</mi></mtd></mtr>\
                    </mtable><mo id='rp'>)</mo></mrow></math>";
    return assert_same_as_explicit(inferred, explicit, "2 by 2 matrix", true);
}

#[test]
fn modulo() -> Result<()> {
    // The arguments of an explicit intent must be elements, so the explicit version groups "a ≡ b" and "mod n" in mrows.
    // The inferred version makes those nodes, so their ids differ: only the speech is compared.
    let inferred = "<math id='m'><mrow id='r'><mi id='a'>a</mi><mo id='e'>≡</mo><mi id='b'>b</mi>\
                      <mrow id='q'><mo id='lp'>(</mo><mi id='md'>mod</mi><mi id='n'>n</mi><mo id='rp'>)</mo></mrow></mrow></math>";
    let explicit = "<math id='m'><mrow id='r' intent='modulo:infix($rel,$mn)'>\
                      <mrow id='rel' arg='rel'><mi id='a'>a</mi><mo id='e'>≡</mo><mi id='b'>b</mi></mrow>\
                      <mrow id='q'><mo id='lp'>(</mo><mrow id='mn' arg='mn'><mo id='md'>mod</mo><mi id='n'>n</mi></mrow><mo id='rp'>)</mo></mrow>\
                    </mrow></math>";
    return assert_same_as_explicit(inferred, explicit, "congruent to b, modulo n", false);
}
