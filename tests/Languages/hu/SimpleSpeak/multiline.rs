use crate::common::*;
use anyhow::Result;

// AI generated
#[test]
fn case_1() -> Result<()> {
    let expr = "<math>
            <mrow>
            <mi>f</mi><mrow><mo>(</mo>
            <mi>x</mi>
            <mo>)</mo></mrow><mo>=</mo><mrow><mo>{</mo> <mrow>
            <mtable>
            <mtr>
                <mtd>
                <mrow>
                <mo>&#x2212;</mo><mn>1</mn><mtext>&#x00A0;ha&#x00A0;</mtext><mi>x</mi><mo>&#x003C;</mo><mn>0</mn></mrow>
                </mtd>
            </mtr>
            <mtr>
                <mtd>
                <mrow>
                <mn>0</mn><mtext>&#x00A0;ha&#x00A0;</mtext><mi>x</mi><mo>=</mo><mn>0</mn></mrow>
                </mtd>
            </mtr>
            <mtr>
                <mtd>
                <mrow>
                <mn>1</mn><mtext>&#x00A0;ha&#x00A0;</mtext><mi>x</mi><mo>&#x003E;</mo><mn>0</mn></mrow>
                </mtd>
            </mtr>
            </mtable></mrow> </mrow></mrow>
        </math>
   ";
    test("hu", "SimpleSpeak", expr, "f x egyenlő; 3 eset; eset 1; negatív 1 ha x; kisebb, mint 0; eset 2; 0 ha x, egyenlő 0; eset 3; 1 ha x, nagyobb, mint 0")?;
    return Ok(());
}

// AI generated
#[test]
fn equation_1() -> Result<()> {
    let expr = "<math>
     <mrow>
      <mtable>
       <mtr>
        <mtd>
         <mrow>
          <mi>x</mi><mo>+</mo><mi>y</mi></mrow>
        </mtd>
        <mtd>
         <mo>=</mo>
        </mtd>
        <mtd>
         <mn>7</mn>
        </mtd>
       </mtr>
       <mtr>
        <mtd>
         <mrow>
          <mn>2</mn><mi>x</mi><mo>+</mo><mn>3</mn><mi>y</mi></mrow>
        </mtd>
        <mtd>
         <mo>=</mo>
        </mtd>
        <mtd>
         <mrow>
          <mn>17</mn></mrow>
        </mtd>
       </mtr>
       
      </mtable></mrow>
    </math>
   ";
    test("hu", "SimpleSpeak", expr, "2 egyenlet; egyenlet 1; x plusz y, egyenlő 7; egyenlet 2; 2 x plusz 3 y; egyenlő 17")?;
    return Ok(());
}

/// Egy cellában önmagában álló "∇²" gyermek nélküli "laplacian" csomóponttá válik (korábban összeomlott).
#[test]
fn aligned_laplacian_definition() -> Result<()> {
    let expr = r#"<math><mtable>
            <mtr>
                <mtd><msup><mi mathvariant="normal">∇</mi><mn>2</mn></msup></mtd>
                <mtd><mi/><mo>=</mo><mi>A</mi><mo>+</mo><mi>B</mi></mtd>
            </mtr>
        </mtable></math>"#;
    test("hu", "SimpleSpeak", expr, "1 egyenlet; laplaciánus egyenlő, nagy a plusz nagy b")?;
    return Ok(());
}

/// Alsó/felső indexes kifejezésre tett intent név (korábban összeomlott).
#[test]
fn aligned_script_with_intent_name() -> Result<()> {
    let expr = r#"<math><mtable>
            <mtr>
                <mtd><msup intent="foo"><mi>x</mi><mn>2</mn></msup></mtd>
                <mtd><mo>=</mo><mi>y</mi></mtd>
            </mtr>
        </mtable></math>"#;
    test("hu", "SimpleSpeak", expr, "1 egyenlet; foo egyenlő y")?;
    return Ok(());
}
