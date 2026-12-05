//! Arabic (ar): Navigation speech (zoom and move between parts).
//! AI-generated (Claude) for the initial Arabic seed -- see tests/Languages/ar.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: Zooming into a fraction names the parts ('داخل البسط', then 'داخل المقام'); moves use 'التالي' rather than right/left.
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
    return assert_nav_sequence("ar", expr, &["ZoomIn", "MoveNext", "ZoomOut"], &[
        "تكبير; داخل البسط; إيه زائد بي",
        "انتقال إلى التالي; داخل المقام; سي ناقص 1",
        "تصغير; خارج المقام; كسر, إيه زائد بي, على, سي ناقص 1, نهاية الكسر",
    ]);
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: Moving inside a root goes from the radicand to the index ('دليل الجذر').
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
    return assert_nav_sequence("ar", expr, &["ZoomIn", "MoveNext"], &[
        "تكبير; داخل الجذر; واي",
        "انتقال إلى التالي; داخل دليل الجذر; 3",
    ]);
}
