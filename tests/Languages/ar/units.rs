//! Arabic (ar): Units: SI prefixes and rates.
//! AI-generated (Claude) for the initial Arabic seed -- see tests/Languages/ar.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: An SI prefix is joined to the unit with no hyphen: 'كيلوغرام'. Units are always singular in this seed.
#[test]
fn unit_with_si_prefix() -> Result<()> {
    let expr = r#"
        <math>
            <mn>3</mn>
            <mi intent=":unit">kg</mi>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "3 كيلوغرام");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A unit divided by a unit uses 'لكل' (per): 'متر لكل ثانية'.
#[test]
fn unit_rate() -> Result<()> {
    let expr = r#"
        <math>
            <mn>5</mn>
            <mi intent=":unit">m</mi>
            <mo>/</mo>
            <mi intent=":unit">s</mi>
        </math>
    "#;
    return test("ar", "SimpleSpeak", expr, "5, متر لكل ثانية");
}
