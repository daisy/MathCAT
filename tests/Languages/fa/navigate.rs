//! Persian (fa): Navigation speech (zoom and move between parts).
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// Purpose: Zooming into a fraction names the parts: 'داخل صورت', then 'داخل مخرج'.
#[test]
fn navigate_fraction_parts() -> Result<()> {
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
    return assert_nav_sequence("fa", expr, &["ZoomIn", "MoveNext", "ZoomOut"], &[
        "زوم به داخل; داخل صورت; اِی به اضافه بی",
        "حرکت به راست; داخل مخرج; سی منها 1",
        "زوم به بیرون; خارج از مخرج; کسر, اِی به اضافه بی, بر, سی منها 1, پایان کسر",
    ]);
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: Moving inside a root goes from the radicand ('زیر رادیکال') to the index ('فرجه').
#[test]
fn navigate_root_index() -> Result<()> {
    let expr = r#"
        <math>
            <mroot>
                <mi>y</mi>
                <mn>3</mn>
            </mroot>
        </math>
    "#;
    return assert_nav_sequence("fa", expr, &["ZoomIn", "MoveNext"], &[
        "زوم به داخل; داخل زیر رادیکال; وای",
        "حرکت به راست; داخل فرجه; 3",
    ]);
}

#[test]
fn navigate_across_empty_scripts() -> Result<()> {
    let expr = r#"<math><mmultiscripts><mi>x</mi><mn>1</mn><none/>
        <mprescripts/><none/><mn>8</mn></mmultiscripts></math>"#;
    return assert_nav_sequence("fa", expr, &["ZoomIn", "MoveNext", "MoveNext", "MovePrevious"], &[
        "زوم به داخل; داخل پایه; ایکس",
        "حرکت به راست; داخل اندیس; 1",
        "حرکت به راست; داخل پیش‌بالانویس; 8",
        "حرکت به چپ; داخل اندیس; 1",
    ]);
}

#[test]
fn navigate_trailing_empty_script() -> Result<()> {
    let expr = r#"<math><mmultiscripts><mi>x</mi><none/><mn>2</mn>
        <mprescripts/><mn>3</mn><none/></mmultiscripts></math>"#;
    return assert_nav_sequence("fa", expr, &["ZoomIn", "MoveNext", "MoveNext", "MoveNext", "MovePrevious", "MovePrevious"], &[
        "زوم به داخل; داخل پایه; ایکس",
        "حرکت به راست; داخل بالانویس; 2",
        "حرکت به راست; داخل پیش‌اندیس; 3",
        "نمی‌توان به راست حرکت کرد; پایان پیش‌اندیس",
        "حرکت به چپ; داخل بالانویس; 2",
        "حرکت به چپ; داخل پایه; ایکس",
    ]);
}

#[test]
fn character_previous_after_script_marker() -> Result<()> {
    set_rules_dir(abs_rules_dir_path())?;
    set_navigation_test_preferences("fa", "Character", false)?;
    for expr in [
        r#"<math><mmultiscripts><mi id="base">x</mi><none/><mn id="digits">123</mn></mmultiscripts></math>"#,
        r#"<math><mmultiscripts><mi id="base">x</mi><mprescripts/><mn id="digits">123</mn><none/></mmultiscripts></math>"#,
    ] {
        set_mathml(expr)?;
        for command in ["ZoomIn", "MoveNext", "ZoomIn", "MoveNext", "MoveNext"] {
            do_navigate_command(command)?;
        }
        assert_eq!(get_navigation_mathml_id()?, ("digits".to_string(), 3));
        for offset in [2, 1] {
            do_navigate_command("MovePrevious")?;
            assert_eq!(get_navigation_mathml_id()?, ("digits".to_string(), offset));
        }
        do_navigate_command("MovePrevious")?;
        assert_eq!(get_navigation_mathml_id()?, ("base".to_string(), 0));
    }
    return Ok(());
}
