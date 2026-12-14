//! Tamil (ta): matrices and determinants.
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed -- see tests/Languages/ta.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A 2 by 2 matrix.
#[test]
fn matrix_2x2() -> Result<()> {
    let expr = r#"
        <math>
            <mrow>
                <mo>(</mo>
                <mtable>
                    <mtr>
                        <mtd>
                            <mn>1</mn>
                        </mtd>
                        <mtd>
                            <mn>2</mn>
                        </mtd>
                    </mtr>
                    <mtr>
                        <mtd>
                            <mn>3</mn>
                        </mtd>
                        <mtd>
                            <mn>4</mn>
                        </mtd>
                    </mtr>
                </mtable>
                <mo>)</mo>
            </mrow>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "2 பை 2 அணி; நிரை 1; 1, 2; நிரை 2; 3, 4");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A 2 by 2 determinant.
#[test]
fn determinant() -> Result<()> {
    let expr = r#"
        <math>
            <mrow>
                <mo>|</mo>
                <mtable>
                    <mtr>
                        <mtd>
                            <mi>a</mi>
                        </mtd>
                        <mtd>
                            <mi>b</mi>
                        </mtd>
                    </mtr>
                    <mtr>
                        <mtd>
                            <mi>c</mi>
                        </mtd>
                        <mtd>
                            <mi>d</mi>
                        </mtd>
                    </mtr>
                </mtable>
                <mo>|</mo>
            </mrow>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "2 பை 2 அணிக்கோவை; நிரை 1; ஏ, பீ; நிரை 2; சீ, டீ");
}

/// AI-generated (Claude Opus 5.5) -- needs review by a native Tamil speaker.
/// Delete this disclaimer after review.
/// Purpose: A column vector.
#[test]
fn column_vector() -> Result<()> {
    let expr = r#"
        <math>
            <mrow>
                <mo>(</mo>
                <mtable>
                    <mtr>
                        <mtd>
                            <mi>x</mi>
                        </mtd>
                    </mtr>
                    <mtr>
                        <mtd>
                            <mi>y</mi>
                        </mtd>
                    </mtr>
                </mtable>
                <mo>)</mo>
            </mrow>
        </math>
    "#;
    return test("ta", "SimpleSpeak", expr, "2 பை 1 நிரல் அணி; எக்ஸ்; வை");
}
