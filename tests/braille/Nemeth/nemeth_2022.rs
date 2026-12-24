// Examples from the Nemeth Braille Code for Mathematics and Science Notation, 2022 Revision (BANA),
// https://www.brailleauthority.org/sites/default/files/2024-02/Nemeth_2022.pdf (used with permission).
// The examples are numbered as in the book. Only the math is tested: the braille between the opening and
// closing Nemeth indicators, without them and without the UEB text around them. Spatial layouts are not
// here, and braille that runs over onto another line in the book is on one line.
// This file was generated from the book by a script that is not in the repo; fix a test's MathML by hand only
// when the generated MathML doesn't match the print.
use crate::common::*;
use anyhow::Result;

#[test]
fn ex_3_2() -> Result<()> {
    // Example 3-2: American Usage of Comma and Decimal
    let expr = r#"<math><mrow><mi>$</mi><mn>1,378.07</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠂⠠⠒⠶⠦⠨⠴⠶")?;
    return Ok(());
}

#[test]
fn ex_3_3() -> Result<()> {
    // Example 3-3: European Usage of Comma and Decimal
    let expr = r#"<math><mrow><mi>£</mi><mn>1.378,07</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠇⠂⠨⠒⠶⠦⠠⠴⠶")?;
    return Ok(());
}

#[test]
fn ex_3_4() -> Result<()> {
    // Example 3-4: Numeric Comma
    let expr = r#"<math><mn>1,478.00</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠠⠲⠶⠦⠨⠴⠴")?;
    return Ok(());
}

#[test]
fn ex_3_5() -> Result<()> {
    // Example 3-5: Numeric Decimal Point
    let expr = r#"<math><mn>.35</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠒⠢")?;
    return Ok(());
}

#[test]
fn ex_3_6() -> Result<()> {
    // Example 3-6: Numeric Decimal Point
    let expr = r#"<math><mn>3.14</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠂⠲")?;
    return Ok(());
}

#[test]
fn ex_3_7() -> Result<()> {
    // Example 3-7: Numeric Decimal Point
    let expr = r#"<math><mrow><mn>.2</mn><msub><mi>a</mi><mn>1</mn></msub><msub><mi>a</mi><mn>2</mn></msub>
        <msub><mi>a</mi><mn>3</mn></msub></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠆⠁⠂⠁⠆⠁⠒")?;
    return Ok(());
}

#[test]
fn ex_3_8() -> Result<()> {
    // Example 3-8: Non-numeric Decimal Point
    let expr = r#"<math><mrow><mn>1.</mn><msub><mi>a</mi><mn>1</mn></msub><msub><mi>a</mi><mn>2</mn></msub>
        <msub><mi>a</mi><mn>3</mn></msub></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠐⠁⠂⠁⠆⠁⠒")?;
    return Ok(());
}

#[test]
fn ex_3_9() -> Result<()> {
    // Example 3-9: Numeric and Non-numeric Decimal Points
    let expr = r#"<math><mrow><mn>.1</mn><mo>+</mo><mn>.2</mn><mo>=</mo><mi>.</mi>
        <mrow><munder accentunder="true"><mspace width="2em"></mspace><mo stretchy="true">_</mo></munder></mrow></mrow>
        </math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠂⠬⠨⠆⠀⠨⠅⠀⠨⠐⠤⠤⠤⠤")?;
    return Ok(());
}

#[test]
fn ex_3_10() -> Result<()> {
    // Example 3-10: Numeric and Non-numeric Decimal Points
    let expr = r#"<math><mrow><mn>1.2</mn><mo>+</mo><mn>1.4</mn><mo>=</mo><mn>2.</mn>
        <mrow><munder accentunder="true"><mo form="postfix" stretchy="false" lspace="0em" rspace="0em">?</mo>
        <mo stretchy="true">_</mo></munder></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠆⠬⠂⠨⠲⠀⠨⠅⠀⠼⠆⠨⠐⠿")?;
    return Ok(());
}

#[test]
fn ex_3_11() -> Result<()> {
    // Example 3-11: Negative Number
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">−</mo><mn>1</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠤⠼⠂")?;
    return Ok(());
}

#[test]
fn ex_3_12() -> Result<()> {
    // Example 3-12: Negative Decimal Number
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">−</mo><mn>.3</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠤⠼⠨⠒")?;
    return Ok(());
}

#[test]
fn ex_3_13() -> Result<()> {
    // Example 3-13: Number Not Requiring a Numeric Indicator
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">+</mo><mn>3</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠬⠒")?;
    return Ok(());
}

#[test]
fn ex_3_14() -> Result<()> {
    // Example 3-14: Numbers Preceded by a Space
    let expr = r#"<math><mrow><mn>1</mn><mo>+</mo><mi>x</mi><mo>+</mo><mi>y</mi><mo>=</mo><mn>0</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠬⠭⠬⠽⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_3_15() -> Result<()> {
    // Example 3-15: Number Preceded by a Space
    let expr = r#"<math><mrow><mi>y</mi><mo>=</mo><mn>2</mn><mrow><mspace width="0.1667em"></mspace><mi>sin</mi>
        <mo>⁡</mo><mspace width="0.1667em"></mspace></mrow><mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠽⠀⠨⠅⠀⠼⠆⠎⠊⠝⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_3_16() -> Result<()> {
    // Example 3-16: Number Preceded by a Space and a Minus Sign
    let expr = r#"<math><mrow><mi>H</mi><mo>=</mo><mfrac><mn>12</mn><mrow><mi>N</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>N</mi><mo>+</mo><mn>1</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></mfrac>
        <mrow><mo fence="true" form="prefix" stretchy="true">(</mo>
        <mfrac><msubsup><mi>R</mi><mn>1</mn><mn>2</mn></msubsup><msub><mi>n</mi><mn>1</mn></msub></mfrac><mo>+</mo>
        <mfrac><msubsup><mi>R</mi><mn>2</mn><mn>2</mn></msubsup><msub><mi>n</mi><mn>2</mn></msub></mfrac><mo>+</mo>
        <mi>…</mi><mo>+</mo>
        <mfrac><msubsup><mi>R</mi><mi>k</mi><mn>2</mn></msubsup><msub><mi>n</mi><mi>k</mi></msub></mfrac>
        <mo fence="true" form="postfix" stretchy="true">)</mo></mrow><mo>−</mo><mn>3</mn>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>N</mi><mo>+</mo><mn>1</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠓⠀⠨⠅⠀⠹⠂⠆⠌⠠⠝⠷⠠⠝⠬⠂⠾⠼⠷⠹⠠⠗⠂⠘⠆⠐⠌⠝⠂⠼⠬⠹⠠⠗⠆⠘⠆⠐⠌⠝⠆⠼⠬⠀⠄⠄⠄⠀⠬⠹⠠⠗⠰⠅⠘⠆⠐⠌⠝⠰⠅⠐⠼⠾⠤⠒⠷⠠⠝⠬⠂⠾")?;
    return Ok(());
}

#[test]
fn ex_3_17() -> Result<()> {
    // Example 3-17: Number Preceded by a Space
    let expr = r#"<math><mrow><mi>y</mi><mo>=</mo><mfrac><mrow><msup><mi>sin</mi><mn>2</mn></msup><mo>⁡</mo>
        <mspace width="0.1667em"></mspace><mi>x</mi></mrow><mrow><mrow><mi>cos</mi><mo>⁡</mo>
        <mspace width="0.1667em"></mspace></mrow><mn>2</mn><mi>x</mi></mrow></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠽⠀⠨⠅⠀⠹⠎⠊⠝⠘⠆⠀⠭⠌⠉⠕⠎⠀⠼⠆⠭⠼")?;
    return Ok(());
}

#[test]
fn ex_3_18() -> Result<()> {
    // Example 3-18: Function Name in an Enclosed List
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>3</mn>
        <mrow><mspace width="0.1667em"></mspace><mi>sin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow>
        <msup><mn>30</mn><mo>∘</mo></msup><mo separator="true">,</mo><mn>3</mn><mrow><mspace width="0.1667em"></mspace>
        <mi>cos</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow><msup><mn>60</mn><mo>∘</mo></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠒⠎⠊⠝⠀⠼⠒⠴⠘⠨⠡⠠⠀⠒⠉⠕⠎⠀⠼⠖⠴⠘⠨⠡⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_3_19() -> Result<()> {
    // Example 3-19: Number Preceded by a Space
    let expr = r#"<math><mrow><mrow><mi>sin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow>
        <mn>1</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn ex_3_20() -> Result<()> {
    // Example 3-20: Number Preceded by a Space
    let expr = r#"<math><mrow><msup><mi>sin</mi><mn>2</mn></msup><mo>⁡</mo><mspace width="0.1667em"></mspace><mn>2</mn>
        <mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠘⠆⠀⠼⠆⠭")?;
    return Ok(());
}

#[test]
fn ex_3_21() -> Result<()> {
    // Example 3-21: Number Preceded by a Space
    let expr = r#"<math><mrow><mn>0.333</mn><mi>…</mi><mn>3</mn><mi>…</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠴⠨⠒⠒⠒⠀⠄⠄⠄⠀⠼⠒⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_3_22() -> Result<()> {
    // Example 3-22: Number Preceded by a Space
    let expr = r#"<math><mrow><msub><mi>log</mi><mn>10</mn></msub><mo>⁡</mo><mspace width="0.1667em"></mspace>
        <mn>2</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠇⠕⠛⠂⠴⠀⠼⠆")?;
    return Ok(());
}

#[test]
fn ex_3_23() -> Result<()> {
    // Example 3-23: Number Preceded by a Space
    let expr = r#"<math><mrow><mi>∠</mi><mn>1</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn ex_3_24() -> Result<()> {
    // Example 3-24: Equation within Grouping Symbols
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mo>=</mo><mn>0</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠀⠨⠅⠀⠼⠴⠾")?;
    return Ok(());
}

#[test]
fn ex_3_25() -> Result<()> {
    // Example 3-25: Simple Equation
    let expr = r#"<math><mrow><mn>0</mn><mo>=</mo><mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠴⠀⠨⠅⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_3_28() -> Result<()> {
    // Example 3-28: Decimal Number Following a Quotation Mark
    let expr = r#"<math><mrow><mtext>“</mtext><mn>.5</mn><mtext> oz.”</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠦⠼⠨⠢⠀⠕⠵⠲⠴")?;
    return Ok(());
}

#[test]
fn ex_3_29() -> Result<()> {
    // Example 3-29: Negative Number Following a Quotation Mark
    let expr = r#"<math><mrow><mtext>“</mtext><mo>−</mo><mn>4</mn><mtext>”</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠦⠤⠼⠲⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_3_30() -> Result<()> {
    // Example 3-30: Number Following a Colon in Digital Time
    let expr = r#"<math><mrow><mn>2</mn><mo lspace="0em" rspace="0em">:</mo><mn>30</mn><mo>+</mo><mn>1</mn>
        <mo lspace="0em" rspace="0em">:</mo><mn>15</mn><mo>=</mo><mspace width="2em"></mspace></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠸⠒⠼⠒⠴⠬⠂⠸⠒⠼⠂⠢⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_3_31() -> Result<()> {
    // Example 3-31: Number Following a Left Grouping Symbol
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>0</mn><mo>=</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠴⠀⠨⠅⠀⠭⠾")?;
    return Ok(());
}

#[test]
fn ex_3_34() -> Result<()> {
    // Example 3-34: Number Following Section Mark
    let expr = r#"<math><mrow><mn>3</mn><mi>§</mi><mn>4</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠈⠠⠎⠼⠲")?;
    return Ok(());
}

#[test]
fn ex_3_35() -> Result<()> {
    // Example 3-35: Number Following Crosshatch
    let expr = r#"<math><mrow><mn>3</mn><mi>#</mi><mn>4</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠼⠼⠲")?;
    return Ok(());
}

#[test]
fn ex_3_36() -> Result<()> {
    // Example 3-36: Number Following Asterisk
    let expr = r#"<math><mn>3</mn><mo>*</mo><mn>4</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠈⠼⠼⠲")?;
    return Ok(());
}

#[test]
fn ex_3_37() -> Result<()> {
    // Example 3-37: Mathematical Number in Boldface Type
    let expr = r#"<math><mn>𝟎</mn></math>"#;
    test_braille("Nemeth", expr, "⠸⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_3_38() -> Result<()> {
    // Example 3-38: Mathematical Number in Script Type
    let expr = r#"<math><mn mathvariant="script">2</mn></math>"#;
    test_braille("Nemeth", expr, "⠈⠼⠆")?;
    return Ok(());
}

#[test]
fn ex_3_40() -> Result<()> {
    // Example 3-40: Number with Two Different Typeforms
    let expr = r#"<math><mn mathvariant="italic">43</mn><mn>56</mn></math>"#;
    test_braille("Nemeth", expr, "⠨⠼⠲⠒⠼⠢⠖")?;
    return Ok(());
}

#[test]
fn ex_3_41() -> Result<()> {
    // Example 3-41: Number Within a Circle
    let expr = r#"<math><menclose notation="circle"><mn>5</mn></menclose></math>"#;
    test_braille("Nemeth", expr, "⠫⠉⠸⠫⠼⠢⠻")?;
    return Ok(());
}

#[test]
fn ex_3_42() -> Result<()> {
    // Example 3-42: Number Within a Square
    let expr = r#"<math><menclose notation="box"><mn>5</mn></menclose></math>"#;
    test_braille("Nemeth", expr, "⠫⠲⠸⠫⠼⠢⠻")?;
    return Ok(());
}

#[test]
fn ex_3_43() -> Result<()> {
    // Example 3-43: Hyphen Between Word and Number
    let expr = r#"<math><mrow><mtext>Guanosine</mtext><mtext>-</mtext>
        <msup><mn>5</mn><mo lspace="0em" rspace="0em">′</mo></msup><mtext>-</mtext>
        <mtext>Diphosphate</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠛⠥⠁⠝⠕⠎⠊⠝⠑⠤⠼⠢⠄⠤⠠⠙⠊⠏⠓⠕⠎⠏⠓⠁⠞⠑")?;
    return Ok(());
}

#[test]
fn ex_3_44() -> Result<()> {
    // Example 3-44: Hyphen Between Abbreviation and Number
    let expr = r#"<math><mrow><mn>4.5</mn><mtext> mL</mtext><mtext>-</mtext><mn>5.3</mn>
        <mtext> mL</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠨⠢⠀⠍⠠⠇⠤⠼⠢⠨⠒⠀⠍⠠⠇")?;
    return Ok(());
}

#[test]
fn ex_3_45() -> Result<()> {
    // Example 3-45: Hyphen Between Punctuation and Number
    let expr = r#"<math><mrow><mtext>“</mtext><mn>3.5</mn><mtext>”</mtext><mtext>-</mtext><mtext>“</mtext><mn>4.5</mn>
        <mtext>”</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠦⠼⠒⠨⠢⠸⠴⠤⠦⠼⠲⠨⠢⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_3_46() -> Result<()> {
    // Example 3-46: Hyphen Between Grouping Signs
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>3.5</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>−</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>4.5</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠒⠨⠢⠾⠤⠷⠲⠨⠢⠾")?;
    return Ok(());
}

#[test]
fn ex_3_47() -> Result<()> {
    // Example 3-47: Division of a Long Number with No Commas
    let expr = r#"<math><mrow><mn>0.123456789101112131415161718192021222324</mn><mi>…</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠴⠨⠂⠆⠒⠲⠢⠖⠶⠦⠔⠂⠴⠂⠂⠂⠆⠂⠒⠂⠲⠂⠢⠂⠖⠂⠶⠂⠦⠂⠔⠆⠴⠆⠂⠆⠆⠆⠒⠆⠲⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_3_48() -> Result<()> {
    // Example 3-48: Division of a Long Number with Commas
    let expr = r#"<math><mrow><mi>y</mi><mo>=</mo><mn>123,456,789,123,456,789,123,456,789</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠽⠀⠨⠅⠀⠼⠂⠆⠒⠠⠲⠢⠖⠠⠶⠦⠔⠠⠂⠆⠒⠠⠲⠢⠖⠠⠶⠦⠔⠠⠂⠆⠒⠠⠲⠢⠖⠠⠶⠦⠔")?;
    return Ok(());
}

#[test]
fn ex_3_49() -> Result<()> {
    // Example 3-49: Number Follows a Plus Sign
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">+</mo><mn>3</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠬⠒")?;
    return Ok(());
}

#[test]
fn ex_3_50() -> Result<()> {
    // Example 3-50: Number Follows Superscript Indicator
    let expr = r#"<math><msup><mi>x</mi><mn>2</mn></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_3_51() -> Result<()> {
    // Example 3-51: Number Follows Fraction Indicator
    let expr = r#"<math><mfrac><mn>3</mn><mi>x</mi></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠒⠌⠭⠼")?;
    return Ok(());
}

#[test]
fn ex_3_52() -> Result<()> {
    // Example 3-52: Number Follows Multipurpose Indicator
    let expr = r#"<math><mrow><mi>r</mi><mn>5</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠗⠐⠢")?;
    return Ok(());
}

#[test]
fn ex_3_53() -> Result<()> {
    // Example 3-53: Number is Unspaced in a Math Expression
    let expr = r#"<math><mrow><mi>x</mi><mo>−</mo><mn>5</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠤⠢")?;
    return Ok(());
}

#[test]
fn ex_3_54() -> Result<()> {
    // Example 3-54: Second Number is Unspaced in Math Expression
    let expr = r#"<math><mrow><mn>2</mn><mo>×</mo><mn>4</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠈⠡⠲")?;
    return Ok(());
}

#[test]
fn ex_3_60() -> Result<()> {
    // Example 3-60: Numbers Grouped by Spacing
    let expr = r#"<math><mrow><mfrac><mrow><mn>3</mn><mspace width="0.2222em"></mspace><mn>888</mn>
        <mspace width="0.2222em"></mspace><mn>885</mn></mrow><mn>11</mn></mfrac><mo>=</mo><mn>353</mn>
        <mspace width="0.2222em"></mspace><mn>535</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠒⠀⠦⠦⠦⠀⠦⠦⠢⠌⠂⠂⠼⠀⠨⠅⠀⠼⠒⠢⠒⠀⠢⠒⠢")?;
    return Ok(());
}

#[test]
fn ex_3_61() -> Result<()> {
    // Example 3-61: Decimal Number Grouped by Spacing
    let expr = r#"<math><mrow><mi>π</mi><mo>=</mo><mn>3.14159</mn><mspace width="0.2222em"></mspace><mn>26535</mn>
        <mi>…</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠏⠀⠨⠅⠀⠼⠒⠨⠂⠲⠂⠢⠔⠀⠆⠖⠢⠒⠢⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_3_62() -> Result<()> {
    // Example 3-62: Partitioned Number with a Runover
    let expr = r#"<math><mrow><mn>149</mn><mspace width="0.2222em"></mspace><mn>600</mn>
        <mspace width="0.2222em"></mspace><mn>000</mn><mspace width="0.2222em"></mspace><mn>000</mn>
        <mtext> m</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠲⠔⠀⠖⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠰⠍")?;
    return Ok(());
}

#[test]
fn ex_3_62_2() -> Result<()> {
    // Example 3-62: Partitioned Number with a Runover (part 2)
    let expr = r#"<math><mrow><mn>0.000</mn><mspace width="0.2222em"></mspace><mn>000</mn>
        <mspace width="0.2222em"></mspace><mn>000</mn><mspace width="0.2222em"></mspace><mn>000</mn>
        <mspace width="0.2222em"></mspace><mn>000</mn><mspace width="0.2222em"></mspace><mn>000</mn>
        <mspace width="0.2222em"></mspace><mn>000</mn><mspace width="0.2222em"></mspace><mn>000</mn>
        <mspace width="0.2222em"></mspace><mn>000</mn><mspace width="0.2222em"></mspace><mn>000</mn>
        <mspace width="0.2222em"></mspace><mn>910</mn><mspace width="0.2222em"></mspace><mn>9</mn>
        <mtext> kg</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠴⠨⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠔⠂⠴⠀⠔⠀⠅⠛")?;
    return Ok(());
}

#[test]
fn ex_3_63() -> Result<()> {
    // Example 3-63: Hyphen Between Numbers
    let expr = r#"<math><mrow><mn>6.5</mn><mo>−</mo><mn>7.5</mn><mtext> cc</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠨⠢⠤⠶⠨⠢⠀⠉⠉")?;
    return Ok(());
}

#[test]
fn ex_3_64() -> Result<()> {
    // Example 3-64: Hyphen Between a Symbol and a Number
    let expr = r#"<math><mrow><mn>80</mn><mi>%</mi><mo>−</mo><mn>90</mn><mi>%</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠦⠴⠈⠴⠤⠔⠴⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_3_65() -> Result<()> {
    // Example 3-65: Enclosed List
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">[</mo><mn>0,1</mn>
        <mo fence="true" form="postfix" stretchy="false">]</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠷⠴⠠⠀⠂⠈⠾")?;
    return Ok(());
}

#[test]
fn ex_3_66() -> Result<()> {
    // Example 3-66: Enclosed List
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mo form="prefix" stretchy="false">−</mo><mn>1</mn><mo separator="true">,</mo>
        <mo form="prefix" stretchy="false">−</mo><mn>2</mn><mo separator="true">,</mo>
        <mo form="prefix" stretchy="false">−</mo><mn>3</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠤⠂⠠⠀⠤⠆⠠⠀⠤⠒⠾")?;
    return Ok(());
}

#[test]
fn ex_3_67() -> Result<()> {
    // Example 3-67: Enclosed List
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>1</mn><mo>+</mo><mi>h</mi>
        <mo separator="true">,</mo><mn>2</mn><mo>+</mo><mi>k</mi><mo separator="true">,</mo><mn>0</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠂⠬⠓⠠⠀⠆⠬⠅⠠⠀⠴⠾")?;
    return Ok(());
}

#[test]
fn ex_3_68() -> Result<()> {
    // Example 3-68: Enclosed List
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>0</mn>
        <mo separator="true">,</mo><mo form="prefix" stretchy="false">−</mo><mn>1</mn><mo separator="true">,</mo>
        <mo form="prefix" stretchy="false">±</mo><mn>2</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠴⠠⠀⠤⠂⠠⠀⠬⠤⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_3_69() -> Result<()> {
    // Example 3-69: Enclosed List with Abbreviated Function Names
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>2</mn>
        <mrow><mspace width="0.1667em"></mspace><mi>sin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow>
        <msup><mn>30</mn><mo>∘</mo></msup><mo separator="true">,</mo><mn>3</mn><mrow><mspace width="0.1667em"></mspace>
        <mi>cos</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow><msup><mn>60</mn><mo>∘</mo></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠆⠎⠊⠝⠀⠼⠒⠴⠘⠨⠡⠠⠀⠒⠉⠕⠎⠀⠼⠖⠴⠘⠨⠡⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_3_70() -> Result<()> {
    // Example 3-70: Enclosed List with Runoverb
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>1,2,3,4,5,6,7,8,9,10,11,12</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠂⠠⠀⠆⠠⠀⠒⠠⠀⠲⠠⠀⠢⠠⠀⠖⠠⠀⠶⠠⠀⠦⠠⠀⠔⠠⠀⠂⠴⠠⠀⠂⠂⠠⠀⠂⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_3_71() -> Result<()> {
    // Example 3-71: Enclosed List with a Bold Numeral
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo separator="true">,</mo><mn>7</mn><mo separator="true">,</mo><mn>𝟖</mn><mo separator="true">,</mo><mi>y</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠠⠀⠶⠠⠀⠸⠼⠦⠠⠀⠽⠾")?;
    return Ok(());
}

#[test]
fn ex_3_72() -> Result<()> {
    // Example 3-72: Enclosed List with Letters
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">(</mo><mi>a</mi><mo separator="true">,</mo><mi>b</mi>
        <mo form="postfix" stretchy="false">]</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠁⠠⠀⠃⠈⠾")?;
    return Ok(());
}

#[test]
fn ex_3_73() -> Result<()> {
    // Example 3-73: Enclosed List with Fractions
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="true">(</mo><mfrac><mn>1</mn><mn>4</mn></mfrac>
        <mo separator="true">,</mo><mfrac><mn>1</mn><mn>2</mn></mfrac><mo>+</mo><mi>x</mi><mo separator="true">,</mo>
        <mfrac><mn>3</mn><mn>4</mn></mfrac><mo>+</mo><msup><mi>x</mi><mn>2</mn></msup>
        <mo fence="true" form="postfix" stretchy="true">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠹⠂⠌⠲⠼⠠⠀⠹⠂⠌⠆⠼⠬⠭⠠⠀⠹⠒⠌⠲⠼⠬⠭⠘⠆⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_3_74() -> Result<()> {
    // Example 3-74: Enclosed List with a Shape and a Function
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">[</mo><mi>∠</mi><mn>1</mn>
        <mo separator="true">,</mo><mrow><mi>sin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow>
        <msup><mn>1</mn><mo form="prefix" stretchy="false">∘</mo></msup>
        <mo fence="true" form="postfix" stretchy="false">]</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠷⠫⠪⠀⠼⠂⠠⠀⠎⠊⠝⠀⠼⠂⠘⠨⠡⠐⠈⠾")?;
    return Ok(());
}

#[test]
fn ex_3_75() -> Result<()> {
    // Example 3-75: Enclosed List with Letters and an Ellipsis
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>a</mi>
        <mo separator="true">,</mo><mi>b</mi><mo separator="true">,</mo><mi>…</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠁⠠⠀⠃⠠⠀⠄⠄⠄⠾")?;
    return Ok(());
}

#[test]
fn ex_3_76() -> Result<()> {
    // Example 3-76: Enclosed List with Omissions
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mo>+</mo><mn>1</mn>
        <mo separator="true">,</mo><mi>x</mi><mo>+</mo><mn>2</mn><mo separator="true">,</mo>
        <mo form="postfix" stretchy="false">?</mo><mo separator="true">,</mo><mo form="postfix" stretchy="false">?</mo>
        <mo separator="true">,</mo><mi>x</mi><mo>+</mo><mn>5</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠬⠂⠠⠀⠭⠬⠆⠠⠀⠿⠠⠀⠿⠠⠀⠭⠬⠢⠾")?;
    return Ok(());
}

#[test]
fn ex_3_83() -> Result<()> {
    // Example 3-83: Contains a Comparison Sign
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mo>=</mo><mn>1,2</mn>
        <mo separator="true">,</mo><mi>…</mi><mo separator="true">,</mo><mn>10</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠀⠨⠅⠀⠼⠂⠠⠀⠼⠆⠠⠀⠄⠄⠄⠠⠀⠼⠂⠴⠾")?;
    return Ok(());
}

#[test]
fn ex_3_84() -> Result<()> {
    // Example 3-84: Contains a Comparison Sign
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>a</mi><mo>=</mo><mn>1</mn>
        <mo separator="true">,</mo><mi>b</mi><mo>=</mo><mn>2</mn><mo separator="true">,</mo><mi>c</mi><mo>=</mo>
        <mo form="prefix" stretchy="false">−</mo><mn>4</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠁⠀⠨⠅⠀⠼⠂⠠⠀⠃⠀⠨⠅⠀⠼⠆⠠⠀⠉⠀⠨⠅⠀⠤⠼⠲⠾")?;
    return Ok(());
}

#[test]
fn ex_3_85() -> Result<()> {
    // Example 3-85: Is Not Enclosed in Grouping Signs
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">−</mo><mn>1</mn><mo separator="true">,</mo>
        <mo form="prefix" stretchy="false">−</mo><mi>i</mi><mo separator="true">,</mo>
        <mo form="prefix" stretchy="false">−</mo><mn>2</mn><mo separator="true">,</mo>
        <mo form="prefix" stretchy="false">−</mo><mi>j</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠤⠼⠂⠠⠀⠤⠊⠠⠀⠤⠼⠆⠠⠀⠤⠚")?;
    return Ok(());
}

#[test]
fn ex_3_86() -> Result<()> {
    // Example 3-86: Words in Set Notation
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">{</mo><mtext>Minnesota</mtext>
        <mo separator="true">,</mo><mtext>Wisconsin</mtext><mo separator="true">,</mo><mtext>Iowa</mtext>
        <mo fence="true" form="postfix" stretchy="false">}</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠠⠍⠊⠝⠝⠑⠎⠕⠞⠁⠂⠀⠠⠺⠊⠎⠉⠕⠝⠎⠊⠝⠂⠀⠠⠊⠕⠺⠁⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_3_87() -> Result<()> {
    // Example 3-87: A Base-12 Numeral Using T and E
    let expr = r#"<math><mn>13TE7</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠒⠞⠑⠶")?;
    return Ok(());
}

#[test]
fn ex_3_88() -> Result<()> {
    // Example 3-88: A Base-16 Numeral Using E and F
    let expr = r#"<math><mn>3FFE2</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠋⠋⠑⠆")?;
    return Ok(());
}

#[test]
fn ex_3_91() -> Result<()> {
    // Example 3-91: Numeric Indicator Used for Numeral "t"
    let expr = r#"<math><mn>t2e4</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠞⠆⠑⠲")?;
    return Ok(());
}

#[test]
fn ex_3_92() -> Result<()> {
    // Example 3-92: Letters are Numerals in Base-12
    let expr = r#"<math><mn>3t.t8</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠞⠨⠞⠦")?;
    return Ok(());
}

#[test]
fn ex_3_93() -> Result<()> {
    // Example 3-93: Letters are Numerals in Base-16
    let expr = r#"<math><mn>FA9,B7C.0A</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠋⠁⠔⠠⠃⠶⠉⠨⠴⠁")?;
    return Ok(());
}

#[test]
fn ex_3_94() -> Result<()> {
    // Example 3-94: Ordinal Ending in an Equation
    let expr = r#"<math><mrow><mtext>first</mtext><mo>=</mo><mn>1</mn><mtext>st</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠋⠊⠗⠎⠞⠀⠨⠅⠀⠼⠂⠎⠞")?;
    return Ok(());
}

#[test]
fn ex_3_95() -> Result<()> {
    // Example 3-95: Roman Numerals in an Enclosed List
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mrow><mi mathvariant="normal">I</mi><mspace></mspace></mrow><mo separator="true">,</mo>
        <mpadded lspace="0"><mi>II</mi></mpadded><mo separator="true">,</mo><mpadded lspace="0"><mi>III</mi></mpadded>
        <mo separator="true">,</mo><mpadded lspace="0"><mi>IV</mi></mpadded><mo separator="true">,</mo>
        <mrow><mi mathvariant="normal">V</mi><mspace></mspace></mrow>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠠⠊⠠⠀⠠⠠⠊⠊⠠⠀⠠⠠⠊⠊⠊⠠⠀⠠⠠⠊⠧⠠⠀⠠⠧⠾")?;
    return Ok(());
}

#[test]
fn ex_3_96() -> Result<()> {
    // Example 3-96: Roman Numerals in an Equation
    let expr = r#"<math><mrow><mpadded lspace="0"><mi>VII</mi></mpadded><mo>+</mo><mrow><mi mathvariant="normal">V</mi>
        <mspace></mspace></mrow><mo>=</mo><mpadded lspace="0"><mi>XII</mi></mpadded></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠠⠧⠊⠊⠬⠠⠧⠀⠨⠅⠀⠠⠠⠭⠊⠊")?;
    return Ok(());
}

#[test]
fn ex_3_97() -> Result<()> {
    // Example 3-97: Roman Numerals in an Equation
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mrow><mi mathvariant="normal">I</mi><mspace></mspace></mrow><mo>+</mo><mpadded lspace="0"><mi>II</mi></mpadded>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>+</mo><mrow><mi mathvariant="normal">V</mi>
        <mspace></mspace></mrow><mo>=</mo><mrow><mi mathvariant="normal">I</mi><mspace></mspace></mrow><mo>+</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mpadded lspace="0"><mi>II</mi></mpadded><mo>+</mo>
        <mrow><mi mathvariant="normal">V</mi><mspace></mspace></mrow>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠠⠊⠬⠠⠠⠊⠊⠾⠬⠠⠧⠀⠨⠅⠀⠠⠊⠬⠷⠠⠠⠊⠊⠬⠠⠧⠾")?;
    return Ok(());
}

#[test]
fn ex_3_98() -> Result<()> {
    // Example 3-98: Roman Numeral with a Prime Sign
    let expr = r#"<math><msup><mpadded lspace="0"><mi>II</mi></mpadded><mo lspace="0em" rspace="0em">′</mo></msup>
        </math>"#;
    test_braille("Nemeth", expr, "⠠⠠⠊⠊⠄")?;
    return Ok(());
}

#[test]
fn ex_3_99() -> Result<()> {
    // Example 3-99: Roman Numeral with a Bar Over
    let expr = r#"<math><mrow><mover accent="true"><mrow><mi mathvariant="normal">M</mi><mspace></mspace></mrow>
        <mo stretchy="true">‾</mo></mover></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠍⠱")?;
    return Ok(());
}

#[test]
fn ex_3_100() -> Result<()> {
    // Example 3-100: Roman Numerals in Equations
    let expr = r#"<math><mrow><mrow><mi mathvariant="normal">V</mi><mspace></mspace></mrow><mo>=</mo><mn>5</mn>
        <mo separator="true">,</mo><mrow><mi mathvariant="normal">L</mi><mspace></mspace></mrow><mo>=</mo>
        <mn>50</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠧⠀⠨⠅⠀⠼⠢⠠⠀⠠⠇⠀⠨⠅⠀⠼⠢⠴")?;
    return Ok(());
}

#[test]
fn ex_3_101() -> Result<()> {
    // Example 3-101: Roman Numerals as Identifiers
    let expr = r#"<math><mrow><mfrac><mn>4</mn><mn>9</mn></mfrac><mo>⋅</mo>
        <mfrac><mn>1</mn><mn>6</mn></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠲⠌⠔⠼⠡⠹⠂⠌⠖⠼")?;
    return Ok(());
}

#[test]
fn ex_3_101_2() -> Result<()> {
    // Example 3-101: Roman Numerals as Identifiers (part 2)
    let expr = r#"<math><mrow><mfrac><mn>4</mn><mn>9</mn></mfrac><mo>÷</mo>
        <mfrac><mn>1</mn><mn>6</mn></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠲⠌⠔⠼⠨⠌⠹⠂⠌⠖⠼")?;
    return Ok(());
}

#[test]
fn ex_3_102() -> Result<()> {
    // Example 3-102: Lowercase Roman Numerals as Identifiers
    let expr = r#"<math><mfrac><mn>1</mn><mn>2</mn></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠆⠼")?;
    return Ok(());
}

#[test]
fn ex_3_102_2() -> Result<()> {
    // Example 3-102: Lowercase Roman Numerals as Identifiers (part 2)
    let expr = r#"<math><mfrac><mn>5</mn><mn>4</mn></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠢⠌⠲⠼")?;
    return Ok(());
}

#[test]
fn ex_3_102_3() -> Result<()> {
    // Example 3-102: Lowercase Roman Numerals as Identifiers (part 3)
    let expr = r#"<math><mfrac><mn>5</mn><mn>8</mn></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠢⠌⠦⠼")?;
    return Ok(());
}

#[test]
fn ex_3_102_4() -> Result<()> {
    // Example 3-102: Lowercase Roman Numerals as Identifiers (part 4)
    let expr = r#"<math><mfrac><mn>5</mn><mn>16</mn></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠢⠌⠂⠖⠼")?;
    return Ok(());
}

#[test]
fn ex_3_103() -> Result<()> {
    // Example 3-103: Roman Numerals in an Enclosed List
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">[</mo>
        <mrow><mi mathvariant="normal">i</mi><mspace></mspace></mrow><mo separator="true">,</mo>
        <mpadded lspace="0"><mi>ii</mi></mpadded><mo separator="true">,</mo><mpadded lspace="0"><mi>iii</mi></mpadded>
        <mo separator="true">,</mo><mpadded lspace="0"><mi>iv</mi></mpadded><mo separator="true">,</mo>
        <mrow><mi mathvariant="normal">v</mi><mspace></mspace></mrow>
        <mo fence="true" form="postfix" stretchy="false">]</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠷⠊⠠⠀⠊⠊⠠⠀⠊⠊⠊⠠⠀⠊⠧⠠⠀⠧⠈⠾")?;
    return Ok(());
}

#[test]
fn ex_3_104() -> Result<()> {
    // Example 3-104: Roman Numerals in an Equation
    let expr = r#"<math><mrow><mpadded lspace="0"><mi>vi</mi></mpadded><mo>+</mo>
        <mpadded lspace="0"><mi>iv</mi></mpadded><mo>=</mo><mrow><mi mathvariant="normal">x</mi>
        <mspace></mspace></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠧⠊⠬⠊⠧⠀⠨⠅⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_3_105() -> Result<()> {
    // Example 3-105: Roman Numerals in Equations
    let expr = r#"<math><mrow><mi>i</mi><mo>=</mo><mn>1</mn><mo separator="true">,</mo><mi>v</mi><mo>=</mo>
        <mn>5</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠊⠀⠨⠅⠀⠼⠂⠠⠀⠧⠀⠨⠅⠀⠼⠢")?;
    return Ok(());
}

#[test]
fn ex_3_105_1() -> Result<()> {
    // Example 3-105: Roman Numerals in Equations (part 1)
    let expr = r#"<math><mrow><mi>x</mi><mo>=</mo><mn>10</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠨⠅⠀⠼⠂⠴")?;
    return Ok(());
}

#[test]
fn ex_3_110() -> Result<()> {
    // Example 3-110: Large Number Grouped by Spacing
    let expr = r#"<math><mrow><mi>c</mi><mo>=</mo><mn>299</mn><mspace width="0.2222em"></mspace><mn>792</mn>
        <mspace width="0.2222em"></mspace><mn>458</mn><mspace width="0.1667em"></mspace>
        <mrow><mi mathvariant="normal">m</mi><mspace></mspace></mrow><mi>/</mi><mrow><mi mathvariant="normal">s</mi>
        <mspace></mspace></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠉⠀⠨⠅⠀⠼⠆⠔⠔⠀⠶⠔⠆⠀⠲⠢⠦⠀⠰⠍⠸⠌⠰⠎")?;
    return Ok(());
}

#[test]
fn ex_4_2() -> Result<()> {
    // Example 4-2: Abbreviated Function Names within Text
    let expr = r#"<math><mrow><mi>sin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝")?;
    return Ok(());
}

#[test]
fn ex_4_2_2() -> Result<()> {
    // Example 4-2: Abbreviated Function Names within Text (part 2)
    let expr = r#"<math><mrow><mi>cos</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow></math>"#;
    test_braille("Nemeth", expr, "⠉⠕⠎")?;
    return Ok(());
}

#[test]
fn ex_4_3() -> Result<()> {
    // Example 4-3: Chemical Element Symbol
    let expr = r#"<math><mi mathvariant="normal" intent=":chemical-element">C</mi></math>"#;
    test_braille("Nemeth", expr, "⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_4_3_2() -> Result<()> {
    // Example 4-3: Chemical Element Symbol (part 2)
    let expr = r#"<math><mpadded lspace="0"><mi>Ag</mi></mpadded></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠛")?;
    return Ok(());
}

#[test]
fn ex_4_3_3() -> Result<()> {
    // Example 4-3: Chemical Element Symbol (part 3)
    let expr = r#"<math><mpadded lspace="0"><mi>Br</mi></mpadded></math>"#;
    test_braille("Nemeth", expr, "⠠⠃⠗")?;
    return Ok(());
}

#[test]
fn ex_4_4() -> Result<()> {
    // Example 4-4: Fraction
    let expr = r#"<math><mrow><mn>1</mn><mi>/</mi><mn>2</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠆")?;
    return Ok(());
}

#[test]
fn ex_4_5() -> Result<()> {
    // Example 4-5: Fraction
    let expr = r#"<math><mfrac><mn>9</mn><mn>10</mn></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠔⠌⠂⠴⠼")?;
    return Ok(());
}

#[test]
fn ex_4_6() -> Result<()> {
    // Example 4-6: More than One Letter (in Technical Context)
    let expr = r#"<math><mrow><mi>A</mi><mi>B</mi><mi>C</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠠⠃⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_4_6_2() -> Result<()> {
    // Example 4-6: More than One Letter (in Technical Context) (part 2)
    let expr = r#"<math><mrow><mi>x</mi><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠽")?;
    return Ok(());
}

#[test]
fn ex_4_6_3() -> Result<()> {
    // Example 4-6: More than One Letter (in Technical Context) (part 3)
    let expr = r#"<math><mrow><mi>x</mi><mi>y</mi><mtext>-coordinate</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠽⠤⠉⠕⠕⠗⠙⠊⠝⠁⠞⠑")?;
    return Ok(());
}

#[test]
fn ex_4_6_4() -> Result<()> {
    // Example 4-6: More than One Letter (in Technical Context) (part 4)
    let expr = r#"<math><mrow><mi>b</mi><mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠃⠭")?;
    return Ok(());
}

#[test]
fn ex_4_7() -> Result<()> {
    // Example 4-7: Letter with Shape or Abbreviated Function Name
    let expr = r#"<math><mrow><mi>∠</mi><mi>B</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_4_7_2() -> Result<()> {
    // Example 4-7: Letter with Shape or Abbreviated Function Name (part 2)
    let expr = r#"<math><mrow><mrow><mi>log</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow>
        <mi>a</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠇⠕⠛⠀⠁")?;
    return Ok(());
}

#[test]
fn ex_4_8() -> Result<()> {
    // Example 4-8: Freestanding Percent Sign in Narrative
    let expr = r#"<math><mi>%</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_4_9() -> Result<()> {
    // Example 4-9: Degree Sign
    let expr = r#"<math><mrow><msup><mrow></mrow><mo form="prefix" stretchy="false">∘</mo></msup>
        <mrow><mi mathvariant="normal">F</mi><mspace></mspace></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠘⠨⠡⠐⠠⠋")?;
    return Ok(());
}

#[test]
fn ex_4_10() -> Result<()> {
    // Example 4-10: Prime
    let expr = r#"<math><mo>′</mo></math>"#;
    test_braille("Nemeth", expr, "⠄")?;
    return Ok(());
}

#[test]
fn ex_4_10_2() -> Result<()> {
    // Example 4-10: Prime (part 2)
    let expr = r#"<math><msup><mn>6</mn><mo lspace="0em" rspace="0em">′</mo></msup></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠄")?;
    return Ok(());
}

#[test]
fn ex_4_11() -> Result<()> {
    // Example 4-11: Dollar Sign
    let expr = r#"<math><mrow><mi>$</mi><mn>20</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠆⠴")?;
    return Ok(());
}

#[test]
fn ex_4_12() -> Result<()> {
    // Example 4-12: Freestanding Greek Letter in Narrative
    let expr = r#"<math><mi>β</mi></math>"#;
    test_braille("Nemeth", expr, "⠨⠃")?;
    return Ok(());
}

#[test]
fn ex_4_13() -> Result<()> {
    // Example 4-13: Partitioned Number
    let expr = r#"<math><mrow><mn>149</mn><mspace width="0.2222em"></mspace><mn>597</mn>
        <mspace width="0.2222em"></mspace><mn>870</mn><mspace width="0.2222em"></mspace><mn>700</mn>
        <mtext> m</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠲⠔⠀⠢⠔⠶⠀⠦⠶⠴⠀⠶⠴⠴⠀⠰⠍")?;
    return Ok(());
}

#[test]
fn ex_4_14() -> Result<()> {
    // Example 4-14: Probability Statement
    let expr = r#"<math><mrow><mi>P</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mtext>green</mtext>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠷⠛⠗⠑⠑⠝⠾")?;
    return Ok(());
}

#[test]
fn ex_4_15() -> Result<()> {
    // Example 4-15: Decimal Number and Slash Meaning "Per"
    let expr = r#"<math><mrow><mn>1.5</mn><mtext> </mtext><mpadded lspace="0"><mi>mi</mi></mpadded><mi>/</mi>
        <mrow><mi mathvariant="normal">h</mi><mspace></mspace></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠢⠀⠍⠊⠸⠌⠰⠓")?;
    return Ok(());
}

#[test]
fn ex_4_16() -> Result<()> {
    // Example 4-16: Whole Number and Slash Meaning "Per"
    let expr = r#"<math><mrow><mn>15</mn><mtext> </mtext><mpadded lspace="0"><mi>mi</mi></mpadded><mi>/</mi>
        <mrow><mi mathvariant="normal">h</mi><mspace></mspace></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠢⠀⠍⠊⠸⠌⠰⠓")?;
    return Ok(());
}

#[test]
fn ex_4_19() -> Result<()> {
    // Example 4-19: Title Containing a Mathematical Expression
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><msup><mi>χ</mi><mn>2</mn></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠨⠯⠘⠆⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_4_21() -> Result<()> {
    // Example 4-21: Transcriber's Note
    let expr = r#"<math><mo>⫮</mo></math>"#;
    test_braille("Nemeth", expr, "⠌⠳")?;
    return Ok(());
}

#[test]
fn ex_4_21_2() -> Result<()> {
    // Example 4-21: Transcriber's Note (part 2)
    let expr = r#"<math><mn>13</mn><mo>⫮</mo><mn>24</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠒⠌⠳⠆⠲")?;
    return Ok(());
}

#[test]
fn ex_4_22() -> Result<()> {
    // Example 4-22: Abbreviated Unit of Measure
    let expr = r#"<math><mrow><mn>1</mn><mi>/</mi><mn>2</mn><mtext> in.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠆⠀⠊⠝⠲")?;
    return Ok(());
}

#[test]
fn ex_4_22_2() -> Result<()> {
    // Example 4-22: Abbreviated Unit of Measure (part 2)
    let expr = r#"<math><mrow><mn>4</mn><mtext> </mtext><mi>μ</mi><mrow><mi mathvariant="normal">g</mi>
        <mspace></mspace></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠀⠨⠍⠛")?;
    return Ok(());
}

#[test]
fn ex_4_22_3() -> Result<()> {
    // Example 4-22: Abbreviated Unit of Measure (part 3)
    let expr = r#"<math><mrow><mn>3.5</mn><mtext> cu. yards</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠢⠀⠉⠥⠲⠀⠽⠁⠗⠙⠎")?;
    return Ok(());
}

#[test]
fn ex_4_24() -> Result<()> {
    // Example 4-24: Digital Time in a Math Expression
    let expr = r#"<math><mrow><mn>3</mn><mo lspace="0em" rspace="0em">:</mo><mn>30</mn><mo>+</mo><mn>15</mn>
        <mtext> minutes</mtext><mo>=</mo><mn>3</mn><mo lspace="0em" rspace="0em">:</mo><mn>45</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠸⠒⠼⠒⠴⠬⠂⠢⠀⠍⠊⠝⠥⠞⠑⠎⠀⠨⠅⠀⠼⠒⠸⠒⠼⠲⠢")?;
    return Ok(());
}

#[test]
fn ex_4_26() -> Result<()> {
    // Example 4-26: Unmodified Number in Nemeth Context
    let expr = r#"<math><mrow><mn>7</mn><mo separator="true">,</mo><mo form="prefix" stretchy="false">−</mo><mn>4</mn>
        <mo separator="true">,</mo><mn>9</mn><mo separator="true">,</mo><mo form="prefix" stretchy="false">−</mo>
        <mn>7</mn><mo separator="true">,</mo><mo form="prefix" stretchy="false">−</mo><mn>2</mn>
        <mo separator="true">,</mo><mn>5</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠶⠠⠀⠤⠼⠲⠠⠀⠼⠔⠠⠀⠤⠼⠶⠠⠀⠤⠼⠆⠠⠀⠼⠢")?;
    return Ok(());
}

#[test]
fn ex_4_27() -> Result<()> {
    // Example 4-27: Modified Numbers (Nemeth)
    let expr = r#"<math><mn>50</mn><mi>¢</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠴⠈⠉")?;
    return Ok(());
}

#[test]
fn ex_4_27_2() -> Result<()> {
    // Example 4-27: Modified Numbers (Nemeth) (part 2)
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">−</mo><mn>5</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠤⠼⠢")?;
    return Ok(());
}

#[test]
fn ex_4_27_4() -> Result<()> {
    // Example 4-27: Modified Numbers (Nemeth) (part 4)
    let expr = r#"<math><msup><mn>20</mn><mo>∘</mo></msup></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠴⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_4_28() -> Result<()> {
    // Example 4-28: Math Comma Between Numbers
    let expr = r#"<math><mrow><mn>3.5</mn><mo separator="true">,</mo><mn>4</mn><mo separator="true">,</mo><mn>4.5</mn>
        <mo separator="true">,</mo><mn>5</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠢⠠⠀⠼⠲⠠⠀⠼⠲⠨⠢⠠⠀⠼⠢")?;
    return Ok(());
}

#[test]
fn ex_4_29() -> Result<()> {
    // Example 4-29: Literary Punctuation Inside the Switches
    let expr = r#"<math><mrow><mn>3.5</mn><mtext> ft.</mtext><mo separator="true">,</mo><mn>4</mn><mtext> ft.</mtext>
        <mo separator="true">,</mo><mn>4.5</mn><mtext> ft.</mtext><mo separator="true">,</mo><mn>5</mn>
        <mtext> ft.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠢⠀⠋⠞⠲⠂⠀⠼⠲⠀⠋⠞⠲⠂⠀⠼⠲⠨⠢⠀⠋⠞⠲⠂⠀⠼⠢⠀⠋⠞⠲")?;
    return Ok(());
}

#[test]
fn ex_4_30() -> Result<()> {
    // Example 4-30: Parentheses Enclosing a Fraction
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="true">(</mo><mfrac><mn>1</mn><mn>2</mn></mfrac>
        <mo fence="true" form="postfix" stretchy="true">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠹⠂⠌⠆⠼⠾")?;
    return Ok(());
}

#[test]
fn ex_4_31() -> Result<()> {
    // Example 4-31: Punctuation Outside the Nemeth Terminator
    let expr = r#"<math><mrow><mn>2</mn><mo>+</mo><mn>2</mn><mo>=</mo><mn>4</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠬⠆⠀⠨⠅⠀⠼⠲")?;
    return Ok(());
}

#[test]
fn ex_4_33() -> Result<()> {
    // Example 4-33: Modified Letter (Nemeth)
    let expr = r#"<math><msup><mi>x</mi><mn>2</mn></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_4_33_2() -> Result<()> {
    // Example 4-33: Modified Letter (Nemeth) (part 2)
    let expr = r#"<math><msup><mi>A</mi><mo lspace="0em" rspace="0em">′</mo></msup></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠄")?;
    return Ok(());
}

#[test]
fn ex_4_34() -> Result<()> {
    // Example 4-34: Letter Associated with a Math Item (Nemeth)
    let expr = r#"<math><mrow><mi>∠</mi><mi>X</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠠⠭")?;
    return Ok(());
}

#[test]
fn ex_4_34_1() -> Result<()> {
    // Example 4-34: Letter Associated with a Math Item (Nemeth) (part 1)
    let expr = r#"<math><msup><mn>90</mn><mo>∘</mo></msup></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠴⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_4_34_2() -> Result<()> {
    // Example 4-34: Letter Associated with a Math Item (Nemeth) (part 2)
    let expr = r#"<math><mrow><mrow><mi>csc</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow>
        <mi>A</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠉⠎⠉⠀⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_4_35() -> Result<()> {
    // Example 4-35: Letter(s) Associated with a Word (UEB)
    let expr = r#"<math><mrow><mi>A</mi><mi>B</mi><mi>C</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠠⠃⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_4_35_1() -> Result<()> {
    // Example 4-35: Letter(s) Associated with a Word (UEB) (part 1)
    let expr = r#"<math><mrow><mi>A</mi><mi>B</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_4_36() -> Result<()> {
    // Example 4-36: Number and Letter with Typeform Modification
    let expr = r#"<math><mrow><mi>p</mi><mi>𝐯</mi><mo>=</mo><mn>𝟎</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠏⠸⠰⠧⠀⠨⠅⠀⠸⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_4_36_1() -> Result<()> {
    // Example 4-36: Number and Letter with Typeform Modification (part 1)
    let expr = r#"<math><mi>𝐯</mi></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠧")?;
    return Ok(());
}

#[test]
fn ex_4_36_2() -> Result<()> {
    // Example 4-36: Number and Letter with Typeform Modification (part 2)
    let expr = r#"<math><mn>𝟎</mn></math>"#;
    test_braille("Nemeth", expr, "⠸⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_4_37() -> Result<()> {
    // Example 4-37: Math Expression within Bold Phrase
    let expr = r#"<math><mrow><mi>a</mi><mi>b</mi><mo>=</mo><mi>b</mi><mi>a</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠃⠀⠨⠅⠀⠃⠁")?;
    return Ok(());
}

#[test]
fn ex_4_38() -> Result<()> {
    // Example 4-38: Capitalization with UEB and Nemeth
    let expr = r#"<math><mrow><mi>x</mi><mo>−</mo><mn>4</mn><mi>y</mi><mo>=</mo><mn>12</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠤⠲⠽⠀⠨⠅⠀⠼⠂⠆")?;
    return Ok(());
}

#[test]
fn ex_4_39() -> Result<()> {
    // Example 4-39: Two Words Between Math Expressions (UEB)
    let expr = r#"<math><mn>2.5</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠨⠢")?;
    return Ok(());
}

#[test]
fn ex_4_39_2() -> Result<()> {
    // Example 4-39: Two Words Between Math Expressions (UEB) (part 2)
    let expr = r#"<math><mn>3.5</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠢")?;
    return Ok(());
}

#[test]
fn ex_4_41() -> Result<()> {
    // Example 4-41: Two Words Separated by a Slash
    let expr = r#"<math><mo form="prefix" stretchy="false" lspace="0em" rspace="0em">+</mo></math>"#;
    test_braille("Nemeth", expr, "⠬")?;
    return Ok(());
}

#[test]
fn ex_4_41_2() -> Result<()> {
    // Example 4-41: Two Words Separated by a Slash (part 2)
    let expr = r#"<math><mo form="prefix" stretchy="false" lspace="0em" rspace="0em">±</mo></math>"#;
    test_braille("Nemeth", expr, "⠬⠤")?;
    return Ok(());
}

#[test]
fn ex_4_42() -> Result<()> {
    // Example 4-42: Two Words Separated by a Dash
    let expr = r#"<math><mn>9.4</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠨⠲")?;
    return Ok(());
}

#[test]
fn ex_4_42_2() -> Result<()> {
    // Example 4-42: Two Words Separated by a Dash (part 2)
    let expr = r#"<math><mn>9.5</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠨⠢")?;
    return Ok(());
}

#[test]
fn ex_4_43() -> Result<()> {
    // Example 4-43: Words in a Math Equation
    let expr = r#"<math><mrow><mn>20</mn><mtext> bags of red marbles</mtext><mo>+</mo><mn>10</mn>
        <mtext> bags of blue marbles</mtext><mo>=</mo><mo form="postfix" stretchy="false">?</mo>
        <mtext> total marbles</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠴⠀⠃⠁⠛⠎⠀⠕⠋⠀⠗⠑⠙⠀⠍⠁⠗⠃⠇⠑⠎⠀⠬⠂⠴⠀⠃⠁⠛⠎⠀⠕⠋⠀⠃⠇⠥⠑⠀⠍⠁⠗⠃⠇⠑⠎⠀⠨⠅⠀⠿⠀⠞⠕⠞⠁⠇⠀⠍⠁⠗⠃⠇⠑⠎")?;
    return Ok(());
}

#[test]
fn ex_4_44() -> Result<()> {
    // Example 4-44: One Word in a Math Equation
    let expr = r#"<math><mrow><mn>25</mn><mi>%</mi><mtext> of </mtext><mi>$</mi><mn>2.00</mn><mo>=</mo><mi>$</mi>
        <mn>.50</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠢⠈⠴⠀⠕⠋⠀⠈⠎⠆⠨⠴⠴⠀⠨⠅⠀⠈⠎⠨⠢⠴")?;
    return Ok(());
}

#[test]
fn ex_4_45() -> Result<()> {
    // Example 4-45: Function Name in Math Context
    let expr = r#"<math><mrow><mtext>Sine </mtext><mi>θ</mi><mo>=</mo>
        <mfrac><mtext>opposite</mtext><mtext>hypotenuse</mtext></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠎⠊⠝⠑⠀⠨⠹⠀⠨⠅⠀⠹⠕⠏⠏⠕⠎⠊⠞⠑⠌⠓⠽⠏⠕⠞⠑⠝⠥⠎⠑⠼")?;
    return Ok(());
}

#[test]
fn ex_4_46() -> Result<()> {
    // Example 4-46: One Word Between Math Expressions
    let expr = r#"<math><msup><mn>10</mn><mn>7</mn></msup></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠘⠶")?;
    return Ok(());
}

#[test]
fn ex_4_46_1() -> Result<()> {
    // Example 4-46: One Word Between Math Expressions (part 1)
    let expr = r#"<math><msup><mn>10</mn><mrow><mo form="prefix" stretchy="false" lspace="0em" rspace="0em">−</mo>
        <mn>7</mn></mrow></msup></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠘⠤⠶")?;
    return Ok(());
}

#[test]
fn ex_4_47() -> Result<()> {
    // Example 4-47: Single-Word Switch Between Math Expressions
    let expr = r#"<math><mrow><mn>25</mn><mi>%</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠢⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_4_47_1() -> Result<()> {
    // Example 4-47: Single-Word Switch Between Math Expressions (part 1)
    let expr = r#"<math><mrow><mi>$</mi><mn>2.00</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠆⠨⠴⠴")?;
    return Ok(());
}

#[test]
fn ex_4_47_2() -> Result<()> {
    // Example 4-47: Single-Word Switch Between Math Expressions (part 2)
    let expr = r#"<math><mrow><mi>$</mi><mn>.50</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠨⠢⠴")?;
    return Ok(());
}

#[test]
fn ex_4_48() -> Result<()> {
    // Example 4-48: Word Instead of Math Symbol
    let expr = r#"<math><mrow><mn>2.5</mn><mtext> in.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠨⠢⠀⠊⠝⠲")?;
    return Ok(());
}

#[test]
fn ex_4_48_1() -> Result<()> {
    // Example 4-48: Word Instead of Math Symbol (part 1)
    let expr = r#"<math><mrow><mn>3.5</mn><mtext> in.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠢⠀⠊⠝⠲")?;
    return Ok(());
}

#[test]
fn ex_4_49() -> Result<()> {
    // Example 4-49: Hyphenated Word Between Math Expressions
    let expr = r#"<math><mrow><mn>1</mn><mi>/</mi><mn>5</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠢")?;
    return Ok(());
}

#[test]
fn ex_4_49_1() -> Result<()> {
    // Example 4-49: Hyphenated Word Between Math Expressions (part 1)
    let expr = r#"<math><mrow><mn>1</mn><mi>/</mi><mn>6</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠖")?;
    return Ok(());
}

#[test]
fn ex_4_50() -> Result<()> {
    // Example 4-50: Abbreviation Between Math Expressions
    let expr = r#"<math><mrow><mn>10.0</mn><mtext> yd.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠨⠴⠀⠽⠙⠲")?;
    return Ok(());
}

#[test]
fn ex_4_50_1() -> Result<()> {
    // Example 4-50: Abbreviation Between Math Expressions (part 1)
    let expr = r#"<math><mrow><mn>30.0</mn><mtext> ft.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠴⠨⠴⠀⠋⠞⠲")?;
    return Ok(());
}

#[test]
fn ex_4_51() -> Result<()> {
    // Example 4-51: Bold Word Between Math Expressions
    let expr = r#"<math><mrow><mi>a</mi><mi>c</mi><mo>=</mo><mn>12</mn><mo separator="true">,</mo><mi>b</mi><mi>d</mi>
        <mo>=</mo><mo form="prefix" stretchy="false">−</mo><mn>10</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠉⠀⠨⠅⠀⠼⠂⠆⠠⠀⠃⠙⠀⠨⠅⠀⠤⠼⠂⠴")?;
    return Ok(());
}

#[test]
fn ex_4_51_1() -> Result<()> {
    // Example 4-51: Bold Word Between Math Expressions (part 1)
    let expr = r#"<math><mrow><mi>a</mi><mi>d</mi><mo>+</mo><mi>b</mi><mi>c</mi><mo>=</mo><mn>7</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠙⠬⠃⠉⠀⠨⠅⠀⠼⠶")?;
    return Ok(());
}

#[test]
fn ex_4_52() -> Result<()> {
    // Example 4-52: Single Word with Grouping Symbol
    let expr = r#"<math><mn>17.3</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠶⠨⠒")?;
    return Ok(());
}

#[test]
fn ex_4_52_2() -> Result<()> {
    // Example 4-52: Single Word with Grouping Symbol (part 2)
    let expr = r#"<math><mn>1.73</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠶⠒")?;
    return Ok(());
}

#[test]
fn ex_4_53() -> Result<()> {
    // Example 4-53: Page Change Indicator
    let expr = r#"<math><mrow><mn>15</mn><mo lspace="0.2222em" rspace="0.2222em">:</mo><mn>9</mn>
        <mo separator="true">,</mo><mn>10</mn><mo lspace="0.2222em" rspace="0.2222em">:</mo><mn>6</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠢⠀⠐⠂⠀⠼⠔⠠⠀⠼⠂⠴⠀⠐⠂⠀⠼⠖")?;
    return Ok(());
}

#[test]
fn ex_4_53_1() -> Result<()> {
    // Example 4-53: Page Change Indicator (part 1)
    let expr = r#"<math><mrow><mn>5</mn><mo lspace="0.2222em" rspace="0.2222em">:</mo><mn>3</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠀⠐⠂⠀⠼⠒")?;
    return Ok(());
}

#[test]
fn ex_4_54() -> Result<()> {
    // Example 4-54: Icon in Nemeth Context
    let expr = r#"<math><msup><mi>x</mi><mn>2</mn></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_4_54_1() -> Result<()> {
    // Example 4-54: Icon in Nemeth Context (part 1)
    let expr = r#"<math><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠬⠽")?;
    return Ok(());
}

#[test]
fn ex_4_55() -> Result<()> {
    // Example 4-55: Code Switching for Embedded Math
    let expr = r#"<math><mrow><mn>3</mn><mi>x</mi><mo>−</mo><mn>7</mn><mo>=</mo><mn>21</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠭⠤⠶⠀⠨⠅⠀⠼⠆⠂")?;
    return Ok(());
}

#[test]
fn ex_4_56() -> Result<()> {
    // Example 4-56: Placement of Terminator with Punctuation
    let expr = r#"<math><mrow><mi>|</mi><mi>P</mi><mi>Q</mi><mi>|</mi><mo>=</mo>
        <msqrt><mrow><msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>1</mn><mo>−</mo><mn>2</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>2</mn></msup><mo>+</mo>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mo form="prefix" stretchy="false">−</mo>
        <mn>3</mn><mo>+</mo><mn>1</mn><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>2</mn></msup>
        <mo>+</mo><msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>5</mn><mo>−</mo><mn>7</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>2</mn></msup></mrow></msqrt></mrow></math>"#;
    test_braille("Nemeth", expr, "⠳⠠⠏⠠⠟⠳⠀⠨⠅⠀⠜⠷⠂⠤⠆⠾⠘⠆⠐⠬⠷⠤⠒⠬⠂⠾⠘⠆⠐⠬⠷⠢⠤⠶⠾⠘⠆⠐⠻")?;
    return Ok(());
}

#[test]
fn ex_4_58() -> Result<()> {
    // Example 4-58: Code Switching for Short Displayed Math
    let expr = r#"<math><mrow><mi>v</mi><mo>=</mo>
        <mfrac><mrow><mi>h</mi><mo>+</mo><mn>16</mn><msup><mi>t</mi><mn>2</mn></msup></mrow><mi>t</mi></mfrac></mrow>
        </math>"#;
    test_braille("Nemeth", expr, "⠧⠀⠨⠅⠀⠹⠓⠬⠂⠖⠞⠘⠆⠐⠌⠞⠼")?;
    return Ok(());
}

#[test]
fn ex_4_59() -> Result<()> {
    // Example 4-59: Code Switching for Displayed Math with Runover
    let expr = r#"<math><mrow><mtext>Average Speed</mtext><mo>=</mo>
        <mfrac><mtext>Distance</mtext><mtext>Elapsed Time</mtext></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠧⠑⠗⠁⠛⠑⠀⠠⠎⠏⠑⠑⠙⠀⠨⠅⠀⠹⠠⠙⠊⠎⠞⠁⠝⠉⠑⠌⠠⠑⠇⠁⠏⠎⠑⠙⠀⠠⠞⠊⠍⠑⠼")?;
    return Ok(());
}

#[test]
fn ex_4_60() -> Result<()> {
    // Example 4-60: Opening Code Switch Before Identifiers
    let expr = r#"<math><mrow><mfrac><mn>2</mn><mn>5</mn></mfrac><mo>+</mo><mfrac><mn>5</mn><mn>2</mn></mfrac><mo>=</mo>
        <mspace width="2em"></mspace></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠆⠌⠢⠼⠬⠹⠢⠌⠆⠼⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_4_60_1() -> Result<()> {
    // Example 4-60: Opening Code Switch Before Identifiers (part 1)
    let expr = r#"<math><mrow><mfrac><mn>12</mn><mn>5</mn></mfrac><mo>−</mo><mfrac><mn>9</mn><mn>5</mn></mfrac>
        <mo>=</mo><mspace width="2em"></mspace></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠆⠌⠢⠼⠤⠹⠔⠌⠢⠼⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_4_60_2() -> Result<()> {
    // Example 4-60: Opening Code Switch Before Identifiers (part 2)
    let expr = r#"<math><mrow><mfrac><mn>14</mn><mn>5</mn></mfrac><mo>−</mo><mfrac><mn>8</mn><mn>9</mn></mfrac>
        <mo>=</mo><mspace width="2em"></mspace></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠲⠌⠢⠼⠤⠹⠦⠌⠔⠼⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_4_60_3() -> Result<()> {
    // Example 4-60: Opening Code Switch Before Identifiers (part 3)
    let expr = r#"<math><mrow><mfrac><mn>2</mn><mn>15</mn></mfrac><mo>+</mo><mfrac><mn>24</mn><mn>15</mn></mfrac>
        <mo>=</mo><mspace width="2em"></mspace></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠆⠌⠂⠢⠼⠬⠹⠆⠲⠌⠂⠢⠼⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_4_61() -> Result<()> {
    // Example 4-61: Code Switches and Spatial Math
    let expr = r#"<math><mrow><mi>x</mi><mo>+</mo><mn>3</mn><mi>y</mi><mo>=</mo><mn>6</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠬⠒⠽⠀⠨⠅⠀⠼⠖")?;
    return Ok(());
}

#[test]
fn ex_4_61_1() -> Result<()> {
    // Example 4-61: Code Switches and Spatial Math (part 1)
    let expr = r#"<math><mrow><mn>2</mn><mi>x</mi><mo>+</mo><mn>8</mn><mi>y</mi><mo>=</mo>
        <mo form="prefix" stretchy="false">−</mo><mn>12</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠭⠬⠦⠽⠀⠨⠅⠀⠤⠼⠂⠆")?;
    return Ok(());
}

#[test]
fn ex_4_64() -> Result<()> {
    // Example 4-64: Nemeth Code Continues
    let expr = r#"<math><mrow><mi>f</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo>
        <msqrt><mrow><mi>x</mi><mo>+</mo><mn>2</mn></mrow></msqrt></mrow></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠭⠾⠀⠨⠅⠀⠜⠭⠬⠆⠻")?;
    return Ok(());
}

#[test]
fn ex_4_64_1() -> Result<()> {
    // Example 4-64: Nemeth Code Continues (part 1)
    let expr = r#"<math><mrow><mi>g</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo><mn>3</mn><mi>x</mi><mo>−</mo>
        <mn>1</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠛⠷⠭⠾⠀⠨⠅⠀⠼⠒⠭⠤⠂")?;
    return Ok(());
}

#[test]
fn ex_4_64_2() -> Result<()> {
    // Example 4-64: Nemeth Code Continues (part 2)
    let expr = r#"<math><mrow><mi>f</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>7</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠶⠾")?;
    return Ok(());
}

#[test]
fn ex_4_64_3() -> Result<()> {
    // Example 4-64: Nemeth Code Continues (part 3)
    let expr = r#"<math><mrow><mi>g</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>2</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠛⠷⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_4_64_4() -> Result<()> {
    // Example 4-64: Nemeth Code Continues (part 4)
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>f</mi><mo>∘</mo><mi>g</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>2</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠋⠨⠡⠛⠾⠷⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_4_65() -> Result<()> {
    // Example 4-65: Grouping Symbols in the Same Code
    let expr = r#"<math><mrow><mn>2</mn><mi>x</mi><mo>=</mo><mi>x</mi><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠭⠀⠨⠅⠀⠭⠽")?;
    return Ok(());
}

#[test]
fn ex_4_65_4() -> Result<()> {
    // Example 4-65: Grouping Symbols in the Same Code (part 4)
    let expr = r#"<math><mrow><mi>x</mi><mo>≠</mo><mn>0</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠌⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_4_65_5() -> Result<()> {
    // Example 4-65: Grouping Symbols in the Same Code (part 5)
    let expr = r#"<math><mrow><mi>y</mi><mo>=</mo><mn>2</mn><mi>z</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠽⠀⠨⠅⠀⠼⠆⠵")?;
    return Ok(());
}

#[test]
fn ex_4_66() -> Result<()> {
    // Example 4-66: Remarks in UEB
    let expr = r#"<math><mrow><mi>A</mi><mi>x</mi><mo>+</mo><mi>B</mi><mi>y</mi><mo>=</mo><mi>C</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠭⠬⠠⠃⠽⠀⠨⠅⠀⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_4_66_2() -> Result<()> {
    // Example 4-66: Remarks in UEB (part 2)
    let expr = r#"<math><mrow><mn>4</mn><mi>x</mi><mo>+</mo><mn>5</mn><mi>y</mi><mo>=</mo><mi>C</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠭⠬⠢⠽⠀⠨⠅⠀⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_4_66_3() -> Result<()> {
    // Example 4-66: Remarks in UEB (part 3)
    let expr = r#"<math><mrow><mn>4</mn><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>3</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>+</mo><mn>5</mn>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>1</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo><mi>C</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠷⠒⠾⠬⠢⠷⠂⠾⠀⠨⠅⠀⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_4_66_4() -> Result<()> {
    // Example 4-66: Remarks in UEB (part 4)
    let expr = r#"<math><mrow><mn>12</mn><mo>+</mo><mn>5</mn><mo>=</mo><mi>C</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠬⠢⠀⠨⠅⠀⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_4_66_5() -> Result<()> {
    // Example 4-66: Remarks in UEB (part 5)
    let expr = r#"<math><mrow><mn>17</mn><mo>=</mo><mi>C</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠶⠀⠨⠅⠀⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_4_69() -> Result<()> {
    // Example 4-69: Table Preceded and Followed by Math
    let expr = r#"<math><mrow><mi>f</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo><mn>2</mn><mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠭⠾⠀⠨⠅⠀⠼⠆⠭")?;
    return Ok(());
}

#[test]
fn ex_4_69_1() -> Result<()> {
    // Example 4-69: Table Preceded and Followed by Math (part 1)
    let expr = r#"<math><mrow><mi>f</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo>
        <mo form="prefix" stretchy="false">−</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠭⠾⠀⠨⠅⠀⠤⠭⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_5_1() -> Result<()> {
    // Example 5-1: German Capitalized Ah
    let expr = r#"<math><mi>𝔄</mi></math>"#;
    test_braille("Nemeth", expr, "⠸⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_5_2() -> Result<()> {
    // Example 5-2: Greek Capitalized Gamma
    let expr = r#"<math><mrow><mi mathvariant="normal">Γ</mi><mspace></mspace></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠠⠛")?;
    return Ok(());
}

#[test]
fn ex_5_3() -> Result<()> {
    // Example 5-3: Sentence Beginning with Lowercase Letter
    let expr = r#"<math><mrow><mi>x</mi><mo>−</mo><mn>1</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠤⠂")?;
    return Ok(());
}

#[test]
fn ex_5_4() -> Result<()> {
    // Example 5-4: Three-Letter Sequence
    let expr = r#"<math><mrow><mi>△</mi><mi>A</mi><mi>B</mi><mi>C</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠀⠠⠁⠠⠃⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_5_5() -> Result<()> {
    // Example 5-5: Abbreviation with Capital Letters
    let expr = r#"<math><mrow><mpadded lspace="0"><mi>SD</mi></mpadded><mo>=</mo><mn>1.9</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠠⠎⠙⠀⠨⠅⠀⠼⠂⠨⠔")?;
    return Ok(());
}

#[test]
fn ex_5_6() -> Result<()> {
    // Example 5-6: Capitalized Roman Numerals
    let expr = r#"<math><mrow><mpadded lspace="0"><mi>III</mi></mpadded><mo>+</mo><mrow><mi mathvariant="normal">V</mi>
        <mspace></mspace></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠠⠊⠊⠊⠬⠠⠧")?;
    return Ok(());
}

#[test]
fn ex_6_1() -> Result<()> {
    // Example 6-1: Greek Letters
    let expr = r#"<math><mi>α</mi></math>"#;
    test_braille("Nemeth", expr, "⠨⠁")?;
    return Ok(());
}

#[test]
fn ex_6_1_2() -> Result<()> {
    // Example 6-1: Greek Letters (part 2)
    let expr = r#"<math><mrow><mi mathvariant="normal">Σ</mi><mspace></mspace></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠠⠎")?;
    return Ok(());
}

#[test]
fn ex_6_1_3() -> Result<()> {
    // Example 6-1: Greek Letters (part 3)
    let expr = r#"<math><mi>π</mi></math>"#;
    test_braille("Nemeth", expr, "⠨⠏")?;
    return Ok(());
}

#[test]
fn ex_6_2() -> Result<()> {
    // Example 6-2: German Letters
    let expr = r#"<math><mi>𝔳</mi></math>"#;
    test_braille("Nemeth", expr, "⠸⠧")?;
    return Ok(());
}

#[test]
fn ex_6_2_2() -> Result<()> {
    // Example 6-2: German Letters (part 2)
    let expr = r#"<math><mi>𝔙</mi></math>"#;
    test_braille("Nemeth", expr, "⠸⠠⠧")?;
    return Ok(());
}

#[test]
fn ex_6_3() -> Result<()> {
    // Example 6-3: Hebrew Letter
    let expr = r#"<math><msub><mi>ℵ</mi><mn>0</mn></msub></math>"#;
    test_braille("Nemeth", expr, "⠠⠠⠁⠴")?;
    return Ok(());
}

#[test]
fn ex_6_4() -> Result<()> {
    // Example 6-4: Russian Letters
    let expr = r#"<math><mi>л</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠈⠇")?;
    return Ok(());
}

#[test]
fn ex_6_4_2() -> Result<()> {
    // Example 6-4: Russian Letters (part 2)
    let expr = r#"<math><mi>Л</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠈⠠⠇")?;
    return Ok(());
}

#[test]
fn ex_6_5() -> Result<()> {
    // Example 6-5: Alternate Greek Letter Form
    let expr = r#"<math><mi>φ</mi></math>"#;
    test_braille("Nemeth", expr, "⠨⠈⠋")?;
    return Ok(());
}

#[test]
fn ex_6_6() -> Result<()> {
    // Example 6-6: Greek Lowercase Letters
    let expr = r#"<math><mrow><mi>α</mi><mi>β</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠁⠨⠃")?;
    return Ok(());
}

#[test]
fn ex_6_7() -> Result<()> {
    // Example 6-7: German and Greek Letters in a Math Expression
    let expr = r#"<math><mrow><mi>𝔊</mi><mi>γ</mi><mo>+</mo><mi>𝔙</mi><mi>β</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠸⠠⠛⠨⠛⠬⠸⠠⠧⠨⠃")?;
    return Ok(());
}

#[test]
fn ex_6_8() -> Result<()> {
    // Example 6-8: Single letter in a Mathematical Series
    let expr = r#"<math><mrow><mi>n</mi><mo separator="true">,</mo><msub><mi>n</mi><mn>1</mn></msub>
        <mo separator="true">,</mo><msub><mi>n</mi><mn>2</mn></msub><mo separator="true">,</mo><mi>s</mi>
        <mo separator="true">,</mo><msub><mi>s</mi><mn>1</mn></msub><mo separator="true">,</mo>
        <msub><mi>s</mi><mn>2</mn></msub></mrow></math>"#;
    test_braille("Nemeth", expr, "⠰⠝⠠⠀⠝⠂⠠⠀⠝⠆⠠⠀⠰⠎⠠⠀⠎⠂⠠⠀⠎⠆")?;
    return Ok(());
}

#[test]
fn ex_6_9() -> Result<()> {
    // Example 6-9: Single-Letter Identifiers
    let expr = r#"<math><mrow><mn>7.6</mn><mi>%</mi><mo>=</mo><mspace width="2em"></mspace></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠶⠨⠖⠈⠴⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_6_9_1() -> Result<()> {
    // Example 6-9: Single-Letter Identifiers (part 1)
    let expr = r#"<math><mn>7.6</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠶⠨⠖")?;
    return Ok(());
}

#[test]
fn ex_6_9_2() -> Result<()> {
    // Example 6-9: Single-Letter Identifiers (part 2)
    let expr = r#"<math><mn>.076</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠴⠶⠖")?;
    return Ok(());
}

#[test]
fn ex_6_9_3() -> Result<()> {
    // Example 6-9: Single-Letter Identifiers (part 3)
    let expr = r#"<math><mn>.76</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠶⠖")?;
    return Ok(());
}

#[test]
fn ex_6_12() -> Result<()> {
    // Example 6-12: English Letters in Several Typeforms
    let expr = r#"<math><mrow><mi>𝐀</mi><mi>𝐁</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠠⠁⠸⠰⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_6_12_2() -> Result<()> {
    // Example 6-12: English Letters in Several Typeforms (part 2)
    let expr = r#"<math><mi mathvariant="italic">a</mi><mi mathvariant="italic">b</mi></math>"#;
    test_braille("Nemeth", expr, "⠨⠰⠁⠨⠰⠃")?;
    return Ok(());
}

#[test]
fn ex_6_12_3() -> Result<()> {
    // Example 6-12: English Letters in Several Typeforms (part 3)
    let expr = r#"<math><mrow><mi>ℯ</mi><mi>𝒻</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠰⠑⠈⠰⠋")?;
    return Ok(());
}

#[test]
fn ex_6_13() -> Result<()> {
    // Example 6-13: Bold X (Nemeth) vs. Regular x (UEB)
    let expr = r#"<math><mi>𝐗</mi></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠠⠭")?;
    return Ok(());
}

#[test]
fn ex_6_14() -> Result<()> {
    // Example 6-14: Letter Combinations
    let expr = r#"<math><mrow><mi>a</mi><mi>b</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠃")?;
    return Ok(());
}

#[test]
fn ex_6_14_2() -> Result<()> {
    // Example 6-14: Letter Combinations (part 2)
    let expr = r#"<math><mrow><mi>c</mi><mi>d</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠉⠙")?;
    return Ok(());
}

#[test]
fn ex_6_15() -> Result<()> {
    // Example 6-15: Letter Following an Abbreviated Function Name
    let expr = r#"<math><mrow><mrow><mi>cos</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow>
        <mi>A</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠉⠕⠎⠀⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_6_16() -> Result<()> {
    // Example 6-16: Letter Following Function Name
    let expr = r#"<math><mrow><mtext>cosine </mtext><mi>A</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠉⠕⠎⠊⠝⠑⠀⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_6_17() -> Result<()> {
    // Example 6-17: Letter Following an Abbreviated Function Name
    let expr = r#"<math><msup><mi>e</mi><mrow><mrow><mi>sin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow>
        <mi>x</mi></mrow></msup></math>"#;
    test_braille("Nemeth", expr, "⠑⠘⠎⠊⠝⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_6_18() -> Result<()> {
    // Example 6-18: Letter Following a Sign of Shape
    let expr = r#"<math><mrow><mi>∠</mi><mi>C</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_6_19() -> Result<()> {
    // Example 6-19: Shape as Sign of Omission
    let expr = r#"<math><mi>x</mi><mo intent="blank">□</mo><mi>y</mi></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠫⠲⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_6_20() -> Result<()> {
    // Example 6-20: Sign of Shape with Plural Ending
    let expr = r#"<math><mrow><mo>∠</mo><mtext>s</mtext></mrow><mi>C</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠎⠀⠰⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_6_23() -> Result<()> {
    // Example 6-23: Single Letters in an Enclosed List
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>a</mi>
        <mo separator="true">,</mo><mn>2</mn><mi>x</mi><mo separator="true">,</mo><mi>b</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠁⠠⠀⠆⠭⠠⠀⠃⠾")?;
    return Ok(());
}

#[test]
fn ex_6_24() -> Result<()> {
    // Example 6-24: Single Letters in an Enclosed List
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>0</mn>
        <mo separator="true">,</mo><mi>a</mi><mo separator="true">,</mo><mn>1</mn><mo separator="true">,</mo><mi>b</mi>
        <mo separator="true">,</mo><mn>2</mn><mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠴⠠⠀⠁⠠⠀⠂⠠⠀⠃⠠⠀⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_6_25() -> Result<()> {
    // Example 6-25: Single Letters in Set Notation
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">{</mo><mi>a</mi>
        <mo separator="true">,</mo><mi>b</mi><mo separator="true">,</mo><mi>c</mi><mo separator="true">,</mo><mi>d</mi>
        <mo fence="true" form="postfix" stretchy="false">}</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠁⠠⠀⠃⠠⠀⠉⠠⠀⠙⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_6_26() -> Result<()> {
    // Example 6-26: Plural Form of "Triangles"
    let expr = r#"<math><mi>⧌</mi><mi>A</mi><mi>B</mi><mi>C</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠎⠀⠠⠁⠠⠃⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_6_26_1() -> Result<()> {
    // Example 6-26: Plural Form of "Triangles" (part 1)
    let expr = r#"<math><mrow><msup><mi>A</mi><mo lspace="0em" rspace="0em">′</mo></msup>
        <msup><mi>B</mi><mo lspace="0em" rspace="0em">′</mo></msup>
        <msup><mi>C</mi><mo lspace="0em" rspace="0em">′</mo></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠄⠠⠃⠄⠠⠉⠄")?;
    return Ok(());
}

#[test]
fn ex_6_27() -> Result<()> {
    // Example 6-27: Apostrophe-s
    let expr = r#"<math><mo>∠</mo><mtext>’s</mtext></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠸⠄⠎")?;
    return Ok(());
}

#[test]
fn ex_6_28() -> Result<()> {
    // Example 6-28: Letters Next to a Comparison Sign
    let expr = r#"<math><mrow><mtext>“</mtext><mi>x</mi><mo>=</mo><mi>y</mi><mtext>”</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠦⠭⠀⠨⠅⠀⠽⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_6_29() -> Result<()> {
    // Example 6-29: Letter Next to a Comparison Sign
    let expr = r#"<math><mrow><mi>i</mi><mo>=</mo><mn>1</mn><mo separator="true">,</mo><mn>2</mn>
        <mo separator="true">,</mo><mi>…</mi><mo separator="true">,</mo><mi>n</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠊⠀⠨⠅⠀⠼⠂⠠⠀⠼⠆⠠⠀⠄⠄⠄⠠⠀⠰⠝")?;
    return Ok(());
}

#[test]
fn ex_6_30() -> Result<()> {
    // Example 6-30: Letters Next to a Comparison Sign
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>a</mi>
        <mo separator="true">,</mo><mn>2</mn><mi>x</mi><mo separator="true">,</mo><mi>y</mi><mo>=</mo><mi>z</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠰⠁⠠⠀⠼⠆⠭⠠⠀⠽⠀⠨⠅⠀⠵⠾")?;
    return Ok(());
}

#[test]
fn ex_6_31() -> Result<()> {
    // Example 6-31: Letters Next to a Comparison Sign
    let expr = r#"<math><mrow><mi>a</mi><mo>=</mo><mi>b</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠀⠨⠅⠀⠃")?;
    return Ok(());
}

#[test]
fn ex_6_32_1() -> Result<()> {
    // Example 6-32: Letters Next to a Comparison Sign (part 1)
    let expr = r#"<math><mrow><mi>a</mi><mi>c</mi><mo>=</mo><mi>b</mi><mi>c</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠉⠀⠨⠅⠀⠃⠉")?;
    return Ok(());
}

#[test]
fn ex_6_33() -> Result<()> {
    // Example 6-33: Letter Next to a Comparison Sign
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">{</mo><mi>x</mi>
        <mo lspace="0.22em" rspace="0.22em" stretchy="false">|</mo><mi>x</mi><mtext> has the property </mtext><mi>R</mi>
        <mo fence="true" form="postfix" stretchy="false">}</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠭⠀⠳⠀⠭⠀⠓⠁⠎⠀⠞⠓⠑⠀⠏⠗⠕⠏⠑⠗⠞⠽⠀⠰⠠⠗⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_6_34_1() -> Result<()> {
    // Example 6-34: Letters Next to a Comparison Sign (part 1)
    let expr = r#"<math><mrow><mi>c</mi><mo>≠</mo><mi>b</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠉⠀⠌⠨⠅⠀⠃")?;
    return Ok(());
}

#[test]
fn ex_6_35() -> Result<()> {
    // Example 6-35: Letter Next to a Comparison Sign
    let expr = r#"<math><mrow><mn>30</mn><mi>%</mi><mtext> of </mtext><mi>N</mi><mo>=</mo><mn>63</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠴⠈⠴⠀⠕⠋⠀⠠⠝⠀⠨⠅⠀⠼⠖⠒")?;
    return Ok(());
}

#[test]
fn ex_6_36() -> Result<()> {
    // Example 6-36: Letter Next to a Comparison Sign
    let expr = r#"<math><mrow><mi>x</mi><mo>=</mo><mn>5</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠨⠅⠀⠼⠢")?;
    return Ok(());
}

#[test]
fn ex_6_37() -> Result<()> {
    // Example 6-37: Letter Next to a Comparison Sign
    let expr = r#"<math><mrow><mi>d</mi><mo>=</mo><mi>s</mi><mi>t</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠙⠀⠨⠅⠀⠎⠞")?;
    return Ok(());
}

#[test]
fn ex_6_38() -> Result<()> {
    // Example 6-38: Letter Next to a Comparison Sign
    let expr = r#"<math><mrow><mi>b</mi><mo>≠</mo><mn>0</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠃⠀⠌⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_6_39() -> Result<()> {
    // Example 6-39: Letter Next to a Comparison Sign
    let expr = r#"<math><mrow><mi>e</mi><mo>×</mo><mi>e</mi><mo>=</mo><mi>e</mi><mtext>-squared</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠑⠈⠡⠑⠀⠨⠅⠀⠑⠤⠎⠟⠥⠁⠗⠑⠙")?;
    return Ok(());
}

#[test]
fn ex_6_40() -> Result<()> {
    // Example 6-40: Letter Next to a Comparison Sign
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mo>&gt;</mo><mi>y</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠀⠨⠂⠀⠽⠾")?;
    return Ok(());
}

#[test]
fn ex_6_41() -> Result<()> {
    // Example 6-41: Letter Not Next to a Comparison Sign
    let expr = r#"<math><mrow><mtext>“</mtext><mi>x</mi><mtext>”</mtext><mrow><mspace width="0.2778em"></mspace>
        <mo>=</mo><mspace width="0.2778em"></mspace></mrow><mtext>“</mtext><mi>y</mi><mtext>”</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠦⠰⠭⠸⠴⠀⠨⠅⠀⠦⠰⠽⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_6_43() -> Result<()> {
    // Example 6-43: Letter Enclosed in Signs of Grouping
    let expr = r#"<math><mrow><mi>|</mi><mi>x</mi><mi>|</mi><mo separator="true">,</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">[</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">]</mo></mrow><mo separator="true">,</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">‖</mo><mi>f</mi>
        <mo fence="true" form="postfix" stretchy="false">‖</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠳⠭⠳⠠⠀⠈⠷⠭⠈⠾⠠⠀⠳⠳⠋⠳⠳")?;
    return Ok(());
}

#[test]
fn ex_6_44() -> Result<()> {
    // Example 6-44: Letter Next to a Sign of Grouping
    let expr = r#"<math><mrow><mi>P</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>A</mi>
        <mtext> or </mtext><mi>B</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo><mi>P</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>A</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>+</mo><mi>P</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>B</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>−</mo><mi>P</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>A</mi><mtext> and </mtext><mi>B</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠷⠠⠁⠀⠕⠗⠀⠠⠃⠾⠀⠨⠅⠀⠠⠏⠷⠠⠁⠾⠬⠠⠏⠷⠠⠃⠾⠤⠠⠏⠷⠠⠁⠀⠁⠝⠙⠀⠰⠠⠃⠾")?;
    return Ok(());
}

#[test]
fn ex_6_45() -> Result<()> {
    // Example 6-45: Letter Next to Right Sign of Grouping
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>j</mi><mo>=</mo><mn>1</mn>
        <mo separator="true">,</mo><mn>2</mn><mo separator="true">,</mo><mi>…</mi><mo separator="true">,</mo><mi>n</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠚⠀⠨⠅⠀⠼⠂⠠⠀⠼⠆⠠⠀⠄⠄⠄⠠⠀⠰⠝⠾")?;
    return Ok(());
}

#[test]
fn ex_6_46() -> Result<()> {
    // Example 6-46: Grouping Sign with Subscript/Superscript
    let expr = r#"<math><mrow><mi>R</mi>
        <msubsup><mo form="postfix" stretchy="false">]</mo><mi>a</mi><mi>b</mi></msubsup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠗⠈⠾⠰⠁⠘⠃")?;
    return Ok(());
}

#[test]
fn ex_6_47() -> Result<()> {
    // Example 6-47: Single letter with Possessive Ending
    let expr = r#"<math><mo>△</mo><mi>C</mi><mtext>’s</mtext></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠀⠠⠉⠸⠄⠎")?;
    return Ok(());
}

#[test]
fn ex_6_48() -> Result<()> {
    // Example 6-48: English Modified Letter
    let expr = r#"<math><mrow><msup><mi>x</mi><mo lspace="0em" rspace="0em">′</mo></msup><mo separator="true">,</mo>
        <msup><mi>x</mi><mo lspace="0em" rspace="0em">″</mo></msup><mo separator="true">,</mo>
        <msub><mi>x</mi><mn>1</mn></msub><mo separator="true">,</mo><msub><mi>x</mi><mi>a</mi></msub>
        <mo separator="true">,</mo><msup><mi>x</mi><mn>2</mn></msup><mo separator="true">,</mo>
        <mover><mi>x</mi><mo stretchy="false">‾</mo></mover></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠠⠀⠭⠄⠄⠠⠀⠭⠂⠠⠀⠭⠰⠁⠠⠀⠭⠘⠆⠠⠀⠭⠱")?;
    return Ok(());
}

#[test]
fn ex_6_49() -> Result<()> {
    // Example 6-49: Not a Single Letter
    let expr = r#"<math><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠬⠽")?;
    return Ok(());
}

#[test]
fn ex_6_49_1() -> Result<()> {
    // Example 6-49: Not a Single Letter (part 1)
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">−</mo><mi>a</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠤⠁")?;
    return Ok(());
}

#[test]
fn ex_6_50() -> Result<()> {
    // Example 6-50: Not a Single Letter
    let expr = r#"<math><mrow><mi>x</mi><mi>%</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_6_51() -> Result<()> {
    // Example 6-51: Letter Following a Sign of Shape
    let expr = r#"<math><mrow><mi>m</mi><mi>∠</mi><mi>B</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠍⠫⠪⠀⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_6_52() -> Result<()> {
    // Example 6-52: Series of Modified and Unmodified Letters
    let expr = r#"<math><mrow><mi>n</mi><mo separator="true">,</mo><msub><mi>n</mi><mn>1</mn></msub>
        <mo separator="true">,</mo><msub><mi>n</mi><mn>2</mn></msub><mo separator="true">,</mo>
        <mi>…</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠰⠝⠠⠀⠝⠂⠠⠀⠝⠆⠠⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_6_53() -> Result<()> {
    // Example 6-53: Chemical Symbol
    let expr = r#"<math><mi mathvariant="normal" intent=":chemical-element">H</mi></math>"#;
    test_braille("Nemeth", expr, "⠠⠓")?;
    return Ok(());
}

#[test]
fn ex_7_1() -> Result<()> {
    // Example 7-1: Single Letter in Italic Type
    let expr = r#"<math><mi mathvariant="italic">t</mi></math>"#;
    test_braille("Nemeth", expr, "⠨⠰⠞")?;
    return Ok(());
}

#[test]
fn ex_7_2() -> Result<()> {
    // Example 7-2: Single Letter in Barred Type
    let expr = r#"<math><mi>ℝ</mi></math>"#;
    test_braille("Nemeth", expr, "⠠⠸⠰⠠⠗")?;
    return Ok(());
}

#[test]
fn ex_7_3() -> Result<()> {
    // Example 7-3: Letters in Boldface Type
    let expr = r#"<math><mi>𝐣</mi></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠚")?;
    return Ok(());
}

#[test]
fn ex_7_3_2() -> Result<()> {
    // Example 7-3: Letters in Boldface Type (part 2)
    let expr = r#"<math><mi>𝐓</mi></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠠⠞")?;
    return Ok(());
}

#[test]
fn ex_7_3_3() -> Result<()> {
    // Example 7-3: Letters in Boldface Type (part 3)
    let expr = r#"<math><mrow><mtext>curl </mtext><mi>𝐅</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠉⠥⠗⠇⠀⠸⠰⠠⠋")?;
    return Ok(());
}

#[test]
fn ex_7_3_4() -> Result<()> {
    // Example 7-3: Letters in Boldface Type (part 4)
    let expr = r#"<math><mi>𝜶</mi></math>"#;
    test_braille("Nemeth", expr, "⠸⠨⠁")?;
    return Ok(());
}

#[test]
fn ex_7_3_5() -> Result<()> {
    // Example 7-3: Letters in Boldface Type (part 5)
    let expr = r#"<math><mrow><mi>𝜶</mi><mi>𝜷</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠸⠨⠁⠸⠨⠃")?;
    return Ok(());
}

#[test]
fn ex_7_3_6() -> Result<()> {
    // Example 7-3: Letters in Boldface Type (part 6)
    let expr = r#"<math><mi mathvariant="bold">ш</mi></math>"#;
    test_braille("Nemeth", expr, "⠸⠈⠈⠱")?;
    return Ok(());
}

#[test]
fn ex_7_4() -> Result<()> {
    // Example 7-4: Single Letters in Script Type
    let expr = r#"<math><mi>𝒶</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠰⠁")?;
    return Ok(());
}

#[test]
fn ex_7_4_2() -> Result<()> {
    // Example 7-4: Single Letters in Script Type (part 2)
    let expr = r#"<math><mi>𝒜</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠰⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_7_5() -> Result<()> {
    // Example 7-5: Single Letters in Sans Serif Type
    let expr = r#"<math><mi>𝗁</mi></math>"#;
    test_braille("Nemeth", expr, "⠠⠨⠰⠓")?;
    return Ok(());
}

#[test]
fn ex_7_5_2() -> Result<()> {
    // Example 7-5: Single Letters in Sans Serif Type (part 2)
    let expr = r#"<math><mi>𝖧</mi></math>"#;
    test_braille("Nemeth", expr, "⠠⠨⠰⠠⠓")?;
    return Ok(());
}

#[test]
fn ex_7_6() -> Result<()> {
    // Example 7-6: Mixed Typeforms with Letters
    let expr = r#"<math><mi>a</mi><mi mathvariant="italic">b</mi><mi mathvariant="bold">c</mi>
        <mi mathvariant="script">d</mi><mi>e</mi></math>"#;
    test_braille("Nemeth", expr, "⠁⠨⠰⠃⠸⠰⠉⠈⠰⠙⠑")?;
    return Ok(());
}

#[test]
fn ex_7_9() -> Result<()> {
    // Example 7-9: Three-Digit Number in Boldface Type
    let expr = r#"<math><mn>𝟑𝟒𝟓</mn></math>"#;
    test_braille("Nemeth", expr, "⠸⠼⠒⠲⠢")?;
    return Ok(());
}

#[test]
fn ex_7_10() -> Result<()> {
    // Example 7-10: Decimal Number in Italic Type
    let expr = r#"<math><mn mathvariant="italic">3.5</mn></math>"#;
    test_braille("Nemeth", expr, "⠨⠼⠒⠨⠢")?;
    return Ok(());
}

#[test]
fn ex_7_11() -> Result<()> {
    // Example 7-11: Mixed Typeforms with Numerals
    let expr = r#"<math><mn mathvariant="italic">3</mn><mn mathvariant="bold">4</mn>
        <mn mathvariant="script">5</mn></math>"#;
    test_braille("Nemeth", expr, "⠨⠼⠒⠸⠼⠲⠈⠼⠢")?;
    return Ok(());
}

#[test]
fn ex_7_12() -> Result<()> {
    // Example 7-12: Mixed Typeforms with Numerals
    let expr = r#"<math><mn mathvariant="bold">4</mn><mn>35</mn></math>"#;
    test_braille("Nemeth", expr, "⠸⠼⠲⠼⠒⠢")?;
    return Ok(());
}

#[test]
fn ex_7_13() -> Result<()> {
    // Example 7-13: Word in Italic Type
    let expr = r#"<math><mrow><mn>6</mn><mtext> 𝑝𝑖𝑒𝑐𝑒𝑠</mtext><mtext> of pizza</mtext><mo>÷</mo><mn>2</mn>
        <mtext> people</mtext><mo>=</mo><mn>3</mn><mtext> 𝑝𝑖𝑒𝑐𝑒𝑠</mtext><mtext> per person</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠀⠨⠏⠊⠑⠉⠑⠎⠀⠕⠋⠀⠏⠊⠵⠵⠁⠨⠌⠆⠀⠏⠑⠕⠏⠇⠑⠀⠨⠅⠀⠼⠒⠀⠨⠏⠊⠑⠉⠑⠎⠀⠏⠑⠗⠀⠏⠑⠗⠎⠕⠝")?;
    return Ok(());
}

#[test]
fn ex_7_14() -> Result<()> {
    // Example 7-14: Hyphenated Expression in Italic Type
    let expr = r#"<math><mn mathvariant="italic">4.5</mn><mtext mathvariant="italic">-ohm</mtext></math>"#;
    test_braille("Nemeth", expr, "⠨⠼⠲⠨⠢⠤⠕⠓⠍")?;
    return Ok(());
}

#[test]
fn ex_7_15() -> Result<()> {
    // Example 7-15: Hyphenated Expression in Boldface Type
    let expr = r#"<math><mn mathvariant="bold">4.5</mn><mtext mathvariant="bold">-ft</mtext></math>"#;
    test_braille("Nemeth", expr, "⠸⠼⠲⠨⠢⠤⠋⠞")?;
    return Ok(());
}

#[test]
fn ex_7_16() -> Result<()> {
    // Example 7-16: Hyphenated Expression in Two Typeforms
    let expr = r#"<math><mn mathvariant="italic">4.5</mn><mtext>-ohm</mtext></math>"#;
    test_braille("Nemeth", expr, "⠨⠼⠲⠨⠢⠠⠄⠤⠕⠓⠍")?;
    return Ok(());
}

#[test]
fn ex_7_17() -> Result<()> {
    // Example 7-17: Hyphenated Expression in Two Typeforms
    let expr = r#"<math><mn mathvariant="italic">4.5</mn><mtext mathvariant="italic">-</mtext>
        <mtext mathvariant="bold-italic">ohm</mtext></math>"#;
    test_braille("Nemeth", expr, "⠨⠼⠲⠨⠢⠤⠸⠨⠕⠓⠍")?;
    return Ok(());
}

#[test]
fn ex_7_18() -> Result<()> {
    // Example 7-18: Phrase in italics
    let expr = r#"<math><mrow><mn>6</mn><mtext> pieces of pizza</mtext><mo>÷</mo><mn>2</mn><mtext> people</mtext>
        <mo>=</mo><mn>3</mn><mtext> 𝑝𝑖𝑒𝑐𝑒𝑠 𝑝𝑒𝑟 𝑝𝑒𝑟𝑠𝑜𝑛</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠀⠏⠊⠑⠉⠑⠎⠀⠕⠋⠀⠏⠊⠵⠵⠁⠨⠌⠆⠀⠏⠑⠕⠏⠇⠑⠀⠨⠅⠀⠼⠒⠀⠠⠄⠨⠀⠏⠊⠑⠉⠑⠎⠀⠏⠑⠗⠀⠏⠑⠗⠎⠕⠝⠀⠨⠠⠄")?;
    return Ok(());
}

#[test]
fn ex_7_19() -> Result<()> {
    // Example 7-19: Expression in Boldface Type
    let expr = r#"<math><mn mathvariant="bold">59</mn><mo mathvariant="bold">%</mo></math>"#;
    test_braille("Nemeth", expr, "⠠⠄⠸⠀⠼⠢⠔⠈⠴⠀⠸⠠⠄")?;
    return Ok(());
}

#[test]
fn ex_7_20() -> Result<()> {
    // Example 7-20: Bold Label; Italicized Statement
    let expr = r#"<math><msup><mi>a</mi><mo form="prefix" stretchy="false">∘</mo></msup></math>"#;
    test_braille("Nemeth", expr, "⠁⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_7_20_2() -> Result<()> {
    // Example 7-20: Bold Label; Italicized Statement (part 2)
    let expr = r#"<math><mrow><mn>2</mn><msup><mi>a</mi><mo>∘</mo></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠁⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_7_21() -> Result<()> {
    // Example 7-21: Bold Label; Italics Disregarded in the Statement
    let expr = r#"<math><mrow><mi>m</mi><mo>=</mo><mn>2</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠍⠀⠨⠅⠀⠼⠆")?;
    return Ok(());
}

#[test]
fn ex_7_21_1() -> Result<()> {
    // Example 7-21: Bold Label; Italics Disregarded in the Statement (part 1)
    let expr = r#"<math><mrow><mi>n</mi><mo>=</mo><mn>1</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠝⠀⠨⠅⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn ex_8_1() -> Result<()> {
    // Example 8-1: Closing Fraction Indicator
    let expr = r#"<math><mrow><mfrac><mn>1</mn><mn>2</mn></mfrac><mo separator="true">,</mo>
        <mfrac><mn>2</mn><mn>4</mn></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠆⠼⠠⠀⠹⠆⠌⠲⠼")?;
    return Ok(());
}

#[test]
fn ex_8_1_1() -> Result<()> {
    // Example 8-1: Closing Fraction Indicator (part 1)
    let expr = r#"<math><mrow><mfrac><mn>3</mn><mn>4</mn></mfrac><mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠒⠌⠲⠼⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_1_2() -> Result<()> {
    // Example 8-1: Closing Fraction Indicator (part 2)
    let expr = r#"<math><mfrac><mn>2</mn><mn>3</mn></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠆⠌⠒⠼")?;
    return Ok(());
}

#[test]
fn ex_8_2() -> Result<()> {
    // Example 8-2: Closing Mixed Number Indicator
    let expr = r#"<math><mrow><mn>3</mn>
        <mstyle displaystyle="false" scriptlevel="0"><mfrac><mn>1</mn><mn>2</mn></mfrac></mstyle></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠸⠹⠂⠌⠆⠸⠼")?;
    return Ok(());
}

#[test]
fn ex_8_2_1() -> Result<()> {
    // Example 8-2: Closing Mixed Number Indicator (part 1)
    let expr = r#"<math><mrow><mn>5</mn>
        <mstyle displaystyle="false" scriptlevel="0"><mfrac><mn>2</mn><mn>5</mn></mfrac></mstyle>
        <mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠸⠹⠆⠌⠢⠸⠼⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_2_2() -> Result<()> {
    // Example 8-2: Closing Mixed Number Indicator (part 2)
    let expr = r#"<math><mrow><mpadded lspace="0"><mi>LCD</mi></mpadded><mo>=</mo><mn>10</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠠⠇⠉⠙⠀⠨⠅⠀⠼⠂⠴")?;
    return Ok(());
}

#[test]
fn ex_8_3() -> Result<()> {
    // Example 8-3: Modification Terminator
    let expr = r#"<math><mrow><mrow><mover accent="true"><mtext>velocity</mtext><mo stretchy="true">‾</mo></mover>
        </mrow><mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠧⠑⠇⠕⠉⠊⠞⠽⠣⠱⠻⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_4() -> Result<()> {
    // Example 8-4: Decimal Number Followed by a Period
    let expr = r#"<math><mn>98.6.</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠦⠨⠖⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_5() -> Result<()> {
    // Example 8-5: Closing Quotation Mark Inside the Switches
    let expr = r#"<math><mrow><mtext>“</mtext><mn>4.9</mn><mtext>”</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠦⠼⠲⠨⠔⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_6() -> Result<()> {
    // Example 8-6: Nemeth Roman Numeral Followed by a Period
    let expr = r#"<math><mrow><mrow><mi mathvariant="normal">I</mi><mspace></mspace></mrow><mo>+</mo>
        <mpadded lspace="0"><mi>II</mi></mpadded><mo>=</mo><mpadded lspace="0"><mi>III</mi></mpadded>
        <mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠊⠬⠠⠠⠊⠊⠀⠨⠅⠀⠠⠠⠊⠊⠊⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_7() -> Result<()> {
    // Example 8-7: Period Following a Dash
    let expr = r#"<math><mrow><mn>24</mn><mo>=</mo><mn>6</mn><mo>+</mo>
        <mrow><munder accentunder="true"><mspace width="2em"></mspace><mo stretchy="true">_</mo></munder></mrow>
        <mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠲⠀⠨⠅⠀⠼⠖⠬⠀⠤⠤⠤⠤⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_8() -> Result<()> {
    // Example 8-8: Period Following an Ellipsis
    let expr = r#"<math><mrow><mn>3.1413</mn><mo separator="true">,</mo><mi>…</mi><mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠂⠲⠂⠒⠠⠀⠄⠄⠄⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_8_1() -> Result<()> {
    // Example 8-8: Period Following an Ellipsis (part 1)
    let expr = r#"<math><mrow><mn>5</mn><mi>%</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_8_9() -> Result<()> {
    // Example 8-9: Semicolon Following a Reference Indicator
    let expr = r#"<math><msub><mi>y</mi><mi>∞</mi></msub></math>"#;
    test_braille("Nemeth", expr, "⠽⠰⠠⠿")?;
    return Ok(());
}

#[test]
fn ex_8_9_2() -> Result<()> {
    // Example 8-9: Semicolon Following a Reference Indicator (part 2)
    let expr = r#"<math><mrow><mi>y</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <msub><mi>T</mi><mrow><mi>max</mi><mo>⁡</mo></mrow></msub>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠽⠷⠠⠞⠰⠍⠁⠭⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_8_9_1() -> Result<()> {
    // Example 8-9: Semicolon Following a Reference Indicator (part 1)
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">−</mo><mrow><mi>max</mi><mo>⁡</mo></mrow><mi>|</mi>
        <mi>y</mi><mi>|</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠤⠍⠁⠭⠀⠳⠽⠳")?;
    return Ok(());
}

#[test]
fn ex_8_9_4() -> Result<()> {
    // Example 8-9: Semicolon Following a Reference Indicator (part 4)
    let expr = r#"<math><mrow><msub><mi>ε</mi><mi>𝑚𝑎𝑐ℎ</mi></msub><mo>+</mo><mn>1</mn><mo>&gt;</mo>
        <mn>1</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠑⠰⠍⠁⠉⠓⠐⠬⠂⠀⠨⠂⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn ex_8_10() -> Result<()> {
    // Example 8-10: Period Following a General Omission Symbol
    let expr = r#"<math><mrow><mn>5</mn><mo>×</mo><mn>3</mn><mo>=</mo><mo form="postfix" stretchy="false">?</mo>
        <mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠈⠡⠒⠀⠨⠅⠀⠿⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_11() -> Result<()> {
    // Example 8-11: Period Following a Single Letter
    let expr = r#"<math><mrow><mi>a</mi><mo>−</mo><mi>b</mi><mo separator="true">,</mo><mi>c</mi>
        <mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠤⠃⠠⠀⠰⠉⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_12() -> Result<()> {
    // Example 8-12: Period Following a Letter
    let expr = r#"<math><mrow><mn>27</mn><mo>−</mo><mn>3</mn><mo>=</mo><mi>y</mi><mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠶⠤⠒⠀⠨⠅⠀⠽⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_12_1() -> Result<()> {
    // Example 8-12: Period Following a Letter (part 1)
    let expr = r#"<math><mrow><mi>y</mi><mo>=</mo><mn>24</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠽⠀⠨⠅⠀⠼⠆⠲")?;
    return Ok(());
}

#[test]
fn ex_8_13() -> Result<()> {
    // Example 8-13: Period Following a Three-Letter Sequence
    let expr = r#"<math><mrow><mi>△</mi><mi>A</mi><mi>B</mi><mi>C</mi><mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠀⠠⠁⠠⠃⠠⠉⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_14() -> Result<()> {
    // Example 8-14: Period Following a Subscript Word
    let expr = r#"<math><mrow><msub><mn>13</mn><mtext>seven</mtext></msub><mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠒⠰⠎⠑⠧⠑⠝⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_15() -> Result<()> {
    // Example 8-15: Period Following a Contracted Bar Modifier
    let expr = r#"<math><mrow><mover><mi>x</mi><mo stretchy="false">‾</mo></mover><mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_16() -> Result<()> {
    // Example 8-16: Closing Quotation Mark Following a Radical Sign
    let expr = r#"<math><mtext>“</mtext><mo>√</mo><mtext>”</mtext></math>"#;
    test_braille("Nemeth", expr, "⠦⠜⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_17() -> Result<()> {
    // Example 8-17: Closing Quotation Mark Following a Triangle
    let expr = r#"<math><mrow><mtext>“</mtext><mi>□</mi><mo>+</mo><mo form="prefix" stretchy="false">◯</mo><mo>=</mo>
        <mi>△</mi><mtext>”</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠦⠫⠲⠬⠫⠉⠀⠨⠅⠀⠫⠞⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_18() -> Result<()> {
    // Example 8-18: Closing Quotation Mark Following a Plus Sign
    let expr = r#"<math><mrow><mtext>“</mtext><mrow><mspace width="0.222em"></mspace><mo>+</mo>
        <mspace width="0.222em"></mspace></mrow><mtext>”</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠦⠬⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_19() -> Result<()> {
    // Example 8-19: Quotation Mark Following Comparison Signs
    let expr = r#"<math><mrow><mtext>“</mtext><mrow><mspace width="0.2778em"></mspace><mo>&lt;</mo>
        <mspace width="0.2778em"></mspace></mrow><mtext>”</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠦⠐⠅⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_19_1() -> Result<()> {
    // Example 8-19: Quotation Mark Following Comparison Signs (part 1)
    let expr = r#"<math><mrow><mtext>“</mtext><mrow><mspace width="0.2778em"></mspace><mo>=</mo>
        <mspace width="0.2778em"></mspace></mrow><mtext>”</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠦⠨⠅⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_19_2() -> Result<()> {
    // Example 8-19: Quotation Mark Following Comparison Signs (part 2)
    let expr = r#"<math><mrow><mtext>“</mtext><mrow><mspace width="0.2778em"></mspace><mo>&gt;</mo>
        <mspace width="0.2778em"></mspace></mrow><mtext>”</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠦⠨⠂⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_20() -> Result<()> {
    // Example 8-20: Quotation Marks and Parentheses
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mtext>“</mtext><mn>.8</mn>
        <mtext>”</mtext><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠸⠦⠼⠨⠦⠸⠴⠾⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_21() -> Result<()> {
    // Example 8-21: Period Following Closing Parenthesis
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mtext>five</mtext>
        <mrow><mspace width="0.222em"></mspace><mo>+</mo><mspace width="0.222em"></mspace></mrow><mtext>seven</mtext>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠋⠊⠧⠑⠬⠎⠑⠧⠑⠝⠾⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_22() -> Result<()> {
    // Example 8-22: Quote Marks After Abbreviated Function Names
    let expr = r#"<math><mrow><mtext>“</mtext><mrow><mi>sin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow>
        <mtext>”</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠦⠎⠊⠝⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_22_1() -> Result<()> {
    // Example 8-22: Quote Marks After Abbreviated Function Names (part 1)
    let expr = r#"<math><mrow><mtext>“</mtext><mrow><mi>cos</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow>
        <mtext>”</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠦⠉⠕⠎⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_23() -> Result<()> {
    // Example 8-23: Period Following a Percent Symbol
    let expr = r#"<math><mrow><mn>100</mn><mi>%</mi><mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠴⠈⠴⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_24() -> Result<()> {
    // Example 8-24: Period Following the Cent Symbol
    let expr = r#"<math><mn>48</mn><mi>¢</mi><mo>.</mo></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠦⠈⠉⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_24_1() -> Result<()> {
    // Example 8-24: Period Following the Cent Symbol (part 1)
    let expr = r#"<math><mn>16</mn><mi>¢</mi><mo>×</mo><mn>3</mn><mo>=</mo><mn>48</mn><mi>¢</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠖⠈⠉⠈⠡⠒⠀⠨⠅⠀⠼⠲⠦⠈⠉")?;
    return Ok(());
}

#[test]
fn ex_8_25() -> Result<()> {
    // Example 8-25: Closing Quotation Mark Following a Comma
    let expr = r#"<math><mn>3</mn><mi>y</mi><mo>,</mo><mo>”</mo></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠽⠠⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_26() -> Result<()> {
    // Example 8-26: Closing Quotation Mark Following a Dash
    let expr = r#"<math><mo>(</mo><mo>—</mo><mo>“</mo><mn>.2</mn><mo>”</mo><mo>)</mo></math>"#;
    test_braille("Nemeth", expr, "⠷⠤⠤⠸⠦⠼⠨⠆⠸⠴⠾")?;
    return Ok(());
}

#[test]
fn ex_8_27() -> Result<()> {
    // Example 8-27: Quotation Mark at the Beginning of a Line
    let expr = r#"<math><mrow><mtext>“</mtext><mn>2.4</mn><mtext>”</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠦⠼⠆⠨⠲⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_28() -> Result<()> {
    // Example 8-28: Period After an Abbreviation
    let expr = r#"<math><mrow><mn>1</mn><mi>/</mi><mn>4</mn><mtext> c.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠲⠀⠰⠉⠲")?;
    return Ok(());
}

#[test]
fn ex_8_29() -> Result<()> {
    // Example 8-29: Period After an Abbreviation
    let expr = r#"<math><mrow><mn>2</mn><mtext> </mtext><mtext>mi.</mtext><mi>/</mi><mtext>min.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠀⠍⠊⠲⠸⠌⠍⠊⠝⠲")?;
    return Ok(());
}

#[test]
fn ex_8_30() -> Result<()> {
    // Example 8-30: Period and Comma After an Abbreviation
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">{</mo><mtext>Wed.</mtext>
        <mo separator="true">,</mo><mtext>Thurs.</mtext><mo separator="true">,</mo><mtext>Fri.</mtext>
        <mo fence="true" form="postfix" stretchy="false">}</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠠⠺⠑⠙⠲⠂⠀⠠⠞⠓⠥⠗⠎⠲⠂⠀⠠⠋⠗⠊⠲⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_8_31() -> Result<()> {
    // Example 8-31: Period After an Abbreviation in Subscript
    let expr = r#"<math><msub><mi>△</mi><mtext>reg. polygon</mtext></msub></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠰⠗⠑⠛⠲⠀⠰⠏⠕⠇⠽⠛⠕⠝")?;
    return Ok(());
}

#[test]
fn ex_8_32() -> Result<()> {
    // Example 8-32: Period After an Abbreviation
    let expr = r#"<math><mrow><mfrac><mn>1</mn><mn>2</mn></mfrac><mtext>-ft.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠆⠼⠤⠋⠞⠲")?;
    return Ok(());
}

#[test]
fn ex_8_33() -> Result<()> {
    // Example 8-33: Period After a Word
    let expr = r#"<math><mrow><mtext>rate</mtext><mrow><mspace width="0.222em"></mspace><mo>×</mo>
        <mspace width="0.222em"></mspace></mrow><mtext>time</mtext><mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠗⠁⠞⠑⠈⠡⠞⠊⠍⠑⠲")?;
    return Ok(());
}

#[test]
fn ex_8_34() -> Result<()> {
    // Example 8-34: Before a Comma Following a Number
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>0</mn>
        <mo separator="true">,</mo><mn>1</mn><mo separator="true">,</mo><mn>2</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠴⠠⠀⠂⠠⠀⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_8_35() -> Result<()> {
    // Example 8-35: Before a Comma Following a Word
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">{</mo><mtext>pennies</mtext>
        <mo separator="true">,</mo><mtext>nickels</mtext><mo separator="true">,</mo><mtext>half-dollars</mtext>
        <mo fence="true" form="postfix" stretchy="false">}</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠏⠑⠝⠝⠊⠑⠎⠂⠀⠝⠊⠉⠅⠑⠇⠎⠂⠀⠓⠁⠇⠋⠤⠙⠕⠇⠇⠁⠗⠎⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_8_36() -> Result<()> {
    // Example 8-36: Before a Hyphen Following a Letter Combination
    let expr = r#"<math><mrow><mi>x</mi><mi>y</mi><mtext>-plane</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠽⠤⠏⠇⠁⠝⠑")?;
    return Ok(());
}

#[test]
fn ex_8_37() -> Result<()> {
    // Example 8-37: Before a Short Dash Following a Number
    let expr = r#"<math><mn>6.5</mn><mo>–</mo><mn>7.5</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠨⠢⠤⠤⠼⠶⠨⠢")?;
    return Ok(());
}

#[test]
fn ex_8_38() -> Result<()> {
    // Example 8-38: Before a Period Following a Quotation Mark
    let expr = r#"<math><mrow><mtext>“</mtext><mn>100</mn><mi>%</mi><mtext>”</mtext><mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠦⠼⠂⠴⠴⠈⠴⠸⠴⠲")?;
    return Ok(());
}

#[test]
fn ex_8_38_1() -> Result<()> {
    // Example 8-38: Before a Period Following a Quotation Mark (part 1)
    let expr = r#"<math><mrow><mn>1000</mn><mi>%</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠴⠴⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_8_39() -> Result<()> {
    // Example 8-39: Plural Math Symbol (Apostrophe-s Added)
    let expr = r#"<math><mover><mi>x</mi><mo>~</mo></mover><mtext>’s</mtext></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠣⠈⠱⠻⠸⠄⠎")?;
    return Ok(());
}

#[test]
fn ex_8_40() -> Result<()> {
    // Example 8-40: Plural Math Symbol (Apostrophe-s Added)
    let expr = r#"<math><mrow><mover><mi>x</mi><mo stretchy="false">‾</mo></mover><mtext>’s</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠸⠄⠎")?;
    return Ok(());
}

#[test]
fn ex_8_41() -> Result<()> {
    // Example 8-41: Plural Shape ("s" Added)
    let expr = r#"<math><mi>⦞</mi><mtext>&#xA0;</mtext><mn>1</mn></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠎⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn ex_8_43() -> Result<()> {
    // Example 8-43: Plural Math Symbol (Apostrophe-s Added)
    let expr = r#"<math><mrow><msup><mi>x</mi><mn>2</mn></msup><mtext>’s</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠸⠄⠎")?;
    return Ok(());
}

#[test]
fn ex_8_44() -> Result<()> {
    // Example 8-44: Plural Math Symbol (Apostrophe-s Added)
    let expr = r#"<math><mrow><msub><mi>c</mi><mi>i</mi></msub><mtext>’s</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠉⠰⠊⠸⠄⠎")?;
    return Ok(());
}

#[test]
fn ex_8_45() -> Result<()> {
    // Example 8-45: Plural Math Symbols (Apostrophe-s Added)
    let expr = r#"<math><mrow><msub><mi>c</mi><mn>1</mn></msub><mtext>’s</mtext><mo separator="true">,</mo>
        <msub><mi>c</mi><mn>2</mn></msub><mtext>’s</mtext><mo separator="true">,</mo><mi>…</mi>
        <mo separator="true">,</mo><msub><mi>c</mi><mi>n</mi></msub><mtext>’s</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠉⠂⠸⠄⠎⠠⠀⠉⠆⠸⠄⠎⠠⠀⠄⠄⠄⠠⠀⠉⠰⠝⠸⠄⠎")?;
    return Ok(());
}

#[test]
fn ex_8_46() -> Result<()> {
    // Example 8-46: Colon Meaning "Such That"
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">{</mo><mi>x</mi>
        <mo lspace="0.2222em" rspace="0.2222em">:</mo><mi>x</mi><mo>&gt;</mo><mn>0</mn>
        <mo fence="true" form="postfix" stretchy="false">}</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠰⠭⠸⠒⠀⠭⠀⠨⠂⠀⠼⠴⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_8_47() -> Result<()> {
    // Example 8-47: Unspaced Colon
    let expr = r#"<math><mrow><mi>f</mi><mo lspace="0.2222em" rspace="0.2222em">:</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mo separator="true">,</mo><mi>y</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠰⠋⠸⠒⠷⠭⠠⠀⠽⠾")?;
    return Ok(());
}

#[test]
fn ex_8_48() -> Result<()> {
    // Example 8-48: Colon in Mapping Notation
    let expr = r#"<math><mrow><mi>n</mi><mo lspace="0.2222em" rspace="0.2222em">:</mo><mi>v</mi>
        <mo stretchy="false">→</mo><mi>r</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠰⠝⠸⠒⠀⠧⠀⠫⠕⠀⠗")?;
    return Ok(());
}

#[test]
fn ex_8_49() -> Result<()> {
    // Example 8-49: Colon in Digital Time
    let expr = r#"<math><mrow><mn>3</mn><mo lspace="0em" rspace="0em">:</mo><mn>15</mn><mo>+</mo><mn>1</mn>
        <mtext> hour</mtext><mo>=</mo>
        <mrow><munder accentunder="true"><mspace width="2em"></mspace><mo stretchy="true">_</mo></munder></mrow></mrow>
        </math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠸⠒⠼⠂⠢⠬⠂⠀⠓⠕⠥⠗⠀⠨⠅⠀⠤⠤⠤⠤")?;
    return Ok(());
}

#[test]
fn ex_8_50() -> Result<()> {
    // Example 8-50: Numeric Comma
    let expr = r#"<math><mrow><mi>$</mi><mn>1,000,000</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠂⠠⠴⠴⠴⠠⠴⠴⠴")?;
    return Ok(());
}

#[test]
fn ex_8_51() -> Result<()> {
    // Example 8-51: Comma Between Two Letters
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo separator="true">,</mo><mi>y</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠠⠀⠽⠾")?;
    return Ok(());
}

#[test]
fn ex_8_52() -> Result<()> {
    // Example 8-52: Comma Between Two Numbers
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mo form="prefix" stretchy="false">−</mo><mn>3,2</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠤⠒⠠⠀⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_8_54() -> Result<()> {
    // Example 8-54: Ellipsis
    let expr = r#"<math><mrow><mn>0.993939</mn><mi>…</mi><mo>×</mo>
        <msup><mn>10</mn><mrow><mn>20</mn><mo>−</mo><mn>15</mn></mrow></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠴⠨⠔⠔⠒⠔⠒⠔⠀⠄⠄⠄⠀⠈⠡⠂⠴⠘⠆⠴⠤⠂⠢")?;
    return Ok(());
}

#[test]
fn ex_8_55() -> Result<()> {
    // Example 8-55: Long Dash
    let expr = r#"<math><mrow><mrow>
        <munder accentunder="true"><mspace width="2em"></mspace><mo stretchy="true">_</mo></munder></mrow><mo>−</mo>
        <mn>5</mn><mo>=</mo><mn>3</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠤⠤⠤⠤⠀⠤⠼⠢⠀⠨⠅⠀⠼⠒")?;
    return Ok(());
}

#[test]
fn ex_8_56() -> Result<()> {
    // Example 8-56: Grouping Symbol Applies to the Long Dash
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mrow><munder accentunder="true"><mspace width="2em"></mspace><mo stretchy="true">_</mo></munder></mrow>
        <mo separator="true">,</mo><mn>4</mn><mo separator="true">,</mo><mn>6</mn><mo separator="true">,</mo><mn>8</mn>
        <mo separator="true">,</mo>
        <mrow><munder accentunder="true"><mspace width="2em"></mspace><mo stretchy="true">_</mo></munder></mrow>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠤⠤⠤⠤⠠⠀⠲⠠⠀⠖⠠⠀⠦⠠⠀⠤⠤⠤⠤⠾")?;
    return Ok(());
}

#[test]
fn ex_8_57() -> Result<()> {
    // Example 8-57: Dollar Symbol Applies to the Long Dash
    let expr = r#"<math><mrow><mi>$</mi><mn>2</mn><mo>+</mo><mi>$</mi><mn>3</mn><mo>=</mo><mi>$</mi>
        <mrow><munder accentunder="true"><mspace width="2em"></mspace><mo stretchy="true">_</mo></munder></mrow></mrow>
        </math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠆⠬⠈⠎⠒⠀⠨⠅⠀⠈⠎⠤⠤⠤⠤")?;
    return Ok(());
}

#[test]
fn ex_8_58() -> Result<()> {
    // Example 8-58: Cent Symbol Applies to the Long Dash
    let expr = r#"<math><mn>2</mn><mi>¢</mi><mo>+</mo><mn>3</mn><mi>¢</mi><mo>=</mo>
        <munder><mspace width="2em"/><mo>_</mo></munder><mi>¢</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠈⠉⠬⠒⠈⠉⠀⠨⠅⠀⠤⠤⠤⠤⠈⠉")?;
    return Ok(());
}

#[test]
fn ex_8_59() -> Result<()> {
    // Example 8-59: Percent Symbol Applies to the Long Dash
    let expr = r#"<math><mrow><mn>2</mn><mi>%</mi><mo>+</mo><mn>3</mn><mi>%</mi><mo>=</mo>
        <mrow><munder accentunder="true"><mspace width="2em"></mspace><mo stretchy="true">_</mo></munder></mrow>
        <mi>%</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠈⠴⠬⠒⠈⠴⠀⠨⠅⠀⠤⠤⠤⠤⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_8_60() -> Result<()> {
    // Example 8-60: Pound Symbol Applies to the Long Dash
    let expr = r#"<math><mrow><mi>£</mi><mn>2</mn><mo>+</mo><mi>£</mi><mn>3</mn><mo>=</mo><mi>£</mi>
        <mrow><munder accentunder="true"><mspace width="2em"></mspace><mo stretchy="true">_</mo></munder></mrow></mrow>
        </math>"#;
    test_braille("Nemeth", expr, "⠈⠇⠆⠬⠈⠇⠒⠀⠨⠅⠀⠈⠇⠤⠤⠤⠤")?;
    return Ok(());
}

#[test]
fn ex_8_61() -> Result<()> {
    // Example 8-61: Decimal Point Applies to the Long Dash
    let expr = r#"<math><mrow><mn>4</mn><mi>%</mi><mo>=</mo><mi>.</mi>
        <mrow><munder accentunder="true"><mspace width="2em"></mspace><mo stretchy="true">_</mo></munder></mrow></mrow>
        </math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠈⠴⠀⠨⠅⠀⠨⠐⠤⠤⠤⠤")?;
    return Ok(());
}

#[test]
fn ex_8_62() -> Result<()> {
    // Example 8-62: Double Prime Symbol Applies to the Long Dash
    let expr = r#"<math><mrow><msup><mn>12</mn><mo lspace="0em" rspace="0em">′</mo></msup><mo>=</mo>
        <msup><mrow><munder accentunder="true"><mspace width="2em"></mspace><mo stretchy="true">_</mo></munder></mrow>
        <mo lspace="0em" rspace="0em">″</mo></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠄⠀⠨⠅⠀⠤⠤⠤⠤⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_8_63() -> Result<()> {
    // Example 8-63: Ellipsis
    let expr = r#"<math><mrow><mi>a</mi><mo separator="true">,</mo><mi>a</mi><mi>r</mi><mo separator="true">,</mo>
        <mi>a</mi><msup><mi>r</mi><mn>2</mn></msup><mo separator="true">,</mo><mi>…</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠰⠁⠠⠀⠁⠗⠠⠀⠁⠗⠘⠆⠠⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_8_65() -> Result<()> {
    // Example 8-65: Period Applies to the Ellipsis
    let expr = r#"<math><mrow><mi>x</mi><mo>+</mo><mi>y</mi><mo>+</mo><mi>…</mi><mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠬⠽⠬⠀⠄⠄⠄⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_66() -> Result<()> {
    // Example 8-66: Ellipsis Followed by a Termination Indicator
    let expr = r#"<math>
        <msqrt><mrow><mi>a</mi><mo>+</mo><mi>b</mi><mo>+</mo><mi>c</mi><mo>+</mo><mi>…</mi></mrow></msqrt></math>"#;
    test_braille("Nemeth", expr, "⠜⠁⠬⠃⠬⠉⠬⠀⠄⠄⠄⠻")?;
    return Ok(());
}

#[test]
fn ex_8_67() -> Result<()> {
    // Example 8-67: Ellipsis with Related Grouping Symbol
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>…</mi>
        <mo separator="true">,</mo><mo form="prefix" stretchy="false">−</mo><mn>1</mn><mo separator="true">,</mo>
        <mn>0</mn><mo separator="true">,</mo><mn>1</mn><mo separator="true">,</mo><mi>…</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠄⠄⠄⠠⠀⠤⠂⠠⠀⠴⠠⠀⠂⠠⠀⠄⠄⠄⠾")?;
    return Ok(());
}

#[test]
fn ex_8_68() -> Result<()> {
    // Example 8-68: Ellipsis with Related Cent Symbol
    let expr = r#"<math><mn>12</mn><mi>¢</mi><mo>+</mo><mn>14</mn><mi>¢</mi><mo>=</mo><mi>…</mi><mi>¢</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠈⠉⠬⠂⠲⠈⠉⠀⠨⠅⠀⠄⠄⠄⠈⠉")?;
    return Ok(());
}

#[test]
fn ex_9_1_3() -> Result<()> {
    // Example 9-1: Footnote Denoted by a Letter (part 3)
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>$</mi><mn>1,715</mn>
        <mo>+</mo><mi>$</mi><mn>1,870</mn><mo>+</mo><mi>$</mi><mn>680</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo><mi>$</mi>
        <mn>4,265</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠈⠎⠂⠠⠶⠂⠢⠬⠈⠎⠂⠠⠦⠶⠴⠬⠈⠎⠖⠦⠴⠾⠀⠨⠅⠀⠈⠎⠲⠠⠆⠖⠢")?;
    return Ok(());
}

#[test]
fn ex_9_2() -> Result<()> {
    // Example 9-2: Footnote Denoted by a Numeral
    let expr = r#"<math><mrow><mn>1.4709</mn><mo>×</mo><msup><mn>10</mn><mn>8</mn></msup>
        <mtext> km.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠲⠶⠴⠔⠈⠡⠂⠴⠘⠦⠀⠅⠍⠲")?;
    return Ok(());
}

#[test]
fn ex_9_7() -> Result<()> {
    // Example 9-7: Icon
    let expr = r#"<math><mrow><msup><mi>x</mi><mn>4</mn></msup><mo>−</mo>
        <msup><mi>y</mi><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠲⠐⠤⠽⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_9_7_1() -> Result<()> {
    // Example 9-7: Icon (part 1)
    let expr = r#"<math><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>5</mn><mi>y</mi><mo>−</mo>
        <mn>112</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠐⠬⠢⠽⠤⠂⠂⠆")?;
    return Ok(());
}

#[test]
fn ex_10_1() -> Result<()> {
    // Example 10-1: Literary Abbreviation for "versus"
    let expr = r#"<math><mrow><mn>1</mn><mi>/</mi><mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠭")?;
    return Ok(());
}

#[test]
fn ex_10_1_1() -> Result<()> {
    // Example 10-1: Literary Abbreviation for "versus" (part 1)
    let expr = r#"<math><mrow><mn>2</mn><mi>/</mi><mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠸⠌⠭")?;
    return Ok(());
}

#[test]
fn ex_10_4() -> Result<()> {
    // Example 10-4: Literary Initialism in Math Context
    let expr = r#"<math><mrow><mpadded lspace="0"><mi>SD</mi></mpadded><mo>=</mo>
        <mtext>Standard Deviation</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠠⠎⠙⠀⠨⠅⠀⠠⠎⠞⠁⠝⠙⠁⠗⠙⠀⠠⠙⠑⠧⠊⠁⠞⠊⠕⠝")?;
    return Ok(());
}

#[test]
fn ex_10_5() -> Result<()> {
    // Example 10-5: Measurement Abbreviation for "yard"
    let expr = r#"<math><mrow><mn>1</mn><mi>/</mi><mn>2</mn><mtext> yd.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠆⠀⠽⠙⠲")?;
    return Ok(());
}

#[test]
fn ex_10_6() -> Result<()> {
    // Example 10-6: Measurement Abbreviation for "gram"
    let expr = r#"<math><mrow><mn>9.80</mn><mtext> </mtext><mrow><mi mathvariant="normal">g</mi>
        <mspace></mspace></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠨⠦⠴⠀⠰⠛")?;
    return Ok(());
}

#[test]
fn ex_10_7() -> Result<()> {
    // Example 10-7: Measurement Abbreviation for "meter"
    let expr = r#"<math><mrow><mn>100.0</mn><mtext> m</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠴⠨⠴⠀⠰⠍")?;
    return Ok(());
}

#[test]
fn ex_10_8() -> Result<()> {
    // Example 10-8: Measurement Abbreviation for "square inch"
    let expr = r#"<math><mrow><mn>2.5</mn><mtext> sq. inch</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠨⠢⠀⠎⠟⠲⠀⠊⠝⠉⠓")?;
    return Ok(());
}

#[test]
fn ex_10_9() -> Result<()> {
    // Example 10-9: Measurement Abbreviation for "miles per hour"
    let expr = r#"<math><mrow><mn>10.5</mn><mtext> m.p.h.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠨⠢⠀⠍⠲⠏⠲⠓⠲")?;
    return Ok(());
}

#[test]
fn ex_10_10() -> Result<()> {
    // Example 10-10: Measurement Abbreviation for "miles/hour"
    let expr = r#"<math><mrow><mn>60</mn><mtext> </mtext><mtext>mi.</mtext><mi>/</mi><mtext>hr.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠴⠀⠍⠊⠲⠸⠌⠓⠗⠲")?;
    return Ok(());
}

#[test]
fn ex_10_11() -> Result<()> {
    // Example 10-11: Measurement Abbreviation for "foot-pounds"
    let expr = r#"<math><mrow><mn>6.3</mn><mtext> ft.-lbs.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠨⠒⠀⠋⠞⠲⠤⠇⠃⠎⠲")?;
    return Ok(());
}

#[test]
fn ex_10_12() -> Result<()> {
    // Example 10-12: Measurement Abbreviation for "foot" squared
    let expr = r#"<math><mrow><mn>5</mn><mtext> </mtext>
        <msup><mpadded lspace="0"><mi>ft</mi></mpadded><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠀⠋⠞⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_10_14() -> Result<()> {
    // Example 10-14: Abbreviated Function Name
    let expr = r#"<math><mrow><mrow><mi>sin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow>
        <mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_10_18() -> Result<()> {
    // Example 10-18: Single-Letter Abbreviation with No Period
    let expr = r#"<math><mrow><mn>10</mn><mtext> g</mtext><mo>+</mo><mn>10</mn><mtext> g</mtext><mo>=</mo><mn>20</mn>
        <mtext> g</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠀⠰⠛⠀⠬⠂⠴⠀⠰⠛⠀⠨⠅⠀⠼⠆⠴⠀⠰⠛")?;
    return Ok(());
}

#[test]
fn ex_10_19() -> Result<()> {
    // Example 10-19: Single-Letter Abbreviation with No Period
    let expr = r#"<math><mrow><mtext>lat. </mtext><msup><mn>30</mn><mo>∘</mo></msup>
        <msup><mn>20</mn><mo lspace="0em" rspace="0em">′</mo></msup><mtext> N</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠇⠁⠞⠲⠀⠼⠒⠴⠘⠨⠡⠐⠆⠴⠄⠀⠰⠠⠝")?;
    return Ok(());
}

#[test]
fn ex_10_20() -> Result<()> {
    // Example 10-20: Single-Letter Abbreviation with No Period
    let expr = r#"<math><mrow><mi>□</mi><mtext> L</mtext><mo>=</mo><mn>1000</mn><mtext> cc</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠲⠀⠰⠠⠇⠀⠨⠅⠀⠼⠂⠴⠴⠴⠀⠉⠉")?;
    return Ok(());
}

#[test]
fn ex_10_21() -> Result<()> {
    // Example 10-21: Single-Letter Abbreviation with No Period
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>.5</mn><mtext> m</mtext>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠨⠢⠀⠰⠍⠾")?;
    return Ok(());
}

#[test]
fn ex_10_22() -> Result<()> {
    // Example 10-22: Abbreviation with a Superscript
    let expr = r#"<math><mrow><mi>□</mi><mtext> </mtext>
        <msup><mrow><mi mathvariant="normal">m</mi><mspace></mspace></mrow><mn>2</mn></msup><mo>=</mo><mn>100</mn>
        <mtext> </mtext><msup><mpadded lspace="0"><mi>cm</mi></mpadded><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠲⠀⠰⠍⠘⠆⠀⠨⠅⠀⠼⠂⠴⠴⠀⠉⠍⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_10_23() -> Result<()> {
    // Example 10-23: Abbreviation in a Fraction
    let expr = r#"<math><mrow><mfrac><mrow><mi mathvariant="normal">m</mi><mspace></mspace></mrow>
        <mpadded lspace="0"><mi>cm</mi></mpadded></mfrac><mo>×</mo>
        <mfrac><mpadded lspace="0"><mi>cm</mi></mpadded><mpadded lspace="0"><mi>mm</mi></mpadded></mfrac></mrow>
        </math>"#;
    test_braille("Nemeth", expr, "⠹⠰⠍⠌⠉⠍⠼⠈⠡⠹⠉⠍⠌⠍⠍⠼")?;
    return Ok(());
}

#[test]
fn ex_10_24() -> Result<()> {
    // Example 10-24: Single-Letter Abbreviation with No Period
    let expr = r#"<math><mrow><mn>1</mn><mtext> km</mtext><mo>=</mo><mn>1000</mn><mtext> m</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠀⠅⠍⠀⠨⠅⠀⠼⠂⠴⠴⠴⠀⠰⠍")?;
    return Ok(());
}

#[test]
fn ex_10_25() -> Result<()> {
    // Example 10-25: Single-Letter Abbreviation with a Period
    let expr = r#"<math><mrow><mn>1</mn><mtext> c.</mtext><mo>+</mo><mn>1</mn><mtext> c.</mtext><mo>=</mo><mn>2</mn>
        <mtext> c.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠀⠰⠉⠲⠀⠬⠂⠀⠰⠉⠲⠀⠨⠅⠀⠼⠆⠀⠰⠉⠲")?;
    return Ok(());
}

#[test]
fn ex_10_26() -> Result<()> {
    // Example 10-26: Single-Letter Abbreviation with a Period
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>5</mn><mtext> m.</mtext>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>5</mn><mtext> m.</mtext>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo><mn>25</mn><mtext> </mtext>
        <msup><mtext>m.</mtext><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠢⠀⠰⠍⠲⠾⠷⠢⠀⠰⠍⠲⠾⠀⠨⠅⠀⠼⠆⠢⠀⠰⠍⠲⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_10_27() -> Result<()> {
    // Example 10-27: Single-Letter Abbreviation with a Period
    let expr = r#"<math><mfrac><mtext>w.</mtext><mtext>v.</mtext></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠰⠺⠲⠌⠰⠧⠲⠼")?;
    return Ok(());
}

#[test]
fn ex_10_28() -> Result<()> {
    // Example 10-28: Single-Letter Abbreviation with a Period
    let expr = r#"<math><mrow><mn>1000</mn><mtext> </mtext><msup><mtext>yd.</mtext><mn>2</mn></msup><mo>=</mo>
        <mo form="postfix" stretchy="false">?</mo><mtext> </mtext>
        <msup><mtext>m.</mtext><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠴⠴⠀⠽⠙⠲⠘⠆⠀⠨⠅⠀⠿⠀⠰⠍⠲⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_10_29() -> Result<()> {
    // Example 10-29: Abbreviation with a Period
    let expr = r#"<math><mrow><mn>9</mn><mtext> </mtext><msup><mtext>ft.</mtext><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠀⠋⠞⠲⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_10_31() -> Result<()> {
    // Example 10-31: Abbreviation with a Period and a Comma
    let expr = r#"<math><mrow><mn>3</mn>
        <mstyle displaystyle="false" scriptlevel="0"><mfrac><mn>1</mn><mn>2</mn></mfrac></mstyle><mtext> gal.</mtext>
        <mo separator="true">,</mo><mn>2</mn>
        <mstyle displaystyle="false" scriptlevel="0"><mfrac><mn>1</mn><mn>4</mn></mfrac></mstyle><mtext> qt.</mtext>
        <mo separator="true">,</mo><mn>1</mn>
        <mstyle displaystyle="false" scriptlevel="0"><mfrac><mn>1</mn><mn>8</mn></mfrac></mstyle>
        <mtext> pt.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠸⠹⠂⠌⠆⠸⠼⠀⠛⠁⠇⠲⠂⠀⠼⠆⠸⠹⠂⠌⠲⠸⠼⠀⠟⠞⠲⠂⠀⠼⠂⠸⠹⠂⠌⠦⠸⠼⠀⠏⠞⠲")?;
    return Ok(());
}

#[test]
fn ex_10_32() -> Result<()> {
    // Example 10-32: Abbreviation with a Period
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mtext>a.</mtext>
        <mrow><mspace width="0.2778em"></mspace><mo>=</mo><mspace width="0.2778em"></mspace></mrow><mtext>a.</mtext>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠰⠁⠲⠀⠨⠅⠀⠰⠁⠲⠾")?;
    return Ok(());
}

#[test]
fn ex_10_33() -> Result<()> {
    // Example 10-33: Abbreviation with a Period in a Fraction
    let expr = r#"<math><mrow><mn>60</mn><mtext> mph</mtext><mo>=</mo><mn>88</mn><mtext> </mtext><mtext>ft.</mtext>
        <mi>/</mi><mtext>sec.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠴⠀⠍⠏⠓⠀⠨⠅⠀⠼⠦⠦⠀⠋⠞⠲⠸⠌⠎⠑⠉⠲")?;
    return Ok(());
}

#[test]
fn ex_10_34() -> Result<()> {
    // Example 10-34: Set Notation with Abbreviations
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">{</mo><mtext>Ariz.</mtext>
        <mo separator="true">,</mo><mtext>Ark.</mtext><mo separator="true">,</mo><mtext>Conn.</mtext>
        <mo fence="true" form="postfix" stretchy="false">}</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠠⠁⠗⠊⠵⠲⠂⠀⠠⠁⠗⠅⠲⠂⠀⠠⠉⠕⠝⠝⠲⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_10_35() -> Result<()> {
    // Example 10-35: Abbreviations with a Slash Meaning "Over"
    let expr = r#"<math><mrow><mn>6</mn><mtext> min.</mtext><mi>/</mi><mn>360</mn><mtext> sec.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠀⠍⠊⠝⠲⠸⠌⠒⠖⠴⠀⠎⠑⠉⠲")?;
    return Ok(());
}

#[test]
fn ex_10_36() -> Result<()> {
    // Example 10-36: Abbreviations in a Fraction
    let expr = r#"<math>
        <mfrac><mrow><mn>1</mn><mtext> hr</mtext></mrow><mrow><mn>60</mn><mtext> min</mtext></mrow></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠀⠓⠗⠌⠖⠴⠀⠍⠊⠝⠼")?;
    return Ok(());
}

#[test]
fn ex_10_37() -> Result<()> {
    // Example 10-37: Abbreviations in a Subscript
    let expr = r#"<math><msub><mi>S</mi><mtext>part. sum</mtext></msub></math>"#;
    test_braille("Nemeth", expr, "⠠⠎⠰⠏⠁⠗⠞⠲⠀⠰⠎⠥⠍")?;
    return Ok(());
}

#[test]
fn ex_10_38() -> Result<()> {
    // Example 10-38: Abbreviations with a Slash Meaning "Over"
    let expr = r#"<math><mrow><mtext>statvolt-cm</mtext><mi>/</mi><mtext>statamp-oersted</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠎⠞⠁⠞⠧⠕⠇⠞⠤⠉⠍⠸⠌⠎⠞⠁⠞⠁⠍⠏⠤⠕⠑⠗⠎⠞⠑⠙")?;
    return Ok(());
}

#[test]
fn ex_10_39() -> Result<()> {
    // Example 10-39: Abbreviation Not Spaced in Print
    let expr = r#"<math><mrow><mn>26.4</mn><mtext>mpg</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠖⠨⠲⠀⠍⠏⠛")?;
    return Ok(());
}

#[test]
fn ex_10_40() -> Result<()> {
    // Example 10-40: Abbrev. with Parenthesis and Level Indicator
    let expr = r#"<math><mrow><msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>3</mn>
        <mtext> yd</mtext><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>2</mn></msup><mo>=</mo>
        <mn>9</mn><msup><mtext> yd</mtext><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠒⠀⠽⠙⠾⠘⠆⠀⠨⠅⠀⠼⠔⠀⠽⠙⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_10_41() -> Result<()> {
    // Example 10-41: Spacing with a Termination Indicator
    let expr = r#"<math><msqrt><mrow><mn>60</mn><mtext> ft</mtext></mrow></msqrt></math>"#;
    test_braille("Nemeth", expr, "⠜⠖⠴⠀⠋⠞⠻")?;
    return Ok(());
}

#[test]
fn ex_10_42() -> Result<()> {
    // Example 10-42: Spacing with a Fraction Line and Indicator
    let expr = r#"<math>
        <mfrac><mrow><mn>1</mn><mtext> hr.</mtext></mrow><mrow><mn>60</mn><mtext> min.</mtext></mrow></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠀⠓⠗⠲⠌⠖⠴⠀⠍⠊⠝⠲⠼")?;
    return Ok(());
}

#[test]
fn ex_10_44() -> Result<()> {
    // Example 10-44: Spacing with a Symbol of Comparison
    let expr = r#"<math><mrow><mn>3</mn><mtext> ft.</mtext><mo>=</mo><mn>1</mn><mtext> yd.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠀⠋⠞⠲⠀⠨⠅⠀⠼⠂⠀⠽⠙⠲")?;
    return Ok(());
}

#[test]
fn ex_10_45() -> Result<()> {
    // Example 10-45: Spacing with a Symbol of Operation
    let expr = r#"<math><mrow><msub><mi>Q</mi><mn>1</mn></msub><mo>=</mo><msub><mi>U</mi><mn>1</mn></msub><mo>−</mo>
        <mtext>p.e.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠟⠂⠀⠨⠅⠀⠠⠥⠂⠤⠀⠏⠲⠑⠲")?;
    return Ok(());
}

#[test]
fn ex_10_46() -> Result<()> {
    // Example 10-46: Spacing with a Symbol of Operation
    let expr = r#"<math><mrow><mn>6</mn><mtext> yds</mtext><mo>−</mo><mn>2</mn><mtext> ft</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠀⠽⠙⠎⠀⠤⠼⠆⠀⠋⠞")?;
    return Ok(());
}

#[test]
fn ex_10_47() -> Result<()> {
    // Example 10-47: Spacing with a Single-Letter Abbreviation
    let expr = r#"<math><mrow><mtext>N </mtext><msup><mn>35</mn><mo>∘</mo></msup><mtext> W</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠰⠠⠝⠀⠼⠒⠢⠘⠨⠡⠀⠰⠠⠺")?;
    return Ok(());
}

#[test]
fn ex_10_48() -> Result<()> {
    // Example 10-48: Abbrev. with Related Superscript Indicator
    let expr = r#"<math><mrow><mn>5</mn><msup><mtext> ft</mtext><mn>2</mn></msup><mo>+</mo><mn>4</mn>
        <msup><mtext> ft</mtext><mn>2</mn></msup><mo>+</mo><mn>2</mn>
        <msup><mtext> ft</mtext><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠀⠋⠞⠘⠆⠀⠬⠲⠀⠋⠞⠘⠆⠀⠬⠆⠀⠋⠞⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_10_49() -> Result<()> {
    // Example 10-49: Spacing of Abbreviation Following Parenthesis
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>2</mn><mi>x</mi><mo>−</mo>
        <mn>3</mn><mi>y</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mtext> mi.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠆⠭⠤⠒⠽⠾⠀⠍⠊⠲")?;
    return Ok(());
}

#[test]
fn ex_10_50() -> Result<()> {
    // Example 10-50: Abbreviation and Fraction Indicator Spacing
    let expr = r#"<math><mrow><mfrac><mn>1</mn><mn>2</mn></mfrac><mtext> hr.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠆⠼⠀⠓⠗⠲")?;
    return Ok(());
}

#[test]
fn ex_10_52() -> Result<()> {
    // Example 10-52: Abbreviation with Two Spaced Components
    let expr = r#"<math><mrow><mn>1.2</mn><mtext> sq. ft.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠆⠀⠎⠟⠲⠀⠋⠞⠲")?;
    return Ok(());
}

#[test]
fn ex_10_53() -> Result<()> {
    // Example 10-53: Abbreviation with Two Unspaced Components
    let expr = r#"<math><mrow><mn>1.2</mn><mtext> sq.ft.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠆⠀⠎⠟⠲⠋⠞⠲")?;
    return Ok(());
}

#[test]
fn ex_10_54() -> Result<()> {
    // Example 10-54: Abbreviation with a Slash Meaning "Per"
    let expr = r#"<math><mrow><mn>60</mn><mtext> </mtext><mrow><mi mathvariant="normal">s</mi><mspace></mspace></mrow>
        <mi>/</mi><mpadded lspace="0"><mi>min</mi></mpadded></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠴⠀⠰⠎⠸⠌⠍⠊⠝")?;
    return Ok(());
}

#[test]
fn ex_10_55() -> Result<()> {
    // Example 10-55: Abbreviations in a Fraction
    let expr = r#"<math><mfrac><mrow><mn>60</mn><mtext> min</mtext></mrow><mrow><mi mathvariant="normal">h</mi>
        <mspace></mspace></mrow></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠖⠴⠀⠍⠊⠝⠌⠰⠓⠼")?;
    return Ok(());
}

#[test]
fn ex_10_56() -> Result<()> {
    // Example 10-56: Abbreviations and Dot within Parentheses
    let expr = r#"<math><mrow><mn>1</mn><mo>×</mo><msup><mn>10</mn><mn>2</mn></msup><mtext> watt-hour </mtext>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mrow><mi mathvariant="normal">W</mi>
        <mspace></mspace></mrow><mo>⋅</mo><mrow><mi mathvariant="normal">h</mi><mspace></mspace></mrow>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠈⠡⠂⠴⠘⠆⠀⠺⠁⠞⠞⠤⠓⠕⠥⠗⠀⠷⠰⠠⠺⠡⠰⠓⠾")?;
    return Ok(());
}

#[test]
fn ex_10_57() -> Result<()> {
    // Example 10-57: Abbreviations with Parentheses, Dots, Slashes
    let expr = r#"<math><mrow><mn>1</mn><mtext> joule</mtext><mo>=</mo><mn>1</mn><mrow><mi mathvariant="normal">J</mi>
        <mspace></mspace></mrow><mo>=</mo><mn>1</mn><mspace width="0.1667em"></mspace>
        <mrow><mi mathvariant="normal">N</mi><mspace></mspace></mrow><mo>⋅</mo><mrow><mi mathvariant="normal">m</mi>
        <mspace></mspace></mrow><mo>=</mo><mn>1</mn><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mpadded lspace="0"><mi>kg</mi></mpadded><mo>⋅</mo><mrow><mi mathvariant="normal">m</mi><mspace></mspace></mrow>
        <mi>/</mi><msup><mrow><mi mathvariant="normal">s</mi><mspace></mspace></mrow><mn>2</mn></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>⋅</mo><mrow><mi mathvariant="normal">m</mi>
        <mspace></mspace></mrow><mo>=</mo><mn>1</mn><mspace width="0.1667em"></mspace>
        <mpadded lspace="0"><mi>kg</mi></mpadded><mo>⋅</mo>
        <msup><mrow><mi mathvariant="normal">m</mi><mspace></mspace></mrow><mn>2</mn></msup><mi>/</mi>
        <msup><mrow><mi mathvariant="normal">s</mi><mspace></mspace></mrow><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠀⠚⠕⠥⠇⠑⠀⠨⠅⠀⠼⠂⠀⠰⠠⠚⠀⠨⠅⠀⠼⠂⠀⠰⠠⠝⠡⠰⠍⠀⠨⠅⠀⠼⠂⠀⠷⠅⠛⠡⠰⠍⠸⠌⠰⠎⠘⠆⠐⠾⠡⠰⠍⠀⠨⠅⠀⠼⠂⠀⠅⠛⠡⠰⠍⠘⠆⠐⠸⠌⠰⠎⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_10_58() -> Result<()> {
    // Example 10-58: Degrees Celsius
    let expr = r#"<math><mrow><msup><mn>20</mn><mo>∘</mo></msup><mrow><mi mathvariant="normal">C</mi>
        <mspace></mspace></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠴⠘⠨⠡⠐⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_10_58_2() -> Result<()> {
    // Example 10-58: Degrees Celsius (part 2)
    let expr = r#"<math><mrow><msup><mn>20</mn><mo>∘</mo></msup><mtext> </mtext><mrow><mi mathvariant="normal">C</mi>
        <mspace></mspace></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠴⠘⠨⠡⠀⠰⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_10_58_3() -> Result<()> {
    // Example 10-58: Degrees Celsius (part 3)
    let expr = r#"<math><mrow><mn>20</mn><mtext> </mtext>
        <msup><mrow></mrow><mo form="prefix" stretchy="false">∘</mo></msup><mrow><mi mathvariant="normal">C</mi>
        <mspace></mspace></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠴⠀⠘⠨⠡⠐⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_10_58_4() -> Result<()> {
    // Example 10-58: Degrees Celsius (part 4)
    let expr = r#"<math><mrow><msup><mrow></mrow><mo form="prefix" stretchy="false">∘</mo></msup>
        <mrow><mi mathvariant="normal">C</mi><mspace></mspace></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠘⠨⠡⠐⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_10_58_5() -> Result<()> {
    // Example 10-58: Degrees Celsius (part 5)
    let expr = r#"<math><mrow><msup><mn>20</mn><mo>∘</mo></msup><mrow><mi mathvariant="normal">C</mi>
        <mspace></mspace></mrow><mo separator="true">,</mo><msup><mn>30</mn><mo>∘</mo></msup>
        <mrow><mi mathvariant="normal">C</mi><mspace></mspace></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠴⠘⠨⠡⠐⠠⠉⠠⠀⠼⠒⠴⠘⠨⠡⠐⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_10_58_6() -> Result<()> {
    // Example 10-58: Degrees Celsius (part 6)
    let expr = r#"<math><mrow><msup><mn>20</mn><mo>∘</mo></msup><mtext> C</mtext><mo separator="true">,</mo>
        <msup><mn>30</mn><mo>∘</mo></msup><mtext> C</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠴⠘⠨⠡⠀⠰⠠⠉⠂⠀⠼⠒⠴⠘⠨⠡⠀⠰⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_11_1() -> Result<()> {
    // Example 11-1: Question Mark Used in Print
    let expr = r#"<math><mrow><msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mo form="postfix" stretchy="false" lspace="0em" rspace="0em">?</mo>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>3</mn></msup><mo>=</mo>
        <mn>27</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠿⠾⠘⠒⠀⠨⠅⠀⠼⠆⠶")?;
    return Ok(());
}

#[test]
fn ex_11_2() -> Result<()> {
    // Example 11-2: Question Mark Used in Print
    let expr = r#"<math><mrow><mn>92</mn><mtext> in.</mtext><mo>=</mo><mo form="postfix" stretchy="false">?</mo>
        <mtext> ft. </mtext><mo form="postfix" stretchy="false">?</mo><mtext> in.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠆⠀⠊⠝⠲⠀⠨⠅⠀⠿⠀⠋⠞⠲⠀⠿⠀⠊⠝⠲")?;
    return Ok(());
}

#[test]
fn ex_11_3() -> Result<()> {
    // Example 11-3: Question Mark Used in Print
    let expr = r#"<math><mrow><mn>7</mn><mo>×</mo><mn>2</mn><mtext> </mtext><mo form="postfix" stretchy="false">?</mo>
        <mtext> </mtext><mn>14</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠶⠈⠡⠆⠀⠿⠀⠼⠂⠲")?;
    return Ok(());
}

#[test]
fn ex_11_4() -> Result<()> {
    // Example 11-4: Question Mark Used in Print
    let expr = r#"<math><mrow><mo form="postfix" stretchy="false">?</mo><mo>+</mo>
        <mo form="postfix" stretchy="false">?</mo><mo>=</mo><mn>10</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠿⠬⠿⠀⠨⠅⠀⠼⠂⠴")?;
    return Ok(());
}

#[test]
fn ex_11_5() -> Result<()> {
    // Example 11-5: Underlined Question Mark Used in Print
    let expr = r#"<math><mrow><mn>7</mn><mo>−</mo>
        <mrow><munder accentunder="true"><mo form="postfix" stretchy="false" lspace="0em" rspace="0em">?</mo>
        <mo stretchy="true">_</mo></munder></mrow><mo>=</mo><mn>5</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠶⠤⠿⠀⠨⠅⠀⠼⠢")?;
    return Ok(());
}

#[test]
fn ex_11_6() -> Result<()> {
    // Example 11-6: Question Mark with Hyphens Used in Print
    let expr = r#"<math><mn>9</mn><mo>-</mo><mn>5</mn><mo>=</mo><mtext>-?-</mtext></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠤⠢⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_11_7() -> Result<()> {
    // Example 11-7: Blank Space Used in Print
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>5</mn>
        <mo separator="true">,</mo><mspace width="2em"></mspace>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠢⠠⠀⠿⠾")?;
    return Ok(());
}

#[test]
fn ex_11_8() -> Result<()> {
    // Example 11-8: Blank Space Used in Print
    let expr = r#"<math><mrow><mn>5</mn><mo>×</mo><mn>4</mn><mo>=</mo><mspace width="2em"></mspace></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠈⠡⠲⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_11_9() -> Result<()> {
    // Example 11-9: Long Dash Indicating Omission
    let expr = r#"<math><mrow><mn>92</mn><mtext> in.</mtext><mo>=</mo>
        <mrow><munder accentunder="true"><mspace width="2em"></mspace><mo stretchy="true">_</mo></munder></mrow>
        <mtext> ft. </mtext>
        <mrow><munder accentunder="true"><mspace width="2em"></mspace><mo stretchy="true">_</mo></munder></mrow>
        <mtext> in.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠆⠀⠊⠝⠲⠀⠨⠅⠀⠤⠤⠤⠤⠀⠋⠞⠲⠀⠤⠤⠤⠤⠀⠊⠝⠲")?;
    return Ok(());
}

#[test]
fn ex_11_10() -> Result<()> {
    // Example 11-10: Internal Long Dash or Underscore
    let expr = r#"<math><mn>35</mn><munder intent=":blank"><mspace width="1em"/><mo>_</mo></munder>
        <mn>,862</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠢⠿⠠⠦⠖⠆")?;
    return Ok(());
}

#[test]
fn ex_11_11() -> Result<()> {
    // Example 11-11: Ellipsis Used in Print
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>2</mn>
        <mo separator="true">,</mo><mn>4</mn><mo separator="true">,</mo><mn>6</mn><mo separator="true">,</mo><mi>…</mi>
        <mo separator="true">,</mo><mn>12</mn><mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠆⠠⠀⠲⠠⠀⠖⠠⠀⠄⠄⠄⠠⠀⠂⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_11_12() -> Result<()> {
    // Example 11-12: Shapes Used in Print
    let expr = r#"<math><mrow><mi>□</mi><mo>+</mo><mo form="prefix" stretchy="false">◯</mo><mo>=</mo>
        <mn>5</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠲⠬⠫⠉⠀⠨⠅⠀⠼⠢")?;
    return Ok(());
}

#[test]
fn ex_11_14() -> Result<()> {
    // Example 11-14: Dash Used in Print
    let expr = r#"<math><mrow><mtext>five</mtext><mo>×</mo>
        <mrow><munder accentunder="true"><mspace width="2em"></mspace><mo stretchy="true">_</mo></munder></mrow>
        <mo>=</mo><mtext>fifteen</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠋⠊⠧⠑⠈⠡⠀⠤⠤⠤⠤⠀⠨⠅⠀⠋⠊⠋⠞⠑⠑⠝")?;
    return Ok(());
}

#[test]
fn ex_11_15() -> Result<()> {
    // Example 11-15: Shapes Used to Show Omission
    let expr = r#"<math><mrow><mi>□</mi><mo>−</mo><mi>△</mi><mo>=</mo><mn>2</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠲⠤⠫⠞⠀⠨⠅⠀⠼⠆")?;
    return Ok(());
}

#[test]
fn ex_11_16() -> Result<()> {
    // Example 11-16: Blank Space Showing Omission
    let expr = r#"<math><mrow><mn>16</mn><mo>÷</mo><mn>4</mn><mspace width="2em"></mspace><mn>4</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠖⠨⠌⠲⠀⠿⠀⠼⠲")?;
    return Ok(());
}

#[test]
fn ex_11_17() -> Result<()> {
    // Example 11-17: Omission Symbol Punctuated Mathematically
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>1</mn>
        <mo separator="true">,</mo><mn>2</mn><mo separator="true">,</mo><mn>3</mn><mo separator="true">,</mo><mn>4</mn>
        <mo separator="true">,</mo><mo form="postfix" stretchy="false">?</mo><mo separator="true">,</mo><mn>6</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠂⠠⠀⠆⠠⠀⠒⠠⠀⠲⠠⠀⠿⠠⠀⠖⠾")?;
    return Ok(());
}

#[test]
fn ex_11_25() -> Result<()> {
    // Example 11-25: Number of General Omission Symbols
    let expr = r#"<math><mrow><mn>2,</mn><mo form="postfix" stretchy="false">?</mo>
        <mo form="postfix" stretchy="false">?</mo><mn>7</mn><mo>+</mo><mn>1</mn>
        <mo form="postfix" stretchy="false">?</mo><mo form="postfix" stretchy="false">?</mo><mo>=</mo>
        <mn>2,956</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠠⠿⠿⠶⠬⠂⠿⠿⠀⠨⠅⠀⠼⠆⠠⠔⠢⠖")?;
    return Ok(());
}

#[test]
fn ex_12_3_2() -> Result<()> {
    // Example 12-3: Cancellation in a Fraction Without Replacement (part 2)
    let expr = r#"<math><mrow><mfrac><menclose notation="updiagonalstrike"><mrow>
        <mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mo>+</mo><mi>y</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mrow></mrow></menclose>
        <mrow><menclose notation="updiagonalstrike"><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mi>x</mi><mo>+</mo><mi>y</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mrow></mrow></menclose><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>y</mi><mo>+</mo>
        <mi>z</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></mfrac><mo>=</mo>
        <mfrac><mn>1</mn><mrow><mi>y</mi><mo>+</mo><mi>z</mi></mrow></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠪⠷⠭⠬⠽⠾⠻⠌⠪⠷⠭⠬⠽⠾⠻⠷⠽⠬⠵⠾⠼⠀⠨⠅⠀⠹⠂⠌⠽⠬⠵⠼")?;
    return Ok(());
}

#[test]
fn ex_12_5_2() -> Result<()> {
    // Example 12-5: Cancellation Without Replacement (part 2)
    let expr = r#"<math><mfrac><mrow><menclose notation="updiagonalstrike"><mi>x</mi><mrow></mrow></menclose>
        <menclose notation="updiagonalstrike"><mi>y</mi><mrow></mrow></menclose></mrow>
        <mrow><menclose notation="updiagonalstrike"><mi>x</mi><mrow></mrow></menclose>
        <menclose notation="updiagonalstrike"><mi>y</mi><mrow></mrow></menclose><mi>z</mi></mrow></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠪⠭⠻⠪⠽⠻⠌⠪⠭⠻⠪⠽⠻⠵⠼")?;
    return Ok(());
}

#[test]
fn ex_12_6_2() -> Result<()> {
    // Example 12-6: Cancellation of Abbreviations (part 2)
    let expr = r#"<math><mrow><mn>7888</mn><mspace width="0.1667em"></mspace>
        <menclose notation="updiagonalstrike"><msup><mtext>in.</mtext><mn>3</mn></msup><mrow></mrow></menclose>
        <mo>⋅</mo><mfrac><mrow><mn>1</mn><msup><mtext> ft</mtext><mn>3</mn></msup></mrow><mrow><mn>1728</mn>
        <mspace width="0.1667em"></mspace>
        <menclose notation="updiagonalstrike"><msup><mtext>in.</mtext><mn>3</mn></msup><mrow></mrow></menclose></mrow>
        </mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠶⠦⠦⠦⠀⠪⠊⠝⠲⠘⠒⠐⠻⠀⠡⠹⠂⠀⠋⠞⠘⠒⠐⠌⠂⠶⠆⠦⠀⠪⠊⠝⠲⠘⠒⠐⠻⠼")?;
    return Ok(());
}

#[test]
fn ex_13_1() -> Result<()> {
    // Example 13-1: Simple Fraction with Horizontal Fraction Line
    let expr = r#"<math><mfrac><mn>1</mn><mn>3</mn></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠒⠼")?;
    return Ok(());
}

#[test]
fn ex_13_2() -> Result<()> {
    // Example 13-2: Simple Fraction at the Superscript Level
    let expr = r#"<math><msup><mi>x</mi><mfrac><mn scriptlevel="2">1</mn><mn scriptlevel="2">2</mn></mfrac></msup>
        </math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠹⠂⠌⠆⠼")?;
    return Ok(());
}

#[test]
fn ex_13_3() -> Result<()> {
    // Example 13-3: Simple Fraction with Horizontal Fraction Line
    let expr = r#"<math><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>c</mi></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠁⠬⠃⠌⠉⠼")?;
    return Ok(());
}

#[test]
fn ex_13_4() -> Result<()> {
    // Example 13-4: Simple Fraction with Superscript Fraction
    let expr = r#"<math><mfrac>
        <msup><mi>x</mi><mfrac><mn scriptlevel="2">1</mn><mn scriptlevel="2">2</mn></mfrac></msup>
        <mn>2</mn></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠭⠘⠹⠂⠌⠆⠼⠐⠌⠆⠼")?;
    return Ok(());
}

#[test]
fn ex_13_5() -> Result<()> {
    // Example 13-5: Simple Fraction with Horizontal Fraction Line
    let expr = r#"<math><mrow><mtext>rate</mtext><mo>=</mo>
        <mfrac><mtext>distance</mtext><mtext>time</mtext></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠗⠁⠞⠑⠀⠨⠅⠀⠹⠙⠊⠎⠞⠁⠝⠉⠑⠌⠞⠊⠍⠑⠼")?;
    return Ok(());
}

#[test]
fn ex_13_6() -> Result<()> {
    // Example 13-6: Simple Fraction with Diagonal Fraction Line
    let expr = r#"<math><mfrac bevelled="true"><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mrow><mi>c</mi><mo>+</mo>
        <mi>d</mi></mrow></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠁⠬⠃⠸⠌⠉⠬⠙⠼")?;
    return Ok(());
}

#[test]
fn ex_13_7() -> Result<()> {
    // Example 13-7: Simple Fraction with Diagonal Fraction Line
    let expr = r#"<math><mn>3</mn><mfrac bevelled="true"><mi>x</mi><mi>y</mi></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠹⠭⠸⠌⠽⠼")?;
    return Ok(());
}

#[test]
fn ex_13_8() -> Result<()> {
    // Example 13-8: Mixed Number with Horizontal Fraction Line
    let expr = r#"<math><mrow><mn>4</mn><mfrac><mn>3</mn><mn>8</mn></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠸⠹⠒⠌⠦⠸⠼")?;
    return Ok(());
}

#[test]
fn ex_13_9() -> Result<()> {
    // Example 13-9: Mixed Number with Diagonal Fraction Line
    let expr = r#"<math><mn>2</mn><mfrac bevelled="true"><mn>3</mn><mn>4</mn></mfrac><mi>x</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠸⠹⠒⠸⠌⠲⠸⠼⠭")?;
    return Ok(());
}

#[test]
fn ex_13_10() -> Result<()> {
    // Example 13-10: Numerator and Denominator at the Same Level
    let expr = r#"<math><mrow><mn>1</mn><mi>/</mi><mn>3</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠒")?;
    return Ok(());
}

#[test]
fn ex_13_11() -> Result<()> {
    // Example 13-11: Superscript Fraction
    let expr = r#"<math><msup><mi>x</mi><mrow><mn>1</mn><mi>/</mi><mn>2</mn></mrow></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠂⠸⠌⠆")?;
    return Ok(());
}

#[test]
fn ex_13_12() -> Result<()> {
    // Example 13-12: Numerator and Denominator at the Same Level
    let expr = r#"<math><mrow><msup><mi>x</mi><mfrac><mn scriptlevel="2">1</mn><mn scriptlevel="2">2</mn></mfrac></msup>
        <mi>/</mi><mn>2</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠹⠂⠌⠆⠼⠐⠸⠌⠆")?;
    return Ok(());
}

#[test]
fn ex_13_13() -> Result<()> {
    // Example 13-13: Numerator and Denominator at the Same Level
    let expr = r#"<math><mrow><msup><mi>x</mi><mrow><mn>1</mn><mi>/</mi><mn>2</mn></mrow></msup><mi>/</mi>
        <mn>7</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠂⠸⠌⠆⠐⠸⠌⠶")?;
    return Ok(());
}

#[test]
fn ex_13_14() -> Result<()> {
    // Example 13-14: Numerator and Denominator at the Same Level
    let expr = r#"<math><mrow><mi>a</mi><mo>+</mo><mi>b</mi><mi>/</mi><mi>c</mi><mo>+</mo><mi>d</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠬⠃⠸⠌⠉⠬⠙")?;
    return Ok(());
}

#[test]
fn ex_13_15() -> Result<()> {
    // Example 13-15: Numerator and Denominator at the Same Level
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>a</mi><mo>+</mo><mi>b</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mi>/</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>c</mi><mo>+</mo><mi>d</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠁⠬⠃⠾⠸⠌⠷⠉⠬⠙⠾")?;
    return Ok(());
}

#[test]
fn ex_13_19() -> Result<()> {
    // Example 13-19: Mixed Number with Diagonal Fraction Line
    let expr = r#"<math><mn>4</mn><mfrac bevelled="true"><mn>3</mn><mn>8</mn></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠸⠹⠒⠸⠌⠦⠸⠼")?;
    return Ok(());
}

#[test]
fn ex_13_20() -> Result<()> {
    // Example 13-20: Expression That Includes a Letter
    let expr = r#"<math><mrow><mi>x</mi><mfrac><mn>3</mn><mn>8</mn></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠹⠒⠌⠦⠼")?;
    return Ok(());
}

#[test]
fn ex_13_21() -> Result<()> {
    // Example 13-21: Expression That Includes a Letter
    let expr = r#"<math><mi>x</mi><mfrac bevelled="true"><mn>3</mn><mn>8</mn></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠭⠹⠒⠸⠌⠦⠼")?;
    return Ok(());
}

#[test]
fn ex_13_22() -> Result<()> {
    // Example 13-22: Fraction Containing a Letter
    let expr = r#"<math><mrow><mn>3</mn><mfrac><mn>1</mn><mi>y</mi></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠹⠂⠌⠽⠼")?;
    return Ok(());
}

#[test]
fn ex_13_23() -> Result<()> {
    // Example 13-23: Complex Fraction
    let expr = r#"<math><mfrac><mfrac><mn scriptlevel="2">3</mn><mn scriptlevel="2">8</mn></mfrac><mn>5</mn></mfrac>
        </math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠹⠒⠌⠦⠼⠠⠌⠢⠠⠼")?;
    return Ok(());
}

#[test]
fn ex_13_24() -> Result<()> {
    // Example 13-24: Complex Fraction
    let expr = r#"<math><mfrac><mfrac><mn scriptlevel="2">1</mn><mn scriptlevel="2">2</mn></mfrac><mrow><mn>2</mn>
        <mfrac><mn scriptlevel="2">2</mn><mn scriptlevel="2">3</mn></mfrac></mrow></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠹⠂⠌⠆⠼⠠⠌⠆⠸⠹⠆⠌⠒⠸⠼⠠⠼")?;
    return Ok(());
}

#[test]
fn ex_13_25() -> Result<()> {
    // Example 13-25: Complex Fraction
    let expr = r#"<math>
        <mfrac><mrow><mn>2</mn><mi>/</mi><mn>3</mn></mrow><mrow><mn>3</mn><mi>/</mi><mn>2</mn></mrow></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠆⠸⠌⠒⠠⠌⠒⠸⠌⠆⠠⠼")?;
    return Ok(());
}

#[test]
fn ex_13_26() -> Result<()> {
    // Example 13-26: Complex Fraction
    let expr = r#"<math><mfrac><mfrac bevelled="true"><mn>2</mn><mn>3</mn></mfrac>
        <mfrac bevelled="true"><mn>3</mn><mn>2</mn></mfrac></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠹⠆⠸⠌⠒⠼⠠⠌⠹⠒⠸⠌⠆⠼⠠⠼")?;
    return Ok(());
}

#[test]
fn ex_13_27() -> Result<()> {
    // Example 13-27: Complex Fraction
    let expr = r#"<math><mfrac><mn>5</mn><mrow><mn>4</mn>
        <mfrac><mn scriptlevel="2">3</mn><mn scriptlevel="2">8</mn></mfrac></mrow></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠢⠠⠌⠲⠸⠹⠒⠌⠦⠸⠼⠠⠼")?;
    return Ok(());
}

#[test]
fn ex_13_28() -> Result<()> {
    // Example 13-28: Complex Fraction
    let expr = r#"<math><mfrac><mfrac bevelled="true"><mn>3</mn><mn>4</mn></mfrac><mn>5</mn></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠹⠒⠸⠌⠲⠼⠠⠌⠢⠠⠼")?;
    return Ok(());
}

#[test]
fn ex_13_29() -> Result<()> {
    // Example 13-29: Complex Fraction
    let expr = r#"<math>
        <mfrac bevelled="true"><mfrac><mn>1</mn><mn>2</mn></mfrac><mfrac><mn>3</mn><mn>4</mn></mfrac></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠹⠂⠌⠆⠼⠠⠸⠌⠹⠒⠌⠲⠼⠠⠼")?;
    return Ok(());
}

#[test]
fn ex_13_30() -> Result<()> {
    // Example 13-30: Complex Fraction with Words
    let expr = r#"<math><mrow><mfrac><mrow><mn>60</mn><mtext> miles</mtext></mrow><mrow><mn>30</mn>
        <mfrac><mtext scriptlevel="2">miles</mtext><mtext scriptlevel="2">hour</mtext></mfrac></mrow></mfrac><mo>=</mo>
        <mn>2</mn><mtext> hours</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠖⠴⠀⠍⠊⠇⠑⠎⠠⠌⠒⠴⠹⠍⠊⠇⠑⠎⠌⠓⠕⠥⠗⠼⠠⠼⠀⠨⠅⠀⠼⠆⠀⠓⠕⠥⠗⠎")?;
    return Ok(());
}

#[test]
fn ex_13_31() -> Result<()> {
    // Example 13-31: Fraction with Superscript Complex Fraction
    let expr = r#"<math><mfrac><mi>a</mi><msup><mi>b</mi>
        <mfrac><mfrac scriptlevel="2"><mn scriptlevel="2">3</mn><mn scriptlevel="2">4</mn></mfrac>
        <mfrac scriptlevel="2"><mn scriptlevel="2">5</mn><mn scriptlevel="2">6</mn></mfrac></mfrac></msup></mfrac>
        </math>"#;
    test_braille("Nemeth", expr, "⠹⠁⠌⠃⠘⠠⠹⠹⠒⠌⠲⠼⠠⠌⠹⠢⠌⠖⠼⠠⠼⠐⠼")?;
    return Ok(());
}

#[test]
fn ex_13_35() -> Result<()> {
    // Example 13-35: Fully Linear Hypercomplex Fraction
    let expr = r#"<math><mfrac><mfrac><mrow scriptlevel="2"><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mn>1</mn><mo>−</mo><mi>x</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mfrac><mi scriptlevel="2">d</mi><mrow scriptlevel="2"><mi>d</mi><mi>x</mi></mrow></mfrac>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>2</mn><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>−</mo><mn>2</mn><mi>x</mi>
        <mfrac><mi scriptlevel="2">d</mi><mrow scriptlevel="2"><mi>d</mi><mi>x</mi></mrow></mfrac>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>1</mn><mo>−</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow>
        <msup scriptlevel="2"><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>1</mn><mo>−</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn scriptlevel="2">2</mn></msup></mfrac>
        <mrow><mn>1</mn><mo>+</mo><msup><mrow><mo fence="true" form="prefix" stretchy="true">(</mo>
        <mfrac><mrow scriptlevel="2"><mn>2</mn><mi>x</mi></mrow><mrow scriptlevel="2"><mn>1</mn><mo>−</mo>
        <mi>x</mi></mrow></mfrac><mo fence="true" form="postfix" stretchy="true">)</mo></mrow>
        <mn>2</mn></msup></mrow></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠠⠠⠹⠠⠹⠷⠂⠤⠭⠾⠹⠙⠌⠙⠭⠼⠷⠆⠭⠾⠤⠆⠭⠹⠙⠌⠙⠭⠼⠷⠂⠤⠭⠾⠠⠌⠷⠂⠤⠭⠾⠘⠆⠐⠠⠼⠠⠠⠌⠂⠬⠷⠹⠆⠭⠌⠂⠤⠭⠼⠾⠘⠆⠐⠠⠠⠼")?;
    return Ok(());
}

#[test]
fn ex_14_1() -> Result<()> {
    // Example 14-1: Subscript Number by Itself
    let expr = r#"<math><msub><mi>x</mi><mn>2</mn></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠆")?;
    return Ok(());
}

#[test]
fn ex_14_2() -> Result<()> {
    // Example 14-2: Superscript Degree Sign by Itself
    let expr = r#"<math><mo>°</mo></math>"#;
    test_braille("Nemeth", expr, "⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_14_3() -> Result<()> {
    // Example 14-3: Superscript Number
    let expr = r#"<math><msup><mi>x</mi><mn>2</mn></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_14_4() -> Result<()> {
    // Example 14-4: Superscript Number
    let expr = r#"<math><msup><mi>y</mi><mn>3</mn></msup></math>"#;
    test_braille("Nemeth", expr, "⠽⠘⠒")?;
    return Ok(());
}

#[test]
fn ex_14_5() -> Result<()> {
    // Example 14-5: Superscript Asterisk
    let expr = r#"<math><msup><mi>x</mi><mo form="prefix" stretchy="false">∗</mo></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠈⠼")?;
    return Ok(());
}

#[test]
fn ex_14_6() -> Result<()> {
    // Example 14-6: Superscript Negative Number
    let expr = r#"<math><msup><mi>x</mi><mrow><mo form="prefix" stretchy="false" lspace="0em" rspace="0em">−</mo>
        <mn>2</mn></mrow></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠤⠆")?;
    return Ok(());
}

#[test]
fn ex_14_7() -> Result<()> {
    // Example 14-7: Subscript Letter
    let expr = r#"<math><msub><mi>x</mi><mi>a</mi></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠁")?;
    return Ok(());
}

#[test]
fn ex_14_8() -> Result<()> {
    // Example 14-8: Subscript Negative Number
    let expr = r#"<math><msub><mi>x</mi><mrow><mo form="prefix" stretchy="false" lspace="0em" rspace="0em">−</mo>
        <mn>2</mn></mrow></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠤⠆")?;
    return Ok(());
}

#[test]
fn ex_14_9() -> Result<()> {
    // Example 14-9: Superscript Letter with Superscript Letter
    let expr = r#"<math><msup><mi>n</mi><msup><mi>x</mi><mi>y</mi></msup></msup></math>"#;
    test_braille("Nemeth", expr, "⠝⠘⠭⠘⠘⠽")?;
    return Ok(());
}

#[test]
fn ex_14_10() -> Result<()> {
    // Example 14-10: Superscript Letter with Subscript Letter
    let expr = r#"<math><msup><mi>x</mi><msub><mi>n</mi><mi>a</mi></msub></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠝⠘⠰⠁")?;
    return Ok(());
}

#[test]
fn ex_14_11() -> Result<()> {
    // Example 14-11: Subscript Letter with Superscript Letter
    let expr = r#"<math><msub><mi>x</mi><msup><mi>n</mi><mi>a</mi></msup></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠝⠰⠘⠁")?;
    return Ok(());
}

#[test]
fn ex_14_12() -> Result<()> {
    // Example 14-12: Subscript Letter with Subscript Letter
    let expr = r#"<math><msub><mi>n</mi><msub><mi>x</mi><mi>y</mi></msub></msub></math>"#;
    test_braille("Nemeth", expr, "⠝⠰⠭⠰⠰⠽")?;
    return Ok(());
}

#[test]
fn ex_14_13() -> Result<()> {
    // Example 14-13: Superscript with Three Components
    let expr = r#"<math><msup><mi>n</mi><msup><mi>x</mi><msup><mi>y</mi><mi scriptlevel="2">z</mi></msup></msup></msup>
        </math>"#;
    test_braille("Nemeth", expr, "⠝⠘⠭⠘⠘⠽⠘⠘⠘⠵")?;
    return Ok(());
}

#[test]
fn ex_14_14() -> Result<()> {
    // Example 14-14: Superscript with Three Components
    let expr = r#"<math><msup><mi>x</mi><msup><mi>y</mi><msub><mi>z</mi><mi scriptlevel="2">a</mi></msub></msup></msup>
        </math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠽⠘⠘⠵⠘⠘⠰⠁")?;
    return Ok(());
}

#[test]
fn ex_14_15() -> Result<()> {
    // Example 14-15: Superscript with Three Components
    let expr = r#"<math><msup><mi>x</mi><msub><mi>y</mi><msup><mi>a</mi><mi scriptlevel="2">n</mi></msup></msub></msup>
        </math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠽⠘⠰⠁⠘⠰⠘⠝")?;
    return Ok(());
}

#[test]
fn ex_14_16() -> Result<()> {
    // Example 14-16: Superscript with Three Components
    let expr = r#"<math><msup><mi>n</mi><msub><mi>x</mi><msub><mi>a</mi><mi scriptlevel="2">j</mi></msub></msub></msup>
        </math>"#;
    test_braille("Nemeth", expr, "⠝⠘⠭⠘⠰⠁⠘⠰⠰⠚")?;
    return Ok(());
}

#[test]
fn ex_14_17() -> Result<()> {
    // Example 14-17: Subscript with Three Components
    let expr = r#"<math><msub><mi>x</mi><msup><mi>a</mi><msup><mi>r</mi><mi scriptlevel="2">n</mi></msup></msup></msub>
        </math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠁⠰⠘⠗⠰⠘⠘⠝")?;
    return Ok(());
}

#[test]
fn ex_14_18() -> Result<()> {
    // Example 14-18: Subscript with Three Components
    let expr = r#"<math><msub><mi>x</mi><msup><mi>a</mi><msub><mi>n</mi><mi scriptlevel="2">b</mi></msub></msup></msub>
        </math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠁⠰⠘⠝⠰⠘⠰⠃")?;
    return Ok(());
}

#[test]
fn ex_14_19() -> Result<()> {
    // Example 14-19: Subscript with Three Components
    let expr = r#"<math><msub><mi>x</mi><msub><mi>p</mi><msup><mi>a</mi><mi scriptlevel="2">m</mi></msup></msub></msub>
        </math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠏⠰⠰⠁⠰⠰⠘⠍")?;
    return Ok(());
}

#[test]
fn ex_14_20() -> Result<()> {
    // Example 14-20: Subscript with Three Components
    let expr = r#"<math><msub><mi>n</mi><msub><mi>x</mi><msub><mi>y</mi><mi scriptlevel="2">z</mi></msub></msub></msub>
        </math>"#;
    test_braille("Nemeth", expr, "⠝⠰⠭⠰⠰⠽⠰⠰⠰⠵")?;
    return Ok(());
}

#[test]
fn ex_14_21() -> Result<()> {
    // Example 14-21: Superscript with Four Components
    let expr = r#"<math>
        <msup><mi>n</mi><msup><mi>x</mi><msup><mi>y</mi><msup><mi>z</mi><mo>…</mo></msup></msup></msup></msup></math>"#;
    test_braille("Nemeth", expr, "⠝⠘⠭⠘⠘⠽⠘⠘⠘⠵⠘⠘⠘⠘⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_14_22() -> Result<()> {
    // Example 14-22: Subscript with Four Components
    let expr = r#"<math>
        <msub><mi>n</mi><msub><mi>x</mi><msub><mi>y</mi><msub><mi>z</mi><mo>…</mo></msub></msub></msub></msub></math>"#;
    test_braille("Nemeth", expr, "⠝⠰⠭⠰⠰⠽⠰⠰⠰⠵⠰⠰⠰⠰⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_14_23() -> Result<()> {
    // Example 14-23: Left Superscript
    let expr = r#"<math><mmultiscripts><mi>n</mi><mprescripts/><none/><mi>x</mi></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠘⠭⠐⠝")?;
    return Ok(());
}

#[test]
fn ex_14_24() -> Result<()> {
    // Example 14-24: Left Superscript
    let expr = r#"<math><mmultiscripts><mi>x</mi><mprescripts/><none/><mo>−</mo></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠘⠤⠐⠭")?;
    return Ok(());
}

#[test]
fn ex_14_25() -> Result<()> {
    // Example 14-25: Left Subscript
    let expr = r#"<math><mmultiscripts><mi>n</mi><mprescripts/><mi>x</mi><none/></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠰⠭⠐⠝")?;
    return Ok(());
}

#[test]
fn ex_14_26() -> Result<()> {
    // Example 14-26: Left and Right Subscripts
    let expr = r#"<math><mmultiscripts><mi>n</mi><mi>y</mi><none/><mprescripts/><mi>x</mi><none/></mmultiscripts>
        </math>"#;
    test_braille("Nemeth", expr, "⠰⠭⠐⠝⠰⠽")?;
    return Ok(());
}

#[test]
fn ex_14_27() -> Result<()> {
    // Example 14-27: Right Superscript with Left Superscript
    let expr = r#"<math><msup><mn>10</mn><mmultiscripts><mn>4</mn><mprescripts/><none/><mo>−</mo></mmultiscripts></msup>
        </math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠘⠘⠤⠘⠲")?;
    return Ok(());
}

#[test]
fn ex_14_28() -> Result<()> {
    // Example 14-28: Left Superscript with Subscript
    let expr = r#"<math><mmultiscripts><mi>x</mi><mprescripts/><none/><msub><mi>n</mi><mi>a</mi></msub></mmultiscripts>
        </math>"#;
    test_braille("Nemeth", expr, "⠘⠝⠘⠰⠁⠐⠭")?;
    return Ok(());
}

#[test]
fn ex_14_29() -> Result<()> {
    // Example 14-29: Left Superscript with Left Subscript
    let expr = r#"<math><mmultiscripts><mi>x</mi><mprescripts/><none/>
        <mmultiscripts><mi>n</mi><mprescripts/><mi>a</mi><none/></mmultiscripts></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠘⠰⠁⠘⠝⠐⠭")?;
    return Ok(());
}

#[test]
fn ex_14_30() -> Result<()> {
    // Example 14-30: Left Subscript with Superscript
    let expr = r#"<math><mmultiscripts><mi>x</mi><mprescripts/><msup><mi>n</mi><mi>a</mi></msup><none/></mmultiscripts>
        </math>"#;
    test_braille("Nemeth", expr, "⠰⠝⠰⠘⠁⠐⠭")?;
    return Ok(());
}

#[test]
fn ex_14_31() -> Result<()> {
    // Example 14-31: Left Subscript with Left Superscript
    let expr = r#"<math><mmultiscripts><mi>x</mi><mprescripts/>
        <mmultiscripts><mi>n</mi><mprescripts/><none/><mi>a</mi></mmultiscripts><none/></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠰⠘⠁⠰⠝⠐⠭")?;
    return Ok(());
}

#[test]
fn ex_14_32() -> Result<()> {
    // Example 14-32: Left Subscript with Subscript
    let expr = r#"<math><mmultiscripts><mi>n</mi><mprescripts/><msub><mi>x</mi><mi>y</mi></msub><none/></mmultiscripts>
        </math>"#;
    test_braille("Nemeth", expr, "⠰⠭⠰⠰⠽⠐⠝")?;
    return Ok(());
}

#[test]
fn ex_14_33() -> Result<()> {
    // Example 14-33: Left Subscript with Left Subscript
    let expr = r#"<math><mmultiscripts><mi>n</mi><mprescripts/>
        <mmultiscripts><mi>x</mi><mprescripts/><mi>y</mi><none/></mmultiscripts><none/></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠰⠰⠽⠰⠭⠐⠝")?;
    return Ok(());
}

#[test]
fn ex_14_34() -> Result<()> {
    // Example 14-34: Right Subscript Followed by Left Superscript
    let expr = r#"<math><msub><mi>p</mi><mi>b</mi></msub>
        <mmultiscripts><mi>x</mi><mprescripts/><none/><mi>c</mi></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠏⠰⠃⠐⠘⠉⠐⠭")?;
    return Ok(());
}

#[test]
fn ex_14_35() -> Result<()> {
    // Example 14-35: Right Superscript Followed by Left Subscript
    let expr = r#"<math><msup><mi>p</mi><mi>b</mi></msup>
        <mmultiscripts><mi>x</mi><mprescripts/><mi>c</mi><none/></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠏⠘⠃⠐⠰⠉⠐⠭")?;
    return Ok(());
}

#[test]
fn ex_14_36() -> Result<()> {
    // Example 14-36: Right Numeric Subscript to a Letter
    let expr = r#"<math><msub><mi>x</mi><mn>1</mn></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠂")?;
    return Ok(());
}

#[test]
fn ex_14_37() -> Result<()> {
    // Example 14-37: Right Numeric Subscript to a Letter
    let expr = r#"<math><msub><mi>x</mi><mn>11</mn></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠂⠂")?;
    return Ok(());
}

#[test]
fn ex_14_38() -> Result<()> {
    // Example 14-38: Right Numeric Subscript to a German Letter
    let expr = r#"<math><msub><mi>𝔄</mi><mn>1</mn></msub></math>"#;
    test_braille("Nemeth", expr, "⠸⠠⠁⠂")?;
    return Ok(());
}

#[test]
fn ex_14_39() -> Result<()> {
    // Example 14-39: Right Numeric Subscript to a Prime
    let expr = r#"<math><msub><msup><mi>x</mi><mo lspace="0em" rspace="0em">′</mo></msup><mn>1</mn></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠂")?;
    return Ok(());
}

#[test]
fn ex_14_40() -> Result<()> {
    // Example 14-40: Right Subscript with a Subscript
    let expr = r#"<math><msub><mi>x</mi><msub><mi>i</mi><mn>1</mn></msub></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠊⠰⠰⠂")?;
    return Ok(());
}

#[test]
fn ex_14_41() -> Result<()> {
    // Example 14-41: Subscript to an Abbreviated Function Name
    let expr = r#"<math><mrow><msub><mi>log</mi><mn>2</mn></msub><mo>⁡</mo><mspace width="0.1667em"></mspace>
        <mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠇⠕⠛⠆⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_14_42() -> Result<()> {
    // Example 14-42: Right Numeric Subscript to a Number
    let expr = r#"<math><msub><mn>12</mn><mn>7</mn></msub></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠰⠶")?;
    return Ok(());
}

#[test]
fn ex_14_43() -> Result<()> {
    // Example 14-43: Right Numeric Subscript to Punctuation
    let expr = r#"<math><msub><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <msub><mpadded lspace="0"><mi>CO</mi></mpadded><mn>3</mn></msub>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>2</mn></msub></math>"#;
    test_braille("Nemeth", expr, "⠷⠠⠉⠠⠕⠒⠾⠰⠆")?;
    return Ok(());
}

#[test]
fn ex_14_44() -> Result<()> {
    // Example 14-44: Right Numeric Subscript to Chemical Symbols
    let expr = r#"<math><mrow><mrow><mi mathvariant="normal">N</mi><mspace></mspace></mrow>
        <msub><mrow><mi mathvariant="normal">a</mi><mspace></mspace></mrow><mn>2</mn></msub>
        <mrow><mi mathvariant="normal">C</mi><mspace></mspace></mrow>
        <msub><mrow><mi mathvariant="normal">O</mi><mspace></mspace></mrow><mn>3</mn></msub></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠝⠁⠆⠠⠉⠠⠕⠒")?;
    return Ok(());
}

#[test]
fn ex_14_45() -> Result<()> {
    // Example 14-45: Right Numeric Subscript to a Word
    let expr = r#"<math><msub><mtext>seven</mtext><mn>3</mn></msub></math>"#;
    test_braille("Nemeth", expr, "⠎⠑⠧⠑⠝⠰⠒")?;
    return Ok(());
}

#[test]
fn ex_14_46() -> Result<()> {
    // Example 14-46: Right Subscript with a Superscript
    let expr = r#"<math><msub><mi>x</mi><msup><mn>2</mn><mi>n</mi></msup></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠆⠰⠘⠝")?;
    return Ok(());
}

#[test]
fn ex_14_47() -> Result<()> {
    // Example 14-47: Subscript with Prime Sign
    let expr = r#"<math><msub><mi>x</mi><msup><mn>2</mn><mo lspace="0em" rspace="0em">′</mo></msup></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠆⠄")?;
    return Ok(());
}

#[test]
fn ex_14_48() -> Result<()> {
    // Example 14-48: Right Subscript with Plus Sign
    let expr = r#"<math><msub><mi>x</mi><mrow><mn>2</mn><mo>+</mo><mi>k</mi></mrow></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠆⠬⠅")?;
    return Ok(());
}

#[test]
fn ex_14_49() -> Result<()> {
    // Example 14-49: Right Subscript with a Diagonal Line
    let expr = r#"<math><msub><mi>x</mi><mrow><mn>1</mn><mi>/</mi><mn>2</mn></mrow></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠂⠸⠌⠆")?;
    return Ok(());
}

#[test]
fn ex_14_50() -> Result<()> {
    // Example 14-50: Left Numeric Subscript
    let expr = r#"<math><mmultiscripts><mi>x</mi><mn>1</mn><none/><mprescripts/><mn>3</mn><none/></mmultiscripts>
        </math>"#;
    test_braille("Nemeth", expr, "⠰⠒⠐⠭⠂")?;
    return Ok(());
}

#[test]
fn ex_14_51() -> Result<()> {
    // Example 14-51: Non-Numeric Subscript
    let expr = r#"<math><msub><mi>a</mi><mrow><mi>x</mi><mn>1</mn></mrow></msub></math>"#;
    test_braille("Nemeth", expr, "⠁⠰⠭⠂")?;
    return Ok(());
}

#[test]
fn ex_14_52() -> Result<()> {
    // Example 14-52: Right Numeric Subscript to a Letter
    let expr = r#"<math><msub><mi>x</mi><mn>10,000</mn></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠂⠴⠠⠴⠴⠴")?;
    return Ok(());
}

#[test]
fn ex_14_53() -> Result<()> {
    // Example 14-53: Right Decimal Number Subscript to a Letter
    let expr = r#"<math><msub><mi>x</mi><mn>1.2</mn></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠂⠨⠆")?;
    return Ok(());
}

#[test]
fn ex_14_54() -> Result<()> {
    // Example 14-54: Right Decimal Number Subscript to a Letter
    let expr = r#"<math><msub><mi>x</mi><mn>.6</mn></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠨⠖")?;
    return Ok(());
}

#[test]
fn ex_14_55() -> Result<()> {
    // Example 14-55: Right Numeric Subscript to a Greek Letter
    let expr = r#"<math><msubsup><mo>∑</mo><mn>0</mn><mi>n</mi></msubsup><msub><mi>a</mi><mi>k</mi></msub></math>"#;
    test_braille("Nemeth", expr, "⠨⠠⠎⠴⠘⠝⠐⠁⠰⠅")?;
    return Ok(());
}

#[test]
fn ex_14_56() -> Result<()> {
    // Example 14-56: Letter Representing a Numeral
    let expr = r#"<math><msub><mn>3AF</mn><mn>16</mn></msub></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠁⠋⠰⠂⠖")?;
    return Ok(());
}

#[test]
fn ex_14_57() -> Result<()> {
    // Example 14-57: Right Subscript to an Integral Sign
    let expr = r#"<math><mrow><msubsup><mo movablelimits="false">∫</mo><mn>0</mn>
        <msqrt><mrow><mn>1</mn><mo>−</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></msqrt></msubsup><mi>f</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mspace width="0.1667em"></mspace><mi>d</mi>
        <mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠮⠰⠴⠘⠜⠂⠤⠭⠘⠘⠆⠘⠻⠐⠋⠷⠭⠾⠙⠭")?;
    return Ok(());
}

#[test]
fn ex_14_58() -> Result<()> {
    // Example 14-58: Contracted Comma in a Subscript
    let expr = r#"<math><msub><mi>x</mi><mrow><mi>i</mi><mo separator="true">,</mo><mi>j</mi><mo separator="true">,</mo>
        <mi>k</mi></mrow></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠊⠪⠚⠪⠅")?;
    return Ok(());
}

#[test]
fn ex_14_59() -> Result<()> {
    // Example 14-59: Contracted Comma in a Subscript
    let expr = r#"<math><msub><mi>x</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>a</mi>
        <mo separator="true">,</mo><mi>b</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠷⠁⠪⠃⠾")?;
    return Ok(());
}

#[test]
fn ex_14_60() -> Result<()> {
    // Example 14-60: Contracted Comma in a Subscript
    let expr = r#"<math><msub><mi>x</mi><mrow><mn>1</mn><mo separator="true">,</mo><mn>2</mn></mrow></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠂⠪⠆")?;
    return Ok(());
}

#[test]
fn ex_14_61() -> Result<()> {
    // Example 14-61: Contracted Comma in a Subscript
    let expr = r#"<math>
        <msub><mi>P</mi><msub><mi>n</mi><mrow><mi>x</mi><mo separator="true">,</mo><mi>y</mi></mrow></msub></msub>
        </math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠰⠝⠰⠰⠭⠪⠽")?;
    return Ok(());
}

#[test]
fn ex_14_62() -> Result<()> {
    // Example 14-62: Contracted Comma in a Subscript
    let expr = r#"<math><mrow><msub><mi>x</mi><mrow><mi>n</mi><mo>−</mo><mn>1</mn><mo separator="true">,</mo><mi>n</mi>
        <mo>−</mo><mn>1</mn></mrow></msub><mo separator="true">,</mo>
        <msub><mi>x</mi><mrow><mi>n</mi><mo>−</mo><mn>1</mn><mo separator="true">,</mo><mi>n</mi></mrow></msub>
        <mo separator="true">,</mo>
        <msub><mi>x</mi><mrow><mi>n</mi><mo separator="true">,</mo><mi>n</mi><mo>−</mo><mn>1</mn></mrow></msub></mrow>
        </math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠝⠤⠂⠪⠝⠤⠂⠠⠀⠭⠰⠝⠤⠂⠪⠝⠠⠀⠭⠰⠝⠪⠝⠤⠂")?;
    return Ok(());
}

#[test]
fn ex_14_64() -> Result<()> {
    // Example 14-64: Use of Baseline Indicator
    let expr = r#"<math><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>1</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠐⠬⠂")?;
    return Ok(());
}

#[test]
fn ex_14_65() -> Result<()> {
    // Example 14-65: Use of Baseline Indicator
    let expr = r#"<math><mrow><msub><mi>x</mi><mi>a</mi></msub><mo>+</mo>
        <msup><mi>y</mi><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠁⠐⠬⠽⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_14_66() -> Result<()> {
    // Example 14-66: Use of Baseline Indicator
    let expr = r#"<math>
        <mfrac><msup><mi>e</mi><msup><mi>x</mi><mn scriptlevel="2">2</mn></msup></msup><mn>2</mn></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠑⠘⠭⠘⠘⠆⠐⠌⠆⠼")?;
    return Ok(());
}

#[test]
fn ex_14_67() -> Result<()> {
    // Example 14-67: Level Indicator and Punctuation Indicator
    let expr = r#"<math><mrow><msup><mi>a</mi><mrow><mi>n</mi><mo>+</mo><mi>n</mi><mo>+</mo><mi>n</mi><mtext> </mtext>
        <mi>…</mi><mtext> to </mtext><mi>m</mi><mtext> </mtext><mi>n</mi><mtext>’s</mtext></mrow></msup><mo>=</mo>
        <msup><mi>a</mi><mrow><mi>m</mi><mi>n</mi></mrow></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠘⠝⠬⠝⠬⠝⠀⠄⠄⠄⠀⠘⠞⠕⠀⠘⠍⠀⠘⠝⠘⠸⠄⠎⠀⠨⠅⠀⠁⠘⠍⠝")?;
    return Ok(());
}

#[test]
fn ex_14_68() -> Result<()> {
    // Example 14-68: Punctuation Indicator as Level Indicator
    let expr = r#"<math><mrow><msup><mi>x</mi><mn>2</mn></msup><mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_14_68_1() -> Result<()> {
    // Example 14-68: Punctuation Indicator as Level Indicator (part 1)
    let expr = r#"<math><msup><mi>y</mi><mn>2</mn></msup></math>"#;
    test_braille("Nemeth", expr, "⠽⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_14_69() -> Result<()> {
    // Example 14-69: Comma and Level Indicator
    let expr = r#"<math><mrow><msup><mi>x</mi><mn>2</mn></msup><mo separator="true">,</mo>
        <msup><mi>x</mi><mn>3</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠠⠀⠭⠘⠒")?;
    return Ok(());
}

#[test]
fn ex_14_70() -> Result<()> {
    // Example 14-70: Internal Comma and Level Indicator
    let expr = r#"<math><msup><mi>x</mi><mn>10,000</mn></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠂⠴⠠⠴⠴⠴")?;
    return Ok(());
}

#[test]
fn ex_14_71() -> Result<()> {
    // Example 14-71: Contracted Comma and Level Indicator
    let expr = r#"<math><msub><mi>x</mi><mrow><mi>i</mi><mo separator="true">,</mo><mi>j</mi></mrow></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠊⠪⠚")?;
    return Ok(());
}

#[test]
fn ex_14_72() -> Result<()> {
    // Example 14-72: Space and Baseline Level
    let expr = r#"<math><mrow><mn>2</mn><msup><mi>p</mi><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠏⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_14_73() -> Result<()> {
    // Example 14-73: Space and Baseline Level
    let expr = r#"<math><mrow><mn>6.696</mn><mo>×</mo><msup><mn>10</mn><mn>8</mn></msup>
        <mtext> mph</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠨⠖⠔⠖⠈⠡⠂⠴⠘⠦⠀⠍⠏⠓")?;
    return Ok(());
}

#[test]
fn ex_14_74() -> Result<()> {
    // Example 14-74: Space and Baseline Level
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="true">(</mo>
        <mtable><mtr><mtd><msup><mi>x</mi><mn>2</mn></msup></mtd>
        <mtd><msup><mi>y</mi><mn>2</mn></msup></mtd></mtr></mtable>
        <mo fence="true" form="postfix" stretchy="true">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠘⠆⠀⠽⠘⠆⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_14_76() -> Result<()> {
    // Example 14-76: Space and Baseline Level
    let expr = r#"<math><msub><mi>△</mi><mtext>regular polygon</mtext></msub></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠰⠗⠑⠛⠥⠇⠁⠗⠀⠰⠏⠕⠇⠽⠛⠕⠝")?;
    return Ok(());
}

#[test]
fn ex_14_77() -> Result<()> {
    // Example 14-77: Space Following a Shape
    let expr = r#"<math><msub><mi>b</mi><mrow><mi>△</mi><mi>A</mi><mi>B</mi><mi>C</mi></mrow></msub></math>"#;
    test_braille("Nemeth", expr, "⠃⠰⠫⠞⠀⠠⠁⠠⠃⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_14_79() -> Result<()> {
    // Example 14-79: Space Following an Abbreviated Function Name
    let expr = r#"<math><mrow><msup><mi>cos</mi><mn>2</mn></msup><mo>⁡</mo><mspace width="0.1667em"></mspace>
        <mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠉⠕⠎⠘⠆⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_14_80() -> Result<()> {
    // Example 14-80: Space Following an Abbreviated Function Name
    let expr = r#"<math><msup><mi>e</mi><mrow><msup><mi>cos</mi><mn>2</mn></msup><mo>⁡</mo>
        <mspace width="0.1667em"></mspace><mi>x</mi></mrow></msup></math>"#;
    test_braille("Nemeth", expr, "⠑⠘⠉⠕⠎⠘⠘⠆⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_14_81() -> Result<()> {
    // Example 14-81: Space Following Abbreviated Function Name
    let expr = r#"<math><msup><mi>e</mi><mrow><mrow><mi>sin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow>
        <mi>x</mi><mo>+</mo><mi>i</mi><mrow><mspace width="0.1667em"></mspace><mi>cos</mi><mo>⁡</mo>
        <mspace width="0.1667em"></mspace></mrow><mi>x</mi></mrow></msup></math>"#;
    test_braille("Nemeth", expr, "⠑⠘⠎⠊⠝⠀⠭⠬⠊⠉⠕⠎⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_14_82() -> Result<()> {
    // Example 14-82: Space Following Abbreviated Function Name
    let expr = r#"<math><msup><mi>e</mi><mrow><msup><mi>sin</mi><mn>2</mn></msup><mo>⁡</mo>
        <mspace width="0.1667em"></mspace><mi>x</mi><mo>+</mo><msup><mi>sin</mi><mn>2</mn></msup><mo>⁡</mo>
        <mspace width="0.1667em"></mspace><mi>y</mi></mrow></msup></math>"#;
    test_braille("Nemeth", expr, "⠑⠘⠎⠊⠝⠘⠘⠆⠀⠭⠬⠎⠊⠝⠘⠘⠆⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_14_83() -> Result<()> {
    // Example 14-83: Space Following Abbreviated Function Name
    let expr = r#"<math><msup><mi>q</mi><mrow><msub><mi>log</mi><mi>q</mi></msub><mo>⁡</mo>
        <mspace width="0.1667em"></mspace><mi>a</mi></mrow></msup></math>"#;
    test_braille("Nemeth", expr, "⠟⠘⠇⠕⠛⠘⠰⠟⠀⠁")?;
    return Ok(());
}

#[test]
fn ex_14_84() -> Result<()> {
    // Example 14-84: Space Following Abbreviated Function Name
    let expr = r#"<math><msub><mi>V</mi><mrow><mrow><mi>max</mi><mo>⁡</mo></mrow>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>m</mi><mo separator="true">,</mo><mi>n</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></msub></math>"#;
    test_braille("Nemeth", expr, "⠠⠧⠰⠍⠁⠭⠀⠷⠍⠪⠝⠾")?;
    return Ok(());
}

#[test]
fn ex_14_85() -> Result<()> {
    // Example 14-85: Space in Partitioned Number
    let expr = r#"<math>
        <msup><mi>e</mi><mrow><mn>3.14159</mn><mspace width="0.2222em"></mspace><mn>26535</mn></mrow></msup></math>"#;
    test_braille("Nemeth", expr, "⠑⠘⠒⠨⠂⠲⠂⠢⠔⠀⠆⠖⠢⠒⠢")?;
    return Ok(());
}

#[test]
fn ex_14_86() -> Result<()> {
    // Example 14-86: Space and Ellipsis
    let expr = r#"<math><msup><mi>x</mi><mrow><mn>1</mn><mo>+</mo><mn>1</mn><mi>/</mi><mn>2</mn><mo>+</mo><mn>1</mn>
        <mi>/</mi><mn>3</mn><mo>+</mo><mi>…</mi><mo>+</mo><mn>1</mn><mi>/</mi><mi>n</mi></mrow></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠂⠬⠂⠸⠌⠆⠬⠂⠸⠌⠒⠬⠀⠄⠄⠄⠀⠬⠂⠸⠌⠝")?;
    return Ok(());
}

#[test]
fn ex_14_87() -> Result<()> {
    // Example 14-87: Space and Ellipsis
    let expr = r#"<math><mrow><msub><mi>s</mi><mn>1</mn></msub><mi>…</mi>
        <msub><mi>s</mi><mi>n</mi></msub></mrow></math>"#;
    test_braille("Nemeth", expr, "⠎⠂⠀⠄⠄⠄⠀⠎⠰⠝")?;
    return Ok(());
}

#[test]
fn ex_14_88() -> Result<()> {
    // Example 14-88: Space and Dash
    let expr = r#"<math><msup><mn>10</mn><mrow><mn>3</mn><mo>+</mo><mtext>―</mtext></mrow></msup></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠘⠒⠬⠀⠤⠤⠤⠤")?;
    return Ok(());
}

#[test]
fn ex_14_88_2() -> Result<()> {
    // Example 14-88: Space and Dash (part 2)
    let expr = r#"<math><msup><mn>10</mn><mn>5</mn></msup></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠘⠢")?;
    return Ok(());
}

#[test]
fn ex_14_89() -> Result<()> {
    // Example 14-89: Space and Dash
    let expr = r#"<math><mrow><msup><mn>10</mn><mrow><mn>3</mn><mo>+</mo><mtext>―</mtext></mrow></msup><mo>=</mo>
        <msup><mn>10</mn><mn>5</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠘⠒⠬⠀⠤⠤⠤⠤⠀⠨⠅⠀⠼⠂⠴⠘⠢")?;
    return Ok(());
}

#[test]
fn ex_14_91() -> Result<()> {
    // Example 14-91: Space Preceding a Comparison Sign
    let expr = r#"<math><mrow><msup><mi>w</mi><mn>2</mn></msup><mo>+</mo><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo>
        <msup><mi>y</mi><mn>2</mn></msup><mo>+</mo><msup><mi>z</mi><mn>12</mn></msup><mo>=</mo>
        <msup><mi>z</mi><mn>12</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup><mo>+</mo>
        <msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>w</mi><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠺⠘⠆⠐⠬⠭⠘⠆⠐⠬⠽⠘⠆⠐⠬⠵⠘⠂⠆⠀⠨⠅⠀⠵⠘⠂⠆⠐⠬⠽⠘⠆⠐⠬⠭⠘⠆⠐⠬⠺⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_14_92() -> Result<()> {
    // Example 14-92: Space Preceding a Comparison Sign
    let expr = r#"<math><mrow><msup><mn>2</mn><mi>x</mi></msup><mo>&lt;</mo>
        <msup><mn>3</mn><mi>x</mi></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠘⠭⠀⠐⠅⠀⠼⠒⠘⠭")?;
    return Ok(());
}

#[test]
fn ex_14_93() -> Result<()> {
    // Example 14-93: Space Preceding a Comparison Sign
    let expr = r#"<math><mrow><msup><mi>q</mi><mrow><msub><mi>log</mi><mi>q</mi></msub><mo>⁡</mo>
        <mspace width="0.1667em"></mspace><mi>a</mi></mrow></msup><mo>=</mo><mi>a</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠟⠘⠇⠕⠛⠘⠰⠟⠀⠁⠀⠨⠅⠀⠁")?;
    return Ok(());
}

#[test]
fn ex_14_94() -> Result<()> {
    // Example 14-94: Space Preceding a Comparison Sign
    let expr = r#"<math><msub><mo movablelimits="false">∫</mo><mrow><mi>u</mi><mo>=</mo><mi>a</mi></mrow></msub>
        </math>"#;
    test_braille("Nemeth", expr, "⠮⠰⠥⠀⠰⠨⠅⠀⠁")?;
    return Ok(());
}

#[test]
fn ex_14_95() -> Result<()> {
    // Example 14-95: Level Indicator and Terminator
    let expr = r#"<math>
        <msqrt><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></mrow></msqrt>
        </math>"#;
    test_braille("Nemeth", expr, "⠜⠭⠘⠆⠐⠬⠽⠘⠆⠐⠻")?;
    return Ok(());
}

#[test]
fn ex_14_96() -> Result<()> {
    // Example 14-96: Level Indicator and Terminator
    let expr = r#"<math><msup><mi>e</mi>
        <msqrt><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></mrow></msqrt></msup>
        </math>"#;
    test_braille("Nemeth", expr, "⠑⠘⠜⠭⠘⠘⠆⠘⠬⠽⠘⠘⠆⠘⠻")?;
    return Ok(());
}

#[test]
fn ex_14_97() -> Result<()> {
    // Example 14-97: Level Indicator and Fraction Indicator
    let expr = r#"<math><mfrac><mn>1</mn><msup><mi>x</mi><mn>2</mn></msup></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠭⠘⠆⠐⠼")?;
    return Ok(());
}

#[test]
fn ex_14_98() -> Result<()> {
    // Example 14-98: Level Indicator and Fraction Indicators
    let expr = r#"<math><mfrac><mrow><mi>d</mi><mrow><mo fence="true" form="prefix" stretchy="true">(</mo>
        <mfrac><mi scriptlevel="2">x</mi><mi scriptlevel="2">y</mi></mfrac>
        <mo fence="true" form="postfix" stretchy="true">)</mo></mrow></mrow><mrow><mn>1</mn><mo>+</mo>
        <msup><mrow><mo fence="true" form="prefix" stretchy="true">(</mo>
        <mfrac><mi scriptlevel="2">x</mi><mi scriptlevel="2">y</mi></mfrac>
        <mo fence="true" form="postfix" stretchy="true">)</mo></mrow><mn>2</mn></msup></mrow></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠙⠷⠹⠭⠌⠽⠼⠾⠠⠌⠂⠬⠷⠹⠭⠌⠽⠼⠾⠘⠆⠐⠠⠼")?;
    return Ok(());
}

#[test]
fn ex_14_99() -> Result<()> {
    // Example 14-99: Level Indicator and Modifier
    let expr = r#"<math><mrow><mover accent="true"><msup><mi>x</mi><mn>2</mn></msup><mo stretchy="true">‾</mo></mover>
        </mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠘⠆⠐⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_14_100() -> Result<()> {
    // Example 14-100: Level Indicator and Cancellation Indicators
    let expr = r#"<math><mrow><msup><mi>x</mi><mn>2</mn></msup>
        <menclose notation="updiagonalstrike"><msup><mi>y</mi><mn>2</mn></msup><mrow></mrow></menclose></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠐⠪⠽⠘⠆⠐⠻")?;
    return Ok(());
}

#[test]
fn ex_14_101() -> Result<()> {
    // Example 14-101: Level Indicator and Grouping Sign
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><msup><mi>x</mi><mn>2</mn></msup>
        <mo>+</mo><msup><mi>y</mi><mn>2</mn></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠘⠆⠐⠬⠽⠘⠆⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_14_102() -> Result<()> {
    // Example 14-102: Level Indicator and Grouping Sign
    let expr = r#"<math><msup><mi>x</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <msup><mi>m</mi><mi>n</mi></msup><mo fence="true" form="postfix" stretchy="false">)</mo></mrow></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠷⠍⠘⠘⠝⠘⠾")?;
    return Ok(());
}

#[test]
fn ex_14_103() -> Result<()> {
    // Example 14-103: Left Superscript Following Right Superscript
    let expr = r#"<math><msup><mi>p</mi><mi>b</mi></msup>
        <mmultiscripts><mi>q</mi><mprescripts/><none/><mi>c</mi></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠏⠘⠃⠐⠘⠉⠐⠟")?;
    return Ok(());
}

#[test]
fn ex_14_104() -> Result<()> {
    // Example 14-104: Right Subscript Followed by Left Subscript
    let expr = r#"<math><msub><mi>P</mi><mi>b</mi></msub>
        <mmultiscripts><mi>Q</mi><mprescripts/><mi>c</mi><none/></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠰⠃⠐⠰⠉⠐⠠⠟")?;
    return Ok(());
}

#[test]
fn ex_14_105() -> Result<()> {
    // Example 14-105: Right Numeric Subscript and Left Subscript
    let expr = r#"<math><msub><mi>P</mi><mn>1</mn></msub>
        <mmultiscripts><mi>Q</mi><mprescripts/><mn>2</mn><none/></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠂⠐⠰⠆⠐⠠⠟")?;
    return Ok(());
}

#[test]
fn ex_14_106() -> Result<()> {
    // Example 14-106: Subscript with Subscript
    let expr = r#"<math><msub><mi>A</mi><mrow><mover><mi>x</mi><mo stretchy="false">~</mo></mover><mo>+</mo>
        <mover><mi>y</mi><mo stretchy="false">~</mo></mover></mrow></msub></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠰⠐⠭⠣⠈⠱⠻⠬⠰⠐⠽⠣⠈⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_14_109() -> Result<()> {
    // Example 14-109: Subscript with a Letter
    let expr = r#"<math><mrow><msub><mo movablelimits="false">∫</mo><mrow><mtext>path </mtext><mi>C</mi></mrow></msub>
        <mi>𝐟</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mo separator="true">,</mo>
        <mi>y</mi><mo separator="true">,</mo><mi>z</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mo>⋅</mo><mi>𝐝</mi><mi>𝐋</mi><mo>=</mo>
        <msub><mo movablelimits="false">∬</mo><mrow><mtext>surface </mtext><mi>S</mi></mrow></msub>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mo form="prefix" stretchy="false">∇</mo>
        <mo form="prefix" stretchy="false">×</mo><mi>𝐅</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mi>𝐝</mi><mi>𝐒</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠮⠰⠏⠁⠞⠓⠀⠰⠠⠉⠐⠸⠰⠋⠷⠭⠠⠀⠽⠠⠀⠵⠾⠡⠸⠰⠙⠸⠰⠠⠇⠀⠨⠅⠀⠮⠮⠰⠎⠥⠗⠋⠁⠉⠑⠀⠰⠠⠎⠐⠷⠨⠫⠈⠡⠸⠰⠠⠋⠾⠸⠰⠙⠸⠰⠠⠎")?;
    return Ok(());
}

#[test]
fn ex_14_111() -> Result<()> {
    // Example 14-111: Hyphen and Baseline Indicator
    let expr = r#"<math><mrow><msup><mn>360</mn><mo>∘</mo></msup><mtext>-interval</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠖⠴⠘⠨⠡⠐⠤⠊⠝⠞⠑⠗⠧⠁⠇")?;
    return Ok(());
}

#[test]
fn ex_14_112() -> Result<()> {
    // Example 14-112: Level Indicators and Comparison Signs
    let expr = r#"<math><mrow><mi>t</mi>
        <msubsup><mrow><mo fence="false" symmetric="true" minsize="1.8em" maxsize="1.8em">]</mo><mrow></mrow></mrow>
        <mrow><mi>t</mi><mo>=</mo><mi>a</mi></mrow><mrow><mi>t</mi><mo>=</mo><mi>b</mi></mrow></msubsup><mo>=</mo>
        <mi>b</mi><mo>−</mo><mi>a</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠞⠈⠾⠰⠞⠀⠰⠨⠅⠀⠁⠘⠞⠀⠘⠨⠅⠀⠃⠀⠨⠅⠀⠃⠤⠁")?;
    return Ok(());
}

#[test]
fn ex_14_113() -> Result<()> {
    // Example 14-113: Level Indicator and Comparison Signs
    let expr = r#"<math><mrow><msup><mi>e</mi><mrow><mrow><mi>sin</mi><mo>⁡</mo>
        <mspace width="0.1667em"></mspace></mrow><mi>x</mi><mo>=</mo><mi>a</mi></mrow></msup><mo>&gt;</mo>
        <mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠑⠘⠎⠊⠝⠀⠭⠀⠘⠨⠅⠀⠁⠀⠨⠂⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_14_114() -> Result<()> {
    // Example 14-114: Level Indicator and Ellipsis
    let expr = r#"<math><msub><mi>P</mi><mrow><msub><mi>s</mi><mn>1</mn></msub><mi>…</mi>
        <msub><mi>s</mi><mi>n</mi></msub></mrow></msub></math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠰⠎⠰⠰⠂⠀⠰⠄⠄⠄⠀⠎⠰⠰⠝")?;
    return Ok(());
}

#[test]
fn ex_14_115() -> Result<()> {
    // Example 14-115: Level Indicator and Ellipsis
    let expr = r#"<math><mrow><msubsup><mi>P</mi><mn>1</mn><msub><mi>α</mi><mn>1</mn></msub></msubsup><mi>…</mi>
        <msubsup><mi>P</mi><mi>r</mi><msub><mi>α</mi><mi>r</mi></msub></msubsup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠂⠘⠨⠁⠘⠰⠂⠀⠐⠄⠄⠄⠀⠠⠏⠰⠗⠘⠨⠁⠘⠰⠗")?;
    return Ok(());
}

#[test]
fn ex_14_116() -> Result<()> {
    // Example 14-116: Right Numeric Subscript to a Letter
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><msub><mi>x</mi><mn>1</mn></msub>
        <mo>+</mo><mn>1</mn><mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠂⠬⠂⠾")?;
    return Ok(());
}

#[test]
fn ex_14_117() -> Result<()> {
    // Example 14-117: Right Numeric Subscript
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><msub><mi>x</mi><mn>1</mn></msub>
        <msub><mi>y</mi><mn>1</mn></msub><mo>+</mo><msub><mi>x</mi><mn>2</mn></msub><msub><mi>y</mi><mn>2</mn></msub>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠂⠽⠂⠬⠭⠆⠽⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_14_121() -> Result<()> {
    // Example 14-121: Simultaneous Subscript and Superscript
    let expr = r#"<math><msubsup><mi>x</mi><mi>a</mi><mi>n</mi></msubsup></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠁⠘⠝")?;
    return Ok(());
}

#[test]
fn ex_14_122() -> Result<()> {
    // Example 14-122: Simultaneous Subscript and Superscript
    let expr = r#"<math><mmultiscripts><mi>x</mi><mprescripts/><mi>a</mi><mi>n</mi></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠰⠁⠘⠝⠐⠭")?;
    return Ok(());
}

#[test]
fn ex_14_123() -> Result<()> {
    // Example 14-123: Simultaneous Subscript and Superscript
    let expr = r#"<math><msubsup><mi>x</mi><mn>1</mn><mn>2</mn></msubsup></math>"#;
    test_braille("Nemeth", expr, "⠭⠂⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_14_124() -> Result<()> {
    // Example 14-124: Non-Simultaneous Superscript and Subscript
    let expr = r#"<math><msub><msup><mi>a</mi><mi>n</mi></msup><mi>m</mi></msub></math>"#;
    test_braille("Nemeth", expr, "⠁⠘⠝⠐⠰⠍")?;
    return Ok(());
}

#[test]
fn ex_14_125() -> Result<()> {
    // Example 14-125: Non-Simultaneous Subscript and Superscript
    let expr = r#"<math><msup><msub><mi>a</mi><mi>m</mi></msub><mi>n</mi></msup></math>"#;
    test_braille("Nemeth", expr, "⠁⠰⠍⠐⠘⠝")?;
    return Ok(());
}

#[test]
fn ex_14_126() -> Result<()> {
    // Example 14-126: Non-Simultaneous Superscript and Subscript
    let expr = r#"<math><mmultiscripts><mmultiscripts><mi>x</mi><mprescripts/><mi>b</mi><none/></mmultiscripts>
        <mprescripts/><none/><mi>a</mi></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠘⠁⠐⠰⠃⠐⠭")?;
    return Ok(());
}

#[test]
fn ex_14_127() -> Result<()> {
    // Example 14-127: Non-Simultaneous Subscript and Superscript
    let expr = r#"<math><mmultiscripts><mmultiscripts><mi>x</mi><mprescripts/><none/><mi>a</mi></mmultiscripts>
        <mprescripts/><mi>b</mi><none/></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠰⠃⠐⠘⠁⠐⠭")?;
    return Ok(());
}

#[test]
fn ex_14_128() -> Result<()> {
    // Example 14-128: Non-Simultaneous Subscript and Superscript
    let expr = r#"<math><msup><msub><mi>x</mi><mn>1</mn></msub><mn>2</mn></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠂⠐⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_14_129() -> Result<()> {
    // Example 14-129: Non-Simultaneous Subscript and Superscript
    let expr = r#"<math><msup><msub><msup><mi>x</mi><mo>′</mo></msup><mi>a</mi></msub><mi>b</mi></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠰⠁⠐⠘⠃")?;
    return Ok(());
}

#[test]
fn ex_14_130() -> Result<()> {
    // Example 14-130: Prime Sign
    let expr = r#"<math><msup><mi>x</mi><mo lspace="0em" rspace="0em">′</mo></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠄")?;
    return Ok(());
}

#[test]
fn ex_14_131() -> Result<()> {
    // Example 14-131: Prime Sign and Subscript
    let expr = r#"<math><msubsup><mi>x</mi><mi>a</mi><mo lspace="0em" rspace="0em">′</mo></msubsup></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠰⠁")?;
    return Ok(());
}

#[test]
fn ex_14_132() -> Result<()> {
    // Example 14-132: Prime Sign and Superscript
    let expr = r#"<math><msup><mi>x</mi><mrow><mo lspace="0em" rspace="0em">′</mo><mn>2</mn></mrow></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_14_133() -> Result<()> {
    // Example 14-133: Prime and Simultaneous Super and Subscript
    let expr = r#"<math>
        <msubsup><msup><mi>x</mi><mo lspace="0em" rspace="0em">′</mo></msup><mi>a</mi><mi>b</mi></msubsup></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠰⠁⠘⠃")?;
    return Ok(());
}

#[test]
fn ex_14_134() -> Result<()> {
    // Example 14-134: Double Prime with Superscript and Subscript
    let expr = r#"<math>
        <msubsup><msup><mi>x</mi><mo lspace="0em" rspace="0em">″</mo></msup><mn>1</mn><mn>3</mn></msubsup></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠄⠂⠘⠒")?;
    return Ok(());
}

#[test]
fn ex_14_135() -> Result<()> {
    // Example 14-135: Prime Sign and Superscript Asterisk
    let expr = r#"<math><msup><mi>x</mi><mrow><mo lspace="0em" rspace="0em">′</mo>
        <mo form="prefix" stretchy="false" lspace="0em" rspace="0em">∗</mo></mrow></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠘⠈⠼")?;
    return Ok(());
}

#[test]
fn ex_14_136() -> Result<()> {
    // Example 14-136: Superscript Asterisk with Prime Sign
    let expr = r#"<math><msup><mi>x</mi><mrow><mo form="prefix" stretchy="false" lspace="0em" rspace="0em">∗</mo>
        <mo lspace="0em" rspace="0em">′</mo></mrow></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠈⠼⠄")?;
    return Ok(());
}

#[test]
fn ex_14_137() -> Result<()> {
    // Example 14-137: Simultaneous Sub and Superscript with Prime
    let expr = r#"<math><msubsup><mi>A</mi><mrow><mi>u</mi><mi>e</mi></mrow>
        <mrow><mo form="prefix" stretchy="false" lspace="0em" rspace="0em">∗</mo>
        <mo lspace="0em" rspace="0em">′</mo></mrow></msubsup></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠰⠥⠑⠘⠈⠼⠄")?;
    return Ok(());
}

#[test]
fn ex_14_138() -> Result<()> {
    // Example 14-138: Prime Sign with Simultaneous Super and Sub
    let expr = r#"<math><msubsup><mi>A</mi><mrow><mi>u</mi><mi>e</mi></mrow><mrow><mo lspace="0em" rspace="0em">′</mo>
        <mo form="prefix" stretchy="false" lspace="0em" rspace="0em">∗</mo></mrow></msubsup></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠄⠰⠥⠑⠘⠈⠼")?;
    return Ok(());
}

#[test]
fn ex_15_1() -> Result<()> {
    // Example 15-1: AB with Superscribed Bar
    let expr = r#"<math><mrow><mover accent="true"><mrow><mi>A</mi><mi>B</mi></mrow><mo stretchy="true">‾</mo></mover>
        </mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_2() -> Result<()> {
    // Example 15-2: x Plus y with Superscribed Bar
    let expr = r#"<math><mrow>
        <mover accent="true"><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo stretchy="true">‾</mo></mover></mrow>
        </math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_3() -> Result<()> {
    // Example 15-3: Limit with Subscribed Expression
    let expr = r#"<math><mrow><munder><mi>lim</mi><mrow><mi>x</mi><mo>→</mo><mn>0</mn></mrow></munder><mo>⁡</mo>
        <mspace width="0.1667em"></mspace><mi>f</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mi>x</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠇⠊⠍⠩⠭⠀⠫⠕⠀⠼⠴⠻⠀⠋⠷⠭⠾")?;
    return Ok(());
}

#[test]
fn ex_15_5() -> Result<()> {
    // Example 15-5: x Prime with Superscribed Bar
    let expr = r#"<math><mrow><mover accent="true"><msup><mi>x</mi><mo lspace="0em" rspace="0em">′</mo></msup>
        <mo stretchy="true">‾</mo></mover></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠄⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_6() -> Result<()> {
    // Example 15-6: 1 Subscript to x with Superscribed Bar
    let expr = r#"<math><mrow><mover accent="true"><msub><mi>x</mi><mn>1</mn></msub><mo stretchy="true">‾</mo></mover>
        </mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠂⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_7() -> Result<()> {
    // Example 15-7: n Subscript to x with Superscribed Bar
    let expr = r#"<math><mrow><mover accent="true"><msub><mi>x</mi><mi>n</mi></msub><mo stretchy="true">‾</mo></mover>
        </mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠰⠝⠐⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_8() -> Result<()> {
    // Example 15-8: Termination of Modified Expression
    let expr = r#"<math><mmultiscripts><mi>A</mi><mn>1</mn><none/><mprescripts/><mover><mi>x</mi><mo>~</mo></mover>
        <none/></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠰⠐⠭⠣⠈⠱⠻⠐⠠⠁⠂")?;
    return Ok(());
}

#[test]
fn ex_15_9() -> Result<()> {
    // Example 15-9: x with Superscribed Bar
    let expr = r#"<math><mover><mi>x</mi><mo stretchy="false">‾</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠭⠱")?;
    return Ok(());
}

#[test]
fn ex_15_10() -> Result<()> {
    // Example 15-10: x and y with Superscribed Bars
    let expr = r#"<math><mrow><mover><mi>x</mi><mo stretchy="false">‾</mo></mover><mo>+</mo>
        <mover><mi>y</mi><mo stretchy="false">‾</mo></mover></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠬⠽⠱")?;
    return Ok(());
}

#[test]
fn ex_15_11() -> Result<()> {
    // Example 15-11: x with Superscribed Bar
    let expr = r#"<math><mrow><mover><mi>x</mi><mo stretchy="false">‾</mo></mover><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠽")?;
    return Ok(());
}

#[test]
fn ex_15_12() -> Result<()> {
    // Example 15-12: y with Superscribed Bar
    let expr = r#"<math><mrow><mi>x</mi><mover><mi>y</mi><mo stretchy="false">‾</mo></mover><mi>z</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠽⠱⠵")?;
    return Ok(());
}

#[test]
fn ex_15_13() -> Result<()> {
    // Example 15-13: x with Superscribed Bar Squared
    let expr = r#"<math><msup><mover><mi>x</mi><mo stretchy="false">‾</mo></mover><mn>2</mn></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_15_14() -> Result<()> {
    // Example 15-14: x with Superscribed Bar Primed
    let expr = r#"<math>
        <msup><mover><mi>x</mi><mo stretchy="false">‾</mo></mover><mo lspace="0em" rspace="0em">′</mo></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠄")?;
    return Ok(());
}

#[test]
fn ex_15_15() -> Result<()> {
    // Example 15-15: x with Superscribed Bar and Subscript 1
    let expr = r#"<math><msub><mover><mi>x</mi><mo stretchy="false">‾</mo></mover><mn>1</mn></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠰⠂")?;
    return Ok(());
}

#[test]
fn ex_15_16() -> Result<()> {
    // Example 15-16: x with Superscribed Bar and Subscript n
    let expr = r#"<math><msub><mover><mi>x</mi><mo stretchy="false">‾</mo></mover><mi>n</mi></msub></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠰⠝")?;
    return Ok(());
}

#[test]
fn ex_15_17() -> Result<()> {
    // Example 15-17: Boldface Z with Superscribed Bar
    let expr = r#"<math><mover><mi>𝐙</mi><mo stretchy="false">‾</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠠⠵⠱")?;
    return Ok(());
}

#[test]
fn ex_15_18() -> Result<()> {
    // Example 15-18: Number with Superscribed Bar
    let expr = r#"<math><mrow><mn>3.5</mn>
        <mrow><mover accent="true"><mn>4</mn><mo stretchy="true">‾</mo></mover></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠢⠲⠱")?;
    return Ok(());
}

#[test]
fn ex_15_19() -> Result<()> {
    // Example 15-19: Lowercase Letters with Superscribed Bars
    let expr = r#"<math><mrow><mover accent="true"><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mover><mi>a</mi><mo stretchy="false">‾</mo></mover><mi>𝐀</mi><mo>+</mo>
        <mover><mi>b</mi><mo stretchy="false">‾</mo></mover><mi>𝐁</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mo stretchy="true">‾</mo></mover></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠷⠁⠱⠸⠰⠠⠁⠬⠃⠱⠸⠰⠠⠃⠾⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_20() -> Result<()> {
    // Example 15-20: Subscript x with Superscribed Bar
    let expr = r#"<math><msub><mi>A</mi><mover><mi>x</mi><mo stretchy="false">‾</mo></mover></msub></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠰⠭⠱")?;
    return Ok(());
}

#[test]
fn ex_15_21() -> Result<()> {
    // Example 15-21: Subscript Has Letters with Superscribed Bars
    let expr = r#"<math><msub><mi>A</mi><mrow><mover><mi>x</mi><mo stretchy="false">‾</mo></mover><mo>+</mo>
        <mover><mi>y</mi><mo stretchy="false">‾</mo></mover></mrow></msub></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠰⠭⠱⠬⠽⠱")?;
    return Ok(());
}

#[test]
fn ex_15_22() -> Result<()> {
    // Example 15-22: Superscript Containing x with Superscribed Bar
    let expr = r#"<math>
        <msup><mi>e</mi><mrow><mi>a</mi><mover><mi>x</mi><mo stretchy="false">‾</mo></mover></mrow></msup></math>"#;
    test_braille("Nemeth", expr, "⠑⠘⠁⠭⠱")?;
    return Ok(());
}

#[test]
fn ex_15_23() -> Result<()> {
    // Example 15-23: x with Superscribed Bar and Apostrophe s
    let expr = r#"<math><mrow><mover><mi>x</mi><mo stretchy="false">‾</mo></mover><mtext>’s</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠸⠄⠎")?;
    return Ok(());
}

#[test]
fn ex_15_24() -> Result<()> {
    // Example 15-24: x with Subscribed Bar
    let expr = r#"<math><mrow><munder accentunder="true"><mi>x</mi><mo stretchy="true">_</mo></munder></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠩⠱")?;
    return Ok(());
}

#[test]
fn ex_15_25() -> Result<()> {
    // Example 15-25: Letters with Subscribed Bars
    let expr = r#"<math><mrow><mrow><munder accentunder="true"><mi>x</mi><mo stretchy="true">_</mo></munder></mrow>
        <mo>+</mo><mrow><munder accentunder="true"><mi>y</mi><mo stretchy="true">_</mo></munder></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠩⠱⠬⠽⠩⠱")?;
    return Ok(());
}

#[test]
fn ex_15_26() -> Result<()> {
    // Example 15-26: x with Subscribed Bar
    let expr = r#"<math><mrow><mrow><munder accentunder="true"><mi>x</mi><mo stretchy="true">_</mo></munder></mrow>
        <mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠩⠱⠽")?;
    return Ok(());
}

#[test]
fn ex_15_27() -> Result<()> {
    // Example 15-27: y with Subscribed Bar
    let expr = r#"<math><mrow><mi>x</mi>
        <mrow><munder accentunder="true"><mi>y</mi><mo stretchy="true">_</mo></munder></mrow><mi>z</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠽⠩⠱⠵")?;
    return Ok(());
}

#[test]
fn ex_15_28() -> Result<()> {
    // Example 15-28: x with Subscribed Bar Squared
    let expr = r#"<math>
        <msup><mrow><munder accentunder="true"><mi>x</mi><mo stretchy="true">_</mo></munder></mrow><mn>2</mn></msup>
        </math>"#;
    test_braille("Nemeth", expr, "⠭⠩⠱⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_15_29() -> Result<()> {
    // Example 15-29: x with Subscribed Bar Primed
    let expr = r#"<math><msup><mrow><munder accentunder="true"><mi>x</mi><mo stretchy="true">_</mo></munder></mrow>
        <mo lspace="0em" rspace="0em">′</mo></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠩⠱⠄")?;
    return Ok(());
}

#[test]
fn ex_15_30() -> Result<()> {
    // Example 15-30: Subscribed Bar and Subscript 1
    let expr = r#"<math>
        <msub><mrow><munder accentunder="true"><mi>x</mi><mo stretchy="true">_</mo></munder></mrow><mn>1</mn></msub>
        </math>"#;
    test_braille("Nemeth", expr, "⠭⠩⠱⠰⠂")?;
    return Ok(());
}

#[test]
fn ex_15_31() -> Result<()> {
    // Example 15-31: Subscribed Bar and Subscript n
    let expr = r#"<math>
        <msub><mrow><munder accentunder="true"><mi>x</mi><mo stretchy="true">_</mo></munder></mrow><mi>n</mi></msub>
        </math>"#;
    test_braille("Nemeth", expr, "⠭⠩⠱⠰⠝")?;
    return Ok(());
}

#[test]
fn ex_15_32() -> Result<()> {
    // Example 15-32: Boldface Z with Subscribed Bar
    let expr = r#"<math><mrow><munder accentunder="true"><mi>𝐙</mi><mo stretchy="true">_</mo></munder></mrow></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠠⠵⠩⠱")?;
    return Ok(());
}

#[test]
fn ex_15_33() -> Result<()> {
    // Example 15-33: Underlined Numbers
    let expr = r#"<math><mrow><mn>9</mn>
        <mrow><munder accentunder="true"><mn>6</mn><mo stretchy="true">_</mo></munder></mrow>
        <mn>5,132</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠖⠩⠱⠢⠠⠂⠒⠆")?;
    return Ok(());
}

#[test]
fn ex_15_33_1() -> Result<()> {
    // Example 15-33: Underlined Numbers (part 1)
    let expr = r#"<math><mrow><mn>3.04</mn>
        <mrow><munder accentunder="true"><mn>9</mn><mo stretchy="true">_</mo></munder></mrow><mn>2</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠴⠲⠔⠩⠱⠆")?;
    return Ok(());
}

#[test]
fn ex_15_33_2() -> Result<()> {
    // Example 15-33: Underlined Numbers (part 2)
    let expr = r#"<math><mrow><mn>12,</mn>
        <mrow><munder accentunder="true"><mn>7</mn><mo stretchy="true">_</mo></munder></mrow>
        <mn>52</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠠⠶⠩⠱⠢⠆")?;
    return Ok(());
}

#[test]
fn ex_15_33_3() -> Result<()> {
    // Example 15-33: Underlined Numbers (part 3)
    let expr = r#"<math><mrow><mn>94,23</mn>
        <mrow><munder accentunder="true"><mn>7</mn><mo stretchy="true">_</mo></munder></mrow>
        <mn>.1</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠲⠠⠆⠒⠶⠩⠱⠨⠂")?;
    return Ok(());
}

#[test]
#[ignore = "Temml writes \\overset as msup, not mover"]
fn ex_15_34() -> Result<()> {
    // Example 15-34: Modifier of Second Order
    let expr = r#"<math><msup><mrow>
        <mover accent="true"><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo stretchy="true">‾</mo></mover></mrow>
        <mrow><mi>a</mi><mo>=</mo><mn>3</mn></mrow></msup></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠣⠱⠣⠣⠁⠀⠨⠅⠀⠼⠒⠻")?;
    return Ok(());
}

#[test]
fn ex_15_35() -> Result<()> {
    // Example 15-35: Modifier of Third Order
    let expr = r#"<math><mrow><munder><mrow><munder><mrow>
        <munder accentunder="true"><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo stretchy="true">_</mo></munder></mrow>
        <mrow><mi>a</mi><mo>=</mo><mn>3</mn></mrow></munder></mrow><mrow><mi>b</mi><mo>=</mo>
        <mn>2</mn></mrow></munder></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠱⠩⠩⠁⠀⠨⠅⠀⠼⠒⠩⠩⠩⠃⠀⠨⠅⠀⠼⠆⠻")?;
    return Ok(());
}

#[test]
fn ex_15_36() -> Result<()> {
    // Example 15-36: x Plus y with Subscribed and Superscribed Bars
    let expr = r#"<math><munderover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>_</mo><mo>¯</mo></munderover>
        </math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠱⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_37() -> Result<()> {
    // Example 15-37: Subscribed and Superscribed Expressions
    let expr = r#"<math><mrow><mrow><munderover><mo movablelimits="false">∑</mo><mrow><mi>n</mi><mo>=</mo>
        <mn>1</mn></mrow><mi>∞</mi></munderover></mrow><mfrac><mn>1</mn><msup><mn>2</mn><mi>n</mi></msup></mfrac>
        <mo>=</mo><mn>1</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠠⠎⠩⠝⠀⠨⠅⠀⠼⠂⠣⠠⠿⠻⠹⠂⠌⠆⠘⠝⠐⠼⠀⠨⠅⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn ex_15_38() -> Result<()> {
    // Example 15-38: Subscribed and Superscribed Expressions
    let expr = r#"<math><munderover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow>
        <munder><mo>_</mo><mrow><mi>a</mi><mo>=</mo><mn>3</mn></mrow></munder>
        <mover><mo>¯</mo><mrow><mi>b</mi><mo>=</mo><mn>2</mn></mrow></mover></munderover></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠱⠩⠩⠁⠀⠨⠅⠀⠼⠒⠣⠱⠣⠣⠃⠀⠨⠅⠀⠼⠆⠻")?;
    return Ok(());
}

#[test]
fn ex_15_39() -> Result<()> {
    // Example 15-39: x with Superscribed Double Bar
    let expr = r#"<math><mover><mi>x</mi><mo>=</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠣⠱⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_40() -> Result<()> {
    // Example 15-40: Subscribed and Superscribed Double Bars
    let expr = r#"<math><munderover><mi>x</mi><mo>=</mo><mo>=</mo></munderover></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠩⠱⠱⠣⠱⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_41() -> Result<()> {
    // Example 15-41: Subscribed Double Bar and Superscribed Bar
    let expr = r#"<math><munderover><mi>x</mi><mo>=</mo><mo>¯</mo></munderover></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠩⠱⠱⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_42() -> Result<()> {
    // Example 15-42: x with Subscribed Triple Bar
    let expr = r#"<math><munder><mi>x</mi><mo>≡</mo></munder></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠩⠱⠱⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_43() -> Result<()> {
    // Example 15-43: Binomial Coefficient
    let expr = r#"<math><mrow><mo fence="true">(</mo><mfrac linethickness="0px"><mi>n</mi><mi>k</mi></mfrac>
        <mo fence="true">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠝⠩⠅⠾")?;
    return Ok(());
}

#[test]
fn ex_15_44() -> Result<()> {
    // Example 15-44: Binomial Coefficient Containing Subscripts
    let expr = r#"<math><mrow><mo fence="true">(</mo>
        <mfrac linethickness="0px"><msub><mi>g</mi><mi>j</mi></msub><msub><mi>a</mi><mi>j</mi></msub></mfrac>
        <mo fence="true">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠛⠰⠚⠐⠩⠁⠰⠚⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_15_45() -> Result<()> {
    // Example 15-45: A with Modified Subscript Expression
    let expr = r#"<math><msub><mi>A</mi><mover><mi>x</mi><mo stretchy="false">~</mo></mover></msub></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠰⠐⠭⠣⠈⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_52() -> Result<()> {
    // Example 15-52: Superposed Signs of Shape
    let expr = r#"<math><mo>∡</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠈⠫⠁⠻")?;
    return Ok(());
}

#[test]
fn ex_15_53() -> Result<()> {
    // Example 15-53: "A" with Subscribed Arc Concave Downward
    let expr = r#"<math><munder><mi>A</mi><mo>⌢</mo></munder></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠩⠫⠁⠻")?;
    return Ok(());
}

#[test]
fn ex_15_54() -> Result<()> {
    // Example 15-54: AB with Superscribed Arc Concave Downward
    let expr = r#"<math><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo>⌢</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠣⠫⠁⠻")?;
    return Ok(());
}

#[test]
fn ex_15_55() -> Result<()> {
    // Example 15-55: "A" with Subscribed Arc Concave Upward
    let expr = r#"<math><munder><mi>A</mi><mo>⌣</mo></munder></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠩⠫⠄⠻")?;
    return Ok(());
}

#[test]
fn ex_15_56() -> Result<()> {
    // Example 15-56: AB with Subscribed Arc Concave Upward
    let expr = r#"<math><munder><mrow><mi>A</mi><mi>B</mi></mrow><mo>⌣</mo></munder></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠩⠫⠄⠻")?;
    return Ok(());
}

#[test]
fn ex_15_57() -> Result<()> {
    // Example 15-57: Superscribed Arrow with Right Barb
    let expr = r#"<math><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo stretchy="true">→</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠣⠫⠕⠻")?;
    return Ok(());
}

#[test]
fn ex_15_58() -> Result<()> {
    // Example 15-58: Superscribed Arrow with Left Barb
    let expr = r#"<math><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo stretchy="true">←</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠣⠫⠪⠒⠒⠻")?;
    return Ok(());
}

#[test]
fn ex_15_59() -> Result<()> {
    // Example 15-59: Superscribed Arrow Barbed at Both Ends
    let expr = r#"<math><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo stretchy="true">↔</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠣⠫⠪⠒⠒⠕⠻")?;
    return Ok(());
}

#[test]
fn ex_15_62() -> Result<()> {
    // Example 15-62: Superscribed with Hollow Dot at Both Ends
    let expr = r#"<math><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo>⧟</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠣⠫⠨⠡⠒⠒⠨⠡⠻")?;
    return Ok(());
}

#[test]
fn ex_15_66() -> Result<()> {
    // Example 15-66: Arrow Shaft with Superscribed Expression
    let expr = r#"<math><mrow><mi>X</mi><mrow><mspace width="0.2778em"></mspace>
        <mover accent="false"><mo stretchy="true" lspace="0" rspace="0">→</mo>
        <mover><mrow><mspace width="0.4286em"></mspace><mrow><mi>f</mi><mo>∘</mo><mi>g</mi></mrow>
        <mspace width="0.4286em"></mspace></mrow><mspace width="3.5000em"></mspace></mover></mover>
        <mspace width="0.2778em"></mspace></mrow><mi>Y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠭⠀⠐⠫⠒⠒⠕⠣⠋⠨⠡⠛⠻⠀⠠⠽")?;
    return Ok(());
}

#[test]
fn ex_15_67() -> Result<()> {
    // Example 15-67: Horizontal Bar as Contracted Modification
    let expr = r#"<math><mrow><mi>.</mi><mover><mn>3</mn><mo stretchy="false">‾</mo></mover></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠒⠱")?;
    return Ok(());
}

#[test]
fn ex_15_68() -> Result<()> {
    // Example 15-68: Decimal Number with Superscribed Bar
    let expr = r#"<math><mrow><mi>.</mi>
        <mrow><mover accent="true"><mn>7128</mn><mo stretchy="true">‾</mo></mover></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠐⠶⠂⠆⠦⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_69() -> Result<()> {
    // Example 15-69: Decimal Number with Superscribed Bar
    let expr = r#"<math><mrow><mn>3.57</mn>
        <mrow><mover accent="true"><mn>29</mn><mo stretchy="true">‾</mo></mover></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠢⠶⠐⠆⠔⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_70() -> Result<()> {
    // Example 15-70: x with Superscribed Caret
    let expr = r#"<math><mover><mi>x</mi><mo stretchy="false">ˆ</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠣⠸⠣⠻")?;
    return Ok(());
}

#[test]
fn ex_15_71() -> Result<()> {
    // Example 15-71: Equals Sign with Superscribed Caret
    let expr = r#"<math><mo>≙</mo></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠅⠣⠸⠣⠻")?;
    return Ok(());
}

#[test]
fn ex_15_72() -> Result<()> {
    // Example 15-72: x with Subscribed Inverted Caret
    let expr = r#"<math><munder><mi>x</mi><mo>ˇ</mo></munder></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠩⠸⠩⠻")?;
    return Ok(());
}

#[test]
fn ex_15_73() -> Result<()> {
    // Example 15-73: = with Superscribed Left-Pointing Caret
    let expr = r#"<math><mrow><mover><mo>=</mo><mo lspace="0em" rspace="0em">&lt;</mo></mover></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠅⠣⠰⠣⠻")?;
    return Ok(());
}

#[test]
fn ex_15_74() -> Result<()> {
    // Example 15-74: = with Superscribed Right Pointing Caret
    let expr = r#"<math><mrow><mover><mo>=</mo><mo lspace="0em" rspace="0em">&gt;</mo></mover></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠅⠣⠰⠩⠻")?;
    return Ok(());
}

#[test]
fn ex_15_75() -> Result<()> {
    // Example 15-75: Decimal Number with Superscribed Dot
    let expr = r#"<math><mrow><mi>.</mi><mover><mn>3</mn><mo stretchy="false">˙</mo></mover></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠐⠒⠣⠡⠻")?;
    return Ok(());
}

#[test]
fn ex_15_76() -> Result<()> {
    // Example 15-76: Superscribed Dot Over Each Digit
    let expr = r#"<math><mrow><mi>.</mi><mover><mn>1</mn><mo stretchy="false">˙</mo></mover>
        <mover><mn>3</mn><mo stretchy="false">˙</mo></mover>
        <mover><mn>5</mn><mo stretchy="false">˙</mo></mover></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠐⠂⠒⠢⠣⠡⠻")?;
    return Ok(());
}

#[test]
fn ex_15_77() -> Result<()> {
    // Example 15-77: Superscribed Dot Over One Digit
    let expr = r#"<math><mrow><mn>.13</mn><mover><mn>5</mn><mo stretchy="false">˙</mo></mover></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠂⠒⠐⠢⠣⠡⠻")?;
    return Ok(());
}

#[test]
fn ex_15_78() -> Result<()> {
    // Example 15-78: Superscribed Dot Over the 3 and 6
    let expr = r#"<math><mrow><mn>.1</mn><mover><mn>3</mn><mo stretchy="false">˙</mo></mover><mn>5</mn>
        <mover><mn>6</mn><mo stretchy="false">˙</mo></mover></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠂⠐⠒⠣⠡⠻⠢⠐⠖⠣⠡⠻")?;
    return Ok(());
}

#[test]
fn ex_15_79() -> Result<()> {
    // Example 15-79: x with Two Superscribed Dots
    let expr = r#"<math><mover><mi>x</mi><mo stretchy="false">¨</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠣⠡⠡⠻")?;
    return Ok(());
}

#[test]
fn ex_15_80() -> Result<()> {
    // Example 15-80: x with Three Superscribed Dots
    let expr = r#"<math><mover><mi>x</mi><mo stretchy="false">…</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠣⠡⠡⠡⠻")?;
    return Ok(());
}

#[test]
fn ex_15_81() -> Result<()> {
    // Example 15-81: x with Two Subscribed Dots
    let expr = r#"<math><munder><mi>x</mi><mo>¨</mo></munder></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠩⠡⠡⠻")?;
    return Ok(());
}

#[test]
fn ex_15_82() -> Result<()> {
    // Example 15-82: Equals Sign with Superscribed Hollow Dot
    let expr = r#"<math><mo>≗</mo></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠅⠣⠨⠡⠻")?;
    return Ok(());
}

#[test]
fn ex_15_83() -> Result<()> {
    // Example 15-83: Equals Sign with Superscribed Question Mark
    let expr = r#"<math><mo>≟</mo></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠅⠣⠸⠦⠻")?;
    return Ok(());
}

#[test]
fn ex_15_84() -> Result<()> {
    // Example 15-84: Equals Sign with Subscribed Question Mark
    let expr = r#"<math><munder><mo>=</mo><mo>?</mo></munder></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠅⠩⠸⠦⠻")?;
    return Ok(());
}

#[test]
fn ex_16_1() -> Result<()> {
    // Example 16-1: Square Root
    let expr = r#"<math><msqrt><mn>2</mn></msqrt></math>"#;
    test_braille("Nemeth", expr, "⠜⠆⠻")?;
    return Ok(());
}

#[test]
fn ex_16_2() -> Result<()> {
    // Example 16-2: Square Root
    let expr = r#"<math><msqrt><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow></msqrt></math>"#;
    test_braille("Nemeth", expr, "⠜⠭⠬⠽⠻")?;
    return Ok(());
}

#[test]
fn ex_16_3() -> Result<()> {
    // Example 16-3: Square Root
    let expr = r#"<math><msqrt><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>1</mn></mrow></msqrt></math>"#;
    test_braille("Nemeth", expr, "⠜⠭⠘⠆⠐⠬⠂⠻")?;
    return Ok(());
}

#[test]
fn ex_16_5() -> Result<()> {
    // Example 16-5: Square Root of a Fraction
    let expr = r#"<math><msqrt><mfrac><mi>x</mi><mi>y</mi></mfrac></msqrt></math>"#;
    test_braille("Nemeth", expr, "⠜⠹⠭⠌⠽⠼⠻")?;
    return Ok(());
}

#[test]
fn ex_16_6() -> Result<()> {
    // Example 16-6: Square Root
    let expr = r#"<math><mrow><mn>3</mn>
        <msqrt><mrow><mi>a</mi><mspace width="0pt" height="0.5em"></mspace></mrow></msqrt></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠜⠁⠻")?;
    return Ok(());
}

#[test]
fn ex_16_7() -> Result<()> {
    // Example 16-7: Square Root Cubed
    let expr = r#"<math>
        <msup><msqrt><mrow><mi>x</mi><mspace width="0pt" height="0.5em"></mspace></mrow></msqrt><mn>3</mn></msup>
        </math>"#;
    test_braille("Nemeth", expr, "⠜⠭⠻⠘⠒")?;
    return Ok(());
}

#[test]
fn ex_16_8() -> Result<()> {
    // Example 16-8: Square Root Without a Vinculum
    let expr = r#"<math><mo>√</mo></math>"#;
    test_braille("Nemeth", expr, "⠜")?;
    return Ok(());
}

#[test]
fn ex_16_9() -> Result<()> {
    // Example 16-9: Square Root Without a Vinculum
    let expr = r#"<math><mo>√</mo><mo>(</mo><mi>x</mi><mo>+</mo><mi>y</mi><mo>)</mo></math>"#;
    test_braille("Nemeth", expr, "⠜⠷⠭⠬⠽⠾")?;
    return Ok(());
}

#[test]
fn ex_16_10() -> Result<()> {
    // Example 16-10: Index of Radical
    let expr = r#"<math><mroot><mn>2</mn><mn>3</mn></mroot></math>"#;
    test_braille("Nemeth", expr, "⠣⠒⠜⠆⠻")?;
    return Ok(());
}

#[test]
fn ex_16_11() -> Result<()> {
    // Example 16-11: Index of Radical
    let expr = r#"<math><mrow><mn>3</mn>
        <mroot><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mn>3</mn></mroot></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠣⠒⠜⠭⠬⠽⠻")?;
    return Ok(());
}

#[test]
fn ex_16_12() -> Result<()> {
    // Example 16-12: Index of Radical
    let expr = r#"<math><mroot><mrow><mi>a</mi><mspace width="0pt" height="0.5em"></mspace></mrow><mi>n</mi></mroot>
        </math>"#;
    test_braille("Nemeth", expr, "⠣⠝⠜⠁⠻")?;
    return Ok(());
}

#[test]
fn ex_16_13() -> Result<()> {
    // Example 16-13: Index of Radical
    let expr = r#"<math>
        <mroot><mrow><mi>p</mi><mo>+</mo><mi>q</mi></mrow><mrow><mi>m</mi><mo>+</mo><mi>n</mi></mrow></mroot></math>"#;
    test_braille("Nemeth", expr, "⠣⠍⠬⠝⠜⠏⠬⠟⠻")?;
    return Ok(());
}

#[test]
fn ex_16_14() -> Result<()> {
    // Example 16-14: Nested Square Root
    let expr = r#"<math><msqrt><mrow><mi>x</mi><mo>+</mo><msqrt><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow></msqrt>
        <mo>+</mo><mi>z</mi></mrow></msqrt></math>"#;
    test_braille("Nemeth", expr, "⠜⠭⠬⠨⠜⠭⠬⠽⠨⠻⠬⠵⠻")?;
    return Ok(());
}

#[test]
fn ex_16_15() -> Result<()> {
    // Example 16-15: Nested Cube Root
    let expr = r#"<math><mroot><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo>
        <mroot><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></mrow>
        <mn>3</mn></mroot><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></mrow><mn>3</mn></mroot></math>"#;
    test_braille("Nemeth", expr, "⠣⠒⠜⠭⠘⠆⠐⠬⠨⠣⠒⠜⠭⠘⠆⠐⠬⠽⠘⠆⠐⠨⠻⠬⠽⠘⠆⠐⠻")?;
    return Ok(());
}

#[test]
fn ex_16_16() -> Result<()> {
    // Example 16-16: Nested Radicals
    let expr = r#"<math><mrow>
        <msqrt><mroot><mrow><mi>x</mi><mspace width="0pt" height="0.5em"></mspace></mrow><mn>3</mn></mroot></msqrt>
        <mo>=</mo>
        <mroot><msqrt><mrow><mi>x</mi><mspace width="0pt" height="0.5em"></mspace></mrow></msqrt><mn>3</mn></mroot>
        </mrow></math>"#;
    test_braille("Nemeth", expr, "⠜⠨⠣⠒⠜⠭⠨⠻⠻⠀⠨⠅⠀⠣⠒⠜⠨⠜⠭⠨⠻⠻")?;
    return Ok(());
}

#[test]
fn ex_16_17() -> Result<()> {
    // Example 16-17: Nested Square Roots
    let expr = r#"<math><msqrt><mrow><mi>x</mi><mo>+</mo><msqrt><mrow><mi>y</mi><mo>+</mo>
        <msqrt><mrow><mi>z</mi><mspace width="0pt" height="0.5em"></mspace></mrow></msqrt></mrow></msqrt></mrow></msqrt>
        </math>"#;
    test_braille("Nemeth", expr, "⠜⠭⠬⠨⠜⠽⠬⠨⠨⠜⠵⠨⠨⠻⠨⠻⠻")?;
    return Ok(());
}

#[test]
fn ex_17_1() -> Result<()> {
    // Example 17-1: Rectangle Shape
    let expr = r#"<math><mi>▭</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠗")?;
    return Ok(());
}

#[test]
fn ex_17_2() -> Result<()> {
    // Example 17-2: Circle Shape
    let expr = r#"<math><mi>○</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠉")?;
    return Ok(());
}

#[test]
fn ex_17_3() -> Result<()> {
    // Example 17-3: Square Shape
    let expr = r#"<math><mi>□</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠲")?;
    return Ok(());
}

#[test]
fn ex_17_4() -> Result<()> {
    // Example 17-4: Hexagon Shape
    let expr = r#"<math><mi>⬡</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠖")?;
    return Ok(());
}

#[test]
fn ex_17_5() -> Result<()> {
    // Example 17-5: Angle Shape
    let expr = r#"<math><mi>∠</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠪")?;
    return Ok(());
}

#[test]
fn ex_17_6() -> Result<()> {
    // Example 17-6: Right-Pointing Arrow Shape
    let expr = r#"<math><mo>→</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠕")?;
    return Ok(());
}

#[test]
fn ex_17_7() -> Result<()> {
    // Example 17-7: Square Shape in Superscript Position
    let expr = r#"<math><msup><mi>x</mi><mi>□</mi></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠫⠲")?;
    return Ok(());
}

#[test]
fn ex_17_8() -> Result<()> {
    // Example 17-8: Angle Shapes
    let expr = r#"<math><mrow><mi>∠</mi><mi>A</mi><mi>B</mi><mi>C</mi><mo>≅</mo><mi>∠</mi><mi>D</mi><mi>E</mi>
        <mi>F</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠠⠁⠠⠃⠠⠉⠀⠈⠱⠨⠅⠀⠫⠪⠀⠠⠙⠠⠑⠠⠋")?;
    return Ok(());
}

#[test]
fn ex_17_9() -> Result<()> {
    // Example 17-9: Filled-In Ellipse Shape
    let expr = r#"<math><mi>⬬</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠸⠑")?;
    return Ok(());
}

#[test]
fn ex_17_13() -> Result<()> {
    // Example 17-13: Filled-In Regular Octagon
    let expr = r#"<math><mi>⯃</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠸⠦")?;
    return Ok(());
}

#[test]
fn ex_17_17() -> Result<()> {
    // Example 17-17: Circle with Interior Letter A
    let expr = r#"<math><mi>Ⓐ</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠉⠸⠫⠠⠁⠻")?;
    return Ok(());
}

#[test]
fn ex_17_18() -> Result<()> {
    // Example 17-18: Circle with Interior Plus Sign
    let expr = r#"<math><mo>⊕</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠉⠸⠫⠬⠻")?;
    return Ok(());
}

#[test]
fn ex_17_20() -> Result<()> {
    // Example 17-20: Angle with Interior Degree Measure
    let expr = r#"<math><menclose notation="phasorangle"><mn>30</mn><mo>°</mo></menclose></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠸⠫⠼⠒⠴⠘⠨⠡⠐⠻")?;
    return Ok(());
}

#[test]
fn ex_17_22() -> Result<()> {
    // Example 17-22: Circle Containing Down and Up Pointing Arrows
    let expr = r#"<math><menclose notation="circle"><mo>⇵</mo></menclose></math>"#;
    test_braille("Nemeth", expr, "⠫⠉⠸⠫⠫⠩⠒⠒⠕⠐⠫⠣⠒⠒⠕⠻")?;
    return Ok(());
}

#[test]
fn ex_17_23() -> Result<()> {
    // Example 17-23: Circle Containing Right Arrow Above Left Arrow
    let expr = r#"<math><menclose notation="circle"><mo>⇄</mo></menclose></math>"#;
    test_braille("Nemeth", expr, "⠫⠉⠸⠫⠫⠒⠒⠕⠫⠪⠒⠒⠻")?;
    return Ok(());
}

#[test]
fn ex_17_33() -> Result<()> {
    // Example 17-33: Circle with Superposed Vertical Bar
    let expr = r#"<math><mi>⌽</mi></math>"#;
    test_braille("Nemeth", expr, "⠳⠈⠫⠉⠻")?;
    return Ok(());
}

#[test]
fn ex_17_34() -> Result<()> {
    // Example 17-34: Circle with Interior Modification
    let expr = r#"<math><mi>⦶</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠉⠸⠫⠳⠻")?;
    return Ok(());
}

#[test]
fn ex_17_35() -> Result<()> {
    // Example 17-35: Plural Triangle Shape
    let expr = r#"<math><mi>⧌</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠎")?;
    return Ok(());
}

#[test]
fn ex_17_38() -> Result<()> {
    // Example 17-38: Circle Shape with Identifier
    let expr = r#"<math><mi>○</mi><mi>R</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠉⠀⠠⠗")?;
    return Ok(());
}

#[test]
fn ex_17_39() -> Result<()> {
    // Example 17-39: Triangle and Angle Shapes with Identifiers
    let expr = r#"<math><mrow><mi>△</mi><mi>A</mi><mi>B</mi><mi>C</mi><mo separator="true">,</mo><mi>m</mi><mi>∠</mi>
        <mi>A</mi><mo>=</mo><msup><mn>90</mn><mo>∘</mo></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠀⠠⠁⠠⠃⠠⠉⠠⠀⠍⠫⠪⠀⠠⠁⠀⠨⠅⠀⠼⠔⠴⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_17_40() -> Result<()> {
    // Example 17-40: Plural Triangle Shape with Identifier
    let expr = r#"<math><mi>⧌</mi><mi>U</mi><mi>V</mi><mi>W</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠎⠀⠠⠥⠠⠧⠠⠺")?;
    return Ok(());
}

#[test]
fn ex_17_41() -> Result<()> {
    // Example 17-41: Right Angle Shape with Identifier
    let expr = r#"<math><mi>∟</mi><mi>A</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠨⠗⠻⠀⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_17_42() -> Result<()> {
    // Example 17-42: Angle Shape with Interior Arrow
    let expr = r#"<math><menclose notation="phasorangle"><mo>⟲</mo></menclose><mtext>&#xA0;</mtext><mi>A</mi><mi>B</mi>
        <mi>C</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠸⠫⠫⠢⠔⠕⠻⠀⠠⠁⠠⠃⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_17_43() -> Result<()> {
    // Example 17-43: Angle Shapes with Identifiers
    let expr = r#"<math><mrow><mi>∠</mi><mi>x</mi><mo>+</mo><mi>∠</mi><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠭⠬⠫⠪⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_17_44() -> Result<()> {
    // Example 17-44: Angle Shapes with Identifiers
    let expr = r#"<math><mrow><mi>∠</mi><mn>1</mn><mo>+</mo><mn>2</mn><mi>∠</mi><mn>3</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠼⠂⠬⠆⠫⠪⠀⠼⠒")?;
    return Ok(());
}

#[test]
fn ex_17_45() -> Result<()> {
    // Example 17-45: Angle Shapes with Identifiers
    let expr = r#"<math><mfrac><mrow><mi>△</mi><mi>A</mi><mi>B</mi><mi>C</mi></mrow><mrow><mi>△</mi><mi>E</mi><mi>F</mi>
        <mi>G</mi></mrow></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠫⠞⠀⠠⠁⠠⠃⠠⠉⠌⠫⠞⠀⠠⠑⠠⠋⠠⠛⠼")?;
    return Ok(());
}

#[test]
fn ex_17_46() -> Result<()> {
    // Example 17-46: Angle Shape with Identifier
    let expr = r#"<math><mrow><mi>∠</mi><mi>A</mi><mi>B</mi><mi>C</mi><mo>=</mo>
        <msup><mn>45</mn><mo>∘</mo></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠠⠁⠠⠃⠠⠉⠀⠨⠅⠀⠼⠲⠢⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_17_47() -> Result<()> {
    // Example 17-47: Angle Shapes with Identifiers
    let expr = r#"<math><mrow><mi>∠</mi><msup><mn>90</mn><mo>∘</mo></msup><mo>+</mo><mi>∠</mi>
        <msup><mn>120</mn><mo>∘</mo></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠼⠔⠴⠘⠨⠡⠐⠬⠫⠪⠀⠼⠂⠆⠴⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_17_48() -> Result<()> {
    // Example 17-48: Square Shape Represents Omitted Number
    let expr = r#"<math><mrow><mi>□</mi><mi>%</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠲⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_17_49() -> Result<()> {
    // Example 17-49: Triangle Shape Represents Omitted Number
    let expr = r#"<math><mrow><mi>$</mi><mi>△</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠫⠞")?;
    return Ok(());
}

#[test]
fn ex_17_50() -> Result<()> {
    // Example 17-50: Triangle Shape Represents Omitted Number
    let expr = r#"<math><mrow><mn>6</mn><mfrac><mn>4</mn><mn>12</mn></mfrac><mo>=</mo><mn>6</mn>
        <mfrac><mi>△</mi><mn>3</mn></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠸⠹⠲⠌⠂⠆⠸⠼⠀⠨⠅⠀⠼⠖⠸⠹⠫⠞⠌⠒⠸⠼")?;
    return Ok(());
}

#[test]
fn ex_17_51() -> Result<()> {
    // Example 17-51: Diamond Shape Represents Omitted Word
    let expr = r#"<math><mrow><mn>1</mn><mtext> day</mtext><mo>=</mo><mn>24</mn><mtext> </mtext>
        <mi>◊</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠀⠙⠁⠽⠀⠨⠅⠀⠼⠆⠲⠀⠫⠙")?;
    return Ok(());
}

#[test]
fn ex_17_53() -> Result<()> {
    // Example 17-53: Triangle Represents Omitted Comparison Sign
    let expr = r#"<math><mrow><mn>2</mn><mo>+</mo><mn>4</mn><mtext> </mtext><mi>△</mi><mtext> </mtext>
        <mn>7</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠬⠲⠀⠫⠞⠀⠼⠶")?;
    return Ok(());
}

#[test]
fn ex_17_54() -> Result<()> {
    // Example 17-54: Inverted Triangle Shape as a Sign of Omission
    let expr = r#"<math><mn>2</mn><mo>+</mo><mn>3</mn><mo>=</mo><mi>▽</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠬⠒⠀⠨⠅⠀⠨⠫")?;
    return Ok(());
}

#[test]
fn ex_17_55() -> Result<()> {
    // Example 17-55: Arrow is a Sign of Comparison
    let expr = r#"<math><mrow><mi>f</mi><mo>→</mo><mi>g</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠋⠀⠫⠕⠀⠛")?;
    return Ok(());
}

#[test]
fn ex_17_56() -> Result<()> {
    // Example 17-56: Arrow is a Sign of Comparison
    let expr = r#"<math><mrow><munder><mi>lim</mi><mrow><mi>x</mi><mo>→</mo><mi>∞</mi></mrow></munder><mo>⁡</mo>
        <mspace width="0.1667em"></mspace><mi>f</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mi>x</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠇⠊⠍⠩⠭⠀⠫⠕⠀⠠⠿⠻⠀⠋⠷⠭⠾")?;
    return Ok(());
}

#[test]
fn ex_17_57() -> Result<()> {
    // Example 17-57: Perpendicular Shape is a Sign of Comparison
    let expr = r#"<math><mrow><mi>A</mi><mi>B</mi><mo>⟂</mo><mi>C</mi><mi>D</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠠⠃⠀⠫⠏⠀⠠⠉⠠⠙")?;
    return Ok(());
}

#[test]
fn ex_17_58() -> Result<()> {
    // Example 17-58: Parallel Negation is a Sign of Comparison
    let expr = r#"<math><mrow><mi>A</mi><mi>B</mi><mo>∦</mo><mi>C</mi><mi>D</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠠⠃⠀⠌⠫⠇⠀⠠⠉⠠⠙")?;
    return Ok(());
}

#[test]
fn ex_17_59() -> Result<()> {
    // Example 17-59: Circle with Plus Sign as Omitted Operation Sign
    let expr = r#"<math><mrow><mi>x</mi><mo>⊕︎</mo><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠫⠉⠸⠫⠬⠻⠽")?;
    return Ok(());
}

#[test]
#[ignore = "a shape between two operands: nothing in the MathML says whether it is an operation or a comparison sign (as for 20-13)"]
fn ex_17_60() -> Result<()> {
    // Example 17-60: Solid Square as Omitted Operation Sign
    let expr = r#"<math><mi>x</mi><mo>■</mo><mi>y</mi></math>"#;
    test_braille("Nemeth", expr, "⠭⠫⠸⠲⠽")?;
    return Ok(());
}

#[test]
fn ex_17_62() -> Result<()> {
    // Example 17-62: Diamond Shape and Subscript Indicator
    let expr = r#"<math><mrow><msub><mn>1101</mn><mi>◊</mi></msub><mo>+</mo>
        <msub><mn>1000</mn><mi>◊</mi></msub></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠂⠴⠂⠰⠫⠙⠐⠬⠂⠴⠴⠴⠰⠫⠙")?;
    return Ok(());
}

#[test]
fn ex_18_1() -> Result<()> {
    // Example 18-1: Function Name
    let expr = r#"<math><mrow><mi>sine</mi><mo>⁡</mo><mspace width="0.1667em"></mspace><mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠑⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_18_4() -> Result<()> {
    // Example 18-4: Modified Upper Limit Function
    let expr = r#"<math><mstyle scriptlevel="0" displaystyle="true"><munder><mrow><mrow>
        <mover accent="true"><mtext>lim</mtext><mo stretchy="true">‾</mo></mover></mrow></mrow><mrow><mi>n</mi>
        <mo>→</mo><mi>∞</mi></mrow></munder><mo>⁡</mo><mspace width="0.1667em"></mspace>
        <msub><mi>f</mi><mi>n</mi></msub><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mstyle></math>"#;
    test_braille("Nemeth", expr, "⠐⠣⠇⠊⠍⠩⠝⠀⠫⠕⠀⠠⠿⠻⠀⠋⠰⠝⠐⠷⠭⠾")?;
    return Ok(());
}

#[test]
fn ex_18_5() -> Result<()> {
    // Example 18-5: Modified Lower Limit Function
    let expr = r#"<math><mstyle scriptlevel="0" displaystyle="true"><munder><mrow><mrow>
        <munder accentunder="true"><mtext>lim</mtext><mo stretchy="true">_</mo></munder></mrow></mrow><mrow><mi>n</mi>
        <mo>→</mo><mi>∞</mi></mrow></munder><mo>⁡</mo><mspace width="0.1667em"></mspace>
        <msub><mi>f</mi><mi>n</mi></msub><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mstyle></math>"#;
    test_braille("Nemeth", expr, "⠐⠩⠇⠊⠍⠩⠝⠀⠫⠕⠀⠠⠿⠻⠀⠋⠰⠝⠐⠷⠭⠾")?;
    return Ok(());
}

#[test]
fn ex_18_7() -> Result<()> {
    // Example 18-7: Space After an Abbreviated Function Name
    let expr = r#"<math><mrow><mi>arc</mi><mo>⁡</mo><mspace width="0.1667em"></mspace><mi>A</mi><mi>O</mi>
        <mi>B</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠗⠉⠀⠠⠁⠠⠕⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_18_10() -> Result<()> {
    // Example 18-10: Abbreviated Function with Subscript
    let expr = r#"<math><mrow><msub><mi>log</mi><mi>a</mi></msub><mo>⁡</mo><mspace width="0.1667em"></mspace>
        <mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠇⠕⠛⠰⠁⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_18_12() -> Result<()> {
    // Example 18-12: Consecutive Unspaced Function Names
    let expr = r#"<math><mrow><mrow><mi>arcsin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow>
        <mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠗⠉⠎⠊⠝⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_18_13() -> Result<()> {
    // Example 18-13: Consecutive Spaced Function Names
    let expr = r#"<math><mrow><mi>arc</mi><mo>⁡</mo><mspace width="0.1667em"></mspace><mtext> </mtext><mrow><mi>sin</mi>
        <mo>⁡</mo><mspace width="0.1667em"></mspace></mrow><mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠗⠉⠀⠎⠊⠝⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_18_14() -> Result<()> {
    // Example 18-14: Function Name Followed by a Math Expression
    let expr = r#"<math><mrow><mrow><mi>sin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow><mi>x</mi><mo>+</mo>
        <mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠭⠬⠽")?;
    return Ok(());
}

#[test]
fn ex_18_15() -> Result<()> {
    // Example 18-15: Function Name Followed by a Fraction
    let expr = r#"<math><mrow><mrow><mi>sin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow><mi>π</mi><mi>/</mi>
        <mn>3</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠨⠏⠸⠌⠒")?;
    return Ok(());
}

#[test]
fn ex_18_16() -> Result<()> {
    // Example 18-16: Function Name Following a Number
    let expr = r#"<math><mrow><mrow><mi>sin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow>
        <msup><mn>30</mn><mo>∘</mo></msup><mrow><mspace width="0.1667em"></mspace><mi>cos</mi><mo>⁡</mo>
        <mspace width="0.1667em"></mspace></mrow><msup><mn>45</mn><mo>∘</mo></msup><mo>+</mo><mrow><mi>cos</mi>
        <mo>⁡</mo><mspace width="0.1667em"></mspace></mrow><msup><mn>30</mn><mo>∘</mo></msup>
        <mrow><mspace width="0.1667em"></mspace><mi>sin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow>
        <msup><mn>45</mn><mo>∘</mo></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠼⠒⠴⠘⠨⠡⠐⠉⠕⠎⠀⠼⠲⠢⠘⠨⠡⠐⠬⠉⠕⠎⠀⠼⠒⠴⠘⠨⠡⠐⠎⠊⠝⠀⠼⠲⠢⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_18_17() -> Result<()> {
    // Example 18-17: Function Name Following a Number
    let expr = r#"<math><mrow><mn>2</mn><mrow><mspace width="0.1667em"></mspace><mi>sin</mi><mo>⁡</mo>
        <mspace width="0.1667em"></mspace></mrow><mi>x</mi><mo>+</mo><mn>3</mn><mrow><mspace width="0.1667em"></mspace>
        <mi>cos</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠎⠊⠝⠀⠭⠬⠒⠉⠕⠎⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_18_18() -> Result<()> {
    // Example 18-18: Function Name Following a Letter
    let expr = r#"<math><mrow><mrow><mi>sin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow><mi>a</mi>
        <mrow><mspace width="0.1667em"></mspace><mi>cos</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow>
        <mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠁⠉⠕⠎⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_18_19() -> Result<()> {
    // Example 18-19: Abbreviated Function Following a Minus Sign
    let expr = r#"<math><msqrt><mrow><mn>1</mn><mo>−</mo><msup><mi>cos</mi><mn>2</mn></msup><mo>⁡</mo>
        <mspace width="0.1667em"></mspace><mi>x</mi></mrow></msqrt></math>"#;
    test_braille("Nemeth", expr, "⠜⠂⠤⠉⠕⠎⠘⠆⠀⠭⠻")?;
    return Ok(());
}

#[test]
fn ex_18_20() -> Result<()> {
    // Example 18-20: Function Name Following an Operation Sign
    let expr = r#"<math><mrow><mn>1</mn><mi>/</mi><mrow><mspace width="0.1667em"></mspace><mi>cos</mi><mo>⁡</mo>
        <mspace width="0.1667em"></mspace></mrow><mo form="prefix" stretchy="false">−</mo><mrow><mi>cos</mi><mo>⁡</mo>
        <mspace width="0.1667em"></mspace></mrow><mo>=</mo><mrow><mi>tan</mi><mo>⁡</mo>
        <mspace width="0.1667em"></mspace></mrow><mo form="prefix" stretchy="false">⋅</mo><mrow><mi>sin</mi><mo>⁡</mo>
        <mspace width="0.1667em"></mspace></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠉⠕⠎⠀⠤⠉⠕⠎⠀⠨⠅⠀⠞⠁⠝⠀⠡⠎⠊⠝")?;
    return Ok(());
}

#[test]
fn ex_18_21() -> Result<()> {
    // Example 18-21: Function Name and Fraction or Operation Sign
    let expr = r#"<math><mrow>
        <mfrac><mn>1</mn><mrow><mi>cos</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow></mfrac><mo>−</mo>
        <mrow><mi>cos</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow><mo>=</mo><mrow><mi>tan</mi><mo>⁡</mo>
        <mspace width="0.1667em"></mspace></mrow><mo form="prefix" stretchy="false">⋅</mo><mrow><mi>sin</mi><mo>⁡</mo>
        <mspace width="0.1667em"></mspace></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠉⠕⠎⠼⠤⠉⠕⠎⠀⠨⠅⠀⠞⠁⠝⠀⠡⠎⠊⠝")?;
    return Ok(());
}

#[test]
fn ex_18_22_2() -> Result<()> {
    // Example 18-22: Punctuation with Abbreviated Function Names (part 2)
    let expr = r#"<math><mrow><mi>Arc</mi><mo>⁡</mo><mspace width="0.1667em"></mspace><mi>A</mi><mi>C</mi>
        <mi>B</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠗⠉⠀⠠⠁⠠⠉⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_19_1() -> Result<()> {
    // Example 19-1: Technical Material Enclosed in Grouping Symbols
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mtext>s.a.s.</mtext>
        <mrow><mspace width="0.2778em"></mspace><mo>=</mo><mspace width="0.2778em"></mspace></mrow><mtext>s.a.s.</mtext>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠎⠲⠁⠲⠎⠲⠀⠨⠅⠀⠎⠲⠁⠲⠎⠲⠾")?;
    return Ok(());
}

#[test]
fn ex_19_3() -> Result<()> {
    // Example 19-3: Braces Indicating Set Notation
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">{</mo><mtext>Mary</mtext>
        <mo separator="true">,</mo><mtext>Sally</mtext><mo separator="true">,</mo><mtext>Jean</mtext>
        <mo fence="true" form="postfix" stretchy="false">}</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠠⠍⠁⠗⠽⠂⠀⠠⠎⠁⠇⠇⠽⠂⠀⠠⠚⠑⠁⠝⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_19_4() -> Result<()> {
    // Example 19-4: Superscript Following Grouping Symbol
    let expr = r#"<math><mrow><msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mtext>seven</mtext>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>2</mn></msup><mo>+</mo>
        <mn>1</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠎⠑⠧⠑⠝⠾⠘⠆⠐⠬⠂")?;
    return Ok(());
}

#[test]
fn ex_19_5() -> Result<()> {
    // Example 19-5: Series of Unspaced Letters
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mi>y</mi>
        <mtext>-plane</mtext><mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠽⠤⠏⠇⠁⠝⠑⠾")?;
    return Ok(());
}

#[test]
fn ex_19_6() -> Result<()> {
    // Example 19-6: Mathematical Equation Using Grouping Symbols
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mtext>rate</mtext>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>×</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mtext>time</mtext>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mtext>distance</mtext>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠗⠁⠞⠑⠾⠈⠡⠷⠞⠊⠍⠑⠾⠀⠨⠅⠀⠷⠙⠊⠎⠞⠁⠝⠉⠑⠾")?;
    return Ok(());
}

#[test]
fn ex_19_7() -> Result<()> {
    // Example 19-7: Mathematical Equation Using Grouping Symbols
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mtext>divisor</mtext>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mtext>partial quotient</mtext>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>+</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mtext>remainder</mtext>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mtext>dividend</mtext>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠙⠊⠧⠊⠎⠕⠗⠾⠷⠏⠁⠗⠞⠊⠁⠇⠀⠟⠥⠕⠞⠊⠑⠝⠞⠾⠬⠷⠗⠑⠍⠁⠊⠝⠙⠑⠗⠾⠀⠨⠅⠀⠷⠙⠊⠧⠊⠙⠑⠝⠙⠾")?;
    return Ok(());
}

#[test]
fn ex_19_8() -> Result<()> {
    // Example 19-8: Subtraction of Roman Numerals
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mpadded lspace="0"><mi>IX</mi></mpadded><mo>−</mo><mpadded lspace="0"><mi>VI</mi></mpadded>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠠⠠⠊⠭⠤⠠⠠⠧⠊⠾")?;
    return Ok(());
}

#[test]
fn ex_19_9() -> Result<()> {
    // Example 19-9: Technical Material Within Grouping Symbols
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mo>−</mo><mi>y</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠘⠆⠐⠬⠽⠘⠆⠐⠾⠷⠭⠤⠽⠾")?;
    return Ok(());
}

#[test]
fn ex_19_10() -> Result<()> {
    // Example 19-10: Parentheses and Square Brackets
    let expr = r#"<math><mrow><mn>4</mn><mo>−</mo><mn>3</mn><mrow><mo fence="true" form="prefix" stretchy="false">[</mo>
        <mn>4</mn><mo>−</mo><mn>2</mn><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>6</mn><mo>−</mo>
        <mn>3</mn><mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mo fence="true" form="postfix" stretchy="false">]</mo></mrow><mo>÷</mo><mn>3</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠤⠒⠈⠷⠲⠤⠆⠷⠖⠤⠒⠾⠈⠾⠨⠌⠒")?;
    return Ok(());
}

#[test]
fn ex_19_11() -> Result<()> {
    // Example 19-11: Enclosed List in Angle Brackets
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">⟨</mo><mi>a</mi>
        <mo separator="true">,</mo><mi>b</mi><mo fence="true" form="postfix" stretchy="false">⟩</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠨⠷⠁⠠⠀⠃⠨⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_19_12() -> Result<()> {
    // Example 19-12: Left Square Bracket, Right Parenthesis
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">[</mo><mi>a</mi><mo separator="true">,</mo>
        <mo form="prefix" stretchy="false">+</mo><mi>∞</mi><mo form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠷⠁⠠⠀⠬⠠⠿⠾")?;
    return Ok(());
}

#[test]
fn ex_19_13() -> Result<()> {
    // Example 19-13: Closing Bracket with Subscript and Superscript
    let expr = r#"<math><mrow><mfrac><mn>15</mn><mn>4</mn></mfrac><mrow><mspace width="0.1667em"></mspace><mi>sin</mi>
        <mo>⁡</mo><mspace width="0.1667em"></mspace></mrow><mn>2</mn><mi>θ</mi>
        <msubsup><mrow><mo fence="false" symmetric="true" minsize="1.8em" maxsize="1.8em">]</mo><mrow></mrow></mrow>
        <mn>0</mn><mi>π</mi></msubsup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠢⠌⠲⠼⠎⠊⠝⠀⠼⠆⠨⠹⠈⠾⠰⠴⠘⠨⠏")?;
    return Ok(());
}

#[test]
fn ex_19_14() -> Result<()> {
    // Example 19-14: Closing Vertical Bar with Subscript
    let expr = r#"<math><mrow><mfrac><mrow><mi>d</mi><mi>z</mi></mrow><mrow><mi>d</mi><mi>t</mi></mrow></mfrac>
        <msub><mrow><mo fence="false" stretchy="true" symmetric="true" minsize="1.8em" maxsize="1.8em">|</mo>
        <mrow></mrow></mrow><mrow><mi>t</mi><mo>=</mo><mn>0</mn></mrow></msub></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠙⠵⠌⠙⠞⠼⠳⠰⠞⠀⠰⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_19_17() -> Result<()> {
    // Example 19-17: Transcribed Horizontal Brace Above
    let expr = r#"<math><mover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo stretchy="true">⏞</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠣⠨⠷⠻")?;
    return Ok(());
}

#[test]
fn ex_19_18() -> Result<()> {
    // Example 19-18: Transcribed Horizontal Brace Below
    let expr = r#"<math><munder><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo stretchy="true">⏟</mo></munder></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠨⠾⠻")?;
    return Ok(());
}

#[test]
fn ex_19_19() -> Result<()> {
    // Example 19-19: Transcribed Horizontal Square Bracket Above
    let expr = r#"<math><mover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>⎴</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠣⠈⠷⠻")?;
    return Ok(());
}

#[test]
fn ex_19_20() -> Result<()> {
    // Example 19-20: Transcribed Horizontal Square Bracket Below
    let expr = r#"<math><munder><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>⎵</mo></munder></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠈⠾⠻")?;
    return Ok(());
}

#[test]
fn ex_19_21() -> Result<()> {
    // Example 19-21: Bold Brackets
    let expr = r#"<math><mo mathvariant="bold">[</mo><mi>x</mi><mo mathvariant="bold">]</mo></math>"#;
    test_braille("Nemeth", expr, "⠸⠈⠷⠭⠸⠈⠾")?;
    return Ok(());
}

#[test]
fn ex_19_22() -> Result<()> {
    // Example 19-22: Upper and Lower Half Brackets
    let expr = r#"<math><mrow><mi>x</mi><mo>=</mo><mn>3.5</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠨⠅⠀⠼⠒⠨⠢")?;
    return Ok(());
}

#[test]
fn ex_19_22_1() -> Result<()> {
    // Example 19-22: Upper and Lower Half Brackets (part 1)
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">⌞</mo><mi>x</mi>
        <mo form="postfix" stretchy="false">⌟</mo><mo>=</mo><mn>3</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠰⠷⠭⠈⠰⠾⠀⠨⠅⠀⠼⠒")?;
    return Ok(());
}

#[test]
fn ex_19_22_2() -> Result<()> {
    // Example 19-22: Upper and Lower Half Brackets (part 2)
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">⌜</mo><mi>x</mi>
        <mo form="postfix" stretchy="false">⌝</mo><mo>=</mo><mn>4</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠘⠷⠭⠈⠘⠾⠀⠨⠅⠀⠼⠲")?;
    return Ok(());
}

#[test]
fn ex_19_23() -> Result<()> {
    // Example 19-23: Upper Half Bracket within Subscript
    let expr = r#"<math><msub><mi>A</mi><mrow><mi>n</mi><mo>⌉</mo><mi>i</mi></mrow></msub></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠰⠝⠈⠘⠾⠊")?;
    return Ok(());
}

#[test]
fn ex_19_24() -> Result<()> {
    // Example 19-24: Upper and Lower Half Brackets
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">⌜</mo><msub><mi>a</mi><mn>1</mn></msub><mtext> </mtext>
        <msub><mi>a</mi><mn>2</mn></msub><mtext> </mtext><mi>…</mi><mtext> </mtext><msub><mi>a</mi><mi>n</mi></msub>
        <mo form="postfix" stretchy="false">⌟</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠘⠷⠁⠂⠀⠁⠆⠀⠄⠄⠄⠀⠁⠰⠝⠐⠈⠰⠾")?;
    return Ok(());
}

#[test]
fn ex_19_25() -> Result<()> {
    // Example 19-25: Double Boldface Vertical Bars
    let expr = r#"<math><mo mathvariant="bold">‖</mo><mi>f</mi><mo mathvariant="bold">‖</mo></math>"#;
    test_braille("Nemeth", expr, "⠸⠳⠸⠳⠋⠸⠳⠸⠳")?;
    return Ok(());
}

#[test]
fn ex_19_26() -> Result<()> {
    // Example 19-26: Absolute Value of x
    let expr = r#"<math><mrow><mi>|</mi><mi>x</mi><mi>|</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠳⠭⠳")?;
    return Ok(());
}

#[test]
fn ex_19_27() -> Result<()> {
    // Example 19-27: Dot 5 Inserted Between Two Absolute Values
    let expr = r#"<math><mrow><mi>|</mi><mi>x</mi><mi>|</mi><mi>|</mi><mi>y</mi><mi>|</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠳⠭⠳⠐⠳⠽⠳")?;
    return Ok(());
}

#[test]
fn ex_19_28() -> Result<()> {
    // Example 19-28: Vertical Bar with Subscript and Superscript
    let expr = r#"<math><mrow><mi>f</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <msubsup><mrow><mo fence="false" stretchy="true" symmetric="true" minsize="1.8em" maxsize="1.8em">|</mo>
        <mrow></mrow></mrow><mi>b</mi><mi>a</mi></msubsup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠭⠾⠳⠰⠃⠘⠁")?;
    return Ok(());
}

#[test]
fn ex_19_29() -> Result<()> {
    // Example 19-29: Vertical Bar with Subscript
    let expr = r#"<math><mrow><mi>f</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <msub><mrow><mo fence="false" stretchy="true" symmetric="true" minsize="1.8em" maxsize="1.8em">|</mo>
        <mrow></mrow></mrow><mrow><mi>x</mi><mo>=</mo><mn>4</mn></mrow></msub></mrow></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠭⠾⠳⠰⠭⠀⠰⠨⠅⠀⠼⠲")?;
    return Ok(());
}

#[test]
fn ex_19_36() -> Result<()> {
    // Example 19-36: Not Enlarged Parentheses
    let expr = r#"<math><msup><mrow><mo fence="true" form="prefix" stretchy="true">(</mo>
        <mfrac><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mrow><mi>u</mi><mo>+</mo><mi>v</mi></mrow></mfrac>
        <mo fence="true" form="postfix" stretchy="true">)</mo></mrow><mn>2</mn></msup></math>"#;
    test_braille("Nemeth", expr, "⠷⠹⠭⠬⠽⠌⠥⠬⠧⠼⠾⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_19_37() -> Result<()> {
    // Example 19-37: Not Enlarged Brackets
    let expr = r#"<math><mrow><mi>a</mi><mo>=</mo><mrow><mo fence="true" form="prefix" stretchy="true">[</mo>
        <mfrac><mi>b</mi><mrow><mi>c</mi><mo>+</mo>
        <mfrac><mi scriptlevel="2">d</mi><mi scriptlevel="2">e</mi></mfrac></mrow></mfrac>
        <mo fence="true" form="postfix" stretchy="true">]</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠀⠨⠅⠀⠈⠷⠠⠹⠃⠠⠌⠉⠬⠹⠙⠌⠑⠼⠠⠼⠈⠾")?;
    return Ok(());
}

#[test]
fn ex_19_38() -> Result<()> {
    // Example 19-38: Not Enlarged Parentheses
    let expr = r#"<math><mrow><mo fence="true">(</mo>
        <mfrac linethickness="0px"><mrow><mi>n</mi><mo>+</mo><mi>k</mi></mrow><mi>k</mi></mfrac>
        <mo fence="true">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠝⠬⠅⠩⠅⠾")?;
    return Ok(());
}

#[test]
fn ex_19_39() -> Result<()> {
    // Example 19-39: Nested Radical Symbols Not Enlarged
    let expr = r#"<math>
        <msqrt><msqrt><mrow><mi>x</mi><mspace width="0pt" height="0.5em"></mspace></mrow></msqrt></msqrt></math>"#;
    test_braille("Nemeth", expr, "⠜⠨⠜⠭⠨⠻⠻")?;
    return Ok(());
}

#[test]
fn ex_19_40() -> Result<()> {
    // Example 19-40: Integral with a Fraction Is Not Enlarged
    let expr = r#"<math><mrow><mo movablelimits="false">∫</mo><mfrac><mrow><mi>f</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mspace width="0.1667em"></mspace><mi>d</mi>
        <mi>x</mi></mrow><msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mo>−</mo>
        <mi>t</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mi>n</mi></msup></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠮⠹⠋⠷⠭⠾⠙⠭⠌⠷⠭⠤⠞⠾⠘⠝⠐⠼")?;
    return Ok(());
}

#[test]
fn ex_19_45() -> Result<()> {
    // Example 19-45: Empty Set
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">{</mo><mspace width="0.2778em"></mspace>
        <mo fence="true" form="postfix" stretchy="false">}</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠀⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_20_1() -> Result<()> {
    // Example 20-1: Space Between Equals Sign and Minus Sign
    let expr = r#"<math><mrow><mi>x</mi><mo>=</mo><mo form="prefix" stretchy="false">−</mo><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠨⠅⠀⠤⠽")?;
    return Ok(());
}

#[test]
fn ex_20_2() -> Result<()> {
    // Example 20-2: Abbreviated Function Name and Minus Sign
    let expr = r#"<math><mrow><mrow><mi>sin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow>
        <mo form="prefix" stretchy="false">−</mo><mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠤⠭")?;
    return Ok(());
}

#[test]
fn ex_20_3() -> Result<()> {
    // Example 20-3: Space Between an Ellipsis and Operation Sign
    let expr = r#"<math><mrow><mn>1</mn><mo>+</mo><mn>2</mn><mo>+</mo><mi>…</mi><mo>+</mo><mi>n</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠬⠆⠬⠀⠄⠄⠄⠀⠬⠝")?;
    return Ok(());
}

#[test]
fn ex_20_4() -> Result<()> {
    // Example 20-4: Space Between a Dash and Operation Sign
    let expr = r#"<math><mrow><mn>10</mn><mo>−</mo>
        <mrow><munder accentunder="true"><mspace width="2em"></mspace><mo stretchy="true">_</mo></munder></mrow>
        <mo>=</mo><mn>8</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠤⠀⠤⠤⠤⠤⠀⠨⠅⠀⠼⠦")?;
    return Ok(());
}

#[test]
fn ex_20_5() -> Result<()> {
    // Example 20-5: Space Between Abbreviation and Plus Sign
    let expr = r#"<math><mrow><mn>1</mn><mtext> yd</mtext><mo>+</mo><mn>2</mn><mtext> yd</mtext><mo>=</mo><mn>3</mn>
        <mtext> yd</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠀⠽⠙⠀⠬⠆⠀⠽⠙⠀⠨⠅⠀⠼⠒⠀⠽⠙")?;
    return Ok(());
}

#[test]
fn ex_20_6() -> Result<()> {
    // Example 20-6: Space Between Abbreviation and Plus Sign
    let expr = r#"<math><mrow><mn>3</mn><msup><mtext> ft</mtext><mn>2</mn></msup><mo>+</mo><mn>3</mn>
        <msup><mtext> ft</mtext><mn>2</mn></msup><mo>=</mo><mn>6</mn>
        <msup><mtext> ft</mtext><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠀⠋⠞⠘⠆⠀⠬⠒⠀⠋⠞⠘⠆⠀⠨⠅⠀⠼⠖⠀⠋⠞⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_20_8() -> Result<()> {
    // Example 20-8: No Space Between Letters and Backslash
    let expr = r#"<math><mrow><mi>a</mi><mi>\</mi><mi>b</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠸⠡⠃")?;
    return Ok(());
}

#[test]
fn ex_20_10() -> Result<()> {
    // Example 20-10: No Space Between Numbers and Division Sign
    let expr = r#"<math><mrow><mn>12</mn><mo>÷</mo><mn>3</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠨⠌⠒")?;
    return Ok(());
}

#[test]
fn ex_20_11() -> Result<()> {
    // Example 20-11: No Space Between Letters and Operation Sign
    let expr = r#"<math><mrow><mi>f</mi><mo>∘</mo><mi>g</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠋⠨⠡⠛")?;
    return Ok(());
}

#[test]
fn ex_20_12() -> Result<()> {
    // Example 20-12: Letters and Function Names and Minus Sign
    let expr = r#"<math><mrow><mrow><mi>sin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow><mi>x</mi><mo>−</mo>
        <mrow><mi>sin</mi><mo>⁡</mo><mspace width="0.1667em"></mspace></mrow><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠭⠤⠎⠊⠝⠀⠽")?;
    return Ok(());
}

#[test]
#[ignore = "the square seems to be an operator here, but the title says omission (waiting for the technical committee)"]
fn ex_20_13() -> Result<()> {
    // Example 20-13: Shape as Sign of Omission
    let expr = r#"<math><mi>x</mi><mo>□</mo><mi>y</mi></math>"#;
    test_braille("Nemeth", expr, "⠭⠫⠲⠽")?;
    return Ok(());
}

#[test]
fn ex_20_14() -> Result<()> {
    // Example 20-14: Shapes as Part of a Mathematical Expression
    let expr = r#"<math><mrow><mi>□</mi><mo>+</mo><mi>△</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠲⠬⠫⠞")?;
    return Ok(());
}

#[test]
fn ex_20_15() -> Result<()> {
    // Example 20-15: Words and Multiplication Cross
    let expr = r#"<math><mrow><mtext>rate</mtext><mrow><mspace width="0.222em"></mspace><mo>×</mo>
        <mspace width="0.222em"></mspace></mrow><mtext>time</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠗⠁⠞⠑⠈⠡⠞⠊⠍⠑")?;
    return Ok(());
}

#[test]
fn ex_20_16() -> Result<()> {
    // Example 20-16: Words and Diagonal Fraction Line
    let expr = r#"<math><mrow><mtext>miles</mtext><mi>/</mi><mtext>hour</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠍⠊⠇⠑⠎⠸⠌⠓⠕⠥⠗")?;
    return Ok(());
}

#[test]
fn ex_20_17() -> Result<()> {
    // Example 20-17: Words with Operation Signs
    let expr = r#"<math><mrow><mtext>quotient</mtext><mrow><mspace width="0.222em"></mspace><mo>×</mo>
        <mspace width="0.222em"></mspace></mrow><mtext>divisor</mtext><mrow><mspace width="0.222em"></mspace><mo>+</mo>
        <mspace width="0.222em"></mspace></mrow><mtext>remainder</mtext><mrow><mspace width="0.2778em"></mspace>
        <mo>=</mo><mspace width="0.2778em"></mspace></mrow><mtext>dividend</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠟⠥⠕⠞⠊⠑⠝⠞⠈⠡⠙⠊⠧⠊⠎⠕⠗⠬⠗⠑⠍⠁⠊⠝⠙⠑⠗⠀⠨⠅⠀⠙⠊⠧⠊⠙⠑⠝⠙")?;
    return Ok(());
}

#[test]
fn ex_20_18() -> Result<()> {
    // Example 20-18: Operation Signs and Technical Components
    let expr = r#"<math><mrow><mn>3</mn><mo>×</mo><msup><mtext>seven</mtext><mn>2</mn></msup><mo>+</mo><mn>4</mn>
        <mo>×</mo><msup><mtext>seven</mtext><mn>1</mn></msup><mo>+</mo><mn>5</mn><mo>×</mo>
        <msup><mtext>seven</mtext><mn>0</mn></msup><mo>=</mo>
        <msub><mn>345</mn><mtext>seven</mtext></msub></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠈⠡⠎⠑⠧⠑⠝⠘⠆⠐⠬⠲⠈⠡⠎⠑⠧⠑⠝⠘⠂⠐⠬⠢⠈⠡⠎⠑⠧⠑⠝⠘⠴⠀⠨⠅⠀⠼⠒⠲⠢⠰⠎⠑⠧⠑⠝")?;
    return Ok(());
}

#[test]
fn ex_20_19() -> Result<()> {
    // Example 20-19: Vertical Bar as Operation Sign
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>2</mn><mi>n</mi><mo>+</mo>
        <mn>3</mn><mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mo lspace="0.22em" rspace="0.22em" stretchy="false">|</mo><mn>3</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠆⠝⠬⠒⠾⠳⠒")?;
    return Ok(());
}

#[test]
fn ex_20_20() -> Result<()> {
    // Example 20-20: Ampersand
    let expr = r#"<math><mi>&amp;</mi></math>"#;
    test_braille("Nemeth", expr, "⠸⠯")?;
    return Ok(());
}

#[test]
fn ex_20_21() -> Result<()> {
    // Example 20-21: Ampersand in Mathematical Context
    let expr = r#"<math><mrow><mi>A</mi><mi>&amp;</mi><mi>B</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠸⠯⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_20_22() -> Result<()> {
    // Example 20-22: Asterisk as Operation Sign
    let expr = r#"<math><mi>f</mi><mo>⁎</mo><mi>g</mi></math>"#;
    test_braille("Nemeth", expr, "⠋⠈⠼⠛")?;
    return Ok(());
}

#[test]
fn ex_20_23() -> Result<()> {
    // Example 20-23: Asterisk as Operation Sign
    let expr = r#"<math><mn>3</mn><mo>⁎</mo><mn>4</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠈⠼⠼⠲")?;
    return Ok(());
}

#[test]
fn ex_20_25() -> Result<()> {
    // Example 20-25: Crosshatch as Operation Sign
    let expr = r#"<math><mrow><mi>x</mi><mi>#</mi><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠨⠼⠽")?;
    return Ok(());
}

#[test]
fn ex_20_26() -> Result<()> {
    // Example 20-26: Crosshatch as Operation Sign
    let expr = r#"<math><mrow><mn>2</mn><mi>#</mi><mn>3</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠨⠼⠼⠒")?;
    return Ok(());
}

#[test]
fn ex_20_27() -> Result<()> {
    // Example 20-27: Crosshatch in Superscript Position
    let expr = r#"<math><msup><mi>R</mi><mi>#</mi></msup></math>"#;
    test_braille("Nemeth", expr, "⠠⠗⠘⠨⠼")?;
    return Ok(());
}

#[test]
fn ex_20_28() -> Result<()> {
    // Example 20-28: Paragraph Mark as Operation Sign
    let expr = r#"<math><mrow><mi>A</mi><mi>¶</mi><mi>B</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠈⠠⠏⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_20_29() -> Result<()> {
    // Example 20-29: Section Mark as Operation Sign
    let expr = r#"<math><mrow><mi>A</mi><mi>§</mi><mi>B</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠈⠠⠎⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_20_30() -> Result<()> {
    // Example 20-30: Star as Operation Sign
    let expr = r#"<math><mi>A</mi><mo>✩</mo><mi>B</mi></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠫⠎⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_20_31() -> Result<()> {
    // Example 20-31: Intersection
    let expr = r#"<math><mrow><mi>A</mi><mo>∩</mo><mi>B</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠨⠩⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_20_32() -> Result<()> {
    // Example 20-32: Intersection with Modification
    let expr = r#"<math><mrow><mrow><munder><mo movablelimits="false">⋂</mo><mrow><mi>α</mi><mo>∈</mo>
        <mrow><mi mathvariant="normal">Α</mi><mspace></mspace></mrow></mrow></munder></mrow>
        <msub><mi>x</mi><mi>α</mi></msub></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠩⠩⠨⠁⠀⠈⠑⠀⠨⠠⠁⠻⠭⠰⠨⠁")?;
    return Ok(());
}

#[test]
fn ex_20_33() -> Result<()> {
    // Example 20-33: Union
    let expr = r#"<math><mrow><mi>A</mi><mo>∪</mo><mi>B</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠨⠬⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_20_34() -> Result<()> {
    // Example 20-34: Logical Product
    let expr = r#"<math><mrow><mi>x</mi><mo>∧</mo><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠈⠩⠽")?;
    return Ok(());
}

#[test]
fn ex_20_35() -> Result<()> {
    // Example 20-35: Logical Sum
    let expr = r#"<math><mrow><mi>x</mi><mo>∨</mo><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠈⠬⠽")?;
    return Ok(());
}

#[test]
fn ex_20_36() -> Result<()> {
    // Example 20-36: Plus and Minus Combined Horizontally
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">+</mo><mn>2</mn><mo>−</mo>
        <mo form="prefix" stretchy="false">+</mo><mn>3</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠬⠆⠤⠐⠬⠒")?;
    return Ok(());
}

#[test]
fn ex_20_37() -> Result<()> {
    // Example 20-37: Minus and Minus Combined Horizontally
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">+</mo><mn>4</mn><mo>−</mo>
        <mo form="prefix" stretchy="false">−</mo><mn>1</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠬⠲⠤⠐⠤⠂")?;
    return Ok(());
}

#[test]
fn ex_20_38() -> Result<()> {
    // Example 20-38: Plus and Minus Combined Horizontally
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">−</mo><mn>3</mn><mo>+</mo>
        <mo form="prefix" stretchy="false">−</mo><mn>5</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠤⠼⠒⠬⠐⠤⠢")?;
    return Ok(());
}

#[test]
fn ex_20_39() -> Result<()> {
    // Example 20-39: Minus and Plus Combined Vertically
    let expr = r#"<math><mrow><mi>x</mi><mo>∓</mo><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠤⠬⠽")?;
    return Ok(());
}

#[test]
fn ex_20_40() -> Result<()> {
    // Example 20-40: Plus and Minus Combined Vertically
    let expr = r#"<math><mrow><mi>x</mi><mo>±</mo><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠬⠤⠽")?;
    return Ok(());
}

#[test]
fn ex_20_41() -> Result<()> {
    // Example 20-41: Multiplication Cross
    let expr = r#"<math><mrow><mn>3</mn><mo>×</mo><mn>10</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠈⠡⠂⠴")?;
    return Ok(());
}

#[test]
fn ex_20_42() -> Result<()> {
    // Example 20-42: Multiplication Dot
    let expr = r#"<math><mrow><mi>x</mi><mo>⋅</mo><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠡⠽")?;
    return Ok(());
}

#[test]
fn ex_20_43() -> Result<()> {
    // Example 20-43: Multiplication Asterisk
    let expr = r#"<math><mn>8</mn><mo>⁎</mo><mn>16</mn><mo>=</mo><mi>x</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠦⠈⠼⠼⠂⠖⠀⠨⠅⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_20_44() -> Result<()> {
    // Example 20-44: Modified Multiplication Cross
    let expr = r#"<math><munder><mo>×</mo><mrow><mi>α</mi><mo>∈</mo><mi>Α</mi></mrow></munder>
        <msub><mi>A</mi><mi>α</mi></msub></math>"#;
    test_braille("Nemeth", expr, "⠐⠈⠡⠩⠨⠁⠀⠈⠑⠀⠨⠠⠁⠻⠠⠁⠰⠨⠁")?;
    return Ok(());
}

#[test]
fn ex_20_45() -> Result<()> {
    // Example 20-45: Fraction Line Slash
    let expr = r#"<math><mrow><mtext>rise</mtext><mi>/</mi><mtext>run</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠗⠊⠎⠑⠸⠌⠗⠥⠝")?;
    return Ok(());
}

#[test]
fn ex_20_46() -> Result<()> {
    // Example 20-46: Fraction Line Slash
    let expr = r#"<math><mrow><mn>1</mn><mtext> watt</mtext><mo>=</mo><mn>1</mn><mtext> joule</mtext><mi>/</mi>
        <mtext>sec.</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠀⠺⠁⠞⠞⠀⠨⠅⠀⠼⠂⠀⠚⠕⠥⠇⠑⠸⠌⠎⠑⠉⠲")?;
    return Ok(());
}

#[test]
fn ex_20_47() -> Result<()> {
    // Example 20-47: Fraction Line Slash
    let expr = r#"<math><mrow><mtext>volt</mtext><mi>/</mi><mtext>amp</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠧⠕⠇⠞⠸⠌⠁⠍⠏")?;
    return Ok(());
}

#[test]
fn ex_20_48() -> Result<()> {
    // Example 20-48: Fraction Line Slash
    let expr = r#"<math><mrow><mn>60</mn><mtext> </mtext><mtext>mi</mtext><mi>/</mi><mtext>hr</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠴⠀⠍⠊⠸⠌⠓⠗")?;
    return Ok(());
}

#[test]
fn ex_20_50() -> Result<()> {
    // Example 20-50: Tilde Meaning Not
    let expr = r#"<math><mo>~</mo><mi>p</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠱⠏")?;
    return Ok(());
}

#[test]
fn ex_20_51() -> Result<()> {
    // Example 20-51: Tilde Meaning Not
    let expr = r#"<math><mo>~</mo><mi>p</mi><mo>∨</mo><mo>~</mo><mi>q</mi><mo>∨</mo><mo>~</mo><mi>r</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠱⠏⠈⠬⠈⠱⠟⠈⠬⠈⠱⠗")?;
    return Ok(());
}

#[test]
fn ex_20_52() -> Result<()> {
    // Example 20-52: Consecutive Tildes
    let expr = r#"<math><mo>~</mo><mo>~</mo><mi>T</mi><mo>∨</mo><mi>R</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠱⠐⠈⠱⠠⠞⠈⠬⠠⠗")?;
    return Ok(());
}

#[test]
fn ex_21_1() -> Result<()> {
    // Example 21-1: Oblique Negated Equals Sign
    let expr = r#"<math><mo>≠</mo></math>"#;
    test_braille("Nemeth", expr, "⠌⠨⠅")?;
    return Ok(());
}

#[test]
fn ex_21_2() -> Result<()> {
    // Example 21-2: Vertical Negated Equals Sign
    let expr = r#"<math><mo>=⃒</mo></math>"#;
    test_braille("Nemeth", expr, "⠌⠨⠅")?;
    return Ok(());
}

#[test]
fn ex_21_3() -> Result<()> {
    // Example 21-3: Reverse Oblique Negated Membership
    let expr = r#"<math><mo>∉</mo></math>"#;
    test_braille("Nemeth", expr, "⠌⠈⠑")?;
    return Ok(());
}

#[test]
fn ex_21_4() -> Result<()> {
    // Example 21-4: Oblique Negated Parallel Sign
    let expr = r#"<math><mo>∦</mo></math>"#;
    test_braille("Nemeth", expr, "⠌⠫⠇")?;
    return Ok(());
}

#[test]
fn ex_21_5() -> Result<()> {
    // Example 21-5: Oblique Negated Less Than Sign
    let expr = r#"<math><mo>≮</mo></math>"#;
    test_braille("Nemeth", expr, "⠌⠐⠅")?;
    return Ok(());
}

#[test]
fn ex_21_6() -> Result<()> {
    // Example 21-6: Vertical Negated Greater Than Equals To
    let expr = r#"<math><mo>≧⃒</mo></math>"#;
    test_braille("Nemeth", expr, "⠌⠨⠂⠨⠅")?;
    return Ok(());
}

#[test]
fn ex_21_7() -> Result<()> {
    // Example 21-7: Left-pointing Arrow
    let expr = r#"<math><mrow><mi>B</mi><mo stretchy="false">←</mo><mi>A</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠃⠀⠫⠪⠒⠒⠀⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_21_8() -> Result<()> {
    // Example 21-8: Contracted Right-pointing Arrow
    let expr = r#"<math><mrow><mi>A</mi><mo>→</mo><mi>B</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠀⠫⠕⠀⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_21_9() -> Result<()> {
    // Example 21-9: Right- and Left-pointing Arrow
    let expr = r#"<math><mrow><mi>A</mi><mo stretchy="false">↔</mo><mi>B</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠀⠫⠪⠒⠒⠕⠀⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_21_11() -> Result<()> {
    // Example 21-11: Is Congruent To
    let expr = r#"<math><mrow><mi>f</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>≡</mo><mn>0</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠭⠾⠀⠸⠇⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_21_12() -> Result<()> {
    // Example 21-12: Is Congruent To
    let expr = r#"<math><mrow><mn>2</mn><mo>≡</mo><mn>5</mn><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mpadded lspace="0"><mi>mod</mi></mpadded><mtext> </mtext><mn>3</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠀⠸⠇⠀⠼⠢⠷⠍⠕⠙⠀⠼⠒⠾")?;
    return Ok(());
}

#[test]
fn ex_21_13() -> Result<()> {
    // Example 21-13: Is An Element Of
    let expr = r#"<math><mrow><mi>x</mi><mo>∈</mo><mi>A</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠈⠑⠀⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_21_14() -> Result<()> {
    // Example 21-14: R to Show Relation
    let expr = r#"<math><mrow><mi>a</mi><mo mathvariant="italic" lspace="0.2778em" rspace="0.2778em">R</mo>
        <mi>b</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠀⠠⠗⠀⠃")?;
    return Ok(());
}

#[test]
fn ex_21_15() -> Result<()> {
    // Example 21-15: Theta to Show Relation
    let expr = r#"<math><mrow><mi>a</mi><mo lspace="0.2778em" rspace="0.2778em">θ</mo><mi>b</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠀⠨⠹⠀⠃")?;
    return Ok(());
}

#[test]
fn ex_21_16() -> Result<()> {
    // Example 21-16: Regular Tilde
    let expr = r#"<math><mrow><mi>x</mi><mo>∼</mo><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠈⠱⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_21_18() -> Result<()> {
    // Example 21-18: Vertical Bar Meaning Such That
    let expr = r#"<math><mrow><mi>x</mi><mo lspace="0.22em" rspace="0.22em" stretchy="false">|</mo><mi>x</mi><mo>=</mo>
        <msup><mi>y</mi><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠳⠀⠭⠀⠨⠅⠀⠽⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_21_19() -> Result<()> {
    // Example 21-19: Vertical Bar Meaning Such That
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">{</mo><mi>x</mi>
        <mo lspace="0.22em" rspace="0.22em" stretchy="false">|</mo><mi>|</mi><mi>x</mi><mi>|</mi><mo>&lt;</mo>
        <mn>10</mn><mo fence="true" form="postfix" stretchy="false">}</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠭⠀⠳⠀⠳⠭⠳⠀⠐⠅⠀⠼⠂⠴⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_21_22() -> Result<()> {
    // Example 21-22: Arrows Compounded Vertically
    let expr = r#"<math><mo>⇄</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠒⠒⠕⠫⠪⠒⠒")?;
    return Ok(());
}

#[test]
fn ex_21_23() -> Result<()> {
    // Example 21-23: Bar Under Union Symbol is a Comparison Sign
    let expr = r#"<math><mrow><munder accentunder="true">
        <mo form="prefix" stretchy="false" lspace="0em" rspace="0em">∪</mo>
        <mo stretchy="true">_</mo></munder></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠬⠱")?;
    return Ok(());
}

#[test]
fn ex_21_24() -> Result<()> {
    // Example 21-24: Dot Within Inclusion Sign
    let expr = r#"<math><mo>⪽</mo></math>"#;
    test_braille("Nemeth", expr, "⠡⠈⠸⠐⠅⠻")?;
    return Ok(());
}

#[test]
fn ex_21_25() -> Result<()> {
    // Example 21-25: Square as Comparison Sign
    let expr = r#"<math><mi>x</mi><mo>□</mo><mi>y</mi></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠫⠲⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_21_26() -> Result<()> {
    // Example 21-26: Equals sign
    let expr = r#"<math><mrow><mi>x</mi><mo>=</mo><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠨⠅⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_21_27() -> Result<()> {
    // Example 21-27: Equals Sign in a Modifier
    let expr = r#"<math><mrow><mrow><munderover><mo movablelimits="false">∑</mo><mrow><mi>n</mi><mo>=</mo>
        <mn>0</mn></mrow><mi>∞</mi></munderover></mrow><msub><mi>a</mi><mi>n</mi></msub></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠠⠎⠩⠝⠀⠨⠅⠀⠼⠴⠣⠠⠿⠻⠁⠰⠝")?;
    return Ok(());
}

#[test]
fn ex_21_28() -> Result<()> {
    // Example 21-28: Equals Signs
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>a</mi>
        <mo separator="true">,</mo><mi>b</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>c</mi><mo separator="true">,</mo><mi>d</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠁⠠⠀⠃⠾⠀⠨⠅⠀⠷⠉⠠⠀⠙⠾")?;
    return Ok(());
}

#[test]
fn ex_21_29() -> Result<()> {
    // Example 21-29: Greater Than Sign
    let expr = r#"<math><mrow><mi>x</mi><mo>&gt;</mo><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠨⠂⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_21_30() -> Result<()> {
    // Example 21-30: Inclusion
    let expr = r#"<math><mrow><mi>X</mi><mo>⊂</mo><mi>Y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠭⠀⠸⠐⠅⠀⠠⠽")?;
    return Ok(());
}

#[test]
fn ex_21_31() -> Result<()> {
    // Example 21-31: Inclusion in Modifier
    let expr = r#"<math><mrow><mrow>
        <munder><mo movablelimits="false">⋃</mo><mrow><mi>A</mi><mo>⊂</mo><mi>F</mi></mrow></munder></mrow>
        <mi>A</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠬⠩⠠⠁⠀⠸⠐⠅⠀⠠⠋⠻⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_21_32() -> Result<()> {
    // Example 21-32: Less Than in Modifier
    let expr = r#"<math><mrow><mrow>
        <munder><mo movablelimits="false">∑</mo><mrow><mi>i</mi><mo>&lt;</mo><mi>j</mi></mrow></munder></mrow>
        <msub><mi>a</mi><mrow><mi>i</mi><mi>j</mi></mrow></msub></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠠⠎⠩⠊⠀⠐⠅⠀⠚⠻⠁⠰⠊⠚")?;
    return Ok(());
}

#[test]
fn ex_21_33() -> Result<()> {
    // Example 21-33: Reverse Membership
    let expr = r#"<math><mrow><mi>A</mi><mo>∋</mo><mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠀⠈⠢⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_21_34() -> Result<()> {
    // Example 21-34: Ratio and Proportion
    let expr = r#"<math><mn>1</mn><mo>:</mo><mn>2</mn><mo>∷</mo><mn>3</mn><mo>:</mo><mn>6</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠀⠐⠂⠀⠼⠆⠀⠰⠆⠀⠼⠒⠀⠐⠂⠀⠼⠖")?;
    return Ok(());
}

#[test]
fn ex_21_35() -> Result<()> {
    // Example 21-35: Ratio and Proportion
    let expr = r#"<math><mi>a</mi><mo>+</mo><mi>b</mi><mo>:</mo><mi>b</mi><mo>∷</mo><mi>c</mi><mo>+</mo><mi>d</mi>
        <mo>:</mo><mi>d</mi></math>"#;
    test_braille("Nemeth", expr, "⠁⠬⠃⠀⠐⠂⠀⠃⠀⠰⠆⠀⠉⠬⠙⠀⠐⠂⠀⠙")?;
    return Ok(());
}

#[test]
fn ex_21_36() -> Result<()> {
    // Example 21-36: Variation
    let expr = r#"<math><mrow><mi>x</mi><mo>∝</mo><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠸⠿⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_21_37() -> Result<()> {
    // Example 21-37: Such That and Less Than
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">{</mo><mtext>all </mtext><mi>x</mi>
        <mo lspace="0.22em" rspace="0.22em" stretchy="false">|</mo><mtext>each </mtext><mi>x</mi><mo>&lt;</mo><mn>6</mn>
        <mo fence="true" form="postfix" stretchy="false">}</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠁⠇⠇⠀⠭⠀⠳⠀⠑⠁⠉⠓⠀⠭⠀⠐⠅⠀⠼⠖⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_21_38() -> Result<()> {
    // Example 21-38: Such That; Less Than or Equal To
    let expr = r#"<math><mrow><mtext>The unit interval</mtext><mo>=</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">{</mo><mi>x</mi>
        <mo lspace="0.22em" rspace="0.22em" stretchy="false">|</mo><mn>0</mn><mo>≤</mo><mi>x</mi><mo>≤</mo><mn>1</mn>
        <mo fence="true" form="postfix" stretchy="false">}</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠞⠓⠑⠀⠥⠝⠊⠞⠀⠊⠝⠞⠑⠗⠧⠁⠇⠀⠨⠅⠀⠨⠷⠭⠀⠳⠀⠼⠴⠀⠐⠅⠱⠀⠭⠀⠐⠅⠱⠀⠼⠂⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_21_40() -> Result<()> {
    // Example 21-40: Less Than, Equal to, Greater Than
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mo>&lt;</mo>
        <mo separator="true">,</mo><mo>=</mo><mo separator="true">,</mo><mo>&gt;</mo>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠐⠅⠠⠀⠨⠅⠠⠀⠨⠂⠾")?;
    return Ok(());
}

#[test]
fn ex_21_41() -> Result<()> {
    // Example 21-41: Equals Sign in Modifiers
    let expr = r#"<math><mrow><msubsup><mo movablelimits="false">∫</mo><mrow><mi>x</mi><mo>=</mo><mi>a</mi></mrow>
        <mrow><mi>x</mi><mo>=</mo><mi>b</mi></mrow></msubsup><mi>f</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mspace width="0.1667em"></mspace><mi>d</mi>
        <mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠮⠰⠭⠀⠰⠨⠅⠀⠁⠘⠭⠀⠘⠨⠅⠀⠃⠐⠋⠷⠭⠾⠙⠭")?;
    return Ok(());
}

#[test]
fn ex_22_1() -> Result<()> {
    // Example 22-1: Boldface Two-way Vertical Arrow
    let expr = r#"<math><mo mathvariant="bold">↕</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠣⠸⠪⠒⠒⠕")?;
    return Ok(());
}

#[test]
fn ex_22_4() -> Result<()> {
    // Example 22-4: Contracted Right-pointing Arrow
    let expr = r#"<math><mo>→</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠕")?;
    return Ok(());
}

#[test]
fn ex_22_6() -> Result<()> {
    // Example 22-6: Left-pointing Arrow
    let expr = r#"<math><mo>←</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠒⠒")?;
    return Ok(());
}

#[test]
fn ex_22_7() -> Result<()> {
    // Example 22-7: Two-way Horizontal Arrow
    let expr = r#"<math><mo>↔</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠒⠒⠕")?;
    return Ok(());
}

#[test]
fn ex_22_8() -> Result<()> {
    // Example 22-8: Arrow Pointing Up
    let expr = r#"<math><mo>↑</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠣⠒⠒⠕")?;
    return Ok(());
}

#[test]
fn ex_22_9() -> Result<()> {
    // Example 22-9: Arrow Pointing Down
    let expr = r#"<math><mo>↓</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠩⠒⠒⠕")?;
    return Ok(());
}

#[test]
fn ex_22_10() -> Result<()> {
    // Example 22-10: Vertical Two-way Arrow
    let expr = r#"<math><mo>↕</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠣⠪⠒⠒⠕")?;
    return Ok(());
}

#[test]
fn ex_22_11() -> Result<()> {
    // Example 22-11: Arrow Pointing Up to the Northeast
    let expr = r#"<math><mo>↗</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠘⠒⠒⠕")?;
    return Ok(());
}

#[test]
fn ex_22_12() -> Result<()> {
    // Example 22-12: Arrow Pointing Up to the Northwest
    let expr = r#"<math><mo>↖</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠘⠪⠒⠒")?;
    return Ok(());
}

#[test]
fn ex_22_13() -> Result<()> {
    // Example 22-13: Arrow Pointing Down to the Southeast
    let expr = r#"<math><mo>↘</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠰⠒⠒⠕")?;
    return Ok(());
}

#[test]
fn ex_22_14() -> Result<()> {
    // Example 22-14: Arrow Pointing Down to the Southwest
    let expr = r#"<math><mo>↙</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠰⠪⠒⠒")?;
    return Ok(());
}

#[test]
fn ex_22_15() -> Result<()> {
    // Example 22-15: Two-way Arrow Pointing Northwest-Southeast
    let expr = r#"<math><mo>⤡</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠘⠪⠒⠒⠕")?;
    return Ok(());
}

#[test]
fn ex_22_16() -> Result<()> {
    // Example 22-16: Two-way Arrow Pointing Southwest-Northeast
    let expr = r#"<math><mo>⤢</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠰⠪⠒⠒⠕")?;
    return Ok(());
}

#[test]
fn ex_22_17() -> Result<()> {
    // Example 22-17: Counterclockwise Arrow
    let expr = r#"<math><mo>↺</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠢⠔⠕")?;
    return Ok(());
}

#[test]
fn ex_22_18() -> Result<()> {
    // Example 22-18: Clockwise Arrow
    let expr = r#"<math><mo>↻</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠢⠔")?;
    return Ok(());
}

#[test]
fn ex_22_19() -> Result<()> {
    // Example 22-19: Right-pointing Spear
    let expr = r#"<math><mo>⇒</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠶⠶⠕")?;
    return Ok(());
}

#[test]
fn ex_22_20() -> Result<()> {
    // Example 22-20: Left-pointing Spear
    let expr = r#"<math><mo>⇐</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠶⠶")?;
    return Ok(());
}

#[test]
fn ex_22_21() -> Result<()> {
    // Example 22-21: Two-way Horizontal Spear
    let expr = r#"<math><mo>⇔</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠶⠶⠕")?;
    return Ok(());
}

#[test]
fn ex_22_22() -> Result<()> {
    // Example 22-22: Short Right-pointing Arrow
    let expr = r#"<math><mo>￫</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠒⠕")?;
    return Ok(());
}

#[test]
fn ex_22_23() -> Result<()> {
    // Example 22-23: Short Left-pointing Arrow
    let expr = r#"<math><mo>￩</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠒")?;
    return Ok(());
}

#[test]
fn ex_22_25() -> Result<()> {
    // Example 22-25: Long Right-pointing Arrow
    let expr = r#"<math><mo>⟶</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠒⠒⠒⠕")?;
    return Ok(());
}

#[test]
fn ex_22_26() -> Result<()> {
    // Example 22-26: Long Left-pointing Arrow
    let expr = r#"<math><mo>⟵</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠒⠒⠒")?;
    return Ok(());
}

#[test]
fn ex_22_27() -> Result<()> {
    // Example 22-27: Long Horizontal Two-way Arrow
    let expr = r#"<math><mo>⟷</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠒⠒⠒⠕")?;
    return Ok(());
}

#[test]
fn ex_22_28() -> Result<()> {
    // Example 22-28: Boldface Right-pointing Arrow
    let expr = r#"<math><mo mathvariant="bold">→</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠸⠒⠒⠕")?;
    return Ok(());
}

#[test]
fn ex_22_29() -> Result<()> {
    // Example 22-29: Boldface Left-pointing Arrow
    let expr = r#"<math><mo mathvariant="bold">←</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠸⠪⠒⠒")?;
    return Ok(());
}

#[test]
fn ex_22_30() -> Result<()> {
    // Example 22-30: Boldface Horizontal Two-way Arrow
    let expr = r#"<math><mo mathvariant="bold">↔</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠸⠪⠒⠒⠕")?;
    return Ok(());
}

#[test]
fn ex_22_37() -> Result<()> {
    // Example 22-37: Right-pointing Arrow with Straight Arrowhead
    let expr = r#"<math><mo>⟞</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠒⠒⠳")?;
    return Ok(());
}

#[test]
fn ex_22_38() -> Result<()> {
    // Example 22-38: Left-pointing Arrow with Straight Arrowhead
    let expr = r#"<math><mo>⟝</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠳⠒⠒")?;
    return Ok(());
}

#[test]
fn ex_22_40() -> Result<()> {
    // Example 22-40: Arrow with Left Upper Barb
    let expr = r#"<math><mo>↼</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠈⠪⠒⠒")?;
    return Ok(());
}

#[test]
fn ex_22_41() -> Result<()> {
    // Example 22-41: Arrow with Left Lower Barb
    let expr = r#"<math><mo>↽</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠠⠪⠒⠒")?;
    return Ok(());
}

#[test]
fn ex_22_42() -> Result<()> {
    // Example 22-42: Arrow with Right Upper Barb
    let expr = r#"<math><mo>⇀</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠒⠒⠈⠕")?;
    return Ok(());
}

#[test]
fn ex_22_43() -> Result<()> {
    // Example 22-43: Arrow with Right Lower Barb
    let expr = r#"<math><mo>⇁</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠒⠒⠠⠕")?;
    return Ok(());
}

#[test]
fn ex_22_44() -> Result<()> {
    // Example 22-44: Two-Way Arrow with Upper Barbs Only
    let expr = r#"<math><mo>⥎</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠈⠪⠒⠒⠈⠕")?;
    return Ok(());
}

#[test]
fn ex_22_45() -> Result<()> {
    // Example 22-45: Two-Way Arrow with Lower Barbs Only
    let expr = r#"<math><mo>⥐</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠠⠪⠒⠒⠠⠕")?;
    return Ok(());
}

#[test]
fn ex_22_46() -> Result<()> {
    // Example 22-46: Arrow with Left Upper and Right Lower Barbs
    let expr = r#"<math><mo>⥊</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠈⠪⠒⠒⠠⠕")?;
    return Ok(());
}

#[test]
fn ex_22_47() -> Result<()> {
    // Example 22-47: Arrow with Left Lower and Right Upper Barbs
    let expr = r#"<math><mo>⥋</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠠⠪⠒⠒⠈⠕")?;
    return Ok(());
}

#[test]
fn ex_23_1() -> Result<()> {
    // Example 23-1: Angstrom
    let expr = r#"<math><mrow><mn>1</mn><mi>/</mi><mn>10,000</mn><mtext> </mtext><mi>μ</mi><mo>=</mo><mn>1</mn>
        <mspace width="0.1667em"></mspace><mtext>Å</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠂⠴⠠⠴⠴⠴⠀⠨⠍⠀⠨⠅⠀⠼⠂⠀⠈⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_23_2() -> Result<()> {
    // Example 23-2: At Symbol
    let expr = r#"<math><mo>@</mo><mn>27</mn><mi>¢</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠁⠀⠼⠆⠶⠈⠉")?;
    return Ok(());
}

#[test]
fn ex_23_3() -> Result<()> {
    // Example 23-3: Caret
    let expr = r#"<math><mn>.35</mn><mo>‸</mo><mn>73</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠒⠢⠸⠣⠶⠒")?;
    return Ok(());
}

#[test]
fn ex_23_4() -> Result<()> {
    // Example 23-4: Crossed R
    let expr = r#"<math><mrow><mtext>℞</mtext><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <msub><mi>P</mi><mn>1</mn></msub><msub><mi>P</mi><mn>2</mn></msub><mo separator="true">,</mo>
        <msub><mi>P</mi><mn>3</mn></msub><msub><mi>P</mi><mn>4</mn></msub>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠠⠗⠷⠠⠏⠂⠠⠏⠆⠠⠀⠠⠏⠒⠠⠏⠲⠾")?;
    return Ok(());
}

#[test]
fn ex_23_5() -> Result<()> {
    // Example 23-5: Crossed Lambda
    let expr = r#"<math><mrow><mtext>ƛ</mtext><mo>=</mo>
        <mfrac><mi>λ</mi><mrow><mn>2</mn><mi>π</mi></mrow></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠨⠇⠀⠨⠅⠀⠹⠨⠇⠌⠆⠨⠏⠼")?;
    return Ok(());
}

#[test]
fn ex_23_6() -> Result<()> {
    // Example 23-6: Del Symbols
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">∇</mo><mi>u</mi><mo>+</mo>
        <mo form="prefix" stretchy="false">∇</mo><mi>v</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠫⠥⠬⠨⠫⠧")?;
    return Ok(());
}

#[test]
fn ex_23_8() -> Result<()> {
    // Example 23-8: Empty Set
    let expr = r#"<math><mrow><mi>A</mi><mo>∪</mo><mi>∅</mi><mo>=</mo><mi>A</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠨⠬⠸⠴⠀⠨⠅⠀⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_23_9() -> Result<()> {
    // Example 23-9: Facing Braces Indicating Empty Set
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">{</mo><mtext>even integers</mtext>
        <mo fence="true" form="postfix" stretchy="false">}</mo></mrow><mo>∩</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">{</mo><mtext>odd integers</mtext>
        <mo fence="true" form="postfix" stretchy="false">}</mo></mrow><mo>=</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">{</mo><mspace width="0.2778em"></mspace>
        <mo fence="true" form="postfix" stretchy="false">}</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠑⠧⠑⠝⠀⠊⠝⠞⠑⠛⠑⠗⠎⠨⠾⠨⠩⠨⠷⠕⠙⠙⠀⠊⠝⠞⠑⠛⠑⠗⠎⠨⠾⠀⠨⠅⠀⠨⠷⠀⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_23_10() -> Result<()> {
    // Example 23-10: End of Proof Indicated by a Solid Rectangle
    let expr = r#"<math><mrow><mi>a</mi><mi>b</mi><mo>=</mo><mi>a</mi><mi>c</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠃⠀⠨⠅⠀⠁⠉")?;
    return Ok(());
}

#[test]
fn ex_23_10_2() -> Result<()> {
    // Example 23-10: End of Proof Indicated by a Solid Rectangle (part 2)
    let expr = r#"<math><mrow><mi>a</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>b</mi><mo>−</mo>
        <mi>c</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo><mn>0.</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠷⠃⠤⠉⠾⠀⠨⠅⠀⠼⠴⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_23_10_1() -> Result<()> {
    // Example 23-10: End of Proof Indicated by a Solid Rectangle (part 1)
    let expr = r#"<math><mrow><mi>a</mi><mo>≠</mo><mn>0</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠀⠌⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_23_10_3() -> Result<()> {
    // Example 23-10: End of Proof Indicated by a Solid Rectangle (part 3)
    let expr = r#"<math><mrow><mi>b</mi><mo>−</mo><mi>c</mi><mo>=</mo><mn>0</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠃⠤⠉⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_23_11() -> Result<()> {
    // Example 23-11: Factorial
    let expr = r#"<math><mrow><mi>n</mi><mo form="postfix" stretchy="false">!</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠝⠯")?;
    return Ok(());
}

#[test]
fn ex_23_12() -> Result<()> {
    // Example 23-12: Factorial
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>n</mi><mo>−</mo><mi>k</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mo form="postfix" stretchy="false">!</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠝⠤⠅⠾⠯")?;
    return Ok(());
}

#[test]
fn ex_23_13() -> Result<()> {
    // Example 23-13: Degree Symbol
    let expr = r#"<math><mrow><msup><mn>90</mn><mo>∘</mo></msup><mo>+</mo><msup><mn>90</mn><mo>∘</mo></msup><mo>=</mo>
        <msup><mn>180</mn><mo>∘</mo></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠴⠘⠨⠡⠐⠬⠔⠴⠘⠨⠡⠀⠨⠅⠀⠼⠂⠦⠴⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_23_15() -> Result<()> {
    // Example 23-15: Infinity Symbol in a Modifier
    let expr = r#"<math><mrow><msubsup><mo movablelimits="false">∫</mo><mn>0</mn><mi>∞</mi></msubsup><mi>f</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mspace width="0.1667em"></mspace><mi>d</mi>
        <mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠮⠰⠴⠘⠠⠿⠐⠋⠷⠭⠾⠙⠭")?;
    return Ok(());
}

#[test]
fn ex_23_16() -> Result<()> {
    // Example 23-16: Integral with Subscript and Superscript
    let expr = r#"<math><mrow><msubsup><mo movablelimits="false">∫</mo><mi>a</mi><mi>b</mi></msubsup><mi>f</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mspace width="0.1667em"></mspace><mi>d</mi>
        <mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠮⠰⠁⠘⠃⠐⠋⠷⠭⠾⠙⠭")?;
    return Ok(());
}

#[test]
fn ex_23_17() -> Result<()> {
    // Example 23-17: Integral with Modifiers Above and Below
    let expr = r#"<math><mrow><mrow><munderover><mo movablelimits="false">∫</mo><mn>0</mn><mi>∞</mi></munderover></mrow>
        <mi>f</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mspace width="0.1667em"></mspace><mi>d</mi>
        <mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠮⠩⠴⠣⠠⠿⠻⠋⠷⠭⠾⠙⠭")?;
    return Ok(());
}

#[test]
fn ex_23_18() -> Result<()> {
    // Example 23-18: Integral with Modifier Bar Above
    let expr = r#"<math><msubsup><mover><mo>∫</mo><mo>¯</mo></mover><mi>a</mi><mi>b</mi></msubsup><mi>f</mi><mo>(</mo>
        <mi>x</mi><mo>)</mo><mi>d</mi><mi>x</mi><mo>=</mo><mn>0</mn></math>"#;
    test_braille("Nemeth", expr, "⠣⠮⠰⠁⠘⠃⠐⠋⠷⠭⠾⠙⠭⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_23_19() -> Result<()> {
    // Example 23-19: Integral with Modifier Bar Below
    let expr = r#"<math><msubsup><munder><mo>∫</mo><mo>_</mo></munder><mi>a</mi><mi>b</mi></msubsup><mi>f</mi><mo>(</mo>
        <mi>x</mi><mo>)</mo><mi>d</mi><mi>x</mi><mo>=</mo><mn>0</mn></math>"#;
    test_braille("Nemeth", expr, "⠩⠮⠰⠁⠘⠃⠐⠋⠷⠭⠾⠙⠭⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_23_20() -> Result<()> {
    // Example 23-20: Integral with Modifier Below and Above
    let expr = r#"<math><mrow><mrow><munderover><mo movablelimits="false">∫</mo><mrow><mi>x</mi><mo>=</mo>
        <mi>a</mi></mrow><mrow><mi>x</mi><mo>=</mo><mi>b</mi></mrow></munderover></mrow><mi>f</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>t</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mspace width="0.1667em"></mspace><mi>d</mi>
        <mi>t</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠮⠩⠭⠀⠨⠅⠀⠁⠣⠭⠀⠨⠅⠀⠃⠻⠋⠷⠞⠾⠙⠞")?;
    return Ok(());
}

#[test]
fn ex_23_21() -> Result<()> {
    // Example 23-21: Double Integral Symbol with Modifier Below
    let expr = r#"<math><mrow><mrow><munder><mo movablelimits="false">∬</mo><mi>R</mi></munder></mrow><mi>f</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mo separator="true">,</mo><mi>y</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mspace width="0.1667em"></mspace><mi>d</mi>
        <mi>A</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠮⠮⠩⠠⠗⠻⠋⠷⠭⠠⠀⠽⠾⠙⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_23_22() -> Result<()> {
    // Example 23-22: Triple Integral Symbol with Modifier Below
    let expr = r#"<math><mrow><mrow><munder><mo movablelimits="false">∭</mo><mi>R</mi></munder></mrow><mi>f</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mo separator="true">,</mo><mi>y</mi>
        <mo separator="true">,</mo><mi>z</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mspace width="0.1667em"></mspace><mi>d</mi><mi>V</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠮⠮⠮⠩⠠⠗⠻⠋⠷⠭⠠⠀⠽⠠⠀⠵⠾⠙⠠⠧")?;
    return Ok(());
}

#[test]
fn ex_23_23() -> Result<()> {
    // Example 23-23: Cent Symbol
    let expr = r#"<math><mn>10</mn><mi>¢</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠈⠉")?;
    return Ok(());
}

#[test]
fn ex_23_24() -> Result<()> {
    // Example 23-24: Cent Symbol with a Letter
    let expr = r#"<math><mi>x</mi><mi>¢</mi></math>"#;
    test_braille("Nemeth", expr, "⠭⠈⠉")?;
    return Ok(());
}

#[test]
fn ex_23_25() -> Result<()> {
    // Example 23-25: Dollar Symbol
    let expr = r#"<math><mrow><mi>$</mi><mn>2.98</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠆⠨⠔⠦")?;
    return Ok(());
}

#[test]
fn ex_23_26() -> Result<()> {
    // Example 23-26: Dollar Symbol with a Letter
    let expr = r#"<math><mrow><mi>$</mi><mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠭")?;
    return Ok(());
}

#[test]
fn ex_23_27() -> Result<()> {
    // Example 23-27: Pounds Sterling Symbol
    let expr = r#"<math><mrow><mi>£</mi><mn>5</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠇⠢")?;
    return Ok(());
}

#[test]
fn ex_23_28() -> Result<()> {
    // Example 23-28: Pounds Sterling Symbol with a Letter
    let expr = r#"<math><mrow><mi>£</mi><mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠇⠭")?;
    return Ok(());
}

#[test]
fn ex_23_29() -> Result<()> {
    // Example 23-29: Euro Symbol
    let expr = r#"<math><mrow><mi>€</mi><mn>3</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠑⠒")?;
    return Ok(());
}

#[test]
fn ex_23_30() -> Result<()> {
    // Example 23-30: Partial Derivative
    let expr = r#"<math><mrow><mfrac><mi>∂</mi><mrow><mi>∂</mi><mi>x</mi></mrow></mfrac><mi>f</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mo separator="true">,</mo><mi>y</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠈⠙⠌⠈⠙⠭⠼⠋⠷⠭⠠⠀⠽⠾")?;
    return Ok(());
}

#[test]
fn ex_23_31() -> Result<()> {
    // Example 23-31: Percent Symbol
    let expr = r#"<math><mrow><mn>7</mn><mi>%</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠶⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_23_33() -> Result<()> {
    // Example 23-33: Per Mille Symbol
    let expr = r#"<math><mn>10</mn><mo>‰</mo></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠈⠴⠴")?;
    return Ok(());
}

#[test]
fn ex_23_35() -> Result<()> {
    // Example 23-35: Double Prime
    let expr = r#"<math><msup><mi>x</mi><mo lspace="0em" rspace="0em">″</mo></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_23_36() -> Result<()> {
    // Example 23-36: Triple Prime
    let expr = r#"<math><msup><mi>x</mi><mo lspace="0em" rspace="0em">‴</mo></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_23_38() -> Result<()> {
    // Example 23-38: Prime with Subscript
    let expr = r#"<math><msubsup><mi>x</mi><mi>i</mi><mo lspace="0em" rspace="0em">′</mo></msubsup></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠰⠊")?;
    return Ok(());
}

#[test]
fn ex_23_39() -> Result<()> {
    // Example 23-39: Prime with Subscript
    let expr = r#"<math><msubsup><mi>x</mi><mn>1</mn><mo lspace="0em" rspace="0em">′</mo></msubsup></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠂")?;
    return Ok(());
}

#[test]
fn ex_23_40() -> Result<()> {
    // Example 23-40: Parentheses with Prime
    let expr = r#"<math><mrow><msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>u</mi><mo>+</mo>
        <mi>v</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mo lspace="0em" rspace="0em">′</mo></msup><mo>=</mo><msup><mi>u</mi><mo lspace="0em" rspace="0em">′</mo></msup>
        <mo>+</mo><msup><mi>v</mi><mo lspace="0em" rspace="0em">′</mo></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠥⠬⠧⠾⠄⠀⠨⠅⠀⠥⠄⠬⠧⠄")?;
    return Ok(());
}

#[test]
fn ex_23_42() -> Result<()> {
    // Example 23-42: Prime/Double Prime Meaning Feet and Inches
    let expr = r#"<math><mrow><msup><mn>5</mn><mo lspace="0em" rspace="0em">′</mo></msup>
        <msup><mn>8</mn><mo lspace="0em" rspace="0em">″</mo></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠄⠦⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_23_43() -> Result<()> {
    // Example 23-43: Prime Used for Minutes and Seconds
    let expr = r#"<math><mrow><msup><mn>20</mn><mo>∘</mo></msup>
        <msup><mn>30</mn><mo lspace="0em" rspace="0em">′</mo></msup>
        <msup><mn>10</mn><mo lspace="0em" rspace="0em">″</mo></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠴⠘⠨⠡⠐⠒⠴⠄⠂⠴⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_23_44() -> Result<()> {
    // Example 23-44: Quantifier with x
    let expr = r#"<math><mrow><mi>∃</mi><mi>x</mi><mo separator="true">,</mo><mi>x</mi><mo>&lt;</mo>
        <mfrac><mn>1</mn><mi>n</mi></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠿⠭⠠⠀⠭⠀⠐⠅⠀⠹⠂⠌⠝⠼")?;
    return Ok(());
}

#[test]
fn ex_23_45() -> Result<()> {
    // Example 23-45: Quantifier; Uniquely One
    let expr = r#"<math><mrow><mi>∃</mi><msub><mi>|</mi><mi>x</mi></msub>
        <mo lspace="0.22em" rspace="0.22em" stretchy="false">|</mo><mi>x</mi><mo>=</mo>
        <mo form="prefix" stretchy="false">−</mo><mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠿⠳⠰⠭⠀⠳⠀⠭⠀⠨⠅⠀⠤⠭")?;
    return Ok(());
}

#[test]
fn ex_23_46() -> Result<()> {
    // Example 23-46: Quantifier; For All
    let expr = r#"<math><mrow><mi>∀</mi><mi>x</mi><mo>∈</mo><mi>A</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠯⠭⠀⠈⠑⠀⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_23_47() -> Result<()> {
    // Example 23-47: Quantifiers with Subscripts; For All
    let expr = r#"<math><mrow><msub><mi>∀</mi><mi>x</mi></msub><msub><mi>∀</mi><mi>y</mi></msub><mtext> </mtext>
        <mo>−</mo><mfrac><mrow><mi>y</mi><mo>−</mo><mi>x</mi></mrow><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow></mfrac>
        <mo>=</mo>
        <mfrac><mrow><mi>x</mi><mo>−</mo><mi>y</mi></mrow><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow></mfrac></mrow>
        </math>"#;
    test_braille("Nemeth", expr, "⠈⠯⠰⠭⠐⠈⠯⠰⠽⠐⠤⠹⠽⠤⠭⠌⠭⠬⠽⠼⠀⠨⠅⠀⠹⠭⠤⠽⠌⠭⠬⠽⠼")?;
    return Ok(());
}

#[test]
#[ignore = "the braille has no English-letter indicator after the double-struck indicator, but 7.2.1 and 7-2 have one (question for the technical committee)"]
fn ex_23_48() -> Result<()> {
    // Example 23-48: Exclamation Point: "there exists uniquely one"
    let expr = r#"<math><mrow><mi>∃</mi><mo form="postfix" stretchy="false">!</mo><mspace width="0.1667em"></mspace>
        <mi>n</mi><mo>∈</mo><mi>ℕ</mi><mtext> </mtext><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mi>n</mi><mo>−</mo><mn>2</mn><mo>=</mo><mn>4</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠿⠳⠝⠀⠈⠑⠀⠠⠸⠠⠝⠀⠷⠝⠤⠆⠀⠨⠅⠀⠼⠲⠾")?;
    return Ok(());
}

#[test]
fn ex_23_49() -> Result<()> {
    // Example 23-49: Since
    let expr = r#"<math><mrow><mo>∵</mo><mi>A</mi><mi>B</mi><mo>=</mo><mi>A</mi><mi>C</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠌⠀⠠⠁⠠⠃⠀⠨⠅⠀⠠⠁⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_23_50() -> Result<()> {
    // Example 23-50: Therefore
    let expr = r#"<math><mrow><mo>∴</mo><mi>A</mi><mi>B</mi><mo>=</mo><mi>A</mi><mi>C</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠡⠀⠠⠁⠠⠃⠀⠨⠅⠀⠠⠁⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_23_56() -> Result<()> {
    // Example 23-56: Vertical Bar Used for Operation Symbol
    let expr = r#"<math><mrow><mi>a</mi><mi>|</mi><mi>b</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠳⠃")?;
    return Ok(());
}

#[test]
fn ex_23_57() -> Result<()> {
    // Example 23-57: Used in Conditional Probability Function
    let expr = r#"<math><mrow><mi>P</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mtext>purple</mtext><mi>|</mi><mtext>yellow</mtext>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠷⠏⠥⠗⠏⠇⠑⠳⠽⠑⠇⠇⠕⠺⠾")?;
    return Ok(());
}

#[test]
fn ex_24_1() -> Result<()> {
    // Example 24-1: Letter Followed by a Number on the Baseline
    let expr = r#"<math><mrow><mi>x</mi><mn>5</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠐⠢")?;
    return Ok(());
}

#[test]
fn ex_24_2() -> Result<()> {
    // Example 24-2: Letter Followed by Decimal Number on Baseline
    let expr = r#"<math><mrow><mi>x</mi><mn>.6</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠐⠨⠖")?;
    return Ok(());
}

#[test]
fn ex_24_3() -> Result<()> {
    // Example 24-3: Sigma Followed by a Number on the Baseline
    let expr = r#"<math><mrow><mrow><mi mathvariant="normal">Σ</mi><mspace></mspace></mrow><mn>2</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠠⠎⠐⠆")?;
    return Ok(());
}

#[test]
fn ex_24_4() -> Result<()> {
    // Example 24-4: Letter as a Numeral
    let expr = r#"<math><mn>t1e4</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠞⠂⠑⠲")?;
    return Ok(());
}

#[test]
fn ex_24_5() -> Result<()> {
    // Example 24-5: Numeric Subscript Followed by Baseline Number
    let expr = r#"<math><mrow><msub><mi>c</mi><mn>0</mn></msub><msup><mn>10</mn><mn>2</mn></msup><mo>+</mo>
        <msub><mi>c</mi><mn>1</mn></msub><mn>10</mn><mo>+</mo><msub><mi>c</mi><mn>2</mn></msub></mrow></math>"#;
    test_braille("Nemeth", expr, "⠉⠴⠐⠂⠴⠘⠆⠐⠬⠉⠂⠐⠂⠴⠬⠉⠆")?;
    return Ok(());
}

#[test]
fn ex_24_6() -> Result<()> {
    // Example 24-6: Numeric Subscript Followed by Baseline Number
    let expr = r#"<math><mrow><mn>2</mn><msub><mi>n</mi><mn>1</mn></msub><msup><mn>5</mn>
        <mrow><mo form="prefix" stretchy="false" lspace="0em" rspace="0em">−</mo><mn>3</mn><mi>/</mi>
        <mn>2</mn></mrow></msup><mo>−</mo><msub><mi>n</mi><mn>2</mn></msub><msup><mn>5</mn>
        <mrow><mo form="prefix" stretchy="false" lspace="0em" rspace="0em">−</mo><mn>1</mn><mi>/</mi>
        <mn>2</mn></mrow></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠝⠂⠐⠢⠘⠤⠒⠸⠌⠆⠐⠤⠝⠆⠐⠢⠘⠤⠂⠸⠌⠆")?;
    return Ok(());
}

#[test]
fn ex_24_10() -> Result<()> {
    // Example 24-10: Fraction Line Followed by Minus Sign
    let expr = r#"<math><mfrac><mn>4</mn><mrow><mo form="prefix" stretchy="false" lspace="0em" rspace="0em">−</mo>
        <mn>2</mn></mrow></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠲⠌⠤⠆⠼")?;
    return Ok(());
}

#[test]
fn ex_24_11() -> Result<()> {
    // Example 24-11: Less Than Followed by Equals Sign
    let expr = r#"<math><mi>D</mi><mn>2</mn><mo>&lt;</mo><mo>=</mo><mn>5</mn></math>"#;
    test_braille("Nemeth", expr, "⠠⠙⠐⠆⠀⠐⠅⠐⠨⠅⠀⠼⠢")?;
    return Ok(());
}

#[test]
fn ex_24_12() -> Result<()> {
    // Example 24-12: Decimal Point Followed by a Letter
    let expr = r#"<math><mrow><mn>0.</mn><msub><mi>a</mi><mn>1</mn></msub><msub><mi>a</mi><mn>2</mn></msub>
        <mi>…</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠴⠨⠐⠁⠂⠁⠆⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_24_13() -> Result<()> {
    // Example 24-13: Decimal Point Followed by a Greek Letter
    let expr = r#"<math><mrow><mn>0.</mn><msub><mi>α</mi><mn>1</mn></msub><msub><mi>α</mi><mn>2</mn></msub>
        <mi>…</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠴⠨⠐⠨⠁⠂⠨⠁⠆⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_24_14() -> Result<()> {
    // Example 24-14: Decimal Point Followed by Question Mark
    let expr = r#"<math><mrow><mfrac><mn>1</mn><mn>3</mn></mfrac><mo>=</mo><mi>.</mi>
        <mo form="postfix" stretchy="false">?</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠒⠼⠀⠨⠅⠀⠨⠐⠿")?;
    return Ok(());
}

#[test]
fn ex_24_15() -> Result<()> {
    // Example 24-15: Decimal Point Followed by a Plus Sign
    let expr = r#"<math><mrow><mn>3.</mn><mo>+</mo><mn>.4</mn><mo>=</mo><mn>3.4</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠐⠬⠨⠲⠀⠨⠅⠀⠼⠒⠨⠲")?;
    return Ok(());
}

#[test]
fn ex_24_16() -> Result<()> {
    // Example 24-16: Decimal Point Followed by a Parenthesis
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>3.</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠒⠨⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_24_17() -> Result<()> {
    // Example 24-17: Decimal Point Followed by a Fraction Line
    let expr = r#"<math><mfrac><mn>1.</mn><mn>2.</mn></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠨⠐⠌⠆⠨⠐⠼")?;
    return Ok(());
}

#[test]
fn ex_24_20() -> Result<()> {
    // Example 24-20: Adjacent Double Vertical Bars
    let expr = r#"<math><mrow><mi>‖</mi><mi>x</mi><mi>‖</mi><mi>‖</mi><mi>y</mi><mi>‖</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠳⠳⠭⠳⠳⠐⠳⠳⠽⠳⠳")?;
    return Ok(());
}

#[test]
fn ex_24_21() -> Result<()> {
    // Example 24-21: Vertical Bars of Varying Lengths
    let expr = r#"<math><mrow><mo fence="false" symmetric="true" minsize="1.8em" maxsize="1.8em">‖</mo>
        <mspace width="0.1667em"></mspace><mi>|</mi><mi>x</mi><mi>|</mi><mspace width="0.1667em"></mspace>
        <mo fence="false" symmetric="true" minsize="1.8em" maxsize="1.8em">‖</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠳⠳⠐⠳⠭⠳⠐⠳⠳")?;
    return Ok(());
}

#[test]
fn ex_24_22() -> Result<()> {
    // Example 24-22: Adjacent Vertical Bars of Varying Lengths
    let expr = r#"<math><mrow><mi>|</mi><mi>x</mi><mi>|</mi>
        <msub><mrow><mo fence="false" stretchy="true" symmetric="true" minsize="1.8em" maxsize="1.8em">|</mo>
        <mrow></mrow></mrow><mrow><mi>x</mi><mo>=</mo><mn>0</mn></mrow></msub></mrow></math>"#;
    test_braille("Nemeth", expr, "⠳⠭⠳⠐⠳⠰⠭⠀⠰⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_24_25() -> Result<()> {
    // Example 24-25: Two Tildes Written Horizontally
    let expr = r#"<math><mo>~</mo><mo>~</mo><mi>T</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠱⠐⠈⠱⠠⠞")?;
    return Ok(());
}

#[test]
fn ex_25_32() -> Result<()> {
    // Example 25-32: Non-Spatial Division Problem
    let expr = r#"<math><mn>6</mn><menclose notation="longdiv"><mn>48</mn></menclose></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠕⠲⠦")?;
    return Ok(());
}

#[test]
fn ex_25_33() -> Result<()> {
    // Example 25-33: Non-Spatial Division Problem
    let expr = r#"<math><mn>7</mn><menclose notation="longdiv"><mn>104.58</mn></menclose></math>"#;
    test_braille("Nemeth", expr, "⠼⠶⠕⠂⠴⠲⠨⠢⠦")?;
    return Ok(());
}

#[test]
fn ex_25_34() -> Result<()> {
    // Example 25-34: Non-Spatial Division Problem
    let expr = r#"<math><mn>5</mn><menclose notation="longdiv"><mo>$</mo><mn>125</mn></menclose></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠕⠈⠎⠂⠆⠢")?;
    return Ok(());
}

#[test]
fn ex_25_35() -> Result<()> {
    // Example 25-35: Non-Spatial Division Problem
    let expr = r#"<math><mrow><mi>x</mi><mo>+</mo><mn>7</mn></mrow>
        <menclose notation="longdiv"><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>10</mn><mi>x</mi><mo>+</mo>
        <mn>21</mn></menclose></math>"#;
    test_braille("Nemeth", expr, "⠭⠬⠶⠕⠭⠘⠆⠐⠬⠂⠴⠭⠬⠆⠂")?;
    return Ok(());
}

#[test]
fn ex_26_1() -> Result<()> {
    // Example 26-1: Narrative Paragraph (3-1)
    let expr = r#"<math><mrow><mi>x</mi><mo>+</mo><mn>2</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠬⠆")?;
    return Ok(());
}

#[test]
fn ex_26_1_2() -> Result<()> {
    // Example 26-1: Narrative Paragraph (3-1) (part 2)
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mo>+</mo><mn>2</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mo>+</mo><mn>5</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo><msup><mi>x</mi><mn>2</mn></msup>
        <mo>+</mo><mn>7</mn><mi>x</mi><mo>+</mo><mn>10</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠬⠆⠾⠷⠭⠬⠢⠾⠀⠨⠅⠀⠭⠘⠆⠐⠬⠶⠭⠬⠂⠴")?;
    return Ok(());
}

#[test]
fn ex_26_1_3() -> Result<()> {
    // Example 26-1: Narrative Paragraph (3-1) (part 3)
    let expr = r#"<math><mrow><mn>5</mn><mo>×</mo><mn>3</mn><mo>=</mo><mn>15</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠈⠡⠒⠀⠨⠅⠀⠼⠂⠢")?;
    return Ok(());
}

#[test]
fn ex_26_2() -> Result<()> {
    // Example 26-2: Narrative Directions (3-1)
    let expr = r#"<math><mrow><mi>f</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo>
        <msup><mi>x</mi><mrow><mn>2</mn><mi>/</mi><mn>3</mn></mrow></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠭⠾⠀⠨⠅⠀⠭⠘⠆⠸⠌⠒")?;
    return Ok(());
}

#[test]
fn ex_26_2_1() -> Result<()> {
    // Example 26-2: Narrative Directions (3-1) (part 1)
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">[</mo>
        <mo form="prefix" stretchy="false">−</mo><mn>2</mn><mo separator="true">,</mo><mn>3</mn>
        <mo fence="true" form="postfix" stretchy="false">]</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠈⠷⠤⠆⠠⠀⠒⠈⠾")?;
    return Ok(());
}

#[test]
fn ex_26_2_2() -> Result<()> {
    // Example 26-2: Narrative Directions (3-1) (part 2)
    let expr = r#"<math><mrow><msup><mi>f</mi><mo lspace="0em" rspace="0em">′</mo></msup>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo><mfrac><mn>2</mn><mn>3</mn></mfrac>
        <msup><mi>x</mi><mrow><mo form="prefix" stretchy="false" lspace="0em" rspace="0em">−</mo>
        <mfrac><mn scriptlevel="2">1</mn><mn scriptlevel="2">3</mn></mfrac></mrow></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠋⠄⠷⠭⠾⠀⠨⠅⠀⠹⠆⠌⠒⠼⠭⠘⠤⠹⠂⠌⠒⠼")?;
    return Ok(());
}

#[test]
fn ex_26_2_3() -> Result<()> {
    // Example 26-2: Narrative Directions (3-1) (part 3)
    let expr = r#"<math><mrow><msup><mi>f</mi><mo lspace="0em" rspace="0em">′</mo></msup>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo><mfrac><mn>2</mn><mrow><mn>3</mn>
        <mroot><mrow><mi>x</mi><mspace width="0pt" height="0.7143em"></mspace></mrow><mn>3</mn></mroot></mrow></mfrac>
        </mrow></math>"#;
    test_braille("Nemeth", expr, "⠋⠄⠷⠭⠾⠀⠨⠅⠀⠹⠆⠌⠒⠣⠒⠜⠭⠻⠼")?;
    return Ok(());
}

#[test]
fn ex_26_4_2() -> Result<()> {
    // Example 26-4: Itemized Material with Subparagraph (5-3) (part 2)
    let expr = r#"<math><mrow><msup><mi>y</mi><mn>3</mn></msup><mo>+</mo><mn>3</mn><msup><mi>y</mi><mn>2</mn></msup>
        <mo>−</mo><mn>7</mn><mi>y</mi><mo>−</mo><mn>33</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠽⠘⠒⠐⠬⠒⠽⠘⠆⠐⠤⠶⠽⠤⠒⠒")?;
    return Ok(());
}

#[test]
fn ex_26_5() -> Result<()> {
    // Example 26-5: Itemized Material with Subdivisions (1-5, 3-5)
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <msup><mi>x</mi><mn>2</mn></msup><mo>−</mo><mn>4</mn><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>+</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>4</mn><mi>x</mi><mo>−</mo><mn>16</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠘⠆⠐⠤⠲⠭⠾⠬⠷⠲⠭⠤⠂⠖⠾")?;
    return Ok(());
}

#[test]
fn ex_26_5_1() -> Result<()> {
    // Example 26-5: Itemized Material with Subdivisions (1-5, 3-5) (part 1)
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <msup><mi>x</mi><mn>2</mn></msup><mo>−</mo><mn>4</mn><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>−</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>4</mn><mi>x</mi><mo>−</mo><mn>16</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠘⠆⠐⠤⠲⠭⠾⠤⠷⠲⠭⠤⠂⠖⠾")?;
    return Ok(());
}

#[test]
fn ex_26_5_2() -> Result<()> {
    // Example 26-5: Itemized Material with Subdivisions (1-5, 3-5) (part 2)
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>9</mn>
        <msup><mi>x</mi><mn>2</mn></msup><mo>−</mo><mn>3</mn><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>+</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>6</mn><mi>x</mi><mo>−</mo><mn>2</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠔⠭⠘⠆⠐⠤⠒⠭⠾⠬⠷⠖⠭⠤⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_26_6() -> Result<()> {
    // Example 26-6: Deeper Subdivisions (1-5, 3-5)
    let expr = r#"<math><mrow><mi>a</mi><mi>b</mi><mo>+</mo><msup><mi>c</mi><mn>2</mn></msup><mo>+</mo><mi>a</mi>
        <mi>c</mi><mo>+</mo><mi>b</mi><mi>c</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠃⠬⠉⠘⠆⠐⠬⠁⠉⠬⠃⠉")?;
    return Ok(());
}

#[test]
fn ex_26_7() -> Result<()> {
    // Example 26-7: Subdivisions with a Subparagraph (7-5)
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>3</mn><mo>×</mo><mn>5</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>×</mo><mn>2</mn><mo>=</mo><mn>3</mn><mo>×</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>N</mi><mo>×</mo><mn>2</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠒⠈⠡⠢⠾⠈⠡⠆⠀⠨⠅⠀⠼⠒⠈⠡⠷⠠⠝⠈⠡⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_26_7_1() -> Result<()> {
    // Example 26-7: Subdivisions with a Subparagraph (7-5) (part 1)
    let expr = r#"<math><mrow><mn>3</mn><mo>×</mo><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>5</mn>
        <mo>×</mo><mn>2</mn><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>3</mn><mo>×</mo><mn>5</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>×</mo><mi>N</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠈⠡⠷⠢⠈⠡⠆⠾⠀⠨⠅⠀⠷⠒⠈⠡⠢⠾⠈⠡⠠⠝")?;
    return Ok(());
}

#[test]
fn ex_26_8() -> Result<()> {
    // Example 26-8: Subitems Printed Side-By-Side
    let expr = r#"<math><mrow><mn>118</mn><mo>+</mo><mn>37</mn><mo>+</mo><mn>66</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠂⠦⠬⠒⠶⠬⠖⠖")?;
    return Ok(());
}

#[test]
fn ex_26_9() -> Result<()> {
    // Example 26-9: Subitem Printed on Same Line as Item Number
    let expr = r#"<math><mrow><mi>x</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>a</mi><mo>+</mo>
        <mn>1</mn><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>−</mo><mi>y</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>a</mi><mo>+</mo><mn>1</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠷⠁⠬⠂⠾⠤⠽⠷⠁⠬⠂⠾")?;
    return Ok(());
}

#[test]
fn ex_26_9_1() -> Result<()> {
    // Example 26-9: Subitem Printed on Same Line as Item Number (part 1)
    let expr = r#"<math><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>−</mo><mn>2</mn><mi>x</mi><mo>+</mo><mn>1</mn>
        <mo>−</mo><mn>4</mn><msup><mi>a</mi><mn>2</mn></msup><mo>−</mo><mn>12</mn><mi>a</mi><mo>−</mo>
        <mn>9</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠐⠤⠆⠭⠬⠂⠤⠲⠁⠘⠆⠐⠤⠂⠆⠁⠤⠔")?;
    return Ok(());
}

#[test]
fn ex_26_10() -> Result<()> {
    // Example 26-10: Exercise Material with Mixed Margins
    let expr = r#"<math><mrow><mfrac><mn>1</mn><mi>x</mi></mfrac><mo>+</mo>
        <mfrac><mn>1</mn><mrow><mn>2</mn><mi>x</mi></mrow></mfrac><mo>=</mo>
        <mfrac><mn>9</mn><mn>2</mn></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠭⠼⠬⠹⠂⠌⠆⠭⠼⠀⠨⠅⠀⠹⠔⠌⠆⠼")?;
    return Ok(());
}

#[test]
fn ex_26_10_2() -> Result<()> {
    // Example 26-10: Exercise Material with Mixed Margins (part 2)
    let expr = r#"<math><mrow><mn>5</mn><mi>x</mi><mo>−</mo><mn>1</mn><mo>=</mo><mn>0</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠭⠤⠂⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_26_10_1() -> Result<()> {
    // Example 26-10: Exercise Material with Mixed Margins (part 1)
    let expr = r#"<math><mrow><mfrac><mn>5</mn><mi>x</mi></mfrac><mo>−</mo><mn>1</mn><mo>=</mo>
        <mn>0</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠢⠌⠭⠼⠤⠂⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_26_10_3() -> Result<()> {
    // Example 26-10: Exercise Material with Mixed Margins (part 3)
    let expr = r#"<math><mrow><mn>2</mn><mi>x</mi><mo>−</mo><mn>3</mn><mo>=</mo><mn>0</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠭⠤⠒⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_26_12() -> Result<()> {
    // Example 26-12: Instructions (5-3)
    let expr = r#"<math><mrow><mn>6</mn><mo>+</mo><mn>10</mn><mo>+</mo><mn>14</mn><mo>+</mo><mn>18</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠬⠂⠴⠬⠂⠲⠬⠂⠦")?;
    return Ok(());
}

#[test]
fn ex_26_12_1() -> Result<()> {
    // Example 26-12: Instructions (5-3) (part 1)
    let expr = r#"<math><mrow><msub><mi>a</mi><mn>1</mn></msub><msub><mi>b</mi><mn>1</mn></msub><mo>+</mo>
        <msub><mi>a</mi><mn>2</mn></msub><msub><mi>b</mi><mn>2</mn></msub><mo>+</mo><msub><mi>a</mi><mn>3</mn></msub>
        <msub><mi>b</mi><mn>3</mn></msub></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠂⠃⠂⠬⠁⠆⠃⠆⠬⠁⠒⠃⠒")?;
    return Ok(());
}

#[test]
fn ex_26_12_2() -> Result<()> {
    // Example 26-12: Instructions (5-3) (part 2)
    let expr = r#"<math><mrow><msubsup><mi>x</mi><mn>1</mn><mn>2</mn></msubsup><mo>+</mo>
        <msubsup><mi>x</mi><mn>2</mn><mn>2</mn></msubsup><mo>+</mo><msubsup><mi>x</mi><mn>3</mn><mn>2</mn></msubsup>
        <mo>+</mo><msubsup><mi>x</mi><mn>4</mn><mn>2</mn></msubsup><mo>+</mo>
        <msubsup><mi>x</mi><mn>5</mn><mn>2</mn></msubsup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠂⠘⠆⠐⠬⠭⠆⠘⠆⠐⠬⠭⠒⠘⠆⠐⠬⠭⠲⠘⠆⠐⠬⠭⠢⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_26_13() -> Result<()> {
    // Example 26-13: Instructions Following a Cell-7 Heading
    let expr = r#"<math><mrow><mi>Z</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi>
        <mo separator="true">,</mo><mi>y</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo>
        <msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>3</mn><msup><mi>y</mi><mn>2</mn></msup><mo>−</mo><mn>3</mn>
        <mi>x</mi><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠵⠷⠭⠠⠀⠽⠾⠀⠨⠅⠀⠭⠘⠆⠐⠬⠒⠽⠘⠆⠐⠤⠒⠭⠽")?;
    return Ok(());
}

#[test]
fn ex_26_15() -> Result<()> {
    // Example 26-15: Tabular Form, Non-Spatial
    let expr = r#"<math><mrow><mn>1745</mn><mo>−</mo><mn>431</mn><mo>=</mo><mi>N</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠶⠲⠢⠤⠲⠒⠂⠀⠨⠅⠀⠠⠝")?;
    return Ok(());
}

#[test]
fn ex_26_15_1() -> Result<()> {
    // Example 26-15: Tabular Form, Non-Spatial (part 1)
    let expr = r#"<math><mrow><mi>N</mi><mo>=</mo><mo form="prefix" stretchy="false">−</mo><mn>5</mn><mo>+</mo>
        <mn>2</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠝⠀⠨⠅⠀⠤⠼⠢⠬⠆")?;
    return Ok(());
}

#[test]
fn ex_26_15_2() -> Result<()> {
    // Example 26-15: Tabular Form, Non-Spatial (part 2)
    let expr = r#"<math><mrow><mi>N</mi><mo>=</mo><mn>18</mn><mo>+</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mo form="prefix" stretchy="false">−</mo><mn>9</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠝⠀⠨⠅⠀⠼⠂⠦⠬⠷⠤⠔⠾")?;
    return Ok(());
}

#[test]
fn ex_26_15_3() -> Result<()> {
    // Example 26-15: Tabular Form, Non-Spatial (part 3)
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">−</mo><mn>7</mn><mo>+</mo><mn>14</mn><mo>=</mo>
        <mi>N</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠤⠼⠶⠬⠂⠲⠀⠨⠅⠀⠠⠝")?;
    return Ok(());
}

#[test]
fn ex_26_17() -> Result<()> {
    // Example 26-17: Tabular Form Changed to Item/Subitem Form
    let expr = r#"<math><mrow><msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mo>−</mo>
        <mi>y</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>2</mn></msup><mo>−</mo>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>a</mi><mo>+</mo><mi>b</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠤⠽⠾⠘⠆⠐⠤⠷⠁⠬⠃⠾⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_26_17_1() -> Result<()> {
    // Example 26-17: Tabular Form Changed to Item/Subitem Form (part 1)
    let expr = r#"<math><mrow><mi>m</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>p</mi><mo>−</mo>
        <mi>q</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>−</mo><mi>n</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>q</mi><mo>−</mo><mi>p</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠍⠷⠏⠤⠟⠾⠤⠝⠷⠟⠤⠏⠾")?;
    return Ok(());
}

#[test]
fn ex_26_17_2() -> Result<()> {
    // Example 26-17: Tabular Form Changed to Item/Subitem Form (part 2)
    let expr = r#"<math><mrow><mn>1</mn><mo>−</mo><msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mi>x</mi><mo>+</mo><mn>1</mn><mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠤⠷⠭⠬⠂⠾⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_26_17_3() -> Result<()> {
    // Example 26-17: Tabular Form Changed to Item/Subitem Form (part 3)
    let expr = r#"<math><mrow><mn>4</mn><mi>a</mi><mi>b</mi><mo>+</mo><mn>4</mn><msup><mi>x</mi><mn>2</mn></msup>
        <mo>−</mo><msup><mi>a</mi><mn>2</mn></msup><mo>−</mo><mn>4</mn>
        <msup><mi>b</mi><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠁⠃⠬⠲⠭⠘⠆⠐⠤⠁⠘⠆⠐⠤⠲⠃⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_26_19() -> Result<()> {
    // Example 26-19: Divide Before a Symbol of Operation
    let expr = r#"<math><mrow><mi>𝐚</mi><mo>⋅</mo><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>𝐛</mi>
        <mo>+</mo><mi>𝐜</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">⟨</mo><msub><mi>a</mi><mn>1</mn></msub>
        <mo separator="true">,</mo><msub><mi>a</mi><mn>2</mn></msub><mo separator="true">,</mo>
        <msub><mi>a</mi><mn>3</mn></msub><mo fence="true" form="postfix" stretchy="false">⟩</mo></mrow><mo>⋅</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">⟨</mo><msub><mi>b</mi><mn>1</mn></msub><mo>+</mo>
        <msub><mi>c</mi><mn>1</mn></msub><mo separator="true">,</mo><msub><mi>b</mi><mn>2</mn></msub><mo>+</mo>
        <msub><mi>c</mi><mn>2</mn></msub><mo separator="true">,</mo><msub><mi>b</mi><mn>3</mn></msub><mo>+</mo>
        <msub><mi>c</mi><mn>3</mn></msub><mo fence="true" form="postfix" stretchy="false">⟩</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠁⠡⠷⠸⠰⠃⠬⠸⠰⠉⠾⠀⠨⠅⠀⠨⠨⠷⠁⠂⠠⠀⠁⠆⠠⠀⠁⠒⠨⠨⠾⠡⠨⠨⠷⠃⠂⠬⠉⠂⠠⠀⠃⠆⠬⠉⠆⠠⠀⠃⠒⠬⠉⠒⠨⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_26_20() -> Result<()> {
    // Example 26-20: Keep Modified Expressions Intact
    let expr = r#"<math><mrow><mi>V</mi><mo>=</mo><munder><mi>lim</mi><mrow><mrow><mi mathvariant="normal">Δ</mi>
        <mspace></mspace></mrow><mi>x</mi><mo>→</mo><mn>0</mn></mrow></munder><mo>⁡</mo>
        <mspace width="0.1667em"></mspace><mrow><munderover><mo movablelimits="false">∑</mo><mrow><mi>i</mi><mo>=</mo>
        <mn>1</mn></mrow><mi>n</mi></munderover></mrow><mi>π</mi>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">[</mo><mi>f</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><msub><mi>x</mi><mi>i</mi></msub>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mo fence="true" form="postfix" stretchy="false">]</mo></mrow><mn>2</mn></msup>
        <mrow><mi mathvariant="normal">Δ</mi><mspace></mspace></mrow><mi>x</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠧⠀⠨⠅⠀⠐⠇⠊⠍⠩⠨⠠⠙⠭⠀⠫⠕⠀⠼⠴⠻⠀⠐⠨⠠⠎⠩⠊⠀⠨⠅⠀⠼⠂⠣⠝⠻⠨⠏⠈⠷⠋⠷⠭⠰⠊⠐⠾⠈⠾⠘⠆⠐⠨⠠⠙⠭")?;
    return Ok(());
}

#[test]
fn ex_26_21() -> Result<()> {
    // Example 26-21: Divide Before a Baseline Indicator
    let expr = r#"<math><mrow><mi>B</mi><mo>=</mo><mfrac><mrow><mn>7</mn>
        <mo form="postfix" stretchy="false" lspace="0em" rspace="0em">!</mo></mrow><mrow><mn>5</mn>
        <mo form="postfix" stretchy="false">!</mo><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>7</mn>
        <mo>−</mo><mn>5</mn><mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mo form="postfix" stretchy="false" lspace="0em" rspace="0em">!</mo></mrow></mfrac>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><msup><mi>x</mi><mn>2</mn></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mrow><mn>7</mn><mo>−</mo><mn>5</mn></mrow></msup>
        <msup><mrow><mo fence="true" form="prefix" stretchy="true">(</mo><mo form="prefix" stretchy="false">−</mo>
        <mfrac><mi>y</mi><mn>2</mn></mfrac><mo fence="true" form="postfix" stretchy="true">)</mo></mrow>
        <mn>5</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠃⠀⠨⠅⠀⠹⠶⠯⠌⠢⠯⠷⠶⠤⠢⠾⠯⠼⠷⠭⠘⠆⠐⠾⠘⠶⠤⠢⠐⠷⠤⠹⠽⠌⠆⠼⠾⠘⠢")?;
    return Ok(());
}

#[test]
fn ex_26_22() -> Result<()> {
    // Example 26-22: Divide Between Units in an Enclosed List
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">{</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>1</mn><mo separator="true">,</mo><mn>3</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo separator="true">,</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>2</mn><mo separator="true">,</mo><mn>6</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo separator="true">,</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>3</mn><mo separator="true">,</mo><mn>9</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo separator="true">,</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>4</mn><mo separator="true">,</mo><mn>12</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo separator="true">,</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>5</mn><mo separator="true">,</mo><mn>15</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mo fence="true" form="postfix" stretchy="false">}</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠷⠂⠠⠀⠒⠾⠠⠀⠷⠆⠠⠀⠖⠾⠠⠀⠷⠒⠠⠀⠔⠾⠠⠀⠷⠲⠠⠀⠂⠆⠾⠠⠀⠷⠢⠠⠀⠂⠢⠾⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_26_23() -> Result<()> {
    // Example 26-23: Equation Fits on One Line
    let expr = r#"<math><mrow><mn>2</mn><mo>+</mo><mn>4</mn><mo>+</mo><mn>6</mn><mo>+</mo><mi>…</mi><mo>+</mo><mn>2</mn>
        <mi>n</mi><mo>=</mo><mi>n</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>n</mi><mo>+</mo>
        <mn>1</mn><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>+</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>n</mi><mo>−</mo><mn>1</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠬⠲⠬⠖⠬⠀⠄⠄⠄⠀⠬⠆⠝⠀⠨⠅⠀⠝⠷⠝⠬⠂⠾⠬⠷⠝⠤⠂⠾")?;
    return Ok(());
}

#[test]
fn ex_26_23_2() -> Result<()> {
    // Example 26-23: Equation Fits on One Line (part 2)
    let expr = r#"<math><mrow><mi>n</mi><mo>=</mo><mn>1</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠝⠀⠨⠅⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn ex_26_24() -> Result<()> {
    // Example 26-24: Enclosed List Fits on One Line
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>0</mn>
        <mo separator="true">,</mo><mn>1</mn><mo separator="true">,</mo><mn>2</mn><mo separator="true">,</mo><mn>3</mn>
        <mo separator="true">,</mo><mn>4</mn><mo separator="true">,</mo><mn>5</mn><mo separator="true">,</mo><mn>6</mn>
        <mo separator="true">,</mo><mn>7</mn><mo separator="true">,</mo><mn>8</mn><mo separator="true">,</mo><mn>9</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠴⠠⠀⠂⠠⠀⠆⠠⠀⠒⠠⠀⠲⠠⠀⠢⠠⠀⠖⠠⠀⠶⠠⠀⠦⠠⠀⠔⠾")?;
    return Ok(());
}

#[test]
fn ex_26_25() -> Result<()> {
    // Example 26-25: Enclosed List Must be Divided
    let expr = r#"<math><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>10</mn>
        <mo separator="true">,</mo><mn>11</mn><mo separator="true">,</mo><mn>12</mn><mo separator="true">,</mo>
        <mn>13</mn><mo separator="true">,</mo><mn>14</mn><mo separator="true">,</mo><mn>15</mn>
        <mo separator="true">,</mo><mn>16</mn><mo separator="true">,</mo><mn>17</mn><mo separator="true">,</mo>
        <mn>18</mn><mo separator="true">,</mo><mn>19</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠂⠴⠠⠀⠂⠂⠠⠀⠂⠆⠠⠀⠂⠒⠠⠀⠂⠲⠠⠀⠂⠢⠠⠀⠂⠖⠠⠀⠂⠶⠠⠀⠂⠦⠠⠀⠂⠔⠾")?;
    return Ok(());
}

#[test]
fn ex_26_26() -> Result<()> {
    // Example 26-26: Grouped Expression
    let expr = r#"<math><mrow><mi>|</mi><mi>a</mi><mo>×</mo><mi>b</mi><msup><mi>|</mi><mn>2</mn></msup><mo>=</mo>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><msub><mi>a</mi><mn>2</mn></msub>
        <msub><mi>b</mi><mn>3</mn></msub><mo>−</mo><msub><mi>a</mi><mn>3</mn></msub><msub><mi>b</mi><mn>2</mn></msub>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>2</mn></msup><mo>+</mo>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><msub><mi>a</mi><mn>3</mn></msub>
        <msub><mi>b</mi><mn>1</mn></msub><mo>−</mo><msub><mi>a</mi><mn>1</mn></msub><msub><mi>b</mi><mn>3</mn></msub>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>2</mn></msup><mo>+</mo>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><msub><mi>a</mi><mn>1</mn></msub>
        <msub><mi>b</mi><mn>2</mn></msub><mo>−</mo><msub><mi>a</mi><mn>2</mn></msub><msub><mi>b</mi><mn>1</mn></msub>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠳⠁⠈⠡⠃⠳⠘⠆⠀⠨⠅⠀⠷⠁⠆⠃⠒⠤⠁⠒⠃⠆⠾⠘⠆⠐⠬⠷⠁⠒⠃⠂⠤⠁⠂⠃⠒⠾⠘⠆⠐⠬⠷⠁⠂⠃⠆⠤⠁⠆⠃⠂⠾⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_26_28() -> Result<()> {
    // Example 26-28: Abbreviations in Nemeth Code
    let expr = r#"<math><mrow><mn>.4</mn><mtext> in</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠲⠀⠊⠝")?;
    return Ok(());
}

#[test]
fn ex_26_28_2() -> Result<()> {
    // Example 26-28: Abbreviations in Nemeth Code (part 2)
    let expr = r#"<math><mrow><mn>2.5</mn><mtext> cm</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠨⠢⠀⠉⠍")?;
    return Ok(());
}

#[test]
fn ex_26_28_3() -> Result<()> {
    // Example 26-28: Abbreviations in Nemeth Code (part 3)
    let expr = r#"<math><mrow><msup><mn>30</mn><mo>∘</mo></msup><mrow><mi mathvariant="normal">C</mi>
        <mspace></mspace></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠴⠘⠨⠡⠐⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_26_28_4() -> Result<()> {
    // Example 26-28: Abbreviations in Nemeth Code (part 4)
    let expr = r#"<math><mrow><mtext>N </mtext><msup><mn>30</mn><mo>∘</mo></msup><mtext> W</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠰⠠⠝⠀⠼⠒⠴⠘⠨⠡⠀⠰⠠⠺")?;
    return Ok(());
}

#[test]
fn ex_26_29() -> Result<()> {
    // Example 26-29: Abbreviations in UEB and Nemeth Code
    let expr = r#"<math><mrow><mn>2.5</mn><mtext> hrs</mtext></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠨⠢⠀⠓⠗⠎")?;
    return Ok(());
}

#[test]
fn ex_26_32() -> Result<()> {
    // Example 26-32: Displayed Literary Text
    let expr = r#"<math><mrow><mi>W</mi><mn>3</mn><mo>=</mo><mi>W</mi><mn>2</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠺⠐⠒⠀⠨⠅⠀⠠⠺⠐⠆")?;
    return Ok(());
}

#[test]
fn ex_26_33() -> Result<()> {
    // Example 26-33: Paragraph Interrupted by Displayed Math
    let expr = r#"<math><mrow><msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mo>+</mo>
        <mn>2</mn><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>2</mn></msup><mo>=</mo>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>x</mi><mo>+</mo><mn>1</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>2</mn></msup><mo>+</mo>
        <msup><mi>x</mi><mn>2</mn></msup><mo separator="true">,</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠬⠆⠾⠘⠆⠀⠨⠅⠀⠷⠭⠬⠂⠾⠘⠆⠐⠬⠭⠘⠆⠠")?;
    return Ok(());
}

#[test]
fn ex_26_33_1() -> Result<()> {
    // Example 26-33: Paragraph Interrupted by Displayed Math (part 1)
    let expr = r#"<math><mrow><mi>x</mi><mo>=</mo><mn>3</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠨⠅⠀⠼⠒")?;
    return Ok(());
}

#[test]
fn ex_26_34() -> Result<()> {
    // Example 26-34: Math Displayed to 3-1 Narrative Paragraph
    let expr = r#"<math><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>−</mo><mn>3</mn><mi>x</mi><mo>+</mo><mn>1</mn>
        <mo>=</mo><mn>0</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠐⠤⠒⠭⠬⠂⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_26_34_2() -> Result<()> {
    // Example 26-34: Math Displayed to 3-1 Narrative Paragraph (part 2)
    let expr = r#"<math><mrow><mi>a</mi><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mi>b</mi><mi>x</mi><mo>+</mo>
        <mi>c</mi><mo>=</mo><mn>0</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠁⠭⠘⠆⠐⠬⠃⠭⠬⠉⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_26_35() -> Result<()> {
    // Example 26-35: Math Displayed to 1-3 Itemized Material (5-7)
    let expr = r#"<math><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>3</mn><mo>×</mo>
        <msup><mn>10</mn><mn>4</mn></msup><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>+</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>4</mn><mo>×</mo>
        <msup><mn>10</mn><mn>3</mn></msup><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>+</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>5</mn><mo>×</mo>
        <msup><mn>10</mn><mn>2</mn></msup><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>+</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>6</mn><mo>×</mo><mn>10</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>+</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>7</mn><mo>×</mo><mn>1</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠒⠈⠡⠂⠴⠘⠲⠐⠾⠬⠷⠲⠈⠡⠂⠴⠘⠒⠐⠾⠬⠷⠢⠈⠡⠂⠴⠘⠆⠐⠾⠬⠷⠖⠈⠡⠂⠴⠾⠬⠷⠶⠈⠡⠂⠾")?;
    return Ok(());
}

#[test]
fn ex_26_36() -> Result<()> {
    // Example 26-36: Math Displayed to a 3-5 Subitem (7-9)
    let expr = r#"<math><mrow><mn>2</mn><mo>×</mo><mn>2</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠈⠡⠆")?;
    return Ok(());
}

#[test]
fn ex_26_36_4() -> Result<()> {
    // Example 26-36: Math Displayed to a 3-5 Subitem (7-9) (part 4)
    let expr = r#"<math><mrow><msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>A</mi><mo>+</mo>
        <mi>B</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>2</mn></msup><mo>=</mo>
        <msup><mi>A</mi><mn>2</mn></msup><mo>+</mo><mn>2</mn><mi>A</mi><mi>B</mi><mo>+</mo>
        <msup><mi>B</mi><mn>2</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠠⠁⠬⠠⠃⠾⠘⠆⠀⠨⠅⠀⠠⠁⠘⠆⠐⠬⠆⠠⠁⠠⠃⠬⠠⠃⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_26_37() -> Result<()> {
    // Example 26-37: Displayed Math Expression with Identifier
    let expr = r#"<math><mrow><mi>h</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <msub><mi>x</mi><mn>1</mn></msub><mo separator="true">,</mo><msub><mi>x</mi><mn>2</mn></msub>
        <mo separator="true">,</mo><mi>…</mi><mo separator="true">,</mo><msub><mi>x</mi><mi>n</mi></msub>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠓⠷⠭⠂⠠⠀⠭⠆⠠⠀⠄⠄⠄⠠⠀⠭⠰⠝⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_26_38() -> Result<()> {
    // Example 26-38: Displayed Math Expression with Identifier
    let expr = r#"<math><mrow><mrow><mi mathvariant="normal">Δ</mi><mspace></mspace></mrow><mi>A</mi><mo>=</mo>
        <msup><mi>A</mi><mo lspace="0em" rspace="0em">′</mo></msup><mo>−</mo><mi>A</mi><mo>≈</mo><mn>2</mn><mi>α</mi>
        <mi>A</mi><mrow><mi mathvariant="normal">Δ</mi><mspace></mspace></mrow><mi>T</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠨⠠⠙⠠⠁⠀⠨⠅⠀⠠⠁⠄⠤⠠⠁⠀⠈⠱⠈⠱⠀⠼⠆⠨⠁⠠⠁⠨⠠⠙⠠⠞")?;
    return Ok(());
}

#[test]
fn ex_26_40() -> Result<()> {
    // Example 26-40: Comments and Remarks
    let expr = r#"<math><mrow><mi>n</mi><mo>⋅</mo><mn>48</mn><mo>=</mo><mn>54</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠝⠡⠲⠦⠀⠨⠅⠀⠼⠢⠲")?;
    return Ok(());
}

#[test]
fn ex_26_40_2() -> Result<()> {
    // Example 26-40: Comments and Remarks (part 2)
    let expr = r#"<math><mrow><mfrac><mrow><mn>48</mn><mi>n</mi></mrow><mn>48</mn></mfrac><mo>=</mo>
        <mfrac><mn>54</mn><mn>48</mn></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠲⠦⠝⠌⠲⠦⠼⠀⠨⠅⠀⠹⠢⠲⠌⠲⠦⠼")?;
    return Ok(());
}

#[test]
fn ex_26_40_3() -> Result<()> {
    // Example 26-40: Comments and Remarks (part 3)
    let expr = r#"<math><mrow><mi>n</mi><mo>=</mo><mn>1.125</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠝⠀⠨⠅⠀⠼⠂⠨⠂⠆⠢")?;
    return Ok(());
}

#[test]
fn ex_26_40_5() -> Result<()> {
    // Example 26-40: Comments and Remarks (part 5)
    let expr = r#"<math><mrow><mi>n</mi><mo>=</mo><mn>112.5</mn><mi>%</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠝⠀⠨⠅⠀⠼⠂⠂⠆⠨⠢⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_26_41() -> Result<()> {
    // Example 26-41: Embedded Expression with One Link
    let expr = r#"<math><mrow><mn>12.5</mn><mi>%</mi><mo>=</mo><mfrac><mn>1</mn><mn>8</mn></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠨⠢⠈⠴⠀⠨⠅⠀⠹⠂⠌⠦⠼")?;
    return Ok(());
}

#[test]
fn ex_26_42() -> Result<()> {
    // Example 26-42: Embedded Expression with Two Links
    let expr = r#"<math><mrow><mo form="prefix" stretchy="false">−</mo><mn>2</mn><mi>/</mi><mn>3</mn><mo>&lt;</mo>
        <mi>x</mi><mo>&lt;</mo><mn>1</mn><mi>/</mi><mn>3</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠤⠼⠆⠸⠌⠒⠀⠐⠅⠀⠭⠀⠐⠅⠀⠼⠂⠸⠌⠒")?;
    return Ok(());
}

#[test]
fn ex_26_43() -> Result<()> {
    // Example 26-43: Embedded Linked Expression with Runover
    let expr = r#"<math><mrow><mn>12.5</mn><mi>%</mi><mo>=</mo><mn>.125</mn><mo>=</mo>
        <mfrac><mn>125</mn><mn>1000</mn></mfrac><mo>=</mo><mfrac><mn>5</mn><mn>40</mn></mfrac><mo>=</mo>
        <mfrac><mn>1</mn><mn>8</mn></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠨⠢⠈⠴⠀⠨⠅⠀⠼⠨⠂⠆⠢⠀⠨⠅⠀⠹⠂⠆⠢⠌⠂⠴⠴⠴⠼⠀⠨⠅⠀⠹⠢⠌⠲⠴⠼⠀⠨⠅⠀⠹⠂⠌⠦⠼")?;
    return Ok(());
}

#[test]
fn ex_26_44() -> Result<()> {
    // Example 26-44: Embedded Expression with Divided Link
    let expr = r#"<math><mrow><mi>w</mi><mo>=</mo><mi>f</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mi>z</mi><mo separator="true">,</mo><mi>w</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mo>=</mo><msup><mi>z</mi><mn>3</mn></msup><mo>+</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><msub><mi>a</mi><mn>1</mn></msub><mi>z</mi>
        <mo>+</mo><msub><mi>a</mi><mn>2</mn></msub><msup><mi>z</mi><mn>2</mn></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mi>f</mi>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>z</mi><mo separator="true">,</mo><mi>w</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>+</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><msub><mi>a</mi><mn>3</mn></msub><mo>+</mo>
        <msub><mi>a</mi><mn>4</mn></msub><mi>z</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mi>f</mi><msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>z</mi>
        <mo separator="true">,</mo><mi>w</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mn>2</mn></msup><mo>+</mo><msub><mi>a</mi><mn>6</mn></msub><mi>f</mi>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>z</mi><mo separator="true">,</mo>
        <mi>w</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>3</mn></msup><mo>=</mo><mi>…</mi>
        <mo>=</mo><msup><mi>z</mi><mn>3</mn></msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mn>1</mn><mo>+</mo><msub><mi>A</mi><mn>1</mn></msub><mi>z</mi><mo>+</mo><msub><mi>A</mi><mn>2</mn></msub>
        <msup><mi>z</mi><mn>2</mn></msup><mo>+</mo><mi>…</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠺⠀⠨⠅⠀⠋⠷⠵⠠⠀⠺⠾⠀⠨⠅⠀⠵⠘⠒⠐⠬⠷⠁⠂⠵⠬⠁⠆⠵⠘⠆⠐⠾⠋⠷⠵⠠⠀⠺⠾⠬⠷⠁⠒⠬⠁⠲⠵⠾⠋⠷⠵⠠⠀⠺⠾⠘⠆⠐⠬⠁⠖⠋⠷⠵⠠⠀⠺⠾⠘⠒⠀⠨⠅⠀⠄⠄⠄⠀⠨⠅⠀⠵⠘⠒⠐⠷⠂⠬⠠⠁⠂⠵⠬⠠⠁⠆⠵⠘⠆⠐⠬⠀⠄⠄⠄⠾")?;
    return Ok(());
}

#[test]
fn ex_26_44_2() -> Result<()> {
    // Example 26-44: Embedded Expression with Divided Link (part 2)
    let expr = r#"<math><mrow><mi>f</mi><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mi>z</mi>
        <mo separator="true">,</mo><mi>w</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠵⠠⠀⠺⠾")?;
    return Ok(());
}

#[test]
fn ex_26_45() -> Result<()> {
    // Example 26-45: Linked Expression Displayed to Narrative (3-5)
    let expr = r#"<math><mrow><msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>3</mn>
        <msup><mi>x</mi><mn>2</mn></msup><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>3</mn></msup>
        <mo>=</mo><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>3</mn>
        <msup><mi>x</mi><mn>2</mn></msup><mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>3</mn><msup><mi>x</mi><mn>2</mn></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>3</mn><msup><mi>x</mi><mn>2</mn></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>9</mn><msup><mi>x</mi><mn>4</mn></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>3</mn><msup><mi>x</mi><mn>2</mn></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>=</mo><mn>27</mn>
        <msup><mi>x</mi><mn>6</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠒⠭⠘⠆⠐⠾⠘⠒⠀⠨⠅⠀⠷⠒⠭⠘⠆⠐⠾⠷⠒⠭⠘⠆⠐⠾⠷⠒⠭⠘⠆⠐⠾⠀⠨⠅⠀⠷⠔⠭⠘⠲⠐⠾⠷⠒⠭⠘⠆⠐⠾⠀⠨⠅⠀⠼⠆⠶⠭⠘⠖")?;
    return Ok(());
}

#[test]
fn ex_26_46() -> Result<()> {
    // Example 26-46: Linked Expression Displayed to Main Item
    let expr = r#"<math><mrow><munder><mi>lim</mi><mrow><mi>x</mi><mo>→</mo><mn>0</mn></mrow></munder><mo>⁡</mo>
        <mspace width="0.1667em"></mspace><mfrac><mrow><mrow><mi>cos</mi><mo>⁡</mo>
        <mspace width="0.1667em"></mspace></mrow><mi>x</mi></mrow><mrow><mrow><mi>sin</mi><mo>⁡</mo>
        <mspace width="0.1667em"></mspace></mrow><mi>x</mi><mo>−</mo><mn>3</mn></mrow></mfrac>
        <mi>.</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠇⠊⠍⠩⠭⠀⠫⠕⠀⠼⠴⠻⠀⠹⠉⠕⠎⠀⠭⠌⠎⠊⠝⠀⠭⠤⠒⠼⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_26_46_1() -> Result<()> {
    // Example 26-46: Linked Expression Displayed to Main Item (part 1)
    let expr = r#"<math><mrow><munder><mi>lim</mi><mrow><mi>x</mi><mo>→</mo><mn>0</mn></mrow></munder><mo>⁡</mo>
        <mspace width="0.1667em"></mspace><mfrac><mrow><mrow><mi>cos</mi><mo>⁡</mo>
        <mspace width="0.1667em"></mspace></mrow><mi>x</mi></mrow><mrow><mrow><mi>sin</mi><mo>⁡</mo>
        <mspace width="0.1667em"></mspace></mrow><mi>x</mi><mo>−</mo><mn>3</mn></mrow></mfrac><mo>=</mo>
        <mo form="prefix" stretchy="false">−</mo><mfrac><mn>1</mn><mn>3</mn></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠐⠇⠊⠍⠩⠭⠀⠫⠕⠀⠼⠴⠻⠀⠹⠉⠕⠎⠀⠭⠌⠎⠊⠝⠀⠭⠤⠒⠼⠀⠨⠅⠀⠤⠹⠂⠌⠒⠼")?;
    return Ok(());
}

#[test]
fn ex_26_47() -> Result<()> {
    // Example 26-47: Linked Expression Displayed to a Subitem
    let expr = r#"<math><mrow><mn>12</mn>
        <mstyle displaystyle="false" scriptlevel="0"><mfrac><mn>1</mn><mn>2</mn></mfrac></mstyle><mi>%</mi><mo>=</mo>
        <mn>12.5</mn><mi>%</mi><mo>=</mo><mn>.125</mn><mo>=</mo><mfrac><mn>125</mn><mn>1000</mn></mfrac><mo>=</mo>
        <mfrac><mn>1</mn><mn>8</mn></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠸⠹⠂⠌⠆⠸⠼⠈⠴⠀⠨⠅⠀⠼⠂⠆⠨⠢⠈⠴⠀⠨⠅⠀⠼⠨⠂⠆⠢⠀⠨⠅⠀⠹⠂⠆⠢⠌⠂⠴⠴⠴⠼⠀⠨⠅⠀⠹⠂⠌⠦⠼")?;
    return Ok(());
}

#[test]
fn ex_26_48() -> Result<()> {
    // Example 26-48: Dividing within a Link
    let expr = r#"<math><mrow><mi>e</mi><mo>=</mo><mn>1</mn><mo>+</mo><mfrac><mn>1</mn><mn>1</mn></mfrac><mo>+</mo>
        <mfrac><mn>1</mn><mrow><mn>1</mn><mo>⋅</mo><mn>2</mn></mrow></mfrac><mo>+</mo>
        <mfrac><mn>1</mn><mrow><mn>1</mn><mo>⋅</mo><mn>2</mn><mo>⋅</mo><mn>3</mn></mrow></mfrac><mo>+</mo>
        <mfrac><mn>1</mn><mrow><mn>1</mn><mo>⋅</mo><mn>2</mn><mo>⋅</mo><mn>3</mn><mo>⋅</mo><mn>4</mn></mrow></mfrac>
        <mo>+</mo><mi>…</mi><mo>=</mo><mo form="postfix" stretchy="false">?</mo></mrow></math>"#;
    test_braille("Nemeth", expr, "⠑⠀⠨⠅⠀⠼⠂⠬⠹⠂⠌⠂⠼⠬⠹⠂⠌⠂⠡⠆⠼⠬⠹⠂⠌⠂⠡⠆⠡⠒⠼⠬⠹⠂⠌⠂⠡⠆⠡⠒⠡⠲⠼⠬⠀⠄⠄⠄⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_26_49() -> Result<()> {
    // Example 26-49: Nested Links Displayed to Narrative
    let expr = r#"<math><mrow><mn>8</mn><msup><mi>x</mi><mn>3</mn></msup><mo>+</mo><mn>125</mn>
        <msup><mi>y</mi><mn>3</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠦⠭⠘⠒⠐⠬⠂⠆⠢⠽⠘⠒")?;
    return Ok(());
}

#[test]
fn ex_26_49_2() -> Result<()> {
    // Example 26-49: Nested Links Displayed to Narrative (part 2)
    let expr = r#"<math><mrow><mn>8</mn><msup><mi>x</mi><mn>3</mn></msup><mo>+</mo><mn>125</mn>
        <msup><mi>y</mi><mn>3</mn></msup><mo>=</mo><msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <mn>2</mn><mi>x</mi><mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>3</mn></msup><mo>+</mo>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>5</mn><mi>y</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>3</mn></msup><mo>=</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>2</mn><mi>x</mi><mo>+</mo><mn>5</mn><mi>y</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mrow><mo fence="true" form="prefix" stretchy="false">[</mo>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>2</mn><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>2</mn></msup><mo>−</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>2</mn><mi>x</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>5</mn><mi>y</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>+</mo>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>5</mn><mi>y</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>2</mn></msup>
        <mo fence="true" form="postfix" stretchy="false">]</mo></mrow><mo>=</mo>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>2</mn><mi>x</mi><mo>+</mo><mn>5</mn><mi>y</mi>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>4</mn><msup><mi>x</mi><mn>2</mn></msup>
        <mo>−</mo><mn>10</mn><mi>x</mi><mi>y</mi><mo>+</mo><mn>25</mn><msup><mi>y</mi><mn>2</mn></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠦⠭⠘⠒⠐⠬⠂⠆⠢⠽⠘⠒⠀⠨⠅⠀⠷⠆⠭⠾⠘⠒⠐⠬⠷⠢⠽⠾⠘⠒⠀⠨⠅⠀⠷⠆⠭⠬⠢⠽⠾⠈⠷⠷⠆⠭⠾⠘⠆⠐⠤⠷⠆⠭⠾⠷⠢⠽⠾⠬⠷⠢⠽⠾⠘⠆⠐⠈⠾⠀⠨⠅⠀⠷⠆⠭⠬⠢⠽⠾⠷⠲⠭⠘⠆⠐⠤⠂⠴⠭⠽⠬⠆⠢⠽⠘⠆⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_26_50() -> Result<()> {
    // Example 26-50: Nested Links Displayed to Main Item
    let expr = r#"<math><msup><mn>1.1</mn><mn>5</mn></msup></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠂⠘⠢")?;
    return Ok(());
}

#[test]
fn ex_26_50_2() -> Result<()> {
    // Example 26-50: Nested Links Displayed to Main Item (part 2)
    let expr = r#"<math><mrow><msup><mn>1.1</mn><mn>5</mn></msup><mo>=</mo>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>1</mn><mo>+</mo><mn>0.1</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>5</mn></msup><mo>=</mo>
        <msup><mn>1</mn><mn>5</mn></msup><mo>+</mo><mn>5</mn>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><msup><mn>1</mn><mn>4</mn></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>0.1</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mo>+</mo><mn>10</mn>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><msup><mn>1</mn><mn>3</mn></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>0.1</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>2</mn></msup><mo>+</mo><mn>10</mn>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><msup><mn>1</mn><mn>2</mn></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>0.1</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>3</mn></msup><mo>+</mo><mn>5</mn>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>1</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>0.1</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>4</mn></msup><mo>+</mo>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>0.1</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>5</mn></msup><mo>=</mo>
        <mn>1.61051</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠂⠘⠢⠀⠨⠅⠀⠷⠂⠬⠴⠨⠂⠾⠘⠢⠀⠨⠅⠀⠼⠂⠘⠢⠐⠬⠢⠷⠂⠘⠲⠐⠾⠷⠴⠨⠂⠾⠬⠂⠴⠷⠂⠘⠒⠐⠾⠷⠴⠨⠂⠾⠘⠆⠐⠬⠂⠴⠷⠂⠘⠆⠐⠾⠷⠴⠨⠂⠾⠘⠒⠐⠬⠢⠷⠂⠾⠷⠴⠨⠂⠾⠘⠲⠐⠬⠷⠴⠨⠂⠾⠘⠢⠀⠨⠅⠀⠼⠂⠨⠖⠂⠴⠢⠂")?;
    return Ok(());
}

#[test]
fn ex_26_51() -> Result<()> {
    // Example 26-51: Nested Links Displayed to Subitem
    let expr = r#"<math><mfrac><mrow><mn>9</mn>
        <mo form="postfix" stretchy="false" lspace="0em" rspace="0em">!</mo></mrow><mrow><mn>3</mn>
        <mo form="postfix" stretchy="false">!</mo><mn>6</mn>
        <mo form="postfix" stretchy="false" lspace="0em" rspace="0em">!</mo></mrow></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠔⠯⠌⠒⠯⠖⠯⠼")?;
    return Ok(());
}

#[test]
fn ex_26_51_2() -> Result<()> {
    // Example 26-51: Nested Links Displayed to Subitem (part 2)
    let expr = r#"<math><mrow><mfrac><mrow><mn>9</mn>
        <mo form="postfix" stretchy="false" lspace="0em" rspace="0em">!</mo></mrow><mrow><mn>3</mn>
        <mo form="postfix" stretchy="false">!</mo><mn>6</mn>
        <mo form="postfix" stretchy="false" lspace="0em" rspace="0em">!</mo></mrow></mfrac><mo>=</mo>
        <mfrac><mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>9</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>8</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>7</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow>
        <mrow><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>3</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>2</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow>
        <mrow><mo fence="true" form="prefix" stretchy="false">(</mo><mn>1</mn>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow></mrow></mfrac><mo>=</mo>
        <mfrac><mn>504</mn><mn>6</mn></mfrac><mo>=</mo><mn>84</mn></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠔⠯⠌⠒⠯⠖⠯⠼⠀⠨⠅⠀⠹⠷⠔⠾⠷⠦⠾⠷⠶⠾⠌⠷⠒⠾⠷⠆⠾⠷⠂⠾⠼⠀⠨⠅⠀⠹⠢⠴⠲⠌⠖⠼⠀⠨⠅⠀⠼⠦⠲")?;
    return Ok(());
}

#[test]
fn ex_26_52() -> Result<()> {
    // Example 26-52: Nested Links with Runover in Anchor
    let expr = r#"<math><mrow><mn>8</mn><msup><mi>x</mi><mn>2</mn></msup><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠼⠦⠭⠘⠆⠐⠽")?;
    return Ok(());
}

#[test]
fn ex_26_52_2() -> Result<()> {
    // Example 26-52: Nested Links with Runover in Anchor (part 2)
    let expr = r#"<math><mrow><mfrac><mrow><mn>24</mn><msup><mi>x</mi><mn>3</mn></msup><msup><mi>y</mi><mn>2</mn></msup>
        <mo>+</mo><mn>16</mn><msup><mi>x</mi><mn>2</mn></msup><msup><mi>y</mi><mn>2</mn></msup><mo>−</mo><mn>4</mn>
        <msup><mi>x</mi><mn>2</mn></msup><msup><mi>y</mi><mn>3</mn></msup></mrow><mrow><mn>8</mn>
        <msup><mi>x</mi><mn>2</mn></msup><mi>y</mi></mrow></mfrac><mo>=</mo><mfrac><mrow><mn>24</mn>
        <msup><mi>x</mi><mn>3</mn></msup><msup><mi>y</mi><mn>2</mn></msup></mrow><mrow><mn>8</mn>
        <msup><mi>x</mi><mn>2</mn></msup><mi>y</mi></mrow></mfrac><mo>+</mo><mfrac><mrow><mn>16</mn>
        <msup><mi>x</mi><mn>2</mn></msup><msup><mi>y</mi><mn>2</mn></msup></mrow><mrow><mn>8</mn>
        <msup><mi>x</mi><mn>2</mn></msup><mi>y</mi></mrow></mfrac><mo>−</mo><mfrac><mrow><mn>4</mn>
        <msup><mi>x</mi><mn>2</mn></msup><msup><mi>y</mi><mn>3</mn></msup></mrow><mrow><mn>8</mn>
        <msup><mi>x</mi><mn>2</mn></msup><mi>y</mi></mrow></mfrac><mo>=</mo><mn>3</mn><mi>x</mi><mi>y</mi><mo>+</mo>
        <mn>2</mn><mi>y</mi><mo>−</mo><mfrac><msup><mi>y</mi><mn>2</mn></msup><mn>2</mn></mfrac></mrow></math>"#;
    test_braille("Nemeth", expr, "⠹⠆⠲⠭⠘⠒⠐⠽⠘⠆⠐⠬⠂⠖⠭⠘⠆⠐⠽⠘⠆⠐⠤⠲⠭⠘⠆⠐⠽⠘⠒⠐⠌⠦⠭⠘⠆⠐⠽⠼⠀⠨⠅⠀⠹⠆⠲⠭⠘⠒⠐⠽⠘⠆⠐⠌⠦⠭⠘⠆⠐⠽⠼⠬⠹⠂⠖⠭⠘⠆⠐⠽⠘⠆⠐⠌⠦⠭⠘⠆⠐⠽⠼⠤⠹⠲⠭⠘⠆⠐⠽⠘⠒⠐⠌⠦⠭⠘⠆⠐⠽⠼⠀⠨⠅⠀⠼⠒⠭⠽⠬⠆⠽⠤⠹⠽⠘⠆⠐⠌⠆⠼")?;
    return Ok(());
}

#[test]
fn ex_26_53() -> Result<()> {
    // Example 26-53: Itemized Nested Linked Expression
    let expr = r#"<math><mrow><msup><mrow><mo fence="true" form="prefix" stretchy="true">(</mo>
        <mfrac><mrow><msup><mi>y</mi><mn>2</mn></msup><msup><mi>y</mi><mn>5</mn></msup></mrow>
        <msup><mi>y</mi><mn>4</mn></msup></mfrac><mo fence="true" form="postfix" stretchy="true">)</mo></mrow>
        <mn>3</mn></msup><mo>=</mo><msup><mrow><mo fence="true" form="prefix" stretchy="true">(</mo>
        <mfrac><msup><mi>y</mi><mrow><mn>2</mn><mo>+</mo><mn>5</mn></mrow></msup>
        <msup><mi>y</mi><mn>4</mn></msup></mfrac><mo fence="true" form="postfix" stretchy="true">)</mo></mrow>
        <mn>3</mn></msup><mo>=</mo><msup><mrow><mo fence="true" form="prefix" stretchy="true">(</mo>
        <mfrac><msup><mi>y</mi><mn>7</mn></msup><msup><mi>y</mi><mn>4</mn></msup></mfrac>
        <mo fence="true" form="postfix" stretchy="true">)</mo></mrow><mn>3</mn></msup><mo>=</mo>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo>
        <msup><mi>y</mi><mrow><mn>7</mn><mo>−</mo><mn>4</mn></mrow></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>3</mn></msup><mo>=</mo>
        <msup><mrow><mo fence="true" form="prefix" stretchy="false">(</mo><msup><mi>y</mi><mn>3</mn></msup>
        <mo fence="true" form="postfix" stretchy="false">)</mo></mrow><mn>3</mn></msup><mo>=</mo>
        <msup><mi>y</mi><mrow><mn>3</mn><mo>⋅</mo><mn>3</mn></mrow></msup><mo>=</mo>
        <msup><mi>y</mi><mn>9</mn></msup></mrow></math>"#;
    test_braille("Nemeth", expr, "⠷⠹⠽⠘⠆⠐⠽⠘⠢⠐⠌⠽⠘⠲⠐⠼⠾⠘⠒⠀⠨⠅⠀⠷⠹⠽⠘⠆⠬⠢⠐⠌⠽⠘⠲⠐⠼⠾⠘⠒⠀⠨⠅⠀⠷⠹⠽⠘⠶⠐⠌⠽⠘⠲⠐⠼⠾⠘⠒⠀⠨⠅⠀⠷⠽⠘⠶⠤⠲⠐⠾⠘⠒⠀⠨⠅⠀⠷⠽⠘⠒⠐⠾⠘⠒⠀⠨⠅⠀⠽⠘⠒⠡⠒⠀⠨⠅⠀⠽⠘⠔")?;
    return Ok(());
}

#[test]
fn ex_26_70() -> Result<()> {
    // Example 26-70: Embedded Matrix
    let expr = r#"<math><mrow><mi>M</mi><mo>=</mo><mrow><mo fence="true" form="prefix" stretchy="true">[</mo>
        <mtable><mtr><mtd><mn>3</mn></mtd>
        <mtd><mrow><mo form="prefix" stretchy="false">−</mo><mn>1</mn></mrow></mtd></mtr></mtable>
        <mo fence="true" form="postfix" stretchy="true">]</mo></mrow></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠍⠀⠨⠅⠀⠈⠷⠼⠒⠀⠤⠼⠂⠈⠾")?;
    return Ok(());
}

#[test]
fn ex_26_73_3() -> Result<()> {
    // Example 26-73: Theorem with Auxiliary Captions (part 3)
    let expr = r#"<math><mrow><mi>∠</mi><mi>x</mi><mo>=</mo><mi>∠</mi><mi>y</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠭⠀⠨⠅⠀⠫⠪⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_26_73_4() -> Result<()> {
    // Example 26-73: Theorem with Auxiliary Captions (part 4)
    let expr = r#"<math><mrow><mi>A</mi><mi>B</mi><mo>∥</mo><mi>C</mi><mi>D</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠠⠃⠀⠫⠇⠀⠠⠉⠠⠙")?;
    return Ok(());
}

#[test]
fn ex_26_74_3() -> Result<()> {
    // Example 26-74: Two-Column Proof (part 3)
    let expr = r#"<math><mrow><mi>m</mi><mi>∠</mi><mi>x</mi><mo>=</mo><mi>m</mi><mi>∠</mi><mi>b</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠍⠫⠪⠀⠭⠀⠨⠅⠀⠍⠫⠪⠀⠃")?;
    return Ok(());
}

#[test]
fn ex_26_74_4() -> Result<()> {
    // Example 26-74: Two-Column Proof (part 4)
    let expr = r#"<math><mrow><mi>m</mi><mi>∠</mi><mi>x</mi><mo>=</mo><mi>m</mi><mi>∠</mi><mi>a</mi></mrow></math>"#;
    test_braille("Nemeth", expr, "⠍⠫⠪⠀⠭⠀⠨⠅⠀⠍⠫⠪⠀⠁")?;
    return Ok(());
}
