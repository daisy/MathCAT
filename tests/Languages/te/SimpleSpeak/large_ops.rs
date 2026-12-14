//! Telugu (te): SimpleSpeak sums, products, integrals and limits.
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed -- see tests/Languages/te.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "మొత్తం, ఐ సమానం 1 నుండి ఎన్ వరకు; ఐ");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "లబ్ధం, కే సమానం 1 నుండి ఎన్ వరకు; కే");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "సమాకలనం ఎఫ్ ఎక్స్, డీ ఎక్స్");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "సమాకలనం, 0 నుండి 1 వరకు; ఎక్స్ వర్గం, డీ ఎక్స్");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "అవధి ఎక్స్, సమీపిస్తుంది 0; ఎఫ్ ఎక్స్");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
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
    return test("te", "SimpleSpeak", expr, "సమ్మేళనం, ఐ మూలకం, పెద్ద ఐ పై; పెద్ద ఏ అధో ఐ");
}
