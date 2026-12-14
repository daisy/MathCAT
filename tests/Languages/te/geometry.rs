//! Telugu (te): geometry symbols.
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed -- see tests/Languages/te.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "కోణం; పెద్ద ఏ, పెద్ద బీ, పెద్ద సీ");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "90 డిగ్రీలు");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "ఎల్ లంబం ఎమ్");
}
