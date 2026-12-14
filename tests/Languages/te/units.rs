//! Telugu (te): units.
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed -- see tests/Languages/te.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
/// Purpose: A number with a unit with an SI prefix.
#[test]
fn kilometres() -> Result<()> {
    let expr = r#"
        <math>
            <mn>5</mn>
            <mi intent=':unit'>km</mi>
        </math>
    "#;
    return test("te", "SimpleSpeak", expr, "5, కిలోమీటర్లు");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
/// Purpose: A number with a unit.
#[test]
fn seconds() -> Result<()> {
    let expr = r#"
        <math>
            <mn>10</mn>
            <mi intent=':unit'>s</mi>
        </math>
    "#;
    return test("te", "SimpleSpeak", expr, "10 సెకన్లు");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
/// Purpose: A rate: unit per unit.
#[test]
fn metres_per_second() -> Result<()> {
    let expr = r#"
        <math>
            <mn>3</mn>
            <mi intent=':unit'>m</mi>
            <mo>/</mo>
            <mi intent=':unit'>s</mi>
        </math>
    "#;
    return test("te", "SimpleSpeak", expr, "3, మీటర్లు, ప్రతి సెకను");
}
