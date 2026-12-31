// The navigation highlight (dots 7 & 8) for all braille codes.
use crate::common::*;
use anyhow::Result;
use libmathcat::interface::{get_braille, get_supported_braille_codes, set_mathml, set_preference, set_rules_dir};

fn init(code: &str, mathml: &str) -> Result<()> {
    set_rules_dir(abs_rules_dir_path())?;
    set_preference("Language", "en")?;
    set_preference("BrailleCode", code)?;
    set_mathml(mathml)?;
    return Ok(());
}

/// Get the braille with the element 'id' highlighted
fn highlighted_braille(style: &str, id: &str) -> Result<String> {
    set_preference("BrailleNavHighlight", style)?;
    return get_braille(id);
}

/// Whatever is highlighted, only dots 7 & 8 are different in every code: the braille is the same as without a highlight.
#[test]
fn highlight_does_not_change_braille() -> Result<()> {
    let exprs = [
        // quadratic formula
        r#"<math id="1"><mi id="2">x</mi><mo id="3">=</mo><mfrac id="4"><mrow id="5"><mo id="6">-</mo><mi id="7">b</mi><mo id="8">±</mo>
            <msqrt id="9"><msup id="10"><mi id="11">b</mi><mn id="12">2</mn></msup><mo id="13">-</mo><mn id="14">4</mn><mi id="15">a</mi><mi id="16">c</mi></msqrt></mrow>
            <mrow id="17"><mn id="18">2</mn><mi id="19">a</mi></mrow></mfrac></math>"#,
        // a script with a fraction, capital and Greek letters, a function name, and punctuation
        r#"<math id="1"><msup id="2"><mi id="3">e</mi><mfrac id="4"><mi id="5">x</mi><mn id="6">2</mn></mfrac></msup><mo id="7">≤</mo>
            <mi id="8">AB</mi><mo id="9">+</mo><mi id="10">sin</mi><mi id="11">θ</mi><mo id="12">+</mo><mi id="13">𝐱</mi><mn id="14">0.25</mn><mo id="15">,</mo></math>"#,
        // a matrix with an empty entry
        r#"<math id="1"><mrow id="2"><mo id="3">[</mo><mtable id="4"><mtr id="5"><mtd id="6"><mn id="7">1</mn></mtd><mtd id="8"></mtd></mtr>
            <mtr id="9"><mtd id="10"><mi id="11">a</mi></mtd><mtd id="12"><mrow id="13"><mo id="14">-</mo><mn id="15">13</mn></mrow></mtd></mtr></mtable><mo id="16">]</mo></mrow></math>"#,
        // chemistry and words (some of them are contracted in UEB, and accents move in Vietnamese)
        r#"<math id="1"><msub id="2"><mi id="3">H</mi><mn id="4">2</mn></msub><msub id="5"><mi id="6">SO</mi><mn id="7">4</mn></msub></math>"#,
        r#"<math id="1"><mo id="2">∵</mo><mfrac id="3"><mtext id="4">distance</mtext><mtext id="5">quyết Straße</mtext></mfrac><mo id="6">=</mo><mi id="7">Ag</mi></math>"#,
    ];
    set_rules_dir(abs_rules_dir_path())?;
    for code in get_supported_braille_codes()? {
        for expr in exprs {
            init(&code, expr)?;
            let normal = highlighted_braille("Off", "")?;
            for style in ["FirstChar", "EndPoints", "All"] {
                for id in 1..=19 {
                    let braille = highlighted_braille(style, &id.to_string())?;
                    assert_eq!(remove_dots(&normal), remove_dots(&braille), "code={code}, style={style}, id={id}, mathml={expr}");
                }
            }
        }
    }
    return Ok(());

    /// Remove dots 7 & 8 (the row separator "⣍" in some codes has them even if nothing is highlighted)
    fn remove_dots(braille: &str) -> String {
        return braille.chars()
            .map(|ch| if ('⠀'..='⣿').contains(&ch) {char::from_u32(ch as u32 & 0x283F).unwrap()} else {ch})
            .collect();
    }
}

