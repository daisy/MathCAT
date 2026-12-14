//! Telugu (te): navigation speech (zoom and move between parts).
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed -- see tests/Languages/te.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return assert_nav_sequence("te", expr, &["ZoomIn", "MoveNext", "ZoomOut"], &[
        "లోపలికి; లవంలో; ఏ కూడిక బీ",
        "కుడివైపుకు; హారంలో; సీ తీసివేత 1",
        "బయటికి; హారం నుండి బయటికి; భిన్నం, సీ తీసివేత 1 లో, ఏ కూడిక బీ, భిన్నం ముగింపు",
    ]);
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return assert_nav_sequence("te", expr, &["ZoomIn", "MoveNext", "ZoomOut"], &[
        "లోపలికి; మూలంలో; ఎక్స్ కూడిక 1",
        "కుడివైపుకు; మూల సూచికలో; 3",
        "బయటికి; మూల సూచిక నుండి బయటికి; ఘనమూలం ఎక్స్ కూడిక 1, మూలం ముగింపు",
    ]);
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return assert_nav_sequence("te", expr, &["ZoomIn", "MoveNext", "ZoomOut"], &[
        "లోపలికి; ఆధారంలో; ఎక్స్",
        "కుడివైపుకు; ఘాతాంకంలో; ఎన్ కూడిక 1",
        "బయటికి; ఘాతాంకం నుండి బయటికి; ఎక్స్ యొక్క ఘాతం ఎన్ కూడిక 1, ఘాతం ముగింపు",
    ]);
}
