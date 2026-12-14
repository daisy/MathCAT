//! Telugu (te): ClearSpeak sets.
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed -- see tests/Languages/te.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
/// Purpose: ClearSpeak: membership in a set.
#[test]
fn element_of() -> Result<()> {
    let expr = r#"
        <math>
            <mi>x</mi>
            <mo>∈</mo>
            <mi>A</mi>
        </math>
    "#;
    return test("te", "ClearSpeak", expr, "ఎక్స్ మూలకం, పెద్ద ఏ");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
/// Delete this disclaimer after review.
/// Purpose: ClearSpeak: a set written with a condition.
#[test]
fn set_builder() -> Result<()> {
    let expr = r#"
        <math>
            <mrow>
                <mo>{</mo>
                <mrow>
                    <mi>x</mi>
                    <mo>|</mo>
                    <mi>x</mi>
                    <mo>&gt;</mo>
                    <mn>0</mn>
                </mrow>
                <mo>}</mo>
            </mrow>
        </math>
    "#;
    return test("te", "ClearSpeak", expr, "సమితి అన్ని ఎక్స్ ఇక్కడ ఎక్స్, పెద్దది 0");
}
