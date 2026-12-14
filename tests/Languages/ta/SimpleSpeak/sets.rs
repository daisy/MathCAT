//! Tamil (ta): SimpleSpeak sets.
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: Membership in a set.
#[test]
fn element_of() -> Result<()> {
    let expr = r#"
        <math>
            <mi>x</mi>
            <mo>∈</mo>
            <mi>A</mi>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "எக்ஸ், உறுப்பு, பெரிய ஏ");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: Non-membership in a set.
#[test]
fn not_element_of() -> Result<()> {
    let expr = r#"
        <math>
            <mi>x</mi>
            <mo>∉</mo>
            <mi>B</mi>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "எக்ஸ், உறுப்பு அல்ல, பெரிய பீ");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A subset relation.
#[test]
fn subset() -> Result<()> {
    let expr = r#"
        <math>
            <mi>A</mi>
            <mo>⊆</mo>
            <mi>B</mi>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "பெரிய ஏ, உட்கணம் அல்லது சமம்; பெரிய பீ");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: Union and intersection.
#[test]
fn union_and_intersection() -> Result<()> {
    let expr = r#"
        <math>
            <mi>A</mi>
            <mo>∪</mo>
            <mi>B</mi>
            <mo>∩</mo>
            <mi>C</mi>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "பெரிய ஏ, சேர்ப்பு; பெரிய பீ, வெட்டு, பெரிய சீ");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A set written as a list.
#[test]
fn set_of_numbers() -> Result<()> {
    let expr = r#"
        <math>
            <mrow>
                <mo>{</mo>
                <mrow>
                    <mn>1</mn>
                    <mo>,</mo>
                    <mn>2</mn>
                    <mo>,</mo>
                    <mn>3</mn>
                </mrow>
                <mo>}</mo>
            </mrow>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "கணம் 1 காற்புள்ளி, 2 காற்புள்ளி, 3");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: The empty set.
#[test]
fn empty_set() -> Result<()> {
    let expr = r#"
        <math>
            <mi>A</mi>
            <mo>=</mo>
            <mi>∅</mi>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "பெரிய ஏ, சமம், வெற்றுக் கணம்");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A letter in the real numbers.
#[test]
fn element_of_reals() -> Result<()> {
    let expr = r#"
        <math>
            <mi>x</mi>
            <mo>∈</mo>
            <mi>ℝ</mi>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "எக்ஸ், உறுப்பு, மெய்யெண்கள்");
}
