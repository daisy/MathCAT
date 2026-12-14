//! Tamil (ta): units.
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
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
    return test("ta", "SimpleSpeak", expr, "5, கிலோமீட்டர்");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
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
    return test("ta", "SimpleSpeak", expr, "10 வினாடி");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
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
    return test("ta", "SimpleSpeak", expr, "3, மீட்டர், ஒவ்வொரு, வினாடி");
}
