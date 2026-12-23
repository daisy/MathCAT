// Examples from the Nemeth Braille Code for Mathematics and Science Notation, 2022 Revision (BANA),
// https://www.brailleauthority.org/sites/default/files/2024-02/Nemeth_2022.pdf (used with permission).
// The examples are numbered as in the book. Only the math is tested: the braille between the opening and
// closing Nemeth indicators, without them and without the UEB text around them. Spatial layouts are not
// here, and braille that runs over onto another line in the book is on one line.
// This file was generated from the book by a script that is not in the repo; fix a test's MathML by hand only
// when the generated MathML doesn't match the print.
// Many tests have the same MathML as the test with the same name in nemeth_2022.rs (from Temml). They are ignored as
// duplicates. An mrow around the whole expression doesn't count as a difference, but KaTeX's TeX annotation does because
// MathCAT uses it to detect KaTeX and then makes repairs that it doesn't make for other MathML.
use crate::common::*;
use anyhow::Result;

#[test]
fn ex_3_2() -> Result<()> {
    // Example 3-2: American Usage of Comma and Decimal [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">$</mi><mn>1,378.07</mn></mrow>
        <annotation encoding="application/x-tex">\$1{,}378.07</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠂⠠⠒⠶⠦⠨⠴⠶")?;
    return Ok(());
}

#[test]
fn ex_3_3() -> Result<()> {
    // Example 3-3: European Usage of Comma and Decimal [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">£</mi><mn>1.378,07</mn></mrow>
        <annotation encoding="application/x-tex">£1.378{,}07</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠇⠂⠨⠒⠶⠦⠠⠴⠶")?;
    return Ok(());
}

#[test]
fn ex_3_4() -> Result<()> {
    // Example 3-4: Numeric Comma [katex]
    let expr = r#"<math><semantics><mrow><mn>1,478.00</mn></mrow>
        <annotation encoding="application/x-tex">1{,}478.00</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠠⠲⠶⠦⠨⠴⠴")?;
    return Ok(());
}

#[test]
fn ex_3_5() -> Result<()> {
    // Example 3-5: Numeric Decimal Point [katex]
    let expr = r#"<math><semantics><mrow><mn>.35</mn></mrow>
        <annotation encoding="application/x-tex">.35</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠒⠢")?;
    return Ok(());
}

#[test]
fn ex_3_6() -> Result<()> {
    // Example 3-6: Numeric Decimal Point [katex]
    let expr = r#"<math><semantics><mrow><mn>3.14</mn></mrow>
        <annotation encoding="application/x-tex">3.14</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠂⠲")?;
    return Ok(());
}

#[test]
fn ex_3_7() -> Result<()> {
    // Example 3-7: Numeric Decimal Point [katex]
    let expr = r#"<math><semantics><mrow><mn>.2</mn><msub><mi>a</mi><mn>1</mn></msub><msub><mi>a</mi><mn>2</mn></msub>
        <msub><mi>a</mi><mn>3</mn></msub></mrow>
        <annotation encoding="application/x-tex">.2a_1a_2a_3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠆⠁⠂⠁⠆⠁⠒")?;
    return Ok(());
}

#[test]
fn ex_3_8() -> Result<()> {
    // Example 3-8: Non-numeric Decimal Point [katex]
    let expr = r#"<math><semantics><mrow><mn>1.</mn><msub><mi>a</mi><mn>1</mn></msub><msub><mi>a</mi><mn>2</mn></msub>
        <msub><mi>a</mi><mn>3</mn></msub></mrow>
        <annotation encoding="application/x-tex">1.a_1a_2a_3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠐⠁⠂⠁⠆⠁⠒")?;
    return Ok(());
}

#[test]
fn ex_3_9() -> Result<()> {
    // Example 3-9: Numeric and Non-numeric Decimal Points [katex]
    let expr = r#"<math><semantics><mrow><mn>.1</mn><mo>+</mo><mn>.2</mn><mo>=</mo><mi mathvariant="normal">.</mi>
        <munder accentunder="true"><mspace width="2em"/><mo stretchy="true">‾</mo></munder></mrow>
        <annotation encoding="application/x-tex">.1+.2=.\underline{\qquad}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠂⠬⠨⠆⠀⠨⠅⠀⠨⠐⠤⠤⠤⠤")?;
    return Ok(());
}

#[test]
fn ex_3_10() -> Result<()> {
    // Example 3-10: Numeric and Non-numeric Decimal Points [katex]
    let expr = r#"<math><semantics><mrow><mn>1.2</mn><mo>+</mo><mn>1.4</mn><mo>=</mo><mn>2.</mn>
        <munder accentunder="true"><mo stretchy="false" lspace="0em" rspace="0em">?</mo>
        <mo stretchy="true">‾</mo></munder></mrow>
        <annotation encoding="application/x-tex">1.2+1.4=2.\underline{?}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠆⠬⠂⠨⠲⠀⠨⠅⠀⠼⠆⠨⠐⠿")?;
    return Ok(());
}

#[test]
fn ex_3_11() -> Result<()> {
    // Example 3-11: Negative Number [katex]
    let expr = r#"<math><semantics><mrow><mo>−</mo><mn>1</mn></mrow>
        <annotation encoding="application/x-tex">-1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠤⠼⠂")?;
    return Ok(());
}

#[test]
fn ex_3_12() -> Result<()> {
    // Example 3-12: Negative Decimal Number [katex]
    let expr = r#"<math><semantics><mrow><mo>−</mo><mn>.3</mn></mrow>
        <annotation encoding="application/x-tex">-.3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠤⠼⠨⠒")?;
    return Ok(());
}

#[test]
fn ex_3_13() -> Result<()> {
    // Example 3-13: Number Not Requiring a Numeric Indicator [katex]
    let expr = r#"<math><semantics><mrow><mo>+</mo><mn>3</mn></mrow>
        <annotation encoding="application/x-tex">+3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠬⠒")?;
    return Ok(());
}

#[test]
fn ex_3_14() -> Result<()> {
    // Example 3-14: Numbers Preceded by a Space [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mo>+</mo><mi>x</mi><mo>+</mo><mi>y</mi><mo>=</mo><mn>0</mn></mrow>
        <annotation encoding="application/x-tex">1+x+y=0</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠬⠭⠬⠽⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_3_15() -> Result<()> {
    // Example 3-15: Number Preceded by a Space [katex]
    let expr = r#"<math><semantics><mrow><mi>y</mi><mo>=</mo><mn>2</mn><mi>sin</mi><mo>⁡</mo><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">y=2\sin x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠽⠀⠨⠅⠀⠼⠆⠎⠊⠝⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_3_16() -> Result<()> {
    // Example 3-16: Number Preceded by a Space and a Minus Sign [katex]
    let expr = r#"<math><semantics><mrow><mi>H</mi><mo>=</mo><mfrac><mn>12</mn><mrow><mi>N</mi>
        <mo stretchy="false">(</mo><mi>N</mi><mo>+</mo><mn>1</mn><mo stretchy="false">)</mo></mrow></mfrac>
        <mrow><mo fence="true">(</mo>
        <mfrac><msubsup><mi>R</mi><mn>1</mn><mn>2</mn></msubsup><msub><mi>n</mi><mn>1</mn></msub></mfrac><mo>+</mo>
        <mfrac><msubsup><mi>R</mi><mn>2</mn><mn>2</mn></msubsup><msub><mi>n</mi><mn>2</mn></msub></mfrac><mo>+</mo>
        <mo>…</mo><mo>+</mo>
        <mfrac><msubsup><mi>R</mi><mi>k</mi><mn>2</mn></msubsup><msub><mi>n</mi><mi>k</mi></msub></mfrac>
        <mo fence="true">)</mo></mrow><mo>−</mo><mn>3</mn><mo stretchy="false">(</mo><mi>N</mi><mo>+</mo><mn>1</mn>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">H=\frac{12}{N(N+1)}\left(\frac{R_1^2}{n_1}+\frac{R_2^2}{n_2}+\ldots+\frac{R_k^2}{n_k}\right)-3(N+1)</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠓⠀⠨⠅⠀⠹⠂⠆⠌⠠⠝⠷⠠⠝⠬⠂⠾⠼⠷⠹⠠⠗⠂⠘⠆⠐⠌⠝⠂⠼⠬⠹⠠⠗⠆⠘⠆⠐⠌⠝⠆⠼⠬⠀⠄⠄⠄⠀⠬⠹⠠⠗⠰⠅⠘⠆⠐⠌⠝⠰⠅⠐⠼⠾⠤⠒⠷⠠⠝⠬⠂⠾")?;
    return Ok(());
}

#[test]
fn ex_3_17() -> Result<()> {
    // Example 3-17: Number Preceded by a Space [katex]
    let expr = r#"<math><semantics><mrow><mi>y</mi><mo>=</mo>
        <mfrac><mrow><msup><mrow><mi>sin</mi><mo>⁡</mo></mrow><mn>2</mn></msup><mi>x</mi></mrow><mrow><mi>cos</mi>
        <mo>⁡</mo><mn>2</mn><mi>x</mi></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">y=\frac{\sin^2 x}{\cos 2x}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠽⠀⠨⠅⠀⠹⠎⠊⠝⠘⠆⠀⠭⠌⠉⠕⠎⠀⠼⠆⠭⠼")?;
    return Ok(());
}

#[test]
fn ex_3_18() -> Result<()> {
    // Example 3-18: Function Name in an Enclosed List [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>3</mn><mi>sin</mi><mo>⁡</mo>
        <msup><mn>30</mn><mo>∘</mo></msup><mo separator="true">,</mo><mn>3</mn><mi>cos</mi><mo>⁡</mo>
        <msup><mn>60</mn><mo>∘</mo></msup><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(3\sin 30^\circ, 3\cos 60^\circ)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠒⠎⠊⠝⠀⠼⠒⠴⠘⠨⠡⠠⠀⠒⠉⠕⠎⠀⠼⠖⠴⠘⠨⠡⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_3_19() -> Result<()> {
    // Example 3-19: Number Preceded by a Space [katex]
    let expr = r#"<math><semantics><mrow><mi>sin</mi><mo>⁡</mo><mn>1</mn></mrow>
        <annotation encoding="application/x-tex">\sin 1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn ex_3_20() -> Result<()> {
    // Example 3-20: Number Preceded by a Space [katex]
    let expr = r#"<math><semantics><mrow><msup><mrow><mi>sin</mi><mo>⁡</mo></mrow><mn>2</mn></msup><mn>2</mn>
        <mi>x</mi></mrow><annotation encoding="application/x-tex">\sin^2 2x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠘⠆⠀⠼⠆⠭")?;
    return Ok(());
}

#[test]
fn ex_3_21() -> Result<()> {
    // Example 3-21: Number Preceded by a Space [katex]
    let expr = r#"<math><semantics><mrow><mn>0.333</mn><mo>…</mo><mn>3</mn><mo>…</mo></mrow>
        <annotation encoding="application/x-tex">0.333\ldots 3\ldots</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠴⠨⠒⠒⠒⠀⠄⠄⠄⠀⠼⠒⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_3_22() -> Result<()> {
    // Example 3-22: Number Preceded by a Space [katex]
    let expr = r#"<math><semantics><mrow><msub><mrow><mi>log</mi><mo>⁡</mo></mrow><mn>10</mn></msub><mn>2</mn></mrow>
        <annotation encoding="application/x-tex">\log_{10} 2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠇⠕⠛⠂⠴⠀⠼⠆")?;
    return Ok(());
}

#[test]
fn ex_3_23() -> Result<()> {
    // Example 3-23: Number Preceded by a Space [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∠</mi><mn>1</mn></mrow>
        <annotation encoding="application/x-tex">\angle 1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn ex_3_24() -> Result<()> {
    // Example 3-24: Equation within Grouping Symbols [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>x</mi><mo>=</mo><mn>0</mn>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(x=0)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠀⠨⠅⠀⠼⠴⠾")?;
    return Ok(());
}

#[test]
fn ex_3_25() -> Result<()> {
    // Example 3-25: Simple Equation [katex]
    let expr = r#"<math><semantics><mrow><mn>0</mn><mo>=</mo><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">0=x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠴⠀⠨⠅⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_3_28() -> Result<()> {
    // Example 3-28: Decimal Number Following a Quotation Mark [katex]
    let expr = r#"<math><semantics><mrow><mtext>“</mtext><mn>.5</mn><mtext> oz.”</mtext></mrow>
        <annotation encoding="application/x-tex">\text{“}.5\text{ oz.”}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠦⠼⠨⠢⠀⠕⠵⠲⠴")?;
    return Ok(());
}

#[test]
fn ex_3_29() -> Result<()> {
    // Example 3-29: Negative Number Following a Quotation Mark [katex]
    let expr = r#"<math><semantics><mrow><mtext>“</mtext><mo>−</mo><mn>4</mn><mtext>”</mtext></mrow>
        <annotation encoding="application/x-tex">\text{“}-4\text{”}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠦⠤⠼⠲⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_3_30() -> Result<()> {
    // Example 3-30: Number Following a Colon in Digital Time [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><mo lspace="0em" rspace="0em">:</mo><mn>30</mn><mo>+</mo><mn>1</mn>
        <mo lspace="0em" rspace="0em">:</mo><mn>15</mn><mo>=</mo><mspace width="2em"/></mrow>
        <annotation encoding="application/x-tex">2{:}30+1{:}15=\qquad</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠸⠒⠼⠒⠴⠬⠂⠸⠒⠼⠂⠢⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_3_31() -> Result<()> {
    // Example 3-31: Number Following a Left Grouping Symbol [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>0</mn><mo>=</mo><mi>x</mi>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(0=x)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠴⠀⠨⠅⠀⠭⠾")?;
    return Ok(());
}

#[test]
fn ex_3_34() -> Result<()> {
    // Example 3-34: Number Following Section Mark [katex]
    let expr = r#"<math><semantics><mrow><mn>3</mn><mi mathvariant="normal">§</mi><mn>4</mn></mrow>
        <annotation encoding="application/x-tex">3\S 4</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠈⠠⠎⠼⠲")?;
    return Ok(());
}

#[test]
fn ex_3_35() -> Result<()> {
    // Example 3-35: Number Following Crosshatch [katex]
    let expr = r#"<math><semantics><mrow><mn>3</mn><mi mathvariant="normal">#</mi><mn>4</mn></mrow>
        <annotation encoding="application/x-tex">3\#4</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠼⠼⠲")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_3_36"]
fn ex_3_36() -> Result<()> {
    // Example 3-36: Number Following Asterisk
    let expr = r#"<math><mn>3</mn><mo>*</mo><mn>4</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠈⠼⠼⠲")?;
    return Ok(());
}

#[test]
fn ex_3_37() -> Result<()> {
    // Example 3-37: Mathematical Number in Boldface Type [katex]
    let expr = r#"<math><semantics><mrow><mn mathvariant="bold">0</mn></mrow>
        <annotation encoding="application/x-tex">\mathbf{0}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠼⠴")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_3_38"]
fn ex_3_38() -> Result<()> {
    // Example 3-38: Mathematical Number in Script Type
    let expr = r#"<math><mn mathvariant="script">2</mn></math>"#;
    test_braille("Nemeth", expr, "⠈⠼⠆")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_3_40"]
fn ex_3_40() -> Result<()> {
    // Example 3-40: Number with Two Different Typeforms
    let expr = r#"<math><mn mathvariant="italic">43</mn><mn>56</mn></math>"#;
    test_braille("Nemeth", expr, "⠨⠼⠲⠒⠼⠢⠖")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_3_41"]
fn ex_3_41() -> Result<()> {
    // Example 3-41: Number Within a Circle
    let expr = r#"<math><menclose notation="circle"><mn>5</mn></menclose></math>"#;
    test_braille("Nemeth", expr, "⠫⠉⠸⠫⠼⠢⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_3_42"]
fn ex_3_42() -> Result<()> {
    // Example 3-42: Number Within a Square
    let expr = r#"<math><menclose notation="box"><mn>5</mn></menclose></math>"#;
    test_braille("Nemeth", expr, "⠫⠲⠸⠫⠼⠢⠻")?;
    return Ok(());
}

#[test]
fn ex_3_43() -> Result<()> {
    // Example 3-43: Hyphen Between Word and Number [katex]
    let expr = r#"<math><semantics><mrow><mtext>Guanosine-</mtext>
        <msup><mn>5</mn><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup>
        <mtext>-Diphosphate</mtext></mrow>
        <annotation encoding="application/x-tex">\text{Guanosine}\text{-}5&#x27;\text{-}\text{Diphosphate}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠛⠥⠁⠝⠕⠎⠊⠝⠑⠤⠼⠢⠄⠤⠠⠙⠊⠏⠓⠕⠎⠏⠓⠁⠞⠑")?;
    return Ok(());
}

#[test]
fn ex_3_44() -> Result<()> {
    // Example 3-44: Hyphen Between Abbreviation and Number [katex]
    let expr = r#"<math><semantics><mrow><mn>4.5</mn><mtext> mL-</mtext><mn>5.3</mn><mtext> mL</mtext></mrow>
        <annotation encoding="application/x-tex">4.5\text{ mL}\text{-}5.3\text{ mL}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠨⠢⠀⠍⠠⠇⠤⠼⠢⠨⠒⠀⠍⠠⠇")?;
    return Ok(());
}

#[test]
fn ex_3_45() -> Result<()> {
    // Example 3-45: Hyphen Between Punctuation and Number [katex]
    let expr = r#"<math><semantics><mrow><mtext>“</mtext><mn>3.5</mn><mtext>”-“</mtext><mn>4.5</mn>
        <mtext>”</mtext></mrow>
        <annotation encoding="application/x-tex">\text{“}3.5\text{”}\text{-}\text{“}4.5\text{”}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠦⠼⠒⠨⠢⠸⠴⠤⠦⠼⠲⠨⠢⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_3_46() -> Result<()> {
    // Example 3-46: Hyphen Between Grouping Signs [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>3.5</mn><mo stretchy="false">)</mo><mo>−</mo>
        <mo stretchy="false">(</mo><mn>4.5</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(3.5)-(4.5)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠒⠨⠢⠾⠤⠷⠲⠨⠢⠾")?;
    return Ok(());
}

#[test]
fn ex_3_47() -> Result<()> {
    // Example 3-47: Division of a Long Number with No Commas [katex]
    let expr = r#"<math><semantics><mrow><mn>0.123456789101112131415161718192021222324</mn><mo>…</mo></mrow>
        <annotation encoding="application/x-tex">0.123456789101112131415161718192021222324\ldots</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠴⠨⠂⠆⠒⠲⠢⠖⠶⠦⠔⠂⠴⠂⠂⠂⠆⠂⠒⠂⠲⠂⠢⠂⠖⠂⠶⠂⠦⠂⠔⠆⠴⠆⠂⠆⠆⠆⠒⠆⠲⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_3_48() -> Result<()> {
    // Example 3-48: Division of a Long Number with Commas [katex]
    let expr = r#"<math><semantics><mrow><mi>y</mi><mo>=</mo><mn>123,456,789,123,456,789,123,456,789</mn></mrow>
        <annotation encoding="application/x-tex">y=123{,}456{,}789{,}123{,}456{,}789{,}123{,}456{,}789</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠽⠀⠨⠅⠀⠼⠂⠆⠒⠠⠲⠢⠖⠠⠶⠦⠔⠠⠂⠆⠒⠠⠲⠢⠖⠠⠶⠦⠔⠠⠂⠆⠒⠠⠲⠢⠖⠠⠶⠦⠔")?;
    return Ok(());
}

#[test]
fn ex_3_49() -> Result<()> {
    // Example 3-49: Number Follows a Plus Sign [katex]
    let expr = r#"<math><semantics><mrow><mo>+</mo><mn>3</mn></mrow>
        <annotation encoding="application/x-tex">+3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠬⠒")?;
    return Ok(());
}

#[test]
fn ex_3_50() -> Result<()> {
    // Example 3-50: Number Follows Superscript Indicator [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">x^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_3_51() -> Result<()> {
    // Example 3-51: Number Follows Fraction Indicator [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>3</mn><mi>x</mi></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{3}{x}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠒⠌⠭⠼")?;
    return Ok(());
}

#[test]
fn ex_3_52() -> Result<()> {
    // Example 3-52: Number Follows Multipurpose Indicator [katex]
    let expr = r#"<math><semantics><mrow><mi>r</mi><mn>5</mn></mrow>
        <annotation encoding="application/x-tex">r5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠗⠐⠢")?;
    return Ok(());
}

#[test]
fn ex_3_53() -> Result<()> {
    // Example 3-53: Number is Unspaced in a Math Expression [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>−</mo><mn>5</mn></mrow>
        <annotation encoding="application/x-tex">x-5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠤⠢")?;
    return Ok(());
}

#[test]
fn ex_3_54() -> Result<()> {
    // Example 3-54: Second Number is Unspaced in Math Expression [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><mo>×</mo><mn>4</mn></mrow>
        <annotation encoding="application/x-tex">2\times 4</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠈⠡⠲")?;
    return Ok(());
}

#[test]
fn ex_3_60() -> Result<()> {
    // Example 3-60: Numbers Grouped by Spacing [katex]
    let expr = r#"<math><semantics><mrow>
        <mfrac><mrow><mn>3</mn><mtext> </mtext><mn>888</mn><mtext> </mtext><mn>885</mn></mrow><mn>11</mn></mfrac>
        <mo>=</mo><mn>353</mn><mtext> </mtext><mn>535</mn></mrow>
        <annotation encoding="application/x-tex">\frac{3\:888\:885}{11}=353\:535</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠒⠀⠦⠦⠦⠀⠦⠦⠢⠌⠂⠂⠼⠀⠨⠅⠀⠼⠒⠢⠒⠀⠢⠒⠢")?;
    return Ok(());
}

#[test]
fn ex_3_61() -> Result<()> {
    // Example 3-61: Decimal Number Grouped by Spacing [katex]
    let expr = r#"<math><semantics><mrow><mi>π</mi><mo>=</mo><mn>3.14159</mn><mtext> </mtext><mn>26535</mn>
        <mo>…</mo></mrow>
        <annotation encoding="application/x-tex">\pi=3.14159\:26535\ldots</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠏⠀⠨⠅⠀⠼⠒⠨⠂⠲⠂⠢⠔⠀⠆⠖⠢⠒⠢⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_3_62() -> Result<()> {
    // Example 3-62: Partitioned Number with a Runover [katex]
    let expr = r#"<math><semantics><mrow><mn>149</mn><mtext> </mtext><mn>600</mn><mtext> </mtext><mn>000</mn>
        <mtext> </mtext><mn>000</mn><mtext> m</mtext></mrow>
        <annotation encoding="application/x-tex">149\:600\:000\:000\text{ m}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠲⠔⠀⠖⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠰⠍")?;
    return Ok(());
}

#[test]
fn ex_3_62_2() -> Result<()> {
    // Example 3-62: Partitioned Number with a Runover (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mn>0.000</mn><mtext> </mtext><mn>000</mn><mtext> </mtext><mn>000</mn>
        <mtext> </mtext><mn>000</mn><mtext> </mtext><mn>000</mn><mtext> </mtext><mn>000</mn><mtext> </mtext><mn>000</mn>
        <mtext> </mtext><mn>000</mn><mtext> </mtext><mn>000</mn><mtext> </mtext><mn>000</mn><mtext> </mtext><mn>910</mn>
        <mtext> </mtext><mn>9</mn><mtext> kg</mtext></mrow>
        <annotation encoding="application/x-tex">0.000\:000\:000\:000\:000\:000\:000\:000\:000\:000\:910\:9\text{ kg}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠴⠨⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠴⠴⠴⠀⠔⠂⠴⠀⠔⠀⠅⠛")?;
    return Ok(());
}

#[test]
fn ex_3_63() -> Result<()> {
    // Example 3-63: Hyphen Between Numbers [katex]
    let expr = r#"<math><semantics><mrow><mn>6.5</mn><mo>−</mo><mn>7.5</mn><mtext> cc</mtext></mrow>
        <annotation encoding="application/x-tex">6.5-7.5\text{ cc}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠨⠢⠤⠶⠨⠢⠀⠉⠉")?;
    return Ok(());
}

#[test]
fn ex_3_64() -> Result<()> {
    // Example 3-64: Hyphen Between a Symbol and a Number [katex]
    let expr = r#"<math><semantics><mrow><mn>80</mn><mi mathvariant="normal">%</mi><mo>−</mo><mn>90</mn>
        <mi mathvariant="normal">%</mi></mrow>
        <annotation encoding="application/x-tex">80\%-90\%</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠦⠴⠈⠴⠤⠔⠴⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_3_65() -> Result<()> {
    // Example 3-65: Enclosed List [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">[</mo><mn>0</mn><mo separator="true">,</mo><mn>1</mn>
        <mo stretchy="false">]</mo></mrow>
        <annotation encoding="application/x-tex">[0,1]</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠷⠴⠠⠀⠂⠈⠾")?;
    return Ok(());
}

#[test]
fn ex_3_66() -> Result<()> {
    // Example 3-66: Enclosed List [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mo>−</mo><mn>1</mn><mo separator="true">,</mo>
        <mo>−</mo><mn>2</mn><mo separator="true">,</mo><mo>−</mo><mn>3</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(-1,-2,-3)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠤⠂⠠⠀⠤⠆⠠⠀⠤⠒⠾")?;
    return Ok(());
}

#[test]
fn ex_3_67() -> Result<()> {
    // Example 3-67: Enclosed List [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>1</mn><mo>+</mo><mi>h</mi>
        <mo separator="true">,</mo><mn>2</mn><mo>+</mo><mi>k</mi><mo separator="true">,</mo><mn>0</mn>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(1+h,2+k,0)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠂⠬⠓⠠⠀⠆⠬⠅⠠⠀⠴⠾")?;
    return Ok(());
}

#[test]
fn ex_3_68() -> Result<()> {
    // Example 3-68: Enclosed List [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>0</mn><mo separator="true">,</mo><mo>−</mo>
        <mn>1</mn><mo separator="true">,</mo><mo>±</mo><mn>2</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(0,-1,\pm 2)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠴⠠⠀⠤⠂⠠⠀⠬⠤⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_3_69() -> Result<()> {
    // Example 3-69: Enclosed List with Abbreviated Function Names [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>2</mn><mi>sin</mi><mo>⁡</mo>
        <msup><mn>30</mn><mo>∘</mo></msup><mo separator="true">,</mo><mn>3</mn><mi>cos</mi><mo>⁡</mo>
        <msup><mn>60</mn><mo>∘</mo></msup><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(2\sin 30^\circ, 3\cos 60^\circ)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠆⠎⠊⠝⠀⠼⠒⠴⠘⠨⠡⠠⠀⠒⠉⠕⠎⠀⠼⠖⠴⠘⠨⠡⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_3_70() -> Result<()> {
    // Example 3-70: Enclosed List with Runoverb [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>1</mn><mo separator="true">,</mo><mn>2</mn>
        <mo separator="true">,</mo><mn>3</mn><mo separator="true">,</mo><mn>4</mn><mo separator="true">,</mo><mn>5</mn>
        <mo separator="true">,</mo><mn>6</mn><mo separator="true">,</mo><mn>7</mn><mo separator="true">,</mo><mn>8</mn>
        <mo separator="true">,</mo><mn>9</mn><mo separator="true">,</mo><mn>10</mn><mo separator="true">,</mo>
        <mn>11</mn><mo separator="true">,</mo><mn>12</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(1,2,3,4,5,6,7,8,9,10,11,12)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠂⠠⠀⠆⠠⠀⠒⠠⠀⠲⠠⠀⠢⠠⠀⠖⠠⠀⠶⠠⠀⠦⠠⠀⠔⠠⠀⠂⠴⠠⠀⠂⠂⠠⠀⠂⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_3_71() -> Result<()> {
    // Example 3-71: Enclosed List with a Bold Numeral [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>x</mi><mo separator="true">,</mo><mn>7</mn>
        <mo separator="true">,</mo><mn mathvariant="bold">8</mn><mo separator="true">,</mo><mi>y</mi>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(x,7,\mathbf{8},y)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠠⠀⠶⠠⠀⠸⠼⠦⠠⠀⠽⠾")?;
    return Ok(());
}

#[test]
fn ex_3_72() -> Result<()> {
    // Example 3-72: Enclosed List with Letters [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>a</mi><mo separator="true">,</mo><mi>b</mi>
        <mo stretchy="false">]</mo></mrow>
        <annotation encoding="application/x-tex">(a,b]</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠁⠠⠀⠃⠈⠾")?;
    return Ok(());
}

#[test]
fn ex_3_73() -> Result<()> {
    // Example 3-73: Enclosed List with Fractions [katex]
    let expr = r#"<math><semantics><mrow><mo fence="true">(</mo><mfrac><mn>1</mn><mn>4</mn></mfrac>
        <mo separator="true">,</mo><mfrac><mn>1</mn><mn>2</mn></mfrac><mo>+</mo><mi>x</mi><mo separator="true">,</mo>
        <mfrac><mn>3</mn><mn>4</mn></mfrac><mo>+</mo><msup><mi>x</mi><mn>2</mn></msup><mo fence="true">)</mo></mrow>
        <annotation encoding="application/x-tex">\left(\frac{1}{4}, \frac{1}{2}+x, \frac{3}{4}+x^2\right)</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠹⠂⠌⠲⠼⠠⠀⠹⠂⠌⠆⠼⠬⠭⠠⠀⠹⠒⠌⠲⠼⠬⠭⠘⠆⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_3_74() -> Result<()> {
    // Example 3-74: Enclosed List with a Shape and a Function [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">[</mo><mi mathvariant="normal">∠</mi><mn>1</mn>
        <mo separator="true">,</mo><mi>sin</mi><mo>⁡</mo><msup><mn>1</mn><mo>∘</mo></msup>
        <mo stretchy="false">]</mo></mrow>
        <annotation encoding="application/x-tex">[\angle 1, \sin 1^\circ]</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠷⠫⠪⠀⠼⠂⠠⠀⠎⠊⠝⠀⠼⠂⠘⠨⠡⠐⠈⠾")?;
    return Ok(());
}

#[test]
fn ex_3_75() -> Result<()> {
    // Example 3-75: Enclosed List with Letters and an Ellipsis [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>a</mi><mo separator="true">,</mo><mi>b</mi>
        <mo separator="true">,</mo><mo>…</mo><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(a,b,\ldots)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠁⠠⠀⠃⠠⠀⠄⠄⠄⠾")?;
    return Ok(());
}

#[test]
fn ex_3_76() -> Result<()> {
    // Example 3-76: Enclosed List with Omissions [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>x</mi><mo>+</mo><mn>1</mn>
        <mo separator="true">,</mo><mi>x</mi><mo>+</mo><mn>2</mn><mo separator="true">,</mo><mo stretchy="false">?</mo>
        <mo separator="true">,</mo><mo stretchy="false">?</mo><mo separator="true">,</mo><mi>x</mi><mo>+</mo><mn>5</mn>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(x+1,x+2,?,?,x+5)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠬⠂⠠⠀⠭⠬⠆⠠⠀⠿⠠⠀⠿⠠⠀⠭⠬⠢⠾")?;
    return Ok(());
}

#[test]
fn ex_3_83() -> Result<()> {
    // Example 3-83: Contains a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>x</mi><mo>=</mo><mn>1</mn>
        <mo separator="true">,</mo><mn>2</mn><mo separator="true">,</mo><mo>…</mo><mo separator="true">,</mo><mn>10</mn>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(x=1,2,\ldots,10)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠀⠨⠅⠀⠼⠂⠠⠀⠼⠆⠠⠀⠄⠄⠄⠠⠀⠼⠂⠴⠾")?;
    return Ok(());
}

#[test]
fn ex_3_84() -> Result<()> {
    // Example 3-84: Contains a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>a</mi><mo>=</mo><mn>1</mn>
        <mo separator="true">,</mo><mi>b</mi><mo>=</mo><mn>2</mn><mo separator="true">,</mo><mi>c</mi><mo>=</mo>
        <mo>−</mo><mn>4</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(a=1,b=2,c=-4)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠁⠀⠨⠅⠀⠼⠂⠠⠀⠃⠀⠨⠅⠀⠼⠆⠠⠀⠉⠀⠨⠅⠀⠤⠼⠲⠾")?;
    return Ok(());
}

#[test]
fn ex_3_85() -> Result<()> {
    // Example 3-85: Is Not Enclosed in Grouping Signs [katex]
    let expr = r#"<math><semantics><mrow><mo>−</mo><mn>1</mn><mo separator="true">,</mo><mo>−</mo><mi>i</mi>
        <mo separator="true">,</mo><mo>−</mo><mn>2</mn><mo separator="true">,</mo><mo>−</mo><mi>j</mi></mrow>
        <annotation encoding="application/x-tex">-1,-i,-2,-j</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠤⠼⠂⠠⠀⠤⠊⠠⠀⠤⠼⠆⠠⠀⠤⠚")?;
    return Ok(());
}

#[test]
fn ex_3_86() -> Result<()> {
    // Example 3-86: Words in Set Notation [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">{</mo><mtext>Minnesota</mtext><mo separator="true">,</mo>
        <mtext>Wisconsin</mtext><mo separator="true">,</mo><mtext>Iowa</mtext><mo stretchy="false">}</mo></mrow>
        <annotation encoding="application/x-tex">\{\text{Minnesota}, \text{Wisconsin}, \text{Iowa}\}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠠⠍⠊⠝⠝⠑⠎⠕⠞⠁⠂⠀⠠⠺⠊⠎⠉⠕⠝⠎⠊⠝⠂⠀⠠⠊⠕⠺⠁⠨⠾")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_3_87"]
fn ex_3_87() -> Result<()> {
    // Example 3-87: A Base-12 Numeral Using T and E
    let expr = r#"<math><mn>13TE7</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠒⠞⠑⠶")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_3_88"]
fn ex_3_88() -> Result<()> {
    // Example 3-88: A Base-16 Numeral Using E and F
    let expr = r#"<math><mn>3FFE2</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠋⠋⠑⠆")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_3_91"]
fn ex_3_91() -> Result<()> {
    // Example 3-91: Numeric Indicator Used for Numeral "t"
    let expr = r#"<math><mn>t2e4</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠞⠆⠑⠲")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_3_92"]
fn ex_3_92() -> Result<()> {
    // Example 3-92: Letters are Numerals in Base-12
    let expr = r#"<math><mn>3t.t8</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠞⠨⠞⠦")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_3_93"]
fn ex_3_93() -> Result<()> {
    // Example 3-93: Letters are Numerals in Base-16
    let expr = r#"<math><mn>FA9,B7C.0A</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠋⠁⠔⠠⠃⠶⠉⠨⠴⠁")?;
    return Ok(());
}

#[test]
fn ex_3_94() -> Result<()> {
    // Example 3-94: Ordinal Ending in an Equation [katex]
    let expr = r#"<math><semantics><mrow><mtext>first</mtext><mo>=</mo><mn>1</mn><mtext>st</mtext></mrow>
        <annotation encoding="application/x-tex">\text{first}=1\text{st}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠋⠊⠗⠎⠞⠀⠨⠅⠀⠼⠂⠎⠞")?;
    return Ok(());
}

#[test]
fn ex_3_95() -> Result<()> {
    // Example 3-95: Roman Numerals in an Enclosed List [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi mathvariant="normal">I</mi>
        <mo separator="true">,</mo><mrow><mi mathvariant="normal">I</mi><mi mathvariant="normal">I</mi></mrow>
        <mo separator="true">,</mo><mrow><mi mathvariant="normal">I</mi><mi mathvariant="normal">I</mi>
        <mi mathvariant="normal">I</mi></mrow><mo separator="true">,</mo><mrow><mi mathvariant="normal">I</mi>
        <mi mathvariant="normal">V</mi></mrow><mo separator="true">,</mo><mi mathvariant="normal">V</mi>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(\mathrm{I},\mathrm{II},\mathrm{III},\mathrm{IV},\mathrm{V})</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠠⠊⠠⠀⠠⠠⠊⠊⠠⠀⠠⠠⠊⠊⠊⠠⠀⠠⠠⠊⠧⠠⠀⠠⠧⠾")?;
    return Ok(());
}

#[test]
fn ex_3_96() -> Result<()> {
    // Example 3-96: Roman Numerals in an Equation [katex]
    let expr = r#"<math><semantics><mrow><mrow><mi mathvariant="normal">V</mi><mi mathvariant="normal">I</mi>
        <mi mathvariant="normal">I</mi></mrow><mo>+</mo><mi mathvariant="normal">V</mi><mo>=</mo>
        <mrow><mi mathvariant="normal">X</mi><mi mathvariant="normal">I</mi>
        <mi mathvariant="normal">I</mi></mrow></mrow>
        <annotation encoding="application/x-tex">\mathrm{VII}+\mathrm{V}=\mathrm{XII}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠠⠧⠊⠊⠬⠠⠧⠀⠨⠅⠀⠠⠠⠭⠊⠊")?;
    return Ok(());
}

#[test]
fn ex_3_97() -> Result<()> {
    // Example 3-97: Roman Numerals in an Equation [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi mathvariant="normal">I</mi><mo>+</mo>
        <mrow><mi mathvariant="normal">I</mi><mi mathvariant="normal">I</mi></mrow><mo stretchy="false">)</mo><mo>+</mo>
        <mi mathvariant="normal">V</mi><mo>=</mo><mi mathvariant="normal">I</mi><mo>+</mo><mo stretchy="false">(</mo>
        <mrow><mi mathvariant="normal">I</mi><mi mathvariant="normal">I</mi></mrow><mo>+</mo>
        <mi mathvariant="normal">V</mi><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(\mathrm{I}+\mathrm{II})+\mathrm{V}=\mathrm{I}+(\mathrm{II}+\mathrm{V})</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠠⠊⠬⠠⠠⠊⠊⠾⠬⠠⠧⠀⠨⠅⠀⠠⠊⠬⠷⠠⠠⠊⠊⠬⠠⠧⠾")?;
    return Ok(());
}

#[test]
fn ex_3_98() -> Result<()> {
    // Example 3-98: Roman Numeral with a Prime Sign [katex]
    let expr = r#"<math><semantics><mrow><msup><mrow><mi mathvariant="normal">I</mi>
        <mi mathvariant="normal">I</mi></mrow><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup></mrow>
        <annotation encoding="application/x-tex">\mathrm{II}&#x27;</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠠⠊⠊⠄")?;
    return Ok(());
}

#[test]
fn ex_3_99() -> Result<()> {
    // Example 3-99: Roman Numeral with a Bar Over [katex]
    let expr = r#"<math><semantics><mrow>
        <mover accent="true"><mi mathvariant="normal">M</mi><mo stretchy="true">‾</mo></mover></mrow>
        <annotation encoding="application/x-tex">\overline{\mathrm{M}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠍⠱")?;
    return Ok(());
}

#[test]
fn ex_3_100() -> Result<()> {
    // Example 3-100: Roman Numerals in Equations [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">V</mi><mo>=</mo><mn>5</mn><mo separator="true">,</mo>
        <mi mathvariant="normal">L</mi><mo>=</mo><mn>50</mn></mrow>
        <annotation encoding="application/x-tex">\mathrm{V}=5, \mathrm{L}=50</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠧⠀⠨⠅⠀⠼⠢⠠⠀⠠⠇⠀⠨⠅⠀⠼⠢⠴")?;
    return Ok(());
}

#[test]
fn ex_3_101() -> Result<()> {
    // Example 3-101: Roman Numerals as Identifiers [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>4</mn><mn>9</mn></mfrac><mo>⋅</mo>
        <mfrac><mn>1</mn><mn>6</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{4}{9}\cdot\frac{1}{6}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠲⠌⠔⠼⠡⠹⠂⠌⠖⠼")?;
    return Ok(());
}

#[test]
fn ex_3_101_2() -> Result<()> {
    // Example 3-101: Roman Numerals as Identifiers (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>4</mn><mn>9</mn></mfrac><mo>÷</mo>
        <mfrac><mn>1</mn><mn>6</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{4}{9}\div\frac{1}{6}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠲⠌⠔⠼⠨⠌⠹⠂⠌⠖⠼")?;
    return Ok(());
}

#[test]
fn ex_3_102() -> Result<()> {
    // Example 3-102: Lowercase Roman Numerals as Identifiers [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>1</mn><mn>2</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{1}{2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠆⠼")?;
    return Ok(());
}

#[test]
fn ex_3_102_2() -> Result<()> {
    // Example 3-102: Lowercase Roman Numerals as Identifiers (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>5</mn><mn>4</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{5}{4}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠢⠌⠲⠼")?;
    return Ok(());
}

#[test]
fn ex_3_102_3() -> Result<()> {
    // Example 3-102: Lowercase Roman Numerals as Identifiers (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>5</mn><mn>8</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{5}{8}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠢⠌⠦⠼")?;
    return Ok(());
}

#[test]
fn ex_3_102_4() -> Result<()> {
    // Example 3-102: Lowercase Roman Numerals as Identifiers (part 4) [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>5</mn><mn>16</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{5}{16}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠢⠌⠂⠖⠼")?;
    return Ok(());
}

#[test]
fn ex_3_103() -> Result<()> {
    // Example 3-103: Roman Numerals in an Enclosed List [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">[</mo><mi mathvariant="normal">i</mi>
        <mo separator="true">,</mo><mrow><mi mathvariant="normal">i</mi><mi mathvariant="normal">i</mi></mrow>
        <mo separator="true">,</mo><mrow><mi mathvariant="normal">i</mi><mi mathvariant="normal">i</mi>
        <mi mathvariant="normal">i</mi></mrow><mo separator="true">,</mo><mrow><mi mathvariant="normal">i</mi>
        <mi mathvariant="normal">v</mi></mrow><mo separator="true">,</mo><mi mathvariant="normal">v</mi>
        <mo stretchy="false">]</mo></mrow>
        <annotation encoding="application/x-tex">[\mathrm{i}, \mathrm{ii}, \mathrm{iii}, \mathrm{iv}, \mathrm{v}]</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠷⠊⠠⠀⠊⠊⠠⠀⠊⠊⠊⠠⠀⠊⠧⠠⠀⠧⠈⠾")?;
    return Ok(());
}

#[test]
fn ex_3_104() -> Result<()> {
    // Example 3-104: Roman Numerals in an Equation [katex]
    let expr = r#"<math><semantics><mrow><mrow><mi mathvariant="normal">v</mi><mi mathvariant="normal">i</mi></mrow>
        <mo>+</mo><mrow><mi mathvariant="normal">i</mi><mi mathvariant="normal">v</mi></mrow><mo>=</mo>
        <mi mathvariant="normal">x</mi></mrow>
        <annotation encoding="application/x-tex">\mathrm{vi}+\mathrm{iv}=\mathrm{x}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠧⠊⠬⠊⠧⠀⠨⠅⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_3_105() -> Result<()> {
    // Example 3-105: Roman Numerals in Equations [katex]
    let expr = r#"<math><semantics><mrow><mi>i</mi><mo>=</mo><mn>1</mn><mo separator="true">,</mo><mi>v</mi><mo>=</mo>
        <mn>5</mn></mrow><annotation encoding="application/x-tex">i=1, v=5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠊⠀⠨⠅⠀⠼⠂⠠⠀⠧⠀⠨⠅⠀⠼⠢")?;
    return Ok(());
}

#[test]
fn ex_3_105_1() -> Result<()> {
    // Example 3-105: Roman Numerals in Equations (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>=</mo><mn>10</mn></mrow>
        <annotation encoding="application/x-tex">x=10</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠨⠅⠀⠼⠂⠴")?;
    return Ok(());
}

#[test]
fn ex_3_110() -> Result<()> {
    // Example 3-110: Large Number Grouped by Spacing [katex]
    let expr = r#"<math><semantics><mrow><mi>c</mi><mo>=</mo><mn>299</mn><mtext> </mtext><mn>792</mn><mtext> </mtext>
        <mn>458</mn><mtext> </mtext><mi mathvariant="normal">m</mi><mi mathvariant="normal">/</mi>
        <mi mathvariant="normal">s</mi></mrow>
        <annotation encoding="application/x-tex">c=299\:792\:458\,\mathrm{m}/\mathrm{s}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠉⠀⠨⠅⠀⠼⠆⠔⠔⠀⠶⠔⠆⠀⠲⠢⠦⠀⠰⠍⠸⠌⠰⠎")?;
    return Ok(());
}

#[test]
fn ex_4_2() -> Result<()> {
    // Example 4-2: Abbreviated Function Names within Text [katex]
    let expr = r#"<math><semantics><mrow><mi>sin</mi><mo>⁡</mo></mrow>
        <annotation encoding="application/x-tex">\sin</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝")?;
    return Ok(());
}

#[test]
fn ex_4_2_2() -> Result<()> {
    // Example 4-2: Abbreviated Function Names within Text (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi>cos</mi><mo>⁡</mo></mrow>
        <annotation encoding="application/x-tex">\cos</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠉⠕⠎")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_4_3"]
fn ex_4_3() -> Result<()> {
    // Example 4-3: Chemical Element Symbol
    let expr = r#"<math><mi mathvariant="normal" intent=":chemical-element">C</mi></math>"#;
    test_braille("Nemeth", expr, "⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_4_3_2() -> Result<()> {
    // Example 4-3: Chemical Element Symbol (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">A</mi><mi mathvariant="normal">g</mi></mrow>
        <annotation encoding="application/x-tex">\mathrm{Ag}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠛")?;
    return Ok(());
}

#[test]
fn ex_4_3_3() -> Result<()> {
    // Example 4-3: Chemical Element Symbol (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">B</mi><mi mathvariant="normal">r</mi></mrow>
        <annotation encoding="application/x-tex">\mathrm{Br}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠃⠗")?;
    return Ok(());
}

#[test]
fn ex_4_4() -> Result<()> {
    // Example 4-4: Fraction [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mi mathvariant="normal">/</mi><mn>2</mn></mrow>
        <annotation encoding="application/x-tex">1/2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠆")?;
    return Ok(());
}

#[test]
fn ex_4_5() -> Result<()> {
    // Example 4-5: Fraction [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>9</mn><mn>10</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{9}{10}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠔⠌⠂⠴⠼")?;
    return Ok(());
}

#[test]
fn ex_4_6() -> Result<()> {
    // Example 4-6: More than One Letter (in Technical Context) [katex]
    let expr = r#"<math><semantics><mrow><mi>A</mi><mi>B</mi><mi>C</mi></mrow>
        <annotation encoding="application/x-tex">ABC</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠠⠃⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_4_6_2() -> Result<()> {
    // Example 4-6: More than One Letter (in Technical Context) (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">xy</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠽")?;
    return Ok(());
}

#[test]
fn ex_4_6_3() -> Result<()> {
    // Example 4-6: More than One Letter (in Technical Context) (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mi>y</mi><mtext>-coordinate</mtext></mrow>
        <annotation encoding="application/x-tex">xy\text{-coordinate}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠽⠤⠉⠕⠕⠗⠙⠊⠝⠁⠞⠑")?;
    return Ok(());
}

#[test]
fn ex_4_6_4() -> Result<()> {
    // Example 4-6: More than One Letter (in Technical Context) (part 4) [katex]
    let expr = r#"<math><semantics><mrow><mi>b</mi><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">bx</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠃⠭")?;
    return Ok(());
}

#[test]
fn ex_4_7() -> Result<()> {
    // Example 4-7: Letter with Shape or Abbreviated Function Name [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∠</mi><mi>B</mi></mrow>
        <annotation encoding="application/x-tex">\angle B</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_4_7_2() -> Result<()> {
    // Example 4-7: Letter with Shape or Abbreviated Function Name (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi>log</mi><mo>⁡</mo><mi>a</mi></mrow>
        <annotation encoding="application/x-tex">\log a</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠇⠕⠛⠀⠁")?;
    return Ok(());
}

#[test]
fn ex_4_8() -> Result<()> {
    // Example 4-8: Freestanding Percent Sign in Narrative [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">%</mi></mrow>
        <annotation encoding="application/x-tex">\%</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_4_9() -> Result<()> {
    // Example 4-9: Degree Sign [katex]
    let expr = r#"<math><semantics><mrow><msup><mrow></mrow><mo>∘</mo></msup><mi mathvariant="normal">F</mi></mrow>
        <annotation encoding="application/x-tex">{}^\circ\mathrm{F}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠘⠨⠡⠐⠠⠋")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_4_10"]
fn ex_4_10() -> Result<()> {
    // Example 4-10: Prime
    let expr = r#"<math><mo>′</mo></math>"#;
    test_braille("Nemeth", expr, "⠄")?;
    return Ok(());
}

#[test]
fn ex_4_10_2() -> Result<()> {
    // Example 4-10: Prime (part 2) [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mn>6</mn><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup></mrow>
        <annotation encoding="application/x-tex">6&#x27;</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠄")?;
    return Ok(());
}

#[test]
fn ex_4_11() -> Result<()> {
    // Example 4-11: Dollar Sign [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">$</mi><mn>20</mn></mrow>
        <annotation encoding="application/x-tex">\$20</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠆⠴")?;
    return Ok(());
}

#[test]
fn ex_4_12() -> Result<()> {
    // Example 4-12: Freestanding Greek Letter in Narrative [katex]
    let expr = r#"<math><semantics><mrow><mi>β</mi></mrow>
        <annotation encoding="application/x-tex">\beta</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠃")?;
    return Ok(());
}

#[test]
fn ex_4_13() -> Result<()> {
    // Example 4-13: Partitioned Number [katex]
    let expr = r#"<math><semantics><mrow><mn>149</mn><mtext> </mtext><mn>597</mn><mtext> </mtext><mn>870</mn>
        <mtext> </mtext><mn>700</mn><mtext> m</mtext></mrow>
        <annotation encoding="application/x-tex">149\:597\:870\:700\text{ m}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠲⠔⠀⠢⠔⠶⠀⠦⠶⠴⠀⠶⠴⠴⠀⠰⠍")?;
    return Ok(());
}

#[test]
fn ex_4_14() -> Result<()> {
    // Example 4-14: Probability Statement [katex]
    let expr = r#"<math><semantics><mrow><mi>P</mi><mo stretchy="false">(</mo><mtext>green</mtext>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">P(\text{green})</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠷⠛⠗⠑⠑⠝⠾")?;
    return Ok(());
}

#[test]
fn ex_4_15() -> Result<()> {
    // Example 4-15: Decimal Number and Slash Meaning "Per" [katex]
    let expr = r#"<math><semantics><mrow><mn>1.5</mn><mtext> </mtext><mrow><mi mathvariant="normal">m</mi>
        <mi mathvariant="normal">i</mi></mrow><mi mathvariant="normal">/</mi><mi mathvariant="normal">h</mi></mrow>
        <annotation encoding="application/x-tex">1.5\ \mathrm{mi}/\mathrm{h}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠢⠀⠍⠊⠸⠌⠰⠓")?;
    return Ok(());
}

#[test]
fn ex_4_16() -> Result<()> {
    // Example 4-16: Whole Number and Slash Meaning "Per" [katex]
    let expr = r#"<math><semantics><mrow><mn>15</mn><mtext> </mtext><mrow><mi mathvariant="normal">m</mi>
        <mi mathvariant="normal">i</mi></mrow><mi mathvariant="normal">/</mi><mi mathvariant="normal">h</mi></mrow>
        <annotation encoding="application/x-tex">15\ \mathrm{mi}/\mathrm{h}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠢⠀⠍⠊⠸⠌⠰⠓")?;
    return Ok(());
}

#[test]
fn ex_4_19() -> Result<()> {
    // Example 4-19: Title Containing a Mathematical Expression [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><msup><mi>χ</mi><mn>2</mn></msup>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(\chi^2)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠨⠯⠘⠆⠐⠾")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_4_21"]
fn ex_4_21() -> Result<()> {
    // Example 4-21: Transcriber's Note
    let expr = r#"<math><mo>⫮</mo></math>"#;
    test_braille("Nemeth", expr, "⠌⠳")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_4_21_2"]
fn ex_4_21_2() -> Result<()> {
    // Example 4-21: Transcriber's Note (part 2)
    let expr = r#"<math><mn>13</mn><mo>⫮</mo><mn>24</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠒⠌⠳⠆⠲")?;
    return Ok(());
}

#[test]
fn ex_4_22() -> Result<()> {
    // Example 4-22: Abbreviated Unit of Measure [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mi mathvariant="normal">/</mi><mn>2</mn><mtext> in.</mtext></mrow>
        <annotation encoding="application/x-tex">1/2\text{ in.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠆⠀⠊⠝⠲")?;
    return Ok(());
}

#[test]
fn ex_4_22_2() -> Result<()> {
    // Example 4-22: Abbreviated Unit of Measure (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mn>4</mn><mtext> </mtext><mi>μ</mi><mi mathvariant="normal">g</mi></mrow>
        <annotation encoding="application/x-tex">4\ \mu\mathrm{g}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠀⠨⠍⠛")?;
    return Ok(());
}

#[test]
fn ex_4_22_3() -> Result<()> {
    // Example 4-22: Abbreviated Unit of Measure (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mn>3.5</mn><mtext> cu. yards</mtext></mrow>
        <annotation encoding="application/x-tex">3.5\text{ cu. yards}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠢⠀⠉⠥⠲⠀⠽⠁⠗⠙⠎")?;
    return Ok(());
}

#[test]
fn ex_4_24() -> Result<()> {
    // Example 4-24: Digital Time in a Math Expression [katex]
    let expr = r#"<math><semantics><mrow><mn>3</mn><mo lspace="0em" rspace="0em">:</mo><mn>30</mn><mo>+</mo><mn>15</mn>
        <mtext> minutes</mtext><mo>=</mo><mn>3</mn><mo lspace="0em" rspace="0em">:</mo><mn>45</mn></mrow>
        <annotation encoding="application/x-tex">3{:}30+15\text{ minutes}=3{:}45</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠸⠒⠼⠒⠴⠬⠂⠢⠀⠍⠊⠝⠥⠞⠑⠎⠀⠨⠅⠀⠼⠒⠸⠒⠼⠲⠢")?;
    return Ok(());
}

#[test]
fn ex_4_26() -> Result<()> {
    // Example 4-26: Unmodified Number in Nemeth Context [katex]
    let expr = r#"<math><semantics><mrow><mn>7</mn><mo separator="true">,</mo><mo>−</mo><mn>4</mn>
        <mo separator="true">,</mo><mn>9</mn><mo separator="true">,</mo><mo>−</mo><mn>7</mn><mo separator="true">,</mo>
        <mo>−</mo><mn>2</mn><mo separator="true">,</mo><mn>5</mn></mrow>
        <annotation encoding="application/x-tex">7, -4, 9, -7, -2, 5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠶⠠⠀⠤⠼⠲⠠⠀⠼⠔⠠⠀⠤⠼⠶⠠⠀⠤⠼⠆⠠⠀⠼⠢")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_4_27"]
fn ex_4_27() -> Result<()> {
    // Example 4-27: Modified Numbers (Nemeth)
    let expr = r#"<math><mn>50</mn><mi>¢</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠴⠈⠉")?;
    return Ok(());
}

#[test]
fn ex_4_27_2() -> Result<()> {
    // Example 4-27: Modified Numbers (Nemeth) (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mo>−</mo><mn>5</mn></mrow>
        <annotation encoding="application/x-tex">-5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠤⠼⠢")?;
    return Ok(());
}

#[test]
fn ex_4_27_4() -> Result<()> {
    // Example 4-27: Modified Numbers (Nemeth) (part 4) [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>20</mn><mo>∘</mo></msup></mrow>
        <annotation encoding="application/x-tex">20^\circ</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠴⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_4_28() -> Result<()> {
    // Example 4-28: Math Comma Between Numbers [katex]
    let expr = r#"<math><semantics><mrow><mn>3.5</mn><mo separator="true">,</mo><mn>4</mn><mo separator="true">,</mo>
        <mn>4.5</mn><mo separator="true">,</mo><mn>5</mn></mrow>
        <annotation encoding="application/x-tex">3.5, 4, 4.5, 5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠢⠠⠀⠼⠲⠠⠀⠼⠲⠨⠢⠠⠀⠼⠢")?;
    return Ok(());
}

#[test]
fn ex_4_29() -> Result<()> {
    // Example 4-29: Literary Punctuation Inside the Switches [katex]
    let expr = r#"<math><semantics><mrow><mn>3.5</mn><mtext> ft.</mtext><mo separator="true">,</mo><mn>4</mn>
        <mtext> ft.</mtext><mo separator="true">,</mo><mn>4.5</mn><mtext> ft.</mtext><mo separator="true">,</mo>
        <mn>5</mn><mtext> ft.</mtext></mrow>
        <annotation encoding="application/x-tex">3.5\text{ ft.}, 4\text{ ft.}, 4.5\text{ ft.}, 5\text{ ft.}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠢⠀⠋⠞⠲⠂⠀⠼⠲⠀⠋⠞⠲⠂⠀⠼⠲⠨⠢⠀⠋⠞⠲⠂⠀⠼⠢⠀⠋⠞⠲")?;
    return Ok(());
}

#[test]
fn ex_4_30() -> Result<()> {
    // Example 4-30: Parentheses Enclosing a Fraction [katex]
    let expr = r#"<math><semantics><mrow><mo fence="true">(</mo><mfrac><mn>1</mn><mn>2</mn></mfrac>
        <mo fence="true">)</mo></mrow>
        <annotation encoding="application/x-tex">\left(\frac{1}{2}\right)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠹⠂⠌⠆⠼⠾")?;
    return Ok(());
}

#[test]
fn ex_4_31() -> Result<()> {
    // Example 4-31: Punctuation Outside the Nemeth Terminator [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><mo>+</mo><mn>2</mn><mo>=</mo><mn>4</mn></mrow>
        <annotation encoding="application/x-tex">2+2=4</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠬⠆⠀⠨⠅⠀⠼⠲")?;
    return Ok(());
}

#[test]
fn ex_4_33() -> Result<()> {
    // Example 4-33: Modified Letter (Nemeth) [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">x^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_4_33_2() -> Result<()> {
    // Example 4-33: Modified Letter (Nemeth) (part 2) [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mi>A</mi><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup></mrow>
        <annotation encoding="application/x-tex">A&#x27;</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠄")?;
    return Ok(());
}

#[test]
fn ex_4_34() -> Result<()> {
    // Example 4-34: Letter Associated with a Math Item (Nemeth) [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∠</mi><mi>X</mi></mrow>
        <annotation encoding="application/x-tex">\angle X</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠠⠭")?;
    return Ok(());
}

#[test]
fn ex_4_34_1() -> Result<()> {
    // Example 4-34: Letter Associated with a Math Item (Nemeth) (part 1) [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>90</mn><mo>∘</mo></msup></mrow>
        <annotation encoding="application/x-tex">90^\circ</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠴⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_4_34_2() -> Result<()> {
    // Example 4-34: Letter Associated with a Math Item (Nemeth) (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi>csc</mi><mo>⁡</mo><mi>A</mi></mrow>
        <annotation encoding="application/x-tex">\csc A</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠉⠎⠉⠀⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_4_35() -> Result<()> {
    // Example 4-35: Letter(s) Associated with a Word (UEB) [katex]
    let expr = r#"<math><semantics><mrow><mi>A</mi><mi>B</mi><mi>C</mi></mrow>
        <annotation encoding="application/x-tex">ABC</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠠⠃⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_4_35_1() -> Result<()> {
    // Example 4-35: Letter(s) Associated with a Word (UEB) (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mi>A</mi><mi>B</mi></mrow>
        <annotation encoding="application/x-tex">AB</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_4_36() -> Result<()> {
    // Example 4-36: Number and Letter with Typeform Modification [katex]
    let expr = r#"<math><semantics><mrow><mi>p</mi><mi mathvariant="bold">v</mi><mo>=</mo>
        <mn mathvariant="bold">0</mn></mrow>
        <annotation encoding="application/x-tex">p\mathbf{v}=\mathbf{0}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠏⠸⠰⠧⠀⠨⠅⠀⠸⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_4_36_1() -> Result<()> {
    // Example 4-36: Number and Letter with Typeform Modification (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="bold">v</mi></mrow>
        <annotation encoding="application/x-tex">\mathbf{v}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠧")?;
    return Ok(());
}

#[test]
fn ex_4_36_2() -> Result<()> {
    // Example 4-36: Number and Letter with Typeform Modification (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mn mathvariant="bold">0</mn></mrow>
        <annotation encoding="application/x-tex">\mathbf{0}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_4_37() -> Result<()> {
    // Example 4-37: Math Expression within Bold Phrase [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mi>b</mi><mo>=</mo><mi>b</mi><mi>a</mi></mrow>
        <annotation encoding="application/x-tex">ab=ba</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠃⠀⠨⠅⠀⠃⠁")?;
    return Ok(());
}

#[test]
fn ex_4_38() -> Result<()> {
    // Example 4-38: Capitalization with UEB and Nemeth [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>−</mo><mn>4</mn><mi>y</mi><mo>=</mo><mn>12</mn></mrow>
        <annotation encoding="application/x-tex">x-4y=12</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠤⠲⠽⠀⠨⠅⠀⠼⠂⠆")?;
    return Ok(());
}

#[test]
fn ex_4_39() -> Result<()> {
    // Example 4-39: Two Words Between Math Expressions (UEB) [katex]
    let expr = r#"<math><semantics><mrow><mn>2.5</mn></mrow>
        <annotation encoding="application/x-tex">2.5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠨⠢")?;
    return Ok(());
}

#[test]
fn ex_4_39_2() -> Result<()> {
    // Example 4-39: Two Words Between Math Expressions (UEB) (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mn>3.5</mn></mrow>
        <annotation encoding="application/x-tex">3.5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠢")?;
    return Ok(());
}

#[test]
fn ex_4_41() -> Result<()> {
    // Example 4-41: Two Words Separated by a Slash [katex]
    let expr = r#"<math><semantics><mrow><mo>+</mo></mrow>
        <annotation encoding="application/x-tex">+</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠬")?;
    return Ok(());
}

#[test]
fn ex_4_41_2() -> Result<()> {
    // Example 4-41: Two Words Separated by a Slash (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mo>±</mo></mrow>
        <annotation encoding="application/x-tex">\pm</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠬⠤")?;
    return Ok(());
}

#[test]
fn ex_4_42() -> Result<()> {
    // Example 4-42: Two Words Separated by a Dash [katex]
    let expr = r#"<math><semantics><mrow><mn>9.4</mn></mrow>
        <annotation encoding="application/x-tex">9.4</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠨⠲")?;
    return Ok(());
}

#[test]
fn ex_4_42_2() -> Result<()> {
    // Example 4-42: Two Words Separated by a Dash (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mn>9.5</mn></mrow>
        <annotation encoding="application/x-tex">9.5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠨⠢")?;
    return Ok(());
}

#[test]
fn ex_4_43() -> Result<()> {
    // Example 4-43: Words in a Math Equation [katex]
    let expr = r#"<math><semantics><mrow><mn>20</mn><mtext> bags of red marbles</mtext><mo>+</mo><mn>10</mn>
        <mtext> bags of blue marbles</mtext><mo>=</mo><mo stretchy="false">?</mo><mtext> total marbles</mtext></mrow>
        <annotation encoding="application/x-tex">20\text{ bags of red marbles}+10\text{ bags of blue marbles}=?\text{ total marbles}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠴⠀⠃⠁⠛⠎⠀⠕⠋⠀⠗⠑⠙⠀⠍⠁⠗⠃⠇⠑⠎⠀⠬⠂⠴⠀⠃⠁⠛⠎⠀⠕⠋⠀⠃⠇⠥⠑⠀⠍⠁⠗⠃⠇⠑⠎⠀⠨⠅⠀⠿⠀⠞⠕⠞⠁⠇⠀⠍⠁⠗⠃⠇⠑⠎")?;
    return Ok(());
}

#[test]
fn ex_4_44() -> Result<()> {
    // Example 4-44: One Word in a Math Equation [katex]
    let expr = r#"<math><semantics><mrow><mn>25</mn><mi mathvariant="normal">%</mi><mtext> of </mtext>
        <mi mathvariant="normal">$</mi><mn>2.00</mn><mo>=</mo><mi mathvariant="normal">$</mi><mn>.50</mn></mrow>
        <annotation encoding="application/x-tex">25\%\text{ of }\$2.00=\$.50</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠢⠈⠴⠀⠕⠋⠀⠈⠎⠆⠨⠴⠴⠀⠨⠅⠀⠈⠎⠨⠢⠴")?;
    return Ok(());
}

#[test]
fn ex_4_45() -> Result<()> {
    // Example 4-45: Function Name in Math Context [katex]
    let expr = r#"<math><semantics><mrow><mtext>Sine </mtext><mi>θ</mi><mo>=</mo>
        <mfrac><mtext>opposite</mtext><mtext>hypotenuse</mtext></mfrac></mrow>
        <annotation encoding="application/x-tex">\text{Sine }\theta=\frac{\text{opposite}}{\text{hypotenuse}}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠎⠊⠝⠑⠀⠨⠹⠀⠨⠅⠀⠹⠕⠏⠏⠕⠎⠊⠞⠑⠌⠓⠽⠏⠕⠞⠑⠝⠥⠎⠑⠼")?;
    return Ok(());
}

#[test]
fn ex_4_46() -> Result<()> {
    // Example 4-46: One Word Between Math Expressions [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>10</mn><mn>7</mn></msup></mrow>
        <annotation encoding="application/x-tex">10^7</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠘⠶")?;
    return Ok(());
}

#[test]
fn ex_4_46_1() -> Result<()> {
    // Example 4-46: One Word Between Math Expressions (part 1) [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>10</mn><mrow><mo>−</mo><mn>7</mn></mrow></msup></mrow>
        <annotation encoding="application/x-tex">10^{-7}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠘⠤⠶")?;
    return Ok(());
}

#[test]
fn ex_4_47() -> Result<()> {
    // Example 4-47: Single-Word Switch Between Math Expressions [katex]
    let expr = r#"<math><semantics><mrow><mn>25</mn><mi mathvariant="normal">%</mi></mrow>
        <annotation encoding="application/x-tex">25\%</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠢⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_4_47_1() -> Result<()> {
    // Example 4-47: Single-Word Switch Between Math Expressions (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">$</mi><mn>2.00</mn></mrow>
        <annotation encoding="application/x-tex">\$2.00</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠆⠨⠴⠴")?;
    return Ok(());
}

#[test]
fn ex_4_47_2() -> Result<()> {
    // Example 4-47: Single-Word Switch Between Math Expressions (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">$</mi><mn>.50</mn></mrow>
        <annotation encoding="application/x-tex">\$.50</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠨⠢⠴")?;
    return Ok(());
}

#[test]
fn ex_4_48() -> Result<()> {
    // Example 4-48: Word Instead of Math Symbol [katex]
    let expr = r#"<math><semantics><mrow><mn>2.5</mn><mtext> in.</mtext></mrow>
        <annotation encoding="application/x-tex">2.5\text{ in.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠨⠢⠀⠊⠝⠲")?;
    return Ok(());
}

#[test]
fn ex_4_48_1() -> Result<()> {
    // Example 4-48: Word Instead of Math Symbol (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mn>3.5</mn><mtext> in.</mtext></mrow>
        <annotation encoding="application/x-tex">3.5\text{ in.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠢⠀⠊⠝⠲")?;
    return Ok(());
}

#[test]
fn ex_4_49() -> Result<()> {
    // Example 4-49: Hyphenated Word Between Math Expressions [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mi mathvariant="normal">/</mi><mn>5</mn></mrow>
        <annotation encoding="application/x-tex">1/5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠢")?;
    return Ok(());
}

#[test]
fn ex_4_49_1() -> Result<()> {
    // Example 4-49: Hyphenated Word Between Math Expressions (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mi mathvariant="normal">/</mi><mn>6</mn></mrow>
        <annotation encoding="application/x-tex">1/6</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠖")?;
    return Ok(());
}

#[test]
fn ex_4_50() -> Result<()> {
    // Example 4-50: Abbreviation Between Math Expressions [katex]
    let expr = r#"<math><semantics><mrow><mn>10.0</mn><mtext> yd.</mtext></mrow>
        <annotation encoding="application/x-tex">10.0\text{ yd.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠨⠴⠀⠽⠙⠲")?;
    return Ok(());
}

#[test]
fn ex_4_50_1() -> Result<()> {
    // Example 4-50: Abbreviation Between Math Expressions (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mn>30.0</mn><mtext> ft.</mtext></mrow>
        <annotation encoding="application/x-tex">30.0\text{ ft.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠴⠨⠴⠀⠋⠞⠲")?;
    return Ok(());
}

#[test]
fn ex_4_51() -> Result<()> {
    // Example 4-51: Bold Word Between Math Expressions [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mi>c</mi><mo>=</mo><mn>12</mn><mo separator="true">,</mo><mi>b</mi>
        <mi>d</mi><mo>=</mo><mo>−</mo><mn>10</mn></mrow>
        <annotation encoding="application/x-tex">ac=12, bd=-10</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠉⠀⠨⠅⠀⠼⠂⠆⠠⠀⠃⠙⠀⠨⠅⠀⠤⠼⠂⠴")?;
    return Ok(());
}

#[test]
fn ex_4_51_1() -> Result<()> {
    // Example 4-51: Bold Word Between Math Expressions (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mi>d</mi><mo>+</mo><mi>b</mi><mi>c</mi><mo>=</mo><mn>7</mn></mrow>
        <annotation encoding="application/x-tex">ad+bc=7</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠙⠬⠃⠉⠀⠨⠅⠀⠼⠶")?;
    return Ok(());
}

#[test]
fn ex_4_52() -> Result<()> {
    // Example 4-52: Single Word with Grouping Symbol [katex]
    let expr = r#"<math><semantics><mrow><mn>17.3</mn></mrow>
        <annotation encoding="application/x-tex">17.3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠶⠨⠒")?;
    return Ok(());
}

#[test]
fn ex_4_52_2() -> Result<()> {
    // Example 4-52: Single Word with Grouping Symbol (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mn>1.73</mn></mrow>
        <annotation encoding="application/x-tex">1.73</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠶⠒")?;
    return Ok(());
}

#[test]
fn ex_4_53() -> Result<()> {
    // Example 4-53: Page Change Indicator [katex]
    let expr = r#"<math><semantics><mrow><mn>15</mn><mo>:</mo><mn>9</mn><mo separator="true">,</mo><mn>10</mn><mo>:</mo>
        <mn>6</mn></mrow><annotation encoding="application/x-tex">15:9, 10:6</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠢⠀⠐⠂⠀⠼⠔⠠⠀⠼⠂⠴⠀⠐⠂⠀⠼⠖")?;
    return Ok(());
}

#[test]
fn ex_4_53_1() -> Result<()> {
    // Example 4-53: Page Change Indicator (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mn>5</mn><mo>:</mo><mn>3</mn></mrow>
        <annotation encoding="application/x-tex">5:3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠀⠐⠂⠀⠼⠒")?;
    return Ok(());
}

#[test]
fn ex_4_54() -> Result<()> {
    // Example 4-54: Icon in Nemeth Context [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">x^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_4_54_1() -> Result<()> {
    // Example 4-54: Icon in Nemeth Context (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">x+y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠬⠽")?;
    return Ok(());
}

#[test]
fn ex_4_55() -> Result<()> {
    // Example 4-55: Code Switching for Embedded Math [katex]
    let expr = r#"<math><semantics><mrow><mn>3</mn><mi>x</mi><mo>−</mo><mn>7</mn><mo>=</mo><mn>21</mn></mrow>
        <annotation encoding="application/x-tex">3x-7=21</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠭⠤⠶⠀⠨⠅⠀⠼⠆⠂")?;
    return Ok(());
}

#[test]
fn ex_4_56() -> Result<()> {
    // Example 4-56: Placement of Terminator with Punctuation [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∣</mi><mi>P</mi><mi>Q</mi>
        <mi mathvariant="normal">∣</mi><mo>=</mo><msqrt><mrow><mo stretchy="false">(</mo><mn>1</mn><mo>−</mo><mn>2</mn>
        <msup><mo stretchy="false">)</mo><mn>2</mn></msup><mo>+</mo><mo stretchy="false">(</mo><mo>−</mo><mn>3</mn>
        <mo>+</mo><mn>1</mn><msup><mo stretchy="false">)</mo><mn>2</mn></msup><mo>+</mo><mo stretchy="false">(</mo>
        <mn>5</mn><mo>−</mo><mn>7</mn><msup><mo stretchy="false">)</mo><mn>2</mn></msup></mrow></msqrt></mrow>
        <annotation encoding="application/x-tex">|PQ|=\sqrt{(1-2)^2+(-3+1)^2+(5-7)^2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠳⠠⠏⠠⠟⠳⠀⠨⠅⠀⠜⠷⠂⠤⠆⠾⠘⠆⠐⠬⠷⠤⠒⠬⠂⠾⠘⠆⠐⠬⠷⠢⠤⠶⠾⠘⠆⠐⠻")?;
    return Ok(());
}

#[test]
fn ex_4_58() -> Result<()> {
    // Example 4-58: Code Switching for Short Displayed Math [katex]
    let expr = r#"<math><semantics><mrow><mi>v</mi><mo>=</mo>
        <mfrac><mrow><mi>h</mi><mo>+</mo><mn>16</mn><msup><mi>t</mi><mn>2</mn></msup></mrow><mi>t</mi></mfrac></mrow>
        <annotation encoding="application/x-tex">v=\frac{h+16t^2}{t}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠧⠀⠨⠅⠀⠹⠓⠬⠂⠖⠞⠘⠆⠐⠌⠞⠼")?;
    return Ok(());
}

#[test]
fn ex_4_59() -> Result<()> {
    // Example 4-59: Code Switching for Displayed Math with Runover [katex]
    let expr = r#"<math><semantics><mrow><mtext>Average Speed</mtext><mo>=</mo>
        <mfrac><mtext>Distance</mtext><mtext>Elapsed Time</mtext></mfrac></mrow>
        <annotation encoding="application/x-tex">\text{Average Speed}=\frac{\text{Distance}}{\text{Elapsed Time}}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠧⠑⠗⠁⠛⠑⠀⠠⠎⠏⠑⠑⠙⠀⠨⠅⠀⠹⠠⠙⠊⠎⠞⠁⠝⠉⠑⠌⠠⠑⠇⠁⠏⠎⠑⠙⠀⠠⠞⠊⠍⠑⠼")?;
    return Ok(());
}

#[test]
fn ex_4_60() -> Result<()> {
    // Example 4-60: Opening Code Switch Before Identifiers [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>2</mn><mn>5</mn></mfrac><mo>+</mo>
        <mfrac><mn>5</mn><mn>2</mn></mfrac><mo>=</mo><mspace width="2em"/></mrow>
        <annotation encoding="application/x-tex">\frac{2}{5}+\frac{5}{2}=\qquad</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠆⠌⠢⠼⠬⠹⠢⠌⠆⠼⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_4_60_1() -> Result<()> {
    // Example 4-60: Opening Code Switch Before Identifiers (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>12</mn><mn>5</mn></mfrac><mo>−</mo>
        <mfrac><mn>9</mn><mn>5</mn></mfrac><mo>=</mo><mspace width="2em"/></mrow>
        <annotation encoding="application/x-tex">\frac{12}{5}-\frac{9}{5}=\qquad</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠆⠌⠢⠼⠤⠹⠔⠌⠢⠼⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_4_60_2() -> Result<()> {
    // Example 4-60: Opening Code Switch Before Identifiers (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>14</mn><mn>5</mn></mfrac><mo>−</mo>
        <mfrac><mn>8</mn><mn>9</mn></mfrac><mo>=</mo><mspace width="2em"/></mrow>
        <annotation encoding="application/x-tex">\frac{14}{5}-\frac{8}{9}=\qquad</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠲⠌⠢⠼⠤⠹⠦⠌⠔⠼⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_4_60_3() -> Result<()> {
    // Example 4-60: Opening Code Switch Before Identifiers (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>2</mn><mn>15</mn></mfrac><mo>+</mo>
        <mfrac><mn>24</mn><mn>15</mn></mfrac><mo>=</mo><mspace width="2em"/></mrow>
        <annotation encoding="application/x-tex">\frac{2}{15}+\frac{24}{15}=\qquad</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠆⠌⠂⠢⠼⠬⠹⠆⠲⠌⠂⠢⠼⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_4_61() -> Result<()> {
    // Example 4-61: Code Switches and Spatial Math [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>+</mo><mn>3</mn><mi>y</mi><mo>=</mo><mn>6</mn></mrow>
        <annotation encoding="application/x-tex">x+3y=6</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠬⠒⠽⠀⠨⠅⠀⠼⠖")?;
    return Ok(());
}

#[test]
fn ex_4_61_1() -> Result<()> {
    // Example 4-61: Code Switches and Spatial Math (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><mi>x</mi><mo>+</mo><mn>8</mn><mi>y</mi><mo>=</mo><mo>−</mo>
        <mn>12</mn></mrow><annotation encoding="application/x-tex">2x+8y=-12</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠭⠬⠦⠽⠀⠨⠅⠀⠤⠼⠂⠆")?;
    return Ok(());
}

#[test]
fn ex_4_64() -> Result<()> {
    // Example 4-64: Nemeth Code Continues [katex]
    let expr = r#"<math><semantics><mrow><mi>f</mi><mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo>
        <mo>=</mo><msqrt><mrow><mi>x</mi><mo>+</mo><mn>2</mn></mrow></msqrt></mrow>
        <annotation encoding="application/x-tex">f(x)=\sqrt{x+2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠭⠾⠀⠨⠅⠀⠜⠭⠬⠆⠻")?;
    return Ok(());
}

#[test]
fn ex_4_64_1() -> Result<()> {
    // Example 4-64: Nemeth Code Continues (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mi>g</mi><mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo>
        <mo>=</mo><mn>3</mn><mi>x</mi><mo>−</mo><mn>1</mn></mrow>
        <annotation encoding="application/x-tex">g(x)=3x-1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠛⠷⠭⠾⠀⠨⠅⠀⠼⠒⠭⠤⠂")?;
    return Ok(());
}

#[test]
fn ex_4_64_2() -> Result<()> {
    // Example 4-64: Nemeth Code Continues (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi>f</mi><mo stretchy="false">(</mo><mn>7</mn>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">f(7)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠶⠾")?;
    return Ok(());
}

#[test]
fn ex_4_64_3() -> Result<()> {
    // Example 4-64: Nemeth Code Continues (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mi>g</mi><mo stretchy="false">(</mo><mn>2</mn>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">g(2)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠛⠷⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_4_64_4() -> Result<()> {
    // Example 4-64: Nemeth Code Continues (part 4) [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>f</mi><mo>∘</mo><mi>g</mi>
        <mo stretchy="false">)</mo><mo stretchy="false">(</mo><mn>2</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(f\circ g)(2)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠋⠨⠡⠛⠾⠷⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_4_65() -> Result<()> {
    // Example 4-65: Grouping Symbols in the Same Code [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><mi>x</mi><mo>=</mo><mi>x</mi><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">2x=xy</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠭⠀⠨⠅⠀⠭⠽")?;
    return Ok(());
}

#[test]
fn ex_4_65_4() -> Result<()> {
    // Example 4-65: Grouping Symbols in the Same Code (part 4) [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo mathvariant="normal">≠</mo><mn>0</mn></mrow>
        <annotation encoding="application/x-tex">x\neq 0</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠌⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_4_65_5() -> Result<()> {
    // Example 4-65: Grouping Symbols in the Same Code (part 5) [katex]
    let expr = r#"<math><semantics><mrow><mi>y</mi><mo>=</mo><mn>2</mn><mi>z</mi></mrow>
        <annotation encoding="application/x-tex">y=2z</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠽⠀⠨⠅⠀⠼⠆⠵")?;
    return Ok(());
}

#[test]
fn ex_4_66() -> Result<()> {
    // Example 4-66: Remarks in UEB [katex]
    let expr = r#"<math><semantics><mrow><mi>A</mi><mi>x</mi><mo>+</mo><mi>B</mi><mi>y</mi><mo>=</mo><mi>C</mi></mrow>
        <annotation encoding="application/x-tex">Ax+By=C</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠭⠬⠠⠃⠽⠀⠨⠅⠀⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_4_66_2() -> Result<()> {
    // Example 4-66: Remarks in UEB (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mn>4</mn><mi>x</mi><mo>+</mo><mn>5</mn><mi>y</mi><mo>=</mo><mi>C</mi></mrow>
        <annotation encoding="application/x-tex">4x+5y=C</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠭⠬⠢⠽⠀⠨⠅⠀⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_4_66_3() -> Result<()> {
    // Example 4-66: Remarks in UEB (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mn>4</mn><mo stretchy="false">(</mo><mn>3</mn><mo stretchy="false">)</mo>
        <mo>+</mo><mn>5</mn><mo stretchy="false">(</mo><mn>1</mn><mo stretchy="false">)</mo><mo>=</mo><mi>C</mi></mrow>
        <annotation encoding="application/x-tex">4(3)+5(1)=C</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠷⠒⠾⠬⠢⠷⠂⠾⠀⠨⠅⠀⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_4_66_4() -> Result<()> {
    // Example 4-66: Remarks in UEB (part 4) [katex]
    let expr = r#"<math><semantics><mrow><mn>12</mn><mo>+</mo><mn>5</mn><mo>=</mo><mi>C</mi></mrow>
        <annotation encoding="application/x-tex">12+5=C</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠬⠢⠀⠨⠅⠀⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_4_66_5() -> Result<()> {
    // Example 4-66: Remarks in UEB (part 5) [katex]
    let expr = r#"<math><semantics><mrow><mn>17</mn><mo>=</mo><mi>C</mi></mrow>
        <annotation encoding="application/x-tex">17=C</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠶⠀⠨⠅⠀⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_4_69() -> Result<()> {
    // Example 4-69: Table Preceded and Followed by Math [katex]
    let expr = r#"<math><semantics><mrow><mi>f</mi><mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo>
        <mo>=</mo><mn>2</mn><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">f(x)=2x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠭⠾⠀⠨⠅⠀⠼⠆⠭")?;
    return Ok(());
}

#[test]
fn ex_4_69_1() -> Result<()> {
    // Example 4-69: Table Preceded and Followed by Math (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mi>f</mi><mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo>
        <mo>=</mo><mo>−</mo><msup><mi>x</mi><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">f(x)=-x^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠭⠾⠀⠨⠅⠀⠤⠭⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_5_1() -> Result<()> {
    // Example 5-1: German Capitalized Ah [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="fraktur">A</mi></mrow>
        <annotation encoding="application/x-tex">\mathfrak{A}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_5_2() -> Result<()> {
    // Example 5-2: Greek Capitalized Gamma [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">Γ</mi></mrow>
        <annotation encoding="application/x-tex">\Gamma</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠠⠛")?;
    return Ok(());
}

#[test]
fn ex_5_3() -> Result<()> {
    // Example 5-3: Sentence Beginning with Lowercase Letter [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>−</mo><mn>1</mn></mrow>
        <annotation encoding="application/x-tex">x-1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠤⠂")?;
    return Ok(());
}

#[test]
fn ex_5_4() -> Result<()> {
    // Example 5-4: Three-Letter Sequence [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">△</mi><mi>A</mi><mi>B</mi><mi>C</mi></mrow>
        <annotation encoding="application/x-tex">\triangle ABC</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠀⠠⠁⠠⠃⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_5_5() -> Result<()> {
    // Example 5-5: Abbreviation with Capital Letters [katex]
    let expr = r#"<math><semantics><mrow><mrow><mi mathvariant="normal">S</mi><mi mathvariant="normal">D</mi></mrow>
        <mo>=</mo><mn>1.9</mn></mrow>
        <annotation encoding="application/x-tex">\mathrm{SD}=1.9</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠠⠎⠙⠀⠨⠅⠀⠼⠂⠨⠔")?;
    return Ok(());
}

#[test]
fn ex_5_6() -> Result<()> {
    // Example 5-6: Capitalized Roman Numerals [katex]
    let expr = r#"<math><semantics><mrow><mrow><mi mathvariant="normal">I</mi><mi mathvariant="normal">I</mi>
        <mi mathvariant="normal">I</mi></mrow><mo>+</mo><mi mathvariant="normal">V</mi></mrow>
        <annotation encoding="application/x-tex">\mathrm{III}+\mathrm{V}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠠⠊⠊⠊⠬⠠⠧")?;
    return Ok(());
}

#[test]
fn ex_6_1() -> Result<()> {
    // Example 6-1: Greek Letters [katex]
    let expr = r#"<math><semantics><mrow><mi>α</mi></mrow>
        <annotation encoding="application/x-tex">\alpha</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠁")?;
    return Ok(());
}

#[test]
fn ex_6_1_2() -> Result<()> {
    // Example 6-1: Greek Letters (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">Σ</mi></mrow>
        <annotation encoding="application/x-tex">\Sigma</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠠⠎")?;
    return Ok(());
}

#[test]
fn ex_6_1_3() -> Result<()> {
    // Example 6-1: Greek Letters (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mi>π</mi></mrow>
        <annotation encoding="application/x-tex">\pi</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠏")?;
    return Ok(());
}

#[test]
fn ex_6_2() -> Result<()> {
    // Example 6-2: German Letters [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="fraktur">v</mi></mrow>
        <annotation encoding="application/x-tex">\mathfrak{v}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠧")?;
    return Ok(());
}

#[test]
fn ex_6_2_2() -> Result<()> {
    // Example 6-2: German Letters (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="fraktur">V</mi></mrow>
        <annotation encoding="application/x-tex">\mathfrak{V}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠠⠧")?;
    return Ok(());
}

#[test]
fn ex_6_3() -> Result<()> {
    // Example 6-3: Hebrew Letter [katex]
    let expr = r#"<math><semantics><mrow><msub><mi mathvariant="normal">ℵ</mi><mn>0</mn></msub></mrow>
        <annotation encoding="application/x-tex">\aleph_0</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠠⠁⠴")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_6_4"]
fn ex_6_4() -> Result<()> {
    // Example 6-4: Russian Letters
    let expr = r#"<math><mi>л</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠈⠇")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_6_4_2"]
fn ex_6_4_2() -> Result<()> {
    // Example 6-4: Russian Letters (part 2)
    let expr = r#"<math><mi>Л</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠈⠠⠇")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_6_5"]
fn ex_6_5() -> Result<()> {
    // Example 6-5: Alternate Greek Letter Form
    let expr = r#"<math><mi>φ</mi></math>"#;
    test_braille("Nemeth", expr, "⠨⠈⠋")?;
    return Ok(());
}

#[test]
fn ex_6_6() -> Result<()> {
    // Example 6-6: Greek Lowercase Letters [katex]
    let expr = r#"<math><semantics><mrow><mi>α</mi><mi>β</mi></mrow>
        <annotation encoding="application/x-tex">\alpha\beta</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠁⠨⠃")?;
    return Ok(());
}

#[test]
fn ex_6_7() -> Result<()> {
    // Example 6-7: German and Greek Letters in a Math Expression [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="fraktur">G</mi><mi>γ</mi><mo>+</mo>
        <mi mathvariant="fraktur">V</mi><mi>β</mi></mrow>
        <annotation encoding="application/x-tex">\mathfrak{G}\gamma+\mathfrak{V}\beta</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠠⠛⠨⠛⠬⠸⠠⠧⠨⠃")?;
    return Ok(());
}

#[test]
fn ex_6_8() -> Result<()> {
    // Example 6-8: Single letter in a Mathematical Series [katex]
    let expr = r#"<math><semantics><mrow><mi>n</mi><mo separator="true">,</mo><msub><mi>n</mi><mn>1</mn></msub>
        <mo separator="true">,</mo><msub><mi>n</mi><mn>2</mn></msub><mo separator="true">,</mo><mi>s</mi>
        <mo separator="true">,</mo><msub><mi>s</mi><mn>1</mn></msub><mo separator="true">,</mo>
        <msub><mi>s</mi><mn>2</mn></msub></mrow>
        <annotation encoding="application/x-tex">n, n_1, n_2, s, s_1, s_2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠰⠝⠠⠀⠝⠂⠠⠀⠝⠆⠠⠀⠰⠎⠠⠀⠎⠂⠠⠀⠎⠆")?;
    return Ok(());
}

#[test]
fn ex_6_9() -> Result<()> {
    // Example 6-9: Single-Letter Identifiers [katex]
    let expr = r#"<math><semantics><mrow><mn>7.6</mn><mi mathvariant="normal">%</mi><mo>=</mo>
        <mspace width="2em"/></mrow>
        <annotation encoding="application/x-tex">7.6\%=\qquad</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠶⠨⠖⠈⠴⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_6_9_1() -> Result<()> {
    // Example 6-9: Single-Letter Identifiers (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mn>7.6</mn></mrow>
        <annotation encoding="application/x-tex">7.6</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠶⠨⠖")?;
    return Ok(());
}

#[test]
fn ex_6_9_2() -> Result<()> {
    // Example 6-9: Single-Letter Identifiers (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mn>.076</mn></mrow>
        <annotation encoding="application/x-tex">.076</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠴⠶⠖")?;
    return Ok(());
}

#[test]
fn ex_6_9_3() -> Result<()> {
    // Example 6-9: Single-Letter Identifiers (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mn>.76</mn></mrow>
        <annotation encoding="application/x-tex">.76</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠶⠖")?;
    return Ok(());
}

#[test]
fn ex_6_12() -> Result<()> {
    // Example 6-12: English Letters in Several Typeforms [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="bold">A</mi><mi mathvariant="bold">B</mi></mrow>
        <annotation encoding="application/x-tex">\mathbf{A}\mathbf{B}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠠⠁⠸⠰⠠⠃")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_6_12_2"]
fn ex_6_12_2() -> Result<()> {
    // Example 6-12: English Letters in Several Typeforms (part 2)
    let expr = r#"<math><mi mathvariant="italic">a</mi><mi mathvariant="italic">b</mi></math>"#;
    test_braille("Nemeth", expr, "⠨⠰⠁⠨⠰⠃")?;
    return Ok(());
}

#[test]
fn ex_6_12_3() -> Result<()> {
    // Example 6-12: English Letters in Several Typeforms (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="script">e</mi><mi mathvariant="script">f</mi></mrow>
        <annotation encoding="application/x-tex">\mathcal{e}\mathcal{f}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠰⠑⠈⠰⠋")?;
    return Ok(());
}

#[test]
fn ex_6_13() -> Result<()> {
    // Example 6-13: Bold X (Nemeth) vs. Regular x (UEB) [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="bold">X</mi></mrow>
        <annotation encoding="application/x-tex">\mathbf{X}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠠⠭")?;
    return Ok(());
}

#[test]
fn ex_6_14() -> Result<()> {
    // Example 6-14: Letter Combinations [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mi>b</mi></mrow>
        <annotation encoding="application/x-tex">ab</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠃")?;
    return Ok(());
}

#[test]
fn ex_6_14_2() -> Result<()> {
    // Example 6-14: Letter Combinations (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi>c</mi><mi>d</mi></mrow>
        <annotation encoding="application/x-tex">cd</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠉⠙")?;
    return Ok(());
}

#[test]
fn ex_6_15() -> Result<()> {
    // Example 6-15: Letter Following an Abbreviated Function Name [katex]
    let expr = r#"<math><semantics><mrow><mi>cos</mi><mo>⁡</mo><mi>A</mi></mrow>
        <annotation encoding="application/x-tex">\cos A</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠉⠕⠎⠀⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_6_16() -> Result<()> {
    // Example 6-16: Letter Following Function Name [katex]
    let expr = r#"<math><semantics><mrow><mtext>cosine </mtext><mi>A</mi></mrow>
        <annotation encoding="application/x-tex">\text{cosine }A</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠉⠕⠎⠊⠝⠑⠀⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_6_17() -> Result<()> {
    // Example 6-17: Letter Following an Abbreviated Function Name [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>e</mi><mrow><mi>sin</mi><mo>⁡</mo><mi>x</mi></mrow></msup></mrow>
        <annotation encoding="application/x-tex">e^{\sin x}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠑⠘⠎⠊⠝⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_6_18() -> Result<()> {
    // Example 6-18: Letter Following a Sign of Shape [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∠</mi><mi>C</mi></mrow>
        <annotation encoding="application/x-tex">\angle C</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠠⠉")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_6_19"]
fn ex_6_19() -> Result<()> {
    // Example 6-19: Shape as Sign of Omission
    let expr = r#"<math><mi>x</mi><mo intent="blank">□</mo><mi>y</mi></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠫⠲⠀⠽")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_6_20"]
fn ex_6_20() -> Result<()> {
    // Example 6-20: Sign of Shape with Plural Ending
    let expr = r#"<math><mrow><mo>∠</mo><mtext>s</mtext></mrow><mi>C</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠎⠀⠰⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_6_23() -> Result<()> {
    // Example 6-23: Single Letters in an Enclosed List [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>a</mi><mo separator="true">,</mo><mn>2</mn>
        <mi>x</mi><mo separator="true">,</mo><mi>b</mi><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(a, 2x, b)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠁⠠⠀⠆⠭⠠⠀⠃⠾")?;
    return Ok(());
}

#[test]
fn ex_6_24() -> Result<()> {
    // Example 6-24: Single Letters in an Enclosed List [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>0</mn><mo separator="true">,</mo><mi>a</mi>
        <mo separator="true">,</mo><mn>1</mn><mo separator="true">,</mo><mi>b</mi><mo separator="true">,</mo><mn>2</mn>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(0, a, 1, b, 2)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠴⠠⠀⠁⠠⠀⠂⠠⠀⠃⠠⠀⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_6_25() -> Result<()> {
    // Example 6-25: Single Letters in Set Notation [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">{</mo><mi>a</mi><mo separator="true">,</mo><mi>b</mi>
        <mo separator="true">,</mo><mi>c</mi><mo separator="true">,</mo><mi>d</mi><mo stretchy="false">}</mo></mrow>
        <annotation encoding="application/x-tex">\{a, b, c, d\}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠁⠠⠀⠃⠠⠀⠉⠠⠀⠙⠨⠾")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_6_26"]
fn ex_6_26() -> Result<()> {
    // Example 6-26: Plural Form of "Triangles"
    let expr = r#"<math><mi>⧌</mi><mi>A</mi><mi>B</mi><mi>C</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠎⠀⠠⠁⠠⠃⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_6_26_1() -> Result<()> {
    // Example 6-26: Plural Form of "Triangles" (part 1) [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mi>A</mi><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup>
        <msup><mi>B</mi><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup>
        <msup><mi>C</mi><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup></mrow>
        <annotation encoding="application/x-tex">A&#x27;B&#x27;C&#x27;</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠄⠠⠃⠄⠠⠉⠄")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_6_27"]
fn ex_6_27() -> Result<()> {
    // Example 6-27: Apostrophe-s
    let expr = r#"<math><mo>∠</mo><mtext>’s</mtext></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠸⠄⠎")?;
    return Ok(());
}

#[test]
fn ex_6_28() -> Result<()> {
    // Example 6-28: Letters Next to a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><mtext>“</mtext><mi>x</mi><mo>=</mo><mi>y</mi><mtext>”</mtext></mrow>
        <annotation encoding="application/x-tex">\text{“}x=y\text{”}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠦⠭⠀⠨⠅⠀⠽⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_6_29() -> Result<()> {
    // Example 6-29: Letter Next to a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><mi>i</mi><mo>=</mo><mn>1</mn><mo separator="true">,</mo><mn>2</mn>
        <mo separator="true">,</mo><mo>…</mo><mo separator="true">,</mo><mi>n</mi></mrow>
        <annotation encoding="application/x-tex">i=1, 2, \ldots, n</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠊⠀⠨⠅⠀⠼⠂⠠⠀⠼⠆⠠⠀⠄⠄⠄⠠⠀⠰⠝")?;
    return Ok(());
}

#[test]
fn ex_6_30() -> Result<()> {
    // Example 6-30: Letters Next to a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>a</mi><mo separator="true">,</mo><mn>2</mn>
        <mi>x</mi><mo separator="true">,</mo><mi>y</mi><mo>=</mo><mi>z</mi><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(a, 2x, y=z)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠰⠁⠠⠀⠼⠆⠭⠠⠀⠽⠀⠨⠅⠀⠵⠾")?;
    return Ok(());
}

#[test]
fn ex_6_31() -> Result<()> {
    // Example 6-31: Letters Next to a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mo>=</mo><mi>b</mi></mrow>
        <annotation encoding="application/x-tex">a=b</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠀⠨⠅⠀⠃")?;
    return Ok(());
}

#[test]
fn ex_6_32_1() -> Result<()> {
    // Example 6-32: Letters Next to a Comparison Sign (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mi>c</mi><mo>=</mo><mi>b</mi><mi>c</mi></mrow>
        <annotation encoding="application/x-tex">ac=bc</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠉⠀⠨⠅⠀⠃⠉")?;
    return Ok(());
}

#[test]
fn ex_6_33() -> Result<()> {
    // Example 6-33: Letter Next to a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">{</mo><mi>x</mi><mo>∣</mo><mi>x</mi>
        <mtext> has the property </mtext><mi>R</mi><mo stretchy="false">}</mo></mrow>
        <annotation encoding="application/x-tex">\{x \mid x\text{ has the property }R\}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠭⠀⠳⠀⠭⠀⠓⠁⠎⠀⠞⠓⠑⠀⠏⠗⠕⠏⠑⠗⠞⠽⠀⠰⠠⠗⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_6_34_1() -> Result<()> {
    // Example 6-34: Letters Next to a Comparison Sign (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mi>c</mi><mo mathvariant="normal">≠</mo><mi>b</mi></mrow>
        <annotation encoding="application/x-tex">c\neq b</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠉⠀⠌⠨⠅⠀⠃")?;
    return Ok(());
}

#[test]
fn ex_6_35() -> Result<()> {
    // Example 6-35: Letter Next to a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><mn>30</mn><mi mathvariant="normal">%</mi><mtext> of </mtext><mi>N</mi>
        <mo>=</mo><mn>63</mn></mrow>
        <annotation encoding="application/x-tex">30\%\text{ of }N=63</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠴⠈⠴⠀⠕⠋⠀⠠⠝⠀⠨⠅⠀⠼⠖⠒")?;
    return Ok(());
}

#[test]
fn ex_6_36() -> Result<()> {
    // Example 6-36: Letter Next to a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>=</mo><mn>5</mn></mrow>
        <annotation encoding="application/x-tex">x=5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠨⠅⠀⠼⠢")?;
    return Ok(());
}

#[test]
fn ex_6_37() -> Result<()> {
    // Example 6-37: Letter Next to a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><mi>d</mi><mo>=</mo><mi>s</mi><mi>t</mi></mrow>
        <annotation encoding="application/x-tex">d=st</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠙⠀⠨⠅⠀⠎⠞")?;
    return Ok(());
}

#[test]
fn ex_6_38() -> Result<()> {
    // Example 6-38: Letter Next to a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><mi>b</mi><mo mathvariant="normal">≠</mo><mn>0</mn></mrow>
        <annotation encoding="application/x-tex">b\neq 0</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠃⠀⠌⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_6_39() -> Result<()> {
    // Example 6-39: Letter Next to a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><mi>e</mi><mo>×</mo><mi>e</mi><mo>=</mo><mi>e</mi>
        <mtext>-squared</mtext></mrow>
        <annotation encoding="application/x-tex">e\times e=e\text{-squared}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠑⠈⠡⠑⠀⠨⠅⠀⠑⠤⠎⠟⠥⠁⠗⠑⠙")?;
    return Ok(());
}

#[test]
fn ex_6_40() -> Result<()> {
    // Example 6-40: Letter Next to a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>x</mi><mo>&gt;</mo><mi>y</mi>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(x&gt;y)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠀⠨⠂⠀⠽⠾")?;
    return Ok(());
}

#[test]
fn ex_6_41() -> Result<()> {
    // Example 6-41: Letter Not Next to a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><mtext>“</mtext><mi>x</mi><mtext>”</mtext><mo>=</mo><mtext>“</mtext><mi>y</mi>
        <mtext>”</mtext></mrow>
        <annotation encoding="application/x-tex">\text{“}x\text{”}=\text{“}y\text{”}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠦⠰⠭⠸⠴⠀⠨⠅⠀⠦⠰⠽⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_6_43() -> Result<()> {
    // Example 6-43: Letter Enclosed in Signs of Grouping [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∣</mi><mi>x</mi><mi mathvariant="normal">∣</mi>
        <mo separator="true">,</mo><mo stretchy="false">[</mo><mi>x</mi><mo stretchy="false">]</mo>
        <mo separator="true">,</mo><mo stretchy="false">∥</mo><mi>f</mi><mo stretchy="false">∥</mo></mrow>
        <annotation encoding="application/x-tex">|x|, [x], \lVert f\rVert</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠳⠭⠳⠠⠀⠈⠷⠭⠈⠾⠠⠀⠳⠳⠋⠳⠳")?;
    return Ok(());
}

#[test]
fn ex_6_44() -> Result<()> {
    // Example 6-44: Letter Next to a Sign of Grouping [katex]
    let expr = r#"<math><semantics><mrow><mi>P</mi><mo stretchy="false">(</mo><mi>A</mi><mtext> or </mtext><mi>B</mi>
        <mo stretchy="false">)</mo><mo>=</mo><mi>P</mi><mo stretchy="false">(</mo><mi>A</mi><mo stretchy="false">)</mo>
        <mo>+</mo><mi>P</mi><mo stretchy="false">(</mo><mi>B</mi><mo stretchy="false">)</mo><mo>−</mo><mi>P</mi>
        <mo stretchy="false">(</mo><mi>A</mi><mtext> and </mtext><mi>B</mi><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">P(A\text{ or }B)=P(A)+P(B)-P(A\text{ and }B)</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠷⠠⠁⠀⠕⠗⠀⠠⠃⠾⠀⠨⠅⠀⠠⠏⠷⠠⠁⠾⠬⠠⠏⠷⠠⠃⠾⠤⠠⠏⠷⠠⠁⠀⠁⠝⠙⠀⠰⠠⠃⠾")?;
    return Ok(());
}

#[test]
fn ex_6_45() -> Result<()> {
    // Example 6-45: Letter Next to Right Sign of Grouping [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>j</mi><mo>=</mo><mn>1</mn>
        <mo separator="true">,</mo><mn>2</mn><mo separator="true">,</mo><mo>…</mo><mo separator="true">,</mo><mi>n</mi>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(j=1, 2, \ldots, n)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠚⠀⠨⠅⠀⠼⠂⠠⠀⠼⠆⠠⠀⠄⠄⠄⠠⠀⠰⠝⠾")?;
    return Ok(());
}

#[test]
fn ex_6_46() -> Result<()> {
    // Example 6-46: Grouping Sign with Subscript/Superscript [katex]
    let expr = r#"<math><semantics><mrow><mi>R</mi>
        <msubsup><mo stretchy="false">]</mo><mi>a</mi><mi>b</mi></msubsup></mrow>
        <annotation encoding="application/x-tex">R]_a^b</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠗⠈⠾⠰⠁⠘⠃")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_6_47"]
fn ex_6_47() -> Result<()> {
    // Example 6-47: Single letter with Possessive Ending
    let expr = r#"<math><mo>△</mo><mi>C</mi><mtext>’s</mtext></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠀⠠⠉⠸⠄⠎")?;
    return Ok(());
}

#[test]
fn ex_6_48() -> Result<()> {
    // Example 6-48: English Modified Letter [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mi>x</mi><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup><mo separator="true">,</mo>
        <msup><mi>x</mi><mrow><mo mathvariant="normal">′</mo><mo mathvariant="normal">′</mo></mrow></msup>
        <mo separator="true">,</mo><msub><mi>x</mi><mn>1</mn></msub><mo separator="true">,</mo>
        <msub><mi>x</mi><mi>a</mi></msub><mo separator="true">,</mo><msup><mi>x</mi><mn>2</mn></msup>
        <mo separator="true">,</mo><mover accent="true"><mi>x</mi><mo>ˉ</mo></mover></mrow>
        <annotation encoding="application/x-tex">x&#x27;, x&#x27;&#x27;, x_1, x_a, x^2, \bar{x}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠠⠀⠭⠄⠄⠠⠀⠭⠂⠠⠀⠭⠰⠁⠠⠀⠭⠘⠆⠠⠀⠭⠱")?;
    return Ok(());
}

#[test]
fn ex_6_49() -> Result<()> {
    // Example 6-49: Not a Single Letter [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">x+y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠬⠽")?;
    return Ok(());
}

#[test]
fn ex_6_49_1() -> Result<()> {
    // Example 6-49: Not a Single Letter (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mo>−</mo><mi>a</mi></mrow>
        <annotation encoding="application/x-tex">-a</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠤⠁")?;
    return Ok(());
}

#[test]
fn ex_6_50() -> Result<()> {
    // Example 6-50: Not a Single Letter [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mi mathvariant="normal">%</mi></mrow>
        <annotation encoding="application/x-tex">x\%</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_6_51() -> Result<()> {
    // Example 6-51: Letter Following a Sign of Shape [katex]
    let expr = r#"<math><semantics><mrow><mi>m</mi><mi mathvariant="normal">∠</mi><mi>B</mi></mrow>
        <annotation encoding="application/x-tex">m\angle B</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠍⠫⠪⠀⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_6_52() -> Result<()> {
    // Example 6-52: Series of Modified and Unmodified Letters [katex]
    let expr = r#"<math><semantics><mrow><mi>n</mi><mo separator="true">,</mo><msub><mi>n</mi><mn>1</mn></msub>
        <mo separator="true">,</mo><msub><mi>n</mi><mn>2</mn></msub><mo separator="true">,</mo><mo>…</mo></mrow>
        <annotation encoding="application/x-tex">n, n_1, n_2, \ldots</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠰⠝⠠⠀⠝⠂⠠⠀⠝⠆⠠⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_6_53"]
fn ex_6_53() -> Result<()> {
    // Example 6-53: Chemical Symbol
    let expr = r#"<math><mi mathvariant="normal" intent=":chemical-element">H</mi></math>"#;
    test_braille("Nemeth", expr, "⠠⠓")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_7_1"]
fn ex_7_1() -> Result<()> {
    // Example 7-1: Single Letter in Italic Type
    let expr = r#"<math><mi mathvariant="italic">t</mi></math>"#;
    test_braille("Nemeth", expr, "⠨⠰⠞")?;
    return Ok(());
}

#[test]
fn ex_7_2() -> Result<()> {
    // Example 7-2: Single Letter in Barred Type [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="double-struck">R</mi></mrow>
        <annotation encoding="application/x-tex">\mathbb{R}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠸⠰⠠⠗")?;
    return Ok(());
}

#[test]
fn ex_7_3() -> Result<()> {
    // Example 7-3: Letters in Boldface Type [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="bold">j</mi></mrow>
        <annotation encoding="application/x-tex">\mathbf{j}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠚")?;
    return Ok(());
}

#[test]
fn ex_7_3_2() -> Result<()> {
    // Example 7-3: Letters in Boldface Type (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="bold">T</mi></mrow>
        <annotation encoding="application/x-tex">\mathbf{T}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠠⠞")?;
    return Ok(());
}

#[test]
fn ex_7_3_3() -> Result<()> {
    // Example 7-3: Letters in Boldface Type (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mtext>curl </mtext><mi mathvariant="bold">F</mi></mrow>
        <annotation encoding="application/x-tex">\text{curl }\mathbf{F}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠉⠥⠗⠇⠀⠸⠰⠠⠋")?;
    return Ok(());
}

#[test]
fn ex_7_3_4() -> Result<()> {
    // Example 7-3: Letters in Boldface Type (part 4) [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="bold-italic">α</mi></mrow>
        <annotation encoding="application/x-tex">\boldsymbol{\alpha}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠨⠁")?;
    return Ok(());
}

#[test]
fn ex_7_3_5() -> Result<()> {
    // Example 7-3: Letters in Boldface Type (part 5) [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="bold-italic">α</mi><mi mathvariant="bold-italic">β</mi></mrow>
        <annotation encoding="application/x-tex">\boldsymbol{\alpha}\boldsymbol{\beta}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠸⠨⠁⠸⠨⠃")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_7_3_6"]
fn ex_7_3_6() -> Result<()> {
    // Example 7-3: Letters in Boldface Type (part 6)
    let expr = r#"<math><mi mathvariant="bold">ш</mi></math>"#;
    test_braille("Nemeth", expr, "⠸⠈⠈⠱")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_7_4"]
fn ex_7_4() -> Result<()> {
    // Example 7-4: Single Letters in Script Type
    let expr = r#"<math><mi>𝒶</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠰⠁")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_7_4_2"]
fn ex_7_4_2() -> Result<()> {
    // Example 7-4: Single Letters in Script Type (part 2)
    let expr = r#"<math><mi>𝒜</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠰⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_7_5() -> Result<()> {
    // Example 7-5: Single Letters in Sans Serif Type [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="sans-serif">h</mi></mrow>
        <annotation encoding="application/x-tex">\mathsf{h}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠨⠰⠓")?;
    return Ok(());
}

#[test]
fn ex_7_5_2() -> Result<()> {
    // Example 7-5: Single Letters in Sans Serif Type (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="sans-serif">H</mi></mrow>
        <annotation encoding="application/x-tex">\mathsf{H}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠨⠰⠠⠓")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_7_6"]
fn ex_7_6() -> Result<()> {
    // Example 7-6: Mixed Typeforms with Letters
    let expr = r#"<math><mi>a</mi><mi mathvariant="italic">b</mi><mi mathvariant="bold">c</mi>
        <mi mathvariant="script">d</mi><mi>e</mi></math>"#;
    test_braille("Nemeth", expr, "⠁⠨⠰⠃⠸⠰⠉⠈⠰⠙⠑")?;
    return Ok(());
}

#[test]
fn ex_7_9() -> Result<()> {
    // Example 7-9: Three-Digit Number in Boldface Type [katex]
    let expr = r#"<math><semantics><mrow><mn mathvariant="bold">345</mn></mrow>
        <annotation encoding="application/x-tex">\mathbf{345}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠼⠒⠲⠢")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_7_10"]
fn ex_7_10() -> Result<()> {
    // Example 7-10: Decimal Number in Italic Type
    let expr = r#"<math><mn mathvariant="italic">3.5</mn></math>"#;
    test_braille("Nemeth", expr, "⠨⠼⠒⠨⠢")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_7_11"]
fn ex_7_11() -> Result<()> {
    // Example 7-11: Mixed Typeforms with Numerals
    let expr = r#"<math><mn mathvariant="italic">3</mn><mn mathvariant="bold">4</mn>
        <mn mathvariant="script">5</mn></math>"#;
    test_braille("Nemeth", expr, "⠨⠼⠒⠸⠼⠲⠈⠼⠢")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_7_12"]
fn ex_7_12() -> Result<()> {
    // Example 7-12: Mixed Typeforms with Numerals
    let expr = r#"<math><mn mathvariant="bold">4</mn><mn>35</mn></math>"#;
    test_braille("Nemeth", expr, "⠸⠼⠲⠼⠒⠢")?;
    return Ok(());
}

#[test]
fn ex_7_13() -> Result<()> {
    // Example 7-13: Word in Italic Type [katex]
    let expr = r#"<math><semantics><mrow><mn>6</mn><mrow><mtext> </mtext>
        <mtext mathvariant="italic">pieces</mtext></mrow><mtext> of pizza</mtext><mo>÷</mo><mn>2</mn>
        <mtext> people</mtext><mo>=</mo><mn>3</mn><mrow><mtext> </mtext>
        <mtext mathvariant="italic">pieces</mtext></mrow><mtext> per person</mtext></mrow>
        <annotation encoding="application/x-tex">6\textit{ pieces}\text{ of pizza}\div 2\text{ people}=3\textit{ pieces}\text{ per person}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠀⠨⠏⠊⠑⠉⠑⠎⠀⠕⠋⠀⠏⠊⠵⠵⠁⠨⠌⠆⠀⠏⠑⠕⠏⠇⠑⠀⠨⠅⠀⠼⠒⠀⠨⠏⠊⠑⠉⠑⠎⠀⠏⠑⠗⠀⠏⠑⠗⠎⠕⠝")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_7_14"]
fn ex_7_14() -> Result<()> {
    // Example 7-14: Hyphenated Expression in Italic Type
    let expr = r#"<math><mn mathvariant="italic">4.5</mn><mtext mathvariant="italic">-ohm</mtext></math>"#;
    test_braille("Nemeth", expr, "⠨⠼⠲⠨⠢⠤⠕⠓⠍")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_7_15"]
fn ex_7_15() -> Result<()> {
    // Example 7-15: Hyphenated Expression in Boldface Type
    let expr = r#"<math><mn mathvariant="bold">4.5</mn><mtext mathvariant="bold">-ft</mtext></math>"#;
    test_braille("Nemeth", expr, "⠸⠼⠲⠨⠢⠤⠋⠞")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_7_16"]
fn ex_7_16() -> Result<()> {
    // Example 7-16: Hyphenated Expression in Two Typeforms
    let expr = r#"<math><mn mathvariant="italic">4.5</mn><mtext>-ohm</mtext></math>"#;
    test_braille("Nemeth", expr, "⠨⠼⠲⠨⠢⠠⠄⠤⠕⠓⠍")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_7_17"]
fn ex_7_17() -> Result<()> {
    // Example 7-17: Hyphenated Expression in Two Typeforms
    let expr = r#"<math><mn mathvariant="italic">4.5</mn><mtext mathvariant="italic">-</mtext>
        <mtext mathvariant="bold-italic">ohm</mtext></math>"#;
    test_braille("Nemeth", expr, "⠨⠼⠲⠨⠢⠤⠸⠨⠕⠓⠍")?;
    return Ok(());
}

#[test]
fn ex_7_18() -> Result<()> {
    // Example 7-18: Phrase in italics [katex]
    let expr = r#"<math><semantics><mrow><mn>6</mn><mtext> pieces of pizza</mtext><mo>÷</mo><mn>2</mn>
        <mtext> people</mtext><mo>=</mo><mn>3</mn><mrow><mtext> </mtext><mtext mathvariant="italic">pieces</mtext>
        <mtext> </mtext><mtext mathvariant="italic">per</mtext><mtext> </mtext>
        <mtext mathvariant="italic">person</mtext></mrow></mrow>
        <annotation encoding="application/x-tex">6\text{ pieces of pizza}\div 2\text{ people}=3\textit{ pieces per person}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠀⠏⠊⠑⠉⠑⠎⠀⠕⠋⠀⠏⠊⠵⠵⠁⠨⠌⠆⠀⠏⠑⠕⠏⠇⠑⠀⠨⠅⠀⠼⠒⠀⠠⠄⠨⠀⠏⠊⠑⠉⠑⠎⠀⠏⠑⠗⠀⠏⠑⠗⠎⠕⠝⠀⠨⠠⠄")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_7_19"]
fn ex_7_19() -> Result<()> {
    // Example 7-19: Expression in Boldface Type
    let expr = r#"<math><mn mathvariant="bold">59</mn><mo mathvariant="bold">%</mo></math>"#;
    test_braille("Nemeth", expr, "⠠⠄⠸⠀⠼⠢⠔⠈⠴⠀⠸⠠⠄")?;
    return Ok(());
}

#[test]
fn ex_7_20() -> Result<()> {
    // Example 7-20: Bold Label; Italicized Statement [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>a</mi><mo>∘</mo></msup></mrow>
        <annotation encoding="application/x-tex">a^\circ</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_7_20_2() -> Result<()> {
    // Example 7-20: Bold Label; Italicized Statement (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><msup><mi>a</mi><mo>∘</mo></msup></mrow>
        <annotation encoding="application/x-tex">2a^\circ</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠁⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_7_21() -> Result<()> {
    // Example 7-21: Bold Label; Italics Disregarded in the Statement [katex]
    let expr = r#"<math><semantics><mrow><mi>m</mi><mo>=</mo><mn>2</mn></mrow>
        <annotation encoding="application/x-tex">m=2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠍⠀⠨⠅⠀⠼⠆")?;
    return Ok(());
}

#[test]
fn ex_7_21_1() -> Result<()> {
    // Example 7-21: Bold Label; Italics Disregarded in the Statement (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mi>n</mi><mo>=</mo><mn>1</mn></mrow>
        <annotation encoding="application/x-tex">n=1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠝⠀⠨⠅⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn ex_8_1() -> Result<()> {
    // Example 8-1: Closing Fraction Indicator [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>1</mn><mn>2</mn></mfrac><mo separator="true">,</mo>
        <mfrac><mn>2</mn><mn>4</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{1}{2}, \frac{2}{4}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠆⠼⠠⠀⠹⠆⠌⠲⠼")?;
    return Ok(());
}

#[test]
fn ex_8_1_1() -> Result<()> {
    // Example 8-1: Closing Fraction Indicator (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>3</mn><mn>4</mn></mfrac><mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">\frac{3}{4}.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠒⠌⠲⠼⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_1_2() -> Result<()> {
    // Example 8-1: Closing Fraction Indicator (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>2</mn><mn>3</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{2}{3}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠆⠌⠒⠼")?;
    return Ok(());
}

#[test]
fn ex_8_2() -> Result<()> {
    // Example 8-2: Closing Mixed Number Indicator [katex]
    let expr = r#"<math><semantics><mrow><mn>3</mn>
        <mstyle scriptlevel="0" displaystyle="false"><mfrac><mn>1</mn><mn>2</mn></mfrac></mstyle></mrow>
        <annotation encoding="application/x-tex">3\tfrac{1}{2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠸⠹⠂⠌⠆⠸⠼")?;
    return Ok(());
}

#[test]
fn ex_8_2_1() -> Result<()> {
    // Example 8-2: Closing Mixed Number Indicator (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mn>5</mn>
        <mstyle scriptlevel="0" displaystyle="false"><mfrac><mn>2</mn><mn>5</mn></mfrac></mstyle>
        <mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">5\tfrac{2}{5}.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠸⠹⠆⠌⠢⠸⠼⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_2_2() -> Result<()> {
    // Example 8-2: Closing Mixed Number Indicator (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mrow><mi mathvariant="normal">L</mi><mi mathvariant="normal">C</mi>
        <mi mathvariant="normal">D</mi></mrow><mo>=</mo><mn>10</mn></mrow>
        <annotation encoding="application/x-tex">\mathrm{LCD}=10</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠠⠇⠉⠙⠀⠨⠅⠀⠼⠂⠴")?;
    return Ok(());
}

#[test]
fn ex_8_3() -> Result<()> {
    // Example 8-3: Modification Terminator [katex]
    let expr = r#"<math><semantics><mrow><mover accent="true"><mtext>velocity</mtext><mo stretchy="true">‾</mo></mover>
        <mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">\overline{\text{velocity}}.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠧⠑⠇⠕⠉⠊⠞⠽⠣⠱⠻⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_4() -> Result<()> {
    // Example 8-4: Decimal Number Followed by a Period [katex]
    let expr = r#"<math><semantics><mrow><mn>98.6.</mn></mrow>
        <annotation encoding="application/x-tex">98.6.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠦⠨⠖⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_5() -> Result<()> {
    // Example 8-5: Closing Quotation Mark Inside the Switches [katex]
    let expr = r#"<math><semantics><mrow><mtext>“</mtext><mn>4.9</mn><mtext>”</mtext></mrow>
        <annotation encoding="application/x-tex">\text{“}4.9\text{”}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠦⠼⠲⠨⠔⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_6() -> Result<()> {
    // Example 8-6: Nemeth Roman Numeral Followed by a Period [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">I</mi><mo>+</mo><mrow><mi mathvariant="normal">I</mi>
        <mi mathvariant="normal">I</mi></mrow><mo>=</mo><mrow><mi mathvariant="normal">I</mi>
        <mi mathvariant="normal">I</mi><mi mathvariant="normal">I</mi></mrow><mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">\mathrm{I}+\mathrm{II}=\mathrm{III}.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠊⠬⠠⠠⠊⠊⠀⠨⠅⠀⠠⠠⠊⠊⠊⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_7() -> Result<()> {
    // Example 8-7: Period Following a Dash [katex]
    let expr = r#"<math><semantics><mrow><mn>24</mn><mo>=</mo><mn>6</mn><mo>+</mo>
        <munder accentunder="true"><mspace width="2em"/><mo stretchy="true">‾</mo></munder>
        <mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">24=6+\underline{\qquad}.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠲⠀⠨⠅⠀⠼⠖⠬⠀⠤⠤⠤⠤⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_8() -> Result<()> {
    // Example 8-8: Period Following an Ellipsis [katex]
    let expr = r#"<math><semantics><mrow><mn>3.1413</mn><mo separator="true">,</mo><mo>…</mo>
        <mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">3.1413, \ldots.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠂⠲⠂⠒⠠⠀⠄⠄⠄⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_8_1() -> Result<()> {
    // Example 8-8: Period Following an Ellipsis (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mn>5</mn><mi mathvariant="normal">%</mi></mrow>
        <annotation encoding="application/x-tex">5\%</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_8_9() -> Result<()> {
    // Example 8-9: Semicolon Following a Reference Indicator [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>y</mi><mi mathvariant="normal">∞</mi></msub></mrow>
        <annotation encoding="application/x-tex">y_\infty</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠽⠰⠠⠿")?;
    return Ok(());
}

#[test]
fn ex_8_9_2() -> Result<()> {
    // Example 8-9: Semicolon Following a Reference Indicator (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi>y</mi><mo stretchy="false">(</mo>
        <msub><mi>T</mi><mi>max</mi><mo>⁡</mo></msub><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">y(T_{\max})</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠽⠷⠠⠞⠰⠍⠁⠭⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_8_9_1() -> Result<()> {
    // Example 8-9: Semicolon Following a Reference Indicator (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mo>−</mo><mi>max</mi><mo>⁡</mo><mi mathvariant="normal">∣</mi><mi>y</mi>
        <mi mathvariant="normal">∣</mi></mrow>
        <annotation encoding="application/x-tex">-\max|y|</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠤⠍⠁⠭⠀⠳⠽⠳")?;
    return Ok(());
}

#[test]
fn ex_8_9_4() -> Result<()> {
    // Example 8-9: Semicolon Following a Reference Indicator (part 4) [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>ε</mi><mrow><mi>m</mi><mi>a</mi><mi>c</mi><mi>h</mi></mrow></msub>
        <mo>+</mo><mn>1</mn><mo>&gt;</mo><mn>1</mn></mrow>
        <annotation encoding="application/x-tex">\varepsilon_{\mathit{mach}}+1&gt;1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠑⠰⠍⠁⠉⠓⠐⠬⠂⠀⠨⠂⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn ex_8_10() -> Result<()> {
    // Example 8-10: Period Following a General Omission Symbol [katex]
    let expr = r#"<math><semantics><mrow><mn>5</mn><mo>×</mo><mn>3</mn><mo>=</mo><mo stretchy="false">?</mo>
        <mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">5\times 3=?.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠈⠡⠒⠀⠨⠅⠀⠿⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_11() -> Result<()> {
    // Example 8-11: Period Following a Single Letter [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mo>−</mo><mi>b</mi><mo separator="true">,</mo><mi>c</mi>
        <mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">a-b, c.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠤⠃⠠⠀⠰⠉⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_12() -> Result<()> {
    // Example 8-12: Period Following a Letter [katex]
    let expr = r#"<math><semantics><mrow><mn>27</mn><mo>−</mo><mn>3</mn><mo>=</mo><mi>y</mi>
        <mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">27-3=y.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠶⠤⠒⠀⠨⠅⠀⠽⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_12_1() -> Result<()> {
    // Example 8-12: Period Following a Letter (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mi>y</mi><mo>=</mo><mn>24</mn></mrow>
        <annotation encoding="application/x-tex">y=24</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠽⠀⠨⠅⠀⠼⠆⠲")?;
    return Ok(());
}

#[test]
fn ex_8_13() -> Result<()> {
    // Example 8-13: Period Following a Three-Letter Sequence [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">△</mi><mi>A</mi><mi>B</mi><mi>C</mi>
        <mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">\triangle ABC.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠀⠠⠁⠠⠃⠠⠉⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_14() -> Result<()> {
    // Example 8-14: Period Following a Subscript Word [katex]
    let expr = r#"<math><semantics><mrow><msub><mn>13</mn><mtext>seven</mtext></msub>
        <mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">13_{\text{seven}}.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠒⠰⠎⠑⠧⠑⠝⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_15() -> Result<()> {
    // Example 8-15: Period Following a Contracted Bar Modifier [katex]
    let expr = r#"<math><semantics><mrow><mover accent="true"><mi>x</mi><mo>ˉ</mo></mover>
        <mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">\bar{x}.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠸⠲")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_8_16"]
fn ex_8_16() -> Result<()> {
    // Example 8-16: Closing Quotation Mark Following a Radical Sign
    let expr = r#"<math><mtext>“</mtext><mo>√</mo><mtext>”</mtext></math>"#;
    test_braille("Nemeth", expr, "⠦⠜⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_17() -> Result<()> {
    // Example 8-17: Closing Quotation Mark Following a Triangle [katex]
    let expr = r#"<math><semantics><mrow><mtext>“</mtext><mi mathvariant="normal">□</mi><mo>+</mo><mo>◯</mo><mo>=</mo>
        <mi mathvariant="normal">△</mi><mtext>”</mtext></mrow>
        <annotation encoding="application/x-tex">\text{“}\square+\bigcirc=\triangle\text{”}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠦⠫⠲⠬⠫⠉⠀⠨⠅⠀⠫⠞⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_18() -> Result<()> {
    // Example 8-18: Closing Quotation Mark Following a Plus Sign [katex]
    let expr = r#"<math><semantics><mrow><mtext>“</mtext><mo>+</mo><mtext>”</mtext></mrow>
        <annotation encoding="application/x-tex">\text{“}+\text{”}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠦⠬⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_19() -> Result<()> {
    // Example 8-19: Quotation Mark Following Comparison Signs [katex]
    let expr = r#"<math><semantics><mrow><mtext>“</mtext><mo>&lt;</mo><mtext>”</mtext></mrow>
        <annotation encoding="application/x-tex">\text{“}&lt;\text{”}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠦⠐⠅⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_19_1() -> Result<()> {
    // Example 8-19: Quotation Mark Following Comparison Signs (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mtext>“</mtext><mo>=</mo><mtext>”</mtext></mrow>
        <annotation encoding="application/x-tex">\text{“}=\text{”}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠦⠨⠅⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_19_2() -> Result<()> {
    // Example 8-19: Quotation Mark Following Comparison Signs (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mtext>“</mtext><mo>&gt;</mo><mtext>”</mtext></mrow>
        <annotation encoding="application/x-tex">\text{“}&gt;\text{”}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠦⠨⠂⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_20() -> Result<()> {
    // Example 8-20: Quotation Marks and Parentheses [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mtext>“</mtext><mn>.8</mn><mtext>”</mtext>
        <mo stretchy="false">)</mo><mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">(\text{“}.8\text{”}).</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠸⠦⠼⠨⠦⠸⠴⠾⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_21() -> Result<()> {
    // Example 8-21: Period Following Closing Parenthesis [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mtext>five</mtext><mo>+</mo><mtext>seven</mtext>
        <mo stretchy="false">)</mo><mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">(\text{five}+\text{seven}).</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠋⠊⠧⠑⠬⠎⠑⠧⠑⠝⠾⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_22() -> Result<()> {
    // Example 8-22: Quote Marks After Abbreviated Function Names [katex]
    let expr = r#"<math><semantics><mrow><mtext>“</mtext><mi>sin</mi><mo>⁡</mo><mtext>”</mtext></mrow>
        <annotation encoding="application/x-tex">\text{“}\sin\text{”}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠦⠎⠊⠝⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_22_1() -> Result<()> {
    // Example 8-22: Quote Marks After Abbreviated Function Names (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mtext>“</mtext><mi>cos</mi><mo>⁡</mo><mtext>”</mtext></mrow>
        <annotation encoding="application/x-tex">\text{“}\cos\text{”}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠦⠉⠕⠎⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_23() -> Result<()> {
    // Example 8-23: Period Following a Percent Symbol [katex]
    let expr = r#"<math><semantics><mrow><mn>100</mn><mi mathvariant="normal">%</mi>
        <mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">100\%.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠴⠈⠴⠸⠲")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_8_24"]
fn ex_8_24() -> Result<()> {
    // Example 8-24: Period Following the Cent Symbol
    let expr = r#"<math><mn>48</mn><mi>¢</mi><mo>.</mo></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠦⠈⠉⠸⠲")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_8_24_1"]
fn ex_8_24_1() -> Result<()> {
    // Example 8-24: Period Following the Cent Symbol (part 1)
    let expr = r#"<math><mn>16</mn><mi>¢</mi><mo>×</mo><mn>3</mn><mo>=</mo><mn>48</mn><mi>¢</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠖⠈⠉⠈⠡⠒⠀⠨⠅⠀⠼⠲⠦⠈⠉")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_8_25"]
fn ex_8_25() -> Result<()> {
    // Example 8-25: Closing Quotation Mark Following a Comma
    let expr = r#"<math><mn>3</mn><mi>y</mi><mo>,</mo><mo>”</mo></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠽⠠⠸⠴")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_8_26"]
fn ex_8_26() -> Result<()> {
    // Example 8-26: Closing Quotation Mark Following a Dash
    let expr = r#"<math><mo>(</mo><mo>—</mo><mo>“</mo><mn>.2</mn><mo>”</mo><mo>)</mo></math>"#;
    test_braille("Nemeth", expr, "⠷⠤⠤⠸⠦⠼⠨⠆⠸⠴⠾")?;
    return Ok(());
}

#[test]
fn ex_8_27() -> Result<()> {
    // Example 8-27: Quotation Mark at the Beginning of a Line [katex]
    let expr = r#"<math><semantics><mrow><mtext>“</mtext><mn>2.4</mn><mtext>”</mtext></mrow>
        <annotation encoding="application/x-tex">\text{“}2.4\text{”}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠦⠼⠆⠨⠲⠸⠴")?;
    return Ok(());
}

#[test]
fn ex_8_28() -> Result<()> {
    // Example 8-28: Period After an Abbreviation [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mi mathvariant="normal">/</mi><mn>4</mn><mtext> c.</mtext></mrow>
        <annotation encoding="application/x-tex">1/4\text{ c.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠲⠀⠰⠉⠲")?;
    return Ok(());
}

#[test]
fn ex_8_29() -> Result<()> {
    // Example 8-29: Period After an Abbreviation [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><mtext> mi.</mtext><mi mathvariant="normal">/</mi>
        <mtext>min.</mtext></mrow>
        <annotation encoding="application/x-tex">2\ \text{mi.}/\text{min.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠀⠍⠊⠲⠸⠌⠍⠊⠝⠲")?;
    return Ok(());
}

#[test]
fn ex_8_30() -> Result<()> {
    // Example 8-30: Period and Comma After an Abbreviation [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">{</mo><mtext>Wed.</mtext><mo separator="true">,</mo>
        <mtext>Thurs.</mtext><mo separator="true">,</mo><mtext>Fri.</mtext><mo stretchy="false">}</mo></mrow>
        <annotation encoding="application/x-tex">\{\text{Wed.}, \text{Thurs.}, \text{Fri.}\}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠠⠺⠑⠙⠲⠂⠀⠠⠞⠓⠥⠗⠎⠲⠂⠀⠠⠋⠗⠊⠲⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_8_31() -> Result<()> {
    // Example 8-31: Period After an Abbreviation in Subscript [katex]
    let expr = r#"<math><semantics><mrow><msub><mi mathvariant="normal">△</mi><mtext>reg. polygon</mtext></msub></mrow>
        <annotation encoding="application/x-tex">\triangle_{\text{reg. polygon}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠰⠗⠑⠛⠲⠀⠰⠏⠕⠇⠽⠛⠕⠝")?;
    return Ok(());
}

#[test]
fn ex_8_32() -> Result<()> {
    // Example 8-32: Period After an Abbreviation [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>1</mn><mn>2</mn></mfrac><mtext>-ft.</mtext></mrow>
        <annotation encoding="application/x-tex">\frac{1}{2}\text{-ft.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠆⠼⠤⠋⠞⠲")?;
    return Ok(());
}

#[test]
fn ex_8_33() -> Result<()> {
    // Example 8-33: Period After a Word [katex]
    let expr = r#"<math><semantics><mrow><mtext>rate</mtext><mo>×</mo><mtext>time</mtext>
        <mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">\text{rate}\times\text{time}.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠗⠁⠞⠑⠈⠡⠞⠊⠍⠑⠲")?;
    return Ok(());
}

#[test]
fn ex_8_34() -> Result<()> {
    // Example 8-34: Before a Comma Following a Number [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>0</mn><mo separator="true">,</mo><mn>1</mn>
        <mo separator="true">,</mo><mn>2</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(0, 1, 2)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠴⠠⠀⠂⠠⠀⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_8_35() -> Result<()> {
    // Example 8-35: Before a Comma Following a Word [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">{</mo><mtext>pennies</mtext><mo separator="true">,</mo>
        <mtext>nickels</mtext><mo separator="true">,</mo><mtext>half-dollars</mtext><mo stretchy="false">}</mo></mrow>
        <annotation encoding="application/x-tex">\{\text{pennies}, \text{nickels}, \text{half-dollars}\}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠏⠑⠝⠝⠊⠑⠎⠂⠀⠝⠊⠉⠅⠑⠇⠎⠂⠀⠓⠁⠇⠋⠤⠙⠕⠇⠇⠁⠗⠎⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_8_36() -> Result<()> {
    // Example 8-36: Before a Hyphen Following a Letter Combination [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mi>y</mi><mtext>-plane</mtext></mrow>
        <annotation encoding="application/x-tex">xy\text{-plane}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠽⠤⠏⠇⠁⠝⠑")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_8_37"]
fn ex_8_37() -> Result<()> {
    // Example 8-37: Before a Short Dash Following a Number
    let expr = r#"<math><mn>6.5</mn><mo>–</mo><mn>7.5</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠨⠢⠤⠤⠼⠶⠨⠢")?;
    return Ok(());
}

#[test]
fn ex_8_38() -> Result<()> {
    // Example 8-38: Before a Period Following a Quotation Mark [katex]
    let expr = r#"<math><semantics><mrow><mtext>“</mtext><mn>100</mn><mi mathvariant="normal">%</mi><mtext>”</mtext>
        <mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">\text{“}100\%\text{”}.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠦⠼⠂⠴⠴⠈⠴⠸⠴⠲")?;
    return Ok(());
}

#[test]
fn ex_8_38_1() -> Result<()> {
    // Example 8-38: Before a Period Following a Quotation Mark (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mn>1000</mn><mi mathvariant="normal">%</mi></mrow>
        <annotation encoding="application/x-tex">1000\%</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠴⠴⠈⠴")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_8_39"]
fn ex_8_39() -> Result<()> {
    // Example 8-39: Plural Math Symbol (Apostrophe-s Added)
    let expr = r#"<math><mover><mi>x</mi><mo>~</mo></mover><mtext>’s</mtext></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠣⠈⠱⠻⠸⠄⠎")?;
    return Ok(());
}

#[test]
fn ex_8_40() -> Result<()> {
    // Example 8-40: Plural Math Symbol (Apostrophe-s Added) [katex]
    let expr = r#"<math><semantics><mrow><mover accent="true"><mi>x</mi><mo>ˉ</mo></mover><mtext>’s</mtext></mrow>
        <annotation encoding="application/x-tex">\bar{x}\text{’s}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠸⠄⠎")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_8_41"]
fn ex_8_41() -> Result<()> {
    // Example 8-41: Plural Shape ("s" Added)
    let expr = r#"<math><mi>⦞</mi><mtext>&#xA0;</mtext><mn>1</mn></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠎⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn ex_8_43() -> Result<()> {
    // Example 8-43: Plural Math Symbol (Apostrophe-s Added) [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mn>2</mn></msup><mtext>’s</mtext></mrow>
        <annotation encoding="application/x-tex">x^2\text{’s}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠸⠄⠎")?;
    return Ok(());
}

#[test]
fn ex_8_44() -> Result<()> {
    // Example 8-44: Plural Math Symbol (Apostrophe-s Added) [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>c</mi><mi>i</mi></msub><mtext>’s</mtext></mrow>
        <annotation encoding="application/x-tex">c_i\text{’s}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠉⠰⠊⠸⠄⠎")?;
    return Ok(());
}

#[test]
fn ex_8_45() -> Result<()> {
    // Example 8-45: Plural Math Symbols (Apostrophe-s Added) [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>c</mi><mn>1</mn></msub><mtext>’s</mtext><mo separator="true">,</mo>
        <msub><mi>c</mi><mn>2</mn></msub><mtext>’s</mtext><mo separator="true">,</mo><mo>…</mo>
        <mo separator="true">,</mo><msub><mi>c</mi><mi>n</mi></msub><mtext>’s</mtext></mrow>
        <annotation encoding="application/x-tex">c_1\text{’s}, c_2\text{’s}, \ldots, c_n\text{’s}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠉⠂⠸⠄⠎⠠⠀⠉⠆⠸⠄⠎⠠⠀⠄⠄⠄⠠⠀⠉⠰⠝⠸⠄⠎")?;
    return Ok(());
}

#[test]
fn ex_8_46() -> Result<()> {
    // Example 8-46: Colon Meaning "Such That" [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">{</mo><mi>x</mi><mo>:</mo><mi>x</mi><mo>&gt;</mo>
        <mn>0</mn><mo stretchy="false">}</mo></mrow>
        <annotation encoding="application/x-tex">\{x: x&gt;0\}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠰⠭⠸⠒⠀⠭⠀⠨⠂⠀⠼⠴⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_8_47() -> Result<()> {
    // Example 8-47: Unspaced Colon [katex]
    let expr = r#"<math><semantics><mrow><mi>f</mi><mo>:</mo><mo stretchy="false">(</mo><mi>x</mi>
        <mo separator="true">,</mo><mi>y</mi><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">f:(x, y)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠰⠋⠸⠒⠷⠭⠠⠀⠽⠾")?;
    return Ok(());
}

#[test]
fn ex_8_48() -> Result<()> {
    // Example 8-48: Colon in Mapping Notation [katex]
    let expr = r#"<math><semantics><mrow><mi>n</mi><mo>:</mo><mi>v</mi><mo>→</mo><mi>r</mi></mrow>
        <annotation encoding="application/x-tex">n: v\rightarrow r</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠰⠝⠸⠒⠀⠧⠀⠫⠕⠀⠗")?;
    return Ok(());
}

#[test]
fn ex_8_49() -> Result<()> {
    // Example 8-49: Colon in Digital Time [katex]
    let expr = r#"<math><semantics><mrow><mn>3</mn><mo lspace="0em" rspace="0em">:</mo><mn>15</mn><mo>+</mo><mn>1</mn>
        <mtext> hour</mtext><mo>=</mo>
        <munder accentunder="true"><mspace width="2em"/><mo stretchy="true">‾</mo></munder></mrow>
        <annotation encoding="application/x-tex">3{:}15+1\text{ hour}=\underline{\qquad}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠸⠒⠼⠂⠢⠬⠂⠀⠓⠕⠥⠗⠀⠨⠅⠀⠤⠤⠤⠤")?;
    return Ok(());
}

#[test]
fn ex_8_50() -> Result<()> {
    // Example 8-50: Numeric Comma [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">$</mi><mn>1,000,000</mn></mrow>
        <annotation encoding="application/x-tex">\$1{,}000{,}000</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠂⠠⠴⠴⠴⠠⠴⠴⠴")?;
    return Ok(());
}

#[test]
fn ex_8_51() -> Result<()> {
    // Example 8-51: Comma Between Two Letters [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>x</mi><mo separator="true">,</mo><mi>y</mi>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(x, y)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠠⠀⠽⠾")?;
    return Ok(());
}

#[test]
fn ex_8_52() -> Result<()> {
    // Example 8-52: Comma Between Two Numbers [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mo>−</mo><mn>3</mn><mo separator="true">,</mo>
        <mn>2</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(-3,2)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠤⠒⠠⠀⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_8_54() -> Result<()> {
    // Example 8-54: Ellipsis [katex]
    let expr = r#"<math><semantics><mrow><mn>0.993939</mn><mo>…</mo><mo>×</mo>
        <msup><mn>10</mn><mrow><mn>20</mn><mo>−</mo><mn>15</mn></mrow></msup></mrow>
        <annotation encoding="application/x-tex">0.993939\ldots\times 10^{20-15}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠴⠨⠔⠔⠒⠔⠒⠔⠀⠄⠄⠄⠀⠈⠡⠂⠴⠘⠆⠴⠤⠂⠢")?;
    return Ok(());
}

#[test]
fn ex_8_55() -> Result<()> {
    // Example 8-55: Long Dash [katex]
    let expr = r#"<math><semantics><mrow>
        <munder accentunder="true"><mspace width="2em"/><mo stretchy="true">‾</mo></munder><mo>−</mo><mn>5</mn>
        <mo>=</mo><mn>3</mn></mrow>
        <annotation encoding="application/x-tex">\underline{\qquad}-5=3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠤⠤⠤⠤⠀⠤⠼⠢⠀⠨⠅⠀⠼⠒")?;
    return Ok(());
}

#[test]
fn ex_8_56() -> Result<()> {
    // Example 8-56: Grouping Symbol Applies to the Long Dash [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo>
        <munder accentunder="true"><mspace width="2em"/><mo stretchy="true">‾</mo></munder><mo separator="true">,</mo>
        <mn>4</mn><mo separator="true">,</mo><mn>6</mn><mo separator="true">,</mo><mn>8</mn><mo separator="true">,</mo>
        <munder accentunder="true"><mspace width="2em"/><mo stretchy="true">‾</mo></munder>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(\underline{\qquad}, 4, 6, 8, \underline{\qquad})</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠤⠤⠤⠤⠠⠀⠲⠠⠀⠖⠠⠀⠦⠠⠀⠤⠤⠤⠤⠾")?;
    return Ok(());
}

#[test]
fn ex_8_57() -> Result<()> {
    // Example 8-57: Dollar Symbol Applies to the Long Dash [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">$</mi><mn>2</mn><mo>+</mo>
        <mi mathvariant="normal">$</mi><mn>3</mn><mo>=</mo><mi mathvariant="normal">$</mi>
        <munder accentunder="true"><mspace width="2em"/><mo stretchy="true">‾</mo></munder></mrow>
        <annotation encoding="application/x-tex">\$2+\$3=\$\underline{\qquad}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠆⠬⠈⠎⠒⠀⠨⠅⠀⠈⠎⠤⠤⠤⠤")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_8_58"]
fn ex_8_58() -> Result<()> {
    // Example 8-58: Cent Symbol Applies to the Long Dash
    let expr = r#"<math><mn>2</mn><mi>¢</mi><mo>+</mo><mn>3</mn><mi>¢</mi><mo>=</mo>
        <munder><mspace width="2em"/><mo>_</mo></munder><mi>¢</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠈⠉⠬⠒⠈⠉⠀⠨⠅⠀⠤⠤⠤⠤⠈⠉")?;
    return Ok(());
}

#[test]
fn ex_8_59() -> Result<()> {
    // Example 8-59: Percent Symbol Applies to the Long Dash [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><mi mathvariant="normal">%</mi><mo>+</mo><mn>3</mn>
        <mi mathvariant="normal">%</mi><mo>=</mo>
        <munder accentunder="true"><mspace width="2em"/><mo stretchy="true">‾</mo></munder>
        <mi mathvariant="normal">%</mi></mrow>
        <annotation encoding="application/x-tex">2\%+3\%=\underline{\qquad}\%</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠈⠴⠬⠒⠈⠴⠀⠨⠅⠀⠤⠤⠤⠤⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_8_60() -> Result<()> {
    // Example 8-60: Pound Symbol Applies to the Long Dash [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">£</mi><mn>2</mn><mo>+</mo>
        <mi mathvariant="normal">£</mi><mn>3</mn><mo>=</mo><mi mathvariant="normal">£</mi>
        <munder accentunder="true"><mspace width="2em"/><mo stretchy="true">‾</mo></munder></mrow>
        <annotation encoding="application/x-tex">£2+£3=£\underline{\qquad}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠇⠆⠬⠈⠇⠒⠀⠨⠅⠀⠈⠇⠤⠤⠤⠤")?;
    return Ok(());
}

#[test]
fn ex_8_61() -> Result<()> {
    // Example 8-61: Decimal Point Applies to the Long Dash [katex]
    let expr = r#"<math><semantics><mrow><mn>4</mn><mi mathvariant="normal">%</mi><mo>=</mo>
        <mi mathvariant="normal">.</mi>
        <munder accentunder="true"><mspace width="2em"/><mo stretchy="true">‾</mo></munder></mrow>
        <annotation encoding="application/x-tex">4\%=.\underline{\qquad}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠈⠴⠀⠨⠅⠀⠨⠐⠤⠤⠤⠤")?;
    return Ok(());
}

#[test]
fn ex_8_62() -> Result<()> {
    // Example 8-62: Double Prime Symbol Applies to the Long Dash [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mn>12</mn><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup><mo>=</mo>
        <msup><munder accentunder="true"><mspace width="2em"/><mo stretchy="true">‾</mo></munder>
        <mrow><mo mathvariant="normal">′</mo><mo mathvariant="normal">′</mo></mrow></msup></mrow>
        <annotation encoding="application/x-tex">12&#x27;=\underline{\qquad}&#x27;&#x27;</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠄⠀⠨⠅⠀⠤⠤⠤⠤⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_8_63() -> Result<()> {
    // Example 8-63: Ellipsis [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mo separator="true">,</mo><mi>a</mi><mi>r</mi>
        <mo separator="true">,</mo><mi>a</mi><msup><mi>r</mi><mn>2</mn></msup><mo separator="true">,</mo>
        <mo>…</mo></mrow><annotation encoding="application/x-tex">a, ar, ar^2, \ldots</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠰⠁⠠⠀⠁⠗⠠⠀⠁⠗⠘⠆⠠⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_8_65() -> Result<()> {
    // Example 8-65: Period Applies to the Ellipsis [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>+</mo><mi>y</mi><mo>+</mo><mo>…</mo>
        <mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">x+y+\ldots.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠬⠽⠬⠀⠄⠄⠄⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_8_66() -> Result<()> {
    // Example 8-66: Ellipsis Followed by a Termination Indicator [katex]
    let expr = r#"<math><semantics><mrow>
        <msqrt><mrow><mi>a</mi><mo>+</mo><mi>b</mi><mo>+</mo><mi>c</mi><mo>+</mo><mo>…</mo></mrow></msqrt></mrow>
        <annotation encoding="application/x-tex">\sqrt{a+b+c+\ldots}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠜⠁⠬⠃⠬⠉⠬⠀⠄⠄⠄⠻")?;
    return Ok(());
}

#[test]
fn ex_8_67() -> Result<()> {
    // Example 8-67: Ellipsis with Related Grouping Symbol [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mo>…</mo><mo separator="true">,</mo><mo>−</mo>
        <mn>1</mn><mo separator="true">,</mo><mn>0</mn><mo separator="true">,</mo><mn>1</mn><mo separator="true">,</mo>
        <mo>…</mo><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(\ldots, -1, 0, 1, \ldots)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠄⠄⠄⠠⠀⠤⠂⠠⠀⠴⠠⠀⠂⠠⠀⠄⠄⠄⠾")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_8_68"]
fn ex_8_68() -> Result<()> {
    // Example 8-68: Ellipsis with Related Cent Symbol
    let expr = r#"<math><mn>12</mn><mi>¢</mi><mo>+</mo><mn>14</mn><mi>¢</mi><mo>=</mo><mi>…</mi><mi>¢</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠈⠉⠬⠂⠲⠈⠉⠀⠨⠅⠀⠄⠄⠄⠈⠉")?;
    return Ok(());
}

#[test]
fn ex_9_1_3() -> Result<()> {
    // Example 9-1: Footnote Denoted by a Letter (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi mathvariant="normal">$</mi><mn>1,715</mn>
        <mo>+</mo><mi mathvariant="normal">$</mi><mn>1,870</mn><mo>+</mo><mi mathvariant="normal">$</mi><mn>680</mn>
        <mo stretchy="false">)</mo><mo>=</mo><mi mathvariant="normal">$</mi><mn>4,265</mn></mrow>
        <annotation encoding="application/x-tex">(\$1{,}715+\$1{,}870+\$680)=\$4{,}265</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠷⠈⠎⠂⠠⠶⠂⠢⠬⠈⠎⠂⠠⠦⠶⠴⠬⠈⠎⠖⠦⠴⠾⠀⠨⠅⠀⠈⠎⠲⠠⠆⠖⠢")?;
    return Ok(());
}

#[test]
fn ex_9_2() -> Result<()> {
    // Example 9-2: Footnote Denoted by a Numeral [katex]
    let expr = r#"<math><semantics><mrow><mn>1.4709</mn><mo>×</mo><msup><mn>10</mn><mn>8</mn></msup>
        <mtext> km.</mtext></mrow>
        <annotation encoding="application/x-tex">1.4709\times 10^8\text{ km.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠲⠶⠴⠔⠈⠡⠂⠴⠘⠦⠀⠅⠍⠲")?;
    return Ok(());
}

#[test]
fn ex_9_7() -> Result<()> {
    // Example 9-7: Icon [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mn>4</mn></msup><mo>−</mo>
        <msup><mi>y</mi><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">x^4-y^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠲⠐⠤⠽⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_9_7_1() -> Result<()> {
    // Example 9-7: Icon (part 1) [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>5</mn><mi>y</mi><mo>−</mo>
        <mn>112</mn></mrow><annotation encoding="application/x-tex">x^2+5y-112</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠐⠬⠢⠽⠤⠂⠂⠆")?;
    return Ok(());
}

#[test]
fn ex_10_1() -> Result<()> {
    // Example 10-1: Literary Abbreviation for "versus" [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mi mathvariant="normal">/</mi><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">1/x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠭")?;
    return Ok(());
}

#[test]
fn ex_10_1_1() -> Result<()> {
    // Example 10-1: Literary Abbreviation for "versus" (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><mi mathvariant="normal">/</mi><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">2/x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠸⠌⠭")?;
    return Ok(());
}

#[test]
fn ex_10_4() -> Result<()> {
    // Example 10-4: Literary Initialism in Math Context [katex]
    let expr = r#"<math><semantics><mrow><mrow><mi mathvariant="normal">S</mi><mi mathvariant="normal">D</mi></mrow>
        <mo>=</mo><mtext>Standard Deviation</mtext></mrow>
        <annotation encoding="application/x-tex">\mathrm{SD}=\text{Standard Deviation}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠠⠠⠎⠙⠀⠨⠅⠀⠠⠎⠞⠁⠝⠙⠁⠗⠙⠀⠠⠙⠑⠧⠊⠁⠞⠊⠕⠝")?;
    return Ok(());
}

#[test]
fn ex_10_5() -> Result<()> {
    // Example 10-5: Measurement Abbreviation for "yard" [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mi mathvariant="normal">/</mi><mn>2</mn><mtext> yd.</mtext></mrow>
        <annotation encoding="application/x-tex">1/2\text{ yd.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠆⠀⠽⠙⠲")?;
    return Ok(());
}

#[test]
fn ex_10_6() -> Result<()> {
    // Example 10-6: Measurement Abbreviation for "gram" [katex]
    let expr = r#"<math><semantics><mrow><mn>9.80</mn><mtext> </mtext><mi mathvariant="normal">g</mi></mrow>
        <annotation encoding="application/x-tex">9.80\ \mathrm{g}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠨⠦⠴⠀⠰⠛")?;
    return Ok(());
}

#[test]
fn ex_10_7() -> Result<()> {
    // Example 10-7: Measurement Abbreviation for "meter" [katex]
    let expr = r#"<math><semantics><mrow><mn>100.0</mn><mtext> m</mtext></mrow>
        <annotation encoding="application/x-tex">100.0\text{ m}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠴⠨⠴⠀⠰⠍")?;
    return Ok(());
}

#[test]
fn ex_10_8() -> Result<()> {
    // Example 10-8: Measurement Abbreviation for "square inch" [katex]
    let expr = r#"<math><semantics><mrow><mn>2.5</mn><mtext> sq. inch</mtext></mrow>
        <annotation encoding="application/x-tex">2.5\text{ sq. inch}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠨⠢⠀⠎⠟⠲⠀⠊⠝⠉⠓")?;
    return Ok(());
}

#[test]
fn ex_10_9() -> Result<()> {
    // Example 10-9: Measurement Abbreviation for "miles per hour" [katex]
    let expr = r#"<math><semantics><mrow><mn>10.5</mn><mtext> m.p.h.</mtext></mrow>
        <annotation encoding="application/x-tex">10.5\text{ m.p.h.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠨⠢⠀⠍⠲⠏⠲⠓⠲")?;
    return Ok(());
}

#[test]
fn ex_10_10() -> Result<()> {
    // Example 10-10: Measurement Abbreviation for "miles/hour" [katex]
    let expr = r#"<math><semantics><mrow><mn>60</mn><mtext> mi.</mtext><mi mathvariant="normal">/</mi>
        <mtext>hr.</mtext></mrow>
        <annotation encoding="application/x-tex">60\ \text{mi.}/\text{hr.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠴⠀⠍⠊⠲⠸⠌⠓⠗⠲")?;
    return Ok(());
}

#[test]
fn ex_10_11() -> Result<()> {
    // Example 10-11: Measurement Abbreviation for "foot-pounds" [katex]
    let expr = r#"<math><semantics><mrow><mn>6.3</mn><mtext> ft.-lbs.</mtext></mrow>
        <annotation encoding="application/x-tex">6.3\text{ ft.-lbs.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠨⠒⠀⠋⠞⠲⠤⠇⠃⠎⠲")?;
    return Ok(());
}

#[test]
fn ex_10_12() -> Result<()> {
    // Example 10-12: Measurement Abbreviation for "foot" squared [katex]
    let expr = r#"<math><semantics><mrow><mn>5</mn><mtext> </mtext>
        <msup><mrow><mi mathvariant="normal">f</mi><mi mathvariant="normal">t</mi></mrow><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">5\ \mathrm{ft}^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠀⠋⠞⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_10_14() -> Result<()> {
    // Example 10-14: Abbreviated Function Name [katex]
    let expr = r#"<math><semantics><mrow><mi>sin</mi><mo>⁡</mo><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">\sin x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_10_18() -> Result<()> {
    // Example 10-18: Single-Letter Abbreviation with No Period [katex]
    let expr = r#"<math><semantics><mrow><mn>10</mn><mtext> g</mtext><mo>+</mo><mn>10</mn><mtext> g</mtext><mo>=</mo>
        <mn>20</mn><mtext> g</mtext></mrow>
        <annotation encoding="application/x-tex">10\text{ g}+10\text{ g}=20\text{ g}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠀⠰⠛⠀⠬⠂⠴⠀⠰⠛⠀⠨⠅⠀⠼⠆⠴⠀⠰⠛")?;
    return Ok(());
}

#[test]
fn ex_10_19() -> Result<()> {
    // Example 10-19: Single-Letter Abbreviation with No Period [katex]
    let expr = r#"<math><semantics><mrow><mtext>lat. </mtext><msup><mn>30</mn><mo>∘</mo></msup>
        <msup><mn>20</mn><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup><mtext> N</mtext></mrow>
        <annotation encoding="application/x-tex">\text{lat. }30^\circ 20&#x27;\text{ N}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠇⠁⠞⠲⠀⠼⠒⠴⠘⠨⠡⠐⠆⠴⠄⠀⠰⠠⠝")?;
    return Ok(());
}

#[test]
fn ex_10_20() -> Result<()> {
    // Example 10-20: Single-Letter Abbreviation with No Period [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">□</mi><mtext> L</mtext><mo>=</mo><mn>1000</mn>
        <mtext> cc</mtext></mrow>
        <annotation encoding="application/x-tex">\square\text{ L}=1000\text{ cc}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠲⠀⠰⠠⠇⠀⠨⠅⠀⠼⠂⠴⠴⠴⠀⠉⠉")?;
    return Ok(());
}

#[test]
fn ex_10_21() -> Result<()> {
    // Example 10-21: Single-Letter Abbreviation with No Period [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>.5</mn><mtext> m</mtext>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(.5\text{ m})</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠨⠢⠀⠰⠍⠾")?;
    return Ok(());
}

#[test]
fn ex_10_22() -> Result<()> {
    // Example 10-22: Abbreviation with a Superscript [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">□</mi><mtext> </mtext>
        <msup><mi mathvariant="normal">m</mi><mn>2</mn></msup><mo>=</mo><mn>100</mn><mtext> </mtext>
        <msup><mrow><mi mathvariant="normal">c</mi><mi mathvariant="normal">m</mi></mrow><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">\square\ \mathrm{m}^2=100\ \mathrm{cm}^2</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠫⠲⠀⠰⠍⠘⠆⠀⠨⠅⠀⠼⠂⠴⠴⠀⠉⠍⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_10_23() -> Result<()> {
    // Example 10-23: Abbreviation in a Fraction [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mi mathvariant="normal">m</mi><mrow><mi mathvariant="normal">c</mi>
        <mi mathvariant="normal">m</mi></mrow></mfrac><mo>×</mo><mfrac><mrow><mi mathvariant="normal">c</mi>
        <mi mathvariant="normal">m</mi></mrow><mrow><mi mathvariant="normal">m</mi>
        <mi mathvariant="normal">m</mi></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{\mathrm{m}}{\mathrm{cm}}\times\frac{\mathrm{cm}}{\mathrm{mm}}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠰⠍⠌⠉⠍⠼⠈⠡⠹⠉⠍⠌⠍⠍⠼")?;
    return Ok(());
}

#[test]
fn ex_10_24() -> Result<()> {
    // Example 10-24: Single-Letter Abbreviation with No Period [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mtext> km</mtext><mo>=</mo><mn>1000</mn><mtext> m</mtext></mrow>
        <annotation encoding="application/x-tex">1\text{ km}=1000\text{ m}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠀⠅⠍⠀⠨⠅⠀⠼⠂⠴⠴⠴⠀⠰⠍")?;
    return Ok(());
}

#[test]
fn ex_10_25() -> Result<()> {
    // Example 10-25: Single-Letter Abbreviation with a Period [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mtext> c.</mtext><mo>+</mo><mn>1</mn><mtext> c.</mtext><mo>=</mo>
        <mn>2</mn><mtext> c.</mtext></mrow>
        <annotation encoding="application/x-tex">1\text{ c.}+1\text{ c.}=2\text{ c.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠀⠰⠉⠲⠀⠬⠂⠀⠰⠉⠲⠀⠨⠅⠀⠼⠆⠀⠰⠉⠲")?;
    return Ok(());
}

#[test]
fn ex_10_26() -> Result<()> {
    // Example 10-26: Single-Letter Abbreviation with a Period [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>5</mn><mtext> m.</mtext>
        <mo stretchy="false">)</mo><mo stretchy="false">(</mo><mn>5</mn><mtext> m.</mtext><mo stretchy="false">)</mo>
        <mo>=</mo><mn>25</mn><mtext> </mtext><msup><mtext>m.</mtext><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">(5\text{ m.})(5\text{ m.})=25\ \text{m.}^2</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠷⠢⠀⠰⠍⠲⠾⠷⠢⠀⠰⠍⠲⠾⠀⠨⠅⠀⠼⠆⠢⠀⠰⠍⠲⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_10_27() -> Result<()> {
    // Example 10-27: Single-Letter Abbreviation with a Period [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mtext>w.</mtext><mtext>v.</mtext></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{\text{w.}}{\text{v.}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠰⠺⠲⠌⠰⠧⠲⠼")?;
    return Ok(());
}

#[test]
fn ex_10_28() -> Result<()> {
    // Example 10-28: Single-Letter Abbreviation with a Period [katex]
    let expr = r#"<math><semantics><mrow><mn>1000</mn><mtext> </mtext><msup><mtext>yd.</mtext><mn>2</mn></msup>
        <mo>=</mo><mo stretchy="false">?</mo><mtext> </mtext><msup><mtext>m.</mtext><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">1000\ \text{yd.}^2=?\ \text{m.}^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠴⠴⠀⠽⠙⠲⠘⠆⠀⠨⠅⠀⠿⠀⠰⠍⠲⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_10_29() -> Result<()> {
    // Example 10-29: Abbreviation with a Period [katex]
    let expr = r#"<math><semantics><mrow><mn>9</mn><mtext> </mtext><msup><mtext>ft.</mtext><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">9\ \text{ft.}^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠀⠋⠞⠲⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_10_31() -> Result<()> {
    // Example 10-31: Abbreviation with a Period and a Comma [katex]
    let expr = r#"<math><semantics><mrow><mn>3</mn>
        <mstyle scriptlevel="0" displaystyle="false"><mfrac><mn>1</mn><mn>2</mn></mfrac></mstyle><mtext> gal.</mtext>
        <mo separator="true">,</mo><mn>2</mn>
        <mstyle scriptlevel="0" displaystyle="false"><mfrac><mn>1</mn><mn>4</mn></mfrac></mstyle><mtext> qt.</mtext>
        <mo separator="true">,</mo><mn>1</mn>
        <mstyle scriptlevel="0" displaystyle="false"><mfrac><mn>1</mn><mn>8</mn></mfrac></mstyle>
        <mtext> pt.</mtext></mrow>
        <annotation encoding="application/x-tex">3\tfrac{1}{2}\text{ gal.}, 2\tfrac{1}{4}\text{ qt.}, 1\tfrac{1}{8}\text{ pt.}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠸⠹⠂⠌⠆⠸⠼⠀⠛⠁⠇⠲⠂⠀⠼⠆⠸⠹⠂⠌⠲⠸⠼⠀⠟⠞⠲⠂⠀⠼⠂⠸⠹⠂⠌⠦⠸⠼⠀⠏⠞⠲")?;
    return Ok(());
}

#[test]
fn ex_10_32() -> Result<()> {
    // Example 10-32: Abbreviation with a Period [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mtext>a.</mtext><mo>=</mo><mtext>a.</mtext>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(\text{a.}=\text{a.})</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠰⠁⠲⠀⠨⠅⠀⠰⠁⠲⠾")?;
    return Ok(());
}

#[test]
fn ex_10_33() -> Result<()> {
    // Example 10-33: Abbreviation with a Period in a Fraction [katex]
    let expr = r#"<math><semantics><mrow><mn>60</mn><mtext> mph</mtext><mo>=</mo><mn>88</mn><mtext> ft.</mtext>
        <mi mathvariant="normal">/</mi><mtext>sec.</mtext></mrow>
        <annotation encoding="application/x-tex">60\text{ mph}=88\ \text{ft.}/\text{sec.}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠴⠀⠍⠏⠓⠀⠨⠅⠀⠼⠦⠦⠀⠋⠞⠲⠸⠌⠎⠑⠉⠲")?;
    return Ok(());
}

#[test]
fn ex_10_34() -> Result<()> {
    // Example 10-34: Set Notation with Abbreviations [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">{</mo><mtext>Ariz.</mtext><mo separator="true">,</mo>
        <mtext>Ark.</mtext><mo separator="true">,</mo><mtext>Conn.</mtext><mo stretchy="false">}</mo></mrow>
        <annotation encoding="application/x-tex">\{\text{Ariz.}, \text{Ark.}, \text{Conn.}\}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠠⠁⠗⠊⠵⠲⠂⠀⠠⠁⠗⠅⠲⠂⠀⠠⠉⠕⠝⠝⠲⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_10_35() -> Result<()> {
    // Example 10-35: Abbreviations with a Slash Meaning "Over" [katex]
    let expr = r#"<math><semantics><mrow><mn>6</mn><mtext> min.</mtext><mi mathvariant="normal">/</mi><mn>360</mn>
        <mtext> sec.</mtext></mrow>
        <annotation encoding="application/x-tex">6\text{ min.}/360\text{ sec.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠀⠍⠊⠝⠲⠸⠌⠒⠖⠴⠀⠎⠑⠉⠲")?;
    return Ok(());
}

#[test]
fn ex_10_36() -> Result<()> {
    // Example 10-36: Abbreviations in a Fraction [katex]
    let expr = r#"<math><semantics><mrow>
        <mfrac><mrow><mn>1</mn><mtext> hr</mtext></mrow><mrow><mn>60</mn><mtext> min</mtext></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{1\text{ hr}}{60\text{ min}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠀⠓⠗⠌⠖⠴⠀⠍⠊⠝⠼")?;
    return Ok(());
}

#[test]
fn ex_10_37() -> Result<()> {
    // Example 10-37: Abbreviations in a Subscript [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>S</mi><mtext>part. sum</mtext></msub></mrow>
        <annotation encoding="application/x-tex">S_{\text{part. sum}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠎⠰⠏⠁⠗⠞⠲⠀⠰⠎⠥⠍")?;
    return Ok(());
}

#[test]
fn ex_10_38() -> Result<()> {
    // Example 10-38: Abbreviations with a Slash Meaning "Over" [katex]
    let expr = r#"<math><semantics><mrow><mtext>statvolt-cm</mtext><mi mathvariant="normal">/</mi>
        <mtext>statamp-oersted</mtext></mrow>
        <annotation encoding="application/x-tex">\text{statvolt-cm}/\text{statamp-oersted}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠎⠞⠁⠞⠧⠕⠇⠞⠤⠉⠍⠸⠌⠎⠞⠁⠞⠁⠍⠏⠤⠕⠑⠗⠎⠞⠑⠙")?;
    return Ok(());
}

#[test]
fn ex_10_39() -> Result<()> {
    // Example 10-39: Abbreviation Not Spaced in Print [katex]
    let expr = r#"<math><semantics><mrow><mn>26.4</mn><mtext>mpg</mtext></mrow>
        <annotation encoding="application/x-tex">26.4\text{mpg}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠖⠨⠲⠀⠍⠏⠛")?;
    return Ok(());
}

#[test]
fn ex_10_40() -> Result<()> {
    // Example 10-40: Abbrev. with Parenthesis and Level Indicator [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>3</mn><mtext> yd</mtext>
        <msup><mo stretchy="false">)</mo><mn>2</mn></msup><mo>=</mo><mn>9</mn>
        <msup><mtext> yd</mtext><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">(3\text{ yd})^2=9\text{ yd}^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠒⠀⠽⠙⠾⠘⠆⠀⠨⠅⠀⠼⠔⠀⠽⠙⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_10_41() -> Result<()> {
    // Example 10-41: Spacing with a Termination Indicator [katex]
    let expr = r#"<math><semantics><mrow><msqrt><mrow><mn>60</mn><mtext> ft</mtext></mrow></msqrt></mrow>
        <annotation encoding="application/x-tex">\sqrt{60\text{ ft}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠜⠖⠴⠀⠋⠞⠻")?;
    return Ok(());
}

#[test]
fn ex_10_42() -> Result<()> {
    // Example 10-42: Spacing with a Fraction Line and Indicator [katex]
    let expr = r#"<math><semantics><mrow>
        <mfrac><mrow><mn>1</mn><mtext> hr.</mtext></mrow><mrow><mn>60</mn><mtext> min.</mtext></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{1\text{ hr.}}{60\text{ min.}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠀⠓⠗⠲⠌⠖⠴⠀⠍⠊⠝⠲⠼")?;
    return Ok(());
}

#[test]
fn ex_10_44() -> Result<()> {
    // Example 10-44: Spacing with a Symbol of Comparison [katex]
    let expr = r#"<math><semantics><mrow><mn>3</mn><mtext> ft.</mtext><mo>=</mo><mn>1</mn><mtext> yd.</mtext></mrow>
        <annotation encoding="application/x-tex">3\text{ ft.}=1\text{ yd.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠀⠋⠞⠲⠀⠨⠅⠀⠼⠂⠀⠽⠙⠲")?;
    return Ok(());
}

#[test]
fn ex_10_45() -> Result<()> {
    // Example 10-45: Spacing with a Symbol of Operation [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>Q</mi><mn>1</mn></msub><mo>=</mo><msub><mi>U</mi><mn>1</mn></msub>
        <mo>−</mo><mtext>p.e.</mtext></mrow>
        <annotation encoding="application/x-tex">Q_1=U_1-\text{p.e.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠟⠂⠀⠨⠅⠀⠠⠥⠂⠤⠀⠏⠲⠑⠲")?;
    return Ok(());
}

#[test]
fn ex_10_46() -> Result<()> {
    // Example 10-46: Spacing with a Symbol of Operation [katex]
    let expr = r#"<math><semantics><mrow><mn>6</mn><mtext> yds</mtext><mo>−</mo><mn>2</mn><mtext> ft</mtext></mrow>
        <annotation encoding="application/x-tex">6\text{ yds}-2\text{ ft}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠀⠽⠙⠎⠀⠤⠼⠆⠀⠋⠞")?;
    return Ok(());
}

#[test]
fn ex_10_47() -> Result<()> {
    // Example 10-47: Spacing with a Single-Letter Abbreviation [katex]
    let expr = r#"<math><semantics><mrow><mtext>N </mtext><msup><mn>35</mn><mo>∘</mo></msup><mtext> W</mtext></mrow>
        <annotation encoding="application/x-tex">\text{N }35^\circ\text{ W}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠰⠠⠝⠀⠼⠒⠢⠘⠨⠡⠀⠰⠠⠺")?;
    return Ok(());
}

#[test]
fn ex_10_48() -> Result<()> {
    // Example 10-48: Abbrev. with Related Superscript Indicator [katex]
    let expr = r#"<math><semantics><mrow><mn>5</mn><msup><mtext> ft</mtext><mn>2</mn></msup><mo>+</mo><mn>4</mn>
        <msup><mtext> ft</mtext><mn>2</mn></msup><mo>+</mo><mn>2</mn><msup><mtext> ft</mtext><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">5\text{ ft}^2+4\text{ ft}^2+2\text{ ft}^2</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠀⠋⠞⠘⠆⠀⠬⠲⠀⠋⠞⠘⠆⠀⠬⠆⠀⠋⠞⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_10_49() -> Result<()> {
    // Example 10-49: Spacing of Abbreviation Following Parenthesis [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>2</mn><mi>x</mi><mo>−</mo><mn>3</mn><mi>y</mi>
        <mo stretchy="false">)</mo><mtext> mi.</mtext></mrow>
        <annotation encoding="application/x-tex">(2x-3y)\text{ mi.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠆⠭⠤⠒⠽⠾⠀⠍⠊⠲")?;
    return Ok(());
}

#[test]
fn ex_10_50() -> Result<()> {
    // Example 10-50: Abbreviation and Fraction Indicator Spacing [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>1</mn><mn>2</mn></mfrac><mtext> hr.</mtext></mrow>
        <annotation encoding="application/x-tex">\frac{1}{2}\text{ hr.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠆⠼⠀⠓⠗⠲")?;
    return Ok(());
}

#[test]
fn ex_10_52() -> Result<()> {
    // Example 10-52: Abbreviation with Two Spaced Components [katex]
    let expr = r#"<math><semantics><mrow><mn>1.2</mn><mtext> sq. ft.</mtext></mrow>
        <annotation encoding="application/x-tex">1.2\text{ sq. ft.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠆⠀⠎⠟⠲⠀⠋⠞⠲")?;
    return Ok(());
}

#[test]
fn ex_10_53() -> Result<()> {
    // Example 10-53: Abbreviation with Two Unspaced Components [katex]
    let expr = r#"<math><semantics><mrow><mn>1.2</mn><mtext> sq.ft.</mtext></mrow>
        <annotation encoding="application/x-tex">1.2\text{ sq.ft.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠆⠀⠎⠟⠲⠋⠞⠲")?;
    return Ok(());
}

#[test]
fn ex_10_54() -> Result<()> {
    // Example 10-54: Abbreviation with a Slash Meaning "Per" [katex]
    let expr = r#"<math><semantics><mrow><mn>60</mn><mtext> </mtext><mi mathvariant="normal">s</mi>
        <mi mathvariant="normal">/</mi><mrow><mi mathvariant="normal">m</mi><mi mathvariant="normal">i</mi>
        <mi mathvariant="normal">n</mi></mrow></mrow>
        <annotation encoding="application/x-tex">60\ \mathrm{s}/\mathrm{min}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠴⠀⠰⠎⠸⠌⠍⠊⠝")?;
    return Ok(());
}

#[test]
fn ex_10_55() -> Result<()> {
    // Example 10-55: Abbreviations in a Fraction [katex]
    let expr = r#"<math><semantics><mrow>
        <mfrac><mrow><mn>60</mn><mtext> min</mtext></mrow><mi mathvariant="normal">h</mi></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{60\text{ min}}{\mathrm{h}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠖⠴⠀⠍⠊⠝⠌⠰⠓⠼")?;
    return Ok(());
}

#[test]
fn ex_10_56() -> Result<()> {
    // Example 10-56: Abbreviations and Dot within Parentheses [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mo>×</mo><msup><mn>10</mn><mn>2</mn></msup>
        <mtext> watt-hour </mtext><mo stretchy="false">(</mo><mi mathvariant="normal">W</mi><mo>⋅</mo>
        <mi mathvariant="normal">h</mi><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">1\times 10^2\text{ watt-hour }(\mathrm{W}\cdot\mathrm{h})</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠈⠡⠂⠴⠘⠆⠀⠺⠁⠞⠞⠤⠓⠕⠥⠗⠀⠷⠰⠠⠺⠡⠰⠓⠾")?;
    return Ok(());
}

#[test]
fn ex_10_57() -> Result<()> {
    // Example 10-57: Abbreviations with Parentheses, Dots, Slashes [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mtext> joule</mtext><mo>=</mo><mn>1</mn>
        <mi mathvariant="normal">J</mi><mo>=</mo><mn>1</mn><mtext> </mtext><mi mathvariant="normal">N</mi><mo>⋅</mo>
        <mi mathvariant="normal">m</mi><mo>=</mo><mn>1</mn><mo stretchy="false">(</mo>
        <mrow><mi mathvariant="normal">k</mi><mi mathvariant="normal">g</mi></mrow><mo>⋅</mo>
        <mi mathvariant="normal">m</mi><mi mathvariant="normal">/</mi>
        <msup><mi mathvariant="normal">s</mi><mn>2</mn></msup><mo stretchy="false">)</mo><mo>⋅</mo>
        <mi mathvariant="normal">m</mi><mo>=</mo><mn>1</mn><mtext> </mtext><mrow><mi mathvariant="normal">k</mi>
        <mi mathvariant="normal">g</mi></mrow><mo>⋅</mo><msup><mi mathvariant="normal">m</mi><mn>2</mn></msup>
        <mi mathvariant="normal">/</mi><msup><mi mathvariant="normal">s</mi><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">1\text{ joule}=1\mathrm{J}=1\,\mathrm{N}\cdot\mathrm{m}=1(\mathrm{kg}\cdot\mathrm{m}/\mathrm{s}^2)\cdot\mathrm{m}=1\,\mathrm{kg}\cdot\mathrm{m}^2/\mathrm{s}^2</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠀⠚⠕⠥⠇⠑⠀⠨⠅⠀⠼⠂⠀⠰⠠⠚⠀⠨⠅⠀⠼⠂⠀⠰⠠⠝⠡⠰⠍⠀⠨⠅⠀⠼⠂⠀⠷⠅⠛⠡⠰⠍⠸⠌⠰⠎⠘⠆⠐⠾⠡⠰⠍⠀⠨⠅⠀⠼⠂⠀⠅⠛⠡⠰⠍⠘⠆⠐⠸⠌⠰⠎⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_10_58() -> Result<()> {
    // Example 10-58: Degrees Celsius [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>20</mn><mo>∘</mo></msup><mi mathvariant="normal">C</mi></mrow>
        <annotation encoding="application/x-tex">20^\circ\mathrm{C}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠴⠘⠨⠡⠐⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_10_58_2() -> Result<()> {
    // Example 10-58: Degrees Celsius (part 2) [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>20</mn><mo>∘</mo></msup><mtext> </mtext>
        <mi mathvariant="normal">C</mi></mrow>
        <annotation encoding="application/x-tex">20^\circ\ \mathrm{C}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠴⠘⠨⠡⠀⠰⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_10_58_3() -> Result<()> {
    // Example 10-58: Degrees Celsius (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mn>20</mn><mtext> </mtext><msup><mrow></mrow><mo>∘</mo></msup>
        <mi mathvariant="normal">C</mi></mrow>
        <annotation encoding="application/x-tex">20\ {}^\circ\mathrm{C}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠴⠀⠘⠨⠡⠐⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_10_58_4() -> Result<()> {
    // Example 10-58: Degrees Celsius (part 4) [katex]
    let expr = r#"<math><semantics><mrow><msup><mrow></mrow><mo>∘</mo></msup><mi mathvariant="normal">C</mi></mrow>
        <annotation encoding="application/x-tex">{}^\circ\mathrm{C}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠘⠨⠡⠐⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_10_58_5() -> Result<()> {
    // Example 10-58: Degrees Celsius (part 5) [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>20</mn><mo>∘</mo></msup><mi mathvariant="normal">C</mi>
        <mo separator="true">,</mo><msup><mn>30</mn><mo>∘</mo></msup><mi mathvariant="normal">C</mi></mrow>
        <annotation encoding="application/x-tex">20^\circ\mathrm{C}, 30^\circ\mathrm{C}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠴⠘⠨⠡⠐⠠⠉⠠⠀⠼⠒⠴⠘⠨⠡⠐⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_10_58_6() -> Result<()> {
    // Example 10-58: Degrees Celsius (part 6) [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>20</mn><mo>∘</mo></msup><mtext> C</mtext><mo separator="true">,</mo>
        <msup><mn>30</mn><mo>∘</mo></msup><mtext> C</mtext></mrow>
        <annotation encoding="application/x-tex">20^\circ\text{ C}, 30^\circ\text{ C}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠴⠘⠨⠡⠀⠰⠠⠉⠂⠀⠼⠒⠴⠘⠨⠡⠀⠰⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_11_1() -> Result<()> {
    // Example 11-1: Question Mark Used in Print [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mo stretchy="false">?</mo>
        <msup><mo stretchy="false">)</mo><mn>3</mn></msup><mo>=</mo><mn>27</mn></mrow>
        <annotation encoding="application/x-tex">(?)^3=27</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠿⠾⠘⠒⠀⠨⠅⠀⠼⠆⠶")?;
    return Ok(());
}

#[test]
fn ex_11_2() -> Result<()> {
    // Example 11-2: Question Mark Used in Print [katex]
    let expr = r#"<math><semantics><mrow><mn>92</mn><mtext> in.</mtext><mo>=</mo><mo stretchy="false">?</mo>
        <mtext> ft. </mtext><mo stretchy="false">?</mo><mtext> in.</mtext></mrow>
        <annotation encoding="application/x-tex">92\text{ in.}=?\text{ ft. }?\text{ in.}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠆⠀⠊⠝⠲⠀⠨⠅⠀⠿⠀⠋⠞⠲⠀⠿⠀⠊⠝⠲")?;
    return Ok(());
}

#[test]
fn ex_11_3() -> Result<()> {
    // Example 11-3: Question Mark Used in Print [katex]
    let expr = r#"<math><semantics><mrow><mn>7</mn><mo>×</mo><mn>2</mn><mtext> </mtext><mo stretchy="false">?</mo>
        <mtext> </mtext><mn>14</mn></mrow>
        <annotation encoding="application/x-tex">7\times 2\ ?\ 14</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠶⠈⠡⠆⠀⠿⠀⠼⠂⠲")?;
    return Ok(());
}

#[test]
fn ex_11_4() -> Result<()> {
    // Example 11-4: Question Mark Used in Print [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">?</mo><mo>+</mo><mo stretchy="false">?</mo><mo>=</mo>
        <mn>10</mn></mrow><annotation encoding="application/x-tex">?+?=10</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠿⠬⠿⠀⠨⠅⠀⠼⠂⠴")?;
    return Ok(());
}

#[test]
fn ex_11_5() -> Result<()> {
    // Example 11-5: Underlined Question Mark Used in Print [katex]
    let expr = r#"<math><semantics><mrow><mn>7</mn><mo>−</mo>
        <munder accentunder="true"><mo stretchy="false" lspace="0em" rspace="0em">?</mo>
        <mo stretchy="true">‾</mo></munder><mo>=</mo><mn>5</mn></mrow>
        <annotation encoding="application/x-tex">7-\underline{?}=5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠶⠤⠿⠀⠨⠅⠀⠼⠢")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_11_6"]
fn ex_11_6() -> Result<()> {
    // Example 11-6: Question Mark with Hyphens Used in Print
    let expr = r#"<math><mn>9</mn><mo>-</mo><mn>5</mn><mo>=</mo><mtext>-?-</mtext></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠤⠢⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_11_7() -> Result<()> {
    // Example 11-7: Blank Space Used in Print [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>5</mn><mo separator="true">,</mo>
        <mspace width="2em"/><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(5,\qquad)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠢⠠⠀⠿⠾")?;
    return Ok(());
}

#[test]
fn ex_11_8() -> Result<()> {
    // Example 11-8: Blank Space Used in Print [katex]
    let expr = r#"<math><semantics><mrow><mn>5</mn><mo>×</mo><mn>4</mn><mo>=</mo><mspace width="2em"/></mrow>
        <annotation encoding="application/x-tex">5\times 4=\qquad</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠈⠡⠲⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_11_9() -> Result<()> {
    // Example 11-9: Long Dash Indicating Omission [katex]
    let expr = r#"<math><semantics><mrow><mn>92</mn><mtext> in.</mtext><mo>=</mo>
        <munder accentunder="true"><mspace width="2em"/><mo stretchy="true">‾</mo></munder><mtext> ft. </mtext>
        <munder accentunder="true"><mspace width="2em"/><mo stretchy="true">‾</mo></munder><mtext> in.</mtext></mrow>
        <annotation encoding="application/x-tex">92\text{ in.}=\underline{\qquad}\text{ ft. }\underline{\qquad}\text{ in.}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠆⠀⠊⠝⠲⠀⠨⠅⠀⠤⠤⠤⠤⠀⠋⠞⠲⠀⠤⠤⠤⠤⠀⠊⠝⠲")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_11_10"]
fn ex_11_10() -> Result<()> {
    // Example 11-10: Internal Long Dash or Underscore
    let expr = r#"<math><mn>35</mn><munder intent=":blank"><mspace width="1em"/><mo>_</mo></munder>
        <mn>,862</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠢⠿⠠⠦⠖⠆")?;
    return Ok(());
}

#[test]
fn ex_11_11() -> Result<()> {
    // Example 11-11: Ellipsis Used in Print [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>2</mn><mo separator="true">,</mo><mn>4</mn>
        <mo separator="true">,</mo><mn>6</mn><mo separator="true">,</mo><mo>…</mo><mo separator="true">,</mo><mn>12</mn>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(2, 4, 6, \ldots, 12)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠆⠠⠀⠲⠠⠀⠖⠠⠀⠄⠄⠄⠠⠀⠂⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_11_12() -> Result<()> {
    // Example 11-12: Shapes Used in Print [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">□</mi><mo>+</mo><mo>◯</mo><mo>=</mo><mn>5</mn></mrow>
        <annotation encoding="application/x-tex">\square+\bigcirc=5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠲⠬⠫⠉⠀⠨⠅⠀⠼⠢")?;
    return Ok(());
}

#[test]
fn ex_11_14() -> Result<()> {
    // Example 11-14: Dash Used in Print [katex]
    let expr = r#"<math><semantics><mrow><mtext>five</mtext><mo>×</mo>
        <munder accentunder="true"><mspace width="2em"/><mo stretchy="true">‾</mo></munder><mo>=</mo>
        <mtext>fifteen</mtext></mrow>
        <annotation encoding="application/x-tex">\text{five}\times\underline{\qquad}=\text{fifteen}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠋⠊⠧⠑⠈⠡⠀⠤⠤⠤⠤⠀⠨⠅⠀⠋⠊⠋⠞⠑⠑⠝")?;
    return Ok(());
}

#[test]
fn ex_11_15() -> Result<()> {
    // Example 11-15: Shapes Used to Show Omission [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">□</mi><mo>−</mo><mi mathvariant="normal">△</mi>
        <mo>=</mo><mn>2</mn></mrow>
        <annotation encoding="application/x-tex">\square-\triangle=2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠲⠤⠫⠞⠀⠨⠅⠀⠼⠆")?;
    return Ok(());
}

#[test]
fn ex_11_16() -> Result<()> {
    // Example 11-16: Blank Space Showing Omission [katex]
    let expr = r#"<math><semantics><mrow><mn>16</mn><mo>÷</mo><mn>4</mn><mspace width="2em"/><mn>4</mn></mrow>
        <annotation encoding="application/x-tex">16\div 4\qquad 4</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠖⠨⠌⠲⠀⠿⠀⠼⠲")?;
    return Ok(());
}

#[test]
fn ex_11_17() -> Result<()> {
    // Example 11-17: Omission Symbol Punctuated Mathematically [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>1</mn><mo separator="true">,</mo><mn>2</mn>
        <mo separator="true">,</mo><mn>3</mn><mo separator="true">,</mo><mn>4</mn><mo separator="true">,</mo>
        <mo stretchy="false">?</mo><mo separator="true">,</mo><mn>6</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(1, 2, 3, 4, ?, 6)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠂⠠⠀⠆⠠⠀⠒⠠⠀⠲⠠⠀⠿⠠⠀⠖⠾")?;
    return Ok(());
}

#[test]
fn ex_11_25() -> Result<()> {
    // Example 11-25: Number of General Omission Symbols [katex]
    let expr = r#"<math><semantics><mrow><mn>2,</mn><mo stretchy="false">?</mo><mo stretchy="false">?</mo><mn>7</mn>
        <mo>+</mo><mn>1</mn><mo stretchy="false">?</mo><mo stretchy="false">?</mo><mo>=</mo><mn>2,956</mn></mrow>
        <annotation encoding="application/x-tex">2{,}??7+1??=2{,}956</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠠⠿⠿⠶⠬⠂⠿⠿⠀⠨⠅⠀⠼⠆⠠⠔⠢⠖")?;
    return Ok(());
}

#[test]
fn ex_12_3_2() -> Result<()> {
    // Example 12-3: Cancellation in a Fraction Without Replacement (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mfrac><menclose notation="updiagonalstrike"><mrow><mo stretchy="false">(</mo>
        <mi>x</mi><mo>+</mo><mi>y</mi><mo stretchy="false">)</mo></mrow></menclose>
        <mrow><menclose notation="updiagonalstrike"><mrow><mo stretchy="false">(</mo><mi>x</mi><mo>+</mo><mi>y</mi>
        <mo stretchy="false">)</mo></mrow></menclose><mo stretchy="false">(</mo><mi>y</mi><mo>+</mo><mi>z</mi>
        <mo stretchy="false">)</mo></mrow></mfrac><mo>=</mo>
        <mfrac><mn>1</mn><mrow><mi>y</mi><mo>+</mo><mi>z</mi></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{\cancel{(x+y)}}{\cancel{(x+y)}(y+z)}=\frac{1}{y+z}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠪⠷⠭⠬⠽⠾⠻⠌⠪⠷⠭⠬⠽⠾⠻⠷⠽⠬⠵⠾⠼⠀⠨⠅⠀⠹⠂⠌⠽⠬⠵⠼")?;
    return Ok(());
}

#[test]
fn ex_12_5_2() -> Result<()> {
    // Example 12-5: Cancellation Without Replacement (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mrow><menclose notation="updiagonalstrike"><mi>x</mi></menclose>
        <menclose notation="updiagonalstrike"><mi>y</mi></menclose></mrow>
        <mrow><menclose notation="updiagonalstrike"><mi>x</mi></menclose>
        <menclose notation="updiagonalstrike"><mi>y</mi></menclose><mi>z</mi></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{\cancel{x}\cancel{y}}{\cancel{x}\cancel{y}z}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠪⠭⠻⠪⠽⠻⠌⠪⠭⠻⠪⠽⠻⠵⠼")?;
    return Ok(());
}

#[test]
fn ex_12_6_2() -> Result<()> {
    // Example 12-6: Cancellation of Abbreviations (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mn>7888</mn><mtext> </mtext>
        <menclose notation="updiagonalstrike"><msup><mtext>in.</mtext><mn>3</mn></msup></menclose><mo>⋅</mo>
        <mfrac><mrow><mn>1</mn><msup><mtext> ft</mtext><mn>3</mn></msup></mrow><mrow><mn>1728</mn><mtext> </mtext>
        <menclose notation="updiagonalstrike"><msup><mtext>in.</mtext><mn>3</mn></msup></menclose></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">7888\,\cancel{\text{in.}^3}\cdot\frac{1\text{ ft}^3}{1728\,\cancel{\text{in.}^3}}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠶⠦⠦⠦⠀⠪⠊⠝⠲⠘⠒⠐⠻⠀⠡⠹⠂⠀⠋⠞⠘⠒⠐⠌⠂⠶⠆⠦⠀⠪⠊⠝⠲⠘⠒⠐⠻⠼")?;
    return Ok(());
}

#[test]
fn ex_13_1() -> Result<()> {
    // Example 13-1: Simple Fraction with Horizontal Fraction Line [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>1</mn><mn>3</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{1}{3}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠒⠼")?;
    return Ok(());
}

#[test]
fn ex_13_2() -> Result<()> {
    // Example 13-2: Simple Fraction at the Superscript Level [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mfrac><mn>1</mn><mn>2</mn></mfrac></msup></mrow>
        <annotation encoding="application/x-tex">x^{\frac{1}{2}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠹⠂⠌⠆⠼")?;
    return Ok(());
}

#[test]
fn ex_13_3() -> Result<()> {
    // Example 13-3: Simple Fraction with Horizontal Fraction Line [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mi>c</mi></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{a+b}{c}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠁⠬⠃⠌⠉⠼")?;
    return Ok(());
}

#[test]
fn ex_13_4() -> Result<()> {
    // Example 13-4: Simple Fraction with Superscript Fraction [katex]
    let expr = r#"<math><semantics><mrow>
        <mfrac><msup><mi>x</mi><mfrac><mn>1</mn><mn>2</mn></mfrac></msup><mn>2</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{x^{\frac{1}{2}}}{2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠭⠘⠹⠂⠌⠆⠼⠐⠌⠆⠼")?;
    return Ok(());
}

#[test]
fn ex_13_5() -> Result<()> {
    // Example 13-5: Simple Fraction with Horizontal Fraction Line [katex]
    let expr = r#"<math><semantics><mrow><mtext>rate</mtext><mo>=</mo>
        <mfrac><mtext>distance</mtext><mtext>time</mtext></mfrac></mrow>
        <annotation encoding="application/x-tex">\text{rate}=\frac{\text{distance}}{\text{time}}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠗⠁⠞⠑⠀⠨⠅⠀⠹⠙⠊⠎⠞⠁⠝⠉⠑⠌⠞⠊⠍⠑⠼")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_13_6"]
fn ex_13_6() -> Result<()> {
    // Example 13-6: Simple Fraction with Diagonal Fraction Line
    let expr = r#"<math><mfrac bevelled="true"><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mrow><mi>c</mi><mo>+</mo>
        <mi>d</mi></mrow></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠹⠁⠬⠃⠸⠌⠉⠬⠙⠼")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_13_7"]
fn ex_13_7() -> Result<()> {
    // Example 13-7: Simple Fraction with Diagonal Fraction Line
    let expr = r#"<math><mn>3</mn><mfrac bevelled="true"><mi>x</mi><mi>y</mi></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠹⠭⠸⠌⠽⠼")?;
    return Ok(());
}

#[test]
fn ex_13_8() -> Result<()> {
    // Example 13-8: Mixed Number with Horizontal Fraction Line [katex]
    let expr = r#"<math><semantics><mrow><mn>4</mn><mfrac><mn>3</mn><mn>8</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">4\frac{3}{8}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠸⠹⠒⠌⠦⠸⠼")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_13_9"]
fn ex_13_9() -> Result<()> {
    // Example 13-9: Mixed Number with Diagonal Fraction Line
    let expr = r#"<math><mn>2</mn><mfrac bevelled="true"><mn>3</mn><mn>4</mn></mfrac><mi>x</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠸⠹⠒⠸⠌⠲⠸⠼⠭")?;
    return Ok(());
}

#[test]
fn ex_13_10() -> Result<()> {
    // Example 13-10: Numerator and Denominator at the Same Level [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mi mathvariant="normal">/</mi><mn>3</mn></mrow>
        <annotation encoding="application/x-tex">1/3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠒")?;
    return Ok(());
}

#[test]
fn ex_13_11() -> Result<()> {
    // Example 13-11: Superscript Fraction [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mi>x</mi><mrow><mn>1</mn><mi mathvariant="normal">/</mi><mn>2</mn></mrow></msup></mrow>
        <annotation encoding="application/x-tex">x^{1/2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠂⠸⠌⠆")?;
    return Ok(());
}

#[test]
fn ex_13_12() -> Result<()> {
    // Example 13-12: Numerator and Denominator at the Same Level [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mfrac><mn>1</mn><mn>2</mn></mfrac></msup>
        <mi mathvariant="normal">/</mi><mn>2</mn></mrow>
        <annotation encoding="application/x-tex">x^{\frac{1}{2}}/2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠹⠂⠌⠆⠼⠐⠸⠌⠆")?;
    return Ok(());
}

#[test]
fn ex_13_13() -> Result<()> {
    // Example 13-13: Numerator and Denominator at the Same Level [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mi>x</mi><mrow><mn>1</mn><mi mathvariant="normal">/</mi><mn>2</mn></mrow></msup>
        <mi mathvariant="normal">/</mi><mn>7</mn></mrow>
        <annotation encoding="application/x-tex">x^{1/2}/7</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠂⠸⠌⠆⠐⠸⠌⠶")?;
    return Ok(());
}

#[test]
fn ex_13_14() -> Result<()> {
    // Example 13-14: Numerator and Denominator at the Same Level [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mo>+</mo><mi>b</mi><mi mathvariant="normal">/</mi><mi>c</mi>
        <mo>+</mo><mi>d</mi></mrow><annotation encoding="application/x-tex">a+b/c+d</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠬⠃⠸⠌⠉⠬⠙")?;
    return Ok(());
}

#[test]
fn ex_13_15() -> Result<()> {
    // Example 13-15: Numerator and Denominator at the Same Level [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>a</mi><mo>+</mo><mi>b</mi>
        <mo stretchy="false">)</mo><mi mathvariant="normal">/</mi><mo stretchy="false">(</mo><mi>c</mi><mo>+</mo>
        <mi>d</mi><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(a+b)/(c+d)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠁⠬⠃⠾⠸⠌⠷⠉⠬⠙⠾")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_13_19"]
fn ex_13_19() -> Result<()> {
    // Example 13-19: Mixed Number with Diagonal Fraction Line
    let expr = r#"<math><mn>4</mn><mfrac bevelled="true"><mn>3</mn><mn>8</mn></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠸⠹⠒⠸⠌⠦⠸⠼")?;
    return Ok(());
}

#[test]
fn ex_13_20() -> Result<()> {
    // Example 13-20: Expression That Includes a Letter [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mfrac><mn>3</mn><mn>8</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">x\frac{3}{8}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠹⠒⠌⠦⠼")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_13_21"]
fn ex_13_21() -> Result<()> {
    // Example 13-21: Expression That Includes a Letter
    let expr = r#"<math><mi>x</mi><mfrac bevelled="true"><mn>3</mn><mn>8</mn></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠭⠹⠒⠸⠌⠦⠼")?;
    return Ok(());
}

#[test]
fn ex_13_22() -> Result<()> {
    // Example 13-22: Fraction Containing a Letter [katex]
    let expr = r#"<math><semantics><mrow><mn>3</mn><mfrac><mn>1</mn><mi>y</mi></mfrac></mrow>
        <annotation encoding="application/x-tex">3\frac{1}{y}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠹⠂⠌⠽⠼")?;
    return Ok(());
}

#[test]
fn ex_13_23() -> Result<()> {
    // Example 13-23: Complex Fraction [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mfrac><mn>3</mn><mn>8</mn></mfrac><mn>5</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{\frac{3}{8}}{5}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠹⠒⠌⠦⠼⠠⠌⠢⠠⠼")?;
    return Ok(());
}

#[test]
fn ex_13_24() -> Result<()> {
    // Example 13-24: Complex Fraction [katex]
    let expr = r#"<math><semantics><mrow>
        <mfrac><mfrac><mn>1</mn><mn>2</mn></mfrac><mrow><mn>2</mn><mfrac><mn>2</mn><mn>3</mn></mfrac></mrow></mfrac>
        </mrow>
        <annotation encoding="application/x-tex">\frac{\frac{1}{2}}{2\frac{2}{3}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠹⠂⠌⠆⠼⠠⠌⠆⠸⠹⠆⠌⠒⠸⠼⠠⠼")?;
    return Ok(());
}

#[test]
fn ex_13_25() -> Result<()> {
    // Example 13-25: Complex Fraction [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mrow><mn>2</mn><mi mathvariant="normal">/</mi><mn>3</mn></mrow>
        <mrow><mn>3</mn><mi mathvariant="normal">/</mi><mn>2</mn></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{2/3}{3/2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠆⠸⠌⠒⠠⠌⠒⠸⠌⠆⠠⠼")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_13_26"]
fn ex_13_26() -> Result<()> {
    // Example 13-26: Complex Fraction
    let expr = r#"<math><mfrac><mfrac bevelled="true"><mn>2</mn><mn>3</mn></mfrac>
        <mfrac bevelled="true"><mn>3</mn><mn>2</mn></mfrac></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠹⠆⠸⠌⠒⠼⠠⠌⠹⠒⠸⠌⠆⠼⠠⠼")?;
    return Ok(());
}

#[test]
fn ex_13_27() -> Result<()> {
    // Example 13-27: Complex Fraction [katex]
    let expr = r#"<math><semantics><mrow>
        <mfrac><mn>5</mn><mrow><mn>4</mn><mfrac><mn>3</mn><mn>8</mn></mfrac></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{5}{4\frac{3}{8}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠢⠠⠌⠲⠸⠹⠒⠌⠦⠸⠼⠠⠼")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_13_28"]
fn ex_13_28() -> Result<()> {
    // Example 13-28: Complex Fraction
    let expr = r#"<math><mfrac><mfrac bevelled="true"><mn>3</mn><mn>4</mn></mfrac><mn>5</mn></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠹⠒⠸⠌⠲⠼⠠⠌⠢⠠⠼")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_13_29"]
fn ex_13_29() -> Result<()> {
    // Example 13-29: Complex Fraction
    let expr = r#"<math>
        <mfrac bevelled="true"><mfrac><mn>1</mn><mn>2</mn></mfrac><mfrac><mn>3</mn><mn>4</mn></mfrac></mfrac></math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠹⠂⠌⠆⠼⠠⠸⠌⠹⠒⠌⠲⠼⠠⠼")?;
    return Ok(());
}

#[test]
fn ex_13_30() -> Result<()> {
    // Example 13-30: Complex Fraction with Words [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mrow><mn>60</mn><mtext> miles</mtext></mrow><mrow><mn>30</mn>
        <mfrac><mtext>miles</mtext><mtext>hour</mtext></mfrac></mrow></mfrac><mo>=</mo><mn>2</mn>
        <mtext> hours</mtext></mrow>
        <annotation encoding="application/x-tex">\frac{60\text{ miles}}{30\frac{\text{miles}}{\text{hour}}}=2\text{ hours}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠖⠴⠀⠍⠊⠇⠑⠎⠠⠌⠒⠴⠹⠍⠊⠇⠑⠎⠌⠓⠕⠥⠗⠼⠠⠼⠀⠨⠅⠀⠼⠆⠀⠓⠕⠥⠗⠎")?;
    return Ok(());
}

#[test]
fn ex_13_31() -> Result<()> {
    // Example 13-31: Fraction with Superscript Complex Fraction [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mi>a</mi>
        <msup><mi>b</mi><mfrac><mfrac><mn>3</mn><mn>4</mn></mfrac><mfrac><mn>5</mn><mn>6</mn></mfrac></mfrac></msup>
        </mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{a}{b^{\frac{\frac{3}{4}}{\frac{5}{6}}}}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠹⠁⠌⠃⠘⠠⠹⠹⠒⠌⠲⠼⠠⠌⠹⠢⠌⠖⠼⠠⠼⠐⠼")?;
    return Ok(());
}

#[test]
fn ex_13_35() -> Result<()> {
    // Example 13-35: Fully Linear Hypercomplex Fraction [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mfrac><mrow><mo stretchy="false">(</mo><mn>1</mn><mo>−</mo><mi>x</mi>
        <mo stretchy="false">)</mo><mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mo stretchy="false">(</mo>
        <mn>2</mn><mi>x</mi><mo stretchy="false">)</mo><mo>−</mo><mn>2</mn><mi>x</mi>
        <mfrac><mi>d</mi><mrow><mi>d</mi><mi>x</mi></mrow></mfrac><mo stretchy="false">(</mo><mn>1</mn><mo>−</mo>
        <mi>x</mi><mo stretchy="false">)</mo></mrow><mrow><mo stretchy="false">(</mo><mn>1</mn><mo>−</mo><mi>x</mi>
        <msup><mo stretchy="false">)</mo><mn>2</mn></msup></mrow></mfrac><mrow><mn>1</mn><mo>+</mo>
        <msup><mrow><mo fence="true">(</mo>
        <mfrac><mrow><mn>2</mn><mi>x</mi></mrow><mrow><mn>1</mn><mo>−</mo><mi>x</mi></mrow></mfrac>
        <mo fence="true">)</mo></mrow><mn>2</mn></msup></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{\frac{(1-x)\frac{d}{dx}(2x)-2x\frac{d}{dx}(1-x)}{(1-x)^2}}{1+\left(\frac{2x}{1-x}\right)^2}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠠⠹⠠⠹⠷⠂⠤⠭⠾⠹⠙⠌⠙⠭⠼⠷⠆⠭⠾⠤⠆⠭⠹⠙⠌⠙⠭⠼⠷⠂⠤⠭⠾⠠⠌⠷⠂⠤⠭⠾⠘⠆⠐⠠⠼⠠⠠⠌⠂⠬⠷⠹⠆⠭⠌⠂⠤⠭⠼⠾⠘⠆⠐⠠⠠⠼")?;
    return Ok(());
}

#[test]
fn ex_14_1() -> Result<()> {
    // Example 14-1: Subscript Number by Itself [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><mn>2</mn></msub></mrow>
        <annotation encoding="application/x-tex">x_2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠆")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_2"]
fn ex_14_2() -> Result<()> {
    // Example 14-2: Superscript Degree Sign by Itself
    let expr = r#"<math><mo>°</mo></math>"#;
    test_braille("Nemeth", expr, "⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_14_3() -> Result<()> {
    // Example 14-3: Superscript Number [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">x^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_14_4() -> Result<()> {
    // Example 14-4: Superscript Number [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>y</mi><mn>3</mn></msup></mrow>
        <annotation encoding="application/x-tex">y^3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠽⠘⠒")?;
    return Ok(());
}

#[test]
fn ex_14_5() -> Result<()> {
    // Example 14-5: Superscript Asterisk [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mo>∗</mo></msup></mrow>
        <annotation encoding="application/x-tex">x^*</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠈⠼")?;
    return Ok(());
}

#[test]
fn ex_14_6() -> Result<()> {
    // Example 14-6: Superscript Negative Number [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mrow><mo>−</mo><mn>2</mn></mrow></msup></mrow>
        <annotation encoding="application/x-tex">x^{-2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠤⠆")?;
    return Ok(());
}

#[test]
fn ex_14_7() -> Result<()> {
    // Example 14-7: Subscript Letter [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><mi>a</mi></msub></mrow>
        <annotation encoding="application/x-tex">x_a</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠁")?;
    return Ok(());
}

#[test]
fn ex_14_8() -> Result<()> {
    // Example 14-8: Subscript Negative Number [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><mrow><mo>−</mo><mn>2</mn></mrow></msub></mrow>
        <annotation encoding="application/x-tex">x_{-2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠤⠆")?;
    return Ok(());
}

#[test]
fn ex_14_9() -> Result<()> {
    // Example 14-9: Superscript Letter with Superscript Letter [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>n</mi><msup><mi>x</mi><mi>y</mi></msup></msup></mrow>
        <annotation encoding="application/x-tex">n^{x^y}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠝⠘⠭⠘⠘⠽")?;
    return Ok(());
}

#[test]
fn ex_14_10() -> Result<()> {
    // Example 14-10: Superscript Letter with Subscript Letter [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><msub><mi>n</mi><mi>a</mi></msub></msup></mrow>
        <annotation encoding="application/x-tex">x^{n_a}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠝⠘⠰⠁")?;
    return Ok(());
}

#[test]
fn ex_14_11() -> Result<()> {
    // Example 14-11: Subscript Letter with Superscript Letter [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><msup><mi>n</mi><mi>a</mi></msup></msub></mrow>
        <annotation encoding="application/x-tex">x_{n^a}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠝⠰⠘⠁")?;
    return Ok(());
}

#[test]
fn ex_14_12() -> Result<()> {
    // Example 14-12: Subscript Letter with Subscript Letter [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>n</mi><msub><mi>x</mi><mi>y</mi></msub></msub></mrow>
        <annotation encoding="application/x-tex">n_{x_y}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠝⠰⠭⠰⠰⠽")?;
    return Ok(());
}

#[test]
fn ex_14_13() -> Result<()> {
    // Example 14-13: Superscript with Three Components [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>n</mi><msup><mi>x</mi><msup><mi>y</mi><mi>z</mi></msup></msup></msup>
        </mrow><annotation encoding="application/x-tex">n^{x^{y^z}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠝⠘⠭⠘⠘⠽⠘⠘⠘⠵")?;
    return Ok(());
}

#[test]
fn ex_14_14() -> Result<()> {
    // Example 14-14: Superscript with Three Components [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><msup><mi>y</mi><msub><mi>z</mi><mi>a</mi></msub></msup></msup>
        </mrow><annotation encoding="application/x-tex">x^{y^{z_a}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠽⠘⠘⠵⠘⠘⠰⠁")?;
    return Ok(());
}

#[test]
fn ex_14_15() -> Result<()> {
    // Example 14-15: Superscript with Three Components [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><msub><mi>y</mi><msup><mi>a</mi><mi>n</mi></msup></msub></msup>
        </mrow><annotation encoding="application/x-tex">x^{y_{a^n}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠽⠘⠰⠁⠘⠰⠘⠝")?;
    return Ok(());
}

#[test]
fn ex_14_16() -> Result<()> {
    // Example 14-16: Superscript with Three Components [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>n</mi><msub><mi>x</mi><msub><mi>a</mi><mi>j</mi></msub></msub></msup>
        </mrow><annotation encoding="application/x-tex">n^{x_{a_j}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠝⠘⠭⠘⠰⠁⠘⠰⠰⠚")?;
    return Ok(());
}

#[test]
fn ex_14_17() -> Result<()> {
    // Example 14-17: Subscript with Three Components [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><msup><mi>a</mi><msup><mi>r</mi><mi>n</mi></msup></msup></msub>
        </mrow><annotation encoding="application/x-tex">x_{a^{r^n}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠁⠰⠘⠗⠰⠘⠘⠝")?;
    return Ok(());
}

#[test]
fn ex_14_18() -> Result<()> {
    // Example 14-18: Subscript with Three Components [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><msup><mi>a</mi><msub><mi>n</mi><mi>b</mi></msub></msup></msub>
        </mrow><annotation encoding="application/x-tex">x_{a^{n_b}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠁⠰⠘⠝⠰⠘⠰⠃")?;
    return Ok(());
}

#[test]
fn ex_14_19() -> Result<()> {
    // Example 14-19: Subscript with Three Components [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><msub><mi>p</mi><msup><mi>a</mi><mi>m</mi></msup></msub></msub>
        </mrow><annotation encoding="application/x-tex">x_{p_{a^m}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠏⠰⠰⠁⠰⠰⠘⠍")?;
    return Ok(());
}

#[test]
fn ex_14_20() -> Result<()> {
    // Example 14-20: Subscript with Three Components [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>n</mi><msub><mi>x</mi><msub><mi>y</mi><mi>z</mi></msub></msub></msub>
        </mrow><annotation encoding="application/x-tex">n_{x_{y_z}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠝⠰⠭⠰⠰⠽⠰⠰⠰⠵")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_21"]
fn ex_14_21() -> Result<()> {
    // Example 14-21: Superscript with Four Components
    let expr = r#"<math>
        <msup><mi>n</mi><msup><mi>x</mi><msup><mi>y</mi><msup><mi>z</mi><mo>…</mo></msup></msup></msup></msup></math>"#;
    test_braille("Nemeth", expr, "⠝⠘⠭⠘⠘⠽⠘⠘⠘⠵⠘⠘⠘⠘⠄⠄⠄")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_22"]
fn ex_14_22() -> Result<()> {
    // Example 14-22: Subscript with Four Components
    let expr = r#"<math>
        <msub><mi>n</mi><msub><mi>x</mi><msub><mi>y</mi><msub><mi>z</mi><mo>…</mo></msub></msub></msub></msub></math>"#;
    test_braille("Nemeth", expr, "⠝⠰⠭⠰⠰⠽⠰⠰⠰⠵⠰⠰⠰⠰⠄⠄⠄")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_23"]
fn ex_14_23() -> Result<()> {
    // Example 14-23: Left Superscript
    let expr = r#"<math><mmultiscripts><mi>n</mi><mprescripts/><none/><mi>x</mi></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠘⠭⠐⠝")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_24"]
fn ex_14_24() -> Result<()> {
    // Example 14-24: Left Superscript
    let expr = r#"<math><mmultiscripts><mi>x</mi><mprescripts/><none/><mo>−</mo></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠘⠤⠐⠭")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_25"]
fn ex_14_25() -> Result<()> {
    // Example 14-25: Left Subscript
    let expr = r#"<math><mmultiscripts><mi>n</mi><mprescripts/><mi>x</mi><none/></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠰⠭⠐⠝")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_26"]
fn ex_14_26() -> Result<()> {
    // Example 14-26: Left and Right Subscripts
    let expr = r#"<math><mmultiscripts><mi>n</mi><mi>y</mi><none/><mprescripts/><mi>x</mi><none/></mmultiscripts>
        </math>"#;
    test_braille("Nemeth", expr, "⠰⠭⠐⠝⠰⠽")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_27"]
fn ex_14_27() -> Result<()> {
    // Example 14-27: Right Superscript with Left Superscript
    let expr = r#"<math><msup><mn>10</mn><mmultiscripts><mn>4</mn><mprescripts/><none/><mo>−</mo></mmultiscripts></msup>
        </math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠘⠘⠤⠘⠲")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_28"]
fn ex_14_28() -> Result<()> {
    // Example 14-28: Left Superscript with Subscript
    let expr = r#"<math><mmultiscripts><mi>x</mi><mprescripts/><none/><msub><mi>n</mi><mi>a</mi></msub></mmultiscripts>
        </math>"#;
    test_braille("Nemeth", expr, "⠘⠝⠘⠰⠁⠐⠭")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_29"]
fn ex_14_29() -> Result<()> {
    // Example 14-29: Left Superscript with Left Subscript
    let expr = r#"<math><mmultiscripts><mi>x</mi><mprescripts/><none/>
        <mmultiscripts><mi>n</mi><mprescripts/><mi>a</mi><none/></mmultiscripts></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠘⠰⠁⠘⠝⠐⠭")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_30"]
fn ex_14_30() -> Result<()> {
    // Example 14-30: Left Subscript with Superscript
    let expr = r#"<math><mmultiscripts><mi>x</mi><mprescripts/><msup><mi>n</mi><mi>a</mi></msup><none/></mmultiscripts>
        </math>"#;
    test_braille("Nemeth", expr, "⠰⠝⠰⠘⠁⠐⠭")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_31"]
fn ex_14_31() -> Result<()> {
    // Example 14-31: Left Subscript with Left Superscript
    let expr = r#"<math><mmultiscripts><mi>x</mi><mprescripts/>
        <mmultiscripts><mi>n</mi><mprescripts/><none/><mi>a</mi></mmultiscripts><none/></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠰⠘⠁⠰⠝⠐⠭")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_32"]
fn ex_14_32() -> Result<()> {
    // Example 14-32: Left Subscript with Subscript
    let expr = r#"<math><mmultiscripts><mi>n</mi><mprescripts/><msub><mi>x</mi><mi>y</mi></msub><none/></mmultiscripts>
        </math>"#;
    test_braille("Nemeth", expr, "⠰⠭⠰⠰⠽⠐⠝")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_33"]
fn ex_14_33() -> Result<()> {
    // Example 14-33: Left Subscript with Left Subscript
    let expr = r#"<math><mmultiscripts><mi>n</mi><mprescripts/>
        <mmultiscripts><mi>x</mi><mprescripts/><mi>y</mi><none/></mmultiscripts><none/></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠰⠰⠽⠰⠭⠐⠝")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_34"]
fn ex_14_34() -> Result<()> {
    // Example 14-34: Right Subscript Followed by Left Superscript
    let expr = r#"<math><msub><mi>p</mi><mi>b</mi></msub>
        <mmultiscripts><mi>x</mi><mprescripts/><none/><mi>c</mi></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠏⠰⠃⠐⠘⠉⠐⠭")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_35"]
fn ex_14_35() -> Result<()> {
    // Example 14-35: Right Superscript Followed by Left Subscript
    let expr = r#"<math><msup><mi>p</mi><mi>b</mi></msup>
        <mmultiscripts><mi>x</mi><mprescripts/><mi>c</mi><none/></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠏⠘⠃⠐⠰⠉⠐⠭")?;
    return Ok(());
}

#[test]
fn ex_14_36() -> Result<()> {
    // Example 14-36: Right Numeric Subscript to a Letter [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><mn>1</mn></msub></mrow>
        <annotation encoding="application/x-tex">x_1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠂")?;
    return Ok(());
}

#[test]
fn ex_14_37() -> Result<()> {
    // Example 14-37: Right Numeric Subscript to a Letter [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><mn>11</mn></msub></mrow>
        <annotation encoding="application/x-tex">x_{11}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠂⠂")?;
    return Ok(());
}

#[test]
fn ex_14_38() -> Result<()> {
    // Example 14-38: Right Numeric Subscript to a German Letter [katex]
    let expr = r#"<math><semantics><mrow><msub><mi mathvariant="fraktur">A</mi><mn>1</mn></msub></mrow>
        <annotation encoding="application/x-tex">\mathfrak{A}_1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠠⠁⠂")?;
    return Ok(());
}

#[test]
fn ex_14_39() -> Result<()> {
    // Example 14-39: Right Numeric Subscript to a Prime [katex]
    let expr = r#"<math><semantics><mrow>
        <msub><msup><mi>x</mi><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup><mn>1</mn></msub></mrow>
        <annotation encoding="application/x-tex">{x&#x27;}_1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠂")?;
    return Ok(());
}

#[test]
fn ex_14_40() -> Result<()> {
    // Example 14-40: Right Subscript with a Subscript [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><msub><mi>i</mi><mn>1</mn></msub></msub></mrow>
        <annotation encoding="application/x-tex">x_{i_1}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠊⠰⠰⠂")?;
    return Ok(());
}

#[test]
fn ex_14_41() -> Result<()> {
    // Example 14-41: Subscript to an Abbreviated Function Name [katex]
    let expr = r#"<math><semantics><mrow><msub><mrow><mi>log</mi><mo>⁡</mo></mrow><mn>2</mn></msub><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">\log_2 x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠇⠕⠛⠆⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_14_42() -> Result<()> {
    // Example 14-42: Right Numeric Subscript to a Number [katex]
    let expr = r#"<math><semantics><mrow><msub><mn>12</mn><mn>7</mn></msub></mrow>
        <annotation encoding="application/x-tex">12_7</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠰⠶")?;
    return Ok(());
}

#[test]
fn ex_14_43() -> Result<()> {
    // Example 14-43: Right Numeric Subscript to Punctuation [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo>
        <msub><mrow><mi mathvariant="normal">C</mi><mi mathvariant="normal">O</mi></mrow><mn>3</mn></msub>
        <msub><mo stretchy="false">)</mo><mn>2</mn></msub></mrow>
        <annotation encoding="application/x-tex">(\mathrm{CO}_3)_2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠠⠉⠠⠕⠒⠾⠰⠆")?;
    return Ok(());
}

#[test]
fn ex_14_44() -> Result<()> {
    // Example 14-44: Right Numeric Subscript to Chemical Symbols [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">N</mi>
        <msub><mi mathvariant="normal">a</mi><mn>2</mn></msub><mi mathvariant="normal">C</mi>
        <msub><mi mathvariant="normal">O</mi><mn>3</mn></msub></mrow>
        <annotation encoding="application/x-tex">\mathrm{Na_2CO_3}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠝⠁⠆⠠⠉⠠⠕⠒")?;
    return Ok(());
}

#[test]
fn ex_14_45() -> Result<()> {
    // Example 14-45: Right Numeric Subscript to a Word [katex]
    let expr = r#"<math><semantics><mrow><msub><mtext>seven</mtext><mn>3</mn></msub></mrow>
        <annotation encoding="application/x-tex">\text{seven}_3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠎⠑⠧⠑⠝⠰⠒")?;
    return Ok(());
}

#[test]
fn ex_14_46() -> Result<()> {
    // Example 14-46: Right Subscript with a Superscript [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><msup><mn>2</mn><mi>n</mi></msup></msub></mrow>
        <annotation encoding="application/x-tex">x_{2^n}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠆⠰⠘⠝")?;
    return Ok(());
}

#[test]
fn ex_14_47() -> Result<()> {
    // Example 14-47: Subscript with Prime Sign [katex]
    let expr = r#"<math><semantics><mrow>
        <msub><mi>x</mi><msup><mn>2</mn><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup></msub></mrow>
        <annotation encoding="application/x-tex">x_{2&#x27;}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠆⠄")?;
    return Ok(());
}

#[test]
fn ex_14_48() -> Result<()> {
    // Example 14-48: Right Subscript with Plus Sign [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><mrow><mn>2</mn><mo>+</mo><mi>k</mi></mrow></msub></mrow>
        <annotation encoding="application/x-tex">x_{2+k}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠆⠬⠅")?;
    return Ok(());
}

#[test]
fn ex_14_49() -> Result<()> {
    // Example 14-49: Right Subscript with a Diagonal Line [katex]
    let expr = r#"<math><semantics><mrow>
        <msub><mi>x</mi><mrow><mn>1</mn><mi mathvariant="normal">/</mi><mn>2</mn></mrow></msub></mrow>
        <annotation encoding="application/x-tex">x_{1/2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠂⠸⠌⠆")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_50"]
fn ex_14_50() -> Result<()> {
    // Example 14-50: Left Numeric Subscript
    let expr = r#"<math><mmultiscripts><mi>x</mi><mn>1</mn><none/><mprescripts/><mn>3</mn><none/></mmultiscripts>
        </math>"#;
    test_braille("Nemeth", expr, "⠰⠒⠐⠭⠂")?;
    return Ok(());
}

#[test]
fn ex_14_51() -> Result<()> {
    // Example 14-51: Non-Numeric Subscript [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>a</mi><mrow><mi>x</mi><mn>1</mn></mrow></msub></mrow>
        <annotation encoding="application/x-tex">a_{x1}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠰⠭⠂")?;
    return Ok(());
}

#[test]
fn ex_14_52() -> Result<()> {
    // Example 14-52: Right Numeric Subscript to a Letter [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><mn>10,000</mn></msub></mrow>
        <annotation encoding="application/x-tex">x_{10{,}000}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠂⠴⠠⠴⠴⠴")?;
    return Ok(());
}

#[test]
fn ex_14_53() -> Result<()> {
    // Example 14-53: Right Decimal Number Subscript to a Letter [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><mn>1.2</mn></msub></mrow>
        <annotation encoding="application/x-tex">x_{1.2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠂⠨⠆")?;
    return Ok(());
}

#[test]
fn ex_14_54() -> Result<()> {
    // Example 14-54: Right Decimal Number Subscript to a Letter [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><mn>.6</mn></msub></mrow>
        <annotation encoding="application/x-tex">x_{.6}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠨⠖")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_55"]
fn ex_14_55() -> Result<()> {
    // Example 14-55: Right Numeric Subscript to a Greek Letter
    let expr = r#"<math><msubsup><mo>∑</mo><mn>0</mn><mi>n</mi></msubsup><msub><mi>a</mi><mi>k</mi></msub></math>"#;
    test_braille("Nemeth", expr, "⠨⠠⠎⠴⠘⠝⠐⠁⠰⠅")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_56"]
fn ex_14_56() -> Result<()> {
    // Example 14-56: Letter Representing a Numeral
    let expr = r#"<math><msub><mn>3AF</mn><mn>16</mn></msub></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠁⠋⠰⠂⠖")?;
    return Ok(());
}

#[test]
fn ex_14_57() -> Result<()> {
    // Example 14-57: Right Subscript to an Integral Sign [katex]
    let expr = r#"<math><semantics><mrow><msubsup><mo>∫</mo><mn>0</mn>
        <msqrt><mrow><mn>1</mn><mo>−</mo><msup><mi>x</mi><mn>2</mn></msup></mrow></msqrt></msubsup><mi>f</mi>
        <mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo><mtext> </mtext><mi>d</mi><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">\int_0^{\sqrt{1-x^2}} f(x)\,dx</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠮⠰⠴⠘⠜⠂⠤⠭⠘⠘⠆⠘⠻⠐⠋⠷⠭⠾⠙⠭")?;
    return Ok(());
}

#[test]
fn ex_14_58() -> Result<()> {
    // Example 14-58: Contracted Comma in a Subscript [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><mrow><mi>i</mi><mo separator="true">,</mo><mi>j</mi>
        <mo separator="true">,</mo><mi>k</mi></mrow></msub></mrow>
        <annotation encoding="application/x-tex">x_{i, j, k}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠊⠪⠚⠪⠅")?;
    return Ok(());
}

#[test]
fn ex_14_59() -> Result<()> {
    // Example 14-59: Contracted Comma in a Subscript [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><mrow><mo stretchy="false">(</mo><mi>a</mi>
        <mo separator="true">,</mo><mi>b</mi><mo stretchy="false">)</mo></mrow></msub></mrow>
        <annotation encoding="application/x-tex">x_{(a,b)}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠷⠁⠪⠃⠾")?;
    return Ok(());
}

#[test]
fn ex_14_60() -> Result<()> {
    // Example 14-60: Contracted Comma in a Subscript [katex]
    let expr = r#"<math><semantics><mrow>
        <msub><mi>x</mi><mrow><mn>1</mn><mo separator="true">,</mo><mn>2</mn></mrow></msub></mrow>
        <annotation encoding="application/x-tex">x_{1, 2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠂⠪⠆")?;
    return Ok(());
}

#[test]
fn ex_14_61() -> Result<()> {
    // Example 14-61: Contracted Comma in a Subscript [katex]
    let expr = r#"<math><semantics><mrow>
        <msub><mi>P</mi><msub><mi>n</mi><mrow><mi>x</mi><mo separator="true">,</mo><mi>y</mi></mrow></msub></msub>
        </mrow><annotation encoding="application/x-tex">P_{n_{x, y}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠰⠝⠰⠰⠭⠪⠽")?;
    return Ok(());
}

#[test]
fn ex_14_62() -> Result<()> {
    // Example 14-62: Contracted Comma in a Subscript [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><mrow><mi>n</mi><mo>−</mo><mn>1</mn><mo separator="true">,</mo>
        <mi>n</mi><mo>−</mo><mn>1</mn></mrow></msub><mo separator="true">,</mo>
        <msub><mi>x</mi><mrow><mi>n</mi><mo>−</mo><mn>1</mn><mo separator="true">,</mo><mi>n</mi></mrow></msub>
        <mo separator="true">,</mo>
        <msub><mi>x</mi><mrow><mi>n</mi><mo separator="true">,</mo><mi>n</mi><mo>−</mo><mn>1</mn></mrow></msub></mrow>
        <annotation encoding="application/x-tex">x_{n-1, n-1}, x_{n-1, n}, x_{n, n-1}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠝⠤⠂⠪⠝⠤⠂⠠⠀⠭⠰⠝⠤⠂⠪⠝⠠⠀⠭⠰⠝⠪⠝⠤⠂")?;
    return Ok(());
}

#[test]
fn ex_14_64() -> Result<()> {
    // Example 14-64: Use of Baseline Indicator [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>1</mn></mrow>
        <annotation encoding="application/x-tex">x^2+1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠐⠬⠂")?;
    return Ok(());
}

#[test]
fn ex_14_65() -> Result<()> {
    // Example 14-65: Use of Baseline Indicator [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>x</mi><mi>a</mi></msub><mo>+</mo>
        <msup><mi>y</mi><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">x_a+y^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠁⠐⠬⠽⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_14_66() -> Result<()> {
    // Example 14-66: Use of Baseline Indicator [katex]
    let expr = r#"<math><semantics><mrow>
        <mfrac><msup><mi>e</mi><msup><mi>x</mi><mn>2</mn></msup></msup><mn>2</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{e^{x^2}}{2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠑⠘⠭⠘⠘⠆⠐⠌⠆⠼")?;
    return Ok(());
}

#[test]
fn ex_14_67() -> Result<()> {
    // Example 14-67: Level Indicator and Punctuation Indicator [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>a</mi><mrow><mi>n</mi><mo>+</mo><mi>n</mi><mo>+</mo><mi>n</mi>
        <mtext> </mtext><mo>…</mo><mtext> to </mtext><mi>m</mi><mtext> </mtext><mi>n</mi><mtext>’s</mtext></mrow></msup>
        <mo>=</mo><msup><mi>a</mi><mrow><mi>m</mi><mi>n</mi></mrow></msup></mrow>
        <annotation encoding="application/x-tex">a^{n+n+n\ \ldots\text{ to }m\ n\text{’s}}=a^{mn}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠘⠝⠬⠝⠬⠝⠀⠄⠄⠄⠀⠘⠞⠕⠀⠘⠍⠀⠘⠝⠘⠸⠄⠎⠀⠨⠅⠀⠁⠘⠍⠝")?;
    return Ok(());
}

#[test]
fn ex_14_68() -> Result<()> {
    // Example 14-68: Punctuation Indicator as Level Indicator [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mn>2</mn></msup><mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">x^2.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_14_68_1() -> Result<()> {
    // Example 14-68: Punctuation Indicator as Level Indicator (part 1) [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>y</mi><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">y^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠽⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_14_69() -> Result<()> {
    // Example 14-69: Comma and Level Indicator [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mn>2</mn></msup><mo separator="true">,</mo>
        <msup><mi>x</mi><mn>3</mn></msup></mrow>
        <annotation encoding="application/x-tex">x^2, x^3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠠⠀⠭⠘⠒")?;
    return Ok(());
}

#[test]
fn ex_14_70() -> Result<()> {
    // Example 14-70: Internal Comma and Level Indicator [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mn>10,000</mn></msup></mrow>
        <annotation encoding="application/x-tex">x^{10{,}000}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠂⠴⠠⠴⠴⠴")?;
    return Ok(());
}

#[test]
fn ex_14_71() -> Result<()> {
    // Example 14-71: Contracted Comma and Level Indicator [katex]
    let expr = r#"<math><semantics><mrow>
        <msub><mi>x</mi><mrow><mi>i</mi><mo separator="true">,</mo><mi>j</mi></mrow></msub></mrow>
        <annotation encoding="application/x-tex">x_{i, j}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠊⠪⠚")?;
    return Ok(());
}

#[test]
fn ex_14_72() -> Result<()> {
    // Example 14-72: Space and Baseline Level [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><msup><mi>p</mi><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">2p^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠏⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_14_73() -> Result<()> {
    // Example 14-73: Space and Baseline Level [katex]
    let expr = r#"<math><semantics><mrow><mn>6.696</mn><mo>×</mo><msup><mn>10</mn><mn>8</mn></msup>
        <mtext> mph</mtext></mrow>
        <annotation encoding="application/x-tex">6.696\times 10^8\text{ mph}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠨⠖⠔⠖⠈⠡⠂⠴⠘⠦⠀⠍⠏⠓")?;
    return Ok(());
}

#[test]
fn ex_14_74() -> Result<()> {
    // Example 14-74: Space and Baseline Level [katex]
    let expr = r#"<math><semantics><mrow><mo fence="true">(</mo>
        <mtable rowspacing="0.16em" columnalign="center center" columnspacing="1em"><mtr>
        <mtd><mstyle scriptlevel="0" displaystyle="false"><msup><mi>x</mi><mn>2</mn></msup></mstyle></mtd>
        <mtd><mstyle scriptlevel="0" displaystyle="false"><msup><mi>y</mi><mn>2</mn></msup></mstyle></mtd></mtr>
        </mtable><mo fence="true">)</mo></mrow>
        <annotation encoding="application/x-tex">\begin{pmatrix}x^2 &amp; y^2\end{pmatrix}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠘⠆⠀⠽⠘⠆⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_14_76() -> Result<()> {
    // Example 14-76: Space and Baseline Level [katex]
    let expr = r#"<math><semantics><mrow><msub><mi mathvariant="normal">△</mi><mtext>regular polygon</mtext></msub>
        </mrow>
        <annotation encoding="application/x-tex">\triangle_{\text{regular polygon}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠰⠗⠑⠛⠥⠇⠁⠗⠀⠰⠏⠕⠇⠽⠛⠕⠝")?;
    return Ok(());
}

#[test]
fn ex_14_77() -> Result<()> {
    // Example 14-77: Space Following a Shape [katex]
    let expr = r#"<math><semantics><mrow>
        <msub><mi>b</mi><mrow><mi mathvariant="normal">△</mi><mi>A</mi><mi>B</mi><mi>C</mi></mrow></msub></mrow>
        <annotation encoding="application/x-tex">b_{\triangle ABC}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠃⠰⠫⠞⠀⠠⠁⠠⠃⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_14_79() -> Result<()> {
    // Example 14-79: Space Following an Abbreviated Function Name [katex]
    let expr = r#"<math><semantics><mrow><msup><mrow><mi>cos</mi><mo>⁡</mo></mrow><mn>2</mn></msup><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">\cos^2 x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠉⠕⠎⠘⠆⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_14_80() -> Result<()> {
    // Example 14-80: Space Following an Abbreviated Function Name [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mi>e</mi><mrow><msup><mrow><mi>cos</mi><mo>⁡</mo></mrow><mn>2</mn></msup><mi>x</mi></mrow></msup></mrow>
        <annotation encoding="application/x-tex">e^{\cos^2 x}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠑⠘⠉⠕⠎⠘⠘⠆⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_14_81() -> Result<()> {
    // Example 14-81: Space Following Abbreviated Function Name [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>e</mi><mrow><mi>sin</mi><mo>⁡</mo><mi>x</mi><mo>+</mo><mi>i</mi>
        <mi>cos</mi><mo>⁡</mo><mi>x</mi></mrow></msup></mrow>
        <annotation encoding="application/x-tex">e^{\sin x+i\cos x}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠑⠘⠎⠊⠝⠀⠭⠬⠊⠉⠕⠎⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_14_82() -> Result<()> {
    // Example 14-82: Space Following Abbreviated Function Name [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>e</mi>
        <mrow><msup><mrow><mi>sin</mi><mo>⁡</mo></mrow><mn>2</mn></msup><mi>x</mi><mo>+</mo>
        <msup><mrow><mi>sin</mi><mo>⁡</mo></mrow><mn>2</mn></msup><mi>y</mi></mrow></msup></mrow>
        <annotation encoding="application/x-tex">e^{\sin^2 x+\sin^2 y}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠑⠘⠎⠊⠝⠘⠘⠆⠀⠭⠬⠎⠊⠝⠘⠘⠆⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_14_83() -> Result<()> {
    // Example 14-83: Space Following Abbreviated Function Name [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mi>q</mi><mrow><msub><mrow><mi>log</mi><mo>⁡</mo></mrow><mi>q</mi></msub><mi>a</mi></mrow></msup></mrow>
        <annotation encoding="application/x-tex">q^{\log_q a}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠟⠘⠇⠕⠛⠘⠰⠟⠀⠁")?;
    return Ok(());
}

#[test]
fn ex_14_84() -> Result<()> {
    // Example 14-84: Space Following Abbreviated Function Name [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>V</mi><mrow><mi>max</mi><mo>⁡</mo><mo stretchy="false">(</mo>
        <mi>m</mi><mo separator="true">,</mo><mi>n</mi><mo stretchy="false">)</mo></mrow></msub></mrow>
        <annotation encoding="application/x-tex">V_{\max(m, n)}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠧⠰⠍⠁⠭⠀⠷⠍⠪⠝⠾")?;
    return Ok(());
}

#[test]
fn ex_14_85() -> Result<()> {
    // Example 14-85: Space in Partitioned Number [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mi>e</mi><mrow><mn>3.14159</mn><mtext> </mtext><mn>26535</mn></mrow></msup></mrow>
        <annotation encoding="application/x-tex">e^{3.14159\:26535}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠑⠘⠒⠨⠂⠲⠂⠢⠔⠀⠆⠖⠢⠒⠢")?;
    return Ok(());
}

#[test]
fn ex_14_86() -> Result<()> {
    // Example 14-86: Space and Ellipsis [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mrow><mn>1</mn><mo>+</mo><mn>1</mn>
        <mi mathvariant="normal">/</mi><mn>2</mn><mo>+</mo><mn>1</mn><mi mathvariant="normal">/</mi><mn>3</mn><mo>+</mo>
        <mo>…</mo><mo>+</mo><mn>1</mn><mi mathvariant="normal">/</mi><mi>n</mi></mrow></msup></mrow>
        <annotation encoding="application/x-tex">x^{1+1/2+1/3+\ldots+1/n}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠂⠬⠂⠸⠌⠆⠬⠂⠸⠌⠒⠬⠀⠄⠄⠄⠀⠬⠂⠸⠌⠝")?;
    return Ok(());
}

#[test]
fn ex_14_87() -> Result<()> {
    // Example 14-87: Space and Ellipsis [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>s</mi><mn>1</mn></msub><mo>…</mo>
        <msub><mi>s</mi><mi>n</mi></msub></mrow>
        <annotation encoding="application/x-tex">s_1\ldots s_n</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠎⠂⠀⠄⠄⠄⠀⠎⠰⠝")?;
    return Ok(());
}

#[test]
fn ex_14_88() -> Result<()> {
    // Example 14-88: Space and Dash [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>10</mn><mrow><mn>3</mn><mo>+</mo><mtext>―</mtext></mrow></msup>
        </mrow><annotation encoding="application/x-tex">10^{3+\text{―}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠘⠒⠬⠀⠤⠤⠤⠤")?;
    return Ok(());
}

#[test]
fn ex_14_88_2() -> Result<()> {
    // Example 14-88: Space and Dash (part 2) [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>10</mn><mn>5</mn></msup></mrow>
        <annotation encoding="application/x-tex">10^5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠘⠢")?;
    return Ok(());
}

#[test]
fn ex_14_89() -> Result<()> {
    // Example 14-89: Space and Dash [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>10</mn><mrow><mn>3</mn><mo>+</mo><mtext>―</mtext></mrow></msup>
        <mo>=</mo><msup><mn>10</mn><mn>5</mn></msup></mrow>
        <annotation encoding="application/x-tex">10^{3+\text{―}}=10^5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠘⠒⠬⠀⠤⠤⠤⠤⠀⠨⠅⠀⠼⠂⠴⠘⠢")?;
    return Ok(());
}

#[test]
fn ex_14_91() -> Result<()> {
    // Example 14-91: Space Preceding a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>w</mi><mn>2</mn></msup><mo>+</mo><msup><mi>x</mi><mn>2</mn></msup>
        <mo>+</mo><msup><mi>y</mi><mn>2</mn></msup><mo>+</mo><msup><mi>z</mi><mn>12</mn></msup><mo>=</mo>
        <msup><mi>z</mi><mn>12</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup><mo>+</mo>
        <msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>w</mi><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">w^2+x^2+y^2+z^{12}=z^{12}+y^2+x^2+w^2</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠺⠘⠆⠐⠬⠭⠘⠆⠐⠬⠽⠘⠆⠐⠬⠵⠘⠂⠆⠀⠨⠅⠀⠵⠘⠂⠆⠐⠬⠽⠘⠆⠐⠬⠭⠘⠆⠐⠬⠺⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_14_92() -> Result<()> {
    // Example 14-92: Space Preceding a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>2</mn><mi>x</mi></msup><mo>&lt;</mo>
        <msup><mn>3</mn><mi>x</mi></msup></mrow>
        <annotation encoding="application/x-tex">2^x&lt;3^x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠘⠭⠀⠐⠅⠀⠼⠒⠘⠭")?;
    return Ok(());
}

#[test]
fn ex_14_93() -> Result<()> {
    // Example 14-93: Space Preceding a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mi>q</mi><mrow><msub><mrow><mi>log</mi><mo>⁡</mo></mrow><mi>q</mi></msub><mi>a</mi></mrow></msup>
        <mo>=</mo><mi>a</mi></mrow>
        <annotation encoding="application/x-tex">q^{\log_q a}=a</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠟⠘⠇⠕⠛⠘⠰⠟⠀⠁⠀⠨⠅⠀⠁")?;
    return Ok(());
}

#[test]
fn ex_14_94() -> Result<()> {
    // Example 14-94: Space Preceding a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><msub><mo>∫</mo><mrow><mi>u</mi><mo>=</mo><mi>a</mi></mrow></msub></mrow>
        <annotation encoding="application/x-tex">\int_{u=a}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠮⠰⠥⠀⠰⠨⠅⠀⠁")?;
    return Ok(());
}

#[test]
fn ex_14_95() -> Result<()> {
    // Example 14-95: Level Indicator and Terminator [katex]
    let expr = r#"<math><semantics><mrow>
        <msqrt><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></mrow></msqrt></mrow>
        <annotation encoding="application/x-tex">\sqrt{x^2+y^2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠜⠭⠘⠆⠐⠬⠽⠘⠆⠐⠻")?;
    return Ok(());
}

#[test]
fn ex_14_96() -> Result<()> {
    // Example 14-96: Level Indicator and Terminator [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>e</mi>
        <msqrt><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></mrow></msqrt></msup>
        </mrow><annotation encoding="application/x-tex">e^{\sqrt{x^2+y^2}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠑⠘⠜⠭⠘⠘⠆⠘⠬⠽⠘⠘⠆⠘⠻")?;
    return Ok(());
}

#[test]
fn ex_14_97() -> Result<()> {
    // Example 14-97: Level Indicator and Fraction Indicator [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>1</mn><msup><mi>x</mi><mn>2</mn></msup></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{1}{x^2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠭⠘⠆⠐⠼")?;
    return Ok(());
}

#[test]
fn ex_14_98() -> Result<()> {
    // Example 14-98: Level Indicator and Fraction Indicators [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mrow><mi>d</mi><mrow><mo fence="true">(</mo>
        <mfrac><mi>x</mi><mi>y</mi></mfrac><mo fence="true">)</mo></mrow></mrow><mrow><mn>1</mn><mo>+</mo>
        <msup><mrow><mo fence="true">(</mo><mfrac><mi>x</mi><mi>y</mi></mfrac><mo fence="true">)</mo></mrow>
        <mn>2</mn></msup></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{d\left(\frac{x}{y}\right)}{1+\left(\frac{x}{y}\right)^2}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠹⠙⠷⠹⠭⠌⠽⠼⠾⠠⠌⠂⠬⠷⠹⠭⠌⠽⠼⠾⠘⠆⠐⠠⠼")?;
    return Ok(());
}

#[test]
fn ex_14_99() -> Result<()> {
    // Example 14-99: Level Indicator and Modifier [katex]
    let expr = r#"<math><semantics><mrow>
        <mover accent="true"><msup><mi>x</mi><mn>2</mn></msup><mo stretchy="true">‾</mo></mover></mrow>
        <annotation encoding="application/x-tex">\overline{x^2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠘⠆⠐⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_14_100() -> Result<()> {
    // Example 14-100: Level Indicator and Cancellation Indicators [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mn>2</mn></msup>
        <menclose notation="updiagonalstrike"><msup><mi>y</mi><mn>2</mn></msup></menclose></mrow>
        <annotation encoding="application/x-tex">x^2\cancel{y^2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠐⠪⠽⠘⠆⠐⠻")?;
    return Ok(());
}

#[test]
fn ex_14_101() -> Result<()> {
    // Example 14-101: Level Indicator and Grouping Sign [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo>
        <msup><mi>y</mi><mn>2</mn></msup><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(x^2+y^2)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠘⠆⠐⠬⠽⠘⠆⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_14_102() -> Result<()> {
    // Example 14-102: Level Indicator and Grouping Sign [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mrow><mo stretchy="false">(</mo>
        <msup><mi>m</mi><mi>n</mi></msup><mo stretchy="false">)</mo></mrow></msup></mrow>
        <annotation encoding="application/x-tex">x^{(m^n)}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠷⠍⠘⠘⠝⠘⠾")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_103"]
fn ex_14_103() -> Result<()> {
    // Example 14-103: Left Superscript Following Right Superscript
    let expr = r#"<math><msup><mi>p</mi><mi>b</mi></msup>
        <mmultiscripts><mi>q</mi><mprescripts/><none/><mi>c</mi></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠏⠘⠃⠐⠘⠉⠐⠟")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_104"]
fn ex_14_104() -> Result<()> {
    // Example 14-104: Right Subscript Followed by Left Subscript
    let expr = r#"<math><msub><mi>P</mi><mi>b</mi></msub>
        <mmultiscripts><mi>Q</mi><mprescripts/><mi>c</mi><none/></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠰⠃⠐⠰⠉⠐⠠⠟")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_105"]
fn ex_14_105() -> Result<()> {
    // Example 14-105: Right Numeric Subscript and Left Subscript
    let expr = r#"<math><msub><mi>P</mi><mn>1</mn></msub>
        <mmultiscripts><mi>Q</mi><mprescripts/><mn>2</mn><none/></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠂⠐⠰⠆⠐⠠⠟")?;
    return Ok(());
}

#[test]
fn ex_14_106() -> Result<()> {
    // Example 14-106: Subscript with Subscript [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>A</mi><mrow><mover accent="true"><mi>x</mi><mo>~</mo></mover>
        <mo>+</mo><mover accent="true"><mi>y</mi><mo>~</mo></mover></mrow></msub></mrow>
        <annotation encoding="application/x-tex">A_{\tilde{x}+\tilde{y}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠰⠐⠭⠣⠈⠱⠻⠬⠰⠐⠽⠣⠈⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_14_109() -> Result<()> {
    // Example 14-109: Subscript with a Letter [katex]
    let expr = r#"<math><semantics><mrow><msub><mo>∫</mo><mrow><mtext>path </mtext><mi>C</mi></mrow></msub>
        <mi mathvariant="bold">f</mi><mo stretchy="false">(</mo><mi>x</mi><mo separator="true">,</mo><mi>y</mi>
        <mo separator="true">,</mo><mi>z</mi><mo stretchy="false">)</mo><mo>⋅</mo><mi mathvariant="bold">d</mi>
        <mi mathvariant="bold">L</mi><mo>=</mo><msub><mo>∬</mo><mrow><mtext>surface </mtext><mi>S</mi></mrow></msub>
        <mo stretchy="false">(</mo><mi mathvariant="normal">∇</mi><mo>×</mo><mi mathvariant="bold">F</mi>
        <mo stretchy="false">)</mo><mi mathvariant="bold">d</mi><mi mathvariant="bold">S</mi></mrow>
        <annotation encoding="application/x-tex">\int_{\text{path }C}\mathbf{f}(x, y, z)\cdot\mathbf{d}\mathbf{L}=\iint_{\text{surface }S}(\nabla\times\mathbf{F})\mathbf{d}\mathbf{S}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠮⠰⠏⠁⠞⠓⠀⠰⠠⠉⠐⠸⠰⠋⠷⠭⠠⠀⠽⠠⠀⠵⠾⠡⠸⠰⠙⠸⠰⠠⠇⠀⠨⠅⠀⠮⠮⠰⠎⠥⠗⠋⠁⠉⠑⠀⠰⠠⠎⠐⠷⠨⠫⠈⠡⠸⠰⠠⠋⠾⠸⠰⠙⠸⠰⠠⠎")?;
    return Ok(());
}

#[test]
fn ex_14_111() -> Result<()> {
    // Example 14-111: Hyphen and Baseline Indicator [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>360</mn><mo>∘</mo></msup><mtext>-interval</mtext></mrow>
        <annotation encoding="application/x-tex">360^\circ\text{-interval}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠖⠴⠘⠨⠡⠐⠤⠊⠝⠞⠑⠗⠧⠁⠇")?;
    return Ok(());
}

#[test]
fn ex_14_112() -> Result<()> {
    // Example 14-112: Level Indicators and Comparison Signs [katex]
    let expr = r#"<math><semantics><mrow><mi>t</mi>
        <msubsup><mo fence="false" stretchy="true" minsize="1.8em" maxsize="1.8em">]</mo><mrow><mi>t</mi><mo>=</mo>
        <mi>a</mi></mrow><mrow><mi>t</mi><mo>=</mo><mi>b</mi></mrow></msubsup><mo>=</mo><mi>b</mi><mo>−</mo>
        <mi>a</mi></mrow>
        <annotation encoding="application/x-tex">t\Big]_{t=a}^{t=b}=b-a</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠞⠈⠾⠰⠞⠀⠰⠨⠅⠀⠁⠘⠞⠀⠘⠨⠅⠀⠃⠀⠨⠅⠀⠃⠤⠁")?;
    return Ok(());
}

#[test]
fn ex_14_113() -> Result<()> {
    // Example 14-113: Level Indicator and Comparison Signs [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mi>e</mi><mrow><mi>sin</mi><mo>⁡</mo><mi>x</mi><mo>=</mo><mi>a</mi></mrow></msup><mo>&gt;</mo>
        <mi>y</mi></mrow><annotation encoding="application/x-tex">e^{\sin x=a}&gt;y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠑⠘⠎⠊⠝⠀⠭⠀⠘⠨⠅⠀⠁⠀⠨⠂⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_14_114() -> Result<()> {
    // Example 14-114: Level Indicator and Ellipsis [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>P</mi><mrow><msub><mi>s</mi><mn>1</mn></msub><mo>…</mo>
        <msub><mi>s</mi><mi>n</mi></msub></mrow></msub></mrow>
        <annotation encoding="application/x-tex">P_{s_1\ldots s_n}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠰⠎⠰⠰⠂⠀⠰⠄⠄⠄⠀⠎⠰⠰⠝")?;
    return Ok(());
}

#[test]
fn ex_14_115() -> Result<()> {
    // Example 14-115: Level Indicator and Ellipsis [katex]
    let expr = r#"<math><semantics><mrow><msubsup><mi>P</mi><mn>1</mn><msub><mi>α</mi><mn>1</mn></msub></msubsup>
        <mo>…</mo><msubsup><mi>P</mi><mi>r</mi><msub><mi>α</mi><mi>r</mi></msub></msubsup></mrow>
        <annotation encoding="application/x-tex">P_1^{\alpha_1}\ldots P_r^{\alpha_r}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠂⠘⠨⠁⠘⠰⠂⠀⠐⠄⠄⠄⠀⠠⠏⠰⠗⠘⠨⠁⠘⠰⠗")?;
    return Ok(());
}

#[test]
fn ex_14_116() -> Result<()> {
    // Example 14-116: Right Numeric Subscript to a Letter [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><msub><mi>x</mi><mn>1</mn></msub><mo>+</mo>
        <mn>1</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(x_1+1)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠂⠬⠂⠾")?;
    return Ok(());
}

#[test]
fn ex_14_117() -> Result<()> {
    // Example 14-117: Right Numeric Subscript [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><msub><mi>x</mi><mn>1</mn></msub>
        <msub><mi>y</mi><mn>1</mn></msub><mo>+</mo><msub><mi>x</mi><mn>2</mn></msub><msub><mi>y</mi><mn>2</mn></msub>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(x_1y_1+x_2y_2)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠂⠽⠂⠬⠭⠆⠽⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_14_121() -> Result<()> {
    // Example 14-121: Simultaneous Subscript and Superscript [katex]
    let expr = r#"<math><semantics><mrow><msubsup><mi>x</mi><mi>a</mi><mi>n</mi></msubsup></mrow>
        <annotation encoding="application/x-tex">x_a^n</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠰⠁⠘⠝")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_122"]
fn ex_14_122() -> Result<()> {
    // Example 14-122: Simultaneous Subscript and Superscript
    let expr = r#"<math><mmultiscripts><mi>x</mi><mprescripts/><mi>a</mi><mi>n</mi></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠰⠁⠘⠝⠐⠭")?;
    return Ok(());
}

#[test]
fn ex_14_123() -> Result<()> {
    // Example 14-123: Simultaneous Subscript and Superscript [katex]
    let expr = r#"<math><semantics><mrow><msubsup><mi>x</mi><mn>1</mn><mn>2</mn></msubsup></mrow>
        <annotation encoding="application/x-tex">x_1^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠂⠘⠆")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_124"]
fn ex_14_124() -> Result<()> {
    // Example 14-124: Non-Simultaneous Superscript and Subscript
    let expr = r#"<math><msub><msup><mi>a</mi><mi>n</mi></msup><mi>m</mi></msub></math>"#;
    test_braille("Nemeth", expr, "⠁⠘⠝⠐⠰⠍")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_125"]
fn ex_14_125() -> Result<()> {
    // Example 14-125: Non-Simultaneous Subscript and Superscript
    let expr = r#"<math><msup><msub><mi>a</mi><mi>m</mi></msub><mi>n</mi></msup></math>"#;
    test_braille("Nemeth", expr, "⠁⠰⠍⠐⠘⠝")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_126"]
fn ex_14_126() -> Result<()> {
    // Example 14-126: Non-Simultaneous Superscript and Subscript
    let expr = r#"<math><mmultiscripts><mmultiscripts><mi>x</mi><mprescripts/><mi>b</mi><none/></mmultiscripts>
        <mprescripts/><none/><mi>a</mi></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠘⠁⠐⠰⠃⠐⠭")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_127"]
fn ex_14_127() -> Result<()> {
    // Example 14-127: Non-Simultaneous Subscript and Superscript
    let expr = r#"<math><mmultiscripts><mmultiscripts><mi>x</mi><mprescripts/><none/><mi>a</mi></mmultiscripts>
        <mprescripts/><mi>b</mi><none/></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠰⠃⠐⠘⠁⠐⠭")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_128"]
fn ex_14_128() -> Result<()> {
    // Example 14-128: Non-Simultaneous Subscript and Superscript
    let expr = r#"<math><msup><msub><mi>x</mi><mn>1</mn></msub><mn>2</mn></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠂⠐⠘⠆")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_14_129"]
fn ex_14_129() -> Result<()> {
    // Example 14-129: Non-Simultaneous Subscript and Superscript
    let expr = r#"<math><msup><msub><msup><mi>x</mi><mo>′</mo></msup><mi>a</mi></msub><mi>b</mi></msup></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠰⠁⠐⠘⠃")?;
    return Ok(());
}

#[test]
fn ex_14_130() -> Result<()> {
    // Example 14-130: Prime Sign [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mi>x</mi><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup></mrow>
        <annotation encoding="application/x-tex">x&#x27;</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠄")?;
    return Ok(());
}

#[test]
fn ex_14_131() -> Result<()> {
    // Example 14-131: Prime Sign and Subscript [katex]
    let expr = r#"<math><semantics><mrow>
        <msubsup><mi>x</mi><mi>a</mi><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msubsup></mrow>
        <annotation encoding="application/x-tex">x&#x27;_a</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠰⠁")?;
    return Ok(());
}

#[test]
fn ex_14_132() -> Result<()> {
    // Example 14-132: Prime Sign and Superscript [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mrow><mo mathvariant="normal">′</mo><mn>2</mn></mrow></msup>
        </mrow><annotation encoding="application/x-tex">x&#x27;^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_14_133() -> Result<()> {
    // Example 14-133: Prime and Simultaneous Super and Subscript [katex]
    let expr = r#"<math><semantics><mrow><msubsup>
        <msup><mi>x</mi><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup><mi>a</mi>
        <mi>b</mi></msubsup></mrow>
        <annotation encoding="application/x-tex">{x&#x27;}_a^b</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠰⠁⠘⠃")?;
    return Ok(());
}

#[test]
fn ex_14_134() -> Result<()> {
    // Example 14-134: Double Prime with Superscript and Subscript [katex]
    let expr = r#"<math><semantics><mrow><msubsup>
        <msup><mi>x</mi><mrow><mo mathvariant="normal">′</mo><mo mathvariant="normal">′</mo></mrow></msup><mn>1</mn>
        <mn>3</mn></msubsup></mrow>
        <annotation encoding="application/x-tex">{x&#x27;&#x27;}_1^3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠄⠂⠘⠒")?;
    return Ok(());
}

#[test]
fn ex_14_135() -> Result<()> {
    // Example 14-135: Prime Sign and Superscript Asterisk [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mrow><mo mathvariant="normal">′</mo><mo>∗</mo></mrow></msup>
        </mrow><annotation encoding="application/x-tex">x&#x27;^*</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠘⠈⠼")?;
    return Ok(());
}

#[test]
fn ex_14_136() -> Result<()> {
    // Example 14-136: Superscript Asterisk with Prime Sign [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mrow><mo>∗</mo><mo mathvariant="normal">′</mo></mrow></msup>
        </mrow><annotation encoding="application/x-tex">x^{*\prime}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠈⠼⠄")?;
    return Ok(());
}

#[test]
fn ex_14_137() -> Result<()> {
    // Example 14-137: Simultaneous Sub and Superscript with Prime [katex]
    let expr = r#"<math><semantics><mrow><msubsup><mi>A</mi><mrow><mi>u</mi><mi>e</mi></mrow><mrow><mo>∗</mo>
        <mo mathvariant="normal">′</mo></mrow></msubsup></mrow>
        <annotation encoding="application/x-tex">A_{ue}^{*\prime}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠰⠥⠑⠘⠈⠼⠄")?;
    return Ok(());
}

#[test]
fn ex_14_138() -> Result<()> {
    // Example 14-138: Prime Sign with Simultaneous Super and Sub [katex]
    let expr = r#"<math><semantics><mrow><msubsup><mi>A</mi><mrow><mi>u</mi><mi>e</mi></mrow>
        <mrow><mo mathvariant="normal">′</mo><mo>∗</mo></mrow></msubsup></mrow>
        <annotation encoding="application/x-tex">A&#x27;^*_{ue}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠄⠰⠥⠑⠘⠈⠼")?;
    return Ok(());
}

#[test]
fn ex_15_1() -> Result<()> {
    // Example 15-1: AB with Superscribed Bar [katex]
    let expr = r#"<math><semantics><mrow>
        <mover accent="true"><mrow><mi>A</mi><mi>B</mi></mrow><mo stretchy="true">‾</mo></mover></mrow>
        <annotation encoding="application/x-tex">\overline{AB}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_2() -> Result<()> {
    // Example 15-2: x Plus y with Superscribed Bar [katex]
    let expr = r#"<math><semantics><mrow>
        <mover accent="true"><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo stretchy="true">‾</mo></mover></mrow>
        <annotation encoding="application/x-tex">\overline{x+y}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_3() -> Result<()> {
    // Example 15-3: Limit with Subscribed Expression [katex]
    let expr = r#"<math><semantics><mrow>
        <munder><mrow><mi>lim</mi><mo>⁡</mo></mrow><mrow><mi>x</mi><mo>→</mo><mn>0</mn></mrow></munder><mi>f</mi>
        <mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">\lim\limits_{x\to 0} f(x)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠇⠊⠍⠩⠭⠀⠫⠕⠀⠼⠴⠻⠀⠋⠷⠭⠾")?;
    return Ok(());
}

#[test]
fn ex_15_5() -> Result<()> {
    // Example 15-5: x Prime with Superscribed Bar [katex]
    let expr = r#"<math><semantics><mrow><mover accent="true">
        <msup><mi>x</mi><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup>
        <mo stretchy="true">‾</mo></mover></mrow>
        <annotation encoding="application/x-tex">\overline{x&#x27;}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠄⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_6() -> Result<()> {
    // Example 15-6: 1 Subscript to x with Superscribed Bar [katex]
    let expr = r#"<math><semantics><mrow>
        <mover accent="true"><msub><mi>x</mi><mn>1</mn></msub><mo stretchy="true">‾</mo></mover></mrow>
        <annotation encoding="application/x-tex">\overline{x_1}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠂⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_7() -> Result<()> {
    // Example 15-7: n Subscript to x with Superscribed Bar [katex]
    let expr = r#"<math><semantics><mrow>
        <mover accent="true"><msub><mi>x</mi><mi>n</mi></msub><mo stretchy="true">‾</mo></mover></mrow>
        <annotation encoding="application/x-tex">\overline{x_n}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠰⠝⠐⠣⠱⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_8"]
fn ex_15_8() -> Result<()> {
    // Example 15-8: Termination of Modified Expression
    let expr = r#"<math><mmultiscripts><mi>A</mi><mn>1</mn><none/><mprescripts/><mover><mi>x</mi><mo>~</mo></mover>
        <none/></mmultiscripts></math>"#;
    test_braille("Nemeth", expr, "⠰⠐⠭⠣⠈⠱⠻⠐⠠⠁⠂")?;
    return Ok(());
}

#[test]
fn ex_15_9() -> Result<()> {
    // Example 15-9: x with Superscribed Bar [katex]
    let expr = r#"<math><semantics><mrow><mover accent="true"><mi>x</mi><mo>ˉ</mo></mover></mrow>
        <annotation encoding="application/x-tex">\bar{x}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠱")?;
    return Ok(());
}

#[test]
fn ex_15_10() -> Result<()> {
    // Example 15-10: x and y with Superscribed Bars [katex]
    let expr = r#"<math><semantics><mrow><mover accent="true"><mi>x</mi><mo>ˉ</mo></mover><mo>+</mo>
        <mover accent="true"><mi>y</mi><mo>ˉ</mo></mover></mrow>
        <annotation encoding="application/x-tex">\bar{x}+\bar{y}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠬⠽⠱")?;
    return Ok(());
}

#[test]
fn ex_15_11() -> Result<()> {
    // Example 15-11: x with Superscribed Bar [katex]
    let expr = r#"<math><semantics><mrow><mover accent="true"><mi>x</mi><mo>ˉ</mo></mover><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">\bar{x}y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠽")?;
    return Ok(());
}

#[test]
fn ex_15_12() -> Result<()> {
    // Example 15-12: y with Superscribed Bar [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mover accent="true"><mi>y</mi><mo>ˉ</mo></mover><mi>z</mi></mrow>
        <annotation encoding="application/x-tex">x\bar{y}z</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠽⠱⠵")?;
    return Ok(());
}

#[test]
fn ex_15_13() -> Result<()> {
    // Example 15-13: x with Superscribed Bar Squared [katex]
    let expr = r#"<math><semantics><mrow><msup><mover accent="true"><mi>x</mi><mo>ˉ</mo></mover><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">\bar{x}^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_15_14() -> Result<()> {
    // Example 15-14: x with Superscribed Bar Primed [katex]
    let expr = r#"<math><semantics><mrow><msup><mover accent="true"><mi>x</mi><mo>ˉ</mo></mover>
        <mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup></mrow>
        <annotation encoding="application/x-tex">\bar{x}&#x27;</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠄")?;
    return Ok(());
}

#[test]
fn ex_15_15() -> Result<()> {
    // Example 15-15: x with Superscribed Bar and Subscript 1 [katex]
    let expr = r#"<math><semantics><mrow><msub><mover accent="true"><mi>x</mi><mo>ˉ</mo></mover><mn>1</mn></msub></mrow>
        <annotation encoding="application/x-tex">\bar{x}_1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠰⠂")?;
    return Ok(());
}

#[test]
fn ex_15_16() -> Result<()> {
    // Example 15-16: x with Superscribed Bar and Subscript n [katex]
    let expr = r#"<math><semantics><mrow><msub><mover accent="true"><mi>x</mi><mo>ˉ</mo></mover><mi>n</mi></msub></mrow>
        <annotation encoding="application/x-tex">\bar{x}_n</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠰⠝")?;
    return Ok(());
}

#[test]
fn ex_15_17() -> Result<()> {
    // Example 15-17: Boldface Z with Superscribed Bar [katex]
    let expr = r#"<math><semantics><mrow><mover accent="true"><mi mathvariant="bold">Z</mi><mo>ˉ</mo></mover></mrow>
        <annotation encoding="application/x-tex">\bar{\mathbf{Z}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠠⠵⠱")?;
    return Ok(());
}

#[test]
fn ex_15_18() -> Result<()> {
    // Example 15-18: Number with Superscribed Bar [katex]
    let expr = r#"<math><semantics><mrow><mn>3.5</mn>
        <mover accent="true"><mn>4</mn><mo stretchy="true">‾</mo></mover></mrow>
        <annotation encoding="application/x-tex">3.5\overline{4}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠢⠲⠱")?;
    return Ok(());
}

#[test]
fn ex_15_19() -> Result<()> {
    // Example 15-19: Lowercase Letters with Superscribed Bars [katex]
    let expr = r#"<math><semantics><mrow><mover accent="true"><mrow><mo stretchy="false">(</mo>
        <mover accent="true"><mi>a</mi><mo>ˉ</mo></mover><mi mathvariant="bold">A</mi><mo>+</mo>
        <mover accent="true"><mi>b</mi><mo>ˉ</mo></mover><mi mathvariant="bold">B</mi><mo stretchy="false">)</mo></mrow>
        <mo stretchy="true">‾</mo></mover></mrow>
        <annotation encoding="application/x-tex">\overline{(\bar{a}\mathbf{A}+\bar{b}\mathbf{B})}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠷⠁⠱⠸⠰⠠⠁⠬⠃⠱⠸⠰⠠⠃⠾⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_20() -> Result<()> {
    // Example 15-20: Subscript x with Superscribed Bar [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>A</mi><mover accent="true"><mi>x</mi><mo>ˉ</mo></mover></msub></mrow>
        <annotation encoding="application/x-tex">A_{\bar{x}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠰⠭⠱")?;
    return Ok(());
}

#[test]
fn ex_15_21() -> Result<()> {
    // Example 15-21: Subscript Has Letters with Superscribed Bars [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>A</mi><mrow><mover accent="true"><mi>x</mi><mo>ˉ</mo></mover>
        <mo>+</mo><mover accent="true"><mi>y</mi><mo>ˉ</mo></mover></mrow></msub></mrow>
        <annotation encoding="application/x-tex">A_{\bar{x}+\bar{y}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠰⠭⠱⠬⠽⠱")?;
    return Ok(());
}

#[test]
fn ex_15_22() -> Result<()> {
    // Example 15-22: Superscript Containing x with Superscribed Bar [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mi>e</mi><mrow><mi>a</mi><mover accent="true"><mi>x</mi><mo>ˉ</mo></mover></mrow></msup></mrow>
        <annotation encoding="application/x-tex">e^{a\bar{x}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠑⠘⠁⠭⠱")?;
    return Ok(());
}

#[test]
fn ex_15_23() -> Result<()> {
    // Example 15-23: x with Superscribed Bar and Apostrophe s [katex]
    let expr = r#"<math><semantics><mrow><mover accent="true"><mi>x</mi><mo>ˉ</mo></mover><mtext>’s</mtext></mrow>
        <annotation encoding="application/x-tex">\bar{x}\text{’s}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠱⠸⠄⠎")?;
    return Ok(());
}

#[test]
fn ex_15_24() -> Result<()> {
    // Example 15-24: x with Subscribed Bar [katex]
    let expr = r#"<math><semantics><mrow><munder accentunder="true"><mi>x</mi><mo stretchy="true">‾</mo></munder></mrow>
        <annotation encoding="application/x-tex">\underline{x}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠩⠱")?;
    return Ok(());
}

#[test]
fn ex_15_25() -> Result<()> {
    // Example 15-25: Letters with Subscribed Bars [katex]
    let expr = r#"<math><semantics><mrow><munder accentunder="true"><mi>x</mi><mo stretchy="true">‾</mo></munder>
        <mo>+</mo><munder accentunder="true"><mi>y</mi><mo stretchy="true">‾</mo></munder></mrow>
        <annotation encoding="application/x-tex">\underline{x}+\underline{y}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠩⠱⠬⠽⠩⠱")?;
    return Ok(());
}

#[test]
fn ex_15_26() -> Result<()> {
    // Example 15-26: x with Subscribed Bar [katex]
    let expr = r#"<math><semantics><mrow><munder accentunder="true"><mi>x</mi><mo stretchy="true">‾</mo></munder>
        <mi>y</mi></mrow><annotation encoding="application/x-tex">\underline{x}y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠩⠱⠽")?;
    return Ok(());
}

#[test]
fn ex_15_27() -> Result<()> {
    // Example 15-27: y with Subscribed Bar [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi>
        <munder accentunder="true"><mi>y</mi><mo stretchy="true">‾</mo></munder><mi>z</mi></mrow>
        <annotation encoding="application/x-tex">x\underline{y}z</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠽⠩⠱⠵")?;
    return Ok(());
}

#[test]
fn ex_15_28() -> Result<()> {
    // Example 15-28: x with Subscribed Bar Squared [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><munder accentunder="true"><mi>x</mi><mo stretchy="true">‾</mo></munder><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">\underline{x}^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠩⠱⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_15_29() -> Result<()> {
    // Example 15-29: x with Subscribed Bar Primed [katex]
    let expr = r#"<math><semantics><mrow><msup><munder accentunder="true"><mi>x</mi><mo stretchy="true">‾</mo></munder>
        <mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup></mrow>
        <annotation encoding="application/x-tex">\underline{x}&#x27;</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠩⠱⠄")?;
    return Ok(());
}

#[test]
fn ex_15_30() -> Result<()> {
    // Example 15-30: Subscribed Bar and Subscript 1 [katex]
    let expr = r#"<math><semantics><mrow>
        <msub><munder accentunder="true"><mi>x</mi><mo stretchy="true">‾</mo></munder><mn>1</mn></msub></mrow>
        <annotation encoding="application/x-tex">\underline{x}_1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠩⠱⠰⠂")?;
    return Ok(());
}

#[test]
fn ex_15_31() -> Result<()> {
    // Example 15-31: Subscribed Bar and Subscript n [katex]
    let expr = r#"<math><semantics><mrow>
        <msub><munder accentunder="true"><mi>x</mi><mo stretchy="true">‾</mo></munder><mi>n</mi></msub></mrow>
        <annotation encoding="application/x-tex">\underline{x}_n</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠩⠱⠰⠝")?;
    return Ok(());
}

#[test]
fn ex_15_32() -> Result<()> {
    // Example 15-32: Boldface Z with Subscribed Bar [katex]
    let expr = r#"<math><semantics><mrow>
        <munder accentunder="true"><mi mathvariant="bold">Z</mi><mo stretchy="true">‾</mo></munder></mrow>
        <annotation encoding="application/x-tex">\underline{\mathbf{Z}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠠⠵⠩⠱")?;
    return Ok(());
}

#[test]
fn ex_15_33() -> Result<()> {
    // Example 15-33: Underlined Numbers [katex]
    let expr = r#"<math><semantics><mrow><mn>9</mn>
        <munder accentunder="true"><mn>6</mn><mo stretchy="true">‾</mo></munder><mn>5,132</mn></mrow>
        <annotation encoding="application/x-tex">9\underline{6}5{,}132</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠖⠩⠱⠢⠠⠂⠒⠆")?;
    return Ok(());
}

#[test]
fn ex_15_33_1() -> Result<()> {
    // Example 15-33: Underlined Numbers (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mn>3.04</mn>
        <munder accentunder="true"><mn>9</mn><mo stretchy="true">‾</mo></munder><mn>2</mn></mrow>
        <annotation encoding="application/x-tex">3.04\underline{9}2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠴⠲⠔⠩⠱⠆")?;
    return Ok(());
}

#[test]
fn ex_15_33_2() -> Result<()> {
    // Example 15-33: Underlined Numbers (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mn>12,</mn>
        <munder accentunder="true"><mn>7</mn><mo stretchy="true">‾</mo></munder><mn>52</mn></mrow>
        <annotation encoding="application/x-tex">12{,}\underline{7}52</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠠⠶⠩⠱⠢⠆")?;
    return Ok(());
}

#[test]
fn ex_15_33_3() -> Result<()> {
    // Example 15-33: Underlined Numbers (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mn>94,23</mn>
        <munder accentunder="true"><mn>7</mn><mo stretchy="true">‾</mo></munder><mn>.1</mn></mrow>
        <annotation encoding="application/x-tex">94{,}23\underline{7}.1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠲⠠⠆⠒⠶⠩⠱⠨⠂")?;
    return Ok(());
}

#[test]
fn ex_15_34() -> Result<()> {
    // Example 15-34: Modifier of Second Order [katex]
    let expr = r#"<math><semantics><mrow>
        <mi><mover><mo><mover accent="true"><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo stretchy="true">‾</mo></mover></mo><mrow><mi>a</mi><mo>=</mo><mn>3</mn></mrow></mover></mi>
        </mrow><annotation encoding="application/x-tex">\overset{a=3}{\overline{x+y}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠣⠱⠣⠣⠁⠀⠨⠅⠀⠼⠒⠻")?;
    return Ok(());
}

#[test]
fn ex_15_35() -> Result<()> {
    // Example 15-35: Modifier of Third Order [katex]
    let expr = r#"<math><semantics><mrow>
        <mi><munder><mo><mi><munder><mo><munder accentunder="true"><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo stretchy="true">‾</mo></munder></mo><mrow><mi>a</mi><mo>=</mo><mn>3</mn></mrow></munder></mi></mo><mrow><mi>b</mi><mo>=</mo><mn>2</mn></mrow></munder></mi>
        </mrow><annotation encoding="application/x-tex">\underset{b=2}{\underset{a=3}{\underline{x+y}}}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠱⠩⠩⠁⠀⠨⠅⠀⠼⠒⠩⠩⠩⠃⠀⠨⠅⠀⠼⠆⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_36"]
fn ex_15_36() -> Result<()> {
    // Example 15-36: x Plus y with Subscribed and Superscribed Bars
    let expr = r#"<math><munderover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>_</mo><mo>¯</mo></munderover>
        </math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠱⠣⠱⠻")?;
    return Ok(());
}

#[test]
#[ignore = "KaTeX ignores \\limits in inline MathML output: it writes msubsup, not munderover"]
fn ex_15_37() -> Result<()> {
    // Example 15-37: Subscribed and Superscribed Expressions [katex]
    let expr = r#"<math><semantics><mrow>
        <msubsup><mo>∑</mo><mrow><mi>n</mi><mo>=</mo><mn>1</mn></mrow><mi mathvariant="normal">∞</mi></msubsup>
        <mfrac><mn>1</mn><msup><mn>2</mn><mi>n</mi></msup></mfrac><mo>=</mo><mn>1</mn></mrow>
        <annotation encoding="application/x-tex">\sum\limits_{n=1}^{\infty}\frac{1}{2^n}=1</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠠⠎⠩⠝⠀⠨⠅⠀⠼⠂⠣⠠⠿⠻⠹⠂⠌⠆⠘⠝⠐⠼⠀⠨⠅⠀⠼⠂")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_38"]
fn ex_15_38() -> Result<()> {
    // Example 15-38: Subscribed and Superscribed Expressions
    let expr = r#"<math><munderover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow>
        <munder><mo>_</mo><mrow><mi>a</mi><mo>=</mo><mn>3</mn></mrow></munder>
        <mover><mo>¯</mo><mrow><mi>b</mi><mo>=</mo><mn>2</mn></mrow></mover></munderover></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠱⠩⠩⠁⠀⠨⠅⠀⠼⠒⠣⠱⠣⠣⠃⠀⠨⠅⠀⠼⠆⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_39"]
fn ex_15_39() -> Result<()> {
    // Example 15-39: x with Superscribed Double Bar
    let expr = r#"<math><mover><mi>x</mi><mo>=</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠣⠱⠱⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_40"]
fn ex_15_40() -> Result<()> {
    // Example 15-40: Subscribed and Superscribed Double Bars
    let expr = r#"<math><munderover><mi>x</mi><mo>=</mo><mo>=</mo></munderover></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠩⠱⠱⠣⠱⠱⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_41"]
fn ex_15_41() -> Result<()> {
    // Example 15-41: Subscribed Double Bar and Superscribed Bar
    let expr = r#"<math><munderover><mi>x</mi><mo>=</mo><mo>¯</mo></munderover></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠩⠱⠱⠣⠱⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_42"]
fn ex_15_42() -> Result<()> {
    // Example 15-42: x with Subscribed Triple Bar
    let expr = r#"<math><munder><mi>x</mi><mo>≡</mo></munder></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠩⠱⠱⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_43() -> Result<()> {
    // Example 15-43: Binomial Coefficient [katex]
    let expr = r#"<math><semantics><mrow><mo fence="true">(</mo><mfrac linethickness="0px"><mi>n</mi><mi>k</mi></mfrac>
        <mo fence="true">)</mo></mrow>
        <annotation encoding="application/x-tex">\binom{n}{k}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠝⠩⠅⠾")?;
    return Ok(());
}

#[test]
fn ex_15_44() -> Result<()> {
    // Example 15-44: Binomial Coefficient Containing Subscripts [katex]
    let expr = r#"<math><semantics><mrow><mo fence="true">(</mo>
        <mfrac linethickness="0px"><msub><mi>g</mi><mi>j</mi></msub><msub><mi>a</mi><mi>j</mi></msub></mfrac>
        <mo fence="true">)</mo></mrow>
        <annotation encoding="application/x-tex">\binom{g_j}{a_j}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠛⠰⠚⠐⠩⠁⠰⠚⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_15_45() -> Result<()> {
    // Example 15-45: A with Modified Subscript Expression [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>A</mi><mover accent="true"><mi>x</mi><mo>~</mo></mover></msub></mrow>
        <annotation encoding="application/x-tex">A_{\tilde{x}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠰⠐⠭⠣⠈⠱⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_52"]
fn ex_15_52() -> Result<()> {
    // Example 15-52: Superposed Signs of Shape
    let expr = r#"<math><mo>∡</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠈⠫⠁⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_53"]
fn ex_15_53() -> Result<()> {
    // Example 15-53: "A" with Subscribed Arc Concave Downward
    let expr = r#"<math><munder><mi>A</mi><mo>⌢</mo></munder></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠩⠫⠁⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_54"]
fn ex_15_54() -> Result<()> {
    // Example 15-54: AB with Superscribed Arc Concave Downward
    let expr = r#"<math><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo>⌢</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠣⠫⠁⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_55"]
fn ex_15_55() -> Result<()> {
    // Example 15-55: "A" with Subscribed Arc Concave Upward
    let expr = r#"<math><munder><mi>A</mi><mo>⌣</mo></munder></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠩⠫⠄⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_56"]
fn ex_15_56() -> Result<()> {
    // Example 15-56: AB with Subscribed Arc Concave Upward
    let expr = r#"<math><munder><mrow><mi>A</mi><mi>B</mi></mrow><mo>⌣</mo></munder></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠩⠫⠄⠻")?;
    return Ok(());
}

#[test]
fn ex_15_57() -> Result<()> {
    // Example 15-57: Superscribed Arrow with Right Barb [katex]
    let expr = r#"<math><semantics><mrow>
        <mover accent="true"><mrow><mi>A</mi><mi>B</mi></mrow><mo stretchy="true">→</mo></mover></mrow>
        <annotation encoding="application/x-tex">\overrightarrow{AB}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠣⠫⠕⠻")?;
    return Ok(());
}

#[test]
fn ex_15_58() -> Result<()> {
    // Example 15-58: Superscribed Arrow with Left Barb [katex]
    let expr = r#"<math><semantics><mrow>
        <mover accent="true"><mrow><mi>A</mi><mi>B</mi></mrow><mo stretchy="true">←</mo></mover></mrow>
        <annotation encoding="application/x-tex">\overleftarrow{AB}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠣⠫⠪⠒⠒⠻")?;
    return Ok(());
}

#[test]
fn ex_15_59() -> Result<()> {
    // Example 15-59: Superscribed Arrow Barbed at Both Ends [katex]
    let expr = r#"<math><semantics><mrow>
        <mover accent="true"><mrow><mi>A</mi><mi>B</mi></mrow><mo stretchy="true">↔</mo></mover></mrow>
        <annotation encoding="application/x-tex">\overleftrightarrow{AB}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠣⠫⠪⠒⠒⠕⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_62"]
fn ex_15_62() -> Result<()> {
    // Example 15-62: Superscribed with Hollow Dot at Both Ends
    let expr = r#"<math><mover><mrow><mi>A</mi><mi>B</mi></mrow><mo>⧟</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠠⠁⠠⠃⠣⠫⠨⠡⠒⠒⠨⠡⠻")?;
    return Ok(());
}

#[test]
fn ex_15_66() -> Result<()> {
    // Example 15-66: Arrow Shaft with Superscribed Expression [katex]
    let expr = r#"<math><semantics><mrow><mi>X</mi><mover><mo stretchy="true" minsize="3.0em">→</mo>
        <mpadded width="+0.6em" lspace="0.3em"><mrow><mi>f</mi><mo>∘</mo><mi>g</mi></mrow></mpadded></mover>
        <mi>Y</mi></mrow>
        <annotation encoding="application/x-tex">X\xrightarrow{f\circ g}Y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠭⠀⠐⠫⠒⠒⠕⠣⠋⠨⠡⠛⠻⠀⠠⠽")?;
    return Ok(());
}

#[test]
fn ex_15_67() -> Result<()> {
    // Example 15-67: Horizontal Bar as Contracted Modification [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">.</mi>
        <mover accent="true"><mn>3</mn><mo>ˉ</mo></mover></mrow>
        <annotation encoding="application/x-tex">.\bar{3}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠒⠱")?;
    return Ok(());
}

#[test]
fn ex_15_68() -> Result<()> {
    // Example 15-68: Decimal Number with Superscribed Bar [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">.</mi>
        <mover accent="true"><mn>7128</mn><mo stretchy="true">‾</mo></mover></mrow>
        <annotation encoding="application/x-tex">.\overline{7128}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠐⠶⠂⠆⠦⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_69() -> Result<()> {
    // Example 15-69: Decimal Number with Superscribed Bar [katex]
    let expr = r#"<math><semantics><mrow><mn>3.57</mn>
        <mover accent="true"><mn>29</mn><mo stretchy="true">‾</mo></mover></mrow>
        <annotation encoding="application/x-tex">3.57\overline{29}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠢⠶⠐⠆⠔⠣⠱⠻")?;
    return Ok(());
}

#[test]
fn ex_15_70() -> Result<()> {
    // Example 15-70: x with Superscribed Caret [katex]
    let expr = r#"<math><semantics><mrow><mover accent="true"><mi>x</mi><mo>^</mo></mover></mrow>
        <annotation encoding="application/x-tex">\hat{x}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠣⠸⠣⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_71"]
fn ex_15_71() -> Result<()> {
    // Example 15-71: Equals Sign with Superscribed Caret
    let expr = r#"<math><mo>≙</mo></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠅⠣⠸⠣⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_72"]
fn ex_15_72() -> Result<()> {
    // Example 15-72: x with Subscribed Inverted Caret
    let expr = r#"<math><munder><mi>x</mi><mo>ˇ</mo></munder></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠩⠸⠩⠻")?;
    return Ok(());
}

#[test]
fn ex_15_73() -> Result<()> {
    // Example 15-73: = with Superscribed Left-Pointing Caret [katex]
    let expr = r#"<math><semantics><mrow>
        <mo><mover><mo><mo>=</mo></mo><mo lspace="0em" rspace="0em">&lt;</mo></mover></mo></mrow>
        <annotation encoding="application/x-tex">\overset{&lt;}{=}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠅⠣⠰⠣⠻")?;
    return Ok(());
}

#[test]
fn ex_15_74() -> Result<()> {
    // Example 15-74: = with Superscribed Right Pointing Caret [katex]
    let expr = r#"<math><semantics><mrow>
        <mo><mover><mo><mo>=</mo></mo><mo lspace="0em" rspace="0em">&gt;</mo></mover></mo></mrow>
        <annotation encoding="application/x-tex">\overset{&gt;}{=}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠅⠣⠰⠩⠻")?;
    return Ok(());
}

#[test]
fn ex_15_75() -> Result<()> {
    // Example 15-75: Decimal Number with Superscribed Dot [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">.</mi>
        <mover accent="true"><mn>3</mn><mo>˙</mo></mover></mrow>
        <annotation encoding="application/x-tex">.\dot{3}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠐⠒⠣⠡⠻")?;
    return Ok(());
}

#[test]
fn ex_15_76() -> Result<()> {
    // Example 15-76: Superscribed Dot Over Each Digit [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">.</mi>
        <mover accent="true"><mn>1</mn><mo>˙</mo></mover><mover accent="true"><mn>3</mn><mo>˙</mo></mover>
        <mover accent="true"><mn>5</mn><mo>˙</mo></mover></mrow>
        <annotation encoding="application/x-tex">.\dot{1}\dot{3}\dot{5}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠐⠂⠒⠢⠣⠡⠻")?;
    return Ok(());
}

#[test]
fn ex_15_77() -> Result<()> {
    // Example 15-77: Superscribed Dot Over One Digit [katex]
    let expr = r#"<math><semantics><mrow><mn>.13</mn><mover accent="true"><mn>5</mn><mo>˙</mo></mover></mrow>
        <annotation encoding="application/x-tex">.13\dot{5}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠂⠒⠐⠢⠣⠡⠻")?;
    return Ok(());
}

#[test]
fn ex_15_78() -> Result<()> {
    // Example 15-78: Superscribed Dot Over the 3 and 6 [katex]
    let expr = r#"<math><semantics><mrow><mn>.1</mn><mover accent="true"><mn>3</mn><mo>˙</mo></mover><mn>5</mn>
        <mover accent="true"><mn>6</mn><mo>˙</mo></mover></mrow>
        <annotation encoding="application/x-tex">.1\dot{3}5\dot{6}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠂⠐⠒⠣⠡⠻⠢⠐⠖⠣⠡⠻")?;
    return Ok(());
}

#[test]
fn ex_15_79() -> Result<()> {
    // Example 15-79: x with Two Superscribed Dots [katex]
    let expr = r#"<math><semantics><mrow><mover accent="true"><mi>x</mi><mo>¨</mo></mover></mrow>
        <annotation encoding="application/x-tex">\ddot{x}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠣⠡⠡⠻")?;
    return Ok(());
}

#[test]
fn ex_15_80() -> Result<()> {
    // Example 15-80: x with Three Superscribed Dots [katex]
    let expr = r#"<math><semantics><mrow>
        <mi><mover><mo><mi>x</mi></mo><mpadded voffset="-0.1ex"><mstyle scriptlevel="0" displaystyle="false"><mstyle mathsize="1em"><mtext>...</mtext></mstyle></mstyle></mpadded></mover></mi>
        </mrow><annotation encoding="application/x-tex">\dddot{x}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠣⠡⠡⠡⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_81"]
fn ex_15_81() -> Result<()> {
    // Example 15-81: x with Two Subscribed Dots
    let expr = r#"<math><munder><mi>x</mi><mo>¨</mo></munder></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠩⠡⠡⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_82"]
fn ex_15_82() -> Result<()> {
    // Example 15-82: Equals Sign with Superscribed Hollow Dot
    let expr = r#"<math><mo>≗</mo></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠅⠣⠨⠡⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_83"]
fn ex_15_83() -> Result<()> {
    // Example 15-83: Equals Sign with Superscribed Question Mark
    let expr = r#"<math><mo>≟</mo></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠅⠣⠸⠦⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_15_84"]
fn ex_15_84() -> Result<()> {
    // Example 15-84: Equals Sign with Subscribed Question Mark
    let expr = r#"<math><munder><mo>=</mo><mo>?</mo></munder></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠅⠩⠸⠦⠻")?;
    return Ok(());
}

#[test]
fn ex_16_1() -> Result<()> {
    // Example 16-1: Square Root [katex]
    let expr = r#"<math><semantics><mrow><msqrt><mn>2</mn></msqrt></mrow>
        <annotation encoding="application/x-tex">\sqrt{2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠜⠆⠻")?;
    return Ok(());
}

#[test]
fn ex_16_2() -> Result<()> {
    // Example 16-2: Square Root [katex]
    let expr = r#"<math><semantics><mrow><msqrt><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow></msqrt></mrow>
        <annotation encoding="application/x-tex">\sqrt{x+y}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠜⠭⠬⠽⠻")?;
    return Ok(());
}

#[test]
fn ex_16_3() -> Result<()> {
    // Example 16-3: Square Root [katex]
    let expr = r#"<math><semantics><mrow>
        <msqrt><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>1</mn></mrow></msqrt></mrow>
        <annotation encoding="application/x-tex">\sqrt{x^2+1}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠜⠭⠘⠆⠐⠬⠂⠻")?;
    return Ok(());
}

#[test]
fn ex_16_5() -> Result<()> {
    // Example 16-5: Square Root of a Fraction [katex]
    let expr = r#"<math><semantics><mrow><msqrt><mfrac><mi>x</mi><mi>y</mi></mfrac></msqrt></mrow>
        <annotation encoding="application/x-tex">\sqrt{\frac{x}{y}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠜⠹⠭⠌⠽⠼⠻")?;
    return Ok(());
}

#[test]
fn ex_16_6() -> Result<()> {
    // Example 16-6: Square Root [katex]
    let expr = r#"<math><semantics><mrow><mn>3</mn><msqrt><mi>a</mi></msqrt></mrow>
        <annotation encoding="application/x-tex">3\sqrt{a}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠜⠁⠻")?;
    return Ok(());
}

#[test]
fn ex_16_7() -> Result<()> {
    // Example 16-7: Square Root Cubed [katex]
    let expr = r#"<math><semantics><mrow><msup><msqrt><mi>x</mi></msqrt><mn>3</mn></msup></mrow>
        <annotation encoding="application/x-tex">\sqrt{x}^3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠜⠭⠻⠘⠒")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_16_8"]
fn ex_16_8() -> Result<()> {
    // Example 16-8: Square Root Without a Vinculum
    let expr = r#"<math><mo>√</mo></math>"#;
    test_braille("Nemeth", expr, "⠜")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_16_9"]
fn ex_16_9() -> Result<()> {
    // Example 16-9: Square Root Without a Vinculum
    let expr = r#"<math><mo>√</mo><mo>(</mo><mi>x</mi><mo>+</mo><mi>y</mi><mo>)</mo></math>"#;
    test_braille("Nemeth", expr, "⠜⠷⠭⠬⠽⠾")?;
    return Ok(());
}

#[test]
fn ex_16_10() -> Result<()> {
    // Example 16-10: Index of Radical [katex]
    let expr = r#"<math><semantics><mrow><mroot><mn>2</mn><mn>3</mn></mroot></mrow>
        <annotation encoding="application/x-tex">\sqrt[3]{2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠣⠒⠜⠆⠻")?;
    return Ok(());
}

#[test]
fn ex_16_11() -> Result<()> {
    // Example 16-11: Index of Radical [katex]
    let expr = r#"<math><semantics><mrow><mn>3</mn>
        <mroot><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mn>3</mn></mroot></mrow>
        <annotation encoding="application/x-tex">3\sqrt[3]{x+y}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠣⠒⠜⠭⠬⠽⠻")?;
    return Ok(());
}

#[test]
fn ex_16_12() -> Result<()> {
    // Example 16-12: Index of Radical [katex]
    let expr = r#"<math><semantics><mrow><mroot><mi>a</mi><mi>n</mi></mroot></mrow>
        <annotation encoding="application/x-tex">\sqrt[n]{a}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠣⠝⠜⠁⠻")?;
    return Ok(());
}

#[test]
fn ex_16_13() -> Result<()> {
    // Example 16-13: Index of Radical [katex]
    let expr = r#"<math><semantics><mrow>
        <mroot><mrow><mi>p</mi><mo>+</mo><mi>q</mi></mrow><mrow><mi>m</mi><mo>+</mo><mi>n</mi></mrow></mroot></mrow>
        <annotation encoding="application/x-tex">\sqrt[m+n]{p+q}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠣⠍⠬⠝⠜⠏⠬⠟⠻")?;
    return Ok(());
}

#[test]
fn ex_16_14() -> Result<()> {
    // Example 16-14: Nested Square Root [katex]
    let expr = r#"<math><semantics><mrow><msqrt><mrow><mi>x</mi><mo>+</mo>
        <msqrt><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow></msqrt><mo>+</mo><mi>z</mi></mrow></msqrt></mrow>
        <annotation encoding="application/x-tex">\sqrt{x+\sqrt{x+y}+z}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠜⠭⠬⠨⠜⠭⠬⠽⠨⠻⠬⠵⠻")?;
    return Ok(());
}

#[test]
fn ex_16_15() -> Result<()> {
    // Example 16-15: Nested Cube Root [katex]
    let expr = r#"<math><semantics><mrow><mroot><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo>
        <mroot><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></mrow>
        <mn>3</mn></mroot><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></mrow><mn>3</mn></mroot></mrow>
        <annotation encoding="application/x-tex">\sqrt[3]{x^2+\sqrt[3]{x^2+y^2}+y^2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠣⠒⠜⠭⠘⠆⠐⠬⠨⠣⠒⠜⠭⠘⠆⠐⠬⠽⠘⠆⠐⠨⠻⠬⠽⠘⠆⠐⠻")?;
    return Ok(());
}

#[test]
fn ex_16_16() -> Result<()> {
    // Example 16-16: Nested Radicals [katex]
    let expr = r#"<math><semantics><mrow><msqrt><mroot><mi>x</mi><mn>3</mn></mroot></msqrt><mo>=</mo>
        <mroot><msqrt><mi>x</mi></msqrt><mn>3</mn></mroot></mrow>
        <annotation encoding="application/x-tex">\sqrt{\sqrt[3]{x}}=\sqrt[3]{\sqrt{x}}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠜⠨⠣⠒⠜⠭⠨⠻⠻⠀⠨⠅⠀⠣⠒⠜⠨⠜⠭⠨⠻⠻")?;
    return Ok(());
}

#[test]
fn ex_16_17() -> Result<()> {
    // Example 16-17: Nested Square Roots [katex]
    let expr = r#"<math><semantics><mrow><msqrt><mrow><mi>x</mi><mo>+</mo>
        <msqrt><mrow><mi>y</mi><mo>+</mo><msqrt><mi>z</mi></msqrt></mrow></msqrt></mrow></msqrt></mrow>
        <annotation encoding="application/x-tex">\sqrt{x+\sqrt{y+\sqrt{z}}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠜⠭⠬⠨⠜⠽⠬⠨⠨⠜⠵⠨⠨⠻⠨⠻⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_1"]
fn ex_17_1() -> Result<()> {
    // Example 17-1: Rectangle Shape
    let expr = r#"<math><mi>▭</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠗")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_2"]
fn ex_17_2() -> Result<()> {
    // Example 17-2: Circle Shape
    let expr = r#"<math><mi>○</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠉")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_3"]
fn ex_17_3() -> Result<()> {
    // Example 17-3: Square Shape
    let expr = r#"<math><mi>□</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠲")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_4"]
fn ex_17_4() -> Result<()> {
    // Example 17-4: Hexagon Shape
    let expr = r#"<math><mi>⬡</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠖")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_5"]
fn ex_17_5() -> Result<()> {
    // Example 17-5: Angle Shape
    let expr = r#"<math><mi>∠</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠪")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_6"]
fn ex_17_6() -> Result<()> {
    // Example 17-6: Right-Pointing Arrow Shape
    let expr = r#"<math><mo>→</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠕")?;
    return Ok(());
}

#[test]
fn ex_17_7() -> Result<()> {
    // Example 17-7: Square Shape in Superscript Position [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mi mathvariant="normal">□</mi></msup></mrow>
        <annotation encoding="application/x-tex">x^{\square}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠫⠲")?;
    return Ok(());
}

#[test]
fn ex_17_8() -> Result<()> {
    // Example 17-8: Angle Shapes [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∠</mi><mi>A</mi><mi>B</mi><mi>C</mi><mo>≅</mo>
        <mi mathvariant="normal">∠</mi><mi>D</mi><mi>E</mi><mi>F</mi></mrow>
        <annotation encoding="application/x-tex">\angle ABC\cong\angle DEF</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠠⠁⠠⠃⠠⠉⠀⠈⠱⠨⠅⠀⠫⠪⠀⠠⠙⠠⠑⠠⠋")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_9"]
fn ex_17_9() -> Result<()> {
    // Example 17-9: Filled-In Ellipse Shape
    let expr = r#"<math><mi>⬬</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠸⠑")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_13"]
fn ex_17_13() -> Result<()> {
    // Example 17-13: Filled-In Regular Octagon
    let expr = r#"<math><mi>⯃</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠸⠦")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_17"]
fn ex_17_17() -> Result<()> {
    // Example 17-17: Circle with Interior Letter A
    let expr = r#"<math><mi>Ⓐ</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠉⠸⠫⠠⠁⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_18"]
fn ex_17_18() -> Result<()> {
    // Example 17-18: Circle with Interior Plus Sign
    let expr = r#"<math><mo>⊕</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠉⠸⠫⠬⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_20"]
fn ex_17_20() -> Result<()> {
    // Example 17-20: Angle with Interior Degree Measure
    let expr = r#"<math><menclose notation="phasorangle"><mn>30</mn><mo>°</mo></menclose></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠸⠫⠼⠒⠴⠘⠨⠡⠐⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_22"]
fn ex_17_22() -> Result<()> {
    // Example 17-22: Circle Containing Down and Up Pointing Arrows
    let expr = r#"<math><menclose notation="circle"><mo>⇵</mo></menclose></math>"#;
    test_braille("Nemeth", expr, "⠫⠉⠸⠫⠫⠩⠒⠒⠕⠐⠫⠣⠒⠒⠕⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_23"]
fn ex_17_23() -> Result<()> {
    // Example 17-23: Circle Containing Right Arrow Above Left Arrow
    let expr = r#"<math><menclose notation="circle"><mo>⇄</mo></menclose></math>"#;
    test_braille("Nemeth", expr, "⠫⠉⠸⠫⠫⠒⠒⠕⠫⠪⠒⠒⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_33"]
fn ex_17_33() -> Result<()> {
    // Example 17-33: Circle with Superposed Vertical Bar
    let expr = r#"<math><mi>⌽</mi></math>"#;
    test_braille("Nemeth", expr, "⠳⠈⠫⠉⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_34"]
fn ex_17_34() -> Result<()> {
    // Example 17-34: Circle with Interior Modification
    let expr = r#"<math><mi>⦶</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠉⠸⠫⠳⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_35"]
fn ex_17_35() -> Result<()> {
    // Example 17-35: Plural Triangle Shape
    let expr = r#"<math><mi>⧌</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠎")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_38"]
fn ex_17_38() -> Result<()> {
    // Example 17-38: Circle Shape with Identifier
    let expr = r#"<math><mi>○</mi><mi>R</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠉⠀⠠⠗")?;
    return Ok(());
}

#[test]
fn ex_17_39() -> Result<()> {
    // Example 17-39: Triangle and Angle Shapes with Identifiers [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">△</mi><mi>A</mi><mi>B</mi><mi>C</mi>
        <mo separator="true">,</mo><mi>m</mi><mi mathvariant="normal">∠</mi><mi>A</mi><mo>=</mo>
        <msup><mn>90</mn><mo>∘</mo></msup></mrow>
        <annotation encoding="application/x-tex">\triangle ABC, m\angle A=90^\circ</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠀⠠⠁⠠⠃⠠⠉⠠⠀⠍⠫⠪⠀⠠⠁⠀⠨⠅⠀⠼⠔⠴⠘⠨⠡")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_40"]
fn ex_17_40() -> Result<()> {
    // Example 17-40: Plural Triangle Shape with Identifier
    let expr = r#"<math><mi>⧌</mi><mi>U</mi><mi>V</mi><mi>W</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠞⠎⠀⠠⠥⠠⠧⠠⠺")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_41"]
fn ex_17_41() -> Result<()> {
    // Example 17-41: Right Angle Shape with Identifier
    let expr = r#"<math><mi>∟</mi><mi>A</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠨⠗⠻⠀⠠⠁")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_42"]
fn ex_17_42() -> Result<()> {
    // Example 17-42: Angle Shape with Interior Arrow
    let expr = r#"<math><menclose notation="phasorangle"><mo>⟲</mo></menclose><mtext>&#xA0;</mtext><mi>A</mi><mi>B</mi>
        <mi>C</mi></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠸⠫⠫⠢⠔⠕⠻⠀⠠⠁⠠⠃⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_17_43() -> Result<()> {
    // Example 17-43: Angle Shapes with Identifiers [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∠</mi><mi>x</mi><mo>+</mo>
        <mi mathvariant="normal">∠</mi><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">\angle x+\angle y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠭⠬⠫⠪⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_17_44() -> Result<()> {
    // Example 17-44: Angle Shapes with Identifiers [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∠</mi><mn>1</mn><mo>+</mo><mn>2</mn>
        <mi mathvariant="normal">∠</mi><mn>3</mn></mrow>
        <annotation encoding="application/x-tex">\angle 1+2\angle 3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠼⠂⠬⠆⠫⠪⠀⠼⠒")?;
    return Ok(());
}

#[test]
fn ex_17_45() -> Result<()> {
    // Example 17-45: Angle Shapes with Identifiers [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mrow><mi mathvariant="normal">△</mi><mi>A</mi><mi>B</mi>
        <mi>C</mi></mrow><mrow><mi mathvariant="normal">△</mi><mi>E</mi><mi>F</mi><mi>G</mi></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{\triangle ABC}{\triangle EFG}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠫⠞⠀⠠⠁⠠⠃⠠⠉⠌⠫⠞⠀⠠⠑⠠⠋⠠⠛⠼")?;
    return Ok(());
}

#[test]
fn ex_17_46() -> Result<()> {
    // Example 17-46: Angle Shape with Identifier [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∠</mi><mi>A</mi><mi>B</mi><mi>C</mi><mo>=</mo>
        <msup><mn>45</mn><mo>∘</mo></msup></mrow>
        <annotation encoding="application/x-tex">\angle ABC=45^\circ</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠠⠁⠠⠃⠠⠉⠀⠨⠅⠀⠼⠲⠢⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_17_47() -> Result<()> {
    // Example 17-47: Angle Shapes with Identifiers [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∠</mi><msup><mn>90</mn><mo>∘</mo></msup><mo>+</mo>
        <mi mathvariant="normal">∠</mi><msup><mn>120</mn><mo>∘</mo></msup></mrow>
        <annotation encoding="application/x-tex">\angle 90^\circ+\angle 120^\circ</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠼⠔⠴⠘⠨⠡⠐⠬⠫⠪⠀⠼⠂⠆⠴⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_17_48() -> Result<()> {
    // Example 17-48: Square Shape Represents Omitted Number [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">□</mi><mi mathvariant="normal">%</mi></mrow>
        <annotation encoding="application/x-tex">\square\%</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠲⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_17_49() -> Result<()> {
    // Example 17-49: Triangle Shape Represents Omitted Number [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">$</mi><mi mathvariant="normal">△</mi></mrow>
        <annotation encoding="application/x-tex">\$\triangle</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠫⠞")?;
    return Ok(());
}

#[test]
fn ex_17_50() -> Result<()> {
    // Example 17-50: Triangle Shape Represents Omitted Number [katex]
    let expr = r#"<math><semantics><mrow><mn>6</mn><mfrac><mn>4</mn><mn>12</mn></mfrac><mo>=</mo><mn>6</mn>
        <mfrac><mi mathvariant="normal">△</mi><mn>3</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">6\frac{4}{12}=6\frac{\triangle}{3}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠸⠹⠲⠌⠂⠆⠸⠼⠀⠨⠅⠀⠼⠖⠸⠹⠫⠞⠌⠒⠸⠼")?;
    return Ok(());
}

#[test]
fn ex_17_51() -> Result<()> {
    // Example 17-51: Diamond Shape Represents Omitted Word [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mtext> day</mtext><mo>=</mo><mn>24</mn><mtext> </mtext>
        <mi mathvariant="normal">◊</mi></mrow>
        <annotation encoding="application/x-tex">1\text{ day}=24\ \lozenge</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠀⠙⠁⠽⠀⠨⠅⠀⠼⠆⠲⠀⠫⠙")?;
    return Ok(());
}

#[test]
fn ex_17_53() -> Result<()> {
    // Example 17-53: Triangle Represents Omitted Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><mo>+</mo><mn>4</mn><mtext> </mtext><mi mathvariant="normal">△</mi>
        <mtext> </mtext><mn>7</mn></mrow>
        <annotation encoding="application/x-tex">2+4\ \triangle\ 7</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠬⠲⠀⠫⠞⠀⠼⠶")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_17_54"]
fn ex_17_54() -> Result<()> {
    // Example 17-54: Inverted Triangle Shape as a Sign of Omission
    let expr = r#"<math><mn>2</mn><mo>+</mo><mn>3</mn><mo>=</mo><mi>▽</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠬⠒⠀⠨⠅⠀⠨⠫")?;
    return Ok(());
}

#[test]
fn ex_17_55() -> Result<()> {
    // Example 17-55: Arrow is a Sign of Comparison [katex]
    let expr = r#"<math><semantics><mrow><mi>f</mi><mo>→</mo><mi>g</mi></mrow>
        <annotation encoding="application/x-tex">f\to g</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠋⠀⠫⠕⠀⠛")?;
    return Ok(());
}

#[test]
fn ex_17_56() -> Result<()> {
    // Example 17-56: Arrow is a Sign of Comparison [katex]
    let expr = r#"<math><semantics><mrow><munder><mrow><mi>lim</mi><mo>⁡</mo></mrow><mrow><mi>x</mi><mo>→</mo>
        <mi mathvariant="normal">∞</mi></mrow></munder><mi>f</mi><mo stretchy="false">(</mo><mi>x</mi>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">\lim\limits_{x\to\infty} f(x)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠇⠊⠍⠩⠭⠀⠫⠕⠀⠠⠿⠻⠀⠋⠷⠭⠾")?;
    return Ok(());
}

#[test]
fn ex_17_57() -> Result<()> {
    // Example 17-57: Perpendicular Shape is a Sign of Comparison [katex]
    let expr = r#"<math><semantics><mrow><mi>A</mi><mi>B</mi><mo>⊥</mo><mi>C</mi><mi>D</mi></mrow>
        <annotation encoding="application/x-tex">AB\perp CD</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠠⠃⠀⠫⠏⠀⠠⠉⠠⠙")?;
    return Ok(());
}

#[test]
fn ex_17_58() -> Result<()> {
    // Example 17-58: Parallel Negation is a Sign of Comparison [katex]
    let expr = r#"<math><semantics><mrow><mi>A</mi><mi>B</mi><mo>∦</mo><mi>C</mi><mi>D</mi></mrow>
        <annotation encoding="application/x-tex">AB\nparallel CD</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠠⠃⠀⠌⠫⠇⠀⠠⠉⠠⠙")?;
    return Ok(());
}

#[test]
fn ex_17_59() -> Result<()> {
    // Example 17-59: Circle with Plus Sign as Omitted Operation Sign [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>⊕</mo><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">x\oplus y</annotation></semantics></math>"#;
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
    // Example 17-62: Diamond Shape and Subscript Indicator [katex]
    let expr = r#"<math><semantics><mrow><msub><mn>1101</mn><mi mathvariant="normal">◊</mi></msub><mo>+</mo>
        <msub><mn>1000</mn><mi mathvariant="normal">◊</mi></msub></mrow>
        <annotation encoding="application/x-tex">1101_\lozenge+1000_\lozenge</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠂⠴⠂⠰⠫⠙⠐⠬⠂⠴⠴⠴⠰⠫⠙")?;
    return Ok(());
}

#[test]
fn ex_18_1() -> Result<()> {
    // Example 18-1: Function Name [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">sine</mi><mo>⁡</mo><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">\operatorname{sine} x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠑⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_18_4() -> Result<()> {
    // Example 18-4: Modified Upper Limit Function [katex]
    let expr = r#"<math><semantics><mrow><mstyle scriptlevel="0" displaystyle="true"><munder><mrow>
        <mi mathvariant="normal"><mover accent="true"><mrow><mi mathvariant="normal">l</mi><mi mathvariant="normal">i</mi><mi mathvariant="normal">m</mi></mrow><mo stretchy="true">‾</mo></mover></mi>
        <mo>⁡</mo></mrow><mrow><mi>n</mi><mo>→</mo><mi mathvariant="normal">∞</mi></mrow></munder>
        <msub><mi>f</mi><mi>n</mi></msub><mo stretchy="false">(</mo><mi>x</mi>
        <mo stretchy="false">)</mo></mstyle></mrow>
        <annotation encoding="application/x-tex">\displaystyle\varlimsup_{n\to\infty} f_n(x)</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠐⠣⠇⠊⠍⠩⠝⠀⠫⠕⠀⠠⠿⠻⠀⠋⠰⠝⠐⠷⠭⠾")?;
    return Ok(());
}

#[test]
fn ex_18_5() -> Result<()> {
    // Example 18-5: Modified Lower Limit Function [katex]
    let expr = r#"<math><semantics><mrow><mstyle scriptlevel="0" displaystyle="true"><munder><mrow>
        <mi mathvariant="normal"><munder accentunder="true"><mrow><mi mathvariant="normal">l</mi><mi mathvariant="normal">i</mi><mi mathvariant="normal">m</mi></mrow><mo stretchy="true">‾</mo></munder></mi>
        <mo>⁡</mo></mrow><mrow><mi>n</mi><mo>→</mo><mi mathvariant="normal">∞</mi></mrow></munder>
        <msub><mi>f</mi><mi>n</mi></msub><mo stretchy="false">(</mo><mi>x</mi>
        <mo stretchy="false">)</mo></mstyle></mrow>
        <annotation encoding="application/x-tex">\displaystyle\varliminf_{n\to\infty} f_n(x)</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠐⠩⠇⠊⠍⠩⠝⠀⠫⠕⠀⠠⠿⠻⠀⠋⠰⠝⠐⠷⠭⠾")?;
    return Ok(());
}

#[test]
fn ex_18_7() -> Result<()> {
    // Example 18-7: Space After an Abbreviated Function Name [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">arc</mi><mo>⁡</mo><mi>A</mi><mi>O</mi>
        <mi>B</mi></mrow>
        <annotation encoding="application/x-tex">\operatorname{arc} AOB</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠗⠉⠀⠠⠁⠠⠕⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_18_10() -> Result<()> {
    // Example 18-10: Abbreviated Function with Subscript [katex]
    let expr = r#"<math><semantics><mrow><msub><mrow><mi>log</mi><mo>⁡</mo></mrow><mi>a</mi></msub><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">\log_a x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠇⠕⠛⠰⠁⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_18_12() -> Result<()> {
    // Example 18-12: Consecutive Unspaced Function Names [katex]
    let expr = r#"<math><semantics><mrow><mi>arcsin</mi><mo>⁡</mo><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">\arcsin x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠗⠉⠎⠊⠝⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_18_13() -> Result<()> {
    // Example 18-13: Consecutive Spaced Function Names [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">arc</mi><mo>⁡</mo><mtext> </mtext><mi>sin</mi>
        <mo>⁡</mo><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">\operatorname{arc}\ \sin x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠗⠉⠀⠎⠊⠝⠀⠭")?;
    return Ok(());
}

#[test]
fn ex_18_14() -> Result<()> {
    // Example 18-14: Function Name Followed by a Math Expression [katex]
    let expr = r#"<math><semantics><mrow><mi>sin</mi><mo>⁡</mo><mi>x</mi><mo>+</mo><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">\sin x+y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠭⠬⠽")?;
    return Ok(());
}

#[test]
fn ex_18_15() -> Result<()> {
    // Example 18-15: Function Name Followed by a Fraction [katex]
    let expr = r#"<math><semantics><mrow><mi>sin</mi><mo>⁡</mo><mi>π</mi><mi mathvariant="normal">/</mi>
        <mn>3</mn></mrow><annotation encoding="application/x-tex">\sin\pi/3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠨⠏⠸⠌⠒")?;
    return Ok(());
}

#[test]
fn ex_18_16() -> Result<()> {
    // Example 18-16: Function Name Following a Number [katex]
    let expr = r#"<math><semantics><mrow><mi>sin</mi><mo>⁡</mo><msup><mn>30</mn><mo>∘</mo></msup><mi>cos</mi><mo>⁡</mo>
        <msup><mn>45</mn><mo>∘</mo></msup><mo>+</mo><mi>cos</mi><mo>⁡</mo><msup><mn>30</mn><mo>∘</mo></msup><mi>sin</mi>
        <mo>⁡</mo><msup><mn>45</mn><mo>∘</mo></msup></mrow>
        <annotation encoding="application/x-tex">\sin 30^\circ\cos 45^\circ+\cos 30^\circ\sin 45^\circ</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠼⠒⠴⠘⠨⠡⠐⠉⠕⠎⠀⠼⠲⠢⠘⠨⠡⠐⠬⠉⠕⠎⠀⠼⠒⠴⠘⠨⠡⠐⠎⠊⠝⠀⠼⠲⠢⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_18_17() -> Result<()> {
    // Example 18-17: Function Name Following a Number [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><mi>sin</mi><mo>⁡</mo><mi>x</mi><mo>+</mo><mn>3</mn><mi>cos</mi>
        <mo>⁡</mo><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">2\sin x+3\cos y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠎⠊⠝⠀⠭⠬⠒⠉⠕⠎⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_18_18() -> Result<()> {
    // Example 18-18: Function Name Following a Letter [katex]
    let expr = r#"<math><semantics><mrow><mi>sin</mi><mo>⁡</mo><mi>a</mi><mi>cos</mi><mo>⁡</mo><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">\sin a\cos y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠁⠉⠕⠎⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_18_19() -> Result<()> {
    // Example 18-19: Abbreviated Function Following a Minus Sign [katex]
    let expr = r#"<math><semantics><mrow><msqrt><mrow><mn>1</mn><mo>−</mo>
        <msup><mrow><mi>cos</mi><mo>⁡</mo></mrow><mn>2</mn></msup><mi>x</mi></mrow></msqrt></mrow>
        <annotation encoding="application/x-tex">\sqrt{1-\cos^2 x}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠜⠂⠤⠉⠕⠎⠘⠆⠀⠭⠻")?;
    return Ok(());
}

#[test]
fn ex_18_20() -> Result<()> {
    // Example 18-20: Function Name Following an Operation Sign [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mi mathvariant="normal">/</mi><mi>cos</mi><mo>⁡</mo><mo>−</mo>
        <mi>cos</mi><mo>⁡</mo><mo>=</mo><mi>tan</mi><mo>⁡</mo><mo>⋅</mo><mi>sin</mi><mo>⁡</mo></mrow>
        <annotation encoding="application/x-tex">1/\cos-\cos=\tan\cdot\sin</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠉⠕⠎⠀⠤⠉⠕⠎⠀⠨⠅⠀⠞⠁⠝⠀⠡⠎⠊⠝")?;
    return Ok(());
}

#[test]
#[ignore = "KaTeX generates an mfrac with three children (an invisible function apply after \"cos\")"]
fn ex_18_21() -> Result<()> {
    // Example 18-21: Function Name and Fraction or Operation Sign [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>1</mn><mi>cos</mi><mo>⁡</mo></mfrac><mo>−</mo><mi>cos</mi><mo>⁡</mo>
        <mo>=</mo><mi>tan</mi><mo>⁡</mo><mo>⋅</mo><mi>sin</mi><mo>⁡</mo></mrow>
        <annotation encoding="application/x-tex">\frac{1}{\cos}-\cos=\tan\cdot\sin</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠉⠕⠎⠼⠤⠉⠕⠎⠀⠨⠅⠀⠞⠁⠝⠀⠡⠎⠊⠝")?;
    return Ok(());
}

#[test]
fn ex_18_22_2() -> Result<()> {
    // Example 18-22: Punctuation with Abbreviated Function Names (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">Arc</mi><mo>⁡</mo><mi>A</mi><mi>C</mi>
        <mi>B</mi></mrow>
        <annotation encoding="application/x-tex">\operatorname{Arc} ACB</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠗⠉⠀⠠⠁⠠⠉⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_19_1() -> Result<()> {
    // Example 19-1: Technical Material Enclosed in Grouping Symbols [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mtext>s.a.s.</mtext><mo>=</mo><mtext>s.a.s.</mtext>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(\text{s.a.s.}=\text{s.a.s.})</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠎⠲⠁⠲⠎⠲⠀⠨⠅⠀⠎⠲⠁⠲⠎⠲⠾")?;
    return Ok(());
}

#[test]
fn ex_19_3() -> Result<()> {
    // Example 19-3: Braces Indicating Set Notation [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">{</mo><mtext>Mary</mtext><mo separator="true">,</mo>
        <mtext>Sally</mtext><mo separator="true">,</mo><mtext>Jean</mtext><mo stretchy="false">}</mo></mrow>
        <annotation encoding="application/x-tex">\{\text{Mary}, \text{Sally}, \text{Jean}\}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠠⠍⠁⠗⠽⠂⠀⠠⠎⠁⠇⠇⠽⠂⠀⠠⠚⠑⠁⠝⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_19_4() -> Result<()> {
    // Example 19-4: Superscript Following Grouping Symbol [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mtext>seven</mtext>
        <msup><mo stretchy="false">)</mo><mn>2</mn></msup><mo>+</mo><mn>1</mn></mrow>
        <annotation encoding="application/x-tex">(\text{seven})^2+1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠎⠑⠧⠑⠝⠾⠘⠆⠐⠬⠂")?;
    return Ok(());
}

#[test]
fn ex_19_5() -> Result<()> {
    // Example 19-5: Series of Unspaced Letters [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>x</mi><mi>y</mi><mtext>-plane</mtext>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(xy\text{-plane})</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠽⠤⠏⠇⠁⠝⠑⠾")?;
    return Ok(());
}

#[test]
fn ex_19_6() -> Result<()> {
    // Example 19-6: Mathematical Equation Using Grouping Symbols [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mtext>rate</mtext><mo stretchy="false">)</mo>
        <mo>×</mo><mo stretchy="false">(</mo><mtext>time</mtext><mo stretchy="false">)</mo><mo>=</mo>
        <mo stretchy="false">(</mo><mtext>distance</mtext><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(\text{rate})\times(\text{time})=(\text{distance})</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠗⠁⠞⠑⠾⠈⠡⠷⠞⠊⠍⠑⠾⠀⠨⠅⠀⠷⠙⠊⠎⠞⠁⠝⠉⠑⠾")?;
    return Ok(());
}

#[test]
fn ex_19_7() -> Result<()> {
    // Example 19-7: Mathematical Equation Using Grouping Symbols [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mtext>divisor</mtext><mo stretchy="false">)</mo>
        <mo stretchy="false">(</mo><mtext>partial quotient</mtext><mo stretchy="false">)</mo><mo>+</mo>
        <mo stretchy="false">(</mo><mtext>remainder</mtext><mo stretchy="false">)</mo><mo>=</mo>
        <mo stretchy="false">(</mo><mtext>dividend</mtext><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(\text{divisor})(\text{partial quotient})+(\text{remainder})=(\text{dividend})</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠙⠊⠧⠊⠎⠕⠗⠾⠷⠏⠁⠗⠞⠊⠁⠇⠀⠟⠥⠕⠞⠊⠑⠝⠞⠾⠬⠷⠗⠑⠍⠁⠊⠝⠙⠑⠗⠾⠀⠨⠅⠀⠷⠙⠊⠧⠊⠙⠑⠝⠙⠾")?;
    return Ok(());
}

#[test]
fn ex_19_8() -> Result<()> {
    // Example 19-8: Subtraction of Roman Numerals [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mrow><mi mathvariant="normal">I</mi>
        <mi mathvariant="normal">X</mi></mrow><mo>−</mo><mrow><mi mathvariant="normal">V</mi>
        <mi mathvariant="normal">I</mi></mrow><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(\mathrm{IX}-\mathrm{VI})</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠠⠠⠊⠭⠤⠠⠠⠧⠊⠾")?;
    return Ok(());
}

#[test]
fn ex_19_9() -> Result<()> {
    // Example 19-9: Technical Material Within Grouping Symbols [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo>
        <msup><mi>y</mi><mn>2</mn></msup><mo stretchy="false">)</mo><mo stretchy="false">(</mo><mi>x</mi><mo>−</mo>
        <mi>y</mi><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(x^2+y^2)(x-y)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠘⠆⠐⠬⠽⠘⠆⠐⠾⠷⠭⠤⠽⠾")?;
    return Ok(());
}

#[test]
fn ex_19_10() -> Result<()> {
    // Example 19-10: Parentheses and Square Brackets [katex]
    let expr = r#"<math><semantics><mrow><mn>4</mn><mo>−</mo><mn>3</mn><mo stretchy="false">[</mo><mn>4</mn><mo>−</mo>
        <mn>2</mn><mo stretchy="false">(</mo><mn>6</mn><mo>−</mo><mn>3</mn><mo stretchy="false">)</mo>
        <mo stretchy="false">]</mo><mo>÷</mo><mn>3</mn></mrow>
        <annotation encoding="application/x-tex">4-3[4-2(6-3)]\div 3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠤⠒⠈⠷⠲⠤⠆⠷⠖⠤⠒⠾⠈⠾⠨⠌⠒")?;
    return Ok(());
}

#[test]
fn ex_19_11() -> Result<()> {
    // Example 19-11: Enclosed List in Angle Brackets [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">⟨</mo><mi>a</mi><mo separator="true">,</mo><mi>b</mi>
        <mo stretchy="false">⟩</mo></mrow>
        <annotation encoding="application/x-tex">\langle a, b\rangle</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠨⠷⠁⠠⠀⠃⠨⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_19_12() -> Result<()> {
    // Example 19-12: Left Square Bracket, Right Parenthesis [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">[</mo><mi>a</mi><mo separator="true">,</mo><mo>+</mo>
        <mi mathvariant="normal">∞</mi><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">[a, +\infty)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠷⠁⠠⠀⠬⠠⠿⠾")?;
    return Ok(());
}

#[test]
fn ex_19_13() -> Result<()> {
    // Example 19-13: Closing Bracket with Subscript and Superscript [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>15</mn><mn>4</mn></mfrac><mi>sin</mi><mo>⁡</mo><mn>2</mn><mi>θ</mi>
        <msubsup><mo fence="false" stretchy="true" minsize="1.8em" maxsize="1.8em">]</mo><mn>0</mn>
        <mi>π</mi></msubsup></mrow>
        <annotation encoding="application/x-tex">\frac{15}{4}\sin 2\theta\Big]_0^\pi</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠢⠌⠲⠼⠎⠊⠝⠀⠼⠆⠨⠹⠈⠾⠰⠴⠘⠨⠏")?;
    return Ok(());
}

#[test]
fn ex_19_14() -> Result<()> {
    // Example 19-14: Closing Vertical Bar with Subscript [katex]
    let expr = r#"<math><semantics><mrow>
        <mfrac><mrow><mi>d</mi><mi>z</mi></mrow><mrow><mi>d</mi><mi>t</mi></mrow></mfrac>
        <msub><mo fence="false" stretchy="true" minsize="1.8em" maxsize="1.8em">∣</mo><mrow><mi>t</mi><mo>=</mo>
        <mn>0</mn></mrow></msub></mrow>
        <annotation encoding="application/x-tex">\frac{dz}{dt}\Big|_{t=0}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠙⠵⠌⠙⠞⠼⠳⠰⠞⠀⠰⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_19_17() -> Result<()> {
    // Example 19-17: Transcribed Horizontal Brace Above [katex]
    let expr = r#"<math><semantics><mrow>
        <mover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo stretchy="true">⏞</mo></mover></mrow>
        <annotation encoding="application/x-tex">\overbrace{x+y}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠣⠨⠷⠻")?;
    return Ok(());
}

#[test]
fn ex_19_18() -> Result<()> {
    // Example 19-18: Transcribed Horizontal Brace Below [katex]
    let expr = r#"<math><semantics><mrow>
        <munder><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo stretchy="true">⏟</mo></munder></mrow>
        <annotation encoding="application/x-tex">\underbrace{x+y}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠨⠾⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_19_19"]
fn ex_19_19() -> Result<()> {
    // Example 19-19: Transcribed Horizontal Square Bracket Above
    let expr = r#"<math><mover><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>⎴</mo></mover></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠣⠈⠷⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_19_20"]
fn ex_19_20() -> Result<()> {
    // Example 19-20: Transcribed Horizontal Square Bracket Below
    let expr = r#"<math><munder><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>⎵</mo></munder></math>"#;
    test_braille("Nemeth", expr, "⠐⠭⠬⠽⠩⠈⠾⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_19_21"]
fn ex_19_21() -> Result<()> {
    // Example 19-21: Bold Brackets
    let expr = r#"<math><mo mathvariant="bold">[</mo><mi>x</mi><mo mathvariant="bold">]</mo></math>"#;
    test_braille("Nemeth", expr, "⠸⠈⠷⠭⠸⠈⠾")?;
    return Ok(());
}

#[test]
fn ex_19_22() -> Result<()> {
    // Example 19-22: Upper and Lower Half Brackets [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>=</mo><mn>3.5</mn></mrow>
        <annotation encoding="application/x-tex">x=3.5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠨⠅⠀⠼⠒⠨⠢")?;
    return Ok(());
}

#[test]
fn ex_19_22_1() -> Result<()> {
    // Example 19-22: Upper and Lower Half Brackets (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mo><mi mathvariant="normal">⌞</mi></mo><mi>x</mi>
        <mo><mi mathvariant="normal">⌟</mi></mo><mo>=</mo><mn>3</mn></mrow>
        <annotation encoding="application/x-tex">⌞x⌟=3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠰⠷⠭⠈⠰⠾⠀⠨⠅⠀⠼⠒")?;
    return Ok(());
}

#[test]
fn ex_19_22_2() -> Result<()> {
    // Example 19-22: Upper and Lower Half Brackets (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mo><mi mathvariant="normal">⌜</mi></mo><mi>x</mi>
        <mo><mi mathvariant="normal">⌝</mi></mo><mo>=</mo><mn>4</mn></mrow>
        <annotation encoding="application/x-tex">⌜x⌝=4</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠘⠷⠭⠈⠘⠾⠀⠨⠅⠀⠼⠲")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_19_23"]
fn ex_19_23() -> Result<()> {
    // Example 19-23: Upper Half Bracket within Subscript
    let expr = r#"<math><msub><mi>A</mi><mrow><mi>n</mi><mo>⌉</mo><mi>i</mi></mrow></msub></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠰⠝⠈⠘⠾⠊")?;
    return Ok(());
}

#[test]
fn ex_19_24() -> Result<()> {
    // Example 19-24: Upper and Lower Half Brackets [katex]
    let expr = r#"<math><semantics><mrow><mo><mi mathvariant="normal">⌜</mi></mo><msub><mi>a</mi><mn>1</mn></msub>
        <mtext> </mtext><msub><mi>a</mi><mn>2</mn></msub><mtext> </mtext><mo>…</mo><mtext> </mtext>
        <msub><mi>a</mi><mi>n</mi></msub><mo><mi mathvariant="normal">⌟</mi></mo></mrow>
        <annotation encoding="application/x-tex">⌜a_1\ a_2\ \ldots\ a_n⌟</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠘⠷⠁⠂⠀⠁⠆⠀⠄⠄⠄⠀⠁⠰⠝⠐⠈⠰⠾")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_19_25"]
fn ex_19_25() -> Result<()> {
    // Example 19-25: Double Boldface Vertical Bars
    let expr = r#"<math><mo mathvariant="bold">‖</mo><mi>f</mi><mo mathvariant="bold">‖</mo></math>"#;
    test_braille("Nemeth", expr, "⠸⠳⠸⠳⠋⠸⠳⠸⠳")?;
    return Ok(());
}

#[test]
fn ex_19_26() -> Result<()> {
    // Example 19-26: Absolute Value of x [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∣</mi><mi>x</mi><mi mathvariant="normal">∣</mi></mrow>
        <annotation encoding="application/x-tex">|x|</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠳⠭⠳")?;
    return Ok(());
}

#[test]
fn ex_19_27() -> Result<()> {
    // Example 19-27: Dot 5 Inserted Between Two Absolute Values [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∣</mi><mi>x</mi><mi mathvariant="normal">∣</mi>
        <mi mathvariant="normal">∣</mi><mi>y</mi><mi mathvariant="normal">∣</mi></mrow>
        <annotation encoding="application/x-tex">|x||y|</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠳⠭⠳⠐⠳⠽⠳")?;
    return Ok(());
}

#[test]
fn ex_19_28() -> Result<()> {
    // Example 19-28: Vertical Bar with Subscript and Superscript [katex]
    let expr = r#"<math><semantics><mrow><mi>f</mi><mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo>
        <msubsup><mo fence="false" stretchy="true" minsize="1.8em" maxsize="1.8em">∣</mo><mi>b</mi>
        <mi>a</mi></msubsup></mrow>
        <annotation encoding="application/x-tex">f(x)\Big|_b^a</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠭⠾⠳⠰⠃⠘⠁")?;
    return Ok(());
}

#[test]
fn ex_19_29() -> Result<()> {
    // Example 19-29: Vertical Bar with Subscript [katex]
    let expr = r#"<math><semantics><mrow><mi>f</mi><mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo>
        <msub><mo fence="false" stretchy="true" minsize="1.8em" maxsize="1.8em">∣</mo><mrow><mi>x</mi><mo>=</mo>
        <mn>4</mn></mrow></msub></mrow>
        <annotation encoding="application/x-tex">f(x)\Big|_{x=4}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠭⠾⠳⠰⠭⠀⠰⠨⠅⠀⠼⠲")?;
    return Ok(());
}

#[test]
fn ex_19_36() -> Result<()> {
    // Example 19-36: Not Enlarged Parentheses [katex]
    let expr = r#"<math><semantics><mrow><msup><mrow><mo fence="true">(</mo>
        <mfrac><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mrow><mi>u</mi><mo>+</mo><mi>v</mi></mrow></mfrac>
        <mo fence="true">)</mo></mrow><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">\left(\frac{x+y}{u+v}\right)^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠹⠭⠬⠽⠌⠥⠬⠧⠼⠾⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_19_37() -> Result<()> {
    // Example 19-37: Not Enlarged Brackets [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mo>=</mo><mrow><mo fence="true">[</mo>
        <mfrac><mi>b</mi><mrow><mi>c</mi><mo>+</mo><mfrac><mi>d</mi><mi>e</mi></mfrac></mrow></mfrac>
        <mo fence="true">]</mo></mrow></mrow>
        <annotation encoding="application/x-tex">a=\left[\frac{b}{c+\frac{d}{e}}\right]</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠁⠀⠨⠅⠀⠈⠷⠠⠹⠃⠠⠌⠉⠬⠹⠙⠌⠑⠼⠠⠼⠈⠾")?;
    return Ok(());
}

#[test]
fn ex_19_38() -> Result<()> {
    // Example 19-38: Not Enlarged Parentheses [katex]
    let expr = r#"<math><semantics><mrow><mo fence="true">(</mo>
        <mfrac linethickness="0px"><mrow><mi>n</mi><mo>+</mo><mi>k</mi></mrow><mi>k</mi></mfrac>
        <mo fence="true">)</mo></mrow>
        <annotation encoding="application/x-tex">\binom{n+k}{k}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠝⠬⠅⠩⠅⠾")?;
    return Ok(());
}

#[test]
fn ex_19_39() -> Result<()> {
    // Example 19-39: Nested Radical Symbols Not Enlarged [katex]
    let expr = r#"<math><semantics><mrow><msqrt><msqrt><mi>x</mi></msqrt></msqrt></mrow>
        <annotation encoding="application/x-tex">\sqrt{\sqrt{x}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠜⠨⠜⠭⠨⠻⠻")?;
    return Ok(());
}

#[test]
fn ex_19_40() -> Result<()> {
    // Example 19-40: Integral with a Fraction Is Not Enlarged [katex]
    let expr = r#"<math><semantics><mrow><mo>∫</mo><mfrac><mrow><mi>f</mi><mo stretchy="false">(</mo><mi>x</mi>
        <mo stretchy="false">)</mo><mtext> </mtext><mi>d</mi><mi>x</mi></mrow><mrow><mo stretchy="false">(</mo>
        <mi>x</mi><mo>−</mo><mi>t</mi><msup><mo stretchy="false">)</mo><mi>n</mi></msup></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">\int\frac{f(x)\,dx}{(x-t)^n}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠮⠹⠋⠷⠭⠾⠙⠭⠌⠷⠭⠤⠞⠾⠘⠝⠐⠼")?;
    return Ok(());
}

#[test]
fn ex_19_45() -> Result<()> {
    // Example 19-45: Empty Set [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">{</mo><mtext>  </mtext><mo stretchy="false">}</mo></mrow>
        <annotation encoding="application/x-tex">\{\;\}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠀⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_20_1() -> Result<()> {
    // Example 20-1: Space Between Equals Sign and Minus Sign [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>=</mo><mo>−</mo><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">x=-y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠨⠅⠀⠤⠽")?;
    return Ok(());
}

#[test]
fn ex_20_2() -> Result<()> {
    // Example 20-2: Abbreviated Function Name and Minus Sign [katex]
    let expr = r#"<math><semantics><mrow><mi>sin</mi><mo>⁡</mo><mo>−</mo><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">\sin -x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠎⠊⠝⠀⠤⠭")?;
    return Ok(());
}

#[test]
fn ex_20_3() -> Result<()> {
    // Example 20-3: Space Between an Ellipsis and Operation Sign [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mo>+</mo><mn>2</mn><mo>+</mo><mo>…</mo><mo>+</mo><mi>n</mi></mrow>
        <annotation encoding="application/x-tex">1+2+\ldots+n</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠬⠆⠬⠀⠄⠄⠄⠀⠬⠝")?;
    return Ok(());
}

#[test]
fn ex_20_4() -> Result<()> {
    // Example 20-4: Space Between a Dash and Operation Sign [katex]
    let expr = r#"<math><semantics><mrow><mn>10</mn><mo>−</mo>
        <munder accentunder="true"><mspace width="2em"/><mo stretchy="true">‾</mo></munder><mo>=</mo><mn>8</mn></mrow>
        <annotation encoding="application/x-tex">10-\underline{\qquad}=8</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠤⠀⠤⠤⠤⠤⠀⠨⠅⠀⠼⠦")?;
    return Ok(());
}

#[test]
fn ex_20_5() -> Result<()> {
    // Example 20-5: Space Between Abbreviation and Plus Sign [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mtext> yd</mtext><mo>+</mo><mn>2</mn><mtext> yd</mtext><mo>=</mo>
        <mn>3</mn><mtext> yd</mtext></mrow>
        <annotation encoding="application/x-tex">1\text{ yd}+2\text{ yd}=3\text{ yd}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠀⠽⠙⠀⠬⠆⠀⠽⠙⠀⠨⠅⠀⠼⠒⠀⠽⠙")?;
    return Ok(());
}

#[test]
fn ex_20_6() -> Result<()> {
    // Example 20-6: Space Between Abbreviation and Plus Sign [katex]
    let expr = r#"<math><semantics><mrow><mn>3</mn><msup><mtext> ft</mtext><mn>2</mn></msup><mo>+</mo><mn>3</mn>
        <msup><mtext> ft</mtext><mn>2</mn></msup><mo>=</mo><mn>6</mn><msup><mtext> ft</mtext><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">3\text{ ft}^2+3\text{ ft}^2=6\text{ ft}^2</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠀⠋⠞⠘⠆⠀⠬⠒⠀⠋⠞⠘⠆⠀⠨⠅⠀⠼⠖⠀⠋⠞⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_20_8() -> Result<()> {
    // Example 20-8: No Space Between Letters and Backslash [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mi mathvariant="normal">\</mi><mi>b</mi></mrow>
        <annotation encoding="application/x-tex">a\backslash b</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠸⠡⠃")?;
    return Ok(());
}

#[test]
fn ex_20_10() -> Result<()> {
    // Example 20-10: No Space Between Numbers and Division Sign [katex]
    let expr = r#"<math><semantics><mrow><mn>12</mn><mo>÷</mo><mn>3</mn></mrow>
        <annotation encoding="application/x-tex">12\div 3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠨⠌⠒")?;
    return Ok(());
}

#[test]
fn ex_20_11() -> Result<()> {
    // Example 20-11: No Space Between Letters and Operation Sign [katex]
    let expr = r#"<math><semantics><mrow><mi>f</mi><mo>∘</mo><mi>g</mi></mrow>
        <annotation encoding="application/x-tex">f\circ g</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠋⠨⠡⠛")?;
    return Ok(());
}

#[test]
fn ex_20_12() -> Result<()> {
    // Example 20-12: Letters and Function Names and Minus Sign [katex]
    let expr = r#"<math><semantics><mrow><mi>sin</mi><mo>⁡</mo><mi>x</mi><mo>−</mo><mi>sin</mi><mo>⁡</mo>
        <mi>y</mi></mrow><annotation encoding="application/x-tex">\sin x-\sin y</annotation></semantics></math>"#;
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
    // Example 20-14: Shapes as Part of a Mathematical Expression [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">□</mi><mo>+</mo><mi mathvariant="normal">△</mi></mrow>
        <annotation encoding="application/x-tex">\square+\triangle</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠲⠬⠫⠞")?;
    return Ok(());
}

#[test]
fn ex_20_15() -> Result<()> {
    // Example 20-15: Words and Multiplication Cross [katex]
    let expr = r#"<math><semantics><mrow><mtext>rate</mtext><mo>×</mo><mtext>time</mtext></mrow>
        <annotation encoding="application/x-tex">\text{rate}\times\text{time}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠗⠁⠞⠑⠈⠡⠞⠊⠍⠑")?;
    return Ok(());
}

#[test]
fn ex_20_16() -> Result<()> {
    // Example 20-16: Words and Diagonal Fraction Line [katex]
    let expr = r#"<math><semantics><mrow><mtext>miles</mtext><mi mathvariant="normal">/</mi><mtext>hour</mtext></mrow>
        <annotation encoding="application/x-tex">\text{miles}/\text{hour}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠍⠊⠇⠑⠎⠸⠌⠓⠕⠥⠗")?;
    return Ok(());
}

#[test]
fn ex_20_17() -> Result<()> {
    // Example 20-17: Words with Operation Signs [katex]
    let expr = r#"<math><semantics><mrow><mtext>quotient</mtext><mo>×</mo><mtext>divisor</mtext><mo>+</mo>
        <mtext>remainder</mtext><mo>=</mo><mtext>dividend</mtext></mrow>
        <annotation encoding="application/x-tex">\text{quotient}\times\text{divisor}+\text{remainder}=\text{dividend}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠟⠥⠕⠞⠊⠑⠝⠞⠈⠡⠙⠊⠧⠊⠎⠕⠗⠬⠗⠑⠍⠁⠊⠝⠙⠑⠗⠀⠨⠅⠀⠙⠊⠧⠊⠙⠑⠝⠙")?;
    return Ok(());
}

#[test]
fn ex_20_18() -> Result<()> {
    // Example 20-18: Operation Signs and Technical Components [katex]
    let expr = r#"<math><semantics><mrow><mn>3</mn><mo>×</mo><msup><mtext>seven</mtext><mn>2</mn></msup><mo>+</mo>
        <mn>4</mn><mo>×</mo><msup><mtext>seven</mtext><mn>1</mn></msup><mo>+</mo><mn>5</mn><mo>×</mo>
        <msup><mtext>seven</mtext><mn>0</mn></msup><mo>=</mo><msub><mn>345</mn><mtext>seven</mtext></msub></mrow>
        <annotation encoding="application/x-tex">3\times\text{seven}^2+4\times\text{seven}^1+5\times\text{seven}^0=345_{\text{seven}}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠈⠡⠎⠑⠧⠑⠝⠘⠆⠐⠬⠲⠈⠡⠎⠑⠧⠑⠝⠘⠂⠐⠬⠢⠈⠡⠎⠑⠧⠑⠝⠘⠴⠀⠨⠅⠀⠼⠒⠲⠢⠰⠎⠑⠧⠑⠝")?;
    return Ok(());
}

#[test]
fn ex_20_19() -> Result<()> {
    // Example 20-19: Vertical Bar as Operation Sign [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>2</mn><mi>n</mi><mo>+</mo><mn>3</mn>
        <mo stretchy="false">)</mo><mo>∣</mo><mn>3</mn></mrow>
        <annotation encoding="application/x-tex">(2n+3)\mid 3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠆⠝⠬⠒⠾⠳⠒")?;
    return Ok(());
}

#[test]
fn ex_20_20() -> Result<()> {
    // Example 20-20: Ampersand [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">&amp;</mi></mrow>
        <annotation encoding="application/x-tex">\&amp;</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠯")?;
    return Ok(());
}

#[test]
fn ex_20_21() -> Result<()> {
    // Example 20-21: Ampersand in Mathematical Context [katex]
    let expr = r#"<math><semantics><mrow><mi>A</mi><mi mathvariant="normal">&amp;</mi><mi>B</mi></mrow>
        <annotation encoding="application/x-tex">A\&amp;B</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠸⠯⠠⠃")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_20_22"]
fn ex_20_22() -> Result<()> {
    // Example 20-22: Asterisk as Operation Sign
    let expr = r#"<math><mi>f</mi><mo>⁎</mo><mi>g</mi></math>"#;
    test_braille("Nemeth", expr, "⠋⠈⠼⠛")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_20_23"]
fn ex_20_23() -> Result<()> {
    // Example 20-23: Asterisk as Operation Sign
    let expr = r#"<math><mn>3</mn><mo>⁎</mo><mn>4</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠈⠼⠼⠲")?;
    return Ok(());
}

#[test]
fn ex_20_25() -> Result<()> {
    // Example 20-25: Crosshatch as Operation Sign [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mi mathvariant="normal">#</mi><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">x\#y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠨⠼⠽")?;
    return Ok(());
}

#[test]
fn ex_20_26() -> Result<()> {
    // Example 20-26: Crosshatch as Operation Sign [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><mi mathvariant="normal">#</mi><mn>3</mn></mrow>
        <annotation encoding="application/x-tex">2\#3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠨⠼⠼⠒")?;
    return Ok(());
}

#[test]
fn ex_20_27() -> Result<()> {
    // Example 20-27: Crosshatch in Superscript Position [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>R</mi><mi mathvariant="normal">#</mi></msup></mrow>
        <annotation encoding="application/x-tex">R^\#</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠗⠘⠨⠼")?;
    return Ok(());
}

#[test]
fn ex_20_28() -> Result<()> {
    // Example 20-28: Paragraph Mark as Operation Sign [katex]
    let expr = r#"<math><semantics><mrow><mi>A</mi><mi mathvariant="normal">¶</mi><mi>B</mi></mrow>
        <annotation encoding="application/x-tex">A¶B</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠈⠠⠏⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_20_29() -> Result<()> {
    // Example 20-29: Section Mark as Operation Sign [katex]
    let expr = r#"<math><semantics><mrow><mi>A</mi><mi mathvariant="normal">§</mi><mi>B</mi></mrow>
        <annotation encoding="application/x-tex">A\S B</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠈⠠⠎⠠⠃")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_20_30"]
fn ex_20_30() -> Result<()> {
    // Example 20-30: Star as Operation Sign
    let expr = r#"<math><mi>A</mi><mo>✩</mo><mi>B</mi></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠫⠎⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_20_31() -> Result<()> {
    // Example 20-31: Intersection [katex]
    let expr = r#"<math><semantics><mrow><mi>A</mi><mo>∩</mo><mi>B</mi></mrow>
        <annotation encoding="application/x-tex">A\cap B</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠨⠩⠠⠃")?;
    return Ok(());
}

#[test]
#[ignore = "KaTeX turns the Greek capital Alpha into a Latin \"A\""]
fn ex_20_32() -> Result<()> {
    // Example 20-32: Intersection with Modification [katex]
    let expr = r#"<math><semantics><mrow>
        <munder><mo>⋂</mo><mrow><mi>α</mi><mo>∈</mo><mi mathvariant="normal">A</mi></mrow></munder>
        <msub><mi>x</mi><mi>α</mi></msub></mrow>
        <annotation encoding="application/x-tex">\bigcap\limits_{\alpha\in Α}x_\alpha</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠩⠩⠨⠁⠀⠈⠑⠀⠨⠠⠁⠻⠭⠰⠨⠁")?;
    return Ok(());
}

#[test]
fn ex_20_33() -> Result<()> {
    // Example 20-33: Union [katex]
    let expr = r#"<math><semantics><mrow><mi>A</mi><mo>∪</mo><mi>B</mi></mrow>
        <annotation encoding="application/x-tex">A\cup B</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠨⠬⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_20_34() -> Result<()> {
    // Example 20-34: Logical Product [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>∧</mo><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">x\wedge y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠈⠩⠽")?;
    return Ok(());
}

#[test]
fn ex_20_35() -> Result<()> {
    // Example 20-35: Logical Sum [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>∨</mo><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">x\vee y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠈⠬⠽")?;
    return Ok(());
}

#[test]
fn ex_20_36() -> Result<()> {
    // Example 20-36: Plus and Minus Combined Horizontally [katex]
    let expr = r#"<math><semantics><mrow><mo>+</mo><mn>2</mn><mo>−</mo><mo>+</mo><mn>3</mn></mrow>
        <annotation encoding="application/x-tex">+2-+3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠬⠆⠤⠐⠬⠒")?;
    return Ok(());
}

#[test]
fn ex_20_37() -> Result<()> {
    // Example 20-37: Minus and Minus Combined Horizontally [katex]
    let expr = r#"<math><semantics><mrow><mo>+</mo><mn>4</mn><mo>−</mo><mo>−</mo><mn>1</mn></mrow>
        <annotation encoding="application/x-tex">+4--1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠬⠲⠤⠐⠤⠂")?;
    return Ok(());
}

#[test]
fn ex_20_38() -> Result<()> {
    // Example 20-38: Plus and Minus Combined Horizontally [katex]
    let expr = r#"<math><semantics><mrow><mo>−</mo><mn>3</mn><mo>+</mo><mo>−</mo><mn>5</mn></mrow>
        <annotation encoding="application/x-tex">-3+-5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠤⠼⠒⠬⠐⠤⠢")?;
    return Ok(());
}

#[test]
fn ex_20_39() -> Result<()> {
    // Example 20-39: Minus and Plus Combined Vertically [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>∓</mo><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">x\mp y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠤⠬⠽")?;
    return Ok(());
}

#[test]
fn ex_20_40() -> Result<()> {
    // Example 20-40: Plus and Minus Combined Vertically [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>±</mo><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">x\pm y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠬⠤⠽")?;
    return Ok(());
}

#[test]
fn ex_20_41() -> Result<()> {
    // Example 20-41: Multiplication Cross [katex]
    let expr = r#"<math><semantics><mrow><mn>3</mn><mo>×</mo><mn>10</mn></mrow>
        <annotation encoding="application/x-tex">3\times 10</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠈⠡⠂⠴")?;
    return Ok(());
}

#[test]
fn ex_20_42() -> Result<()> {
    // Example 20-42: Multiplication Dot [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>⋅</mo><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">x\cdot y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠡⠽")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_20_43"]
fn ex_20_43() -> Result<()> {
    // Example 20-43: Multiplication Asterisk
    let expr = r#"<math><mn>8</mn><mo>⁎</mo><mn>16</mn><mo>=</mo><mi>x</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠦⠈⠼⠼⠂⠖⠀⠨⠅⠀⠭")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_20_44"]
fn ex_20_44() -> Result<()> {
    // Example 20-44: Modified Multiplication Cross
    let expr = r#"<math><munder><mo>×</mo><mrow><mi>α</mi><mo>∈</mo><mi>Α</mi></mrow></munder>
        <msub><mi>A</mi><mi>α</mi></msub></math>"#;
    test_braille("Nemeth", expr, "⠐⠈⠡⠩⠨⠁⠀⠈⠑⠀⠨⠠⠁⠻⠠⠁⠰⠨⠁")?;
    return Ok(());
}

#[test]
fn ex_20_45() -> Result<()> {
    // Example 20-45: Fraction Line Slash [katex]
    let expr = r#"<math><semantics><mrow><mtext>rise</mtext><mi mathvariant="normal">/</mi><mtext>run</mtext></mrow>
        <annotation encoding="application/x-tex">\text{rise}/\text{run}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠗⠊⠎⠑⠸⠌⠗⠥⠝")?;
    return Ok(());
}

#[test]
fn ex_20_46() -> Result<()> {
    // Example 20-46: Fraction Line Slash [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mtext> watt</mtext><mo>=</mo><mn>1</mn><mtext> joule</mtext>
        <mi mathvariant="normal">/</mi><mtext>sec.</mtext></mrow>
        <annotation encoding="application/x-tex">1\text{ watt}=1\text{ joule}/\text{sec.}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠀⠺⠁⠞⠞⠀⠨⠅⠀⠼⠂⠀⠚⠕⠥⠇⠑⠸⠌⠎⠑⠉⠲")?;
    return Ok(());
}

#[test]
fn ex_20_47() -> Result<()> {
    // Example 20-47: Fraction Line Slash [katex]
    let expr = r#"<math><semantics><mrow><mtext>volt</mtext><mi mathvariant="normal">/</mi><mtext>amp</mtext></mrow>
        <annotation encoding="application/x-tex">\text{volt}/\text{amp}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠧⠕⠇⠞⠸⠌⠁⠍⠏")?;
    return Ok(());
}

#[test]
fn ex_20_48() -> Result<()> {
    // Example 20-48: Fraction Line Slash [katex]
    let expr = r#"<math><semantics><mrow><mn>60</mn><mtext> mi</mtext><mi mathvariant="normal">/</mi>
        <mtext>hr</mtext></mrow>
        <annotation encoding="application/x-tex">60\ \text{mi}/\text{hr}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠴⠀⠍⠊⠸⠌⠓⠗")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_20_50"]
fn ex_20_50() -> Result<()> {
    // Example 20-50: Tilde Meaning Not
    let expr = r#"<math><mo>~</mo><mi>p</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠱⠏")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_20_51"]
fn ex_20_51() -> Result<()> {
    // Example 20-51: Tilde Meaning Not
    let expr = r#"<math><mo>~</mo><mi>p</mi><mo>∨</mo><mo>~</mo><mi>q</mi><mo>∨</mo><mo>~</mo><mi>r</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠱⠏⠈⠬⠈⠱⠟⠈⠬⠈⠱⠗")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_20_52"]
fn ex_20_52() -> Result<()> {
    // Example 20-52: Consecutive Tildes
    let expr = r#"<math><mo>~</mo><mo>~</mo><mi>T</mi><mo>∨</mo><mi>R</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠱⠐⠈⠱⠠⠞⠈⠬⠠⠗")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_21_1"]
fn ex_21_1() -> Result<()> {
    // Example 21-1: Oblique Negated Equals Sign
    let expr = r#"<math><mo>≠</mo></math>"#;
    test_braille("Nemeth", expr, "⠌⠨⠅")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_21_2"]
fn ex_21_2() -> Result<()> {
    // Example 21-2: Vertical Negated Equals Sign
    let expr = r#"<math><mo>=⃒</mo></math>"#;
    test_braille("Nemeth", expr, "⠌⠨⠅")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_21_3"]
fn ex_21_3() -> Result<()> {
    // Example 21-3: Reverse Oblique Negated Membership
    let expr = r#"<math><mo>∉</mo></math>"#;
    test_braille("Nemeth", expr, "⠌⠈⠑")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_21_4"]
fn ex_21_4() -> Result<()> {
    // Example 21-4: Oblique Negated Parallel Sign
    let expr = r#"<math><mo>∦</mo></math>"#;
    test_braille("Nemeth", expr, "⠌⠫⠇")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_21_5"]
fn ex_21_5() -> Result<()> {
    // Example 21-5: Oblique Negated Less Than Sign
    let expr = r#"<math><mo>≮</mo></math>"#;
    test_braille("Nemeth", expr, "⠌⠐⠅")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_21_6"]
fn ex_21_6() -> Result<()> {
    // Example 21-6: Vertical Negated Greater Than Equals To
    let expr = r#"<math><mo>≧⃒</mo></math>"#;
    test_braille("Nemeth", expr, "⠌⠨⠂⠨⠅")?;
    return Ok(());
}

#[test]
fn ex_21_7() -> Result<()> {
    // Example 21-7: Left-pointing Arrow [katex]
    let expr = r#"<math><semantics><mrow><mi>B</mi><mo>←</mo><mi>A</mi></mrow>
        <annotation encoding="application/x-tex">B\leftarrow A</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠃⠀⠫⠪⠒⠒⠀⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_21_8() -> Result<()> {
    // Example 21-8: Contracted Right-pointing Arrow [katex]
    let expr = r#"<math><semantics><mrow><mi>A</mi><mo>→</mo><mi>B</mi></mrow>
        <annotation encoding="application/x-tex">A\to B</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠀⠫⠕⠀⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_21_9() -> Result<()> {
    // Example 21-9: Right- and Left-pointing Arrow [katex]
    let expr = r#"<math><semantics><mrow><mi>A</mi><mo>↔</mo><mi>B</mi></mrow>
        <annotation encoding="application/x-tex">A\leftrightarrow B</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠀⠫⠪⠒⠒⠕⠀⠠⠃")?;
    return Ok(());
}

#[test]
fn ex_21_11() -> Result<()> {
    // Example 21-11: Is Congruent To [katex]
    let expr = r#"<math><semantics><mrow><mi>f</mi><mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo>
        <mo>≡</mo><mn>0</mn></mrow>
        <annotation encoding="application/x-tex">f(x)\equiv 0</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠭⠾⠀⠸⠇⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_21_12() -> Result<()> {
    // Example 21-12: Is Congruent To [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><mo>≡</mo><mn>5</mn><mo stretchy="false">(</mo>
        <mrow><mi mathvariant="normal">m</mi><mi mathvariant="normal">o</mi><mi mathvariant="normal">d</mi></mrow>
        <mtext> </mtext><mn>3</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">2\equiv 5(\mathrm{mod}\ 3)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠀⠸⠇⠀⠼⠢⠷⠍⠕⠙⠀⠼⠒⠾")?;
    return Ok(());
}

#[test]
fn ex_21_13() -> Result<()> {
    // Example 21-13: Is An Element Of [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>∈</mo><mi>A</mi></mrow>
        <annotation encoding="application/x-tex">x\in A</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠈⠑⠀⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_21_14() -> Result<()> {
    // Example 21-14: R to Show Relation [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mo>R</mo><mi>b</mi></mrow>
        <annotation encoding="application/x-tex">a\mathrel{R}b</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠀⠠⠗⠀⠃")?;
    return Ok(());
}

#[test]
fn ex_21_15() -> Result<()> {
    // Example 21-15: Theta to Show Relation [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mo>θ</mo><mi>b</mi></mrow>
        <annotation encoding="application/x-tex">a\mathrel{\theta}b</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠀⠨⠹⠀⠃")?;
    return Ok(());
}

#[test]
fn ex_21_16() -> Result<()> {
    // Example 21-16: Regular Tilde [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>∼</mo><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">x\sim y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠈⠱⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_21_18() -> Result<()> {
    // Example 21-18: Vertical Bar Meaning Such That [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>∣</mo><mi>x</mi><mo>=</mo>
        <msup><mi>y</mi><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">x\mid x=y^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠳⠀⠭⠀⠨⠅⠀⠽⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_21_19() -> Result<()> {
    // Example 21-19: Vertical Bar Meaning Such That [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">{</mo><mi>x</mi><mo>∣</mo><mi mathvariant="normal">∣</mi>
        <mi>x</mi><mi mathvariant="normal">∣</mi><mo>&lt;</mo><mn>10</mn><mo stretchy="false">}</mo></mrow>
        <annotation encoding="application/x-tex">\{x\mid |x|&lt;10\}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠭⠀⠳⠀⠳⠭⠳⠀⠐⠅⠀⠼⠂⠴⠨⠾")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_21_22"]
fn ex_21_22() -> Result<()> {
    // Example 21-22: Arrows Compounded Vertically
    let expr = r#"<math><mo>⇄</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠒⠒⠕⠫⠪⠒⠒")?;
    return Ok(());
}

#[test]
fn ex_21_23() -> Result<()> {
    // Example 21-23: Bar Under Union Symbol is a Comparison Sign [katex]
    let expr = r#"<math><semantics><mrow>
        <munder accentunder="true"><mo lspace="0em" rspace="0em">∪</mo><mo stretchy="true">‾</mo></munder></mrow>
        <annotation encoding="application/x-tex">\underline{\cup}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠬⠱")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_21_24"]
fn ex_21_24() -> Result<()> {
    // Example 21-24: Dot Within Inclusion Sign
    let expr = r#"<math><mo>⪽</mo></math>"#;
    test_braille("Nemeth", expr, "⠡⠈⠸⠐⠅⠻")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_21_25"]
fn ex_21_25() -> Result<()> {
    // Example 21-25: Square as Comparison Sign
    let expr = r#"<math><mi>x</mi><mo>□</mo><mi>y</mi></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠫⠲⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_21_26() -> Result<()> {
    // Example 21-26: Equals sign [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>=</mo><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">x=y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠨⠅⠀⠽")?;
    return Ok(());
}

#[test]
#[ignore = "KaTeX ignores \\limits in inline MathML output: it writes msubsup, not munderover"]
fn ex_21_27() -> Result<()> {
    // Example 21-27: Equals Sign in a Modifier [katex]
    let expr = r#"<math><semantics><mrow>
        <msubsup><mo>∑</mo><mrow><mi>n</mi><mo>=</mo><mn>0</mn></mrow><mi mathvariant="normal">∞</mi></msubsup>
        <msub><mi>a</mi><mi>n</mi></msub></mrow>
        <annotation encoding="application/x-tex">\sum\limits_{n=0}^{\infty}a_n</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠠⠎⠩⠝⠀⠨⠅⠀⠼⠴⠣⠠⠿⠻⠁⠰⠝")?;
    return Ok(());
}

#[test]
fn ex_21_28() -> Result<()> {
    // Example 21-28: Equals Signs [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>a</mi><mo separator="true">,</mo><mi>b</mi>
        <mo stretchy="false">)</mo><mo>=</mo><mo stretchy="false">(</mo><mi>c</mi><mo separator="true">,</mo><mi>d</mi>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(a, b)=(c, d)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠁⠠⠀⠃⠾⠀⠨⠅⠀⠷⠉⠠⠀⠙⠾")?;
    return Ok(());
}

#[test]
fn ex_21_29() -> Result<()> {
    // Example 21-29: Greater Than Sign [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>&gt;</mo><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">x&gt;y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠨⠂⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_21_30() -> Result<()> {
    // Example 21-30: Inclusion [katex]
    let expr = r#"<math><semantics><mrow><mi>X</mi><mo>⊂</mo><mi>Y</mi></mrow>
        <annotation encoding="application/x-tex">X\subset Y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠭⠀⠸⠐⠅⠀⠠⠽")?;
    return Ok(());
}

#[test]
fn ex_21_31() -> Result<()> {
    // Example 21-31: Inclusion in Modifier [katex]
    let expr = r#"<math><semantics><mrow><munder><mo>⋃</mo><mrow><mi>A</mi><mo>⊂</mo><mi>F</mi></mrow></munder>
        <mi>A</mi></mrow>
        <annotation encoding="application/x-tex">\bigcup\limits_{A\subset F}A</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠬⠩⠠⠁⠀⠸⠐⠅⠀⠠⠋⠻⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_21_32() -> Result<()> {
    // Example 21-32: Less Than in Modifier [katex]
    let expr = r#"<math><semantics><mrow><munder><mo>∑</mo><mrow><mi>i</mi><mo>&lt;</mo><mi>j</mi></mrow></munder>
        <msub><mi>a</mi><mrow><mi>i</mi><mi>j</mi></mrow></msub></mrow>
        <annotation encoding="application/x-tex">\sum\limits_{i&lt;j}a_{ij}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠨⠠⠎⠩⠊⠀⠐⠅⠀⠚⠻⠁⠰⠊⠚")?;
    return Ok(());
}

#[test]
fn ex_21_33() -> Result<()> {
    // Example 21-33: Reverse Membership [katex]
    let expr = r#"<math><semantics><mrow><mi>A</mi><mo>∋</mo><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">A\ni x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠀⠈⠢⠀⠭")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_21_34"]
fn ex_21_34() -> Result<()> {
    // Example 21-34: Ratio and Proportion
    let expr = r#"<math><mn>1</mn><mo>:</mo><mn>2</mn><mo>∷</mo><mn>3</mn><mo>:</mo><mn>6</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠀⠐⠂⠀⠼⠆⠀⠰⠆⠀⠼⠒⠀⠐⠂⠀⠼⠖")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_21_35"]
fn ex_21_35() -> Result<()> {
    // Example 21-35: Ratio and Proportion
    let expr = r#"<math><mi>a</mi><mo>+</mo><mi>b</mi><mo>:</mo><mi>b</mi><mo>∷</mo><mi>c</mi><mo>+</mo><mi>d</mi>
        <mo>:</mo><mi>d</mi></math>"#;
    test_braille("Nemeth", expr, "⠁⠬⠃⠀⠐⠂⠀⠃⠀⠰⠆⠀⠉⠬⠙⠀⠐⠂⠀⠙")?;
    return Ok(());
}

#[test]
fn ex_21_36() -> Result<()> {
    // Example 21-36: Variation [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>∝</mo><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">x\propto y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠸⠿⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_21_37() -> Result<()> {
    // Example 21-37: Such That and Less Than [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">{</mo><mtext>all </mtext><mi>x</mi><mo>∣</mo>
        <mtext>each </mtext><mi>x</mi><mo>&lt;</mo><mn>6</mn><mo stretchy="false">}</mo></mrow>
        <annotation encoding="application/x-tex">\{\text{all }x\mid\text{each }x&lt;6\}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠁⠇⠇⠀⠭⠀⠳⠀⠑⠁⠉⠓⠀⠭⠀⠐⠅⠀⠼⠖⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_21_38() -> Result<()> {
    // Example 21-38: Such That; Less Than or Equal To [katex]
    let expr = r#"<math><semantics><mrow><mtext>The unit interval</mtext><mo>=</mo><mo stretchy="false">{</mo><mi>x</mi>
        <mo>∣</mo><mn>0</mn><mo>≤</mo><mi>x</mi><mo>≤</mo><mn>1</mn><mo stretchy="false">}</mo></mrow>
        <annotation encoding="application/x-tex">\text{The unit interval}=\{x\mid 0\le x\le 1\}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠠⠞⠓⠑⠀⠥⠝⠊⠞⠀⠊⠝⠞⠑⠗⠧⠁⠇⠀⠨⠅⠀⠨⠷⠭⠀⠳⠀⠼⠴⠀⠐⠅⠱⠀⠭⠀⠐⠅⠱⠀⠼⠂⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_21_40() -> Result<()> {
    // Example 21-40: Less Than, Equal to, Greater Than [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mo>&lt;</mo><mo separator="true">,</mo><mo>=</mo>
        <mo separator="true">,</mo><mo>&gt;</mo><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(&lt;, =, &gt;)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠐⠅⠠⠀⠨⠅⠠⠀⠨⠂⠾")?;
    return Ok(());
}

#[test]
fn ex_21_41() -> Result<()> {
    // Example 21-41: Equals Sign in Modifiers [katex]
    let expr = r#"<math><semantics><mrow><msubsup><mo>∫</mo><mrow><mi>x</mi><mo>=</mo><mi>a</mi></mrow><mrow><mi>x</mi>
        <mo>=</mo><mi>b</mi></mrow></msubsup><mi>f</mi><mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo>
        <mtext> </mtext><mi>d</mi><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">\int_{x=a}^{x=b}f(x)\,dx</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠮⠰⠭⠀⠰⠨⠅⠀⠁⠘⠭⠀⠘⠨⠅⠀⠃⠐⠋⠷⠭⠾⠙⠭")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_1"]
fn ex_22_1() -> Result<()> {
    // Example 22-1: Boldface Two-way Vertical Arrow
    let expr = r#"<math><mo mathvariant="bold">↕</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠣⠸⠪⠒⠒⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_4"]
fn ex_22_4() -> Result<()> {
    // Example 22-4: Contracted Right-pointing Arrow
    let expr = r#"<math><mo>→</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_6"]
fn ex_22_6() -> Result<()> {
    // Example 22-6: Left-pointing Arrow
    let expr = r#"<math><mo>←</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠒⠒")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_7"]
fn ex_22_7() -> Result<()> {
    // Example 22-7: Two-way Horizontal Arrow
    let expr = r#"<math><mo>↔</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠒⠒⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_8"]
fn ex_22_8() -> Result<()> {
    // Example 22-8: Arrow Pointing Up
    let expr = r#"<math><mo>↑</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠣⠒⠒⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_9"]
fn ex_22_9() -> Result<()> {
    // Example 22-9: Arrow Pointing Down
    let expr = r#"<math><mo>↓</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠩⠒⠒⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_10"]
fn ex_22_10() -> Result<()> {
    // Example 22-10: Vertical Two-way Arrow
    let expr = r#"<math><mo>↕</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠣⠪⠒⠒⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_11"]
fn ex_22_11() -> Result<()> {
    // Example 22-11: Arrow Pointing Up to the Northeast
    let expr = r#"<math><mo>↗</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠘⠒⠒⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_12"]
fn ex_22_12() -> Result<()> {
    // Example 22-12: Arrow Pointing Up to the Northwest
    let expr = r#"<math><mo>↖</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠘⠪⠒⠒")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_13"]
fn ex_22_13() -> Result<()> {
    // Example 22-13: Arrow Pointing Down to the Southeast
    let expr = r#"<math><mo>↘</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠰⠒⠒⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_14"]
fn ex_22_14() -> Result<()> {
    // Example 22-14: Arrow Pointing Down to the Southwest
    let expr = r#"<math><mo>↙</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠰⠪⠒⠒")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_15"]
fn ex_22_15() -> Result<()> {
    // Example 22-15: Two-way Arrow Pointing Northwest-Southeast
    let expr = r#"<math><mo>⤡</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠘⠪⠒⠒⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_16"]
fn ex_22_16() -> Result<()> {
    // Example 22-16: Two-way Arrow Pointing Southwest-Northeast
    let expr = r#"<math><mo>⤢</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠰⠪⠒⠒⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_17"]
fn ex_22_17() -> Result<()> {
    // Example 22-17: Counterclockwise Arrow
    let expr = r#"<math><mo>↺</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠢⠔⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_18"]
fn ex_22_18() -> Result<()> {
    // Example 22-18: Clockwise Arrow
    let expr = r#"<math><mo>↻</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠢⠔")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_19"]
fn ex_22_19() -> Result<()> {
    // Example 22-19: Right-pointing Spear
    let expr = r#"<math><mo>⇒</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠶⠶⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_20"]
fn ex_22_20() -> Result<()> {
    // Example 22-20: Left-pointing Spear
    let expr = r#"<math><mo>⇐</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠶⠶")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_21"]
fn ex_22_21() -> Result<()> {
    // Example 22-21: Two-way Horizontal Spear
    let expr = r#"<math><mo>⇔</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠶⠶⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_22"]
fn ex_22_22() -> Result<()> {
    // Example 22-22: Short Right-pointing Arrow
    let expr = r#"<math><mo>￫</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠒⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_23"]
fn ex_22_23() -> Result<()> {
    // Example 22-23: Short Left-pointing Arrow
    let expr = r#"<math><mo>￩</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠒")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_25"]
fn ex_22_25() -> Result<()> {
    // Example 22-25: Long Right-pointing Arrow
    let expr = r#"<math><mo>⟶</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠒⠒⠒⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_26"]
fn ex_22_26() -> Result<()> {
    // Example 22-26: Long Left-pointing Arrow
    let expr = r#"<math><mo>⟵</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠒⠒⠒")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_27"]
fn ex_22_27() -> Result<()> {
    // Example 22-27: Long Horizontal Two-way Arrow
    let expr = r#"<math><mo>⟷</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠒⠒⠒⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_28"]
fn ex_22_28() -> Result<()> {
    // Example 22-28: Boldface Right-pointing Arrow
    let expr = r#"<math><mo mathvariant="bold">→</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠸⠒⠒⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_29"]
fn ex_22_29() -> Result<()> {
    // Example 22-29: Boldface Left-pointing Arrow
    let expr = r#"<math><mo mathvariant="bold">←</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠸⠪⠒⠒")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_30"]
fn ex_22_30() -> Result<()> {
    // Example 22-30: Boldface Horizontal Two-way Arrow
    let expr = r#"<math><mo mathvariant="bold">↔</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠸⠪⠒⠒⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_37"]
fn ex_22_37() -> Result<()> {
    // Example 22-37: Right-pointing Arrow with Straight Arrowhead
    let expr = r#"<math><mo>⟞</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠒⠒⠳")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_38"]
fn ex_22_38() -> Result<()> {
    // Example 22-38: Left-pointing Arrow with Straight Arrowhead
    let expr = r#"<math><mo>⟝</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠳⠒⠒")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_40"]
fn ex_22_40() -> Result<()> {
    // Example 22-40: Arrow with Left Upper Barb
    let expr = r#"<math><mo>↼</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠈⠪⠒⠒")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_41"]
fn ex_22_41() -> Result<()> {
    // Example 22-41: Arrow with Left Lower Barb
    let expr = r#"<math><mo>↽</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠠⠪⠒⠒")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_42"]
fn ex_22_42() -> Result<()> {
    // Example 22-42: Arrow with Right Upper Barb
    let expr = r#"<math><mo>⇀</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠒⠒⠈⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_43"]
fn ex_22_43() -> Result<()> {
    // Example 22-43: Arrow with Right Lower Barb
    let expr = r#"<math><mo>⇁</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠒⠒⠠⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_44"]
fn ex_22_44() -> Result<()> {
    // Example 22-44: Two-Way Arrow with Upper Barbs Only
    let expr = r#"<math><mo>⥎</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠈⠪⠒⠒⠈⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_45"]
fn ex_22_45() -> Result<()> {
    // Example 22-45: Two-Way Arrow with Lower Barbs Only
    let expr = r#"<math><mo>⥐</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠠⠪⠒⠒⠠⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_46"]
fn ex_22_46() -> Result<()> {
    // Example 22-46: Arrow with Left Upper and Right Lower Barbs
    let expr = r#"<math><mo>⥊</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠈⠪⠒⠒⠠⠕")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_22_47"]
fn ex_22_47() -> Result<()> {
    // Example 22-47: Arrow with Left Lower and Right Upper Barbs
    let expr = r#"<math><mo>⥋</mo></math>"#;
    test_braille("Nemeth", expr, "⠫⠠⠪⠒⠒⠈⠕")?;
    return Ok(());
}

#[test]
fn ex_23_1() -> Result<()> {
    // Example 23-1: Angstrom [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mi mathvariant="normal">/</mi><mn>10,000</mn><mtext> </mtext>
        <mi>μ</mi><mo>=</mo><mn>1</mn><mtext> </mtext><mover accent="true"><mtext>A</mtext><mo>˚</mo></mover></mrow>
        <annotation encoding="application/x-tex">1/10{,}000\ \mu=1\,\text{Å}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠸⠌⠂⠴⠠⠴⠴⠴⠀⠨⠍⠀⠨⠅⠀⠼⠂⠀⠈⠠⠁")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_23_2"]
fn ex_23_2() -> Result<()> {
    // Example 23-2: At Symbol
    let expr = r#"<math><mo>@</mo><mn>27</mn><mi>¢</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠁⠀⠼⠆⠶⠈⠉")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_23_3"]
fn ex_23_3() -> Result<()> {
    // Example 23-3: Caret
    let expr = r#"<math><mn>.35</mn><mo>‸</mo><mn>73</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠒⠢⠸⠣⠶⠒")?;
    return Ok(());
}

#[test]
fn ex_23_4() -> Result<()> {
    // Example 23-4: Crossed R [katex]
    let expr = r#"<math><semantics><mrow><mtext>℞</mtext><mo stretchy="false">(</mo><msub><mi>P</mi><mn>1</mn></msub>
        <msub><mi>P</mi><mn>2</mn></msub><mo separator="true">,</mo><msub><mi>P</mi><mn>3</mn></msub>
        <msub><mi>P</mi><mn>4</mn></msub><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">℞(P_1P_2, P_3P_4)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠠⠗⠷⠠⠏⠂⠠⠏⠆⠠⠀⠠⠏⠒⠠⠏⠲⠾")?;
    return Ok(());
}

#[test]
fn ex_23_5() -> Result<()> {
    // Example 23-5: Crossed Lambda [katex]
    let expr = r#"<math><semantics><mrow><mtext>ƛ</mtext><mo>=</mo>
        <mfrac><mi>λ</mi><mrow><mn>2</mn><mi>π</mi></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">ƛ=\frac{\lambda}{2\pi}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠨⠇⠀⠨⠅⠀⠹⠨⠇⠌⠆⠨⠏⠼")?;
    return Ok(());
}

#[test]
fn ex_23_6() -> Result<()> {
    // Example 23-6: Del Symbols [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∇</mi><mi>u</mi><mo>+</mo>
        <mi mathvariant="normal">∇</mi><mi>v</mi></mrow>
        <annotation encoding="application/x-tex">\nabla u+\nabla v</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠫⠥⠬⠨⠫⠧")?;
    return Ok(());
}

#[test]
fn ex_23_8() -> Result<()> {
    // Example 23-8: Empty Set [katex]
    let expr = r#"<math><semantics><mrow><mi>A</mi><mo>∪</mo><mi mathvariant="normal">∅</mi><mo>=</mo><mi>A</mi></mrow>
        <annotation encoding="application/x-tex">A\cup\emptyset=A</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠨⠬⠸⠴⠀⠨⠅⠀⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_23_9() -> Result<()> {
    // Example 23-9: Facing Braces Indicating Empty Set [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">{</mo><mtext>even integers</mtext>
        <mo stretchy="false">}</mo><mo>∩</mo><mo stretchy="false">{</mo><mtext>odd integers</mtext>
        <mo stretchy="false">}</mo><mo>=</mo><mo stretchy="false">{</mo><mtext>  </mtext>
        <mo stretchy="false">}</mo></mrow>
        <annotation encoding="application/x-tex">\{\text{even integers}\}\cap\{\text{odd integers}\}=\{\;\}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠑⠧⠑⠝⠀⠊⠝⠞⠑⠛⠑⠗⠎⠨⠾⠨⠩⠨⠷⠕⠙⠙⠀⠊⠝⠞⠑⠛⠑⠗⠎⠨⠾⠀⠨⠅⠀⠨⠷⠀⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_23_10() -> Result<()> {
    // Example 23-10: End of Proof Indicated by a Solid Rectangle [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mi>b</mi><mo>=</mo><mi>a</mi><mi>c</mi></mrow>
        <annotation encoding="application/x-tex">ab=ac</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠃⠀⠨⠅⠀⠁⠉")?;
    return Ok(());
}

#[test]
fn ex_23_10_2() -> Result<()> {
    // Example 23-10: End of Proof Indicated by a Solid Rectangle (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mo stretchy="false">(</mo><mi>b</mi><mo>−</mo><mi>c</mi>
        <mo stretchy="false">)</mo><mo>=</mo><mn>0.</mn></mrow>
        <annotation encoding="application/x-tex">a(b-c)=0.</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠷⠃⠤⠉⠾⠀⠨⠅⠀⠼⠴⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_23_10_1() -> Result<()> {
    // Example 23-10: End of Proof Indicated by a Solid Rectangle (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mo mathvariant="normal">≠</mo><mn>0</mn></mrow>
        <annotation encoding="application/x-tex">a\neq 0</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠀⠌⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_23_10_3() -> Result<()> {
    // Example 23-10: End of Proof Indicated by a Solid Rectangle (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mi>b</mi><mo>−</mo><mi>c</mi><mo>=</mo><mn>0</mn></mrow>
        <annotation encoding="application/x-tex">b-c=0</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠃⠤⠉⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_23_11() -> Result<()> {
    // Example 23-11: Factorial [katex]
    let expr = r#"<math><semantics><mrow><mi>n</mi><mo stretchy="false">!</mo></mrow>
        <annotation encoding="application/x-tex">n!</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠝⠯")?;
    return Ok(());
}

#[test]
fn ex_23_12() -> Result<()> {
    // Example 23-12: Factorial [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>n</mi><mo>−</mo><mi>k</mi>
        <mo stretchy="false">)</mo><mo stretchy="false">!</mo></mrow>
        <annotation encoding="application/x-tex">(n-k)!</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠝⠤⠅⠾⠯")?;
    return Ok(());
}

#[test]
fn ex_23_13() -> Result<()> {
    // Example 23-13: Degree Symbol [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>90</mn><mo>∘</mo></msup><mo>+</mo><msup><mn>90</mn><mo>∘</mo></msup>
        <mo>=</mo><msup><mn>180</mn><mo>∘</mo></msup></mrow>
        <annotation encoding="application/x-tex">90^\circ+90^\circ=180^\circ</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠔⠴⠘⠨⠡⠐⠬⠔⠴⠘⠨⠡⠀⠨⠅⠀⠼⠂⠦⠴⠘⠨⠡")?;
    return Ok(());
}

#[test]
fn ex_23_15() -> Result<()> {
    // Example 23-15: Infinity Symbol in a Modifier [katex]
    let expr = r#"<math><semantics><mrow><msubsup><mo>∫</mo><mn>0</mn><mi mathvariant="normal">∞</mi></msubsup>
        <mi>f</mi><mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo><mtext> </mtext><mi>d</mi>
        <mi>x</mi></mrow>
        <annotation encoding="application/x-tex">\int_0^\infty f(x)\,dx</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠮⠰⠴⠘⠠⠿⠐⠋⠷⠭⠾⠙⠭")?;
    return Ok(());
}

#[test]
fn ex_23_16() -> Result<()> {
    // Example 23-16: Integral with Subscript and Superscript [katex]
    let expr = r#"<math><semantics><mrow><msubsup><mo>∫</mo><mi>a</mi><mi>b</mi></msubsup><mi>f</mi>
        <mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo><mtext> </mtext><mi>d</mi><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">\int_a^b f(x)\,dx</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠮⠰⠁⠘⠃⠐⠋⠷⠭⠾⠙⠭")?;
    return Ok(());
}

#[test]
#[ignore = "KaTeX ignores \\limits in inline MathML output: it writes msubsup, not munderover"]
fn ex_23_17() -> Result<()> {
    // Example 23-17: Integral with Modifiers Above and Below [katex]
    let expr = r#"<math><semantics><mrow><msubsup><mo>∫</mo><mn>0</mn><mi mathvariant="normal">∞</mi></msubsup>
        <mi>f</mi><mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo><mtext> </mtext><mi>d</mi>
        <mi>x</mi></mrow>
        <annotation encoding="application/x-tex">\int\limits_0^\infty f(x)\,dx</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠮⠩⠴⠣⠠⠿⠻⠋⠷⠭⠾⠙⠭")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_23_18"]
fn ex_23_18() -> Result<()> {
    // Example 23-18: Integral with Modifier Bar Above
    let expr = r#"<math><msubsup><mover><mo>∫</mo><mo>¯</mo></mover><mi>a</mi><mi>b</mi></msubsup><mi>f</mi><mo>(</mo>
        <mi>x</mi><mo>)</mo><mi>d</mi><mi>x</mi><mo>=</mo><mn>0</mn></math>"#;
    test_braille("Nemeth", expr, "⠣⠮⠰⠁⠘⠃⠐⠋⠷⠭⠾⠙⠭⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_23_19"]
fn ex_23_19() -> Result<()> {
    // Example 23-19: Integral with Modifier Bar Below
    let expr = r#"<math><msubsup><munder><mo>∫</mo><mo>_</mo></munder><mi>a</mi><mi>b</mi></msubsup><mi>f</mi><mo>(</mo>
        <mi>x</mi><mo>)</mo><mi>d</mi><mi>x</mi><mo>=</mo><mn>0</mn></math>"#;
    test_braille("Nemeth", expr, "⠩⠮⠰⠁⠘⠃⠐⠋⠷⠭⠾⠙⠭⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
#[ignore = "KaTeX ignores \\limits in inline MathML output: it writes msubsup, not munderover"]
fn ex_23_20() -> Result<()> {
    // Example 23-20: Integral with Modifier Below and Above [katex]
    let expr = r#"<math><semantics><mrow><msubsup><mo>∫</mo><mrow><mi>x</mi><mo>=</mo><mi>a</mi></mrow><mrow><mi>x</mi>
        <mo>=</mo><mi>b</mi></mrow></msubsup><mi>f</mi><mo stretchy="false">(</mo><mi>t</mi><mo stretchy="false">)</mo>
        <mtext> </mtext><mi>d</mi><mi>t</mi></mrow>
        <annotation encoding="application/x-tex">\int\limits_{x=a}^{x=b} f(t)\,dt</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠮⠩⠭⠀⠨⠅⠀⠁⠣⠭⠀⠨⠅⠀⠃⠻⠋⠷⠞⠾⠙⠞")?;
    return Ok(());
}

#[test]
fn ex_23_21() -> Result<()> {
    // Example 23-21: Double Integral Symbol with Modifier Below [katex]
    let expr = r#"<math><semantics><mrow><munder><mo>∬</mo><mi>R</mi></munder><mi>f</mi><mo stretchy="false">(</mo>
        <mi>x</mi><mo separator="true">,</mo><mi>y</mi><mo stretchy="false">)</mo><mtext> </mtext><mi>d</mi>
        <mi>A</mi></mrow>
        <annotation encoding="application/x-tex">\iint\limits_R f(x, y)\,dA</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠮⠮⠩⠠⠗⠻⠋⠷⠭⠠⠀⠽⠾⠙⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_23_22() -> Result<()> {
    // Example 23-22: Triple Integral Symbol with Modifier Below [katex]
    let expr = r#"<math><semantics><mrow><munder><mo>∭</mo><mi>R</mi></munder><mi>f</mi><mo stretchy="false">(</mo>
        <mi>x</mi><mo separator="true">,</mo><mi>y</mi><mo separator="true">,</mo><mi>z</mi><mo stretchy="false">)</mo>
        <mtext> </mtext><mi>d</mi><mi>V</mi></mrow>
        <annotation encoding="application/x-tex">\iiint\limits_R f(x, y, z)\,dV</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠮⠮⠮⠩⠠⠗⠻⠋⠷⠭⠠⠀⠽⠠⠀⠵⠾⠙⠠⠧")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_23_23"]
fn ex_23_23() -> Result<()> {
    // Example 23-23: Cent Symbol
    let expr = r#"<math><mn>10</mn><mi>¢</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠈⠉")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_23_24"]
fn ex_23_24() -> Result<()> {
    // Example 23-24: Cent Symbol with a Letter
    let expr = r#"<math><mi>x</mi><mi>¢</mi></math>"#;
    test_braille("Nemeth", expr, "⠭⠈⠉")?;
    return Ok(());
}

#[test]
fn ex_23_25() -> Result<()> {
    // Example 23-25: Dollar Symbol [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">$</mi><mn>2.98</mn></mrow>
        <annotation encoding="application/x-tex">\$2.98</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠆⠨⠔⠦")?;
    return Ok(());
}

#[test]
fn ex_23_26() -> Result<()> {
    // Example 23-26: Dollar Symbol with a Letter [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">$</mi><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">\$x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠎⠭")?;
    return Ok(());
}

#[test]
fn ex_23_27() -> Result<()> {
    // Example 23-27: Pounds Sterling Symbol [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">£</mi><mn>5</mn></mrow>
        <annotation encoding="application/x-tex">£5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠇⠢")?;
    return Ok(());
}

#[test]
fn ex_23_28() -> Result<()> {
    // Example 23-28: Pounds Sterling Symbol with a Letter [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">£</mi><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">£x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠇⠭")?;
    return Ok(());
}

#[test]
fn ex_23_29() -> Result<()> {
    // Example 23-29: Euro Symbol [katex]
    let expr = r#"<math><semantics><mrow><mtext>€</mtext><mn>3</mn></mrow>
        <annotation encoding="application/x-tex">€3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠑⠒")?;
    return Ok(());
}

#[test]
fn ex_23_30() -> Result<()> {
    // Example 23-30: Partial Derivative [katex]
    let expr = r#"<math><semantics><mrow>
        <mfrac><mi mathvariant="normal">∂</mi><mrow><mi mathvariant="normal">∂</mi><mi>x</mi></mrow></mfrac><mi>f</mi>
        <mo stretchy="false">(</mo><mi>x</mi><mo separator="true">,</mo><mi>y</mi><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">\frac{\partial}{\partial x}f(x, y)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠈⠙⠌⠈⠙⠭⠼⠋⠷⠭⠠⠀⠽⠾")?;
    return Ok(());
}

#[test]
fn ex_23_31() -> Result<()> {
    // Example 23-31: Percent Symbol [katex]
    let expr = r#"<math><semantics><mrow><mn>7</mn><mi mathvariant="normal">%</mi></mrow>
        <annotation encoding="application/x-tex">7\%</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠶⠈⠴")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_23_33"]
fn ex_23_33() -> Result<()> {
    // Example 23-33: Per Mille Symbol
    let expr = r#"<math><mn>10</mn><mo>‰</mo></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠴⠈⠴⠴")?;
    return Ok(());
}

#[test]
fn ex_23_35() -> Result<()> {
    // Example 23-35: Double Prime [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mi>x</mi><mrow><mo mathvariant="normal">′</mo><mo mathvariant="normal">′</mo></mrow></msup></mrow>
        <annotation encoding="application/x-tex">x&#x27;&#x27;</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_23_36() -> Result<()> {
    // Example 23-36: Triple Prime [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mrow><mo mathvariant="normal">′</mo>
        <mo mathvariant="normal">′</mo><mo mathvariant="normal">′</mo></mrow></msup></mrow>
        <annotation encoding="application/x-tex">x&#x27;&#x27;&#x27;</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_23_38() -> Result<()> {
    // Example 23-38: Prime with Subscript [katex]
    let expr = r#"<math><semantics><mrow>
        <msubsup><mi>x</mi><mi>i</mi><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msubsup></mrow>
        <annotation encoding="application/x-tex">x&#x27;_i</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠰⠊")?;
    return Ok(());
}

#[test]
fn ex_23_39() -> Result<()> {
    // Example 23-39: Prime with Subscript [katex]
    let expr = r#"<math><semantics><mrow>
        <msubsup><mi>x</mi><mn>1</mn><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msubsup></mrow>
        <annotation encoding="application/x-tex">x&#x27;_1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠄⠂")?;
    return Ok(());
}

#[test]
fn ex_23_40() -> Result<()> {
    // Example 23-40: Parentheses with Prime [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>u</mi><mo>+</mo><mi>v</mi>
        <msup><mo stretchy="false">)</mo><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup><mo>=</mo>
        <msup><mi>u</mi><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup><mo>+</mo>
        <msup><mi>v</mi><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup></mrow>
        <annotation encoding="application/x-tex">(u+v)&#x27;=u&#x27;+v&#x27;</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠥⠬⠧⠾⠄⠀⠨⠅⠀⠥⠄⠬⠧⠄")?;
    return Ok(());
}

#[test]
fn ex_23_42() -> Result<()> {
    // Example 23-42: Prime/Double Prime Meaning Feet and Inches [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mn>5</mn><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup>
        <msup><mn>8</mn><mrow><mo mathvariant="normal">′</mo><mo mathvariant="normal">′</mo></mrow></msup></mrow>
        <annotation encoding="application/x-tex">5&#x27;8&#x27;&#x27;</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠄⠦⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_23_43() -> Result<()> {
    // Example 23-43: Prime Used for Minutes and Seconds [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>20</mn><mo>∘</mo></msup>
        <msup><mn>30</mn><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup>
        <msup><mn>10</mn><mrow><mo mathvariant="normal">′</mo><mo mathvariant="normal">′</mo></mrow></msup></mrow>
        <annotation encoding="application/x-tex">20^\circ 30&#x27;10&#x27;&#x27;</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠴⠘⠨⠡⠐⠒⠴⠄⠂⠴⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_23_44() -> Result<()> {
    // Example 23-44: Quantifier with x [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∃</mi><mi>x</mi><mo separator="true">,</mo><mi>x</mi>
        <mo>&lt;</mo><mfrac><mn>1</mn><mi>n</mi></mfrac></mrow>
        <annotation encoding="application/x-tex">\exists x, x&lt;\frac{1}{n}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠿⠭⠠⠀⠭⠀⠐⠅⠀⠹⠂⠌⠝⠼")?;
    return Ok(());
}

#[test]
fn ex_23_45() -> Result<()> {
    // Example 23-45: Quantifier; Uniquely One [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∃</mi>
        <msub><mi mathvariant="normal">∣</mi><mi>x</mi></msub><mo>∣</mo><mi>x</mi><mo>=</mo><mo>−</mo><mi>x</mi></mrow>
        <annotation encoding="application/x-tex">\exists|_x\mid x=-x</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠿⠳⠰⠭⠀⠳⠀⠭⠀⠨⠅⠀⠤⠭")?;
    return Ok(());
}

#[test]
fn ex_23_46() -> Result<()> {
    // Example 23-46: Quantifier; For All [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∀</mi><mi>x</mi><mo>∈</mo><mi>A</mi></mrow>
        <annotation encoding="application/x-tex">\forall x\in A</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠯⠭⠀⠈⠑⠀⠠⠁")?;
    return Ok(());
}

#[test]
fn ex_23_47() -> Result<()> {
    // Example 23-47: Quantifiers with Subscripts; For All [katex]
    let expr = r#"<math><semantics><mrow><msub><mi mathvariant="normal">∀</mi><mi>x</mi></msub>
        <msub><mi mathvariant="normal">∀</mi><mi>y</mi></msub><mtext> </mtext><mo>−</mo>
        <mfrac><mrow><mi>y</mi><mo>−</mo><mi>x</mi></mrow><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow></mfrac><mo>=</mo>
        <mfrac><mrow><mi>x</mi><mo>−</mo><mi>y</mi></mrow><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">\forall_x\forall_y\ -\frac{y-x}{x+y}=\frac{x-y}{x+y}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠯⠰⠭⠐⠈⠯⠰⠽⠐⠤⠹⠽⠤⠭⠌⠭⠬⠽⠼⠀⠨⠅⠀⠹⠭⠤⠽⠌⠭⠬⠽⠼")?;
    return Ok(());
}

#[test]
#[ignore = "the braille has no English-letter indicator after the double-struck indicator, but 7.2.1 and 7-2 have one (question for the technical committee)"]
fn ex_23_48() -> Result<()> {
    // Example 23-48: Exclamation Point: "there exists uniquely one" [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∃</mi><mo stretchy="false">!</mo><mtext> </mtext>
        <mi>n</mi><mo>∈</mo><mi mathvariant="double-struck">N</mi><mtext> </mtext><mo stretchy="false">(</mo><mi>n</mi>
        <mo>−</mo><mn>2</mn><mo>=</mo><mn>4</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">\exists!\,n\in\mathbb{N}\ (n-2=4)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠿⠳⠝⠀⠈⠑⠀⠠⠸⠠⠝⠀⠷⠝⠤⠆⠀⠨⠅⠀⠼⠲⠾")?;
    return Ok(());
}

#[test]
fn ex_23_49() -> Result<()> {
    // Example 23-49: Since [katex]
    let expr = r#"<math><semantics><mrow><mo>∵</mo><mi>A</mi><mi>B</mi><mo>=</mo><mi>A</mi><mi>C</mi></mrow>
        <annotation encoding="application/x-tex">\because AB=AC</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠌⠀⠠⠁⠠⠃⠀⠨⠅⠀⠠⠁⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_23_50() -> Result<()> {
    // Example 23-50: Therefore [katex]
    let expr = r#"<math><semantics><mrow><mo>∴</mo><mi>A</mi><mi>B</mi><mo>=</mo><mi>A</mi><mi>C</mi></mrow>
        <annotation encoding="application/x-tex">\therefore AB=AC</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠡⠀⠠⠁⠠⠃⠀⠨⠅⠀⠠⠁⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_23_56() -> Result<()> {
    // Example 23-56: Vertical Bar Used for Operation Symbol [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mi mathvariant="normal">∣</mi><mi>b</mi></mrow>
        <annotation encoding="application/x-tex">a|b</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠳⠃")?;
    return Ok(());
}

#[test]
fn ex_23_57() -> Result<()> {
    // Example 23-57: Used in Conditional Probability Function [katex]
    let expr = r#"<math><semantics><mrow><mi>P</mi><mo stretchy="false">(</mo><mtext>purple</mtext>
        <mi mathvariant="normal">∣</mi><mtext>yellow</mtext><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">P(\text{purple}|\text{yellow})</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠏⠷⠏⠥⠗⠏⠇⠑⠳⠽⠑⠇⠇⠕⠺⠾")?;
    return Ok(());
}

#[test]
fn ex_24_1() -> Result<()> {
    // Example 24-1: Letter Followed by a Number on the Baseline [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mn>5</mn></mrow>
        <annotation encoding="application/x-tex">x5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠐⠢")?;
    return Ok(());
}

#[test]
fn ex_24_2() -> Result<()> {
    // Example 24-2: Letter Followed by Decimal Number on Baseline [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mn>.6</mn></mrow>
        <annotation encoding="application/x-tex">x.6</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠐⠨⠖")?;
    return Ok(());
}

#[test]
fn ex_24_3() -> Result<()> {
    // Example 24-3: Sigma Followed by a Number on the Baseline [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">Σ</mi><mn>2</mn></mrow>
        <annotation encoding="application/x-tex">\Sigma 2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠨⠠⠎⠐⠆")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_24_4"]
fn ex_24_4() -> Result<()> {
    // Example 24-4: Letter as a Numeral
    let expr = r#"<math><mn>t1e4</mn></math>"#;
    test_braille("Nemeth", expr, "⠼⠞⠂⠑⠲")?;
    return Ok(());
}

#[test]
fn ex_24_5() -> Result<()> {
    // Example 24-5: Numeric Subscript Followed by Baseline Number [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>c</mi><mn>0</mn></msub><msup><mn>10</mn><mn>2</mn></msup><mo>+</mo>
        <msub><mi>c</mi><mn>1</mn></msub><mn>10</mn><mo>+</mo><msub><mi>c</mi><mn>2</mn></msub></mrow>
        <annotation encoding="application/x-tex">c_0 10^2+c_1 10+c_2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠉⠴⠐⠂⠴⠘⠆⠐⠬⠉⠂⠐⠂⠴⠬⠉⠆")?;
    return Ok(());
}

#[test]
fn ex_24_6() -> Result<()> {
    // Example 24-6: Numeric Subscript Followed by Baseline Number [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><msub><mi>n</mi><mn>1</mn></msub>
        <msup><mn>5</mn><mrow><mo>−</mo><mn>3</mn><mi mathvariant="normal">/</mi><mn>2</mn></mrow></msup><mo>−</mo>
        <msub><mi>n</mi><mn>2</mn></msub>
        <msup><mn>5</mn><mrow><mo>−</mo><mn>1</mn><mi mathvariant="normal">/</mi><mn>2</mn></mrow></msup></mrow>
        <annotation encoding="application/x-tex">2n_1 5^{-3/2}-n_2 5^{-1/2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠝⠂⠐⠢⠘⠤⠒⠸⠌⠆⠐⠤⠝⠆⠐⠢⠘⠤⠂⠸⠌⠆")?;
    return Ok(());
}

#[test]
fn ex_24_10() -> Result<()> {
    // Example 24-10: Fraction Line Followed by Minus Sign [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>4</mn><mrow><mo>−</mo><mn>2</mn></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{4}{-2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠲⠌⠤⠆⠼")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_24_11"]
fn ex_24_11() -> Result<()> {
    // Example 24-11: Less Than Followed by Equals Sign
    let expr = r#"<math><mi>D</mi><mn>2</mn><mo>&lt;</mo><mo>=</mo><mn>5</mn></math>"#;
    test_braille("Nemeth", expr, "⠠⠙⠐⠆⠀⠐⠅⠐⠨⠅⠀⠼⠢")?;
    return Ok(());
}

#[test]
fn ex_24_12() -> Result<()> {
    // Example 24-12: Decimal Point Followed by a Letter [katex]
    let expr = r#"<math><semantics><mrow><mn>0.</mn><msub><mi>a</mi><mn>1</mn></msub><msub><mi>a</mi><mn>2</mn></msub>
        <mo>…</mo></mrow><annotation encoding="application/x-tex">0.a_1a_2\ldots</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠴⠨⠐⠁⠂⠁⠆⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_24_13() -> Result<()> {
    // Example 24-13: Decimal Point Followed by a Greek Letter [katex]
    let expr = r#"<math><semantics><mrow><mn>0.</mn><msub><mi>α</mi><mn>1</mn></msub><msub><mi>α</mi><mn>2</mn></msub>
        <mo>…</mo></mrow>
        <annotation encoding="application/x-tex">0.\alpha_1\alpha_2\ldots</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠴⠨⠐⠨⠁⠂⠨⠁⠆⠀⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn ex_24_14() -> Result<()> {
    // Example 24-14: Decimal Point Followed by Question Mark [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>1</mn><mn>3</mn></mfrac><mo>=</mo><mi mathvariant="normal">.</mi>
        <mo stretchy="false">?</mo></mrow>
        <annotation encoding="application/x-tex">\frac{1}{3}=.?</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠒⠼⠀⠨⠅⠀⠨⠐⠿")?;
    return Ok(());
}

#[test]
fn ex_24_15() -> Result<()> {
    // Example 24-15: Decimal Point Followed by a Plus Sign [katex]
    let expr = r#"<math><semantics><mrow><mn>3.</mn><mo>+</mo><mn>.4</mn><mo>=</mo><mn>3.4</mn></mrow>
        <annotation encoding="application/x-tex">3.+.4=3.4</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠨⠐⠬⠨⠲⠀⠨⠅⠀⠼⠒⠨⠲")?;
    return Ok(());
}

#[test]
fn ex_24_16() -> Result<()> {
    // Example 24-16: Decimal Point Followed by a Parenthesis [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>3.</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(3.)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠒⠨⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_24_17() -> Result<()> {
    // Example 24-17: Decimal Point Followed by a Fraction Line [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>1.</mn><mn>2.</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{1.}{2.}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠨⠐⠌⠆⠨⠐⠼")?;
    return Ok(());
}

#[test]
fn ex_24_20() -> Result<()> {
    // Example 24-20: Adjacent Double Vertical Bars [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∥</mi><mi>x</mi><mi mathvariant="normal">∥</mi>
        <mi mathvariant="normal">∥</mi><mi>y</mi><mi mathvariant="normal">∥</mi></mrow>
        <annotation encoding="application/x-tex">\|x\|\|y\|</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠳⠳⠭⠳⠳⠐⠳⠳⠽⠳⠳")?;
    return Ok(());
}

#[test]
fn ex_24_21() -> Result<()> {
    // Example 24-21: Vertical Bars of Varying Lengths [katex]
    let expr = r#"<math><semantics><mrow><mo fence="false" stretchy="true" minsize="1.8em" maxsize="1.8em">∥</mo>
        <mtext> </mtext><mi mathvariant="normal">∣</mi><mi>x</mi><mi mathvariant="normal">∣</mi><mtext> </mtext>
        <mo fence="false" stretchy="true" minsize="1.8em" maxsize="1.8em">∥</mo></mrow>
        <annotation encoding="application/x-tex">\Big\|\,|x|\,\Big\|</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠳⠳⠐⠳⠭⠳⠐⠳⠳")?;
    return Ok(());
}

#[test]
fn ex_24_22() -> Result<()> {
    // Example 24-22: Adjacent Vertical Bars of Varying Lengths [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∣</mi><mi>x</mi><mi mathvariant="normal">∣</mi>
        <msub><mo fence="false" stretchy="true" minsize="1.8em" maxsize="1.8em">∣</mo><mrow><mi>x</mi><mo>=</mo>
        <mn>0</mn></mrow></msub></mrow>
        <annotation encoding="application/x-tex">|x|\Big|_{x=0}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠳⠭⠳⠐⠳⠰⠭⠀⠰⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_24_25"]
fn ex_24_25() -> Result<()> {
    // Example 24-25: Two Tildes Written Horizontally
    let expr = r#"<math><mo>~</mo><mo>~</mo><mi>T</mi></math>"#;
    test_braille("Nemeth", expr, "⠈⠱⠐⠈⠱⠠⠞")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_25_32"]
fn ex_25_32() -> Result<()> {
    // Example 25-32: Non-Spatial Division Problem
    let expr = r#"<math><mn>6</mn><menclose notation="longdiv"><mn>48</mn></menclose></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠕⠲⠦")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_25_33"]
fn ex_25_33() -> Result<()> {
    // Example 25-33: Non-Spatial Division Problem
    let expr = r#"<math><mn>7</mn><menclose notation="longdiv"><mn>104.58</mn></menclose></math>"#;
    test_braille("Nemeth", expr, "⠼⠶⠕⠂⠴⠲⠨⠢⠦")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_25_34"]
fn ex_25_34() -> Result<()> {
    // Example 25-34: Non-Spatial Division Problem
    let expr = r#"<math><mn>5</mn><menclose notation="longdiv"><mo>$</mo><mn>125</mn></menclose></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠕⠈⠎⠂⠆⠢")?;
    return Ok(());
}

#[test]
#[ignore = "duplicate of nemeth_2022::ex_25_35"]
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
    // Example 26-1: Narrative Paragraph (3-1) [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>+</mo><mn>2</mn></mrow>
        <annotation encoding="application/x-tex">x+2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠬⠆")?;
    return Ok(());
}

#[test]
fn ex_26_1_2() -> Result<()> {
    // Example 26-1: Narrative Paragraph (3-1) (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>x</mi><mo>+</mo><mn>2</mn>
        <mo stretchy="false">)</mo><mo stretchy="false">(</mo><mi>x</mi><mo>+</mo><mn>5</mn><mo stretchy="false">)</mo>
        <mo>=</mo><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>7</mn><mi>x</mi><mo>+</mo><mn>10</mn></mrow>
        <annotation encoding="application/x-tex">(x+2)(x+5)=x^2+7x+10</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠬⠆⠾⠷⠭⠬⠢⠾⠀⠨⠅⠀⠭⠘⠆⠐⠬⠶⠭⠬⠂⠴")?;
    return Ok(());
}

#[test]
fn ex_26_1_3() -> Result<()> {
    // Example 26-1: Narrative Paragraph (3-1) (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mn>5</mn><mo>×</mo><mn>3</mn><mo>=</mo><mn>15</mn></mrow>
        <annotation encoding="application/x-tex">5\times 3=15</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠈⠡⠒⠀⠨⠅⠀⠼⠂⠢")?;
    return Ok(());
}

#[test]
fn ex_26_2() -> Result<()> {
    // Example 26-2: Narrative Directions (3-1) [katex]
    let expr = r#"<math><semantics><mrow><mi>f</mi><mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo>
        <mo>=</mo><msup><mi>x</mi><mrow><mn>2</mn><mi mathvariant="normal">/</mi><mn>3</mn></mrow></msup></mrow>
        <annotation encoding="application/x-tex">f(x)=x^{2/3}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠭⠾⠀⠨⠅⠀⠭⠘⠆⠸⠌⠒")?;
    return Ok(());
}

#[test]
fn ex_26_2_1() -> Result<()> {
    // Example 26-2: Narrative Directions (3-1) (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">[</mo><mo>−</mo><mn>2</mn><mo separator="true">,</mo>
        <mn>3</mn><mo stretchy="false">]</mo></mrow>
        <annotation encoding="application/x-tex">[-2, 3]</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠈⠷⠤⠆⠠⠀⠒⠈⠾")?;
    return Ok(());
}

#[test]
fn ex_26_2_2() -> Result<()> {
    // Example 26-2: Narrative Directions (3-1) (part 2) [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mi>f</mi><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup><mo stretchy="false">(</mo>
        <mi>x</mi><mo stretchy="false">)</mo><mo>=</mo><mfrac><mn>2</mn><mn>3</mn></mfrac>
        <msup><mi>x</mi><mrow><mo>−</mo><mfrac><mn>1</mn><mn>3</mn></mfrac></mrow></msup></mrow>
        <annotation encoding="application/x-tex">f&#x27;(x)=\frac{2}{3}x^{-\frac{1}{3}}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠋⠄⠷⠭⠾⠀⠨⠅⠀⠹⠆⠌⠒⠼⠭⠘⠤⠹⠂⠌⠒⠼")?;
    return Ok(());
}

#[test]
fn ex_26_2_3() -> Result<()> {
    // Example 26-2: Narrative Directions (3-1) (part 3) [katex]
    let expr = r#"<math><semantics><mrow>
        <msup><mi>f</mi><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup><mo stretchy="false">(</mo>
        <mi>x</mi><mo stretchy="false">)</mo><mo>=</mo>
        <mfrac><mn>2</mn><mrow><mn>3</mn><mroot><mi>x</mi><mn>3</mn></mroot></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">f&#x27;(x)=\frac{2}{3\sqrt[3]{x}}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠋⠄⠷⠭⠾⠀⠨⠅⠀⠹⠆⠌⠒⠣⠒⠜⠭⠻⠼")?;
    return Ok(());
}

#[test]
fn ex_26_4_2() -> Result<()> {
    // Example 26-4: Itemized Material with Subparagraph (5-3) (part 2) [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>y</mi><mn>3</mn></msup><mo>+</mo><mn>3</mn>
        <msup><mi>y</mi><mn>2</mn></msup><mo>−</mo><mn>7</mn><mi>y</mi><mo>−</mo><mn>33</mn></mrow>
        <annotation encoding="application/x-tex">y^3+3y^2-7y-33</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠽⠘⠒⠐⠬⠒⠽⠘⠆⠐⠤⠶⠽⠤⠒⠒")?;
    return Ok(());
}

#[test]
fn ex_26_5() -> Result<()> {
    // Example 26-5: Itemized Material with Subdivisions (1-5, 3-5) [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><msup><mi>x</mi><mn>2</mn></msup><mo>−</mo>
        <mn>4</mn><mi>x</mi><mo stretchy="false">)</mo><mo>+</mo><mo stretchy="false">(</mo><mn>4</mn><mi>x</mi>
        <mo>−</mo><mn>16</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(x^2-4x)+(4x-16)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠘⠆⠐⠤⠲⠭⠾⠬⠷⠲⠭⠤⠂⠖⠾")?;
    return Ok(());
}

#[test]
fn ex_26_5_1() -> Result<()> {
    // Example 26-5: Itemized Material with Subdivisions (1-5, 3-5) (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><msup><mi>x</mi><mn>2</mn></msup><mo>−</mo>
        <mn>4</mn><mi>x</mi><mo stretchy="false">)</mo><mo>−</mo><mo stretchy="false">(</mo><mn>4</mn><mi>x</mi>
        <mo>−</mo><mn>16</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(x^2-4x)-(4x-16)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠘⠆⠐⠤⠲⠭⠾⠤⠷⠲⠭⠤⠂⠖⠾")?;
    return Ok(());
}

#[test]
fn ex_26_5_2() -> Result<()> {
    // Example 26-5: Itemized Material with Subdivisions (1-5, 3-5) (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>9</mn><msup><mi>x</mi><mn>2</mn></msup>
        <mo>−</mo><mn>3</mn><mi>x</mi><mo stretchy="false">)</mo><mo>+</mo><mo stretchy="false">(</mo><mn>6</mn>
        <mi>x</mi><mo>−</mo><mn>2</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(9x^2-3x)+(6x-2)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠔⠭⠘⠆⠐⠤⠒⠭⠾⠬⠷⠖⠭⠤⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_26_6() -> Result<()> {
    // Example 26-6: Deeper Subdivisions (1-5, 3-5) [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><mi>b</mi><mo>+</mo><msup><mi>c</mi><mn>2</mn></msup><mo>+</mo>
        <mi>a</mi><mi>c</mi><mo>+</mo><mi>b</mi><mi>c</mi></mrow>
        <annotation encoding="application/x-tex">ab+c^2+ac+bc</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠃⠬⠉⠘⠆⠐⠬⠁⠉⠬⠃⠉")?;
    return Ok(());
}

#[test]
fn ex_26_7() -> Result<()> {
    // Example 26-7: Subdivisions with a Subparagraph (7-5) [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>3</mn><mo>×</mo><mn>5</mn>
        <mo stretchy="false">)</mo><mo>×</mo><mn>2</mn><mo>=</mo><mn>3</mn><mo>×</mo><mo stretchy="false">(</mo>
        <mi>N</mi><mo>×</mo><mn>2</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(3\times 5)\times 2=3\times(N\times 2)</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠷⠒⠈⠡⠢⠾⠈⠡⠆⠀⠨⠅⠀⠼⠒⠈⠡⠷⠠⠝⠈⠡⠆⠾")?;
    return Ok(());
}

#[test]
fn ex_26_7_1() -> Result<()> {
    // Example 26-7: Subdivisions with a Subparagraph (7-5) (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mn>3</mn><mo>×</mo><mo stretchy="false">(</mo><mn>5</mn><mo>×</mo><mn>2</mn>
        <mo stretchy="false">)</mo><mo>=</mo><mo stretchy="false">(</mo><mn>3</mn><mo>×</mo><mn>5</mn>
        <mo stretchy="false">)</mo><mo>×</mo><mi>N</mi></mrow>
        <annotation encoding="application/x-tex">3\times(5\times 2)=(3\times 5)\times N</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠈⠡⠷⠢⠈⠡⠆⠾⠀⠨⠅⠀⠷⠒⠈⠡⠢⠾⠈⠡⠠⠝")?;
    return Ok(());
}

#[test]
fn ex_26_8() -> Result<()> {
    // Example 26-8: Subitems Printed Side-By-Side [katex]
    let expr = r#"<math><semantics><mrow><mn>118</mn><mo>+</mo><mn>37</mn><mo>+</mo><mn>66</mn></mrow>
        <annotation encoding="application/x-tex">118+37+66</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠂⠦⠬⠒⠶⠬⠖⠖")?;
    return Ok(());
}

#[test]
fn ex_26_9() -> Result<()> {
    // Example 26-9: Subitem Printed on Same Line as Item Number [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo stretchy="false">(</mo><mi>a</mi><mo>+</mo><mn>1</mn>
        <mo stretchy="false">)</mo><mo>−</mo><mi>y</mi><mo stretchy="false">(</mo><mi>a</mi><mo>+</mo><mn>1</mn>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">x(a+1)-y(a+1)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠷⠁⠬⠂⠾⠤⠽⠷⠁⠬⠂⠾")?;
    return Ok(());
}

#[test]
fn ex_26_9_1() -> Result<()> {
    // Example 26-9: Subitem Printed on Same Line as Item Number (part 1) [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>−</mo><mn>2</mn><mi>x</mi><mo>+</mo>
        <mn>1</mn><mo>−</mo><mn>4</mn><msup><mi>a</mi><mn>2</mn></msup><mo>−</mo><mn>12</mn><mi>a</mi><mo>−</mo>
        <mn>9</mn></mrow><annotation encoding="application/x-tex">x^2-2x+1-4a^2-12a-9</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠐⠤⠆⠭⠬⠂⠤⠲⠁⠘⠆⠐⠤⠂⠆⠁⠤⠔")?;
    return Ok(());
}

#[test]
fn ex_26_10() -> Result<()> {
    // Example 26-10: Exercise Material with Mixed Margins [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>1</mn><mi>x</mi></mfrac><mo>+</mo>
        <mfrac><mn>1</mn><mrow><mn>2</mn><mi>x</mi></mrow></mfrac><mo>=</mo><mfrac><mn>9</mn><mn>2</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{1}{x}+\frac{1}{2x}=\frac{9}{2}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠭⠼⠬⠹⠂⠌⠆⠭⠼⠀⠨⠅⠀⠹⠔⠌⠆⠼")?;
    return Ok(());
}

#[test]
fn ex_26_10_2() -> Result<()> {
    // Example 26-10: Exercise Material with Mixed Margins (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mn>5</mn><mi>x</mi><mo>−</mo><mn>1</mn><mo>=</mo><mn>0</mn></mrow>
        <annotation encoding="application/x-tex">5x-1=0</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠢⠭⠤⠂⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_26_10_1() -> Result<()> {
    // Example 26-10: Exercise Material with Mixed Margins (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mn>5</mn><mi>x</mi></mfrac><mo>−</mo><mn>1</mn><mo>=</mo>
        <mn>0</mn></mrow><annotation encoding="application/x-tex">\frac{5}{x}-1=0</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠢⠌⠭⠼⠤⠂⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_26_10_3() -> Result<()> {
    // Example 26-10: Exercise Material with Mixed Margins (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><mi>x</mi><mo>−</mo><mn>3</mn><mo>=</mo><mn>0</mn></mrow>
        <annotation encoding="application/x-tex">2x-3=0</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠭⠤⠒⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_26_12() -> Result<()> {
    // Example 26-12: Instructions (5-3) [katex]
    let expr = r#"<math><semantics><mrow><mn>6</mn><mo>+</mo><mn>10</mn><mo>+</mo><mn>14</mn><mo>+</mo>
        <mn>18</mn></mrow><annotation encoding="application/x-tex">6+10+14+18</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠖⠬⠂⠴⠬⠂⠲⠬⠂⠦")?;
    return Ok(());
}

#[test]
fn ex_26_12_1() -> Result<()> {
    // Example 26-12: Instructions (5-3) (part 1) [katex]
    let expr = r#"<math><semantics><mrow><msub><mi>a</mi><mn>1</mn></msub><msub><mi>b</mi><mn>1</mn></msub><mo>+</mo>
        <msub><mi>a</mi><mn>2</mn></msub><msub><mi>b</mi><mn>2</mn></msub><mo>+</mo><msub><mi>a</mi><mn>3</mn></msub>
        <msub><mi>b</mi><mn>3</mn></msub></mrow>
        <annotation encoding="application/x-tex">a_1b_1+a_2b_2+a_3b_3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠂⠃⠂⠬⠁⠆⠃⠆⠬⠁⠒⠃⠒")?;
    return Ok(());
}

#[test]
fn ex_26_12_2() -> Result<()> {
    // Example 26-12: Instructions (5-3) (part 2) [katex]
    let expr = r#"<math><semantics><mrow><msubsup><mi>x</mi><mn>1</mn><mn>2</mn></msubsup><mo>+</mo>
        <msubsup><mi>x</mi><mn>2</mn><mn>2</mn></msubsup><mo>+</mo><msubsup><mi>x</mi><mn>3</mn><mn>2</mn></msubsup>
        <mo>+</mo><msubsup><mi>x</mi><mn>4</mn><mn>2</mn></msubsup><mo>+</mo>
        <msubsup><mi>x</mi><mn>5</mn><mn>2</mn></msubsup></mrow>
        <annotation encoding="application/x-tex">x_1^2+x_2^2+x_3^2+x_4^2+x_5^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠂⠘⠆⠐⠬⠭⠆⠘⠆⠐⠬⠭⠒⠘⠆⠐⠬⠭⠲⠘⠆⠐⠬⠭⠢⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_26_13() -> Result<()> {
    // Example 26-13: Instructions Following a Cell-7 Heading [katex]
    let expr = r#"<math><semantics><mrow><mi>Z</mi><mo stretchy="false">(</mo><mi>x</mi><mo separator="true">,</mo>
        <mi>y</mi><mo stretchy="false">)</mo><mo>=</mo><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>3</mn>
        <msup><mi>y</mi><mn>2</mn></msup><mo>−</mo><mn>3</mn><mi>x</mi><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">Z(x, y)=x^2+3y^2-3xy</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠵⠷⠭⠠⠀⠽⠾⠀⠨⠅⠀⠭⠘⠆⠐⠬⠒⠽⠘⠆⠐⠤⠒⠭⠽")?;
    return Ok(());
}

#[test]
fn ex_26_15() -> Result<()> {
    // Example 26-15: Tabular Form, Non-Spatial [katex]
    let expr = r#"<math><semantics><mrow><mn>1745</mn><mo>−</mo><mn>431</mn><mo>=</mo><mi>N</mi></mrow>
        <annotation encoding="application/x-tex">1745-431=N</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠶⠲⠢⠤⠲⠒⠂⠀⠨⠅⠀⠠⠝")?;
    return Ok(());
}

#[test]
fn ex_26_15_1() -> Result<()> {
    // Example 26-15: Tabular Form, Non-Spatial (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mi>N</mi><mo>=</mo><mo>−</mo><mn>5</mn><mo>+</mo><mn>2</mn></mrow>
        <annotation encoding="application/x-tex">N=-5+2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠝⠀⠨⠅⠀⠤⠼⠢⠬⠆")?;
    return Ok(());
}

#[test]
fn ex_26_15_2() -> Result<()> {
    // Example 26-15: Tabular Form, Non-Spatial (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi>N</mi><mo>=</mo><mn>18</mn><mo>+</mo><mo stretchy="false">(</mo><mo>−</mo>
        <mn>9</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">N=18+(-9)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠝⠀⠨⠅⠀⠼⠂⠦⠬⠷⠤⠔⠾")?;
    return Ok(());
}

#[test]
fn ex_26_15_3() -> Result<()> {
    // Example 26-15: Tabular Form, Non-Spatial (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mo>−</mo><mn>7</mn><mo>+</mo><mn>14</mn><mo>=</mo><mi>N</mi></mrow>
        <annotation encoding="application/x-tex">-7+14=N</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠤⠼⠶⠬⠂⠲⠀⠨⠅⠀⠠⠝")?;
    return Ok(());
}

#[test]
fn ex_26_17() -> Result<()> {
    // Example 26-17: Tabular Form Changed to Item/Subitem Form [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>x</mi><mo>−</mo><mi>y</mi>
        <msup><mo stretchy="false">)</mo><mn>2</mn></msup><mo>−</mo><mo stretchy="false">(</mo><mi>a</mi><mo>+</mo>
        <mi>b</mi><msup><mo stretchy="false">)</mo><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">(x-y)^2-(a+b)^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠤⠽⠾⠘⠆⠐⠤⠷⠁⠬⠃⠾⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_26_17_1() -> Result<()> {
    // Example 26-17: Tabular Form Changed to Item/Subitem Form (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mi>m</mi><mo stretchy="false">(</mo><mi>p</mi><mo>−</mo><mi>q</mi>
        <mo stretchy="false">)</mo><mo>−</mo><mi>n</mi><mo stretchy="false">(</mo><mi>q</mi><mo>−</mo><mi>p</mi>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">m(p-q)-n(q-p)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠍⠷⠏⠤⠟⠾⠤⠝⠷⠟⠤⠏⠾")?;
    return Ok(());
}

#[test]
fn ex_26_17_2() -> Result<()> {
    // Example 26-17: Tabular Form Changed to Item/Subitem Form (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mn>1</mn><mo>−</mo><mo stretchy="false">(</mo><mi>x</mi><mo>+</mo><mn>1</mn>
        <msup><mo stretchy="false">)</mo><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">1-(x+1)^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠤⠷⠭⠬⠂⠾⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_26_17_3() -> Result<()> {
    // Example 26-17: Tabular Form Changed to Item/Subitem Form (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mn>4</mn><mi>a</mi><mi>b</mi><mo>+</mo><mn>4</mn>
        <msup><mi>x</mi><mn>2</mn></msup><mo>−</mo><msup><mi>a</mi><mn>2</mn></msup><mo>−</mo><mn>4</mn>
        <msup><mi>b</mi><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">4ab+4x^2-a^2-4b^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠲⠁⠃⠬⠲⠭⠘⠆⠐⠤⠁⠘⠆⠐⠤⠲⠃⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_26_19() -> Result<()> {
    // Example 26-19: Divide Before a Symbol of Operation [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="bold">a</mi><mo>⋅</mo><mo stretchy="false">(</mo>
        <mi mathvariant="bold">b</mi><mo>+</mo><mi mathvariant="bold">c</mi><mo stretchy="false">)</mo><mo>=</mo>
        <mo stretchy="false">⟨</mo><msub><mi>a</mi><mn>1</mn></msub><mo separator="true">,</mo>
        <msub><mi>a</mi><mn>2</mn></msub><mo separator="true">,</mo><msub><mi>a</mi><mn>3</mn></msub>
        <mo stretchy="false">⟩</mo><mo>⋅</mo><mo stretchy="false">⟨</mo><msub><mi>b</mi><mn>1</mn></msub><mo>+</mo>
        <msub><mi>c</mi><mn>1</mn></msub><mo separator="true">,</mo><msub><mi>b</mi><mn>2</mn></msub><mo>+</mo>
        <msub><mi>c</mi><mn>2</mn></msub><mo separator="true">,</mo><msub><mi>b</mi><mn>3</mn></msub><mo>+</mo>
        <msub><mi>c</mi><mn>3</mn></msub><mo stretchy="false">⟩</mo></mrow>
        <annotation encoding="application/x-tex">\mathbf{a}\cdot(\mathbf{b}+\mathbf{c})=\langle a_1, a_2, a_3\rangle\cdot\langle b_1+c_1, b_2+c_2, b_3+c_3\rangle</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠸⠰⠁⠡⠷⠸⠰⠃⠬⠸⠰⠉⠾⠀⠨⠅⠀⠨⠨⠷⠁⠂⠠⠀⠁⠆⠠⠀⠁⠒⠨⠨⠾⠡⠨⠨⠷⠃⠂⠬⠉⠂⠠⠀⠃⠆⠬⠉⠆⠠⠀⠃⠒⠬⠉⠒⠨⠨⠾")?;
    return Ok(());
}

#[test]
#[ignore = "KaTeX ignores \\limits in inline MathML output: it writes msubsup, not munderover"]
fn ex_26_20() -> Result<()> {
    // Example 26-20: Keep Modified Expressions Intact [katex]
    let expr = r#"<math><semantics><mrow><mi>V</mi><mo>=</mo><munder><mrow><mi>lim</mi><mo>⁡</mo></mrow>
        <mrow><mi mathvariant="normal">Δ</mi><mi>x</mi><mo>→</mo><mn>0</mn></mrow></munder>
        <msubsup><mo>∑</mo><mrow><mi>i</mi><mo>=</mo><mn>1</mn></mrow><mi>n</mi></msubsup><mi>π</mi>
        <mo stretchy="false">[</mo><mi>f</mi><mo stretchy="false">(</mo><msub><mi>x</mi><mi>i</mi></msub>
        <mo stretchy="false">)</mo><msup><mo stretchy="false">]</mo><mn>2</mn></msup><mi mathvariant="normal">Δ</mi>
        <mi>x</mi></mrow>
        <annotation encoding="application/x-tex">V=\lim\limits_{\Delta x\to 0}\sum\limits_{i=1}^n\pi[f(x_i)]^2\Delta x</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠧⠀⠨⠅⠀⠐⠇⠊⠍⠩⠨⠠⠙⠭⠀⠫⠕⠀⠼⠴⠻⠀⠐⠨⠠⠎⠩⠊⠀⠨⠅⠀⠼⠂⠣⠝⠻⠨⠏⠈⠷⠋⠷⠭⠰⠊⠐⠾⠈⠾⠘⠆⠐⠨⠠⠙⠭")?;
    return Ok(());
}

#[test]
fn ex_26_21() -> Result<()> {
    // Example 26-21: Divide Before a Baseline Indicator [katex]
    let expr = r#"<math><semantics><mrow><mi>B</mi><mo>=</mo><mfrac><mrow><mn>7</mn><mo stretchy="false">!</mo></mrow>
        <mrow><mn>5</mn><mo stretchy="false">!</mo><mo stretchy="false">(</mo><mn>7</mn><mo>−</mo><mn>5</mn>
        <mo stretchy="false">)</mo><mo stretchy="false">!</mo></mrow></mfrac><mo stretchy="false">(</mo>
        <msup><mi>x</mi><mn>2</mn></msup>
        <msup><mo stretchy="false">)</mo><mrow><mn>7</mn><mo>−</mo><mn>5</mn></mrow></msup>
        <msup><mrow><mo fence="true">(</mo><mo>−</mo><mfrac><mi>y</mi><mn>2</mn></mfrac><mo fence="true">)</mo></mrow>
        <mn>5</mn></msup></mrow>
        <annotation encoding="application/x-tex">B=\frac{7!}{5!(7-5)!}(x^2)^{7-5}\left(-\frac{y}{2}\right)^5</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠃⠀⠨⠅⠀⠹⠶⠯⠌⠢⠯⠷⠶⠤⠢⠾⠯⠼⠷⠭⠘⠆⠐⠾⠘⠶⠤⠢⠐⠷⠤⠹⠽⠌⠆⠼⠾⠘⠢")?;
    return Ok(());
}

#[test]
fn ex_26_22() -> Result<()> {
    // Example 26-22: Divide Between Units in an Enclosed List [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">{</mo><mo stretchy="false">(</mo><mn>1</mn>
        <mo separator="true">,</mo><mn>3</mn><mo stretchy="false">)</mo><mo separator="true">,</mo>
        <mo stretchy="false">(</mo><mn>2</mn><mo separator="true">,</mo><mn>6</mn><mo stretchy="false">)</mo>
        <mo separator="true">,</mo><mo stretchy="false">(</mo><mn>3</mn><mo separator="true">,</mo><mn>9</mn>
        <mo stretchy="false">)</mo><mo separator="true">,</mo><mo stretchy="false">(</mo><mn>4</mn>
        <mo separator="true">,</mo><mn>12</mn><mo stretchy="false">)</mo><mo separator="true">,</mo>
        <mo stretchy="false">(</mo><mn>5</mn><mo separator="true">,</mo><mn>15</mn><mo stretchy="false">)</mo>
        <mo stretchy="false">}</mo></mrow>
        <annotation encoding="application/x-tex">\{(1, 3), (2, 6), (3, 9), (4, 12), (5, 15)\}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠨⠷⠷⠂⠠⠀⠒⠾⠠⠀⠷⠆⠠⠀⠖⠾⠠⠀⠷⠒⠠⠀⠔⠾⠠⠀⠷⠲⠠⠀⠂⠆⠾⠠⠀⠷⠢⠠⠀⠂⠢⠾⠨⠾")?;
    return Ok(());
}

#[test]
fn ex_26_23() -> Result<()> {
    // Example 26-23: Equation Fits on One Line [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><mo>+</mo><mn>4</mn><mo>+</mo><mn>6</mn><mo>+</mo><mo>…</mo>
        <mo>+</mo><mn>2</mn><mi>n</mi><mo>=</mo><mi>n</mi><mo stretchy="false">(</mo><mi>n</mi><mo>+</mo><mn>1</mn>
        <mo stretchy="false">)</mo><mo>+</mo><mo stretchy="false">(</mo><mi>n</mi><mo>−</mo><mn>1</mn>
        <mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">2+4+6+\ldots+2n=n(n+1)+(n-1)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠬⠲⠬⠖⠬⠀⠄⠄⠄⠀⠬⠆⠝⠀⠨⠅⠀⠝⠷⠝⠬⠂⠾⠬⠷⠝⠤⠂⠾")?;
    return Ok(());
}

#[test]
fn ex_26_23_2() -> Result<()> {
    // Example 26-23: Equation Fits on One Line (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi>n</mi><mo>=</mo><mn>1</mn></mrow>
        <annotation encoding="application/x-tex">n=1</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠝⠀⠨⠅⠀⠼⠂")?;
    return Ok(());
}

#[test]
fn ex_26_24() -> Result<()> {
    // Example 26-24: Enclosed List Fits on One Line [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>0</mn><mo separator="true">,</mo><mn>1</mn>
        <mo separator="true">,</mo><mn>2</mn><mo separator="true">,</mo><mn>3</mn><mo separator="true">,</mo><mn>4</mn>
        <mo separator="true">,</mo><mn>5</mn><mo separator="true">,</mo><mn>6</mn><mo separator="true">,</mo><mn>7</mn>
        <mo separator="true">,</mo><mn>8</mn><mo separator="true">,</mo><mn>9</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(0, 1, 2, 3, 4, 5, 6, 7, 8, 9)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠴⠠⠀⠂⠠⠀⠆⠠⠀⠒⠠⠀⠲⠠⠀⠢⠠⠀⠖⠠⠀⠶⠠⠀⠦⠠⠀⠔⠾")?;
    return Ok(());
}

#[test]
fn ex_26_25() -> Result<()> {
    // Example 26-25: Enclosed List Must be Divided [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>10</mn><mo separator="true">,</mo><mn>11</mn>
        <mo separator="true">,</mo><mn>12</mn><mo separator="true">,</mo><mn>13</mn><mo separator="true">,</mo>
        <mn>14</mn><mo separator="true">,</mo><mn>15</mn><mo separator="true">,</mo><mn>16</mn>
        <mo separator="true">,</mo><mn>17</mn><mo separator="true">,</mo><mn>18</mn><mo separator="true">,</mo>
        <mn>19</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(10, 11, 12, 13, 14, 15, 16, 17, 18, 19)</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠷⠂⠴⠠⠀⠂⠂⠠⠀⠂⠆⠠⠀⠂⠒⠠⠀⠂⠲⠠⠀⠂⠢⠠⠀⠂⠖⠠⠀⠂⠶⠠⠀⠂⠦⠠⠀⠂⠔⠾")?;
    return Ok(());
}

#[test]
fn ex_26_26() -> Result<()> {
    // Example 26-26: Grouped Expression [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∣</mi><mi>a</mi><mo>×</mo><mi>b</mi>
        <msup><mi mathvariant="normal">∣</mi><mn>2</mn></msup><mo>=</mo><mo stretchy="false">(</mo>
        <msub><mi>a</mi><mn>2</mn></msub><msub><mi>b</mi><mn>3</mn></msub><mo>−</mo><msub><mi>a</mi><mn>3</mn></msub>
        <msub><mi>b</mi><mn>2</mn></msub><msup><mo stretchy="false">)</mo><mn>2</mn></msup><mo>+</mo>
        <mo stretchy="false">(</mo><msub><mi>a</mi><mn>3</mn></msub><msub><mi>b</mi><mn>1</mn></msub><mo>−</mo>
        <msub><mi>a</mi><mn>1</mn></msub><msub><mi>b</mi><mn>3</mn></msub>
        <msup><mo stretchy="false">)</mo><mn>2</mn></msup><mo>+</mo><mo stretchy="false">(</mo>
        <msub><mi>a</mi><mn>1</mn></msub><msub><mi>b</mi><mn>2</mn></msub><mo>−</mo><msub><mi>a</mi><mn>2</mn></msub>
        <msub><mi>b</mi><mn>1</mn></msub><msup><mo stretchy="false">)</mo><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">|a\times b|^2=(a_2b_3-a_3b_2)^2+(a_3b_1-a_1b_3)^2+(a_1b_2-a_2b_1)^2</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠳⠁⠈⠡⠃⠳⠘⠆⠀⠨⠅⠀⠷⠁⠆⠃⠒⠤⠁⠒⠃⠆⠾⠘⠆⠐⠬⠷⠁⠒⠃⠂⠤⠁⠂⠃⠒⠾⠘⠆⠐⠬⠷⠁⠂⠃⠆⠤⠁⠆⠃⠂⠾⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_26_28() -> Result<()> {
    // Example 26-28: Abbreviations in Nemeth Code [katex]
    let expr = r#"<math><semantics><mrow><mn>.4</mn><mtext> in</mtext></mrow>
        <annotation encoding="application/x-tex">.4\text{ in}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠨⠲⠀⠊⠝")?;
    return Ok(());
}

#[test]
fn ex_26_28_2() -> Result<()> {
    // Example 26-28: Abbreviations in Nemeth Code (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mn>2.5</mn><mtext> cm</mtext></mrow>
        <annotation encoding="application/x-tex">2.5\text{ cm}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠨⠢⠀⠉⠍")?;
    return Ok(());
}

#[test]
fn ex_26_28_3() -> Result<()> {
    // Example 26-28: Abbreviations in Nemeth Code (part 3) [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>30</mn><mo>∘</mo></msup><mi mathvariant="normal">C</mi></mrow>
        <annotation encoding="application/x-tex">30^\circ\mathrm{C}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠒⠴⠘⠨⠡⠐⠠⠉")?;
    return Ok(());
}

#[test]
fn ex_26_28_4() -> Result<()> {
    // Example 26-28: Abbreviations in Nemeth Code (part 4) [katex]
    let expr = r#"<math><semantics><mrow><mtext>N </mtext><msup><mn>30</mn><mo>∘</mo></msup><mtext> W</mtext></mrow>
        <annotation encoding="application/x-tex">\text{N }30^\circ\text{ W}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠰⠠⠝⠀⠼⠒⠴⠘⠨⠡⠀⠰⠠⠺")?;
    return Ok(());
}

#[test]
fn ex_26_29() -> Result<()> {
    // Example 26-29: Abbreviations in UEB and Nemeth Code [katex]
    let expr = r#"<math><semantics><mrow><mn>2.5</mn><mtext> hrs</mtext></mrow>
        <annotation encoding="application/x-tex">2.5\text{ hrs}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠨⠢⠀⠓⠗⠎")?;
    return Ok(());
}

#[test]
fn ex_26_32() -> Result<()> {
    // Example 26-32: Displayed Literary Text [katex]
    let expr = r#"<math><semantics><mrow><mi>W</mi><mn>3</mn><mo>=</mo><mi>W</mi><mn>2</mn></mrow>
        <annotation encoding="application/x-tex">W3=W2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠺⠐⠒⠀⠨⠅⠀⠠⠺⠐⠆")?;
    return Ok(());
}

#[test]
fn ex_26_33() -> Result<()> {
    // Example 26-33: Paragraph Interrupted by Displayed Math [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>x</mi><mo>+</mo><mn>2</mn>
        <msup><mo stretchy="false">)</mo><mn>2</mn></msup><mo>=</mo><mo stretchy="false">(</mo><mi>x</mi><mo>+</mo>
        <mn>1</mn><msup><mo stretchy="false">)</mo><mn>2</mn></msup><mo>+</mo><msup><mi>x</mi><mn>2</mn></msup>
        <mo separator="true">,</mo></mrow>
        <annotation encoding="application/x-tex">(x+2)^2=(x+1)^2+x^2,</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠭⠬⠆⠾⠘⠆⠀⠨⠅⠀⠷⠭⠬⠂⠾⠘⠆⠐⠬⠭⠘⠆⠠")?;
    return Ok(());
}

#[test]
fn ex_26_33_1() -> Result<()> {
    // Example 26-33: Paragraph Interrupted by Displayed Math (part 1) [katex]
    let expr = r#"<math><semantics><mrow><mi>x</mi><mo>=</mo><mn>3</mn></mrow>
        <annotation encoding="application/x-tex">x=3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠀⠨⠅⠀⠼⠒")?;
    return Ok(());
}

#[test]
fn ex_26_34() -> Result<()> {
    // Example 26-34: Math Displayed to 3-1 Narrative Paragraph [katex]
    let expr = r#"<math><semantics><mrow><msup><mi>x</mi><mn>2</mn></msup><mo>−</mo><mn>3</mn><mi>x</mi><mo>+</mo>
        <mn>1</mn><mo>=</mo><mn>0</mn></mrow>
        <annotation encoding="application/x-tex">x^2-3x+1=0</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠐⠤⠒⠭⠬⠂⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_26_34_2() -> Result<()> {
    // Example 26-34: Math Displayed to 3-1 Narrative Paragraph (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi>a</mi><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mi>b</mi><mi>x</mi>
        <mo>+</mo><mi>c</mi><mo>=</mo><mn>0</mn></mrow>
        <annotation encoding="application/x-tex">ax^2+bx+c=0</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠁⠭⠘⠆⠐⠬⠃⠭⠬⠉⠀⠨⠅⠀⠼⠴")?;
    return Ok(());
}

#[test]
fn ex_26_35() -> Result<()> {
    // Example 26-35: Math Displayed to 1-3 Itemized Material (5-7) [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>3</mn><mo>×</mo>
        <msup><mn>10</mn><mn>4</mn></msup><mo stretchy="false">)</mo><mo>+</mo><mo stretchy="false">(</mo><mn>4</mn>
        <mo>×</mo><msup><mn>10</mn><mn>3</mn></msup><mo stretchy="false">)</mo><mo>+</mo><mo stretchy="false">(</mo>
        <mn>5</mn><mo>×</mo><msup><mn>10</mn><mn>2</mn></msup><mo stretchy="false">)</mo><mo>+</mo>
        <mo stretchy="false">(</mo><mn>6</mn><mo>×</mo><mn>10</mn><mo stretchy="false">)</mo><mo>+</mo>
        <mo stretchy="false">(</mo><mn>7</mn><mo>×</mo><mn>1</mn><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">(3\times 10^4)+(4\times 10^3)+(5\times 10^2)+(6\times 10)+(7\times 1)</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠒⠈⠡⠂⠴⠘⠲⠐⠾⠬⠷⠲⠈⠡⠂⠴⠘⠒⠐⠾⠬⠷⠢⠈⠡⠂⠴⠘⠆⠐⠾⠬⠷⠖⠈⠡⠂⠴⠾⠬⠷⠶⠈⠡⠂⠾")?;
    return Ok(());
}

#[test]
fn ex_26_36() -> Result<()> {
    // Example 26-36: Math Displayed to a 3-5 Subitem (7-9) [katex]
    let expr = r#"<math><semantics><mrow><mn>2</mn><mo>×</mo><mn>2</mn></mrow>
        <annotation encoding="application/x-tex">2\times 2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠈⠡⠆")?;
    return Ok(());
}

#[test]
fn ex_26_36_4() -> Result<()> {
    // Example 26-36: Math Displayed to a 3-5 Subitem (7-9) (part 4) [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mi>A</mi><mo>+</mo><mi>B</mi>
        <msup><mo stretchy="false">)</mo><mn>2</mn></msup><mo>=</mo><msup><mi>A</mi><mn>2</mn></msup><mo>+</mo>
        <mn>2</mn><mi>A</mi><mi>B</mi><mo>+</mo><msup><mi>B</mi><mn>2</mn></msup></mrow>
        <annotation encoding="application/x-tex">(A+B)^2=A^2+2AB+B^2</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠠⠁⠬⠠⠃⠾⠘⠆⠀⠨⠅⠀⠠⠁⠘⠆⠐⠬⠆⠠⠁⠠⠃⠬⠠⠃⠘⠆")?;
    return Ok(());
}

#[test]
fn ex_26_37() -> Result<()> {
    // Example 26-37: Displayed Math Expression with Identifier [katex]
    let expr = r#"<math><semantics><mrow><mi>h</mi><mo stretchy="false">(</mo><msub><mi>x</mi><mn>1</mn></msub>
        <mo separator="true">,</mo><msub><mi>x</mi><mn>2</mn></msub><mo separator="true">,</mo><mo>…</mo>
        <mo separator="true">,</mo><msub><mi>x</mi><mi>n</mi></msub><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">h(x_1, x_2, \ldots, x_n)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠓⠷⠭⠂⠠⠀⠭⠆⠠⠀⠄⠄⠄⠠⠀⠭⠰⠝⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_26_38() -> Result<()> {
    // Example 26-38: Displayed Math Expression with Identifier [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">Δ</mi><mi>A</mi><mo>=</mo>
        <msup><mi>A</mi><mo mathvariant="normal" lspace="0em" rspace="0em">′</mo></msup><mo>−</mo><mi>A</mi><mo>≈</mo>
        <mn>2</mn><mi>α</mi><mi>A</mi><mi mathvariant="normal">Δ</mi><mi>T</mi></mrow>
        <annotation encoding="application/x-tex">\Delta A=A&#x27;-A\approx 2\alpha A\Delta T</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠨⠠⠙⠠⠁⠀⠨⠅⠀⠠⠁⠄⠤⠠⠁⠀⠈⠱⠈⠱⠀⠼⠆⠨⠁⠠⠁⠨⠠⠙⠠⠞")?;
    return Ok(());
}

#[test]
fn ex_26_40() -> Result<()> {
    // Example 26-40: Comments and Remarks [katex]
    let expr = r#"<math><semantics><mrow><mi>n</mi><mo>⋅</mo><mn>48</mn><mo>=</mo><mn>54</mn></mrow>
        <annotation encoding="application/x-tex">n\cdot 48=54</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠝⠡⠲⠦⠀⠨⠅⠀⠼⠢⠲")?;
    return Ok(());
}

#[test]
fn ex_26_40_2() -> Result<()> {
    // Example 26-40: Comments and Remarks (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mrow><mn>48</mn><mi>n</mi></mrow><mn>48</mn></mfrac><mo>=</mo>
        <mfrac><mn>54</mn><mn>48</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{48n}{48}=\frac{54}{48}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠲⠦⠝⠌⠲⠦⠼⠀⠨⠅⠀⠹⠢⠲⠌⠲⠦⠼")?;
    return Ok(());
}

#[test]
fn ex_26_40_3() -> Result<()> {
    // Example 26-40: Comments and Remarks (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mi>n</mi><mo>=</mo><mn>1.125</mn></mrow>
        <annotation encoding="application/x-tex">n=1.125</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠝⠀⠨⠅⠀⠼⠂⠨⠂⠆⠢")?;
    return Ok(());
}

#[test]
fn ex_26_40_5() -> Result<()> {
    // Example 26-40: Comments and Remarks (part 5) [katex]
    let expr = r#"<math><semantics><mrow><mi>n</mi><mo>=</mo><mn>112.5</mn><mi mathvariant="normal">%</mi></mrow>
        <annotation encoding="application/x-tex">n=112.5\%</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠝⠀⠨⠅⠀⠼⠂⠂⠆⠨⠢⠈⠴")?;
    return Ok(());
}

#[test]
fn ex_26_41() -> Result<()> {
    // Example 26-41: Embedded Expression with One Link [katex]
    let expr = r#"<math><semantics><mrow><mn>12.5</mn><mi mathvariant="normal">%</mi><mo>=</mo>
        <mfrac><mn>1</mn><mn>8</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">12.5\%=\frac{1}{8}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠨⠢⠈⠴⠀⠨⠅⠀⠹⠂⠌⠦⠼")?;
    return Ok(());
}

#[test]
fn ex_26_42() -> Result<()> {
    // Example 26-42: Embedded Expression with Two Links [katex]
    let expr = r#"<math><semantics><mrow><mo>−</mo><mn>2</mn><mi mathvariant="normal">/</mi><mn>3</mn><mo>&lt;</mo>
        <mi>x</mi><mo>&lt;</mo><mn>1</mn><mi mathvariant="normal">/</mi><mn>3</mn></mrow>
        <annotation encoding="application/x-tex">-2/3&lt;x&lt;1/3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠤⠼⠆⠸⠌⠒⠀⠐⠅⠀⠭⠀⠐⠅⠀⠼⠂⠸⠌⠒")?;
    return Ok(());
}

#[test]
fn ex_26_43() -> Result<()> {
    // Example 26-43: Embedded Linked Expression with Runover [katex]
    let expr = r#"<math><semantics><mrow><mn>12.5</mn><mi mathvariant="normal">%</mi><mo>=</mo><mn>.125</mn><mo>=</mo>
        <mfrac><mn>125</mn><mn>1000</mn></mfrac><mo>=</mo><mfrac><mn>5</mn><mn>40</mn></mfrac><mo>=</mo>
        <mfrac><mn>1</mn><mn>8</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">12.5\%=.125=\frac{125}{1000}=\frac{5}{40}=\frac{1}{8}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠨⠢⠈⠴⠀⠨⠅⠀⠼⠨⠂⠆⠢⠀⠨⠅⠀⠹⠂⠆⠢⠌⠂⠴⠴⠴⠼⠀⠨⠅⠀⠹⠢⠌⠲⠴⠼⠀⠨⠅⠀⠹⠂⠌⠦⠼")?;
    return Ok(());
}

#[test]
fn ex_26_44() -> Result<()> {
    // Example 26-44: Embedded Expression with Divided Link [katex]
    let expr = r#"<math><semantics><mrow><mi>w</mi><mo>=</mo><mi>f</mi><mo stretchy="false">(</mo><mi>z</mi>
        <mo separator="true">,</mo><mi>w</mi><mo stretchy="false">)</mo><mo>=</mo><msup><mi>z</mi><mn>3</mn></msup>
        <mo>+</mo><mo stretchy="false">(</mo><msub><mi>a</mi><mn>1</mn></msub><mi>z</mi><mo>+</mo>
        <msub><mi>a</mi><mn>2</mn></msub><msup><mi>z</mi><mn>2</mn></msup><mo stretchy="false">)</mo><mi>f</mi>
        <mo stretchy="false">(</mo><mi>z</mi><mo separator="true">,</mo><mi>w</mi><mo stretchy="false">)</mo><mo>+</mo>
        <mo stretchy="false">(</mo><msub><mi>a</mi><mn>3</mn></msub><mo>+</mo><msub><mi>a</mi><mn>4</mn></msub>
        <mi>z</mi><mo stretchy="false">)</mo><mi>f</mi><mo stretchy="false">(</mo><mi>z</mi><mo separator="true">,</mo>
        <mi>w</mi><msup><mo stretchy="false">)</mo><mn>2</mn></msup><mo>+</mo><msub><mi>a</mi><mn>6</mn></msub>
        <mi>f</mi><mo stretchy="false">(</mo><mi>z</mi><mo separator="true">,</mo><mi>w</mi>
        <msup><mo stretchy="false">)</mo><mn>3</mn></msup><mo>=</mo><mo>…</mo><mo>=</mo>
        <msup><mi>z</mi><mn>3</mn></msup><mo stretchy="false">(</mo><mn>1</mn><mo>+</mo>
        <msub><mi>A</mi><mn>1</mn></msub><mi>z</mi><mo>+</mo><msub><mi>A</mi><mn>2</mn></msub>
        <msup><mi>z</mi><mn>2</mn></msup><mo>+</mo><mo>…</mo><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">w=f(z, w)=z^3+(a_1z+a_2z^2)f(z, w)+(a_3+a_4z)f(z, w)^2+a_6f(z, w)^3=\ldots=z^3(1+A_1z+A_2z^2+\ldots)</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠺⠀⠨⠅⠀⠋⠷⠵⠠⠀⠺⠾⠀⠨⠅⠀⠵⠘⠒⠐⠬⠷⠁⠂⠵⠬⠁⠆⠵⠘⠆⠐⠾⠋⠷⠵⠠⠀⠺⠾⠬⠷⠁⠒⠬⠁⠲⠵⠾⠋⠷⠵⠠⠀⠺⠾⠘⠆⠐⠬⠁⠖⠋⠷⠵⠠⠀⠺⠾⠘⠒⠀⠨⠅⠀⠄⠄⠄⠀⠨⠅⠀⠵⠘⠒⠐⠷⠂⠬⠠⠁⠂⠵⠬⠠⠁⠆⠵⠘⠆⠐⠬⠀⠄⠄⠄⠾")?;
    return Ok(());
}

#[test]
fn ex_26_44_2() -> Result<()> {
    // Example 26-44: Embedded Expression with Divided Link (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mi>f</mi><mo stretchy="false">(</mo><mi>z</mi><mo separator="true">,</mo>
        <mi>w</mi><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">f(z, w)</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠋⠷⠵⠠⠀⠺⠾")?;
    return Ok(());
}

#[test]
fn ex_26_45() -> Result<()> {
    // Example 26-45: Linked Expression Displayed to Narrative (3-5) [katex]
    let expr = r#"<math><semantics><mrow><mo stretchy="false">(</mo><mn>3</mn><msup><mi>x</mi><mn>2</mn></msup>
        <msup><mo stretchy="false">)</mo><mn>3</mn></msup><mo>=</mo><mo stretchy="false">(</mo><mn>3</mn>
        <msup><mi>x</mi><mn>2</mn></msup><mo stretchy="false">)</mo><mo stretchy="false">(</mo><mn>3</mn>
        <msup><mi>x</mi><mn>2</mn></msup><mo stretchy="false">)</mo><mo stretchy="false">(</mo><mn>3</mn>
        <msup><mi>x</mi><mn>2</mn></msup><mo stretchy="false">)</mo><mo>=</mo><mo stretchy="false">(</mo><mn>9</mn>
        <msup><mi>x</mi><mn>4</mn></msup><mo stretchy="false">)</mo><mo stretchy="false">(</mo><mn>3</mn>
        <msup><mi>x</mi><mn>2</mn></msup><mo stretchy="false">)</mo><mo>=</mo><mn>27</mn>
        <msup><mi>x</mi><mn>6</mn></msup></mrow>
        <annotation encoding="application/x-tex">(3x^2)^3=(3x^2)(3x^2)(3x^2)=(9x^4)(3x^2)=27x^6</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠷⠒⠭⠘⠆⠐⠾⠘⠒⠀⠨⠅⠀⠷⠒⠭⠘⠆⠐⠾⠷⠒⠭⠘⠆⠐⠾⠷⠒⠭⠘⠆⠐⠾⠀⠨⠅⠀⠷⠔⠭⠘⠲⠐⠾⠷⠒⠭⠘⠆⠐⠾⠀⠨⠅⠀⠼⠆⠶⠭⠘⠖")?;
    return Ok(());
}

#[test]
fn ex_26_46() -> Result<()> {
    // Example 26-46: Linked Expression Displayed to Main Item [katex]
    let expr = r#"<math><semantics><mrow>
        <munder><mrow><mi>lim</mi><mo>⁡</mo></mrow><mrow><mi>x</mi><mo>→</mo><mn>0</mn></mrow></munder>
        <mfrac><mrow><mi>cos</mi><mo>⁡</mo><mi>x</mi></mrow><mrow><mi>sin</mi><mo>⁡</mo><mi>x</mi><mo>−</mo>
        <mn>3</mn></mrow></mfrac><mi mathvariant="normal">.</mi></mrow>
        <annotation encoding="application/x-tex">\lim\limits_{x\to 0}\frac{\cos x}{\sin x-3}.</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠐⠇⠊⠍⠩⠭⠀⠫⠕⠀⠼⠴⠻⠀⠹⠉⠕⠎⠀⠭⠌⠎⠊⠝⠀⠭⠤⠒⠼⠸⠲")?;
    return Ok(());
}

#[test]
fn ex_26_46_1() -> Result<()> {
    // Example 26-46: Linked Expression Displayed to Main Item (part 1) [katex]
    let expr = r#"<math><semantics><mrow>
        <munder><mrow><mi>lim</mi><mo>⁡</mo></mrow><mrow><mi>x</mi><mo>→</mo><mn>0</mn></mrow></munder>
        <mfrac><mrow><mi>cos</mi><mo>⁡</mo><mi>x</mi></mrow><mrow><mi>sin</mi><mo>⁡</mo><mi>x</mi><mo>−</mo>
        <mn>3</mn></mrow></mfrac><mo>=</mo><mo>−</mo><mfrac><mn>1</mn><mn>3</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\lim\limits_{x\to 0}\frac{\cos x}{\sin x-3}=-\frac{1}{3}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠐⠇⠊⠍⠩⠭⠀⠫⠕⠀⠼⠴⠻⠀⠹⠉⠕⠎⠀⠭⠌⠎⠊⠝⠀⠭⠤⠒⠼⠀⠨⠅⠀⠤⠹⠂⠌⠒⠼")?;
    return Ok(());
}

#[test]
fn ex_26_47() -> Result<()> {
    // Example 26-47: Linked Expression Displayed to a Subitem [katex]
    let expr = r#"<math><semantics><mrow><mn>12</mn>
        <mstyle scriptlevel="0" displaystyle="false"><mfrac><mn>1</mn><mn>2</mn></mfrac></mstyle>
        <mi mathvariant="normal">%</mi><mo>=</mo><mn>12.5</mn><mi mathvariant="normal">%</mi><mo>=</mo><mn>.125</mn>
        <mo>=</mo><mfrac><mn>125</mn><mn>1000</mn></mfrac><mo>=</mo><mfrac><mn>1</mn><mn>8</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">12\tfrac{1}{2}\%=12.5\%=.125=\frac{125}{1000}=\frac{1}{8}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠆⠸⠹⠂⠌⠆⠸⠼⠈⠴⠀⠨⠅⠀⠼⠂⠆⠨⠢⠈⠴⠀⠨⠅⠀⠼⠨⠂⠆⠢⠀⠨⠅⠀⠹⠂⠆⠢⠌⠂⠴⠴⠴⠼⠀⠨⠅⠀⠹⠂⠌⠦⠼")?;
    return Ok(());
}

#[test]
fn ex_26_48() -> Result<()> {
    // Example 26-48: Dividing within a Link [katex]
    let expr = r#"<math><semantics><mrow><mi>e</mi><mo>=</mo><mn>1</mn><mo>+</mo><mfrac><mn>1</mn><mn>1</mn></mfrac>
        <mo>+</mo><mfrac><mn>1</mn><mrow><mn>1</mn><mo>⋅</mo><mn>2</mn></mrow></mfrac><mo>+</mo>
        <mfrac><mn>1</mn><mrow><mn>1</mn><mo>⋅</mo><mn>2</mn><mo>⋅</mo><mn>3</mn></mrow></mfrac><mo>+</mo>
        <mfrac><mn>1</mn><mrow><mn>1</mn><mo>⋅</mo><mn>2</mn><mo>⋅</mo><mn>3</mn><mo>⋅</mo><mn>4</mn></mrow></mfrac>
        <mo>+</mo><mo>…</mo><mo>=</mo><mo stretchy="false">?</mo></mrow>
        <annotation encoding="application/x-tex">e=1+\frac{1}{1}+\frac{1}{1\cdot 2}+\frac{1}{1\cdot 2\cdot 3}+\frac{1}{1\cdot 2\cdot 3\cdot 4}+\ldots=?</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠑⠀⠨⠅⠀⠼⠂⠬⠹⠂⠌⠂⠼⠬⠹⠂⠌⠂⠡⠆⠼⠬⠹⠂⠌⠂⠡⠆⠡⠒⠼⠬⠹⠂⠌⠂⠡⠆⠡⠒⠡⠲⠼⠬⠀⠄⠄⠄⠀⠨⠅⠀⠿")?;
    return Ok(());
}

#[test]
fn ex_26_49() -> Result<()> {
    // Example 26-49: Nested Links Displayed to Narrative [katex]
    let expr = r#"<math><semantics><mrow><mn>8</mn><msup><mi>x</mi><mn>3</mn></msup><mo>+</mo><mn>125</mn>
        <msup><mi>y</mi><mn>3</mn></msup></mrow>
        <annotation encoding="application/x-tex">8x^3+125y^3</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠦⠭⠘⠒⠐⠬⠂⠆⠢⠽⠘⠒")?;
    return Ok(());
}

#[test]
fn ex_26_49_2() -> Result<()> {
    // Example 26-49: Nested Links Displayed to Narrative (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mn>8</mn><msup><mi>x</mi><mn>3</mn></msup><mo>+</mo><mn>125</mn>
        <msup><mi>y</mi><mn>3</mn></msup><mo>=</mo><mo stretchy="false">(</mo><mn>2</mn><mi>x</mi>
        <msup><mo stretchy="false">)</mo><mn>3</mn></msup><mo>+</mo><mo stretchy="false">(</mo><mn>5</mn><mi>y</mi>
        <msup><mo stretchy="false">)</mo><mn>3</mn></msup><mo>=</mo><mo stretchy="false">(</mo><mn>2</mn><mi>x</mi>
        <mo>+</mo><mn>5</mn><mi>y</mi><mo stretchy="false">)</mo><mo stretchy="false">[</mo><mo stretchy="false">(</mo>
        <mn>2</mn><mi>x</mi><msup><mo stretchy="false">)</mo><mn>2</mn></msup><mo>−</mo><mo stretchy="false">(</mo>
        <mn>2</mn><mi>x</mi><mo stretchy="false">)</mo><mo stretchy="false">(</mo><mn>5</mn><mi>y</mi>
        <mo stretchy="false">)</mo><mo>+</mo><mo stretchy="false">(</mo><mn>5</mn><mi>y</mi>
        <msup><mo stretchy="false">)</mo><mn>2</mn></msup><mo stretchy="false">]</mo><mo>=</mo>
        <mo stretchy="false">(</mo><mn>2</mn><mi>x</mi><mo>+</mo><mn>5</mn><mi>y</mi><mo stretchy="false">)</mo>
        <mo stretchy="false">(</mo><mn>4</mn><msup><mi>x</mi><mn>2</mn></msup><mo>−</mo><mn>10</mn><mi>x</mi><mi>y</mi>
        <mo>+</mo><mn>25</mn><msup><mi>y</mi><mn>2</mn></msup><mo stretchy="false">)</mo></mrow>
        <annotation encoding="application/x-tex">8x^3+125y^3=(2x)^3+(5y)^3=(2x+5y)[(2x)^2-(2x)(5y)+(5y)^2]=(2x+5y)(4x^2-10xy+25y^2)</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠦⠭⠘⠒⠐⠬⠂⠆⠢⠽⠘⠒⠀⠨⠅⠀⠷⠆⠭⠾⠘⠒⠐⠬⠷⠢⠽⠾⠘⠒⠀⠨⠅⠀⠷⠆⠭⠬⠢⠽⠾⠈⠷⠷⠆⠭⠾⠘⠆⠐⠤⠷⠆⠭⠾⠷⠢⠽⠾⠬⠷⠢⠽⠾⠘⠆⠐⠈⠾⠀⠨⠅⠀⠷⠆⠭⠬⠢⠽⠾⠷⠲⠭⠘⠆⠐⠤⠂⠴⠭⠽⠬⠆⠢⠽⠘⠆⠐⠾")?;
    return Ok(());
}

#[test]
fn ex_26_50() -> Result<()> {
    // Example 26-50: Nested Links Displayed to Main Item [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>1.1</mn><mn>5</mn></msup></mrow>
        <annotation encoding="application/x-tex">1.1^5</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠂⠘⠢")?;
    return Ok(());
}

#[test]
fn ex_26_50_2() -> Result<()> {
    // Example 26-50: Nested Links Displayed to Main Item (part 2) [katex]
    let expr = r#"<math><semantics><mrow><msup><mn>1.1</mn><mn>5</mn></msup><mo>=</mo><mo stretchy="false">(</mo>
        <mn>1</mn><mo>+</mo><mn>0.1</mn><msup><mo stretchy="false">)</mo><mn>5</mn></msup><mo>=</mo>
        <msup><mn>1</mn><mn>5</mn></msup><mo>+</mo><mn>5</mn><mo stretchy="false">(</mo>
        <msup><mn>1</mn><mn>4</mn></msup><mo stretchy="false">)</mo><mo stretchy="false">(</mo><mn>0.1</mn>
        <mo stretchy="false">)</mo><mo>+</mo><mn>10</mn><mo stretchy="false">(</mo><msup><mn>1</mn><mn>3</mn></msup>
        <mo stretchy="false">)</mo><mo stretchy="false">(</mo><mn>0.1</mn>
        <msup><mo stretchy="false">)</mo><mn>2</mn></msup><mo>+</mo><mn>10</mn><mo stretchy="false">(</mo>
        <msup><mn>1</mn><mn>2</mn></msup><mo stretchy="false">)</mo><mo stretchy="false">(</mo><mn>0.1</mn>
        <msup><mo stretchy="false">)</mo><mn>3</mn></msup><mo>+</mo><mn>5</mn><mo stretchy="false">(</mo><mn>1</mn>
        <mo stretchy="false">)</mo><mo stretchy="false">(</mo><mn>0.1</mn>
        <msup><mo stretchy="false">)</mo><mn>4</mn></msup><mo>+</mo><mo stretchy="false">(</mo><mn>0.1</mn>
        <msup><mo stretchy="false">)</mo><mn>5</mn></msup><mo>=</mo><mn>1.61051</mn></mrow>
        <annotation encoding="application/x-tex">1.1^5=(1+0.1)^5=1^5+5(1^4)(0.1)+10(1^3)(0.1)^2+10(1^2)(0.1)^3+5(1)(0.1)^4+(0.1)^5=1.61051</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠂⠨⠂⠘⠢⠀⠨⠅⠀⠷⠂⠬⠴⠨⠂⠾⠘⠢⠀⠨⠅⠀⠼⠂⠘⠢⠐⠬⠢⠷⠂⠘⠲⠐⠾⠷⠴⠨⠂⠾⠬⠂⠴⠷⠂⠘⠒⠐⠾⠷⠴⠨⠂⠾⠘⠆⠐⠬⠂⠴⠷⠂⠘⠆⠐⠾⠷⠴⠨⠂⠾⠘⠒⠐⠬⠢⠷⠂⠾⠷⠴⠨⠂⠾⠘⠲⠐⠬⠷⠴⠨⠂⠾⠘⠢⠀⠨⠅⠀⠼⠂⠨⠖⠂⠴⠢⠂")?;
    return Ok(());
}

#[test]
fn ex_26_51() -> Result<()> {
    // Example 26-51: Nested Links Displayed to Subitem [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mrow><mn>9</mn><mo stretchy="false">!</mo></mrow><mrow><mn>3</mn>
        <mo stretchy="false">!</mo><mn>6</mn><mo stretchy="false">!</mo></mrow></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{9!}{3!6!}</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠔⠯⠌⠒⠯⠖⠯⠼")?;
    return Ok(());
}

#[test]
fn ex_26_51_2() -> Result<()> {
    // Example 26-51: Nested Links Displayed to Subitem (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mrow><mn>9</mn><mo stretchy="false">!</mo></mrow><mrow><mn>3</mn>
        <mo stretchy="false">!</mo><mn>6</mn><mo stretchy="false">!</mo></mrow></mfrac><mo>=</mo>
        <mfrac><mrow><mo stretchy="false">(</mo><mn>9</mn><mo stretchy="false">)</mo><mo stretchy="false">(</mo>
        <mn>8</mn><mo stretchy="false">)</mo><mo stretchy="false">(</mo><mn>7</mn><mo stretchy="false">)</mo></mrow>
        <mrow><mo stretchy="false">(</mo><mn>3</mn><mo stretchy="false">)</mo><mo stretchy="false">(</mo><mn>2</mn>
        <mo stretchy="false">)</mo><mo stretchy="false">(</mo><mn>1</mn><mo stretchy="false">)</mo></mrow></mfrac>
        <mo>=</mo><mfrac><mn>504</mn><mn>6</mn></mfrac><mo>=</mo><mn>84</mn></mrow>
        <annotation encoding="application/x-tex">\frac{9!}{3!6!}=\frac{(9)(8)(7)}{(3)(2)(1)}=\frac{504}{6}=84</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠔⠯⠌⠒⠯⠖⠯⠼⠀⠨⠅⠀⠹⠷⠔⠾⠷⠦⠾⠷⠶⠾⠌⠷⠒⠾⠷⠆⠾⠷⠂⠾⠼⠀⠨⠅⠀⠹⠢⠴⠲⠌⠖⠼⠀⠨⠅⠀⠼⠦⠲")?;
    return Ok(());
}

#[test]
fn ex_26_52() -> Result<()> {
    // Example 26-52: Nested Links with Runover in Anchor [katex]
    let expr = r#"<math><semantics><mrow><mn>8</mn><msup><mi>x</mi><mn>2</mn></msup><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">8x^2y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠼⠦⠭⠘⠆⠐⠽")?;
    return Ok(());
}

#[test]
fn ex_26_52_2() -> Result<()> {
    // Example 26-52: Nested Links with Runover in Anchor (part 2) [katex]
    let expr = r#"<math><semantics><mrow><mfrac><mrow><mn>24</mn><msup><mi>x</mi><mn>3</mn></msup>
        <msup><mi>y</mi><mn>2</mn></msup><mo>+</mo><mn>16</mn><msup><mi>x</mi><mn>2</mn></msup>
        <msup><mi>y</mi><mn>2</mn></msup><mo>−</mo><mn>4</mn><msup><mi>x</mi><mn>2</mn></msup>
        <msup><mi>y</mi><mn>3</mn></msup></mrow><mrow><mn>8</mn><msup><mi>x</mi><mn>2</mn></msup>
        <mi>y</mi></mrow></mfrac><mo>=</mo><mfrac><mrow><mn>24</mn><msup><mi>x</mi><mn>3</mn></msup>
        <msup><mi>y</mi><mn>2</mn></msup></mrow><mrow><mn>8</mn><msup><mi>x</mi><mn>2</mn></msup>
        <mi>y</mi></mrow></mfrac><mo>+</mo><mfrac><mrow><mn>16</mn><msup><mi>x</mi><mn>2</mn></msup>
        <msup><mi>y</mi><mn>2</mn></msup></mrow><mrow><mn>8</mn><msup><mi>x</mi><mn>2</mn></msup>
        <mi>y</mi></mrow></mfrac><mo>−</mo><mfrac><mrow><mn>4</mn><msup><mi>x</mi><mn>2</mn></msup>
        <msup><mi>y</mi><mn>3</mn></msup></mrow><mrow><mn>8</mn><msup><mi>x</mi><mn>2</mn></msup>
        <mi>y</mi></mrow></mfrac><mo>=</mo><mn>3</mn><mi>x</mi><mi>y</mi><mo>+</mo><mn>2</mn><mi>y</mi><mo>−</mo>
        <mfrac><msup><mi>y</mi><mn>2</mn></msup><mn>2</mn></mfrac></mrow>
        <annotation encoding="application/x-tex">\frac{24x^3y^2+16x^2y^2-4x^2y^3}{8x^2y}=\frac{24x^3y^2}{8x^2y}+\frac{16x^2y^2}{8x^2y}-\frac{4x^2y^3}{8x^2y}=3xy+2y-\frac{y^2}{2}</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠹⠆⠲⠭⠘⠒⠐⠽⠘⠆⠐⠬⠂⠖⠭⠘⠆⠐⠽⠘⠆⠐⠤⠲⠭⠘⠆⠐⠽⠘⠒⠐⠌⠦⠭⠘⠆⠐⠽⠼⠀⠨⠅⠀⠹⠆⠲⠭⠘⠒⠐⠽⠘⠆⠐⠌⠦⠭⠘⠆⠐⠽⠼⠬⠹⠂⠖⠭⠘⠆⠐⠽⠘⠆⠐⠌⠦⠭⠘⠆⠐⠽⠼⠤⠹⠲⠭⠘⠆⠐⠽⠘⠒⠐⠌⠦⠭⠘⠆⠐⠽⠼⠀⠨⠅⠀⠼⠒⠭⠽⠬⠆⠽⠤⠹⠽⠘⠆⠐⠌⠆⠼")?;
    return Ok(());
}

#[test]
fn ex_26_53() -> Result<()> {
    // Example 26-53: Itemized Nested Linked Expression [katex]
    let expr = r#"<math><semantics><mrow><msup><mrow><mo fence="true">(</mo>
        <mfrac><mrow><msup><mi>y</mi><mn>2</mn></msup><msup><mi>y</mi><mn>5</mn></msup></mrow>
        <msup><mi>y</mi><mn>4</mn></msup></mfrac><mo fence="true">)</mo></mrow><mn>3</mn></msup><mo>=</mo>
        <msup><mrow><mo fence="true">(</mo><mfrac><msup><mi>y</mi><mrow><mn>2</mn><mo>+</mo><mn>5</mn></mrow></msup>
        <msup><mi>y</mi><mn>4</mn></msup></mfrac><mo fence="true">)</mo></mrow><mn>3</mn></msup><mo>=</mo>
        <msup><mrow><mo fence="true">(</mo>
        <mfrac><msup><mi>y</mi><mn>7</mn></msup><msup><mi>y</mi><mn>4</mn></msup></mfrac><mo fence="true">)</mo></mrow>
        <mn>3</mn></msup><mo>=</mo><mo stretchy="false">(</mo>
        <msup><mi>y</mi><mrow><mn>7</mn><mo>−</mo><mn>4</mn></mrow></msup>
        <msup><mo stretchy="false">)</mo><mn>3</mn></msup><mo>=</mo><mo stretchy="false">(</mo>
        <msup><mi>y</mi><mn>3</mn></msup><msup><mo stretchy="false">)</mo><mn>3</mn></msup><mo>=</mo>
        <msup><mi>y</mi><mrow><mn>3</mn><mo>⋅</mo><mn>3</mn></mrow></msup><mo>=</mo>
        <msup><mi>y</mi><mn>9</mn></msup></mrow>
        <annotation encoding="application/x-tex">\left(\frac{y^2y^5}{y^4}\right)^3=\left(\frac{y^{2+5}}{y^4}\right)^3=\left(\frac{y^7}{y^4}\right)^3=(y^{7-4})^3=(y^3)^3=y^{3\cdot 3}=y^9</annotation>
        </semantics></math>"#;
    test_braille("Nemeth", expr, "⠷⠹⠽⠘⠆⠐⠽⠘⠢⠐⠌⠽⠘⠲⠐⠼⠾⠘⠒⠀⠨⠅⠀⠷⠹⠽⠘⠆⠬⠢⠐⠌⠽⠘⠲⠐⠼⠾⠘⠒⠀⠨⠅⠀⠷⠹⠽⠘⠶⠐⠌⠽⠘⠲⠐⠼⠾⠘⠒⠀⠨⠅⠀⠷⠽⠘⠶⠤⠲⠐⠾⠘⠒⠀⠨⠅⠀⠷⠽⠘⠒⠐⠾⠘⠒⠀⠨⠅⠀⠽⠘⠒⠡⠒⠀⠨⠅⠀⠽⠘⠔")?;
    return Ok(());
}

#[test]
fn ex_26_70() -> Result<()> {
    // Example 26-70: Embedded Matrix [katex]
    let expr = r#"<math><semantics><mrow><mi>M</mi><mo>=</mo><mrow><mo fence="true">[</mo>
        <mtable rowspacing="0.16em" columnalign="center center" columnspacing="1em"><mtr>
        <mtd><mstyle scriptlevel="0" displaystyle="false"><mn>3</mn></mstyle></mtd>
        <mtd><mstyle scriptlevel="0" displaystyle="false"><mrow><mo>−</mo><mn>1</mn></mrow></mstyle></mtd></mtr>
        </mtable><mo fence="true">]</mo></mrow></mrow>
        <annotation encoding="application/x-tex">M=\begin{bmatrix}3 &amp; -1\end{bmatrix}</annotation></semantics>
        </math>"#;
    test_braille("Nemeth", expr, "⠠⠍⠀⠨⠅⠀⠈⠷⠼⠒⠀⠤⠼⠂⠈⠾")?;
    return Ok(());
}

#[test]
fn ex_26_73_3() -> Result<()> {
    // Example 26-73: Theorem with Auxiliary Captions (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mi mathvariant="normal">∠</mi><mi>x</mi><mo>=</mo>
        <mi mathvariant="normal">∠</mi><mi>y</mi></mrow>
        <annotation encoding="application/x-tex">\angle x=\angle y</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠫⠪⠀⠭⠀⠨⠅⠀⠫⠪⠀⠽")?;
    return Ok(());
}

#[test]
fn ex_26_73_4() -> Result<()> {
    // Example 26-73: Theorem with Auxiliary Captions (part 4) [katex]
    let expr = r#"<math><semantics><mrow><mi>A</mi><mi>B</mi><mo>∥</mo><mi>C</mi><mi>D</mi></mrow>
        <annotation encoding="application/x-tex">AB\parallel CD</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠠⠁⠠⠃⠀⠫⠇⠀⠠⠉⠠⠙")?;
    return Ok(());
}

#[test]
fn ex_26_74_3() -> Result<()> {
    // Example 26-74: Two-Column Proof (part 3) [katex]
    let expr = r#"<math><semantics><mrow><mi>m</mi><mi mathvariant="normal">∠</mi><mi>x</mi><mo>=</mo><mi>m</mi>
        <mi mathvariant="normal">∠</mi><mi>b</mi></mrow>
        <annotation encoding="application/x-tex">m\angle x=m\angle b</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠍⠫⠪⠀⠭⠀⠨⠅⠀⠍⠫⠪⠀⠃")?;
    return Ok(());
}

#[test]
fn ex_26_74_4() -> Result<()> {
    // Example 26-74: Two-Column Proof (part 4) [katex]
    let expr = r#"<math><semantics><mrow><mi>m</mi><mi mathvariant="normal">∠</mi><mi>x</mi><mo>=</mo><mi>m</mi>
        <mi mathvariant="normal">∠</mi><mi>a</mi></mrow>
        <annotation encoding="application/x-tex">m\angle x=m\angle a</annotation></semantics></math>"#;
    test_braille("Nemeth", expr, "⠍⠫⠪⠀⠭⠀⠨⠅⠀⠍⠫⠪⠀⠁")?;
    return Ok(());
}
