//! Telugu (te): SimpleSpeak sets.
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed -- see tests/Languages/te.rs.

use crate::common::*;
use anyhow::Result;

/// Purpose: Membership in a set.
#[test]
fn element_of() -> Result<()> {
    let expr = r#"
        <math>
            <mi>x</mi>
            <mo>∈</mo>
            <mi>A</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "ఎక్స్ మూలకం, పెద్ద ఏ");
}

/// Purpose: Non-membership in a set.
#[test]
fn not_element_of() -> Result<()> {
    let expr = r#"
        <math>
            <mi>x</mi>
            <mo>∉</mo>
            <mi>B</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "ఎక్స్, మూలకం కాదు, పెద్ద బీ");
}

/// Purpose: A subset relation.
#[test]
fn subset() -> Result<()> {
    let expr = r#"
        <math>
            <mi>A</mi>
            <mo>⊆</mo>
            <mi>B</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "పెద్ద ఏ, ఉపసమితి లేదా సమానం; పెద్ద బీ");
}

/// Purpose: Union and intersection.
#[test]
fn union_and_intersection() -> Result<()> {
    let expr = r#"
        <math>
            <mi>A</mi>
            <mo>∪</mo>
            <mi>B</mi>
            <mo>∩</mo>
            <mi>C</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "పెద్ద ఏ, సమ్మేళనం; పెద్ద బీ, ఛేదనం, పెద్ద సీ");
}

/// Purpose: A set written as a list.
#[test]
fn set_of_numbers() -> Result<()> {
    let expr = r#"
        <math>
            <mrow>
                <mo>{</mo>
                <mrow>
                    <mn>1</mn>
                    <mo>,</mo>
                    <mn>2</mn>
                    <mo>,</mo>
                    <mn>3</mn>
                </mrow>
                <mo>}</mo>
            </mrow>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "సమితి 1 కామా, 2 కామా, 3");
}

/// Purpose: The empty set.
#[test]
fn empty_set() -> Result<()> {
    let expr = r#"
        <math>
            <mi>A</mi>
            <mo>=</mo>
            <mi>∅</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "పెద్ద ఏ, సమానం, శూన్య సమితి");
}

/// Purpose: A letter in the real numbers.
#[test]
fn element_of_reals() -> Result<()> {
    let expr = r#"
        <math>
            <mi>x</mi>
            <mo>∈</mo>
            <mi>ℝ</mi>
        </math>
    "#;
    // AI-generated (Claude Opus 5.5) -- needs review by a native Telugu speaker.
    return test("te", "SimpleSpeak", expr, "ఎక్స్ మూలకం, వాస్తవ సంఖ్యలు");
}
