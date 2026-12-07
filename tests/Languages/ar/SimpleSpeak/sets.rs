//! Arabic (ar): SimpleSpeak sets and intervals.
//! AI-generated (Claude) for the initial Arabic seed -- see tests/Languages/ar.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: Set-builder notation is 'مجموعة كل … بحيث …'.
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
    return test("ar", "SimpleSpeak", expr, "مجموعة كل إكس بحيث إكس أكبر من 0");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: '∅' is 'المجموعة الخالية'.
#[test]
fn empty_set() -> Result<()> {
    let expr = r#"
        <math>
            <mo>{</mo>
            <mo>}</mo>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "المجموعة الخالية");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: '∪' is 'اتحاد' and '⊆' is 'مجموعة جزئية من أو تساوي'.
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
    return test("ar", "SimpleSpeak", expr, "إيه كبير اتحاد بي كبير; مجموعة جزئية من أو تساوي; سي كبير");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: An interval names its kind as an adjective after 'الفترة': '[0, 1)' is 'الفترة المغلقة المفتوحة'.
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
    return test("ar", "SimpleSpeak", expr, "الفترة المغلقة المفتوحة من 0 إلى 1");
}
