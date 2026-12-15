//! Telugu (te): SimpleSpeak roots.
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed -- see tests/Languages/te.rs.

use crate::common::*;
use anyhow::Result;

/// Purpose: The square root of a number.
#[test]
fn square_root_number() -> Result<()> {
    let expr = r#"
        <math>
            <msqrt>
                <mn>2</mn>
            </msqrt>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "వర్గమూలం 2");
}

/// Purpose: The square root of a letter.
#[test]
fn square_root_letter() -> Result<()> {
    let expr = r#"
        <math>
            <msqrt>
                <mi>x</mi>
            </msqrt>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "వర్గమూలం ఎక్స్");
}

/// Purpose: The square root of a sum needs an end word.
#[test]
fn square_root_sum() -> Result<()> {
    let expr = r#"
        <math>
            <msqrt>
                <mrow>
                    <msup>
                        <mi>x</mi>
                        <mn>2</mn>
                    </msup>
                    <mo>+</mo>
                    <mn>1</mn>
                </mrow>
            </msqrt>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "వర్గమూలం ఎక్స్ వర్గం, కూడిక 1, మూలం ముగింపు");
}

/// Purpose: The cube root.
#[test]
fn cube_root() -> Result<()> {
    let expr = r#"
        <math>
            <mroot>
                <mn>8</mn>
                <mn>3</mn>
            </mroot>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "ఘనమూలం 8");
}

/// Purpose: A root with index 4.
#[test]
fn fourth_root() -> Result<()> {
    let expr = r#"
        <math>
            <mroot>
                <mi>x</mi>
                <mn>4</mn>
            </mroot>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "నాలుగవ మూలం ఎక్స్");
}

/// Purpose: A root with a letter as index.
#[test]
fn nth_root() -> Result<()> {
    let expr = r#"
        <math>
            <mroot>
                <mi>x</mi>
                <mi>n</mi>
            </mroot>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "ఎన్ వ మూలం ఎక్స్");
}
