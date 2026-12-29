//! Persian (fa): Matrices and determinants.
//! AI-generated (Claude) for the initial Persian seed -- see tests/Languages/fa.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: Matrices put the noun first: 'ماتریس 2 در 2', then rows.
#[test]
fn matrix_noun_first() -> Result<()> {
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
    return test("fa", "SimpleSpeak", expr, "ماتریس 2 در 2; سطر 1; 1, 2; سطر 2; 3, 4");
}

/// AI-generated (Claude) -- needs review by a native Persian speaker.
/// Delete this disclaimer after review.
/// Purpose: Vertical bars around a table make it a 'دترمینان'.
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
    return test("fa", "SimpleSpeak", expr, "دترمینان 2 در 2; سطر 1; اِی, بی; سطر 2; سی, دی");
}
