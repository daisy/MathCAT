//! Arabic (ar): Matrices and determinants.
//! AI-generated (Claude) for the initial Arabic seed -- see tests/Languages/ar.rs.

use crate::common::*;
use anyhow::Result;

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: A matrix is named first, then its size: 'مصفوفة 2 في 2', with each row read as 'الصف 1', 'الصف 2'.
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
    return test("ar", "SimpleSpeak", expr, "مصفوفة 2 في 2; الصف 1; 1, 2; الصف 2; 3, 4");
}

/// AI-generated (Claude) -- needs review by a native Arabic speaker.
/// Delete this disclaimer after review.
/// Purpose: Vertical bars around a table make a determinant, also named first: 'محدد 2 في 2'.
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
    return test("ar", "SimpleSpeak", expr, "محدد 2 في 2; الصف 1; إيه, بي; الصف 2; سي, دي");
}
