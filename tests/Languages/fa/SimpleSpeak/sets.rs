//! Persian (fa): SimpleSpeak sets and intervals.
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: Set-builder notation: 'مجموعه همه ... به طوری که ...'.
#[test]
fn set_builder() -> Result<()> {
    let expr = r#"
        <math>
            <mo>{</mo>
            <mi>x</mi>
            <mo>|</mo>
            <mi>x</mi>
            <mo>&gt;</mo>
            <mn>0</mn>
            <mo>}</mo>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "مجموعه همه ایکس به طوری که ایکس بزرگ‌تر از 0");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: Empty braces are 'مجموعه تهی'.
#[test]
fn empty_set() -> Result<()> {
    let expr = r#"
        <math>
            <mo>{</mo>
            <mo>}</mo>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "مجموعه تهی");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: '∪' is 'اجتماع' and '⊆' is 'زیرمجموعه یا مساوی'.
#[test]
fn union_and_subset() -> Result<()> {
    let expr = r#"
        <math>
            <mi>A</mi>
            <mo>∪</mo>
            <mi>B</mi>
            <mo>⊆</mo>
            <mi>C</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "اِی بزرگ اجتماع بی بزرگ; زیرمجموعه یا مساوی, سی بزرگ");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: SimpleSpeak intervals use the Persian interval name and 'از ... تا ...'.
#[test]
fn interval_simple_speak() -> Result<()> {
    let expr = r#"
        <math>
            <mo>[</mo>
            <mn>0</mn>
            <mo>,</mo>
            <mn>1</mn>
            <mo>)</mo>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "بازه بسته باز از 0 تا 1");
}
