//! Tamil (ta): geometry symbols.
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: An angle named by three points.
#[test]
fn angle() -> Result<()> {
    let expr = r#"
        <math>
            <mo>∠</mo>
            <mi>A</mi>
            <mi>B</mi>
            <mi>C</mi>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "கோணம்; பெரிய ஏ, பெரிய பீ, பெரிய சீ");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: An angle in degrees.
#[test]
fn degrees() -> Result<()> {
    let expr = r#"
        <math>
            <mn>90</mn>
            <mo>°</mo>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "90 பாகை");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: Two perpendicular lines.
#[test]
fn perpendicular() -> Result<()> {
    let expr = r#"
        <math>
            <mi>l</mi>
            <mo>⊥</mo>
            <mi>m</mi>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "எல், செங்குத்து, எம்");
}
