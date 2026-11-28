//! Persian (fa): Units: SI prefixes and rates.
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: SI prefix and unit are joined with ZWNJ and stay singular after a number.
#[test]
fn unit_with_si_prefix() -> Result<()> {
    let expr = r#"
        <math>
            <mn>3</mn>
            <mi intent=":unit">kg</mi>
        </math>
    "#;
    return test("fa", "SimpleSpeak", expr, "3 کیلو‌گرم");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: A unit ratio uses 'بر' (per) and the units stay singular.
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
    return test("fa", "SimpleSpeak", expr, "5, متر بر ثانیه");
}
