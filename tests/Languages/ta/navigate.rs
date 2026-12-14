//! Tamil (ta): navigation speech (zoom and move between parts).
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: Zooming into a fraction names the numerator and the denominator.
#[test]
fn fraction_parts() -> Result<()> {
    let expr = r#"
        <math>
            <mfrac>
                <mrow>
                    <mi>a</mi>
                    <mo>+</mo>
                    <mi>b</mi>
                </mrow>
                <mrow>
                    <mi>c</mi>
                    <mo>-</mo>
                    <mn>1</mn>
                </mrow>
            </mfrac>
        </math>
    "#;
    return assert_nav_sequence("ta", expr, &["ZoomIn", "MoveNext", "ZoomOut"], &[
        "உள்ளே; தொகுதி உள்ளே; ஏ கூட்டல், பீ",
        "வலப்புறம்; பகுதி உள்ளே; சீ கழித்தல் 1",
        "வெளியே; பகுதி இலிருந்து வெளியே; பின்னம், சீ கழித்தல் 1 இல், ஏ கூட்டல், பீ, பின்னம் முடிவு",
    ]);
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: Zooming into a root with an index names its parts.
#[test]
fn root_parts() -> Result<()> {
    let expr = r#"
        <math>
            <mroot>
                <mrow>
                    <mi>x</mi>
                    <mo>+</mo>
                    <mn>1</mn>
                </mrow>
                <mn>3</mn>
            </mroot>
        </math>
    "#;
    return assert_nav_sequence("ta", expr, &["ZoomIn", "MoveNext", "ZoomOut"], &[
        "உள்ளே; மூலம் உள்ளே; எக்ஸ், கூட்டல் 1",
        "வலப்புறம்; மூலச் சுட்டு உள்ளே; 3",
        "வெளியே; மூலச் சுட்டு இலிருந்து வெளியே; கனமூலம் எக்ஸ், கூட்டல் 1, மூலம் முடிவு",
    ]);
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: Zooming into a power names the base and the exponent.
#[test]
fn power_parts() -> Result<()> {
    let expr = r#"
        <math>
            <msup>
                <mi>x</mi>
                <mrow>
                    <mi>n</mi>
                    <mo>+</mo>
                    <mn>1</mn>
                </mrow>
            </msup>
        </math>
    "#;
    return assert_nav_sequence("ta", expr, &["ZoomIn", "MoveNext", "ZoomOut"], &[
        "உள்ளே; அடிமானம் உள்ளே; எக்ஸ்",
        "வலப்புறம்; அடுக்குக்குறி உள்ளே; என் கூட்டல் 1",
        "வெளியே; அடுக்குக்குறி இலிருந்து வெளியே; எக்ஸ் இன் அடுக்கு என் கூட்டல் 1, அடுக்கு முடிவு",
    ]);
}
