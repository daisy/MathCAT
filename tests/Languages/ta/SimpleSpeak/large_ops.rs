//! Tamil (ta): SimpleSpeak sums, products, integrals and limits.
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A sum with lower and upper limits.
#[test]
fn sum_with_limits() -> Result<()> {
    let expr = r#"
        <math>
            <munderover>
                <mo>∑</mo>
                <mrow>
                    <mi>i</mi>
                    <mo>=</mo>
                    <mn>1</mn>
                </mrow>
                <mi>n</mi>
            </munderover>
            <mi>i</mi>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "கூட்டுத்தொகை, ஐ சமம் 1 முதல் என் வரை; ஐ");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A product with lower and upper limits.
#[test]
fn product_with_limits() -> Result<()> {
    let expr = r#"
        <math>
            <munderover>
                <mo>∏</mo>
                <mrow>
                    <mi>k</mi>
                    <mo>=</mo>
                    <mn>1</mn>
                </mrow>
                <mi>n</mi>
            </munderover>
            <mi>k</mi>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "பெருக்குத்தொகை, கே சமம் 1 முதல் என் வரை; கே");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: An integral without limits.
#[test]
fn indefinite_integral() -> Result<()> {
    let expr = r#"
        <math>
            <mo>∫</mo>
            <mi>f</mi>
            <mo>&#x2061;</mo>
            <mrow>
                <mo>(</mo>
                <mi>x</mi>
                <mo>)</mo>
            </mrow>
            <mo>&#x2062;</mo>
            <mi>d</mi>
            <mi>x</mi>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "தொகையீடு எஃப் எக்ஸ், டீ எக்ஸ்");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: An integral with limits.
#[test]
fn definite_integral() -> Result<()> {
    let expr = r#"
        <math>
            <msubsup>
                <mo>∫</mo>
                <mn>0</mn>
                <mn>1</mn>
            </msubsup>
            <msup>
                <mi>x</mi>
                <mn>2</mn>
            </msup>
            <mo>&#x2062;</mo>
            <mi>d</mi>
            <mi>x</mi>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "தொகையீடு, 0 முதல் 1 வரை; எக்ஸ் வர்க்கம், டீ எக்ஸ்");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A limit as x approaches 0.
#[test]
fn limit() -> Result<()> {
    let expr = r#"
        <math>
            <munder>
                <mi>lim</mi>
                <mrow>
                    <mi>x</mi>
                    <mo>→</mo>
                    <mn>0</mn>
                </mrow>
            </munder>
            <mo>&#x2061;</mo>
            <mi>f</mi>
            <mo>&#x2061;</mo>
            <mrow>
                <mo>(</mo>
                <mi>x</mi>
                <mo>)</mo>
            </mrow>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "எல்லை எக்ஸ், நெருங்குகிறது 0; எஃப் எக்ஸ்");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A large union with an index below.
#[test]
fn union_over_index() -> Result<()> {
    let expr = r#"
        <math>
            <munder>
                <mo>⋃</mo>
                <mrow>
                    <mi>i</mi>
                    <mo>∈</mo>
                    <mi>I</mi>
                </mrow>
            </munder>
            <msub>
                <mi>A</mi>
                <mi>i</mi>
            </msub>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "சேர்ப்பு, ஐ உறுப்பு, பெரிய ஐ மீது; பெரிய ஏ கீழ் ஐ");
}