/// The first cell (including indicators such as the number sign) and the last cell of the element are highlighted.
/// In each of these, the highlight used to change the braille or too much was highlighted.
#[test]
fn highlight_first_and_last_cells() -> Result<()> {
    let tests = [
        // code, MathML, braille with "a" highlighted, what was wrong
        ("Nemeth", r#"<math><mrow id="a"><mo>-</mo><mn>7</mn></mrow></math>"#, "⣤⠼⣶"),                     // no number sign
        ("UEB", r#"<math><mi id="a">Ag</mi></math>"#, "⣰⠠⠁⣛"),                                              // no grade 1 indicator
        ("UEB", r#"<math><msub><mi id="a">seven</mi><mn>3</mn></msub></math>"#, "⣎⠑⠧⣢⠰⠢⠼⠉"),                // "en" wasn't contracted
        ("Finnish", r#"<math><mi id="a">Ag</mi></math>"#, "⣰⠠⠁⣛"),                                          // no indicator
        ("Vietnam", r#"<math><mtext id="a">quyết</mtext></math>"#, "⣟⠥⠔⠽⠣⣞"),                               // the accent wasn't moved
        ("CMU", r#"<math id="a"><mo>∵</mo><mi>x</mi><mo>=</mo><mn>1</mn></math>"#, "⣈⠌⠀⠭⠶⠼⣁"),              // a blank at the start
        ("Russian", r#"<math id="a"><mo>-</mo><mn>13</mn></math>"#, "⣤⠼⠁⣉"),                                // a blank and a second number sign
        // the cell in the middle was also highlighted
        ("Swedish", r#"<math><mn>2</mn><mspace width="0.7em"/><mi id="a">yd.</mi></math>"#, "⠼⠃⠀⣽⠙⣄"),
        ("French", r#"<math><mn>60</mn><mspace width="0.7em"/><mi id="a" intent=":unit">min</mi></math>"#, "⠫⠼⠀⣍⠊⣝"),
    ];
    for (code, mathml, expected) in tests {
        init(code, mathml)?;
        assert_eq!(expected, highlighted_braille("EndPoints", "a")?, "code={code}, mathml={mathml}");
    }
    return Ok(());
}

/// If a sign for the start or end of the element isn't used, the highlight moves to what is next to it in the element.
/// "All" also highlights what is between the first and last cells.
#[test]
fn highlight_without_start_and_end_signs() -> Result<()> {
    // the baseline indicator after the "2" isn't used before punctuation
    let expr = r#"<math><msup id="a"><mi>x</mi><mn>2</mn></msup><mo>.</mo></math>"#;
    init("Nemeth", expr)?;
    assert_eq!("⠭⠘⠆⠸⠲", highlighted_braille("Off", "")?);
    assert_eq!("⣭⠘⣆⠸⠲", highlighted_braille("EndPoints", "a")?);
    assert_eq!("⣭⣘⣆⠸⠲", highlighted_braille("All", "a")?);
    return Ok(());
}

/// If the element is one cell with an indicator before it, both are highlighted. Only the indicator used to be.
#[test]
fn highlight_one_cell_with_indicator() -> Result<()> {
    let tests = [
        // code, MathML, braille with "a" highlighted
        ("Nemeth", r#"<math><mi id="a">A</mi><mo>+</mo><mn>1</mn></math>"#, "⣠⣁⠬⠂"),
        ("Nemeth", r#"<math><mn id="a">3</mn><mo>=</mo><mi>x</mi></math>"#, "⣼⣒⠀⠨⠅⠀⠭"),
        ("UEB", r#"<math><mn id="a">3</mn><mo>=</mo><mi>x</mi></math>"#, "⣼⣉⠀⠐⠶⠀⠰⠭"),
        ("Polish", r#"<math><mn id="a">3</mn><mo>=</mo><mi>x</mi></math>"#, "⣼⣉⠀⠶⠠⠭"),
    ];
    for (code, mathml, expected) in tests {
        init(code, mathml)?;
        assert_eq!(expected, highlighted_braille("EndPoints", "a")?, "code={code}, mathml={mathml}");
    }
    return Ok(());
}
